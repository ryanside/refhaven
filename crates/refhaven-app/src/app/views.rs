//! What the window shows, and the moves between the board, the galleries and the viewer.
//!
//! Every move goes through `AppState::show`, which saves what the view being left holds only in
//! memory and reads what the next one shows from the library. A view therefore never draws
//! something SQLite doesn't hold, and an edit made in one view is there in the next.

use std::ops::Range;
use std::path::PathBuf;

use refhaven_core::{Command as LibraryCommand, CoreError};
use refhaven_scene::{CanvasItem, CanvasItemKind, CollectionId, RefId};

use super::{AppState, Imported, NamedImage, file_name, read_image_file};
use crate::gallery::Gallery;
use crate::viewer::{Field, Viewer};

/// Which refs a gallery lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GalleryScope {
    /// The images on one collection's board.
    Collection(CollectionId),
    /// Every image that isn't in the trash.
    Library,
    Trash,
}

/// What the window shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ViewMode {
    /// The active collection's board.
    Canvas,
    Gallery(GalleryScope),
    /// One image with its inspector.
    Viewer {
        ref_id: RefId,
        /// The board or gallery the viewer was opened from, and closes to.
        return_to: Box<ViewMode>,
        /// The refs Left and Right step through, in the order they were listed.
        siblings: Vec<RefId>,
    },
}

impl ViewMode {
    /// The board or gallery this view belongs to: itself, or the one a viewer closes to.
    pub fn base(&self) -> &ViewMode {
        match self {
            Self::Viewer { return_to, .. } => return_to.base(),
            base => base,
        }
    }
}

/// A move along the viewer's siblings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Previous,
    Next,
}

impl AppState {
    pub fn view(&self) -> &ViewMode {
        &self.view
    }

    pub fn gallery(&self) -> &Gallery {
        &self.gallery
    }

    pub(crate) fn gallery_mut(&mut self) -> &mut Gallery {
        &mut self.gallery
    }

    pub fn viewer(&self) -> &Viewer {
        &self.viewer
    }

    pub(crate) fn viewer_mut(&mut self) -> &mut Viewer {
        &mut self.viewer
    }

    /// Shows `next`. Returns `false`, staying on the current view with its drafts, when what is
    /// unsaved can't be saved or the library can't be read.
    pub fn show(&mut self, next: ViewMode) -> bool {
        if next == self.view {
            return true;
        }
        if !self.flush() {
            return false;
        }
        let entered = match &next {
            ViewMode::Canvas => self.refresh_board(),
            ViewMode::Gallery(scope) => {
                if self.view.base() != &next {
                    self.gallery.clear_filters();
                }
                self.gallery.refresh(&self.library, *scope)
            }
            ViewMode::Viewer { ref_id, .. } => {
                self.viewer.open(&self.library, &self.images, *ref_id)
            }
        };
        if let Err(error) = entered {
            self.report("Couldn't open that view", &error);
            return false;
        }
        if !matches!(next, ViewMode::Gallery(_)) {
            self.gallery.drop_thumbnails();
        }
        if !matches!(next, ViewMode::Viewer { .. }) {
            self.viewer.close();
        }
        self.ui.collections_menu_open = false;
        self.ui.drop_hover = false;
        self.view = next;
        true
    }

    /// Goes from the board to the active collection's gallery, or from a gallery to the board.
    pub fn toggle_gallery(&mut self) {
        let next = match self.view {
            ViewMode::Canvas => ViewMode::Gallery(GalleryScope::Collection(self.active)),
            ViewMode::Gallery(_) => ViewMode::Canvas,
            ViewMode::Viewer { .. } => return,
        };
        self.show(next);
    }

    /// The ref of the image that is the whole selection on the board.
    pub fn selected_image(&self) -> Option<RefId> {
        let mut selected = self.scene.selection().iter();
        let (Some(id), None) = (selected.next(), selected.next()) else {
            return None;
        };
        image_ref(self.scene.item(*id)?)
    }

    /// Opens the viewer on the one selected image, with the board's images as its siblings,
    /// bottom of the stack first. Returns whether one image was selected.
    pub fn inspect_selected(&mut self) -> bool {
        let Some(ref_id) = self.selected_image() else {
            return false;
        };
        let mut siblings: Vec<RefId> = Vec::new();
        for shown in self.scene.draw_order().into_iter().filter_map(image_ref) {
            if !siblings.contains(&shown) {
                siblings.push(shown);
            }
        }
        self.show(ViewMode::Viewer {
            ref_id,
            return_to: Box::new(ViewMode::Canvas),
            siblings,
        });
        true
    }

    /// Opens the viewer on a ref the gallery lists, with the listed refs as its siblings.
    pub fn open_viewer(&mut self, ref_id: RefId) {
        let siblings = self.gallery.refs().iter().map(|record| record.id).collect();
        self.show(ViewMode::Viewer {
            ref_id,
            return_to: Box::new(self.view.base().clone()),
            siblings,
        });
    }

    /// Shows the sibling before or after the one in the viewer. The ends don't wrap.
    pub fn step_viewer(&mut self, step: Step) {
        let ViewMode::Viewer {
            ref_id,
            return_to,
            siblings,
        } = &self.view
        else {
            return;
        };
        let Some(at) = siblings.iter().position(|id| id == ref_id) else {
            return;
        };
        let to = match step {
            Step::Previous => at.checked_sub(1),
            Step::Next => Some(at + 1),
        };
        let Some(&ref_id) = to.and_then(|to| siblings.get(to)) else {
            return;
        };
        let next = ViewMode::Viewer {
            ref_id,
            return_to: return_to.clone(),
            siblings: siblings.clone(),
        };
        self.show(next);
    }

    /// Goes back to the board or gallery the viewer was opened from.
    pub fn close_viewer(&mut self) {
        if let ViewMode::Viewer { return_to, .. } = &self.view {
            let back = (**return_to).clone();
            self.show(back);
        }
    }

    /// Lists the gallery again, after its filters or the library changed.
    pub fn refresh_gallery(&mut self) {
        let ViewMode::Gallery(scope) = self.view else {
            return;
        };
        if let Err(error) = self.gallery.refresh(&self.library, scope) {
            self.report("Couldn't list the images", &error);
        }
    }

    /// Narrows the gallery to refs with `tag`, or lifts that when it is the tag already set.
    pub fn toggle_gallery_tag(&mut self, tag: &str) {
        self.gallery.toggle_tag(tag);
        self.refresh_gallery();
    }

    pub fn clear_gallery_filters(&mut self) {
        self.gallery.clear_filters();
        self.refresh_gallery();
    }

    /// Keeps thumbnails for the cards in `visible` and a screenful either side. Returns whether
    /// the set of thumbnails changed.
    pub(crate) fn show_thumbnails(&mut self, visible: Range<usize>) -> bool {
        self.gallery.show_thumbnails(&self.images, visible)
    }

    /// Saves dropped image files to the library, and onto the collection's board when the
    /// gallery shows a collection. The trash takes none.
    pub fn import_into_gallery(&mut self, paths: &[PathBuf]) {
        let collection_id = match self.view {
            ViewMode::Gallery(GalleryScope::Collection(id)) => Some(id),
            ViewMode::Gallery(GalleryScope::Library) => None,
            ViewMode::Gallery(GalleryScope::Trash) => {
                self.toast("The trash takes no new images: drop them on the library or a board");
                return;
            }
            ViewMode::Canvas | ViewMode::Viewer { .. } => return,
        };
        let mut imported = Imported::default();
        for path in paths {
            let name = file_name(path);
            let outcome = read_image_file(path).and_then(|bytes| {
                self.save_image(
                    NamedImage {
                        name: name.clone(),
                        bytes,
                    },
                    collection_id,
                )
            });
            imported.count(&name, outcome);
        }
        self.toast(imported.message());
        self.refresh_gallery();
    }

    /// Takes a ref the gallery lists out of the trash.
    pub fn restore_ref(&mut self, id: RefId) {
        match self.library.apply(LibraryCommand::RestoreRef { id }) {
            Ok(_) => self.toast("Restored"),
            Err(error) => self.report("Couldn't restore the image", &error),
        }
        self.refresh_gallery();
    }

    /// Saves one of the inspector's fields if it was edited. Returns `false` when the library
    /// refuses it, which leaves the field as typed and says why.
    pub fn save_viewer_field(&mut self, field: Field) -> bool {
        let saved = self.viewer.save(&mut self.library, field);
        let taken = saved.is_ok();
        self.report_failed(field.failure(), saved);
        taken
    }

    /// Saves every edited field of the inspector. Returns whether the library took them all. One
    /// it refuses doesn't keep the rest from saving.
    pub(super) fn save_viewer_fields(&mut self) -> bool {
        let mut all = true;
        for field in Field::ALL {
            all &= self.save_viewer_field(field);
        }
        all
    }

    /// Adds the tag typed in the inspector to the ref in the viewer.
    pub fn add_viewer_tag(&mut self) {
        let added = self.viewer.add_tag(&mut self.library);
        self.report_failed("Couldn't add the tag", added);
    }

    pub fn remove_viewer_tag(&mut self, tag: &str) {
        let removed = self.viewer.remove_tag(&mut self.library, tag);
        self.report_failed("Couldn't remove the tag", removed);
    }

    /// Moves the ref in the viewer to the trash, or takes it back out.
    pub fn set_viewed_trashed(&mut self, trashed: bool) {
        match self.viewer.set_trashed(&mut self.library, trashed) {
            Ok(()) if trashed => self.toast("Moved to the trash"),
            Ok(()) => self.toast("Restored"),
            Err(error) => self.report("Couldn't move the image", &error),
        }
    }

    /// Shows the library's gallery narrowed to the refs with `tag`.
    pub fn show_tag(&mut self, tag: &str) {
        if self.show(ViewMode::Gallery(GalleryScope::Library)) {
            self.gallery.show_only_tag(tag);
            self.refresh_gallery();
        }
    }

    fn report_failed(&mut self, what: &str, outcome: Result<(), CoreError>) {
        if let Err(error) = outcome {
            self.report(what, &error);
        }
    }
}

fn image_ref(item: &CanvasItem) -> Option<RefId> {
    match item.kind {
        CanvasItemKind::Image { ref_id, .. } => Some(ref_id),
        _ => None,
    }
}
