<script lang="ts" module>
  export interface Pictures {
    poster?: string;
    backdrop?: string;
  }
</script>

<script lang="ts">
  // Chooses the poster and the backdrop of a movie, saga or show.
  import { onMount } from "svelte";
  import { imageUrl } from "#lib/api/images.ts";
  import type { Entry } from "#lib/api/library.ts";
  import { cacheImages, titleImages } from "#lib/api/review.ts";

  let { entry, chosen, onchoose }: { entry: Entry; chosen: Pictures; onchoose: (kind: "poster" | "backdrop", path: string) => void } = $props();

  interface Row {
    kind: "poster" | "backdrop";
    title: string;
    paths: string[];
    files: Record<string, string>;
  }
  let rows: Row[] = $state([]);
  let status = $state("Looking for pictures on TMDB…");

  onMount(async () => {
    try {
      const { posters, backdrops } = await titleImages(entry.key);
      status = posters.length + backdrops.length === 0 ? "TMDB has no pictures for this one." : "";
      rows = [
        { kind: "poster", title: "Poster", paths: posters, files: {} },
        { kind: "backdrop", title: "Backdrop", paths: backdrops, files: {} },
      ];
      for (const row of rows) {
        cacheImages(row.kind, row.paths).then(
          (files) => {
            row.files = files;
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

  const isChosen = (row: Row, path: string) => (chosen[row.kind] === undefined ? row.files[path] !== undefined && row.files[path] === entry[row.kind] : chosen[row.kind] === path);

  function onkeydown(event: KeyboardEvent & { currentTarget: HTMLElement }) {
    if (event.key !== "ArrowLeft" && event.key !== "ArrowRight") return;
    const list = [...event.currentTarget.querySelectorAll<HTMLElement>("button")];
    list[list.indexOf(document.activeElement as HTMLElement) + (event.key === "ArrowRight" ? 1 : -1)]?.focus();
    event.preventDefault();
    event.stopPropagation();
  }
</script>

{#each rows as row (row.kind)}
  {#if row.paths.length > 0}
    <h3>{row.title}</h3>
    <div class={["row", row.kind]} role="toolbar" tabindex="-1" aria-label={row.title} {onkeydown}>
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
  {/if}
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
