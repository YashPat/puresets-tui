//! Snapshot tests: every tab and every log-sheet step, drawn at fixed sizes
//! from a seeded tracker on a fixed date. Review changes with `cargo insta review`.

use std::time::Instant;

use jiff::civil::date;
use ratatui::{
    Terminal,
    backend::TestBackend,
    crossterm::event::{KeyCode, KeyEvent, KeyModifiers},
};

use super::{ColorSupport, Theme, draw};
use crate::{
    app::{App, Tab},
    appearance::Appearance,
    domain::{Catalog, ExerciseDraft, Muscle, Target, ThemeChoice, TrackedMuscles, Tracker, Week},
};

const SIZES: [(u16, u16); 2] = [(80, 24), (120, 40)];

/// A tracker with five weeks of training, a custom exercise and a note.
fn seeded_tracker() -> Tracker {
    let mut tracker = Tracker::new(Catalog::built_in().expect("bundled catalog parses"));
    tracker.target = Some(Target::new(10).expect("10 is a valid target"));
    tracker
        .catalog
        .add_custom(ExerciseDraft {
            name: "Cable Fly".into(),
            primary: vec![Muscle::Chest],
            secondary: vec![Muscle::FrontDelts],
            note: "low pulley".into(),
        })
        .expect("Cable Fly is a valid custom exercise");
    tracker.catalog.set_note("Squat", "belt from 140");

    let this_week = Week::containing(date(2026, 11, 4));
    let mut week = this_week;
    for _ in 0..4 {
        week = week.previous();
    }
    tracker.first_week = Some(week);
    let session: [(&str, u32); 6] = [
        ("Squat", 4),
        ("Bench Press", 3),
        ("Pull-up", 3),
        ("Romanian Deadlift", 3),
        ("Lateral Raise", 4),
        ("Bicep Curl", 2),
    ];
    for offset in 0..5 {
        for &(exercise, count) in &session {
            // Ramp volume up over the weeks so Insights has a trend to show.
            tracker
                .log_sets(week, exercise, count + offset / 2)
                .expect("seeded exercises exist");
        }
        week = week.next();
    }
    tracker
        .log_sets(this_week, "Cable Fly", 3)
        .expect("Cable Fly was added above");
    tracker
}

pub(super) fn seeded_app() -> App {
    App::new(
        seeded_tracker(),
        date(2026, 11, 4),
        Instant::now(),
        "~/data.json".into(),
    )
}

fn press(app: &mut App, key: KeyEvent) {
    app.handle_key(key);
}

fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::from(code)
}

fn type_text(app: &mut App, text: &str) {
    for c in text.chars() {
        press(app, key(KeyCode::Char(c)));
    }
}

/// Draws one frame and returns the screen as text, trailing spaces trimmed.
fn render(app: &mut App, width: u16, height: u16) -> String {
    let mut terminal =
        Terminal::new(TestBackend::new(width, height)).expect("test backend never fails");
    terminal
        .draw(|frame| {
            draw(frame, app, Theme::COLOR);
        })
        .expect("drawing to a test backend never fails");
    let buffer = terminal.backend().buffer();
    let mut screen = String::new();
    for y in 0..buffer.area.height {
        let mut line = String::new();
        for x in 0..buffer.area.width {
            line.push_str(buffer[(x, y)].symbol());
        }
        screen.push_str(line.trim_end());
        screen.push('\n');
    }
    screen
}

fn assert_screens(name: &str, mut setup: impl FnMut() -> App) {
    for (width, height) in SIZES {
        let mut app = setup();
        insta::assert_snapshot!(
            format!("{name}_{width}x{height}"),
            render(&mut app, width, height)
        );
    }
}

#[test]
fn tabs() {
    for tab in Tab::ALL {
        assert_screens(&format!("tab_{}", tab.title().to_lowercase()), || {
            let mut app = seeded_app();
            app.tab = tab;
            app
        });
    }
}

/// Quads on target for 15 weeks and chest for the last 8, so Home shows
/// muscles past Level 1 with some pips filled.
#[test]
fn home_with_growth_levels() {
    assert_screens("home_levels", || {
        let mut tracker = Tracker::new(Catalog::built_in().expect("bundled catalog parses"));
        tracker.target = Some(Target::new(10).expect("10 is a valid target"));
        let this_week = Week::containing(date(2026, 11, 4));
        let mut week = this_week;
        for _ in 0..15 {
            week = week.previous();
        }
        tracker.first_week = Some(week);
        for offset in 0..15 {
            tracker
                .log_sets(week, "Squat", 10)
                .expect("Squat is in the catalog");
            if offset >= 7 {
                tracker
                    .log_sets(week, "Bench Press", 10)
                    .expect("Bench Press is in the catalog");
            }
            week = week.next();
        }
        tracker
            .log_sets(this_week, "Bench Press", 4)
            .expect("Bench Press is in the catalog");
        App::new(
            tracker,
            date(2026, 11, 4),
            Instant::now(),
            "~/data.json".into(),
        )
    });
}

/// Chest across 13 weeks: a level-up, a deload, a costly missed week and an
/// unfinished current week, so every row style shows.
fn growth_history_app() -> App {
    let mut tracker = Tracker::new(Catalog::built_in().expect("bundled catalog parses"));
    tracker.target = Some(Target::new(10).expect("10 is a valid target"));
    let this_week = Week::containing(date(2026, 11, 4));
    let mut week = this_week;
    for _ in 0..12 {
        week = week.previous();
    }
    tracker.first_week = Some(week);
    // Sets per week, oldest first: seven hit weeks level up, then a deload
    // (4), a missed week (0) that costs progress, a hit week, and now.
    for sets in [10, 10, 10, 10, 10, 10, 10, 10, 10, 4, 0, 10, 4] {
        if sets > 0 {
            tracker
                .log_sets(week, "Bench Press", sets)
                .expect("Bench Press is in the catalog");
        }
        week = week.next();
    }
    App::new(
        tracker,
        date(2026, 11, 4),
        Instant::now(),
        "~/data.json".into(),
    )
}

#[test]
fn growth_overlay() {
    assert_screens("growth_overlay", || {
        let mut app = growth_history_app();
        press(&mut app, key(KeyCode::Char('i')));
        app
    });
}

#[test]
fn growth_overlay_untracked() {
    assert_screens("growth_overlay_untracked", || {
        let mut app = growth_history_app();
        app.tracker.tracked = TrackedMuscles::from_untracked([Muscle::Chest])
            .expect("Chest is not the last tracked muscle");
        press(&mut app, key(KeyCode::Char('i')));
        app
    });
}

#[test]
fn untracked_muscles() {
    for tab in [Tab::Home, Tab::Insights, Tab::Settings] {
        assert_screens(&format!("untracked_{}", tab.title().to_lowercase()), || {
            let mut app = seeded_app();
            app.tracker.tracked = TrackedMuscles::from_untracked([Muscle::Abs])
                .expect("Abs is not the last tracked muscle");
            app.tab = tab;
            app
        });
    }
}

/// Opens the log sheet with `a`, searching all exercises.
fn log_sheet() -> App {
    let mut app = seeded_app();
    type_text(&mut app, "a");
    app
}

#[test]
fn log_sheet_pick() {
    assert_screens("log_pick", log_sheet);
}

#[test]
fn log_sheet_pick_search() {
    assert_screens("log_pick_search", || {
        let mut app = log_sheet();
        type_text(&mut app, "press");
        app
    });
}

#[test]
fn log_sheet_sets() {
    assert_screens("log_sets", || {
        let mut app = log_sheet();
        type_text(&mut app, "bench press");
        press(&mut app, key(KeyCode::Enter));
        app
    });
}

#[test]
fn log_sheet_note() {
    assert_screens("log_note", || {
        let mut app = log_sheet();
        type_text(&mut app, "cable fly");
        press(&mut app, key(KeyCode::Enter));
        type_text(&mut app, "n");
        app
    });
}

#[test]
fn log_sheet_create() {
    assert_screens("log_create", || {
        let mut app = log_sheet();
        type_text(&mut app, "zercher squat");
        press(&mut app, key(KeyCode::Enter));
        app
    });
}

#[test]
fn log_sheet_confirm_delete() {
    assert_screens("log_confirm_delete", || {
        let mut app = log_sheet();
        type_text(&mut app, "cable fly");
        press(
            &mut app,
            KeyEvent::new(KeyCode::Char('d'), KeyModifiers::CONTROL),
        );
        app
    });
}

/// The full-colour themes paint every cell, so nothing shows the terminal's
/// own background through a gap.
#[test]
fn full_colour_themes_paint_every_cell() {
    let themes = ThemeChoice::ALL
        .into_iter()
        .map(|choice| Theme::new(ColorSupport::TrueColor, choice, Some(Appearance::Dark)))
        .filter(|theme| theme.appearance().is_some());
    for theme in themes {
        for tab in Tab::ALL {
            let mut app = seeded_app();
            app.tab = tab;
            let mut terminal =
                Terminal::new(TestBackend::new(100, 30)).expect("test backend never fails");
            terminal
                .draw(|frame| {
                    draw(frame, &mut app, theme);
                })
                .expect("drawing to a test backend never fails");
            let buffer = terminal.backend().buffer();
            let bare: Vec<(u16, u16)> = buffer
                .area
                .positions()
                .filter(|&p| buffer[p].bg == ratatui::style::Color::Reset)
                .map(|p| (p.x, p.y))
                .collect();
            assert!(bare.is_empty(), "{tab:?} in {theme:?}: unpainted {bare:?}");
        }
    }
}

/// Single-column Home with room below the bars: the body figures go under
/// the column without overlapping it.
#[test]
fn home_body_100x50() {
    insta::assert_snapshot!(render(&mut seeded_app(), 100, 50));
}
