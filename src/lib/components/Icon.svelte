<script lang="ts" module>
  // Line icons for small UI, under 32 px (design/components/Icon.md): 24 px
  // grid, 2 px round strokes, the colour of their text.
  const ICONS = {
    left: ["M14.5 5.5L8 12l6.5 6.5"],
    right: ["M9.5 5.5L16 12l-6.5 6.5"],
    up: ["M5.5 14.5L12 8l6.5 6.5"],
    search: ["M10.5 4a6.5 6.5 0 1 0 0 13 6.5 6.5 0 0 0 0-13z", "M15.5 15.5L20 20"],
    plus: ["M12 5v14M5 12h14"],
    down: ["M5.5 9.5L12 16l6.5-6.5"],
    check: ["M5 12.5l4.5 4.5L19 7.5"],
    close: ["M6.5 6.5l11 11M17.5 6.5l-11 11"],
    folder: ["M3.5 7.5a2.5 2.5 0 0 1 2.5-2.5h3.6l2 2.2H18a2.5 2.5 0 0 1 2.5 2.5v7.8A2.5 2.5 0 0 1 18 20H6a2.5 2.5 0 0 1-2.5-2.5z"],
    refresh: ["M19.5 12a7.5 7.5 0 0 1-13.2 4.9", "M4.5 12a7.5 7.5 0 0 1 13.2-4.9", "M18 3.5v4h-4M6 20.5v-4h4"],
    pencil: ["M14.5 5.5l4 4L9 19H5v-4z", "M12.5 7.5l4 4"],
    film: ["M7 3h10a3 3 0 0 1 3 3v12a3 3 0 0 1-3 3H7a3 3 0 0 1-3-3V6a3 3 0 0 1 3-3z", "M8 3v18M16 3v18M4 8h4M4 12h4M4 16h4M16 8h4M16 12h4M16 16h4"],
    copies: ["M10 7h7a3 3 0 0 1 3 3v8a3 3 0 0 1-3 3h-7a3 3 0 0 1-3-3v-8a3 3 0 0 1 3-3z", "M4 16.5V6a3 3 0 0 1 3-3h8.5"],
    play: ["M8 5.2c0-1 1.1-1.6 1.9-1.1l10 6.3c.8.5.8 1.7 0 2.2l-10 6.3c-.8.5-1.9-.1-1.9-1.1z"],
  } as const;
  export type IconName = keyof typeof ICONS;
</script>

<script lang="ts">
  let { name, size = 24 }: { name: IconName; size?: number } = $props();
  const filled = $derived(name === "play");
</script>

<svg
  class="mova-icon"
  viewBox="0 0 24 24"
  width={size}
  height={size}
  fill={filled ? "currentColor" : "none"}
  stroke={filled ? "none" : "currentColor"}
  stroke-width="2"
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"
>
  {#each ICONS[name] as d (d)}<path {d} />{/each}
</svg>
