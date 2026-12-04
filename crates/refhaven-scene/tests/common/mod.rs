#![allow(dead_code)]

use refhaven_scene::*;
use uuid::Uuid;

pub const EPS: f64 = 1e-6;

pub fn id(n: u128) -> ItemId {
    ItemId::from_uuid(Uuid::from_u128(n))
}

pub fn image(n: u128, x: f64, y: f64, w: f64, h: f64) -> CanvasItem {
    CanvasItem {
        id: id(n),
        parent: None,
        center: WorldPt::new(x, y),
        width: w,
        height: h,
        rotation: Radians::ZERO,
        z: key_after(None).unwrap(),
        kind: CanvasItemKind::Image {
            ref_id: RefId::from_uuid(Uuid::from_u128(n)),
            crop: None,
            flip_x: false,
            flip_y: false,
            grayscale: false,
            opacity: 1.0,
        },
    }
}

pub fn note(n: u128, x: f64, y: f64, w: f64, h: f64, text: &str) -> CanvasItem {
    CanvasItem {
        kind: CanvasItemKind::Note {
            text: text.to_owned(),
            color: NoteColor::Sand,
        },
        ..image(n, x, y, w, h)
    }
}

/// A store holding `items`, stacked in the order given, with a 1000 by 800 viewport at 100%
/// whose top-left is the world origin.
pub fn store_with(items: Vec<CanvasItem>) -> SceneStore {
    let mut store = SceneStore::new();
    store.set_viewport((1000.0, 800.0));
    let keys = n_keys_between(None, None, items.len()).unwrap();
    let items = items
        .into_iter()
        .zip(keys)
        .map(|(item, z)| CanvasItem { z, ..item })
        .collect();
    assert!(store.load_items(items).is_empty());
    store.take_dirty();
    store
}

pub fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < EPS
}

pub fn assert_pt(actual: WorldPt, expected: WorldPt) {
    assert!(
        close(actual.x, expected.x) && close(actual.y, expected.y),
        "{actual:?} != {expected:?}"
    );
}

pub fn center(store: &SceneStore, n: u128) -> WorldPt {
    store.item(id(n)).unwrap().center
}

pub fn ids(ns: &[u128]) -> std::collections::BTreeSet<ItemId> {
    ns.iter().map(|&n| id(n)).collect()
}

/// The ids of drawn items from the bottom of the stack to the top.
pub fn stack(store: &SceneStore) -> Vec<ItemId> {
    store.draw_order().into_iter().map(|item| item.id).collect()
}

pub fn upserted(delta: &SceneDelta) -> Vec<ItemId> {
    delta
        .mutations
        .iter()
        .filter_map(|m| match m {
            SceneMutation::Upsert(item) => Some(item.id),
            SceneMutation::Remove(_) => None,
        })
        .collect()
}

pub fn removed(delta: &SceneDelta) -> Vec<ItemId> {
    delta
        .mutations
        .iter()
        .filter_map(|m| match m {
            SceneMutation::Remove(id) => Some(*id),
            SceneMutation::Upsert(_) => None,
        })
        .collect()
}

/// Applies a delta to a map that stands in for the database, as storage would.
pub fn persist(db: &mut std::collections::BTreeMap<ItemId, CanvasItem>, delta: &SceneDelta) {
    for mutation in &delta.mutations {
        match mutation {
            SceneMutation::Upsert(item) => {
                if let Some(parent) = item.parent {
                    assert!(db.contains_key(&parent), "member saved before its group");
                }
                db.insert(item.id, item.clone());
            }
            SceneMutation::Remove(id) => {
                db.remove(id);
                assert!(
                    db.values().all(|item| item.parent != Some(*id)),
                    "group removed while a member still names it"
                );
            }
        }
    }
}
