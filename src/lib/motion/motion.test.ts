import { test } from "node:test";
import assert from "node:assert/strict";
import { atRest, spring, stepSpring, type Spring } from "./motion.ts";

const FRAME = 1 / 60;

/** Runs a spring to rest and returns the seconds it took and the furthest point it reached. */
function run(s: Spring) {
  let time = 0;
  let peak = s.x;
  while (!atRest(s) && time < 10) {
    stepSpring(s, FRAME);
    time += FRAME;
    peak = Math.max(peak, s.x);
  }
  return { time, peak };
}

test("a wave spring glides to rest without overshooting", () => {
  const s = { ...spring(9, 1), to: 620 };
  const { time, peak } = run(s);
  assert.ok(peak <= 620.3, `peak ${peak}`);
  assert.ok(time > 1.5 && time < 4, `took ${time} s`);
});

test("the camera spring overshoots once, slightly, and settles", () => {
  const s = { ...spring(150, 0.82), to: 196 };
  const { time, peak } = run(s);
  assert.ok(peak < 196 * 1.03, `peak ${peak}`);
  assert.ok(time < 1, `took ${time} s`);
});

test("the longest step stays stable", () => {
  const s = { ...spring(150, 0.82), to: 5000 };
  for (let i = 0; i < 300; i++) stepSpring(s, 0.033);
  assert.ok(atRest(s));
});
