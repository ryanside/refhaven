mod common;

use std::collections::BTreeMap;
use std::f64::consts::FRAC_PI_2;

use common::*;
use refhaven_scene::*;

fn three() -> SceneStore {
    store_with(vec![
        image(1, 0.0, 0.0, 100.0, 100.0),
        image(2, 300.0, 0.0, 100.0, 50.0),
        note(3, 0.0, 300.0, 200.0, 100.0, "hello"),
    ])
}

fn group_id(store: &SceneStore) -> Option<ItemId> {
    store
        .items()
        .values()
        .find(|item| item.is_group())
        .map(|item| item.id)
}

#[test]
fn undo_and_redo_restore_exact_snapshots_and_keep_storage_in_sync() {
    let mut store = three();
    let mut db: BTreeMap<ItemId, CanvasItem> = store.items().clone();
    let start = store.items().clone();

    store.select([id(1), id(2)]);
    let moved = store.move_selected(WorldPt::new(10.0, -5.0));
    assert_eq!(upserted(&moved), vec![id(1), id(2)]);
    persist(&mut db, &moved);
    store.select([id(2)]);
    persist(&mut db, &store.rotate_selected(Radians(0.5)));
    persist(&mut db, &store.remove_selected());
    store.select([id(3)]);
    persist(&mut db, &store.set_note_color(NoteColor::Sky));
    assert_eq!(&db, store.items());
    let end = store.items().clone();

    for _ in 0..4 {
        persist(&mut db, &store.undo());
        assert_eq!(&db, store.items());
    }
    assert_eq!(store.items(), &start, "undo restores exact snapshots");
    assert!(!store.can_undo());
    assert!(store.undo().is_empty());

    for _ in 0..4 {
        persist(&mut db, &store.redo());
        assert_eq!(&db, store.items());
    }
    assert_eq!(store.items(), &end);
    assert!(!store.can_redo());
}

#[test]
fn an_edit_after_undo_drops_redo_and_history_is_bounded() {
    let mut store = three();
    store.select([id(1)]);
    store.move_selected(WorldPt::new(1.0, 0.0));
    store.undo();
    assert!(store.can_redo());
    store.move_selected(WorldPt::new(0.0, 1.0));
    assert!(!store.can_redo());

    let mut bounded = SceneStore::with_history_limit(3);
    bounded.load_items(vec![image(1, 0.0, 0.0, 100.0, 100.0)]);
    bounded.select([id(1)]);
    for _ in 0..5 {
        bounded.move_selected(WorldPt::new(1.0, 0.0));
    }
    let mut undone = 0;
    while !bounded.undo().is_empty() {
        undone += 1;
    }
    assert_eq!(undone, 3);
    assert!(close(center(&bounded, 1).x, 2.0));
}

#[test]
fn an_edit_that_changes_nothing_records_nothing() {
    let mut store = three();
    assert!(
        store.move_selected(WorldPt::new(5.0, 5.0)).is_empty(),
        "nothing selected"
    );
    store.select([id(1)]);
    assert!(store.move_selected(WorldPt::new(0.0, 0.0)).is_empty());
    assert!(store.toggle_grayscale_selected().mutations.len() == 1);
    store.select([id(3)]);
    assert!(
        store.flip_selected(FlipAxis::Horizontal).is_empty(),
        "notes do not flip"
    );
    store.undo();
    assert!(!store.can_undo(), "only the grayscale toggle was recorded");
}

#[test]
fn adding_stacks_on_top_selects_and_undoes() {
    let mut store = three();
    let mut added = image(7, 900.0, 900.0, 40.0, 40.0);
    added.z = "garbage".into();
    added.parent = Some(id(1));
    let delta = store.add_items(vec![added, image(8, 950.0, 900.0, 40.0, 40.0)]);
    assert_eq!(upserted(&delta), vec![id(7), id(8)]);
    assert_eq!(&stack(&store)[3..], &[id(7), id(8)]);
    assert_eq!(store.selection(), &ids(&[7, 8]));
    assert_eq!(store.item(id(7)).unwrap().parent, None);

    assert_eq!(removed(&store.undo()), vec![id(7), id(8)]);
    assert_eq!(store.items().len(), 3);
    assert!(store.selection().is_empty());
}

#[test]
fn selecting_a_member_selects_its_whole_group() {
    let mut store = three();
    store.select([id(1), id(2)]);
    store.group_selected();
    let group = group_id(&store).unwrap();

    store.select([id(1)]);
    assert_eq!(store.selection(), &ids(&[1, 2]));
    store.select([group]);
    assert_eq!(
        store.selection(),
        &ids(&[1, 2]),
        "the group itself is never selected"
    );
    store.select_all();
    assert_eq!(store.selection(), &ids(&[1, 2, 3]));
}

#[test]
fn grouping_persists_the_group_before_its_members_and_undoes_cleanly() {
    let mut store = three();
    let mut db = store.items().clone();
    store.select([id(1), id(2)]);
    let delta = store.group_selected();
    let group = group_id(&store).unwrap();
    assert!(matches!(&delta.mutations[0], SceneMutation::Upsert(item) if item.id == group));
    persist(&mut db, &delta);
    assert_eq!(&db, store.items());

    let g = store.item(group).unwrap();
    assert_eq!(store.item(id(1)).unwrap().parent, Some(group));
    let around = WorldRect::from_corners(WorldPt::new(-50.0, -50.0), WorldPt::new(350.0, 50.0));
    assert_pt(g.center, around.center());
    assert!(close(g.width, around.width()) && close(g.height, around.height()));

    // Grouping one whole group again changes nothing, and neither does a single item.
    assert!(store.group_selected().is_empty());
    store.select([id(3)]);
    assert!(store.group_selected().is_empty());

    let undone = store.undo();
    assert_eq!(
        undone.mutations.last(),
        Some(&SceneMutation::Remove(group)),
        "the group goes last"
    );
    persist(&mut db, &undone);
    assert_eq!(&db, store.items());
    assert!(group_id(&store).is_none());
    assert_eq!(store.item(id(1)).unwrap().parent, None);
}

#[test]
fn moving_a_member_moves_the_group_and_refits_its_box() {
    let mut store = three();
    store.select([id(1), id(2)]);
    store.group_selected();
    let group = group_id(&store).unwrap();
    let before = store.item(group).unwrap().center;

    store.select([id(2)]);
    let delta = store.move_selected(WorldPt::new(100.0, 100.0));
    assert!(
        close(center(&store, 1).x, 100.0),
        "the click on a member moved the whole group"
    );
    assert!(upserted(&delta).contains(&group));
    assert_pt(
        store.item(group).unwrap().center,
        WorldPt::new(before.x + 100.0, before.y + 100.0),
    );
}

#[test]
fn ungrouping_and_deleting_dissolve_groups() {
    let mut store = three();
    let mut db = store.items().clone();
    store.select([id(1), id(2)]);
    persist(&mut db, &store.group_selected());
    let group = group_id(&store).unwrap();

    let delta = store.ungroup_selected();
    persist(&mut db, &delta);
    assert_eq!(removed(&delta), vec![group]);
    assert!(store.items().values().all(|item| item.parent.is_none()));
    assert_eq!(store.selection(), &ids(&[1, 2]), "members stay selected");
    persist(&mut db, &store.undo());
    assert_eq!(store.item(id(1)).unwrap().parent, Some(group));

    store.select([id(1)]);
    let delta = store.remove_selected();
    persist(&mut db, &delta);
    assert_eq!(removed(&delta), vec![id(1), id(2), group]);
    assert_eq!(store.items().len(), 1);
    persist(&mut db, &store.undo());
    assert_eq!(&db, store.items());
    assert_eq!(store.items().len(), 4);
}

#[test]
fn regrouping_takes_items_out_of_their_old_group() {
    let mut store = three();
    store.select([id(1), id(2)]);
    store.group_selected();
    let old = group_id(&store).unwrap();
    store.select([id(1), id(3)]);
    assert_eq!(store.selection(), &ids(&[1, 2, 3]));
    store.group_selected();
    let groups: Vec<&CanvasItem> = store
        .items()
        .values()
        .filter(|item| item.is_group())
        .collect();
    assert_eq!(
        groups.len(),
        1,
        "the old group lost its members and dissolved"
    );
    assert_ne!(groups[0].id, old);
    store.undo();
    assert_eq!(group_id(&store), Some(old));
    assert_eq!(store.item(id(3)).unwrap().parent, None);
}

#[test]
fn five_hundred_restacks_never_collide() {
    let items: Vec<CanvasItem> = (1..=5)
        .map(|n| image(n, n as f64 * 10.0, 0.0, 100.0, 100.0))
        .collect();
    let mut store = store_with(items);
    let mut expected: Vec<ItemId> = (1..=5).map(id).collect();
    for step in 0..500_u128 {
        let target = id(step * 7 % 5 + 1);
        store.select([target]);
        expected.retain(|i| *i != target);
        if step % 2 == 0 {
            store.bring_selected_to_front();
            expected.push(target);
        } else {
            store.send_selected_to_back();
            expected.insert(0, target);
        }
        assert_eq!(stack(&store), expected, "step {step}");
        let mut keys: Vec<&str> = store.items().values().map(|item| item.z.as_str()).collect();
        keys.sort();
        keys.dedup();
        assert_eq!(keys.len(), 5, "step {step}");
    }
    let longest = store
        .items()
        .values()
        .map(|item| item.z.len())
        .max()
        .unwrap();
    assert!(longest <= 4, "keys stay short, longest is {longest}");
}

#[test]
fn restacking_several_keeps_their_order_and_skips_when_already_there() {
    let items: Vec<CanvasItem> = (1..=6).map(|n| image(n, 0.0, 0.0, 10.0, 10.0)).collect();
    let mut store = store_with(items);
    store.select([id(2), id(4)]);
    let delta = store.bring_selected_to_front();
    assert_eq!(
        upserted(&delta),
        vec![id(2), id(4)],
        "only z of the selection is written"
    );
    assert_eq!(stack(&store), [1, 3, 5, 6, 2, 4].map(id).to_vec());
    assert!(store.bring_selected_to_front().is_empty());
    store.send_selected_to_back();
    assert_eq!(stack(&store), [2, 4, 1, 3, 5, 6].map(id).to_vec());
    store.undo();
    store.undo();
    assert_eq!(stack(&store), (1..=6).map(id).collect::<Vec<_>>());
}

#[test]
fn image_toggles_and_note_edits() {
    let mut store = three();
    store.select([id(1), id(2), id(3)]);
    store.toggle_grayscale_selected();
    store.flip_selected(FlipAxis::Vertical);
    for n in [1, 2] {
        let CanvasItemKind::Image {
            grayscale,
            flip_y,
            flip_x,
            ..
        } = store.item(id(n)).unwrap().kind
        else {
            panic!("image");
        };
        assert!(grayscale && flip_y && !flip_x);
    }
    store.select([id(1)]);
    store.toggle_grayscale_selected();
    let gray = |store: &SceneStore, n| {
        matches!(
            store.item(id(n)).unwrap().kind,
            CanvasItemKind::Image {
                grayscale: true,
                ..
            }
        )
    };
    assert!(!gray(&store, 1) && gray(&store, 2));

    let delta = store.set_note_text(id(3), "changed".into());
    assert_eq!(upserted(&delta), vec![id(3)]);
    assert!(
        matches!(&store.item(id(3)).unwrap().kind, CanvasItemKind::Note { text, .. } if text == "changed")
    );
    store.undo();
    assert!(
        matches!(&store.item(id(3)).unwrap().kind, CanvasItemKind::Note { text, .. } if text == "hello")
    );
}

#[test]
fn rotate_and_resize_the_selection_about_its_frame() {
    let mut store = three();
    store.select([id(1), id(2)]);
    store.rotate_selected(Radians(FRAC_PI_2));
    // The frame around both spans x -50..350, so its center is (150, 0).
    assert_pt(center(&store, 1), WorldPt::new(150.0, -150.0));
    assert_pt(center(&store, 2), WorldPt::new(150.0, 150.0));
    assert!(close(store.item(id(1)).unwrap().rotation.0, FRAC_PI_2));
    store.undo();

    let frame = store.selection_frame().unwrap();
    store.resize_selected(ResizeHandle::Se, WorldPt::new(750.0, 150.0), false);
    // Several items always keep their shapes: twice as wide means twice as tall.
    let item = store.item(id(1)).unwrap();
    assert!(close(item.width, 200.0) && close(item.height, 200.0));
    let after = store.selection_frame().unwrap();
    assert_pt(
        WorldPt::new(
            after.center.x - after.width / 2.0,
            after.center.y - after.height / 2.0,
        ),
        WorldPt::new(
            frame.center.x - frame.width / 2.0,
            frame.center.y - frame.height / 2.0,
        ),
    );
}

#[test]
fn arranging_the_selection_removes_overlaps_in_one_undo_step() {
    let items: Vec<CanvasItem> = (1..=5)
        .map(|n| image(n, n as f64 * 5.0, 0.0, 100.0, 80.0))
        .collect();
    let mut store = store_with(items);
    store.select_all();
    let start = store.items().clone();
    let top_left = store.bounds().unwrap().min;
    for mode in [ArrangeMode::Optimal, ArrangeMode::Grid] {
        store.arrange_selected(mode);
        let rects: Vec<WorldRect> = store.draw_order().into_iter().map(item_aabb).collect();
        for (i, a) in rects.iter().enumerate() {
            for b in &rects[i + 1..] {
                assert!(
                    a.intersection(b)
                        .is_none_or(|r| r.width() < EPS || r.height() < EPS),
                    "{mode:?}"
                );
            }
        }
        assert_pt(store.bounds().unwrap().min, top_left);
        store.undo();
        assert_eq!(store.items(), &start);
    }
}

#[test]
fn loading_repairs_broken_keys_parents_and_lone_groups() {
    let mut a = image(1, 0.0, 0.0, 10.0, 10.0);
    a.z = "a5".into();
    let mut b = image(2, 0.0, 0.0, 10.0, 10.0);
    b.z = "not a key!".into();
    b.parent = Some(id(99));
    let lone_group = CanvasItem {
        kind: CanvasItemKind::Group { label: None },
        ..image(50, 0.0, 0.0, 10.0, 10.0)
    };
    let mut c = image(3, 0.0, 0.0, 10.0, 10.0);
    c.parent = Some(id(50));

    let mut store = SceneStore::new();
    let delta = store.load_items(vec![a, b, lone_group, c]);
    assert_eq!(removed(&delta), vec![id(50)]);
    assert_eq!(upserted(&delta), vec![id(2), id(3)]);
    assert!(
        store
            .items()
            .values()
            .all(|item| item.parent.is_none() && order::is_valid_key(&item.z))
    );
    assert_eq!(
        stack(&store).last(),
        Some(&id(2)),
        "a repaired key lands on top"
    );
    assert!(!store.can_undo(), "loading is not an edit");
}

#[test]
fn visible_items_cull_by_turned_bounds_in_draw_order() {
    let mut turned = image(2, -60.0, 400.0, 200.0, 20.0);
    turned.rotation = Radians(FRAC_PI_2 / 2.0);
    let mut store = store_with(vec![
        image(1, 500.0, 400.0, 100.0, 100.0),
        turned,
        image(3, 1500.0, 400.0, 100.0, 100.0),
        image(4, 1080.0, 400.0, 100.0, 100.0),
    ]);
    // The viewport shows x 0..1000. Image 2 reaches in only by its turned corner, and image 4
    // lies within the 40 px margin.
    let shown: Vec<ItemId> = store
        .visible_items(0.0)
        .into_iter()
        .map(|item| item.id)
        .collect();
    assert_eq!(shown, vec![id(1), id(2)]);
    let with_margin: Vec<ItemId> = store
        .visible_items(40.0)
        .into_iter()
        .map(|item| item.id)
        .collect();
    assert_eq!(with_margin, vec![id(1), id(2), id(4)]);
    store.set_camera(Camera {
        origin: WorldPt::new(0.0, 0.0),
        zoom: 0.5,
    });
    assert_eq!(store.visible_items(0.0).len(), 4);
}

#[test]
fn sending_several_to_back_just_above_the_smallest_key_keeps_every_key_valid() {
    let mut lowest = image(1, 0.0, 0.0, 100.0, 100.0);
    lowest.z = "A00000000000000000000000001".into();
    let mut middle = image(2, 200.0, 0.0, 100.0, 100.0);
    middle.z = "a0".into();
    let mut top = note(3, 400.0, 0.0, 100.0, 100.0, "top");
    top.z = "a1".into();
    let mut store = SceneStore::new();
    store.load_items(vec![lowest, middle, top]);
    let mut db: BTreeMap<ItemId, CanvasItem> = store.items().clone();

    store.select([id(2), id(3)]);
    let delta = store.send_selected_to_back();
    persist(&mut db, &delta);

    assert_eq!(stack(&store), vec![id(2), id(3), id(1)]);
    assert!(
        store
            .items()
            .values()
            .all(|item| order::is_valid_key(&item.z)),
        "every key stays valid: {:?}",
        store.items().values().map(|i| &i.z).collect::<Vec<_>>()
    );
    assert_eq!(&db, store.items());
    store.undo();
    assert_eq!(stack(&store), vec![id(1), id(2), id(3)]);
}
