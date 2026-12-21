<script lang="ts">
  // Temporary page to judge and measure the shelf (design/motion.md) before the
  // library exists. ?count=… sets the number of tiles. The art is drawn here as
  // JPEGs at the sizes the image cache will use, so frame rates are realistic.
  import { onMount } from "svelte";
  import Shelf, { type ShelfItem } from "#lib/shelf/Shelf.svelte";

  let items: ShelfItem[] = $state([]);

  function art(width: number, height: number, seed: number): string {
    const canvas = document.createElement("canvas");
    canvas.width = width;
    canvas.height = height;
    const c = canvas.getContext("2d");
    if (!c) return "";
    const hue = (seed * 47) % 360;
    const sky = c.createLinearGradient(0, 0, 0, height);
    sky.addColorStop(0, `hsl(${hue} 45% 22%)`);
    sky.addColorStop(1, `hsl(${(hue + 50) % 360} 60% 58%)`);
    c.fillStyle = sky;
    c.fillRect(0, 0, width, height);
    for (let i = 0; i < 40; i++) {
      const at = (n: number) => ((Math.sin(seed * 12.9 + i * n) + 1) / 2) * 1.1;
      c.fillStyle = `hsl(${(hue + i * 9) % 360} 55% ${30 + (i % 5) * 9}% / 0.35)`;
      c.beginPath();
      c.arc(at(7.3) * width, at(3.1) * height, (0.03 + at(5.7) * 0.14) * height, 0, Math.PI * 2);
      c.fill();
    }
    return canvas.toDataURL("image/jpeg", 0.85);
  }

  onMount(() => {
    const count = Number(new URLSearchParams(location.search).get("count")) || 120;
    items = Array.from({ length: count }, (_, i) => ({
      id: String(i),
      title: `Sample movie ${i + 1}`,
      meta: String(1980 + (i % 45)),
      poster: art(500, 750, i),
      backdrop: i % 5 === 4 ? undefined : art(1280, 720, i),
      progress: i % 7 === 6 ? 34 : undefined,
      badge: i % 11 === 9 ? "New" : undefined,
      details: `${1980 + (i % 45)} · Animation · 12 min`,
      next: i % 7 === 6 ? "Resume from 4:07" : undefined,
    }));
  });
</script>

{#if items.length > 0}<Shelf {items} label="Sample movies" />{/if}
