// What Rust remembers of playback: where each video was left, the audio and
// subtitles chosen. Mirrors src-tauri/src/playback.rs, which follows mpv by itself.

import { invoke } from "@tauri-apps/api/core";

/** By language and name (`Track.key`), or "off"; nothing if the owner never chose. */
export interface TrackChoice {
  audio: string | null;
  subtitle: string | null;
}

export interface Started {
  /** Where the video is on disk. */
  file: string;
  choice: TrackChoice;
}

/** Follows this video from now on, and saves the one before. Rejects if the file is gone. */
export const startPlayback = (path: string, owner: string) => invoke<Started>("start_playback", { path, owner });
export const endPlayback = () => invoke<void>("end_playback");

/** For a movie, or for every episode of a show. */
export const chooseTrack = (owner: string, choice: Partial<TrackChoice>) => invoke<void>("choose_track", { owner, audio: choice.audio ?? null, subtitle: choice.subtitle ?? null });

/** Not watched, and nothing to resume: one video, or all of a movie, saga or show. */
export const resetProgress = (key: string) => invoke<void>("reset_progress", { key });

/** Until it is played again. */
export const removeFromContinue = (key: string) => invoke<void>("remove_from_continue", { key });
