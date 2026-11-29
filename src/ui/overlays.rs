//! Modal overlays: first-run onboarding, the keyboard help and the growth quick view.

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::Modifier,
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, Padding, Paragraph, Wrap},
};

use super::{
    HitMap,
    theme::Theme,
    widgets::{centered, row_in, wrapped_row},
};
use crate::{
    app::MouseTarget,
    domain::{Goal, Growth, GrowthWeek, Muscle, Sets, WEEKS_PER_LEVEL, WeekKind},
};

fn modal(
    frame: &mut Frame<'_>,
    area: Rect,
    title: &str,
    (width, height): (u16, u16),
    hits: &mut HitMap,
    theme: Theme,
) -> Rect {
    let rect = centered(area, width, height);
    hits.add(rect, MouseTarget::Modal);
    let block = Block::new()
        .style(theme.surface())
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(theme.focus_border())
        .padding(Padding::new(2, 2, 1, 0))
        .title(Span::styled(format!(" {title} "), theme.bold()));
    let inner = block.inner(rect);
    frame.render_widget(Clear, rect);
    frame.render_widget(block, rect);
    inner
}

pub fn draw_onboarding(
    frame: &mut Frame<'_>,
    area: Rect,
    choice: Goal,
    hits: &mut HitMap,
    theme: Theme,
) {
    let inner = modal(frame, area, "Welcome to PureSets", (70, 19), hits, theme);
    let mut lines = vec![
        Line::styled(
            "Track weekly hard sets per muscle. Nothing else.",
            theme.bold(),
        ),
        Line::raw(""),
        Line::styled(
            "Log an exercise and every muscle it works gets credit. Home shows \
             what is on target this week and what still needs work.",
            theme.text(),
        ),
        Line::raw(""),
        Line::styled("Choose a weekly target per muscle:", theme.text()),
        Line::raw(""),
    ];
    for goal in Goal::ALL {
        // A goal's name and blurb lines both pick it.
        let top = wrapped_row(&lines, lines.len(), inner.width);
        for row in [top, top.saturating_add(1)] {
            hits.add(row_in(inner, row), MouseTarget::Goal(goal));
        }
        let active = goal == choice;
        let (marker, style) = if active {
            ("▸ ● ", theme.selected())
        } else {
            ("  ○ ", theme.dim())
        };
        lines.push(Line::from(vec![
            Span::styled(marker, style),
            Span::styled(
                format!("{:<9}", goal.name()),
                if active {
                    theme.selected()
                } else {
                    theme.bold()
                },
            ),
            Span::styled(format!("{} sets", goal.target()), theme.text()),
        ]));
        lines.push(Line::styled(format!("      {}", goal.blurb()), theme.dim()));
    }
    lines.extend([
        Line::raw(""),
        Line::styled(
            "You can change this any time in Settings (4 to 20 sets).",
            theme.dim(),
        ),
    ]);
    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), inner);
}

/// A titled group of `(keys, action)` rows.
type HelpSection = (&'static str, &'static [(&'static str, &'static str)]);

const HELP: &[HelpSection] = &[
    (
        "Everywhere",
        &[
            ("1-4 / tab", "switch screen"),
            ("?", "this help"),
            ("q", "quit (ctrl-c works anywhere)"),
            ("mouse", "click or scroll; shift-drag to select text"),
        ],
    ),
    (
        "Home",
        &[
            ("enter", "log sets for the selected muscle"),
            ("a or /", "log sets, search all exercises"),
            ("j/k ↑↓", "select muscle"),
            ("h/l ←→", "previous / next week"),
            ("t", "back to this week"),
            ("+ / -", "add or remove 1 set"),
            ("] / [", "add or remove ½ set"),
            ("i", "growth level history"),
            ("u", "undo"),
        ],
    ),
    (
        "Log sheet",
        &[
            ("type", "search exercises"),
            ("↑↓ enter", "choose, then set the count"),
            ("tab", "filter by muscle"),
            ("n", "edit the exercise's note"),
            ("ctrl-d", "delete a custom exercise"),
            ("esc", "back / close"),
        ],
    ),
    (
        "Insights · Why · Settings",
        &[
            ("h/l", "change period / target"),
            ("j/k", "scroll / select muscle"),
            ("m / o", "moderate / optimal target"),
            ("space", "track / untrack muscle"),
            ("t / T", "next / previous colour theme"),
        ],
    ),
];

/// Wide terminals get two columns of help so it fits without scrolling.
const HELP_TWO_COLUMNS: u16 = 100;

pub fn draw_help(frame: &mut Frame<'_>, area: Rect, hits: &mut HitMap, theme: Theme) {
    let columns: Vec<&[HelpSection]> = if area.width >= HELP_TWO_COLUMNS {
        vec![&HELP[..2], &HELP[2..]]
    } else {
        vec![HELP]
    };
    let column_lines: Vec<Vec<Line<'static>>> = columns
        .iter()
        .map(|sections| help_lines(sections, theme))
        .collect();
    let rows = column_lines.iter().map(Vec::len).max().unwrap_or(0);
    // Borders, top padding and the closing hint.
    let height = u16::try_from(rows + 5).unwrap_or(u16::MAX);
    let width = if columns.len() > 1 { 96 } else { 58 };
    let inner = modal(frame, area, "Keyboard", (width, height), hits, theme);

    let [body, hint] = Layout::vertical([Constraint::Min(0), Constraint::Length(1)]).areas(inner);
    let areas = Layout::horizontal(vec![Constraint::Fill(1); column_lines.len()])
        .spacing(4)
        .split(body);
    for (lines, column) in column_lines.into_iter().zip(areas.iter()) {
        frame.render_widget(Paragraph::new(lines), *column);
    }
    frame.render_widget(Line::styled("esc to close", theme.dim()), hint);
}

/// Weeks of history the quick view lists, the shown week included.
const GROWTH_ROWS: usize = 8;

/// A muscle's growth level: where it stands, then its recent weeks.
pub fn draw_growth(
    frame: &mut Frame<'_>,
    area: Rect,
    muscle: Muscle,
    growth: &Growth,
    ctx: GrowthContext,
    hits: &mut HitMap,
    theme: Theme,
) {
    let level = growth.level();
    let title = format!("{} · Level {level}", muscle.name());
    let weeks: Vec<&GrowthWeek> = growth.recent(GROWTH_ROWS).collect();
    let note = u16::from(!ctx.tracked);
    // Chrome (border, padding) + summary, blank, rows, note, blank, hint.
    let height = 3 + 2 + u16::try_from(weeks.len()).unwrap_or(u16::MAX) + note + 2;
    let inner = modal(frame, area, &title, (66, height), hits, theme);
    let [body, hint] = Layout::vertical([Constraint::Min(0), Constraint::Length(1)]).areas(inner);

    let mut lines = vec![
        Line::from(vec![
            Span::styled(format!("Level {level}"), theme.bold()),
            Span::styled(
                format!(
                    "  ·  {} of {WEEKS_PER_LEVEL} hypertrophy weeks to Level {}",
                    growth.progress(),
                    level + 1
                ),
                theme.dim(),
            ),
        ]),
        Line::raw(""),
    ];
    lines.extend(weeks.iter().map(|week| growth_row(week, ctx.target, theme)));
    if !ctx.tracked {
        lines.push(Line::styled("untracked: not counted on Home", theme.dim()));
    }
    frame.render_widget(Paragraph::new(lines), body);
    frame.render_widget(Line::styled("esc to close", theme.dim()), hint);
}

/// What the quick view needs besides the growth history itself.
#[derive(Debug, Clone, Copy)]
pub struct GrowthContext {
    pub target: Sets,
    pub tracked: bool,
}

fn growth_row(week: &GrowthWeek, target: Sets, theme: Theme) -> Line<'static> {
    let (label, style) = match week.kind {
        WeekKind::Hypertrophy => ("✓ hypertrophy", theme.success()),
        WeekKind::Deload => ("deload", theme.dim()),
        WeekKind::Missed if week.lost => ("missed · −1 week", theme.error()),
        WeekKind::Missed => ("missed", theme.dim()),
        WeekKind::InProgress => ("in progress", theme.accent()),
    };
    // A level-up week was a hypertrophy week too: say so, and show the level it
    // reached where the progress (now back at 0) would go.
    let (progress, progress_style) = match week.kind {
        WeekKind::InProgress => (String::new(), theme.dim()),
        _ if week.leveled_up => (
            format!("Lv {}", week.level),
            theme.success().add_modifier(Modifier::BOLD),
        ),
        _ => (format!("{}/{WEEKS_PER_LEVEL}", week.progress), theme.dim()),
    };
    Line::from(vec![
        Span::styled(format!("Week {:<2}  ", week.week.number()), theme.text()),
        Span::styled(format!("{:<15}", week.week.range_label()), theme.dim()),
        Span::styled(format!("{:>4} / {target}  ", week.sets), theme.text()),
        Span::styled(format!("{label:<16}"), style),
        Span::raw(" "),
        Span::styled(format!("{progress:>4}"), progress_style),
    ])
}

fn help_lines(sections: &[HelpSection], theme: Theme) -> Vec<Line<'static>> {
    let mut lines = Vec::new();
    for (index, (section, keys)) in sections.iter().enumerate() {
        if index > 0 {
            lines.push(Line::raw(""));
        }
        lines.push(Line::styled((*section).to_owned(), theme.heading()));
        for (key, action) in *keys {
            lines.push(Line::from(vec![
                Span::styled(format!("  {key:<12}"), theme.key()),
                Span::styled((*action).to_owned(), theme.text()),
            ]));
        }
    }
    lines
}
