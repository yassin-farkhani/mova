// What the edit panel holds before it is saved.

import type { Episode, Movie, Placed, Source, Sourced } from "#lib/api/library.ts";
import type { Edit, Field } from "#lib/api/review.ts";

type Value = string | number | null;

/** A typed value, null to go back to the original, or nothing when untouched. */
export type Draft = string | null | undefined;

export interface FieldView {
  text: string;
  source: Source;
  /** What the folder or TMDB says while an edit covers it. */
  original?: { text: string; source: Source };
}

const toText = (value: Value) => (value === null ? "" : String(value));

const originalOf = (sourced: Sourced<Value>) => sourced.original ?? { value: sourced.value, source: sourced.source };

/** An emptied field, or one typed back to the original, is no edit. */
const isReset = (sourced: Sourced<Value>, draft: string) => draft.trim() === "" || draft.trim() === toText(originalOf(sourced).value);

export function viewField(sourced: Sourced<Value>, draft: Draft): FieldView {
  const original = { text: toText(originalOf(sourced).value), source: originalOf(sourced).source };
  if (draft === undefined && sourced.source !== "edited") return original;
  if (draft === null || (draft !== undefined && isReset(sourced, draft))) return original;
  return { text: draft === undefined ? toText(sourced.value) : draft.trim(), source: "edited", original };
}

export interface Draftable {
  key: string;
  field: Field;
  sourced: Sourced<Value>;
  draft: Draft;
}

/** Only what really changes, ready for `saveEdits`. */
export function toEdits(fields: readonly Draftable[]): Edit[] {
  const edits: Edit[] = [];
  for (const { key, field, sourced, draft } of fields) {
    if (draft === undefined) continue;
    const wasEdited = sourced.source === "edited";
    if (draft === null || isReset(sourced, draft)) {
      if (wasEdited) edits.push({ key, field, value: null });
    } else if (!wasEdited || draft.trim() !== toText(sourced.value)) {
      edits.push({ key, field, value: draft.trim() });
    }
  }
  return edits;
}

export const episodeNumber = ({ number, fileNumber, numberEdited }: Episode): Sourced<number | null> =>
  numberEdited ? { value: number, source: "edited", original: { value: fileNumber, source: "folder" } } : { value: number, source: "folder" };

/** A season number, "out" for "not part of the show", or null while it is unknown. */
export type Place = number | "out" | null;

export const placeOf = ({ season, excluded }: Placed): Place => (excluded ? "out" : season);
export const originalPlace = ({ originalSeason, originalExcluded }: Placed): Place => (originalExcluded ? "out" : originalSeason);

export function placeEdits(item: Placed, place: Place): Edit[] {
  if (place === placeOf(item)) return [];
  const { key } = item;
  // A folder is a season; a loose video belongs to one.
  const field = item.videos === null ? "season" : "number";
  const original = place === originalPlace(item) || place === null;
  return [
    { key, field, value: original || place === "out" ? null : String(place) },
    { key, field: "excluded", value: !original && place === "out" ? "1" : null },
  ];
}

/** A saga's order before anybody changed it. */
export const byYear = (movies: readonly Movie[]) => [...movies].sort((a, b) => (a.year.value ?? Infinity) - (b.year.value ?? Infinity)).map((m) => m.key);

const same = (a: readonly string[], b: readonly string[]) => a.length === b.length && a.every((key, i) => key === b[i]);

/** The order of a saga goes back to "by year" as soon as it is that again. */
export function orderEdits(movies: readonly Movie[], customOrder: boolean, order: readonly string[]): Edit[] {
  const isByYear = same(order, byYear(movies));
  if (isByYear ? !customOrder : same(order, movies.map((m) => m.key)) && customOrder) return [];
  return order.map((key, i) => ({ key, field: "order", value: isByYear ? null : String(i + 1) }));
}
