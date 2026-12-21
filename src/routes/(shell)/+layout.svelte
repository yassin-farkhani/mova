<script lang="ts">
  import { tick, type Snippet } from "svelte";
  import { goto, onNavigate } from "$app/navigation";
  import { navigating, page } from "$app/state";
  import { motionOn } from "#lib/motion/motion.ts";
  import { pushWaves, SECTION_COLUMNS } from "#lib/motion/waves.ts";
  import { sectionIndex, stepSection } from "#lib/nav/sections.ts";
  import Stage from "#lib/components/Stage.svelte";
  import World from "#lib/components/World.svelte";
  import WindowButtons from "#lib/components/WindowButtons.svelte";
  import NavDock from "#lib/components/NavDock.svelte";

  let { children }: { children: Snippet } = $props();

  /** Height of the top band that drags the window, in stage pixels. */
  const DRAG_H = 140;
  let zoom = $state(1);
  let top = $state(0);

  let screen: HTMLDivElement;
  let slide: "" | "out-left" | "out-right" | "in-left" | "in-right" = $state("");
  /** The way Ctrl+Tab went, which the dock order cannot tell when it wraps around. */
  let stepped: 1 | -1 | 0 = 0;

  function onKeydown(event: KeyboardEvent) {
    if (event.ctrlKey && event.key === "Tab") {
      event.preventDefault();
      stepped = event.shiftKey ? -1 : 1;
      // A quick second press counts from where the first one is going.
      void goto(stepSection((navigating.to?.url ?? page.url).pathname, stepped).path);
    }
  }

  // The old section leaves to one side and the new one enters from the other.
  onNavigate(async ({ from, to }) => {
    const there = sectionIndex(to?.url.pathname ?? "");
    const direction = stepped || Math.sign(there - sectionIndex(from?.url.pathname ?? ""));
    stepped = 0;
    if (there === -1 || direction === 0 || !motionOn()) {
      slide = "";
      return;
    }
    pushWaves(direction, SECTION_COLUMNS);
    slide = direction > 0 ? "out-left" : "out-right";
    await tick();
    await Promise.allSettled(screen.getAnimations().map((a) => a.finished));
    return () => (slide = direction > 0 ? "in-right" : "in-left");
  });
</script>

<svelte:window onkeydown={onKeydown} />

<div class="mova-root app">
  <World />
  <!-- Letterbox around the stage: its top band drags the window too. -->
  <div class="drag" style:height="{top + DRAG_H * zoom}px" data-tauri-drag-region></div>
  <Stage onzoom={(z, t) => ((zoom = z), (top = t))}>
    <div bind:this={screen} class={["screen", slide]}>
      <div class="drag" style:height="{DRAG_H}px" data-tauri-drag-region></div>
      {@render children()}
    </div>
    <div class="mv-edge mv-edge--right mova-glass">
      <WindowButtons />
    </div>
    <NavDock />
  </Stage>
</div>

<style>
  .screen {
    position: absolute;
    inset: 0;
  }
  .out-left,
  .out-right {
    animation: leave var(--duration-section-out) var(--ease-in) forwards;
  }
  .in-left,
  .in-right {
    animation: enter var(--duration-section-in) var(--ease-spring);
  }
  .out-left {
    --to: -140px;
  }
  .out-right {
    --to: 140px;
  }
  .in-left {
    --from: -160px;
  }
  .in-right {
    --from: 160px;
  }
  /* Both ends written out, so they run off the main thread while a section mounts. */
  @keyframes leave {
    from {
      opacity: 1;
      transform: none;
    }
    to {
      opacity: 0;
      transform: translateX(var(--to));
    }
  }
  @keyframes enter {
    from {
      opacity: 0;
      transform: translateX(var(--from));
    }
    to {
      opacity: 1;
      transform: none;
    }
  }
</style>
