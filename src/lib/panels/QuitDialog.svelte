<script lang="ts">
  // The safe choice comes first and starts selected (design/components/Dialog.md).
  import { onMount } from "svelte";
  import { close } from "#lib/api/window.ts";
  import { stepFocus } from "#lib/nav/layers.svelte.ts";
  import { stay } from "#lib/nav/quit.svelte.ts";
  import Dialog from "./Dialog.svelte";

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

<Dialog title="Quit Mova?" {hints} {onkey} onclose={stay}>
  <div class="mova-dialog__actions" bind:this={actions}>
    <button class="mova-btn mova-btn--lg mova-ring" onclick={stay}>Stay</button>
    <button class="mova-btn mova-btn--lg mova-btn--primary mova-ring" onclick={() => void close()}>Quit</button>
  </div>
</Dialog>
