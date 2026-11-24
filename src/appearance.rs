//! Whether the screen is light or dark, so the theme can match it.
//!
//! The terminal's own background is the best answer, since that is what the
//! colours are drawn on; the operating system's appearance is the fallback
//! for terminals that won't say.

use std::{
    process::Command,
    sync::mpsc::{self, Receiver, TryRecvError},
    thread,
    time::Duration,
};

use terminal_colorsaurus::{QueryOptions, ThemeMode};

/// How often to check whether the system switched between light and dark.
const WATCH_INTERVAL: Duration = Duration::from_secs(2);

/// How long to wait for the terminal to report its colours. Terminals that
/// can't answer usually say so at once; this only bounds a silent one.
const QUERY_TIMEOUT: Duration = Duration::from_millis(250);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Appearance {
    Light,
    Dark,
}

/// The terminal's appearance, else the system's; `None` when neither says.
///
/// Asking the terminal reads its reply from the tty, so call this only while
/// nothing else is reading input.
pub fn detect() -> Option<Appearance> {
    terminal().or_else(system)
}

fn terminal() -> Option<Appearance> {
    let mut options = QueryOptions::default();
    options.timeout = QUERY_TIMEOUT;
    match terminal_colorsaurus::theme_mode(options).ok()? {
        ThemeMode::Light => Some(Appearance::Light),
        ThemeMode::Dark => Some(Appearance::Dark),
    }
}

/// The macOS appearance. `AppleInterfaceStyle` is `Dark` in dark mode and
/// missing in light mode. Other systems report nothing.
fn system() -> Option<Appearance> {
    if !cfg!(target_os = "macos") {
        return None;
    }
    let output = Command::new("defaults")
        .args(["read", "-g", "AppleInterfaceStyle"])
        .output()
        .ok()?;
    let dark = output.status.success() && String::from_utf8_lossy(&output.stdout).trim() == "Dark";
    Some(if dark {
        Appearance::Dark
    } else {
        Appearance::Light
    })
}

/// Notices when the system switches between light and dark mode.
#[derive(Debug)]
pub struct Watcher {
    changes: Option<Receiver<()>>,
}

impl Watcher {
    /// Starts watching in the background, unless the system can't report
    /// its appearance.
    pub fn start() -> Self {
        let Some(mut last) = system() else {
            return Self { changes: None };
        };
        let (sender, changes) = mpsc::channel();
        let spawned = thread::Builder::new()
            .name("appearance".to_owned())
            .spawn(move || {
                loop {
                    thread::sleep(WATCH_INTERVAL);
                    let Some(now) = system() else { continue };
                    if now != last {
                        last = now;
                        if sender.send(()).is_err() {
                            return; // the app has quit
                        }
                    }
                }
            });
        Self {
            changes: spawned.ok().map(|_| changes),
        }
    }

    /// Whether the system switched since the last call.
    pub fn changed(&self) -> bool {
        let Some(receiver) = &self.changes else {
            return false;
        };
        let mut changed = false;
        loop {
            match receiver.try_recv() {
                Ok(()) => changed = true,
                Err(TryRecvError::Empty | TryRecvError::Disconnected) => return changed,
            }
        }
    }
}
