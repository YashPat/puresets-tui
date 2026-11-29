//! Front and back body figures under the Home bars, each muscle coloured like
//! its bar.

use std::{cell::RefCell, collections::HashMap, rc::Rc};

use ratatui::{Frame, layout::Rect, style::Style, text::Line};

use super::{
    body_data::{BACK, FRONT, Region},
    theme::Theme,
};
use crate::{
    app::App,
    domain::{Muscle, ProgressLevel, Sets, Standing, Target},
};

/// Fewest rows (label row included) the figures are drawn in; below this
/// they are left out.
pub const MIN_ROWS: u16 = 12;

/// Columns between the front and back figures.
const GAP: u16 = 6;

/// `Cell::region` for silhouette fill: body tone between and around muscles.
pub const BODY: usize = usize::MAX;

/// How far past each region's edge the neutral silhouette reaches, in viewBox
/// units. Closes the thin gaps between the source polygons so muscles read
/// as shapes on a solid body instead of hatched stripes.
const SILHOUETTE: f64 = 1.2;

/// Sub-samples per dot along each axis.
const SUPERSAMPLE: u32 = 2;

/// Braille dot bits, by (column, row) within a 2×4 cell.
const DOTS: [(usize, usize, u8); 8] = [
    (0, 0, 0x01),
    (0, 1, 0x02),
    (0, 2, 0x04),
    (1, 0, 0x08),
    (1, 1, 0x10),
    (1, 2, 0x20),
    (0, 3, 0x40),
    (1, 3, 0x80),
];

/// Draws the front and back figures side by side, as large as `area` allows,
/// with a label row above. Draws nothing when they don't fit at
/// [`MIN_ROWS`].
pub fn draw(frame: &mut Frame<'_>, area: Rect, app: &App, theme: Theme) {
    let Some(placed) = place(area) else {
        return;
    };
    for (label, rect) in [("FRONT", placed.front), ("BACK", placed.back)] {
        let label_area = Rect::new(rect.x, area.y, rect.width, 1);
        frame.render_widget(Line::styled(label, theme.dim()).centered(), label_area);
    }
    for (view, rect) in [(View::Front, placed.front), (View::Back, placed.back)] {
        let figure = cached(view, placed.rows);
        let styles: Vec<Style> = view
            .regions()
            .iter()
            .map(|region| {
                let Some(muscle) = region.muscle else {
                    return theme.track();
                };
                let sets = app.tracker.log.sets(app.week, muscle);
                let standing = app.tracker.standing(app.week, muscle);
                muscle_style(Some(muscle), sets, standing, app.target(), theme)
            })
            .collect();
        let buf = frame.buffer_mut();
        for y in 0..figure.height {
            for x in 0..figure.width {
                let Some(cell) = figure.cell(x, y) else {
                    continue;
                };
                let style = styles.get(cell.region).copied().unwrap_or(theme.track());
                buf[(rect.x + x, rect.y + y)]
                    .set_char(cell.glyph)
                    .set_style(style);
            }
        }
    }
}

/// Where the two figures go inside an area.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Placement {
    /// Figure height in cells, below the label row.
    rows: u16,
    front: Rect,
    back: Rect,
}

/// The tallest figures that fit `area` below one label row, centred
/// horizontally, or `None` if even [`MIN_ROWS`] doesn't fit.
fn place(area: Rect) -> Option<Placement> {
    let widths = |rows| (cell_width(FRONT, rows), cell_width(BACK, rows));
    let rows = (MIN_ROWS - 1..area.height).rev().find(|&rows| {
        let (front, back) = widths(rows);
        front + back + GAP <= area.width
    })?;
    let (front_w, back_w) = widths(rows);
    let x = area.x + (area.width - (front_w + back_w + GAP)) / 2;
    let y = area.y + 1;
    Some(Placement {
        rows,
        front: Rect::new(x, y, front_w, rows),
        back: Rect::new(x + front_w + GAP, y, back_w, rows),
    })
}

/// The bar's colour: progress level when tracked and trained, dim for an
/// untouched or untracked muscle (`standing` says which), track tone for the
/// rest of the body.
fn muscle_style(
    muscle: Option<Muscle>,
    sets: Sets,
    standing: Standing,
    target: Target,
    theme: Theme,
) -> Style {
    if muscle.is_none() {
        return theme.track();
    }
    if sets.is_zero() || !standing.is_tracked() {
        return theme.dim();
    }
    theme.level(ProgressLevel::of(sets, target))
}

/// Which body figure.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum View {
    Front,
    Back,
}

impl View {
    pub fn regions(self) -> &'static [Region] {
        match self {
            Self::Front => FRONT,
            Self::Back => BACK,
        }
    }
}

/// One braille cell of a figure, lit only with the dots of one region.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Cell {
    pub glyph: char,
    /// Index into the regions the figure came from, or [`BODY`].
    pub region: usize,
}

/// A figure rasterized to `width × height` braille cells.
#[derive(Debug)]
pub struct Figure {
    pub width: u16,
    pub height: u16,
    cells: Vec<Option<Cell>>,
}

impl Figure {
    /// The cell at (`x`, `y`), or `None` if it is blank or out of range.
    pub fn cell(&self, x: u16, y: u16) -> Option<Cell> {
        if x >= self.width || y >= self.height {
            return None;
        }
        self.cells[usize::from(y) * usize::from(self.width) + usize::from(x)]
    }
}

/// The figure for `view` at `rows` tall, rasterized once per size.
pub fn cached(view: View, rows: u16) -> Rc<Figure> {
    thread_local! {
        static CACHE: RefCell<HashMap<(View, u16), Rc<Figure>>> = RefCell::new(HashMap::new());
    }
    CACHE.with_borrow_mut(|cache| {
        Rc::clone(
            cache
                .entry((view, rows))
                .or_insert_with(|| Rc::new(rasterize(view.regions(), rows))),
        )
    })
}

/// Axis-aligned bounds in viewBox units.
#[derive(Clone, Copy, Debug)]
struct Bounds {
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
}

impl Bounds {
    fn of(points: impl IntoIterator<Item = (f32, f32)>) -> Self {
        let mut b = Self {
            x0: f64::MAX,
            y0: f64::MAX,
            x1: f64::MIN,
            y1: f64::MIN,
        };
        for (x, y) in points {
            let (x, y) = (f64::from(x), f64::from(y));
            b.x0 = b.x0.min(x);
            b.y0 = b.y0.min(y);
            b.x1 = b.x1.max(x);
            b.y1 = b.y1.max(y);
        }
        b
    }

    fn figure(regions: &[Region]) -> Self {
        Self::of(regions.iter().flat_map(|r| r.points.iter().copied())).grow(SILHOUETTE)
    }

    fn grow(self, by: f64) -> Self {
        Self {
            x0: self.x0 - by,
            y0: self.y0 - by,
            x1: self.x1 + by,
            y1: self.y1 + by,
        }
    }

    fn contains(self, x: f64, y: f64) -> bool {
        (self.x0..=self.x1).contains(&x) && (self.y0..=self.y1).contains(&y)
    }
}

/// Rounds a small, non-negative size up to whole cells or dots.
#[expect(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "clamped to 0..=u16::MAX first, so the cast is exact after ceil"
)]
fn ceil_u16(v: f64) -> u16 {
    v.ceil().clamp(0.0, f64::from(u16::MAX)) as u16
}

/// Viewbox units per braille dot when the figure is `rows` cells tall.
fn scale(b: Bounds, rows: u16) -> f64 {
    (b.y1 - b.y0) / (f64::from(rows) * 4.0)
}

/// Cells wide a figure is when drawn `rows` tall (braille dots are square:
/// two per cell across, four down).
pub fn cell_width(regions: &[Region], rows: u16) -> u16 {
    let b = Bounds::figure(regions);
    let dots = (b.x1 - b.x0) / scale(b, rows);
    ceil_u16(dots / 2.0)
}

/// Rasterizes `regions` to braille cells, `rows` tall.
pub fn rasterize(regions: &[Region], rows: u16) -> Figure {
    let width = cell_width(regions, rows);
    let w = usize::from(width) * 2;
    let labels = label_dots(regions, rows, width);
    let mut cells = Vec::with_capacity(usize::from(width) * usize::from(rows));
    for cy in 0..usize::from(rows) {
        for cx in 0..usize::from(width) {
            let dots = DOTS.map(|(dx, dy, bit)| (labels[(cy * 4 + dy) * w + cx * 2 + dx], bit));
            cells.push(reduce(regions, &dots));
        }
    }
    Figure {
        width,
        height: rows,
        cells,
    }
}

/// Picks one colour group for a cell (a muscle, or the body) and lights only
/// the dots in that group, so no dot takes a neighbour's colour and parts
/// that share a colour join up without a seam.
fn reduce(regions: &[Region], dots: &[(Option<usize>, u8); 8]) -> Option<Cell> {
    let group = |label: usize| regions.get(label).and_then(|r| r.muscle);
    let winner = dots
        .iter()
        .filter_map(|&(label, _)| label)
        .max_by_key(|&label| {
            let count = dots
                .iter()
                .filter(|&&(l, _)| l.is_some_and(|l| group(l) == group(label)))
                .count();
            (count, group(label).is_some(), std::cmp::Reverse(label))
        })?;
    let bits = dots
        .iter()
        .filter(|&&(label, _)| label.is_some_and(|l| group(l) == group(winner)))
        .fold(0u8, |bits, &(_, bit)| bits | bit);
    let glyph = char::from_u32(0x2800 + u32::from(bits)).expect("braille block is valid");
    let region = if group(winner).is_some() {
        winner
    } else {
        BODY
    };
    Some(Cell { glyph, region })
}

/// Tie-break order: a muscle beats a neutral part, which beats the silhouette.
fn rank(regions: &[Region], label: usize) -> u8 {
    match regions.get(label) {
        Some(Region {
            muscle: Some(_), ..
        }) => 2,
        Some(_) => 1,
        None => 0,
    }
}

/// Each dot's label, row-major, `width * 2` dots wide and `rows * 4` tall:
/// the majority of its sub-samples, with one-dot holes in the silhouette
/// closed.
fn label_dots(regions: &[Region], rows: u16, width: u16) -> Vec<Option<usize>> {
    let bounds = Bounds::figure(regions);
    let scale = scale(bounds, rows);
    let (w, h) = (u32::from(width) * 2, u32::from(rows) * 4);
    let ox = bounds.x0 - (f64::from(w) * scale - (bounds.x1 - bounds.x0)) / 2.0;
    let boxes: Vec<Bounds> = regions
        .iter()
        .map(|r| Bounds::of(r.points.iter().copied()))
        .collect();
    let step = |i: u32| (f64::from(i) + 0.5) / f64::from(SUPERSAMPLE);

    let mut labels = Vec::with_capacity(usize::from(width) * 2 * usize::from(rows) * 4);
    for py in 0..h {
        for px in 0..w {
            let mut samples = Vec::with_capacity(4);
            for sy in 0..SUPERSAMPLE {
                for sx in 0..SUPERSAMPLE {
                    let x = ox + (f64::from(px) + step(sx)) * scale;
                    let y = bounds.y0 + (f64::from(py) + step(sy)) * scale;
                    samples.push(sample(regions, &boxes, x, y));
                }
            }
            labels.push(majority(regions, &samples));
        }
    }
    close_pinholes(&mut labels, usize::from(width) * 2);
    labels
}

/// The label at one point: the first region containing it, else [`BODY`]
/// within [`SILHOUETTE`] of a region's edge, else nothing.
fn sample(regions: &[Region], boxes: &[Bounds], x: f64, y: f64) -> Option<usize> {
    let pairs = || regions.iter().zip(boxes);
    pairs()
        .position(|(r, bb)| bb.contains(x, y) && inside(x, y, r.points))
        .or_else(|| {
            pairs()
                .any(|(r, bb)| bb.grow(SILHOUETTE).contains(x, y) && near_edge(x, y, r.points))
                .then_some(BODY)
        })
}

/// The most common label; ties go to a label over nothing, then by [`rank`].
fn majority(regions: &[Region], samples: &[Option<usize>]) -> Option<usize> {
    let empty = samples.iter().filter(|s| s.is_none()).count();
    let best = samples.iter().filter_map(|&s| s).max_by_key(|&label| {
        let count = samples.iter().filter(|&&s| s == Some(label)).count();
        (count, rank(regions, label), std::cmp::Reverse(label))
    })?;
    let count = samples.iter().filter(|&&s| s == Some(best)).count();
    (count >= empty).then_some(best)
}

/// Fills an empty dot whose four neighbours are all filled with [`BODY`].
fn close_pinholes(labels: &mut [Option<usize>], w: usize) {
    let h = labels.len() / w;
    let holes: Vec<usize> = (1..h.saturating_sub(1))
        .flat_map(|y| (1..w.saturating_sub(1)).map(move |x| y * w + x))
        .filter(|&i| {
            labels[i].is_none()
                && [i - w, i + w, i - 1, i + 1]
                    .iter()
                    .all(|&n| labels[n].is_some())
        })
        .collect();
    for i in holes {
        labels[i] = Some(BODY);
    }
}

/// Even-odd point-in-polygon test.
fn inside(x: f64, y: f64, poly: &[(f32, f32)]) -> bool {
    let mut hit = false;
    for (a, b) in edges(poly) {
        let ((xi, yi), (xj, yj)) = (a, b);
        if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
            hit = !hit;
        }
    }
    hit
}

/// Whether (`x`, `y`) is within [`SILHOUETTE`] of any edge of `poly`.
fn near_edge(x: f64, y: f64, poly: &[(f32, f32)]) -> bool {
    edges(poly).any(|((ax, ay), (bx, by))| {
        let (dx, dy) = (bx - ax, by - ay);
        let len2 = dx * dx + dy * dy;
        let t = if len2 == 0.0 {
            0.0
        } else {
            (((x - ax) * dx + (y - ay) * dy) / len2).clamp(0.0, 1.0)
        };
        let (ex, ey) = (ax + t * dx - x, ay + t * dy - y);
        ex * ex + ey * ey <= SILHOUETTE * SILHOUETTE
    })
}

/// The polygon's edges in f64, closing back to the first point.
fn edges(poly: &[(f32, f32)]) -> impl Iterator<Item = ((f64, f64), (f64, f64))> + '_ {
    let point = |&(x, y): &(f32, f32)| (f64::from(x), f64::from(y));
    poly.iter()
        .map(point)
        .zip(poly.iter().cycle().skip(1).map(point))
}

#[cfg(test)]
fn dot_labels(regions: &[Region], rows: u16) -> Vec<Vec<Option<usize>>> {
    let width = cell_width(regions, rows);
    label_dots(regions, rows, width)
        .chunks(usize::from(width) * 2)
        .map(<[_]>::to_vec)
        .collect()
}

#[cfg(test)]
mod tests {
    use ratatui::{Terminal, backend::TestBackend, buffer::Buffer};

    use ratatui::crossterm::event::{KeyCode, KeyEvent};

    use super::*;
    use crate::{
        domain::ThemeChoice,
        ui::{ColorSupport, snapshot_tests::seeded_app},
    };

    /// A full-colour theme, so dim, track and each level differ by colour.
    fn rgb() -> Theme {
        Theme::new(ColorSupport::TrueColor, ThemeChoice::Dark, None)
    }

    fn render(app: &App, area: Rect) -> Buffer {
        let mut terminal = Terminal::new(TestBackend::new(area.width, area.height))
            .expect("test backend never fails");
        terminal
            .draw(|frame| draw(frame, area, app, rgb()))
            .expect("drawing to a test backend never fails");
        terminal.backend().buffer().clone()
    }

    #[test]
    fn style_matches_bar() {
        let theme = rgb();
        let target = Target::new(10).expect("10 is a valid target");
        let style = |muscle, sets, standing| {
            muscle_style(muscle, Sets::whole(sets), standing, target, theme)
        };
        let tracked = Standing::OnTarget;
        assert_eq!(style(None, 8, tracked), theme.track());
        assert_eq!(style(Some(Muscle::Chest), 0, tracked), theme.dim());
        assert_eq!(
            style(Some(Muscle::Chest), 8, Standing::Untracked),
            theme.dim()
        );
        assert_eq!(
            style(Some(Muscle::Chest), 8, tracked),
            theme.level(ProgressLevel::Good)
        );
        assert_eq!(
            style(Some(Muscle::Chest), 14, tracked),
            theme.level(ProgressLevel::Overkill)
        );
    }

    #[test]
    fn tiny_area_draws_nothing() {
        let app = seeded_app();
        for area in [
            Rect::new(0, 0, 20, 12),
            Rect::new(0, 0, 120, 11),
            Rect::new(0, 0, 0, 0),
        ] {
            let buffer = render(&app, area);
            assert!(
                buffer.content.iter().all(|c| c.symbol() == " "),
                "{area:?} drew something"
            );
        }
    }

    #[test]
    fn untracked_muscle_is_dim() {
        let mut app = seeded_app();
        app.tracker
            .tracked
            .toggle(Muscle::Chest)
            .expect("others stay tracked");
        let area = Rect::new(0, 0, 120, 18);
        let buffer = render(&app, area);
        let (x, y) = chest_cell(area);
        assert_eq!(buffer[(x, y)].style().fg, rgb().dim().fg);
    }

    #[test]
    fn past_week_uses_shown_week() {
        let mut app = seeded_app();
        let area = Rect::new(0, 0, 120, 18);
        let (x, y) = chest_cell(area);
        let now = render(&app, area)[(x, y)].style();
        let level = |app: &App| {
            ProgressLevel::of(app.tracker.log.sets(app.week, Muscle::Chest), app.target())
        };
        let this_week = level(&app);
        while level(&app) == this_week {
            app.handle_key(KeyEvent::from(KeyCode::Char('h')));
        }
        let then = render(&app, area)[(x, y)].style();
        assert_ne!(now.fg, then.fg, "chest colour should follow the shown week");
        assert_eq!(then.fg, rgb().level(level(&app)).fg);
    }

    #[test]
    fn figures_fit_and_centre() {
        let app = seeded_app();
        let area = Rect::new(0, 0, 120, 18);
        let buffer = render(&app, area);
        let row0: String = (0..area.width).map(|x| buffer[(x, 0)].symbol()).collect();
        assert!(
            row0.contains("FRONT") && row0.contains("BACK"),
            "labels on row 0: {row0:?}"
        );
        let placed = place(area).expect("120x18 fits both figures");
        assert_eq!(placed.rows, 17);
        let left = placed.front.x - area.x;
        let right = area.right() - placed.back.right();
        assert!(left.abs_diff(right) <= 1, "centred: {left} vs {right}");
        let lit = |x, y| {
            buffer[(x, y)]
                .symbol()
                .chars()
                .next()
                .is_some_and(|c| ('\u{2801}'..='\u{28ff}').contains(&c))
        };
        assert!(
            (0..area.width).any(|x| (1..area.height).any(|y| lit(x, y))),
            "figures drawn"
        );
    }

    /// A cell of the front figure painted for Chest.
    fn chest_cell(area: Rect) -> (u16, u16) {
        let placed = place(area).expect("area fits both figures");
        let figure = cached(View::Front, placed.rows);
        for y in 0..figure.height {
            for x in 0..figure.width {
                if let Some(cell) = figure.cell(x, y)
                    && FRONT
                        .get(cell.region)
                        .is_some_and(|r| r.muscle == Some(Muscle::Chest))
                {
                    return (placed.front.x + x, placed.front.y + y);
                }
            }
        }
        panic!("no chest cell");
    }

    const DOT_BITS: [(usize, usize, u32); 8] = [
        (0, 0, 0x01),
        (0, 1, 0x02),
        (0, 2, 0x04),
        (1, 0, 0x08),
        (1, 1, 0x10),
        (1, 2, 0x20),
        (0, 3, 0x40),
        (1, 3, 0x80),
    ];

    #[test]
    fn no_colour_bleed() {
        for regions in [FRONT, BACK] {
            for rows in [12, 18, 34] {
                let dots = dot_labels(regions, rows);
                let figure = rasterize(regions, rows);
                for cy in 0..figure.height {
                    for cx in 0..figure.width {
                        let Some(cell) = figure.cell(cx, cy) else {
                            continue;
                        };
                        let bits = u32::from(cell.glyph) - 0x2800;
                        for (dx, dy, bit) in DOT_BITS {
                            if bits & bit != 0 {
                                let label =
                                    dots[usize::from(cy) * 4 + dy][usize::from(cx) * 2 + dx];
                                assert_eq!(
                                    label.map(|l| group(regions, l)),
                                    Some(group(regions, cell.region)),
                                    "rows {rows}, cell ({cx},{cy}) dot ({dx},{dy})"
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    /// What a dot or cell is coloured as: its muscle, or `None` for the body.
    fn group(regions: &[Region], label: usize) -> Option<Muscle> {
        regions.get(label).and_then(|r| r.muscle)
    }

    /// Dots drawn in the same colour as their cell are all lit, so parts that
    /// share a colour (left and right chest, head and silhouette) join up.
    #[test]
    fn same_colour_dots_join_up() {
        for regions in [FRONT, BACK] {
            for rows in [12, 18, 34] {
                let dots = dot_labels(regions, rows);
                let figure = rasterize(regions, rows);
                for cy in 0..figure.height {
                    for cx in 0..figure.width {
                        let Some(cell) = figure.cell(cx, cy) else {
                            continue;
                        };
                        let bits = u32::from(cell.glyph) - 0x2800;
                        for (dx, dy, bit) in DOT_BITS {
                            let label = dots[usize::from(cy) * 4 + dy][usize::from(cx) * 2 + dx];
                            if label
                                .is_some_and(|l| group(regions, l) == group(regions, cell.region))
                            {
                                assert_ne!(
                                    bits & bit,
                                    0,
                                    "rows {rows}, cell ({cx},{cy}) dot ({dx},{dy}) unlit"
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn silhouette_has_no_pinholes() {
        for regions in [FRONT, BACK] {
            let dots = dot_labels(regions, 18);
            for y in 1..dots.len() - 1 {
                for x in 1..dots[y].len() - 1 {
                    let neighbours = [
                        dots[y - 1][x],
                        dots[y + 1][x],
                        dots[y][x - 1],
                        dots[y][x + 1],
                    ];
                    assert!(
                        dots[y][x].is_some() || neighbours.iter().any(Option::is_none),
                        "pinhole at dot ({x},{y})"
                    );
                }
            }
        }
    }

    #[test]
    fn width_follows_height() {
        assert!(cell_width(FRONT, 34) > cell_width(FRONT, 18));
        assert_eq!(rasterize(FRONT, 18).width, cell_width(FRONT, 18));
        assert_eq!(rasterize(FRONT, 18).height, 18);
    }

    #[test]
    fn cache_tracks_size() {
        assert_eq!(cached(View::Front, 18).height, 18);
        assert_eq!(cached(View::Front, 24).height, 24);
        assert_eq!(cached(View::Front, 18).height, 18);
        assert_eq!(cached(View::Back, 18).width, cell_width(BACK, 18));
    }

    #[test]
    fn head_is_body_coloured() {
        let figure = rasterize(BACK, 18);
        for cy in 0..2 {
            for cx in 0..figure.width {
                let Some(cell) = figure.cell(cx, cy) else {
                    continue;
                };
                assert!(
                    cell.region == BODY || BACK[cell.region].muscle.is_none(),
                    "cell ({cx},{cy}) painted with {:?}",
                    BACK[cell.region].muscle
                );
            }
        }
    }

    #[test]
    #[ignore = "prints each cell's region as a letter, for eyeballing the shapes"]
    fn preview_regions() {
        for view in [View::Front, View::Back] {
            let f = rasterize(view.regions(), 18);
            for y in 0..f.height {
                let line: String = (0..f.width)
                    .map(|x| match f.cell(x, y) {
                        None => ' ',
                        Some(c) if c.region == BODY => '.',
                        Some(c) => match view.regions()[c.region].muscle {
                            None => '#',
                            Some(m) => char::from(
                                b'a' + u8::try_from(
                                    Muscle::ALL.iter().position(|&a| a == m).unwrap_or(0),
                                )
                                .unwrap_or(0),
                            ),
                        },
                    })
                    .collect();
                println!("{line}");
            }
        }
    }
}
