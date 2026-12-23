// What the player shows, started from any screen. The screens stay where they
// are behind it, so leaving the player lands on the same spot.

import { chooseSubtitleFile, chooseTrack, endPlayback, saveVideoSubtitles, startPlayback, type VideoSubtitles } from "#lib/api/playback.ts";
import { library } from "#lib/library/library.svelte.ts";
import { sagasPlace, showsPages } from "#lib/library/places.svelte.ts";
import { videoAfter, videoAt, type Video } from "#lib/library/videos.ts";
import { focusContent } from "#lib/nav/layers.svelte.ts";
import { notify } from "#lib/nav/notice.svelte.ts";
import { preferSubtitles } from "#lib/settings/preferences.svelte.ts";
import { player } from "./player.svelte.ts";
import { folderOf, samePath } from "./tracks.ts";

export interface Playing extends Video {
  /** Where Esc goes back to. */
  back: string;
  /** Where it is on disk. */
  file: string;
}

let current: Playing | undefined = $state.raw();
const next = $derived(current && videoAfter(library.all, current.path));

export const playing = () => current;
export const upNext = () => next;

/** The loaded file and the timing of the video that plays. */
let subtitles: VideoSubtitles = { file: null, chosen: false, delay: 0 };

function keepSubtitles(change: Partial<VideoSubtitles>) {
  if (!current) return;
  subtitles = { ...subtitles, ...change };
  saveVideoSubtitles(current.path, subtitles).catch(notify);
}

/** `start` is in seconds; the beginning when missing. */
async function open(path: string, back: string, start?: number) {
  const video = videoAt(library.all, path) ?? { path, title: "", owner: path };
  const started = await startPlayback(path, video.owner);
  const opening = player.open(started, start);
  subtitles = started.subtitles;
  current = { ...video, back, file: started.file };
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
  const loaded = subtitles.file !== null && track?.file !== undefined && samePath(track.file, subtitles.file);
  if (subtitles.chosen !== loaded) keepSubtitles({ chosen: loaded });
  // The loaded file is only for this video, so the rest of the show keeps its choice.
  if (!loaded) chooseTrack(current.owner, { subtitle: track?.key ?? "off" }).catch(notify);
}

/** Subtitles from anywhere on the PC, for this video from now on. The film waits meanwhile. */
export async function loadSubtitle() {
  if (!current) return;
  const { path, file: video } = current;
  const waiting = !player.paused;
  try {
    if (waiting) await player.togglePause();
    const file = await chooseSubtitleFile(folderOf(subtitles.file ?? video));
    if (file && current?.path === path) {
      const known = player.tracks.subs.find((t) => t.file !== undefined && samePath(t.file, file));
      if (known) pickSubtitle(known.id);
      else {
        await player.addSubtitle(file, true);
        keepSubtitles({ file, chosen: true });
      }
    }
  } catch (error) {
    notify(error);
  }
  if (waiting && player.paused && current?.path === path) await player.togglePause();
}

/** Moves the subtitles of this video by some seconds; 0 puts them back. */
export function shiftSubtitles(step: number) {
  const delay = step === 0 ? 0 : Math.round((player.subtitleDelay + step) * 10) / 10;
  void player.setSubtitleDelay(delay);
  keepSubtitles({ delay });
}

/** For every video, as in Settings. */
export async function resizeSubtitles(size: number) {
  await preferSubtitles({ size });
  await player.restyle();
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
