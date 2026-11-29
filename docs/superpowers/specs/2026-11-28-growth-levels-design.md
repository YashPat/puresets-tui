# Growth Levels Design

## Goal

Give every muscle a growth level that rises with sustained hypertrophy
training, so Home shows long-term progress instead of repeating this week's
shortfall ("2 to go" restates what the bar and `8 / 10` already show).

## Rules (from the user)

- Every muscle starts at **Level 1**.
- A **hypertrophy week** for a muscle is a completed week where its sets are at
  or over the weekly target.
- **7 hypertrophy weeks** take the muscle to the next level. The 7 need not be
  consecutive.
- A **deload week** is a single missed week (target not hit) between
  hypertrophy weeks. It stalls progress: it neither counts toward the 7 nor
  costs anything.
- **Two missed weeks in a row** cost the muscle one of the hypertrophy weeks it
  had completed toward the next level.

## Rulings (decisions the user did not state; revisit if wrong)

1. **Longer breaks.** The first missed week of a run is the deload; every
   further consecutive missed week (2nd, 3rd, …) costs one hypertrophy week.
   A 2-week break costs 1, a 4-week break costs 3.
2. **No de-levelling.** Losses only reduce progress toward the next level;
   progress never goes below 0 and the level never drops.
3. **Level-up resets progress.** The 7th hypertrophy week raises the level and
   progress restarts at 0/7.
4. **Derived, not stored.** Levels are recomputed from the training log, the
   current target and the start week (`App::earliest_week`). No data-format
   change. Consequence: changing the target re-grades history with the new
   target.
5. **History starts at the earliest week** the home screen can show (first
   tracked week or earliest logged week). Weeks before it do not exist.
6. **The current week** counts as a hypertrophy week as soon as the target is
   met. Until then it is *in progress* and never counts as missed.
7. **Untracked muscles** still have a computed level, but their Home row keeps
   saying `untracked` in the level column (as today).
8. **Shown week.** Home's level column and the quick view describe the week
   being shown on Home (browsing back shows the level as it stood then). A
   past week is always complete.
9. **Levels cap at 99** for layout only (never reachable in practice: ~13 years).

## UI

### Home

The status column (`2 to go`, `✓ on target`, `✓ +1`) is replaced by the level:

```
  ▸ Chest         ████████░░│░░░    8 / 10  Lv 1 ●●●○○○○
```

- `Lv N` then 7 pips: `●` per hypertrophy week completed toward the next level,
  `○` for the rest. Fits the existing 12-column status width
  (`Lv 99 ●●●●●●●` = 13 incl. leading space; widen STATUS_WIDTH to 14 if needed).
- Pips filled for progress use the success style; empty pips dim; `Lv N` bold.
- The reach-target pulse still applies to this column.
- Untracked rows keep `untracked`.
- The level column is clickable: a click opens the quick view for that muscle.
- Key `i` on Home opens the quick view for the selected muscle.

### Quick view (overlay)

A modal titled `<Muscle> · Level N`:

```
  Level 1  ·  3 of 7 hypertrophy weeks to Level 2

  Week 48  Nov 23 – Nov 29     6 / 10   in progress
  Week 47  Nov 16 – Nov 22    11 / 10   ✓ hypertrophy      3/7
  Week 46  Nov 9 – Nov 15      4 / 10   deload             2/7
  Week 45  Nov 2 – Nov 8      10 / 10   ✓ hypertrophy      2/7
  Week 44  Oct 26 – Nov 1      0 / 10   missed · −1 week   1/7
  ...
```

- The shown week then up to 7 earlier weeks (8 rows), newest first, stopping at
  the start week.
- Each row: week number, date range, sets / target, what the week was, and
  progress after it. A level-up week is a hypertrophy week whose progress column reads `Lv ↑`.
- `esc`, `enter`, `i` or `q` close it; a click outside closes it.
- Footer while open: `esc close`.

### Why tab

A new section appended after the existing text, unchanged above it:
"Growth levels" explaining the rules in plain words (7 hypertrophy weeks per
level, one-week deload is free, two missed weeks in a row cost a week, levels
never drop). Copy stays inspirational, not prescriptive.

### Help

Home section gains `i` — "growth level history".
