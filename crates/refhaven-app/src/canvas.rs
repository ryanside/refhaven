//! The infinite canvas: the scene's items drawn in screen space, the selection's frame and
//! handles, and the pointer, wheel, pinch, drop, paste and key input that drives the scene.

use std::path::PathBuf;

use refhaven_scene::hit::frame_handles;
use refhaven_scene::interaction::NOTE_SIZE_PX;
use refhaven_scene::{
    Camera, CanvasItem, CanvasItemKind, Command, FlipAxis, FrameHandle, Interaction, ItemId,
    Modifiers, NoteColor, Obb, PointerButton, ResizeHandle, SceneInput, ScreenPt, WorldPt,
    hit_test, screen_to_world, uncropped_world_box, world_to_screen,
};
use rune::{
    Anim, Color, Cursor, Drag, El, FileDialogOptions, Image, Key, KeyEvent, MagnifyEvent, Mods,
    Phase, PointerEvent, TextStyle, Tx, WheelEvent, el, text, text_input,
};

use crate::app::AppState;
use crate::chrome::dismiss_menu;
use crate::quad_pass::{CULL_MARGIN_PX, Layer, layers, slot};
use crate::theme;

/// The canvas element, which is also the window's root.
pub const CANVAS: &str = "canvas";
/// The text field of the note being edited.
pub const NOTE_EDITOR: &str = "note-editor";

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
    let visible = scene.visible_items(CULL_MARGIN_PX);
    for (index, layer) in layers(s, &visible).into_iter().enumerate() {
        root = root.child(match layer {
            Layer::Images(run) => slot(index, run),
            Layer::Element(item) => item_el(s, item, camera),
        });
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
        CanvasItemKind::Image { ref_id, .. } => placeholder(base, s.image_for(*ref_id), w, h),
        CanvasItemKind::Note { text, color } => {
            let editing = s.ui.editing_note == Some(item.id);
            note_el(s, base, item, text, *color, camera.zoom, editing)
        }
        CanvasItemKind::Group { .. } => base,
    }
}

/// The card that stands in for an image with no pixels to show. The quad pass draws the rest,
/// and the card goes the moment it does.
fn placeholder(base: El, image: Option<&Image>, w: f32, h: f32) -> El {
    let label = match image {
        Some(image) if image.is_not_found() => "Missing image",
        Some(image) if image.error().is_some() => "Can't decode image",
        _ => "Loading",
    };
    let card = base
        .transition_motion(Anim::INSTANT, Anim::INSTANT)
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
/// While an image is cropped, its crop's frame instead.
fn selection_chrome(s: &AppState, camera: Camera) -> Vec<El> {
    let scene = s.scene();
    match scene.interaction() {
        Interaction::EditingNote { .. } => return Vec::new(),
        Interaction::Cropping { id, .. } => {
            return scene
                .item(*id)
                .map(|image| crop_chrome(image, camera))
                .unwrap_or_default();
        }
        _ => {}
    }
    let Some(frame) = scene.selection_frame() else {
        return Vec::new();
    };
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
    chrome.push(outline("selection-frame", frame, 0.0, camera).border(1.5, theme::accent()));
    chrome.extend(
        frame_handles(frame, camera)
            .map(|(handle, at)| handle_el("handle", handle, at, theme::accent())),
    );
    chrome
}

/// What frames an image while it is cropped: a faint outline of the whole image, the crop's
/// border, and the eight handles that move the crop's edges.
fn crop_chrome(image: &CanvasItem, camera: Camera) -> Vec<El> {
    let frame = image.obb();
    let mut chrome = Vec::new();
    if let Some(whole) = uncropped_world_box(image) {
        chrome.push(outline("crop-ghost", whole, 0.0, camera).border(1.0, Color::WHITE.alpha(0.3)));
    }
    // A dark line outside the light one keeps the border visible on any picture.
    chrome.push(outline("crop-edge", frame, 1.0, camera).border(1.0, Color::BLACK.alpha(0.55)));
    chrome.push(outline("crop-frame", frame, 0.0, camera).border(1.5, Color::WHITE));
    chrome.extend(
        frame_handles(frame, camera)
            .filter(|(handle, _)| matches!(handle, FrameHandle::Resize(_)))
            .map(|(handle, at)| handle_el("crop-handle", handle, at, Color::BLACK.alpha(0.7))),
    );
    chrome
}

/// An unfilled box over `frame`, `outset` pixels outside it.
fn outline(key: &'static str, frame: Obb, outset: f32, camera: Camera) -> El {
    let (left, top, w, h) = screen_box(frame.center, frame.width, frame.height, camera);
    el().key(key)
        .absolute(left - outset, top - outset)
        .size(w + outset * 2.0, h + outset * 2.0)
        .rotate(frame.rotation.0 as f32)
}

/// A handle centered on `at`, keyed `group` and its own name.
fn handle_el(group: &str, handle: FrameHandle, at: ScreenPt, edge: Color) -> El {
    let (size, radius, name) = match handle {
        FrameHandle::Resize(resize) => (HANDLE_PX, 2.0, format!("{resize:?}").to_lowercase()),
        FrameHandle::Rotate => (
            ROTATE_HANDLE_PX,
            ROTATE_HANDLE_PX / 2.0,
            "rotate".to_owned(),
        ),
    };
    el().key(format!("{group}-{name}"))
        .absolute(at.x - size / 2.0, at.y - size / 2.0)
        .size(size, size)
        .radius(radius)
        .fill(Color::WHITE)
        .border(1.5, edge)
        .cursor(handle_cursor(handle))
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

/// Shows the selected images whole again. One being cropped stays in crop mode, to crop afresh.
pub(crate) fn reset_crop(s: &mut AppState, tx: &mut Tx) {
    let cropping = matches!(s.scene().interaction(), Interaction::Cropping { .. });
    command(s, Command::ResetCrop, tx);
    if cropping {
        command(s, Command::EnterCrop, tx);
    }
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

/// Opens the system's multi-file picker and adds the images it returns at the middle of the view.
pub(crate) fn open_image_picker(tx: &mut Tx) {
    pick_files(
        tx,
        "Add images",
        "Images",
        &["png", "jpg", "jpeg", "webp", "gif"],
    );
}

/// Opens the picker for PureRef boards. Each one picked becomes a collection.
pub(crate) fn open_pur_picker(tx: &mut Tx) {
    pick_files(tx, "Import PureRef boards", "PureRef boards", &["pur"]);
}

fn pick_files(tx: &mut Tx, title: &str, kind: &str, extensions: &[&str]) {
    let options = FileDialogOptions {
        title: title.into(),
        ..FileDialogOptions::default()
    }
    .filter(kind, extensions);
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
pub(crate) fn on_key(s: &mut AppState, ev: &KeyEvent, tx: &mut Tx) -> bool {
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
    let cropping = matches!(s.scene().interaction(), Interaction::Cropping { .. });
    match &ev.key {
        Key::Escape => {
            s.ui.space_held = false;
            if !dismiss_menu(s) {
                command(s, Command::Cancel, tx);
            }
        }
        Key::Tab if ev.mods == Mods::default() => {
            s.toggle_gallery();
            tx.instant();
        }
        Key::Enter if cropping => command(s, Command::CommitCrop, tx),
        Key::Delete | Key::Backspace => command(s, Command::Delete, tx),
        Key::Text(typed) => match shortcut_key(ev, typed, tx).as_str() {
            " " => s.ui.space_held = true,
            "]" => command(s, Command::BringToFront, tx),
            "[" => command(s, Command::SendToBack, tx),
            "n" => command(s, Command::AddNote(NoteColor::Sand), tx),
            "f" => command(s, Command::FitAll, tx),
            "h" => command(s, Command::Flip(FlipAxis::Horizontal), tx),
            "v" => command(s, Command::Flip(FlipAxis::Vertical), tx),
            "g" if ev.mods.alt => command(s, Command::ToggleGrayscale, tx),
            "c" if ev.mods.shift => reset_crop(s, tx),
            "c" => command(s, Command::EnterCrop, tx),
            "i" if s.inspect_selected() => tx.instant(),
            _ => return false,
        },
        _ => return false,
    }
    true
}

/// The key a shortcut is named by. ⌥ changes what a key types, as ⌥G types © on a Mac, so with
/// it held this is what the key types alone.
fn shortcut_key(ev: &KeyEvent, typed: &str, tx: &Tx) -> String {
    match tx.key_base() {
        Some(base) if ev.mods.alt => base.to_string(),
        _ => typed.to_lowercase(),
    }
}
