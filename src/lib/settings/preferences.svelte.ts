// What the owner likes, for every screen that depends on it.

import { setPreferences, type Preferences, type SubtitleStyle } from "#lib/api/settings.ts";
import { notify } from "#lib/nav/notice.svelte.ts";
import { OWN_STYLE } from "./subtitles.ts";

/** Until Rust has answered; the same as its defaults. */
let current: Preferences = $state.raw({
  skipExtras: true,
  hardwareDecoding: true,
  seekStep: 10,
  autoplayNext: true,
  countdown: 10,
  audioLanguage: "eng",
  subtitleLanguage: "eng",
  subtitlesOn: true,
  subtitleFolder: "",
  subtitleStyle: OWN_STYLE,
  motion: "on",
  musicFile: "",
  musicVolume: 30,
  soundVolume: 30,
  showKeys: false,
});

export const preferences = () => current;
export const loadPreferences = (saved: Preferences) => (current = saved);

export const preferSubtitles = (change: Partial<SubtitleStyle>) => prefer({ subtitleStyle: { ...current.subtitleStyle, ...change } });

export async function prefer(change: Partial<Preferences>) {
  const before = current;
  current = { ...current, ...change };
  try {
    await setPreferences(current);
  } catch (error) {
    current = before;
    notify(error);
  }
}
