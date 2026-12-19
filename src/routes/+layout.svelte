<script lang="ts">
  import "@fontsource-variable/exo-2";
  import "@fontsource-variable/exo-2/wght-italic.css";
  import "#lib/styles/tokens.css";
  import "#lib/styles/components.css";
  import "#lib/styles/screens.css";
  import "#lib/styles/app.css";

  import { onMount, type Snippet } from "svelte";
  import { goto } from "$app/navigation";
  import { page } from "$app/state";
  import { showWindow } from "#lib/api/window.ts";
  import { stepSection } from "#lib/nav/sections.ts";
  import World from "#lib/components/World.svelte";
  import WindowButtons from "#lib/components/WindowButtons.svelte";
  import NavDock from "#lib/components/NavDock.svelte";

  let { children }: { children: Snippet } = $props();

  const STAGE_W = 1920;
  const STAGE_H = 1080;
  /** Height of the top band that drags the window, in stage pixels. */
  const DRAG_H = 140;

  let width = $state(STAGE_W);
  let height = $state(STAGE_H);
  const zoom = $derived(Math.min(width / STAGE_W, height / STAGE_H));
  const top = $derived((height - STAGE_H * zoom) / 2);

  // The window starts hidden (tauri.conf.json) so it never shows a blank frame:
  // reveal it once the first frame with content has been painted.
  onMount(() => {
    requestAnimationFrame(() => requestAnimationFrame(() => void showWindow()));
  });

  function onKeydown(event: KeyboardEvent) {
    if (event.ctrlKey && event.key === "Tab") {
      event.preventDefault();
      void goto(stepSection(page.url.pathname, event.shiftKey ? -1 : 1).path);
    }
  }
</script>

<svelte:window bind:innerWidth={width} bind:innerHeight={height} onkeydown={onKeydown} />

<div class="mova-root app">
  <World />
  <!-- Letterbox around the stage: its top band drags the window too. -->
  <div class="drag" style:height="{top + DRAG_H * zoom}px" data-tauri-drag-region></div>
  <div class="app__frame">
    <div class="stage" style:zoom>
      <div class="drag" style:height="{DRAG_H}px" data-tauri-drag-region></div>
      {@render children()}
      <div class="mv-edge mv-edge--right mova-glass">
        <WindowButtons />
      </div>
      <NavDock />
    </div>
  </div>
</div>
