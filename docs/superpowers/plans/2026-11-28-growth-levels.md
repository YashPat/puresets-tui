# Growth Levels Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Every muscle gets a growth level (starts at 1, +1 per 7 hypertrophy weeks, with deload/loss rules). Home's status column shows the level; a quick view shows recent weekly history; Why explains it.

**Architecture:** A pure domain module `src/domain/growth.rs` derives a `Growth` (level, progress, per-week records) from the `TrainingLog`, the target, a start week and the current week. `Tracker::growth` wraps it; `App::growth` supplies `earliest_week()`/`current_week()`. UI: Home status column → level + pips; new `Overlay::Growth(Muscle)` drawn in `ui/overlays.rs`; Why gets a new section.

**Tech Stack:** Rust 2024, ratatui + crossterm, insta snapshots.

**Spec:** `docs/superpowers/specs/2026-11-28-growth-levels-design.md`

## Global Constraints

- Load `rust-best-practices` before writing Rust and `tui-design` before any screen work (AGENTS.md).
- `cargo clippy --all-targets -- -D warnings`, `cargo test`, `cargo fmt` clean after every task.
- Never touch the installed app or `<data dir>/puresets/data.json`; never run `cargo install`.
- No data-format change: levels are derived, nothing new is persisted.
- `WEEKS_PER_LEVEL = 7`. Levels start at 1, never drop; progress never below 0.
- First missed week in a run = deload (free). Each further consecutive missed week costs 1 progress.
- The current week is hypertrophy once sets ≥ target, otherwise "in progress" (never missed).
- Copy: "Level", "Lv N", "hypertrophy", "deload", "missed", "in progress".
- Work on branch `growth-levels`, never `main`.

## Review Focus

1. Run H×4, miss, H×3 → level 2, progress 0 (deload is free). Task 1.
2. H×3, miss, miss → progress 2. H×1, miss×4 → progress 0 not negative, level unchanged. Task 1.
3. Current week below target → InProgress, does not break a later deload run / count as missed. Task 1.
4. Muscle never logged since start → Level 1, 0/7 everywhere, no panic. Task 1.
5. Home at 80x24 and 120x40 → level column fits, aligned, untracked rows still say `untracked`. Task 2 snapshots.

---

### Task 1: `Growth` domain module

**Files:**
- Create: `src/domain/growth.rs`
- Modify: `src/domain/mod.rs` (declare module; `pub use growth::{Growth, GrowthWeek, WeekKind, WEEKS_PER_LEVEL};`)
- Modify: `src/domain/tracker.rs` (add `Tracker::growth`)
- Modify: `src/app/mod.rs` (add `App::growth`)

**Interfaces (produces):**

```rust
pub const WEEKS_PER_LEVEL: u32 = 7;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeekKind {
    /// Target met.
    Hypertrophy,
    /// First missed week of a run: progress stalls.
    Deload,
    /// A further consecutive missed week: costs one hypertrophy week.
    Missed,
    /// The current week, not yet at target.
    InProgress,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GrowthWeek {
    pub week: Week,
    pub sets: Sets,
    pub kind: WeekKind,
    /// Level after this week.
    pub level: u32,
    /// Hypertrophy weeks toward the next level after this week (0..WEEKS_PER_LEVEL).
    pub progress: u32,
    /// This week raised the level.
    pub leveled_up: bool,
    /// A `Missed` week that actually removed progress (false when progress was already 0).
    pub lost: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Growth { /* weeks oldest→newest */ }

impl Growth {
    /// Replays `start..=through`. `current` is today's week: if `through == current`
    /// and its sets are below target, that week is `InProgress`.
    /// If `through < start`, the result has no weeks.
    pub fn compute(log: &TrainingLog, muscle: Muscle, target: Target, start: Week, through: Week, current: Week) -> Self;
    pub fn level(&self) -> u32;      // 1 when no weeks
    pub fn progress(&self) -> u32;   // 0 when no weeks
    /// Up to `count` weeks, newest first.
    pub fn recent(&self, count: usize) -> impl Iterator<Item = &GrowthWeek>;
}
```

- `Tracker::growth(&self, muscle: Muscle, start: Week, through: Week, current: Week) -> Growth` uses `self.target_or_default()`.
- `App::growth(&self, muscle: Muscle) -> Growth` = `self.tracker.growth(muscle, self.earliest_week(), self.week, self.current_week())`.

Algorithm: level=1, progress=0, misses_in_row=0. For each week from start to through (use `Week::next`):
- met (sets ≥ target.sets()) → Hypertrophy, misses_in_row=0, progress+=1; if progress == 7 → level+=1, progress=0, leveled_up.
- not met and week == current → InProgress, nothing changes (misses_in_row unchanged).
- not met otherwise → misses_in_row+=1; if 1 → Deload; else Missed, lost = progress>0, progress = progress.saturating_sub(1).
- Level capped at 99.

- [ ] **Step 1: Write failing tests in `growth.rs`** (build logs with `TrainingLog::adjust`, target 10, a sequence helper e.g. `fn run(pattern: &str)` where `H`=hit, `m`=miss, last week is current):
  - empty log, 5 weeks → level 1, progress 0, all Deload/Missed, no panic, `lost` false everywhere.
  - `HHHHHHH` → level 2, progress 0, 7th week `leveled_up`.
  - `HHHHmHHH` → level 2, progress 0 (Review Focus 1), the `m` is Deload.
  - `HHHmm` → progress 2, kinds [H,H,H,Deload,Missed], last `lost`.
  - `Hmmmm` → progress 0, level 1; second Missed has `lost == false`.
  - `HHmHm` → progress 3 (two separate deloads, both free).
  - current week below target → InProgress, level/progress unchanged; `HHm` + current-in-progress then nothing else → the `m` stays Deload.
  - current week at target → Hypertrophy.
  - `through < start` → no weeks, level 1.
  - `recent(3)` returns newest first and at most 3.
  - 14 H weeks → level 3.
  - sets exactly at target count; target−0.5 does not.
- [ ] **Step 2: Run `cargo test growth` — fails.**
- [ ] **Step 3: Implement `growth.rs`, re-exports, `Tracker::growth`, `App::growth`** (add a small test for `App::growth` in `app/mod.rs` tests: log 7 weeks at target via `app.tracker.log.adjust`, set `app.tracker.first_week`, check level 2).
- [ ] **Step 4: `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt` clean.**
- [ ] **Step 5: Commit** `Derive growth levels from weekly history`.

---

### Task 2: Home shows the level instead of "to go"

**Files:**
- Modify: `src/ui/home.rs` (status column), `src/app/mod.rs` (`MouseTarget::Level(Muscle)`, `Overlay::Growth(Muscle)`, `i` key, mouse click opens it, overlay key/mouse handling), `src/ui/mod.rs` (hit region plumbing if needed, footer hints for Home add `("i", "level")` after `+/-`; footer while Growth overlay is open `[("esc", "close")]`; draw dispatch for the overlay — draw a placeholder call into `overlays::draw_growth` which Task 3 fills in; for this task `draw_growth` may render the modal with only the title + summary line), `src/ui/overlays.rs` (help: Home gains `("i", "growth level history")`), snapshots.

**Behaviour:**
- Status column text for tracked muscles: `Lv {level}` (bold) + space + 7 pips (`●` filled × progress in success style, `○` rest in dim style). Pulse style overrides all when pulsing. Untracked unchanged (`untracked`).
- Widen `STATUS_WIDTH` as needed so `Lv 99 ●●●●●●●` fits; keep columns aligned; check 80x24 still fits the bar or drops it gracefully as today.
- Level/progress come from `app.growth(muscle)` (shown week).
- The status column span is a separate hit region `MouseTarget::Level(muscle)` added after the row's `MouseTarget::Muscle` region (later regions win). Click → `self.overlay = Some(Overlay::Growth(muscle))` and `self.selected = muscle`.
- `i` on Home → `Overlay::Growth(self.selected)`.
- Overlay keys: `Esc | Enter | 'i' | 'q'` close; others keep it open. Backdrop click closes.
- `Standing`'s Display is no longer used on Home; keep the type (Insights/others may use it). Remove dead code only if clippy flags it.

- [ ] **Step 1: Tests first** in `src/app/mod.rs` tests: `i` opens `Overlay::Growth(selected)`; esc closes; in `src/ui/mouse_tests.rs`: clicking a row's level column opens the overlay for that muscle while clicking the name still selects (follow existing mouse test helpers).
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Update snapshots** (`cargo insta` may not be installed: run `INSTA_UPDATE=always cargo test` or accept `.snap.new` files by moving them; inspect the diffs — only the status column and footer/help should change). Add a Home snapshot fixture where some muscle has level ≥ 2 if the existing fixture data allows (extend the fixture in `snapshot_tests.rs` with past weeks).
- [ ] **Step 4: `cargo test`, clippy, fmt clean.**
- [ ] **Step 5: Commit** `Show growth level on Home`.

---

### Task 3: Growth quick view overlay

**Files:**
- Modify: `src/ui/overlays.rs` (`draw_growth`), `src/ui/mod.rs` (pass what it needs), `src/ui/snapshot_tests.rs` (+ snapshots at 80x24 and 120x40).

**Behaviour** (see spec "Quick view"):
- Title ` <Muscle> · Level N `.
- First line: `Level N  ·  P of 7 hypertrophy weeks to Level N+1` (bold level, dim rest).
- Blank line, then `growth.recent(8)` rows: `Week NN  <range_label>`, `{sets:>4} / {target}`, kind label, progress `P/7` right column.
  - Hypertrophy: `✓ hypertrophy` (success); level-up week: `▲ level N` (success, bold).
  - Deload: `deload` (dim/text).
  - Missed: `missed · −1 week` when `lost`, else `missed` (error/warn style if the theme has one, else dim).
  - InProgress: `in progress` (accent or dim), no progress column change.
- Untracked muscle: add a dim note line `untracked: not counted on Home` (level still shown).
- Width fits within 80 columns with the modal (≈ 64 wide); height = content + chrome; centred via existing `modal` helper.
- Bottom hint `esc to close` like help.

- [ ] **Step 1: Snapshot tests** for the overlay at 80x24 and 120x40 with a fixture covering hypertrophy, deload, missed (lost), level-up and in-progress rows.
- [ ] **Step 2: Implement `draw_growth`.**
- [ ] **Step 3: Accept and inspect snapshots.**
- [ ] **Step 4: `cargo test`, clippy, fmt clean.**
- [ ] **Step 5: Commit** `Add growth level quick view`.

---

### Task 4: Why tab explains growth levels

**Files:**
- Modify: `src/ui/why.rs` (`philosophy`: append a section at the end; existing lines untouched), snapshots `tab_why_*`.

**Copy** (append after the "Primary movers…" paragraph):

```
heading("Growth levels")
blank
body("Every muscle starts at Level 1. Seven hypertrophy weeks, weeks where it hits your target, take it to the next level. They do not have to be in a row.")
blank
body("Missing one week is a deload: progress pauses, nothing is lost. Miss two or more weeks in a row and each extra week costs one hypertrophy week. Levels never go down.")
blank
body("Press i on Home, or click a level, to see a muscle's recent weeks.")
blank
body("Levels are a nudge to stay consistent, not a measure of how much muscle you have built.")
```

- [ ] **Step 1: Append the section.**
- [ ] **Step 2: Update and inspect `tab_why_*` snapshots** (only additions at the end; at 120x40 the new text may be below the fold — then the snapshot may only change in the `↓ more` hint or not at all; that's fine).
- [ ] **Step 3: `cargo test`, clippy, fmt clean.**
- [ ] **Step 4: Commit** `Explain growth levels on Why`.
