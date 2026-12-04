//! The scene: items, selection, camera, the pointer's interaction, and undo history.
//!
//! Every edit goes through `record`, which keeps groups whole, diffs exact item snapshots into
//! one history entry, and returns the mutations storage needs. Invariants the store keeps:
//! - every `z` is a valid order key (see `order`), so restacking never fails;
//! - groups are flat: a member's `parent` names a group item, and a group has no parent;
//! - a group has at least two members, and its box is the upright box around them;
//! - the selection holds drawn items only, and whole groups.

use std::collections::{BTreeMap, BTreeSet};

use crate::camera::{self, MAX_ZOOM, MIN_ZOOM};
use crate::crop;
use crate::geom::{Obb, Size, WorldRect, add};
use crate::history::{Change, Entry, History, SceneDelta, Side};
use crate::hit::{self, ResizeHandle, stack_order};
use crate::interaction::Interaction;
use crate::order;
use crate::transform::{self, MIN_ITEM_SIZE, PLACEMENT_GAP};
use crate::types::{
    Camera, CanvasItem, CanvasItemKind, ItemId, NoteColor, Radians, ScreenPt, WorldPt,
};

/// The items an edit touches, as they were before it. `None` means "not on the canvas".
pub type Snapshot = BTreeMap<ItemId, Option<CanvasItem>>;

/// The screen margin `fit_all` leaves around the content.
pub const FIT_PADDING_PX: f32 = 56.0;

/// What changed since the app last asked, so it redraws only what it must.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Dirty {
    pub items: bool,
    pub selection: bool,
    pub camera: bool,
    /// The marquee, the selection frame, or anything else the current interaction draws.
    pub overlay: bool,
    /// Whether undo or redo became possible or impossible.
    pub history: bool,
}

impl Dirty {
    pub fn any(&self) -> bool {
        self.items || self.selection || self.camera || self.overlay || self.history
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlipAxis {
    Horizontal,
    Vertical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArrangeMode {
    /// Pack tightly into a roughly square block.
    Optimal,
    /// Equal cells in rows and columns.
    Grid,
}

#[derive(Debug, Clone, Default)]
pub struct SceneStore {
    pub(crate) items: BTreeMap<ItemId, CanvasItem>,
    pub(crate) selection: BTreeSet<ItemId>,
    pub(crate) camera: Camera,
    pub(crate) viewport: (f32, f32),
    pub(crate) interaction: Interaction,
    pub(crate) history: History,
    pub(crate) dirty: Dirty,
}

impl SceneStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_history_limit(limit: usize) -> Self {
        Self {
            history: History::new(limit),
            ..Self::default()
        }
    }

    pub fn items(&self) -> &BTreeMap<ItemId, CanvasItem> {
        &self.items
    }

    pub fn item(&self, id: ItemId) -> Option<&CanvasItem> {
        self.items.get(&id)
    }

    pub fn selection(&self) -> &BTreeSet<ItemId> {
        &self.selection
    }

    pub fn camera(&self) -> Camera {
        self.camera
    }

    pub fn viewport(&self) -> (f32, f32) {
        self.viewport
    }

    pub fn interaction(&self) -> &Interaction {
        &self.interaction
    }

    pub fn can_undo(&self) -> bool {
        self.history.can_undo()
    }

    pub fn can_redo(&self) -> bool {
        self.history.can_redo()
    }

    /// What changed since the last call, and resets it.
    pub fn take_dirty(&mut self) -> Dirty {
        std::mem::take(&mut self.dirty)
    }

    /// The drawn items, bottom of the stack first. Groups are not drawn.
    pub fn draw_order(&self) -> Vec<&CanvasItem> {
        let mut items: Vec<_> = self
            .items
            .values()
            .filter(|item| !item.is_group())
            .collect();
        items.sort_by(|a, b| stack_order(a, b));
        items
    }

    /// The drawn items that overlap the viewport grown by `margin_px` on each side, in draw order.
    pub fn visible_items(&self, margin_px: f32) -> Vec<&CanvasItem> {
        let view = camera::visible_world_rect(self.camera, self.viewport)
            .expanded(f64::from(margin_px) / self.camera.zoom);
        self.draw_order()
            .into_iter()
            .filter(|item| hit::item_aabb(item).intersects(&view))
            .collect()
    }

    /// The upright box around every drawn item.
    pub fn bounds(&self) -> Option<WorldRect> {
        WorldRect::union_all(
            self.items
                .values()
                .filter(|item| !item.is_group())
                .map(hit::item_aabb),
        )
    }

    /// The frame the selection's handles sit on.
    pub fn selection_frame(&self) -> Option<Obb> {
        hit::selection_frame(self.selected_items())
    }

    pub(crate) fn selected_items(&self) -> impl Iterator<Item = &CanvasItem> {
        self.selection.iter().filter_map(|id| self.items.get(id))
    }

    // Loading and viewing. None of these are undoable.

    /// Replaces the scene with stored items, and empties the selection and history. Items that
    /// break an invariant are repaired here only: storage may hold items the scene never sees,
    /// such as an image in the trash, so the stored rows stay as they are.
    pub fn load_items(&mut self, items: Vec<CanvasItem>) {
        self.items = items.into_iter().map(|item| (item.id, item)).collect();
        self.selection.clear();
        self.interaction = Interaction::Idle;
        self.history.clear();
        self.dirty = Dirty {
            items: true,
            selection: true,
            overlay: true,
            history: true,
            ..self.dirty
        };
        let mut before = Snapshot::new();
        self.repair_parents(&mut before);
        self.repair_keys(&mut before);
        let groups: Vec<ItemId> = self
            .items
            .values()
            .filter(|i| i.is_group())
            .map(|i| i.id)
            .collect();
        for group in groups {
            before
                .entry(group)
                .or_insert_with(|| self.items.get(&group).cloned());
        }
        self.normalize_groups(&mut before);
    }

    pub fn set_viewport(&mut self, viewport: (f32, f32)) {
        self.viewport = viewport;
        self.dirty.camera = true;
    }

    pub fn set_camera(&mut self, camera: Camera) {
        if camera != self.camera {
            self.camera = camera;
            self.dirty.camera = true;
        }
    }

    /// Frames every item in the viewport.
    pub fn fit_all(&mut self) {
        if let Some(bounds) = self.bounds() {
            self.set_camera(camera::fit_bounds(bounds, self.viewport, FIT_PADDING_PX));
        }
    }

    /// Zooms to 100% about the viewport's center.
    pub fn actual_size(&mut self) {
        let center = ScreenPt::new(self.viewport.0 / 2.0, self.viewport.1 / 2.0);
        let factor = 1.0 / self.camera.zoom;
        self.set_camera(camera::zoom_at(
            self.camera,
            center,
            factor,
            MIN_ZOOM,
            MAX_ZOOM,
        ));
    }

    // Selecting. Not undoable.

    /// Selects `ids`, each with the rest of its group.
    pub fn select(&mut self, ids: impl IntoIterator<Item = ItemId>) {
        let selection = self.expand_groups(ids);
        self.set_selection(selection);
    }

    pub fn select_all(&mut self) {
        let all = self
            .items
            .values()
            .filter(|i| !i.is_group())
            .map(|i| i.id)
            .collect();
        self.set_selection(all);
    }

    pub fn clear_selection(&mut self) {
        self.set_selection(BTreeSet::new());
    }

    // Editing. Each call is one undo entry, and returns what storage must write. Each first ends
    // the current interaction: a gesture in flight is cancelled and a note being edited is saved.

    /// Adds items on top of the stack in the order given, selected, each in no group. Their `z`
    /// is replaced and their `parent` dropped.
    pub fn add_items(&mut self, items: Vec<CanvasItem>) -> SceneDelta {
        self.edit(|s| {
            let keys = order::n_keys_between(s.top_key(), None, items.len()).expect(VALID_KEYS);
            let mut before = Snapshot::new();
            let mut added = BTreeSet::new();
            for (mut item, z) in items.into_iter().zip(keys) {
                before
                    .entry(item.id)
                    .or_insert_with(|| s.items.get(&item.id).cloned());
                item.z = z;
                item.parent = None;
                added.insert(item.id);
                s.put(item);
            }
            s.set_selection(added);
            before
        })
    }

    pub fn remove_selected(&mut self) -> SceneDelta {
        self.edit(|s| {
            let before = s.snapshot(s.selection.clone());
            for id in before.keys() {
                s.take(*id);
            }
            before
        })
    }

    /// Moves the selection by a world offset.
    pub fn move_selected(&mut self, offset: WorldPt) -> SceneDelta {
        self.update_selected(|item| item.center = add(item.center, offset))
    }

    /// Resizes the selection as a drag of `handle` to `pointer` would, about the opposite point.
    /// Several items always keep their shapes.
    pub fn resize_selected(
        &mut self,
        handle: ResizeHandle,
        pointer: WorldPt,
        keep_aspect: bool,
    ) -> SceneDelta {
        self.edit(|s| {
            let before = s.snapshot(s.selection.clone());
            s.resize_from(&before, handle, pointer, keep_aspect);
            before
        })
    }

    /// Turns the selection about its frame's center.
    pub fn rotate_selected(&mut self, angle: Radians) -> SceneDelta {
        self.edit(|s| {
            let before = s.snapshot(s.selection.clone());
            if let Some(frame) = s.selection_frame() {
                s.rotate_from(&before, frame.center, angle.0);
            }
            before
        })
    }

    pub fn set_note_text(&mut self, id: ItemId, text: String) -> SceneDelta {
        self.update([id], |item| {
            if let CanvasItemKind::Note { text: current, .. } = &mut item.kind {
                current.clone_from(&text);
            }
        })
    }

    /// Recolors the selected notes.
    pub fn set_note_color(&mut self, color: NoteColor) -> SceneDelta {
        self.update_selected(|item| {
            if let CanvasItemKind::Note { color: current, .. } = &mut item.kind {
                *current = color;
            }
        })
    }

    /// Turns grayscale on for every selected image, or off when all of them already have it.
    pub fn toggle_grayscale_selected(&mut self) -> SceneDelta {
        let all_gray = self.selected_items().all(|item| match item.kind {
            CanvasItemKind::Image { grayscale, .. } => grayscale,
            _ => true,
        });
        self.update_selected(|item| {
            if let CanvasItemKind::Image { grayscale, .. } = &mut item.kind {
                *grayscale = !all_gray;
            }
        })
    }

    /// Mirrors each selected image in place.
    pub fn flip_selected(&mut self, axis: FlipAxis) -> SceneDelta {
        self.update_selected(|item| {
            if let CanvasItemKind::Image { flip_x, flip_y, .. } = &mut item.kind {
                match axis {
                    FlipAxis::Horizontal => *flip_x = !*flip_x,
                    FlipAxis::Vertical => *flip_y = !*flip_y,
                }
            }
        })
    }

    /// Shows each selected image whole again: its box grows to the uncropped image about the
    /// same center.
    pub fn reset_crop_selected(&mut self) -> SceneDelta {
        self.update_selected(|item| {
            if let Some(full) = crop::uncropped_world_box(item)
                && let CanvasItemKind::Image { crop, .. } = &mut item.kind
            {
                *crop = None;
                item.width = full.width;
                item.height = full.height;
            }
        })
    }

    /// Moves the selection above every other item, keeping its own order.
    pub fn bring_selected_to_front(&mut self) -> SceneDelta {
        self.edit(|s| {
            let selected = s.selected_stack();
            let Some(top) = s.unselected_keys().max().map(str::to_owned) else {
                return Snapshot::new();
            };
            if selected.first().is_none_or(|(_, z)| *z > top) {
                return Snapshot::new();
            }
            let keys = order::n_keys_between(Some(&top), None, selected.len()).expect(VALID_KEYS);
            s.restack(selected, keys)
        })
    }

    /// Moves the selection below every other item, keeping its own order.
    pub fn send_selected_to_back(&mut self) -> SceneDelta {
        self.edit(|s| {
            let selected = s.selected_stack();
            let Some(bottom) = s.unselected_keys().min().map(str::to_owned) else {
                return Snapshot::new();
            };
            if selected.last().is_none_or(|(_, z)| *z < bottom) {
                return Snapshot::new();
            }
            let keys =
                order::n_keys_between(None, Some(&bottom), selected.len()).expect(VALID_KEYS);
            s.restack(selected, keys)
        })
    }

    /// Puts the selection in one new group, taking each item out of the group it was in. Needs
    /// two or more items that are not already one whole group.
    pub fn group_selected(&mut self) -> SceneDelta {
        self.edit(|s| {
            let members: Vec<&CanvasItem> = s.selected_items().collect();
            let parents: BTreeSet<Option<ItemId>> =
                members.iter().map(|item| item.parent).collect();
            let already_one_group = matches!(parents.first(), Some(Some(_))) && parents.len() == 1;
            if members.len() < 2 || already_one_group {
                return Snapshot::new();
            }
            let bounds = WorldRect::union_all(members.iter().map(|item| hit::item_aabb(item)))
                .expect("two or more members");
            let z = members
                .iter()
                .map(|item| &item.z)
                .min()
                .expect("two or more members")
                .clone();
            let group = CanvasItem {
                id: ItemId::new(),
                parent: None,
                center: bounds.center(),
                width: bounds.width(),
                height: bounds.height(),
                rotation: Radians::ZERO,
                z,
                kind: CanvasItemKind::Group { label: None },
            };
            let mut before = s.snapshot(s.selection.clone());
            before.insert(group.id, None);
            for id in s.selection.clone() {
                s.modify(id, |item| item.parent = Some(group.id));
            }
            s.put(group);
            before
        })
    }

    /// Dissolves every group the selection is in. Its members stay selected.
    pub fn ungroup_selected(&mut self) -> SceneDelta {
        self.edit(|s| {
            let groups: BTreeSet<ItemId> =
                s.selected_items().filter_map(|item| item.parent).collect();
            let members: Vec<ItemId> = s
                .items
                .values()
                .filter(|item| item.parent.is_some_and(|p| groups.contains(&p)))
                .map(|item| item.id)
                .collect();
            let before = s.snapshot(groups.iter().copied().chain(members.iter().copied()));
            for id in members {
                s.modify(id, |item| item.parent = None);
            }
            for group in groups {
                s.take(group);
            }
            before
        })
    }

    /// Lays the selected items out without overlaps, from the selection's top-left corner, in
    /// reading order. Each keeps its size and rotation.
    pub fn arrange_selected(&mut self, mode: ArrangeMode) -> SceneDelta {
        self.edit(|s| {
            let mut items: Vec<(ItemId, WorldRect)> = s
                .selected_items()
                .map(|item| (item.id, hit::item_aabb(item)))
                .collect();
            let Some(bounds) = WorldRect::union_all(items.iter().map(|(_, rect)| *rect)) else {
                return Snapshot::new();
            };
            items.sort_by(|(a_id, a), (b_id, b)| {
                a.min
                    .y
                    .total_cmp(&b.min.y)
                    .then(a.min.x.total_cmp(&b.min.x))
                    .then(a_id.cmp(b_id))
            });
            let sizes: Vec<Size> = items.iter().map(|(_, rect)| rect.size()).collect();
            let centers = match mode {
                ArrangeMode::Optimal => {
                    transform::arrange_optimal(&sizes, bounds.min, PLACEMENT_GAP)
                }
                ArrangeMode::Grid => transform::arrange_grid(&sizes, bounds.min, PLACEMENT_GAP),
            };
            let before = s.snapshot(items.iter().map(|(id, _)| *id));
            for ((id, _), center) in items.into_iter().zip(centers) {
                s.modify(id, |item| item.center = center);
            }
            before
        })
    }

    /// Takes back the newest edit. Returns what storage must write to match.
    pub fn undo(&mut self) -> SceneDelta {
        let mut delta = self.settle();
        if let Some(entry) = self.history.undo().cloned() {
            delta.extend(self.apply_entry(&entry, Side::Before));
        }
        delta
    }

    /// Reapplies the newest undone edit. Returns what storage must write to match.
    pub fn redo(&mut self) -> SceneDelta {
        let mut delta = self.settle();
        if let Some(entry) = self.history.redo().cloned() {
            delta.extend(self.apply_entry(&entry, Side::After));
        }
        delta
    }

    /// Ends the current interaction, runs `op`, and records the snapshot it returns.
    fn edit(&mut self, op: impl FnOnce(&mut Self) -> Snapshot) -> SceneDelta {
        let mut delta = self.settle();
        let selection = self.selection.clone();
        let before = op(self);
        delta.extend(self.record(before, selection));
        delta
    }

    fn update(
        &mut self,
        ids: impl IntoIterator<Item = ItemId>,
        mut f: impl FnMut(&mut CanvasItem),
    ) -> SceneDelta {
        let ids: Vec<ItemId> = ids.into_iter().collect();
        self.edit(|s| {
            let before = s.snapshot(ids.iter().copied());
            for id in ids {
                s.modify(id, &mut f);
            }
            before
        })
    }

    fn update_selected(&mut self, f: impl FnMut(&mut CanvasItem)) -> SceneDelta {
        let ids = self.selection.clone();
        self.update(ids, f)
    }

    /// The current state of each id, to restore or diff against later.
    pub(crate) fn snapshot(&self, ids: impl IntoIterator<Item = ItemId>) -> Snapshot {
        ids.into_iter()
            .map(|id| (id, self.items.get(&id).cloned()))
            .collect()
    }

    /// Commits everything that changed since `before`, when the selection was
    /// `selection_before`, as one undo entry.
    pub(crate) fn record(
        &mut self,
        mut before: Snapshot,
        selection_before: BTreeSet<ItemId>,
    ) -> SceneDelta {
        self.normalize_groups(&mut before);
        let changes = self.diff(before);
        let items = &self.items;
        let len = self.selection.len();
        self.selection.retain(|id| items.contains_key(id));
        self.dirty.selection |= self.selection.len() != len;
        if changes.is_empty() {
            return SceneDelta::default();
        }
        let delta = SceneDelta::toward(&changes, Side::After);
        self.history.push(Entry {
            changes,
            selection_before,
            selection_after: self.selection.clone(),
        });
        self.dirty.history = true;
        delta
    }

    /// Puts every item in `before` back as it was.
    pub(crate) fn restore(&mut self, before: Snapshot) {
        for (id, state) in before {
            match state {
                Some(item) => self.put(item),
                None => self.take(id),
            }
        }
    }

    pub(crate) fn put(&mut self, item: CanvasItem) {
        self.items.insert(item.id, item);
        self.dirty.items = true;
    }

    pub(crate) fn take(&mut self, id: ItemId) {
        self.dirty.items |= self.items.remove(&id).is_some();
    }

    pub(crate) fn modify(&mut self, id: ItemId, f: impl FnOnce(&mut CanvasItem)) {
        if let Some(item) = self.items.get_mut(&id) {
            f(item);
            self.dirty.items = true;
        }
    }

    pub(crate) fn set_selection(&mut self, selection: BTreeSet<ItemId>) {
        if selection != self.selection {
            self.selection = selection;
            self.dirty.selection = true;
        }
    }

    /// The drawn items `ids` name, with every other member of their groups.
    pub(crate) fn expand_groups(&self, ids: impl IntoIterator<Item = ItemId>) -> BTreeSet<ItemId> {
        let mut leaves = BTreeSet::new();
        let mut groups = BTreeSet::new();
        for id in ids {
            match self.items.get(&id) {
                Some(item) if item.is_group() => {
                    groups.insert(id);
                }
                Some(item) => {
                    leaves.insert(id);
                    groups.extend(item.parent);
                }
                None => {}
            }
        }
        if !groups.is_empty() {
            leaves.extend(
                self.items
                    .values()
                    .filter(|item| item.parent.is_some_and(|p| groups.contains(&p)))
                    .map(|item| item.id),
            );
        }
        leaves
    }

    /// The highest `z` among drawn items.
    pub(crate) fn top_key(&self) -> Option<&str> {
        self.items
            .values()
            .filter(|i| !i.is_group())
            .map(|i| i.z.as_str())
            .max()
    }

    /// Applies the frame resize to the items `before` holds, from their state there.
    pub(crate) fn resize_from(
        &mut self,
        before: &Snapshot,
        handle: ResizeHandle,
        pointer: WorldPt,
        keep_aspect: bool,
    ) {
        let origins: Vec<&CanvasItem> = before.values().flatten().collect();
        let Some(frame) = hit::selection_frame(origins.iter().copied()) else {
            return;
        };
        let smallest = origins
            .iter()
            .map(|item| item.width.min(item.height))
            .fold(f64::INFINITY, f64::min);
        let floor = MIN_ITEM_SIZE * frame.width.min(frame.height) / smallest;
        let to = transform::resize_box(
            frame,
            handle,
            pointer,
            keep_aspect || origins.len() > 1,
            floor,
        );
        for origin in origins {
            let obb = transform::map_to_frame(origin.obb(), frame, to);
            self.modify(origin.id, |item| item.set_obb(obb));
        }
    }

    /// Turns the items `before` holds about `pivot`, from their state there.
    pub(crate) fn rotate_from(&mut self, before: &Snapshot, pivot: WorldPt, angle: f64) {
        for origin in before.values().flatten() {
            let obb = transform::rotate_about(origin.obb(), pivot, angle);
            self.modify(origin.id, |item| item.set_obb(obb));
        }
    }

    /// Restores one side of a history entry, its selection included.
    fn apply_entry(&mut self, entry: &Entry, side: Side) -> SceneDelta {
        for change in &entry.changes {
            match change.state(side) {
                Some(item) => self.put(item.clone()),
                None => self.take(change.id),
            }
        }
        self.select(entry.selection(side).iter().copied());
        self.dirty.history = true;
        SceneDelta::toward(&entry.changes, side)
    }

    /// The selected drawn items in stack order, with their keys.
    fn selected_stack(&self) -> Vec<(ItemId, String)> {
        let mut selected: Vec<&CanvasItem> = self.selected_items().collect();
        selected.sort_by(|a, b| stack_order(a, b));
        selected
            .into_iter()
            .map(|item| (item.id, item.z.clone()))
            .collect()
    }

    fn unselected_keys(&self) -> impl Iterator<Item = &str> {
        self.items
            .values()
            .filter(|item| !item.is_group() && !self.selection.contains(&item.id))
            .map(|item| item.z.as_str())
    }

    fn restack(&mut self, items: Vec<(ItemId, String)>, keys: Vec<String>) -> Snapshot {
        let before = self.snapshot(items.iter().map(|(id, _)| *id));
        for ((id, _), z) in items.into_iter().zip(keys) {
            self.modify(id, |item| item.z = z);
        }
        before
    }

    fn diff(&self, before: Snapshot) -> Vec<Change> {
        before
            .into_iter()
            .filter_map(|(id, before)| {
                let after = self.items.get(&id).cloned();
                (before != after).then_some(Change { id, before, after })
            })
            .collect()
    }

    /// Keeps every group the snapshot's items were or are in whole: one left with fewer than two
    /// members dissolves, and the rest fit their boxes to their members. What it changes joins
    /// the snapshot.
    fn normalize_groups(&mut self, before: &mut Snapshot) {
        let groups: BTreeSet<ItemId> = before
            .iter()
            .flat_map(|(id, state)| {
                let now = self.items.get(id);
                [
                    state.as_ref().and_then(|item| item.parent),
                    now.and_then(|item| item.parent),
                    now.filter(|item| item.is_group()).map(|item| item.id),
                ]
            })
            .flatten()
            .collect();
        for group in groups {
            if !self.items.get(&group).is_some_and(CanvasItem::is_group) {
                continue;
            }
            let members: Vec<&CanvasItem> = self
                .items
                .values()
                .filter(|item| item.parent == Some(group))
                .collect();
            if members.len() < 2 {
                let ids: Vec<ItemId> = members.iter().map(|item| item.id).collect();
                for id in ids.iter().chain([&group]) {
                    before
                        .entry(*id)
                        .or_insert_with(|| self.items.get(id).cloned());
                }
                for id in ids {
                    self.modify(id, |item| item.parent = None);
                }
                self.take(group);
                continue;
            }
            let fit = Obb::upright(
                WorldRect::union_all(members.iter().map(|item| hit::item_aabb(item)))
                    .expect("two or more members"),
            );
            if self.items[&group].obb() != fit {
                before
                    .entry(group)
                    .or_insert_with(|| self.items.get(&group).cloned());
                self.modify(group, |item| item.set_obb(fit));
            }
        }
    }

    /// Clears any `parent` that does not name a group, and any group's own parent.
    fn repair_parents(&mut self, before: &mut Snapshot) {
        let broken: Vec<ItemId> = self
            .items
            .values()
            .filter(|item| {
                item.parent.is_some_and(|parent| {
                    item.is_group() || !self.items.get(&parent).is_some_and(CanvasItem::is_group)
                })
            })
            .map(|item| item.id)
            .collect();
        for id in broken {
            before
                .entry(id)
                .or_insert_with(|| self.items.get(&id).cloned());
            self.modify(id, |item| item.parent = None);
        }
    }

    /// Gives every item whose `z` is not a valid order key a new one above all the rest.
    fn repair_keys(&mut self, before: &mut Snapshot) {
        let mut broken: Vec<&CanvasItem> = self
            .items
            .values()
            .filter(|item| !order::is_valid_key(&item.z))
            .collect();
        if broken.is_empty() {
            return;
        }
        broken.sort_by(|a, b| stack_order(a, b));
        let ids: Vec<ItemId> = broken.into_iter().map(|item| item.id).collect();
        let top = self
            .items
            .values()
            .map(|item| item.z.as_str())
            .filter(|z| order::is_valid_key(z))
            .max();
        let keys = order::n_keys_between(top, None, ids.len()).expect(VALID_KEYS);
        for (id, z) in ids.into_iter().zip(keys) {
            before
                .entry(id)
                .or_insert_with(|| self.items.get(&id).cloned());
            self.modify(id, |item| item.z = z);
        }
    }
}

pub(crate) const VALID_KEYS: &str = "the store keeps every z a valid order key";
