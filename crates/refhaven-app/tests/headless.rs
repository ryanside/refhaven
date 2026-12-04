//! The real app, headless: its view, poll and key hooks on a Rune runtime over a library in a
//! temporary directory, driven by scripted pointer and key input and drawn by Metal offscreen.
//! Every edit is checked twice, in the scene and in a fresh read of the library from SQLite.

use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use image::{ImageFormat, Rgb, RgbImage};
use refhaven_app::{AppState, QuadCompositor, ReleaseShortcut, WindowMode};
use refhaven_core::{
    Camera, CanvasItem, CanvasItemKind, CanvasOp, CollectionId, Command, CommandOutcome, ItemId,
    Library, MAX_IMAGE_BYTES, NoteColor, Radians, RefId, RefRecord,
};
use refhaven_scene::hit::frame_handles;
use refhaven_scene::{
    FrameHandle, PLACED_EDGE, PLACEMENT_GAP, ResizeHandle, ScreenPt, WorldPt, WorldRect, item_aabb,
    screen_to_world, world_to_screen,
};
use rune::compose::{Compositor, Frame};
use rune::render::{Gpu, OFFSCREEN_FORMAT, Offscreen, Renderer, write_png};
use rune::{Env, Key, KeyEvent, Mods, Runtime, WheelEvent};
use tempfile::TempDir;

const VIEWPORT: (f32, f32) = (1200.0, 800.0);
const SCALE: f32 = 2.0;
const FRAME: f64 = 1.0 / 60.0;
/// The canvas backdrop, `theme::BACKDROP`.
const BACKDROP: [u8; 3] = [0x1a, 0x1a, 0x1c];

/// Six references: a distinct color each, every other one a JPEG, in mixed orientations.
const REFERENCES: [([u8; 3], (u32, u32), ImageFormat); 6] = [
    ([214, 64, 58], (640, 480), ImageFormat::Png),
    ([56, 168, 96], (480, 640), ImageFormat::Jpeg),
    ([58, 112, 226], (800, 500), ImageFormat::Png),
    ([232, 190, 48], (500, 500), ImageFormat::Jpeg),
    ([168, 74, 196], (600, 420), ImageFormat::Png),
    ([40, 184, 196], (420, 600), ImageFormat::Jpeg),
];

/// A picture of one flat color in a light mat, so a decoded image is easy to tell from a card.
fn reference_bytes(index: usize) -> Vec<u8> {
    let (color, (w, h), format) = REFERENCES[index];
    let mat = w.min(h) / 12;
    let picture = RgbImage::from_fn(w, h, |x, y| {
        let in_mat = x < mat || y < mat || x >= w - mat || y >= h - mat;
        if in_mat {
            Rgb([236, 232, 224])
        } else {
            Rgb(color)
        }
    });
    let mut bytes = Cursor::new(Vec::new());
    picture
        .write_to(&mut bytes, format)
        .expect("encode test image");
    bytes.into_inner()
}

fn reference_name(index: usize) -> String {
    let ext = if REFERENCES[index].2 == ImageFormat::Png {
        "png"
    } else {
        "jpg"
    };
    format!("ref-{index}.{ext}")
}

/// A library holding the first `count` references, placed side by side on its first collection
/// the way the library places saved images.
fn library_with_references(count: usize) -> (TempDir, CollectionId) {
    let dir = TempDir::new().expect("temp dir");
    let mut library = Library::open(dir.path()).expect("open library");
    let inbox = library.ensure_default_collection().expect("inbox").id;
    for index in 0..count {
        library
            .apply(Command::SaveImage {
                bytes: reference_bytes(index),
                name: reference_name(index),
                note: None,
                source_url: None,
                collection_id: Some(inbox),
            })
            .expect("save image");
    }
    (dir, inbox)
}

/// The app over the library in `dir`, every image decoded and the first frames drawn.
fn open_app(dir: &Path) -> Runtime<AppState> {
    open_app_in(dir, WindowMode::normal())
}

/// `open_app` with the window in `mode`. Images that fail to decode are left failed.
fn open_app_in(dir: &Path, mode: WindowMode) -> Runtime<AppState> {
    let library = Library::open(dir).expect("open library");
    let mut state = AppState::open(library, mode).expect("open app");
    state.connect_images(Arc::new(|| {}));
    let mut rt = refhaven_app::runtime(state, VIEWPORT, Env::new(true, SCALE));
    settle_images(&mut rt);
    rt
}

/// Waits for every decode the board started, then draws the result.
fn settle_images(rt: &mut Runtime<AppState>) {
    for image in rt.state.decoded_images() {
        let _ = image.wait();
    }
    frames(rt, 3);
}

fn create_collection(library: &mut Library, name: &str) -> CollectionId {
    match library.apply(Command::CreateCollection {
        name: name.to_owned(),
    }) {
        Ok(CommandOutcome::Collection(record)) => record.id,
        other => panic!("expected a collection, got {other:?}"),
    }
}

fn shown_texts(rt: &Runtime<AppState>) -> Vec<String> {
    rt.elements().into_iter().filter_map(|e| e.text).collect()
}

fn toast_text(rt: &Runtime<AppState>) -> String {
    rt.state
        .ui
        .status_toast
        .as_ref()
        .expect("a status toast")
        .text
        .clone()
}

fn frames(rt: &mut Runtime<AppState>, n: usize) {
    for _ in 0..n {
        rt.frame(FRAME);
    }
}

/// The board as SQLite holds it, read through a second connection.
fn stored(dir: &Path, collection: CollectionId) -> Vec<CanvasItem> {
    Library::open(dir)
        .expect("reopen library")
        .load_canvas(collection)
        .expect("load canvas")
        .items
}

fn stored_item(dir: &Path, collection: CollectionId, id: ItemId) -> CanvasItem {
    stored(dir, collection)
        .into_iter()
        .find(|item| item.id == id)
        .expect("item is stored")
}

fn scene_item(rt: &Runtime<AppState>, id: ItemId) -> CanvasItem {
    rt.state
        .scene()
        .item(id)
        .expect("item is on the board")
        .clone()
}

fn sorted(mut items: Vec<CanvasItem>) -> Vec<CanvasItem> {
    items.sort_by_key(|item| item.id);
    items
}

fn scene_items(rt: &Runtime<AppState>) -> Vec<CanvasItem> {
    sorted(rt.state.scene().items().values().cloned().collect())
}

fn key(rt: &mut Runtime<AppState>, key: Key, mods: Mods) {
    rt.key(KeyEvent { key, mods });
    frames(rt, 2);
}

fn type_text(rt: &mut Runtime<AppState>, text: &str) {
    key(rt, Key::Text(text.into()), Mods::default());
}

fn shortcut(rt: &mut Runtime<AppState>, c: char, shift: bool) {
    let mods = Mods {
        cmd: true,
        shift,
        ..Mods::default()
    };
    key(rt, Key::Command(c), mods);
}

fn click(rt: &mut Runtime<AppState>, at: ScreenPt) {
    rt.pointer_move(at.x, at.y);
    rt.pointer_down(at.x, at.y);
    rt.pointer_up(at.x, at.y);
    frames(rt, 2);
}

fn click_key(rt: &mut Runtime<AppState>, element: &str) {
    let (x, y) = rt
        .find(element)
        .unwrap_or_else(|| panic!("{element} is on screen"));
    click(rt, ScreenPt::new(x, y));
}

/// A primary-button drag in eight steps, as a hand would make it.
fn drag(rt: &mut Runtime<AppState>, from: ScreenPt, to: ScreenPt) {
    rt.pointer_move(from.x, from.y);
    rt.pointer_down(from.x, from.y);
    rt.frame(FRAME);
    for step in 1..=8 {
        let t = step as f32 / 8.0;
        rt.pointer_move(from.x + (to.x - from.x) * t, from.y + (to.y - from.y) * t);
        rt.frame(FRAME);
    }
    rt.pointer_up(to.x, to.y);
    frames(rt, 2);
}

fn on_screen(rt: &Runtime<AppState>, world: WorldPt) -> ScreenPt {
    world_to_screen(rt.state.scene().camera(), world)
}

fn images_by_name(rt: &Runtime<AppState>) -> Vec<(String, CanvasItem)> {
    let mut images: Vec<(String, CanvasItem)> = rt
        .state
        .scene()
        .items()
        .values()
        .filter_map(|item| match item.kind {
            CanvasItemKind::Image { ref_id, .. } => {
                let detail = rt.state.library().get_ref(ref_id).expect("ref");
                Some((detail.record.name, item.clone()))
            }
            _ => None,
        })
        .collect();
    images.sort_by(|a, b| a.0.cmp(&b.0));
    images
}

fn notes(items: &[CanvasItem]) -> Vec<&CanvasItem> {
    items
        .iter()
        .filter(|item| matches!(item.kind, CanvasItemKind::Note { .. }))
        .collect()
}

/// A frame of the app drawn by the GPU offscreen, as RGBA rows, saved to `target/test-artifacts`.
struct Shot {
    rgba: Vec<u8>,
    width: u32,
    height: u32,
}

impl Shot {
    /// Draws the frame the way the window does, through the app's compositor.
    fn take(rt: &mut Runtime<AppState>, name: &str) -> Self {
        let mut compositor = QuadCompositor::default();
        let gpu = Gpu::try_with_features(Gpu::instance(), None, compositor.features())
            .expect("a GPU to draw on");
        let mut renderer = Renderer::new(&gpu.device, OFFSCREEN_FORMAT);
        renderer.attach_text(&mut rt.text.atlas);
        let (width, height) = ((VIEWPORT.0 * SCALE) as u32, (VIEWPORT.1 * SCALE) as u32);
        let target = Offscreen::new(&gpu.device, width, height);
        rt.frame(FRAME);
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        compositor.render(&mut Frame {
            device: &gpu.device,
            queue: &gpu.queue,
            encoder: &mut encoder,
            target: &target.view,
            format: OFFSCREEN_FORMAT,
            size: (width, height),
            dt: FRAME,
            update_ms: 0.0,
            rt,
            ui: &mut renderer,
        });
        target.copy(&mut encoder);
        renderer.submit(&gpu.queue, encoder);
        let rgba = target.read(&gpu.device);
        let path = artifacts_dir().join(name);
        write_png(&path, width, height, &rgba).expect("write proof png");
        Self {
            rgba,
            width,
            height,
        }
    }

    /// The pixel under a point in window points.
    fn at(&self, pt: ScreenPt) -> [u8; 3] {
        let (x, y) = ((pt.x * SCALE) as u32, (pt.y * SCALE) as u32);
        let i = ((y * self.width + x) * 4) as usize;
        [self.rgba[i], self.rgba[i + 1], self.rgba[i + 2]]
    }

    /// The share of pixels that aren't the canvas backdrop, and the box they fill.
    fn painted(&self) -> (f64, [u32; 4]) {
        let mut count = 0usize;
        let mut bounds = [u32::MAX, u32::MAX, 0, 0];
        for y in 0..self.height {
            for x in 0..self.width {
                let i = ((y * self.width + x) * 4) as usize;
                let px = [self.rgba[i], self.rgba[i + 1], self.rgba[i + 2]];
                if !near(px, BACKDROP, 6) {
                    count += 1;
                    bounds = [
                        bounds[0].min(x),
                        bounds[1].min(y),
                        bounds[2].max(x),
                        bounds[3].max(y),
                    ];
                }
            }
        }
        (count as f64 / f64::from(self.width * self.height), bounds)
    }
}

fn artifacts_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/test-artifacts")
}

fn near(a: [u8; 3], b: [u8; 3], tolerance: u8) -> bool {
    a.iter().zip(b).all(|(x, y)| x.abs_diff(y) <= tolerance)
}

fn assert_close(a: WorldPt, b: WorldPt, what: &str) {
    assert!(
        (a.x - b.x).abs() < 1e-6 && (a.y - b.y).abs() < 1e-6,
        "{what}: {a:?} != {b:?}"
    );
}

#[test]
fn six_decoded_references_paint_a_clean_arranged_board() {
    let (dir, inbox) = library_with_references(6);
    let mut rt = open_app(dir.path());
    assert_eq!(rt.state.decoded_images().count(), 6);
    assert!(rt.state.decoded_images().all(|image| image.wait().is_ok()));

    shortcut(&mut rt, 'a', false);
    assert_eq!(rt.state.scene().selection().len(), 6);
    click_key(&mut rt, "sel-arrange");
    type_text(&mut rt, "f");
    key(&mut rt, Key::Escape, Mods::default());
    assert!(rt.state.scene().selection().is_empty());

    let images = images_by_name(&rt);
    assert_eq!(images.len(), 6);
    for (a, (_, first)) in images.iter().enumerate() {
        for (_, second) in &images[a + 1..] {
            let (r1, r2) = (item_aabb(first), item_aabb(second));
            let overlap = r1
                .intersection(&r2)
                .is_some_and(|r| r.width() > 1e-6 && r.height() > 1e-6);
            assert!(!overlap, "arranged images overlap");
        }
    }
    assert_eq!(
        sorted(stored(dir.path(), inbox)),
        scene_items(&rt),
        "the arranged layout is what SQLite holds"
    );

    let shot = Shot::take(&mut rt, "canvas_board.png");
    for (index, (name, item)) in images.iter().enumerate() {
        assert_eq!(*name, reference_name(index));
        let center = on_screen(&rt, item.center);
        let (w, h) = (VIEWPORT.0, VIEWPORT.1);
        assert!(
            center.x > 0.0 && center.y > 0.0 && center.x < w && center.y < h,
            "{name} is in view"
        );
        let got = shot.at(center);
        assert!(
            near(got, REFERENCES[index].0, 14),
            "{name} paints its own pixels at its center: got {got:?}, want {:?}",
            REFERENCES[index].0
        );
    }
    let (share, bounds) = shot.painted();
    assert!(
        share > 0.25,
        "the board fills the frame, painted {share:.3}"
    );
    assert!(bounds[2] - bounds[0] > shot.width / 2 && bounds[3] - bounds[1] > shot.height / 2);
}

#[test]
fn dragging_an_image_moves_it_and_saves_the_exact_spot() {
    let (dir, inbox) = library_with_references(3);
    let mut rt = open_app(dir.path());
    type_text(&mut rt, "f");
    let before = scene_items(&rt);
    let (_, target) = images_by_name(&rt).remove(1);
    let zoom = rt.state.scene().camera().zoom;

    let from = on_screen(&rt, target.center);
    let to = ScreenPt::new(from.x + 150.0, from.y + 90.0);
    drag(&mut rt, from, to);

    let moved = scene_item(&rt, target.id);
    let expected = WorldPt::new(
        target.center.x + 150.0 / zoom,
        target.center.y + 90.0 / zoom,
    );
    assert!(
        (moved.center.x - expected.x).abs() < 1e-3 && (moved.center.y - expected.y).abs() < 1e-3,
        "moved to {:?}, want {expected:?}",
        moved.center
    );
    assert_eq!((moved.width, moved.height), (target.width, target.height));
    assert_eq!(
        rt.state
            .scene()
            .selection()
            .iter()
            .copied()
            .collect::<Vec<_>>(),
        vec![target.id]
    );

    let saved = stored_item(dir.path(), inbox, target.id);
    assert_eq!(saved, moved, "SQLite holds the exact moved item");
    for item in before.iter().filter(|item| item.id != target.id) {
        assert_eq!(
            stored_item(dir.path(), inbox, item.id),
            *item,
            "the others stay put"
        );
    }
}

#[test]
fn marquee_resize_undo_and_redo_each_reach_sqlite() {
    let (dir, inbox) = library_with_references(3);
    let mut rt = open_app(dir.path());
    type_text(&mut rt, "f");
    let images = images_by_name(&rt);
    let (first, second, third) = (&images[0].1, &images[1].1, &images[2].1);
    let original = scene_items(&rt);

    // From empty canvas above and left of the first image to the middle of the second.
    let corner = item_aabb(first).min;
    let start = on_screen(&rt, corner);
    let start = ScreenPt::new(start.x - 24.0, start.y - 24.0);
    let end = on_screen(&rt, second.center);
    drag(&mut rt, start, end);
    let selection: Vec<ItemId> = rt.state.scene().selection().iter().copied().collect();
    let mut want = vec![first.id, second.id];
    want.sort();
    assert_eq!(
        selection, want,
        "the marquee takes the two images it touches"
    );
    assert!(!rt.state.scene().selection().contains(&third.id));

    // Drag the frame's bottom-right handle out: both images grow by one factor about the
    // frame's top-left corner, keeping their shapes.
    let frame = rt.state.scene().selection_frame().expect("frame");
    let camera = rt.state.scene().camera();
    let (_, se) = frame_handles(frame, camera)
        .find(|(handle, _)| *handle == FrameHandle::Resize(ResizeHandle::Se))
        .expect("se handle");
    let anchor = WorldPt::new(
        frame.center.x - frame.width / 2.0,
        frame.center.y - frame.height / 2.0,
    );
    drag(&mut rt, se, ScreenPt::new(se.x + 120.0, se.y + 60.0));

    let resized_first = scene_item(&rt, first.id);
    let resized_second = scene_item(&rt, second.id);
    let k = resized_first.width / first.width;
    assert!(k > 1.05, "the images grew, by {k}");
    for (before, after) in [(first, &resized_first), (second, &resized_second)] {
        assert!((after.width - before.width * k).abs() < 1e-6);
        assert!((after.height - before.height * k).abs() < 1e-6);
        let center = WorldPt::new(
            anchor.x + (before.center.x - anchor.x) * k,
            anchor.y + (before.center.y - anchor.y) * k,
        );
        assert_close(after.center, center, "scaled about the frame's corner");
    }
    assert_eq!(
        scene_item(&rt, third.id),
        *third,
        "the unselected image is untouched"
    );
    let resized = scene_items(&rt);
    assert_eq!(
        sorted(stored(dir.path(), inbox)),
        resized,
        "SQLite holds the resize"
    );

    shortcut(&mut rt, 'z', false);
    assert_eq!(scene_items(&rt), original, "undo restores the exact layout");
    assert_eq!(
        sorted(stored(dir.path(), inbox)),
        original,
        "and writes it back"
    );

    shortcut(&mut rt, 'z', true);
    assert_eq!(scene_items(&rt), resized, "redo reapplies the exact resize");
    assert_eq!(
        sorted(stored(dir.path(), inbox)),
        resized,
        "and writes it again"
    );
}

#[test]
fn notes_take_text_and_color_and_group_then_ungroup() {
    let (dir, inbox) = library_with_references(2);
    let mut rt = open_app(dir.path());
    type_text(&mut rt, "f");
    let first_image = images_by_name(&rt).remove(0).1;

    type_text(&mut rt, "n");
    let note_id = rt.state.ui.editing_note.expect("N starts a note");
    assert!(
        rt.find(refhaven_app::NOTE_EDITOR).is_some(),
        "the note's text field is up"
    );
    type_text(&mut rt, "Warm rim light, cool fill");
    key(&mut rt, Key::Escape, Mods::default());
    assert_eq!(rt.state.ui.editing_note, None, "Escape finishes the note");
    let note = stored_item(dir.path(), inbox, note_id);
    assert_eq!(
        note.kind,
        CanvasItemKind::Note {
            text: "Warm rim light, cool fill".into(),
            color: NoteColor::Sand,
        }
    );

    click_key(&mut rt, "swatch-sky");
    let note = stored_item(dir.path(), inbox, note_id);
    assert!(matches!(
        note.kind,
        CanvasItemKind::Note {
            color: NoteColor::Sky,
            ..
        }
    ));
    assert_eq!(note, scene_item(&rt, note_id));

    // Set the note under the first image, then sweep a marquee over the two of them.
    let image_box = item_aabb(&first_image);
    let below = WorldPt::new(
        image_box.center().x,
        image_box.max.y + note.height / 2.0 + 30.0,
    );
    let (from, to) = (on_screen(&rt, note.center), on_screen(&rt, below));
    drag(&mut rt, from, to);
    let note = scene_item(&rt, note_id);
    assert_close(note.center, below, "the note lands below the image");
    assert_eq!(stored_item(dir.path(), inbox, note_id), note);

    let from = on_screen(&rt, image_box.min);
    let to = on_screen(&rt, note.center);
    drag(&mut rt, ScreenPt::new(from.x - 20.0, from.y - 20.0), to);
    let mut want = vec![first_image.id, note_id];
    want.sort();
    assert_eq!(
        rt.state
            .scene()
            .selection()
            .iter()
            .copied()
            .collect::<Vec<_>>(),
        want
    );

    shortcut(&mut rt, 'g', false);
    let items = stored(dir.path(), inbox);
    let groups: Vec<&CanvasItem> = items.iter().filter(|item| item.is_group()).collect();
    assert_eq!(groups.len(), 1, "one group is stored");
    for id in [first_image.id, note_id] {
        assert_eq!(
            stored_item(dir.path(), inbox, id).parent,
            Some(groups[0].id)
        );
    }
    assert_eq!(sorted(items), scene_items(&rt));

    click_key(&mut rt, "sel-ungroup");
    let items = stored(dir.path(), inbox);
    assert!(
        items
            .iter()
            .all(|item| !item.is_group() && item.parent.is_none())
    );
    assert_eq!(sorted(items), scene_items(&rt));
    assert_eq!(
        rt.state
            .scene()
            .selection()
            .iter()
            .copied()
            .collect::<Vec<_>>(),
        want
    );

    rt.pointer_move(VIEWPORT.0 - 40.0, 160.0);
    frames(&mut rt, 30);
    let shot = Shot::take(&mut rt, "canvas_notes_selection.png");
    let paper = [0xbf, 0xd8, 0xf2];
    let inside = WorldPt::new(
        note.center.x + note.width * 0.35,
        note.center.y + note.height * 0.3,
    );
    let got = shot.at(on_screen(&rt, inside));
    assert!(
        near(got, paper, 6),
        "the note paints sky paper, got {got:?}"
    );
    let frame = rt.state.scene().selection_frame().expect("frame");
    let (_, nw) = frame_handles(frame, rt.state.scene().camera())
        .find(|(handle, _)| *handle == FrameHandle::Resize(ResizeHandle::Nw))
        .expect("nw handle");
    assert!(
        near(shot.at(nw), [255, 255, 255], 10),
        "the selection's handles are drawn"
    );
    assert!(rt.find("selection-bar").is_some());
}

#[test]
fn collections_keep_their_own_boards_and_cameras() {
    let (dir, inbox) = library_with_references(2);
    let mut rt = open_app(dir.path());
    type_text(&mut rt, "f");
    let inbox_camera = rt.state.scene().camera();
    let inbox_items = scene_items(&rt);

    click_key(&mut rt, "collections");
    click_key(&mut rt, "collection-new");
    type_text(&mut rt, "Moodboard");
    key(&mut rt, Key::Enter, Mods::default());
    let moodboard = rt.state.active_collection();
    assert_ne!(moodboard, inbox);
    assert_eq!(rt.state.active_collection_name(), "Moodboard");
    assert!(
        rt.state.scene().items().is_empty(),
        "a new collection starts empty"
    );

    type_text(&mut rt, "n");
    type_text(&mut rt, "Palette ideas");
    key(&mut rt, Key::Escape, Mods::default());
    rt.wheel_event(
        WheelEvent::new(-140.0, -60.0)
            .at(600.0, 400.0)
            .precise(true),
    );
    frames(&mut rt, 2);
    let moodboard_camera = rt.state.scene().camera();
    assert_ne!(
        moodboard_camera.origin, inbox_camera.origin,
        "a trackpad scroll pans"
    );
    assert!(
        (moodboard_camera.zoom - 1.0).abs() < 1e-9,
        "and doesn't zoom"
    );

    click_key(&mut rt, "collections");
    click_key(&mut rt, "collection-0");
    assert_eq!(rt.state.active_collection(), inbox);
    assert_eq!(
        rt.state.scene().camera(),
        inbox_camera,
        "the inbox's view comes back"
    );
    assert_eq!(scene_items(&rt), inbox_items, "with its own items");

    let library = Library::open(dir.path()).expect("reopen");
    let collections = library.list_collections().expect("collections");
    assert_eq!(collections.len(), 2);
    let inbox_saved = library.load_canvas(inbox).expect("inbox");
    let moodboard_saved = library.load_canvas(moodboard).expect("moodboard");
    assert_eq!(inbox_saved.collection.camera, inbox_camera);
    assert_eq!(moodboard_saved.collection.camera, moodboard_camera);
    assert_eq!(sorted(inbox_saved.items), inbox_items);
    assert!(notes(&inbox_items).is_empty());
    let saved_notes = notes(&moodboard_saved.items);
    assert_eq!(moodboard_saved.items.len(), 1);
    assert!(matches!(
        &saved_notes[0].kind,
        CanvasItemKind::Note { text, .. } if text == "Palette ideas"
    ));
}

#[test]
fn dropped_files_land_in_a_row_at_the_drop_point() {
    let (dir, inbox) = library_with_references(1);
    let mut rt = open_app(dir.path());
    let before = scene_items(&rt);

    let downloads = TempDir::new().expect("temp dir");
    let mut paths = Vec::new();
    for index in [2, 3] {
        let path = downloads.path().join(reference_name(index));
        std::fs::write(&path, reference_bytes(index)).expect("write image");
        paths.push(path);
    }
    let text = downloads.path().join("notes.txt");
    std::fs::write(&text, "not a picture").expect("write text");
    paths.push(text);

    let at = ScreenPt::new(900.0, 300.0);
    let drop = screen_to_world(rt.state.scene().camera(), at);
    rt.drop_files(paths, Some((at.x, at.y)));
    frames(&mut rt, 2);

    let added: Vec<CanvasItem> = scene_items(&rt)
        .into_iter()
        .filter(|item| !before.contains(item))
        .collect();
    assert_eq!(added.len(), 2, "the two images land, the text file doesn't");
    let mut row: Vec<&CanvasItem> = added.iter().collect();
    row.sort_by(|a, b| a.center.x.total_cmp(&b.center.x));
    for item in &row {
        assert!(
            (item.center.y - drop.y).abs() < 1e-6,
            "the row sits on the drop point"
        );
        assert!((item.width.max(item.height) - PLACED_EDGE).abs() < 1e-6);
    }
    let left = row[0].center.x - row[0].width / 2.0;
    let right = row[1].center.x + row[1].width / 2.0;
    assert!(
        ((left + right) / 2.0 - drop.x).abs() < 1e-6,
        "and is centered on it"
    );
    let gap = (row[1].center.x - row[1].width / 2.0) - (row[0].center.x + row[0].width / 2.0);
    assert!(
        (gap - PLACEMENT_GAP).abs() < 1e-6,
        "side by side, a gap apart"
    );
    let selected: Vec<ItemId> = rt.state.scene().selection().iter().copied().collect();
    let mut want: Vec<ItemId> = added.iter().map(|item| item.id).collect();
    want.sort();
    assert_eq!(selected, want, "the dropped images come in selected");
    assert_eq!(sorted(stored(dir.path(), inbox)), scene_items(&rt));
    let toast = rt.state.ui.status_toast.as_ref().expect("a status toast");
    assert_eq!(toast.text, "Added 2 images · skipped 1 other file");

    for image in rt.state.decoded_images() {
        image.wait().expect("decode");
    }
    frames(&mut rt, 2);
    let names: Vec<String> = images_by_name(&rt)
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    assert_eq!(names, ["ref-0.png", "ref-2.png", "ref-3.jpg"]);
}

/// A PNG of one flat color.
fn flat_png(color: [u8; 3], width: u32, height: u32) -> Vec<u8> {
    let mut bytes = Cursor::new(Vec::new());
    RgbImage::from_pixel(width, height, Rgb(color))
        .write_to(&mut bytes, ImageFormat::Png)
        .expect("encode test image");
    bytes.into_inner()
}

fn save_into(
    library: &mut Library,
    collection: CollectionId,
    bytes: Vec<u8>,
    name: &str,
) -> RefRecord {
    match library.apply(Command::SaveImage {
        bytes,
        name: name.to_owned(),
        note: None,
        source_url: None,
        collection_id: Some(collection),
    }) {
        Ok(CommandOutcome::ImageSaved { record, .. }) => record,
        other => panic!("expected a saved image, got {other:?}"),
    }
}

fn ref_of(item: &CanvasItem) -> RefId {
    match item.kind {
        CanvasItemKind::Image { ref_id, .. } => ref_id,
        _ => panic!("{item:?} is not an image"),
    }
}

#[test]
fn a_write_the_library_refuses_puts_the_board_back_as_sqlite_holds_it() {
    let (dir, inbox) = library_with_references(2);
    let mut rt = open_app(dir.path());
    type_text(&mut rt, "f");
    let images = images_by_name(&rt);
    let (taken, kept) = (images[0].1.clone(), images[1].1.clone());

    // Another writer moves the first image onto a board of its own.
    let mut other = Library::open(dir.path()).expect("second connection");
    let elsewhere = create_collection(&mut other, "Elsewhere");
    other
        .apply(Command::ApplyCanvas {
            collection_id: inbox,
            ops: vec![CanvasOp::Remove(taken.id)],
        })
        .expect("take the image off the inbox");
    other
        .apply(Command::ApplyCanvas {
            collection_id: elsewhere,
            ops: vec![CanvasOp::Upsert(taken.clone())],
        })
        .expect("put it elsewhere");

    let from = on_screen(&rt, taken.center);
    drag(&mut rt, from, ScreenPt::new(from.x + 60.0, from.y + 40.0));

    let toast = toast_text(&rt);
    assert!(toast.starts_with("Couldn't save the board"), "{toast}");
    assert_eq!(
        scene_items(&rt),
        sorted(stored(dir.path(), inbox)),
        "the board shows what SQLite holds"
    );
    assert!(rt.state.scene().item(taken.id).is_none());
    assert!(
        !rt.state.scene().can_undo(),
        "no undo step for an edit SQLite refused"
    );

    let from = on_screen(&rt, kept.center);
    drag(&mut rt, from, ScreenPt::new(from.x + 60.0, from.y + 40.0));
    assert_ne!(scene_item(&rt, kept.id).center, kept.center);
    assert_eq!(
        scene_items(&rt),
        sorted(stored(dir.path(), inbox)),
        "later edits save as before"
    );
}

#[test]
fn closing_mid_edit_saves_the_note_and_the_moved_view() {
    let (dir, inbox) = library_with_references(1);
    let mut rt = open_app(dir.path());
    type_text(&mut rt, "n");
    let note_id = rt.state.ui.editing_note.expect("N starts a note");
    type_text(&mut rt, "Half a thought");
    rt.wheel_event(WheelEvent::new(-140.0, -60.0).at(80.0, 700.0).precise(true));
    frames(&mut rt, 2);
    let camera = rt.state.scene().camera();
    let unsaved = Library::open(dir.path())
        .expect("reopen")
        .load_canvas(inbox)
        .expect("load");
    assert_ne!(
        unsaved.collection.camera, camera,
        "the pan hasn't settled into SQLite yet"
    );
    assert_eq!(rt.state.ui.editing_note, Some(note_id), "the note is open");

    drop(rt);

    let saved = Library::open(dir.path())
        .expect("reopen")
        .load_canvas(inbox)
        .expect("load");
    assert_eq!(saved.collection.camera, camera);
    let note = saved
        .items
        .iter()
        .find(|item| item.id == note_id)
        .expect("the note is stored");
    assert_eq!(
        note.kind,
        CanvasItemKind::Note {
            text: "Half a thought".into(),
            color: NoteColor::Sand,
        }
    );
}

#[test]
fn opening_a_board_with_a_trashed_member_keeps_its_group_in_sqlite() {
    let (dir, inbox) = library_with_references(1);
    let mut library = Library::open(dir.path()).expect("open library");
    let image = library.load_canvas(inbox).expect("load").items.remove(0);
    let ref_id = ref_of(&image);
    let group_id = ItemId::new();
    let image = CanvasItem {
        parent: Some(group_id),
        ..image
    };
    let note = CanvasItem {
        id: ItemId::new(),
        parent: Some(group_id),
        center: WorldPt::new(image.center.x + image.width, image.center.y),
        width: 200.0,
        height: 100.0,
        rotation: Radians::ZERO,
        z: refhaven_scene::key_after(Some(&image.z)).expect("a key above"),
        kind: CanvasItemKind::Note {
            text: "lit from the left".into(),
            color: NoteColor::Sage,
        },
    };
    let bounds = WorldRect::union_all([item_aabb(&image), item_aabb(&note)]).expect("two members");
    let group = CanvasItem {
        id: group_id,
        parent: None,
        center: bounds.center(),
        width: bounds.width(),
        height: bounds.height(),
        rotation: Radians::ZERO,
        z: image.z.clone(),
        kind: CanvasItemKind::Group { label: None },
    };
    library
        .apply(Command::ApplyCanvas {
            collection_id: inbox,
            ops: vec![
                CanvasOp::Upsert(group),
                CanvasOp::Upsert(image),
                CanvasOp::Upsert(note),
            ],
        })
        .expect("group the image and a note");
    let grouped = sorted(stored(dir.path(), inbox));
    library
        .apply(Command::TrashRef { id: ref_id })
        .expect("trash the image");

    let rt = open_app(dir.path());
    assert_eq!(
        rt.state.scene().items().len(),
        1,
        "only the note shows while its image is in the trash"
    );
    drop(rt);

    library
        .apply(Command::RestoreRef { id: ref_id })
        .expect("restore the image");
    assert_eq!(
        sorted(stored(dir.path(), inbox)),
        grouped,
        "SQLite still holds the group"
    );
    let rt = open_app(dir.path());
    assert_eq!(scene_items(&rt), grouped, "and the board shows it whole");
}

#[test]
fn a_file_over_the_size_limit_is_turned_away_unread_and_the_rest_land() {
    use std::os::unix::fs::PermissionsExt;

    let (dir, inbox) = library_with_references(0);
    let mut rt = open_app(dir.path());
    let downloads = TempDir::new().expect("temp dir");
    let huge = downloads.path().join("huge.png");
    std::fs::File::create(&huge)
        .and_then(|file| file.set_len(MAX_IMAGE_BYTES as u64 + 1))
        .expect("a sparse oversized file");
    // Unreadable, so only its size can turn it away.
    std::fs::set_permissions(&huge, std::fs::Permissions::from_mode(0o000)).expect("chmod");
    let mut paths = Vec::new();
    for index in [2, 3] {
        let path = downloads.path().join(reference_name(index));
        std::fs::write(&path, reference_bytes(index)).expect("write image");
        paths.push(path);
    }
    paths.insert(1, huge);

    rt.drop_files(paths, Some((600.0, 400.0)));
    frames(&mut rt, 2);

    assert_eq!(toast_text(&rt), "Added 2 images · 1 over the 50 MB limit");
    assert_eq!(rt.state.scene().items().len(), 2);
    assert_eq!(sorted(stored(dir.path(), inbox)), scene_items(&rt));
}

#[test]
fn decoded_images_follow_what_the_board_shows() {
    let (dir, _inbox) = library_with_references(3);
    let mut rt = open_app(dir.path());
    type_text(&mut rt, "f");
    assert_eq!(rt.state.decoded_images().count(), 3);

    let (_, doomed) = images_by_name(&rt).remove(0);
    let at = on_screen(&rt, doomed.center);
    click(&mut rt, at);
    key(&mut rt, Key::Delete, Mods::default());
    assert!(rt.state.scene().item(doomed.id).is_none());
    assert_eq!(
        rt.state.decoded_images().count(),
        2,
        "a deleted image's pixels go"
    );

    shortcut(&mut rt, 'z', false);
    settle_images(&mut rt);
    assert_eq!(
        rt.state.decoded_images().count(),
        3,
        "undo brings them back"
    );
    assert!(
        rt.state
            .image_for(ref_of(&doomed))
            .is_some_and(|image| image.wait().is_ok())
    );

    click_key(&mut rt, "collections");
    click_key(&mut rt, "collection-new");
    type_text(&mut rt, "Empty");
    key(&mut rt, Key::Enter, Mods::default());
    assert_eq!(
        rt.state.decoded_images().count(),
        0,
        "another board lets go of this one's pixels"
    );

    click_key(&mut rt, "collections");
    click_key(&mut rt, "collection-0");
    settle_images(&mut rt);
    assert_eq!(rt.state.decoded_images().count(), 3);
}

#[test]
fn a_panorama_wider_than_8192_px_decodes_scaled_to_fit() {
    let color = [40, 120, 200];
    let dir = TempDir::new().expect("temp dir");
    let mut library = Library::open(dir.path()).expect("open library");
    let inbox = library.ensure_default_collection().expect("inbox").id;
    save_into(
        &mut library,
        inbox,
        flat_png(color, 9000, 300),
        "panorama.png",
    );
    drop(library);

    let mut rt = open_app(dir.path());
    let decoded: Vec<_> = rt
        .state
        .decoded_images()
        .map(|image| image.wait().map_err(|e| e.to_string()))
        .collect();
    let [Ok([width, height])] = decoded[..] else {
        panic!("the panorama decodes: {decoded:?}");
    };
    assert_eq!(width, 8192, "scaled to the widest texture");
    assert_eq!(height, 273, "keeping its shape");

    type_text(&mut rt, "f");
    let shot = Shot::take(&mut rt, "canvas_panorama.png");
    let (_, item) = images_by_name(&rt).remove(0);
    let got = shot.at(on_screen(&rt, item.center));
    assert!(near(got, color, 14), "the panorama paints, got {got:?}");
}

#[test]
fn an_image_that_wont_decode_says_so_apart_from_a_missing_one() {
    let dir = TempDir::new().expect("temp dir");
    let mut library = Library::open(dir.path()).expect("open library");
    let inbox = library.ensure_default_collection().expect("inbox").id;
    let mut broken = reference_bytes(0);
    broken.truncate(broken.len() / 2);
    save_into(&mut library, inbox, broken, "broken.png");
    let gone = save_into(&mut library, inbox, reference_bytes(2), "gone.png");
    std::fs::remove_file(&gone.blob_path).expect("lose the original");
    drop(library);

    let mut rt = open_app(dir.path());
    type_text(&mut rt, "f");
    let texts = shown_texts(&rt);
    assert!(texts.iter().any(|t| t == "Can't decode image"), "{texts:?}");
    assert!(texts.iter().any(|t| t == "Missing image"), "{texts:?}");
}

#[test]
fn click_through_waits_for_the_shortcut_that_turns_it_off() {
    let (dir, _) = library_with_references(0);
    let mut rt = open_app_in(dir.path(), WindowMode::overlay());

    click_key(&mut rt, "click-through");
    assert!(
        !rt.state.window.click_through,
        "no way back, so no click-through"
    );
    assert!(toast_text(&rt).contains("⌘⇧L"), "{}", toast_text(&rt));

    rt.state.window.release_shortcut =
        ReleaseShortcut::Failed("shortcut is already registered".into());
    click_key(&mut rt, "click-through");
    assert!(!rt.state.window.click_through);
    assert!(
        toast_text(&rt).contains("shortcut is already registered"),
        "{}",
        toast_text(&rt)
    );

    rt.state.window.release_shortcut = ReleaseShortcut::Registered;
    click_key(&mut rt, "click-through");
    assert!(rt.state.window.click_through);
    click_key(&mut rt, "click-through");
    assert!(!rt.state.window.click_through);
}

#[test]
fn space_pan_lets_go_when_the_window_loses_focus_or_on_escape() {
    let (dir, _) = library_with_references(1);
    let mut rt = open_app(dir.path());
    rt.window_focus(true);
    type_text(&mut rt, " ");
    assert!(rt.state.ui.space_held);
    rt.window_focus(false);
    frames(&mut rt, 2);
    assert!(!rt.state.ui.space_held, "the key-up went to another window");

    rt.window_focus(true);
    type_text(&mut rt, " ");
    key(&mut rt, Key::Escape, Mods::default());
    assert!(!rt.state.ui.space_held);
}

#[test]
fn failed_flush_keeps_active_note_draft_so_a_later_flush_saves_it() {
    let (dir, inbox) = library_with_references(0);
    let mut rt = open_app(dir.path());
    type_text(&mut rt, "n");
    type_text(&mut rt, "Do not lose this draft");
    frames(&mut rt, 2);

    let note_id = rt.state.ui.editing_note.expect("note is being edited");
    let conflict_item = rt
        .state
        .scene()
        .item(note_id)
        .expect("note in scene")
        .clone();
    let mut other = Library::open(dir.path()).expect("second connection");
    let second = create_collection(&mut other, "Detour");
    other
        .apply(Command::ApplyCanvas {
            collection_id: second,
            ops: vec![CanvasOp::Upsert(conflict_item)],
        })
        .expect("claim note id on second collection so inbox upsert fails");

    assert!(
        !rt.state.flush(),
        "first flush fails while note id lives elsewhere"
    );
    assert_eq!(
        rt.state.ui.editing_note,
        Some(note_id),
        "editor stays open when flush fails"
    );
    assert_eq!(rt.state.ui.note_draft.text, "Do not lose this draft");

    other
        .apply(Command::ApplyCanvas {
            collection_id: second,
            ops: vec![CanvasOp::Remove(note_id)],
        })
        .expect("clear conflict on second collection");
    assert!(
        rt.state.flush(),
        "retry flush succeeds with the preserved draft"
    );
    assert_eq!(rt.state.ui.editing_note, None);

    let stored_note = other
        .load_canvas(inbox)
        .expect("reload inbox")
        .items
        .into_iter()
        .find(|i| i.id == note_id)
        .expect("saved note exists");
    assert!(
        matches!(&stored_note.kind, CanvasItemKind::Note { text, .. } if text == "Do not lose this draft"),
        "stored note kept the draft: {stored_note:?}"
    );
}

#[test]
fn moving_a_surviving_note_while_its_grouped_image_is_trashed_keeps_the_group() {
    let (dir, inbox) = library_with_references(1);
    let mut rt = open_app(dir.path());
    type_text(&mut rt, "n");
    type_text(&mut rt, "Grouped note");
    key(&mut rt, Key::Escape, Mods::default());
    frames(&mut rt, 2);

    shortcut(&mut rt, 'a', false);
    shortcut(&mut rt, 'g', false);
    frames(&mut rt, 2);
    assert_eq!(
        rt.state
            .scene()
            .items()
            .values()
            .filter(|i| i.is_group())
            .count(),
        1,
        "group created before trashing"
    );

    let image_ref = ref_of(&images_by_name(&rt)[0].1);
    let note_id = rt
        .state
        .scene()
        .items()
        .values()
        .find(|i| matches!(i.kind, CanvasItemKind::Note { .. }))
        .expect("note exists")
        .id;
    drop(rt);

    let mut lib = Library::open(dir.path()).expect("open library");
    lib.apply(Command::TrashRef { id: image_ref })
        .expect("trash grouped image");
    drop(lib);

    let mut rt = open_app(dir.path());
    let before = rt.state.scene().item(note_id).expect("note visible").center;
    let at = on_screen(&rt, before);
    drag(&mut rt, at, ScreenPt::new(at.x + 60.0, at.y + 40.0));
    let after = rt.state.scene().item(note_id).expect("note moved").center;
    assert!((after.x - before.x).abs() > 10.0, "note moved on screen");
    drop(rt);

    let mut lib = Library::open(dir.path()).expect("open library");
    lib.apply(Command::RestoreRef { id: image_ref })
        .expect("restore grouped image");
    drop(lib);

    let rt = open_app(dir.path());
    let groups: Vec<_> = rt
        .state
        .scene()
        .items()
        .values()
        .filter(|i| i.is_group())
        .collect();
    assert_eq!(groups.len(), 1, "the group survived editing the note");
    let moved_note = rt.state.scene().item(note_id).expect("note still present");
    assert_eq!(moved_note.parent, Some(groups[0].id));
    assert!((moved_note.center.x - after.x).abs() < 1e-6);
    assert_eq!(stored(dir.path(), inbox).len(), 3);
}

#[test]
fn failed_reload_when_active_collection_vanishes_clears_rejected_edit_and_undo() {
    let (dir, inbox) = library_with_references(1);
    let mut rt = open_app(dir.path());

    let mut other = Library::open(dir.path()).expect("second connection");
    let fallback = create_collection(&mut other, "Fallback");
    other
        .apply(Command::DeleteCollection { id: inbox })
        .expect("delete active collection externally");
    drop(other);

    shortcut(&mut rt, 'a', false);
    key(&mut rt, Key::Delete, Mods::default());
    frames(&mut rt, 2);
    assert_eq!(
        rt.state.active_collection(),
        fallback,
        "switches to the surviving collection instead of keeping rejected edits"
    );
    assert!(rt.state.scene().items().is_empty());
    assert!(!rt.state.scene().can_undo());
}

#[test]
fn failed_open_on_corrupted_board_does_not_overwrite_saved_camera() {
    let (dir, inbox) = library_with_references(1);
    let saved_camera = Camera {
        origin: WorldPt::new(240.0, -135.0),
        zoom: 2.25,
    };
    let mut lib = Library::open(dir.path()).expect("open library");
    lib.apply(Command::SaveCamera {
        collection_id: inbox,
        camera: saved_camera,
    })
    .expect("save custom camera");
    let item = lib
        .load_canvas(inbox)
        .expect("load inbox")
        .items
        .into_iter()
        .next()
        .expect("one image item");
    drop(lib);

    let db_path = dir.path().join("library.sqlite3");
    let bad_payload = format!(
        r#"{{"kind":"image","ref_id":"{}","crop":{{"x":null,"y":0,"w":1,"h":1}},"flip_x":false,"flip_y":false,"grayscale":false,"opacity":1.0}}"#,
        ref_of(&item)
    );
    let status = std::process::Command::new("sqlite3")
        .arg(&db_path)
        .arg(format!(
            "UPDATE canvas_items SET payload_json = '{}' WHERE id = '{}';",
            bad_payload.replace('\'', "''"),
            item.id
        ))
        .status()
        .expect("run sqlite3 to simulate legacy corrupt crop");
    assert!(status.success());

    let lib = Library::open(dir.path()).expect("open library");
    assert!(
        AppState::open(lib, WindowMode::normal()).is_err(),
        "corrupted crop fails open cleanly"
    );

    let verify = Library::open(dir.path()).expect("reopen library");
    assert_eq!(
        verify
            .get_collection(inbox)
            .expect("collection intact")
            .camera,
        saved_camera,
        "failed startup did not overwrite saved camera"
    );
}

#[test]
fn flushing_an_emptied_grouped_note_dissolves_the_group_in_sqlite() {
    let (dir, inbox) = library_with_references(1);
    let mut rt = open_app(dir.path());
    type_text(&mut rt, "n");
    type_text(&mut rt, "Temporary note");
    key(&mut rt, Key::Escape, Mods::default());
    frames(&mut rt, 2);

    shortcut(&mut rt, 'a', false);
    shortcut(&mut rt, 'g', false);
    frames(&mut rt, 2);
    assert_eq!(stored(dir.path(), inbox).len(), 3, "image, note, and group");

    let note_id = rt
        .state
        .scene()
        .items()
        .values()
        .find(|i| matches!(i.kind, CanvasItemKind::Note { .. }))
        .expect("note exists")
        .id;
    let note_at = on_screen(&rt, rt.state.scene().item(note_id).unwrap().center);
    click(&mut rt, note_at);
    click(&mut rt, note_at);
    frames(&mut rt, 2);
    assert_eq!(rt.state.ui.editing_note, Some(note_id));

    rt.state.ui.note_draft.text.clear();
    assert!(rt.state.flush(), "flushing emptied grouped note succeeds");

    let items = stored(dir.path(), inbox);
    assert_eq!(items.len(), 1, "note and two-member group both removed");
    assert!(items[0].parent.is_none(), "surviving image parent cleared");
    assert_eq!(sorted(items), scene_items(&rt));
}

#[test]
fn undoing_a_deleted_surviving_member_keeps_its_hidden_group_parent() {
    let (dir, inbox) = library_with_references(1);
    let mut rt = open_app(dir.path());
    type_text(&mut rt, "n");
    type_text(&mut rt, "Surviving note");
    key(&mut rt, Key::Escape, Mods::default());
    frames(&mut rt, 2);

    shortcut(&mut rt, 'a', false);
    shortcut(&mut rt, 'g', false);
    frames(&mut rt, 2);

    let image_ref = ref_of(&images_by_name(&rt)[0].1);
    let note_id = rt
        .state
        .scene()
        .items()
        .values()
        .find(|i| matches!(i.kind, CanvasItemKind::Note { .. }))
        .expect("note exists")
        .id;
    drop(rt);

    let mut lib = Library::open(dir.path()).expect("open library");
    lib.apply(Command::TrashRef { id: image_ref })
        .expect("trash grouped image");
    drop(lib);

    let mut rt = open_app(dir.path());
    let at = on_screen(&rt, rt.state.scene().item(note_id).unwrap().center);
    click(&mut rt, at);
    key(&mut rt, Key::Delete, Mods::default());
    frames(&mut rt, 2);
    assert!(rt.state.scene().item(note_id).is_none());

    shortcut(&mut rt, 'z', false);
    frames(&mut rt, 2);
    assert!(rt.state.scene().item(note_id).is_some());
    drop(rt);

    let mut lib = Library::open(dir.path()).expect("open library");
    lib.apply(Command::RestoreRef { id: image_ref })
        .expect("restore grouped image");
    drop(lib);

    let rt = open_app(dir.path());
    let groups: Vec<_> = rt
        .state
        .scene()
        .items()
        .values()
        .filter(|i| i.is_group())
        .collect();
    assert_eq!(groups.len(), 1, "group reunited after delete+undo+restore");
    assert_eq!(
        rt.state.scene().item(note_id).expect("note").parent,
        Some(groups[0].id)
    );
    assert_eq!(stored(dir.path(), inbox).len(), 3);
}
