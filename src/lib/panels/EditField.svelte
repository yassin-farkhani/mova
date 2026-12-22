<script lang="ts">
  // One field of the edit panel: its value, where it comes from, and a button
  // that turns it into an input.
  import { tick } from "svelte";
  import type { Source, Sourced } from "#lib/api/library.ts";
  import { viewField, type Draft } from "./edits.ts";

  let {
    label,
    sourced,
    draft,
    action = "Change",
    disk,
    empty = "Nothing yet",
    kind = "text",
    onopen,
    ondraft,
  }: {
    label: string;
    sourced: Sourced<string | number | null>;
    draft: Draft;
    action?: string;
    /** The name on disk, which no edit changes. */
    disk?: string;
    empty?: string;
    /** "brief" is a long text in a short row. */
    kind?: "text" | "year" | "number" | "long" | "brief";
    /** Edits it somewhere else instead of here. */
    onopen?: () => void;
    ondraft: (draft: Draft) => void;
  } = $props();

  const ORIGIN: Record<Source, string> = { folder: "From the folder", tmdb: "From TMDB", edited: "Edited in Mova" };
  const SAYS: Record<Source, string> = { folder: "The folder says", tmdb: "TMDB says", edited: "" };

  const isLong = $derived(kind === "long" || kind === "brief");
  const view = $derived(viewField(sourced, draft));
  let typing = $state(false);
  let focused = $state(false);
  let button: HTMLButtonElement | undefined = $state();
  let input: HTMLInputElement | HTMLTextAreaElement | undefined = $state();

  async function edit() {
    typing = true;
    await tick();
    input?.focus();
    input?.select();
  }

  async function finish(keep: boolean, refocus = true) {
    if (!typing) return;
    if (keep && input && input.value !== view.text) ondraft(input.value);
    typing = false;
    await tick();
    if (refocus) button?.focus();
  }

  function onkeydown(event: KeyboardEvent) {
    if (event.key === "Escape" || (event.key === "Enter" && !(isLong && event.shiftKey))) {
      // Only ends the typing: the panel would close, or the button would be pressed again.
      event.preventDefault();
      event.stopPropagation();
      void finish(event.key === "Enter");
    } else if (event.ctrlKey && event.key.toLowerCase() === "s") {
      // Ctrl+S saves the panel with what has just been typed.
      void finish(true);
    }
  }

  const onblur = () => void finish(true, false);
</script>

<div class={["mv-field", { "is-selected": focused, long: kind === "long" }]} onfocusin={() => (focused = true)} onfocusout={() => (focused = false)}>
  <div class="mv-field__text">
    <span class="mv-field__label">{label}{#if view.source === "edited"}<span class="mv-edited">Edited</span>{/if}</span>
    {#if typing && isLong}
      <textarea bind:this={input} class="mova-well" aria-label={label} rows={kind === "brief" ? 3 : 14} value={view.text} {onkeydown} {onblur}></textarea>
    {:else if typing}
      <input
        bind:this={input}
        class="mova-well"
        aria-label={label}
        inputmode={kind === "text" ? undefined : "numeric"}
        maxlength={kind === "text" ? undefined : 4}
        value={view.text}
        {onkeydown}
        {onblur}
      />
    {:else}
      <span class={["mv-field__value", { nothing: !view.text }]}>{view.text || empty}</span>
    {/if}
    <span class="mv-field__from">
      {#if disk}
        On disk: <b>{disk}</b>
      {:else if view.original?.text && !isLong}
        {SAYS[view.original.source]} <b>{view.original.text}</b>
      {:else if view.text}
        {ORIGIN[view.source]}
      {:else}
        {kind === "number" ? "Not in the file name" : "TMDB has none"}
      {/if}
    </span>
  </div>
  <div class="buttons">
    {#if view.source === "edited"}
      <button class="mova-btn mova-btn--quiet mova-ring" onclick={() => ondraft(null)}>Reset</button>
    {/if}
    <button bind:this={button} class="mova-btn mova-ring" disabled={typing} onclick={onopen ?? edit}>{action}</button>
  </div>
</div>

<style>
  .mv-field {
    transition:
      border-color var(--duration-fast) var(--ease-out),
      box-shadow var(--duration-fast) var(--ease-out);
  }
  .buttons {
    display: flex;
    gap: 4px;
  }
  .nothing {
    color: var(--text-muted);
    font-weight: 600;
  }
  input,
  textarea {
    width: 100%;
    margin: 2px 0;
    padding: 6px 12px;
    border-radius: 12px;
    outline: none;
    color: var(--text);
    font-family: var(--font-ui);
    font-size: 20px;
    line-height: 26px;
    font-weight: 700;
    user-select: text;
  }
  textarea {
    resize: none;
    font-size: 17px;
    font-weight: 500;
  }
  .long {
    align-items: flex-start;
    padding: 18px 20px;
  }
  .long .mv-field__value {
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 14;
    line-clamp: 14;
    white-space: normal;
    font-size: 17px;
    line-height: 26px;
    font-weight: 500;
  }
</style>
