// What the owner likes, for every screen that depends on it.

import { setPreferences, type Preferences } from "#lib/api/settings.ts";
import { notify } from "#lib/nav/notice.svelte.ts";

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
  motion: "on",
  showKeys: false,
});

export const preferences = () => current;
export const loadPreferences = (saved: Preferences) => (current = saved);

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
