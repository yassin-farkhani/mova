<script lang="ts">
  // The 1920 × 1080 stage every screen is laid out on, scaled uniformly (zoom)
  // to fit the window and centred. When the window is not 16:9 the stage leaves
  // room around it: --bleed-x and --bleed-y say how much on each side, in stage
  // pixels, so what belongs to the window's edges can reach them (styles/app.css).
  import type { Snippet } from "svelte";

  let { children, onzoom }: { children: Snippet; onzoom?: (zoom: number, top: number) => void } = $props();

  const W = 1920;
  const H = 1080;
  let width = $state(W);
  let height = $state(H);
  const zoom = $derived(Math.min(width / W, height / H));

  const bleedX = $derived((width / zoom - W) / 2);
  const bleedY = $derived((height / zoom - H) / 2);

  $effect(() => onzoom?.(zoom, bleedY * zoom));
</script>

<svelte:window bind:innerWidth={width} bind:innerHeight={height} />

<div class="app__frame">
  <div class="stage" style:zoom style:--bleed-x="{bleedX}px" style:--bleed-y="{bleedY}px">
    {@render children()}
  </div>
</div>
