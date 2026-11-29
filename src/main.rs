//! `PureSets` in the terminal: track weekly hard sets per muscle group.

mod app;
mod appearance;
mod domain;
mod storage;
mod ui;

use std::{
    io::{self, IsTerminal},
    panic,
    path::{Path, PathBuf},
    process::ExitCode,
    time::{Duration, Instant},
};

use color_eyre::{
    Result,
    eyre::{WrapErr, bail, eyre},
};
use ratatui::{
    DefaultTerminal,
    crossterm::{
        event::{
            self, DisableBracketedPaste, DisableMouseCapture, EnableBracketedPaste,
            EnableMouseCapture, Event, KeyEventKind, MouseButton, MouseEvent, MouseEventKind,
        },
        execute,
    },
    layout::Position,
};

use app::{App, Motion, MouseAction, ToastKind};
use appearance::{Appearance, Watcher};
use domain::ThemeChoice;
use domain::{Catalog, Muscle, Standing, Week};
use storage::{DATA_ENV, Loaded, SaveError, Storage, Unparseable};
use ui::{ColorSupport, HitMap, Theme};

/// How long to wait for input before refreshing the clock and toasts.
const POLL_INTERVAL: Duration = Duration::from_millis(250);
/// Time between frames while something animates, about 60 per second.
const FRAME_INTERVAL: Duration = Duration::from_millis(16);
/// Set to anything non-empty to turn animations off.
const NO_ANIMATION_ENV: &str = "PURESETS_NO_ANIMATION";

const USAGE: &str = "\
PureSets: track weekly hard sets per muscle group.

Usage: puresets-tui [OPTIONS]

Options:
  --data <PATH>   Use this data file (default: $PURESETS_DATA, or the
                  platform data directory, e.g. ~/Library/Application Support/puresets/data.json;
                  debug builds use puresets-dev instead of puresets)
  --summary       Print this week's sets as plain text and exit
  -h, --help      Print this help
  -V, --version   Print the version

Set NO_COLOR to turn colour off. Pick a theme in Settings.

Press ? inside the app for keyboard shortcuts.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Interactive,
    Summary,
    Help,
    Version,
}

#[derive(Debug, PartialEq, Eq)]
struct Args {
    mode: Mode,
    data: Option<PathBuf>,
}

fn parse_args(mut args: impl Iterator<Item = String>) -> Result<Args> {
    let mut parsed = Args {
        mode: Mode::Interactive,
        data: None,
    };
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => parsed.mode = Mode::Help,
            "-V" | "--version" => parsed.mode = Mode::Version,
            "--summary" => parsed.mode = Mode::Summary,
            "--data" => {
                let path = args
                    .next()
                    .ok_or_else(|| eyre!("--data needs a file path"))?;
                parsed.data = Some(PathBuf::from(path));
            }
            other => match other.strip_prefix("--data=") {
                Some(path) => parsed.data = Some(PathBuf::from(path)),
                None => bail!("unknown argument '{other}'\n\n{USAGE}"),
            },
        }
    }
    Ok(parsed)
}

fn main() -> ExitCode {
    // color-eyre's panic hook gives readable crash reports; errors we expect
    // (bad arguments, an unreadable data file) print as one plain line.
    if let Err(err) = color_eyre::install().and_then(|()| run()) {
        print_err(&format!("error: {err:#}"));
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

fn run() -> Result<()> {
    let args = parse_args(std::env::args().skip(1))?;
    match args.mode {
        Mode::Help => print_out(USAGE),
        Mode::Version => print_out(&format!("puresets-tui {}", env!("CARGO_PKG_VERSION"))),
        Mode::Summary => {
            let mut storage = storage_for(args.data)?;
            let loaded = storage.load(Catalog::built_in()?, Unparseable::Fail)?;
            print_out(&summary(
                &loaded,
                Week::containing(jiff::Zoned::now().date()),
            ));
        }
        Mode::Interactive => {
            if !io::stdout().is_terminal() {
                bail!(
                    "PureSets needs an interactive terminal. Use --summary for plain-text output."
                );
            }
            let mut storage = storage_for(args.data)?;
            // Load before entering fullscreen so errors print normally.
            let loaded = storage.load(Catalog::built_in()?, Unparseable::BackUp)?;
            run_interactive(&mut storage, loaded)?;
        }
    }
    Ok(())
}

#[expect(
    clippy::print_stdout,
    reason = "the non-interactive modes write to stdout"
)]
fn print_out(text: &str) {
    println!("{text}");
}

#[expect(clippy::print_stderr, reason = "errors are reported on stderr")]
fn print_err(text: &str) {
    eprintln!("{text}");
}

fn storage_for(data: Option<PathBuf>) -> Result<Storage> {
    match data {
        Some(path) => Ok(Storage::new(path)),
        None => Storage::default_location()
            .wrap_err_with(|| format!("finding a place for the data file (set {DATA_ENV})")),
    }
}

fn run_interactive(storage: &mut Storage, loaded: Loaded) -> Result<()> {
    let Loaded {
        tracker,
        warnings,
        backup,
    } = loaded;
    let today = jiff::Zoned::now().date();
    let mut app = App::new(tracker, today, Instant::now(), display_path(storage.path()));
    app.motion = motion_from_env();
    app.play_intro();
    if let Some(backup) = backup {
        let name = backup.file_name().unwrap_or(backup.as_os_str());
        app.notify(
            ToastKind::Error,
            format!(
                "Couldn't read data file; saved it as {} and started fresh.",
                name.display()
            ),
        );
    } else if !warnings.is_empty() {
        app.notify(
            ToastKind::Error,
            format!("Skipped part of the data file: {}", warnings.join("; ")),
        );
    }

    // Ask the terminal for its colours, if needed, before taking over input.
    let mut themes = Themes::new();
    let theme = themes.pick(app.tracker.theme);

    // `init` also installs a panic hook that restores the terminal.
    let mut terminal = ratatui::init();
    // Paste and mouse are enhancements: without them, pasted text arrives as
    // keys and the mouse does nothing.
    let _ = execute!(io::stdout(), EnableBracketedPaste, EnableMouseCapture);
    let restore_hook = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        disable_enhancements();
        restore_hook(info);
    }));
    let result = event_loop(&mut terminal, &mut app, storage, themes, theme);
    disable_enhancements();
    ratatui::restore();
    result
}

/// Turns the theme picked in Settings into a [`Theme`], asking the screen
/// whether it is light or dark only once Auto needs it, and again when the
/// system switches.
#[derive(Debug)]
struct Themes {
    support: ColorSupport,
    detected: Detected,
    watcher: Option<Watcher>,
}

impl Themes {
    fn new() -> Self {
        Self {
            support: ColorSupport::from_env(),
            detected: Detected::NotAsked,
            watcher: None,
        }
    }

    /// Asks the terminal for its colours when Auto needs a fresh answer, so
    /// call it only while nothing else is reading input.
    fn pick(&mut self, choice: ThemeChoice) -> Theme {
        if choice == ThemeChoice::Auto {
            let watcher = self.watcher.get_or_insert_with(Watcher::start);
            if watcher.changed() || self.detected == Detected::NotAsked {
                self.detected = Detected::Asked(appearance::detect());
            }
        }
        let detected = match self.detected {
            Detected::NotAsked => None,
            Detected::Asked(appearance) => appearance,
        };
        Theme::new(self.support, choice, detected)
    }
}

/// Whether the screen has been asked if it is light or dark, and its answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Detected {
    NotAsked,
    Asked(Option<Appearance>),
}

/// Animations stay off on `dumb` terminals and when the user asks.
fn motion_from_env() -> Motion {
    let asked = std::env::var_os(NO_ANIMATION_ENV).is_some_and(|value| !value.is_empty());
    let dumb = std::env::var("TERM").is_ok_and(|term| term == "dumb");
    if asked || dumb {
        Motion::Off
    } else {
        Motion::On
    }
}

fn disable_enhancements() {
    let _ = execute!(io::stdout(), DisableMouseCapture, DisableBracketedPaste);
}

fn event_loop(
    terminal: &mut DefaultTerminal,
    app: &mut App,
    storage: &mut Storage,
    mut themes: Themes,
    mut theme: Theme,
) -> Result<()> {
    let mut unsaved = false;
    let mut hits = HitMap::default();
    let mut redraw = true;
    let mut last_draw = Instant::now();
    // Whether the last frame drawn was mid-animation; if so the next one
    // must be drawn too, to show where the animation ended.
    let mut moving = false;
    while !app.should_quit() {
        // Nothing is reading input here, so the terminal can be asked.
        let next = themes.pick(app.tracker.theme);
        redraw |= next != theme;
        theme = next;

        // Events that change nothing, such as mouse moves, skip the redraw
        // until the clock is due for one.
        if redraw || moving || app.is_animating() || last_draw.elapsed() >= POLL_INTERVAL {
            moving = app.is_animating();
            terminal.draw(|frame| hits = ui::draw(frame, app, theme))?;
            last_draw = Instant::now();
        }
        redraw = false;
        // Frames come quickly only while something moves; otherwise the app
        // sleeps until input or the clock needs it.
        let wait = if moving {
            FRAME_INTERVAL
        } else {
            POLL_INTERVAL
        };
        if event::poll(wait)? {
            // Animations start from the moment of the event, not the last tick.
            app.tick(Instant::now(), jiff::Zoned::now().date());
            // Skim past ignored events, but redraw after any that acted, so
            // the next click is hit-tested against what is on screen.
            loop {
                redraw = handle_event(app, &hits, event::read()?);
                if redraw || !event::poll(Duration::ZERO)? {
                    break;
                }
            }
        }
        app.tick(Instant::now(), jiff::Zoned::now().date());

        // A failed save is retried on every pass until it works. If the file
        // changed on disk, that lasts until it is put back as it was.
        if app.take_dirty() || unsaved {
            match storage.save(&app.tracker) {
                Ok(()) => unsaved = false,
                Err(err) => {
                    if !unsaved {
                        app.notify(ToastKind::Error, save_error_message(&err));
                    }
                    unsaved = true;
                }
            }
        }
    }
    if unsaved {
        storage
            .save(&app.tracker)
            .wrap_err("your last changes could not be saved")?;
    }
    Ok(())
}

/// Applies one event; returns false if it was one the app ignores.
fn handle_event(app: &mut App, hits: &HitMap, event: Event) -> bool {
    match event {
        Event::Key(key) if key.kind == KeyEventKind::Press => app.handle_key(key),
        Event::Paste(text) => app.paste(&text),
        Event::Mouse(mouse) => return handle_mouse(app, hits, mouse),
        Event::Resize(..) => {}
        _ => return false,
    }
    true
}

/// Hit-tests against the frame just drawn, which is what the user clicked on.
fn handle_mouse(app: &mut App, hits: &HitMap, mouse: MouseEvent) -> bool {
    let position = Position::new(mouse.column, mouse.row);
    let action = match mouse.kind {
        MouseEventKind::Down(MouseButton::Left) => MouseAction::Click,
        MouseEventKind::ScrollUp => MouseAction::ScrollUp,
        MouseEventKind::ScrollDown => MouseAction::ScrollDown,
        MouseEventKind::Moved => return app.hover(hits.at(position)),
        _ => return false,
    };
    let Some(target) = hits.at(position) else {
        return false;
    };
    app.handle_mouse(target, action);
    true
}

fn save_error_message(err: &SaveError) -> String {
    match err {
        SaveError::ChangedOnDisk(_) => {
            "Not saved: data file changed outside PureSets. Changes kept here.".to_owned()
        }
        SaveError::Io(err) => format!("Could not save: {err:#}"),
    }
}

/// The data path for display, with the home directory shortened to `~`.
fn display_path(path: &Path) -> String {
    match dirs::home_dir().and_then(|home| path.strip_prefix(home).ok().map(Path::to_path_buf)) {
        Some(relative) => format!("~/{}", relative.display()),
        None => path.display().to_string(),
    }
}

/// This week's sets as a plain-text table, for scripts and pipes.
fn summary(loaded: &Loaded, week: Week) -> String {
    use std::fmt::Write as _;

    let tracker = &loaded.tracker;
    let target = tracker.target_or_default();
    let mut out = format!(
        "PureSets · Week {} ({}) · target {target} sets/muscle\n\n",
        week.number(),
        week.range_label()
    );
    let mut category = None;
    for muscle in Muscle::ALL {
        if category != Some(muscle.category()) {
            if category.is_some() {
                out.push('\n');
            }
            category = Some(muscle.category());
            let _ = writeln!(out, "{}", muscle.category().name().to_uppercase());
        }
        let sets = tracker.log.sets(week, muscle);
        let name = muscle.name();
        match tracker.standing(week, muscle) {
            Standing::Untracked => {
                let _ = writeln!(out, "  {name:<14}{sets:>5}   untracked");
            }
            standing => {
                let mark = if standing.is_met() { "✓" } else { " " };
                let _ = writeln!(out, "  {name:<14}{sets:>5} / {target}  {mark}");
            }
        }
    }
    let _ = write!(out, "\nTotal {} sets", tracker.log.week_total(week));
    for warning in &loaded.warnings {
        let _ = write!(out, "\nwarning: {warning}");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Result<Args> {
        parse_args(list.iter().map(|&arg| arg.to_owned()))
    }

    #[test]
    fn parses_arguments() {
        assert_eq!(args(&[]).unwrap().mode, Mode::Interactive);
        assert_eq!(args(&["--summary"]).unwrap().mode, Mode::Summary);
        assert_eq!(args(&["-V"]).unwrap().mode, Mode::Version);
        let parsed = args(&["--data", "x.json", "-h"]).unwrap();
        assert_eq!(parsed.mode, Mode::Help);
        assert_eq!(parsed.data, Some(PathBuf::from("x.json")));
        assert_eq!(
            args(&["--data=y.json"]).unwrap().data,
            Some(PathBuf::from("y.json"))
        );
        assert!(args(&["--data"]).is_err());
        assert!(args(&["--bogus"]).is_err());
    }

    #[test]
    fn summary_marks_untracked_muscles_instead_of_judging_them() {
        let mut tracker = domain::Tracker::new(Catalog::built_in().unwrap());
        tracker.tracked.toggle(Muscle::Chest).unwrap();
        let week = Week::containing(jiff::civil::date(2026, 11, 1));
        tracker.log_sets(week, "Bench Press", 10).unwrap();
        let loaded = Loaded {
            tracker,
            warnings: Vec::new(),
            backup: None,
        };
        let text = summary(&loaded, week);
        let chest = text.lines().find(|l| l.contains("Chest")).unwrap();
        assert!(chest.contains("untracked"), "{chest}");
        assert!(!chest.contains('/') && !chest.contains('✓'), "{chest}");
        let abs = text.lines().find(|l| l.contains("Abs")).unwrap();
        assert!(abs.contains("/ "), "{abs}");
    }

    #[test]
    fn summary_lists_every_muscle() {
        let mut tracker = domain::Tracker::new(Catalog::built_in().unwrap());
        let week = Week::containing(jiff::civil::date(2026, 11, 1));
        tracker.log_sets(week, "Bench Press", 3).unwrap();
        let loaded = Loaded {
            tracker,
            warnings: Vec::new(),
            backup: None,
        };
        let text = summary(&loaded, week);
        assert!(
            text.starts_with("PureSets · Week 44 (Oct 26 – Nov 1)"),
            "{text}"
        );
        assert!(text.contains("  Chest             3 / 8"), "{text}");
        for muscle in Muscle::ALL {
            assert!(text.contains(muscle.name()), "{} missing", muscle.name());
        }
    }
}
