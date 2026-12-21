# Selection

How Mova shows where you are. It is the main feedback of the whole interface and is shared by keyboard and mouse: hovering a selectable item selects it, a click is Enter. Shelf tiles are the exception: hover only highlights them, a click selects, and a click on the selected tile is Enter.

- Every selectable element carries `.mova-ring`; `.is-selected` (set by the navigation code) or `:focus-visible` lights it with `glow` (a 2 px `accent-hi` rim plus a violet halo).
- Tiles add: lift 10 px and scale 1.09 with `ease-pop` over `duration-fast`, `shadow-3` plus `under-glow`, a `.mova-poster__floor` light pool, a `.mova-sweep` light pass over `duration-sweep` (once per selection), and a `.mova-caption` bubble with title and meta. The shelf gets `.mova-shelf--dim` so other tiles drop to 78% brightness. Direct neighbours get `.is-near-left`, `.is-near-right` or `.is-near-below` and step 8–10 px aside.
- Buttons add lift 2 px, scale 1.05 and `under-glow`; rows and menu items scale 1.02 with a faint violet ground.
- Exactly one lit item on screen. Text never changes weight.
- Reduced motion or Animations off: the lit state appears instantly, no sweep, no breathing.
