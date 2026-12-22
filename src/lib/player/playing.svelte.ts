// What the player shows, started from any screen. The screens stay where they
// are behind it, so leaving the player lands on the same spot.

import { chooseTrack, endPlayback, startPlayback } from "#lib/api/playback.ts";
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
  const video = videoAt(library.all, path) ?? { path, title: "", owner: path };
  const { file, choice } = await startPlayback(path, video.owner);
  const opening = player.open(file, choice, start);
  current = { ...video, back };
  await opening;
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

/** The end of a video and a key can ask for the next one together. */
let moving = false;

export async function playNext() {
  if (!current || !next || moving) return;
  moving = true;
  const { owner, back } = current;
  try {
    await open(next.path, back);
    // The page behind goes on from here, not from where it was left.
    showsPages.delete(owner);
    sagasPlace.clear();
  } catch (error) {
    await leavePlayer();
    notify(error);
  } finally {
    moving = false;
  }
}

/** The owner picks a track, for this movie or for the whole show. */
export function pickAudio(id: number) {
  const track = player.tracks.audio.find((t) => t.id === id);
  if (!current || !track) return;
  void player.setAudio(id);
  chooseTrack(current.owner, { audio: track.key }).catch(notify);
}

export function pickSubtitle(id: number | null) {
  const track = player.tracks.subs.find((t) => t.id === id);
  if (!current || (id !== null && !track)) return;
  void player.setSubtitle(id);
  chooseTrack(current.owner, { subtitle: track?.key ?? "off" }).catch(notify);
}

export async function leavePlayer() {
  try {
    await player.dispose();
    await endPlayback();
  } catch (error) {
    notify(error);
  }
  current = undefined;
  // The screen takes the focus once it is visible again.
  requestAnimationFrame(focusContent);
}
