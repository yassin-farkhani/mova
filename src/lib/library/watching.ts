// What has been watched, what is halfway and what comes next.

import type { Entry, Episode, Library, Movie, MovieEntry, Season, Show, VideoFile } from "#lib/api/library.ts";

export const isWatched = (file: VideoFile | null) => file?.progress?.watched ?? false;

/** The second to go on from; nothing if the video is finished or was never started. */
export function resumePoint(file: VideoFile | null): number | undefined {
  const progress = file?.progress;
  return progress && !progress.watched && progress.position > 0 ? progress.position : undefined;
}

export const isStarted = (file: VideoFile | null) => isWatched(file) || resumePoint(file) !== undefined;

const lengthOf = (file: VideoFile | null) => file?.duration || file?.progress?.duration || 0;

/** How much of a half-watched video is done, 0 to 100. */
export function watchedShare(file: VideoFile | null): number | undefined {
  const at = resumePoint(file);
  const length = lengthOf(file);
  return at !== undefined && length > 0 ? Math.min(100, (at / length) * 100) : undefined;
}

/** Seconds left of a half-watched video. */
export function timeLeft(file: VideoFile | null): number | undefined {
  const at = resumePoint(file);
  const length = lengthOf(file);
  return at !== undefined && length > at ? length - at : undefined;
}

const lastPlayed = (file: VideoFile | null) => file?.progress?.updatedAt ?? 0;

export const moviesOf = (entry: MovieEntry): Movie[] => (entry.kind === "saga" ? entry.movies : [entry]);

/** What follows the last thing played in a list: itself if it is halfway, else the next one not watched. */
function nextOf<T>(list: readonly T[], file: (item: T) => VideoFile | null): T | undefined {
  let last = -1;
  list.forEach((item, i) => {
    if (isStarted(file(item)) && (last === -1 || lastPlayed(file(item)) >= lastPlayed(file(list[last])))) last = i;
  });
  if (last === -1) return undefined;
  if (!isWatched(file(list[last]))) return list[last];
  return list.slice(last + 1).find((item) => !isWatched(file(item)));
}

/** The movie of a saga to go on with; nothing before its first one is started. */
export const nextMovie = (movies: readonly Movie[]) => nextOf(movies, (m) => m.file);

export interface NextEpisode {
  season: Season;
  episode: Episode;
}

export const episodesOf = (show: Show): NextEpisode[] =>
  show.seasons.flatMap((season) => season.episodes.map((episode) => ({ season, episode })));

/** The episode to go on with; nothing before the show is started or once it is finished. */
export const nextEpisode = (show: Show) => nextOf(episodesOf(show), (e) => e.episode.file);

/** Whether any video of a movie, saga or show has been played, also one in no season. */
export function hasProgress(entry: Entry): boolean {
  const items = entry.kind === "show" ? [...episodesOf(entry).map((e) => e.episode), ...entry.loose] : moviesOf(entry);
  return items.some(({ file }) => isStarted(file));
}

export type InProgress = {
  key: string;
  title: string;
  poster: string | null;
  playedAt: number;
} & ({ kind: "movie"; entry: Movie } | { kind: "show"; entry: Show; next: NextEpisode });

/** Half-watched movies and shows with an episode to go on with, the last played first.
    What the owner removed stays away until it is played again. */
export function inProgress({ movies, shows }: Library): InProgress[] {
  const found: InProgress[] = [];
  for (const movie of movies.flatMap(moviesOf)) {
    const { key, title, poster, file } = movie;
    if (resumePoint(file) !== undefined) found.push({ key, kind: "movie", title: title.value, poster, playedAt: lastPlayed(file), entry: movie });
  }
  for (const show of shows) {
    const next = nextEpisode(show);
    if (!next) continue;
    const playedAt = Math.max(...episodesOf(show).map((e) => lastPlayed(e.episode.file)));
    found.push({ key: show.key, kind: "show", title: show.title.value, poster: show.poster, playedAt, entry: show, next });
  }
  return found.filter(({ entry, playedAt }) => playedAt > (entry.removedAt ?? 0)).sort((a, b) => b.playedAt - a.playedAt);
}
