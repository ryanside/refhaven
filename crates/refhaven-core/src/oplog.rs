use refhaven_scene::{BlobHash, Camera, CollectionId, RefId};
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::command::{CanvasOp, PlacedItem};
use crate::{CoreError, db};

/// The effect of one applied command, with every generated id and value resolved, so a
/// replica can replay it without the original inputs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Op {
    SaveImage {
        ref_id: RefId,
        blob_hash: BlobHash,
        name: String,
        note: Option<String>,
        source_url: Option<String>,
        placed: Option<PlacedItem>,
    },
    UpdateRef {
        id: RefId,
        name: String,
        note: Option<String>,
        source_url: Option<String>,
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
        id: CollectionId,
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

impl Op {
    pub const fn kind(&self) -> &'static str {
        match self {
            Self::SaveImage { .. } => "save_image",
            Self::UpdateRef { .. } => "update_ref",
            Self::AddTag { .. } => "add_tag",
            Self::RemoveTag { .. } => "remove_tag",
            Self::TrashRef { .. } => "trash_ref",
            Self::RestoreRef { .. } => "restore_ref",
            Self::CreateCollection { .. } => "create_collection",
            Self::RenameCollection { .. } => "rename_collection",
            Self::DeleteCollection { .. } => "delete_collection",
            Self::SaveCamera { .. } => "save_camera",
            Self::ApplyCanvas { .. } => "apply_canvas",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct OpRecord {
    pub seq: i64,
    pub op_id: Uuid,
    pub lamport: i64,
    pub created_at_ms: i64,
    pub op: Op,
}

/// Appends `op` one Lamport tick past the highest clock in the log.
pub(crate) fn append(tx: &Connection, op: &Op, now: i64) -> Result<(), CoreError> {
    tx.execute(
        "INSERT INTO ops (op_id, lamport, created_at_ms, kind, payload_json)
         VALUES (?1, (SELECT coalesce(max(lamport), 0) + 1 FROM ops), ?2, ?3, ?4)",
        params![
            Uuid::now_v7().to_string(),
            now,
            op.kind(),
            serde_json::to_string(op)?
        ],
    )?;
    Ok(())
}

pub(crate) fn after(
    conn: &Connection,
    after_seq: i64,
    limit: usize,
) -> Result<Vec<OpRecord>, CoreError> {
    let mut stmt = conn.prepare_cached(
        "SELECT seq, op_id, lamport, created_at_ms, payload_json FROM ops
         WHERE seq > ?1 ORDER BY seq LIMIT ?2",
    )?;
    let ops = stmt
        .query_map(
            params![after_seq, i64::try_from(limit).unwrap_or(i64::MAX)],
            |row| {
                Ok(OpRecord {
                    seq: row.get(0)?,
                    op_id: db::parse(row, 1)?,
                    lamport: row.get(2)?,
                    created_at_ms: row.get(3)?,
                    op: db::json(row, 4)?,
                })
            },
        )?
        .collect::<Result<_, _>>()?;
    Ok(ops)
}
