//! The JSON shapes the CLI's `--json` output and the MCP server share.

use std::path::PathBuf;

use refhaven_core::{
    Camera, CanvasItem, CollectionId, CollectionRecord, PlacedItem, PurImportReport, RefDetail,
    RefId, RefRecord,
};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct CollectionView {
    pub id: CollectionId,
    pub name: String,
    pub camera: Camera,
    pub created_at_ms: i64,
    pub updated_at_ms: i64,
}

impl From<CollectionRecord> for CollectionView {
    fn from(record: CollectionRecord) -> Self {
        Self {
            id: record.id,
            name: record.name,
            camera: record.camera,
            created_at_ms: record.created_at_ms,
            updated_at_ms: record.updated_at_ms,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct RefView {
    pub id: RefId,
    pub name: String,
    pub note: Option<String>,
    pub source_url: Option<String>,
    pub mime: &'static str,
    pub width: u32,
    pub height: u32,
    pub byte_size: u32,
    pub sha256: String,
    pub blob_path: PathBuf,
    pub trashed: bool,
    pub created_at_ms: i64,
    pub updated_at_ms: i64,
    pub deleted_at_ms: Option<i64>,
}

impl From<RefRecord> for RefView {
    fn from(record: RefRecord) -> Self {
        Self {
            id: record.id,
            name: record.name,
            note: record.note,
            source_url: record.source_url,
            mime: record.blob.mime.as_str(),
            width: record.blob.width,
            height: record.blob.height,
            byte_size: record.blob.byte_size,
            sha256: record.blob.hash.to_hex(),
            blob_path: record.blob_path,
            trashed: record.deleted_at_ms.is_some(),
            created_at_ms: record.created_at_ms,
            updated_at_ms: record.updated_at_ms,
            deleted_at_ms: record.deleted_at_ms,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct CollectionName {
    pub id: CollectionId,
    pub name: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct RefDetailView {
    #[serde(flatten)]
    pub record: RefView,
    pub tags: Vec<String>,
    pub collections: Vec<CollectionName>,
}

impl From<RefDetail> for RefDetailView {
    fn from(detail: RefDetail) -> Self {
        Self {
            record: detail.record.into(),
            tags: detail.tags,
            collections: detail
                .collections
                .into_iter()
                .map(|collection| CollectionName {
                    id: collection.id,
                    name: collection.name,
                })
                .collect(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct AddedImage {
    #[serde(rename = "ref")]
    pub detail: RefDetailView,
    /// True when the library already stored these exact bytes, so the new ref shares them.
    pub deduplicated: bool,
    pub placed: Option<PlacedItem>,
}

/// What a PureRef import made.
#[derive(Debug, Clone, Serialize)]
pub struct PurImportView {
    /// The new collection the board was imported into.
    pub collection: CollectionView,
    /// Image items placed on the board.
    pub images: usize,
    /// Image items that reuse the ref of an earlier item showing the same image.
    pub deduplicated: usize,
    pub notes: usize,
    /// Items, or recovered images, that could not be imported.
    pub skipped: usize,
    /// True when the file was not a readable PureRef 1.x board, so its embedded images were
    /// recovered and laid out side by side instead.
    pub used_fallback: bool,
}

impl From<PurImportReport> for PurImportView {
    fn from(report: PurImportReport) -> Self {
        Self {
            collection: report.collection.into(),
            images: report.images,
            deduplicated: report.images.saturating_sub(report.refs),
            notes: report.notes,
            skipped: report.skipped,
            used_fallback: report.used_fallback,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct TagsView {
    pub ref_id: RefId,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct BoardView {
    pub collection: CollectionView,
    /// Live items in paint order, bottom first.
    pub items: Vec<BoardItem>,
}

#[derive(Debug, Clone, Serialize)]
pub struct BoardItem {
    #[serde(flatten)]
    pub item: CanvasItem,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ref_name: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct LibrarySummary {
    pub data_dir: PathBuf,
    pub collections: usize,
    pub refs: usize,
    pub trashed_refs: usize,
}
