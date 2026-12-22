// Whether a newer Mova is out. Mirrors src-tauri/src/updates.rs.

import { invoke } from "@tauri-apps/api/core";

export type Release =
  | { kind: "upToDate" }
  | { kind: "newer"; version: string }
  /** GitHub could not be asked. */
  | { kind: "unknown" };

export interface AppStatus {
  version: string;
  release: Release;
}

/** Asks GitHub, so it can take some seconds. */
export const appStatus = () => invoke<AppStatus>("app_status");
/** Opens the latest release in the browser. */
export const openReleasePage = () => invoke<void>("open_release_page");
