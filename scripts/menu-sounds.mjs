// Makes the sounds of the menus in static/sounds, from nothing but arithmetic:
// no recordings and no samples. Short, round pops, clean and playful, and never
// loud: nothing starts with a click or has much treble. Run it after changing one:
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

/** A pop: a sine that glides from one pitch to another, with a short knock two octaves up, as wood has. */
function pop(out, { at = 0, from, to = from, bend = 0.03, knock = 0.15, attack = 0.005, decay, gain }) {
  let phase = 0;
  for (let i = Math.round(at * RATE); i < out.length; i++) {
    const t = i / RATE - at;
    phase += (2 * Math.PI * glide(from, to, t / bend)) / RATE;
    out[i] += gain * bloom(t, attack, decay) * (Math.sin(phase) + knock * Math.exp(-t / 0.012) * Math.sin(4 * phase));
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

// From one thing to the next: a tap, over before the next one.
const move = silence(0.16);
pop(move, { from: 760, to: 620, bend: 0.025, attack: 0.004, decay: 0.018, gain: 1 });
save("move", soften(room(move, { size: 0.3, wet: 0.12 }), 3200), 0.14);

// Yes: a bubble that rises into a small bright note.
const confirm = silence(0.5);
pop(confirm, { from: 440, to: 660, bend: 0.04, decay: 0.03, gain: 0.8 });
pop(confirm, { at: 0.07, from: 830, to: 880, bend: 0.02, decay: 0.075, gain: 0.8 });
save("confirm", soften(room(confirm, { size: 0.45, wet: 0.2 }), 3400), 0.22);

// Back: the bubble again, sinking.
const back = silence(0.4);
pop(back, { from: 660, to: 587, bend: 0.03, decay: 0.025, gain: 0.7 });
pop(back, { at: 0.06, from: 494, to: 392, bend: 0.05, decay: 0.05, gain: 0.85 });
save("back", soften(room(back, { size: 0.4, wet: 0.18 }), 2800), 0.2);

// To another section: a breath of air that passes.
const section = silence(1);
air(section, { path: [[0, 300], [0.22, 1100], [0.5, 380]], width: 0.9, shape: swell(0.5, 0.22), gain: 0.5 });
save("section", soften(room(section, { size: 0.8, wet: 0.65 }), 1600), 0.15);
