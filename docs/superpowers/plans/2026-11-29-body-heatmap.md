# Body Heatmap Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Draw front and back braille body figures under the Home bars, each muscle coloured like its bar, with no colour bleed and solid-looking muscles.

**Architecture:** Polygon data (`body_data.rs`) → a pure rasterizer that turns a figure into a grid of braille cells, each tagged with one region (`body.rs`, testable without a terminal) → a thin `draw` that maps regions to theme styles and is called by `home::draw` with the rows the bars leave free. The raster is cached per size.

**Tech Stack:** Rust 2024, ratatui 0.30 (`Frame::buffer_mut`), insta snapshots.

**Spec:** `docs/superpowers/specs/2026-11-29-body-heatmap-design.md` (read it first; it explains what the spike got wrong).

**Reference code:** local branch `spike/body-below` has a working but rough version: `src/ui/body.rs`, `src/ui/body_data.rs` and the `draw_body_below` hook in `src/ui/home.rs`. Reuse its data and maths; don't copy its blanket `#[expect]` of cast lints, majority-vote colouring or lack of caching.

## Global Constraints

- Work on a branch (`feat/body-heatmap`), never directly on `main`. Load the `rust-best-practices` skill before writing Rust and `tui-design` for layout calls.
- `cargo fmt`, `cargo clippy --all-targets -- -D warnings` (pedantic is on) and `cargo test` must pass. After pushing, watch CI (`gh run watch <id> --exit-status`) until green.
- Never run against the live data file (`~/Library/Application Support/puresets/data.json`) and never run `cargo install`. For manual checks use `cargo run` (dev data) or `PURESETS_DATA=<scratch copy>`.
- No data-format change; `FORMAT_VERSION` untouched.
- Attribution: polygon data is from `react-body-highlighter`, MIT, © 2020 GV79. Keep the header notice and ship the MIT text.
- Colours: muscle with sets and tracked → `theme.level(ProgressLevel::of(sets, target))`; zero sets or untracked → `theme.dim()`; non-muscle body → `theme.track()`.
- Shown only when free rows ≥ `MIN_ROWS = 12`; 80×24 output must not change.
- Use `cargo` from rustup (`~/.cargo/bin/cargo`). Homebrew's cargo ignores the repo's toolchain pin and fails on the `convert_case` dependency.

## Review Focus

1. **Tiny or odd-sized areas** (resize to 30×12 free, width too narrow for two figures): `draw` must draw nothing and never panic or index out of bounds. Test in Task 3.
2. **Untracked muscle that has sets logged:** must render dim like its row, not coloured. Test in Task 3.
3. **Viewing a past week (`h`):** the figure must use `app.week`, not the current week. Test in Task 3.
4. **Single-column Home (width < 110, e.g. 100×50):** the figures go below the taller single column without overlapping it. Test in Task 4.
5. **Resizing back and forth:** the cache must return the raster for the current size, not the first size seen. Test in Task 2.

---

### Task 1: Body polygon data with lateral delts

**Files:**
- Create: `src/ui/body_data.rs` (start from `git show spike/body-below:src/ui/body_data.rs`)
- Create: `THIRD_PARTY.md` (MIT text from the package, `© 2020 GV79`, what it's used for)
- Modify: `src/ui/mod.rs` (add `mod body_data;`)

**Interfaces:**
- Produces:
  - `pub struct Region { pub muscle: Option<Muscle>, pub points: &'static [(f32, f32)] }` (derive `Debug`)
  - `pub const FRONT: &[Region]`, `pub const BACK: &[Region]`, coordinates in the 100×200 viewBox, earlier regions win where they overlap

- [ ] **Step 1: Write failing tests** in a `#[cfg(test)] mod tests` in `body_data.rs`:
  - `every_muscle_is_drawn`: for each `m in Muscle::ALL`, `FRONT.iter().chain(BACK).any(|r| r.muscle == Some(m))`, with assert message naming `m`.
  - `polygons_are_valid`: every region has ≥ 3 points and every point is within `0.0..=100.0` × `0.0..=200.0`.
- [ ] **Step 2: Run** `cargo test body_data`. Expected: `every_muscle_is_drawn` FAILS for `LateralDelts`.
- [ ] **Step 3: Add lateral-delt regions.** In both `FRONT` and `BACK`, add a small polygon (4–6 points) capping the outer edge of each shoulder, placed before the deltoid regions so it wins the overlap. Use the outer ~⅓ of the existing `FRONT_DELTOIDS` / `BACK_DELTOIDS` polygons as the guide. Check by eye with the preview test from Task 3 or the spike's preview.
- [ ] **Step 4: Run** `cargo test body_data`. Expected: PASS.
- [ ] **Step 5: Commit** `Add body-map polygon data with lateral delts`.

### Task 2: Rasterizer (pure, cached)

**Files:**
- Create: `src/ui/body.rs` (geometry half; `draw` comes in Task 3)
- Modify: `src/ui/mod.rs` (add `mod body;`)

**Interfaces:**
- Consumes: `Region`, `FRONT`, `BACK` from Task 1.
- Produces:
  - `pub struct Figure { pub width: u16, pub height: u16, cells: Vec<Option<Cell>> }` with `pub fn cell(&self, x: u16, y: u16) -> Option<Cell>`
  - `#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub struct Cell { pub glyph: char, pub region: usize }`, where `region` indexes the `regions` slice it was rasterized from, or `BODY` for silhouette fill
  - `pub const BODY: usize = usize::MAX;`
  - `pub fn cell_width(regions: &[Region], rows: u16) -> u16`: cells wide at `rows` tall (braille dots are square: 2 per cell across, 4 down)
  - `pub fn rasterize(regions: &[Region], rows: u16) -> Figure`
  - `pub fn cached(view: View, rows: u16) -> Rc<Figure>` with `pub enum View { Front, Back }`: a `thread_local!` map keyed by `(View, rows)`

**Algorithm (decided; the spike shows the maths):**
1. Dot grid `cell_width*2 × rows*4`, figure bounds scaled to fit the height and centred horizontally. Each dot takes 2×2 sub-samples; its label is the majority of: first region containing the sample (point-in-polygon with a bounding-box precheck), else `BODY` if the sample is within `SILHOUETTE = 1.2` viewBox units of any region edge, else empty. Ties go to non-empty.
2. Cell reduction (the bleed fix): count labels over the cell's 8 dots. The winner is the label with the most dots; on a tie, a region whose `muscle.is_some()` beats a neutral region, which beats `BODY`, then the lower index. **Only the dots carrying the winning label are lit.** Glyph = `char::from_u32(0x2800 + bits)`.

- [ ] **Step 1: Write failing tests** in `body.rs`:
  - `no_colour_bleed`: build a test-only `fn dot_labels(regions, rows) -> Vec<Vec<Option<usize>>>` (the step-1 grid, exposed `#[cfg(test)]`). For `FRONT` and `BACK` at rows `12, 18, 34`, every lit dot of every cell has that cell's `region` label.
  - `silhouette_has_no_pinholes`: in the dot grid at rows 18, no empty dot has all 4 orthogonal neighbours non-empty.
  - `width_follows_height`: `cell_width(FRONT, 34) > cell_width(FRONT, 18)`, and `rasterize(FRONT, 18).width == cell_width(FRONT, 18)`.
  - `cache_tracks_size`: `cached(View::Front, 18).height == 18`, then `cached(View::Front, 24).height == 24`, then 18 again returns height 18.
  - `head_is_body_coloured`: take the top 2 rows of `rasterize(BACK, 18)`; every lit cell's region is neutral (`HEAD`, `muscle == None`) or `BODY`. This is the screenshot bug.
- [ ] **Step 2: Run** `cargo test ui::body`. Expected: FAIL (not defined).
- [ ] **Step 3: Implement** the interfaces above. Keep casts local with `#[expect(clippy::cast_…, reason = "…")]` on the smallest function that needs them.
- [ ] **Step 4: Run** `cargo test ui::body` and `cargo clippy --all-targets -- -D warnings`. Expected: PASS, no warnings.
- [ ] **Step 5: Commit** `Rasterize body figures to braille without colour bleed`.

### Task 3: Styles and `body::draw`

**Files:**
- Modify: `src/ui/body.rs`

**Interfaces:**
- Consumes: `cached`, `cell_width`, `Figure`, `Cell`, `BODY`, `View` (Task 2); `App`, `Theme`, `ProgressLevel`.
- Produces:
  - `pub const MIN_ROWS: u16 = 12;` (total rows including the label row)
  - `pub fn draw(frame: &mut Frame<'_>, area: Rect, app: &App, theme: Theme)`: draws nothing if `area.height < MIN_ROWS` or the two figures (gap `GAP = 6`) can't fit at `MIN_ROWS - 1` rows; otherwise a label row (`FRONT`, `BACK` centred over each figure, `theme.dim()`), then both figures at the largest height that fits `area`, centred horizontally
  - `fn muscle_style(muscle: Option<Muscle>, sets: Sets, tracked: bool, target: Target, theme: Theme) -> Style`

- [ ] **Step 1: Write failing tests** (render into a `TestBackend`, as `snapshot_tests::render` does; reuse `seeded_app()` by making it `pub(super)` if needed):
  - `style_matches_bar`: `None` → `theme.track()`; `Some(Chest)` with 0 sets → `theme.dim()`; with 8 of 10 sets, untracked → `theme.dim()`; with 8 of 10 sets, tracked → `theme.level(ProgressLevel::Good)`; with 14 of 10 sets → `theme.level(ProgressLevel::Overkill)`.
  - `tiny_area_draws_nothing`: `draw` into `Rect::new(0,0,30,12)` and `Rect::new(0,0,120,11)`; the buffer is all blank and nothing panics.
  - `past_week_uses_shown_week`: seeded app, record the style of a chest cell; press `h` until a week where Chest's level differs; the same cell's style changes.
  - `figures_fit_and_centre`: draw into 120×18; both labels are on row 0 and no lit cell is outside the area.
- [ ] **Step 2: Run** `cargo test ui::body`. Expected: FAIL.
- [ ] **Step 3: Implement** `draw` and `muscle_style`. Per cell: `figure.cell(x, y)` → region → `regions[region].muscle` (or `None` for `BODY`) → `muscle_style(...)` with `app.tracker.log.sets(app.week, m)`, `app.tracker.standing(app.week, m).is_tracked()`, `app.target()`. Write via `frame.buffer_mut()[(x, y)].set_char(..).set_style(..)`.
- [ ] **Step 4: Run** `cargo test ui::body` and clippy. Expected: PASS.
- [ ] **Step 5: Commit** `Colour body figures like the Home bars`.

### Task 4: Put the figures under the Home bars

**Files:**
- Modify: `src/ui/home.rs` (`draw`, new `fn draw_body_below`)
- Modify: `src/ui/snapshot_tests.rs` (new size case), `src/ui/snapshots/*` (updated via insta)

**Interfaces:**
- Consumes: `body::draw`, `body::MIN_ROWS` (Task 3).
- Produces: `fn draw_body_below(frame: &mut Frame<'_>, content: Rect, used: usize, app: &App, theme: Theme)` in `home.rs`; `used` is the bar block height (`left/right_lines` max, or the single column's `lines.len()`). Free area = `content` minus `used + 1` rows from the top. Calls `body::draw` (which applies `MIN_ROWS`). Call it in both the two-column and single-column branches, after the bar `Paragraph`s.

- [ ] **Step 1: Write failing tests** in `snapshot_tests.rs`:
  - `home_body_100x50`: insta snapshot of `render(&mut seeded_app(), 100, 50)` (single column with figures below).
  - Existing `home_levels_80x24` must stay byte-identical (no figures). `home_levels_120x40` will change.
- [ ] **Step 2: Run** `cargo test snapshot`. Expected: new snapshot pending, 120×40 snapshot differs.
- [ ] **Step 3: Implement** `draw_body_below` and the two call sites.
- [ ] **Step 4: Review snapshots** with `cargo insta review`: 120×40 shows FRONT/BACK below the bars starting one blank row after them; 100×50 shows them below the single column with no overlap; 80×24 is unchanged. Accept.
- [ ] **Step 5: Manual check** with `PURESETS_DATA=<scratch copy of real data> ~/.cargo/bin/cargo run` at ≥ 120×40: head has no coloured dots, muscles look solid (no hatching), lateral delts are visible, untouched muscles (dim) look different from the body (track). If dim and track are too close in the default theme, note it in the PR rather than changing theme tones.
- [ ] **Step 6: Run** `cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test`. Expected: all pass.
- [ ] **Step 7: Commit** `Show the body heatmap under the Home bars`, push the branch, open a PR, and watch CI to green.
- [ ] **Step 8: Clean up** the reference branch: `git branch -D spike/body-below`. Only do this once the PR is merged.

## Report to the user when done

End with how to try it in the dev build: `~/.cargo/bin/cargo run` in a ≥ 120×40 terminal, `+`/`-` on a muscle to watch its colour change, `h`/`l` to see past weeks.
