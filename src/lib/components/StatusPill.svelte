<script lang="ts" module>
  /** Whether the pill has already come to life since Mova started. */
  let launched = false;
</script>

<script lang="ts">
  // The top-right corner: what waits for review, the state of the library and
  // the window buttons (design/motion.md, Status).
  import { untrack } from "svelte";
  import { appearance } from "#lib/library/appearance.svelte.ts";
  import { library } from "#lib/library/library.svelte.ts";
  import { plural } from "#lib/library/describe.ts";
  import { moviesOf } from "#lib/library/watching.ts";
  import { playing } from "#lib/player/playing.svelte.ts";
  import WindowButtons from "./WindowButtons.svelte";

  const SEGMENTS = [1, 2, 3, 4];

  const movies = $derived(library.all.movies.reduce((sum, entry) => sum + moviesOf(entry).length, 0));
  const shows = $derived(library.all.shows.length);
  const waiting = $derived(library.review.length);
  const scan = $derived(library.scan);
  const filled = $derived(scan.running ? Math.ceil((scan.done / Math.max(1, scan.total)) * SEGMENTS.length) : SEGMENTS.length);

  /** The bell rings and the meter fills up at two moments only: when Mova starts and when a
      video is left. The rest of the time they have no animation that anything could restart. */
  const WAKING_MS = 1000;
  let waking = $state(false);
  let watched = false;
  $effect(() => {
    if (playing()) {
      watched = true;
      return;
    }
    if (!library.loaded || !library.reviewLoaded || (launched && !watched)) return;
    launched = true;
    watched = false;
    untrack(() => (waking = true));
  });
  $effect(() => {
    if (!waking) return;
    const timer = setTimeout(() => (waking = false), WAKING_MS);
    return () => clearTimeout(timer);
  });
</script>

<div class={["mv-edge mv-edge--right mova-glass", { waking }]}>
  {#if waiting > 0}
    <a class="bell" href="/review" tabindex="-1" aria-label="Review matches: {waiting} need your choice">
      <span class="mv-alert">
        <img class="mova-gicon" src="/brand/icons/notifications.png" width="42" height="42" alt="" draggable="false" />
        <span class="mova-badge-dot">{waiting}</span>
      </span>
    </a>
    <span class="mv-tag" style="left: 26px">R</span>
  {/if}
  <span class="mv-status" role="status" title={scan.problem}>
    {#if scan.running}
      Scanning
      {#if scan.total > 0}
        <span class="mv-status__sep"></span>
        {scan.done} <span class="mv-status__small">of {scan.total}</span>
      {/if}
    {:else}
      {plural(movies, "movie")} · {plural(shows, "show")}
      <span class="mv-status__sep"></span>
      {scan.problem ? "Not up to date" : "Up to date"}
    {/if}
    {#if appearance.meter}
      <span class={["mv-meter", { "mv-meter--violet": scan.running, "is-stuck": !scan.running && scan.problem }]} aria-hidden="true">
        {#each SEGMENTS as n (n)}<i class={{ on: n <= filled }} style:animation-delay="{n * 60}ms"></i>{/each}
      </span>
    {/if}
  </span>
  <WindowButtons />
</div>

<style>
  .bell {
    display: inline-flex;
    color: inherit;
    transition: transform var(--duration-hover) var(--ease-spring);
  }
  .bell:hover {
    transform: scale(1.12);
  }
  .waking .mv-alert img {
    transform-origin: 50% 10%;
    animation: ring 700ms var(--ease-out);
  }
  .waking .mova-badge-dot {
    animation: pop-in var(--duration-badge) var(--ease-spring);
  }
  @keyframes ring {
    15% {
      transform: rotate(16deg);
    }
    35% {
      transform: rotate(-13deg);
    }
    55% {
      transform: rotate(9deg);
    }
    75% {
      transform: rotate(-5deg);
    }
  }
  .waking i.on {
    animation: pop-in 300ms var(--ease-spring) backwards;
  }
  .is-stuck i.on {
    background: linear-gradient(180deg, var(--orange), var(--orange-deep));
    box-shadow: none;
  }
</style>
