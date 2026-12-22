// Facts about movies and videos, worded for the screen.

import type { Episode, Movie, Saga, Season, Show, Track, VideoFile } from "#lib/api/library.ts";
import { formatTime } from "#lib/player/format.ts";
import { channels, codecName, languageName } from "#lib/player/tracks.ts";
import { nextEpisode, nextMovie, resumePoint, timeLeft, type InProgress } from "./watching.ts";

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

/** One card of a movie page: the main line and the small one under it. */
export interface Facts {
  main: string;
  more?: string;
}

/** "3840 × 1714 · HEVC 10-bit", "24 fps". */
export function videoFacts(tracks: readonly Track[]): Facts {
  const video = tracks.find((t) => t.kind === "video");
  if (!video) return { main: tracks.length === 0 ? "Not read yet" : "No picture" };
  // "Main 10" and "High 10" name their depth; other profiles leave it open.
  const depth = /\b(10|12)\b/.exec(video.profile ?? "")?.[1];
  const codec = [video.codec && videoCodec(video.codec), depth && `${depth}-bit`].filter(Boolean).join(" ");
  return {
    main: join([video.width && video.height ? `${video.width} × ${video.height}` : undefined, codec]),
    more: video.fps ? `${Number(video.fps.toFixed(video.fps % 1 > 0.02 && video.fps % 1 < 0.98 ? 2 : 0))} fps` : undefined,
  };
}

const spoken = (track: Track) => languageName(track.language) ?? track.title ?? "Unknown language";

/** The track that plays by default, then the others: "English · AC3 5.1", "English Stereo · Commentary". */
export function audioFacts(tracks: readonly Track[]): Facts {
  const audio = tracks.filter((t) => t.kind === "audio");
  if (audio.length === 0) return { main: tracks.length === 0 ? "Not read yet" : "No sound" };
  const main = audio.find((t) => t.default) ?? audio[0];
  const format = [codecName(main.codec), channels(main.channels)].filter(Boolean).join(" ");
  const others = audio.filter((t) => t !== main).map((t) => t.title ?? [spoken(t), channels(t.channels)].filter(Boolean).join(" "));
  return { main: join([spoken(main), format]), more: join(others) || undefined };
}

/** What is inside the file, then the subtitle files next to it. */
export function subtitleFacts(tracks: readonly Track[]): Facts {
  const subs = tracks.filter((t) => t.kind === "subtitle");
  const label = (t: Track) => {
    const language = languageName(t.language);
    if (!language || !t.title) return language ?? t.title ?? "Unknown language";
    return t.title.toLowerCase().includes(language.toLowerCase()) ? t.title : `${language} (${t.title})`;
  };
  const inside = [...new Set(subs.filter((t) => !t.externalPath).map(label))];
  const beside = subs
    .filter((t) => t.externalPath)
    .map((t) => `${languageName(t.language) ?? "Subtitles"} · from .${t.externalPath?.split(".").pop()} next to the file`);
  const [first, ...rest] = [...(inside.length > 0 ? [join(inside)] : []), ...beside];
  return { main: first ?? "None", more: join(rest) || undefined };
}

export function formatSize(bytes: number): string {
  const units = ["KB", "MB", "GB", "TB"];
  let size = bytes / 1024;
  let unit = 0;
  while (size >= 1000 && unit < units.length - 1) {
    size /= 1024;
    unit++;
  }
  return `${size < 10 && unit > 0 ? Number(size.toFixed(1)) : Math.round(size)} ${units[unit]}`;
}

/** "12 Dec 2026", from Unix seconds. */
export const formatDate = (seconds: number) => new Date(seconds * 1000).toLocaleDateString("en-GB", { day: "numeric", month: "short", year: "numeric" });

export const fileFacts = (file: VideoFile, addedAt: number): Facts => ({
  main: file.path.replaceAll("/", "\\"),
  more: `${formatSize(file.size)} · added ${formatDate(addedAt)}`,
});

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

/** "S2 E5", "Special 3", "S1 E1–2"; nothing while the episode has no number. */
export function episodeCode(season: Season | undefined, { number, numberEnd }: Episode): string | undefined {
  if (number === null) return undefined;
  const numbers = numberEnd === null ? String(number) : `${number}–${numberEnd}`;
  if (season?.number === 0) return `Special ${numbers}`;
  return season?.number ? `S${season.number} E${numbers}` : `E${numbers}`;
}

export const episodeLength = (episode: Episode): number | undefined => episode.file?.duration ?? (episode.runtime ? episode.runtime * 60 : undefined);

export function episodeLabel(episode: Episode): Label {
  const length = episodeLength(episode);
  const at = resumePoint(episode.file);
  const left = timeLeft(episode.file);
  return {
    facts: join([episode.airDate && `Aired ${episode.airDate.slice(0, 4)}`, length !== undefined && formatLength(length)]),
    next: at === undefined ? undefined : `Resume from ${formatTime(at)}`,
    left: left === undefined ? undefined : `${formatLength(left)} left`,
  };
}

/** On the Continue shelf: a movie as on its own shelf, a show by its next episode. */
export function continueLabel(item: InProgress): Label {
  if (item.kind === "movie") return movieLabel(item.entry);
  const { season, episode } = item.next;
  const label = episodeLabel(episode);
  const length = episodeLength(episode);
  return {
    ...label,
    facts: join([episodeCode(season, episode), `“${episode.title.value}”`, length !== undefined && formatLength(length)]),
    next: label.next ?? "Next episode",
  };
}

/** The numbered seasons; whatever there is if none is. */
function regularSeasons({ seasons }: Show): Season[] {
  const regular = seasons.filter((s) => s.number !== null && s.number > 0);
  return regular.length > 0 ? regular : seasons;
}

/** Under the poster: "3 seasons" or "Miniseries". */
export function showMeta(show: Show): string {
  if (show.miniseries) return "Miniseries";
  const seasons = regularSeasons(show);
  if (seasons.length === 0) return "";
  return seasons.every((s) => s.number === 0) ? "Specials" : plural(seasons.length, "season");
}

/** "3 seasons · 24 episodes", without the specials. */
export function showSize(show: Show): string | undefined {
  const episodes = regularSeasons(show).reduce((sum, s) => sum + s.episodes.length, 0);
  return join([showMeta(show), episodes > 0 && plural(episodes, "episode")]) || undefined;
}

export const showYears = (show: Show) => yearSpan([show.year.value, show.year.value === null ? null : show.endYear]);

export function showLabel(show: Show): Label {
  const next = nextEpisode(show);
  const left = next && timeLeft(next.episode.file);
  const code = next && episodeCode(next.season, next.episode);
  return {
    facts: join([showYears(show), show.genres[0], showSize(show)]) || show.folderName,
    next: next && `Next: ${[code, `“${next.episode.title.value}”`].filter(Boolean).join(" ")}`,
    left: left === undefined ? undefined : `${formatLength(left)} left`,
  };
}
