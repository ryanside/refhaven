//! The app's state: the open library, the board on screen, its decoded images, and the window.
//!
//! The scene engine owns every rule about items and gestures. This layer feeds it input, writes
//! the deltas it returns to the library, and keeps the board's refs and pixels beside it.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;

use refhaven_core::{
    CanvasOp, CollectionRecord, Command as LibraryCommand, CommandOutcome, CoreError, Library,
    RefRecord,
};
use refhaven_scene::{
    BlobHash, Camera, CanvasItem, CanvasItemKind, CollectionId, Interaction, ItemId, NoteColor,
    PLACED_EDGE, PLACEMENT_GAP, Radians, RefId, SceneDelta, SceneInput, SceneMutation, SceneStore,
    ScreenPt, Size, WorldPt, fit_size, place_drop_row, screen_to_world,
};
use rune::{ClipboardContent, Image, ImageCache, TextEdit, Waker, WindowHandle};

/// How long the camera rests before its position is written, in seconds.
pub const CAMERA_SETTLE_SECS: f64 = 0.5;
/// How long a status message stays up, in seconds.
pub const TOAST_SECS: f64 = 2.6;
/// The window size the board assumes until the first layout reports the real one.
pub const DEFAULT_VIEWPORT: (f32, f32) = (1280.0, 800.0);
/// The background opacities the overlay control steps through.
pub const BACKGROUND_STEPS: [f32; 4] = [1.0, 0.85, 0.65, 0.45];

/// How the window sits on the desktop.
#[derive(Clone, Default)]
pub struct WindowMode {
    /// A transparent always-on-top panel over the whole display, PureRef's overlay mode.
    pub overlay: bool,
    /// The canvas backdrop's opacity, from `BACKGROUND_STEPS`.
    pub background_alpha: f32,
    /// Pointer input passes through the window to the apps behind it.
    pub click_through: bool,
    /// The native window, once it exists. Headless runs never get one.
    pub window_handle: Option<WindowHandle>,
}

impl WindowMode {
    pub fn normal() -> Self {
        Self {
            background_alpha: 1.0,
            ..Self::default()
        }
    }

    pub fn overlay() -> Self {
        Self {
            overlay: true,
            background_alpha: BACKGROUND_STEPS[2],
            ..Self::default()
        }
    }
}

/// A status message, and when it goes away. `until` is set by the first poll that sees it.
#[derive(Debug, Clone, PartialEq)]
pub struct Toast {
    pub text: String,
    pub until: Option<f64>,
}

/// State the chrome owns. Nothing here is saved.
pub struct Ui {
    pub collections_menu_open: bool,
    /// The name field of a collection being created. `None` when not creating one.
    pub new_collection: Option<TextEdit>,
    pub status_toast: Option<Toast>,
    /// The text field of the note being edited.
    pub note_draft: TextEdit,
    /// The note `note_draft` edits, while the scene is in `Interaction::EditingNote`.
    pub editing_note: Option<ItemId>,
    /// Space is held, so a primary drag pans.
    pub space_held: bool,
    /// The group under the pointer, whose frame shows.
    pub hovered_group: Option<ItemId>,
    /// A file drag is over the window.
    pub drop_hover: bool,
}

impl Default for Ui {
    fn default() -> Self {
        Self {
            collections_menu_open: false,
            new_collection: None,
            status_toast: None,
            note_draft: TextEdit::new(""),
            editing_note: None,
            space_held: false,
            hovered_group: None,
            drop_hover: false,
        }
    }
}

/// An image file's name and bytes, read but not yet saved.
pub struct NamedImage {
    pub name: String,
    pub bytes: Vec<u8>,
}

pub struct AppState {
    library: Library,
    collections: Vec<CollectionRecord>,
    active: CollectionId,
    refs: HashMap<RefId, RefRecord>,
    scene: SceneStore,
    images: ImageCache,
    decoded: HashMap<BlobHash, Image>,
    /// How many of `decoded` the view last drew as ready.
    ready_images: usize,
    /// The camera as the library last stored it for `active`.
    saved_camera: Camera,
    /// When a moved camera is due to be written.
    camera_due: Option<f64>,
    pub window: WindowMode,
    pub ui: Ui,
}

impl AppState {
    /// Opens the library's oldest collection. Images stay undecoded until `connect_images`
    /// supplies the waker that redraws the window when each one is ready.
    pub fn open(mut library: Library, window: WindowMode) -> Result<Self, CoreError> {
        let first = library.ensure_default_collection()?;
        let mut scene = SceneStore::new();
        scene.set_viewport(DEFAULT_VIEWPORT);
        let mut state = Self {
            collections: library.list_collections()?,
            library,
            active: first.id,
            refs: HashMap::new(),
            scene,
            images: ImageCache::new(Arc::new(|| {})),
            decoded: HashMap::new(),
            ready_images: 0,
            saved_camera: first.camera,
            camera_due: None,
            window,
            ui: Ui::default(),
        };
        state.load_board(first.id)?;
        Ok(state)
    }

    /// Starts decoding every image the board shows, off the UI thread, waking `waker` as each
    /// one finishes.
    pub fn connect_images(&mut self, waker: Waker) {
        self.images = ImageCache::new(waker);
        self.decoded.clear();
        self.ready_images = 0;
        self.request_images();
    }

    pub fn library(&self) -> &Library {
        &self.library
    }

    pub fn scene(&self) -> &SceneStore {
        &self.scene
    }

    pub fn collections(&self) -> &[CollectionRecord] {
        &self.collections
    }

    pub fn active_collection(&self) -> CollectionId {
        self.active
    }

    pub fn active_collection_name(&self) -> &str {
        self.collections
            .iter()
            .find(|c| c.id == self.active)
            .map_or("", |c| c.name.as_str())
    }

    /// The decoded image an image item shows, if its ref is known.
    pub fn image_for(&self, ref_id: RefId) -> Option<&Image> {
        let record = self.refs.get(&ref_id)?;
        self.decoded.get(&record.blob.hash)
    }

    pub fn decoded_images(&self) -> impl Iterator<Item = &Image> {
        self.decoded.values()
    }

    /// Feeds one input to the scene and stores whatever it commits.
    pub fn dispatch(&mut self, input: SceneInput) {
        self.sync_note_draft();
        let output = self.scene.handle(input);
        self.persist_delta(output.delta);
        self.track_note_editing();
    }

    /// Writes a committed scene change to the library in one transaction.
    pub fn persist_delta(&mut self, delta: SceneDelta) {
        if delta.is_empty() {
            return;
        }
        let ops = delta
            .mutations
            .into_iter()
            .map(|mutation| match mutation {
                SceneMutation::Upsert(item) => CanvasOp::Upsert(item),
                SceneMutation::Remove(id) => CanvasOp::Remove(id),
            })
            .collect();
        let result = self.library.apply(LibraryCommand::ApplyCanvas {
            collection_id: self.active,
            ops,
        });
        if let Err(error) = result {
            self.report("Couldn't save the board", &error);
        }
    }

    pub fn set_viewport(&mut self, viewport: (f32, f32)) {
        if viewport != self.scene.viewport() {
            self.scene.set_viewport(viewport);
        }
    }

    /// The world point at the middle of the window.
    pub fn view_center(&self) -> WorldPt {
        let (w, h) = self.scene.viewport();
        screen_to_world(self.scene.camera(), ScreenPt::new(w / 2.0, h / 2.0))
    }

    /// Recolors the selected notes.
    pub fn set_note_color(&mut self, color: NoteColor) {
        self.sync_note_draft();
        let delta = self.scene.set_note_color(color);
        self.persist_delta(delta);
        self.track_note_editing();
    }

    /// Saves each image to the library and lays them in a row centered on `at`, as one undoable
    /// edit. Bytes the library refuses are skipped and counted in the status message.
    pub fn import_images(&mut self, images: Vec<NamedImage>, at: WorldPt) {
        let total = images.len();
        let mut saved = Vec::new();
        for image in images {
            let name = image.name.clone();
            let outcome = self.library.apply(LibraryCommand::SaveImage {
                bytes: image.bytes,
                name: image.name,
                note: None,
                source_url: None,
                collection_id: None,
            });
            match outcome {
                Ok(CommandOutcome::ImageSaved { record, .. }) => saved.push(record),
                Ok(_) => {}
                Err(error) => eprintln!("refhaven: skipped {name}: {error}"),
            }
        }
        let added = saved.len();
        self.toast(import_message(added, total - added));
        if saved.is_empty() {
            return;
        }
        let sizes: Vec<Size> = saved
            .iter()
            .map(|record| {
                let natural =
                    Size::new(f64::from(record.blob.width), f64::from(record.blob.height));
                fit_size(natural, PLACED_EDGE)
            })
            .collect();
        let centers = place_drop_row(at, &sizes, PLACEMENT_GAP);
        let items = saved
            .iter()
            .zip(sizes.iter().zip(centers))
            .map(|(record, (size, center))| new_image_item(record.id, *size, center))
            .collect();
        self.refs
            .extend(saved.into_iter().map(|record| (record.id, record)));
        self.sync_note_draft();
        let delta = self.scene.add_items(items);
        self.persist_delta(delta);
        self.track_note_editing();
        self.request_images();
    }

    /// Reads image files from disk and imports them at `at`. Folders and unreadable files are
    /// skipped like any other file that isn't an image.
    pub fn import_files(&mut self, paths: &[PathBuf], at: WorldPt) {
        let images = paths
            .iter()
            .map(|path| NamedImage {
                name: path
                    .file_name()
                    .map_or_else(|| "Image".to_owned(), |n| n.to_string_lossy().into_owned()),
                bytes: std::fs::read(path).unwrap_or_default(),
            })
            .collect();
        self.import_images(images, at);
    }

    /// Pastes the clipboard's image or image files at the middle of the view.
    pub fn paste(&mut self, content: &ClipboardContent) {
        let at = self.view_center();
        if let Some(image) = content.image() {
            let pasted = NamedImage {
                name: "Pasted image.png".to_owned(),
                bytes: image.png().to_vec(),
            };
            self.import_images(vec![pasted], at);
        } else if !content.files().is_empty() {
            self.import_files(content.files(), at);
        } else {
            self.toast("The clipboard has no image to paste");
        }
    }

    /// Starts a decode for every image on the board that has none yet.
    fn request_images(&mut self) {
        let wanted: HashSet<BlobHash> = self
            .scene
            .items()
            .values()
            .filter_map(|item| match item.kind {
                CanvasItemKind::Image { ref_id, .. } => self.refs.get(&ref_id),
                _ => None,
            })
            .map(|record| record.blob.hash)
            .collect();
        for hash in wanted {
            if !self.decoded.contains_key(&hash) {
                let image = self.images.file(self.library.blob_path(hash), 0.0, 1.0);
                self.decoded.insert(hash, image);
            }
        }
    }

    /// Saves this board's camera and shows another collection.
    pub fn switch_collection(&mut self, id: CollectionId) {
        self.ui.collections_menu_open = false;
        if id == self.active {
            return;
        }
        self.dispatch(SceneInput::Command(refhaven_scene::Command::CommitNote));
        self.save_camera();
        if let Err(error) = self.load_board(id) {
            self.report("Couldn't open the collection", &error);
        }
    }

    /// Creates a collection and switches to it.
    pub fn create_collection(&mut self, name: &str) {
        let outcome = self.library.apply(LibraryCommand::CreateCollection {
            name: name.to_owned(),
        });
        match outcome {
            Ok(CommandOutcome::Collection(record)) => {
                let id = record.id;
                self.collections.push(record);
                self.ui.new_collection = None;
                self.switch_collection(id);
            }
            Ok(_) => {}
            Err(error) => self.report("Couldn't create the collection", &error),
        }
    }

    fn load_board(&mut self, id: CollectionId) -> Result<(), CoreError> {
        let snapshot = self.library.load_canvas(id)?;
        self.active = id;
        self.refs = snapshot.refs;
        self.ui.editing_note = None;
        self.ui.hovered_group = None;
        let repairs = self.scene.load_items(snapshot.items);
        self.persist_delta(repairs);
        self.scene.set_camera(snapshot.collection.camera);
        self.saved_camera = snapshot.collection.camera;
        self.camera_due = None;
        self.request_images();
        Ok(())
    }

    /// Writes the camera if it moved since the last write.
    pub fn save_camera(&mut self) {
        self.camera_due = None;
        let camera = self.scene.camera();
        if camera == self.saved_camera {
            return;
        }
        let result = self.library.apply(LibraryCommand::SaveCamera {
            collection_id: self.active,
            camera,
        });
        match result {
            Ok(_) => {
                self.saved_camera = camera;
                if let Some(record) = self.collections.iter_mut().find(|c| c.id == self.active) {
                    record.camera = camera;
                }
            }
            Err(error) => self.report("Couldn't save the view", &error),
        }
    }

    pub fn toggle_click_through(&mut self) {
        self.window.click_through = !self.window.click_through;
        if let Some(handle) = &self.window.window_handle
            && let Err(error) = handle.set_click_through(self.window.click_through)
        {
            self.toast(format!("Click-through failed: {error}"));
            return;
        }
        self.toast(if self.window.click_through {
            "Clicks pass through · ⌘⇧L to take them back"
        } else {
            "The board takes clicks again"
        });
    }

    /// Steps the backdrop to the next opacity in `BACKGROUND_STEPS`.
    pub fn cycle_background(&mut self) {
        let alpha = self.window.background_alpha;
        let next = BACKGROUND_STEPS
            .iter()
            .position(|step| (step - alpha).abs() < 0.01)
            .map_or(0, |i| (i + 1) % BACKGROUND_STEPS.len());
        self.window.background_alpha = BACKGROUND_STEPS[next];
    }

    pub fn toast(&mut self, text: impl Into<String>) {
        self.ui.status_toast = Some(Toast {
            text: text.into(),
            until: None,
        });
    }

    fn report(&mut self, what: &str, error: &CoreError) {
        eprintln!("refhaven: {what}: {error}");
        self.toast(format!("{what}: {error}"));
    }

    /// Runs before each frame's view. Returns whether anything visible changed, and when it next
    /// needs to run if nothing else wakes it.
    pub fn poll(&mut self, now: f64) -> (bool, Option<f64>) {
        let mut changed = self.sync_note_draft();
        let mut wake: Option<f64> = None;
        let mut wake_at = |at: f64| wake = Some(wake.map_or(at, |w| w.min(at)));

        if self.scene.camera() == self.saved_camera {
            self.camera_due = None;
        } else {
            let due = *self.camera_due.get_or_insert(now + CAMERA_SETTLE_SECS);
            if now >= due {
                self.save_camera();
            } else {
                wake_at(due);
            }
        }

        if let Some(toast) = &mut self.ui.status_toast {
            let until = *toast.until.get_or_insert(now + TOAST_SECS);
            if now >= until {
                self.ui.status_toast = None;
                changed = true;
            } else {
                wake_at(until);
            }
        }

        let ready = self
            .decoded
            .values()
            .filter(|image| image.is_ready())
            .count();
        if ready != self.ready_images {
            self.ready_images = ready;
            changed = true;
        }
        (changed, wake)
    }

    /// Copies the note field's text into the note being edited. Returns whether it changed.
    fn sync_note_draft(&mut self) -> bool {
        let Some(id) = self.ui.editing_note else {
            return false;
        };
        let current = match self.scene.item(id).map(|item| &item.kind) {
            Some(CanvasItemKind::Note { text, .. }) => text,
            _ => return false,
        };
        if *current == self.ui.note_draft.text {
            return false;
        }
        let text = self.ui.note_draft.text.clone();
        self.scene.handle(SceneInput::NoteText(text));
        true
    }

    /// Points the note field at the note the scene is editing, if any.
    fn track_note_editing(&mut self) {
        let editing = match self.scene.interaction() {
            Interaction::EditingNote { id, .. } => Some(*id),
            _ => None,
        };
        if editing == self.ui.editing_note {
            return;
        }
        self.ui.editing_note = editing;
        let text = editing
            .and_then(|id| match &self.scene.item(id)?.kind {
                CanvasItemKind::Note { text, .. } => Some(text.clone()),
                _ => None,
            })
            .unwrap_or_default();
        self.ui.note_draft = TextEdit::new(text);
    }
}

fn new_image_item(ref_id: RefId, size: Size, center: WorldPt) -> CanvasItem {
    CanvasItem {
        id: ItemId::new(),
        parent: None,
        center,
        width: size.width,
        height: size.height,
        rotation: Radians::ZERO,
        // `SceneStore::add_items` gives every new item its key on top of the stack.
        z: String::new(),
        kind: CanvasItemKind::Image {
            ref_id,
            crop: None,
            flip_x: false,
            flip_y: false,
            grayscale: false,
            opacity: 1.0,
        },
    }
}

fn import_message(added: usize, skipped: usize) -> String {
    let plural = |n: usize| if n == 1 { "" } else { "s" };
    match (added, skipped) {
        (0, _) => "Nothing added: no images there".to_owned(),
        (n, 0) => format!("Added {n} image{}", plural(n)),
        (n, s) => format!(
            "Added {n} image{} · skipped {s} other file{}",
            plural(n),
            plural(s)
        ),
    }
}
