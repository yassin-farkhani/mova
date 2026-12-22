<script lang="ts">
  // Edits a movie or a saga. Nothing is saved until Save, and only in Mova's
  // own database (design/mockups/show-edit.html).
  import { onMount } from "svelte";
  import type { MovieEntry } from "#lib/api/library.ts";
  import { saveEdits, type Field } from "#lib/api/review.ts";
  import Icon from "#lib/components/Icon.svelte";
  import { stepFocus } from "#lib/nav/layers.svelte.ts";
  import EditField from "./EditField.svelte";
  import { toEdits, viewField, type Draft, type Draftable } from "./edits.ts";
  import Overlay from "./Overlay.svelte";

  let { entry, onclose }: { entry: MovieEntry; onclose: () => void } = $props();

  const kind = $derived(entry.kind);
  let drafts: Partial<Record<Field, Draft>> = $state({});
  let busy = $state(false);
  let error = $state("");
  let body: HTMLDivElement;

  const fields: Draftable[] = $derived([
    { key: entry.key, field: "name", sourced: entry.title, draft: drafts.name },
    // A saga has no year of its own: it starts with its first movie.
    ...(entry.kind === "movie" ? [{ key: entry.key, field: "year" as const, sourced: entry.year, draft: drafts.year }] : []),
    { key: entry.key, field: "overview", sourced: entry.overview, draft: drafts.overview },
  ]);
  const edits = $derived(toEdits(fields));
  const canReset = $derived(fields.some((f) => viewField(f.sourced, f.draft).source === "edited"));

  // The first field itself, not its Reset.
  onMount(() => body.querySelector<HTMLElement>(".mova-btn:not(.mova-btn--quiet)")?.focus());

  const draft = (field: Field) => (value: Draft) => {
    drafts[field] = value;
    error = "";
  };

  function resetAll() {
    for (const { field } of fields) drafts[field] = null;
  }

  async function save() {
    if (busy) return;
    busy = true;
    error = "";
    try {
      if (edits.length > 0) await saveEdits(entry.key, edits);
      onclose();
    } catch (reason) {
      error = String(reason);
    } finally {
      busy = false;
    }
  }

  /** Ctrl+S from an input: its text becomes a draft on this same key press. */
  const saveSoon = () => void setTimeout(save);

  function onkey(event: KeyboardEvent): boolean {
    if (event.ctrlKey && event.key.toLowerCase() === "s") {
      saveSoon();
      return true;
    }
    if (event.key !== "ArrowDown" && event.key !== "ArrowUp") return false;
    stepFocus(body, event.key === "ArrowDown" ? 1 : -1);
    return true;
  }

  const hints = () => ({
    left: [
      { key: "Esc", text: "Cancel", run: onclose },
      { key: "Enter", text: "Change", run: () => document.activeElement instanceof HTMLButtonElement && document.activeElement.click() },
    ],
    right: [
      { key: "Ctrl S", text: "Save", run: saveSoon },
      { key: "Tab", text: "Next field", run: () => stepFocus(body, 1) },
    ],
  });
</script>

<Overlay {hints} {onkey} {onclose}>
  <div class="mv-edit" role="dialog" aria-modal="true" aria-label="Edit {kind}">
    <header class="mv-panel__head">
      <img class="mova-gicon big" src="/brand/icons/edit-metadata.png" width="112" height="112" alt="" draggable="false" />
      <div class="titles">
        <div class="mv-panel__kicker">Edit {kind}</div>
        <h2 class="mv-panel__title">{viewField(entry.title, drafts.name).text}</h2>
      </div>
      <div class="mv-edit__note">
        <img class="mova-gicon" src="/brand/icons/details.png" width="44" height="44" alt="" draggable="false" />
        <span>Changes stay inside Mova. Your files and folders are never renamed, moved or touched.</span>
      </div>
    </header>
    <div bind:this={body}>
      <div class="mv-edit__body">
        <div class="mv-col">
          <h3>{kind}</h3>
          <EditField label="Name in Mova" action="Rename" sourced={entry.title} disk={entry.folderName} draft={drafts.name} ondraft={draft("name")} />
          {#if kind === "movie"}
            <EditField label="Year" kind="year" empty="Unknown" sourced={entry.year} draft={drafts.year} ondraft={draft("year")} />
          {/if}
        </div>
        <div class="mv-col">
          <h3>About</h3>
          <EditField label="Overview" kind="long" sourced={entry.overview} draft={drafts.overview} ondraft={draft("overview")} />
        </div>
      </div>
      <div class="mv-edit__foot">
        <button class="mova-btn mova-btn--quiet mova-ring" disabled={!canReset} onclick={resetAll}><Icon name="refresh" />Reset to folder and TMDB</button>
        <p role="alert">{error}</p>
        <button class="mova-btn mova-ring" onclick={onclose}>Cancel</button>
        <button class="mova-btn mova-btn--primary mova-ring" disabled={busy} onclick={save}><Icon name="check" />Save</button>
      </div>
    </div>
  </div>
</Overlay>

<style>
  .mv-edit {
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
  /* Long names stop before the note. */
  .titles {
    max-width: 740px;
  }
  .mv-panel__title {
    padding-right: 10px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .mv-edit__foot p {
    flex: 1;
    margin: 0;
    text-align: right;
    font-size: 16px;
    font-weight: 700;
    color: var(--danger);
  }
</style>
