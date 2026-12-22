<script lang="ts" module>
  export interface MenuOption {
    icon: string;
    label: string;
    /** The current choice, in the option's corner. */
    value?: string;
    /** How many things wait behind it. */
    count?: number;
    disabled?: boolean;
    run: () => void;
  }
</script>

<script lang="ts">
  // The M menu of a section: a header, 2 × 3 options and a rail with quick
  // settings (design/mockups/movies-menu.html, design/motion.md).
  import { onMount } from "svelte";
  import { goto } from "$app/navigation";
  import { isFullscreen, setFullscreen } from "#lib/api/window.ts";
  import { press } from "#lib/motion/motion.ts";
  import Overlay from "./Overlay.svelte";

  let {
    name,
    title,
    icon,
    posters,
    options,
    onhelp,
    onclose,
  }: {
    name: string;
    title: string;
    icon: string;
    /** Up to five covers for the header. */
    posters: string[];
    options: MenuOption[];
    onhelp: () => void;
    onclose: () => void;
  } = $props();

  const COLLAGE = [
    { left: 20, top: 34, turn: -10 },
    { left: 96, top: 14, turn: -3 },
    { left: 176, top: 40, turn: 6 },
    { left: 250, top: 10, turn: -6 },
    { left: 326, top: 36, turn: 8 },
  ];

  const rail: MenuOption[] = [
    { icon: "settings", label: "Settings", run: () => void goto("/settings") },
    { icon: "fullscreen", label: "Fullscreen", run: async () => setFullscreen(!(await isFullscreen())) },
    { icon: "details", label: "Shortcuts and help", run: () => onhelp() },
  ];

  /** Fewer covers keep to the right, away from the title. */
  const collage = $derived(posters.slice(0, COLLAGE.length).map((poster, i, shown) => ({ poster, ...COLLAGE[i + COLLAGE.length - shown.length] })));

  /** From 0: the options, row by row. From -1 down: the rail, top to bottom. */
  let at = $state(0);
  const buttons: Record<number, HTMLButtonElement> = $state({});
  onMount(() => buttons[0]?.focus());

  function move(to: number) {
    at = to;
    buttons[to]?.focus();
  }

  /** The menu also opens under a resting pointer, which selects nothing until it moves. */
  function hover(event: PointerEvent, to: number) {
    if (at !== to && (event.movementX || event.movementY)) move(to);
  }

  function onkey(event: KeyboardEvent): boolean {
    const last = options.length - 1;
    switch (event.key) {
      case "ArrowRight":
        if (at < 0) move(Math.min(last, (-at - 1) * 2));
        else if (at % 2 === 0) move(Math.min(last, at + 1));
        return true;
      case "ArrowLeft":
        if (at > 0 && at % 2 === 1) move(at - 1);
        else if (at >= 0) move(-1 - Math.min(rail.length - 1, at / 2));
        return true;
      case "ArrowDown":
        move(at < 0 ? Math.max(-rail.length, at - 1) : at + 2 <= last ? at + 2 : at);
        return true;
      case "ArrowUp":
        move(at < 0 ? Math.min(-1, at + 1) : at >= 2 ? at - 2 : at);
        return true;
      case "m":
      case "M":
        onclose();
        return true;
      default:
        return false;
    }
  }

  function activate(event: MouseEvent, option: MenuOption) {
    if (event.detail === 0) press(event.currentTarget as Element);
    option.run();
  }

  const hints = () => ({
    left: [
      { key: "Esc", text: "Close", run: onclose },
      ...(at < 0 ? [] : [{ key: "←", text: "Quick settings", run: () => move(-1) }]),
    ],
    right: [{ key: "Enter", text: "Select", run: () => buttons[at]?.click() }],
  });
</script>

{#snippet art(option: MenuOption, size: number)}
  <img class="mova-gicon" src="/brand/icons/{option.icon}.png" width={size} height={size} alt="" draggable="false" />
{/snippet}

<Overlay {hints} {onkey} {onclose}>
  <div class="mv-rail" role="group" aria-label="Quick settings">
    {#each rail as option, i (option.label)}
      <button
        bind:this={buttons[-1 - i]}
        class={["mv-round", "mova-gloss", { "is-selected": at === -1 - i }]}
        aria-label={option.label}
        title={option.label}
        onfocus={() => (at = -1 - i)}
        onpointermove={(event) => hover(event, -1 - i)}
        onclick={(event) => activate(event, option)}
      >
        {@render art(option, 76)}
      </button>
    {/each}
  </div>
  <div class="mv-panel" role="dialog" aria-modal="true" aria-label="{name} menu">
    <header class="mv-panel__head">
      <img class="mova-gicon big" src={icon} width="124" height="124" alt="" draggable="false" />
      <div>
        <div class="mv-panel__kicker">{name}</div>
        {#key title}<h2 class="mv-panel__title">{title}</h2>{/key}
      </div>
      <div class="mv-collage" aria-hidden="true">
        {#each collage as { poster, left, top, turn } (poster)}
          <span style:left="{left}px" style:top="{top}px" style:transform="rotate({turn}deg)"><img src={poster} alt="" draggable="false" /></span>
        {/each}
      </div>
    </header>
    <div class="mv-opts">
      {#each options as option, i (option.icon)}
        <button
          bind:this={buttons[i]}
          class={["mv-opt", { "is-selected": at === i }]}
          style:--i={i}
          disabled={option.disabled}
          onfocus={() => (at = i)}
          onpointermove={(event) => hover(event, i)}
          onclick={(event) => activate(event, option)}
        >
          {@render art(option, 78)}
          <span class="mv-opt__label">{option.label}</span>
          {#if option.value}<span class="mv-opt__value">{option.value}</span>{/if}
          {#if option.count}<span class="mova-badge-dot">{option.count}</span>{/if}
        </button>
      {/each}
    </div>
  </div>
</Overlay>

<style>
  .mv-panel {
    animation: panel-in var(--duration-panel) var(--ease-spring);
  }
  @keyframes panel-in {
    from {
      opacity: 0;
      transform: translateY(24px) scale(0.94);
    }
    to {
      opacity: 1;
      transform: none;
    }
  }
  .mv-rail {
    animation: rail-in var(--duration-panel) var(--ease-spring) 80ms backwards;
  }
  @keyframes rail-in {
    from {
      opacity: 0;
      transform: translateX(-40px);
    }
    to {
      opacity: 1;
      transform: none;
    }
  }
  .mv-panel__title {
    max-width: 480px;
    padding-right: 24px;
    white-space: nowrap;
    animation: pop-in var(--duration-label) var(--ease-spring);
    transform-origin: 0 60%;
  }

  /* Further right than in the mockup, which hides the end of “All movies”. */
  .mv-collage {
    right: 32px;
  }

  .mv-opt,
  .mv-round {
    padding: 0;
    outline: none;
    transition:
      transform var(--duration-hover) var(--ease-spring),
      border-color var(--duration-fast) var(--ease-out),
      box-shadow var(--duration-fast) var(--ease-out);
  }
  .mv-opt {
    animation: rise-in var(--duration-option) var(--ease-spring) calc(100ms + var(--i) * 35ms) backwards;
  }
  .mv-opt:disabled {
    opacity: 0.45;
  }
  .mv-opt__label {
    max-width: 480px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .mova-gicon {
    transition: transform 300ms var(--ease-spring);
  }
  .is-selected {
    transform: scale(1.02);
  }
  .is-selected .mova-gicon {
    transform: scale(1.1) rotate(-3deg);
  }
  .mv-round.is-selected {
    box-shadow:
      0 0 0 3px rgba(185, 155, 255, 0.8),
      0 0 26px rgba(150, 110, 255, 0.5),
      var(--bevel);
  }
  .mv-opt:active,
  .mv-round:active,
  .mv-opt:global(.is-pressed),
  .mv-round:global(.is-pressed) {
    transform: scale(0.95);
    transition-duration: var(--duration-press);
  }
</style>
