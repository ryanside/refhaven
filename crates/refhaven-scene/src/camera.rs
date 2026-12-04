//! The camera maps world units to screen pixels. `Camera::origin` is the world point at the
//! viewport's top-left corner, and `Camera::zoom` is screen pixels per world unit. Both axes grow
//! right and down.

use crate::geom::WorldRect;
use crate::types::{Camera, ScreenPt, WorldPt};

/// The smallest zoom, 1%.
pub const MIN_ZOOM: f64 = 0.01;
/// The largest zoom, 6400%.
pub const MAX_ZOOM: f64 = 64.0;

pub fn world_to_screen(camera: Camera, pt: WorldPt) -> ScreenPt {
    ScreenPt::new(
        ((pt.x - camera.origin.x) * camera.zoom) as f32,
        ((pt.y - camera.origin.y) * camera.zoom) as f32,
    )
}

pub fn screen_to_world(camera: Camera, pt: ScreenPt) -> WorldPt {
    WorldPt::new(
        f64::from(pt.x) / camera.zoom + camera.origin.x,
        f64::from(pt.y) / camera.zoom + camera.origin.y,
    )
}

/// Moves the content on screen by `delta_screen`, as a drag of the canvas does.
pub fn pan(camera: Camera, delta_screen: ScreenPt) -> Camera {
    Camera {
        origin: WorldPt::new(
            camera.origin.x - f64::from(delta_screen.x) / camera.zoom,
            camera.origin.y - f64::from(delta_screen.y) / camera.zoom,
        ),
        zoom: camera.zoom,
    }
}

/// Multiplies the zoom by `factor`, clamped to `min_zoom..=max_zoom`, and keeps the world point
/// under `cursor` where it is on screen.
pub fn zoom_at(
    camera: Camera,
    cursor: ScreenPt,
    factor: f64,
    min_zoom: f64,
    max_zoom: f64,
) -> Camera {
    let zoom = (camera.zoom * factor).clamp(min_zoom, max_zoom);
    let anchor = screen_to_world(camera, cursor);
    Camera {
        origin: WorldPt::new(
            anchor.x - f64::from(cursor.x) / zoom,
            anchor.y - f64::from(cursor.y) / zoom,
        ),
        zoom,
    }
}

/// A camera that shows all of `bounds` centered in the viewport, `padding_px` in from each edge.
/// It never zooms past 100%, so a lone small item is not blown up, and stays within
/// `MIN_ZOOM..=MAX_ZOOM`.
pub fn fit_bounds(bounds: WorldRect, viewport: (f32, f32), padding_px: f32) -> Camera {
    let room = |extent: f32| f64::from((extent - 2.0 * padding_px).max(1.0));
    let zoom = (room(viewport.0) / bounds.width().max(f64::EPSILON))
        .min(room(viewport.1) / bounds.height().max(f64::EPSILON))
        .min(1.0)
        .clamp(MIN_ZOOM, MAX_ZOOM);
    let center = bounds.center();
    Camera {
        origin: WorldPt::new(
            center.x - f64::from(viewport.0) / 2.0 / zoom,
            center.y - f64::from(viewport.1) / 2.0 / zoom,
        ),
        zoom,
    }
}

/// The part of the world the viewport shows.
pub fn visible_world_rect(camera: Camera, viewport: (f32, f32)) -> WorldRect {
    WorldRect {
        min: camera.origin,
        max: screen_to_world(camera, ScreenPt::new(viewport.0, viewport.1)),
    }
}
