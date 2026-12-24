// Makes the sounds of the menus in static/sounds, from nothing but arithmetic:
// no recordings and no samples. Round, quiet tones in a large room, as in the
// console menus of the early 2000s: slow starts, no clicks, little treble. Run it after changing one:
// node scripts/menu-sounds.mjs

import { mkdirSync, writeFileSync } from "node:fs";

const RATE = 32000;
const OUT = new URL("../static/sounds/", import.meta.url);

/** The same noise every time, so the files only change when a sound does. */
let seed = 1;
const noise = () => {
  seed = (seed * 16807) % 2147483647;
  return (seed / 2147483647) * 2 - 1;
};

const silence = (seconds) => new Float64Array(Math.round(seconds * RATE));
/** From `a` to `b` as `t` goes from 0 to 1, by equal intervals as the ear hears them. */
const glide = (a, b, t) => a * (b / a) ** Math.min(1, Math.max(0, t));
/** Up smoothly in `attack` seconds, then fading to about a third every `decay` seconds. */
const bloom = (t, attack, decay) => (t < attack ? Math.sin((Math.PI / 2) * (t / attack)) ** 2 : Math.exp(-(t - attack) / decay));

/** A round tone: a sine with a little of its octave, gliding from one pitch to another. */
function tone(out, { at = 0, from, to = from, bend = 0.1, warmth = 0.12, attack = 0.02, decay, gain }) {
  let phase = 0;
  for (let i = Math.round(at * RATE); i < out.length; i++) {
    const t = i / RATE - at;
    phase += (2 * Math.PI * glide(from, to, t / bend)) / RATE;
    out[i] += gain * bloom(t, attack, decay) * (Math.sin(phase) + warmth * Math.sin(2 * phase));
  }
}

/** Air: noise through a narrow filter that moves along `path`, pairs of [second, hertz]. */
function air(out, { at = 0, path, width = 0.35, shape, gain }) {
  let low = 0;
  let band = 0;
  for (let i = Math.round(at * RATE); i < out.length; i++) {
    const t = i / RATE - at;
    const next = path.findIndex(([when]) => when > t);
    const [b, a] = next === -1 ? [path.at(-1), path.at(-1)] : [path[next], path[Math.max(0, next - 1)]];
    const pitch = a === b ? a[1] : glide(a[1], b[1], (t - a[0]) / (b[0] - a[0]));
    const f = 2 * Math.sin((Math.PI * pitch) / RATE);
    low += f * band;
    band += f * (noise() - low - width * band);
    out[i] += gain * shape(t) * band;
  }
}

/** Up and down again within `length` seconds, softly. */
const swell = (length, peak) => (t) => (t >= length ? 0 : t < peak ? Math.sin((Math.PI / 2) * (t / peak)) ** 2 : Math.cos((Math.PI / 2) * ((t - peak) / (length - peak))) ** 2);

/** The room: echoes that feed themselves, a little different in each ear. */
function room(dry, { size, wet }) {
  return [0, 23].map((spread) => {
    const sum = new Float64Array(dry.length);
    for (const delay of [1116, 1277, 1422, 1557]) {
      const length = Math.round(((delay + spread) * RATE) / 44100);
      const line = new Float64Array(length);
      let soft = 0;
      for (let i = 0; i < dry.length; i++) {
        const heard = line[i % length];
        // Each time round it loses some of its treble, as off a wall.
        soft = heard * 0.7 + soft * 0.3;
        line[i % length] = dry[i] + soft * size;
        sum[i] += heard / 4;
      }
    }
    for (const delay of [556, 225]) {
      const length = Math.round(((delay + spread) * RATE) / 44100);
      const line = new Float64Array(length);
      for (let i = 0; i < sum.length; i++) {
        const old = line[i % length];
        const now = sum[i];
        line[i % length] = now + old * 0.5;
        sum[i] = old - now * 0.5;
      }
    }
    return dry.map((x, i) => x + sum[i] * wet);
  });
}

/** Takes the edge off: everything above `pitch` fades, twice over. */
function soften(sides, pitch) {
  const pass = 1 - Math.exp((-2 * Math.PI * pitch) / RATE);
  return sides.map((side) => {
    let once = 0;
    let twice = 0;
    return side.map((x) => {
      once += pass * (x - once);
      twice += pass * (once - twice);
      return twice;
    });
  });
}

function save(name, [left, right], peak) {
  const count = left.length;
  // Nothing is left to click at the end.
  const tail = RATE * 0.06;
  const ending = (i) => Math.min(1, (count - 1 - i) / tail);
  const loudest = Math.max(...[left, right].map((side) => side.reduce((most, x, i) => Math.max(most, Math.abs(x * ending(i))), 0)));
  const file = Buffer.alloc(44 + count * 4);
  file.write("RIFF", 0);
  file.writeUInt32LE(36 + count * 4, 4);
  file.write("WAVEfmt ", 8);
  file.writeUInt32LE(16, 16);
  file.writeUInt16LE(1, 20);
  file.writeUInt16LE(2, 22);
  file.writeUInt32LE(RATE, 24);
  file.writeUInt32LE(RATE * 4, 28);
  file.writeUInt16LE(4, 32);
  file.writeUInt16LE(16, 34);
  file.write("data", 36);
  file.writeUInt32LE(count * 4, 40);
  [left, right].forEach((side, ear) => side.forEach((x, i) => file.writeInt16LE(Math.round(((x * ending(i)) / loudest) * peak * 32767), 44 + i * 4 + ear * 2)));
  writeFileSync(new URL(`${name}.wav`, OUT), file);
  console.log(`${name}.wav`, `${(count / RATE).toFixed(2)} s`, `${Math.round(file.length / 1024)} KB`);
}

mkdirSync(OUT, { recursive: true });

// From one thing to the next: a drop, short enough to repeat.
const move = silence(0.36);
tone(move, { from: 587, to: 523, bend: 0.06, attack: 0.012, decay: 0.045, gain: 1 });
save("move", soften(room(move, { size: 0.6, wet: 0.45 }), 1800), 0.13);

// Yes: two tones that climb, the second out of the first.
const confirm = silence(1);
tone(confirm, { from: 392, attack: 0.022, decay: 0.12, gain: 0.7 });
tone(confirm, { at: 0.085, from: 587, attack: 0.03, decay: 0.19, gain: 0.75 });
tone(confirm, { from: 196, attack: 0.03, decay: 0.16, gain: 0.35 });
save("confirm", soften(room(confirm, { size: 0.82, wet: 0.7 }), 2000), 0.24);

// Back: the same two, falling.
const back = silence(0.9);
tone(back, { from: 523, attack: 0.02, decay: 0.09, gain: 0.6 });
tone(back, { at: 0.08, from: 392, to: 349, bend: 0.14, attack: 0.03, decay: 0.16, gain: 0.75 });
save("back", soften(room(back, { size: 0.78, wet: 0.65 }), 1700), 0.2);

// To another section: a breath of air that passes, over a low tone.
const section = silence(1);
air(section, { path: [[0, 300], [0.22, 1100], [0.5, 380]], width: 0.9, shape: swell(0.5, 0.22), gain: 0.5 });
tone(section, { from: 220, to: 294, bend: 0.3, attack: 0.14, decay: 0.16, gain: 0.55 });
save("section", soften(room(section, { size: 0.8, wet: 0.65 }), 1600), 0.2);
