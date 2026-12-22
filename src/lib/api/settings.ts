// The Mova folder, the TMDB key and what the owner likes. The key only travels
// towards Rust: the page can replace it, never read it. Mirrors
// src-tauri/src/settings.rs.

import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";

export interface Preferences {
  /** Leave samples, trailers and extras out of the library. */
  skipExtras: boolean;
  hardwareDecoding: boolean;
  /** Seconds moved by the arrows. */
  seekStep: number;
  autoplayNext: boolean;
  /** Seconds before the end in which the next video is announced. */
  countdown: number;
  /** Language codes, "eng"; empty for what the video starts with. */
  audioLanguage: string;
  subtitleLanguage: string;
  subtitlesOn: boolean;
  /** "system" follows Windows. */
  motion: "on" | "off" | "system";
  /** The white keycaps on top of the buttons. */
  showKeys: boolean;
}

export interface Settings {
  movaFolder: string | null;
  watchFolder: boolean;
  hasTmdbKey: boolean;
  /** The owner chose to go on without a key. */
  tmdbSkipped: boolean;
  preferences: Preferences;
}

export interface FolderCheck {
  hasMovies: boolean;
  hasShows: boolean;
}

export const getSettings = () => invoke<Settings>("get_settings");
export const setPreferences = (preferences: Preferences) => invoke<void>("set_preferences", { preferences });

/** Opens the Windows folder picker; nothing if it was cancelled. */
export const chooseFolder = (current?: string) =>
  open({ directory: true, multiple: false, defaultPath: current, title: "Choose the Mova folder" });

/** Looks at a folder without changing it. Rejects if Mova cannot use it. */
export const inspectFolder = (folder: string) => invoke<FolderCheck>("inspect_folder", { folder });

/** Creates Movies and Shows if they are missing and remembers the folder. */
export const setMovaFolder = (folder: string) => invoke<void>("set_mova_folder", { folder });

/** Shows the Mova folder in Explorer. */
export const openMovaFolder = () => invoke<void>("open_mova_folder");

export const setWatchFolder = (on: boolean) => invoke<void>("set_watch_folder", { on });

/** Checks the key with TMDB and stores it. Rejects, storing nothing, if it does not work. */
export const setTmdbKey = (key: string) => invoke<void>("set_tmdb_key", { key });
export const checkTmdbKey = () => invoke<void>("check_tmdb_key");
export const deleteTmdbKey = () => invoke<void>("delete_tmdb_key");
export const skipTmdbKey = () => invoke<void>("skip_tmdb_key");

/** Bytes. */
export const imageCacheSize = () => invoke<number>("image_cache_size");
/** Deletes every picture; a scan downloads them again. */
export const renewImages = () => invoke<void>("renew_images");

export type WebPage = "tmdbKey" | "tmdb" | "release" | "source" | "mpvSource";
/** In the owner's browser. */
export const openWebPage = (page: WebPage) => invoke<void>("open_web_page", { page });
