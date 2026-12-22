import { test } from "node:test";
import assert from "node:assert/strict";
import { byColumns, cameraTarget, columnOf, GAP, MARGIN, neighbour, ROWS, slotOf, STEP, VIEW, visibleRange, type Slot } from "./slots.ts";

const layout = (selected: number, count: number): Slot[] => Array.from({ length: count }, (_, i) => slotOf(i, selected, count));

const covers = (s: Slot, x: number, y: number) => x >= s.x && x < s.x + s.w && y >= s.y && y < s.y + s.h;

/** Walks the shelf pixel by pixel: both rows are filled by exactly one tile, apart from the gaps between columns. */
function assertNoEmptyCells(selected: number, count: number) {
  const name = `${count} items, ${selected} selected`;
  const slots = layout(selected, count);
  const right = Math.max(...slots.map((s) => s.x + s.w));
  let gap = 0;
  for (let x = MARGIN; x < right; x++) {
    const [top, bottom] = ROWS.map((row) => slots.filter((s) => covers(s, x, row + 100)).length);
    assert.equal(top, bottom, `${name}: a cell is empty at x ${x}`);
    assert.ok(top <= 1, `${name}: tiles overlap at x ${x}`);
    if (top === 0) gap++;
    else {
      assert.ok(gap === 0 || gap === GAP, `${name}: a gap of ${gap} px ends at x ${x}`);
      gap = 0;
    }
  }
}

for (const count of [14, 15]) {
  const middle = Math.floor(count / 2);
  for (const [place, selected] of [["first", 0], ["middle", middle], ["last", count - 1]] as const) {
    test(`no empty cells: ${count} items, ${place} selected`, () => assertNoEmptyCells(selected, count));
  }
}

test("no empty cells for any selection in short lists", () => {
  for (let count = 1; count <= 9; count++) {
    for (let selected = 0; selected < count; selected++) assertNoEmptyCells(selected, count);
  }
});

test("the column mate sits to the right of a top hero and to the left of a bottom one", () => {
  assert.ok(slotOf(7, 6, 14).x > slotOf(6, 6, 14).x);
  assert.ok(slotOf(6, 7, 14).x < slotOf(7, 7, 14).x);
  assert.equal(slotOf(7, 6, 14).kind, "tall");
  assert.equal(slotOf(6, 7, 14).kind, "tall");
});

test("a last item without a mate is stretched unless it is the hero", () => {
  assert.equal(slotOf(14, 0, 15).kind, "tall");
  assert.equal(slotOf(14, 14, 15).kind, "hero");
  assert.equal(slotOf(13, 0, 14).kind, "tile");
});

test("columns before the selection stay put and the ones after it shift by a constant", () => {
  const count = 15;
  for (let selected = 0; selected < count; selected++) {
    const shifts = new Set<number>();
    layout(selected, count).forEach((s, i) => {
      const home = MARGIN + columnOf(i) * STEP;
      if (columnOf(i) < columnOf(selected)) assert.equal(s.x, home);
      if (columnOf(i) > columnOf(selected)) shifts.add(s.x - home);
    });
    assert.ok(shifts.size <= 1);
  }
});

test("moving one column only changes the slots of the two columns involved", () => {
  const changed = layout(6, 40).filter((s, i) => JSON.stringify(s) !== JSON.stringify(slotOf(i, 8, 40)));
  assert.equal(changed.length, 4);
});

test("the camera centres the hero and stops at the ends", () => {
  assert.equal(cameraTarget(0, 40), 0);
  const hero = slotOf(20, 20, 40);
  assert.equal(cameraTarget(20, 40), hero.x + hero.w / 2 - VIEW / 2);
  const last = slotOf(39, 39, 40);
  assert.equal(cameraTarget(39, 40), last.x + last.w + MARGIN - VIEW);
  assert.equal(cameraTarget(0, 1), 0);
});

test("the rendered range covers everything in view", () => {
  const count = 60;
  for (let selected = 0; selected < count; selected++) {
    const camera = cameraTarget(selected, count);
    const [from, to] = visibleRange(selected, count);
    assert.ok(to - from <= 30);
    layout(selected, count).forEach((s, i) => {
      const inView = s.x + s.w > camera && s.x < camera + VIEW;
      if (inView) assert.ok(i >= from && i < to, `item ${i} is missing with ${selected} selected`);
    });
  }
});

test("arrows move one column or within the column, and stop at the ends", () => {
  assert.equal(neighbour(6, 15, "right"), 8);
  assert.equal(neighbour(6, 15, "left"), 4);
  assert.equal(neighbour(6, 15, "down"), 7);
  assert.equal(neighbour(7, 15, "down"), 7);
  assert.equal(neighbour(7, 15, "up"), 6);
  assert.equal(neighbour(13, 15, "right"), 14);
  assert.equal(neighbour(14, 15, "right"), 14);
  assert.equal(neighbour(14, 15, "down"), 14);
  assert.equal(neighbour(1, 15, "left"), 0);
  assert.equal(neighbour(0, 15, "left"), 0);
});

test("the wheel and the page arrows keep the row and stop at the ends", () => {
  assert.equal(byColumns(6, 15, 1), 8);
  assert.equal(byColumns(7, 15, -1), 5);
  assert.equal(byColumns(3, 15, -4), 1);
  assert.equal(byColumns(9, 15, 4), 14);
  assert.equal(byColumns(0, 1, 1), 0);
});
