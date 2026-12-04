//! Refhaven's canvas engine: geometry, hit testing, z-order keys, the pointer's interaction state
//! machine, and an undoable scene store. Pure and free of I/O: the app feeds it input and
//! persists the `SceneDelta`s it returns.

pub mod camera;
pub mod crop;
pub mod geom;
pub mod history;
pub mod hit;
pub mod interaction;
pub mod order;
pub mod store;
pub mod transform;
pub mod types;

pub use camera::{
    MAX_ZOOM, MIN_ZOOM, fit_bounds, pan, screen_to_world, visible_world_rect, world_to_screen,
    zoom_at,
};
pub use crop::uncropped_world_box;
pub use geom::{Obb, Size, WorldRect};
pub use history::{DEFAULT_HISTORY_LIMIT, SceneDelta, SceneMutation};
pub use hit::{
    FrameHandle, HANDLE_RADIUS_PX, ResizeHandle, hit_test, hit_test_handle, hit_test_item,
    item_aabb, items_in_rect, selection_frame,
};
pub use interaction::{
    Command, CropDrag, Interaction, Modifiers, PointerButton, Press, SceneInput, SceneOutput,
};
pub use order::{OrderError, key_after, key_before, key_between, n_keys_between};
pub use store::{ArrangeMode, Dirty, FlipAxis, SceneStore, Snapshot};
pub use transform::{
    MIN_ITEM_SIZE, PLACED_EDGE, PLACEMENT_GAP, arrange_grid, arrange_optimal, fit_size,
    place_beside_layout, place_drop_row, resize_box,
};
pub use types::*;
