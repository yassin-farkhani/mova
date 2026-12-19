# Materials

Four materials, each with one job. Mixing them is what gives a screen depth; never build a whole screen from one.

- **Solid** (`.mova-solid`): petrol gradient `solid-2` → `solid`, `line` edge, `shadow-2` and `bevel-soft`. For content you read: Continue watching, info blocks, setting rows.
- **Glass** (`.mova-glass`): `glass` with a `glass-shine` top sheen, `glass-edge` border, `shadow-3`, and `backdrop-filter: blur(18px) saturate(140%)`. For chrome that floats: top bar pills, the dock, hint pills, menus, dialogs. `.mova-glass--strong` for menus and dialogs. Over video use `.mova-glass--video`: no blur (the WebView can't see the picture), denser `overlay`.
- **Gloss** (`.mova-gloss` plus `--accent`, `--lime`, `--rose`, `--orange`): a vertical colour gradient, a curved specular highlight on the top half and `bevel`. For things you press or that mark identity: buttons, chips, badges, the play button, the dock icons.
- **Well** (`.mova-well`): sunken `well` with `well-inset`. For inputs, tracks and toggles.
- Budget: blur on at most 6 surfaces per screen, none larger than a third of the screen, none animated in size.
