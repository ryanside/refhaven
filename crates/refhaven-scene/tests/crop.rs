mod common;

use std::f64::consts::FRAC_PI_2;

use common::*;
use refhaven_scene::*;

const NONE: Modifiers = Modifiers {
    shift: false,
    alt: false,
    command: false,
    space: false,
};

fn down(store: &mut SceneStore, x: f64, y: f64) -> SceneOutput {
    store.handle(SceneInput::PointerDown {
        pos: ScreenPt::new(x as f32, y as f32),
        button: PointerButton::Primary,
        modifiers: NONE,
        clicks: 1,
    })
}

fn drag_to(store: &mut SceneStore, x: f64, y: f64) -> SceneOutput {
    store.handle(SceneInput::PointerMove {
        pos: ScreenPt::new(x as f32, y as f32),
        modifiers: NONE,
    })
}

fn up(store: &mut SceneStore) -> SceneOutput {
    store.handle(SceneInput::PointerUp)
}

fn command(store: &mut SceneStore, command: Command) -> SceneOutput {
    store.handle(SceneInput::Command(command))
}

/// Drags from `from` to `to` in one gesture. The view is at 100% from the world origin, so
/// screen and world points are the same.
fn drag(store: &mut SceneStore, from: (f64, f64), to: (f64, f64)) {
    assert!(down(store, from.0, from.1).delta.is_empty());
    assert!(
        drag_to(store, to.0, to.1).delta.is_empty(),
        "a preview writes nothing"
    );
    assert!(
        up(store).delta.is_empty(),
        "a release inside crop mode writes nothing"
    );
}

fn image_with(
    n: u128,
    center: (f64, f64),
    size: (f64, f64),
    rotation: f64,
    flips: (bool, bool),
) -> CanvasItem {
    let mut item = image(n, center.0, center.1, size.0, size.1);
    item.rotation = Radians(rotation);
    if let CanvasItemKind::Image { flip_x, flip_y, .. } = &mut item.kind {
        (*flip_x, *flip_y) = flips;
    }
    item
}

/// A store with one image selected and in crop mode.
fn cropping(item: CanvasItem) -> SceneStore {
    let n = item.id;
    let mut store = store_with(vec![item]);
    store.select([n]);
    command(&mut store, Command::EnterCrop);
    assert!(matches!(store.interaction(), Interaction::Cropping { id, .. } if *id == n));
    store
}

fn crop_of(store: &SceneStore, n: u128) -> Option<NormalizedRect> {
    match store.item(id(n)).unwrap().kind {
        CanvasItemKind::Image { crop, .. } => crop,
        _ => panic!("not an image"),
    }
}

fn assert_crop(actual: Option<NormalizedRect>, expected: (f32, f32, f32, f32)) {
    let crop = actual.expect("a crop");
    let close = |a: f32, b: f32| (a - b).abs() < 1e-5;
    assert!(
        close(crop.x, expected.0)
            && close(crop.y, expected.1)
            && close(crop.w, expected.2)
            && close(crop.h, expected.3),
        "{crop:?} != {expected:?}"
    );
}

/// The box a crop gives, to within the `f32` the crop is stored in.
fn assert_box(store: &SceneStore, n: u128, center: (f64, f64), size: (f64, f64)) {
    let item = store.item(id(n)).unwrap();
    let near = |a: f64, b: f64| (a - b).abs() < 1e-4;
    assert!(
        near(item.center.x, center.0) && near(item.center.y, center.1),
        "{:?} != {center:?}",
        item.center
    );
    assert!(
        near(item.width, size.0) && near(item.height, size.1),
        "{}x{} != {size:?}",
        item.width,
        item.height
    );
}

fn assert_obb(actual: Obb, expected: Obb) {
    assert_pt(actual.center, expected.center);
    assert!(
        close(actual.width, expected.width),
        "{actual:?} != {expected:?}"
    );
    assert!(
        close(actual.height, expected.height),
        "{actual:?} != {expected:?}"
    );
    assert!(
        close(actual.rotation.0, expected.rotation.0),
        "{actual:?} != {expected:?}"
    );
}

fn uncropped(store: &SceneStore, n: u128) -> Obb {
    uncropped_world_box(store.item(id(n)).unwrap()).unwrap()
}

#[test]
fn crop_mode_needs_exactly_one_image_in_the_selection() {
    let mut store = store_with(vec![
        image(1, 100.0, 100.0, 100.0, 100.0),
        image(2, 400.0, 100.0, 100.0, 100.0),
        note(3, 100.0, 400.0, 100.0, 60.0, "note"),
    ]);
    for selection in [vec![], vec![id(3)], vec![id(1), id(2)]] {
        store.select(selection);
        command(&mut store, Command::EnterCrop);
        assert_eq!(store.interaction(), &Interaction::Idle);
    }
    store.select([id(1), id(3)]);
    command(&mut store, Command::EnterCrop);
    assert!(
        matches!(store.interaction(), Interaction::Cropping { id: cropped, .. } if *cropped == id(1))
    );
}

#[test]
fn a_corner_drag_trims_two_edges_and_leaves_the_pixels_in_place() {
    let mut store = cropping(image_with(
        1,
        (200.0, 200.0),
        (200.0, 100.0),
        0.0,
        (false, false),
    ));
    let full = uncropped(&store, 1);

    drag(&mut store, (100.0, 150.0), (150.0, 175.0));

    assert_crop(crop_of(&store, 1), (0.25, 0.25, 0.75, 0.75));
    assert_box(&store, 1, (225.0, 212.5), (150.0, 75.0));
    assert_obb(uncropped(&store, 1), full);
    assert!(matches!(
        store.interaction(),
        Interaction::Cropping { drag: None, .. }
    ));
}

#[test]
fn an_edge_drag_trims_one_edge_and_a_second_drag_keeps_the_first() {
    let mut store = cropping(image_with(
        1,
        (200.0, 200.0),
        (200.0, 100.0),
        0.0,
        (false, false),
    ));
    let full = uncropped(&store, 1);

    drag(&mut store, (300.0, 200.0), (260.0, 230.0));
    assert_crop(crop_of(&store, 1), (0.0, 0.0, 0.8, 1.0));
    assert_box(&store, 1, (180.0, 200.0), (160.0, 100.0));

    drag(&mut store, (180.0, 150.0), (180.0, 170.0));
    assert_crop(crop_of(&store, 1), (0.0, 0.2, 0.8, 0.8));
    assert_box(&store, 1, (180.0, 210.0), (160.0, 80.0));
    assert_obb(uncropped(&store, 1), full);
}

#[test]
fn a_turned_image_trims_along_its_own_axes() {
    let mut store = cropping(image_with(
        1,
        (500.0, 400.0),
        (200.0, 100.0),
        FRAC_PI_2,
        (false, false),
    ));
    let full = uncropped(&store, 1);

    // The east handle, local (100, 0), sits at world (500, 500) once turned a quarter.
    drag(&mut store, (500.0, 500.0), (480.0, 450.0));

    assert_crop(crop_of(&store, 1), (0.0, 0.0, 0.75, 1.0));
    assert_box(&store, 1, (500.0, 375.0), (150.0, 100.0));
    assert_obb(uncropped(&store, 1), full);
}

#[test]
fn a_flipped_image_trims_the_source_side_that_shows_under_the_handle() {
    let mut store = cropping(image_with(
        1,
        (200.0, 200.0),
        (200.0, 100.0),
        0.0,
        (true, false),
    ));
    let full = uncropped(&store, 1);

    drag(&mut store, (300.0, 200.0), (260.0, 200.0));

    // The right edge on screen is the source's left edge.
    assert_crop(crop_of(&store, 1), (0.2, 0.0, 0.8, 1.0));
    assert_box(&store, 1, (180.0, 200.0), (160.0, 100.0));
    assert_obb(uncropped(&store, 1), full);
}

#[test]
fn a_turned_and_flipped_image_keeps_its_pixels_in_place() {
    let mut store = cropping(image_with(
        1,
        (500.0, 400.0),
        (200.0, 100.0),
        FRAC_PI_2,
        (false, true),
    ));
    let full = uncropped(&store, 1);

    // The south handle, local (0, 50), sits at world (450, 400) once turned a quarter.
    drag(&mut store, (450.0, 400.0), (470.0, 380.0));

    assert_crop(crop_of(&store, 1), (0.0, 0.2, 1.0, 0.8));
    assert_box(&store, 1, (510.0, 400.0), (200.0, 80.0));
    assert_obb(uncropped(&store, 1), full);
}

#[test]
fn a_crop_stops_at_the_minimum_size_and_at_the_image_edges() {
    let mut store = cropping(image_with(
        1,
        (200.0, 200.0),
        (200.0, 100.0),
        0.0,
        (false, false),
    ));

    down(&mut store, 300.0, 200.0);
    drag_to(&mut store, -500.0, 200.0);
    assert_crop(crop_of(&store, 1), (0.0, 0.0, 0.12, 1.0));
    assert_box(&store, 1, (112.0, 200.0), (MIN_ITEM_SIZE, 100.0));

    drag_to(&mut store, 900.0, 200.0);
    assert_eq!(
        crop_of(&store, 1),
        None,
        "dragged back out, the whole image shows"
    );
    assert_box(&store, 1, (200.0, 200.0), (200.0, 100.0));
    up(&mut store);
}

#[test]
fn an_image_already_under_the_minimum_cannot_be_trimmed_smaller() {
    let mut store = cropping(image_with(
        1,
        (200.0, 200.0),
        (20.0, 10.0),
        0.0,
        (false, false),
    ));

    drag(&mut store, (210.0, 200.0), (150.0, 200.0));

    assert_eq!(crop_of(&store, 1), None);
    assert_box(&store, 1, (200.0, 200.0), (20.0, 10.0));
}

#[test]
fn cancel_puts_the_image_back_with_no_write_and_no_history() {
    let original = image_with(1, (200.0, 200.0), (200.0, 100.0), 0.3, (true, false));
    let mut store = cropping(original.clone());
    drag(&mut store, (300.0, 200.0), (260.0, 200.0));
    down(&mut store, 150.0, 150.0);
    drag_to(&mut store, 170.0, 160.0);

    let cancelled = command(&mut store, Command::Cancel);

    assert!(cancelled.delta.is_empty());
    assert_eq!(
        store.item(id(1)),
        Some(&CanvasItem {
            z: store.item(id(1)).unwrap().z.clone(),
            ..original
        })
    );
    assert_eq!(store.interaction(), &Interaction::Idle);
    assert!(!store.can_undo());
}

#[test]
fn commit_records_one_undoable_edit() {
    let mut store = cropping(image_with(
        1,
        (200.0, 200.0),
        (200.0, 100.0),
        0.0,
        (false, false),
    ));
    let original = store.item(id(1)).unwrap().clone();
    drag(&mut store, (300.0, 200.0), (260.0, 200.0));
    drag(&mut store, (100.0, 250.0), (120.0, 230.0));
    let cropped = store.item(id(1)).unwrap().clone();

    let committed = command(&mut store, Command::CommitCrop);
    assert_eq!(
        committed.delta.mutations,
        vec![SceneMutation::Upsert(cropped.clone())]
    );
    assert_eq!(store.interaction(), &Interaction::Idle);
    assert!(store.can_undo());

    let undone = command(&mut store, Command::Undo);
    assert_eq!(
        undone.delta.mutations,
        vec![SceneMutation::Upsert(original.clone())]
    );
    assert_eq!(store.item(id(1)), Some(&original));
    assert!(!store.can_undo());

    let redone = command(&mut store, Command::Redo);
    assert_eq!(
        redone.delta.mutations,
        vec![SceneMutation::Upsert(cropped.clone())]
    );
    assert_eq!(store.item(id(1)), Some(&cropped));
}

#[test]
fn an_unchanged_crop_commits_nothing() {
    let mut store = cropping(image(1, 200.0, 200.0, 200.0, 100.0));
    drag(&mut store, (300.0, 200.0), (260.0, 200.0));
    drag(&mut store, (260.0, 200.0), (300.0, 200.0));

    let committed = command(&mut store, Command::CommitCrop);

    assert!(committed.delta.is_empty());
    assert!(!store.can_undo());
    assert_eq!(store.interaction(), &Interaction::Idle);
}

#[test]
fn a_click_inside_the_uncropped_image_stays_in_crop_mode_and_one_outside_commits() {
    let mut store = store_with(vec![
        image(1, 200.0, 200.0, 200.0, 100.0),
        image(2, 700.0, 200.0, 100.0, 100.0),
    ]);
    store.select([id(1)]);
    command(&mut store, Command::EnterCrop);
    drag(&mut store, (300.0, 200.0), (200.0, 200.0));

    // (250, 200) is in the trimmed-off half of the image.
    let inside = down(&mut store, 250.0, 200.0);
    up(&mut store);
    assert!(inside.delta.is_empty());
    assert!(matches!(store.interaction(), Interaction::Cropping { .. }));

    let outside = down(&mut store, 700.0, 200.0);
    assert_eq!(upserted(&outside.delta), vec![id(1)]);
    assert!(store.can_undo());
    assert!(matches!(store.interaction(), Interaction::Dragging { .. }));
    assert_eq!(store.selection(), &ids(&[2]));
}

#[test]
fn committing_a_crop_refits_the_group_the_image_is_in() {
    let mut store = store_with(vec![
        image(1, 200.0, 200.0, 200.0, 100.0),
        note(2, 500.0, 200.0, 100.0, 100.0, "beside"),
    ]);
    store.select([id(1), id(2)]);
    store.group_selected();
    let group = store.item(id(1)).unwrap().parent.unwrap();
    command(&mut store, Command::EnterCrop);
    drag(&mut store, (100.0, 200.0), (200.0, 200.0));

    let committed = command(&mut store, Command::CommitCrop);

    assert_eq!(upserted(&committed.delta), vec![group, id(1)]);
    let refit = store.item(group).unwrap();
    assert_pt(refit.center, WorldPt::new(375.0, 200.0));
    assert!(close(refit.width, 350.0) && close(refit.height, 100.0));
}

#[test]
fn reset_shows_the_whole_image_about_the_same_center_and_undoes() {
    let mut store = cropping(image_with(
        1,
        (200.0, 200.0),
        (200.0, 100.0),
        0.4,
        (false, true),
    ));
    let frame = store.item(id(1)).unwrap().obb();
    let corner = hit::handle_position(frame, ResizeHandle::Nw);
    let inward = frame.to_world(WorldPt::new(-60.0, -20.0));
    drag(&mut store, (corner.x, corner.y), (inward.x, inward.y));
    assert_crop(crop_of(&store, 1), (0.2, 0.0, 0.8, 0.7));
    command(&mut store, Command::CommitCrop);
    let cropped = store.item(id(1)).unwrap().clone();

    let reset = command(&mut store, Command::ResetCrop);

    assert_eq!(upserted(&reset.delta), vec![id(1)]);
    assert_eq!(crop_of(&store, 1), None);
    assert_box(
        &store,
        1,
        (cropped.center.x, cropped.center.y),
        (200.0, 100.0),
    );
    command(&mut store, Command::Undo);
    assert_eq!(store.item(id(1)), Some(&cropped));
}

/// A 200 by 100 image at (200, 200) showing the right three quarters of its pixels.
fn cropped_image() -> CanvasItem {
    let mut item = image(1, 225.0, 200.0, 150.0, 100.0);
    if let CanvasItemKind::Image { crop, .. } = &mut item.kind {
        *crop = Some(NormalizedRect::new(0.25, 0.0, 0.75, 1.0).unwrap());
    }
    item
}

#[test]
fn a_reset_while_cropping_is_undone_by_cancel() {
    let mut store = cropping(cropped_image());
    let original = store.item(id(1)).unwrap().clone();

    let reset = command(&mut store, Command::ResetCrop);

    assert!(
        reset.delta.is_empty(),
        "a reset in crop mode writes nothing"
    );
    assert_eq!(crop_of(&store, 1), None);
    assert_box(&store, 1, (200.0, 200.0), (200.0, 100.0));
    assert!(matches!(store.interaction(), Interaction::Cropping { .. }));
    assert!(!store.can_undo());

    let cancelled = command(&mut store, Command::Cancel);

    assert!(cancelled.delta.is_empty());
    assert_eq!(store.item(id(1)), Some(&original));
    assert_eq!(store.interaction(), &Interaction::Idle);
    assert!(!store.can_undo());
}

#[test]
fn a_reset_while_cropping_commits_as_one_undoable_edit() {
    let mut store = cropping(cropped_image());
    let original = store.item(id(1)).unwrap().clone();
    command(&mut store, Command::ResetCrop);
    let whole = store.item(id(1)).unwrap().clone();

    let committed = command(&mut store, Command::CommitCrop);

    assert_eq!(
        committed.delta.mutations,
        vec![SceneMutation::Upsert(whole.clone())]
    );
    assert_eq!(store.interaction(), &Interaction::Idle);

    let undone = command(&mut store, Command::Undo);
    assert_eq!(
        undone.delta.mutations,
        vec![SceneMutation::Upsert(original.clone())]
    );
    assert_eq!(store.item(id(1)), Some(&original));
    assert!(!store.can_undo(), "the reset was the only edit");
}

#[test]
fn a_reset_back_to_the_image_cropping_began_with_commits_nothing() {
    let mut store = cropping(image(1, 200.0, 200.0, 200.0, 100.0));
    drag(&mut store, (300.0, 200.0), (260.0, 200.0));
    assert!(crop_of(&store, 1).is_some());

    command(&mut store, Command::ResetCrop);
    let committed = command(&mut store, Command::CommitCrop);

    assert!(committed.delta.is_empty());
    assert!(!store.can_undo());
}

#[test]
fn entering_crop_mode_again_keeps_the_crop_being_edited() {
    let mut store = cropping(cropped_image());
    let original = store.item(id(1)).unwrap().clone();
    command(&mut store, Command::ResetCrop);

    // The app's Reset sends EnterCrop after ResetCrop, to stay in crop mode.
    let entered = command(&mut store, Command::EnterCrop);

    assert!(entered.delta.is_empty());
    assert!(!store.can_undo());
    let cancelled = command(&mut store, Command::Cancel);
    assert!(cancelled.delta.is_empty());
    assert_eq!(store.item(id(1)), Some(&original));
    assert!(!store.can_undo());
}

#[test]
fn a_reset_lets_go_of_the_handle_being_dragged() {
    let mut store = cropping(image(1, 200.0, 200.0, 200.0, 100.0));
    down(&mut store, 300.0, 200.0);
    drag_to(&mut store, 260.0, 200.0);
    assert!(crop_of(&store, 1).is_some());

    command(&mut store, Command::ResetCrop);
    drag_to(&mut store, 240.0, 200.0);

    assert_eq!(crop_of(&store, 1), None, "the stale drag crops no more");
    assert_box(&store, 1, (200.0, 200.0), (200.0, 100.0));
}

#[test]
fn the_uncropped_box_is_the_whole_image_wherever_its_crop_shows() {
    let plain = image(1, 200.0, 200.0, 200.0, 100.0);
    assert_obb(uncropped_world_box(&plain).unwrap(), plain.obb());
    assert_eq!(
        uncropped_world_box(&note(2, 0.0, 0.0, 10.0, 10.0, "")),
        None
    );

    // The right half and top half of the source, flipped on x, shown 100 by 50 and turned a
    // quarter. Shown, the crop sits on the left and top, so the whole image reaches right and
    // down of it in its own frame: local (50, 25), world (-25, 50) from its center.
    let mut cropped = image_with(3, (100.0, 100.0), (100.0, 50.0), FRAC_PI_2, (true, false));
    if let CanvasItemKind::Image { crop, .. } = &mut cropped.kind {
        *crop = Some(NormalizedRect::new(0.5, 0.0, 0.5, 0.5).unwrap());
    }
    assert_obb(
        uncropped_world_box(&cropped).unwrap(),
        Obb {
            center: WorldPt::new(75.0, 150.0),
            width: 200.0,
            height: 100.0,
            rotation: Radians(FRAC_PI_2),
        },
    );
}
