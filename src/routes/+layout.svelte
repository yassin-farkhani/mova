<script lang="ts">
  import { onMount, type Snippet } from "svelte";
  import { showWindow } from "#lib/api/window.ts";

  let { children }: { children: Snippet } = $props();

  // The window starts hidden (tauri.conf.json) so it never shows a blank frame:
  // reveal it once the first frame with content has been painted.
  onMount(() => {
    requestAnimationFrame(() => requestAnimationFrame(() => void showWindow()));
  });
</script>

{@render children()}

<style>
  :global(html),
  :global(body) {
    margin: 0;
    height: 100%;
    background: #141219;
  }
</style>
