// Facts about movies and videos, worded for the screen.

import type { Movie, Saga, Track } from "#lib/api/library.ts";
import { formatTime } from "#lib/player/format.ts";
import { nextMovie, resumePoint, timeLeft } from "./watching.ts";

export const plural = (count: number, one: string, many = `${one}s`) => `${count} ${count === 1 ? one : many}`;

/** "12 min", "1 h 42 min". */
export function formatLength(seconds: number): string {
  const minutes = Math.max(1, Math.round(seconds / 60));
  const hours = Math.floor(minutes / 60);
  const rest = minutes % 60;
  if (hours === 0) return `${minutes} min`;
  return rest === 0 ? `${hours} h` : `${hours} h ${rest} min`;
}

/** The file's own length; TMDB's runtime while it is unknown. */
export const movieLength = (movie: Movie): number | undefined => movie.file?.duration ?? (movie.runtime ? movie.runtime * 60 : undefined);

const VIDEO_CODECS: Record<string, string> = { h264: "H.264", hevc: "HEVC", av1: "AV1", vp9: "VP9", mpeg4: "MPEG-4", mpeg2video: "MPEG-2" };

export const videoCodec = (codec: string) => VIDEO_CODECS[codec] ?? codec.toUpperCase();

/** "4K HEVC", from the size and codec of the video track. */
export function videoQuality(tracks: readonly Track[]): string | undefined {
  const video = tracks.find((t) => t.kind === "video");
  if (!video) return undefined;
  const width = video.width ?? 0;
  const height = video.height ?? 0;
  // Either side counts: wide films are cropped in height, old shows in width.
  const size =
    width >= 3200 || height >= 1800 ? "4K" : width >= 2300 || height >= 1300 ? "1440p" : width >= 1700 || height >= 900 ? "1080p" : width >= 1100 || height >= 650 ? "720p" : width > 0 ? "SD" : undefined;
  return [size, video.codec ? videoCodec(video.codec) : undefined].filter(Boolean).join(" ") || undefined;
}

/** "2009–2025", or one year when they are the same. */
export function yearSpan(years: readonly (number | null)[]): string | undefined {
  const known = years.filter((y): y is number => y !== null);
  if (known.length === 0) return undefined;
  const from = Math.min(...known);
  const to = Math.max(...known);
  return from === to ? String(from) : `${from}–${to}`;
}

/** The floating label under the hero: facts, then what Enter goes on with. */
export interface Label {
  facts: string;
  next?: string;
  left?: string;
}

const join = (parts: (string | undefined | null | false)[]) => parts.filter(Boolean).join(" · ");

export function movieLabel(movie: Movie, quality?: string): Label {
  const length = movieLength(movie);
  const at = resumePoint(movie.file);
  const left = timeLeft(movie.file);
  return {
    facts: join([movie.year.value?.toString(), movie.genres[0], length !== undefined && formatLength(length), quality]) || movie.folderName,
    next: at === undefined ? undefined : `Resume from ${formatTime(at)}`,
    left: left === undefined ? undefined : `${formatLength(left)} left`,
  };
}

export function sagaLabel(saga: Saga): Label {
  const length = saga.movies.reduce((sum, m) => sum + (movieLength(m) ?? 0), 0);
  const next = nextMovie(saga.movies);
  return {
    facts: join([plural(saga.movies.length, "movie"), yearSpan(saga.movies.map((m) => m.year.value)), length > 0 && formatLength(length)]),
    next: next && `Next: ${next.title.value}`,
  };
}
