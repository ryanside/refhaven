//! Pure pose math: resizing about a fixed point, turning about a pivot, and where new or
//! arranged items go.

use std::f64::consts::PI;

use crate::geom::{Obb, Size, WorldRect, add, rotate, sub};
use crate::hit::ResizeHandle;
use crate::types::{Radians, WorldPt};

/// The shortest edge, in world units, that a resize shrinks an item to.
pub const MIN_ITEM_SIZE: f64 = 24.0;
/// A placed image's longer edge, in world units.
pub const PLACED_EDGE: f64 = 400.0;
/// The space between placed or arranged items, in world units.
pub const PLACEMENT_GAP: f64 = 40.0;
/// The step a snapped rotation moves in, 15 degrees.
pub const ROTATE_SNAP: f64 = PI / 12.0;

/// The frame after dragging `handle` to `pointer`, resized about the frame's point opposite the
/// handle, which stays where it is. With `keep_aspect` both edges scale by one factor, the
/// pointer's travel along the line from the fixed point to the handle, so a corner and an edge
/// handle both keep the shape. Without it a corner sets both edges and an edge handle one.
///
/// No edge shrinks below `min_size`, and an edge already below it never shrinks further. Dragging
/// past the fixed point stops at that floor rather than flipping the frame.
pub fn resize_box(
    frame: Obb,
    handle: ResizeHandle,
    pointer: WorldPt,
    keep_aspect: bool,
    min_size: f64,
) -> Obb {
    let (gx, gy) = handle.grip();
    let anchor = WorldPt::new(-gx * frame.width / 2.0, -gy * frame.height / 2.0);
    let travel = sub(frame.to_local(pointer), anchor);
    let (width, height) = if keep_aspect {
        let reach = WorldPt::new(gx * frame.width, gy * frame.height);
        let factor =
            (travel.x * reach.x + travel.y * reach.y) / (reach.x * reach.x + reach.y * reach.y);
        let floor = (min_size / frame.width.min(frame.height)).min(1.0);
        let factor = factor.max(floor);
        (frame.width * factor, frame.height * factor)
    } else {
        let edge = |grip: f64, travel: f64, extent: f64| {
            if grip == 0.0 {
                extent
            } else {
                (travel * grip).max(min_size.min(extent))
            }
        };
        (
            edge(gx, travel.x, frame.width),
            edge(gy, travel.y, frame.height),
        )
    };
    let center = WorldPt::new(anchor.x + gx * width / 2.0, anchor.y + gy * height / 2.0);
    Obb {
        center: frame.to_world(center),
        width,
        height,
        rotation: frame.rotation,
    }
}

/// Where `obb` goes when its frame `from` becomes `to`: the same place relative to the frame, with
/// its edges scaled as the frame's are. A box that is its own frame becomes `to` exactly. Several
/// items with turned members need a uniform scale, which `resize_box` gives with `keep_aspect`.
pub fn map_to_frame(obb: Obb, from: Obb, to: Obb) -> Obb {
    let (sx, sy) = (to.width / from.width, to.height / from.height);
    let local = from.to_local(obb.center);
    Obb {
        center: to.to_world(WorldPt::new(local.x * sx, local.y * sy)),
        width: obb.width * sx,
        height: obb.height * sy,
        rotation: obb.rotation,
    }
}

/// The box turned by `angle` radians about `pivot`, its own rotation kept in `(-PI, PI]`.
pub fn rotate_about(obb: Obb, pivot: WorldPt, angle: f64) -> Obb {
    Obb {
        center: add(pivot, rotate(sub(obb.center, pivot), angle)),
        rotation: Radians(normalize_angle(obb.rotation.0 + angle)),
        ..obb
    }
}

/// The angle the pointer sweeps around `pivot` going from `from` to `to`, in `(-PI, PI]`.
pub fn swept_angle(pivot: WorldPt, from: WorldPt, to: WorldPt) -> f64 {
    let angle = |pt: WorldPt| (pt.y - pivot.y).atan2(pt.x - pivot.x);
    normalize_angle(angle(to) - angle(from))
}

/// The nearest whole number of `ROTATE_SNAP` steps.
pub fn snap_angle(angle: f64) -> f64 {
    (angle / ROTATE_SNAP).round() * ROTATE_SNAP
}

fn normalize_angle(angle: f64) -> f64 {
    angle.sin().atan2(angle.cos())
}

/// `natural` scaled so its longer edge is `edge`.
pub fn fit_size(natural: Size, edge: f64) -> Size {
    let scale = edge / natural.width.max(natural.height);
    Size::new(natural.width * scale, natural.height * scale)
}

/// Centers for items dropped at `drop`: one row, side by side `gap` apart, centered on the drop
/// point. One item lands centered on it.
pub fn place_drop_row(drop: WorldPt, sizes: &[Size], gap: f64) -> Vec<WorldPt> {
    let row: f64 =
        sizes.iter().map(|s| s.width).sum::<f64>() + gap * sizes.len().saturating_sub(1) as f64;
    let mut left = drop.x - row / 2.0;
    sizes
        .iter()
        .map(|size| {
            let center = WorldPt::new(left + size.width / 2.0, drop.y);
            left += size.width + gap;
            center
        })
        .collect()
}

/// Centers for new items that have no place yet: rows of about the square root of their count,
/// `gap` to the right of `layout` and top-aligned with it, overlapping neither it nor each other.
/// With no layout they start at the world origin.
pub fn place_beside_layout(layout: Option<WorldRect>, sizes: &[Size], gap: f64) -> Vec<WorldPt> {
    let left = layout.map_or(0.0, |rect| rect.max.x + gap);
    let mut top = layout.map_or(0.0, |rect| rect.min.y);
    let per_row = (sizes.len() as f64).sqrt().ceil().max(1.0) as usize;
    let mut centers = Vec::with_capacity(sizes.len());
    for row in sizes.chunks(per_row) {
        let mut x = left;
        for size in row {
            centers.push(WorldPt::new(x + size.width / 2.0, top + size.height / 2.0));
            x += size.width + gap;
        }
        top += row.iter().map(|s| s.height).fold(0.0, f64::max) + gap;
    }
    centers
}

/// Centers for a grid of equal cells, as many columns as the square root of the count rounds up
/// to, each item centered in its cell, the grid's top-left at `top_left`. In input order.
pub fn arrange_grid(sizes: &[Size], top_left: WorldPt, gap: f64) -> Vec<WorldPt> {
    let columns = (sizes.len() as f64).sqrt().ceil().max(1.0) as usize;
    let cell = Size::new(
        sizes.iter().map(|s| s.width).fold(0.0, f64::max),
        sizes.iter().map(|s| s.height).fold(0.0, f64::max),
    );
    (0..sizes.len())
        .map(|i| {
            let (row, column) = ((i / columns) as f64, (i % columns) as f64);
            WorldPt::new(
                top_left.x + column * (cell.width + gap) + cell.width / 2.0,
                top_left.y + row * (cell.height + gap) + cell.height / 2.0,
            )
        })
        .collect()
}

/// Centers that pack the items tightly into a roughly square block: tallest first, in shelves as
/// wide as the square root of their total area, each top-aligned. In input order, with equal
/// heights kept in input order, and the block's top-left at `top_left`.
pub fn arrange_optimal(sizes: &[Size], top_left: WorldPt, gap: f64) -> Vec<WorldPt> {
    let area: f64 = sizes
        .iter()
        .map(|s| (s.width + gap) * (s.height + gap))
        .sum();
    let shelf_width = area
        .sqrt()
        .max(sizes.iter().map(|s| s.width).fold(0.0, f64::max));
    let mut order: Vec<usize> = (0..sizes.len()).collect();
    order.sort_by(|&a, &b| sizes[b].height.total_cmp(&sizes[a].height));
    let mut centers = vec![WorldPt::ZERO; sizes.len()];
    let (mut x, mut y, mut shelf_height) = (0.0, 0.0, 0.0_f64);
    for i in order {
        let size = sizes[i];
        if x > 0.0 && x + size.width > shelf_width {
            (x, y, shelf_height) = (0.0, y + shelf_height + gap, 0.0);
        }
        centers[i] = WorldPt::new(
            top_left.x + x + size.width / 2.0,
            top_left.y + y + size.height / 2.0,
        );
        x += size.width + gap;
        shelf_height = shelf_height.max(size.height);
    }
    centers
}
