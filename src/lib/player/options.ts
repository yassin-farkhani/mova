// mpv options, from "Player defaults" in CLAUDE.md and the owner's settings.

import type { Preferences } from "#lib/api/settings.ts";
import { allCodes } from "#lib/settings/languages.ts";
import { subtitleOptions } from "#lib/settings/subtitles.ts";

/** `fonts` is where Exo 2 is, in a form mpv can read. */
export const mpvOptions = (preferences: Preferences, fonts: string): Record<string, string | number | boolean> => ({
  vo: "gpu-next",
  // d3d11va on the Iris Xe; falls back to software decoding where unsafe.
  hwdec: preferences.hardwareDecoding ? "auto-safe" : "no",
  "keep-open": "yes",
  "force-window": "yes",
  idle: "yes",
  ...(preferences.audioLanguage && { alang: allCodes(preferences.audioLanguage) }),
  ...(preferences.subtitleLanguage && { slang: allCodes(preferences.subtitleLanguage) }),
  // Not by hiding them: S picks a track, and it has to show.
  ...(!preferences.subtitlesOn && { sid: "no" }),
  "sub-visibility": "yes",
  "sub-auto": "fuzzy",
  ...(preferences.subtitleFolder && { "sub-file-paths": preferences.subtitleFolder }),
  "sub-fonts-dir": fonts,
  ...subtitleOptions(preferences.subtitleStyle),
  "hr-seek": "yes",
  // The page draws every control and handles every key and click.
  "osd-level": 0,
  "input-default-bindings": "no",
  "input-vo-keyboard": "no",
  "input-cursor": "no",
  "cursor-autohide": "no",
});

/** Seconds moved by ← and → with Shift; without it, the owner chooses. */
export const SEEK_STEP_LONG = 60;
/** Volume moved by ↑ and ↓, in percent. */
export const VOLUME_STEP = 5;
