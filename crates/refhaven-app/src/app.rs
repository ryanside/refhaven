//! The app's state: the open library, the board on screen, its decoded images, and the window.
//!
//! The scene engine owns every rule about items and gestures. This layer feeds it input, writes
//! the deltas it returns to the library, and keeps the board's refs and pixels beside it.

use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use refhaven_core::{
    CanvasOp, CanvasSnapshot, CollectionRecord, Command as LibraryCommand, CommandOutcome,
    CoreError, Library, MAX_IMAGE_BYTES, PurImportReport, RefRecord,
};
use refhaven_scene::{
    BlobHash, Camera, CanvasItem, CanvasItemKind, CollectionId, Command as SceneCommand,
    Interaction, ItemId, NoteColor, PLACED_EDGE, PLACEMENT_GAP, Radians, RefId, SceneDelta,
    SceneInput, SceneMutation, SceneStore, ScreenPt, Size, WorldPt, fit_size, place_drop_row,
    screen_to_world,
};
use rune::{ClipboardContent, Image, ImageCache, ImageLimits, TextEdit, Waker, WindowHandle};

use crate::animation::{Frame, Playback};
use crate::gallery::Gallery;
use crate::quad_pass::CULL_MARGIN_PX;
use crate::viewer::Viewer;

mod views;

pub use views::{GalleryScope, Step, ViewMode};

/// How long the camera rests before its position is written, in seconds.
pub const CAMERA_SETTLE_SECS: f64 = 0.5;
/// How long a status message stays up, in seconds.
pub const TOAST_SECS: f64 = 2.6;
/// The window size the board assumes until the first layout reports the real one.
pub const DEFAULT_VIEWPORT: (f32, f32) = (1280.0, 800.0);
/// The background opacities the overlay control steps through.
pub const BACKGROUND_STEPS: [f32; 4] = [1.0, 0.85, 0.65, 0.45];

/// The longest edge Rune draws a decoded image at. A larger original decodes scaled down to it,
/// and stays byte-exact on disk.
const MAX_DRAWN_SIDE: u32 = 8192;
/// The largest original a scaled decode takes on: 65,535 px a side, about a gigapixel, and a
/// gigabyte of working memory for formats that can't decode in strips. Past these an image shows
/// as undecodable instead of stalling a decoder thread.
const MAX_SOURCE_SIDE: u32 = 65_535;
const MAX_SOURCE_PIXELS: u64 = 1 << 30;
const MAX_SOURCE_ALLOC: u64 = 1 << 30;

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
    /// Whether ⌘⇧L, the only way back out of click-through, reaches the app.
    pub release_shortcut: ReleaseShortcut,
}

/// Whether the system took the global shortcut that turns click-through off.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum ReleaseShortcut {
    /// Not asked for: headless runs, and windows that aren't ready yet.
    #[default]
    Unregistered,
    Registered,
    /// The system refused it, for this reason.
    Failed(String),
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
    /// The animated board images in view, each at the frame it shows now.
    playback: Playback,
    /// How many of the images on show, on the board, in the gallery and in the viewer, the view
    /// last drew as ready.
    ready_images: usize,
    /// The camera as the library last stored it for `active`.
    saved_camera: Camera,
    /// When a moved camera is due to be written.
    camera_due: Option<f64>,
    /// True only while `scene` reflects a loaded board from `library`.
    board_loaded: bool,
    /// Group parents stripped in memory because sibling members are in the trash.
    preserved_parents: HashMap<ItemId, ItemId>,
    view: ViewMode,
    gallery: Gallery,
    viewer: Viewer,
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
        scene.set_camera(first.camera);
        let mut state = Self {
            collections: library.list_collections()?,
            library,
            active: first.id,
            refs: HashMap::new(),
            scene,
            images: ImageCache::new(Arc::new(|| {})),
            decoded: HashMap::new(),
            playback: Playback::default(),
            ready_images: 0,
            saved_camera: first.camera,
            camera_due: None,
            board_loaded: false,
            preserved_parents: HashMap::new(),
            view: ViewMode::Canvas,
            gallery: Gallery::default(),
            viewer: Viewer::default(),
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
        self.sync_images();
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
        self.blob_for(ref_id).map(|(_, image)| image)
    }

    /// The blob an image item shows and its decode, if its ref is known.
    pub(crate) fn blob_for(&self, ref_id: RefId) -> Option<(BlobHash, &Image)> {
        let hash = self.refs.get(&ref_id)?.blob.hash;
        Some((hash, self.decoded.get(&hash)?))
    }

    /// The frame the board's animated image of `blob` shows now. `None` for a still, and for an
    /// animation out of view.
    pub(crate) fn frame(&self, blob: &BlobHash) -> Option<&Frame> {
        self.playback.frame(blob)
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

    /// Writes a committed scene change to the library in one transaction. When the library
    /// refuses it, the board goes back to what the library holds.
    fn persist_delta(&mut self, delta: SceneDelta) {
        if delta.is_empty() {
            return;
        }
        let ops = self.canvas_ops_from_delta(delta);
        let result = self.library.apply(LibraryCommand::ApplyCanvas {
            collection_id: self.active,
            ops,
        });
        match result {
            Ok(_) => self.sync_images(),
            Err(error) => {
                self.report("Couldn't save the board", &error);
                self.reload_board();
            }
        }
    }

    fn canvas_ops_from_delta(&self, delta: SceneDelta) -> Vec<CanvasOp> {
        delta
            .mutations
            .into_iter()
            .map(|mutation| match mutation {
                SceneMutation::Upsert(mut item) => {
                    if item.parent.is_none()
                        && let Some(&group_id) = self.preserved_parents.get(&item.id)
                    {
                        item.parent = Some(group_id);
                    }
                    CanvasOp::Upsert(item)
                }
                SceneMutation::Remove(id) => CanvasOp::Remove(id),
            })
            .collect()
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
        let mut imported = Imported::default();
        for image in images {
            let name = image.name.clone();
            let outcome = self.save_image(image, None);
            imported.count(&name, outcome);
        }
        self.toast(imported.message());
        self.place_imported(imported.saved, at);
    }

    /// Imports files at `at`, reading and saving one at a time. Images land on this board. A
    /// file over the library's size limit is turned away before it is read, and folders and
    /// unreadable files are skipped like any other file that isn't an image. Each PureRef board
    /// then becomes a collection of its own, and the last one is shown.
    pub fn import_files(&mut self, paths: &[PathBuf], at: WorldPt) {
        let (boards, images): (Vec<&PathBuf>, Vec<&PathBuf>) =
            paths.iter().partition(|path| is_pur(path));
        let mut said = Vec::new();
        if !images.is_empty() || boards.is_empty() {
            let mut imported = Imported::default();
            for path in images {
                let name = file_name(path);
                let outcome = read_image_file(path).and_then(|bytes| {
                    self.save_image(
                        NamedImage {
                            name: name.clone(),
                            bytes,
                        },
                        None,
                    )
                });
                imported.count(&name, outcome);
            }
            said.push(imported.message());
            self.place_imported(imported.saved, at);
        }
        for path in boards {
            said.push(self.import_pur(path));
        }
        self.toast(said.join(" · "));
    }

    /// Imports the PureRef board at `path` into a new collection and shows it whole. Returns
    /// how that went, to say.
    fn import_pur(&mut self, path: &Path) -> String {
        match self.library.import_pur_file(path, None) {
            Ok(report) => {
                let id = report.collection.id;
                self.collections.push(report.collection.clone());
                self.switch_collection(id);
                if self.active == id {
                    self.dispatch(SceneInput::Command(SceneCommand::FitAll));
                }
                pur_message(&report)
            }
            Err(error) => {
                let name = file_name(path);
                eprintln!("refhaven: couldn't import {name}: {error}");
                format!("Couldn't import {name}: {error}")
            }
        }
    }

    /// Saves an image to the library. With a collection, the library also places it on that
    /// collection's board.
    fn save_image(
        &mut self,
        image: NamedImage,
        collection_id: Option<CollectionId>,
    ) -> Result<RefRecord, CoreError> {
        let outcome = self.library.apply(LibraryCommand::SaveImage {
            bytes: image.bytes,
            name: image.name,
            note: None,
            source_url: None,
            collection_id,
        })?;
        let CommandOutcome::ImageSaved { record, .. } = outcome else {
            unreachable!("saving an image answers ImageSaved, not {outcome:?}");
        };
        Ok(record)
    }

    /// Lays the images an import saved in a row centered on `at`, as one undoable edit.
    fn place_imported(&mut self, saved: Vec<RefRecord>, at: WorldPt) {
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

    /// Keeps one decode for each image the board shows and no others: starts the missing ones
    /// and drops the rest, whose pixels go with their last handle.
    fn sync_images(&mut self) {
        let shown: HashMap<BlobHash, &RefRecord> = self
            .scene
            .items()
            .values()
            .filter_map(|item| match item.kind {
                CanvasItemKind::Image { ref_id, .. } => self.refs.get(&ref_id),
                _ => None,
            })
            .map(|record| (record.blob.hash, record))
            .collect();
        self.decoded.retain(|hash, _| shown.contains_key(hash));
        for (hash, record) in shown {
            self.decoded
                .entry(hash)
                .or_insert_with(|| decode(&self.images, record));
        }
    }

    /// Saves this board's open note and camera, and shows another collection: its gallery from
    /// a collection's gallery, and its board from anywhere else.
    pub fn switch_collection(&mut self, id: CollectionId) {
        self.ui.collections_menu_open = false;
        if id != self.active {
            if !self.flush() {
                return;
            }
            if let Err(error) = self.load_board(id) {
                self.report("Couldn't open the collection", &error);
                return;
            }
        }
        let next = match self.view {
            ViewMode::Gallery(GalleryScope::Collection(_)) => {
                ViewMode::Gallery(GalleryScope::Collection(id))
            }
            _ => ViewMode::Canvas,
        };
        self.show(next);
    }

    /// Saves what is still only in memory: the viewer's edited fields, the note being typed or
    /// the crop being made, and a view that hasn't settled. The window's close and quit hooks
    /// run it, and so does dropping the state.
    /// Returns `false` if the library refused a field, the note or the crop, each of which stays
    /// as it was to save again.
    pub fn flush(&mut self) -> bool {
        let fields_saved = self.save_viewer_fields();
        if !self.board_loaded {
            return fields_saved;
        }
        let edit_saved = self.flush_edit();
        self.save_camera();
        fields_saved && edit_saved
    }

    /// Writes the note being typed or the crop being made to SQLite, with whatever else ending
    /// the edit changes, as emptying a grouped note dissolves its group, before `self.scene`
    /// takes the change. If SQLite refuses the write, the scene, the editor and the draft stay
    /// intact so a later flush can retry.
    fn flush_edit(&mut self) -> bool {
        let commit = match self.scene.interaction() {
            Interaction::EditingNote { .. } => SceneCommand::CommitNote,
            Interaction::Cropping { .. } => SceneCommand::CommitCrop,
            _ => return true,
        };
        self.sync_note_draft();
        let mut next = self.scene.clone();
        let output = next.handle(SceneInput::Command(commit));
        if !output.delta.is_empty() {
            let ops = self.canvas_ops_from_delta(output.delta);
            if let Err(error) = self.library.apply(LibraryCommand::ApplyCanvas {
                collection_id: self.active,
                ops,
            }) {
                self.report("Couldn't save the board", &error);
                return false;
            }
        }
        self.scene = next;
        self.track_note_editing();
        self.sync_images();
        true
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
        self.show_board(snapshot);
        Ok(())
    }

    /// Reads the active board again after time away from it. A board the library holds as the
    /// scene does keeps its selection and undo history.
    fn refresh_board(&mut self) -> Result<(), CoreError> {
        let snapshot = self.library.load_canvas(self.active)?;
        let unchanged = self.board_loaded
            && snapshot.items.len() == self.scene.items().len()
            && snapshot
                .items
                .iter()
                .all(|item| self.scene.item(item.id) == Some(item));
        if unchanged {
            self.refs = snapshot.refs;
            self.sync_images();
        } else {
            self.show_board(snapshot);
        }
        Ok(())
    }

    fn show_board(&mut self, snapshot: CanvasSnapshot) {
        let stored_groups: HashSet<ItemId> = snapshot
            .items
            .iter()
            .filter(|item| item.is_group())
            .map(|item| item.id)
            .collect();
        let stored_parents: Vec<(ItemId, ItemId)> = snapshot
            .items
            .iter()
            .filter_map(|item| {
                let parent = item.parent?;
                stored_groups.contains(&parent).then_some((item.id, parent))
            })
            .collect();

        self.active = snapshot.collection.id;
        self.refs = snapshot.refs;
        self.ui.editing_note = None;
        self.ui.hovered_group = None;
        self.scene.load_items(snapshot.items);
        self.preserved_parents = stored_parents
            .into_iter()
            .filter(|(item_id, _)| {
                self.scene
                    .item(*item_id)
                    .is_some_and(|item| item.parent.is_none())
            })
            .collect();
        self.scene.set_camera(snapshot.collection.camera);
        self.saved_camera = snapshot.collection.camera;
        self.camera_due = None;
        self.board_loaded = true;
        self.sync_images();
    }

    /// Puts the board back to what the library holds, keeping the view. Undo history goes
    /// with it, since its steps lead to states the library never took.
    fn reload_board(&mut self) {
        let camera = self.scene.camera();
        match self.load_board(self.active) {
            Ok(()) => self.scene.set_camera(camera),
            Err(error) => {
                self.report("Couldn't reload the board", &error);
                if let Ok(collections) = self.library.list_collections() {
                    self.collections = collections;
                    if let Some(first) = self.collections.first()
                        && self.load_board(first.id).is_ok()
                    {
                        return;
                    }
                }
                self.board_loaded = false;
                self.refs.clear();
                self.decoded.clear();
                self.ready_images = 0;
                self.preserved_parents.clear();
                self.ui.editing_note = None;
                self.ui.hovered_group = None;
                self.scene.load_items(Vec::new());
                self.camera_due = None;
            }
        }
    }

    /// Writes the camera if it moved since the last write.
    pub fn save_camera(&mut self) {
        self.camera_due = None;
        if !self.board_loaded {
            return;
        }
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

    /// Turns click-through on or off. It only turns on while ⌘⇧L is registered, since that
    /// shortcut is the only way back to a window that takes no clicks.
    pub fn toggle_click_through(&mut self) {
        let on = !self.window.click_through;
        if on {
            let why = match &self.window.release_shortcut {
                ReleaseShortcut::Registered => None,
                ReleaseShortcut::Unregistered => Some("isn't registered".to_owned()),
                ReleaseShortcut::Failed(error) => Some(format!("couldn't be registered: {error}")),
            };
            if let Some(why) = why {
                self.toast(format!("Click-through stays off: ⌘⇧L, its way back, {why}"));
                return;
            }
        }
        if let Some(handle) = &self.window.window_handle
            && let Err(error) = handle.set_click_through(on)
        {
            self.toast(format!("Click-through failed: {error}"));
            return;
        }
        self.window.click_through = on;
        self.toast(if on {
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
            .chain(self.gallery.thumbnails())
            .chain(self.viewer.image())
            .filter(|image| image.is_ready())
            .count();
        if ready != self.ready_images {
            self.ready_images = ready;
            changed = true;
        }

        let (new_frame, next_frame) = self.play_animations(now);
        changed |= new_frame;
        if let Some(due) = next_frame {
            wake_at(due);
        }
        (changed, wake)
    }

    /// Plays the animated images the board has in view up to `now`. Returns whether any shows a
    /// new frame, and when the next frame of any is due.
    fn play_animations(&mut self, now: f64) -> (bool, Option<f64>) {
        let mut in_view = Vec::new();
        // Most boards have no animation, and skip the search for the ones in view.
        if self.view == ViewMode::Canvas && self.decoded.values().any(Image::is_animated) {
            for item in self.scene.visible_items(CULL_MARGIN_PX) {
                if let CanvasItemKind::Image { ref_id, .. } = item.kind
                    && let Some((blob, image)) = self.blob_for(ref_id)
                    && image.is_animated()
                {
                    in_view.push((blob, image.clone()));
                }
            }
        }
        self.playback.advance(now, &in_view)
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

impl Drop for AppState {
    fn drop(&mut self) {
        let _ = self.flush();
    }
}

/// Starts decoding a stored original. One past `MAX_DRAWN_SIDE` decodes scaled to fit it.
pub(crate) fn decode(images: &ImageCache, record: &RefRecord) -> Image {
    let (width, height) = (record.blob.width, record.blob.height);
    if width.max(height) <= MAX_DRAWN_SIDE {
        return images.file(&record.blob_path, 0.0, 1.0);
    }
    decode_scaled(images, record, MAX_DRAWN_SIDE as f32, 1.0)
}

/// Starts decoding a stored original scaled down to fit `size_pt` points square at `scale`
/// pixels a point, however large the original is up to the source limits.
pub(crate) fn decode_scaled(
    images: &ImageCache,
    record: &RefRecord,
    size_pt: f32,
    scale: f32,
) -> Image {
    let limits = ImageLimits::new()
        .with_max_source_side(MAX_SOURCE_SIDE)
        .with_max_source_pixels(MAX_SOURCE_PIXELS)
        .with_max_source_alloc(MAX_SOURCE_ALLOC);
    images.file_scaled_with_limits(&record.blob_path, size_pt, scale, limits)
}

/// Reads an image file, turning one over the library's size limit away before reading it and
/// bounding the read itself so a file that grows mid-read cannot exceed the limit in memory.
fn read_image_file(path: &Path) -> Result<Vec<u8>, CoreError> {
    let byte_size = std::fs::metadata(path)?.len();
    if byte_size > MAX_IMAGE_BYTES as u64 {
        return Err(CoreError::ImageTooLarge {
            byte_size: usize::try_from(byte_size).unwrap_or(usize::MAX),
            max_bytes: MAX_IMAGE_BYTES,
        });
    }
    let file = std::fs::File::open(path)?;
    let cap = usize::try_from(byte_size).unwrap_or(MAX_IMAGE_BYTES);
    let mut bytes = Vec::with_capacity(cap.min(MAX_IMAGE_BYTES));
    file.take(MAX_IMAGE_BYTES as u64 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > MAX_IMAGE_BYTES {
        return Err(CoreError::ImageTooLarge {
            byte_size: bytes.len(),
            max_bytes: MAX_IMAGE_BYTES,
        });
    }
    Ok(bytes)
}

/// Whether a file is a PureRef board, going by its name.
fn is_pur(path: &Path) -> bool {
    path.extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("pur"))
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map_or_else(|| "Image".to_owned(), |n| n.to_string_lossy().into_owned())
}

/// `n` of a thing, as "1 image" or "3 images".
fn counted(n: usize, thing: &str) -> String {
    format!("{n} {thing}{}", if n == 1 { "" } else { "s" })
}

/// How a PureRef import went, in a line.
fn pur_message(report: &PurImportReport) -> String {
    let made: Vec<String> = [(report.images, "image"), (report.notes, "note")]
        .into_iter()
        .filter(|(n, _)| *n > 0)
        .map(|(n, thing)| counted(n, thing))
        .collect();
    let made = if made.is_empty() {
        "nothing".to_owned()
    } else {
        made.join(" and ")
    };
    let mut parts = Vec::new();
    if report.used_fallback {
        parts.push(format!("Recovered {made} from PureRef"));
        parts.push("its layout couldn't be read".to_owned());
    } else {
        parts.push(format!("Imported {made} from PureRef"));
    }
    if report.skipped > 0 {
        parts.push(format!("skipped {}", counted(report.skipped, "item")));
    }
    parts.join(" · ")
}

/// What an import saved, and how many files it turned away and why.
#[derive(Default)]
struct Imported {
    saved: Vec<RefRecord>,
    too_large: usize,
    other: usize,
}

impl Imported {
    fn count(&mut self, name: &str, outcome: Result<RefRecord, CoreError>) {
        match outcome {
            Ok(record) => self.saved.push(record),
            Err(error) => {
                eprintln!("refhaven: skipped {name}: {error}");
                match error {
                    CoreError::ImageTooLarge { .. } => self.too_large += 1,
                    _ => self.other += 1,
                }
            }
        }
    }

    fn message(&self) -> String {
        let added = self.saved.len();
        if added == 0 && self.too_large == 0 {
            return "Nothing added: no images there".to_owned();
        }
        let mut parts = vec![match added {
            0 => "Nothing added".to_owned(),
            n => format!("Added {}", counted(n, "image")),
        }];
        if self.too_large > 0 {
            let limit_mb = MAX_IMAGE_BYTES / (1024 * 1024);
            parts.push(format!("{} over the {limit_mb} MB limit", self.too_large));
        }
        if self.other > 0 {
            parts.push(format!("skipped {}", counted(self.other, "other file")));
        }
        parts.join(" · ")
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
