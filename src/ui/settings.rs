//! Settings: the weekly target, which muscles count toward it, and where
//! the data lives.

use ratatui::{
    Frame,
    crossterm::event::{KeyCode, KeyEvent},
    layout::{Constraint, Layout, Rect},
    text::{Line, Span},
    widgets::{Paragraph, Wrap},
};

use super::{
    HitMap,
    theme::Theme,
    widgets::{MUSCLE_GRID_HEIGHT, Row, grid_cell, muscle_grid, row_in, span_areas, wrapped_row},
};
use crate::{
    app::{App, MouseTarget},
    domain::{Goal, Target},
};

/// Lines of the target section, for placing click targets.
const TARGET_LINE: usize = 1;
const FIRST_GOAL_LINE: usize = 4;

const LABEL_WIDTH: usize = 18;

pub fn draw(frame: &mut Frame<'_>, area: Rect, app: &App, hits: &mut HitMap, theme: Theme) {
    let target = app.target();
    let label = |text: &str| Span::styled(format!("{text:<LABEL_WIDTH$}"), theme.dim());
    let preset = target.goal().map_or_else(
        || Span::styled("custom", theme.dim()),
        |goal| Span::styled(goal.name(), theme.success()),
    );
    let at_min = target.get() == Target::MIN;
    let at_max = target.get() == Target::MAX;
    let arrow = |glyph: &'static str, disabled: bool| {
        Span::styled(glyph, if disabled { theme.dim() } else { theme.key() })
    };

    let mut lines = vec![
        Line::styled("WEEKLY TARGET", theme.heading()),
        Line::from(vec![
            label("Sets per muscle"),
            arrow("‹ ", at_min),
            Span::styled(format!("{target:>2}"), theme.bold()),
            arrow(" ›", at_max),
            Span::raw("   "),
            preset,
        ]),
        Line::from(vec![
            Span::raw(" ".repeat(LABEL_WIDTH)),
            Span::styled(
                format!("h/l to change, {} to {}", Target::MIN, Target::MAX),
                theme.dim(),
            ),
        ]),
        Line::raw(""),
    ];
    for (key, goal) in [("m", Goal::Moderate), ("o", Goal::Optimal)] {
        let active = target.goal() == Some(goal);
        lines.push(Line::from(vec![
            Span::raw(" ".repeat(LABEL_WIDTH)),
            Span::styled(format!("{key} "), theme.key()),
            Span::styled(
                format!("{:<9}", goal.name()),
                if active {
                    theme.selected()
                } else {
                    theme.bold()
                },
            ),
            Span::styled(format!("{:>2} sets  ", goal.target()), theme.text()),
            Span::styled(goal.blurb(), theme.dim()),
        ]));
    }

    lines.extend([
        Line::raw(""),
        Line::styled("MUSCLES", theme.heading()),
        Line::styled(
            "space to track or untrack; untracked muscles still log but skip the target",
            theme.dim(),
        ),
    ]);
    // Wrapped, the target section can take more rows on a narrow screen.
    let top_height = wrapped_row(&lines, lines.len(), area.width);
    let [top, grid, _, data] = Layout::vertical([
        Constraint::Length(top_height),
        Constraint::Length(MUSCLE_GRID_HEIGHT),
        Constraint::Length(1),
        Constraint::Min(0),
    ])
    .areas(area);
    add_target_hits(hits, top, &lines);
    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), top);
    draw_muscles(frame, grid, app, hits, theme);
    draw_data(frame, data, app, theme);
}

/// Each muscle's tracked state, `✓` or a dim `○`, with the cursor on one.
fn draw_muscles(frame: &mut Frame<'_>, area: Rect, app: &App, hits: &mut HitMap, theme: Theme) {
    let tracked = &app.tracker.tracked;
    muscle_grid(
        frame,
        area,
        hits,
        theme,
        MouseTarget::TrackMuscle,
        |muscle| {
            let cursor = if app.settings_muscle == muscle {
                Row::Selected
            } else {
                Row::Plain
            };
            let (symbol, name_style) = if tracked.is_tracked(muscle) {
                (Span::styled("✓ ", theme.success()), theme.text())
            } else {
                (Span::styled("○ ", theme.dim()), theme.dim())
            };
            grid_cell(muscle, cursor, symbol, name_style, theme)
        },
    );
}

fn draw_data(frame: &mut Frame<'_>, area: Rect, app: &App, theme: Theme) {
    let label = |text: &str| Span::styled(format!("{text:<LABEL_WIDTH$}"), theme.dim());

    let customs = app.tracker.catalog.customs().count();
    let since = app.tracker.first_week.map_or_else(
        || "not yet".to_owned(),
        |week| {
            format!(
                "Week {} of {} ({})",
                week.number(),
                week.year(),
                week.range_label()
            )
        },
    );
    let lines = vec![
        Line::styled("YOUR DATA", theme.heading()),
        Line::from(vec![
            label("Data file"),
            Span::styled(app.data_path.clone(), theme.text()),
        ]),
        Line::from(vec![
            label("Tracking since"),
            Span::styled(since, theme.text()),
        ]),
        Line::from(vec![
            label("Weeks logged"),
            Span::styled(app.tracker.log.weeks().len().to_string(), theme.text()),
        ]),
        Line::from(vec![
            label("Exercises"),
            Span::styled(
                format!(
                    "{} built in, {customs} custom",
                    app.tracker.catalog.len() - customs
                ),
                theme.text(),
            ),
        ]),
        Line::raw(""),
        Line::styled(
            "Changes save automatically. The file is plain JSON: back it up or edit it \
             while PureSets is closed. Set PURESETS_DATA or pass --data to use another file.",
            theme.dim(),
        ),
    ];
    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), area);
}

/// The ‹ › arrows step the target; a preset's row picks it, as its key does.
fn add_target_hits(hits: &mut HitMap, area: Rect, lines: &[Line<'_>]) {
    let key = |c| MouseTarget::Key(KeyEvent::from(KeyCode::Char(c)));
    let row = |index| row_in(area, wrapped_row(lines, index, area.width));
    let arrows = span_areas(row(TARGET_LINE), &lines[TARGET_LINE].spans);
    hits.add(arrows[1], key('h'));
    hits.add(arrows[3], key('l'));
    for (offset, c) in ['m', 'o'].into_iter().enumerate() {
        let goal_row = row(FIRST_GOAL_LINE + offset);
        // Skip the label column so the row starts at the key.
        let skip = u16::try_from(LABEL_WIDTH).unwrap_or(u16::MAX);
        let goal_row = Rect {
            x: goal_row.x.saturating_add(skip),
            width: goal_row.width.saturating_sub(skip),
            ..goal_row
        };
        hits.add(goal_row, key(c));
    }
}
