//! Refhaven's desktop app: a PureRef-style infinite canvas over the local library.
//!
//! `view`, `poll`, `on_key` and `setup` are the app's Rune hooks. Integration tests drive the
//! same hooks through `runtime`, so they exercise the real app.

mod animation;
mod app;
mod canvas;
mod chrome;
mod gallery;
mod mips;
mod quad_pass;
mod theme;
mod viewer;

pub use app::{
    AppState, BACKGROUND_STEPS, CAMERA_SETTLE_SECS, DEFAULT_VIEWPORT, GalleryScope, NamedImage,
    ReleaseShortcut, Step, Toast, Ui, ViewMode, WindowMode,
};
pub use canvas::{CANVAS, NOTE_EDITOR};
pub use gallery::{GALLERY, GALLERY_SEARCH, Gallery, TagCount, card_key};
pub use quad_pass::QuadCompositor;
pub use viewer::{Field, VIEWER, VIEWER_NAME, VIEWER_NOTE, VIEWER_SOURCE, VIEWER_TAG, Viewer};

use rune::{Cx, El, Env, KeyEvent, Runtime, Tx, Waker};

pub fn view(s: &AppState, cx: &mut Cx<AppState>) -> El {
    let root = match s.view() {
        ViewMode::Canvas => canvas::canvas(s),
        ViewMode::Gallery(scope) => gallery::gallery(s, *scope),
        ViewMode::Viewer { .. } => viewer::viewer(s, cx),
    };
    chrome::chrome(s, cx).into_iter().fold(root, El::child)
}

/// The shortcuts of the view on show, for keys no focused control took.
pub fn on_key(s: &mut AppState, ev: &KeyEvent, tx: &mut Tx) -> bool {
    let keys: fn(&mut AppState, &KeyEvent, &mut Tx) -> bool = match s.view() {
        ViewMode::Canvas => canvas::on_key,
        ViewMode::Gallery(_) => gallery::on_key,
        ViewMode::Viewer { .. } => viewer::on_key,
    };
    keys(s, ev, tx)
}

pub fn poll(s: &mut AppState, now: f64, tx: &mut Tx) -> bool {
    let (changed, wake) = s.poll(now);
    if let Some(at) = wake {
        tx.wake_at(at);
    }
    changed
}

pub fn setup(s: &mut AppState, waker: Waker) {
    s.connect_images(waker);
}

/// A headless runtime of the app over `state`, with the app's hooks attached.
pub fn runtime(state: AppState, viewport: (f32, f32), env: Env) -> Runtime<AppState> {
    let mut rt = Runtime::new(state, view, viewport, env);
    rt.poll = Some(poll);
    rt.on_key = Some(on_key);
    rt
}
