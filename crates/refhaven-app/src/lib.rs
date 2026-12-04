//! Refhaven's desktop app: a PureRef-style infinite canvas over the local library.
//!
//! `view`, `poll`, `on_key` and `setup` are the app's Rune hooks. Integration tests drive the
//! same hooks through `runtime`, so they exercise the real app.

mod app;
mod canvas;
mod chrome;
mod quad_pass;
mod theme;

pub use app::{
    AppState, BACKGROUND_STEPS, CAMERA_SETTLE_SECS, DEFAULT_VIEWPORT, NamedImage, ReleaseShortcut,
    Toast, Ui, WindowMode,
};
pub use canvas::{CANVAS, NOTE_EDITOR, on_key};
pub use quad_pass::QuadCompositor;

use rune::{Cx, El, Env, Runtime, Tx, Waker};

pub fn view(s: &AppState, cx: &mut Cx<AppState>) -> El {
    chrome::chrome(s, cx)
        .into_iter()
        .fold(canvas::canvas(s), El::child)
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
