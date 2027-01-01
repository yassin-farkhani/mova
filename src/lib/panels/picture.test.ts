import assert from "node:assert/strict";
import { test } from "node:test";
import { crop } from "./picture.ts";

test("a picture is cut to its middle and never enlarged", () => {
  // Too wide for a poster: the sides go.
  assert.deepEqual(crop(3000, 1200, [400, 600]), { x: 1100, y: 0, w: 800, h: 1200, width: 400, height: 600 });
  // Small, and already of the right shape.
  assert.deepEqual(crop(200, 300, [400, 600]), { x: 0, y: 0, w: 200, h: 300, width: 200, height: 300 });
});
