<script lang="ts">
  // What the owner has edited, with a way back for each movie, saga and show.
  import { onMount, tick } from "svelte";
  import { listEdits, resetEntry, type EditedEntry } from "#lib/api/review.ts";
  import { library } from "#lib/library/library.svelte.ts";
  import { stepFocus } from "#lib/nav/layers.svelte.ts";
  import { notify } from "#lib/nav/notice.svelte.ts";
  import Dialog from "#lib/panels/Dialog.svelte";
  import { describeEdits } from "./words.ts";

  let { onclose }: { onclose: () => void } = $props();

  let list: HTMLUListElement | undefined = $state();
  let edits: EditedEntry[] = $state.raw([]);
  /** Asked twice: what was typed does not come back. */
  let asking: string | undefined = $state();

  const names = $derived(new Map([...library.all.movies, ...library.all.shows].map((entry) => [entry.key, entry.title.value])));

  onMount(async () => {
    try {
      edits = await listEdits();
      await tick();
      list?.querySelector("button")?.focus();
    } catch (error) {
      notify(error);
    }
  });

  async function reset(key: string) {
    if (asking !== key) {
      asking = key;
      return;
    }
    asking = undefined;
    try {
      await resetEntry(key);
      const at = edits.findIndex((entry) => entry.key === key);
      edits = edits.filter((entry) => entry.key !== key);
      if (edits.length === 0) return onclose();
      await tick();
      list?.querySelectorAll("button")[Math.min(at, edits.length - 1)]?.focus();
    } catch (error) {
      notify(error);
    }
  }

  function onkey(event: KeyboardEvent): boolean {
    if (!event.key.startsWith("Arrow") || !list) return false;
    if (event.key === "ArrowUp" || event.key === "ArrowDown") stepFocus(list, event.key === "ArrowUp" ? -1 : 1);
    return true;
  }

  const hints = () => ({
    left: [{ key: "Esc", text: "Close", run: onclose }],
    right: [{ key: "Enter", text: "Reset", run: () => (document.activeElement as HTMLElement | null)?.click() }],
  });
</script>

<Dialog title="Edits made in Mova" width={900} {hints} {onkey} {onclose}>
  <p class="mova-dialog__body">Resetting goes back to what your folders and TMDB say.</p>
  <ul bind:this={list}>
    {#each edits as entry (entry.key)}
      <li>
        <span class="mova-row__text">
          <!-- A folder that is away keeps its edits, under its own name. -->
          <span class="mova-row__title">{names.get(entry.key) ?? entry.key.split("/")[1]}</span>
          <span class="mova-row__desc">{describeEdits(entry)}{names.has(entry.key) ? "" : " · its folder is not there now"}</span>
        </span>
        <button
          class={["mova-btn mova-ring", { "mova-btn--primary": asking === entry.key }]}
          onblur={() => asking === entry.key && (asking = undefined)}
          onclick={() => void reset(entry.key)}>{asking === entry.key ? "Lose these edits?" : "Reset"}</button
        >
      </li>
    {/each}
  </ul>
</Dialog>

<style>
  ul {
    display: flex;
    flex-direction: column;
    gap: 8px;
    max-height: 500px;
    /* Room for the glow of the selected button. */
    margin: -10px -30px;
    padding: 16px 30px;
    list-style: none;
    overflow-y: auto;
    scrollbar-width: none;
  }
  li {
    display: flex;
    align-items: center;
    gap: 16px;
    padding: 10px 0;
    border-bottom: 1px solid var(--line);
  }
  li:last-child {
    border: 0;
  }
  .mova-row__text {
    min-width: 0;
  }
  button {
    height: 44px;
    padding: 0 20px;
    font-size: 16px;
    outline: none;
  }
</style>
