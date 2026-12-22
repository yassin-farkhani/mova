// Settings, worded for the screen.

import type { EditedEntry } from "#lib/api/review.ts";
import { plural } from "#lib/library/describe.ts";

/** What a section can open over the screen. */
export type SettingsDialog = "edits" | "key" | "licenses";

/** "just now", "2 min ago". */
export function ago(seconds: number): string {
  if (seconds < 60) return "just now";
  if (seconds < 3600) return `${Math.floor(seconds / 60)} min ago`;
  return `${Math.floor(seconds / 3600)} h ago`;
}

const FIELDS: Record<string, string> = { name: "name", year: "year", overview: "overview", poster: "poster", backdrop: "backdrop", order: "order", excluded: "not in the library" };

const isShow = (entry: EditedEntry) => entry.key.startsWith("Shows/");

/** "Name, poster · 3 episodes or seasons". */
export function describeEdits(entry: EditedEntry): string {
  const fields = entry.fields.map((field) => FIELDS[field] ?? field).join(", ");
  const inside = entry.inside === 0 ? "" : isShow(entry) ? plural(entry.inside, "season or episode", "seasons or episodes") : plural(entry.inside, "movie inside", "movies inside");
  const text = [fields, inside].filter(Boolean).join(" · ");
  return text.charAt(0).toUpperCase() + text.slice(1);
}

/** "2 movies and 1 show have edited details." */
export function countEdits(edits: readonly EditedEntry[]): string {
  if (edits.length === 0) return "None yet.";
  const shows = edits.filter(isShow).length;
  const movies = edits.length - shows;
  const parts = [movies > 0 && plural(movies, "movie or saga", "movies and sagas"), shows > 0 && plural(shows, "show")].filter(Boolean);
  return `${parts.join(" and ")} ${edits.length === 1 ? "has" : "have"} edited details.`;
}
