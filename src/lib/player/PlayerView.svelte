<script lang="ts">
  // The controls drawn by the WebView over mpv's video, as in
  // design/mockups/player-episode.html and player-tracks.html. Nothing here may
  // use backdrop-filter: the WebView cannot see the video below it.
  import { onMount } from "svelte";
  import { cubicIn } from "svelte/easing";
  import { fade } from "svelte/transition";
  import Icon from "#lib/components/Icon.svelte";
  import Stage from "#lib/components/Stage.svelte";
  import WindowButtons from "#lib/components/WindowButtons.svelte";
  import { isFullscreen, onFullscreenChange, setFullscreen } from "#lib/api/window.ts";
  import { notice } from "#lib/nav/notice.svelte.ts";
  import { CLOSE_MS, motionOn, press } from "#lib/motion/motion.ts";
  import { player } from "./player.svelte.ts";
  import { loadSubtitle, pickAudio, pickSubtitle, resizeSubtitles, shiftSubtitles } from "./playing.svelte.ts";
  import { formatTime } from "./format.ts";
  import { preferences } from "#lib/settings/preferences.svelte.ts";
  import { SEEK_STEP_LONG } from "./options.ts";
  import SeekBar from "./SeekBar.svelte";
  import type { NextVideo } from "#lib/library/videos.ts";
  import TrackMenu from "./TrackMenu.svelte";
  import { sizeItems, speedItems, subtitleActions, timing, timingItems, trackItems, type MenuItem } from "./tracks.ts";
  import UpNext from "./UpNext.svelte";

  let {
    title,
    meta = "",
    backLabel,
    next,
    onnext,
    onexit,
  }: {
    title?: string;
    meta?: string;
    backLabel: string;
    /** The next episode, or the next movie of a saga. */
    next?: NextVideo;
    onnext: () => void;
    onexit: () => void;
  } = $props();

  /** --duration-idle: controls and cursor hide after this long without input. */
  const IDLE_MS = 3000;

  type Menu = "audio" | "subs" | "speed" | "timing" | "size";
  let menu: Menu | null = $state(null);
  let trackMenu: TrackMenu | undefined = $state();
  let playButton: HTMLButtonElement | undefined = $state();
  let backButton: HTMLButtonElement | undefined = $state();
  let forwardButton: HTMLButtonElement | undefined = $state();
  let fullscreen = $state(false);
  let awake = $state(true);
  let idleTimer: ReturnType<typeof setTimeout> | undefined;
  let volumeShown = $state(false);
  let volumeTimer: ReturnType<typeof setTimeout> | undefined;

  /** Real seconds, whatever the speed. */
  const left = $derived(Math.max(0, player.duration - player.position) / player.speed);
  const { seekStep, autoplayNext, countdown, subtitleStyle } = $derived(preferences());
  /** Without autoplay the next one is only offered, once this one is over. */
  const ending = $derived(player.active && player.duration > 0 && (player.ended || (autoplayNext && left <= countdown)));
  /** The owner wants to see this one to its last picture. */
  let staying = $state(false);
  const announced = $derived(next !== undefined && ending && !staying);
  $effect(() => {
    // Going back, or on to another video, asks again.
    if (!ending) staying = false;
    else if (autoplayNext && player.ended && announced) onnext();
  });

  const visible = $derived(awake || player.paused || menu !== null);

  function wake() {
    awake = true;
    clearTimeout(idleTimer);
    idleTimer = setTimeout(() => (awake = false), IDLE_MS);
  }

  function showVolume() {
    volumeShown = true;
    clearTimeout(volumeTimer);
    volumeTimer = setTimeout(() => (volumeShown = false), 1200);
  }

  const toggleFullscreen = () => setFullscreen(!fullscreen);
  const toggleMenu = (which: Menu) => (menu = menu === which ? null : which);
  /** Timing and size open from the subtitles, and go back to them. */
  const inSubs = $derived(menu === "subs" || menu === "timing" || menu === "size");
  const toggleSubs = () => (menu = inSubs ? null : "subs");

  function onSubtitles(id: MenuItem["id"]) {
    if (id === "load") {
      menu = null;
      void loadSubtitle();
    } else if (typeof id === "string") menu = id;
    else pickSubtitle(id);
  }

  /** A held key would restart the ripple before it is ever seen. */
  const RIPPLE_GAP_MS = 300;
  /** --duration-ripple */
  const RIPPLE_MS = 800;
  /** Presses this close to each other add up: three of 10 s show 30 s. */
  const TOGETHER_MS = 900;
  let ripple = $state({ count: 0, seconds: 0 });
  let rippling = $state(false);
  let rippleTimer: ReturnType<typeof setTimeout> | undefined;
  let rippledAt = 0;
  let soughtAt = -Infinity;

  function seek(seconds: number) {
    void player.seekBy(seconds);
    const now = performance.now();
    const more = now - soughtAt < TOGETHER_MS && Math.sign(seconds) === Math.sign(ripple.seconds);
    const again = !more || now - rippledAt >= RIPPLE_GAP_MS;
    soughtAt = now;
    if (again) rippledAt = now;
    ripple = { count: ripple.count + (again ? 1 : 0), seconds: more ? ripple.seconds + seconds : seconds };
    rippling = true;
    clearTimeout(rippleTimer);
    rippleTimer = setTimeout(() => (rippling = false), RIPPLE_MS);
  }

  /** The menu closes in one piece, without the stagger it opened with. */
  const sinkAway = (_node: Element) => ({
    duration: motionOn() ? CLOSE_MS : 0,
    easing: cubicIn,
    css: (t: number) => `opacity: ${t}; transform: translateY(${(1 - t) * 24}px) scale(${0.94 + t * 0.06})`,
  });

  /** These show what they change by themselves, without the controls over the picture. */
  const QUIET_KEYS = ["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown", "m", "M"];

  function onKeydown(event: KeyboardEvent) {
    if (!QUIET_KEYS.includes(event.key)) wake();
    if (event.ctrlKey || event.altKey || event.metaKey) return;
    const key = event.key.length === 1 ? event.key.toLowerCase() : event.key;
    let handled = true;
    switch (key) {
      case " ":
        void player.togglePause();
        press(playButton);
        break;
      case "ArrowLeft":
        seek(-(event.shiftKey ? SEEK_STEP_LONG : seekStep));
        press(backButton);
        break;
      case "ArrowRight":
        seek(event.shiftKey ? SEEK_STEP_LONG : seekStep);
        press(forwardButton);
        break;
      case "ArrowUp":
      case "ArrowDown": {
        const step = key === "ArrowUp" ? -1 : 1;
        if (menu) trackMenu?.move(step);
        else {
          void player.volumeBy(-step);
          showVolume();
        }
        break;
      }
      case "m":
        void player.toggleMute();
        showVolume();
        break;
      case "f":
        void toggleFullscreen();
        break;
      case "a":
        toggleMenu("audio");
        break;
      case "s":
        toggleSubs();
        break;
      case "n":
        if (next) onnext();
        break;
      case "Enter":
        if (announced && !menu) onnext();
        else handled = false;
        break;
      case "Escape":
        if (menu === "timing" || menu === "size") menu = "subs";
        else if (menu) menu = null;
        else if (announced) staying = true;
        else if (fullscreen) void setFullscreen(false);
        else onexit();
        break;
      default:
        handled = false;
    }
    if (handled) event.preventDefault();
  }

  function onDblclick(event: MouseEvent) {
    const target = event.target as Element | null;
    if (target?.closest("button, [role='slider'], [role='menu']")) return;
    void toggleFullscreen();
  }

  onMount(() => {
    wake();
    void isFullscreen().then((f) => (fullscreen = f));
    const unlisten = onFullscreenChange((f) => (fullscreen = f));
    return () => {
      clearTimeout(idleTimer);
      clearTimeout(volumeTimer);
      clearTimeout(rippleTimer);
      void unlisten.then((f) => f());
      // Leaving the player never leaves the window fullscreen.
      void setFullscreen(false);
    };
  });
</script>

<svelte:window onkeydown={onKeydown} />

<div
  class={["mova-root player", { "is-hidden": !visible }]}
  data-theme="dark"
  role="presentation"
  onpointermove={wake}
  onpointerdown={wake}
  ondblclick={onDblclick}
>
  <div class="pl-shade-top fade"></div>
  <div class="pl-shade-bot fade"></div>

  <Stage>
    {#if !fullscreen}<div class="drag" data-tauri-drag-region></div>{/if}

    <div class="pl-head top">
      <button class="pl-back" onclick={onexit}>
        <span class="mv-k" style="border-color: currentColor">Esc</span>
        <svg class="mova-icon" viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M14.5 5.5L8 12l6.5 6.5" /></svg>
        {backLabel}
      </button>
      <div class="pl-title">
        {#if meta}<small>{meta}</small>{/if}
        <b>{title || player.title}</b>
      </div>
    </div>

    {#if !fullscreen}<div class="pl-win top"><WindowButtons /></div>{/if}

    {#if volumeShown && !visible}
      <div class="sound" role="status" transition:fade={{ duration: motionOn() ? 160 : 0 }}>
        <img class="mova-gicon" src={player.muted ? "/brand/icons/mute.png" : "/brand/icons/volume.png"} width="40" height="40" alt="" draggable="false" />
        <span class="mova-meter"><span style:width="{player.muted ? 0 : player.volume}%"></span></span>
        <b>{player.muted ? "Muted" : `${Math.round(player.volume)}%`}</b>
      </div>
    {/if}

    {#key ripple.count}
      {#if rippling}
        <div class={["ripple", { ahead: ripple.seconds > 0 }]} aria-hidden="true">
          {ripple.seconds > 0 ? "+" : "−"}{Math.abs(ripple.seconds)} s
        </div>
      {/if}
    {/key}

    {#if menu}
      <div class="pl-tracks" out:sinkAway>
        {#key menu}
          {#if menu === "audio"}
            <TrackMenu bind:this={trackMenu} header="Audio" items={trackItems(player.tracks.audio)} onpick={(id) => typeof id === "number" && pickAudio(id)} />
          {:else if menu === "subs"}
            <TrackMenu bind:this={trackMenu} header="Subtitles" items={[...trackItems(player.tracks.subs, true), ...subtitleActions(player.subtitleDelay, subtitleStyle.size)]} onpick={onSubtitles} />
          {:else if menu === "timing"}
            <TrackMenu bind:this={trackMenu} header="Subtitle timing · {timing(player.subtitleDelay)}" items={timingItems(player.subtitleDelay)} onpick={(id) => typeof id === "number" && shiftSubtitles(id)} />
          {:else if menu === "size"}
            <TrackMenu bind:this={trackMenu} header="Subtitle size" items={sizeItems(subtitleStyle.size)} onpick={(id) => typeof id === "number" && void resizeSubtitles(id)} />
          {:else}
            <TrackMenu bind:this={trackMenu} header="Speed" items={speedItems(player.speed)} onpick={(id) => typeof id === "number" && void player.setSpeed(id)} />
          {/if}
        {/key}
      </div>
    {/if}

    {#if next && announced && !menu}
      <UpNext {next} left={autoplayNext ? left : undefined} share={Math.min(1, left / countdown)} onplay={onnext} onstay={() => (staying = true)} />
    {/if}

    {#if notice()}<p class="notice" role="alert">{notice()}</p>{/if}

    <div class="pl-bar bottom">
      <div class="pl-seekrow">
        <span class="mova-time">{formatTime(player.position)}</span>
        <div style="flex: 1">
          <SeekBar
            label="Seek"
            value={player.position}
            max={player.duration}
            buffered={player.buffered}
            bubble={formatTime}
            onchange={(v) => void player.seekTo(v)}
          />
        </div>
        <span class="mova-time mova-time--muted">−{formatTime(player.duration - player.position)}</span>
      </div>

      <div class="pl-row">
        <button bind:this={backButton} class="pl-btn" aria-label="Back {seekStep} seconds" onclick={() => seek(-seekStep)}>
          <img class="mova-gicon" src="/brand/icons/seek-backward.png" width="44" height="44" alt="" draggable="false" />
          <span class="mv-tag">←</span>
        </button>
        <button bind:this={playButton} class="pl-btn pl-btn--main" aria-label={player.paused ? "Play" : "Pause"} onclick={() => void player.togglePause()}>
          {#key player.paused}
            <img class="mova-gicon pop" src={player.paused ? "/brand/icons/play.png" : "/brand/icons/pause.png"} width="62" height="62" alt="" draggable="false" />
          {/key}
          <span class="mv-tag">Space</span>
        </button>
        <button bind:this={forwardButton} class="pl-btn" aria-label="Forward {seekStep} seconds" onclick={() => seek(seekStep)}>
          <img class="mova-gicon" src="/brand/icons/seek-forward.png" width="44" height="44" alt="" draggable="false" />
          <span class="mv-tag">→</span>
        </button>

        <span class="pl-vol">
          <button class="vol-btn" aria-label={player.muted ? "Unmute" : "Mute"} onclick={() => void player.toggleMute()}>
            <img class="mova-gicon" src={player.muted ? "/brand/icons/mute.png" : "/brand/icons/volume.png"} width="38" height="38" alt="" draggable="false" />
          </button>
          <span class="vol-bar">
            <SeekBar label="Volume" value={player.muted ? 0 : player.volume} max={100} onchange={(v) => void player.setVolume(v)} />
            {#if volumeShown}<span class="vol-bubble">{player.muted ? "Muted" : `${Math.round(player.volume)}%`}</span>{/if}
          </span>
        </span>

        <span class="pl-sp"></span>

        {#if next}
          <button class="pl-next" onclick={onnext}>
            {next.kind === "movie" ? "Next movie" : "Next episode"}
            <Icon name="right" size={20} />
            <span class="mv-tag">N</span>
          </button>
        {/if}

        <button class={["pl-btn", { "is-on": menu === "audio" }]} aria-label="Audio" aria-expanded={menu === "audio"} onclick={() => toggleMenu("audio")}>
          <img class="mova-gicon" src="/brand/icons/audio-tracks.png" width="44" height="44" alt="" draggable="false" />
          <span class="mv-tag">A</span>
        </button>
        <button class={["pl-btn", { "is-on": inSubs }]} aria-label="Subtitles" aria-expanded={inSubs} onclick={toggleSubs}>
          <img class="mova-gicon" src="/brand/icons/subtitles.png" width="44" height="44" alt="" draggable="false" />
          <span class="mv-tag">S</span>
        </button>
        <button class={["pl-btn", { "is-on": menu === "speed" || player.speed !== 1 }]} aria-label="Speed" aria-expanded={menu === "speed"} onclick={() => toggleMenu("speed")}>
          <img class="mova-gicon" src="/brand/icons/playback-speed.png" width="44" height="44" alt="" draggable="false" />
        </button>
        <button class={["pl-btn", { "is-on": fullscreen }]} aria-label={fullscreen ? "Exit fullscreen" : "Fullscreen"} onclick={() => void toggleFullscreen()}>
          <img class="mova-gicon" src="/brand/icons/fullscreen.png" width="44" height="44" alt="" draggable="false" />
          <span class="mv-tag">F</span>
        </button>
      </div>
    </div>
  </Stage>
</div>

<style>
  .player {
    position: fixed;
    inset: 0;
    overflow: hidden;
    background: transparent;
    animation: fade-in var(--duration-player-in) var(--ease-out);
  }
  @keyframes fade-in {
    from {
      opacity: 0;
    }
  }
  .player.is-hidden {
    cursor: none;
  }

  .drag {
    position: absolute;
    left: 0;
    right: 0;
    top: 0;
    height: 120px;
    z-index: 2;
  }

  .fade,
  .top,
  .bottom {
    transition:
      opacity 260ms var(--ease-out),
      transform 420ms var(--ease-spring);
  }
  .is-hidden :is(.fade, .top, .bottom, .pl-tracks) {
    opacity: 0;
    pointer-events: none;
  }
  .is-hidden .top {
    transform: translateY(-40px);
  }
  .is-hidden .bottom {
    transform: translateY(40px);
  }

  .pl-back {
    cursor: pointer;
  }
  .pl-tracks {
    transform-origin: 80% 100%;
  }
  .pl-btn,
  .pl-next {
    outline: none;
    transition:
      transform 260ms var(--ease-spring),
      box-shadow 200ms var(--ease-out);
  }
  .pl-btn {
    padding: 0;
  }
  .pl-btn:hover {
    transform: translateY(-4px) scale(1.06);
  }
  .pl-next:hover {
    transform: translateY(-3px) scale(1.03);
  }
  .pl-next:active {
    transform: scale(0.95);
    transition-duration: var(--duration-press);
  }
  .pl-btn.pl-btn:active,
  .pl-btn:global(.is-pressed) {
    transform: scale(0.9);
    transition-duration: var(--duration-press);
  }
  .pl-btn:hover,
  .pl-btn:focus-visible,
  .pl-next:hover,
  .pl-next:focus-visible {
    box-shadow:
      0 0 0 4px #c9b2ff,
      0 0 26px rgba(150, 110, 255, 0.7),
      0 6px 16px rgba(0, 0, 0, 0.5);
  }
  /* A toggle that is on gets a violet tint (PlayerControls.md). */
  .pl-btn.is-on {
    background:
      radial-gradient(circle at 50% 30%, rgba(255, 255, 255, 0.18), rgba(255, 255, 255, 0) 60%),
      linear-gradient(180deg, rgba(150, 110, 255, 0.55), rgba(85, 48, 204, 0.55));
  }
  .pop {
    animation: pop var(--duration-swap) var(--ease-spring);
  }
  @keyframes pop {
    0% {
      opacity: 0;
      transform: scale(0.4);
    }
    70% {
      opacity: 1;
      transform: scale(1.12);
    }
  }

  .notice {
    position: absolute;
    left: 50%;
    top: 130px;
    z-index: 3;
    margin: 0;
    padding: 10px 22px;
    border: 1px solid var(--glass-edge);
    border-radius: var(--radius-pill);
    background: var(--overlay);
    color: var(--on-video);
    font-size: 17px;
    font-weight: 700;
    translate: -50% 0;
    animation: fade-in 260ms var(--ease-out);
  }

  /* The volume by itself, while the controls are hidden. Away from the subtitles. */
  .sound {
    position: absolute;
    left: 50%;
    top: 64px;
    z-index: 3;
    display: flex;
    align-items: center;
    gap: 16px;
    padding: 10px 22px 10px 16px;
    border: 1px solid var(--glass-edge);
    border-radius: var(--radius-pill);
    background: var(--overlay);
    color: var(--on-video);
    font-size: 18px;
    line-height: 22px;
    font-weight: 800;
    font-variant-numeric: tabular-nums;
    translate: -50% 0;
    pointer-events: none;
  }
  .sound .mova-meter {
    width: 260px;
    height: 9px;
  }
  .sound b {
    min-width: 62px;
    text-align: right;
  }

  /* It leaves the page with its timer, so it also shows when motion is off. */
  .ripple {
    position: absolute;
    left: 240px;
    top: 50%;
    z-index: 2;
    display: flex;
    align-items: center;
    justify-content: center;
    width: 200px;
    height: 200px;
    margin-top: -100px;
    border-radius: 50%;
    background: radial-gradient(closest-side, rgba(150, 110, 255, 0.45), rgba(150, 110, 255, 0));
    color: var(--on-video);
    font-size: 26px;
    font-weight: 800;
    font-variant-numeric: tabular-nums;
    text-shadow: 0 2px 8px rgba(0, 0, 0, 0.7);
    pointer-events: none;
    animation: ripple var(--duration-ripple) var(--ease-out) forwards;
  }
  .ripple.ahead {
    left: auto;
    right: 240px;
  }
  @keyframes ripple {
    0% {
      opacity: 0;
      transform: scale(0.6);
    }
    25%,
    60% {
      opacity: 1;
      transform: scale(1);
    }
    100% {
      opacity: 0;
      transform: scale(1.25);
    }
  }

  .vol-btn {
    display: inline-flex;
    padding: 0;
    border: 0;
    background: none;
    cursor: pointer;
  }
  .vol-bar {
    position: relative;
    width: 130px;
  }
  .vol-bubble {
    position: absolute;
    left: 50%;
    bottom: 36px;
    transform: translateX(-50%);
    padding: 4px 12px;
    border-radius: var(--radius-pill);
    background: var(--overlay);
    border: 1px solid var(--glass-edge);
    color: var(--on-video);
    font-size: 15px;
    line-height: 20px;
    font-weight: 800;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }
</style>
