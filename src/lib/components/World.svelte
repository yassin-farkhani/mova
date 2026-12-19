<script lang="ts">
  // The ambient background behind every screen but the player (design/components/World.md).
  let { ambient }: { ambient?: "saga" | "calm" | "setup" } = $props();

  const bubbles = [
    { x: 4, y: 22, s: 22, o: 0.55, t: 18, d: -4 },
    { x: 13, y: 58, s: 12, o: 0.45, t: 15, d: -9 },
    { x: 21, y: 9, s: 30, o: 0.35, t: 22, d: -3 },
    { x: 36, y: 74, s: 10, o: 0.5, t: 14, d: -11 },
    { x: 47, y: 14, s: 16, o: 0.4, t: 17, d: -2 },
    { x: 58, y: 64, s: 26, o: 0.3, t: 24, d: -13 },
    { x: 66, y: 18, s: 12, o: 0.5, t: 16, d: -6 },
    { x: 78, y: 48, s: 20, o: 0.45, t: 19, d: -15 },
    { x: 88, y: 12, s: 14, o: 0.5, t: 15, d: -6 },
    { x: 95, y: 70, s: 34, o: 0.3, t: 25, d: -8 },
    { x: 29, y: 38, s: 18, o: 0.4, t: 20, d: -16 },
    { x: 72, y: 84, s: 8, o: 0.55, t: 13, d: -7 },
  ];
</script>

<div class="mova-world" data-ambient={ambient} aria-hidden="true">
  <span class="mova-world__pool" style="left: -8%; top: -12%; width: 900px; height: 900px"></span>
  <span class="mova-world__pool" style="left: 62%; top: 30%; width: 760px; height: 760px"></span>
  <div class="mova-world__waves">
    <svg viewBox="0 0 1600 300" preserveAspectRatio="none">
      <defs>
        <linearGradient id="wvA" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0" stop-color="#a47bff" stop-opacity="0.16" />
          <stop offset="1" stop-color="#a47bff" stop-opacity="0" />
        </linearGradient>
        <linearGradient id="wvB" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0" stop-color="#e2d6ff" stop-opacity="0.09" />
          <stop offset="1" stop-color="#7a4cf0" stop-opacity="0" />
        </linearGradient>
      </defs>
      <path d="M0 120 C 200 60, 420 180, 640 120 S 1080 40, 1300 110 S 1520 150, 1600 100 V300 H0Z" fill="url(#wvA)" />
      <path d="M0 170 C 260 120, 480 220, 760 160 S 1200 110, 1600 170 V300 H0Z" fill="url(#wvB)" />
      <path
        d="M0 120 C 200 60, 420 180, 640 120 S 1080 40, 1300 110 S 1520 150, 1600 100"
        fill="none"
        stroke="#e2d6ff"
        stroke-opacity="0.20"
        stroke-width="1.5"
      />
    </svg>
  </div>
  <div class="mova-world__dots"></div>
  {#each bubbles as b, i (i)}
    <span
      class="mova-bubble"
      style:left="{b.x}%"
      style:bottom="{b.y}%"
      style:--s="{b.s}px"
      style:--o={b.o}
      style:--t="{b.t}s"
      style:--d="{b.d}s"
    ></span>
  {/each}
</div>
