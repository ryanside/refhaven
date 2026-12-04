//! The infinite canvas: the scene's items drawn in screen space, the selection's frame and
//! handles, and the pointer, wheel, pinch, drop, paste and key input that drives the scene.

use std::path::PathBuf;

use refhaven_scene::hit::frame_handles;
use refhaven_scene::interaction::NOTE_SIZE_PX;
use refhaven_scene::{
    Camera, CanvasItem, CanvasItemKind, Command, FrameHandle, Interaction, ItemId, Modifiers,
    NoteColor, PointerButton, ResizeHandle, SceneInput, ScreenPt, WorldPt, hit_test,
    screen_to_world, world_to_screen,
};
use rune::{
    Color, Cursor, Drag, El, FileDialogOptions, Image, Key, KeyEvent, MagnifyEvent, Mods, Phase,
    PointerEvent, SurfaceFit, TextStyle, Tx, WheelEvent, el, text, text_input,
};

use crate::app::AppState;
use crate::theme;

/// The canvas element, which is also the window's root.
pub const CANVAS: &str = "canvas";
/// The text field of the note being edited.
pub const NOTE_EDITOR: &str = "note-editor";

/// How far past the window's edges items still mount, so a pan doesn't reveal empty space.
const CULL_MARGIN_PX: f32 = 96.0;
/// A note's text size and inset at the size notes are made, in world units.
const NOTE_FONT: f64 = 15.0;
const NOTE_INSET: f64 = 14.0;
/// Below this many screen pixels text isn't legible, so it isn't laid out.
const MIN_TEXT_PX: f32 = 4.0;
const HANDLE_PX: f32 = 9.0;
const ROTATE_HANDLE_PX: f32 = 11.0;

/// The canvas with everything on it. The chrome joins it as more children.
pub fn canvas(s: &AppState) -> El {
    let scene = s.scene();
    let camera = scene.camera();
    let mut root = el()
        .key(CANVAS)
        .w_full()
        .h_full()
        .fill(theme::backdrop().alpha(s.window.background_alpha))
        .pointer_buttons([rune::PointerButton::Middle, rune::PointerButton::Secondary])
        .on_drag(drag)
        .on_wheel(wheel)
        .on_magnify(magnify)
        .on_drop_files(drop_files)
        .on_drop_hover(|s: &mut AppState, over, _| s.ui.drop_hover = over)
        .on_layout(|s: &mut AppState, [_, _, w, h]| s.set_viewport((w, h)))
        .on_paste_content(|s: &mut AppState, content, tx| {
            s.paste(content);
            tx.instant();
        })
        .on_key_up(key_up)
        .on_window_focus(|s: &mut AppState, focused, _| {
            // Space's key-up goes to whichever window has focus by then.
            if !focused {
                s.ui.space_held = false;
            }
        })
        .on_pointer_move_local(hover);
    if s.ui.space_held {
        root = root.cursor(Cursor::Grab);
    }
    for item in scene.visible_items(CULL_MARGIN_PX) {
        root = root.child(item_el(s, item, camera));
    }
    for frame in group_frames(s, camera) {
        root = root.child(frame);
    }
    for chrome in selection_chrome(s, camera) {
        root = root.child(chrome);
    }
    if let Some(marquee) = marquee(s, camera) {
        root = root.child(marquee);
    }
    root
}

fn item_el(s: &AppState, item: &CanvasItem, camera: Camera) -> El {
    let (left, top, w, h) = screen_box(item.center, item.width, item.height, camera);
    let base = el()
        .key(format!("item-{}", item.id))
        .absolute(left, top)
        .size(w, h)
        .rotate(item.rotation.0 as f32);
    match &item.kind {
        CanvasItemKind::Image {
            ref_id, opacity, ..
        } => {
            let shown = image_el(base, s.image_for(*ref_id), w, h);
            if *opacity < 1.0 {
                shown.opacity(*opacity)
            } else {
                shown
            }
        }
        CanvasItemKind::Note { text, color } => {
            let editing = s.ui.editing_note == Some(item.id);
            note_el(s, base, item, text, *color, camera.zoom, editing)
        }
        CanvasItemKind::Group { .. } => base,
    }
}

fn image_el(base: El, image: Option<&Image>, w: f32, h: f32) -> El {
    let label = match image {
        Some(image) if image.is_ready() => match image.error() {
            None => return base.pixels_fit(image.pixels(), SurfaceFit::Fit),
            Some(_) if image.is_not_found() => "Missing image",
            Some(_) => "Can't decode image",
        },
        _ => "Loading",
    };
    let card = base
        .fill(theme::card())
        .border(1.0, theme::card_border())
        .radius(4.0)
        .center();
    if w.min(h) >= 64.0 {
        card.child(text(label).font(theme::LABEL).color(theme::text_muted()))
    } else {
        card
    }
}

fn note_el(
    s: &AppState,
    base: El,
    item: &CanvasItem,
    text_now: &str,
    color: NoteColor,
    zoom: f64,
    editing: bool,
) -> El {
    let (paper, ink) = theme::note_colors(color);
    // Text scales with the note, so a note resized evenly keeps its layout.
    let unit = (item.width / NOTE_SIZE_PX.width).min(item.height / NOTE_SIZE_PX.height) * zoom;
    let font_px = (NOTE_FONT * unit) as f32;
    let inset = (NOTE_INSET * unit) as f32;
    let note = base
        .fill(paper)
        .radius((6.0 * unit) as f32)
        .shadow(2.0, 10.0, Color::BLACK.alpha(0.28))
        .padding(inset)
        .clip_rounded((6.0 * unit) as f32);
    let style = TextStyle::new(font_px.max(MIN_TEXT_PX), 500.0);
    if editing {
        return note.child(
            text_input(&s.ui.note_draft, style)
                .key(NOTE_EDITOR)
                .label("Note text")
                .w_full()
                .color(ink)
                .caret(ink, ink.alpha(0.22))
                .placeholder("Type a note", ink.alpha(0.45))
                .on_edit(|s: &mut AppState| &mut s.ui.note_draft)
                .on_input_key(|s: &mut AppState, ev: &KeyEvent, tx| {
                    let done = ev.key == Key::Escape || (ev.key == Key::Enter && ev.mods.cmd);
                    if done {
                        send(s, SceneInput::Command(Command::CommitNote), tx);
                    }
                    done
                }),
        );
    }
    if font_px < MIN_TEXT_PX || text_now.is_empty() {
        return note;
    }
    note.child(text(text_now).font(style).color(ink).wrap().w_full())
}

/// A translucent frame and label around each group the pointer or the selection is in.
fn group_frames(s: &AppState, camera: Camera) -> Vec<El> {
    let scene = s.scene();
    let selected_groups: Vec<ItemId> = scene
        .selection()
        .iter()
        .filter_map(|id| scene.item(*id)?.parent)
        .collect();
    scene
        .items()
        .values()
        .filter(|item| item.is_group())
        .filter(|group| s.ui.hovered_group == Some(group.id) || selected_groups.contains(&group.id))
        .map(|group| {
            let (left, top, w, h) = screen_box(group.center, group.width, group.height, camera);
            let label = match &group.kind {
                CanvasItemKind::Group { label: Some(label) } => label.clone(),
                _ => "Group".to_owned(),
            };
            el().key(format!("group-{}", group.id))
                .absolute(left - 6.0, top - 6.0)
                .size(w + 12.0, h + 12.0)
                .radius(8.0)
                .fill(Color::WHITE.alpha(0.03))
                .border(1.0, Color::WHITE.alpha(0.22))
                .child(
                    el().absolute(6.0, -20.0)
                        .px(6.0)
                        .h(16.0)
                        .radius(4.0)
                        .center()
                        .fill(theme::chrome())
                        .child(text(label).font(theme::LABEL).color(theme::text_muted())),
                )
        })
        .collect()
}

/// The selection's outline, resize handles and rotate handle, drawn at a constant screen size.
fn selection_chrome(s: &AppState, camera: Camera) -> Vec<El> {
    let scene = s.scene();
    let Some(frame) = scene.selection_frame() else {
        return Vec::new();
    };
    if matches!(scene.interaction(), Interaction::EditingNote { .. }) {
        return Vec::new();
    }
    let mut chrome = Vec::new();
    if scene.selection().len() > 1 {
        for item in scene.selection().iter().filter_map(|id| scene.item(*id)) {
            let (left, top, w, h) = screen_box(item.center, item.width, item.height, camera);
            chrome.push(
                el().absolute(left, top)
                    .size(w, h)
                    .rotate(item.rotation.0 as f32)
                    .border(1.0, theme::accent().alpha(0.55)),
            );
        }
    }
    let (left, top, w, h) = screen_box(frame.center, frame.width, frame.height, camera);
    chrome.push(
        el().key("selection-frame")
            .absolute(left, top)
            .size(w, h)
            .rotate(frame.rotation.0 as f32)
            .border(1.5, theme::accent()),
    );
    for (handle, at) in frame_handles(frame, camera) {
        let (size, radius, key) = match handle {
            FrameHandle::Resize(r) => (HANDLE_PX, 2.0, format!("handle-{r:?}").to_lowercase()),
            FrameHandle::Rotate => (
                ROTATE_HANDLE_PX,
                ROTATE_HANDLE_PX / 2.0,
                "handle-rotate".to_owned(),
            ),
        };
        chrome.push(
            el().key(key)
                .absolute(at.x - size / 2.0, at.y - size / 2.0)
                .size(size, size)
                .radius(radius)
                .fill(Color::WHITE)
                .border(1.5, theme::accent())
                .cursor(handle_cursor(handle)),
        );
    }
    chrome
}

fn handle_cursor(handle: FrameHandle) -> Cursor {
    match handle {
        FrameHandle::Rotate => Cursor::Grab,
        FrameHandle::Resize(ResizeHandle::Nw | ResizeHandle::Se) => Cursor::ResizeNwse,
        FrameHandle::Resize(ResizeHandle::Ne | ResizeHandle::Sw) => Cursor::ResizeNesw,
        FrameHandle::Resize(ResizeHandle::N | ResizeHandle::S) => Cursor::ResizeNs,
        FrameHandle::Resize(ResizeHandle::E | ResizeHandle::W) => Cursor::ResizeEw,
    }
}

fn marquee(s: &AppState, camera: Camera) -> Option<El> {
    let Interaction::Marquee { press, current, .. } = s.scene().interaction() else {
        return None;
    };
    if !press.moved {
        return None;
    }
    let a = world_to_screen(camera, press.world);
    let b = world_to_screen(camera, *current);
    Some(
        el().key("marquee")
            .absolute(a.x.min(b.x), a.y.min(b.y))
            .size((a.x - b.x).abs(), (a.y - b.y).abs())
            .fill(theme::accent().alpha(0.12))
            .border(1.0, theme::accent().alpha(0.85)),
    )
}

/// An item's upright box on screen, before its rotation: left, top, width, height.
fn screen_box(center: WorldPt, width: f64, height: f64, camera: Camera) -> (f32, f32, f32, f32) {
    let c = world_to_screen(camera, center);
    let (w, h) = ((width * camera.zoom) as f32, (height * camera.zoom) as f32);
    (c.x - w / 2.0, c.y - h / 2.0, w, h)
}

/// Feeds the scene one input, then moves keyboard focus to or from the note field as the scene
/// starts or stops editing a note. Canvas edits land at once, never on a spring.
pub(crate) fn send(s: &mut AppState, input: SceneInput, tx: &mut Tx) {
    let was_editing = s.ui.editing_note;
    s.dispatch(input);
    if s.ui.editing_note != was_editing {
        match s.ui.editing_note {
            Some(_) => tx.focus_when_shown(NOTE_EDITOR, false),
            None => tx.blur(),
        }
    }
    tx.instant();
}

pub(crate) fn command(s: &mut AppState, command: Command, tx: &mut Tx) {
    send(s, SceneInput::Command(command), tx);
}

fn modifiers(mods: Mods, space: bool) -> Modifiers {
    Modifiers {
        shift: mods.shift,
        alt: mods.alt,
        command: mods.cmd,
        space,
    }
}

/// Left drags select, move, resize and turn. Middle and right drags pan.
fn drag(s: &mut AppState, d: &mut Drag, tx: &mut Tx) {
    let pos = ScreenPt::new(d.x, d.y);
    let modifiers = modifiers(tx.mods(), s.ui.space_held);
    match d.phase {
        Phase::Down => {
            s.ui.collections_menu_open = false;
            let button = match tx.button() {
                rune::PointerButton::Primary => PointerButton::Primary,
                _ => PointerButton::Middle,
            };
            let clicks = u8::try_from(d.clicks).unwrap_or(u8::MAX);
            send(
                s,
                SceneInput::PointerDown {
                    pos,
                    button,
                    modifiers,
                    clicks,
                },
                tx,
            );
        }
        Phase::Move => send(s, SceneInput::PointerMove { pos, modifiers }, tx),
        Phase::Up if d.cancelled() => {
            s.ui.space_held = false;
            command(s, Command::Cancel, tx);
        }
        Phase::Up => {
            send(s, SceneInput::PointerMove { pos, modifiers }, tx);
            send(s, SceneInput::PointerUp, tx);
        }
    }
}

/// A notched mouse wheel, or any scroll with ⌘, zooms about the pointer. A trackpad's two-finger
/// scroll pans.
fn wheel(s: &mut AppState, ev: WheelEvent, tx: &mut Tx) -> bool {
    let zoom = !ev.precise || ev.mods.cmd;
    let modifiers = Modifiers {
        command: zoom,
        ..modifiers(ev.mods, s.ui.space_held)
    };
    send(
        s,
        SceneInput::Wheel {
            pos: ScreenPt::new(ev.x, ev.y),
            // The scene takes scroll travel; Rune gives how far content moves.
            delta: ScreenPt::new(-ev.dx, -ev.dy),
            modifiers,
        },
        tx,
    );
    true
}

fn magnify(s: &mut AppState, ev: MagnifyEvent, tx: &mut Tx) -> bool {
    let scale = (1.0 + f64::from(ev.delta)).max(0.05);
    send(
        s,
        SceneInput::Pinch {
            pos: ScreenPt::new(ev.x, ev.y),
            scale,
        },
        tx,
    );
    true
}

fn drop_files(s: &mut AppState, files: &[PathBuf], tx: &mut Tx) {
    s.ui.drop_hover = false;
    let at = match tx.drop_point() {
        Some(p) => screen_to_world(s.scene().camera(), ScreenPt::new(p.x, p.y)),
        None => s.view_center(),
    };
    s.import_files(files, at);
    tx.instant();
}

/// Tracks the group under the pointer, for its frame. Moves that change nothing skip the view.
fn hover(s: &mut AppState, p: PointerEvent, tx: &mut Tx) {
    let scene = s.scene();
    let world = screen_to_world(scene.camera(), ScreenPt::new(p.x, p.y));
    let group = hit_test(scene.items().values(), world).and_then(|item| item.parent);
    if group == s.ui.hovered_group {
        tx.live_only();
    } else {
        s.ui.hovered_group = group;
    }
}

fn key_up(s: &mut AppState, ev: &KeyEvent, _: &mut Tx) -> bool {
    if matches!(&ev.key, Key::Text(t) if t == " ") {
        s.ui.space_held = false;
        return true;
    }
    false
}

/// Opens the system's multi-file picker and adds what it returns at the middle of the view.
pub(crate) fn open_image_picker(tx: &mut Tx) {
    let options = FileDialogOptions {
        title: "Add images".into(),
        ..FileDialogOptions::default()
    }
    .filter("Images", &["png", "jpg", "jpeg", "webp", "gif"]);
    tx.open_files(options, |s: &mut AppState, result, tx| match result {
        Ok(Some(paths)) => {
            let at = s.view_center();
            s.import_files(&paths, at);
            tx.instant();
        }
        Ok(None) => {}
        Err(error) => s.toast(format!("Couldn't open the file picker: {error}")),
    });
}

/// Board shortcuts, for keys no focused control took.
pub fn on_key(s: &mut AppState, ev: &KeyEvent, tx: &mut Tx) -> bool {
    let shift = ev.mods.shift;
    if ev.is_command('z') {
        command(s, if shift { Command::Redo } else { Command::Undo }, tx);
    } else if ev.is_command('g') {
        command(
            s,
            if shift {
                Command::Ungroup
            } else {
                Command::Group
            },
            tx,
        );
    } else if ev.is_command('a') {
        command(s, Command::SelectAll, tx);
    } else if ev.is_command('o') {
        open_image_picker(tx);
    } else if ev.is_command('0') {
        command(s, Command::ActualSize, tx);
    } else if ev.mods.cmd || ev.mods.ctrl {
        return false;
    } else {
        return plain_key(s, ev, tx);
    }
    true
}

fn plain_key(s: &mut AppState, ev: &KeyEvent, tx: &mut Tx) -> bool {
    match &ev.key {
        Key::Escape => {
            s.ui.space_held = false;
            if s.ui.collections_menu_open || s.ui.new_collection.is_some() {
                s.ui.collections_menu_open = false;
                s.ui.new_collection = None;
            } else {
                command(s, Command::Cancel, tx);
            }
        }
        Key::Delete | Key::Backspace => command(s, Command::Delete, tx),
        Key::Text(t) => match t.to_lowercase().as_str() {
            " " => s.ui.space_held = true,
            "]" => command(s, Command::BringToFront, tx),
            "[" => command(s, Command::SendToBack, tx),
            "n" => command(s, Command::AddNote(NoteColor::Sand), tx),
            "f" => command(s, Command::FitAll, tx),
            _ => return false,
        },
        _ => return false,
    }
    true
}
