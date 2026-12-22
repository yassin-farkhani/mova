<script lang="ts" generics="T extends { key: string }">
  // One row of tiles where the selected one is larger and a camera follows it:
  // the movies of a saga, the episodes of a season.
  import { tick, type Snippet } from "svelte";
  import { press, spring, SpringLoop } from "#lib/motion/motion.ts";

  let {
    items,
    selected,
    label,
    width,
    wide,
    gap,
    top,
    height,
    onselect,
    onopen,
    name,
    tile,
    under,
    underTop = 0,
    root = $bindable(),
  }: {
    items: T[];
    selected: number;
    label: string;
    /** Of a tile, and of the selected one. */
    width: number;
    wide: number;
    gap: number;
    top: number;
    height: number;
    onselect: (index: number) => void;
    onopen: (item: T) => void;
    name: (item: T) => string;
    tile: Snippet<[T, boolean]>;
    /** Centred under the selected tile. */
    under?: Snippet<[T]>;
    underTop?: number;
    /** The row, as a zone for the arrows. */
    root?: HTMLElement;
  } = $props();

  const MARGIN = 96;
  const STAGE = 1920;
  /** Over the row, for the selected tile and its glow. */
  const HEADROOM = 70;

  let track: HTMLDivElement;
  let underTrack: HTMLDivElement | undefined = $state();
  const place = (index: number) => MARGIN + index * (width + gap) + (index > selected ? wide - width : 0);

  const camera = spring(150, 0.82);
  const loop = new SpringLoop([camera], () => {
    track.style.transform = `translateX(${-camera.x}px)`;
    if (underTrack) underTrack.style.transform = track.style.transform;
  });
  let placed = false;
  $effect(() => {
    void underTrack;
    const end = place(items.length - 1) + (selected === items.length - 1 ? wide : width) + MARGIN;
    camera.to = Math.max(0, Math.min(end - STAGE, place(selected) + wide / 2 - STAGE / 2));
    if (placed) loop.go();
    else loop.jump();
    placed = true;
    return () => loop.stop();
  });

  export function focus() {
    track.querySelector<HTMLElement>("[aria-current]")?.focus({ preventScroll: true });
  }

  async function select(index: number) {
    if (index === selected || index < 0 || index >= items.length) return;
    onselect(index);
    await tick();
    focus();
  }
  export const move = (step: 1 | -1) => void select(selected + step);

  function onclick(event: MouseEvent, index: number) {
    if (index !== selected) return void select(index);
    // Enter clicks without a pointer, so the tile has to be sunk by hand.
    if (event.detail === 0) press(event.currentTarget as Element);
    onopen(items[index]);
  }

  let wheeledAt = 0;
  function onwheel(event: WheelEvent) {
    const delta = event.deltaY || event.deltaX;
    if (event.ctrlKey || Math.abs(delta) < 10 || event.timeStamp - wheeledAt < 90) return;
    wheeledAt = event.timeStamp;
    move(delta > 0 ? 1 : -1);
  }
</script>

<div class="rail" bind:this={root} role="group" aria-label={label} style:top="{top - HEADROOM}px" style:height="{height + HEADROOM}px" {onwheel}>
  <div class="track" bind:this={track}>
    {#each items as item, i (item.key)}
      <button
        class={["tile", { "is-selected": i === selected }]}
        style:left="{place(i)}px"
        style:width="{i === selected ? wide : width}px"
        style:--delay="{180 + Math.min(i, 8) * 45}ms"
        tabindex={i === selected ? 0 : -1}
        aria-current={i === selected ? "true" : undefined}
        aria-label={name(item)}
        onclick={(event) => onclick(event, i)}
      >
        <span class="rise">{@render tile(item, i === selected)}</span>
      </button>
    {/each}
  </div>
</div>
{#if under && items[selected]}
  <!-- Next to the row, not in it: the row fades out at the edges. -->
  <div class="under-track" bind:this={underTrack} style:top="{underTop}px">
    {#key selected}<div class="under" style:left="{place(selected) + wide / 2}px">{@render under(items[selected])}</div>{/key}
  </div>
{/if}

<style>
  .rail {
    position: absolute;
    left: calc(0px - var(--bleed-x));
    right: calc(0px - var(--bleed-x));
    z-index: 3;
    overflow: hidden;
    /* Only the tiles take the pointer: the headroom lies over what is above. */
    pointer-events: none;
    mask-image: linear-gradient(90deg, transparent 0, #000 5%, #000 95%, transparent 100%);
  }
  .track {
    position: absolute;
    left: var(--bleed-x);
    top: 70px;
    width: 1px;
    height: calc(100% - 70px);
    will-change: transform;
  }
  .tile {
    position: absolute;
    top: 0;
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
    outline: none;
    pointer-events: auto;
    transition:
      left var(--duration-tile) var(--ease-spring),
      width var(--duration-tile) var(--ease-spring);
  }
  .tile > span {
    display: block;
  }
  .is-selected {
    z-index: 2;
  }
  .under-track {
    position: absolute;
    left: 0;
    z-index: 4;
    width: 1px;
  }
  .under {
    position: absolute;
    top: 0;
    animation: pop-in var(--duration-label) var(--ease-spring) 180ms backwards;
  }
</style>
