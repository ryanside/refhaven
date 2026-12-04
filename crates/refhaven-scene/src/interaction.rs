//! The pointer's one interaction at a time, and the typed input the app feeds the scene.
//!
//! A gesture that edits items keeps the items' state from the press. It writes previews straight
//! into the store, so the renderer always draws the store, and on release records that snapshot
//! as one undo entry. Cancel puts the snapshot back, leaving no history and no write.

use std::collections::BTreeSet;

use crate::camera::{self, MAX_ZOOM, MIN_ZOOM};
use crate::crop;
use crate::geom::{Size, WorldRect, add, sub};
use crate::history::SceneDelta;
use crate::hit::{self, FrameHandle, HANDLE_RADIUS_PX, ResizeHandle};
use crate::order;
use crate::store::{ArrangeMode, Dirty, FlipAxis, SceneStore, Snapshot, VALID_KEYS};
use crate::transform;
use crate::types::{
    CanvasItem, CanvasItemKind, ItemId, NormalizedRect, NoteColor, Radians, ScreenPt, WorldPt,
};

/// How far, in screen pixels, a press travels before it moves, resizes, turns, or draws anything.
pub const DRAG_THRESHOLD_PX: f32 = 3.0;
/// Zoom per pixel of wheel travel with the command key held: each 100 px doubles or halves it.
pub const WHEEL_ZOOM_RATE: f64 = std::f64::consts::LN_2 / 100.0;
/// A new note's size on screen, in pixels at the zoom it is added at.
pub const NOTE_SIZE_PX: Size = Size::new(240.0, 160.0);

/// Where a press started, and whether it has travelled past `DRAG_THRESHOLD_PX` yet. Once it has,
/// it counts as moved even if it comes back.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Press {
    pub screen: ScreenPt,
    pub world: WorldPt,
    pub moved: bool,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub enum Interaction {
    #[default]
    Idle,
    Panning {
        last: ScreenPt,
    },
    /// A rectangle from the press to the pointer that selects what it touches. `additive` adds to
    /// `restore`, the selection at the press, which cancel puts back.
    Marquee {
        press: Press,
        current: WorldPt,
        additive: bool,
        restore: BTreeSet<ItemId>,
    },
    /// Moving the selection. A press that never moves selects only `collapse_to`, the item a
    /// click on an already selected item means.
    Dragging {
        press: Press,
        before: Snapshot,
        collapse_to: Option<ItemId>,
    },
    Resizing {
        press: Press,
        before: Snapshot,
        handle: ResizeHandle,
    },
    Rotating {
        press: Press,
        before: Snapshot,
        pivot: WorldPt,
    },
    /// The app's text field edits the note. `before` is the note before the edit, `None` for a
    /// note this edit creates.
    EditingNote {
        id: ItemId,
        before: Option<CanvasItem>,
    },
    /// Trimming the image `id`. Its frame's handles move its crop's edges, and `drag` is the one
    /// held down. A press elsewhere on the whole image keeps cropping, and one off it saves the
    /// crop and then acts as usual. `before` is the image when cropping began, which cancel puts
    /// back and saving records against as one undo entry.
    Cropping {
        id: ItemId,
        before: CanvasItem,
        drag: Option<CropDrag>,
    },
}

/// A crop handle held down, and the crop when it was pressed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CropDrag {
    pub press: Press,
    pub handle: ResizeHandle,
    pub from: NormalizedRect,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PointerButton {
    Primary,
    Middle,
    Secondary,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Modifiers {
    pub shift: bool,
    pub alt: bool,
    /// Cmd on macOS, Ctrl elsewhere.
    pub command: bool,
    /// The pan key, Space, is held.
    pub space: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SceneInput {
    PointerDown {
        pos: ScreenPt,
        button: PointerButton,
        modifiers: Modifiers,
        /// 2 for the second press of a double click.
        clicks: u8,
    },
    PointerMove {
        pos: ScreenPt,
        modifiers: Modifiers,
    },
    /// Ends the press. The pointer's last `PointerMove` is where it ended.
    PointerUp,
    /// Scroll travel in screen pixels. It pans, or with the command key zooms about `pos`.
    Wheel {
        pos: ScreenPt,
        delta: ScreenPt,
        modifiers: Modifiers,
    },
    /// A trackpad pinch that multiplies the zoom by `scale` about `pos`.
    Pinch {
        pos: ScreenPt,
        scale: f64,
    },
    /// The text of the note being edited, as its text field now holds it.
    NoteText(String),
    Command(Command),
}

/// A keyboard shortcut or toolbar action, already mapped from the platform's keys.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Command {
    /// Escape: cancels the interaction, or clears the selection when there is none.
    Cancel,
    Delete,
    SelectAll,
    Undo,
    Redo,
    BringToFront,
    SendToBack,
    Group,
    Ungroup,
    ToggleGrayscale,
    Flip(FlipAxis),
    Rotate(Radians),
    Arrange(ArrangeMode),
    /// Adds an empty note at the center of the view and starts editing it.
    AddNote(NoteColor),
    /// Saves the note being edited, as Mod+Enter does.
    CommitNote,
    /// Starts cropping the one image in the selection. Nothing changes when it is already the
    /// image being cropped.
    EnterCrop,
    /// Saves the crop being edited as one undo entry.
    CommitCrop,
    /// Shows every selected image whole again, each keeping its center. While an image is being
    /// cropped, widens its crop to the whole image instead, which is saved or cancelled with the
    /// rest of the crop.
    ResetCrop,
    FitAll,
    ActualSize,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct SceneOutput {
    pub dirty: Dirty,
    /// What storage must write. Empty unless an edit was committed, undone, or redone.
    pub delta: SceneDelta,
}

impl SceneStore {
    /// Feeds one input through the interaction state machine.
    pub fn handle(&mut self, input: SceneInput) -> SceneOutput {
        let was_active = !matches!(self.interaction, Interaction::Idle);
        let delta = match input {
            SceneInput::PointerDown {
                pos,
                button,
                modifiers,
                clicks,
            } => self.pointer_down(pos, button, modifiers, clicks),
            SceneInput::PointerMove { pos, modifiers } => {
                self.pointer_move(pos, modifiers);
                SceneDelta::default()
            }
            SceneInput::PointerUp => self.pointer_up(),
            SceneInput::Wheel {
                pos,
                delta,
                modifiers,
            } => {
                let camera = if modifiers.command {
                    let factor = (-f64::from(delta.y) * WHEEL_ZOOM_RATE).exp();
                    camera::zoom_at(self.camera, pos, factor, MIN_ZOOM, MAX_ZOOM)
                } else {
                    camera::pan(self.camera, ScreenPt::new(-delta.x, -delta.y))
                };
                self.set_camera(camera);
                SceneDelta::default()
            }
            SceneInput::Pinch { pos, scale } => {
                self.set_camera(camera::zoom_at(self.camera, pos, scale, MIN_ZOOM, MAX_ZOOM));
                SceneDelta::default()
            }
            SceneInput::NoteText(text) => {
                if let Interaction::EditingNote { id, .. } = self.interaction {
                    self.modify(id, |item| {
                        if let CanvasItemKind::Note { text: current, .. } = &mut item.kind {
                            *current = text;
                        }
                    });
                }
                SceneDelta::default()
            }
            SceneInput::Command(command) => self.command(command),
        };
        self.dirty.overlay |= was_active || !matches!(self.interaction, Interaction::Idle);
        SceneOutput {
            dirty: self.take_dirty(),
            delta,
        }
    }

    /// Ends the interaction so that an edit can run: a gesture in flight is cancelled, and a
    /// note or crop being edited is saved. Returns the save.
    pub(crate) fn settle(&mut self) -> SceneDelta {
        match std::mem::take(&mut self.interaction) {
            Interaction::EditingNote { id, before } => self.commit_note(id, before),
            Interaction::Cropping { id, before, .. } => {
                self.record(Snapshot::from([(id, Some(before))]), self.selection.clone())
            }
            other => {
                self.cancel(other);
                SceneDelta::default()
            }
        }
    }

    /// Undoes whatever the interaction changed. It is already taken out of the store.
    fn cancel(&mut self, interaction: Interaction) {
        match interaction {
            Interaction::Idle | Interaction::Panning { .. } => {}
            Interaction::Marquee { restore, .. } => self.set_selection(restore),
            Interaction::Dragging { before, .. }
            | Interaction::Resizing { before, .. }
            | Interaction::Rotating { before, .. } => self.restore(before),
            Interaction::EditingNote { id, before } => self.restore(Snapshot::from([(id, before)])),
            Interaction::Cropping { id, before, .. } => {
                self.restore(Snapshot::from([(id, Some(before))]));
            }
        }
    }

    /// Saves a note edit as one undo entry. A note left with no text is removed, and a new one
    /// left empty leaves nothing behind.
    fn commit_note(&mut self, id: ItemId, before: Option<CanvasItem>) -> SceneDelta {
        let empty = self.items.get(&id).is_some_and(|item| {
            matches!(&item.kind, CanvasItemKind::Note { text, .. } if text.trim().is_empty())
        });
        if empty {
            self.take(id);
        }
        self.record(Snapshot::from([(id, before)]), self.selection.clone())
    }

    fn command(&mut self, command: Command) -> SceneDelta {
        match command {
            Command::Cancel => {
                match std::mem::take(&mut self.interaction) {
                    Interaction::Idle => self.clear_selection(),
                    other => self.cancel(other),
                }
                SceneDelta::default()
            }
            Command::CommitNote | Command::CommitCrop => self.settle(),
            Command::EnterCrop => self.enter_crop(),
            Command::ResetCrop => self.reset_crop(),
            Command::Delete => self.remove_selected(),
            Command::SelectAll => {
                let delta = self.settle();
                self.select_all();
                delta
            }
            Command::Undo => self.undo(),
            Command::Redo => self.redo(),
            Command::BringToFront => self.bring_selected_to_front(),
            Command::SendToBack => self.send_selected_to_back(),
            Command::Group => self.group_selected(),
            Command::Ungroup => self.ungroup_selected(),
            Command::ToggleGrayscale => self.toggle_grayscale_selected(),
            Command::Flip(axis) => self.flip_selected(axis),
            Command::Rotate(angle) => self.rotate_selected(angle),
            Command::Arrange(mode) => self.arrange_selected(mode),
            Command::AddNote(color) => self.add_note(color),
            Command::FitAll => {
                self.fit_all();
                SceneDelta::default()
            }
            Command::ActualSize => {
                self.actual_size();
                SceneDelta::default()
            }
        }
    }

    fn add_note(&mut self, color: NoteColor) -> SceneDelta {
        let delta = self.settle();
        let view = camera::visible_world_rect(self.camera, self.viewport);
        let note = CanvasItem {
            id: ItemId::new(),
            parent: None,
            center: view.center(),
            width: NOTE_SIZE_PX.width / self.camera.zoom,
            height: NOTE_SIZE_PX.height / self.camera.zoom,
            rotation: Radians::ZERO,
            z: order::key_after(self.top_key()).expect(VALID_KEYS),
            kind: CanvasItemKind::Note {
                text: String::new(),
                color,
            },
        };
        let id = note.id;
        self.put(note);
        self.set_selection(BTreeSet::from([id]));
        self.interaction = Interaction::EditingNote { id, before: None };
        delta
    }

    fn enter_crop(&mut self) -> SceneDelta {
        if let Interaction::Cropping { id, .. } = self.interaction
            && self.selected_image().is_some_and(|image| image.id == id)
        {
            return SceneDelta::default();
        }
        let delta = self.settle();
        if let Some(before) = self.selected_image().cloned() {
            self.interaction = Interaction::Cropping {
                id: before.id,
                before,
                drag: None,
            };
        }
        delta
    }

    /// The image in the selection, when it holds exactly one.
    fn selected_image(&self) -> Option<&CanvasItem> {
        let mut images = self
            .selected_items()
            .filter(|item| matches!(item.kind, CanvasItemKind::Image { .. }));
        match (images.next(), images.next()) {
            (Some(image), None) => Some(image),
            _ => None,
        }
    }

    /// Shows the selected images whole again as one edit. While an image is being cropped, it
    /// instead widens that crop to the whole image, where its pixels already are, and lets go of
    /// any handle held. Cropping goes on from the image it began with, so nothing is saved yet.
    fn reset_crop(&mut self) -> SceneDelta {
        let Interaction::Cropping { id, before, drag } = &mut self.interaction else {
            return self.reset_crop_selected();
        };
        *drag = None;
        let (id, full) = (*id, crop::uncropped_world_box(before));
        self.modify(id, |item| {
            if let (Some(full), CanvasItemKind::Image { crop, .. }) = (full, &mut item.kind) {
                *crop = None;
                item.set_obb(full);
            }
        });
        SceneDelta::default()
    }

    fn pointer_down(
        &mut self,
        pos: ScreenPt,
        button: PointerButton,
        modifiers: Modifiers,
        clicks: u8,
    ) -> SceneDelta {
        let world = camera::screen_to_world(self.camera, pos);
        let press = Press {
            screen: pos,
            world,
            moved: false,
        };
        if let Interaction::EditingNote { id, .. } = self.interaction
            && self
                .items
                .get(&id)
                .is_some_and(|note| hit::hit_test_item(note, world))
        {
            return SceneDelta::default();
        }
        if button == PointerButton::Primary
            && !modifiers.space
            && let Interaction::Cropping { id, drag, .. } = &mut self.interaction
            && let Some(image) = self.items.get(id)
        {
            if let Some(FrameHandle::Resize(handle)) =
                hit::hit_test_handle(image.obb(), self.camera, pos, HANDLE_RADIUS_PX)
                && let CanvasItemKind::Image { crop, .. } = image.kind
            {
                *drag = Some(CropDrag {
                    press,
                    handle,
                    from: crop.unwrap_or(NormalizedRect::FULL),
                });
                return SceneDelta::default();
            }
            if crop::uncropped_world_box(image).is_some_and(|full| full.contains(world)) {
                return SceneDelta::default();
            }
        }
        let delta = self.settle();
        self.interaction = match button {
            PointerButton::Middle => Interaction::Panning { last: pos },
            PointerButton::Primary if modifiers.space => Interaction::Panning { last: pos },
            PointerButton::Primary => self.press(press, modifiers, clicks),
            PointerButton::Secondary => Interaction::Idle,
        };
        delta
    }

    /// The interaction a primary press starts: on a handle of the selection's frame, a resize or
    /// a turn; on an item, a drag, a note edit on a double click, or with Shift a toggle of its
    /// group in the selection; on empty canvas, a marquee.
    fn press(&mut self, press: Press, modifiers: Modifiers, clicks: u8) -> Interaction {
        if let Some(frame) = self.selection_frame()
            && let Some(handle) =
                hit::hit_test_handle(frame, self.camera, press.screen, HANDLE_RADIUS_PX)
        {
            let before = self.snapshot(self.selection.clone());
            return match handle {
                FrameHandle::Resize(handle) => Interaction::Resizing {
                    press,
                    before,
                    handle,
                },
                FrameHandle::Rotate => Interaction::Rotating {
                    press,
                    before,
                    pivot: frame.center,
                },
            };
        }
        let Some(hit) = hit::hit_test(self.items.values(), press.world) else {
            return Interaction::Marquee {
                press,
                current: press.world,
                additive: modifiers.shift,
                restore: self.selection.clone(),
            };
        };
        let (id, is_note) = (hit.id, matches!(hit.kind, CanvasItemKind::Note { .. }));
        let group = self.expand_groups([id]);
        let selected = self.selection.contains(&id);
        if clicks >= 2 && is_note {
            self.set_selection(group);
            return Interaction::EditingNote {
                id,
                before: self.items.get(&id).cloned(),
            };
        }
        if modifiers.shift && selected {
            let rest = self.selection.difference(&group).copied().collect();
            self.set_selection(rest);
            return Interaction::Idle;
        }
        if !selected {
            let selection = if modifiers.shift {
                self.selection.union(&group).copied().collect()
            } else {
                group
            };
            self.set_selection(selection);
        }
        Interaction::Dragging {
            press,
            before: self.snapshot(self.selection.clone()),
            collapse_to: (selected && !modifiers.shift).then_some(id),
        }
    }

    fn pointer_move(&mut self, pos: ScreenPt, modifiers: Modifiers) {
        let world = camera::screen_to_world(self.camera, pos);
        let mut interaction = std::mem::take(&mut self.interaction);
        match &mut interaction {
            Interaction::Idle
            | Interaction::EditingNote { .. }
            | Interaction::Cropping { drag: None, .. } => {}
            Interaction::Cropping {
                id,
                before,
                drag: Some(drag),
            } => {
                if travelled(&mut drag.press, pos)
                    && let Some(full) = crop::uncropped_world_box(before)
                {
                    let drag = *drag;
                    self.modify(*id, |item| {
                        crop::drag_crop(item, full, drag.from, drag.handle, world);
                    });
                }
            }
            Interaction::Panning { last } => {
                self.set_camera(camera::pan(
                    self.camera,
                    ScreenPt::new(pos.x - last.x, pos.y - last.y),
                ));
                *last = pos;
            }
            Interaction::Marquee {
                press,
                current,
                additive,
                restore,
            } => {
                if travelled(press, pos) {
                    *current = world;
                    let hits = hit::items_in_rect(
                        self.items.values(),
                        WorldRect::from_corners(press.world, world),
                    );
                    let mut selection = self.expand_groups(hits);
                    if *additive {
                        selection.extend(restore.iter().copied());
                    }
                    self.set_selection(selection);
                }
            }
            Interaction::Dragging { press, before, .. } => {
                if travelled(press, pos) {
                    let offset = sub(world, press.world);
                    for origin in before.values().flatten() {
                        let center = add(origin.center, offset);
                        self.modify(origin.id, |item| item.center = center);
                    }
                }
            }
            Interaction::Resizing {
                press,
                before,
                handle,
            } => {
                if travelled(press, pos) {
                    self.resize_from(
                        before,
                        *handle,
                        world,
                        keeps_aspect(before) != modifiers.shift,
                    );
                }
            }
            Interaction::Rotating {
                press,
                before,
                pivot,
            } => {
                if travelled(press, pos) {
                    let swept = transform::swept_angle(*pivot, press.world, world);
                    let angle = match before.values().flatten().collect::<Vec<_>>().as_slice() {
                        _ if !modifiers.shift => swept,
                        // One item ends on a step, so Shift can stand a turned item upright.
                        [only] => transform::snap_angle(only.rotation.0 + swept) - only.rotation.0,
                        _ => transform::snap_angle(swept),
                    };
                    self.rotate_from(before, *pivot, angle);
                }
            }
        }
        self.interaction = interaction;
    }

    fn pointer_up(&mut self) -> SceneDelta {
        match std::mem::take(&mut self.interaction) {
            Interaction::Marquee {
                press, additive, ..
            } => {
                if !press.moved && !additive {
                    self.clear_selection();
                }
                SceneDelta::default()
            }
            Interaction::Dragging {
                press,
                before,
                collapse_to,
            } => {
                if press.moved {
                    return self.record(before, self.selection.clone());
                }
                if let Some(id) = collapse_to {
                    self.select([id]);
                }
                SceneDelta::default()
            }
            Interaction::Resizing { press, before, .. }
            | Interaction::Rotating { press, before, .. } => {
                if press.moved {
                    self.record(before, self.selection.clone())
                } else {
                    SceneDelta::default()
                }
            }
            editing @ Interaction::EditingNote { .. } => {
                self.interaction = editing;
                SceneDelta::default()
            }
            Interaction::Cropping { id, before, .. } => {
                self.interaction = Interaction::Cropping {
                    id,
                    before,
                    drag: None,
                };
                SceneDelta::default()
            }
            Interaction::Idle | Interaction::Panning { .. } => SceneDelta::default(),
        }
    }
}

/// Whether the press has travelled past the drag threshold, latching once it has.
fn travelled(press: &mut Press, pos: ScreenPt) -> bool {
    press.moved |= (pos.x - press.screen.x).hypot(pos.y - press.screen.y) >= DRAG_THRESHOLD_PX;
    press.moved
}

/// Whether a resize of these items keeps their shapes unless Shift says otherwise: images and
/// several items do, a lone note does not.
fn keeps_aspect(before: &Snapshot) -> bool {
    let mut items = before.values().flatten();
    match (items.next(), items.next()) {
        (Some(only), None) => matches!(only.kind, CanvasItemKind::Image { .. }),
        _ => true,
    }
}
