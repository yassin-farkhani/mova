# PosterCard

A film as a glossy 2:3 tile in a cased frame: the poster fills it, a faint glass gloss crosses the top, a soft shade sits at the bottom, and a 1 px light edge outlines it.

- Shelf tiles carry no text: the title and meta appear in the caption bubble of the selected tile. Rows elsewhere (saga pages, search) may show title and meta below with `.mova-poster__text`.
- Sizes: `tile-w` (176–184 px) in shelves, `tile-w-lg` on film pages. Radius `radius-tile`.
- On the art: one badge top-left (New lime, Review orange) and the progress bar at the bottom (violet gloss in a dark well) for films between 5% and 95%.
- Selected: see Selection. Posters load progressively: a `solid-3` tile first, the cached w342 image fades in over `duration-base`.
- No poster: a solid tile with the film icon and the title in Exo 2 Italic.
