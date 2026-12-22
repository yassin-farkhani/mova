// A video as the player shows it, and the one that comes after it.

import type { Episode, Library, Movie, Show } from "#lib/api/library.ts";
import { episodeCode, formatLength, movieLength } from "./describe.ts";
import { episodesOf, moviesOf } from "./watching.ts";

export interface Video {
  /** From the Mova folder. */
  path: string;
  title: string;
  /** Small text over the title: "Night Harbor · S2 E5", "2012 · 12 min". */
  meta?: string;
  /** The movie, or the show of an episode. */
  owner: string;
}

export interface NextVideo {
  path: string;
  title: string;
  kind: "episode" | "movie";
  /** "S2 E6", or the year of a movie. */
  code?: string;
  /** A cached picture, wide or tall. */
  picture: string | null;
}

const join = (parts: (string | undefined)[]) => parts.filter(Boolean).join(" · ") || undefined;

function movieVideo(movie: Movie, path: string): Video {
  const length = movieLength(movie);
  return {
    path,
    title: movie.title.value,
    meta: join([movie.year.value?.toString(), length === undefined ? undefined : formatLength(length)]),
    owner: movie.key,
  };
}

/** Every video of a show with its season, the ones that wait for a season too. */
const videosOf = (show: Show): { episode: Episode; code?: string }[] => [
  ...episodesOf(show).map(({ season, episode }) => ({ episode, code: episodeCode(season, episode) })),
  ...show.loose.map((episode) => ({ episode })),
];

/** What the library says about the video in a file. */
export function videoAt({ movies, shows }: Library, path: string): Video | undefined {
  const movie = movies.flatMap(moviesOf).find((m) => m.file?.path === path);
  if (movie) return movieVideo(movie, path);
  for (const show of shows) {
    const found = videosOf(show).find(({ episode }) => episode.file?.path === path);
    if (found) return { path, title: found.episode.title.value, meta: join([show.title.value, found.code]), owner: show.key };
  }
  return undefined;
}

/** The next episode, also into the next season, or the next movie of a saga. */
export function videoAfter({ movies, shows }: Library, path: string): NextVideo | undefined {
  for (const entry of movies) {
    if (entry.kind !== "saga") continue;
    const list = entry.movies.filter((m) => m.file);
    const at = list.findIndex((m) => m.file?.path === path);
    if (at === -1) continue;
    const next = list[at + 1];
    return next?.file ? { path: next.file.path, title: next.title.value, kind: "movie", code: next.year.value?.toString(), picture: next.backdrop ?? next.poster } : undefined;
  }
  for (const show of shows) {
    const list = episodesOf(show).filter(({ episode }) => episode.file);
    const current = list.find(({ episode }) => episode.file?.path === path);
    if (!current) continue;
    // Specials follow each other, and nothing else leads into them.
    const special = current.season.number === 0;
    const row = list.filter(({ season }) => (season.number === 0) === special);
    const next = row[row.indexOf(current) + 1];
    return next?.episode.file
      ? {
          path: next.episode.file.path,
          title: next.episode.title.value,
          kind: "episode",
          code: episodeCode(next.season, next.episode),
          picture: next.episode.still ?? show.backdrop ?? show.poster,
        }
      : undefined;
  }
  return undefined;
}
