// What Rust remembers of playback: where each video was left, the audio and
// subtitles chosen. Mirrors src-tauri/src/playback.rs, which follows mpv by itself.

import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";

/** By language and name (`Track.key`), or "off"; nothing if the owner never chose. */
export interface TrackChoice {
  audio: string | null;
  subtitle: string | null;
}

/** The subtitles of one video, on top of the tracks chosen for its movie or show. */
export interface VideoSubtitles {
  /** Loaded by the owner, from anywhere on the PC. */
  file: string | null;
  /** The loaded file is what shows. */
  chosen: boolean;
  /** Seconds later; earlier below zero. */
  delay: number;
}

export interface Started {
  /** Where the video is on disk. */
  file: string;
  choice: TrackChoice;
  subtitles: VideoSubtitles;
}

/** Follows this video from now on, and saves the one before. Rejects if the file is gone. */
export const startPlayback = (path: string, owner: string) => invoke<Started>("start_playback", { path, owner });
export const endPlayback = () => invoke<void>("end_playback");

/** For a movie, or for every episode of a show. */
export const chooseTrack = (owner: string, choice: Partial<TrackChoice>) => invoke<void>("choose_track", { owner, audio: choice.audio ?? null, subtitle: choice.subtitle ?? null });

export const saveVideoSubtitles = (path: string, subtitles: VideoSubtitles) => invoke<void>("save_video_subtitles", { path, subtitles });

/** Opens the Windows file picker in a folder; nothing if it was cancelled. */
export const chooseSubtitleFile = (folder: string) =>
  open({
    multiple: false,
    directory: false,
    // The picker does not know the slashes Mova keeps its paths with.
    defaultPath: folder.replaceAll("/", "\\"),
    title: "Load subtitles",
    filters: [{ name: "Subtitles", extensions: ["srt", "ass", "ssa", "vtt", "sub", "sup", "smi", "txt"] }],
  });

/** Not watched, and nothing to resume: one video, or all of a movie, saga or show. */
export const resetProgress = (key: string) => invoke<void>("reset_progress", { key });

/** Until it is played again. */
export const removeFromContinue = (key: string) => invoke<void>("remove_from_continue", { key });
