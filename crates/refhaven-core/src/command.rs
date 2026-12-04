use std::cell::RefCell;

use refhaven_scene::{BlobHash, Camera, CanvasItem, CollectionId, ItemId, RefId};
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};

use crate::blob::{BlobStore, Image};
use crate::oplog::Op;
use crate::records::{self, CollectionRecord, RefRecord};
use crate::{CoreError, Entity, canvas, search, validate};

#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    SaveImage {
        bytes: Vec<u8>,
        name: String,
        note: Option<String>,
        source_url: Option<String>,
        collection_id: Option<CollectionId>,
    },
    /// `None` leaves a field as it is. `Some(None)` clears `note` or `source_url`.
    UpdateRef {
        id: RefId,
        name: Option<String>,
        note: Option<Option<String>>,
        source_url: Option<Option<String>>,
    },
    AddTag {
        ref_id: RefId,
        tag: String,
    },
    RemoveTag {
        ref_id: RefId,
        tag: String,
    },
    TrashRef {
        id: RefId,
    },
    RestoreRef {
        id: RefId,
    },
    CreateCollection {
        name: String,
    },
    RenameCollection {
        id: CollectionId,
        name: String,
    },
    DeleteCollection {
        id: CollectionId,
    },
    SaveCamera {
        collection_id: CollectionId,
        camera: Camera,
    },
    ApplyCanvas {
        collection_id: CollectionId,
        ops: Vec<CanvasOp>,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CanvasOp {
    Upsert(CanvasItem),
    Remove(ItemId),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlacedItem {
    pub collection_id: CollectionId,
    pub item: CanvasItem,
}

/// A newly saved image. `deduplicated` is true when the library already held these exact bytes.
#[derive(Debug, Clone, PartialEq)]
pub struct SavedImage {
    pub record: RefRecord,
    pub deduplicated: bool,
    pub placed: Option<PlacedItem>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum CommandOutcome {
    /// `deduplicated` is true when the library already held these exact bytes.
    ImageSaved {
        record: RefRecord,
        deduplicated: bool,
        placed: Option<PlacedItem>,
    },
    Ref(RefRecord),
    Tags {
        ref_id: RefId,
        tags: Vec<String>,
    },
    Collection(CollectionRecord),
    Applied,
}

pub(crate) struct Execution<'a> {
    pub tx: &'a Connection,
    pub blobs: &'a BlobStore,
    pub now: i64,
    /// The blobs this write put on disk, which a write that fails must delete again.
    pub new_blobs: RefCell<Vec<BlobHash>>,
}

impl Execution<'_> {
    pub(crate) fn run(&self, command: Command) -> Result<(CommandOutcome, Op), CoreError> {
        match command {
            Command::SaveImage {
                bytes,
                name,
                note,
                source_url,
                collection_id,
            } => {
                let (saved, op) =
                    self.save_image(&bytes, &name, note, source_url.as_deref(), collection_id)?;
                let outcome = CommandOutcome::ImageSaved {
                    record: saved.record,
                    deduplicated: saved.deduplicated,
                    placed: saved.placed,
                };
                Ok((outcome, op))
            }
            Command::UpdateRef {
                id,
                name,
                note,
                source_url,
            } => self.update_ref(id, name, note, source_url),
            Command::AddTag { ref_id, tag } => {
                let tag = validate::tag(&tag)?;
                self.touch_ref(ref_id)?;
                self.tx.execute(
                    "INSERT OR IGNORE INTO tags (ref_id, name, created_at_ms) VALUES (?1, ?2, ?3)",
                    params![ref_id.to_string(), tag, self.now],
                )?;
                self.tags_changed(ref_id, Op::AddTag { ref_id, tag })
            }
            Command::RemoveTag { ref_id, tag } => {
                let tag = validate::tag(&tag)?;
                self.touch_ref(ref_id)?;
                self.tx.execute(
                    "DELETE FROM tags WHERE ref_id = ?1 AND name = ?2",
                    params![ref_id.to_string(), tag],
                )?;
                self.tags_changed(ref_id, Op::RemoveTag { ref_id, tag })
            }
            Command::TrashRef { id } => {
                let changed = self.tx.execute(
                    "UPDATE refs SET deleted_at_ms = coalesce(deleted_at_ms, ?2) WHERE id = ?1",
                    params![id.to_string(), self.now],
                )?;
                found(changed, Entity::Ref(id))?;
                self.ref_changed(id, Op::TrashRef { id })
            }
            Command::RestoreRef { id } => {
                let changed = self.tx.execute(
                    "UPDATE refs SET deleted_at_ms = NULL WHERE id = ?1",
                    [id.to_string()],
                )?;
                found(changed, Entity::Ref(id))?;
                self.ref_changed(id, Op::RestoreRef { id })
            }
            Command::CreateCollection { name } => self
                .create_collection(&name)
                .map(|(record, op)| (CommandOutcome::Collection(record), op)),
            Command::RenameCollection { id, name } => {
                let name = validate::name("collection name", &name)?;
                let changed = self.tx.execute(
                    "UPDATE collections SET name = ?2, updated_at_ms = ?3 WHERE id = ?1",
                    params![id.to_string(), name, self.now],
                )?;
                found(changed, Entity::Collection(id))?;
                let record = records::collection(self.tx, id)?;
                Ok((
                    CommandOutcome::Collection(record),
                    Op::RenameCollection { id, name },
                ))
            }
            Command::DeleteCollection { id } => {
                let changed = self
                    .tx
                    .execute("DELETE FROM collections WHERE id = ?1", [id.to_string()])?;
                found(changed, Entity::Collection(id))?;
                Ok((CommandOutcome::Applied, Op::DeleteCollection { id }))
            }
            Command::SaveCamera {
                collection_id,
                camera,
            } => {
                let camera = validate::camera(camera)?;
                let changed = self.tx.execute(
                    "UPDATE collections SET camera_x = ?2, camera_y = ?3, camera_zoom = ?4 WHERE id = ?1",
                    params![
                        collection_id.to_string(),
                        camera.origin.x,
                        camera.origin.y,
                        camera.zoom
                    ],
                )?;
                found(changed, Entity::Collection(collection_id))?;
                Ok((
                    CommandOutcome::Applied,
                    Op::SaveCamera {
                        collection_id,
                        camera,
                    },
                ))
            }
            Command::ApplyCanvas { collection_id, ops } => {
                self.touch_collection(collection_id)?;
                for op in &ops {
                    match op {
                        CanvasOp::Upsert(item) => {
                            canvas::upsert(self.tx, collection_id, item, self.now)?
                        }
                        CanvasOp::Remove(id) => {
                            canvas::remove(self.tx, collection_id, *id, self.now)?
                        }
                    }
                }
                Ok((
                    CommandOutcome::Applied,
                    Op::ApplyCanvas { collection_id, ops },
                ))
            }
        }
    }

    pub(crate) fn create_collection(
        &self,
        name: &str,
    ) -> Result<(CollectionRecord, Op), CoreError> {
        let name = validate::name("collection name", name)?;
        let id = CollectionId::new();
        self.tx.execute(
            "INSERT INTO collections (id, name, created_at_ms, updated_at_ms) VALUES (?1, ?2, ?3, ?3)",
            params![id.to_string(), name, self.now],
        )?;
        Ok((
            records::collection(self.tx, id)?,
            Op::CreateCollection { id, name },
        ))
    }

    pub(crate) fn save_image(
        &self,
        bytes: &[u8],
        name: &str,
        note: Option<String>,
        source_url: Option<&str>,
        collection_id: Option<CollectionId>,
    ) -> Result<(SavedImage, Op), CoreError> {
        let image = Image::inspect(bytes)?;
        self.save_inspected(RefId::new(), &image, name, note, source_url, collection_id)
    }

    /// Saves an image that already passed inspection as the new ref `ref_id`.
    pub(crate) fn save_inspected(
        &self,
        ref_id: RefId,
        image: &Image<'_>,
        name: &str,
        note: Option<String>,
        source_url: Option<&str>,
        collection_id: Option<CollectionId>,
    ) -> Result<(SavedImage, Op), CoreError> {
        let name = validate::name("name", name)?;
        let note = validate::note(note);
        let source_url = validate::source_url(source_url)?;
        if let Some(collection_id) = collection_id {
            self.touch_collection(collection_id)?;
        }
        let blob = image.info();
        if self.blobs.put(image)? {
            self.new_blobs.borrow_mut().push(blob.hash);
        }
        let inserted = self.tx.execute(
            "INSERT INTO blobs (hash, mime, byte_size, width, height, created_at_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6) ON CONFLICT (hash) DO NOTHING",
            params![
                blob.hash.to_hex(),
                blob.mime.as_str(),
                blob.byte_size,
                blob.width,
                blob.height,
                self.now
            ],
        )?;
        self.tx.execute(
            "INSERT INTO refs (id, blob_hash, name, note, source_url, created_at_ms, updated_at_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)",
            params![
                ref_id.to_string(),
                blob.hash.to_hex(),
                name,
                note,
                source_url,
                self.now
            ],
        )?;
        search::refresh(self.tx, ref_id)?;
        let placed = collection_id
            .map(|collection_id| {
                canvas::place_image(self.tx, collection_id, ref_id, blob, self.now).map(|item| {
                    PlacedItem {
                        collection_id,
                        item,
                    }
                })
            })
            .transpose()?;
        let record = records::ref_record(self.tx, self.blobs, ref_id)?;
        let op = Op::SaveImage {
            ref_id,
            blob_hash: blob.hash,
            name,
            note,
            source_url,
            placed: placed.clone(),
        };
        let saved = SavedImage {
            record,
            deduplicated: inserted == 0,
            placed,
        };
        Ok((saved, op))
    }

    fn update_ref(
        &self,
        id: RefId,
        name: Option<String>,
        note: Option<Option<String>>,
        source_url: Option<Option<String>>,
    ) -> Result<(CommandOutcome, Op), CoreError> {
        let name = name.map(|name| validate::name("name", &name)).transpose()?;
        let note = note.map(validate::note);
        let source_url = source_url
            .map(|url| validate::source_url(url.as_deref()))
            .transpose()?;
        let current = records::ref_record(self.tx, self.blobs, id)?;
        let name = name.unwrap_or(current.name);
        let note = note.unwrap_or(current.note);
        let source_url = source_url.unwrap_or(current.source_url);
        self.tx.execute(
            "UPDATE refs SET name = ?2, note = ?3, source_url = ?4, updated_at_ms = ?5 WHERE id = ?1",
            params![id.to_string(), name, note, source_url, self.now],
        )?;
        search::refresh(self.tx, id)?;
        self.ref_changed(
            id,
            Op::UpdateRef {
                id,
                name,
                note,
                source_url,
            },
        )
    }

    fn touch_ref(&self, id: RefId) -> Result<(), CoreError> {
        let changed = self.tx.execute(
            "UPDATE refs SET updated_at_ms = ?2 WHERE id = ?1",
            params![id.to_string(), self.now],
        )?;
        found(changed, Entity::Ref(id))
    }

    fn touch_collection(&self, id: CollectionId) -> Result<(), CoreError> {
        let changed = self.tx.execute(
            "UPDATE collections SET updated_at_ms = ?2 WHERE id = ?1",
            params![id.to_string(), self.now],
        )?;
        found(changed, Entity::Collection(id))
    }

    fn ref_changed(&self, id: RefId, op: Op) -> Result<(CommandOutcome, Op), CoreError> {
        let record = records::ref_record(self.tx, self.blobs, id)?;
        Ok((CommandOutcome::Ref(record), op))
    }

    fn tags_changed(&self, ref_id: RefId, op: Op) -> Result<(CommandOutcome, Op), CoreError> {
        search::refresh(self.tx, ref_id)?;
        let tags = records::tags(self.tx, ref_id)?;
        Ok((CommandOutcome::Tags { ref_id, tags }, op))
    }
}

fn found(changed: usize, entity: Entity) -> Result<(), CoreError> {
    if changed == 0 {
        Err(CoreError::NotFound(entity))
    } else {
        Ok(())
    }
}
