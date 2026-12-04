use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::OnceLock;

use refhaven_app::{AppState, DEFAULT_VIEWPORT, QuadCompositor, ReleaseShortcut, WindowMode};
use refhaven_core::Library;
use rune::{App, AppHandle, AppSpec, Chrome, CloseResponse, QuitResponse, Shortcut, WindowOptions};

/// What the command line asked for.
struct Launch {
    data_dir: Option<PathBuf>,
    overlay: bool,
}

impl Launch {
    fn parse(args: &[String]) -> Result<Self, String> {
        let mut launch = Self {
            data_dir: None,
            overlay: false,
        };
        let mut args = args.iter();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--overlay" => launch.overlay = true,
                "--data-dir" => {
                    let dir = args.next().ok_or("--data-dir needs a directory")?;
                    launch.data_dir = Some(PathBuf::from(dir));
                }
                other => return Err(format!("unknown argument {other:?}")),
            }
        }
        Ok(launch)
    }
}

static LAUNCH: OnceLock<Launch> = OnceLock::new();

fn init() -> AppState {
    let launch = LAUNCH.get().expect("main parses the launch options first");
    let library = match &launch.data_dir {
        Some(dir) => Library::open(dir),
        None => Library::open_default(),
    };
    let window = if launch.overlay {
        WindowMode::overlay()
    } else {
        WindowMode::normal()
    };
    match library.and_then(|library| AppState::open(library, window)) {
        Ok(state) => state,
        Err(error) => {
            eprintln!("refhaven: couldn't open the library: {error}");
            std::process::exit(1);
        }
    }
}

fn main() -> ExitCode {
    rune::prewarm_gpu();
    let launch = match Launch::parse(rune::extra_args()) {
        Ok(launch) => launch,
        Err(error) => {
            eprintln!("refhaven: {error}\nusage: refhaven-app [--data-dir <dir>] [--overlay]");
            return ExitCode::from(2);
        }
    };
    let overlay = launch.overlay;
    LAUNCH.get_or_init(|| launch);

    let spec = AppSpec {
        min_size: Some((480.0, 360.0)),
        setup: Some(refhaven_app::setup),
        poll: Some(refhaven_app::poll),
        on_key: Some(refhaven_app::on_key),
        ..AppSpec::new("Refhaven", DEFAULT_VIEWPORT, init, refhaven_app::view)
    };
    let app = App::new(spec).compositor(QuadCompositor::default());
    let handle = app.handle();
    let mut wants_release_shortcut = overlay;
    let app = app
        .chrome(Chrome {
            drag_regions: true,
            ..Chrome::DEFAULT
        })
        .on_close_request(|s, _| {
            if s.flush() {
                CloseResponse::Close
            } else {
                CloseResponse::Defer
            }
        })
        .on_quit_request(|s, _| {
            if s.flush() {
                QuitResponse::Quit
            } else {
                QuitResponse::Defer
            }
        })
        .on_close(|s, _| {
            let _ = s.flush();
        })
        .on_quit(|s, _| {
            let _ = s.flush();
        })
        .on_ready(move |window| {
            let window = window.clone();
            let shortcut = std::mem::take(&mut wants_release_shortcut)
                .then(|| register_release_shortcut(&handle));
            handle.update(move |s, _| {
                s.window.window_handle = Some(window);
                if let Some(shortcut) = shortcut {
                    s.window.release_shortcut = shortcut;
                }
            });
        });
    let app = if overlay {
        app.window_options(overlay_options())
    } else {
        app.window_options(WindowOptions {
            transparent: true,
            ..WindowOptions::default()
        })
    };
    app.run();
    ExitCode::SUCCESS
}

/// Asks the system for ⌘⇧L, which turns click-through off from any app.
fn register_release_shortcut(handle: &AppHandle<AppState>) -> ReleaseShortcut {
    let registered = "cmd+shift+l".parse::<Shortcut>().and_then(|shortcut| {
        handle.register_shortcut(shortcut, |s: &mut AppState, _| s.toggle_click_through())
    });
    match registered {
        Ok(_) => ReleaseShortcut::Registered,
        Err(error) => ReleaseShortcut::Failed(error.to_string()),
    }
}

/// A transparent always-on-top panel over the primary display that takes clicks until the user
/// turns click-through on.
fn overlay_options() -> WindowOptions {
    let display = rune::displays()
        .into_iter()
        .find(|display| display.primary)
        .or_else(|| rune::displays().into_iter().next());
    match display {
        Some(display) => WindowOptions {
            click_through: false,
            ..WindowOptions::overlay(&display)
        },
        None => WindowOptions {
            transparent: true,
            borderless: true,
            always_on_top: true,
            ..WindowOptions::default()
        },
    }
}
