# Icon

The line icons for small UI, under 32 px: window buttons, chevrons, chips and keycaps. Everything larger uses the icon palette (Icons). Inline SVG with `currentColor`, class `.mova-icon`.

- 24 px grid, 2 px stroke, round caps and joins. Filled only for transport (play, pause, previous, next) and the star.
- Sizes: 24 in buttons and the player, 34 in the large play button, 20 in tabs, 16 in chips, 14 in keycaps.
- They take the colour of their text; on gloss they take the gloss's `on-` colour.
- Icon-only buttons need `aria-label`. A status is never an icon alone.
- Sources: the Line icons asset group (drawn in grey for viewing; set `stroke` or `fill` to `currentColor` when inlining).
