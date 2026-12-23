// The Movies shelf: its orders and what counts as new.

import type { Library, MovieEntry } from "#lib/api/library.ts";
import { isStarted, moviesOf } from "./watching.ts";

export type MovieSort = "recent" | "title" | "year";

export const MOVIE_SORTS: readonly { id: MovieSort; label: string }[] = [
  { id: "recent", label: "Recently added" },
  { id: "title", label: "Title" },
  { id: "year", label: "Year" },
];

const DAY = 24 * 60 * 60;
/** Something stays new for this long, unless it is watched before. */
const NEW_FOR = 14 * DAY;
/** What arrives with the first scan is the library itself, not news. */
const FIRST_SCAN = 60 * 60;

/** Items added after this moment are new. Times are Unix seconds. */
export function newSince({ movies, shows }: Library, now: number): number {
  const added = [...movies, ...shows].map((entry) => entry.addedAt);
  return Math.max(now - NEW_FOR, Math.min(now, ...added) + FIRST_SCAN);
}

/** Movies of an entry that came after `since` and have not been played. */
export const newMovies = (entry: MovieEntry, since: number) => moviesOf(entry).filter((m) => m.addedAt > since && !isStarted(m.file)).length;

const lastAdded = (entry: MovieEntry) => Math.max(entry.addedAt, ...moviesOf(entry).map((m) => m.addedAt));

/** Equal entries keep the library's order, which is by title. */
export function sortMovies(movies: readonly MovieEntry[], sort: MovieSort): readonly MovieEntry[] {
  switch (sort) {
    case "recent":
      return movies.toSorted((a, b) => lastAdded(b) - lastAdded(a));
    case "year":
      return movies.toSorted((a, b) => (b.year.value ?? 0) - (a.year.value ?? 0));
    case "title":
      return movies;
  }
}

/** The entry after `current` in a list of choices, wrapping around. */
export function following<T extends { id: string }>(choices: readonly T[], current: T["id"]): T {
  const at = choices.findIndex((c) => c.id === current);
  return choices[(at + 1) % choices.length];
}
