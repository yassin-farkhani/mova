# Icons

Mova's icon palette: freestanding, rounded objects lit from above, each with its own colour, in the spirit of a console home screen and without borrowing anyone's symbols. 35 icons in four sets.

- **Navigation**: home, library, all films, continue watching, sagas, search, settings.
- **Playback & media**: play, pause, resume, seek backward, seek forward, playback speed, fullscreen, volume, mute, audio tracks, subtitles.
- **Library & management**: details, favorites, new, unwatched, sort, filter, add folder, rescan library, review matches, edit metadata.
- **UI & system**: back, close, menu, confirm, more options, refresh, notifications.
- Files: the Icons asset group, one 128 px PNG each with a transparent background, named in kebab case (`continue-watching.png`). The drawing fills about 96 px, so icons of different shapes line up when shown at the same size.
- Sizes: 74 in the dock, 50 in menu options, 46 in quick settings, 40–48 in section headers and player controls, 96+ in empty states and first run. Do not show them above 128 px: they are raster.
- No baked shadow: `.mova-gicon` adds `drop-shadow(0 4px 5px rgba(6, 3, 12, 0.45))`.
- Under 32 px, inside text-sized UI (window buttons, chevrons, chips, keycaps), use the line icons instead.
- Decorative next to a visible label: `alt=""`. Alone in a button: `aria-label` on the button.
