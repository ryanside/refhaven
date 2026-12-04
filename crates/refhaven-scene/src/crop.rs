//! Non-destructive cropping. An image's `crop` is the part of its source pixels it shows, in the
//! source's own unflipped frame, normalized to `[0, 1]`. Its box is that part, mirrored on each
//! flipped axis. Trimming moves the box's edges and never the pixels under them, so the full
//! image, the "uncropped" box, stays where it is in the world.

use crate::geom::Obb;
use crate::hit::ResizeHandle;
use crate::transform::MIN_ITEM_SIZE;
use crate::types::{CanvasItem, CanvasItemKind, NormalizedRect, WorldPt};

/// How close every edge of a crop must be to the image's edges for it to show the whole image.
const FULL_EPSILON: f32 = 1e-6;

/// The box the whole uncropped image would fill, turned with the item. `None` for an item that is
/// not an image.
pub fn uncropped_world_box(item: &CanvasItem) -> Option<Obb> {
    let CanvasItemKind::Image {
        crop,
        flip_x,
        flip_y,
        ..
    } = item.kind
    else {
        return None;
    };
    let crop = crop.unwrap_or(NormalizedRect::FULL);
    let x = Span::shown(crop.x, crop.w, flip_x);
    let y = Span::shown(crop.y, crop.h, flip_y);
    let (width, height) = (item.width / x.len(), item.height / y.len());
    let shift = WorldPt::new((0.5 - x.mid()) * width, (0.5 - y.mid()) * height);
    Some(Obb {
        center: item.obb().to_world(shift),
        width,
        height,
        rotation: item.rotation,
    })
}

/// The image `item` with the crop `from` dragged by `handle` to `pointer`, inside the uncropped
/// box `full`. The edges the handle holds follow the pointer, clamped to the image's edges, and
/// stop `MIN_ITEM_SIZE` short of the opposite edge, or at the crop's own size when it is already
/// smaller. The rest of the crop stays as `from` has it.
pub(crate) fn drag_crop(
    item: &mut CanvasItem,
    full: Obb,
    from: NormalizedRect,
    handle: ResizeHandle,
    pointer: WorldPt,
) {
    let CanvasItemKind::Image {
        crop,
        flip_x,
        flip_y,
        ..
    } = &mut item.kind
    else {
        return;
    };
    let (gx, gy) = handle.grip();
    let local = full.to_local(pointer);
    let x = Span::shown(from.x, from.w, *flip_x).drag(gx, local.x, full.width);
    let y = Span::shown(from.y, from.h, *flip_y).drag(gy, local.y, full.height);
    let (sx, sy) = (x.source(*flip_x), y.source(*flip_y));
    let Ok(next) =
        NormalizedRect::new(sx.lo as f32, sy.lo as f32, sx.len() as f32, sy.len() as f32)
    else {
        return;
    };
    *crop = (!is_full(next)).then_some(next);
    let next = crop.unwrap_or(NormalizedRect::FULL);
    let (x, y) = (
        Span::shown(next.x, next.w, *flip_x),
        Span::shown(next.y, next.h, *flip_y),
    );
    item.set_obb(Obb {
        center: full.to_world(WorldPt::new(
            (x.mid() - 0.5) * full.width,
            (y.mid() - 0.5) * full.height,
        )),
        width: x.len() * full.width,
        height: y.len() * full.height,
        rotation: full.rotation,
    });
}

fn is_full(crop: NormalizedRect) -> bool {
    crop.x <= FULL_EPSILON
        && crop.y <= FULL_EPSILON
        && crop.x + crop.w >= 1.0 - FULL_EPSILON
        && crop.y + crop.h >= 1.0 - FULL_EPSILON
}

/// One axis of a crop, as fractions of the image along it.
#[derive(Debug, Clone, Copy)]
struct Span {
    lo: f64,
    hi: f64,
}

impl Span {
    /// Where the source span `[start, start + len]` shows in the box: mirrored when flipped.
    fn shown(start: f32, len: f32, flipped: bool) -> Self {
        let (lo, hi) = (f64::from(start), f64::from(start) + f64::from(len));
        if flipped {
            Self {
                lo: 1.0 - hi,
                hi: 1.0 - lo,
            }
        } else {
            Self { lo, hi }
        }
    }

    /// The source span this shown span comes from. Mirroring is its own inverse.
    fn source(self, flipped: bool) -> Self {
        if flipped {
            Self {
                lo: 1.0 - self.hi,
                hi: 1.0 - self.lo,
            }
        } else {
            self
        }
    }

    fn len(self) -> f64 {
        self.hi - self.lo
    }

    fn mid(self) -> f64 {
        (self.lo + self.hi) / 2.0
    }

    /// The span with the edge `grip` names moved to `pointer`, an offset from the image's center
    /// along an axis `extent` long. A grip of 0 holds neither edge.
    fn drag(self, grip: f64, pointer: f64, extent: f64) -> Self {
        let at = (pointer / extent + 0.5).clamp(0.0, 1.0);
        let floor = (MIN_ITEM_SIZE / extent).min(self.len());
        if grip < 0.0 {
            Self {
                lo: at.min(self.hi - floor).max(0.0),
                ..self
            }
        } else if grip > 0.0 {
            Self {
                hi: at.max(self.lo + floor).min(1.0),
                ..self
            }
        } else {
            self
        }
    }
}
