// What a search found, looked up in the library and in groups.

import type { Library, MovieEntry, SearchHit, Show } from "#lib/api/library.ts";
import { episodesOf, moviesOf, type NextEpisode } from "./watching.ts";

export interface Results {
  shows: { hit: SearchHit; show: Show }[];
  movies: { hit: SearchHit; movie: MovieEntry }[];
  episodes: ({ hit: SearchHit; show: Show } & NextEpisode)[];
}

/** Keeps the order of the search inside each group; what has left the library is dropped. */
export function groupHits({ movies, shows }: Library, hits: readonly SearchHit[]): Results {
  const found: Results = { shows: [], movies: [], episodes: [] };
  const byKey = new Map<string, MovieEntry>();
  for (const entry of movies) {
    byKey.set(entry.key, entry);
    for (const movie of moviesOf(entry)) if (movie.key !== entry.key) byKey.set(movie.key, { kind: "movie", ...movie });
  }
  const showsByKey = new Map(shows.map((show) => [show.key, show]));
  const episodes = new Map(shows.flatMap((show) => episodesOf(show).map((e) => [e.episode.key, { show, ...e }] as const)));
  for (const hit of hits) {
    const show = showsByKey.get(hit.key);
    const movie = byKey.get(hit.key);
    const episode = episodes.get(hit.key);
    if (hit.kind === "show" && show) found.shows.push({ hit, show });
    else if (hit.kind === "episode" && episode) found.episodes.push({ hit, ...episode });
    else if (movie) found.movies.push({ hit, movie });
  }
  return found;
}

/** Where an arrow goes from result `at`: a row of tiles, then episodes two by two. -1 is the search field. */
export function moveInResults(at: number, tiles: number, total: number, key: string): number {
  const step = key === "ArrowRight" ? 1 : key === "ArrowLeft" ? -1 : 0;
  if (at < tiles) {
    if (step !== 0) return Math.min(tiles - 1, Math.max(0, at + step));
    if (key === "ArrowUp") return -1;
    return tiles < total ? tiles : at;
  }
  const column = (at - tiles) % 2;
  if (step !== 0) return column + step < 0 || column + step > 1 || at + step >= total ? at : at + step;
  if (key === "ArrowUp") return at - 2 >= tiles ? at - 2 : tiles > 0 ? 0 : -1;
  if (at + 2 < total) return at + 2;
  // From above a gap in the last row, to its only episode.
  return Math.floor((total - 1 - tiles) / 2) > Math.floor((at - tiles) / 2) ? total - 1 : at;
}
