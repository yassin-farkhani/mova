Mova is a personal movie and show library and player for Windows. Its look is **Dark Aero at dusk**: a small, bright digital world in a dark lilac evening. Think of a game-console home screen from an optimistic 2010, reimagined for a modern laptop: glossy objects you want to press, dark smoked glass, violet light that pools and drifts, bubbles rising slowly through plum and lilac air. Dusk (dark) is the default and the reference for every decision; Daylight (light) is defined in the tokens but parked.

> **In this repo:** `tokens.json` / `tokens.css` (tokens), `components.css` (component classes, `mova-`), `screens.css` (screen classes used by the mockups), `components/*.md` (one note per component), `mockups/*.html` (every screen at 1920 × 1080, open in a browser), `screens/*.png` (the same screens as pictures), `brand/icons/` (the icon palette, 35 PNG), `brand/logo/` (mark, wordmark, lockup), `fonts/` (Exo 2, only for opening the mockups; the app imports `@fontsource-variable/exo-2`). Where this file mentions "assets" or asset groups, they are the files in `brand/`. **The mockups are the spec for layout**: where the Layout section below differs from them (it predates the Switch-style composition), follow the mockups. UI copy says "movies", not "films".

## Principles

1. **A world, not a dashboard.** Every screen but the player sits in the living World background. Content floats in it as objects with weight, light and shadow.
2. **Three materials, used on purpose.** Solid charcoal-lilac for what you read, dark glass for chrome that floats, gloss for what you press. Never a whole screen of one material, never generic frosted panels everywhere.
3. **The selection is lit.** The selected thing rises, grows a little, catches a violet rim light, casts light below it and gets a caption; the rest dims and steps aside. Never just an outline.
4. **Colour has a job.** Dark lilac and plum carry the mood; violet is light and action; lime is new; orange needs your choice; rose is sagas; a touch of aqua sparkles on water. Posters bring the rest.
5. **Quick before pretty.** Feedback starts the frame you press; motion is short and springy, ambience is slow and quiet, and all of it can be turned off.
6. **Original.** The mood comes from late-2000s console menus and Frutiger Aero, but Mova copies no logos, characters, icons, sounds, typefaces, names or layouts from Nintendo or anyone else.

## Content

- English UI, sentence case ("Continue watching", "Use this match"). Uppercase only in menu headers.
- Short, warm and literal; no exclamation marks, no emoji. "5 to review", "Resume from 4:07 · 8 min left", "The video file stays on your disk."
- Meta joined with " · ". Runtimes "12 min", "1 h 42 min"; timecodes "4:07", "1:02:14".
- Always "film", never "movie". A folder of films is a "saga".
- Enter's hint says what it will do: Play, Open saga, Use match, Change.

## Colour

| Role | Tokens |
| --- | --- |
| Ambient world | `abyss`, `night`, `dusk`, `dusk-hi`, `caustic`, `bubble`, `dot` |
| Solid surfaces | `solid`, `solid-2`, `solid-3`, `graphite`, `well` |
| Glass | `glass`, `glass-strong`, `glass-edge`, `glass-shine` |
| Text | `text`, `text-muted` (4.5:1 on night, every solid and glass), `text-faint` (disabled only) |
| Light and action | `accent`, `accent-hi`, `accent-top`, `accent-deep`, `on-accent`, `focus`, `focus-glow`, `ice`, `aqua` (sparkle), `silver` |
| Meanings | `lime` new, `orange` needs your choice, `rose` sagas, `success`, `danger`, with their `-deep` and `on-` pairs |
| Over video | `overlay`, `scrim`, `on-video`, `on-video-muted`, `track-on-video`, `buffer-on-video`, `pearl` |

- Luminous colours live in highlights, rims, indicators and interactive things, not in large fills. No neon, no RGB.
- Gloss is always a pair: `X` on top, `X-deep` at the bottom, `on-X` for what sits on it.
- Components read only tokens, so a light theme is a token swap, not a second stylesheet.

## Materials

- **Solid** (`.mova-solid`): charcoal-lilac gradient, `line` edge, `shadow-2`, `bevel-soft`. Continue watching, info blocks, setting rows.
- **Glass** (`.mova-glass`): `glass` plus a `glass-shine` sheen, `glass-edge`, `shadow-3`, `backdrop-filter: blur(18px) saturate(140%)`. Top bar pills, the dock, hint pills; `--strong` for menus and dialogs.
- **Gloss** (`.mova-gloss--accent|lime|rose|orange`, `.mova-btn`, chips): colour gradient, a curved white highlight over the top half, `bevel` (bright lip, dark lower edge). Buttons, badges, icons, the play button.
- **Well** (`.mova-well`): sunken `well` with `well-inset`. Inputs, tracks, toggles.
- Over video, glass loses its blur (`.mova-glass--video`): the WebView cannot see the picture.

## World

- `.mova-world` fills every non-player screen: a dusk gradient from lilac to near-black plum, two drifting light pools, a band of waves at the bottom, a masked dot grid and up to twelve bubbles.
- `data-ambient` gives each screen its own water: library (dusk lilac and plum), `saga` (a rose tide), `calm` (settings, match), `setup` (first run, brighter centre). A `__tint` pool takes the selected film's dominant colour.
- Content always reads first: text keeps its contrast on `night`, and nothing in the world is brighter than a selected item.

## Light and selection

- Selectable things carry `.mova-ring`; `.is-selected` or `:focus-visible` lights them with `glow` (a pale-violet rim and a violet halo).
- Tiles: lift 10 px, scale 1.09, `shadow-3` plus `under-glow`, a light pool below, one `.mova-sweep` light pass, a white caption bubble with title and meta; other tiles dim to 78% (`.mova-shelf--dim`) and neighbours step 8–10 px aside.
- Buttons: lift 2 px, scale 1.05, `under-glow`. Rows and menu items: scale 1.02 and a faint violet ground.
- Hover equals selection (the mouse moves the light), except on shelves: there hover only highlights a tile and a click selects it. Pressed sinks and inverts the bevel for `duration-press`.

## Type

One family, **Exo 2** (SIL Open Font License 1.1), bundled as two variable woff2 files (upright and italic, weights 100–900). It stands in for **Aero** by Nirmal Biswas, the techno italic Mova is styled after: Aero is donationware and cannot ship in a public repository without the author's permission, so Exo 2 Italic 800–900 takes its place. Its squared, forward-leaning forms are the closest open match.

- **Display** (`--font-display`): Exo 2 Italic 800. Titles, section heads, the caption bubble, big numbers, the player and dialog titles.
- **UI** (`--font-ui`): Exo 2 upright. 500 body, 600 meta, 700 labels, titles and keycaps. Clocks and timecodes use tabular figures (`font-variant-numeric: tabular-nums`).
- If Aero is ever licensed for the repo, put it first in `--font-display` only; nothing else changes.

| Style | Size / line | Use |
| --- | --- | --- |
| `type-display-xl` | 72 / 76 | Film and saga titles |
| `type-display-lg` | 44 / 50 | Screen titles ("All films") |
| `type-display-md` | 28 / 34 | Sections, dialogs, player title |
| `type-caption` | 20 / 24 | Caption bubble |
| `type-title`, `type-body`, `type-label` | 17, 17, 16 | Rows, overviews, buttons |
| `type-secondary`, `type-meta`, `type-key`, `type-time` | 14, 13, 12, 18 | Meta, chips, keycaps, timecodes |

## Shape and depth

- Radii: `radius-tile` posters, `radius-md` rows and menu items, `radius-lg` panels, menus and the dock, `radius-xl` hero panels and dialogs, `radius-pill` every control.
- Depth comes in layers: `shadow-1/2/3` for elevation, `bevel` and `bevel-soft` for material edges, `well-inset` for sunken parts, `glow` and `under-glow` for light.

## Iconography

- **Icons** (GlossyIcon component, Icons assets): Mova's icon palette, 35 volumetric, colourful icons in four sets — navigation, playback and media, library and management, UI and system. Each is a 128 px PNG with a transparent background; the drawing fills about 96 px of it. They are the default icon wherever an icon is 32 px or larger: the dock, menus, quick settings, the player controls, empty states and first run. They carry no baked shadow; add `drop-shadow` in CSS.
- **Line icons** (Icon component, Line icons assets): 24 px, 2 px round strokes, `currentColor`. Only where an icon sits inside text-sized UI under 32 px: window buttons, chevrons, chips, keycaps.

## Logo

- The **mark** is a lilac-to-rose bubble holding a light, outlined "m"; the **wordmark** is "Mova" in rounded letters with the same aqua → violet → rose gradient and a pale rim. Both are images (Logo assets): the wordmark is never typed in Exo 2.
- Lockup: mark on the left, wordmark on the right, as in `mova-logo.png`. The mark alone stands for the app: window and taskbar icon, the top-left of the library, the first-run screen.
- Keep clear space of half the mark's width around both. Do not recolour, outline, stretch or put either on a busy photo.
- The app icon for Tauri is generated from `mova-mark.png` (829 px square, transparent).

## Layout (library home, 1920 × 1080)

- Top bar (72 px): Mova mark and wordmark; page dots in a glass pill, centred; library status in a glass pill (film count and whether the library is up to date, or the scan's progress while scanning) with the review count; glass window buttons. No clock. The frame is off, as in Onda.
- Left column (456 px): Continue watching on solid charcoal-lilac (a featured card plus two rows), then a glass summary with counts and "5 need your choice".
- Shelf: "All films" title, a glossy segmented filter and sort; two rows of 184 px tiles scrolling horizontally, fading out at the right edge, with a glass arrow. Every tile shows its title (and year) under the poster in compact 15 px UI type; the selected film adds a floating label with more.
- Bottom: hint pills in both corners, the glossy NavDock centred. Ctrl+Tab and Ctrl+Shift+Tab switch sections.
- Other screens share the top bar, dock and hint pills but not the composition: the film page is cinematic, the saga page is a path through its films, settings is dense, first run is centred and ceremonial.

## Motion

| Kind | What | Timing |
| --- | --- | --- |
| Navigation | Shelf pages slide horizontally; film and saga pages enter with depth (scale 0.96 → 1 plus fade) from the tile that opened them; back slides the other way | `duration-screen`, `ease-out` |
| Selection | Lift, scale, light, caption, neighbours stepping aside; one sweep | `duration-fast` with `ease-pop`; sweep `duration-sweep` |
| Micro | Press sinks, hover brightens, toggles slide, menus rise 12 px and fade, play/pause icons swap with a 0.9 → 1 pop | `duration-press` to `duration-base` |
| Ambient | Light pools drift, waves sway, bubbles float up and fade | `duration-drift` and per-bubble 13–25 s, `ease-drift` |

- Transform and opacity only. Never animate blur, shadows on large areas or layout.
- Settings › Appearance › Animations: Follow Windows (default), Always on, Off; plus "Ambient animations" on its own. `data-motion="system|on|off"` on `<html>`.

## Player

- The film always comes first: no world, no bubbles, no blur. Smoked glass (`overlay`) controls, violet light on the seek fill and play button only.
- Controls and cursor hide after `duration-idle`; top slides up and bottom down 12 px as they fade. Menus rise from the dock. Volume changes show a small bubble with the percentage.
- Subtitles are drawn by mpv under the controls.

## Performance

- Blur on at most six surfaces per screen, none wider than a third of the screen, none resized while blurred.
- The World uses gradients and transforms only; at most two pools and twelve bubbles; nothing animates in the player.
- Posters load progressively (a solid tile, then the cached image fades in). Large images are decoded off the main thread and sized to their tile.

## Accessibility

- Text 4.5:1 on its ground; rims, edges that matter and icons 3:1. Targets at least 44 px (`control-h` 48).
- Every action works from the keyboard; native buttons, inputs and range inputs under the skin; `aria-label` on icon-only buttons; glossy icons carry `role="img"` and a label.
- Reduced motion and Animations off stop ambient motion and sweeps and make state changes instant; selection stays fully visible without motion.

## Using it

- Load `tokens.css`, then `components/bundle.css`. Put `class="mova-root"` on the app shell, `.mova-world` as each screen's first child, and `data-theme` and `data-motion` on `<html>`.
- Components are CSS classes prefixed `mova-`; each component's README has its rules. Use token variables only.
- In the Mova repo, `design/` keeps these files and `src/lib/styles/` holds copies, as in Onda.
