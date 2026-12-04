//! What lies under a point: items by their own turned rectangle, and the handles of the
//! selection's frame. Groups have no outline of their own, so nothing here ever hits one.

use std::cmp::Ordering;

use crate::camera::world_to_screen;
use crate::geom::{Obb, WorldRect};
use crate::types::{Camera, CanvasItem, ItemId, ScreenPt, WorldPt};

/// How far, in screen pixels, a press may land from a handle's center and still grab it.
pub const HANDLE_RADIUS_PX: f32 = 8.0;
/// How far above the middle of the frame's top edge the rotate handle sits, in screen pixels.
pub const ROTATE_HANDLE_OFFSET_PX: f64 = 24.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ResizeHandle {
    Nw,
    N,
    Ne,
    E,
    Se,
    S,
    Sw,
    W,
}

impl ResizeHandle {
    pub const ALL: [Self; 8] = [
        Self::Nw,
        Self::N,
        Self::Ne,
        Self::E,
        Self::Se,
        Self::S,
        Self::Sw,
        Self::W,
    ];

    /// Where the handle sits on its frame, in half widths and half heights from the center.
    pub const fn grip(self) -> (f64, f64) {
        match self {
            Self::Nw => (-1.0, -1.0),
            Self::N => (0.0, -1.0),
            Self::Ne => (1.0, -1.0),
            Self::E => (1.0, 0.0),
            Self::Se => (1.0, 1.0),
            Self::S => (0.0, 1.0),
            Self::Sw => (-1.0, 1.0),
            Self::W => (-1.0, 0.0),
        }
    }
}

/// A handle of the selection's frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FrameHandle {
    Resize(ResizeHandle),
    Rotate,
}

/// Draw order: ascending `z`, ties broken by id, so the last item is drawn on top.
pub fn stack_order(a: &CanvasItem, b: &CanvasItem) -> Ordering {
    a.z.cmp(&b.z).then(a.id.cmp(&b.id))
}

/// Whether the item's own turned rectangle holds the world point.
pub fn hit_test_item(item: &CanvasItem, pt: WorldPt) -> bool {
    !item.is_group() && item.obb().contains(pt)
}

/// The topmost item whose rectangle holds the world point.
pub fn hit_test<'a>(
    items: impl IntoIterator<Item = &'a CanvasItem>,
    pt: WorldPt,
) -> Option<&'a CanvasItem> {
    items
        .into_iter()
        .filter(|item| hit_test_item(item, pt))
        .max_by(|a, b| stack_order(a, b))
}

/// The upright box around the item's turned rectangle.
pub fn item_aabb(item: &CanvasItem) -> WorldRect {
    item.obb().aabb()
}

/// The ids of the items whose own turned rectangle overlaps `rect`. An item that only its upright
/// box would overlap is left out.
pub fn items_in_rect<'a>(
    items: impl IntoIterator<Item = &'a CanvasItem>,
    rect: WorldRect,
) -> Vec<ItemId> {
    items
        .into_iter()
        .filter(|item| !item.is_group() && item.obb().intersects_rect(&rect))
        .map(|item| item.id)
        .collect()
}

/// The frame the selection's handles sit on: one item's own turned rectangle, or the upright box
/// around several. `None` for no items.
pub fn selection_frame<'a>(items: impl IntoIterator<Item = &'a CanvasItem>) -> Option<Obb> {
    let mut items = items.into_iter().filter(|item| !item.is_group()).peekable();
    let first = items.next()?;
    if items.peek().is_none() {
        return Some(first.obb());
    }
    let rect = WorldRect::union_all(std::iter::once(first).chain(items).map(item_aabb))?;
    Some(Obb::upright(rect))
}

/// The world point of a resize handle on the frame.
pub fn handle_position(frame: Obb, handle: ResizeHandle) -> WorldPt {
    let (gx, gy) = handle.grip();
    frame.to_world(WorldPt::new(
        gx * frame.width / 2.0,
        gy * frame.height / 2.0,
    ))
}

/// The world point of the rotate handle, a constant screen distance above the frame at any zoom.
pub fn rotate_handle_position(frame: Obb, zoom: f64) -> WorldPt {
    frame.to_world(WorldPt::new(
        0.0,
        -frame.height / 2.0 - ROTATE_HANDLE_OFFSET_PX / zoom,
    ))
}

/// Every handle of the frame with its screen position.
pub fn frame_handles(frame: Obb, camera: Camera) -> impl Iterator<Item = (FrameHandle, ScreenPt)> {
    ResizeHandle::ALL
        .into_iter()
        .map(move |handle| (FrameHandle::Resize(handle), handle_position(frame, handle)))
        .chain(std::iter::once((
            FrameHandle::Rotate,
            rotate_handle_position(frame, camera.zoom),
        )))
        .map(move |(handle, at)| (handle, world_to_screen(camera, at)))
}

/// The handle nearest to `pointer` within `radius_px` screen pixels of its center. The radius is
/// in screen pixels, so a handle is as easy to grab at every zoom.
pub fn hit_test_handle(
    frame: Obb,
    camera: Camera,
    pointer: ScreenPt,
    radius_px: f32,
) -> Option<FrameHandle> {
    frame_handles(frame, camera)
        .map(|(handle, at)| (handle, (at.x - pointer.x).hypot(at.y - pointer.y)))
        .filter(|&(_, distance)| distance <= radius_px)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(handle, _)| handle)
}
