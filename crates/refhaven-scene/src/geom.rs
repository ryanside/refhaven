use crate::types::{CanvasItem, Radians, WorldPt};

/// A width and height.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Size {
    pub width: f64,
    pub height: f64,
}

impl Size {
    pub const fn new(width: f64, height: f64) -> Self {
        Self { width, height }
    }
}

/// An upright rectangle in world units, `min` at the top-left (y grows down).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorldRect {
    pub min: WorldPt,
    pub max: WorldPt,
}

impl WorldRect {
    /// The rectangle between two corners given in any order.
    pub fn from_corners(a: WorldPt, b: WorldPt) -> Self {
        Self {
            min: WorldPt::new(a.x.min(b.x), a.y.min(b.y)),
            max: WorldPt::new(a.x.max(b.x), a.y.max(b.y)),
        }
    }

    pub fn from_center(center: WorldPt, size: Size) -> Self {
        let (hw, hh) = (size.width / 2.0, size.height / 2.0);
        Self {
            min: WorldPt::new(center.x - hw, center.y - hh),
            max: WorldPt::new(center.x + hw, center.y + hh),
        }
    }

    pub fn width(&self) -> f64 {
        self.max.x - self.min.x
    }

    pub fn height(&self) -> f64 {
        self.max.y - self.min.y
    }

    pub fn size(&self) -> Size {
        Size::new(self.width(), self.height())
    }

    pub fn center(&self) -> WorldPt {
        WorldPt::new(
            (self.min.x + self.max.x) / 2.0,
            (self.min.y + self.max.y) / 2.0,
        )
    }

    pub fn contains(&self, pt: WorldPt) -> bool {
        pt.x >= self.min.x && pt.x <= self.max.x && pt.y >= self.min.y && pt.y <= self.max.y
    }

    /// Whether the two rectangles share any point, edges included.
    pub fn intersects(&self, other: &Self) -> bool {
        self.min.x <= other.max.x
            && other.min.x <= self.max.x
            && self.min.y <= other.max.y
            && other.min.y <= self.max.y
    }

    pub fn intersection(&self, other: &Self) -> Option<Self> {
        self.intersects(other).then(|| Self {
            min: WorldPt::new(self.min.x.max(other.min.x), self.min.y.max(other.min.y)),
            max: WorldPt::new(self.max.x.min(other.max.x), self.max.y.min(other.max.y)),
        })
    }

    pub fn union(&self, other: &Self) -> Self {
        Self {
            min: WorldPt::new(self.min.x.min(other.min.x), self.min.y.min(other.min.y)),
            max: WorldPt::new(self.max.x.max(other.max.x), self.max.y.max(other.max.y)),
        }
    }

    /// The smallest rectangle holding every one of `rects`, or `None` for none.
    pub fn union_all(rects: impl IntoIterator<Item = Self>) -> Option<Self> {
        rects.into_iter().reduce(|acc, r| acc.union(&r))
    }

    /// The rectangle grown by `margin` on every side.
    pub fn expanded(&self, margin: f64) -> Self {
        Self {
            min: WorldPt::new(self.min.x - margin, self.min.y - margin),
            max: WorldPt::new(self.max.x + margin, self.max.y + margin),
        }
    }
}

/// A rectangle centered on `center` and turned by `rotation` about it: an item's own outline,
/// or the selection's frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Obb {
    pub center: WorldPt,
    pub width: f64,
    pub height: f64,
    pub rotation: Radians,
}

impl Obb {
    pub fn upright(rect: WorldRect) -> Self {
        Self {
            center: rect.center(),
            width: rect.width(),
            height: rect.height(),
            rotation: Radians::ZERO,
        }
    }

    /// The world point at `local`, a point in the box's own unrotated frame relative to its center.
    pub fn to_world(&self, local: WorldPt) -> WorldPt {
        add(self.center, rotate(local, self.rotation.0))
    }

    /// The point in the box's own unrotated frame, relative to its center, that sits at `world`.
    pub fn to_local(&self, world: WorldPt) -> WorldPt {
        rotate(sub(world, self.center), -self.rotation.0)
    }

    pub fn contains(&self, pt: WorldPt) -> bool {
        let local = self.to_local(pt);
        local.x.abs() <= self.width / 2.0 && local.y.abs() <= self.height / 2.0
    }

    /// The upright box around the turned rectangle.
    pub fn aabb(&self) -> WorldRect {
        let (sin, cos) = self.rotation.0.sin_cos();
        let (sin, cos) = (sin.abs(), cos.abs());
        let half = Size::new(
            (self.width * cos + self.height * sin) / 2.0,
            (self.width * sin + self.height * cos) / 2.0,
        );
        WorldRect::from_center(self.center, Size::new(half.width * 2.0, half.height * 2.0))
    }

    /// Whether the turned rectangle overlaps the upright one. Neither of the two rectangles'
    /// four edge directions separates them.
    pub fn intersects_rect(&self, rect: &WorldRect) -> bool {
        if !self.aabb().intersects(rect) {
            return false;
        }
        let (sin, cos) = self.rotation.0.sin_cos();
        let (abs_sin, abs_cos) = (sin.abs(), cos.abs());
        let (half_w, half_h) = (rect.width() / 2.0, rect.height() / 2.0);
        let d = sub(rect.center(), self.center);
        (d.x * cos + d.y * sin).abs() <= self.width / 2.0 + half_w * abs_cos + half_h * abs_sin
            && (-d.x * sin + d.y * cos).abs()
                <= self.height / 2.0 + half_w * abs_sin + half_h * abs_cos
    }
}

impl CanvasItem {
    /// The item's own turned rectangle.
    pub fn obb(&self) -> Obb {
        Obb {
            center: self.center,
            width: self.width,
            height: self.height,
            rotation: self.rotation,
        }
    }

    pub fn set_obb(&mut self, obb: Obb) {
        self.center = obb.center;
        self.width = obb.width;
        self.height = obb.height;
        self.rotation = obb.rotation;
    }
}

pub(crate) fn add(a: WorldPt, b: WorldPt) -> WorldPt {
    WorldPt::new(a.x + b.x, a.y + b.y)
}

pub(crate) fn sub(a: WorldPt, b: WorldPt) -> WorldPt {
    WorldPt::new(a.x - b.x, a.y - b.y)
}

pub(crate) fn rotate(v: WorldPt, angle: f64) -> WorldPt {
    let (sin, cos) = angle.sin_cos();
    WorldPt::new(v.x * cos - v.y * sin, v.x * sin + v.y * cos)
}
