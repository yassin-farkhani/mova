# World

The living background behind every screen except the player. It replaces flat grounds: a deep dusk of plum and lilac, with drifting light pools, a band of waves at the bottom, a fine dot grid and a few floating bubbles.

- Markup: `.mova-world` as the first child of the screen, absolutely filling it, with `__pool` (2 at most), an optional `__tint`, `__waves`, `__dots` and up to 12 `.mova-bubble`s.
- `data-ambient` varies it per screen: none (library: dusk lilac and plum), `saga` (a rose tide), `calm` (settings, match: quieter, no tint), `setup` (first run: brighter violet centre).
- `__tint` is a soft pool in the selected film's dominant colour, placed behind the selection; it cross-fades over `duration-screen`.
- Performance: no filters or blur on the world; animate only `transform` and `opacity`; at most 12 bubbles and 2 pools; everything stops under reduced motion or Animations off.
- Never behind video. Never brighter than the content: text must keep 4.5:1 on `night` and on every surface above it.
