// The two waves behind the shelf (design/motion.md, Waves). They only move
// sideways: a slow drift of their own, in CSS (World.svelte), and on top of it
// the push of a selection or a section change, which glides to rest.
import { motionOn, spring, SpringLoop } from "./motion.ts";

/** One crest per period. Drift and push each wrap after one, so a wave is drawn a
    period wider than both together. */
export const PERIOD = 1920;
export const DRAWN = PERIOD * 3;
export const HEIGHT = 300;

export const WAVES = [
  { base: 116, amplitude: 24, harmonic: 0.06, phase: 0.4, push: 1, k: 9, drift: 64 },
  { base: 170, amplitude: 17, harmonic: 0.05, phase: 2.6, push: 1.7, k: 12, drift: 42 },
] as const;

/** A section change pushes the waves like moving this many columns. */
export const SECTION_COLUMNS = 5;

export function wavePath({ base, amplitude, harmonic, phase }: (typeof WAVES)[number]): string {
  let path = "";
  for (let x = 0; x <= DRAWN; x += 24) {
    const t = (x / PERIOD) * Math.PI * 2;
    const y = base + amplitude * Math.sin(t + phase) + amplitude * harmonic * Math.sin(2 * t + phase * 2);
    path += `${x ? " L" : "M"}${x} ${y.toFixed(1)}`;
  }
  return path;
}

const springs = WAVES.map((w) => spring(w.k, 1));
let draw: ((offsets: number[]) => void) | undefined;
const loop = new SpringLoop(springs, () => draw?.(springs.map((s) => ((s.x % PERIOD) + PERIOD) % PERIOD)));

/** Connects the waves on screen; `render` gets each wave's offset, from 0 to one period. */
export function attachWaves(render: (offsets: number[]) => void): () => void {
  draw = render;
  loop.jump();
  return () => {
    if (draw !== render) return;
    loop.stop();
    draw = undefined;
  };
}

/** Pushes the waves against a move of `columns` in `direction`. Repeated pushes add up. */
export function pushWaves(direction: number, columns: number) {
  if (!motionOn()) return;
  const distance = Math.sign(direction) * Math.min(620, 240 + 60 * columns);
  springs.forEach((s, i) => (s.to += distance * WAVES[i].push));
  loop.go();
}
