<script lang="ts" module>
  import type { SearchHit as Hit } from "#lib/api/library.ts";

  /** The last search, kept to come back to from a result. */
  const last: { text: string; hits: Hit[]; opened?: string } = { text: "", hits: [] };
</script>

<script lang="ts">
  // The whole library by name and by what the overviews say
  // (design/mockups/search.html).
  import { onMount, tick } from "svelte";
  import { goto } from "$app/navigation";
  import { imageUrl } from "#lib/api/images.ts";
  import { searchLibrary, type Span } from "#lib/api/library.ts";
  import Icon from "#lib/components/Icon.svelte";
  import { episodeCode, episodeLength, formatLength, plural, showMeta } from "#lib/library/describe.ts";
  import { library } from "#lib/library/library.svelte.ts";
  import { showsPages } from "#lib/library/places.svelte.ts";
  import { groupHits, moveInResults } from "#lib/library/search.ts";
  import { openLayer } from "#lib/nav/layers.svelte.ts";
  import { notify } from "#lib/nav/notice.svelte.ts";
  import EmptyShelf from "#lib/shelf/EmptyShelf.svelte";

  let text = $state(last.text);
  let hits: Hit[] = $state.raw(last.hits);
  /** What `hits` answers, so "nothing found" never shows before the answer. */
  let answered = $state(last.text);
  let selected = $state(0);
  let input: HTMLInputElement;
  let typing = $state(false);
  let results: HTMLDivElement | undefined = $state();

  const found = $derived(groupHits(library.all, hits));
  const tiles = $derived([
    ...found.shows.map(({ hit, show }) => ({ hit, title: show.title.value, meta: showMeta(show), poster: show.poster, saga: false })),
    ...found.movies.map(({ hit, movie }) => ({
      hit,
      title: movie.title.value,
      meta: movie.kind === "saga" ? plural(movie.movies.length, "movie") : (movie.year.value?.toString() ?? ""),
      poster: movie.poster,
      saga: movie.kind === "saga",
    })),
  ]);
  const total = $derived(tiles.length + found.episodes.length);
  const at = $derived(Math.min(selected, Math.max(0, total - 1)));

  let asked = 0;
  async function search() {
    const query = text;
    const turn = ++asked;
    try {
      const answer = query.trim() ? await searchLibrary(query) : [];
      // A slower, older answer must not replace a newer one.
      if (turn !== asked) return;
      hits = answer;
      answered = query;
      selected = 0;
      last.text = query;
      last.hits = answer;
    } catch (error) {
      notify(error);
    }
  }
  function clear() {
    text = "";
    void search();
    input.focus();
  }

  const resultAt = (index: number) => results?.querySelectorAll<HTMLElement>(".result")[index];
  async function choose(index: number) {
    if (index === -1) {
      selected = 0;
      input.focus();
      return;
    }
    selected = index;
    await tick();
    resultAt(index)?.focus({ preventScroll: true });
    resultAt(index)?.scrollIntoView({ block: "nearest", inline: "nearest", behavior: "smooth" });
  }

  function open(index: number) {
    const tile = tiles[index];
    const episode = found.episodes[index - tiles.length];
    if (tile) {
      last.opened = tile.hit.key;
      void goto(`/${tile.hit.kind === "show" ? "shows" : "movies"}/${encodeURIComponent(tile.hit.key)}`);
    } else if (episode) {
      last.opened = episode.hit.key;
      showsPages.set(episode.show.key, { tab: String(episode.season.number ?? episode.season.keys[0]), episode: episode.episode.key });
      void goto(`/shows/${encodeURIComponent(episode.show.key)}`);
    }
  }
  // A click selects, a click on the selected one opens; Enter opens at once.
  const onclick = (event: MouseEvent, index: number) => (event.detail === 0 || index === at ? open(index) : void choose(index));

  /** The arrows are the field's own while typing, except the way down. */
  function onfieldkey(event: KeyboardEvent) {
    if (event.key !== "ArrowDown" || total === 0) return;
    event.preventDefault();
    event.stopPropagation();
    void choose(at);
  }

  onMount(() => {
    const back = [...tiles.map((t) => t.hit.key), ...found.episodes.map((e) => e.hit.key)].indexOf(last.opened ?? "");
    last.opened = undefined;
    if (back !== -1) void choose(back);
    else {
      input.focus();
      input.select();
    }
    return openLayer({
      hints: () => ({
        left: [
          ...(text ? [{ key: "Esc", text: "Clear", run: clear }] : []),
          ...(total > 0 ? [{ key: "↓", text: "Results", run: () => void choose(at) }] : []),
        ],
        right: [
          ...(total > 0 ? [{ key: "Enter", text: "Open", run: () => open(at) }] : []),
          { key: "Ctrl K", text: "Search", run: () => (input.focus(), input.select()) },
        ],
      }),
      focus: () => (document.activeElement === document.body && total > 0 ? void choose(at) : input.focus()),
      onkey(event) {
        const inField = document.activeElement === input;
        const inResults = results?.contains(document.activeElement) ?? false;
        if (event.ctrlKey) {
          if (event.key.toLowerCase() !== "k") return false;
          input.focus();
          input.select();
          return true;
        }
        if (event.key === "Escape" && (inField || inResults) && text) {
          clear();
          return true;
        }
        if (event.key === "Enter" && inField) {
          if (total > 0) open(at);
          return true;
        }
        if (!inResults || !event.key.startsWith("Arrow")) return false;
        const to = moveInResults(at, tiles.length, total, event.key);
        // Nothing further down: the key is free to go to the dock.
        if (to === at) return event.key !== "ArrowDown";
        void choose(to);
        return true;
      },
    });
  });

  function onwheel(event: WheelEvent & { currentTarget: HTMLElement }) {
    if (event.ctrlKey || event.deltaX !== 0) return;
    event.currentTarget.scrollBy({ left: event.deltaY });
  }
</script>

{#snippet marked(spans: Span[])}{#each spans as span, i (i)}{#if span.hit}<mark>{span.text}</mark>{:else}{span.text}{/if}{/each}{/snippet}

{#snippet group(name: string, icon: string, from: number, to: number)}
  {#if to > from}
    <section class="group">
      <h2><img class="mova-gicon" src="/brand/icons/{icon}.png" width="40" height="40" alt="" draggable="false" />{name} · {to - from}</h2>
      <div class="se-tiles">
        {#each tiles.slice(from, to) as tile, i (tile.hit.key)}
          {const index = $derived(from + i)}
          <button class="result mv-cell mova-poster" tabindex={index === at ? 0 : -1} aria-label="{tile.title}, {tile.meta}" onclick={(event) => onclick(event, index)}>
            <span class={["mova-poster__frame mova-ring", { "is-selected": index === at }]}>
              <span class="mova-poster__art">
                {#if tile.poster}<img src={imageUrl(tile.poster)} alt="" decoding="async" draggable="false" />{:else}<span class="blank"><Icon name="film" size={40} /></span>{/if}
              </span>
            </span>
            <span class="mv-name"><span>{@render marked(tile.hit.title)}</span><small class={{ rose: tile.saga }}>{tile.meta}</small></span>
          </button>
        {/each}
      </div>
    </section>
  {/if}
{/snippet}

<div class="se-field">
  <label class={["mova-search mova-ring", { "is-selected": typing }]}>
    <Icon name="search" size={26} />
    <input bind:this={input} bind:value={text} placeholder="Search movies, shows and episodes" aria-label="Search the library" spellcheck="false" autocomplete="off" onfocus={() => (typing = true)} onblur={() => (typing = false)} oninput={() => void search()} onkeydown={onfieldkey} />
    <span class="mova-key">Ctrl</span><span class="mova-key">K</span>
  </label>
</div>

{#if total > 0}
  <div class="results" bind:this={results}>
    {#if tiles.length > 0}
      <div class="tiles" {onwheel}>
        {@render group("Shows", "library", 0, found.shows.length)}
        {@render group("Movies", "all-films", found.shows.length, tiles.length)}
      </div>
    {/if}
    {#if found.episodes.length > 0}
      <section class={["episodes", { alone: tiles.length === 0 }]}>
        <h2><img class="mova-gicon" src="/brand/icons/play.png" width="40" height="40" alt="" draggable="false" />Episodes · {found.episodes.length}</h2>
        <div class="list">
          <div class="se-eps">
            {#each found.episodes as { hit, show, season, episode }, i (hit.key)}
              {const index = $derived(tiles.length + i)}
              {const code = $derived(episodeCode(season, episode))}
              {const length = $derived(episodeLength(episode))}
              {const still = $derived(imageUrl(episode.still ?? show.backdrop))}
              <button class={["result se-ep", { "is-selected": index === at }]} tabindex={index === at ? 0 : -1} onclick={(event) => onclick(event, index)}>
                {#if still}<img src={still} alt="" decoding="async" draggable="false" />{:else}<span class="blank still"><Icon name="film" size={32} /></span>{/if}
                <span class="text">
                  <b>{#if code}{`${code} · `}{/if}{@render marked(hit.title)}</b>
                  <small>{show.title.value}{#if hit.quote}{" · “"}{@render marked(hit.quote)}{"”"}{:else if length !== undefined}{` · ${formatLength(length)}`}{/if}</small>
                </span>
              </button>
            {/each}
          </div>
        </div>
      </section>
    {/if}
  </div>
{:else if text.trim() === ""}
  <EmptyShelf icon="search" title="Search your library">Movies, shows and episodes, by name or by what they are about.</EmptyShelf>
{:else if answered === text}
  <EmptyShelf icon="search" title="Nothing found">No name or overview has “{text.trim()}”.</EmptyShelf>
{/if}

<style>
  .se-field {
    top: calc(34px - var(--bleed-y));
  }
  input {
    user-select: text;
  }
  .results {
    animation: rise-in 300ms var(--ease-out);
  }
  /* Out to the window's edges, so a long row does not end in the middle of nowhere. */
  .tiles {
    position: absolute;
    left: calc(0px - var(--bleed-x));
    right: calc(0px - var(--bleed-x));
    top: 148px;
    z-index: 3;
    display: flex;
    gap: 116px;
    padding: 12px calc(96px + var(--bleed-x)) 16px;
    scroll-padding: 0 calc(96px + var(--bleed-x));
    overflow-x: auto;
    scrollbar-width: none;
  }
  .group {
    flex: none;
  }
  h2 {
    margin: 0 0 14px 4px;
    display: flex;
    align-items: center;
    gap: 12px;
    font-family: var(--font-ui);
    font-size: 15px;
    line-height: 40px;
    font-weight: 800;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--accent-hi);
  }
  .result {
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
    outline: none;
  }
  .mv-cell {
    display: block;
    padding: 0;
    border: 0;
    background: none;
  }
  .mova-poster__frame,
  .mova-poster__art {
    display: block;
  }
  .mv-name {
    margin-top: 22px;
  }
  .blank {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 100%;
    height: 100%;
    color: var(--text-muted);
    background: linear-gradient(180deg, var(--solid-3), var(--solid));
  }
  .blank.still {
    flex: none;
    width: 176px;
    height: 99px;
    border-radius: 14px;
  }
  .episodes {
    position: absolute;
    left: 96px;
    right: 96px;
    top: 540px;
    z-index: 3;
  }
  .episodes.alone {
    top: 160px;
  }
  /* Two rows fit above the dock, five without tiles; the rest scrolls. */
  .list {
    max-height: 286px;
    margin: -8px;
    padding: 8px;
    box-sizing: border-box;
    overflow-y: auto;
    scrollbar-width: none;
    scroll-padding: 8px;
  }
  .alone .list {
    max-height: 706px;
  }
  .se-eps {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
  .se-ep {
    width: 100%;
    box-sizing: border-box;
    transition: border-color var(--duration-fast) var(--ease-out);
  }
  .se-ep:hover {
    border-color: rgba(220, 205, 255, 0.35);
  }
  .se-ep.is-selected {
    border-color: rgba(214, 195, 255, 0.85);
    box-shadow: 0 0 0 3px rgba(185, 155, 255, 0.5);
  }
  .se-ep > img {
    flex: none;
  }
  .text {
    flex: 1;
    min-width: 0;
  }
  .text b,
  .text small {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  /* The poster becomes the one of the page it opens. */
  :global(.paging) .is-selected .mova-poster__art img {
    view-transition-name: hero-thumb;
  }
</style>
