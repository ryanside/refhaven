use std::cell::RefCell;
use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use directories::ProjectDirs;
use refhaven_scene::{BlobHash, CollectionId, RefId};
use rusqlite::types::Value;
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params_from_iter};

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
    pending_orphan_blobs: Vec<BlobHash>,
}

impl Drop for Library {
    fn drop(&mut self) {
        self.drain_pending_orphan_blobs();
    }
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
            pending_orphan_blobs: Vec::new(),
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

    /// Runs one write in a transaction and logs its ops in order, or changes nothing. On any
    /// failure (including an auto-rollback or failed commit), newly written blob files are
    /// discarded only after re-acquiring the write lock and confirming no `blobs` row references
    /// them.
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
        let outcome = match written {
            Ok(value) => match tx.commit() {
                Ok(()) => {
                    self.drain_pending_orphan_blobs();
                    return Ok(value);
                }
                Err(error) => Err(CoreError::from(error)),
            },
            Err(error) => {
                drop(tx);
                Err(error)
            }
        };
        self.discard_unreferenced_blobs(new_blobs);
        outcome
    }

    fn discard_unreferenced_blobs(&mut self, hashes: Vec<BlobHash>) {
        for hash in hashes {
            if !self.pending_orphan_blobs.contains(&hash) {
                self.pending_orphan_blobs.push(hash);
            }
        }
        self.drain_pending_orphan_blobs();
    }

    fn drain_pending_orphan_blobs(&mut self) {
        self.drain_pending_orphan_blobs_with(|tx, hash| {
            Ok(tx
                .query_row(
                    "SELECT 1 FROM blobs WHERE hash = ?1",
                    [hash.to_hex()],
                    |_| Ok(()),
                )
                .optional()?
                .is_some())
        });
    }

    fn drain_pending_orphan_blobs_with(
        &mut self,
        mut exists: impl FnMut(&Connection, BlobHash) -> Result<bool, rusqlite::Error>,
    ) {
        if self.pending_orphan_blobs.is_empty() {
            return;
        }
        if !self.conn.is_autocommit() {
            let _ = self.conn.execute_batch("ROLLBACK");
        }
        let Ok(tx) = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
        else {
            return;
        };
        let mut remaining = Vec::new();
        let mut iter = std::mem::take(&mut self.pending_orphan_blobs).into_iter();
        while let Some(hash) = iter.next() {
            if tx.is_autocommit() {
                remaining.push(hash);
                remaining.extend(iter);
                break;
            }
            let found = exists(&tx, hash);
            if tx.is_autocommit() {
                remaining.push(hash);
                remaining.extend(iter);
                break;
            }
            match found {
                Ok(true) => {}
                Ok(false) => self.blobs.discard(hash),
                Err(_) => {
                    remaining.push(hash);
                    remaining.extend(iter);
                    break;
                }
            }
        }
        self.pending_orphan_blobs = remaining;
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CommandOutcome;
    use image::{ImageFormat, Rgb, RgbImage};
    use std::io::Cursor;
    use tempfile::TempDir;

    fn png_bytes(color: [u8; 3]) -> Vec<u8> {
        let image = RgbImage::from_pixel(4, 4, Rgb(color));
        let mut bytes = Cursor::new(Vec::new());
        image
            .write_to(&mut bytes, ImageFormat::Png)
            .expect("encode png");
        bytes.into_inner()
    }

    #[test]
    fn failed_commit_discards_newly_written_blob() {
        let dir = TempDir::new().expect("temp dir");
        let mut library = Library::open(dir.path()).expect("open library");
        // Defer a foreign-key violation until COMMIT so run() and oplog::append() succeed,
        // forcing tx.commit() itself to fail.
        library
            .conn
            .execute_batch(
                "CREATE TEMP TABLE commit_parent (id TEXT PRIMARY KEY);
                 CREATE TEMP TABLE commit_blocker (
                    missing_id TEXT REFERENCES commit_parent(id) DEFERRABLE INITIALLY DEFERRED
                 );
                 CREATE TEMP TRIGGER fail_on_commit AFTER INSERT ON ops BEGIN
                    INSERT INTO commit_blocker VALUES ('missing-parent');
                 END;",
            )
            .expect("install commit failure trigger");

        let bytes = png_bytes([210, 40, 40]);
        let hash = crate::blob::Image::inspect(&bytes)
            .expect("inspect")
            .info()
            .hash;
        let result = library.apply(Command::SaveImage {
            bytes,
            name: "commit-fails.png".to_owned(),
            note: None,
            source_url: None,
            collection_id: None,
        });

        assert!(result.is_err(), "deferred FK must fail at commit");
        assert!(
            !library.blob_path(hash).exists(),
            "failed commit must not leave an unreferenced blob on disk"
        );
    }

    #[test]
    fn cleanup_keeps_blob_reused_by_another_committed_writer() {
        let dir = TempDir::new().expect("temp dir");
        let mut first = Library::open(dir.path()).expect("open first");
        let mut second = Library::open(dir.path()).expect("open second");

        // Another writer commits the same bytes before the first writer's cleanup runs.
        let bytes = png_bytes([40, 120, 220]);
        let saved = second
            .apply(Command::SaveImage {
                bytes: bytes.clone(),
                name: "reused.png".to_owned(),
                note: None,
                source_url: None,
                collection_id: None,
            })
            .expect("second writer commits");
        let hash = match saved {
            CommandOutcome::ImageSaved { record, .. } => record.blob.hash,
            other => panic!("expected Ref outcome, got {other:?}"),
        };
        assert!(first.blob_path(hash).exists());

        // Simulating the first writer reaching cleanup after an early rollback must keep the blob.
        first.discard_unreferenced_blobs(vec![hash]);
        assert!(
            first.blob_path(hash).exists(),
            "cleanup must not delete a blob that another writer committed"
        );
        assert_eq!(second.read_blob(hash).expect("blob readable"), bytes);
    }

    #[test]
    fn cleanup_aborts_loop_when_lookup_errors_or_loses_write_lock() {
        let dir = TempDir::new().expect("temp dir");
        let mut library = Library::open(dir.path()).expect("open library");

        let bytes1 = png_bytes([10, 20, 30]);
        let bytes2 = png_bytes([40, 50, 60]);
        let img1 = crate::blob::Image::inspect(&bytes1).expect("inspect 1");
        let img2 = crate::blob::Image::inspect(&bytes2).expect("inspect 2");
        let h1 = img1.info().hash;
        let h2 = img2.info().hash;
        assert!(library.blobs.put(&img1).expect("put 1"));
        assert!(library.blobs.put(&img2).expect("put 2"));

        // Case 1: lookup hits an error that also rolls back the cleanup transaction.
        // The loop must stop immediately without inspecting h2 or deleting either file.
        library.pending_orphan_blobs = vec![h1, h2];
        let mut seen = Vec::new();
        library.drain_pending_orphan_blobs_with(|tx, hash| {
            seen.push(hash);
            let _ = tx.execute_batch("ROLLBACK");
            Err(rusqlite::Error::InvalidQuery)
        });
        assert_eq!(seen, vec![h1], "must stop on first lookup error");
        assert_eq!(library.pending_orphan_blobs, vec![h1, h2]);
        assert!(library.blob_path(h1).exists());
        assert!(library.blob_path(h2).exists());

        // Case 2: even if a lookup returns Ok(false) or Ok(true) after the transaction rolled
        // back, the autocommit guard must preserve the current and remaining hashes and stop.
        for outcome in [false, true] {
            seen.clear();
            library.drain_pending_orphan_blobs_with(|tx, hash| {
                seen.push(hash);
                let _ = tx.execute_batch("ROLLBACK");
                Ok(outcome)
            });
            assert_eq!(seen, vec![h1], "must stop when write lock is lost");
            assert_eq!(library.pending_orphan_blobs, vec![h1, h2]);
            assert!(library.blob_path(h1).exists());
            assert!(library.blob_path(h2).exists());
        }

        // Once healthy, draining removes both unreferenced files under the write lock.
        library.drain_pending_orphan_blobs();
        assert!(library.pending_orphan_blobs.is_empty());
        assert!(!library.blob_path(h1).exists());
        assert!(!library.blob_path(h2).exists());
    }

    #[test]
    fn skipped_orphan_blobs_are_retried_after_lock_clears() {
        let dir = TempDir::new().expect("temp dir");
        let mut first = Library::open(dir.path()).expect("open first");
        let second = Library::open(dir.path()).expect("open second");
        first
            .conn
            .busy_timeout(std::time::Duration::from_millis(20))
            .expect("short busy timeout");

        let bytes = png_bytes([180, 90, 20]);
        let img = crate::blob::Image::inspect(&bytes).expect("inspect");
        let hash = img.info().hash;
        assert!(first.blobs.put(&img).expect("put orphan"));

        // Competing writer holds the write lock past first's busy timeout.
        second
            .conn
            .execute_batch("BEGIN IMMEDIATE")
            .expect("second holds write lock");
        first.discard_unreferenced_blobs(vec![hash]);
        assert!(
            first.blob_path(hash).exists(),
            "orphan stays on disk while another writer holds the lock"
        );
        assert_eq!(
            first.pending_orphan_blobs,
            vec![hash],
            "skipped hash remains queued for retry"
        );

        // Once the lock clears, the next write retries cleanup and removes the orphan.
        second
            .conn
            .execute_batch("ROLLBACK")
            .expect("second releases write lock");
        first
            .apply(Command::CreateCollection {
                name: "After lock".to_owned(),
            })
            .expect("next write succeeds");
        assert!(first.pending_orphan_blobs.is_empty());
        assert!(
            !first.blob_path(hash).exists(),
            "queued orphan is removed once the write lock clears"
        );

        // Also verify Drop drains any orphan still queued when the Library closes.
        let bytes2 = png_bytes([90, 180, 20]);
        let img2 = crate::blob::Image::inspect(&bytes2).expect("inspect 2");
        let hash2 = img2.info().hash;
        assert!(first.blobs.put(&img2).expect("put orphan 2"));
        second
            .conn
            .execute_batch("BEGIN IMMEDIATE")
            .expect("second holds lock again");
        first.discard_unreferenced_blobs(vec![hash2]);
        assert!(first.blob_path(hash2).exists());
        second
            .conn
            .execute_batch("ROLLBACK")
            .expect("second releases lock again");
        let orphan_path = first.blob_path(hash2);
        drop(first);
        assert!(
            !orphan_path.exists(),
            "dropping Library retries pending orphan cleanup"
        );
    }
}
