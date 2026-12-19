<script lang="ts">
  // Minimize, maximize and close for the frameless window. Mouse-only: they
  // never take the selection (design/components/TopBar.md).
  import { onMount } from "svelte";
  import { close, isMaximized, minimize, onMaximizedChange, toggleMaximize } from "#lib/api/window.ts";

  let maximized = $state(false);

  onMount(() => {
    void isMaximized().then((m) => (maximized = m));
    const unlisten = onMaximizedChange((m) => (maximized = m));
    return () => void unlisten.then((f) => f());
  });
</script>

<span class="mv-winbtns">
  <button class="mova-winbtn" tabindex="-1" aria-label="Minimize" onclick={() => void minimize()}>
    <svg class="mova-icon" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M6 12h12" /></svg>
  </button>
  <button class="mova-winbtn" tabindex="-1" aria-label={maximized ? "Restore" : "Maximize"} onclick={() => void toggleMaximize()}>
    <svg class="mova-icon" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
      {#if maximized}
        <rect x="5" y="9" width="10" height="10" rx="2.5" /><path d="M9 6.5V6a1 1 0 0 1 1-1h7a2 2 0 0 1 2 2v7a1 1 0 0 1-1 1h-.5" />
      {:else}
        <rect x="6" y="6" width="12" height="12" rx="3" />
      {/if}
    </svg>
  </button>
  <button class="mova-winbtn mova-winbtn--close" tabindex="-1" aria-label="Close" onclick={() => void close()}>
    <svg class="mova-icon" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M6.5 6.5l11 11M17.5 6.5l-11 11" /></svg>
  </button>
</span>
