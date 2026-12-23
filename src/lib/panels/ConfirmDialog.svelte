<script lang="ts">
  // A question with buttons. The safe choice comes first and starts selected
  // (design/components/Dialog.md).
  import { onMount } from "svelte";
  import { stepFocus } from "#lib/nav/layers.svelte.ts";
  import Dialog from "./Dialog.svelte";

  let {
    title,
    text,
    safe,
    choices,
    onclose,
  }: {
    title: string;
    text?: string;
    /** What leaving everything as it is is called: "Stay". */
    safe: string;
    /** The last one is the main one. */
    choices: { text: string; run: () => void }[];
    onclose: () => void;
  } = $props();

  let actions: HTMLDivElement;
  onMount(() => actions.querySelector("button")?.focus());

  function onkey(event: KeyboardEvent): boolean {
    if (event.key !== "ArrowLeft" && event.key !== "ArrowRight") return false;
    stepFocus(actions, event.key === "ArrowLeft" ? -1 : 1);
    return true;
  }

  const hints = () => ({
    left: [{ key: "Esc", text: safe, run: onclose }],
    right: [{ key: "Enter", text: "Select", run: () => (document.activeElement as HTMLElement | null)?.click() }],
  });
</script>

<Dialog {title} {hints} {onkey} {onclose}>
  {#if text}<p class="mova-dialog__body">{text}</p>{/if}
  <div class="mova-dialog__actions" bind:this={actions}>
    <button class="mova-btn mova-btn--lg mova-ring" onclick={onclose}>{safe}</button>
    {#each choices as choice, i (choice.text)}
      <button class={["mova-btn", "mova-btn--lg", "mova-ring", { "mova-btn--primary": i === choices.length - 1 }]} onclick={choice.run}>{choice.text}</button>
    {/each}
  </div>
</Dialog>
