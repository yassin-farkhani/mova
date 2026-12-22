// Where every tile of a shelf goes (design/motion.md, Shelf). Two rows filled
// column by column; the grid never reorders. Sizes are stage pixels, measured
// from the shelf's own top edge.

export const VIEW = 1920;
export const HERO_W = 760;
export const HERO_H = 606;
export const TALL_W = 240;
export const TILE_W = 168;
/** A tile with the title under its poster. */
export const TILE_H = 296;
export const GAP = 28;
export const STEP = TILE_W + GAP;
/** Empty space before the first column and after the last one. */
export const MARGIN = 96;
export const ROWS = [28, 382] as const;
const TALL_H = ROWS[1] + TILE_H - ROWS[0];

/** Columns kept in the page: about 14 around the selection. */
const COLUMNS_AROUND = 7;

export interface Slot {
  x: number;
  y: number;
  w: number;
  h: number;
  kind: "tile" | "hero" | "tall";
}

export const columnOf = (index: number) => Math.floor(index / 2);

/** The place of item `i` while item `selected` of `count` is the hero. */
export function slotOf(i: number, selected: number, count: number): Slot {
  const column = columnOf(i);
  const row = i % 2;
  const heroColumn = columnOf(selected);
  const heroAtBottom = selected % 2 === 1;
  const x = MARGIN + column * STEP;

  if (i === selected) return { x: heroAtBottom ? x + TALL_W + GAP : x, y: ROWS[0], w: HERO_W, h: HERO_H, kind: "hero" };
  // The column mate covers both rows beside the hero, on the side it comes from in the list.
  if (column === heroColumn) return { x: heroAtBottom ? x : x + HERO_W + GAP, y: ROWS[0], w: TALL_W, h: TALL_H, kind: "tall" };

  const shift = column > heroColumn ? HERO_W + GAP + TALL_W + GAP - STEP : 0;
  if (i === count - 1 && row === 0) return { x: x + shift, y: ROWS[0], w: TALL_W, h: TALL_H, kind: "tall" };
  return { x: x + shift, y: ROWS[row], w: TILE_W, h: TILE_H, kind: "tile" };
}

/** How far the camera moves to centre the hero, without passing the ends of the shelf. */
export function cameraTarget(selected: number, count: number): number {
  const hero = slotOf(selected, selected, count);
  let right = 0;
  for (let i = Math.max(0, count - 2); i < count; i++) {
    const s = slotOf(i, selected, count);
    right = Math.max(right, s.x + s.w);
  }
  const end = Math.max(0, right + MARGIN - VIEW);
  return Math.min(end, Math.max(0, hero.x + HERO_W / 2 - VIEW / 2));
}

/** The first and last item (exclusive) worth rendering. */
export function visibleRange(selected: number, count: number): [number, number] {
  const column = columnOf(selected);
  return [Math.max(0, (column - COLUMNS_AROUND) * 2), Math.min(count, (column + COLUMNS_AROUND + 1) * 2)];
}

export type Direction = "left" | "right" | "up" | "down";

/** The item an arrow key goes to: one column left or right, or the other row of the column. */
export function neighbour(selected: number, count: number, direction: Direction): number {
  const last = count - 1;
  switch (direction) {
    case "right":
      return selected + 2 <= last ? selected + 2 : Math.min(last, selected + 1);
    case "left":
      return selected >= 2 ? selected - 2 : Math.max(0, selected - 1);
    case "down":
      return selected % 2 === 0 ? Math.min(last, selected + 1) : selected;
    case "up":
      return selected % 2 === 1 ? selected - 1 : selected;
  }
}

/** The item `columns` further along in the same row, stopping at the ends of the shelf. */
export function byColumns(selected: number, count: number, columns: number): number {
  const last = count - 1;
  const column = Math.min(columnOf(last), Math.max(0, columnOf(selected) + columns));
  return Math.min(last, column * 2 + (selected % 2));
}
