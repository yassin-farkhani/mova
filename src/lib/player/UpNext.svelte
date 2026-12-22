<script lang="ts">
  // What comes next, in the last seconds of a video. The ring empties with them
  // (design/motion.md, Player), so nothing is ever cut off.
  import { cubicIn } from "svelte/easing";
  import { imageUrl } from "#lib/api/images.ts";
  import type { NextVideo } from "#lib/library/videos.ts";
  import { CLOSE_MS, motionOn } from "#lib/motion/motion.ts";

  let {
    next,
    left,
    share,
    onplay,
    onstay,
  }: {
    next: NextVideo;
    /** Seconds until it plays; nothing when it waits for the owner. */
    left?: number;
    /** Of the countdown that is left, 0 to 1. */
    share: number;
    onplay: () => void;
    onstay: () => void;
  } = $props();

  const picture = $derived(imageUrl(next.picture));

  const fade = (_node: Element) => ({ duration: motionOn() ? CLOSE_MS : 0, easing: cubicIn, css: (t: number) => `opacity: ${t}` });
</script>

<section class="card" aria-label="Up next" out:fade>
  {#if picture || left !== undefined}
    <div class="picture">
      {#if picture}<img src={picture} alt="" draggable="false" />{/if}
      {#if left !== undefined}
        <svg viewBox="0 0 48 48" width="54" height="54" aria-hidden="true">
          <circle cx="24" cy="24" r="20" />
          <circle class="ring" cx="24" cy="24" r="20" pathLength="1" style:stroke-dashoffset={1 - share} />
          <text x="24" y="25">{Math.ceil(left)}</text>
        </svg>
      {/if}
    </div>
  {/if}
  <div class="about">
    <div role="status">
      <small>{["Up next", next.code].filter(Boolean).join(" · ")}</small>
      <b>{next.title}</b>
    </div>
    <div class="choices">
      <button tabindex="-1" onclick={onplay}><span class="mv-k">Enter</span>Play now</button>
      <button tabindex="-1" onclick={onstay}><span class="mv-k">Esc</span>Stay</button>
    </div>
  </div>
</section>

<style>
  .card {
    position: absolute;
    right: 96px;
    bottom: 176px;
    z-index: 4;
    display: flex;
    gap: 16px;
    width: 440px;
    padding: 14px;
    border: 2px solid rgba(214, 195, 255, 0.7);
    border-radius: 24px;
    background: rgba(24, 21, 32, 0.94);
    box-shadow:
      0 0 0 3px rgba(185, 155, 255, 0.3),
      0 0 26px rgba(150, 110, 255, 0.4),
      0 16px 34px rgba(0, 0, 0, 0.6);
    font-family: var(--font-ui);
    animation: enter 520ms var(--ease-spring);
  }
  @keyframes enter {
    from {
      opacity: 0;
      transform: translateX(120px);
    }
  }
  .picture {
    position: relative;
    flex: none;
    width: 168px;
    height: 96px;
    border-radius: 14px;
    overflow: hidden;
    background: var(--solid-3);
  }
  .picture::after {
    content: "";
    position: absolute;
    inset: 0;
    background: rgba(12, 9, 20, 0.4);
  }
  img {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  svg {
    position: absolute;
    left: calc(50% - 27px);
    top: calc(50% - 27px);
    z-index: 1;
  }
  circle {
    fill: rgba(12, 9, 20, 0.6);
    stroke: rgba(255, 255, 255, 0.25);
    stroke-width: 4;
  }
  .ring {
    fill: none;
    stroke: var(--accent-hi);
    stroke-dasharray: 1;
    stroke-linecap: round;
    transform: rotate(-90deg);
    transform-origin: center;
    /* As often as the player says where it is. */
    transition: stroke-dashoffset 250ms linear;
  }
  text {
    fill: #fff;
    font-size: 18px;
    font-weight: 800;
    text-anchor: middle;
    dominant-baseline: middle;
  }
  .about {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }
  small {
    display: block;
    font-size: 14px;
    line-height: 18px;
    font-weight: 800;
    color: var(--accent-hi);
  }
  b {
    display: block;
    overflow: hidden;
    padding-right: 4px;
    font-family: var(--font-display);
    font-size: 22px;
    line-height: 30px;
    font-weight: 800;
    font-style: italic;
    color: #fff;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .choices {
    display: flex;
    gap: 16px;
    margin-top: auto;
  }
  button {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    padding: 0;
    border: 0;
    background: none;
    color: var(--text);
    font: inherit;
    font-size: 15px;
    font-weight: 700;
    white-space: nowrap;
    cursor: pointer;
  }
  button:hover {
    color: var(--accent-hi);
  }
  .mv-k {
    min-width: 28px;
    height: 28px;
    padding: 0 8px;
    border-width: 2px;
    font-size: 12px;
  }
</style>
