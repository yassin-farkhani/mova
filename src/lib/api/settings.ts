// The Mova folder, the TMDB key and what the owner likes. The key only travels
// towards Rust: the page can replace it, never read it. Mirrors
// src-tauri/src/settings.rs.

import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";

/** How subtitles look; src/lib/settings/subtitles.ts turns it into mpv options. */
export interface SubtitleStyle {
  font: string;
  /** Percent of the size mpv would use. */
  size: number;
  bold: boolean;
  italic: boolean;
  /** "#rrggbb", like the other colors. */
  color: string;
  /** Percent, of the text and its outline. */
  opacity: number;
  /** Tenths of a line of a 720p picture, like the shadow and the spacing. */
  outline: number;
  outlineColor: string;
  shadow: number;
  /** Percent of opacity of the box behind the text; 0 for no box. */
  background: number;
  backgroundColor: string;
  atTop: boolean;
  /** From the edge of the picture, in percent of its height. */
  distance: number;
  align: "left" | "center" | "right";
  letterSpacing: number;
  lineSpacing: number;
  /** Subtitles may use the black bars around the picture. */
  blackBars: boolean;
  /** This look also replaces the one inside .ass files. */
  restyle: boolean;
}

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
  /** Also searched for subtitles named like the video; empty for none. */
  subtitleFolder: string;
  subtitleStyle: SubtitleStyle;
  /** "system" follows Windows. */
  motion: "on" | "off" | "system";
  /** Played in a loop while no video is open; empty for none. */
  musicFile: string;
  /** Percent; 0 for silence. */
  musicVolume: number;
  /** Of the sounds of the menus, in percent; 0 for none. */
  soundVolume: number;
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
export const chooseFolder = (current?: string, title = "Choose the Mova folder") => open({ directory: true, multiple: false, defaultPath: current, title });

/** Opens the Windows file picker for music; nothing if it was cancelled. */
export const chooseMusic = (current?: string) =>
  open({ multiple: false, defaultPath: current, title: "Choose the background music", filters: [{ name: "Music", extensions: ["mp3", "m4a", "aac", "ogg", "opus", "flac", "wav", "webm"] }] });

/** The address of a music file, through the asset protocol. Rejects if it is not there. */
export const openMusic = async (file: string) => {
  await invoke<void>("open_music", { file });
  return convertFileSrc(file);
};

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
