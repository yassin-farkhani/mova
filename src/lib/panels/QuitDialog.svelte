<script lang="ts">
  // The safe choice comes first and starts selected (design/components/Dialog.md).
  import { onMount } from "svelte";
  import { close } from "#lib/api/window.ts";
  import { stepFocus } from "#lib/nav/layers.svelte.ts";
  import { stay } from "#lib/nav/quit.svelte.ts";
  import Overlay from "./Overlay.svelte";

  let actions: HTMLDivElement;
  onMount(() => actions.querySelector("button")?.focus());

  function onkey(event: KeyboardEvent): boolean {
    if (event.key !== "ArrowLeft" && event.key !== "ArrowRight") return false;
    stepFocus(actions, event.key === "ArrowLeft" ? -1 : 1);
    return true;
  }

  const hints = () => ({
    left: [{ key: "Esc", text: "Stay", run: stay }],
    right: [{ key: "Enter", text: "Select", run: () => (document.activeElement as HTMLElement | null)?.click() }],
  });
</script>

<Overlay {hints} {onkey} onclose={stay}>
  <div class="mova-dialog" role="dialog" aria-modal="true" aria-labelledby="quit">
    <h2 class="mova-dialog__title" id="quit">Quit Mova?</h2>
    <div class="mova-dialog__actions" bind:this={actions}>
      <button class="mova-btn mova-btn--lg mova-ring" onclick={stay}>Stay</button>
      <button class="mova-btn mova-btn--lg mova-btn--primary mova-ring" onclick={() => void close()}>Quit</button>
    </div>
  </div>
</Overlay>

<style>
  .mova-dialog {
    position: absolute;
    left: 50%;
    top: 50%;
    z-index: 8;
    padding: 36px 40px;
    background: linear-gradient(180deg, rgba(255, 255, 255, 0.07) 0%, rgba(255, 255, 255, 0) 30%), rgba(26, 23, 33, 0.95);
    translate: -50% -56%;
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
</style>
