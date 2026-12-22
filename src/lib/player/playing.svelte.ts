// What the player shows, started from any screen. The screens stay where they
// are behind it, so leaving the player lands on the same spot.
//
// Saving progress comes with phase 4, in Rust: until then a video starts from
// the position the library has, and leaving it changes nothing.

import { videoPath } from "#lib/api/library.ts";
import { focusContent } from "#lib/nav/layers.svelte.ts";
import { notify } from "#lib/nav/notice.svelte.ts";
import { player } from "./player.svelte.ts";

export interface Playing {
  /** Of the video, from the Mova folder. */
  path: string;
  title: string;
  /** Small text over the title: "Night Harbor · S2 E5". */
  meta?: string;
  /** Where Esc goes back to. */
  back: string;
  /** Seconds. */
  start?: number;
}

let current: Playing | undefined = $state.raw();

export const playing = () => current;

export async function play(video: Playing) {
  if (current) return;
  try {
    const file = await videoPath(video.path);
    current = video;
    await player.open(file, video.start);
  } catch (error) {
    current = undefined;
    notify(error);
  }
}

export async function leavePlayer() {
  try {
    await player.stop();
  } catch (error) {
    notify(error);
  }
  current = undefined;
  // The screen takes the focus once it is visible again.
  requestAnimationFrame(focusContent);
}
