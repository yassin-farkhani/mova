<script lang="ts">
  // The ambient background behind every screen but the player
  // (design/components/World.md, moving as in design/motion.md).
  import { onMount } from "svelte";
  import { attachWaves, DRAWN, HEIGHT, wavePath, WAVES } from "#lib/motion/waves.ts";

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
    { x: 95, y: 70, s: 34, o: 0.3, t: 24, d: -8 },
    { x: 29, y: 38, s: 18, o: 0.4, t: 20, d: -16 },
    { x: 72, y: 84, s: 8, o: 0.55, t: 14, d: -7 },
  ];

  /** How often a bubble starting a new trip carries the guest (design/brand/NOTICE.md). */
  const GUEST_CHANCE = 1 / 60;
  let guest: { bubble: number; x: number } | undefined = $state();
  /** Bubbles that carried the guest start over from the bottom, not halfway up. */
  const restarted: boolean[] = $state(bubbles.map(() => false));

  function onTripEnd(event: AnimationEvent, bubble: number) {
    // The guest's own tilt also reports its iterations here.
    if (event.target !== event.currentTarget) return;
    if (guest?.bubble === bubble) guest = undefined;
    else if (!guest && Math.random() < GUEST_CHANCE) {
      restarted[bubble] = true;
      // Between the dock and the corner hints, on either side.
      guest = { bubble, x: Math.random() < 0.5 ? 15 + Math.random() * 15 : 66 + Math.random() * 14 };
    }
  }

  const paths = WAVES.map(wavePath);
  const waves: SVGSVGElement[] = $state([]);
  onMount(() =>
    attachWaves((offsets) => offsets.forEach((x, i) => (waves[i].style.transform = `translateX(${(-100 * x) / DRAWN}%)`))),
  );
</script>

<div class="mova-world" data-ambient={ambient} aria-hidden="true">
  <span class="mova-world__pool" style="left: -8%; top: -12%; width: 900px; height: 900px"></span>
  <span class="mova-world__pool" style="left: 62%; top: 30%; width: 760px; height: 760px"></span>
  <div class="mova-world__waves">
    {#each paths as path, i (i)}
      <svg bind:this={waves[i]} viewBox="0 0 {DRAWN} {HEIGHT}" preserveAspectRatio="none" style:--drift="{WAVES[i].drift}s">
        <defs>
          <linearGradient id="wave-{i}" x1="0" y1="0" x2="0" y2="1">
            {#if i === 0}
              <stop offset="0" stop-color="#a47bff" stop-opacity="0.2" />
              <stop offset="1" stop-color="#a47bff" stop-opacity="0" />
            {:else}
              <stop offset="0" stop-color="#e2d6ff" stop-opacity="0.11" />
              <stop offset="1" stop-color="#7a4cf0" stop-opacity="0" />
            {/if}
          </linearGradient>
        </defs>
        <path d="{path} V{HEIGHT} H0Z" fill="url(#wave-{i})" />
        {#if i === 0}<path d={path} fill="none" stroke="#e2d6ff" stroke-opacity="0.22" stroke-width="1.5" />{/if}
      </svg>
    {/each}
  </div>
  <div class="mova-world__dots"></div>
  {#each bubbles as b, i (i)}
    <span
      class={["mova-bubble", { guest: guest?.bubble === i }]}
      style:left="{guest?.bubble === i ? guest.x : b.x}%"
      style:bottom="{guest?.bubble === i ? 3 : b.y}%"
      style:--s="{b.s}px"
      style:--o={b.o}
      style:--t="{b.t}s"
      style:--d="{restarted[i] ? 0 : b.d}s"
      onanimationiteration={(event) => onTripEnd(event, i)}
    >
      {#if guest?.bubble === i}<img src="/brand/claude-bubble.png" alt="" draggable="false" />{/if}
    </span>
  {/each}
</div>

<style>
  /* At rest only the waves, slowly, and the bubbles move. */
  .mova-world__pool {
    animation: none;
  }
  .mova-world__waves {
    left: 0;
    right: 0;
    overflow: hidden;
    animation: none;
  }
  /* Three periods wide, and a period never narrower than the window. */
  .mova-world__waves svg {
    position: absolute;
    left: 0;
    top: 0;
    width: max(5760px, 300%);
    height: 100%;
    will-change: transform, translate;
    /* `translate`, because the pushes own `transform`: the two add up. */
    animation: drift var(--drift) linear infinite;
  }
  /* One period, so the end looks like the start. */
  @keyframes drift {
    from {
      translate: 0;
    }
    to {
      translate: calc(-100% / 3);
    }
  }

  /* Without its animation (motion off) the guest stays invisible. */
  .guest {
    width: 84px;
    height: 84px;
    opacity: 0;
    background:
      radial-gradient(circle at 30% 24%, rgba(255, 255, 255, 0.75) 0 7%, rgba(255, 255, 255, 0) 15%),
      radial-gradient(circle at 50% 50%, rgba(226, 214, 255, 0.05) 52%, rgba(226, 214, 255, 0.4) 70%, transparent 72%);
    box-shadow:
      inset 0 0 0 1.5px rgba(226, 214, 255, 0.5),
      inset 0 -8px 16px rgba(150, 110, 255, 0.28),
      0 0 22px rgba(150, 110, 255, 0.22);
    animation: guest-rise 18s linear infinite;
  }
  .guest img {
    position: absolute;
    left: 50%;
    top: 52%;
    width: 46px;
    margin: -14px 0 0 -23px;
    animation: guest-tilt 3.2s ease-in-out infinite alternate;
  }
  @keyframes guest-rise {
    0% {
      transform: translate(0, 60px);
      opacity: 0;
    }
    12% {
      opacity: 0.95;
    }
    35% {
      transform: translate(14px, -30px);
    }
    65% {
      transform: translate(-10px, -120px);
    }
    88% {
      transform: translate(6px, -190px) scale(1);
      opacity: 0.95;
    }
    95% {
      transform: translate(6px, -206px) scale(1.14);
      opacity: 0.6;
    }
    100% {
      transform: translate(6px, -210px) scale(1.3);
      opacity: 0;
    }
  }
  @keyframes guest-tilt {
    from {
      transform: rotate(-9deg);
    }
    to {
      transform: rotate(9deg);
    }
  }
</style>
