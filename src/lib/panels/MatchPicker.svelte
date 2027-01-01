<script lang="ts">
  // Finds a movie, a show or a saga on TMDB: a search and its results as tiles. Used by
  // the edit panel and by Review matches.
  import { onMount } from "svelte";
  import { imageUrl } from "#lib/api/images.ts";
  import { cacheImages, searchTmdb, type Candidate } from "#lib/api/review.ts";
  import Icon from "#lib/components/Icon.svelte";

  let {
    itemKey,
    query,
    candidates,
    selected = $bindable(),
    onuse,
  }: {
    /** Tells movies, shows and sagas apart. */
    itemKey: string;
    query: string;
    /** What Mova found by itself; without it, the search starts at once. */
    candidates?: readonly Candidate[];
    selected?: Candidate;
    /** Enter or a double click on a result. */
    onuse: (candidate: Candidate) => void;
  } = $props();

  const TYPING_MS = 400;
  /** Posters of the first tiles come first; the rest are off the edge. */
  const FIRST = 4;
  /** "Dune 2021", "Dune (2021)". */
  const WITH_YEAR = /^(.+?)[\s.]+\(?((?:19|20)\d\d)\)?$/;

  // The picker is made anew for each item, so its first values are all it needs.
  // svelte-ignore state_referenced_locally
  let text = $state(query);
  // svelte-ignore state_referenced_locally
  let found: readonly Candidate[] = $state.raw(candidates ?? []);
  let posters: Record<string, string> = $state({});
  let status = $state("");
  let row: HTMLDivElement;
  let input: HTMLInputElement;
  let timer: ReturnType<typeof setTimeout> | undefined;
  let latest = 0;

  async function loadPosters(list: readonly Candidate[]) {
    const paths = list.flatMap((c) => (c.posterPath && !(c.posterPath in posters) ? c.posterPath : []));
    try {
      for (const part of [paths.slice(0, FIRST), paths.slice(FIRST)]) {
        if (part.length > 0) Object.assign(posters, await cacheImages("poster", part));
      }
    } catch {
      // The names are enough to choose if the pictures do not come.
    }
  }

  function show(list: readonly Candidate[]) {
    found = list;
    selected = list[0];
    void loadPosters(list);
  }

  async function search() {
    const mine = ++latest;
    const words = text.trim();
    if (!words) return;
    status = "Searching TMDB…";
    try {
      let list = await searchTmdb(itemKey, words);
      const [, name, year] = WITH_YEAR.exec(words) ?? [];
      if (list.length === 0 && name) list = await searchTmdb(itemKey, name, Number(year));
      if (mine !== latest) return;
      show(list);
      status = list.length === 0 ? "Nothing on TMDB with that name. Try another one, or fewer words." : "";
    } catch (error) {
      if (mine === latest) status = String(error);
    }
  }

  function oninput() {
    clearTimeout(timer);
    timer = setTimeout(search, TYPING_MS);
  }

  onMount(() => {
    if (candidates?.length) show(candidates);
    else void search();
    return () => {
      clearTimeout(timer);
      latest++;
    };
  });

  const tiles = () => [...row.querySelectorAll<HTMLElement>("button")];
  /** The chosen result, or the search while there is none. */
  export const focus = () => (tiles()[Math.max(0, found.findIndex((c) => c === selected))] ?? input).focus();

  function onkeydown(event: KeyboardEvent) {
    if (event.key !== "ArrowLeft" && event.key !== "ArrowRight") return;
    const list = tiles();
    list[list.indexOf(document.activeElement as HTMLElement) + (event.key === "ArrowRight" ? 1 : -1)]?.focus();
    event.preventDefault();
    event.stopPropagation();
  }

  function onsearchkey(event: KeyboardEvent) {
    if (event.key !== "Enter") return;
    event.preventDefault();
    event.stopPropagation();
    clearTimeout(timer);
    void search().then(focus);
  }
</script>

<label class="mova-search mova-ring">
  <Icon name="search" size={24} />
  <input bind:this={input} bind:value={text} aria-label="Search TMDB" spellcheck="false" {oninput} onkeydown={onsearchkey} />
  <span class="mova-chip mova-chip--accent">TMDB</span>
</label>
<div class="results" role="toolbar" tabindex="-1" aria-label="Results" bind:this={row} {onkeydown}>
  {#each found as candidate (candidate.tmdbId)}
    {const poster = $derived(candidate.posterPath ? posters[candidate.posterPath] : undefined)}
    <button
      class={["rv-cand", { "is-selected": candidate === selected }]}
      tabindex={candidate === selected ? 0 : -1}
      aria-pressed={candidate === selected}
      onfocus={() => (selected = candidate)}
      onclick={(event) => {
        // Enter, or a second click.
        if (event.detail !== 1) onuse(candidate);
      }}
    >
      <span class="art">
        {#if poster}<img src={imageUrl(poster)} alt="" draggable="false" />{:else}<span class="blank"><Icon name="film" size={40} /><b>{candidate.title}</b></span>{/if}
      </span>
      <span class="name">{candidate.title} {#if candidate.year}<i>({candidate.year})</i>{/if}</span>
      <span class="about">{candidate.overview ?? "No overview on TMDB."}</span>
    </button>
  {/each}
</div>
<p class="status" role="status">{status}</p>

<style>
  .mova-search {
    width: 100%;
  }
  .results {
    display: flex;
    align-items: flex-start;
    gap: 26px;
    margin: 8px -30px 0;
    padding: 16px 30px 0;
    overflow-x: auto;
    scrollbar-width: none;
    outline: none;
  }
  button {
    flex: none;
    padding: 0;
    border: 0;
    background: none;
    color: var(--text);
    text-align: left;
    font-family: var(--font-ui);
    cursor: pointer;
    outline: none;
    scroll-margin: 0 40px;
  }
  .art {
    position: relative;
    display: block;
    height: 300px;
    border-radius: 24px;
    overflow: hidden;
    background: var(--solid-3);
    box-shadow: var(--shadow-2);
    transition:
      transform 300ms var(--ease-spring),
      box-shadow 300ms var(--ease-out);
  }
  .art img {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: cover;
    object-position: 50% 30%;
  }
  button:hover .art {
    box-shadow:
      var(--shadow-2),
      0 0 0 3px rgba(185, 155, 255, 0.55);
  }
  .is-selected .art {
    transform: scale(1.03);
    box-shadow:
      0 0 0 5px rgba(201, 178, 255, 0.75),
      0 0 26px rgba(150, 110, 255, 0.4);
  }
  button:focus-visible .art {
    box-shadow:
      0 0 0 5px #c9b2ff,
      0 0 0 8px rgba(185, 155, 255, 0.35),
      0 0 34px rgba(150, 110, 255, 0.6);
  }
  .blank {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 12px;
    height: 100%;
    padding: 16px;
    text-align: center;
    color: var(--text-muted);
    background: linear-gradient(180deg, var(--solid-3), var(--solid));
  }
  .blank b {
    font-family: var(--font-display);
    font-size: 22px;
    line-height: 26px;
    font-weight: 800;
    font-style: italic;
    color: var(--text);
  }
  .name {
    display: block;
    margin: 18px 4px 4px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 20px;
    line-height: 24px;
    font-weight: 800;
  }
  .name i {
    font-style: normal;
    font-weight: 700;
    color: var(--text-muted);
  }
  .about {
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 3;
    line-clamp: 3;
    overflow: hidden;
    margin: 0 4px;
    font-size: 15px;
    line-height: 21px;
    font-weight: 500;
    color: var(--text-muted);
  }
  .status {
    margin: 14px 4px 0;
    font-size: 17px;
    line-height: 24px;
    font-weight: 600;
    color: var(--text-muted);
  }
  .status:empty {
    display: none;
  }
</style>
