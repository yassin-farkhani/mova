<script lang="ts" module>
  export interface ShelfItem {
    id: string;
    title: string;
    /** Short text next to the title under the poster: the year, "3 seasons". */
    meta: string;
    poster?: string;
    /** Wide art for the hero; the blurred poster stands in when missing. */
    backdrop?: string;
    /** Watched share, 0 to 100, and its text next to the hero's bar. */
    progress?: number;
    progressText?: string;
    badge?: { text: string; tone: "lime" | "orange" };
    /** How many movies a saga holds. */
    saga?: number;
    /** The floating label under the hero: facts, what Enter goes on with, what is left of it. */
    facts: string;
    next?: string;
    left?: string;
  }
</script>

<script lang="ts">
  // One title of a shelf. The same element is a poster, the stretched mate and
  // the hero, so it can grow from one into the other.
  import Icon from "#lib/components/Icon.svelte";
  import { BADGE_MS, motionOn } from "#lib/motion/motion.ts";
  import type { Slot } from "./slots.ts";

  let {
    item,
    slot,
    settled,
    layered,
    onclick,
  }: {
    item: ShelfItem;
    slot: Slot;
    settled: boolean;
    /** Whether it carries the hero's layers, ready to fade in. */
    layered: boolean;
    onclick: (event: MouseEvent) => void;
  } = $props();

  const hero = $derived(slot.kind === "hero");
  const wide = $derived(item.backdrop ?? item.poster);

  /** A badge that arrives while the tile is on screen; Svelte skips it when the tile itself is new. */
  function popIn(_node: Element) {
    return {
      duration: motionOn() ? BADGE_MS : 0,
      css: (t: number) => `opacity: ${Math.min(1, t * 1.4)}; transform: scale(${t < 0.7 ? 0.4 + (t / 0.7) * 0.72 : 1.12 - ((t - 0.7) / 0.3) * 0.12})`,
    };
  }
</script>

<button
  class={["tile", slot.kind, { settled }]}
  style:left="{slot.x}px"
  style:top="{slot.y}px"
  style:width="{slot.w}px"
  style:height="{slot.h}px"
  tabindex={hero ? 0 : -1}
  aria-current={hero ? "true" : undefined}
  aria-label="{item.title}, {item.meta}"
  {onclick}
>
  {#if layered}<span class="glow"></span>{/if}
  {#if item.saga}<span class="sheet back"></span><span class="sheet mid"></span>{/if}
  <span class="frame">
    {#if item.poster}
      <img class="poster" src={item.poster} alt="" decoding="async" draggable="false" />
    {:else}
      <span class="blank"><Icon name="film" size={40} /><b>{item.title}</b></span>
    {/if}
    {#if layered}
      {#if wide}<img class={["backdrop", { stand_in: !item.backdrop }]} src={wide} alt="" decoding="async" draggable="false" />{/if}
      <span class="shade"></span>
      {#if item.poster}<img class="thumb" src={item.poster} alt="" decoding="async" draggable="false" />{/if}
      <span class={["heading", { alone: !item.poster }]}>
        <span class="title">{item.title}</span>
        {#if item.progress !== undefined}
          <span class="bar"><span class="mova-meter"><span style:width="{item.progress}%"></span></span>{item.progressText}</span>
        {/if}
      </span>
      <span class="sweep"></span>
    {/if}
    {#if item.progress !== undefined}<span class="mova-poster__progress"><span style:width="{item.progress}%"></span></span>{/if}
    {#if item.badge}
      <span class="mova-poster__badge mova-chip mova-chip--{item.badge.tone}" in:popIn>{item.badge.text}</span>
    {:else if item.saga}
      <span class="mova-poster__badge mova-chip mova-chip--rose"><Icon name="copies" size={16} />{item.saga}</span>
    {/if}
  </span>
  <span class="mv-name"><span>{item.title}</span><small class={{ rose: item.saga }}>{item.meta}</small></span>
</button>

<style>
  .tile {
    position: absolute;
    z-index: 2;
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
    pointer-events: auto;
    outline: none;
    transition:
      left var(--duration-tile) var(--ease-spring),
      top var(--duration-tile) var(--ease-spring),
      width var(--duration-tile) var(--ease-spring),
      height var(--duration-tile) var(--ease-spring);
  }
  .tile.hero {
    z-index: 4;
  }

  .frame {
    position: absolute;
    inset: 0 0 44px;
    border-radius: 22px;
    overflow: hidden;
    background: var(--solid-3);
    box-shadow:
      0 10px 22px rgba(6, 3, 12, 0.55),
      inset 0 0 0 1px rgba(255, 255, 255, 0.14);
    transition:
      transform var(--duration-hover) var(--ease-spring),
      box-shadow 300ms var(--ease-out),
      border-radius var(--duration-tile) var(--ease-spring);
  }
  .frame::before {
    content: "";
    position: absolute;
    inset: 0;
    z-index: 3;
    border-radius: inherit;
    background: linear-gradient(165deg, rgba(255, 255, 255, 0.22), rgba(255, 255, 255, 0) 38%);
  }
  .hero .frame {
    bottom: 0;
    border-radius: 30px;
    box-shadow:
      0 0 0 7px #c9b2ff,
      0 0 0 9px rgba(255, 255, 255, 0.35),
      0 24px 60px rgba(8, 4, 16, 0.7);
  }
  .tile:not(.hero):hover .frame {
    transform: translateY(-8px) scale(1.04);
    box-shadow:
      0 18px 30px rgba(6, 3, 12, 0.6),
      0 0 0 3px rgba(185, 155, 255, 0.55),
      inset 0 0 0 1px rgba(255, 255, 255, 0.2);
  }
  /* Beats the hover lift: a press always sinks. */
  .tile.tile:active .frame,
  .tile:global(.is-pressed) .frame {
    transform: scale(0.955);
    transition-duration: var(--duration-press);
  }

  /* No poster: a solid tile with the film icon and the title. */
  .blank {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 12px;
    padding: 16px;
    text-align: center;
    color: var(--text-muted);
    background: linear-gradient(180deg, var(--solid-3), var(--solid));
    transition: opacity var(--duration-poster) var(--ease-out);
  }
  .blank b {
    max-width: 100%;
    max-height: 104px;
    overflow: hidden;
    overflow-wrap: break-word;
    font-family: var(--font-display);
    font-size: 22px;
    line-height: 26px;
    font-weight: 800;
    font-style: italic;
    color: var(--text);
  }
  .hero .blank b {
    display: none;
  }
  /* The hero without any art: the icon alone, high enough to leave the title its place. */
  .hero .blank {
    padding-bottom: 180px;
  }

  /* A saga: two rose sheets behind the poster, fanned out a little more when selected. */
  .sheet {
    position: absolute;
    inset: 0 0 44px;
    z-index: -1;
    border-radius: 22px;
    background: linear-gradient(180deg, var(--rose), var(--rose-deep));
    border: 1px solid rgba(255, 255, 255, 0.25);
    box-shadow: var(--shadow-2), var(--bevel);
    transition: transform var(--duration-tile) var(--ease-spring);
  }
  .sheet.back {
    opacity: 0.55;
    transform: translate(12px, -12px) rotate(5deg);
  }
  .sheet.mid {
    opacity: 0.85;
    transform: translate(6px, -6px) rotate(2.5deg);
  }
  /* The same angle would throw the corners of a wider tile much further out. */
  .tall .sheet.back {
    transform: translate(14px, -10px) rotate(2.4deg);
  }
  .tall .sheet.mid {
    transform: translate(7px, -5px) rotate(1.2deg);
  }
  .hero .sheet {
    bottom: 0;
    border-radius: 34px;
  }
  .hero .sheet.back {
    transform: translate(16px, -14px) rotate(1.6deg);
  }
  .hero .sheet.mid {
    transform: translate(8px, -8px) rotate(0.8deg);
  }

  .poster,
  .backdrop {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    transition:
      opacity var(--duration-poster) var(--ease-out),
      transform 600ms var(--ease-out);
  }
  .backdrop {
    opacity: 0;
    transform: scale(1.08);
  }
  .backdrop.stand_in {
    filter: blur(18px) brightness(0.7);
  }
  .hero .poster {
    opacity: 0;
  }
  .hero .backdrop {
    opacity: 1;
    transform: none;
  }
  .hero .backdrop.stand_in {
    transform: scale(1.08);
  }

  .shade {
    position: absolute;
    inset: 0;
    z-index: 2;
    opacity: 0;
    background: linear-gradient(0deg, rgba(14, 10, 22, 0.92) 0%, rgba(14, 10, 22, 0.5) 32%, rgba(14, 10, 22, 0) 58%);
    transition: opacity 300ms var(--ease-out);
  }
  .hero .shade {
    opacity: 1;
  }

  .thumb {
    position: absolute;
    left: 26px;
    bottom: 26px;
    z-index: 4;
    box-sizing: border-box;
    width: 126px;
    height: 189px;
    object-fit: cover;
    border: 4px solid #f3eeff;
    border-radius: 14px;
    box-shadow: var(--shadow-3);
    opacity: 0;
    transform: translateY(20px) scale(0.9);
    transition:
      opacity 240ms var(--ease-out),
      transform 420ms var(--ease-spring);
  }
  .heading {
    position: absolute;
    left: 180px;
    right: 32px;
    bottom: 30px;
    z-index: 4;
    display: flex;
    flex-direction: column;
    gap: 12px;
    opacity: 0;
    transform: translateY(14px);
    transition:
      opacity 260ms var(--ease-out),
      transform 360ms var(--ease-spring);
  }
  .heading.alone {
    left: 36px;
  }
  .title {
    width: fit-content;
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 3;
    line-clamp: 3;
    overflow: hidden;
    /* Room for the shadow inside the clipped box. */
    padding: 0 8px 6px 0;
    margin-bottom: -6px;
    font-family: var(--font-display);
    font-size: 58px;
    line-height: 60px;
    font-weight: 900;
    font-style: italic;
    color: #fff;
    text-shadow:
      0 2px 0 rgba(85, 48, 204, 0.85),
      0 6px 18px rgba(0, 0, 0, 0.6);
  }
  /* Shared with the page it opens, while it opens. The art flies below the rest of
     the screen, so nothing of the tile may cover it. */
  :global(.paging) .hero .frame {
    background: none;
  }
  :global(.paging) .hero .backdrop {
    view-transition-name: hero-art;
    border-radius: 30px;
  }
  :global(.paging) .hero .sheet.back {
    view-transition-name: hero-sheet-back;
  }
  :global(.paging) .hero .sheet.mid {
    view-transition-name: hero-sheet-mid;
  }
  :global(.paging) .hero .thumb {
    view-transition-name: hero-thumb;
  }
  :global(.paging) .hero .title {
    view-transition-name: hero-title;
  }

  .settled .thumb,
  .settled .heading {
    opacity: 1;
    transform: none;
  }

  .bar {
    display: flex;
    align-items: center;
    gap: 14px;
    font-family: var(--font-ui);
    font-size: 16px;
    line-height: 20px;
    font-weight: 700;
    color: var(--text);
    font-variant-numeric: tabular-nums;
  }
  .bar .mova-meter {
    flex: 1;
    height: 9px;
  }

  .sweep {
    position: absolute;
    top: 0;
    bottom: 0;
    left: -60%;
    z-index: 5;
    width: 40%;
    opacity: 0;
    background: linear-gradient(100deg, rgba(255, 255, 255, 0), rgba(255, 255, 255, 0.38), rgba(255, 255, 255, 0));
    transform: skewX(-16deg);
  }
  .settled .sweep {
    animation: sweep var(--duration-sweep) var(--ease-out);
  }
  /* 475 % of its own width carries it from -60 % to 130 % of the tile. */
  @keyframes sweep {
    from {
      opacity: 1;
      transform: skewX(-16deg);
    }
    to {
      opacity: 1;
      transform: translateX(475%) skewX(-16deg);
    }
  }

  .glow {
    position: absolute;
    inset: 0;
    z-index: -1;
    border-radius: 30px;
    box-shadow: 0 0 40px 14px rgba(150, 110, 255, 0.6);
    opacity: 0;
    transform: scale(1.015);
    transition: opacity 300ms var(--ease-out);
  }
  .hero .glow {
    opacity: 1;
  }
  .settled .glow {
    animation: breathe var(--duration-breathe) ease-in-out infinite alternate;
  }
  /* Starts from the resting glow, so it never jumps when the tile settles. Both ends
     are written out: with one missing, WebView2 runs it on the main thread, every frame. */
  @keyframes breathe {
    from {
      opacity: 1;
      transform: scale(1.015);
    }
    to {
      opacity: 0.55;
      transform: scale(0.99);
    }
  }

  .tile .mv-name {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 14px;
    margin: 0;
    transition: opacity 200ms var(--ease-out);
  }
  .hero .mv-name {
    opacity: 0;
  }
  .hero .mova-poster__badge {
    top: 20px;
    left: 20px;
  }
  .hero .mova-poster__progress {
    display: none;
  }
</style>
