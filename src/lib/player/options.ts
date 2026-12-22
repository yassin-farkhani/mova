// mpv options, from "Player defaults" in CLAUDE.md.

export const MPV_OPTIONS: Record<string, string | number | boolean> = {
  vo: "gpu-next",
  // d3d11va on the Iris Xe; falls back to software decoding where unsafe.
  hwdec: "auto-safe",
  "keep-open": "yes",
  "force-window": "yes",
  idle: "yes",
  alang: "eng,en",
  slang: "eng,en",
  "sub-visibility": "yes",
  "sub-auto": "fuzzy",
  "hr-seek": "yes",
  // The page draws every control and handles every key and click.
  "osd-level": 0,
  "input-default-bindings": "no",
  "input-vo-keyboard": "no",
  "input-cursor": "no",
  "cursor-autohide": "no",
};

/** Seconds moved by ← and →, and with Shift. */
export const SEEK_STEP = 10;
export const SEEK_STEP_LONG = 60;
/** The next video is announced this many seconds before the end of the one that plays. */
export const COUNTDOWN = 10;
/** Volume moved by ↑ and ↓, in percent. */
export const VOLUME_STEP = 5;
