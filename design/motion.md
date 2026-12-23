# Motion

How Mova moves. `design/motion-lab/index.html` is the reference: open it in a browser and match how it feels. This file has the numbers. Where they differ from the Motion section of `design/README.md`, this file wins.

## Principles

- The world stays still and the view moves through it. Tiles keep their place in the list.
- Feedback starts on the same frame as the key press or click.
- Springs for things that travel, plain ease-out for fades. One small overshoot at most.
- Input is never blocked: a new selection retargets whatever is still moving.
- At rest, only the bubbles and the selected tile's glow move.

## Curves

| Name | Value | Use |
| --- | --- | --- |
| spring | `cubic-bezier(0.34, 1.32, 0.5, 1)` | size, position, scale |
| out | `cubic-bezier(0.2, 0.8, 0.2, 1)` | fades, colour, glow |
| in | `cubic-bezier(0.5, 0, 0.75, 0)` | things that leave |

Camera and waves use a spring in `requestAnimationFrame`, with stiffness `k` and damping ratio `z`: `v += ((target - x) * k - v * 2 * sqrt(k) * z) * dt; x += v * dt`, `dt` capped at 33 ms. The loop stops when everything is at rest.

## Shelf

Two rows, filled column by column (item `i` is in column `floor(i / 2)`, row `i % 2`). Sizes on the 1920 × 1080 stage: tile 168 × 296 with its title, column step 196, gap 28, hero 760 × 606, stretched tile 240 wide.

- **Selected tile** grows into the hero in its own column.
- **Its column mate** stretches over both rows, 240 wide. It sits to the right of the hero when the hero is the top item, and to the left when it is the bottom one.
- **A last item without a mate** is always stretched over both rows, so no column ever has an empty cell.
- **Columns after the selection** shift right by a constant amount. Columns before it do not move. Nothing changes row or order.
- Tile size and position: 460 ms spring. Poster to backdrop: 320 ms fade.
- After 380 ms at rest: title and thumbnail rise in, a light sweep crosses once (900 ms), the floating label pops (380 ms spring), the violet glow breathes (2.4 s, alternating).
- Hover on another tile: lifts 8 px, scale 1.04, 220 ms.
- Stretched tiles crop the poster to the middle (`object-fit: cover`); the title below stays complete.
- Keys: ← → move one column, ↑ ↓ move within the column.

**Camera.** One transform on the track. The target centers the hero, clamped to the ends of the shelf. `k` 150, `z` 0.82.

**Performance.** Render only the columns near the view (about 14) and animate only tiles whose slot changed.

## Waves

Two wide, low sine waves behind the shelf. One crest per 1920 px, amplitude 24 and 17, with a very small second harmonic (0.06 and 0.05).

- They move **only sideways**. On their own they drift slowly all the time, one period in 64 s (back) and 42 s (front), linear. Selecting a tile or changing the section adds a quick push on top. No vertical motion and no overshoot.
- Each selection pushes them against the direction of travel: `min(620, 240 + 60 * columns moved)` px, times 1 for the back wave and 1.7 for the front one. A section change counts as 5 columns.
- `k` 9 (back) and 12 (front), `z` 1. The push glides to rest in about 2 s. Repeated selections add up.
- Transform only: each wave is three periods wide, and drift and push both wrap at 1920.

## Bubbles

- They rise all the time, 14 to 24 s each, linear, fading in and out.
- **Guest bubble.** When a bubble starts a new trip it has a 1 in 60 chance of carrying `design/brand/claude-bubble.png`. One at a time, 84 px, 18 s, from the wave area up to just under the posters, between the dock and the corner hints. It drifts a little from side to side, the figure tilts ±9°, and it pops at the end (scale 1.3 and fade). Decorative: no pointer events, hidden from assistive technology.

## Press

Down: scale 0.955 (tiles), 0.95 (options), 0.9 (player buttons) in 90 ms. Release: spring back.

## Opening a movie or show

View Transitions API, 520 ms, `cubic-bezier(0.3, 1.18, 0.5, 1)`. Three shared elements: backdrop, thumbnail to poster, title. The rest of the page rises 26 px in 460 ms, staggered by 40 to 50 ms, starting at 120 ms. The art flies below the rest of the screen, so the text, buttons and corners are seen rising over it. Back runs the same transition in reverse. Without the API, a 300 ms fade.

## Sections

The shelf leaves 140 px towards the side (170 ms, in) and the new one enters from the other (420 ms, spring). The dock's dot slides to the new icon (420 ms) and the icon hops (520 ms).

## Menus and panels

Scrim 220 ms. Panel from scale 0.94 and 24 px lower, 440 ms spring. Quick rail from the left, 80 ms later. Options rise one by one: 100 ms, then 35 ms apart. Closing takes 200 ms with no stagger.

## Player

- Controls hide after 3 s without input: they slide out 40 px and fade. Any input brings them back.
- Play and pause swap with a 360 ms pop. ±10 s shows a soft ripple on that side (600 ms).
- Up next enters from the right (520 ms spring), with a ring that empties in 10 s.
- The player never uses a view transition, because the page is transparent over the video. It fades in 360 ms.

## Status

The corner has two parts, each with a small line below: the library ("33 movies · 6 shows", then "All scanned" or "Scanning · 3 of 12") and Mova itself ("Up to date" or "Update available", then the version). There is no meter, unlike in the mockups.

The corner comes to life at two moments only: when Mova starts and when a video is left. If something needs review, the bell rings once (700 ms) and its count pops. Moving around, scans and edits never repeat it. New badges on the shelf pop in (420 ms).

## Reduced motion

Motion is on by default (`data-motion="on"`), even when Windows has its animations off; Settings can turn it off or make it follow Windows. With `data-motion="off"`, or `system` with Windows animations turned off: every change is instant, waves and bubbles are still, and there are no guests. Selection stays fully visible.
