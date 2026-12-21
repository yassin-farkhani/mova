<script lang="ts" module>
  export interface ShelfItem {
    id: string;
    title: string;
    /** Short text next to the title under the poster: the year, "3 seasons". */
    meta: string;
    poster: string;
    /** Wide art for the hero; the blurred poster stands in when missing. */
    backdrop?: string;
    /** Watched share, 0 to 100. */
    progress?: number;
    badge?: string;
    /** The floating label under the hero, and its highlighted last part. */
    details: string;
    next?: string;
  }
</script>

<script lang="ts">
  // Two rows of posters where the selected one grows into the hero in its own
  // column and a camera follows it (design/motion.md, Shelf).
  import { onMount, tick } from "svelte";
  import { BADGE_MS, motionOn, press, spring, SpringLoop } from "#lib/motion/motion.ts";
  import { pushWaves } from "#lib/motion/waves.ts";
  import { cameraTarget, columnOf, neighbour, slotOf, visibleRange, type Direction } from "./slots.ts";

  let {
    items,
    selected = $bindable(0),
    label,
    onopen,
  }: {
    items: ShelfItem[];
    selected?: number;
    label: string;
    onopen?: (item: ShelfItem) => void;
  } = $props();

  /** The hero's title, thumbnail, light sweep and label wait for this much rest. */
  const SETTLE_MS = 380;
  /** Only tiles this close to the selection carry the hero's layers, ready to fade in. */
  const HERO_LAYER_COLUMNS = 3;

  const ARROWS: Record<string, Direction> = { ArrowLeft: "left", ArrowRight: "right", ArrowUp: "up", ArrowDown: "down" };

  let track: HTMLDivElement;
  let settled = $state(false);
  let floating: { item: ShelfItem; x: number } | undefined = $state();

  const tiles = $derived.by(() => {
    const [from, to] = visibleRange(selected, items.length);
    return items.slice(from, to).map((item, offset) => {
      const index = from + offset;
      return {
        item,
        index,
        slot: slotOf(index, selected, items.length),
        hero: index === selected,
        layered: Math.abs(columnOf(index) - columnOf(selected)) <= HERO_LAYER_COLUMNS,
      };
    });
  });

  const camera = spring(150, 0.82);
  const loop = new SpringLoop([camera], () => {
    track.style.transform = `translateX(${-camera.x}px)`;
  });
  let placed = false;

  $effect(() => {
    camera.to = cameraTarget(selected, items.length);
    if (placed) loop.go();
    else loop.jump();
    placed = true;
  });

  $effect(() => {
    const item = items[selected];
    if (!item) return;
    const hero = slotOf(selected, selected, items.length);
    const settle = () => {
      floating = { item, x: hero.x + hero.w / 2 };
      settled = true;
    };
    settled = false;
    const timer = setTimeout(settle, motionOn() ? SETTLE_MS : 0);
    return () => clearTimeout(timer);
  });

  function select(index: number) {
    pushWaves(index - selected, Math.abs(columnOf(index) - columnOf(selected)));
    selected = index;
  }

  const focusHero = () => track.querySelector<HTMLElement>(".hero")?.focus({ preventScroll: true });

  onMount(() => {
    focusHero();
    return () => loop.stop();
  });

  async function onKeydown(event: KeyboardEvent) {
    const direction = ARROWS[event.key];
    if (!direction || event.ctrlKey || event.altKey || event.metaKey) return;
    if (event.target instanceof Element && event.target.closest("input, textarea, select")) return;
    event.preventDefault();
    const next = neighbour(selected, items.length, direction);
    if (next === selected || items.length === 0) return;
    select(next);
    await tick();
    focusHero();
  }

  function onClick(event: MouseEvent, index: number) {
    if (index !== selected) {
      select(index);
      return;
    }
    // Enter clicks without a pointer, so the tile has to be sunk by hand.
    if (event.detail === 0) press(event.currentTarget as Element);
    onopen?.(items[index]);
  }

  /** A badge that arrives while the tile is on screen; Svelte skips it when the tile itself is new. */
  function popIn(_node: Element) {
    return {
      duration: motionOn() ? BADGE_MS : 0,
      css: (t: number) => `opacity: ${Math.min(1, t * 1.4)}; transform: scale(${t < 0.7 ? 0.4 + (t / 0.7) * 0.72 : 1.12 - ((t - 0.7) / 0.3) * 0.12})`,
    };
  }
</script>

<svelte:window onkeydown={onKeydown} />

<div class="shelf" role="group" aria-label={label}>
  <div class="track" bind:this={track}>
    {#each tiles as { item, index, slot, hero, layered } (item.id)}
      <button
        class={["tile", slot.kind, { settled: hero && settled }]}
        style:left="{slot.x}px"
        style:top="{slot.y}px"
        style:width="{slot.w}px"
        style:height="{slot.h}px"
        tabindex={hero ? 0 : -1}
        aria-current={hero ? "true" : undefined}
        aria-label="{item.title}, {item.meta}"
        onclick={(event) => onClick(event, index)}
      >
        {#if layered}<span class="glow"></span>{/if}
        <span class="frame">
          <img class="poster" src={item.poster} alt="" draggable="false" />
          {#if layered}
            <img class={["backdrop", { stand_in: !item.backdrop }]} src={item.backdrop ?? item.poster} alt="" draggable="false" />
            <span class="shade"></span>
            <img class="thumb" src={item.poster} alt="" draggable="false" />
            <span class="heading">
              <span class="title">{item.title}</span>
              {#if item.progress}<span class="mova-meter"><span style:width="{item.progress}%"></span></span>{/if}
            </span>
            <span class="sweep"></span>
          {/if}
          {#if item.progress}<span class="mova-poster__progress"><span style:width="{item.progress}%"></span></span>{/if}
          {#if item.badge}<span class="mova-poster__badge mova-chip mova-chip--lime" in:popIn>{item.badge}</span>{/if}
        </span>
        <span class="mv-name"><span>{item.title}</span><small>{item.meta}</small></span>
      </button>
    {/each}
    {#if floating}
      <div class={["mv-label", { on: settled }]} style:left="{floating.x}px">
        {floating.item.details}
        {#if floating.item.next}<i></i><b>{floating.item.next}</b>{/if}
      </div>
    {/if}
  </div>
</div>

<style>
  /* Taller than its tiles so the mask does not cut the glow and the shadows; only
     the tiles take the pointer, since the window's drag band lies below. */
  .shelf {
    position: absolute;
    left: 0;
    right: 0;
    top: 90px;
    height: 870px;
    z-index: 2;
    pointer-events: none;
    mask-image: linear-gradient(90deg, transparent 0, #000 7%, #000 93%, transparent 100%);
  }
  .track {
    position: absolute;
    left: 0;
    top: 50px;
    width: 1px;
    height: 740px;
    will-change: transform;
  }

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
  .title {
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
  .heading .mova-meter {
    height: 9px;
  }
  .settled .thumb,
  .settled .heading {
    opacity: 1;
    transform: none;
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
  .hero .mova-poster__progress {
    display: none;
  }

  .mv-label {
    pointer-events: none;
    opacity: 0;
    transform: translate(-50%, 6px) scale(0.9);
    transition:
      opacity 120ms var(--ease-out),
      transform 120ms var(--ease-out);
  }
  .mv-label.on {
    opacity: 1;
    transform: translate(-50%, 0);
    transition:
      opacity 200ms var(--ease-out),
      transform var(--duration-label) var(--ease-spring);
  }
</style>
