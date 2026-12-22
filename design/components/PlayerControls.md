# PlayerControls

The overlay drawn by the WebView over mpv's video. The film always comes first: no bubbles, no world, no blur.

- Always Night (`data-theme="dark"` on the player root). Smoked glass (`overlay`) with a faint top sheen and `glass-edge`; never `backdrop-filter`, since the WebView cannot see the video.
- Top: back button, title in Exo 2 Italic, one meta line. Bottom: Skip intro (only during a marked intro), the SeekBar, then the dock: volume left; back 10 s, the 76 px violet play/pause (the other buttons are 58 px, all smaller than in the mockups, to leave the film alone) and forward 10 s centred; audio, subtitles, fullscreen right. A toggle that is on gets a violet tint.
- Motion: after `duration-idle` the top slides up 12 px and the bottom down 12 px while fading over `duration-base`; the cursor hides. Any input brings them back at once. Play/pause swaps its icon with a quick scale (0.9 → 1) over `duration-fast`. Volume changes show a small glass bubble with the percentage.
