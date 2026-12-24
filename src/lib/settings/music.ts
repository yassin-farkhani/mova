// The background music: a file of the owner's, in a loop, that fades away while a
// video is open.

import { openMusic } from "#lib/api/settings.ts";
import { notify } from "#lib/nav/notice.svelte.ts";

const TICK_MS = 50;
/** How much the volume, from 0 to 1, moves per tick: in slowly, out quickly. */
const RISE = 0.008;
const FALL = 0.04;

let audio: HTMLAudioElement | undefined;
let current = "";
let wanted = 0;
let fading: number | undefined;

function fade() {
  clearInterval(fading);
  if (!audio?.src) return;
  const music = audio;
  // Rejects when a pause comes first, which is fine, or with the error event below.
  if (wanted > 0 && music.paused) music.play().catch(() => {});
  fading = window.setInterval(() => {
    music.volume = music.volume < wanted ? Math.min(wanted, music.volume + RISE) : Math.max(wanted, music.volume - FALL);
    if (music.volume !== wanted) return;
    clearInterval(fading);
    if (wanted === 0) music.pause();
  }, TICK_MS);
}

async function load(file: string) {
  clearInterval(fading);
  audio?.pause();
  audio = undefined;
  if (!file) return;
  try {
    const address = await openMusic(file);
    if (file !== current) return;
    audio = new Audio(address);
    audio.loop = true;
    audio.volume = 0;
    audio.onerror = () => file === current && notify("Mova cannot play this music file");
    fade();
  } catch (error) {
    if (file === current) notify(error);
  }
}

/** `volume` is in percent; at 0 the music waits where it is. */
export function playMusic(file: string, volume: number) {
  wanted = volume / 100;
  if (file === current) return fade();
  current = file;
  void load(file);
}
