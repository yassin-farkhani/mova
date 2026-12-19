# TrackMenu

Audio and subtitle lists that rise from the dock: smoked glass, `radius-lg`, `shadow-3`. They open with a 12 px rise and fade over `duration-base` and close faster.

- Items: a check column, name in 16/800, detail in 13/700 (codec · channels · source). The current track has the check and an `accent-hi` name; the selected row gets a faint violet ground, scale 1.02 and the rim light.
- External subtitle files sit below a separator with the file name as detail. Enter picks; Esc closes. A opens Audio, S opens Subtitles.
- On normal screens use `.mova-menu--surface` (strong glass).
