// The short sounds of the menus. scripts/menu-sounds.mjs makes the files.

/** From the one that gives way to the one that wins, when a key press asks for several. */
const CUES = ["move", "confirm", "section", "back"] as const;
export type Cue = (typeof CUES)[number];

/** Held arrows move faster than this; each step would be noise. */
const GAP_MS = 60;
/** An audio device that stays open costs battery. */
const IDLE_MS = 20_000;

let volume = 0;
let context: AudioContext | undefined;
let files: Promise<Map<Cue, AudioBuffer>> | undefined;
let waiting: Cue | undefined;
let playedAt = 0;
let idle: number | undefined;

async function load(into: AudioContext) {
  const sounds = await Promise.all(CUES.map(async (cue) => [cue, await into.decodeAudioData(await (await fetch(`/sounds/${cue}.wav`)).arrayBuffer())] as const));
  return new Map(sounds);
}

/** In percent; 0 for silence. */
export function setCueVolume(percent: number) {
  volume = percent / 100;
  if (volume === 0 || context) return;
  context = new AudioContext();
  files = load(context);
  // Without its files Mova is only quieter.
  files.catch(() => {});
}

async function play(cue: Cue) {
  const now = performance.now();
  if (!context || !files || volume === 0 || now - playedAt < GAP_MS) return;
  playedAt = now;
  clearTimeout(idle);
  idle = window.setTimeout(() => void context?.suspend(), IDLE_MS);
  try {
    if (context.state === "suspended") await context.resume();
    const source = new AudioBufferSourceNode(context, { buffer: (await files).get(cue) });
    source.connect(new GainNode(context, { gain: volume })).connect(context.destination);
    source.start();
  } catch {
    // The same: a sound is never worth a message.
  }
}

/** Asks for a sound. One key press can select, open and change section: only the last of `CUES` is heard. */
export function cue(name: Cue) {
  if (waiting === undefined) {
    setTimeout(() => {
      if (waiting) void play(waiting);
      waiting = undefined;
    });
  } else if (CUES.indexOf(name) < CUES.indexOf(waiting)) return;
  waiting = name;
}
