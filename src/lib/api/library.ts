// The library as Rust serves it, edits already applied. Mirrors
// src-tauri/src/library.rs and the scan status of src-tauri/src/scanner/worker.rs.

import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

/** Where a shown value comes from. */
export type Source = "folder" | "tmdb" | "edited";

export interface Sourced<T> {
  value: T;
  source: Source;
  /** What an edited value covers, and what resetting it brings back. */
  original?: { value: T; source: Source };
}

export type MatchState = "auto" | "confirmed" | "review" | "none";

/** What movies, sagas and shows have in common. Images are paths of cached files. */
export interface Info {
  key: string;
  folderName: string;
  title: Sourced<string>;
  originalTitle: string | null;
  year: Sourced<number | null>;
  overview: Sourced<string | null>;
  genres: string[];
  rating: number | null;
  poster: string | null;
  backdrop: string | null;
  tmdbId: number | null;
  /** Nothing until TMDB has been asked. */
  matchState: MatchState | null;
  /** The owner chose the poster or the backdrop. */
  artEdited: boolean;
  /** Unix seconds. */
  addedAt: number;
  /** When the owner took it off Continue, if they did. */
  removedAt: number | null;
}

export interface Progress {
  position: number;
  duration: number;
  watched: boolean;
  updatedAt: number;
}

export interface VideoFile {
  path: string;
  size: number;
  /** Seconds; nothing until the file has been read, or when it cannot be. */
  duration: number | null;
  progress: Progress | null;
}

export interface Movie extends Info {
  runtime: number | null;
  file: VideoFile | null;
}

export interface Saga extends Info {
  movies: Movie[];
  /** The collection of TMDB the owner chose, by its name there. */
  collection: string | null;
  /** The owner put them in order; otherwise they go by year. */
  customOrder: boolean;
}

export type MovieEntry = ({ kind: "movie" } & Movie) | ({ kind: "saga" } & Saga);

export interface Episode {
  key: string;
  folderName: string;
  number: number | null;
  /** The last episode when one file holds several. */
  numberEnd: number | null;
  /** What the file name says, which an edited number covers. */
  fileNumber: number | null;
  numberEdited: boolean;
  title: Sourced<string>;
  overview: Sourced<string | null>;
  airDate: string | null;
  runtime: number | null;
  still: string | null;
  /** Unix seconds. */
  addedAt: number;
  file: VideoFile | null;
}

export interface Season {
  /** 0 is "Specials"; nothing while the folder waits in the review queue. */
  number: number | null;
  title: Sourced<string>;
  /** The folders it comes from: none for a miniseries, several if they share a number. */
  keys: string[];
  poster: string | null;
  /** How many episodes TMDB lists. */
  tmdbEpisodes: number | null;
  episodes: Episode[];
}

/** A folder inside a show, or a video next to the season folders, and the season it is. */
export interface Placed {
  key: string;
  name: string;
  /** How many videos a folder has; nothing for a video. */
  videos: number | null;
  /** 0 is "Specials"; nothing while it is unknown. */
  season: number | null;
  /** "Not part of the show". */
  excluded: boolean;
  /** Both as the folder rules say, without the owner's edits. */
  originalSeason: number | null;
  originalExcluded: boolean;
}

export interface Show extends Info {
  endYear: number | null;
  /** Its episodes lie directly in the show's folder. */
  miniseries: boolean;
  seasons: Season[];
  /** Videos that belong to no season yet. */
  loose: Episode[];
  /** What the owner can place in a season; empty for a show without season folders. */
  placed: Placed[];
  /** Videos inside its seasons that the owner took out. */
  excluded: Episode[];
  /** The seasons TMDB lists, specials included. */
  tmdbSeasons: { number: number; episodes: number }[];
}

/** What a shelf holds and the edit panel opens for. */
export type Entry = MovieEntry | ({ kind: "show" } & Show);

export interface Library {
  movies: MovieEntry[];
  shows: Show[];
}

export interface Track {
  kind: "video" | "audio" | "subtitle";
  codec: string | null;
  language: string | null;
  title: string | null;
  channels: number | null;
  width: number | null;
  height: number | null;
  fps: number | null;
  /** Of the codec, such as "Main 10". */
  profile: string | null;
  default: boolean;
  forced: boolean;
  /** A subtitle file next to the video. */
  externalPath: string | null;
}

export interface SearchHit {
  key: string;
  kind: "movie" | "saga" | "show" | "episode";
  title: Span[];
  /** The part of the overview with the words typed, if they are there. */
  quote: Span[] | null;
}

/** A piece of text, and whether it is what was searched for. */
export interface Span {
  text: string;
  hit: boolean;
}

export interface ScanStatus {
  running: boolean;
  done: number;
  /** 0 while the folders are still being read. */
  total: number;
  /** What went wrong in the last scan. */
  problem: string | null;
  /** When the last one ended, in seconds, since Mova was opened. */
  finishedAt: number | null;
}

export const getLibrary = () => invoke<Library>("get_library");
/** A movie, a saga with its movies, or a movie of a saga. */
export const getMovie = (key: string) => invoke<MovieEntry>("get_movie", { key });
export const getShow = (key: string) => invoke<Show>("get_show", { key });
export const fileTracks = (path: string) => invoke<Track[]>("file_tracks", { path });

export const searchLibrary = (text: string) => invoke<SearchHit[]>("search_library", { text });

/** Reads the whole Mova folder again, or just one movie, saga or show. */
export const rescan = (key?: string) => invoke<void>("rescan", { key });
export const scanStatus = () => invoke<ScanStatus>("scan_status");

export const onScanProgress = (handler: (status: ScanStatus) => void): Promise<UnlistenFn> =>
  listen<ScanStatus>("library://scan-progress", (event) => handler(event.payload));
export const onLibraryChanged = (handler: () => void): Promise<UnlistenFn> => listen("library://changed", () => handler());
