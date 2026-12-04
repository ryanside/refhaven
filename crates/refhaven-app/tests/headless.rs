//! The real app, headless: its view, poll and key hooks on a Rune runtime over a library in a
//! temporary directory, driven by scripted pointer and key input and drawn by Metal offscreen.
//! Every edit is checked twice, in the scene and in a fresh read of the library from SQLite.

use std::f64::consts::PI;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use image::codecs::gif::{GifEncoder, Repeat};
use image::{Delay, ImageFormat, Rgb, RgbImage, Rgba, RgbaImage};
use refhaven_app::{AppState, QuadCompositor, ReleaseShortcut, WindowMode};
use refhaven_core::{
    Camera, CanvasItem, CanvasItemKind, CanvasOp, CollectionId, Command, CommandOutcome, ItemId,
    Library, MAX_IMAGE_BYTES, NoteColor, Radians, RefId, RefRecord,
};
use refhaven_scene::hit::frame_handles;
use refhaven_scene::{
    FrameHandle, Interaction, MIN_ZOOM, NormalizedRect, PLACED_EDGE, PLACEMENT_GAP, ResizeHandle,
    ScreenPt, WorldPt, WorldRect, item_aabb, key_after, screen_to_world, world_to_screen,
};
use rune::compose::{Compositor, Frame};
use rune::render::{Gpu, OFFSCREEN_FORMAT, Offscreen, Renderer, write_png};
use rune::{Env, Key, KeyEvent, Mods, Runtime, WheelEvent};
use tempfile::TempDir;

#[path = "support/pur.rs"]
mod pur;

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

/// A GPU, the app's compositor and an offscreen target, to draw a runtime's frames as the window
/// does.
struct Screen {
    gpu: Gpu,
    renderer: Renderer,
    compositor: QuadCompositor,
    target: Offscreen,
}

impl Screen {
    const SIZE: (u32, u32) = ((VIEWPORT.0 * SCALE) as u32, (VIEWPORT.1 * SCALE) as u32);

    fn new(rt: &mut Runtime<AppState>) -> Self {
        let compositor = QuadCompositor::default();
        let gpu = Gpu::try_with_features(Gpu::instance(), None, compositor.features())
            .expect("a GPU to draw on");
        let renderer = Renderer::new(&gpu.device, OFFSCREEN_FORMAT);
        renderer.attach_text(&mut rt.text.atlas);
        // This renderer has none of the glyphs the runtime's atlas sent to an earlier one.
        rt.text.atlas.invalidate();
        let target = Offscreen::new(&gpu.device, Self::SIZE.0, Self::SIZE.1);
        Self {
            gpu,
            renderer,
            compositor,
            target,
        }
    }

    /// Runs one frame of the app and draws it. Returns its RGBA rows.
    fn draw(&mut self, rt: &mut Runtime<AppState>) -> Vec<u8> {
        rt.frame(FRAME);
        let mut encoder = self.gpu.device.create_command_encoder(&Default::default());
        self.compositor.render(&mut Frame {
            device: &self.gpu.device,
            queue: &self.gpu.queue,
            encoder: &mut encoder,
            target: &self.target.view,
            format: OFFSCREEN_FORMAT,
            size: Self::SIZE,
            dt: FRAME,
            update_ms: 0.0,
            rt,
            ui: &mut self.renderer,
        });
        self.target.copy(&mut encoder);
        self.renderer.submit(&self.gpu.queue, encoder);
        self.target.read(&self.gpu.device)
    }

    /// Draws a frame and saves it to `target/test-artifacts` as `name`.
    fn shot(&mut self, rt: &mut Runtime<AppState>, name: &str) -> Shot {
        let rgba = self.draw(rt);
        let (width, height) = Self::SIZE;
        write_png(&artifacts_dir().join(name), width, height, &rgba).expect("write proof png");
        Shot {
            rgba,
            width,
            height,
        }
    }
}

/// A frame of the app drawn by the GPU offscreen, as RGBA rows, saved to `target/test-artifacts`.
struct Shot {
    rgba: Vec<u8>,
    width: u32,
    height: u32,
}

impl Shot {
    /// A frame drawn by a GPU of its own.
    fn take(rt: &mut Runtime<AppState>, name: &str) -> Self {
        Screen::new(rt).shot(rt, name)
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
fn decoded_images_and_their_textures_follow_what_the_board_shows() {
    let (dir, _inbox) = library_with_references(3);
    let mut rt = open_app(dir.path());
    type_text(&mut rt, "f");
    let mut screen = Screen::new(&mut rt);
    // How many images are decoded, and how many of them have a texture once a frame is drawn.
    let mut held = |rt: &mut Runtime<AppState>| {
        screen.draw(rt);
        (
            rt.state.decoded_images().count(),
            screen.compositor.textures(),
        )
    };
    assert_eq!(held(&mut rt), (3, 3));

    let (_, doomed) = images_by_name(&rt).remove(0);
    let at = on_screen(&rt, doomed.center);
    click(&mut rt, at);
    key(&mut rt, Key::Delete, Mods::default());
    assert!(rt.state.scene().item(doomed.id).is_none());
    assert_eq!(held(&mut rt), (2, 2), "a deleted image's pixels go");

    shortcut(&mut rt, 'z', false);
    settle_images(&mut rt);
    assert_eq!(held(&mut rt), (3, 3), "undo brings them back");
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
        held(&mut rt),
        (0, 0),
        "another board lets go of this one's pixels"
    );

    click_key(&mut rt, "collections");
    click_key(&mut rt, "collection-0");
    settle_images(&mut rt);
    assert_eq!(held(&mut rt), (3, 3));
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

/// The quarters of `quartered_png`: top left, top right, bottom left, bottom right.
const QUARTERS: [[u8; 3]; 4] = [[214, 48, 44], [44, 84, 214], [52, 168, 84], [232, 196, 40]];
const WHITE: [u8; 3] = [255; 3];
/// A sand note's paper, `theme::note_colors`.
const SAND: [u8; 3] = [0xf3, 0xe3, 0xb5];

/// A picture in four flat quarters, red and blue over green and yellow, with a white corner at
/// its top left, so a flip or a turn shows.
fn quartered_png(width: u32, height: u32) -> Vec<u8> {
    let picture = RgbImage::from_fn(width, height, |x, y| {
        if x + y < height / 4 {
            Rgb(WHITE)
        } else {
            Rgb(QUARTERS[usize::from(x >= width / 2) + 2 * usize::from(y >= height / 2)])
        }
    });
    let mut bytes = Cursor::new(Vec::new());
    picture
        .write_to(&mut bytes, ImageFormat::Png)
        .expect("encode test image");
    bytes.into_inner()
}

/// A library whose first collection holds one quartered picture.
fn library_with_quarters() -> (TempDir, CollectionId) {
    let dir = TempDir::new().expect("temp dir");
    let mut library = Library::open(dir.path()).expect("open library");
    let inbox = library.ensure_default_collection().expect("inbox").id;
    save_into(&mut library, inbox, quartered_png(640, 480), "quarters.png");
    (dir, inbox)
}

/// The world point at `(x, y)` of `item`'s box, each from -1 at one edge to 1 at the other.
fn point_in(item: &CanvasItem, x: f64, y: f64) -> WorldPt {
    item.obb()
        .to_world(WorldPt::new(x * item.width / 2.0, y * item.height / 2.0))
}

/// The middle of each quarter of `item`'s box, in `QUARTERS`' order.
fn quarter_points(item: &CanvasItem) -> [WorldPt; 4] {
    [(-0.5, -0.5), (0.5, -0.5), (-0.5, 0.5), (0.5, 0.5)].map(|(x, y)| point_in(item, x, y))
}

/// What a shot shows at the middle of each quarter of `item`'s box.
fn quarters(rt: &Runtime<AppState>, shot: &Shot, item: &CanvasItem) -> [[u8; 3]; 4] {
    quarter_points(item).map(|at| shot.at(on_screen(rt, at)))
}

fn assert_colors<const N: usize>(got: [[u8; 3]; N], want: [[u8; 3]; N], what: &str) {
    assert!(
        got.iter().zip(want).all(|(got, want)| near(*got, want, 2)),
        "{what}: got {got:?}, want {want:?}"
    );
}

/// The gray a color turns to: its Rec. 709 luminance in linear light, encoded again.
fn gray_of(color: [u8; 3]) -> [u8; 3] {
    let [r, g, b] = color.map(|channel| rune::color::srgb_decode(f32::from(channel) / 255.0));
    let light = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    [(rune::color::srgb_encode(light) * 255.0).round() as u8; 3]
}

/// `over` at `alpha` on top of `under`, blended as the window blends, in sRGB bytes.
fn mix(under: [u8; 3], over: [u8; 3], alpha: f32) -> [u8; 3] {
    std::array::from_fn(|channel| {
        let (under, over) = (f32::from(under[channel]), f32::from(over[channel]));
        (under * (1.0 - alpha) + over * alpha).round() as u8
    })
}

/// An image's flips and grayscale: `(flip_x, flip_y, grayscale)`.
fn look(item: &CanvasItem) -> (bool, bool, bool) {
    match item.kind {
        CanvasItemKind::Image {
            flip_x,
            flip_y,
            grayscale,
            ..
        } => (flip_x, flip_y, grayscale),
        _ => panic!("{item:?} is not an image"),
    }
}

fn crop_of(item: &CanvasItem) -> Option<NormalizedRect> {
    match item.kind {
        CanvasItemKind::Image { crop, .. } => crop,
        _ => panic!("{item:?} is not an image"),
    }
}

fn is_cropping(rt: &Runtime<AppState>) -> bool {
    matches!(rt.state.scene().interaction(), Interaction::Cropping { .. })
}

fn handle_on_screen(rt: &Runtime<AppState>, item: &CanvasItem, handle: ResizeHandle) -> ScreenPt {
    frame_handles(item.obb(), rt.state.scene().camera())
        .find(|(found, _)| *found == FrameHandle::Resize(handle))
        .expect("a resize handle")
        .1
}

#[test]
fn flips_and_grayscale_repaint_the_image_and_reach_sqlite() {
    let (dir, inbox) = library_with_quarters();
    let mut rt = open_app(dir.path());
    type_text(&mut rt, "f");
    let image = images_by_name(&rt).remove(0).1;
    let [red, blue, green, yellow] = QUARTERS;
    let saved = |rt: &Runtime<AppState>| {
        let item = scene_item(rt, image.id);
        assert_eq!(stored_item(dir.path(), inbox, image.id), item);
        look(&item)
    };

    let shot = Shot::take(&mut rt, "canvas_flip_none.png");
    assert_colors(quarters(&rt, &shot, &image), QUARTERS, "as saved");

    let middle = on_screen(&rt, image.center);
    click(&mut rt, middle);
    type_text(&mut rt, "h");
    assert_eq!(saved(&rt), (true, false, false));
    let shot = Shot::take(&mut rt, "canvas_flip_h.png");
    assert_colors(
        quarters(&rt, &shot, &image),
        [blue, red, yellow, green],
        "H swaps left and right",
    );

    type_text(&mut rt, "v");
    assert_eq!(saved(&rt), (true, true, false));
    let shot = Shot::take(&mut rt, "canvas_flip_hv.png");
    assert_colors(
        quarters(&rt, &shot, &image),
        [yellow, green, blue, red],
        "V swaps top and bottom",
    );

    type_text(&mut rt, "g");
    assert_eq!(saved(&rt), (true, true, false), "G alone does nothing");
    let alt = Mods {
        alt: true,
        ..Mods::default()
    };
    key(&mut rt, Key::Text("g".into()), alt);
    assert_eq!(saved(&rt), (true, true, true));
    let shot = Shot::take(&mut rt, "canvas_flip_gray.png");
    assert_colors(
        quarters(&rt, &shot, &image),
        [yellow, green, blue, red].map(gray_of),
        "⌥G turns each color to its own gray",
    );

    for button in ["sel-gray", "sel-flip-v", "sel-flip-h"] {
        click_key(&mut rt, button);
    }
    assert_eq!(saved(&rt), (false, false, false));
    assert_eq!(scene_item(&rt, image.id), image, "the bar undoes all three");
}

#[test]
fn cropping_by_a_handle_trims_the_image_where_it_stands() {
    let (dir, inbox) = library_with_quarters();
    let mut rt = open_app(dir.path());
    type_text(&mut rt, "f");
    let whole = images_by_name(&rt).remove(0).1;
    let [red, blue, green, _] = QUARTERS;
    // Where the whole image's quarters are on screen. Cropping must not move what it keeps.
    let spots = quarter_points(&whole).map(|at| on_screen(&rt, at));
    let middle = on_screen(&rt, whole.center);

    click(&mut rt, middle);
    assert!(rt.find("sel-crop").is_some(), "one image offers Crop");
    assert!(rt.find("sel-reset-crop").is_none());
    type_text(&mut rt, "c");
    assert!(is_cropping(&rt));
    for shown in ["crop-bar", "crop-ghost", "crop-frame", "crop-handle-e"] {
        assert!(rt.find(shown).is_some(), "{shown} shows while cropping");
    }
    for hidden in ["selection-bar", "selection-frame", "handle-rotate"] {
        assert!(rt.find(hidden).is_none(), "{hidden} hides while cropping");
    }

    // Pull the right edge to the middle: the right half is cut away.
    let east = handle_on_screen(&rt, &whole, ResizeHandle::E);
    drag(&mut rt, east, middle);
    assert!(is_cropping(&rt), "letting go of a handle keeps cropping");
    assert_eq!(
        stored_item(dir.path(), inbox, whole.id),
        whole,
        "nothing is saved until the crop is"
    );
    let shot = Shot::take(&mut rt, "canvas_crop_mode.png");
    assert_colors(
        [shot.at(spots[0]), shot.at(spots[1])],
        [red, mix(BACKDROP, blue, 0.3)],
        "the kept half is whole and the cut half is a ghost",
    );

    key(&mut rt, Key::Enter, Mods::default());
    assert!(!is_cropping(&rt), "Enter saves the crop");
    let cropped = scene_item(&rt, whole.id);
    let crop = crop_of(&cropped).expect("a crop");
    assert!(
        crop.x == 0.0 && crop.y == 0.0 && (crop.w - 0.5).abs() < 1e-3 && crop.h == 1.0,
        "the left half is kept: {crop:?}"
    );
    assert!((cropped.width - whole.width / 2.0).abs() < 0.5);
    assert!((cropped.height - whole.height).abs() < 1e-6);
    assert!(
        (cropped.center.x - (whole.center.x - whole.width / 4.0)).abs() < 0.5
            && (cropped.center.y - whole.center.y).abs() < 1e-6,
        "the box closes in on the half it keeps"
    );
    assert_eq!(stored_item(dir.path(), inbox, whole.id), cropped);
    assert!(rt.find("sel-reset-crop").is_some());

    let shot = Shot::take(&mut rt, "canvas_cropped.png");
    assert_colors(
        spots.map(|at| shot.at(at)),
        [red, BACKDROP, green, BACKDROP],
        "the kept pixels stay put and the cut ones are gone",
    );
    // The cut runs down the image's middle, to within a few pixels.
    let beside = |dx: f32| shot.at(ScreenPt::new(middle.x + dx, spots[0].y));
    assert_colors([beside(-4.0), beside(4.0)], [red, BACKDROP], "the cut edge");

    shortcut(&mut rt, 'z', false);
    assert_eq!(scene_item(&rt, whole.id), whole, "undo shows it whole");
    assert_eq!(stored_item(dir.path(), inbox, whole.id), whole);
    shortcut(&mut rt, 'z', true);
    assert_eq!(scene_item(&rt, whole.id), cropped, "redo crops it again");
    assert_eq!(stored_item(dir.path(), inbox, whole.id), cropped);

    let shift = Mods {
        shift: true,
        ..Mods::default()
    };
    key(&mut rt, Key::Text("C".into()), shift);
    let reset = scene_item(&rt, whole.id);
    assert_eq!(crop_of(&reset), None, "⇧C shows it whole");
    assert!((reset.width - whole.width).abs() < 1e-6 && (reset.height - whole.height).abs() < 1e-6);
    assert_eq!(stored_item(dir.path(), inbox, whole.id), reset);

    // The bar's Reset shows a half-cropped image whole, and that is what saving the crop stores.
    click_key(&mut rt, "sel-crop");
    let south = handle_on_screen(&rt, &reset, ResizeHandle::S);
    let middle = on_screen(&rt, reset.center);
    drag(&mut rt, south, middle);
    assert!(crop_of(&scene_item(&rt, whole.id)).is_some());
    click_key(&mut rt, "crop-reset");
    assert!(is_cropping(&rt), "Reset keeps cropping");
    let reset = scene_item(&rt, whole.id);
    assert_eq!(crop_of(&reset), None);
    assert!((reset.width - whole.width).abs() < 1e-6 && (reset.height - whole.height).abs() < 1e-6);
    key(&mut rt, Key::Enter, Mods::default());
    assert!(!is_cropping(&rt), "Enter leaves crop mode");
    assert_eq!(stored_item(dir.path(), inbox, whole.id), reset);

    // Escape and the bar's Cancel both leave crop mode with the image as it was.
    for leave in ["Escape", "crop-cancel"] {
        click_key(&mut rt, "sel-crop");
        let north = handle_on_screen(&rt, &reset, ResizeHandle::N);
        let middle = on_screen(&rt, reset.center);
        drag(&mut rt, north, middle);
        assert!(crop_of(&scene_item(&rt, whole.id)).is_some());
        match leave {
            "Escape" => key(&mut rt, Key::Escape, Mods::default()),
            button => click_key(&mut rt, button),
        }
        assert!(!is_cropping(&rt), "{leave} leaves crop mode");
        assert_eq!(scene_item(&rt, whole.id), reset, "{leave} drops the crop");
        assert_eq!(stored_item(dir.path(), inbox, whole.id), reset);
    }

    // Resetting an already-cropped image then clicking Cancel leaves the stored crop intact.
    click_key(&mut rt, "sel-crop");
    let south = handle_on_screen(&rt, &reset, ResizeHandle::S);
    let middle = on_screen(&rt, reset.center);
    drag(&mut rt, south, middle);
    key(&mut rt, Key::Enter, Mods::default());
    let cropped = stored_item(dir.path(), inbox, whole.id);
    assert!(crop_of(&cropped).is_some());
    click_key(&mut rt, "sel-crop");
    click_key(&mut rt, "crop-reset");
    assert!(is_cropping(&rt), "Reset keeps cropping");
    assert_eq!(crop_of(&scene_item(&rt, whole.id)), None);
    click_key(&mut rt, "crop-cancel");
    assert!(!is_cropping(&rt));
    assert_eq!(scene_item(&rt, whole.id), cropped);
    assert_eq!(stored_item(dir.path(), inbox, whole.id), cropped);
}

#[test]
fn a_crop_left_open_is_saved_on_leaving_the_board_and_on_closing() {
    let (dir, inbox) = library_with_quarters();
    let mut rt = open_app(dir.path());
    type_text(&mut rt, "f");
    let whole = images_by_name(&rt).remove(0).1;
    let middle = on_screen(&rt, whole.center);
    let east = handle_on_screen(&rt, &whole, ResizeHandle::E);
    // Cuts the right half away and leaves the crop open.
    let crop_open = |rt: &mut Runtime<AppState>| {
        click(rt, middle);
        type_text(rt, "c");
        drag(rt, east, middle);
        assert!(is_cropping(rt));
        assert_eq!(
            stored_item(dir.path(), inbox, whole.id),
            whole,
            "an open crop is unsaved"
        );
    };

    crop_open(&mut rt);
    click_key(&mut rt, "view-gallery");
    let cropped = stored_item(dir.path(), inbox, whole.id);
    let crop = crop_of(&cropped).expect("leaving the board saves the crop");
    assert!(
        crop.x == 0.0 && crop.y == 0.0 && (crop.w - 0.5).abs() < 1e-3 && crop.h == 1.0,
        "the left half is kept: {crop:?}"
    );

    click_key(&mut rt, "view-canvas");
    assert!(!is_cropping(&rt), "the crop is closed");
    assert_eq!(
        scene_item(&rt, whole.id),
        cropped,
        "the board shows what was saved"
    );
    shortcut(&mut rt, 'z', false);
    assert_eq!(
        scene_item(&rt, whole.id),
        whole,
        "the crop is one undo step"
    );
    assert_eq!(stored_item(dir.path(), inbox, whole.id), whole);

    crop_open(&mut rt);
    drop(rt);
    assert_eq!(
        stored_item(dir.path(), inbox, whole.id),
        cropped,
        "closing saves the crop too"
    );
}

#[test]
fn a_note_between_two_images_paints_between_them() {
    let (dir, inbox) = library_with_references(2);
    let mut rt = open_app(dir.path());
    type_text(&mut rt, "f");
    let images = images_by_name(&rt);
    let (under, over) = (images[0].1.clone(), images[1].1.clone());
    assert_eq!(rt.effect_slots().count(), 1, "images alone take one pass");

    type_text(&mut rt, "n");
    let note_id = rt.state.ui.editing_note.expect("N starts a note");
    type_text(&mut rt, "between");
    key(&mut rt, Key::Escape, Mods::default());

    // The note goes over the first image's middle, and the second image over the note's right
    // end, so that all three overlap there.
    let note = scene_item(&rt, note_id);
    let (from, to) = (on_screen(&rt, note.center), on_screen(&rt, under.center));
    drag(&mut rt, from, to);
    let beside = WorldPt::new(under.center.x + 20.0 + over.width / 2.0, under.center.y);
    let (from, to) = (on_screen(&rt, over.center), on_screen(&rt, beside));
    drag(&mut rt, from, to);
    let on_note = on_screen(
        &rt,
        WorldPt::new(under.center.x - 60.0, under.center.y + 40.0),
    );
    let on_all = on_screen(
        &rt,
        WorldPt::new(under.center.x + 90.0, under.center.y + 40.0),
    );
    let on_image = on_screen(&rt, WorldPt::new(under.center.x - 150.0, under.center.y));

    let shot = Shot::take(&mut rt, "canvas_note_above.png");
    assert_eq!(
        rt.effect_slots().count(),
        1,
        "both images are under the note"
    );
    assert_colors(
        [shot.at(on_note), shot.at(on_all), shot.at(on_image)],
        [SAND, SAND, REFERENCES[0].0],
        "the note, on top, covers both images",
    );

    // The second image is still selected from its drag.
    type_text(&mut rt, "]");
    let z = |id| scene_item(&rt, id).z;
    assert!(z(under.id) < z(note_id) && z(note_id) < z(over.id));
    assert_eq!(sorted(stored(dir.path(), inbox)), scene_items(&rt));

    let shot = Shot::take(&mut rt, "canvas_note_between.png");
    assert_eq!(
        rt.effect_slots().count(),
        2,
        "an image on each side of the note takes a pass each"
    );
    assert_colors(
        [shot.at(on_note), shot.at(on_image)],
        [SAND, REFERENCES[0].0],
        "the note still covers the image under it",
    );
    let top = shot.at(on_all);
    assert!(
        near(top, REFERENCES[1].0, 14),
        "the image above the note covers it: got {top:?}"
    );
}

#[test]
fn turned_flipped_gray_cropped_and_faded_images_each_paint_true() {
    let (dir, inbox) = library_with_quarters();
    let mut library = Library::open(dir.path()).expect("open library");
    let plain = stored(dir.path(), inbox).remove(0);
    let ref_id = ref_of(&plain);
    let image = |flip_x, grayscale, crop, opacity| CanvasItemKind::Image {
        ref_id,
        crop,
        flip_x,
        flip_y: false,
        grayscale,
        opacity,
    };
    let middle = NormalizedRect::new(0.25, 0.25, 0.5, 0.5).expect("a crop");
    // A turn, how much of the picture shows along each edge, and a look, laid out in a grid
    // after the plain image.
    let variants = [
        (PI / 9.0, 1.0, image(false, false, None, 1.0)),
        (0.0, 1.0, image(true, false, None, 1.0)),
        (0.0, 1.0, image(false, true, None, 1.0)),
        (0.0, 0.5, image(false, false, Some(middle), 1.0)),
        (0.0, 1.0, image(false, false, None, 0.5)),
    ];
    let mut z = plain.z.clone();
    let mut placed = Vec::new();
    for (index, (turn, part, kind)) in variants.into_iter().enumerate() {
        let cell = index + 1;
        z = key_after(Some(&z)).expect("a key above");
        placed.push(CanvasItem {
            id: ItemId::new(),
            parent: None,
            center: WorldPt::new(
                plain.center.x + (cell % 3) as f64 * 480.0,
                plain.center.y + (cell / 3) as f64 * 400.0,
            ),
            width: plain.width * part,
            height: plain.height * part,
            rotation: Radians(turn),
            z: z.clone(),
            kind,
        });
    }
    library
        .apply(Command::ApplyCanvas {
            collection_id: inbox,
            ops: placed.iter().cloned().map(CanvasOp::Upsert).collect(),
        })
        .expect("place the variants");
    let [turned, flipped, gray, cropped, faded] = &placed[..] else {
        panic!("five variants");
    };

    let mut rt = open_app(dir.path());
    type_text(&mut rt, "f");
    assert_eq!(rt.effect_slots().count(), 1, "six images take one pass");
    let shot = Shot::take(&mut rt, "canvas_transforms.png");
    let at = |item: &CanvasItem, x: f64, y: f64| shot.at(on_screen(&rt, point_in(item, x, y)));
    let [red, blue, green, yellow] = QUARTERS;

    assert_colors(quarters(&rt, &shot, &plain), QUARTERS, "plain");
    assert_colors([at(&plain, -0.95, -0.93)], [WHITE], "plain's corner");

    assert_colors(quarters(&rt, &shot, turned), QUARTERS, "turned");
    assert_colors([at(turned, -0.95, -0.93)], [WHITE], "turned's corner");
    let upright = Shot::at(
        &shot,
        on_screen(
            &rt,
            WorldPt::new(
                turned.center.x - turned.width * 0.475,
                turned.center.y - turned.height * 0.465,
            ),
        ),
    );
    assert_colors(
        [upright],
        [BACKDROP],
        "where the corner was before the turn",
    );

    assert_colors(
        quarters(&rt, &shot, flipped),
        [blue, red, yellow, green],
        "flipped",
    );
    assert_colors(
        [at(flipped, 0.95, -0.93), at(flipped, -0.95, -0.93)],
        [WHITE, blue],
        "flipped's corners",
    );

    assert_colors(quarters(&rt, &shot, gray), QUARTERS.map(gray_of), "gray");

    assert_colors(quarters(&rt, &shot, cropped), QUARTERS, "cropped");
    assert_colors(
        [at(cropped, -0.9, -0.9), at(cropped, -1.5, 0.0)],
        [red, BACKDROP],
        "cropped keeps the middle and paints nothing past it",
    );

    assert_colors(
        quarters(&rt, &shot, faded),
        QUARTERS.map(|color| mix(BACKDROP, color, 0.5)),
        "faded",
    );
}

const PURE_RED: [u8; 3] = [255, 0, 0];
const PURE_BLUE: [u8; 3] = [0, 0, 255];

#[test]
fn a_crop_shrunk_to_a_few_pixels_shows_nothing_of_what_it_cut_away() {
    let dir = TempDir::new().expect("temp dir");
    let mut library = Library::open(dir.path()).expect("open library");
    let inbox = library.ensure_default_collection().expect("inbox").id;
    let halves = RgbImage::from_fn(512, 256, |x, _| {
        Rgb(if x < 256 { PURE_RED } else { PURE_BLUE })
    });
    let mut bytes = Cursor::new(Vec::new());
    halves
        .write_to(&mut bytes, ImageFormat::Png)
        .expect("encode test image");
    save_into(&mut library, inbox, bytes.into_inner(), "halves.png");
    let whole = stored(dir.path(), inbox).remove(0);

    // The red half alone, a few pixels wide at the furthest zoom out, each on whole pixels. At 1
    // and 2 pixels a sample lands on the middle of a texel of some smaller level. At the other
    // widths it lands between two, where a level made from the whole picture has blue.
    let widths = [1u32, 2, 3, 5, 7];
    let camera = Camera {
        origin: WorldPt::new(0.0, 0.0),
        zoom: MIN_ZOOM,
    };
    let pixel = 1.0 / (MIN_ZOOM * f64::from(SCALE));
    let red_half = NormalizedRect::new(0.0, 0.0, 0.5, 1.0).expect("a crop");
    let mut z = whole.z.clone();
    let mut crops = Vec::new();
    for wide in widths {
        let side = f64::from(wide) * pixel;
        let left = (1200.0 + f64::from(wide) * 20.0) * pixel;
        z = key_after(Some(&z)).expect("a key above");
        crops.push(CanvasItem {
            id: ItemId::new(),
            parent: None,
            center: WorldPt::new(left + side / 2.0, 800.0 * pixel + side / 2.0),
            width: side,
            height: side,
            rotation: Radians(0.0),
            z: z.clone(),
            kind: CanvasItemKind::Image {
                ref_id: ref_of(&whole),
                crop: Some(red_half),
                flip_x: false,
                flip_y: false,
                grayscale: false,
                opacity: 1.0,
            },
        });
    }
    let placed = crops.iter().cloned().map(CanvasOp::Upsert);
    library
        .apply(Command::ApplyCanvas {
            collection_id: inbox,
            ops: std::iter::once(CanvasOp::Remove(whole.id))
                .chain(placed)
                .collect(),
        })
        .expect("place the crops");
    library
        .apply(Command::SaveCamera {
            collection_id: inbox,
            camera,
        })
        .expect("zoom out");
    drop(library);

    let mut rt = open_app(dir.path());
    assert_eq!(rt.state.scene().camera(), camera);
    let mut screen = Screen::new(&mut rt);
    let shot = screen.shot(&mut rt, "canvas_crop_shrunk.png");
    for (wide, crop) in widths.into_iter().zip(&crops) {
        let corner = on_screen(&rt, point_in(crop, -1.0, -1.0));
        for (x, y) in (0..wide).flat_map(|x| (0..wide).map(move |y| (x, y))) {
            let at = ScreenPt::new(
                corner.x + (x as f32 + 0.5) / SCALE,
                corner.y + (y as f32 + 0.5) / SCALE,
            );
            assert_eq!(
                shot.at(at),
                PURE_RED,
                "pixel ({x}, {y}) of the crop {wide} px wide"
            );
        }
    }
    assert_eq!(
        screen.compositor.textures(),
        1,
        "the crops share one texture"
    );

    // Shown whole again, they share the picture's own texture, and the crop's goes.
    shortcut(&mut rt, 'a', false);
    let shift = Mods {
        shift: true,
        ..Mods::default()
    };
    key(&mut rt, Key::Text("C".into()), shift);
    assert!(scene_items(&rt).iter().all(|item| crop_of(item).is_none()));
    screen.draw(&mut rt);
    assert_eq!(screen.compositor.textures(), 1);
}

/// A GIF that shows each of `colors` for a second, over and over.
fn flashing_gif(colors: &[[u8; 3]]) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut encoder = GifEncoder::new(&mut bytes);
    encoder.set_repeat(Repeat::Infinite).expect("loop forever");
    for [r, g, b] in colors {
        let picture = RgbaImage::from_pixel(96, 64, Rgba([*r, *g, *b, 255]));
        let shown = Delay::from_numer_denom_ms(1000, 1);
        encoder
            .encode_frame(image::Frame::from_parts(picture, 0, 0, shown))
            .expect("encode a frame");
    }
    drop(encoder);
    bytes
}

#[test]
fn an_animated_gif_plays_on_the_board() {
    let dir = TempDir::new().expect("temp dir");
    let mut library = Library::open(dir.path()).expect("open library");
    let inbox = library.ensure_default_collection().expect("inbox").id;
    let gif = flashing_gif(&[PURE_RED, PURE_BLUE]);
    save_into(&mut library, inbox, gif, "flash.gif");
    drop(library);

    let mut rt = open_app(dir.path());
    type_text(&mut rt, "f");
    let (_, flash) = images_by_name(&rt).remove(0);
    let middle = on_screen(&rt, flash.center);
    // One GPU throughout, as the window has, so that each frame has to replace the last.
    let mut screen = Screen::new(&mut rt);
    let second = (1.0 / FRAME).round() as usize;

    let shot = screen.shot(&mut rt, "canvas_gif_first.png");
    assert_colors([shot.at(middle)], [PURE_RED], "the first frame");
    frames(&mut rt, second + 6);
    let shot = screen.shot(&mut rt, "canvas_gif_second.png");
    assert_colors([shot.at(middle)], [PURE_BLUE], "the second, a second on");
    frames(&mut rt, second);
    let shot = screen.shot(&mut rt, "canvas_gif_again.png");
    assert_colors([shot.at(middle)], [PURE_RED], "the first again");

    assert!(
        rt.wake_deadline().is_some(),
        "an idle window wakes for the next frame"
    );
}

/// A PureRef board of four flat pictures in a grid, named so that they sort in `QUARTERS`' order,
/// over a sand text.
fn pur_board() -> Vec<u8> {
    let names = ["1 red", "2 blue", "3 green", "4 yellow"];
    let pictures: Vec<pur::Picture> = QUARTERS
        .iter()
        .zip(names)
        .enumerate()
        .map(|(cell, (color, name))| pur::Picture {
            name,
            bytes: flat_png(*color, 200, 150),
            size: (200.0, 150.0),
            center: ((cell % 2) as f64 * 240.0, (cell / 2) as f64 * 190.0),
        })
        .collect();
    let text = pur::Text {
        text: "Palette",
        top_left: (-100.0, 300.0),
        scale: 4.0,
        background: SAND,
    };
    pur::board(&pictures, &[text])
}

#[test]
fn a_dropped_pur_board_opens_as_a_collection_of_its_own() {
    let (dir, inbox) = library_with_references(1);
    let mut rt = open_app(dir.path());
    let inbox_before = scene_items(&rt);
    click_key(&mut rt, "collections");
    assert!(
        rt.find("import-pur").is_some(),
        "the collections menu offers the import too"
    );
    key(&mut rt, Key::Escape, Mods::default());

    let downloads = TempDir::new().expect("temp dir");
    let board = downloads.path().join("Moodboard.pur");
    std::fs::write(&board, pur_board()).expect("write board");

    rt.drop_files(vec![board], Some((600.0, 400.0)));
    frames(&mut rt, 2);
    settle_images(&mut rt);

    assert_eq!(toast_text(&rt), "Imported 4 images and 1 note from PureRef");
    let names: Vec<&str> = rt
        .state
        .collections()
        .iter()
        .map(|collection| collection.name.as_str())
        .collect();
    assert_eq!(names.len(), 2);
    assert_eq!(
        names[1], "Moodboard",
        "the collection takes the file's name"
    );
    let moodboard = rt.state.active_collection();
    assert_eq!(rt.state.collections()[1].id, moodboard, "and is shown");
    assert_eq!(sorted(stored(dir.path(), moodboard)), scene_items(&rt));
    assert_eq!(
        sorted(stored(dir.path(), inbox)),
        inbox_before,
        "the board that was open is untouched"
    );

    let images = images_by_name(&rt);
    let items = scene_items(&rt);
    let [note] = notes(&items)[..] else {
        panic!("one note, in {items:?}");
    };
    assert_eq!(
        note.kind,
        CanvasItemKind::Note {
            text: "Palette".into(),
            color: NoteColor::Sand,
        }
    );
    assert_eq!(images.len(), 4);
    let first = &images[0].1;
    for (cell, (_, image)) in images.iter().enumerate() {
        assert!((image.width - 200.0).abs() < 1e-6 && (image.height - 150.0).abs() < 1e-6);
        let from_first = WorldPt::new(
            first.center.x + (cell % 2) as f64 * 240.0,
            first.center.y + (cell / 2) as f64 * 190.0,
        );
        assert_close(image.center, from_first, "the grid PureRef laid out");
    }

    let shot = Shot::take(&mut rt, "canvas_pur_import.png");
    let middles = images
        .iter()
        .map(|(_, image)| image)
        .chain([note])
        .map(|item| {
            let at = on_screen(&rt, item.center);
            let (w, h) = (VIEWPORT.0, VIEWPORT.1);
            assert!(
                at.x > 0.0 && at.y > 0.0 && at.x < w && at.y < h,
                "the board is fitted to the view"
            );
            shot.at(at)
        })
        .collect::<Vec<_>>();
    let [red, blue, green, yellow] = QUARTERS;
    assert_colors(
        <[[u8; 3]; 5]>::try_from(middles).expect("five items"),
        [red, blue, green, yellow, SAND],
        "every image and the note paint",
    );

    // Dropped with an image, a board still opens, and the image lands where it was dropped.
    let loose = downloads.path().join(reference_name(2));
    std::fs::write(&loose, reference_bytes(2)).expect("write image");
    let second = downloads.path().join("Second.PUR");
    std::fs::write(&second, pur_board()).expect("write board");
    rt.drop_files(vec![second, loose], Some((600.0, 400.0)));
    frames(&mut rt, 2);
    settle_images(&mut rt);
    assert_eq!(
        toast_text(&rt),
        "Added 1 image · Imported 4 images and 1 note from PureRef"
    );
    assert_eq!(rt.state.active_collection_name(), "Second");
    assert_eq!(scene_items(&rt).len(), 5);
    assert_eq!(
        stored(dir.path(), moodboard).len(),
        6,
        "the image joined the board it was dropped on"
    );

    // A file that isn't a board says so and opens nothing.
    let broken = downloads.path().join("Broken.pur");
    std::fs::write(&broken, b"not a board").expect("write file");
    rt.drop_files(vec![broken], Some((600.0, 400.0)));
    frames(&mut rt, 2);
    assert!(
        toast_text(&rt).starts_with("Couldn't import Broken.pur: "),
        "got {:?}",
        toast_text(&rt)
    );
    assert_eq!(rt.state.active_collection_name(), "Second");
    assert_eq!(rt.state.collections().len(), 3);
}
