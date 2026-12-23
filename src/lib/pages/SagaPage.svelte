<script lang="ts">
  // A saga: its movies in order, and the one to go on with
  // (design/mockups/saga.html).
  import { onMount } from "svelte";
  import { goto } from "$app/navigation";
  import { imageUrl } from "#lib/api/images.ts";
  import type { Movie, Saga } from "#lib/api/library.ts";
  import Icon from "#lib/components/Icon.svelte";
  import { plural, yearSpan } from "#lib/library/describe.ts";
  import { library } from "#lib/library/library.svelte.ts";
  import { sagasPlace } from "#lib/library/places.svelte.ts";
  import { hasProgress, isStarted, isWatched, nextMovie, resumePoint, watchedShare } from "#lib/library/watching.ts";
  import { openLayer, plainKey } from "#lib/nav/layers.svelte.ts";
  import { enterZone, zoneKey, type Zone } from "#lib/nav/zones.ts";
  import { play } from "#lib/player/playing.svelte.ts";
  import EditPanel from "#lib/panels/EditPanel.svelte";
  import PageInfo, { toChips, type Action } from "./PageInfo.svelte";
  import PageMenu from "./PageMenu.svelte";
  import PagePoster from "./PagePoster.svelte";
  import Rail from "./Rail.svelte";

  let { saga, back }: { saga: Saga; back: { text: string; path: string } } = $props();

  let panel: "menu" | "edit" | null = $state(null);
  let row: HTMLElement | undefined = $state();
  let railRow: HTMLElement | undefined = $state();
  let rail: Rail<Movie> | undefined = $state();

  const title = $derived(saga.title.value);
  const movies = $derived(saga.movies);
  const next = $derived(nextMovie(movies));

  /** The movie last chosen here, else the one to go on with. */
  const chosen = $derived(sagasPlace.get(saga.key));
  const selected = $derived(Math.max(0, movies.findIndex((m) => m.key === (chosen ?? next?.key))));
  const current = $derived(movies[selected]);

  const choose = (index: number) => sagasPlace.set(saga.key, movies[index].key);

  const chips = $derived(
    toChips([
      { text: `Saga · ${plural(movies.length, "movie")}`, tone: "rose" },
      { text: yearSpan(movies.map((m) => m.year.value)) },
      { text: saga.genres[0] ?? movies[0]?.genres[0] },
      { text: saga.customOrder ? "Order: yours" : "Order: by year" },
      { text: movies.some((m) => library.toReview.has(m.key)) ? "Review" : undefined, tone: "orange" },
    ]),
  );
  /** A saga has no overview of its own until the owner writes one. */
  const overview = $derived(saga.overview.value ?? movies[0]?.overview.value ?? null);

  function start(movie: Movie | undefined, fromStart = false) {
    if (movie?.file) void play(movie.file.path, title, fromStart ? undefined : resumePoint(movie.file));
  }
  const edit = () => (panel = "edit");
  const actions: Action[] = $derived([
    next
      ? { text: `${resumePoint(next.file) === undefined ? "Play next" : "Resume"}: ${next.title.value}`, icon: "play", primary: true, run: () => start(next) }
      : { text: "Play all from the start", icon: "play", primary: true, run: () => start(movies[0], true) },
    ...(next ? [{ text: "Play all from the start", icon: "refresh" as const, run: () => start(movies[0], true) }] : []),
    { text: "Edit saga", icon: "pencil", run: edit },
  ]);

  const resets = $derived([
    ...(isStarted(current.file) ? [{ text: "This movie", key: current.key }] : []),
    ...(hasProgress({ kind: "saga", ...saga }) ? [{ text: "Whole saga", key: saga.key }] : []),
  ]);

  const goBack = () => void goto(back.path);
  const details = () => void goto(`/movies/${encodeURIComponent(current.key)}`);
  const zones: Zone[] = [{ root: () => row }, { root: () => railRow, focus: () => rail?.focus(), move: (step) => rail?.move(step) }];

  onMount(() => {
    enterZone(zones[1]);
    return openLayer({
      hints: () => ({
        left: [
          { key: "Esc", text: "Back", run: goBack },
          { key: "E", text: "Edit", run: edit },
        ],
        right: [
          { key: "Enter", text: "Play", run: () => start(current) },
          { key: "M", text: "Menu", run: () => (panel = "menu") },
        ],
      }),
      back: () => ({ text: back.text, run: goBack }),
      focus: () => enterZone(zones[1]),
      onkey(event) {
        if (zoneKey(event, zones)) return true;
        switch (plainKey(event)) {
          case "Escape":
            goBack();
            return true;
          case "e":
            edit();
            return true;
          case "m":
            panel = "menu";
            return true;
          default:
            return false;
        }
      },
    });
  });
</script>

<PageInfo {title} backdrop={imageUrl(saga.backdrop)} {chips} {overview} lines={3} {actions} bind:row>
  {#snippet art()}
    <div class="sg-stack">
      {#each [movies[2], movies[1]] as movie, i (i)}
        <span>{#if movie?.poster}<img src={imageUrl(movie.poster)} alt="" draggable="false" />{/if}</span>
      {/each}
      <div class="front"><PagePoster src={imageUrl(saga.poster)} {title} /></div>
    </div>
  {/snippet}
</PageInfo>

<Rail
  bind:this={rail}
  bind:root={railRow}
  items={movies}
  {selected}
  label="Movies of {title}"
  width={196}
  wide={246}
  gap={34}
  top={540}
  height={380}
  onselect={choose}
  onopen={(movie) => start(movie)}
  name={(movie) => `${movies.indexOf(movie) + 1}. ${movie.title.value}${isWatched(movie.file) ? ", watched" : ""}`}
>
  {#snippet tile(movie: Movie, isSelected: boolean)}
    <span class={["movie", { big: isSelected }]}>
      <span class="sg-order">{movies.indexOf(movie) + 1}</span>
      <span class="frame">
        {#if movie.poster}
          <img src={imageUrl(movie.poster)} alt="" draggable="false" />
        {:else}
          <span class="blank"><Icon name="film" size={40} /><b>{movie.title.value}</b></span>
        {/if}
        {#if isWatched(movie.file)}<img class="mova-gicon sg-check" src="/brand/icons/confirm.png" width="40" height="40" alt="" draggable="false" />{/if}
        {#if watchedShare(movie.file) !== undefined}<span class="mova-poster__progress"><span style:width="{watchedShare(movie.file)}%"></span></span>{/if}
        {#if library.toReview.has(movie.key)}<span class="review mova-chip mova-chip--orange">Review</span>{/if}
      </span>
      <span class="mv-name"><span>{movie.title.value}</span><small>{movie.year.value ?? ""}</small></span>
    </span>
  {/snippet}
</Rail>

{#if panel === "menu"}
  <PageMenu entry={saga} name="Saga" {resets} ondetails={details} onedit={edit} onclose={() => (panel = null)} />
{:else if panel === "edit"}
  <EditPanel entry={{ kind: "saga", ...saga }} onclose={() => (panel = null)} />
{/if}

<style>
  .front {
    position: absolute;
    inset: 0;
  }
  /* Only the posters behind it are tilted. */
  .front :global(.page-poster) {
    transform: none;
    filter: none;
  }
  .movie {
    position: relative;
    display: block;
    transition: transform var(--duration-tile) var(--ease-spring);
  }
  .big {
    transform: translateY(-34px);
  }
  .frame {
    position: relative;
    display: block;
    height: 294px;
    border-radius: 22px;
    overflow: hidden;
    background: var(--solid-3);
    box-shadow: var(--shadow-2);
    transition:
      height var(--duration-tile) var(--ease-spring),
      box-shadow 300ms var(--ease-out);
  }
  .big .frame {
    height: 355px;
  }
  /* The violet frame is the focus ring; without the focus the movie stays large. */
  :global(:focus-visible) .big .frame {
    box-shadow:
      0 0 0 6px #c9b2ff,
      0 0 0 9px rgba(185, 155, 255, 0.35),
      0 0 34px rgba(150, 110, 255, 0.6),
      0 20px 50px rgba(8, 4, 16, 0.7);
  }
  :global(button:hover) .movie:not(.big) .frame {
    box-shadow:
      0 18px 30px rgba(6, 3, 12, 0.6),
      0 0 0 3px rgba(185, 155, 255, 0.55);
  }
  :global(button:active) .frame,
  :global(.is-pressed) .frame {
    transform: scale(0.955);
  }
  .frame > img:first-child {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .blank {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 12px;
    height: 100%;
    padding: 0 14px;
    text-align: center;
    color: var(--text-muted);
    background: linear-gradient(180deg, var(--solid-3), var(--solid));
  }
  .blank b {
    max-height: 104px;
    overflow: hidden;
    font-family: var(--font-display);
    font-size: 22px;
    line-height: 26px;
    font-weight: 800;
    font-style: italic;
    color: var(--text);
  }
  .review {
    position: absolute;
    left: 10px;
    bottom: 10px;
    z-index: 3;
  }
  .mv-name {
    margin: 14px 0 0;
  }
  .big .mv-name span {
    color: #fff;
    font-weight: 700;
  }
</style>
