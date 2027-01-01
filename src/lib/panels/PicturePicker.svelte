<script lang="ts" module>
  export interface Pictures {
    poster?: string;
    backdrop?: string;
  }
</script>

<script lang="ts">
  // Chooses the poster and the backdrop of a movie, saga or show: from TMDB, or
  // any picture of the PC.
  import { onMount } from "svelte";
  import { imageUrl } from "#lib/api/images.ts";
  import type { Entry } from "#lib/api/library.ts";
  import { cacheImages, keepPicture, titleImages } from "#lib/api/review.ts";
  import Icon from "#lib/components/Icon.svelte";
  import { readPicture } from "./picture.ts";

  type Kind = "poster" | "backdrop";

  let {
    entry,
    tmdbId,
    chosen,
    onchoose,
  }: {
    entry: Entry;
    /** A new match that is not saved yet; null for "Not on TMDB". */
    tmdbId?: number | null;
    chosen: Pictures;
    onchoose: (kind: Kind, path: string) => void;
  } = $props();

  interface Row {
    kind: Kind;
    title: string;
    paths: string[];
    files: Record<string, string>;
  }
  let rows: Row[] = $state([
    { kind: "poster", title: "Poster", paths: [], files: {} },
    { kind: "backdrop", title: "Backdrop", paths: [], files: {} },
  ]);
  let input: HTMLInputElement;
  let adding: Row | undefined;
  let status = $state("Looking for pictures on TMDB…");

  onMount(async () => {
    try {
      const { posters, backdrops } = tmdbId === null ? { posters: [], backdrops: [] } : await titleImages(entry.key, tmdbId);
      status = posters.length + backdrops.length === 0 ? "TMDB has no pictures for this one. You can use your own." : "";
      for (const row of rows) {
        const paths = row.kind === "poster" ? posters : backdrops;
        // One of the owner's own may have come first.
        row.paths = [...row.paths, ...paths];
        cacheImages(row.kind, paths).then(
          (files) => {
            Object.assign(row.files, files);
          },
          (error) => {
            status = String(error);
          },
        );
      }
    } catch (error) {
      status = String(error);
    }
  });

  function add(row: Row) {
    adding = row;
    // Or the same file twice would not count as a change.
    input.value = "";
    input.click();
  }

  async function onpicked() {
    const file = input.files?.[0];
    const row = adding;
    if (!file || !row) return;
    status = "Reading the picture…";
    try {
      const path = await keepPicture(row.kind, await readPicture(file, row.kind));
      Object.assign(row.files, await cacheImages(row.kind, [path]));
      row.paths = [path, ...row.paths];
      onchoose(row.kind, path);
      status = "";
    } catch (error) {
      status = String(error instanceof Error ? error.message : error);
    }
  }

  const isChosen = (row: Row, path: string) => (chosen[row.kind] === undefined ? row.files[path] !== undefined && row.files[path] === entry[row.kind] : chosen[row.kind] === path);

  function onkeydown(event: KeyboardEvent & { currentTarget: HTMLElement }) {
    if (event.key !== "ArrowLeft" && event.key !== "ArrowRight") return;
    const list = [...event.currentTarget.querySelectorAll<HTMLElement>("button")];
    list[list.indexOf(document.activeElement as HTMLElement) + (event.key === "ArrowRight" ? 1 : -1)]?.focus();
    event.preventDefault();
    event.stopPropagation();
  }
</script>

<input bind:this={input} type="file" accept="image/*" hidden onchange={onpicked} />
{#each rows as row (row.kind)}
  <h3>{row.title}</h3>
  <div class={["row", row.kind]} role="toolbar" tabindex="-1" aria-label={row.title} {onkeydown}>
    <button class="add" tabindex={row.paths.length === 0 ? 0 : -1} aria-label="{row.title} from this PC" onclick={() => add(row)}>
      <Icon name="plus" size={30} />
      <span>From this PC</span>
    </button>
    {#each row.paths as path, i (path)}
      <button
        class={{ chosen: isChosen(row, path) }}
        tabindex={i === Math.max(0, row.paths.findIndex((p) => isChosen(row, p))) ? 0 : -1}
        aria-label="{row.title} {i + 1}"
        aria-pressed={isChosen(row, path)}
        onclick={() => onchoose(row.kind, path)}
      >
        {#if row.files[path]}<img src={imageUrl(row.files[path])} alt="" draggable="false" />{/if}
      </button>
    {/each}
  </div>
{/each}
{#if status}<p role="status">{status}</p>{/if}

<style>
  h3 {
    margin: 0 0 2px 6px;
    font-family: var(--font-ui);
    font-size: 14px;
    line-height: 18px;
    font-weight: 800;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--accent-hi);
  }
  .row {
    display: flex;
    gap: 16px;
    margin: 0 -40px 6px;
    padding: 12px 40px 16px;
    overflow-x: auto;
    scrollbar-width: none;
    outline: none;
  }
  button {
    flex: none;
    width: 136px;
    height: 204px;
    padding: 0;
    border: 0;
    border-radius: 18px;
    overflow: hidden;
    background: var(--solid-3);
    box-shadow: var(--shadow-1);
    cursor: pointer;
    outline: none;
    scroll-margin: 0 60px;
    transition: box-shadow 200ms var(--ease-out);
  }
  .add {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 10px;
    border: 2px dashed rgba(185, 155, 255, 0.7);
    background: rgba(185, 155, 255, 0.1);
    color: var(--text);
    font-family: var(--font-ui);
    font-size: 15px;
    line-height: 20px;
    font-weight: 800;
  }
  .backdrop button {
    width: 320px;
    height: 180px;
  }
  img {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  button:hover {
    box-shadow: 0 0 0 3px rgba(185, 155, 255, 0.55);
  }
  .chosen {
    box-shadow:
      0 0 0 3px var(--solid),
      0 0 0 6px var(--lime);
  }
  button:focus-visible {
    box-shadow:
      0 0 0 4px #c9b2ff,
      0 0 0 7px rgba(185, 155, 255, 0.35),
      0 0 30px rgba(150, 110, 255, 0.6);
  }
  .chosen:focus-visible {
    box-shadow:
      0 0 0 3px var(--lime),
      0 0 0 7px #c9b2ff,
      0 0 30px rgba(150, 110, 255, 0.6);
  }
  p {
    margin: 6px;
    font-size: 18px;
    line-height: 26px;
    font-weight: 600;
    color: var(--text-muted);
  }
</style>
