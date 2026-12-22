import { test } from "node:test";
import assert from "node:assert/strict";
import type { Sourced } from "#lib/api/library.ts";
import { toEdits, viewField, type Draft } from "./edits.ts";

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
