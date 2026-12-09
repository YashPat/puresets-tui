//! Home: this week's sets for every muscle, grouped by category.

use ratatui::{
    Frame,
    crossterm::event::{KeyCode, KeyEvent},
    layout::{Constraint, Layout, Rect},
    style::Style,
    text::{Line, Span},
    widgets::Paragraph,
};

use super::{
    HitMap, body,
    theme::Theme,
    widgets::{Row, fill_bar, fit, set_bar_width, span_areas},
};
use crate::{
    app::{App, Fill, MouseTarget},
    domain::{
        Category, Muscle, Pace, ProgressLevel, Sets, Standing, Tally, Target, WEEKS_PER_LEVEL,
    },
};

/// Least space kept between the week label and the summary beside it.
const SUMMARY_GAP: usize = 3;
/// Width at which the categories are shown in two columns.
const TWO_COLUMNS: u16 = 110;
const NAME_WIDTH: usize = 14;
/// Width the target is padded to in the `" / {target}"` column.
const TARGET_PAD: usize = 2;
/// Width of that whole column, which untracked rows leave blank.
const TARGET_COLUMN_WIDTH: usize = " / ".len() + TARGET_PAD;
/// "▸ " marker before the name.
const MARKER_WIDTH: u16 = 2;
/// " 12.5 / 12" count column.
const COUNT_WIDTH: u16 = 10;
/// Gap between the target and the level column.
const STATUS_GAP: u16 = 2;
/// "  Lv 99 ●●●●●●●": the gap, the level padded to its widest, a space, the pips.
const STATUS_WIDTH: u16 = STATUS_GAP + LEVEL_WIDTH + 1 + PIPS;
/// One pip per hypertrophy week toward the next level.
const PIPS: u16 = 7;
const _: () = assert!(WEEKS_PER_LEVEL == 7, "the status column has a pip per week");
/// "Lv 99", the widest level label.
const LEVEL_WIDTH: u16 = 5;

pub fn draw(frame: &mut Frame<'_>, area: Rect, app: &mut App, hits: &mut HitMap, theme: Theme) {
    let [week_bar, _, content] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(0),
    ])
    .areas(area);
    draw_week_bar(frame, week_bar, app, hits, theme);

    if area.width >= TWO_COLUMNS {
        let [left, _, right] = Layout::horizontal([
            Constraint::Fill(1),
            Constraint::Length(4),
            Constraint::Fill(1),
        ])
        .areas(content);
        let left_lines = category_lines(app, &[Category::Push, Category::Pull], left.width, theme);
        let right_lines =
            category_lines(app, &[Category::Legs, Category::Core], right.width, theme);
        let selected_line = [&left_lines, &right_lines]
            .into_iter()
            .find_map(|lines| lines.selected)
            .unwrap_or(0);
        let height = left_lines.lines.len().max(right_lines.lines.len());
        let scroll = scroll_to(app, selected_line, height, content.height);
        add_muscle_hits(hits, left, &left_lines.muscles, scroll);
        add_muscle_hits(hits, right, &right_lines.muscles, scroll);
        frame.render_widget(Paragraph::new(left_lines.lines).scroll((scroll, 0)), left);
        frame.render_widget(Paragraph::new(right_lines.lines).scroll((scroll, 0)), right);
        draw_body_below(frame, content, height, app, theme);
    } else {
        let lines = category_lines(app, &Category::ALL, content.width, theme);
        let height = lines.lines.len();
        let scroll = scroll_to(app, lines.selected.unwrap_or(0), height, content.height);
        add_muscle_hits(hits, content, &lines.muscles, scroll);
        frame.render_widget(Paragraph::new(lines.lines).scroll((scroll, 0)), content);
        draw_body_below(frame, content, height, app, theme);
    }
}

/// The body figures, in the rows the bars leave free after one blank row.
/// When the bars scroll there are none, and nothing is drawn.
fn draw_body_below(frame: &mut Frame<'_>, content: Rect, used: usize, app: &App, theme: Theme) {
    let used = u16::try_from(used).unwrap_or(u16::MAX).saturating_add(1);
    let Some(free) = content.height.checked_sub(used) else {
        return;
    };
    if free < body::MIN_ROWS {
        return;
    }
    let area = Rect {
        y: content.y + used,
        height: free,
        ..content
    };
    body::draw(frame, area, app, theme);
}

/// Makes each visible muscle row clickable across the column's width.
fn add_muscle_hits(hits: &mut HitMap, area: Rect, muscles: &[RowHit], scroll: u16) {
    for &RowHit {
        line,
        muscle,
        status,
    } in muscles
    {
        let Some(row) = line
            .checked_sub(usize::from(scroll))
            .and_then(|row| u16::try_from(row).ok())
            .filter(|&row| row < area.height)
        else {
            continue;
        };
        let row_area = Rect {
            y: area.y + row,
            height: 1,
            ..area
        };
        hits.add(row_area, MouseTarget::Muscle(muscle));
        // Added after the row, so the level column wins where they overlap.
        if let Some((offset, width)) = status {
            let level_area = Rect {
                x: area.x.saturating_add(offset),
                width,
                ..row_area
            }
            .intersection(row_area);
            hits.add(level_area, MouseTarget::Level(muscle));
        }
    }
}

/// "52 sets  ·  1/14 on target  ·  ~7/day to go", shortened until it fits
/// in `room` columns. The pace outranks the total, which outranks nothing.
fn week_summary(tally: Tally, pace: Option<Pace>, room: usize, theme: Theme) -> Line<'static> {
    let sep = || Span::styled("  ·  ", theme.dim());
    let total = [
        Span::styled(tally.total.to_string(), theme.bold()),
        Span::styled(" sets", theme.dim()),
    ];
    let on_target = [
        Span::styled(
            format!("{}/{}", tally.on_target, tally.tracked),
            theme.bold(),
        ),
        Span::styled(" on target", theme.dim()),
    ];
    let pace = pace.map(|pace| {
        let style = if pace.behind {
            theme.error()
        } else {
            theme.bold()
        };
        Span::styled(format!("~{}", pace.per_day), style)
    });

    let mut candidates: Vec<Vec<Span<'static>>> = Vec::new();
    if let Some(per_day) = &pace {
        for label in ["/day to go", "/day"] {
            let pace = [per_day.clone(), Span::styled(label, theme.dim())];
            candidates.push([&total[..], &[sep()], &on_target, &[sep()], &pace].concat());
        }
        let pace = [per_day.clone(), Span::styled("/day", theme.dim())];
        candidates.push([&on_target[..], &[sep()], &pace].concat());
    }
    candidates.push([&total[..], &[sep()], &on_target].concat());
    candidates.push(on_target.to_vec());

    let fallback = candidates.pop().unwrap_or_default();
    let spans = candidates
        .into_iter()
        .find(|spans| Line::from(spans.clone()).width() + SUMMARY_GAP <= room)
        .unwrap_or(fallback);
    Line::from(spans)
}

/// Keeps the selected line visible, remembering the offset between frames.
fn scroll_to(app: &mut App, selected: usize, total: usize, height: u16) -> u16 {
    let height = usize::from(height).max(1);
    let max_scroll = total.saturating_sub(height);
    let mut scroll = app.home_scroll.min(max_scroll);
    // The category header sits one line above its first muscle; keep it in view too.
    let top = selected.saturating_sub(1);
    if top < scroll {
        scroll = top;
    } else if selected >= scroll + height {
        scroll = selected + 1 - height;
    }
    app.home_scroll = scroll;
    u16::try_from(scroll).unwrap_or(u16::MAX)
}

fn draw_week_bar(frame: &mut Frame<'_>, area: Rect, app: &App, hits: &mut HitMap, theme: Theme) {
    let week = app.week;
    let current = app.current_week();
    let can_go_back = week > app.earliest_week();
    let can_go_forward = week < current;
    let arrow = |shown: bool, glyph: &'static str| {
        if shown {
            Span::styled(glyph, theme.key())
        } else {
            Span::styled(glyph, theme.dim())
        }
    };

    let mut spans = vec![
        arrow(can_go_back, "‹ "),
        Span::styled(format!("Week {}", week.number()), theme.bold()),
        Span::styled(format!("  {}", week.range_label()), theme.text()),
        arrow(can_go_forward, " ›"),
        Span::raw("   "),
    ];
    if week == current {
        spans.push(Span::styled("this week", theme.success()));
    } else {
        spans.push(Span::styled("t ", theme.key()));
        spans.push(Span::styled("back to this week", theme.dim()));
    }

    let tally = app.tracker.tally(week, Muscle::ALL);
    let pace = app.tracker.pace(week, app.today());
    let left_width = u16::try_from(Line::from(spans.clone()).width()).unwrap_or(u16::MAX);
    let room = usize::from(area.width.saturating_sub(left_width));
    let summary = week_summary(tally, pace, room, theme).right_aligned();
    let summary_width = u16::try_from(summary.width()).unwrap_or(u16::MAX);

    let [left, right] =
        Layout::horizontal([Constraint::Min(0), Constraint::Length(summary_width)]).areas(area);
    let areas = span_areas(left, &spans);
    let key = |code| MouseTarget::Key(KeyEvent::from(code));
    hits.add(areas[0], key(KeyCode::Left));
    hits.add(areas[3], key(KeyCode::Right));
    if week != current {
        hits.add(areas[5].union(areas[6]), key(KeyCode::Char('t')));
    }
    frame.render_widget(Line::from(spans), left);
    frame.render_widget(summary, right);
}

struct CategoryLines {
    lines: Vec<Line<'static>>,
    /// Index of the selected muscle's line, if it is in these categories.
    selected: Option<usize>,
    /// Where each muscle's row sits.
    muscles: Vec<RowHit>,
}

/// Where a muscle's row and its clickable level column sit.
#[derive(Debug, Clone, Copy)]
struct RowHit {
    line: usize,
    muscle: Muscle,
    /// The level column's `(x offset, width)` within the row, if tracked.
    status: Option<(u16, u16)>,
}

fn category_lines(app: &App, categories: &[Category], width: u16, theme: Theme) -> CategoryLines {
    let target = app.target();
    let mut lines = Vec::new();
    let mut selected = None;
    let mut rows = Vec::new();
    for (index, &category) in categories.iter().enumerate() {
        if index > 0 {
            lines.push(Line::raw(""));
        }
        let tally = app.tracker.tally(app.week, category.muscles());
        lines.push(category_header(category, tally, theme));
        for muscle in category.muscles() {
            let row = if muscle == app.selected {
                selected = Some(lines.len());
                Row::Selected
            } else {
                Row::Plain
            };
            let growth = app.growth(muscle);
            let bar = Bar {
                standing: app.tracker.standing(app.week, muscle),
                sets: app.tracker.log.sets(app.week, muscle),
                fill: app.bar_fill(muscle),
                pulse: app.is_pulsing(muscle),
                level: growth.level(),
                progress: growth.progress(),
            };
            let (line, status) = muscle_row(muscle, bar, target, row, width, theme);
            rows.push(RowHit {
                line: lines.len(),
                muscle,
                status,
            });
            lines.push(line);
        }
    }
    CategoryLines {
        lines,
        selected,
        muscles: rows,
    }
}

fn category_header(category: Category, tally: Tally, theme: Theme) -> Line<'static> {
    let Tally {
        total,
        on_target,
        tracked,
        ..
    } = tally;
    let summary = if tracked == 0 {
        format!("  {total} sets  ·  untracked")
    } else {
        format!("  {total} sets  ·  {on_target}/{tracked} on target")
    };
    Line::from(vec![
        Span::styled(category.name().to_uppercase(), theme.category(category)),
        Span::styled(summary, theme.dim()),
    ])
}

/// A muscle's sets, and how far its bar is drawn while it moves to them.
#[derive(Debug, Clone, Copy)]
struct Bar {
    standing: Standing,
    sets: Sets,
    fill: Fill,
    pulse: bool,
    /// Growth level and hypertrophy weeks toward the next.
    level: u32,
    progress: u32,
}

fn muscle_row(
    muscle: Muscle,
    Bar {
        standing,
        sets,
        fill,
        pulse,
        level,
        progress,
    }: Bar,
    target: Target,
    row: Row,
    width: u16,
    theme: Theme,
) -> (Line<'static>, Option<(u16, u16)>) {
    let fixed = MARKER_WIDTH + u16::try_from(NAME_WIDTH).unwrap_or(14) + COUNT_WIDTH + STATUS_WIDTH;
    let bar_room = width.saturating_sub(fixed + 1);
    let tracked = standing.is_tracked();

    let name_style = if tracked || row == Row::Selected {
        row.style(theme)
    } else {
        theme.dim()
    };
    let mut spans = vec![
        Span::styled(row.marker(), theme.selected()),
        Span::styled(fit(muscle.name(), NAME_WIDTH), name_style),
    ];
    if bar_room >= set_bar_width(target, 0) {
        let level = ProgressLevel::of(sets, target);
        let bar = fill_bar(fill, level, target, bar_room, theme);
        if tracked {
            spans.extend(bar);
        } else {
            // Keep the counts aligned with the rows that have a bar.
            let blank = bar.iter().map(Span::width).sum();
            spans.push(Span::raw(" ".repeat(blank)));
        }
    }
    let count_style = if sets.is_zero() {
        theme.dim()
    } else {
        theme.bold()
    };
    spans.push(Span::styled(format!(" {sets:>4}"), count_style));
    if !tracked {
        spans.push(Span::styled(
            format!("{:width$} untracked", "", width = TARGET_COLUMN_WIDTH),
            theme.dim(),
        ));
        return (Line::from(spans), None);
    }
    spans.push(Span::styled(
        format!(" / {target:<TARGET_PAD$}"),
        theme.dim(),
    ));
    let offset = u16::try_from(Line::from(spans.clone()).width()).unwrap_or(u16::MAX);
    spans.push(Span::raw(" ".repeat(usize::from(STATUS_GAP))));
    let pulse = pulse.then(|| theme.pulse());
    spans.extend(level_spans(level, progress, pulse, theme));
    // The column starts after its leading gap.
    (
        Line::from(spans),
        Some((offset.saturating_add(STATUS_GAP), STATUS_WIDTH - STATUS_GAP)),
    )
}

/// "Lv 3 ●●○○○○○": the level, then a pip per hypertrophy week toward the next.
///
/// A `pulse` style, while the row flashes, overrides all three.
fn level_spans(
    level: u32,
    progress: u32,
    pulse: Option<Style>,
    theme: Theme,
) -> Vec<Span<'static>> {
    let (label, filled, rest) = match pulse {
        Some(style) => (style, style, style),
        None => (theme.bold(), theme.success(), theme.dim()),
    };
    let name = format!("Lv {level}");
    let pad = usize::from(LEVEL_WIDTH).saturating_sub(name.chars().count());
    let pips = usize::from(PIPS);
    let done = usize::try_from(progress).map_or(pips, |done| done.min(pips));
    let todo = pips - done;
    vec![
        Span::styled(name, label),
        Span::raw(" ".repeat(pad + 1)),
        Span::styled("●".repeat(done), filled),
        Span::styled("○".repeat(todo), rest),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(level: u32) -> String {
        level_spans(level, 3, None, Theme::MONO)
            .iter()
            .map(|span| span.content.as_ref())
            .collect()
    }

    #[test]
    fn pips_start_in_the_same_column_whatever_the_level_digits() {
        let column = |level| text(level).chars().position(|c| matches!(c, '●' | '○'));
        assert_eq!(column(1), column(10));
        assert_eq!(column(10), column(99));
        assert_eq!(
            text(99),
            "Lv 99 ●●●○○○○",
            "one space minimum before the pips"
        );
    }
}
