// The review queue and the owner's edits. Every edit stays in Mova's database:
// nothing here changes a file. Mirrors src-tauri/src/review.rs.

import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export type Reason =
  | { kind: "closeMatches"; count: number }
  | { kind: "noMatch" }
  | { kind: "noSeasonNumber" }
  /** TMDB lists `count` seasons, and this is not one of them. */
  | { kind: "seasonNotListed"; count: number }
  | { kind: "notInASeason" }
  | { kind: "noEpisodeNumber" };

export interface Candidate {
  tmdbId: number;
  title: string;
  originalTitle: string | null;
  year: number | null;
  overview: string | null;
  /** As TMDB gives it; `cacheImages` turns it into a file. */
  posterPath: string | null;
}

export interface ReviewItem {
  kind: "movie" | "movieInSaga" | "show" | "season" | "loose" | "episodes";
  /** What the answer applies to; for a group of files, the folder they are in. */
  key: string;
  folder: string;
  title: string;
  reason: Reason;
  candidates: Candidate[];
  /** The videos of a group. */
  files: { key: string; name: string }[];
}

export type Field = "name" | "year" | "overview" | "poster" | "backdrop" | "collection" | "number" | "season" | "order" | "excluded";

const plural = (count: number, one: string, many: string) => `${count} ${count === 1 ? one : many}`;

export function reasonText(reason: Reason): string {
  switch (reason.kind) {
    case "closeMatches":
      return `${plural(reason.count, "close match", "close matches")} on TMDB`;
    case "noMatch":
      return "No match on TMDB";
    case "noSeasonNumber":
      return "No season number in the folder name";
    case "seasonNotListed":
      return `TMDB lists ${plural(reason.count, "season", "seasons")}`;
    case "notInASeason":
      return "Not in a season";
    case "noEpisodeNumber":
      return "No episode number in the file name";
  }
}

export const getReviewList = () => invoke<ReviewItem[]>("review_list");
export const onReviewChanged = (handler: () => void): Promise<UnlistenFn> => listen("review://changed", () => handler());

export const pickMatch = (key: string, tmdbId: number) => invoke<void>("pick_match", { key, tmdbId });
/** "Not on TMDB": the item keeps the name of its folder. */
export const keepFolderName = (key: string) => invoke<void>("keep_folder_name", { key });
/** Forgets a match, so Mova looks for one by itself again. */
export const searchMatchAgain = (key: string) => invoke<void>("search_match_again", { key });
/** Searches with the owner's own words; the key tells movies, shows and sagas apart. */
export const searchTmdb = (key: string, query: string, year?: number) =>
  invoke<Candidate[]>("search_tmdb", { key, query, year });
/**
 * The posters and backdrops to choose from, as an edit calls them, the one in use first.
 * `tmdbId` is for a match that is not saved yet.
 */
export const titleImages = (key: string, tmdbId?: number) => invoke<{ posters: string[]; backdrops: string[] }>("title_images", { key, tmdbId });
/** Keeps a copy of the owner's own picture, as JPEG; returns what an edit calls it. */
export const keepPicture = (kind: "poster" | "backdrop", jpeg: Uint8Array) => invoke<string>("keep_picture", { kind, bytes: Array.from(jpeg) });
/** Downloads pictures to choose from; returns the file of each path that has one. */
export const cacheImages = (kind: "poster" | "backdrop", paths: string[]) => invoke<Record<string, string>>("cache_images", { kind, paths });

/** The season of a folder (0 is "Specials"), or the season a loose video belongs to. */
export const assignSeason = (key: string, number: number) => invoke<void>("assign_season", { key, number });
/** "Not part of the show", for a season folder or a video. */
export const setExcluded = (key: string, excluded: boolean) => invoke<void>("set_excluded", { key, excluded });
export const numberEpisodes = (episodes: { key: string; number: number }[]) =>
  invoke<void>("number_episodes", { episodes });

/** One change of the edit panel: a new value, or null to go back to the original. */
export interface Edit {
  key: string;
  field: Field;
  value: string | null;
}
/** Saves the changes together, all of them or none; `key` is the item the panel was opened for. */
export const saveEdits = (key: string, edits: Edit[]) => invoke<void>("save_edits", { key, edits });
export const setOverride = (key: string, field: Field, value: string) =>
  invoke<void>("set_override", { key, field, value });
export const resetOverride = (key: string, field: Field) => invoke<void>("reset_override", { key, field });
/** The edits of one movie, saga or show, and of what is inside it. */
export interface EditedEntry {
  key: string;
  /** Those of its own. */
  fields: Field[];
  /** How many things inside it have edits. */
  inside: number;
}
/** Also those whose folder is away. */
export const listEdits = () => invoke<EditedEntry[]>("list_edits");
/** Takes back every edit of an entry and of what is inside it. */
export const resetEntry = (key: string) => invoke<void>("reset_entry", { key });
export const resetOverrides = (key: string) => invoke<void>("reset_overrides", { key });
