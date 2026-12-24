<script lang="ts">
  import { onMount, tick, type Snippet } from "svelte";
  import { beforeNavigate, goto, onNavigate } from "$app/navigation";
  import { navigating, page } from "$app/state";
  import { onMinimizedChange } from "#lib/api/window.ts";
  import { library } from "#lib/library/library.svelte.ts";
  import { motionOn } from "#lib/motion/motion.ts";
  import { turnPage } from "#lib/motion/paging.ts";
  import { pushWaves, SECTION_COLUMNS } from "#lib/motion/waves.ts";
  import { currentBack, focusContent, plainKey, routeKey } from "#lib/nav/layers.svelte.ts";
  import { notice, notify } from "#lib/nav/notice.svelte.ts";
  import { askingToQuit, askToQuit } from "#lib/nav/quit.svelte.ts";
  import { sectionIndex, stepSection } from "#lib/nav/sections.ts";
  import { follow, isPage } from "#lib/nav/trail.svelte.ts";
  import { leavePlayer, playing, playNext, upNext } from "#lib/player/playing.svelte.ts";
  import { player } from "#lib/player/player.svelte.ts";
  import { preferences } from "#lib/settings/preferences.svelte.ts";
  import { cue, setCueVolume } from "#lib/sound/cues.ts";
  import { playMusic } from "#lib/sound/music.ts";
  import PlayerView from "#lib/player/PlayerView.svelte";
  import QuitDialog from "#lib/panels/QuitDialog.svelte";
  import BackEdge from "#lib/components/BackEdge.svelte";
  import Stage from "#lib/components/Stage.svelte";
  import World from "#lib/components/World.svelte";
  import ContinueEdge from "#lib/components/ContinueEdge.svelte";
  import HintPills from "#lib/components/HintPills.svelte";
  import StatusPill from "#lib/components/StatusPill.svelte";
  import NavDock from "#lib/components/NavDock.svelte";

  let { children }: { children: Snippet } = $props();

  /** Height of the top band that drags the window, in stage pixels. */
  const DRAG_H = 140;
  /** Screens with their title in the corner where the others have Continue. */
  const OWN_TITLE = ["/review", "/settings"];
  let zoom = $state(1);
  let top = $state(0);
  let minimized = $state(false);

  let screen: HTMLDivElement;
  let dock: HTMLDivElement;
  let slide: "" | "out-left" | "out-right" | "in-left" | "in-right" = $state("");
  /** The way Ctrl+Tab went, which the dock order cannot tell when it wraps around. */
  let stepped: 1 | -1 | 0 = 0;

  onMount(() => library.start());

  onMount(() => {
    const listening = onMinimizedChange((now) => (minimized = now));
    return () => void listening.then((stop) => stop());
  });

  const video = $derived(playing());
  const back = $derived(currentBack());

  // mpv draws below the page, which turns transparent once there is a picture.
  $effect(() => {
    document.documentElement.classList.toggle("is-playing", video !== undefined && player.active);
  });

  $effect(() => {
    document.documentElement.toggleAttribute("data-keycaps", preferences().showKeys);
    document.documentElement.dataset.motion = preferences().motion;
  });

  // Music for the menus: it waits while a video is open or Mova is minimized.
  $effect(() => {
    const { musicFile, musicVolume } = preferences();
    playMusic(musicFile, video || minimized ? 0 : musicVolume);
  });

  $effect(() => setCueVolume(preferences().soundVolume));

  $effect(() => {
    if (!player.failed) return;
    void leavePlayer();
    notify("Mova cannot play this video. The file may be damaged");
  });

  /** ← and → move along the dock, ↑ goes back to the screen. */
  function dockKey(event: KeyboardEvent): boolean {
    const icons = [...dock.querySelectorAll("a")];
    const at = icons.indexOf(event.target as HTMLAnchorElement);
    if (event.key === "ArrowDown" && at === -1) {
      (icons.find((icon) => icon.ariaCurrent === "page") ?? icons[0]).focus();
    } else if (at === -1) {
      return false;
    } else if (event.key === "ArrowLeft" || event.key === "ArrowRight") {
      icons[at + (event.key === "ArrowLeft" ? -1 : 1)]?.focus();
    } else if (event.key === "ArrowUp" || event.key === "Escape") {
      focusContent();
    } else {
      return false;
    }
    return true;
  }

  /** The keys that work on every screen, when the screen itself has no use for them. */
  function shellKey(event: KeyboardEvent): boolean {
    if (event.ctrlKey && event.key === "Tab") {
      stepped = event.shiftKey ? -1 : 1;
      // A quick second press counts from where the first one is going.
      void goto(stepSection((navigating.to?.url ?? page.url).pathname, stepped).path);
      return true;
    }
    if (event.ctrlKey) {
      if (event.key.toLowerCase() !== "k") return false;
      void goto("/search");
      return true;
    }
    switch (plainKey(event)) {
      case "c":
        void goto("/continue");
        return true;
      case "r":
        if (page.url.pathname !== "/review") void goto("/review");
        return true;
      case "Escape":
        // Held, it only goes back: quitting takes a press of its own.
        if (page.url.pathname !== "/movies") void goto("/movies");
        else if (!event.repeat) askToQuit();
        return true;
      default:
        return false;
    }
  }

  function onKeydown(event: KeyboardEvent) {
    // The player has its own keys.
    if (video) return;
    // In the dock its own arrows come first; elsewhere the screen's do.
    const inDock = event.target instanceof Node && dock.contains(event.target);
    const focused = document.activeElement;
    if (!((inDock && dockKey(event)) || routeKey(event, (e) => shellKey(e) || dockKey(e)))) return;
    event.preventDefault();
    if (event.key === "Escape") cue("back");
    else if (!event.key.startsWith("Arrow")) {
      // Ctrl+Tab changes the section, which has a sound of its own.
      if (event.key !== "Tab") cue("confirm");
    } else {
      // Once the selection has moved, if it has: at the end of a row nothing does.
      setTimeout(() => document.activeElement !== focused && cue("move"));
    }
  }

  /** Before the click does its work, while the page still shows what was clicked. */
  function onClick(event: MouseEvent) {
    if (video || !(event.target instanceof Element)) return;
    const control = event.target.closest("button, a, select");
    if (!control || control.matches(".mova-winbtn, .mv-dock__btn")) return;
    if (control.querySelector(".mv-k")?.textContent === "Esc") cue("back");
    // A tile that is not the selected one is only selected.
    else cue(control.matches(".tile:not([aria-current])") ? "move" : "confirm");
  }

  beforeNavigate(({ from, to }) => {
    const [there, here] = [to, from].map((side) => sectionIndex(side?.url.pathname ?? ""));
    if (there !== here) cue("section");
  });

  // The old section leaves to one side and the new one enters from the other.
  onNavigate(async (navigation) => {
    const { from, to } = navigation;
    const paths = [from?.url.pathname ?? "", to?.url.pathname ?? ""];
    follow(paths[0], paths[1]);
    const there = sectionIndex(to?.url.pathname ?? "");
    const direction = stepped || Math.sign(there - sectionIndex(from?.url.pathname ?? ""));
    stepped = 0;
    // Between a shelf and its pages, the title flies instead of the screen sliding.
    if (direction === 0 && paths.some(isPage) && paths[0] !== paths[1]) {
      slide = "";
      return turnPage(navigation);
    }
    if (there === -1 || direction === 0 || !motionOn()) {
      slide = "";
      return;
    }
    pushWaves(direction, SECTION_COLUMNS);
    slide = direction > 0 ? "out-left" : "out-right";
    await tick();
    await Promise.allSettled(screen.getAnimations().map((a) => a.finished));
    return () => (slide = direction > 0 ? "in-right" : "in-left");
  });
</script>

<svelte:window onkeydown={onKeydown} onclickcapture={onClick} />

<div class={["mova-root app", { behind: video }]} inert={video !== undefined}>
  <World />
  <!-- Letterbox around the stage: its top band drags the window too. -->
  <div class="drag" style:height="{top + DRAG_H * zoom}px" data-tauri-drag-region></div>
  <Stage onzoom={(z, t) => ((zoom = z), (top = t))}>
    <div bind:this={screen} class={["screen", slide]}>
      <div class="drag" style:height="{DRAG_H}px" data-tauri-drag-region></div>
      {@render children()}
    </div>
    {#if back}<BackEdge {...back} />{:else if !OWN_TITLE.includes(page.url.pathname)}<ContinueEdge />{/if}
    <StatusPill />
    <HintPills />
    <div bind:this={dock}><NavDock /></div>
    {#if askingToQuit()}<QuitDialog />{/if}
    {#if notice()}<p class="notice mova-glass mova-glass--strong" role="alert">{notice()}</p>{/if}
  </Stage>
</div>

{#if video}
  <PlayerView title={video.title} meta={video.meta} backLabel={video.back} next={upNext()} onnext={() => void playNext()} onexit={leavePlayer} />
{/if}

<style>
  /* The screens wait behind the player as they were left. */
  .behind,
  .behind :global(*) {
    visibility: hidden !important;
    animation-play-state: paused !important;
  }
  .notice {
    position: absolute;
    left: 50%;
    bottom: calc(144px - var(--bleed-y));
    z-index: 10;
    max-width: 900px;
    margin: 0;
    padding: 14px 26px;
    border-radius: 26px;
    translate: -50% 0;
    font-weight: 700;
    animation: rise-in 460ms var(--ease-spring);
  }
  .screen {
    position: absolute;
    inset: 0;
  }
  .out-left,
  .out-right {
    animation: leave var(--duration-section-out) var(--ease-in) forwards;
  }
  .in-left,
  .in-right {
    animation: enter var(--duration-section-in) var(--ease-spring);
  }
  .out-left {
    --to: -140px;
  }
  .out-right {
    --to: 140px;
  }
  .in-left {
    --from: -160px;
  }
  .in-right {
    --from: 160px;
  }
  /* Both ends written out, so they run off the main thread while a section mounts. */
  @keyframes leave {
    from {
      opacity: 1;
      transform: none;
    }
    to {
      opacity: 0;
      transform: translateX(var(--to));
    }
  }
  @keyframes enter {
    from {
      opacity: 0;
      transform: translateX(var(--from));
    }
    to {
      opacity: 1;
      transform: none;
    }
  }
</style>
