<script lang="ts">
  import "@fontsource-variable/exo-2";
  import "@fontsource-variable/exo-2/wght-italic.css";
  import "#lib/styles/tokens.css";
  import "#lib/styles/components.css";
  import "#lib/styles/screens.css";
  import "#lib/styles/motion.css";
  import "#lib/styles/app.css";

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
