// Audio and subtitle tracks from mpv's `track-list`, labelled for the TrackMenu.

import { SIZES } from "#lib/settings/subtitles.ts";

/** The fields of a `track-list` entry that the menus use. */
interface MpvTrack {
  id: number;
  type: "video" | "audio" | "sub";
  title?: string;
  lang?: string;
  codec?: string;
  default?: boolean;
  forced?: boolean;
  external?: boolean;
  "external-filename"?: string;
  selected?: boolean;
  "demux-channel-count"?: number;
}

export interface Track {
  id: number;
  /** The same track in the next episode: "eng/Commentary". Ids differ from file to file. */
  key: string;
  name: string;
  detail: string;
  external: boolean;
  /** Of an external track: where it is. */
  file?: string;
  lang?: string;
  selected: boolean;
}

/** What the subtitle menu can do besides picking a track. */
export type MenuAction = "load" | "timing" | "size";

/** One line of a player menu. */
export interface MenuItem {
  id: number | null | MenuAction;
  name: string;
  detail?: string;
  checked: boolean;
  /** It does something, rather than being one of several to choose from. */
  action?: boolean;
  /** A line above it. */
  separated?: boolean;
}

export interface TrackLists {
  audio: Track[];
  subs: Track[];
}

const languages = new Intl.DisplayNames(["en"], { type: "language" });

/** "English" from "eng" or "en". */
export function languageName(code: string | null | undefined): string | undefined {
  if (!code) return undefined;
  try {
    return languages.of(code) ?? code;
  } catch {
    return code;
  }
}

export function channels(count: number | null | undefined): string | undefined {
  switch (count) {
    case undefined:
    case null:
      return undefined;
    case 1:
      return "Mono";
    case 2:
      return "Stereo";
    case 6:
      return "5.1";
    case 8:
      return "7.1";
    default:
      return `${count} ch`;
  }
}

const CODECS: Record<string, string> = {
  subrip: "SRT",
  ass: "ASS",
  ssa: "SSA",
  hdmv_pgs_subtitle: "PGS",
  dvd_subtitle: "VobSub",
  mov_text: "Text",
  webvtt: "WebVTT",
  eac3: "E-AC3",
  truehd: "TrueHD",
};

export function codecName(codec: string | null | undefined): string | undefined {
  if (!codec) return undefined;
  if (codec.startsWith("pcm_")) return "PCM";
  return CODECS[codec] ?? codec.toUpperCase();
}

function fileName(path: string | undefined): string | undefined {
  return path?.split(/[\\/]/).pop();
}

function toTrack(t: MpvTrack): Track {
  const key = `${t.lang ?? ""}/${t.title ?? (t.lang ? "" : t.id)}`;
  const lang = languageName(t.lang);
  // mpv titles an external file with its extension ("srt"): name it by language instead.
  if (t.external) {
    const detail = [codecName(t.codec), fileName(t["external-filename"])].filter(Boolean).join(" · ");
    return { id: t.id, key, name: lang ?? "External", detail, external: true, file: t["external-filename"], lang: t.lang, selected: Boolean(t.selected) };
  }
  const name = t.title && lang && !t.title.toLowerCase().includes(lang.toLowerCase()) ? `${lang} · ${t.title}` : (t.title ?? lang ?? `Track ${t.id}`);
  const source = t.default ? "Default" : t.forced ? "Forced" : "Embedded";
  const detail = [codecName(t.codec), t.type === "audio" ? channels(t["demux-channel-count"]) : undefined, source]
    .filter((part): part is string => Boolean(part))
    .join(" · ");
  return { id: t.id, key, name, detail, external: false, lang: t.lang, selected: Boolean(t.selected) };
}

/** Splits mpv's `track-list` into labelled audio and subtitle tracks; external subtitles go last. */
export function parseTrackList(list: unknown): TrackLists {
  const tracks = Array.isArray(list) ? (list as MpvTrack[]) : [];
  const subs = tracks.filter((t) => t.type === "sub").map(toTrack);
  return {
    audio: tracks.filter((t) => t.type === "audio").map(toTrack),
    subs: [...subs.filter((t) => !t.external), ...subs.filter((t) => t.external)],
  };
}

/** What was chosen before, or another track in its language. */
export const sameTrack = (tracks: readonly Track[], key: string): Track | undefined =>
  tracks.find((t) => t.key === key) ?? (key.startsWith("/") ? undefined : tracks.find((t) => t.key.startsWith(key.slice(0, key.indexOf("/") + 1))));

const asWindows = (path: string) => path.replaceAll("/", "\\").toLowerCase();
export const samePath = (a: string, b: string) => asWindows(a) === asWindows(b);
export const folderOf = (path: string) => path.slice(0, Math.max(path.lastIndexOf("/"), path.lastIndexOf("\\")));
const nameOf = (path: string) => (fileName(path) ?? "").replace(/\.[^.]*$/, "").toLowerCase();

/**
 * The subtitle file that belongs to a video: the one with its same name, first
 * from its same folder, or else one that only adds a language ("Movie.en.srt").
 */
export function ownFile(subs: readonly Track[], video: string, languages: readonly string[]): Track | undefined {
  const name = nameOf(video);
  const near = (t: Track) => samePath(folderOf(t.file ?? ""), folderOf(video));
  const files = subs.filter((t) => t.file !== undefined);
  const ranked = [...files.filter(near), ...files.filter((t) => !near(t))];
  const named = (t: Track) => nameOf(t.file ?? "");
  return ranked.find((t) => named(t) === name) ?? ranked.find((t) => named(t).startsWith(`${name}.`) && languages.includes(t.lang ?? ""));
}

/** The tracks as menu items, external files under a line; with "Off" first for subtitles. */
export function trackItems(tracks: readonly Track[], allowOff = false): MenuItem[] {
  const items: MenuItem[] = tracks.map((t, i) => ({
    id: t.id,
    name: t.name,
    detail: t.detail,
    checked: t.selected,
    separated: t.external && !tracks[i - 1]?.external,
  }));
  return allowOff ? [{ id: null, name: "Off", checked: !tracks.some((t) => t.selected) }, ...items] : items;
}

/** "0.5 s later" */
export function timing(delay: number): string {
  const seconds = Math.round(delay * 10) / 10;
  return seconds === 0 ? "As in the file" : `${Math.abs(seconds)} s ${seconds > 0 ? "later" : "earlier"}`;
}

/** Under the tracks: a file from anywhere, and the settings to touch while watching. */
export const subtitleActions = (delay: number, size: number): MenuItem[] => [
  { id: "load", name: "Load a file…", detail: "From anywhere on this PC", checked: false, separated: true, action: true },
  { id: "timing", name: "Timing", detail: timing(delay), checked: false, action: true },
  { id: "size", name: "Size", detail: `${size}%`, checked: false, action: true },
];

/** Steps in seconds; 0 goes back to the times in the file. */
export const timingItems = (delay: number): MenuItem[] => [
  ...[-1, -0.1].map((step) => ({ id: step, name: timing(step), detail: "Each time you press it", checked: false, action: true })),
  { id: 0, name: timing(0), checked: Math.abs(delay) < 0.05 },
  ...[0.1, 1].map((step) => ({ id: step, name: timing(step), detail: "Each time you press it", checked: false, action: true })),
];

export const sizeItems = (size: number): MenuItem[] => SIZES.map((s) => ({ id: s, name: `${s}%`, checked: s === size }));

const SPEEDS = [0.75, 1, 1.25, 1.5, 1.75, 2];

export const speedItems = (speed: number): MenuItem[] =>
  SPEEDS.map((s) => ({ id: s, name: s === 1 ? "Normal" : `${s}×`, checked: Math.abs(s - speed) < 0.01 }));
