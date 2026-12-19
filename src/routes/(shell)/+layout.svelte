<script lang="ts">
  import type { Snippet } from "svelte";
  import { goto } from "$app/navigation";
  import { page } from "$app/state";
  import { stepSection } from "#lib/nav/sections.ts";
  import Stage from "#lib/components/Stage.svelte";
  import World from "#lib/components/World.svelte";
  import WindowButtons from "#lib/components/WindowButtons.svelte";
  import NavDock from "#lib/components/NavDock.svelte";

  let { children }: { children: Snippet } = $props();

  /** Height of the top band that drags the window, in stage pixels. */
  const DRAG_H = 140;
  let zoom = $state(1);
  let top = $state(0);

  function onKeydown(event: KeyboardEvent) {
    if (event.ctrlKey && event.key === "Tab") {
      event.preventDefault();
      void goto(stepSection(page.url.pathname, event.shiftKey ? -1 : 1).path);
    }
  }
</script>

<svelte:window onkeydown={onKeydown} />

<div class="mova-root app">
  <World />
  <!-- Letterbox around the stage: its top band drags the window too. -->
  <div class="drag" style:height="{top + DRAG_H * zoom}px" data-tauri-drag-region></div>
  <Stage onzoom={(z, t) => ((zoom = z), (top = t))}>
    <div class="drag" style:height="{DRAG_H}px" data-tauri-drag-region></div>
    {@render children()}
    <div class="mv-edge mv-edge--right mova-glass">
      <WindowButtons />
    </div>
    <NavDock />
  </Stage>
</div>
