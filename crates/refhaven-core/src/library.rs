use std::cell::RefCell;
use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use directories::ProjectDirs;
use refhaven_scene::{BlobHash, CollectionId, RefId};
use rusqlite::types::Value;
use rusqlite::{Connection, TransactionBehavior, params_from_iter};

use crate::blob::BlobStore;
use crate::command::{Command, CommandOutcome, Execution, SavedImage};
use crate::oplog::{self, Op, OpRecord};
use crate::records::{
    self, COLLECTION_SELECT, CanvasSnapshot, CollectionRecord, REF_SELECT, RefDetail, RefFilter,
    RefRecord,
};
use crate::{CoreError, canvas, db, search, validate};

pub const DEFAULT_COLLECTION_NAME: &str = "Inbox";

pub struct Library {
    data_dir: PathBuf,
    conn: Connection,
    blobs: BlobStore,
}

impl Library {
    /// Opens or creates the library in `data_dir`, with at least one collection.
    pub fn open(data_dir: impl AsRef<Path>) -> Result<Self, CoreError> {
        let data_dir = data_dir.as_ref().to_path_buf();
        fs::create_dir_all(&data_dir)?;
        let conn = crate::db::open(&data_dir.join("library.sqlite3"))?;
        let blobs = BlobStore::new(data_dir.join("blobs"));
        let mut library = Self {
            data_dir,
            conn,
            blobs,
        };
        library.ensure_default_collection()?;
        Ok(library)
    }

    pub fn open_default() -> Result<Self, CoreError> {
        let dirs = ProjectDirs::from("dev", "refhaven", "refhaven").ok_or_else(|| {
            io::Error::new(io::ErrorKind::NotFound, "no home directory for the library")
        })?;
        Self::open(dirs.data_dir())
    }

    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    /// The oldest collection, or a new "Inbox" when the library has none.
    pub fn ensure_default_collection(&mut self) -> Result<CollectionRecord, CoreError> {
        match self.list_collections()?.into_iter().next() {
            Some(first) => Ok(first),
            None => self.transact(|execution| execution.create_collection(DEFAULT_COLLECTION_NAME)),
        }
    }

    pub fn apply(&mut self, command: Command) -> Result<CommandOutcome, CoreError> {
        self.transact(|execution| execution.run(command))
    }

    /// Runs the commands in order in one transaction and logs each op, or changes nothing.
    pub fn apply_all(&mut self, commands: Vec<Command>) -> Result<Vec<CommandOutcome>, CoreError> {
        self.transact_ops(|execution| {
            let applied = commands
                .into_iter()
                .map(|command| execution.run(command))
                .collect::<Result<Vec<_>, _>>()?;
            Ok(applied.into_iter().unzip())
        })
    }

    /// Saves an image and tags its new ref in one transaction. The blob, the ref, its item on
    /// `collection_id`'s board, and every tag are written and logged, or none of them is.
    pub fn save_image_with_tags(
        &mut self,
        bytes: &[u8],
        name: &str,
        note: Option<String>,
        source_url: Option<&str>,
        collection_id: Option<CollectionId>,
        tags: &[String],
    ) -> Result<SavedImage, CoreError> {
        self.transact_ops(|execution| {
            let (saved, op) = execution.save_image(bytes, name, note, source_url, collection_id)?;
            let mut ops = vec![op];
            for tag in tags {
                let (_, op) = execution.run(Command::AddTag {
                    ref_id: saved.record.id,
                    tag: tag.clone(),
                })?;
                ops.push(op);
            }
            Ok((saved, ops))
        })
    }

    /// Runs one write in a transaction and logs its op, or changes nothing.
    fn transact<T>(
        &mut self,
        run: impl FnOnce(&Execution<'_>) -> Result<(T, Op), CoreError>,
    ) -> Result<T, CoreError> {
        self.transact_ops(|execution| run(execution).map(|(value, op)| (value, vec![op])))
    }

    /// Runs one write in a transaction and logs its ops in order, or changes nothing. A write
    /// that fails also deletes the blobs it put on disk, though not when the commit itself fails.
    pub(crate) fn transact_ops<T>(
        &mut self,
        run: impl FnOnce(&Execution<'_>) -> Result<(T, Vec<Op>), CoreError>,
    ) -> Result<T, CoreError> {
        let now = now_ms();
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let execution = Execution {
            tx: &tx,
            blobs: &self.blobs,
            now,
            new_blobs: RefCell::default(),
        };
        let written = run(&execution).and_then(|(value, ops)| {
            for op in &ops {
                oplog::append(&tx, op, now)?;
            }
            Ok(value)
        });
        let new_blobs = execution.new_blobs.into_inner();
        match written {
            Ok(value) => {
                tx.commit()?;
                Ok(value)
            }
            Err(error) => {
                // Every writer stores blobs inside its write transaction, and this one is still
                // open, so no other writer can have reused these files.
                for hash in new_blobs {
                    self.blobs.discard(hash);
                }
                Err(error)
            }
        }
    }

    pub fn list_collections(&self) -> Result<Vec<CollectionRecord>, CoreError> {
        let mut stmt = self.conn.prepare_cached(&format!(
            "{COLLECTION_SELECT} ORDER BY c.created_at_ms, c.id"
        ))?;
        let collections = stmt
            .query_map([], records::collection_from_row)?
            .collect::<Result<_, _>>()?;
        Ok(collections)
    }

    pub fn get_collection(&self, id: CollectionId) -> Result<CollectionRecord, CoreError> {
        records::collection(&self.conn, id)
    }

    pub fn load_canvas(&self, collection_id: CollectionId) -> Result<CanvasSnapshot, CoreError> {
        let collection = records::collection(&self.conn, collection_id)?;
        let items = canvas::live_items(&self.conn, collection_id)?;
        let mut stmt = self.conn.prepare_cached(&format!(
            "{REF_SELECT} WHERE r.deleted_at_ms IS NULL
               AND r.id IN (SELECT ref_id FROM canvas_items WHERE collection_id = ?1)"
        ))?;
        let refs = stmt
            .query_map([collection_id.to_string()], |row| {
                records::ref_from_row(row, &self.blobs)
            })?
            .map(|record| record.map(|record| (record.id, record)))
            .collect::<Result<HashMap<_, _>, _>>()?;
        Ok(CanvasSnapshot {
            collection,
            items,
            refs,
        })
    }

    /// Refs matching every filter given. A search query orders by relevance, otherwise
    /// newest first.
    pub fn list_refs(&self, filter: RefFilter) -> Result<Vec<RefRecord>, CoreError> {
        let mut sql = REF_SELECT.to_owned();
        let mut clauses = Vec::new();
        let mut params = Vec::new();
        let matched = filter.query.as_deref().and_then(search::match_expr);
        if let Some(expr) = &matched {
            sql.push_str(" JOIN refs_fts ON refs_fts.ref_id = r.id");
            clauses.push("refs_fts MATCH ?");
            params.push(Value::Text(expr.clone()));
        }
        if !filter.include_trashed {
            clauses.push("r.deleted_at_ms IS NULL");
        }
        if let Some(collection_id) = filter.collection_id {
            clauses.push("r.id IN (SELECT ref_id FROM collection_refs WHERE collection_id = ?)");
            params.push(Value::Text(collection_id.to_string()));
        }
        if let Some(tag) = &filter.tag {
            clauses.push("r.id IN (SELECT ref_id FROM tags WHERE name = ?)");
            params.push(Value::Text(validate::tag(tag)?));
        }
        if !clauses.is_empty() {
            sql.push_str(" WHERE ");
            sql.push_str(&clauses.join(" AND "));
        }
        sql.push_str(match matched {
            Some(_) => " ORDER BY bm25(refs_fts), r.created_at_ms DESC, r.id DESC",
            None => " ORDER BY r.created_at_ms DESC, r.id DESC",
        });
        let mut stmt = self.conn.prepare(&sql)?;
        let refs = stmt
            .query_map(params_from_iter(params), |row| {
                records::ref_from_row(row, &self.blobs)
            })?
            .collect::<Result<_, _>>()?;
        Ok(refs)
    }

    pub fn get_ref(&self, id: RefId) -> Result<RefDetail, CoreError> {
        let record = records::ref_record(&self.conn, &self.blobs, id)?;
        let tags = records::tags(&self.conn, id)?;
        let mut stmt = self.conn.prepare_cached(&format!(
            "{COLLECTION_SELECT} JOIN collection_refs cr ON cr.collection_id = c.id
             WHERE cr.ref_id = ?1 ORDER BY c.created_at_ms, c.id"
        ))?;
        let collections = stmt
            .query_map([id.to_string()], records::collection_from_row)?
            .collect::<Result<_, _>>()?;
        Ok(RefDetail {
            record,
            tags,
            collections,
        })
    }

    /// Every tag with the ref that carries it, in tag order. A ref in the trash keeps its tags.
    pub fn list_ref_tags(&self) -> Result<Vec<(RefId, String)>, CoreError> {
        let mut stmt = self
            .conn
            .prepare_cached("SELECT ref_id, name FROM tags ORDER BY name, ref_id")?;
        let tags = stmt
            .query_map([], |row| Ok((db::parse(row, 0)?, row.get(1)?)))?
            .collect::<Result<_, _>>()?;
        Ok(tags)
    }

    pub fn blob_path(&self, hash: BlobHash) -> PathBuf {
        self.blobs.blob_path(hash)
    }

    pub fn read_blob(&self, hash: BlobHash) -> Result<Vec<u8>, CoreError> {
        self.blobs.read_blob(hash)
    }

    /// Up to `limit` ops with `seq` above `after_seq`, oldest first.
    pub fn recent_ops(&self, after_seq: i64, limit: usize) -> Result<Vec<OpRecord>, CoreError> {
        oplog::after(&self.conn, after_seq, limit)
    }
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| {
            i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX)
        })
}
