// The Mova folder and the TMDB key. The key only travels towards Rust: the page
// can replace it, never read it.

import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";

export interface Settings {
  movaFolder: string | null;
  watchFolder: boolean;
  hasTmdbKey: boolean;
  /** The owner chose to go on without a key. */
  tmdbSkipped: boolean;
  /** The library meter in the top-right corner. */
  showMeter: boolean;
}

export interface FolderCheck {
  hasMovies: boolean;
  hasShows: boolean;
}

export const getSettings = () => invoke<Settings>("get_settings");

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

export const setShowMeter = (on: boolean) => invoke<void>("set_show_meter", { on });

/** Checks the key with TMDB and stores it. Rejects, storing nothing, if it does not work. */
export const setTmdbKey = (key: string) => invoke<void>("set_tmdb_key", { key });
export const checkTmdbKey = () => invoke<void>("check_tmdb_key");
export const deleteTmdbKey = () => invoke<void>("delete_tmdb_key");
export const skipTmdbKey = () => invoke<void>("skip_tmdb_key");
/** Opens the owner's TMDB key page in the browser. */
export const openTmdbKeyPage = () => invoke<void>("open_tmdb_key_page");
