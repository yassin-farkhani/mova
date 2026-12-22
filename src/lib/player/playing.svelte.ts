// What the player shows, started from any screen. The screens stay where they
// are behind it, so leaving the player lands on the same spot.

import { videoPath } from "#lib/api/library.ts";
import { library } from "#lib/library/library.svelte.ts";
import { sagasPlace, showsPages } from "#lib/library/places.svelte.ts";
import { videoAfter, videoAt, type Video } from "#lib/library/videos.ts";
import { focusContent } from "#lib/nav/layers.svelte.ts";
import { notify } from "#lib/nav/notice.svelte.ts";
import { player } from "./player.svelte.ts";

export interface Playing extends Video {
  /** Where Esc goes back to. */
  back: string;
}

let current: Playing | undefined = $state.raw();
const next = $derived(current && videoAfter(library.all, current.path));

export const playing = () => current;
export const upNext = () => next;

/** `start` is in seconds; the beginning when missing. */
async function open(path: string, back: string, start?: number) {
  const file = await videoPath(path);
  current = { ...(videoAt(library.all, path) ?? { path, title: "", owner: path }), back };
  await player.open(file, start);
}

/** Starts a video of the library, unless one is playing. */
export async function play(path: string, back: string, start?: number) {
  if (current) return;
  try {
    await open(path, back, start);
  } catch (error) {
    current = undefined;
    notify(error);
  }
}

export async function playNext() {
  if (!current || !next) return;
  const { owner, back } = current;
  try {
    await open(next.path, back);
    // The page behind goes on from here, not from where it was left.
    showsPages.delete(owner);
    sagasPlace.clear();
  } catch (error) {
    await leavePlayer();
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
