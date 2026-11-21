# Untracked Muscles Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Let the user mark muscles as untracked so they stay visible and logged but stop counting toward any target figure.

**Architecture:** A new domain value `TrackedMuscles` (the set of untracked muscles) lives on `Tracker`, is persisted as an optional `untrackedMuscles` array, and is passed into every target calculation (`Insights::compute`, `muscle_week_levels`, Home's on-target counts, the reach-target pulse). UI dims untracked rows and drops their bar/target. Settings gets a MUSCLES grid to toggle them.

**Tech Stack:** Rust 2024, ratatui + crossterm, serde/serde_json, insta snapshots.

**Spec:** `docs/superpowers/specs/2026-11-21-untracked-muscles-design.md`

## Global Constraints

- Load `rust-best-practices` before writing Rust and `tui-design` before any screen work (AGENTS.md).
- `cargo clippy --all-targets -- -D warnings`, `cargo test`, `cargo fmt` clean after every task.
- Never touch the installed app or `<data dir>/puresets/data.json`; never run `cargo install`.
- Data format stays version 1 and backward compatible: field `untrackedMuscles`, omitted when empty; old files load unchanged; unknown names are skipped with a warning.
- At least one muscle must stay tracked.
- Totals ("sets logged", category totals, weekly bar chart) keep counting every muscle.
- Copy: the word for the state is `untracked` (lowercase in rows/cards).
- Work on a branch `untracked-muscles`, not `main`.

## Review Focus

1. Data file lists all 15 muscles as untracked (hand-edited) → load ignores the list with a warning, everything tracked. Test in Task 2.
2. Data file has an unknown/misspelled muscle name → that name skipped with a warning, rest applied, file still loads. Test in Task 2.
3. A category with every muscle untracked (Core with Abs off) → Home header and Insights card say `untracked`, no `0/0`, no divide-by-zero, no `0% of target`. Tests in Tasks 3 and 5.
4. Logging sets that push an untracked muscle past the target → no "reached target" pulse. Test in Task 4.
5. Settings at 80x24 → the whole MUSCLES grid is visible. Snapshot in Task 6.

---

### Task 1: `TrackedMuscles` domain type

**Files:**
- Create: `src/domain/tracked.rs`
- Modify: `src/domain/mod.rs` (declare module, `pub use tracked::{TrackedMuscles, LastTracked};`)
- Modify: `src/domain/tracker.rs` (add `pub tracked: TrackedMuscles`, default all tracked)

**Interfaces:**
- Produces:
  - `#[derive(Debug, Clone, Default, PartialEq, Eq)] pub struct TrackedMuscles` (wraps `BTreeSet<Muscle>` of untracked muscles)
  - `pub fn is_tracked(&self, muscle: Muscle) -> bool`
  - `pub fn toggle(&mut self, muscle: Muscle) -> Result<bool, LastTracked>` — returns the new tracked state; `Err` when untracking would leave none tracked
  - `pub fn untracked(&self) -> impl Iterator<Item = Muscle> + '_` (display order)
  - `pub fn tracked_count(&self) -> usize`
  - `pub fn from_untracked(muscles: impl IntoIterator<Item = Muscle>) -> Result<Self, LastTracked>`
  - `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub struct LastTracked;` with `Display` = "Keep at least one muscle tracked."
  - `Tracker.tracked: TrackedMuscles`

- [ ] **Step 1: Write failing tests in `tracked.rs`**

```rust
#[test] fn everything_is_tracked_by_default() {
    let t = TrackedMuscles::default();
    assert!(Muscle::ALL.into_iter().all(|m| t.is_tracked(m)));
    assert_eq!(t.tracked_count(), 15);
}
#[test] fn toggle_flips_and_reports_state() {
    let mut t = TrackedMuscles::default();
    assert_eq!(t.toggle(Muscle::Abs), Ok(false));
    assert!(!t.is_tracked(Muscle::Abs));
    assert_eq!(t.tracked_count(), 14);
    assert_eq!(t.toggle(Muscle::Abs), Ok(true));
}
#[test] fn the_last_tracked_muscle_cannot_be_untracked() {
    let all_but_chest = Muscle::ALL.into_iter().filter(|&m| m != Muscle::Chest);
    let mut t = TrackedMuscles::from_untracked(all_but_chest).unwrap();
    assert_eq!(t.toggle(Muscle::Chest), Err(LastTracked));
    assert!(t.is_tracked(Muscle::Chest));
    assert_eq!(TrackedMuscles::from_untracked(Muscle::ALL), Err(LastTracked));
}
#[test] fn untracked_lists_in_display_order() {
    let t = TrackedMuscles::from_untracked([Muscle::Abs, Muscle::Chest]).unwrap();
    assert_eq!(t.untracked().collect::<Vec<_>>(), [Muscle::Chest, Muscle::Abs]);
}
```

- [ ] **Step 2: Run** `cargo test tracked` — expect compile failure (type missing).
- [ ] **Step 3: Implement** the type and add the `Tracker` field (initialised `TrackedMuscles::default()` in `Tracker::new`).
- [ ] **Step 4: Run** `cargo test tracked` — PASS; `cargo clippy --all-targets -- -D warnings` clean.
- [ ] **Step 5: Commit** `git add src/domain && git commit -m "Add TrackedMuscles to the tracker"`

### Task 2: Persist `untrackedMuscles`

**Files:**
- Modify: `src/storage.rs` (`StoredData`, `snapshot`, `restore`, module doc example, tests)

**Interfaces:**
- Consumes: `TrackedMuscles::{untracked, from_untracked}`, `Tracker.tracked`
- Produces: JSON field `"untrackedMuscles": ["abs"]` (iOS camelCase names, same as `Muscle`'s serde form).

Store as `#[serde(default, skip_serializing_if = "Vec::is_empty")] untracked_muscles: Vec<String>` so one bad name cannot fail the whole file; parse each with `serde_json::from_value::<Muscle>(Value::String(..))`.

- [ ] **Step 1: Write failing tests**

```rust
#[test] fn untracked_muscles_round_trip() {
    let mut tracker = sample();
    tracker.tracked.toggle(Muscle::Abs).unwrap();
    let json = serde_json::to_value(snapshot(&tracker)).unwrap();
    assert_eq!(json["untrackedMuscles"], serde_json::json!(["abs"]));
    let loaded = restore(serde_json::from_value(json).unwrap(), Catalog::built_in().unwrap());
    assert!(!loaded.tracker.tracked.is_tracked(Muscle::Abs));
    assert!(loaded.warnings.is_empty());
}
#[test] fn files_without_the_field_track_everything() {
    let json = serde_json::to_value(snapshot(&sample())).unwrap();
    assert!(json.get("untrackedMuscles").is_none());
    let stored: StoredData = serde_json::from_str(r#"{ "version": 1, "targetSets": 12 }"#).unwrap();
    let loaded = restore(stored, Catalog::built_in().unwrap());
    assert_eq!(loaded.tracker.tracked.tracked_count(), 15);
}
#[test] fn unknown_untracked_names_are_skipped_with_a_warning() {
    let stored: StoredData = serde_json::from_str(
        r#"{ "version": 1, "untrackedMuscles": ["abs", "neck"] }"#).unwrap();
    let loaded = restore(stored, Catalog::built_in().unwrap());
    assert!(!loaded.tracker.tracked.is_tracked(Muscle::Abs));
    assert_eq!(loaded.warnings.len(), 1);
    assert!(loaded.warnings[0].contains("neck"));
}
#[test] fn untracking_every_muscle_is_ignored_with_a_warning() {
    let names: Vec<String> = Muscle::ALL.iter()
        .map(|m| serde_json::to_value(m).unwrap().as_str().unwrap().to_owned()).collect();
    let stored = StoredData { version: 1, untracked_muscles: names, ..StoredData::default() };
    let loaded = restore(stored, Catalog::built_in().unwrap());
    assert_eq!(loaded.tracker.tracked.tracked_count(), 15);
    assert_eq!(loaded.warnings.len(), 1);
}
```

- [ ] **Step 2: Run** `cargo test storage` — FAIL (field missing).
- [ ] **Step 3: Implement.** Warning copy: `"Ignored unknown muscle '{name}' in untrackedMuscles."` and `"Ignored untrackedMuscles: at least one muscle must stay tracked."`. Add `"untrackedMuscles": ["abs"]` to the module doc example.
- [ ] **Step 4: Run** `cargo test storage` — PASS.
- [ ] **Step 5: Commit** `git commit -am "Save untracked muscles in the data file"`

### Task 3: Target calculations skip untracked muscles

**Files:**
- Modify: `src/domain/insights.rs` (`Insights::compute`, `summarise`, `CategorySummary`, `muscle_week_levels`, tests)
- Modify callers to pass `&app.tracker.tracked`: `src/ui/insights.rs` (compile only; display changes are Task 5)

**Interfaces:**
- Consumes: `TrackedMuscles::is_tracked`
- Produces:
  - `Insights::compute(log, current, period, target, tracked: &TrackedMuscles) -> Insights`
  - `CategorySummary.completion: Option<u8>` — `None` when the category has no tracked muscles
  - `CategorySummary.average`: over tracked members; over all members when none are tracked
  - `CategorySummary.below_target`: tracked members only
  - `CategorySummary.total`, `Insights.total`, `Insights.muscles`: unchanged (every muscle)
  - `muscle_week_levels(log, first_week, current, weeks, target, tracked: &TrackedMuscles)` — untracked rows are all `None`

- [ ] **Step 1: Write failing tests**

```rust
#[test] fn untracked_muscles_do_not_count_toward_the_category() {
    let week = Week::new(2026, 44).unwrap();
    let mut log = TrainingLog::new();
    log.adjust(week, Muscle::Chest, Change::Add(Sets::whole(8)));
    log.adjust(week, Muscle::Triceps, Change::Add(Sets::whole(2)));
    let tracked = TrackedMuscles::from_untracked([Muscle::FrontDelts, Muscle::LateralDelts, Muscle::Triceps]).unwrap();
    let push = Insights::compute(&log, week, Period::ThisWeek, target(8), &tracked).categories[0];
    assert_eq!(push.completion, Some(100));
    assert_eq!(push.below_target, 0);
    assert_eq!(push.average, Sets::whole(8));
    assert_eq!(push.total, Sets::whole(10)); // totals keep untracked sets
}
#[test] fn a_fully_untracked_category_has_no_completion() {
    let week = Week::new(2026, 44).unwrap();
    let mut log = TrainingLog::new();
    log.adjust(week, Muscle::Abs, Change::Add(Sets::whole(3)));
    let tracked = TrackedMuscles::from_untracked([Muscle::Abs]).unwrap();
    let core = Insights::compute(&log, week, Period::ThisWeek, target(8), &tracked).categories[3];
    assert_eq!(core.completion, None);
    assert_eq!(core.below_target, 0);
    assert_eq!(core.average, Sets::whole(3));
    assert_eq!(core.total, Sets::whole(3));
}
#[test] fn untracked_heatmap_rows_are_blank() {
    let tracked = TrackedMuscles::from_untracked([Muscle::Abs]).unwrap();
    let levels = muscle_week_levels(&TrainingLog::new(), Some(week()), week(), 3, target(), &tracked);
    assert_eq!(row(&levels, Muscle::Abs), [None; 3]);
    assert_eq!(row(&levels, Muscle::Chest)[2], Some(ProgressLevel::Low));
}
```
Update existing tests to pass `&TrackedMuscles::default()`; `category_summary` expects `completion == Some(37)`.

- [ ] **Step 2: Run** `cargo test insights` — FAIL.
- [ ] **Step 3: Implement.** In `src/ui/insights.rs`, pass `&app.tracker.tracked` and render `completion.unwrap_or(0)` temporarily so it compiles.
- [ ] **Step 4: Run** `cargo test` — PASS (snapshots unchanged since default tracks everything).
- [ ] **Step 5: Commit** `git commit -am "Skip untracked muscles in target calculations"`

### Task 4: Home shows untracked muscles without a target

**Files:**
- Modify: `src/ui/home.rs` (week summary, `category_header`, `muscle_row`)
- Modify: `src/app/mod.rs` (`animate_change`: no pulse for untracked muscles)
- Test: `src/ui/tests.rs`, `src/app/mod.rs` tests

**Interfaces:**
- Consumes: `Tracker.tracked`

Behaviour:
- Week summary: `{on}/{tracked_count} on target`, counting tracked muscles only.
- Category header: `{total} sets  ·  {on}/{tracked} on target`; with no tracked members `{total} sets  ·  untracked`.
- Untracked row: name in `theme.dim()` (selected row keeps the selected marker/style), the bar area left blank at the same width so counts stay aligned, count shown, no `/ target`, status `untracked` in `theme.dim()`. Untracked muscles stay selectable and loggable.
- `animate_change` still animates the bar move but never pushes a pulse for an untracked muscle.

- [ ] **Step 1: Write failing tests**

In `src/ui/tests.rs`:
```rust
#[test] fn home_marks_untracked_muscles_and_leaves_them_out_of_the_count() {
    let mut app = onboarded();
    app.tracker.tracked.toggle(Muscle::Abs).unwrap();
    let screen = render(&mut app, 120, 40);
    assert!(screen.contains("/14 on target"));
    assert!(screen.contains("CORE  0 sets  ·  untracked"));
    let abs = screen.lines().find(|l| l.contains("Abs")).unwrap();
    assert!(abs.contains("untracked") && !abs.contains("to go") && !abs.contains("/ "));
}
```
In `src/app/mod.rs` tests (follow the existing pulse test's setup):
```rust
#[test] fn reaching_the_target_on_an_untracked_muscle_does_not_pulse() {
    // untrack Abs, select Abs, add target().get() sets with '+'
    assert!(!app.is_pulsing(Muscle::Abs));
}
```

- [ ] **Step 2: Run** `cargo test home_marks untracked_muscle` — FAIL.
- [ ] **Step 3: Implement** as described.
- [ ] **Step 4: Run** `cargo test` — PASS.
- [ ] **Step 5: Commit** `git commit -am "Show untracked muscles on Home without a target"`

### Task 5: Insights shows untracked muscles without a target

**Files:**
- Modify: `src/ui/insights.rs` (`draw_card`, `draw_ranked`, `draw_heatmap`)
- Test: `src/ui/tests.rs`

Behaviour:
- Card with `completion == None`: bar row all `░` dim; third line `untracked` (dim); fourth line blank. Otherwise unchanged.
- Ranked list: untracked rows have the name dimmed, sparkline in `theme.dim()`, no bar (blank at same width), count shown, status `untracked` dim. Sort order unchanged.
- Heatmap: untracked muscle names dimmed (cells are already `None` from Task 3).

- [ ] **Step 1: Write failing test**

```rust
#[test] fn insights_shows_untracked_muscles_and_categories() {
    let mut app = onboarded();
    app.tracker.tracked.toggle(Muscle::Abs).unwrap();
    app.tab = Tab::Insights;
    let screen = render(&mut app, 120, 40);
    assert_eq!(screen.matches("% of target").count(), 3); // Core card says "untracked" instead
    assert!(screen.lines().any(|l| l.contains("Abs") && l.contains("untracked")));
}
```

- [ ] **Step 2: Run** — FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `cargo test` — PASS.
- [ ] **Step 5: Commit** `git commit -am "Show untracked muscles on Insights without a target"`

### Task 6: Settings MUSCLES section

**Files:**
- Modify: `src/app/mod.rs` (new `pub settings_muscle: Muscle` cursor, default `Muscle::Chest`; `settings_key`; `MouseTarget::TrackMuscle(Muscle)` + click handling)
- Modify: `src/ui/settings.rs` (MUSCLES section between WEEKLY TARGET and YOUR DATA)
- Modify: `src/ui/mod.rs` (Settings footer hints), `src/ui/overlays.rs` (help entry)
- Test: `src/app/mod.rs` tests, `src/ui/mouse_tests.rs`, `src/ui/snapshot_tests.rs`

Behaviour:
- Layout: heading `MUSCLES`, dim line `space to track or untrack; untracked muscles still log but skip the target`, then the four-column category grid used by the create form (`PUSH  PULL  LEGS  CORE`), each muscle `✓ Name` when tracked or `○ Name` dimmed when untracked; the cursor muscle in `theme.selected()`. Must be fully visible at 80x24 (tighten blank lines in YOUR DATA if needed; YOUR DATA's trailing paragraph may clip at 80x24).
- Keys: `j`/`k`/`↓`/`↑` move `settings_muscle` through `Muscle::ALL` (clamped), `space` toggles it. `Err(LastTracked)` → `ToastKind::Info` toast with its message. A successful toggle sets `dirty`. Existing `h/l/m/o` unchanged.
- Mouse: clicking a muscle cell selects it and toggles it.
- Footer: `("j/k", "muscle"), ("space", "track")` added before `?`. Help overlay "Insights · Why · Settings" section: `("space", "track / untrack muscle")`.

- [ ] **Step 1: Write failing tests**

```rust
// src/app/mod.rs
#[test] fn space_in_settings_toggles_the_selected_muscle() {
    // tab = Settings; press j ×14 → settings_muscle == Abs; press ' '
    assert!(!app.tracker.tracked.is_tracked(Muscle::Abs));
    assert!(app.take_dirty());
    // press ' ' again → tracked again
}
#[test] fn the_last_tracked_muscle_stays_tracked() {
    // tracker.tracked = from_untracked(all but Chest); settings_muscle = Chest; press ' '
    assert!(app.tracker.tracked.is_tracked(Muscle::Chest));
    assert!(app.toast.is_some());
}
// src/ui/mouse_tests.rs
#[test] fn clicking_a_muscle_in_settings_toggles_it() { /* locate "Abs" on Settings, click, assert untracked */ }
```
In `snapshot_tests.rs`, add `assert_screens("untracked_home" | "untracked_insights" | "untracked_settings", ..)` using `seeded_app()` with Abs untracked.

- [ ] **Step 2: Run** `cargo test` — FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `cargo test`, review new/changed snapshots with `cargo insta review` (existing `tab_settings_*` snapshots change; check the grid fits at 80x24), then `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`.
- [ ] **Step 5: Commit** `git add -A && git commit -m "Toggle tracked muscles from Settings"`
