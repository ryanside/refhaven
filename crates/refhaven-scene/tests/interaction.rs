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
const SHIFT: Modifiers = Modifiers {
    shift: true,
    ..NONE
};

fn pt(x: f32, y: f32) -> ScreenPt {
    ScreenPt::new(x, y)
}

fn down(store: &mut SceneStore, x: f32, y: f32, modifiers: Modifiers) -> SceneOutput {
    store.handle(SceneInput::PointerDown {
        pos: pt(x, y),
        button: PointerButton::Primary,
        modifiers,
        clicks: 1,
    })
}

fn drag_to(store: &mut SceneStore, x: f32, y: f32, modifiers: Modifiers) -> SceneOutput {
    store.handle(SceneInput::PointerMove {
        pos: pt(x, y),
        modifiers,
    })
}

fn up(store: &mut SceneStore) -> SceneOutput {
    store.handle(SceneInput::PointerUp)
}

fn command(store: &mut SceneStore, command: Command) -> SceneOutput {
    store.handle(SceneInput::Command(command))
}

/// Two images and a note, seen at 100% from the world origin.
fn scene() -> SceneStore {
    store_with(vec![
        image(1, 100.0, 100.0, 100.0, 100.0),
        image(2, 400.0, 100.0, 100.0, 100.0),
        note(3, 100.0, 400.0, 100.0, 60.0, "note"),
    ])
}

#[test]
fn a_drag_previews_live_and_commits_one_undoable_move_on_release() {
    let mut store = scene();
    let pressed = down(&mut store, 100.0, 100.0, NONE);
    assert!(pressed.dirty.selection && pressed.delta.is_empty());
    assert!(matches!(store.interaction(), Interaction::Dragging { .. }));

    let moving = drag_to(&mut store, 130.0, 90.0, NONE);
    assert!(
        moving.dirty.items && moving.delta.is_empty(),
        "the preview writes nothing"
    );
    assert_pt(center(&store, 1), WorldPt::new(130.0, 90.0));

    let released = up(&mut store);
    assert_eq!(upserted(&released.delta), vec![id(1)]);
    assert!(released.dirty.history);
    assert_eq!(store.interaction(), &Interaction::Idle);

    let undone = command(&mut store, Command::Undo);
    assert_eq!(upserted(&undone.delta), vec![id(1)]);
    assert_pt(center(&store, 1), WorldPt::new(100.0, 100.0));
}

#[test]
fn escape_reverts_a_drag_without_history_or_writes() {
    let mut store = scene();
    let start = store.items().clone();
    down(&mut store, 100.0, 100.0, NONE);
    drag_to(&mut store, 300.0, 300.0, NONE);
    let cancelled = command(&mut store, Command::Cancel);
    assert!(cancelled.delta.is_empty());
    assert!(cancelled.dirty.items && cancelled.dirty.overlay);
    assert_eq!(store.items(), &start);
    assert_eq!(store.interaction(), &Interaction::Idle);
    assert!(
        up(&mut store).delta.is_empty(),
        "the release after a cancel does nothing"
    );
    assert!(!store.can_undo());
    assert_eq!(
        store.selection(),
        &ids(&[1]),
        "cancel keeps what the press selected"
    );
}

#[test]
fn a_press_under_the_threshold_moves_nothing() {
    let mut store = scene();
    down(&mut store, 100.0, 100.0, NONE);
    drag_to(&mut store, 102.0, 101.0, NONE);
    assert_pt(center(&store, 1), WorldPt::new(100.0, 100.0));
    assert!(up(&mut store).delta.is_empty());
    assert!(!store.can_undo());
}

#[test]
fn the_drag_tracks_the_world_point_when_the_camera_moves_mid_drag() {
    let mut store = scene();
    down(&mut store, 100.0, 100.0, NONE);
    store.handle(SceneInput::Wheel {
        pos: pt(100.0, 100.0),
        delta: pt(50.0, 0.0),
        modifiers: NONE,
    });
    drag_to(&mut store, 110.0, 100.0, NONE);
    // The view scrolled 50 px right, so the pointer is now 60 units right of where it pressed.
    assert_pt(center(&store, 1), WorldPt::new(160.0, 100.0));
}

#[test]
fn clicks_select_shift_toggles_and_a_click_on_the_selection_collapses_it() {
    let mut store = scene();
    down(&mut store, 100.0, 100.0, NONE);
    up(&mut store);
    down(&mut store, 400.0, 100.0, SHIFT);
    up(&mut store);
    assert_eq!(store.selection(), &ids(&[1, 2]));

    // Dragging one of several selected items moves them all.
    down(&mut store, 400.0, 100.0, NONE);
    drag_to(&mut store, 410.0, 100.0, NONE);
    up(&mut store);
    assert_pt(center(&store, 1), WorldPt::new(110.0, 100.0));
    assert_eq!(store.selection(), &ids(&[1, 2]));

    // A click without a move selects only the clicked item.
    down(&mut store, 410.0, 100.0, NONE);
    up(&mut store);
    assert_eq!(store.selection(), &ids(&[2]));

    down(&mut store, 410.0, 100.0, SHIFT);
    up(&mut store);
    assert!(
        store.selection().is_empty(),
        "shift-click takes a selected item out"
    );

    down(&mut store, 110.0, 100.0, NONE);
    up(&mut store);
    down(&mut store, 800.0, 700.0, NONE);
    up(&mut store);
    assert!(
        store.selection().is_empty(),
        "a click on empty canvas clears the selection"
    );
}

#[test]
fn a_marquee_selects_what_it_touches_and_escape_restores_the_selection() {
    let mut store = scene();
    down(&mut store, 400.0, 100.0, NONE);
    up(&mut store);

    down(&mut store, 20.0, 20.0, NONE);
    assert!(matches!(store.interaction(), Interaction::Marquee { .. }));
    drag_to(&mut store, 120.0, 450.0, NONE);
    assert_eq!(store.selection(), &ids(&[1, 3]));
    up(&mut store);
    assert_eq!(store.selection(), &ids(&[1, 3]));

    down(&mut store, 600.0, 20.0, SHIFT);
    drag_to(&mut store, 380.0, 120.0, SHIFT);
    assert_eq!(
        store.selection(),
        &ids(&[1, 2, 3]),
        "shift adds to the selection"
    );
    command(&mut store, Command::Cancel);
    assert_eq!(store.selection(), &ids(&[1, 3]));
    assert!(!store.can_undo(), "selecting is not an edit");
}

#[test]
fn a_marquee_touching_one_member_selects_the_whole_group() {
    let mut store = scene();
    store.select([id(1), id(2)]);
    command(&mut store, Command::Group);
    store.clear_selection();
    down(&mut store, 20.0, 20.0, NONE);
    drag_to(&mut store, 60.0, 60.0, NONE);
    assert_eq!(store.selection(), &ids(&[1, 2]));
}

#[test]
fn resizing_from_a_handle_holds_the_opposite_corner_and_escape_reverts() {
    let mut store = scene();
    let start = store.items().clone();
    down(&mut store, 100.0, 100.0, NONE);
    up(&mut store);

    // The south-east handle of image 1 sits on its corner at (150, 150).
    down(&mut store, 150.0, 150.0, NONE);
    assert!(matches!(
        store.interaction(),
        Interaction::Resizing {
            handle: ResizeHandle::Se,
            ..
        }
    ));
    drag_to(&mut store, 250.0, 200.0, NONE);
    let item = store.item(id(1)).unwrap();
    assert!(close(item.width, item.height), "an image keeps its shape");
    assert!(
        close(item.center.x - item.width / 2.0, 50.0)
            && close(item.center.y - item.height / 2.0, 50.0)
    );

    drag_to(&mut store, 250.0, 200.0, SHIFT);
    let item = store.item(id(1)).unwrap();
    assert!(
        close(item.width, 200.0) && close(item.height, 150.0),
        "shift frees an image's shape"
    );

    drag_to(&mut store, -400.0, -400.0, NONE);
    let item = store.item(id(1)).unwrap();
    assert!(close(item.width, MIN_ITEM_SIZE) && close(item.height, MIN_ITEM_SIZE));
    assert!(close(item.center.x - item.width / 2.0, 50.0));

    command(&mut store, Command::Cancel);
    assert_eq!(store.items(), &start);
    assert!(!store.can_undo());

    down(&mut store, 150.0, 150.0, NONE);
    drag_to(&mut store, 200.0, 200.0, NONE);
    let released = up(&mut store);
    assert_eq!(upserted(&released.delta), vec![id(1)]);
    assert!(close(store.item(id(1)).unwrap().width, 150.0));
}

#[test]
fn a_lone_note_resizes_freely_unless_shift_is_held() {
    let mut store = scene();
    down(&mut store, 100.0, 400.0, NONE);
    up(&mut store);
    // The note spans 50..150 by 370..430.
    down(&mut store, 150.0, 430.0, NONE);
    drag_to(&mut store, 250.0, 450.0, NONE);
    let note = store.item(id(3)).unwrap();
    assert!(close(note.width, 200.0) && close(note.height, 80.0));
    drag_to(&mut store, 250.0, 450.0, SHIFT);
    let note = store.item(id(3)).unwrap();
    assert!(close(note.width / note.height, 100.0 / 60.0));
}

#[test]
fn the_rotate_handle_turns_about_the_frame_center_and_snaps_with_shift() {
    let mut store = scene();
    down(&mut store, 100.0, 100.0, NONE);
    up(&mut store);

    // The rotate handle sits 24 px above the top edge's middle, at (100, 26).
    down(&mut store, 100.0, 26.0, NONE);
    assert!(matches!(store.interaction(), Interaction::Rotating { .. }));
    // A quarter turn clockwise around the center at (100, 100).
    drag_to(&mut store, 174.0, 100.0, NONE);
    assert!(close(store.item(id(1)).unwrap().rotation.0, FRAC_PI_2));
    assert_pt(center(&store, 1), WorldPt::new(100.0, 100.0));

    drag_to(&mut store, 170.0, 80.0, NONE);
    let free = store.item(id(1)).unwrap().rotation.0;
    drag_to(&mut store, 170.0, 80.0, SHIFT);
    let snapped = store.item(id(1)).unwrap().rotation.0;
    let step = std::f64::consts::PI / 12.0;
    assert!(!close((free / step).fract().abs(), 0.0));
    assert!(close(snapped / step, (snapped / step).round()));

    let released = up(&mut store);
    assert_eq!(upserted(&released.delta), vec![id(1)]);
    command(&mut store, Command::Undo);
    assert_eq!(store.item(id(1)).unwrap().rotation, Radians::ZERO);
}

#[test]
fn panning_and_zooming_move_only_the_camera() {
    let mut store = scene();
    store.handle(SceneInput::PointerDown {
        pos: pt(500.0, 500.0),
        button: PointerButton::Middle,
        modifiers: NONE,
        clicks: 1,
    });
    assert!(matches!(store.interaction(), Interaction::Panning { .. }));
    let panned = drag_to(&mut store, 520.0, 510.0, NONE);
    assert!(panned.dirty.camera && !panned.dirty.items);
    up(&mut store);
    assert_pt(store.camera().origin, WorldPt::new(-20.0, -10.0));

    down(
        &mut store,
        100.0,
        100.0,
        Modifiers {
            space: true,
            ..NONE
        },
    );
    assert!(
        matches!(store.interaction(), Interaction::Panning { .. }),
        "space-drag pans over an item"
    );
    up(&mut store);

    let cursor = pt(300.0, 200.0);
    let anchor = screen_to_world(store.camera(), cursor);
    store.handle(SceneInput::Wheel {
        pos: cursor,
        delta: pt(0.0, -100.0),
        modifiers: Modifiers {
            command: true,
            ..NONE
        },
    });
    assert!(
        close(store.camera().zoom, 2.0),
        "100 px of wheel doubles the zoom"
    );
    store.handle(SceneInput::Pinch {
        pos: cursor,
        scale: 0.5,
    });
    assert!(close(store.camera().zoom, 1.0));
    assert_pt(screen_to_world(store.camera(), cursor), anchor);
    assert!(store.selection().is_empty() && !store.can_undo());
}

#[test]
fn notes_are_added_edited_and_cancelled_through_the_editor() {
    let mut store = scene();
    let added = command(&mut store, Command::AddNote(NoteColor::Coral));
    assert!(
        added.delta.is_empty(),
        "nothing is saved until the edit ends"
    );
    let Interaction::EditingNote {
        id: new,
        before: None,
    } = store.interaction().clone()
    else {
        panic!("editing a new note");
    };
    assert_pt(store.item(new).unwrap().center, WorldPt::new(500.0, 400.0));
    assert_eq!(stack(&store).last(), Some(&new));

    store.handle(SceneInput::NoteText("first".into()));
    let committed = command(&mut store, Command::CommitNote);
    assert_eq!(upserted(&committed.delta), vec![new]);
    assert!(
        matches!(&store.item(new).unwrap().kind, CanvasItemKind::Note { text, color: NoteColor::Coral } if text == "first")
    );

    // A double click opens a note. Escape discards the typing.
    down(&mut store, 100.0, 400.0, NONE);
    up(&mut store);
    store.handle(SceneInput::PointerDown {
        pos: pt(100.0, 400.0),
        button: PointerButton::Primary,
        modifiers: NONE,
        clicks: 2,
    });
    assert!(
        matches!(store.interaction(), Interaction::EditingNote { id: edited, .. } if *edited == id(3))
    );
    store.handle(SceneInput::NoteText("scratch".into()));
    let cancelled = command(&mut store, Command::Cancel);
    assert!(cancelled.delta.is_empty());
    assert!(
        matches!(&store.item(id(3)).unwrap().kind, CanvasItemKind::Note { text, .. } if text == "note")
    );

    // A new note left empty leaves nothing behind.
    let before = store.items().len();
    command(&mut store, Command::AddNote(NoteColor::Sand));
    let empty = down(&mut store, 900.0, 50.0, NONE);
    assert!(empty.delta.is_empty());
    assert_eq!(store.items().len(), before);
}

#[test]
fn clicking_away_saves_a_note_and_emptying_it_removes_it() {
    let mut store = scene();
    store.handle(SceneInput::PointerDown {
        pos: pt(100.0, 400.0),
        button: PointerButton::Primary,
        modifiers: NONE,
        clicks: 2,
    });
    // A press inside the note being edited belongs to its text field.
    assert!(down(&mut store, 110.0, 410.0, NONE).delta.is_empty());
    assert!(matches!(
        store.interaction(),
        Interaction::EditingNote { .. }
    ));

    store.handle(SceneInput::NoteText("edited".into()));
    let saved = down(&mut store, 900.0, 700.0, NONE);
    assert_eq!(upserted(&saved.delta), vec![id(3)]);
    up(&mut store);

    store.select([id(3)]);
    store.handle(SceneInput::PointerDown {
        pos: pt(100.0, 400.0),
        button: PointerButton::Primary,
        modifiers: NONE,
        clicks: 2,
    });
    store.handle(SceneInput::NoteText("   ".into()));
    let emptied = command(&mut store, Command::CommitNote);
    assert_eq!(removed(&emptied.delta), vec![id(3)]);
    command(&mut store, Command::Undo);
    assert!(
        matches!(&store.item(id(3)).unwrap().kind, CanvasItemKind::Note { text, .. } if text == "edited")
    );
    assert_eq!(
        store.selection(),
        &ids(&[3]),
        "undo brings the selection back with the note"
    );
}

#[test]
fn undo_mid_gesture_cancels_the_gesture_first() {
    let mut store = scene();
    store.select([id(2)]);
    store.move_selected(WorldPt::new(0.0, 50.0));
    down(&mut store, 100.0, 100.0, NONE);
    drag_to(&mut store, 300.0, 300.0, NONE);
    let undone = command(&mut store, Command::Undo);
    assert_eq!(
        upserted(&undone.delta),
        vec![id(2)],
        "only the recorded move is undone"
    );
    assert_pt(center(&store, 1), WorldPt::new(100.0, 100.0));
    assert_pt(center(&store, 2), WorldPt::new(400.0, 100.0));
    assert_eq!(store.interaction(), &Interaction::Idle);
}

#[test]
fn commands_map_to_store_edits() {
    let mut store = scene();
    command(&mut store, Command::SelectAll);
    assert_eq!(store.selection(), &ids(&[1, 2, 3]));
    command(&mut store, Command::Group);
    assert!(store.items().values().any(CanvasItem::is_group));
    command(&mut store, Command::Ungroup);
    assert!(!store.items().values().any(CanvasItem::is_group));
    store.select([id(1)]);
    command(&mut store, Command::SendToBack);
    command(&mut store, Command::BringToFront);
    assert_eq!(stack(&store).last(), Some(&id(1)));
    let deleted = command(&mut store, Command::Delete);
    assert_eq!(removed(&deleted.delta), vec![id(1)]);
    command(&mut store, Command::Undo);
    assert!(store.item(id(1)).is_some());
    command(&mut store, Command::Cancel);
    assert!(
        store.selection().is_empty(),
        "escape with nothing in flight clears the selection"
    );
    command(&mut store, Command::FitAll);
    let view = visible_world_rect(store.camera(), store.viewport());
    let bounds = store.bounds().unwrap();
    assert!(view.contains(bounds.min) && view.contains(bounds.max));
}
