mod common;

use std::f64::consts::{FRAC_PI_2, FRAC_PI_4};

use common::*;
use refhaven_scene::*;

fn camera(x: f64, y: f64, zoom: f64) -> Camera {
    Camera {
        origin: WorldPt::new(x, y),
        zoom,
    }
}

#[test]
fn zoom_keeps_the_world_point_under_the_cursor() {
    let mut cam = camera(-120.0, 40.0, 1.0);
    let cursor = ScreenPt::new(317.0, 211.0);
    let anchor = screen_to_world(cam, cursor);
    for factor in [1.1, 3.0, 0.2, 0.5, 7.0, 0.01, 100.0] {
        cam = zoom_at(cam, cursor, factor, MIN_ZOOM, MAX_ZOOM);
        let under = screen_to_world(cam, cursor);
        assert!((under.x - anchor.x).abs() < 1e-3 && (under.y - anchor.y).abs() < 1e-3);
        assert!((MIN_ZOOM..=MAX_ZOOM).contains(&cam.zoom));
    }
    assert_eq!(zoom_at(cam, cursor, 1e9, MIN_ZOOM, MAX_ZOOM).zoom, MAX_ZOOM);
    assert_eq!(
        zoom_at(cam, cursor, 1e-9, MIN_ZOOM, MAX_ZOOM).zoom,
        MIN_ZOOM
    );
}

#[test]
fn screen_and_world_round_trip_and_pan_moves_content_with_the_pointer() {
    let cam = camera(50.0, -30.0, 2.5);
    let world = WorldPt::new(80.0, 10.0);
    let screen = world_to_screen(cam, world);
    assert_eq!(screen, ScreenPt::new(75.0, 100.0));
    assert_pt(screen_to_world(cam, screen), world);

    let panned = pan(cam, ScreenPt::new(20.0, -10.0));
    assert_eq!(world_to_screen(panned, world), ScreenPt::new(95.0, 90.0));
}

#[test]
fn visible_rect_and_fit_bounds_frame_the_content() {
    let cam = camera(100.0, 200.0, 2.0);
    let view = visible_world_rect(cam, (800.0, 600.0));
    assert_pt(view.min, WorldPt::new(100.0, 200.0));
    assert_pt(view.max, WorldPt::new(500.0, 500.0));

    let bounds = WorldRect::from_corners(WorldPt::new(0.0, 0.0), WorldPt::new(4000.0, 1000.0));
    let fit = fit_bounds(bounds, (1000.0, 800.0), 50.0);
    assert!(close(fit.zoom, 900.0 / 4000.0));
    let shown = visible_world_rect(fit, (1000.0, 800.0));
    assert_pt(shown.center(), bounds.center());
    assert!(shown.min.x < 0.0 && shown.max.x > 4000.0);

    let small = WorldRect::from_corners(WorldPt::new(10.0, 10.0), WorldPt::new(20.0, 20.0));
    assert_eq!(
        fit_bounds(small, (1000.0, 800.0), 50.0).zoom,
        1.0,
        "never zooms past 100%"
    );
}

#[test]
fn rect_set_operations() {
    let a = WorldRect::from_corners(WorldPt::new(10.0, 10.0), WorldPt::new(0.0, 0.0));
    let b = WorldRect::from_corners(WorldPt::new(5.0, 5.0), WorldPt::new(15.0, 20.0));
    let c = WorldRect::from_corners(WorldPt::new(30.0, 30.0), WorldPt::new(40.0, 40.0));
    assert_eq!(
        a.intersection(&b),
        Some(WorldRect::from_corners(
            WorldPt::new(5.0, 5.0),
            WorldPt::new(10.0, 10.0)
        ))
    );
    assert_eq!(a.intersection(&c), None);
    assert_eq!(
        a.union(&c),
        WorldRect::from_corners(WorldPt::new(0.0, 0.0), WorldPt::new(40.0, 40.0))
    );
    assert_eq!(WorldRect::union_all([]), None);
}

#[test]
fn rotated_items_hit_only_inside_their_own_rectangle() {
    let mut item = image(1, 0.0, 0.0, 200.0, 20.0);
    item.rotation = Radians(FRAC_PI_4);
    // Along the turned long axis.
    assert!(hit_test_item(&item, WorldPt::new(60.0, 60.0)));
    // Inside the upright box around it, but off the turned rectangle.
    assert!(!hit_test_item(&item, WorldPt::new(60.0, -60.0)));
    let aabb = item_aabb(&item);
    assert!(aabb.contains(WorldPt::new(60.0, -60.0)));
    let half = (200.0 + 20.0) / 2.0 * FRAC_PI_4.cos();
    assert!(close(aabb.width(), 2.0 * half) && close(aabb.height(), 2.0 * half));
}

#[test]
fn topmost_hit_follows_z_then_id() {
    let mut low = image(1, 0.0, 0.0, 100.0, 100.0);
    let mut high = image(2, 10.0, 0.0, 100.0, 100.0);
    low.z = "a5".into();
    high.z = "a1".into();
    assert_eq!(
        hit_test([&low, &high], WorldPt::new(5.0, 0.0)).unwrap().id,
        id(1)
    );
    high.z = "a5".into();
    assert_eq!(
        hit_test([&high, &low], WorldPt::new(5.0, 0.0)).unwrap().id,
        id(2),
        "equal z: larger id on top"
    );
    assert!(hit_test([&low, &high], WorldPt::new(500.0, 0.0)).is_none());

    let group = CanvasItem {
        kind: CanvasItemKind::Group { label: None },
        z: "z0".into(),
        ..image(9, 0.0, 0.0, 1000.0, 1000.0)
    };
    assert_eq!(
        hit_test([&low, &group], WorldPt::new(5.0, 0.0)).unwrap().id,
        id(1),
        "groups are never hit"
    );
}

#[test]
fn marquee_touches_turned_rectangles_not_their_boxes() {
    let mut turned = image(1, 0.0, 0.0, 200.0, 20.0);
    turned.rotation = Radians(FRAC_PI_4);
    let upright = image(2, 300.0, 0.0, 50.0, 50.0);
    let corner = WorldRect::from_corners(WorldPt::new(40.0, -80.0), WorldPt::new(70.0, -50.0));
    assert!(items_in_rect([&turned, &upright], corner).is_empty());
    let across = WorldRect::from_corners(WorldPt::new(50.0, 20.0), WorldPt::new(290.0, 70.0));
    assert_eq!(
        items_in_rect([&turned, &upright], across),
        vec![id(1), id(2)]
    );
}

#[test]
fn handles_keep_a_constant_screen_radius_at_every_zoom() {
    let frame = Obb {
        center: WorldPt::new(100.0, 100.0),
        width: 200.0,
        height: 100.0,
        rotation: Radians::ZERO,
    };
    for zoom in [0.1, 1.0, 8.0] {
        let cam = camera(0.0, 0.0, zoom);
        let se = world_to_screen(cam, WorldPt::new(200.0, 150.0));
        let near = ScreenPt::new(se.x + HANDLE_RADIUS_PX - 1.0, se.y);
        let far = ScreenPt::new(se.x + HANDLE_RADIUS_PX + 1.0, se.y);
        assert_eq!(
            hit_test_handle(frame, cam, near, HANDLE_RADIUS_PX),
            Some(FrameHandle::Resize(ResizeHandle::Se)),
            "zoom {zoom}"
        );
        assert_eq!(
            hit_test_handle(frame, cam, far, HANDLE_RADIUS_PX),
            None,
            "zoom {zoom}"
        );
        let top = world_to_screen(cam, WorldPt::new(100.0, 50.0));
        let rotate = ScreenPt::new(top.x, top.y - 24.0);
        assert_eq!(
            hit_test_handle(frame, cam, rotate, HANDLE_RADIUS_PX),
            Some(FrameHandle::Rotate)
        );
    }
}

#[test]
fn turned_handles_sit_on_the_turned_frame() {
    let frame = Obb {
        center: WorldPt::new(0.0, 0.0),
        width: 200.0,
        height: 100.0,
        rotation: Radians(FRAC_PI_2),
    };
    let cam = camera(-500.0, -500.0, 1.0);
    // A quarter turn clockwise (y down) carries the east handle to the bottom.
    let at = world_to_screen(cam, WorldPt::new(0.0, 100.0));
    assert_eq!(
        hit_test_handle(frame, cam, at, HANDLE_RADIUS_PX),
        Some(FrameHandle::Resize(ResizeHandle::E))
    );
}

fn corner(frame: Obb, gx: f64, gy: f64) -> WorldPt {
    let (sin, cos) = frame.rotation.0.sin_cos();
    let (lx, ly) = (gx * frame.width / 2.0, gy * frame.height / 2.0);
    WorldPt::new(
        frame.center.x + lx * cos - ly * sin,
        frame.center.y + lx * sin + ly * cos,
    )
}

#[test]
fn resize_holds_the_opposite_point_fixed() {
    for rotation in [0.0, 0.7, -2.1] {
        let frame = Obb {
            center: WorldPt::new(40.0, -10.0),
            width: 300.0,
            height: 200.0,
            rotation: Radians(rotation),
        };
        for handle in ResizeHandle::ALL {
            let (gx, gy) = handle.grip();
            let grab = corner(frame, gx, gy);
            let pointer = WorldPt::new(grab.x + 37.0, grab.y - 23.0);
            for keep_aspect in [true, false] {
                let out = resize_box(frame, handle, pointer, keep_aspect, MIN_ITEM_SIZE);
                assert_pt(corner(out, -gx, -gy), corner(frame, -gx, -gy));
                assert_eq!(out.rotation, frame.rotation);
                if keep_aspect {
                    assert!(close(out.width / out.height, 1.5), "{handle:?} keeps 3:2");
                }
            }
        }
    }
}

#[test]
fn resize_follows_the_pointer_and_stops_at_the_floor() {
    let frame = Obb {
        center: WorldPt::new(50.0, 50.0),
        width: 100.0,
        height: 100.0,
        rotation: Radians::ZERO,
    };
    let free = resize_box(
        frame,
        ResizeHandle::Se,
        WorldPt::new(250.0, 120.0),
        false,
        MIN_ITEM_SIZE,
    );
    assert!(close(free.width, 250.0) && close(free.height, 120.0));
    assert_pt(free.center, WorldPt::new(125.0, 60.0));

    let edge = resize_box(
        frame,
        ResizeHandle::E,
        WorldPt::new(300.0, 999.0),
        false,
        MIN_ITEM_SIZE,
    );
    assert!(close(edge.width, 300.0) && close(edge.height, 100.0));

    let locked_edge = resize_box(
        frame,
        ResizeHandle::E,
        WorldPt::new(300.0, 999.0),
        true,
        MIN_ITEM_SIZE,
    );
    assert!(close(locked_edge.width, 300.0) && close(locked_edge.height, 300.0));
    assert_pt(locked_edge.center, WorldPt::new(150.0, 50.0));

    for keep_aspect in [true, false] {
        let crushed = resize_box(
            frame,
            ResizeHandle::Se,
            WorldPt::new(-500.0, -500.0),
            keep_aspect,
            MIN_ITEM_SIZE,
        );
        assert!(close(crushed.width, MIN_ITEM_SIZE) && close(crushed.height, MIN_ITEM_SIZE));
        assert_pt(corner(crushed, -1.0, -1.0), WorldPt::new(0.0, 0.0));
    }

    let tiny = Obb {
        width: 10.0,
        height: 10.0,
        ..frame
    };
    let held = resize_box(
        tiny,
        ResizeHandle::Se,
        WorldPt::new(-500.0, -500.0),
        true,
        MIN_ITEM_SIZE,
    );
    assert!(
        close(held.width, 10.0),
        "a box under the floor never grows from a shrink"
    );
}

fn overlaps(centers: &[WorldPt], sizes: &[Size]) -> bool {
    let rects: Vec<WorldRect> = centers
        .iter()
        .zip(sizes)
        .map(|(c, s)| WorldRect::from_center(*c, *s))
        .collect();
    rects.iter().enumerate().any(|(i, a)| {
        rects[i + 1..].iter().any(|b| {
            a.intersection(b)
                .is_some_and(|r| r.width() > EPS && r.height() > EPS)
        })
    })
}

#[test]
fn drops_center_on_the_drop_point_side_by_side() {
    let drop = WorldPt::new(500.0, 300.0);
    let one = place_drop_row(drop, &[Size::new(400.0, 300.0)], PLACEMENT_GAP);
    assert_eq!(one, vec![drop]);

    let sizes = [
        Size::new(400.0, 300.0),
        Size::new(200.0, 400.0),
        Size::new(400.0, 100.0),
    ];
    let centers = place_drop_row(drop, &sizes, PLACEMENT_GAP);
    assert!(!overlaps(&centers, &sizes));
    let row = WorldRect::union_all(
        centers
            .iter()
            .zip(&sizes)
            .map(|(c, s)| WorldRect::from_center(*c, *s)),
    )
    .unwrap();
    assert!(close(row.center().x, drop.x));
    assert!(centers.iter().all(|c| close(c.y, drop.y)));
    assert!(centers.windows(2).all(|w| w[0].x < w[1].x));
}

#[test]
fn new_items_land_beside_the_layout_without_overlap() {
    let layout = WorldRect::from_corners(WorldPt::new(-200.0, -100.0), WorldPt::new(600.0, 900.0));
    let sizes: Vec<Size> = (0..7)
        .map(|i| fit_size(Size::new(1000.0 + 300.0 * f64::from(i), 800.0), PLACED_EDGE))
        .collect();
    assert!(
        sizes
            .iter()
            .all(|s| close(s.width.max(s.height), PLACED_EDGE))
    );
    let centers = place_beside_layout(Some(layout), &sizes, PLACEMENT_GAP);
    assert!(!overlaps(&centers, &sizes));
    let placed = WorldRect::union_all(
        centers
            .iter()
            .zip(&sizes)
            .map(|(c, s)| WorldRect::from_center(*c, *s)),
    )
    .unwrap();
    assert!(close(placed.min.x, layout.max.x + PLACEMENT_GAP));
    assert!(close(placed.min.y, layout.min.y));
    assert_eq!(
        place_beside_layout(None, &sizes[..1], PLACEMENT_GAP)[0],
        WorldPt::new(sizes[0].width / 2.0, sizes[0].height / 2.0)
    );
}

#[test]
fn arranging_packs_without_overlap_from_the_top_left() {
    let sizes: Vec<Size> = [
        (300.0, 200.0),
        (100.0, 400.0),
        (250.0, 250.0),
        (50.0, 60.0),
        (400.0, 120.0),
        (90.0, 90.0),
    ]
    .into_iter()
    .map(|(w, h)| Size::new(w, h))
    .collect();
    let top_left = WorldPt::new(-40.0, 75.0);
    let block = |centers: &[WorldPt]| {
        WorldRect::union_all(
            centers
                .iter()
                .zip(&sizes)
                .map(|(c, s)| WorldRect::from_center(*c, *s)),
        )
        .unwrap()
    };

    let packed = arrange_optimal(&sizes, top_left, PLACEMENT_GAP);
    assert!(!overlaps(&packed, &sizes));
    assert_pt(block(&packed).min, top_left);
    let aspect = block(&packed).width() / block(&packed).height();
    assert!(
        (0.4..=2.5).contains(&aspect),
        "roughly square, got {aspect}"
    );

    let grid = arrange_grid(&sizes, top_left, PLACEMENT_GAP);
    assert!(!overlaps(&grid, &sizes));
    // Three columns of cells as wide as the widest item, each item centered in its cell.
    let cell = Size::new(400.0, 400.0);
    for (i, center) in grid.iter().enumerate() {
        let (row, column) = ((i / 3) as f64, (i % 3) as f64);
        assert_pt(
            *center,
            WorldPt::new(
                top_left.x + column * (cell.width + PLACEMENT_GAP) + cell.width / 2.0,
                top_left.y + row * (cell.height + PLACEMENT_GAP) + cell.height / 2.0,
            ),
        );
    }
}
