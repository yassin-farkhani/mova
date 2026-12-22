<script lang="ts">
  // Two rows of posters where the selected one grows into the hero in its own
  // column and a camera follows it (design/motion.md, Shelf).
  import { onMount, tick, untrack } from "svelte";
  import Icon from "#lib/components/Icon.svelte";
  import { motionOn, press, spring, SpringLoop } from "#lib/motion/motion.ts";
  import { isPaging } from "#lib/motion/paging.ts";
  import { pushWaves } from "#lib/motion/waves.ts";
  import ShelfTile, { type ShelfItem } from "./ShelfTile.svelte";
  import { byColumns, cameraTarget, columnOf, neighbour, slotOf, visibleRange, type Direction } from "./slots.ts";

  let {
    items,
    selected,
    label,
    onselect,
    onopen,
  }: {
    items: ShelfItem[];
    selected: number;
    label: string;
    onselect: (index: number) => void;
    onopen: (item: ShelfItem) => void;
  } = $props();

  /** The hero's title, thumbnail, light sweep and label wait for this much rest. */
  const SETTLE_MS = 380;
  /** Only tiles this close to the selection carry the hero's layers, ready to fade in. */
  const HERO_LAYER_COLUMNS = 3;
  /** What the arrow buttons at the edges move by. */
  const PAGE_COLUMNS = 4;
  /** One notch of a mouse wheel is 100; a touchpad sends many small steps. */
  const WHEEL_STEP = 80;
  const WHEEL_GAP_MS = 90;

  const ARROWS: Record<string, Direction> = { ArrowLeft: "left", ArrowRight: "right", ArrowUp: "up", ArrowDown: "down" };

  let track: HTMLDivElement;
  /** Coming back from a page, the hero is complete at once: its art flies back into it. */
  let returning = isPaging();
  let settled = $state(untrack(() => returning));
  let floating: { item: ShelfItem; x: number } | undefined = $state.raw();

  const count = $derived(items.length);
  const tiles = $derived.by(() => {
    const [from, to] = visibleRange(selected, count);
    return items.slice(from, to).map((item, offset) => {
      const index = from + offset;
      return {
        item,
        index,
        slot: slotOf(index, selected, count),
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
    camera.to = cameraTarget(selected, count);
    if (placed) loop.go();
    else loop.jump();
    placed = true;
  });

  // By id and place, so a library that reloads during a scan does not replay the hero.
  const heroId = $derived(items[selected]?.id);
  $effect(() => {
    if (heroId === undefined) return;
    void selected;
    if (returning) {
      returning = false;
      return;
    }
    // Not read back from `settled`: that would make this effect restart itself.
    const moving = motionOn();
    settled = !moving;
    if (!moving) return;
    const timer = setTimeout(() => (settled = true), SETTLE_MS);
    return () => clearTimeout(timer);
  });

  // Keeps the last hero's text while the label fades out.
  $effect(() => {
    if (!settled) return;
    const hero = slotOf(selected, selected, count);
    floating = { item: items[selected], x: hero.x + hero.w / 2 };
  });

  async function select(index: number) {
    if (index === selected || index < 0 || index >= count) return;
    pushWaves(index - selected, Math.abs(columnOf(index) - columnOf(selected)));
    onselect(index);
    await tick();
    focus();
  }

  export function focus() {
    track?.querySelector<HTMLElement>(".hero")?.focus({ preventScroll: true });
  }

  function open(tile: Element | null) {
    press(tile);
    onopen(items[selected]);
  }

  onMount(() => {
    focus();
    return () => loop.stop();
  });

  /** Arrows move and Enter opens, wherever the focus is. Returns whether it used the key. */
  export function onkey(event: KeyboardEvent): boolean {
    if (event.ctrlKey || count === 0) return false;
    if (event.key === "Enter") {
      if (event.target instanceof Element && event.target.closest("button, a, input")) return false;
      open(track.querySelector(".hero"));
      return true;
    }
    const direction = ARROWS[event.key];
    if (!direction) return false;
    const next = neighbour(selected, count, direction);
    // Nothing further down: the key is free to go to the dock.
    if (next === selected) return direction !== "down";
    void select(next);
    return true;
  }

  function onclick(event: MouseEvent, index: number) {
    if (index !== selected) void select(index);
    // Enter clicks without a pointer, so the tile has to be sunk by hand.
    else if (event.detail === 0) open(event.currentTarget as Element);
    else onopen(items[index]);
  }

  let wheeled = 0;
  let wheeledAt = 0;
  function onwheel(event: WheelEvent) {
    if (event.ctrlKey) return;
    const delta = Math.abs(event.deltaX) > Math.abs(event.deltaY) ? event.deltaX : event.deltaY;
    // A change of direction starts over.
    wheeled = Math.sign(delta) === Math.sign(wheeled) ? wheeled + delta : delta;
    if (Math.abs(wheeled) < WHEEL_STEP || event.timeStamp - wheeledAt < WHEEL_GAP_MS) return;
    wheeledAt = event.timeStamp;
    const step = Math.sign(wheeled);
    wheeled = 0;
    void select(byColumns(selected, count, step));
  }
</script>

{#snippet arrow(side: "left" | "right", columns: number)}
  {#if columnOf(byColumns(selected, count, columns)) !== columnOf(selected)}
    <button class={["mv-arrow", "mova-glass", side]} tabindex="-1" aria-label={side === "left" ? "Previous titles" : "Next titles"} onclick={() => select(byColumns(selected, count, columns))}>
      <Icon name={side} size={30} />
    </button>
  {/if}
{/snippet}

<!-- Everything the wheel can also reach with the arrow keys. -->
<div class="area" role="presentation" {onwheel}>
  <div class="shelf" role="group" aria-label={label}>
    <div class="track" bind:this={track}>
      {#each tiles as { item, index, slot, layered } (item.id)}
        <ShelfTile {item} {slot} {layered} settled={index === selected && settled} onclick={(event) => onclick(event, index)} />
      {/each}
      {#if floating}
        <div class={["mv-label", { on: settled }]} style:left="{floating.x}px" role="status">
          <span>{floating.item.facts}</span>
          {#if floating.item.next}<i></i><span><b>{floating.item.next}</b>{#if floating.item.left}&nbsp;· {floating.item.left}{/if}</span>{/if}
        </div>
      {/if}
    </div>
  </div>
  {@render arrow("left", -PAGE_COLUMNS)}
  {@render arrow("right", PAGE_COLUMNS)}
</div>

<style>
  .area {
    position: absolute;
    left: 0;
    right: 0;
    top: 140px;
    height: 740px;
    z-index: 2;
  }
  /* Taller than its tiles so the mask does not cut the glow and the shadows; only
     the tiles take the pointer, since the window's drag band and the dock lie around it. */
  .shelf {
    position: absolute;
    left: 0;
    right: 0;
    top: -50px;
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


  .mv-arrow {
    top: 330px;
    padding: 0;
    cursor: pointer;
    /* Two blurs less over a moving shelf. */
    backdrop-filter: none;
    background: linear-gradient(180deg, var(--glass-shine) 0%, rgba(255, 255, 255, 0) 38%), var(--glass-strong);
    transition: transform var(--duration-hover) var(--ease-spring);
  }
  .mv-arrow.left {
    left: calc(28px - var(--bleed-x));
  }
  .mv-arrow.right {
    right: calc(28px - var(--bleed-x));
  }
  .mv-arrow:hover {
    transform: scale(1.1);
  }
  .mv-arrow:active {
    transform: scale(0.95);
    transition-duration: var(--duration-press);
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
