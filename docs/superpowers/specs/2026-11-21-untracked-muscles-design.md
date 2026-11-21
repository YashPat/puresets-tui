# Untracked muscles

## Why

Some muscles stop mattering for a while (abs, for months). Today every target
figure runs over all 15 muscles, so a muscle you are ignoring on purpose drags
down "x/15 on target", category completion and "below target" counts.

## Goal

Let the user switch individual muscles to *untracked*. Untracked muscles are
still logged and still visible, but no longer judged against the target.

- Non-goals: per-muscle targets; per-week tracked state (the choice applies to
  every week, past included).
- Anti-goals: hiding logged work; adding friction to logging.

## Approaches

1. **Set of untracked muscles** (picked): one global set, toggled in Settings.
   Smallest change, matches the request, does not block per-muscle targets later.
2. Per-muscle targets with 0 = untracked: more general, bigger UI and model
   change nobody asked for.
3. Tracked state per week: preserves history's judgement, but more data and
   rules; the user wants the current choice applied everywhere.

## Design

- **Model:** `Tracker` gains an untracked-muscle set with `is_tracked(muscle)`
  and a toggle that refuses to untrack the last tracked muscle.
- **Storage:** optional `untrackedMuscles` array (iOS muscle names) in
  `data.json`, omitted when empty. Old files load unchanged; unknown names are
  ignored with a warning.
- **Calculations skip untracked muscles:** Home's "n/m on target" (m = tracked
  count) and per-category headers; Insights category completion %, average and
  "below target"; heatmap cells.
- **Totals keep every muscle:** "sets logged", category totals, weekly bar chart.
- **Display (option A):** untracked rows stay visible but dimmed, showing their
  sets with no bar, target or "to go" (e.g. `Abs  2.5  untracked`). A category
  with no tracked muscles shows "untracked" instead of a percentage.
  Heatmap rows for untracked muscles render dimmed/neutral.
- **Settings:** a MUSCLES section listing all 15 with a check mark; j/k select,
  space toggles, clickable rows.

## Left to the builder

Exact glyphs, spacing and keybinding placement within Settings, following the
`tui-design` skill and existing snapshot layouts.
