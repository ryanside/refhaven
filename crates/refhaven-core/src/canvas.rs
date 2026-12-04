//! Canvas item storage. Every write here keeps `collection_refs` equal to the set of refs
//! that have an image item on the collection's canvas.

use refhaven_scene::{
    CanvasItem, CanvasItemKind, CollectionId, ItemId, PLACED_EDGE, PLACEMENT_GAP, Radians, RefId,
    Size, WorldPt, WorldRect, fit_size, item_aabb, key_after, place_beside_layout,
};
use rusqlite::{Connection, OptionalExtension, Row, params};

use crate::blob::BlobInfo;
use crate::error::invalid;
use crate::{CoreError, Entity, db, validate};

/// Items in paint order, leaving out images whose ref is in the trash.
pub(crate) fn live_items(
    conn: &Connection,
    collection_id: CollectionId,
) -> Result<Vec<CanvasItem>, CoreError> {
    let mut stmt = conn.prepare_cached(
        "SELECT ci.id, ci.parent_id, ci.x, ci.y, ci.width, ci.height, ci.rotation, ci.z, ci.payload_json
         FROM canvas_items ci LEFT JOIN refs r ON r.id = ci.ref_id
         WHERE ci.collection_id = ?1 AND r.deleted_at_ms IS NULL
         ORDER BY ci.z, ci.id",
    )?;
    let items = stmt
        .query_map([collection_id.to_string()], item_from_row)?
        .collect::<Result<_, _>>()?;
    Ok(items)
}

pub(crate) fn upsert(
    tx: &Connection,
    collection_id: CollectionId,
    item: &CanvasItem,
    now: i64,
) -> Result<(), CoreError> {
    validate::canvas_item(item)?;
    let previous = owner(tx, item.id)?;
    if let Some((owner, _)) = previous
        && owner != collection_id
    {
        return Err(invalid("canvas item", "belongs to another collection"));
    }
    let ref_id = image_ref(&item.kind);
    if let Some(ref_id) = ref_id {
        let exists: bool = tx.query_row(
            "SELECT EXISTS (SELECT 1 FROM refs WHERE id = ?1)",
            [ref_id.to_string()],
            |row| row.get(0),
        )?;
        if !exists {
            return Err(CoreError::NotFound(Entity::Ref(ref_id)));
        }
    }
    tx.execute(
        "INSERT INTO canvas_items
            (id, collection_id, parent_id, item_kind, ref_id, x, y, width, height, rotation, z, payload_json, updated_at_ms)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)
         ON CONFLICT (id) DO UPDATE SET
            parent_id = excluded.parent_id,
            item_kind = excluded.item_kind,
            ref_id = excluded.ref_id,
            x = excluded.x,
            y = excluded.y,
            width = excluded.width,
            height = excluded.height,
            rotation = excluded.rotation,
            z = excluded.z,
            payload_json = excluded.payload_json,
            updated_at_ms = excluded.updated_at_ms",
        params![
            item.id.to_string(),
            collection_id.to_string(),
            item.parent.map(|parent| parent.to_string()),
            kind_name(&item.kind),
            ref_id.map(|ref_id| ref_id.to_string()),
            item.center.x,
            item.center.y,
            item.width,
            item.height,
            item.rotation.0,
            item.z,
            serde_json::to_string(&item.kind)?,
            now,
        ],
    )?;
    let previous_ref = previous.and_then(|(_, previous_ref)| previous_ref);
    if let Some(previous_ref) = previous_ref.filter(|&previous_ref| Some(previous_ref) != ref_id) {
        sync_membership(tx, collection_id, previous_ref, now)?;
    }
    if let Some(ref_id) = ref_id {
        sync_membership(tx, collection_id, ref_id, now)?;
    }
    Ok(())
}

/// Removing an item that is not on this canvas changes nothing.
pub(crate) fn remove(
    tx: &Connection,
    collection_id: CollectionId,
    id: ItemId,
    now: i64,
) -> Result<(), CoreError> {
    let removed: Option<Option<RefId>> = tx
        .query_row(
            "DELETE FROM canvas_items WHERE id = ?1 AND collection_id = ?2 RETURNING ref_id",
            [id.to_string(), collection_id.to_string()],
            |row| db::parse_opt(row, 0),
        )
        .optional()?;
    if let Some(ref_id) = removed.flatten() {
        sync_membership(tx, collection_id, ref_id, now)?;
    }
    Ok(())
}

/// Puts a new image item for `ref_id` beside the canvas's live items, above every item.
pub(crate) fn place_image(
    tx: &Connection,
    collection_id: CollectionId,
    ref_id: RefId,
    blob: BlobInfo,
    now: i64,
) -> Result<CanvasItem, CoreError> {
    let live = live_items(tx, collection_id)?;
    let board = WorldRect::union_all(live.iter().filter(|item| !item.is_group()).map(item_aabb));
    let natural = Size::new(f64::from(blob.width), f64::from(blob.height));
    let size = fit_size(natural, PLACED_EDGE);
    let center = place_beside_layout(board, &[size], PLACEMENT_GAP)[0];
    let top_z: Option<String> = tx.query_row(
        "SELECT max(z) FROM canvas_items WHERE collection_id = ?1",
        [collection_id.to_string()],
        |row| row.get(0),
    )?;
    let z = key_after(top_z.as_deref()).map_err(|error| CoreError::Parse(error.to_string()))?;
    let item = CanvasItem {
        id: ItemId::new(),
        parent: None,
        center,
        width: size.width,
        height: size.height,
        rotation: Radians::ZERO,
        z,
        kind: CanvasItemKind::Image {
            ref_id,
            crop: None,
            flip_x: false,
            flip_y: false,
            grayscale: false,
            opacity: 1.0,
        },
    };
    upsert(tx, collection_id, &item, now)?;
    Ok(item)
}

fn owner(tx: &Connection, id: ItemId) -> Result<Option<(CollectionId, Option<RefId>)>, CoreError> {
    let owner = tx
        .query_row(
            "SELECT collection_id, ref_id FROM canvas_items WHERE id = ?1",
            [id.to_string()],
            |row| Ok((db::parse(row, 0)?, db::parse_opt(row, 1)?)),
        )
        .optional()?;
    Ok(owner)
}

fn sync_membership(
    tx: &Connection,
    collection_id: CollectionId,
    ref_id: RefId,
    now: i64,
) -> Result<(), CoreError> {
    let (collection_id, ref_id) = (collection_id.to_string(), ref_id.to_string());
    let on_canvas: bool = tx.query_row(
        "SELECT EXISTS (SELECT 1 FROM canvas_items WHERE collection_id = ?1 AND ref_id = ?2)",
        [&collection_id, &ref_id],
        |row| row.get(0),
    )?;
    if on_canvas {
        tx.execute(
            "INSERT OR IGNORE INTO collection_refs (collection_id, ref_id, added_at_ms) VALUES (?1, ?2, ?3)",
            params![collection_id, ref_id, now],
        )?;
    } else {
        tx.execute(
            "DELETE FROM collection_refs WHERE collection_id = ?1 AND ref_id = ?2",
            [&collection_id, &ref_id],
        )?;
    }
    Ok(())
}

fn item_from_row(row: &Row<'_>) -> rusqlite::Result<CanvasItem> {
    Ok(CanvasItem {
        id: db::parse(row, 0)?,
        parent: db::parse_opt(row, 1)?,
        center: WorldPt::new(row.get(2)?, row.get(3)?),
        width: row.get(4)?,
        height: row.get(5)?,
        rotation: Radians(row.get(6)?),
        z: row.get(7)?,
        kind: db::json(row, 8)?,
    })
}

const fn image_ref(kind: &CanvasItemKind) -> Option<RefId> {
    match kind {
        CanvasItemKind::Image { ref_id, .. } => Some(*ref_id),
        CanvasItemKind::Note { .. } | CanvasItemKind::Group { .. } => None,
    }
}

const fn kind_name(kind: &CanvasItemKind) -> &'static str {
    match kind {
        CanvasItemKind::Image { .. } => "image",
        CanvasItemKind::Note { .. } => "note",
        CanvasItemKind::Group { .. } => "group",
    }
}
