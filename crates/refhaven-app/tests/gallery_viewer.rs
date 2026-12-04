//! The galleries and the viewer, headless: the real app on a Rune runtime over a library in a
//! temporary directory, driven by scripted clicks, keys and file drops and drawn by Metal
//! offscreen. Every edit is checked in a fresh read of the library from SQLite.

use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use image::{ImageFormat, Rgb, RgbImage};
use refhaven_app::{
    AppState, GALLERY_SEARCH, GalleryScope, QuadCompositor, VIEWER_NAME, VIEWER_NOTE,
    VIEWER_SOURCE, VIEWER_TAG, ViewMode, WindowMode, card_key,
};
use refhaven_core::{
    CanvasItem, CanvasItemKind, CollectionId, Command, CommandOutcome, Library, RefDetail,
    RefFilter, RefId,
};
use refhaven_scene::{ScreenPt, world_to_screen};
use rune::compose::{Compositor, Frame};
use rune::render::{Gpu, OFFSCREEN_FORMAT, Offscreen, Renderer, write_png};
use rune::{Env, Key, KeyEvent, Mods, Runtime};
use tempfile::TempDir;

const VIEWPORT: (f32, f32) = (1200.0, 800.0);
const SCALE: f32 = 2.0;
const FRAME: f64 = 1.0 / 60.0;
/// The backdrop of every view, `theme::backdrop`.
const BACKDROP: [u8; 3] = [0x1a, 0x1a, 0x1c];
/// A point every gallery and the viewer leave bare: under the grid, left of the stage's image.
const BARE: ScreenPt = ScreenPt { x: 60.0, y: 744.0 };

/// A reference to save: its name, flat color, size and format.
type Reference = (&'static str, [u8; 3], (u32, u32), ImageFormat);

const REFERENCES: [Reference; 6] = [
    ("Red poppy", [214, 64, 58], (640, 480), ImageFormat::Png),
    ("Green fern", [56, 168, 96], (480, 640), ImageFormat::Jpeg),
    ("Blue harbor", [58, 112, 226], (800, 500), ImageFormat::Png),
    ("Yellow dune", [232, 190, 48], (500, 500), ImageFormat::Jpeg),
    ("Purple iris", [168, 74, 196], (600, 420), ImageFormat::Png),
    ("Teal lagoon", [40, 184, 196], (420, 600), ImageFormat::Jpeg),
];
/// The tags the library starts with, by reference name.
const TAGS: [(&str, &str); 6] = [
    ("Red poppy", "flower"),
    ("Purple iris", "flower"),
    ("Blue harbor", "water"),
    ("Teal lagoon", "water"),
    ("Red poppy", "warm"),
    ("Yellow dune", "warm"),
];

/// A picture of one flat color in a light mat.
fn picture(color: [u8; 3], (w, h): (u32, u32), format: ImageFormat) -> Vec<u8> {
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

fn color_of(name: &str) -> [u8; 3] {
    REFERENCES
        .iter()
        .find(|reference| reference.0 == name)
        .expect("a reference of that name")
        .1
}

fn save(library: &mut Library, name: &str, bytes: Vec<u8>, collection: CollectionId) -> RefId {
    match library.apply(Command::SaveImage {
        bytes,
        name: name.to_owned(),
        note: None,
        source_url: None,
        collection_id: Some(collection),
    }) {
        Ok(CommandOutcome::ImageSaved { record, .. }) => record.id,
        other => panic!("expected a saved image, got {other:?}"),
    }
}

/// A library whose first collection holds the six references on its board, tagged as `TAGS`
/// says, with a note on the fern. A second collection, "Studies", holds one more image.
struct Fixture {
    dir: TempDir,
    inbox: CollectionId,
    studies: CollectionId,
}

impl Fixture {
    fn new() -> Self {
        let dir = TempDir::new().expect("temp dir");
        let mut library = Library::open(dir.path()).expect("open library");
        let inbox = library.ensure_default_collection().expect("inbox").id;
        for (name, color, size, format) in REFERENCES {
            save(&mut library, name, picture(color, size, format), inbox);
        }
        let Ok(CommandOutcome::Collection(studies)) = library.apply(Command::CreateCollection {
            name: "Studies".to_owned(),
        }) else {
            panic!("expected a collection");
        };
        save(
            &mut library,
            "Gray study",
            picture([120, 120, 124], (400, 400), ImageFormat::Png),
            studies.id,
        );
        let fixture = Self {
            dir,
            inbox,
            studies: studies.id,
        };
        for (name, tag) in TAGS {
            library
                .apply(Command::AddTag {
                    ref_id: fixture.id(name),
                    tag: tag.to_owned(),
                })
                .expect("add tag");
        }
        library
            .apply(Command::UpdateRef {
                id: fixture.id("Green fern"),
                name: None,
                note: Some(Some("Shade garden reference".to_owned())),
                source_url: None,
            })
            .expect("add note");
        fixture
    }

    fn path(&self) -> &Path {
        self.dir.path()
    }

    /// The library as SQLite holds it, read through a second connection.
    fn library(&self) -> Library {
        Library::open(self.path()).expect("reopen library")
    }

    /// The ref of that name, in the trash or not.
    fn id(&self, name: &str) -> RefId {
        self.library()
            .list_refs(RefFilter {
                include_trashed: true,
                ..RefFilter::default()
            })
            .expect("list refs")
            .into_iter()
            .find(|record| record.name == name)
            .unwrap_or_else(|| panic!("no ref named {name}"))
            .id
    }

    fn stored(&self, id: RefId) -> RefDetail {
        self.library().get_ref(id).expect("ref is stored")
    }

    /// The names of the refs the library lists for `filter`, sorted.
    fn listed(&self, filter: RefFilter) -> Vec<String> {
        sorted(
            self.library()
                .list_refs(filter)
                .expect("list refs")
                .into_iter()
                .map(|record| record.name),
        )
    }

    /// The item that shows `id` on the inbox's board, as SQLite holds it.
    fn stored_item(&self, id: RefId) -> Option<CanvasItem> {
        self.library()
            .load_canvas(self.inbox)
            .expect("load canvas")
            .items
            .into_iter()
            .find(|item| shows(item, id))
    }

    /// The app over the library, every board image decoded and the first frames drawn.
    fn open(&self) -> Runtime<AppState> {
        let library = Library::open(self.path()).expect("open library");
        let mut state = AppState::open(library, WindowMode::normal()).expect("open app");
        state.connect_images(Arc::new(|| {}));
        let mut rt = refhaven_app::runtime(state, VIEWPORT, Env::new(true, SCALE));
        settle(&mut rt);
        rt
    }
}

fn shows(item: &CanvasItem, id: RefId) -> bool {
    matches!(item.kind, CanvasItemKind::Image { ref_id, .. } if ref_id == id)
}

fn sorted(names: impl IntoIterator<Item = impl Into<String>>) -> Vec<String> {
    let mut names: Vec<String> = names.into_iter().map(Into::into).collect();
    names.sort();
    names
}

fn frames(rt: &mut Runtime<AppState>, n: usize) {
    for _ in 0..n {
        rt.frame(FRAME);
    }
}

/// Draws the view, waits for every decode it started, and draws the result.
fn settle(rt: &mut Runtime<AppState>) {
    frames(rt, 3);
    let state = &rt.state;
    for image in state
        .decoded_images()
        .chain(state.gallery().thumbnails())
        .chain(state.viewer().image())
    {
        let _ = image.wait();
    }
    frames(rt, 3);
}

fn key(rt: &mut Runtime<AppState>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    settle(rt);
}

fn type_text(rt: &mut Runtime<AppState>, text: &str) {
    key(rt, Key::Text(text.into()));
}

/// Replaces what the focused field holds with `text`.
fn retype(rt: &mut Runtime<AppState>, text: &str) {
    rt.key(KeyEvent {
        key: Key::Command('a'),
        mods: Mods {
            cmd: true,
            ..Mods::default()
        },
    });
    frames(rt, 2);
    type_text(rt, text);
}

fn click(rt: &mut Runtime<AppState>, at: ScreenPt) {
    rt.pointer_move(at.x, at.y);
    rt.pointer_down(at.x, at.y);
    rt.pointer_up(at.x, at.y);
    settle(rt);
}

fn click_key(rt: &mut Runtime<AppState>, element: &str) {
    click(rt, center_of(rt, element));
}

fn center_of(rt: &Runtime<AppState>, element: &str) -> ScreenPt {
    let (x, y) = rt
        .find(element)
        .unwrap_or_else(|| panic!("{element} is on screen"));
    ScreenPt::new(x, y)
}

/// Drags the board's image of `id` by its middle to `to`, in eight steps, as a hand would.
fn drag_image(rt: &mut Runtime<AppState>, id: RefId, to: ScreenPt) {
    let from = board_center(rt, id);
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

/// What the text field `key` shows.
fn field_text(rt: &Runtime<AppState>, key: &str) -> String {
    rt.elements()
        .into_iter()
        .find(|element| element.key.as_deref() == Some(key) && !element.exiting)
        .unwrap_or_else(|| panic!("{key} is on screen"))
        .text
        .unwrap_or_default()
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

/// The names the gallery lists, in its order.
fn listed(rt: &Runtime<AppState>) -> Vec<String> {
    rt.state
        .gallery()
        .refs()
        .iter()
        .map(|record| record.name.clone())
        .collect()
}

/// The refs whose cards are mounted on screen, sorted by name.
fn cards(rt: &Runtime<AppState>, fixture: &Fixture) -> Vec<String> {
    let library = fixture.library();
    let all = library
        .list_refs(RefFilter {
            include_trashed: true,
            ..RefFilter::default()
        })
        .expect("list refs");
    let mounted: Vec<String> = rt
        .elements()
        .into_iter()
        .filter(|element| !element.exiting)
        .filter_map(|element| element.key)
        .collect();
    sorted(
        all.into_iter()
            .filter(|record| mounted.contains(&card_key(record.id)))
            .map(|record| record.name),
    )
}

/// The board's item that shows `id`.
fn board_item(rt: &Runtime<AppState>, id: RefId) -> Option<CanvasItem> {
    rt.state
        .scene()
        .items()
        .values()
        .find(|item| shows(item, id))
        .cloned()
}

fn board_center(rt: &Runtime<AppState>, id: RefId) -> ScreenPt {
    let item = board_item(rt, id).expect("the image is on the board");
    world_to_screen(rt.state.scene().camera(), item.center)
}

/// The ref the viewer shows, and the board or gallery it closes to.
fn viewing(rt: &Runtime<AppState>) -> (RefId, ViewMode) {
    match rt.state.view() {
        ViewMode::Viewer {
            ref_id, return_to, ..
        } => (*ref_id, (**return_to).clone()),
        other => panic!("expected the viewer, got {other:?}"),
    }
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
        // The window's host uploads the frame's images before it hands the frame to the
        // compositor. The thumbnails and the viewer's image are Rune's to draw, so they need it.
        self.renderer
            .upload_images(&self.gpu.device, &self.gpu.queue, &mut rt.images);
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
}

/// A frame of the app drawn by the GPU offscreen, saved to `target/test-artifacts`.
struct Shot {
    rgba: Vec<u8>,
    width: u32,
}

impl Shot {
    fn take(rt: &mut Runtime<AppState>, name: &str) -> Self {
        let rgba = Screen::new(rt).draw(rt);
        let (width, height) = Screen::SIZE;
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/test-artifacts")
            .join(name);
        write_png(&path, width, height, &rgba).expect("write proof png");
        Self { rgba, width }
    }

    /// The pixel under a point in window points.
    fn at(&self, pt: ScreenPt) -> [u8; 3] {
        let (x, y) = ((pt.x * SCALE) as u32, (pt.y * SCALE) as u32);
        let i = ((y * self.width + x) * 4) as usize;
        [self.rgba[i], self.rgba[i + 1], self.rgba[i + 2]]
    }

    fn assert_color(&self, pt: ScreenPt, want: [u8; 3], what: &str) {
        let got = self.at(pt);
        assert!(
            got.iter().zip(want).all(|(a, b)| a.abs_diff(b) <= 14),
            "{what}: got {got:?} at {pt:?}, want {want:?}"
        );
    }
}

#[test]
fn galleries_paint_their_cards_and_search_and_tags_narrow_them() {
    let fixture = Fixture::new();
    let mut rt = fixture.open();
    let poppy = fixture.id("Red poppy");

    // An image dragged to a spot the galleries leave bare, to show the board never bleeds through.
    type_text(&mut rt, "f");
    drag_image(&mut rt, poppy, BARE);
    key(&mut rt, Key::Escape);
    Shot::take(&mut rt, "gallery_board_before.png").assert_color(
        BARE,
        color_of("Red poppy"),
        "the board paints the poppy at the bare spot",
    );

    key(&mut rt, Key::Tab);
    assert_eq!(
        *rt.state.view(),
        ViewMode::Gallery(GalleryScope::Collection(fixture.inbox))
    );
    let all_six = sorted(REFERENCES.map(|reference| reference.0));
    assert_eq!(sorted(listed(&rt)), all_six, "the collection's own images");
    assert_eq!(cards(&rt, &fixture), all_six);
    let shot = Shot::take(&mut rt, "gallery_collection.png");
    shot.assert_color(BARE, BACKDROP, "no board image shows through the gallery");
    for (name, color, ..) in REFERENCES {
        let card = center_of(&rt, &card_key(fixture.id(name)));
        shot.assert_color(card, color, &format!("{name}'s card paints its thumbnail"));
    }

    click_key(&mut rt, "view-library");
    assert_eq!(*rt.state.view(), ViewMode::Gallery(GalleryScope::Library));
    let mut everything = all_six.clone();
    everything.push("Gray study".to_owned());
    everything.sort();
    assert_eq!(sorted(listed(&rt)), everything, "every collection's images");
    assert_eq!(cards(&rt, &fixture), everything);
    let offered: Vec<(&str, usize)> = rt
        .state
        .gallery()
        .tags()
        .iter()
        .map(|tag| (tag.name.as_str(), tag.refs))
        .collect();
    assert_eq!(offered, [("flower", 2), ("warm", 2), ("water", 2)]);
    let shot = Shot::take(&mut rt, "gallery_view.png");
    shot.assert_color(BARE, BACKDROP, "no board image shows through the library");
    let gray = center_of(&rt, &card_key(fixture.id("Gray study")));
    shot.assert_color(gray, [120, 120, 124], "the other collection's card paints");

    // A word's start matches names, notes and tags through the library's full-text index.
    click_key(&mut rt, GALLERY_SEARCH);
    type_text(&mut rt, "har");
    assert_eq!(listed(&rt), ["Blue harbor"]);
    assert_eq!(cards(&rt, &fixture), ["Blue harbor"]);
    assert_eq!(
        rt.state.gallery().thumbnails().count(),
        1,
        "thumbnails of cards the search dropped are let go"
    );
    retype(&mut rt, "garden");
    assert_eq!(listed(&rt), ["Green fern"], "a note matches too");
    retype(&mut rt, "wat");
    assert_eq!(sorted(listed(&rt)), ["Blue harbor", "Teal lagoon"]);
    click_key(&mut rt, "gallery-clear");
    assert_eq!(rt.state.gallery().search.text, "");
    assert_eq!(cards(&rt, &fixture), everything);

    click_key(&mut rt, "tag-flower");
    assert_eq!(rt.state.gallery().tag(), Some("flower"));
    assert_eq!(sorted(listed(&rt)), ["Purple iris", "Red poppy"]);
    assert_eq!(cards(&rt, &fixture), ["Purple iris", "Red poppy"]);
    let shot = Shot::take(&mut rt, "gallery_tagged.png");
    let iris = center_of(&rt, &card_key(fixture.id("Purple iris")));
    shot.assert_color(iris, color_of("Purple iris"), "a tagged card still paints");

    // The search narrows inside the tag, and the tag's own chip lifts it.
    click_key(&mut rt, GALLERY_SEARCH);
    type_text(&mut rt, "iris");
    assert_eq!(listed(&rt), ["Purple iris"]);
    click_key(&mut rt, "tag-flower");
    assert_eq!(rt.state.gallery().tag(), None);
    assert_eq!(listed(&rt), ["Purple iris"], "the search still holds");
    click_key(&mut rt, "gallery-clear");
    assert_eq!(cards(&rt, &fixture), everything);

    click_key(&mut rt, "view-canvas");
    assert_eq!(*rt.state.view(), ViewMode::Canvas);
    assert_eq!(
        rt.state.gallery().thumbnails().count(),
        0,
        "leaving the gallery lets every thumbnail go"
    );
    Shot::take(&mut rt, "gallery_board_after.png").assert_color(
        BARE,
        color_of("Red poppy"),
        "the board is back as it was left",
    );
}

#[test]
fn the_viewer_opens_from_a_gallery_and_the_board_and_steps_with_the_arrows() {
    let fixture = Fixture::new();
    let mut rt = fixture.open();
    let (poppy, harbor) = (fixture.id("Red poppy"), fixture.id("Blue harbor"));
    type_text(&mut rt, "f");
    drag_image(&mut rt, poppy, BARE);
    key(&mut rt, Key::Escape);

    key(&mut rt, Key::Tab);
    let gallery = ViewMode::Gallery(GalleryScope::Collection(fixture.inbox));
    let order: Vec<RefId> = rt
        .state
        .gallery()
        .refs()
        .iter()
        .map(|record| record.id)
        .collect();
    let at = order.iter().position(|id| *id == harbor).expect("listed");
    assert!(
        at > 0 && at + 1 < order.len(),
        "the harbor has both neighbors"
    );

    click_key(&mut rt, &card_key(harbor));
    assert_eq!(
        *rt.state.view(),
        ViewMode::Viewer {
            ref_id: harbor,
            return_to: Box::new(gallery.clone()),
            siblings: order.clone(),
        }
    );
    let shot = Shot::take(&mut rt, "standalone_viewer.png");
    shot.assert_color(
        center_of(&rt, "viewer-image"),
        color_of("Blue harbor"),
        "the stage paints the whole image",
    );
    shot.assert_color(BARE, BACKDROP, "no board image shows through the viewer");
    let texts: Vec<String> = rt.elements().into_iter().filter_map(|e| e.text).collect();
    for fact in ["Blue harbor", "800 × 500", "image/png", "Inbox"] {
        assert!(texts.iter().any(|text| text == fact), "{fact} is shown");
    }
    assert!(
        texts.contains(&format!("{} of {}", at + 1, order.len())),
        "its place among its siblings is shown"
    );

    key(&mut rt, Key::Right);
    assert_eq!(viewing(&rt), (order[at + 1], gallery.clone()));
    key(&mut rt, Key::Left);
    key(&mut rt, Key::Left);
    assert_eq!(viewing(&rt).0, order[at - 1]);
    click_key(&mut rt, "viewer-next");
    assert_eq!(viewing(&rt).0, harbor, "the buttons step as the arrows do");
    for _ in 0..order.len() {
        key(&mut rt, Key::Right);
    }
    assert_eq!(
        viewing(&rt).0,
        order[order.len() - 1],
        "the last doesn't wrap"
    );
    for _ in 0..order.len() {
        key(&mut rt, Key::Left);
    }
    assert_eq!(viewing(&rt).0, order[0], "nor does the first");

    key(&mut rt, Key::Escape);
    assert_eq!(*rt.state.view(), gallery, "Escape returns to the gallery");
    key(&mut rt, Key::Tab);
    assert_eq!(*rt.state.view(), ViewMode::Canvas);

    // From the board: the one selected image, with the board's images, bottom first, to step to.
    let stack: Vec<RefId> = rt
        .state
        .scene()
        .draw_order()
        .into_iter()
        .filter_map(|item| match item.kind {
            CanvasItemKind::Image { ref_id, .. } => Some(ref_id),
            _ => None,
        })
        .collect();
    assert_eq!(stack.len(), 6);
    assert!(rt.find("sel-inspect").is_none(), "nothing is selected yet");
    let harbor_on_board = board_center(&rt, harbor);
    click(&mut rt, harbor_on_board);
    type_text(&mut rt, "i");
    assert_eq!(
        *rt.state.view(),
        ViewMode::Viewer {
            ref_id: harbor,
            return_to: Box::new(ViewMode::Canvas),
            siblings: stack.clone(),
        }
    );
    let shot = Shot::take(&mut rt, "viewer_from_board.png");
    shot.assert_color(
        center_of(&rt, "viewer-image"),
        color_of("Blue harbor"),
        "the stage paints the inspected image",
    );
    shot.assert_color(BARE, BACKDROP, "the board's poppy doesn't show through");
    key(&mut rt, Key::Escape);
    assert_eq!(*rt.state.view(), ViewMode::Canvas);
    let selected: Vec<_> = rt.state.scene().selection().iter().copied().collect();
    assert_eq!(
        selected,
        [board_item(&rt, harbor).expect("on the board").id],
        "the board comes back with its selection"
    );

    click_key(&mut rt, "sel-inspect");
    assert_eq!(viewing(&rt), (harbor, ViewMode::Canvas));
    click_key(&mut rt, "viewer-back");
    assert_eq!(*rt.state.view(), ViewMode::Canvas);
}

#[test]
fn the_inspector_saves_each_edit_and_a_tag_opens_the_library_narrowed_to_it() {
    let fixture = Fixture::new();
    let mut rt = fixture.open();
    let dune = fixture.id("Yellow dune");
    click_key(&mut rt, "view-library");
    click_key(&mut rt, &card_key(dune));
    assert_eq!(viewing(&rt).0, dune);

    click_key(&mut rt, VIEWER_NAME);
    retype(&mut rt, "Dune at dusk");
    key(&mut rt, Key::Enter);
    assert_eq!(fixture.stored(dune).record.name, "Dune at dusk");

    // A note saves when the field loses focus.
    click_key(&mut rt, VIEWER_NOTE);
    type_text(&mut rt, "Long shadows, low sun");
    assert_eq!(fixture.stored(dune).record.note, None, "not while typing");
    click(&mut rt, BARE);
    assert_eq!(
        fixture.stored(dune).record.note.as_deref(),
        Some("Long shadows, low sun")
    );

    click_key(&mut rt, VIEWER_SOURCE);
    type_text(&mut rt, "javascript:alert(1)");
    key(&mut rt, Key::Enter);
    assert_eq!(
        toast_text(&rt),
        "Couldn't save the source: invalid source_url: must be an http:// or https:// URL"
    );
    assert_eq!(fixture.stored(dune).record.source_url, None);
    retype(&mut rt, "https://example.com/dunes/dusk");
    key(&mut rt, Key::Enter);
    assert_eq!(
        fixture.stored(dune).record.source_url.as_deref(),
        Some("https://example.com/dunes/dusk")
    );

    assert_eq!(fixture.stored(dune).tags, ["warm"]);
    click_key(&mut rt, VIEWER_TAG);
    type_text(&mut rt, "Golden  Hour");
    key(&mut rt, Key::Enter);
    type_text(&mut rt, "desert");
    key(&mut rt, Key::Enter);
    assert_eq!(fixture.stored(dune).tags, ["desert", "golden hour", "warm"]);
    assert_eq!(rt.state.viewer().tag.text, "", "the field is ready again");
    key(&mut rt, Key::Escape);
    click_key(&mut rt, "viewer-untag-desert");
    assert_eq!(fixture.stored(dune).tags, ["golden hour", "warm"]);
    assert!(rt.find("viewer-untag-desert").is_none());

    Shot::take(&mut rt, "viewer_edited.png");
    let stored = fixture.stored(dune);
    assert_eq!(
        (
            stored.record.name.as_str(),
            stored.record.note.as_deref(),
            stored.record.source_url.as_deref(),
        ),
        (
            "Dune at dusk",
            Some("Long shadows, low sun"),
            Some("https://example.com/dunes/dusk"),
        ),
        "every edit is in SQLite together"
    );
    assert_eq!(
        fixture.listed(RefFilter {
            query: Some("dusk shadows".to_owned()),
            ..RefFilter::default()
        }),
        ["Dune at dusk"],
        "and in its search index"
    );

    click_key(&mut rt, "viewer-tag-warm");
    assert_eq!(*rt.state.view(), ViewMode::Gallery(GalleryScope::Library));
    assert_eq!(rt.state.gallery().tag(), Some("warm"));
    assert_eq!(sorted(listed(&rt)), ["Dune at dusk", "Red poppy"]);
    assert_eq!(cards(&rt, &fixture), ["Dune at dusk", "Red poppy"]);
}

#[test]
fn an_edit_still_in_its_field_is_saved_when_the_viewer_moves_on() {
    let fixture = Fixture::new();
    let mut rt = fixture.open();
    let fern = fixture.id("Green fern");
    key(&mut rt, Key::Tab);
    click_key(&mut rt, &card_key(fern));

    click_key(&mut rt, VIEWER_NAME);
    retype(&mut rt, "Fern in shade");
    assert_eq!(fixture.stored(fern).record.name, "Green fern");
    drop(rt);
    assert_eq!(
        fixture.stored(fern).record.name,
        "Fern in shade",
        "closing the app saves the field as it stands"
    );
}

/// The name, note and source SQLite holds for `id`.
fn stored_fields(fixture: &Fixture, id: RefId) -> (String, Option<String>, Option<String>) {
    let record = fixture.stored(id).record;
    (record.name, record.note, record.source_url)
}

#[test]
fn saving_one_field_keeps_what_another_writer_stored_in_the_others() {
    let fixture = Fixture::new();
    let mut rt = fixture.open();
    let fern = fixture.id("Green fern");
    click_key(&mut rt, "view-library");
    click_key(&mut rt, &card_key(fern));
    assert_eq!(field_text(&rt, VIEWER_NOTE), "Shade garden reference");

    // The CLI rewrites the note and adds a source while the viewer shows the ref.
    let (cli_note, cli_source) = ("Moved to the north bed", "https://example.com/ferns");
    fixture
        .library()
        .apply(Command::UpdateRef {
            id: fern,
            name: None,
            note: Some(Some(cli_note.to_owned())),
            source_url: Some(Some(cli_source.to_owned())),
        })
        .expect("the CLI's edit");
    let both = |name: &str| {
        (
            name.to_owned(),
            Some(cli_note.to_owned()),
            Some(cli_source.to_owned()),
        )
    };

    click_key(&mut rt, VIEWER_NAME);
    retype(&mut rt, "Fern in shade");
    key(&mut rt, Key::Enter);
    assert_eq!(stored_fields(&fixture, fern), both("Fern in shade"));
    assert_eq!(
        (field_text(&rt, VIEWER_NOTE), field_text(&rt, VIEWER_SOURCE)),
        (cli_note.to_owned(), cli_source.to_owned()),
        "the fields left alone show what the CLI stored"
    );

    // Leaving the viewer saves every edited field, and only those.
    retype(&mut rt, "Fern, north bed");
    click_key(&mut rt, "view-library");
    assert_eq!(*rt.state.view(), ViewMode::Gallery(GalleryScope::Library));
    assert_eq!(stored_fields(&fixture, fern), both("Fern, north bed"));
}

#[test]
fn an_edit_in_one_field_outlasts_the_save_of_another() {
    let fixture = Fixture::new();
    let mut rt = fixture.open();
    let fern = fixture.id("Green fern");
    click_key(&mut rt, "view-library");
    click_key(&mut rt, &card_key(fern));

    // A source the library refuses stays in its field, unsaved, while the name saves.
    click_key(&mut rt, VIEWER_SOURCE);
    type_text(&mut rt, "ferns.example");
    click_key(&mut rt, VIEWER_NAME);
    retype(&mut rt, "Fern in shade");
    key(&mut rt, Key::Enter);
    assert_eq!(
        stored_fields(&fixture, fern),
        (
            "Fern in shade".to_owned(),
            Some("Shade garden reference".to_owned()),
            None
        )
    );
    assert_eq!(field_text(&rt, VIEWER_SOURCE), "ferns.example");
}

#[test]
fn a_field_the_library_refuses_holds_the_viewer_open_on_its_draft() {
    let fixture = Fixture::new();
    let mut rt = fixture.open();
    let dune = fixture.id("Yellow dune");
    click_key(&mut rt, "view-library");
    click_key(&mut rt, &card_key(dune));
    let refused =
        "Couldn't save the source: invalid source_url: must be an http:// or https:// URL";
    let held = |rt: &Runtime<AppState>, leaving: &str| {
        assert_eq!(viewing(rt).0, dune, "{leaving} stays in the viewer");
        assert_eq!(toast_text(rt), refused, "{leaving} says why");
        assert_eq!(
            field_text(rt, VIEWER_SOURCE),
            "javascript:alert(1)",
            "{leaving} keeps the draft"
        );
        assert_eq!(fixture.stored(dune).record.source_url, None);
    };

    click_key(&mut rt, VIEWER_SOURCE);
    type_text(&mut rt, "javascript:alert(1)");
    click_key(&mut rt, "view-library");
    held(&rt, "Library");

    // So do the ways on to another image and back out, and closing the window.
    rt.state.ui.status_toast = None;
    key(&mut rt, Key::Right);
    held(&rt, "the next image");
    rt.state.ui.status_toast = None;
    click_key(&mut rt, "viewer-back");
    held(&rt, "Back");
    rt.state.ui.status_toast = None;
    assert!(!rt.state.flush(), "a close or a quit is put off");
    held(&rt, "closing");

    click_key(&mut rt, VIEWER_SOURCE);
    retype(&mut rt, "https://example.com/dunes");
    click_key(&mut rt, "view-library");
    assert_eq!(*rt.state.view(), ViewMode::Gallery(GalleryScope::Library));
    assert_eq!(
        fixture.stored(dune).record.source_url.as_deref(),
        Some("https://example.com/dunes")
    );
}

#[test]
fn trashing_in_the_viewer_clears_the_board_and_restoring_from_the_trash_puts_it_back() {
    let fixture = Fixture::new();
    let mut rt = fixture.open();
    let iris = fixture.id("Purple iris");
    type_text(&mut rt, "f");
    drag_image(&mut rt, iris, ScreenPt::new(520.0, 180.0));
    let placed = board_item(&rt, iris).expect("the iris is on the board");
    assert_eq!(fixture.stored_item(iris), Some(placed.clone()));

    type_text(&mut rt, "i");
    assert_eq!(viewing(&rt), (iris, ViewMode::Canvas));
    click_key(&mut rt, "viewer-trash");
    assert_eq!(toast_text(&rt), "Moved to the trash");
    assert!(fixture.stored(iris).record.deleted_at_ms.is_some());
    assert_eq!(viewing(&rt).0, iris, "the viewer stays, to take it back");

    key(&mut rt, Key::Escape);
    assert_eq!(*rt.state.view(), ViewMode::Canvas);
    assert_eq!(board_item(&rt, iris), None, "the board lost it at once");
    assert_eq!(rt.state.scene().items().len(), 5);
    assert_eq!(fixture.stored_item(iris), None);

    let others = sorted(
        REFERENCES
            .map(|reference| reference.0)
            .into_iter()
            .filter(|name| *name != "Purple iris")
            .chain(["Gray study"]),
    );
    click_key(&mut rt, "view-library");
    assert_eq!(sorted(listed(&rt)), others);
    assert_eq!(cards(&rt, &fixture), others);

    click_key(&mut rt, "view-trash");
    assert_eq!(*rt.state.view(), ViewMode::Gallery(GalleryScope::Trash));
    assert_eq!(listed(&rt), ["Purple iris"]);
    assert_eq!(cards(&rt, &fixture), ["Purple iris"]);
    let shot = Shot::take(&mut rt, "gallery_trash.png");
    shot.assert_color(
        center_of(&rt, &card_key(iris)),
        color_of("Purple iris"),
        "the trashed image's card paints",
    );

    click_key(&mut rt, &format!("restore-{iris}"));
    assert_eq!(
        *rt.state.view(),
        ViewMode::Gallery(GalleryScope::Trash),
        "Restore doesn't open the card"
    );
    assert_eq!(listed(&rt), Vec::<String>::new());
    assert_eq!(fixture.stored(iris).record.deleted_at_ms, None);
    click_key(&mut rt, "view-library");
    let mut everything = others.clone();
    everything.push("Purple iris".to_owned());
    everything.sort();
    assert_eq!(sorted(listed(&rt)), everything);

    click_key(&mut rt, "view-canvas");
    assert_eq!(
        board_item(&rt, iris),
        Some(placed.clone()),
        "back in its exact place"
    );
    assert_eq!(fixture.stored_item(iris), Some(placed));
    assert_eq!(rt.state.scene().items().len(), 6);
}

#[test]
fn restoring_in_the_viewer_takes_back_a_trashed_image() {
    let fixture = Fixture::new();
    let mut rt = fixture.open();
    let fern = fixture.id("Green fern");
    key(&mut rt, Key::Tab);
    click_key(&mut rt, &card_key(fern));
    click_key(&mut rt, "viewer-trash");
    assert!(fixture.stored(fern).record.deleted_at_ms.is_some());

    click_key(&mut rt, "viewer-trash");
    assert_eq!(toast_text(&rt), "Restored");
    assert_eq!(fixture.stored(fern).record.deleted_at_ms, None);
    key(&mut rt, Key::Escape);
    assert_eq!(
        sorted(listed(&rt)),
        sorted(REFERENCES.map(|reference| reference.0)),
        "the gallery it came from lists it still"
    );
}

#[test]
fn files_dropped_on_a_gallery_join_the_library_or_the_board_and_the_trash_takes_none() {
    let fixture = Fixture::new();
    let mut rt = fixture.open();
    let downloads = TempDir::new().expect("temp dir");
    let file = |name: &str, color: [u8; 3]| -> PathBuf {
        let path = downloads.path().join(name);
        std::fs::write(&path, picture(color, (320, 240), ImageFormat::Png)).expect("write image");
        path
    };
    let in_inbox = RefFilter {
        collection_id: Some(fixture.inbox),
        ..RefFilter::default()
    };
    let before = fixture.listed(RefFilter::default());

    click_key(&mut rt, "view-trash");
    rt.drop_files(
        vec![file("refused.png", [10, 200, 90])],
        Some((600.0, 400.0)),
    );
    settle(&mut rt);
    assert_eq!(
        toast_text(&rt),
        "The trash takes no new images: drop them on the library or a board"
    );
    assert_eq!(fixture.listed(RefFilter::default()), before);

    click_key(&mut rt, "view-library");
    let notes = downloads.path().join("notes.txt");
    std::fs::write(&notes, "not a picture").expect("write text");
    rt.drop_files(
        vec![file("loose.png", [200, 90, 10]), notes],
        Some((600.0, 400.0)),
    );
    settle(&mut rt);
    assert_eq!(toast_text(&rt), "Added 1 image · skipped 1 other file");
    assert!(listed(&rt).contains(&"loose.png".to_owned()));
    assert_eq!(
        fixture.stored(fixture.id("loose.png")).collections,
        [],
        "a drop on the library joins no collection"
    );
    assert!(
        !fixture
            .listed(in_inbox.clone())
            .contains(&"loose.png".to_owned())
    );

    click_key(&mut rt, "view-gallery");
    rt.drop_files(
        vec![file("pinned.png", [90, 10, 200])],
        Some((600.0, 400.0)),
    );
    settle(&mut rt);
    assert_eq!(toast_text(&rt), "Added 1 image");
    let pinned = fixture.id("pinned.png");
    assert!(listed(&rt).contains(&"pinned.png".to_owned()));
    assert!(fixture.listed(in_inbox).contains(&"pinned.png".to_owned()));

    key(&mut rt, Key::Tab);
    assert_eq!(*rt.state.view(), ViewMode::Canvas);
    assert_eq!(
        board_item(&rt, pinned),
        fixture.stored_item(pinned),
        "the board shows it where the library placed it"
    );
    assert!(board_item(&rt, pinned).is_some());
}

#[test]
fn leaving_the_board_saves_the_open_note_and_coming_back_unchanged_keeps_undo() {
    let fixture = Fixture::new();
    let mut rt = fixture.open();
    let lagoon = fixture.id("Teal lagoon");
    type_text(&mut rt, "f");
    let before = board_item(&rt, lagoon).expect("on the board");
    drag_image(&mut rt, lagoon, ScreenPt::new(300.0, 640.0));
    let moved = board_item(&rt, lagoon).expect("on the board");
    assert_ne!(moved, before);
    key(&mut rt, Key::Escape);

    type_text(&mut rt, "n");
    type_text(&mut rt, "Check the horizon line");
    let note_text = |fixture: &Fixture| -> Vec<String> {
        fixture
            .library()
            .load_canvas(fixture.inbox)
            .expect("load canvas")
            .items
            .into_iter()
            .filter_map(|item| match item.kind {
                CanvasItemKind::Note { text, .. } => Some(text),
                _ => None,
            })
            .collect()
    };
    assert_eq!(
        note_text(&fixture),
        Vec::<String>::new(),
        "the note is only in memory"
    );

    click_key(&mut rt, "view-gallery");
    assert_eq!(
        *rt.state.view(),
        ViewMode::Gallery(GalleryScope::Collection(fixture.inbox))
    );
    assert_eq!(note_text(&fixture), ["Check the horizon line"]);

    key(&mut rt, Key::Tab);
    assert_eq!(*rt.state.view(), ViewMode::Canvas);
    assert!(rt.state.scene().can_undo(), "undo outlives a look away");
    let undo = KeyEvent {
        key: Key::Command('z'),
        mods: Mods {
            cmd: true,
            ..Mods::default()
        },
    };
    rt.key(undo.clone());
    rt.key(undo.clone());
    rt.key(undo);
    settle(&mut rt);
    assert_eq!(board_item(&rt, lagoon), Some(before.clone()));
    assert_eq!(fixture.stored_item(lagoon), Some(before));
}

#[test]
fn picking_a_collection_follows_the_view_it_is_picked_from() {
    let fixture = Fixture::new();
    let mut rt = fixture.open();
    let pick_studies = |rt: &mut Runtime<AppState>| {
        click_key(rt, "collections");
        click_key(rt, "collection-1");
    };

    key(&mut rt, Key::Tab);
    pick_studies(&mut rt);
    assert_eq!(
        *rt.state.view(),
        ViewMode::Gallery(GalleryScope::Collection(fixture.studies)),
        "from a collection's gallery, the picked collection's gallery"
    );
    assert_eq!(listed(&rt), ["Gray study"]);

    // The viewer's collection chip opens that collection's board.
    click_key(&mut rt, "view-library");
    click_key(&mut rt, &card_key(fixture.id("Red poppy")));
    click_key(&mut rt, &format!("viewer-collection-{}", fixture.inbox));
    assert_eq!(*rt.state.view(), ViewMode::Canvas);
    assert_eq!(rt.state.active_collection(), fixture.inbox);
    assert_eq!(rt.state.scene().items().len(), 6);

    click_key(&mut rt, "view-trash");
    pick_studies(&mut rt);
    assert_eq!(
        *rt.state.view(),
        ViewMode::Canvas,
        "from the trash, its board"
    );
    assert_eq!(rt.state.active_collection(), fixture.studies);
}
