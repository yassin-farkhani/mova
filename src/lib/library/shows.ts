// The Shows shelf: its orders and what is new in a show.

import type { Season, Show } from "#lib/api/library.ts";
import { episodesOf, isStarted, isWatched, nextEpisode, watchedShare } from "./watching.ts";

export type ShowSort = "recent" | "title" | "year";

export const SHOW_SORTS: readonly { id: ShowSort; label: string }[] = [
  { id: "recent", label: "Recently added" },
  { id: "title", label: "Title" },
  { id: "year", label: "Year" },
];

/** Episodes that came after `since` and have not been played. */
export const newEpisodes = (show: Show, since: number) =>
  episodesOf(show).filter(({ episode }) => episode.addedAt > since && !isStarted(episode.file)).length;

const lastAdded = (show: Show) => Math.max(show.addedAt, ...episodesOf(show).map(({ episode }) => episode.addedAt));

/** Equal shows keep the library's order, which is by title. */
export function sortShows(shows: readonly Show[], sort: ShowSort): readonly Show[] {
  switch (sort) {
    case "recent":
      return shows.toSorted((a, b) => lastAdded(b) - lastAdded(a));
    case "year":
      return shows.toSorted((a, b) => (b.year.value ?? 0) - (a.year.value ?? 0));
    case "title":
      return shows;
  }
}

/** How much of a show that is being watched is done, 0 to 100; specials do not count. */
export function showShare(show: Show): number | undefined {
  if (!nextEpisode(show)) return undefined;
  const episodes = show.seasons.filter((s) => s.number !== 0).flatMap((s) => s.episodes);
  if (episodes.length === 0) return undefined;
  const done = episodes.reduce((sum, { file }) => sum + (isWatched(file) ? 100 : (watchedShare(file) ?? 0)), 0);
  return done / episodes.length;
}

/** "8", or "4 of 8" once some of it is watched. */
export function seasonCount({ episodes }: Pick<Season, "episodes">): string {
  const watched = episodes.filter((e) => isWatched(e.file)).length;
  return watched === 0 || watched === episodes.length ? String(episodes.length) : `${watched} of ${episodes.length}`;
}

export const isSeasonWatched = ({ episodes }: Pick<Season, "episodes">) => episodes.length > 0 && episodes.every((e) => isWatched(e.file));

/** The keys that the review queue can hold for a show. */
export const showKeys = (show: Show) => [show.key, ...show.seasons.flatMap((s) => s.keys), ...show.loose.map((e) => e.key)];
