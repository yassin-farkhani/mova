// The Movies shelf: its filters, its orders and what counts as new.

import type { Library, MovieEntry } from "#lib/api/library.ts";
import { isStarted, isWatched, moviesOf } from "./watching.ts";

export type MovieFilter = "all" | "new" | "unwatched" | "sagas";
export type MovieSort = "recent" | "title" | "year";

export const MOVIE_FILTERS: readonly { id: MovieFilter; label: string }[] = [
  { id: "all", label: "All movies" },
  { id: "new", label: "New" },
  { id: "unwatched", label: "Unwatched" },
  { id: "sagas", label: "Sagas" },
];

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

/** How many movies of an entry a filter lets through: a saga stays while one of its movies fits. */
export function countIn(entry: MovieEntry, filter: MovieFilter, since: number): number {
  switch (filter) {
    case "all":
      return moviesOf(entry).length;
    case "new":
      return moviesOf(entry).filter((m) => m.addedAt > since && !isStarted(m.file)).length;
    case "unwatched":
      return moviesOf(entry).filter((m) => !isWatched(m.file)).length;
    case "sagas":
      return entry.kind === "saga" ? 1 : 0;
  }
}

export const filterCount = (movies: readonly MovieEntry[], filter: MovieFilter, since: number) =>
  movies.reduce((sum, entry) => sum + countIn(entry, filter, since), 0);

const lastAdded = (entry: MovieEntry) => Math.max(entry.addedAt, ...moviesOf(entry).map((m) => m.addedAt));

/** Filters and sorts; equal entries keep the library's order, which is by title. */
export function arrangeMovies(movies: readonly MovieEntry[], filter: MovieFilter, sort: MovieSort, since: number): MovieEntry[] {
  const shown = movies.filter((entry) => countIn(entry, filter, since) > 0);
  switch (sort) {
    case "recent":
      return shown.sort((a, b) => lastAdded(b) - lastAdded(a));
    case "year":
      return shown.sort((a, b) => (b.year.value ?? 0) - (a.year.value ?? 0));
    case "title":
      return shown;
  }
}

/** The entry after `current` in a list of choices, wrapping around. */
export function following<T extends { id: string }>(choices: readonly T[], current: T["id"], step: 1 | -1 = 1): T {
  const at = choices.findIndex((c) => c.id === current);
  return choices[(at + step + choices.length) % choices.length];
}
