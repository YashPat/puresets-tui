# Body Heatmap Design

## Goal

Show this week's progress toward the weekly target as front and back body
figures under the Home bars, so the user can see at a glance which muscles
still need work. Each muscle is coloured exactly like its Home bar.

## Why

The bars answer "how many sets for Chest?". The figures answer "what's left
this week?" faster, by shape instead of reading 15 rows. They are a second
view of the same numbers, not new data.

## Decisions (from the user)

1. **Placement: always under the existing bars on Home** (spike B). No toggle
   key, no separate screen. Prototyped and chosen over a full-screen toggle.
2. **Meaning: progress toward the weekly target.** Colour per muscle uses the
   same `ProgressLevel` and `Theme::level` as the bar (red < 50%, orange
   50–75%, green 75–100%, cyan ≤ 125%, purple > 125%).
3. **Anatomical, braille-dot figures**, traced from a real body map, front and
   back side by side. Half-block and hand-drawn art were rejected as too
   crude.
4. **The colouring must look clean.** No colour bleeding onto neighbouring
   parts (the spike painted a few head dots with the trapezius colour) and
   muscles should read as solid shapes, not hatched stripes.

## Rulings (my calls; revisit if wrong)

1. **Zero sets or untracked:** the muscle is drawn in `theme.dim()`
   (untouched). Non-muscle body parts (head, neck, hands, knees, adductors,
   feet) are drawn in `theme.track()`, quieter still. They must be visibly
   different in the default RGB themes; if they aren't, darken the body tone.
2. **Shown only when it fits.** It is drawn in the rows left below the bars
   when at least `MIN_ROWS` (≈ 12) rows are free. Otherwise it's omitted,
   with no hint and no scroll. At 80×24 it never shows; at 120×40 it gets
   ≈ 18 rows.
3. **Static colours.** No grow-in animation and no selected-muscle highlight
   in v1. Colours use the logged sets, not the animated bar fill.
4. **Not clickable.** No mouse targets on the figures in v1.
5. **No data-format change.** Pure rendering from `Tracker` and `App::week`.

## Non-goals

- Pixel images (Kitty graphics protocol): they don't show inside herdr or
  tmux, and snapshot tests can't check them.
- Showing anything other than this week's target progress (levels, history).
- Making it a prescription ("train calves next"). It shows, it doesn't advise.

## Approaches considered

| | Approach | Trade-off | Outcome |
|---|---|---|---|
| A | Full-screen body view behind a `b` toggle on Home | Biggest figures (≈ 34 rows); one extra key, hides the bars | Prototyped, rejected by the user |
| **B** | **Always under the bars** | Smaller (≈ 18 rows at 120×40), hidden on small terminals; zero friction | **Chosen** |
| C | Beside the bars on very wide terminals | Only works at ≈ 170+ cols | Not built |

Rendering: braille (2×4 dots per cell, one colour per cell) beat half-blocks
(2 pixels per cell, two colours) at this size; half-block figures fell apart
into the gaps between muscles.

## Art source

`react-body-highlighter` (npm, **MIT, © 2020 GV79**): polygon outlines per
muscle in a `0 0 100 200` SVG viewBox, `anteriorData` and `posteriorData` in
`src/assets/index.ts`. The spike converted it to Rust as
`src/ui/body_data.rs` on branch **`spike/body-below`**. Take it from there
(`git show spike/body-below:src/ui/body_data.rs`). The licence notice must
stay in the file header, and the full MIT text goes in a `THIRD_PARTY.md`
(or the file header) since the data ships in the binary.

Library muscle → app `Muscle` mapping used by the spike (keep it):

| Library | App |
|---|---|
| CHEST | Chest |
| ABS, OBLIQUES | Abs |
| BICEPS | Biceps |
| TRICEPS | Triceps |
| FRONT_DELTOIDS | FrontDelts |
| BACK_DELTOIDS | RearDelts |
| FOREARM | Forearms |
| QUADRICEPS | Quads |
| CALVES, LEFT_SOLEUS, RIGHT_SOLEUS | Calves |
| TRAPEZIUS | UpperBack |
| UPPER_BACK (lat wing shape) | Lats |
| LOWER_BACK | LowerBack |
| GLUTEAL | Glutes |
| HAMSTRING | Hamstrings |
| HEAD, NECK, KNEES, ABDUCTOR(S) | none (body) |

**Gap: Lateral Delts has no polygon.** Add a lateral-delt cap on the outer
edge of each shoulder, in both views, by hand-editing the data (split the
outer part off the front/back deltoid polygons, or add a small polygon over
the shoulder tip). Every `Muscle` must appear in at least one view, which a
test enforces.

## Rendering fixes required (what made the spike look "off")

1. **Colour bleed.** The spike picked one region per cell by majority vote,
   then painted every lit dot in that cell with it, so neutral or neighbouring
   dots took the winner's colour (head dots in trapezius magenta, stray chest
   dots). **Fix:** in each cell, light only the dots that belong to the
   winning region. Break ties toward a muscle over the body, and toward the
   region with more dots.
2. **Hatched look.** Source polygons have thin gaps between muscles, which at
   braille resolution become alternating lit/unlit columns (the stringy arms
   and the split down the middle). **Fix:** draw a neutral body silhouette
   underneath the muscles so gaps fill with body tone. Either dilate every
   polygon by about one viewBox unit for the silhouette pass, or rasterize
   at high resolution and close one-dot holes. Muscles then read as coloured
   shapes on a solid grey body. Keep a one-dot unlit seam only where it helps
   separate two coloured muscles; that's the builder's call after eyeballing.
3. **Cost.** Rasterize once per figure size and cache the per-dot region
   grid (recompute on resize only). Per frame, only the cell colours change.

## Layout

- `home::draw` already knows the bar block height. Below it, after one blank
  row, the free rect goes to `body::draw` when its height is ≥ `MIN_ROWS`.
- In `body::draw`: one label row (`FRONT`, `BACK`, centred over each figure,
  `theme.dim()`), then the figures sized to the remaining height and shrunk
  until both fit the width with a gap of ≈ 6 cells, centred horizontally.
- Must not disturb bar scrolling: when the bars scroll (small terminal), there
  are no free rows and nothing is drawn.

## Code shape (suggested)

- `src/ui/body_data.rs`: generated/hand-edited polygon data (`Region { muscle:
  Option<Muscle>, points }`, `FRONT`, `BACK`), with the attribution header.
- `src/ui/body.rs`: geometry (bounds, point-in-polygon, raster, cell
  reduction) as pure functions returning a grid of `(glyph, region)` per
  cell, plus a thin `draw` that maps regions to styles. That keeps the raster
  testable without a terminal.
- No blanket `#[expect]` of the cast lints like the spike had; keep the casts
  local and justified (crate is clippy-pedantic, CI uses `-D warnings`).

## Tests

- Every `Muscle` maps to at least one region across `FRONT` and `BACK`.
- **No bleed:** for every cell of the reduced grid, all lit dots belong to the
  cell's region.
- No unlit one-dot holes inside the silhouette (after the gap fill).
- Colour mapping: zero sets → dim, untracked → dim, each `ProgressLevel` →
  `theme.level`.
- Snapshot tests: the existing `home_*_120x40` snapshots will change to show
  the figures (review with `cargo insta review`). The 80×24 snapshots must
  stay unchanged.

## Done when

- At 120×40 with real-shaped data, the figures show under the bars with
  colours matching each bar, no stray coloured dots on the head or other
  neutral parts, solid-looking muscles, and lateral delts visible.
- fmt, clippy (`-D warnings`) and tests pass; CI green after push.
