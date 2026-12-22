<script lang="ts" module>
  /** Whether the pill has already come to life since Mova started. */
  let launched = false;
</script>

<script lang="ts">
  // The top-right corner: what waits for review, the library and whether all of it
  // has been scanned, Mova itself and whether it is the newest one, and the window
  // buttons (design/motion.md, Status).
  import { onMount, untrack } from "svelte";
  import { openWebPage } from "#lib/api/settings.ts";
  import { library } from "#lib/library/library.svelte.ts";
  import { plural } from "#lib/library/describe.ts";
  import { moviesOf } from "#lib/library/watching.ts";
  import { notify } from "#lib/nav/notice.svelte.ts";
  import { playing } from "#lib/player/playing.svelte.ts";
  import { checkForUpdates, mova } from "#lib/settings/app.svelte.ts";
  import Icon from "./Icon.svelte";
  import WindowButtons from "./WindowButtons.svelte";

  const movies = $derived(library.all.movies.reduce((sum, entry) => sum + moviesOf(entry).length, 0));
  const shows = $derived(library.all.shows.length);
  const waiting = $derived(library.review.length);
  const scan = $derived(library.scan);

  const app = $derived(mova());
  onMount(() => void (app ?? checkForUpdates()));

  /** The bell rings at two moments only: when Mova starts and when a video is left. The rest
      of the time it has no animation that anything could restart. */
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
  <span class="part" role="status" title={scan.problem}>
    <b>{plural(movies, "movie")} · {plural(shows, "show")}</b>
    {#if scan.running}
      <small>Scanning{scan.total > 0 ? ` · ${scan.done} of ${scan.total}` : ""}</small>
    {:else if scan.problem}
      <!-- Settings, Rescan says why. -->
      <small><a class="problem" href="/settings" tabindex="-1">Not everything was scanned</a></small>
    {:else}
      <small><span class="done"><Icon name="check" size={16} /></span>All scanned</small>
    {/if}
  </span>
  <span class="mv-status__sep"></span>
  {#if app?.release.kind === "newer"}
    <button class="part" tabindex="-1" onclick={() => void openWebPage("release").catch(notify)}>
      <b class="newer">Update available</b>
      <small>Get Mova {app.release.version}</small>
    </button>
  {:else}
    <span class="part">
      <b>{app?.release.kind === "upToDate" ? "Up to date" : "Mova"}</b>
      <small>{!app ? "Checking for updates" : app.release.kind === "upToDate" ? `Mova ${app.version}` : `${app.version} · updates not checked`}</small>
    </span>
  {/if}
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
  .part {
    display: block;
    padding: 0;
    border: 0;
    background: none;
    color: var(--text);
    font-family: var(--font-ui);
    text-align: left;
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }
  .part b {
    display: block;
    font-size: 26px;
    line-height: 32px;
    font-weight: 700;
  }
  .part small {
    display: flex;
    align-items: center;
    gap: 5px;
    font-size: 15px;
    line-height: 20px;
    font-weight: 700;
    /* Art can lie behind the glass. */
    color: var(--on-video-muted);
  }
  .mv-status__sep {
    height: 44px;
  }
  .done {
    display: inline-flex;
    color: var(--lime);
  }
  .part .problem {
    color: var(--orange);
  }
  .problem:hover {
    text-decoration: underline;
  }
  button.part {
    cursor: pointer;
    transition: filter var(--duration-fast) var(--ease-out);
  }
  button.part:hover {
    filter: brightness(1.2);
  }
  .newer {
    color: var(--accent-hi);
  }
</style>
