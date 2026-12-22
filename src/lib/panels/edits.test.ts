import { test } from "node:test";
import assert from "node:assert/strict";
import type { Movie, Placed, Sourced } from "#lib/api/library.ts";
import { orderEdits, placeEdits, toEdits, viewField, type Draft, type Place } from "./edits.ts";

const tmdb: Sourced<string> = { value: "Sintel", source: "tmdb" };
const edited: Sourced<string> = { value: "My dragon", source: "edited", original: { value: "Sintel", source: "tmdb" } };
const save = (sourced: Sourced<string | number | null>, draft: Draft) => toEdits([{ key: "k", field: "name", sourced, draft }]).map((e) => e.value);

test("a field shows its value, where it comes from and what an edit covers", () => {
  assert.deepEqual(viewField(tmdb, undefined), { text: "Sintel", source: "tmdb" });
  assert.deepEqual(viewField(edited, undefined), { text: "My dragon", source: "edited", original: { text: "Sintel", source: "tmdb" } });
  assert.equal(viewField(tmdb, " Dragon ").text, "Dragon");
  assert.equal(viewField(tmdb, "Dragon").source, "edited");
});

test("a reset, emptied or retyped field shows the original again", () => {
  for (const draft of [null, "", "  ", "Sintel"]) assert.deepEqual(viewField(edited, draft), { text: "Sintel", source: "tmdb" });
});

test("only real changes are saved", () => {
  assert.deepEqual(save(tmdb, undefined), []);
  assert.deepEqual(save(tmdb, "Sintel"), []);
  assert.deepEqual(save(tmdb, null), []);
  assert.deepEqual(save(tmdb, " Dragon "), ["Dragon"]);
  assert.deepEqual(save(edited, "My dragon"), []);
  assert.deepEqual(save(edited, null), [null]);
  assert.deepEqual(save(edited, "Sintel"), [null]);
  assert.deepEqual(save(edited, "Another"), ["Another"]);
  assert.deepEqual(save({ value: null, source: "folder" }, "2010"), ["2010"]);
});

test("a folder is placed in a season, left out, or goes back to what its name says", () => {
  const folder: Placed = { key: "S/Extras", name: "Extras", videos: 3, season: null, excluded: true, originalSeason: null, originalExcluded: true };
  const values = (item: Placed, place: Place) => placeEdits(item, place).map((e) => [e.field, e.value]);
  assert.deepEqual(values(folder, "out"), []);
  assert.deepEqual(values(folder, 0), [["number", "0"], ["excluded", null]]);
  const special = { ...folder, season: 0, excluded: false };
  assert.deepEqual(values(special, "out"), [["number", null], ["excluded", null]]);
  const loose: Placed = { ...folder, videos: null, excluded: false, originalExcluded: false };
  assert.deepEqual(values(loose, 2), [["season", "2"], ["excluded", null]]);
  assert.deepEqual(values(loose, "out"), [["season", null], ["excluded", "1"]]);
});

test("a saga keeps an order only while it is not the order by year", () => {
  const movie = (key: string, year: number) => ({ key, year: { value: year, source: "folder" } }) as Movie;
  const [a, b, c] = [movie("a", 1999), movie("b", 2003), movie("c", 2021)];
  const values = (list: Movie[], custom: boolean, order: string) => orderEdits(list, custom, [...order]).map((e) => e.key + e.value);
  assert.deepEqual(values([a, b, c], false, "abc"), []);
  assert.deepEqual(values([a, b, c], false, "bac"), ["b1", "a2", "c3"]);
  assert.deepEqual(values([b, a, c], true, "bac"), []);
  assert.deepEqual(values([b, a, c], true, "abc"), ["anull", "bnull", "cnull"]);
});
