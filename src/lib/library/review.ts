// The review queue in words, and what its answers start from.

import type { Library, Placed, Show } from "#lib/api/library.ts";
import type { ReviewItem } from "#lib/api/review.ts";
import { moviesOf } from "./watching.ts";

/** One folder can ask more than one thing. */
export const reviewId = (item: ReviewItem) => `${item.kind} ${item.key}`;

export const REVIEW_KINDS: Record<ReviewItem["kind"], { name: string; icon: string }> = {
  movie: { name: "Movie", icon: "all-films" },
  movieInSaga: { name: "Movie in saga", icon: "sagas" },
  show: { name: "Show", icon: "library" },
  season: { name: "Season", icon: "library" },
  loose: { name: "Videos", icon: "library" },
  episodes: { name: "Episodes", icon: "library" },
};

const lastPart = (key: string) => key.split("/").at(-1) ?? key;

export function question(item: ReviewItem): string {
  switch (item.kind) {
    case "movie":
    case "movieInSaga":
      return `Which movie is “${item.title}”?`;
    case "show":
      return `Which show is “${item.title}”?`;
    case "season":
      return `Which season is “${lastPart(item.key)}”?`;
    case "loose":
      return `Which season of ${item.title} do these belong to?`;
    case "episodes":
      return "Which episodes are these?";
  }
}

export const showOf = ({ shows }: Library, key: string): Show | undefined => shows.find((s) => key === s.key || key.startsWith(`${s.key}/`));

/** The readable name of an item, to search TMDB with. */
export function searchName(library: Library, item: ReviewItem): string {
  const entry = [...library.movies.flatMap(moviesOf), ...library.shows].find((e) => e.key === item.key);
  return entry?.title.value ?? item.title;
}

/** The seasons a folder or video of a show can be: those TMDB lists, those there are and the next one. */
export function seasonChoices(show: Pick<Show, "tmdbSeasons" | "seasons"> | undefined, placed: readonly Placed[] = []): number[] {
  const known = [
    ...(show?.tmdbSeasons ?? []).map((s) => s.number),
    ...(show?.seasons ?? []).map((s) => (s.number ?? 0) + 1),
    ...placed.map((p) => p.season ?? 0),
  ];
  return Array.from({ length: Math.max(1, ...known) }, (_, i) => i + 1);
}

/** Numbers for videos without one: the free ones of their season, in order by name. */
export function suggestNumbers(show: Show | undefined, item: ReviewItem): Record<string, string> {
  const waiting = new Set(item.files.map((f) => f.key));
  const season = show?.seasons.find((s) => s.episodes.some((e) => waiting.has(e.key)));
  const taken = new Set((season?.episodes ?? []).flatMap((e) => (e.number === null ? [] : Array.from({ length: (e.numberEnd ?? e.number) - e.number + 1 }, (_, i) => (e.number ?? 0) + i))));
  let next = 1;
  return Object.fromEntries(
    item.files.map((f) => {
      while (taken.has(next)) next++;
      return [f.key, String(next++)];
    }),
  );
}
