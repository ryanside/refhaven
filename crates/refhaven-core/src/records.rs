use std::collections::HashMap;
use std::path::PathBuf;

use refhaven_scene::{Camera, CanvasItem, CollectionId, RefId, WorldPt};
use rusqlite::{Connection, OptionalExtension, Row};

use crate::blob::{BlobInfo, BlobStore};
use crate::{CoreError, Entity, db};

#[derive(Debug, Clone, PartialEq)]
pub struct RefRecord {
    pub id: RefId,
    pub blob: BlobInfo,
    pub blob_path: PathBuf,
    pub name: String,
    pub note: Option<String>,
    pub source_url: Option<String>,
    pub created_at_ms: i64,
    pub updated_at_ms: i64,
    pub deleted_at_ms: Option<i64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RefDetail {
    pub record: RefRecord,
    pub tags: Vec<String>,
    pub collections: Vec<CollectionRecord>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CollectionRecord {
    pub id: CollectionId,
    pub name: String,
    pub camera: Camera,
    pub created_at_ms: i64,
    pub updated_at_ms: i64,
}

/// Everything a board needs to draw: its collection and saved camera, its live items in
/// paint order, and the refs those items show.
#[derive(Debug, Clone, PartialEq)]
pub struct CanvasSnapshot {
    pub collection: CollectionRecord,
    pub items: Vec<CanvasItem>,
    pub refs: HashMap<RefId, RefRecord>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RefFilter {
    pub collection_id: Option<CollectionId>,
    pub tag: Option<String>,
    pub query: Option<String>,
    pub include_trashed: bool,
}

pub(crate) const REF_SELECT: &str =
    "SELECT r.id, r.name, r.note, r.source_url, r.created_at_ms, r.updated_at_ms, r.deleted_at_ms,
        b.hash, b.mime, b.byte_size, b.width, b.height
    FROM refs r JOIN blobs b ON b.hash = r.blob_hash";

pub(crate) const COLLECTION_SELECT: &str =
    "SELECT c.id, c.name, c.camera_x, c.camera_y, c.camera_zoom, c.created_at_ms, c.updated_at_ms
    FROM collections c";

pub(crate) fn ref_from_row(row: &Row<'_>, blobs: &BlobStore) -> rusqlite::Result<RefRecord> {
    let hash = db::parse(row, 7)?;
    Ok(RefRecord {
        id: db::parse(row, 0)?,
        name: row.get(1)?,
        note: row.get(2)?,
        source_url: row.get(3)?,
        created_at_ms: row.get(4)?,
        updated_at_ms: row.get(5)?,
        deleted_at_ms: row.get(6)?,
        blob: BlobInfo {
            hash,
            mime: db::parse(row, 8)?,
            byte_size: row.get(9)?,
            width: row.get(10)?,
            height: row.get(11)?,
        },
        blob_path: blobs.blob_path(hash),
    })
}

pub(crate) fn collection_from_row(row: &Row<'_>) -> rusqlite::Result<CollectionRecord> {
    Ok(CollectionRecord {
        id: db::parse(row, 0)?,
        name: row.get(1)?,
        camera: Camera {
            origin: WorldPt::new(row.get(2)?, row.get(3)?),
            zoom: row.get(4)?,
        },
        created_at_ms: row.get(5)?,
        updated_at_ms: row.get(6)?,
    })
}

pub(crate) fn ref_record(
    conn: &Connection,
    blobs: &BlobStore,
    id: RefId,
) -> Result<RefRecord, CoreError> {
    conn.prepare_cached(&format!("{REF_SELECT} WHERE r.id = ?1"))?
        .query_row([id.to_string()], |row| ref_from_row(row, blobs))
        .optional()?
        .ok_or(CoreError::NotFound(Entity::Ref(id)))
}

pub(crate) fn collection(
    conn: &Connection,
    id: CollectionId,
) -> Result<CollectionRecord, CoreError> {
    conn.prepare_cached(&format!("{COLLECTION_SELECT} WHERE c.id = ?1"))?
        .query_row([id.to_string()], collection_from_row)
        .optional()?
        .ok_or(CoreError::NotFound(Entity::Collection(id)))
}

pub(crate) fn tags(conn: &Connection, ref_id: RefId) -> Result<Vec<String>, CoreError> {
    let mut stmt = conn.prepare_cached("SELECT name FROM tags WHERE ref_id = ?1 ORDER BY name")?;
    let tags = stmt
        .query_map([ref_id.to_string()], |row| row.get(0))?
        .collect::<Result<_, _>>()?;
    Ok(tags)
}
