<script lang="ts">
  // The 1920 × 1080 stage every screen is laid out on, scaled uniformly (zoom)
  // to fit the window and centred.
  import type { Snippet } from "svelte";

  let { children, onzoom }: { children: Snippet; onzoom?: (zoom: number, top: number) => void } = $props();

  const W = 1920;
  const H = 1080;
  let width = $state(W);
  let height = $state(H);
  const zoom = $derived(Math.min(width / W, height / H));

  $effect(() => onzoom?.(zoom, (height - H * zoom) / 2));
</script>

<svelte:window bind:innerWidth={width} bind:innerHeight={height} />

<div class="app__frame">
  <div class="stage" style:zoom>
    {@render children()}
  </div>
</div>
