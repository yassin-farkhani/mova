// The libmpv player in the main window. mpv draws below the WebView; this
// module drives it and mirrors its state for the controls. What is worth keeping
// (progress, chosen tracks) is saved by Rust, src-tauri/src/playback.rs.

import {
  command,
  destroy,
  getProperty,
  init,
  listenEvents,
  observeProperties,
  setProperty,
  type MpvObservableProperty,
} from "tauri-plugin-libmpv-api";
import type { UnlistenFn } from "@tauri-apps/api/event";
import { resolveResource } from "@tauri-apps/api/path";
import { notify } from "#lib/nav/notice.svelte.ts";
import { allCodes } from "#lib/settings/languages.ts";
import { preferences } from "#lib/settings/preferences.svelte.ts";
import { subtitleOptions } from "#lib/settings/subtitles.ts";
import { mpvOptions, VOLUME_STEP } from "./options.ts";
import type { Started, TrackChoice, VideoSubtitles } from "#lib/api/playback.ts";
import { ownFile, parseTrackList, sameTrack, type TrackLists } from "./tracks.ts";

// Node properties (track-list) are only ever observed: a one-off
// getProperty(name, "node") crashes the app with libmpv-wrapper 0.1.1
// (docs/player-proof.md, Findings).
const OBSERVED = [
  ["pause", "flag"],
  ["time-pos", "double", "none"],
  ["duration", "double", "none"],
  ["demuxer-cache-time", "double", "none"],
  ["volume", "double"],
  ["mute", "flag"],
  ["speed", "double"],
  ["eof-reached", "flag", "none"],
  ["track-list", "node"],
  ["idle-active", "flag"],
  ["hwdec-current", "string", "none"],
  ["video-codec", "string", "none"],
  ["width", "int64", "none"],
  ["height", "int64", "none"],
  ["media-title", "string", "none"],
] as const satisfies MpvObservableProperty[];

/** How often the shown time follows mpv's position, which changes every frame. */
const POSITION_INTERVAL_MS = 250;

class Player {
  ready = $state(false);
  /** There is a picture (playing or paused). The page turns transparent while true. */
  active = $state(false);
  paused = $state(true);
  position = $state(0);
  duration = $state(0);
  buffered = $state(0);
  volume = $state(100);
  muted = $state(false);
  speed = $state(1);
  /** On the last picture, where mpv waits. */
  ended = $state(false);
  /** mpv could not open the file, or gave up on it. */
  failed = $state(false);
  tracks: TrackLists = $state({ audio: [], subs: [] });
  /** Seconds the subtitles come later; earlier below zero. */
  subtitleDelay = $state(0);
  title = $state("");
  /** Diagnostics for docs/player-proof.md. */
  hwdec = $state("");
  codec = $state("");
  size = $state("");
  positionEventsPerSecond = $state(0);

  #unlisten: UnlistenFn[] = [];
  #timer: ReturnType<typeof setInterval> | undefined;
  #rawPosition = 0;
  #positionEvents = 0;
  #tick = 0;
  #closing = false;
  #fileLoaded = false;
  /** Waits for the tracks of the file that is opening. */
  #choice: TrackChoice | undefined;
  /** The file the owner loaded for this video. */
  #loaded: VideoSubtitles | undefined;
  #file = "";

  async start() {
    if (this.ready) return;
    const failures = await listenEvents((event) => {
      if (event.event === "end-file" && event.reason === "error") this.failed = true;
      if (event.event === "file-loaded") {
        this.#fileLoaded = true;
        if (this.#loaded?.file) this.addSubtitle(this.#loaded.file, this.#loaded.chosen).catch(notify);
      }
      this.#applyChoice();
    });
    const changes = await observeProperties(OBSERVED, ({ name, data }) => {
      switch (name) {
        case "pause":
          this.paused = data;
          break;
        case "time-pos":
          this.#rawPosition = data ?? 0;
          this.#positionEvents++;
          // Not from "idle-active": it also says no before the first file is open.
          if (data !== null && !this.#closing) this.active = true;
          break;
        case "duration":
          this.duration = data ?? 0;
          break;
        case "demuxer-cache-time":
          this.buffered = data ?? 0;
          break;
        case "volume":
          this.volume = data;
          break;
        case "mute":
          this.muted = data;
          break;
        case "speed":
          this.speed = data;
          break;
        case "eof-reached":
          this.ended = data ?? false;
          break;
        case "track-list":
          this.tracks = parseTrackList(data);
          this.#applyChoice();
          break;
        case "idle-active":
          if (data) this.active = false;
          break;
        case "hwdec-current":
          this.hwdec = data ?? "";
          break;
        case "video-codec":
          this.codec = data ?? "";
          break;
        case "width":
        case "height":
          void this.#readSize();
          break;
        case "media-title":
          this.title = data ?? "";
          break;
      }
    });
    this.#unlisten = [failures, changes];
    // An instance left by a page reload would skip init and never re-send its
    // current state, so start from a fresh one.
    await destroy();
    await init({ initialOptions: mpvOptions(preferences(), await resolveResource("fonts")), observedProperties: OBSERVED });
    this.#timer = setInterval(() => {
      this.position = this.#rawPosition;
      if (++this.#tick % (1000 / POSITION_INTERVAL_MS) === 0) {
        this.positionEventsPerSecond = this.#positionEvents;
        this.#positionEvents = 0;
      }
    }, POSITION_INTERVAL_MS);
    this.ready = true;
  }

  async #readSize() {
    try {
      const w = await getProperty("width", "int64");
      const h = await getProperty("height", "int64");
      this.size = w && h ? `${w} × ${h}` : "";
    } catch {
      // No video yet (or any more): mpv reports the property as unavailable.
      this.size = "";
    }
  }

  /** Opens a file with the tracks chosen before, optionally at a saved position in seconds. */
  async open({ file, choice, subtitles }: Started, start?: number) {
    // Before anything is awaited, so nothing of the last video shows with this one.
    this.failed = this.ended = this.#fileLoaded = false;
    this.tracks = { audio: [], subs: [] };
    this.#choice = choice;
    this.#loaded = subtitles;
    this.#file = file;
    this.position = this.#rawPosition = start ?? 0;
    await this.start();
    await this.setSubtitleDelay(subtitles.delay);
    const args: (string | number)[] = [file];
    if (start && start > 0) args.push("replace", -1, `start=${start}`);
    await command("loadfile", args);
    await setProperty("pause", false);
  }

  #applyChoice() {
    const { audio, subs } = this.tracks;
    if (!this.#choice || !this.#fileLoaded || audio.length + subs.length === 0) return;
    const { audio: spoken, subtitle } = this.#choice;
    this.#choice = undefined;
    const voice = spoken === null ? undefined : sameTrack(audio, spoken);
    if (voice && !voice.selected) void this.setAudio(voice.id);
    // Loaded for this very video, so it goes before what was chosen for the whole show.
    if (this.#loaded?.chosen) return;
    if (subtitle === "off") return void this.setSubtitle(null);
    const { subtitlesOn, subtitleLanguage } = preferences();
    const chosen = subtitle === null ? undefined : sameTrack(subs, subtitle);
    const text = chosen ?? (subtitlesOn ? ownFile(subs, this.#file, allCodes(subtitleLanguage).split(",")) : undefined);
    if (text && !text.selected) void this.setSubtitle(text.id);
  }

  togglePause = () => setProperty("pause", !this.paused);

  async seekTo(seconds: number) {
    const to = Math.max(0, Math.min(seconds, this.duration || seconds));
    this.position = this.#rawPosition = to;
    await command("seek", [to, "absolute+exact"]);
  }

  seekBy = (seconds: number) => this.seekTo(this.#rawPosition + seconds);

  async setVolume(percent: number) {
    const v = Math.round(Math.max(0, Math.min(100, percent)));
    this.volume = v;
    await setProperty("volume", v);
    if (this.muted && v > 0) await setProperty("mute", false);
  }

  volumeBy = (step: number) => this.setVolume(this.volume + step * VOLUME_STEP);
  setSpeed = (speed: number) => setProperty("speed", speed);
  toggleMute = () => setProperty("mute", !this.muted);
  // Track ids go as strings: the wrapper sends JS numbers as doubles, which
  // mpv refuses for aid and sid.
  setAudio = (id: number) => setProperty("aid", String(id));
  setSubtitle = (id: number | null) => setProperty("sid", id === null ? "no" : String(id));

  /** Adds a file from anywhere to the tracks of this video, and shows it if asked. */
  addSubtitle = (file: string, show: boolean) =>
    command("sub-add", [file, show ? "cached" : "auto"]).catch(() => {
      throw new Error("Mova cannot read these subtitles");
    });

  async setSubtitleDelay(seconds: number) {
    this.subtitleDelay = seconds;
    await setProperty("sub-delay", String(seconds));
  }

  /** Takes the look from the settings again, while a video plays. */
  async restyle() {
    for (const [name, value] of Object.entries(subtitleOptions(preferences().subtitleStyle))) await setProperty(name, value);
  }

  /** Ends playback. mpv goes too: idle, it would keep its video buffers, over 1 GB after a 4K file. */
  async dispose() {
    clearInterval(this.#timer);
    // The page is solid again before the video goes from below it.
    this.#closing = true;
    this.active = false;
    try {
      await destroy();
    } finally {
      // Last, since mpv still reports while it closes.
      this.#unlisten.forEach((unlisten) => unlisten());
      this.#unlisten = [];
      this.ready = false;
      this.#closing = false;
    }
  }
}

export const player = new Player();
