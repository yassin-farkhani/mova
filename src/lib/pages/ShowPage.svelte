<script lang="ts">
  // A show: its seasons, and the episodes of one of them
  // (design/mockups/show.html).
  import { onMount } from "svelte";
  import { goto } from "$app/navigation";
  import { imageUrl } from "#lib/api/images.ts";
  import type { Episode, Season, Show } from "#lib/api/library.ts";
  import Icon from "#lib/components/Icon.svelte";
  import { episodeCode, episodeLabel, episodeLength, formatLength, showSize, showYears } from "#lib/library/describe.ts";
  import { library } from "#lib/library/library.svelte.ts";
  import { showsPages } from "#lib/library/places.svelte.ts";
  import { isSeasonWatched, seasonCount, showKeys } from "#lib/library/shows.ts";
  import { episodesOf, hasProgress, isStarted, isWatched, nextEpisode, resumePoint, watchedShare } from "#lib/library/watching.ts";
  import { openLayer, plainKey } from "#lib/nav/layers.svelte.ts";
  import { enterZone, zoneKey, type Zone } from "#lib/nav/zones.ts";
  import { play } from "#lib/player/playing.svelte.ts";
  import EditPanel from "#lib/panels/EditPanel.svelte";
  import PageInfo, { toChips, type Action } from "./PageInfo.svelte";
  import PageMenu from "./PageMenu.svelte";
  import PagePoster from "./PagePoster.svelte";
  import Rail from "./Rail.svelte";

  let { show, back }: { show: Show; back: { text: string; path: string } } = $props();

  interface Tab {
    id: string;
    title: string;
    /** Nothing for videos that are in no season. */
    season?: Season;
    episodes: Episode[];
  }

  let panel: "menu" | "edit" | null = $state(null);
  let row: HTMLElement | undefined = $state();
  let bar: HTMLElement | undefined = $state();
  let railRow: HTMLElement | undefined = $state();
  let rail: Rail<Episode> | undefined = $state();

  const title = $derived(show.title.value);
  const next = $derived(nextEpisode(show));
  const first = $derived(episodesOf(show)[0]);

  const tabs: Tab[] = $derived([
    ...show.seasons.map((season) => ({
      id: String(season.number ?? season.keys[0]),
      title: show.miniseries ? "Episodes" : season.title.value,
      season,
      episodes: season.episodes,
    })),
    ...(show.loose.length > 0 ? [{ id: "loose", title: "Not in a season", episodes: show.loose }] : []),
  ]);

  // Where the owner was on this page, else the episode to go on with.
  const seen = $derived(showsPages.get(show.key));
  const tabIndex = $derived.by(() => {
    const at = tabs.findIndex((t) => t.id === seen?.tab);
    return at !== -1 ? at : next ? tabs.findIndex((t) => t.season === next.season) : 0;
  });
  const tab: Tab | undefined = $derived(tabs[tabIndex]);
  const episodes = $derived(tab?.episodes ?? []);
  const selected = $derived.by(() => {
    const at = episodes.findIndex((e) => e.key === seen?.episode);
    if (at !== -1) return at;
    const goOn = episodes.findIndex((e) => e === next?.episode);
    return goOn !== -1 ? goOn : Math.max(0, isSeasonWatched({ episodes }) ? 0 : episodes.findIndex((e) => !isWatched(e.file)));
  });
  const current: Episode | undefined = $derived(episodes[selected]);

  const choose = (index: number) => showsPages.set(show.key, { tab: tab.id, episode: episodes[index].key });
  const openTab = (index: number) => showsPages.set(show.key, { tab: tabs[index].id });
  const nextTab = () => openTab((tabIndex + 1) % tabs.length);

  const chips = $derived(
    toChips([
      { text: showYears(show) },
      { text: show.genres[0] },
      { text: showSize(show) },
      { text: show.tmdbId === null ? undefined : "TMDB", tone: "accent" },
      { text: showKeys(show).some((key) => library.toReview.has(key)) ? "Review" : undefined, tone: "orange" },
    ]),
  );

  function start(episode: Episode | undefined) {
    if (episode?.file) void play(episode.file.path, title, resumePoint(episode.file));
  }
  const startNext = () => start(next?.episode);
  const startFirst = () => start(first?.episode);

  const edit = () => (panel = "edit");
  const actions: Action[] = $derived([
    ...(next ? [{ text: `${resumePoint(next.episode.file) === undefined ? "Play" : "Resume"} ${episodeCode(next.season, next.episode) ?? "next episode"}`, icon: "play" as const, primary: true, run: startNext }] : []),
    ...(first && first.episode !== next?.episode
      ? [{ text: `Play ${episodeCode(first.season, first.episode) ?? "first episode"}`, icon: next ? ("refresh" as const) : ("play" as const), primary: !next, run: startFirst }]
      : []),
    { text: "Edit show", icon: "pencil", run: edit },
  ]);

  const resets = $derived([
    ...(current && isStarted(current.file) ? [{ text: current.number === null ? "This episode" : `Episode ${current.number}`, key: current.key }] : []),
    ...(hasProgress({ kind: "show", ...show }) ? [{ text: "Whole show", key: show.key }] : []),
  ]);

  const goBack = () => void goto(back.path);
  const zones: Zone[] = [
    { root: () => row },
    {
      root: () => bar,
      focus: () => bar?.querySelector<HTMLElement>("[aria-selected=true]")?.focus(),
      move(step) {
        const to = tabIndex + step;
        if (to < 0 || to >= tabs.length) return;
        openTab(to);
        bar?.querySelectorAll<HTMLElement>("[role=tab]")[to]?.focus();
      },
    },
    { root: () => railRow, focus: () => rail?.focus(), move: (step) => rail?.move(step) },
  ];

  onMount(() => {
    enterZone(zones[2]);
    return openLayer({
      hints: () => ({
        left: [
          { key: "Esc", text: "Back", run: goBack },
          { key: "E", text: "Edit", run: edit },
        ],
        right: [
          ...(current ? [{ key: "Enter", text: resumePoint(current.file) === undefined ? "Play" : "Resume", run: () => start(current) }] : []),
          { key: "M", text: "Menu", run: () => (panel = "menu") },
        ],
      }),
      back: () => ({ text: back.text, run: goBack }),
      focus: () => enterZone(zones[2]),
      onkey(event) {
        if (zoneKey(event, zones)) return true;
        switch (plainKey(event)) {
          case "Escape":
            goBack();
            return true;
          case "f": {
            const inRail = railRow?.contains(document.activeElement);
            nextTab();
            // Its tiles are replaced, and the focus with them.
            if (inRail) requestAnimationFrame(() => rail?.focus());
            return true;
          }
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

<PageInfo {title} backdrop={imageUrl(show.backdrop)} {chips} overview={show.overview.value} lines={3} {actions} bind:row>
  {#snippet art()}<PagePoster src={imageUrl(show.poster)} {title} />{/snippet}
</PageInfo>

{#if tabs.length > 0}
  <div class="mv-seasons mova-glass rise" style:--delay="160ms" role="tablist" aria-label="Seasons" bind:this={bar}>
    {#each tabs as { id, title: name, episodes: list }, i (id)}
      <button class={["mv-season", { "is-on": i === tabIndex }]} role="tab" aria-selected={i === tabIndex} tabindex={i === tabIndex ? 0 : -1} onclick={() => openTab(i)}>
        {#if isSeasonWatched({ episodes: list })}<span class="done"><Icon name="check" size={20} /></span>{/if}
        {name} <small>{seasonCount({ episodes: list })}</small>
      </button>
    {/each}
    {#if tabs.length > 1}<span class="mv-tag" style="right: 20px">F</span>{/if}
  </div>
{/if}

{#key tab?.id}
  <Rail
    bind:this={rail}
    bind:root={railRow}
    items={episodes}
    {selected}
    label={tab?.title ?? "Episodes"}
    width={320}
    wide={384}
    gap={32}
    top={602}
    height={270}
    underTop={844}
    onselect={choose}
    onopen={start}
    name={(e) => `${e.number === null ? "" : `Episode ${e.number}, `}${e.title.value}${isWatched(e.file) ? ", watched" : ""}`}
  >
    {#snippet tile(episode: Episode, isSelected: boolean)}
      {const share = $derived(watchedShare(episode.file))}
      {const length = $derived(episodeLength(episode))}
      <span class={["episode", { big: isSelected, watched: isWatched(episode.file) }]}>
        <span class="frame">
          {#if episode.still}
            <img class="still" src={imageUrl(episode.still)} alt="" draggable="false" />
          {:else}
            <span class="blank"><Icon name="film" size={40} /></span>
          {/if}
          {#if episode.number !== null}
            <span class="mv-ep__num">{episode.number}{episode.numberEnd === null ? "" : `–${episode.numberEnd}`}</span>
          {/if}
          {#if isWatched(episode.file)}<img class="mova-gicon mv-ep__check" src="/brand/icons/confirm.png" width="38" height="38" alt="" draggable="false" />{/if}
          {#if share !== undefined}<span class="mova-poster__progress"><span style:width="{share}%"></span></span>{/if}
        </span>
        <span class="mv-ep__name"><span>{episode.title.value}</span><small>{length === undefined ? "" : formatLength(length)}</small></span>
      </span>
    {/snippet}
    {#snippet under(episode: Episode)}
      {const label = $derived(episodeLabel(episode))}
      {#if label.facts || label.next}
        <div class="mv-label" role="status">
          {label.facts}{#if label.next}{#if label.facts}<i></i>{/if}<span><b>{label.next}</b>{label.left ? ` · ${label.left}` : ""}</span>{/if}
        </div>
      {/if}
    {/snippet}
  </Rail>
{/key}

{#if panel === "menu"}
  <PageMenu entry={show} name="Show" {resets} onedit={edit} onclose={() => (panel = null)} />
{:else if panel === "edit"}
  <EditPanel entry={{ kind: "show", ...show }} onclose={() => (panel = null)} />
{/if}

<style>
  .mv-season {
    outline: none;
    transition:
      color var(--duration-fast) var(--ease-out),
      background-color var(--duration-fast) var(--ease-out);
  }
  .mv-season:not(.is-on):hover {
    color: var(--text);
    background: rgba(255, 255, 255, 0.08);
  }
  .mv-season:focus-visible {
    box-shadow:
      0 0 0 3px var(--solid),
      0 0 0 6px #c9b2ff;
  }
  .done {
    display: inline-flex;
  }
  .episode {
    display: block;
    transition: transform var(--duration-tile) var(--ease-spring);
  }
  .big {
    transform: translateY(-18px);
  }
  .frame {
    position: relative;
    display: block;
    height: 180px;
    border-radius: 20px;
    overflow: hidden;
    background: var(--solid-3);
    box-shadow: var(--shadow-2);
    transition:
      height var(--duration-tile) var(--ease-spring),
      box-shadow 300ms var(--ease-out);
  }
  .big .frame {
    height: 216px;
  }
  :global(:focus-visible) .big .frame {
    box-shadow:
      0 0 0 6px #c9b2ff,
      0 0 0 9px rgba(185, 155, 255, 0.35),
      0 0 30px rgba(150, 110, 255, 0.55),
      0 20px 50px rgba(8, 4, 16, 0.7);
  }
  :global(button:hover) .episode:not(.big) .frame {
    box-shadow:
      0 18px 30px rgba(6, 3, 12, 0.6),
      0 0 0 3px rgba(185, 155, 255, 0.55);
  }
  :global(button:active) .frame,
  :global(.is-pressed) .frame {
    transform: scale(0.955);
  }
  .still {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .watched .still {
    filter: saturate(0.6) brightness(0.8);
  }
  .blank {
    display: flex;
    align-items: center;
    justify-content: center;
    height: 100%;
    color: var(--text-muted);
    background: linear-gradient(180deg, var(--solid-3), var(--solid));
  }
  .big .mv-ep__name span {
    color: #fff;
    font-weight: 700;
  }
  .mv-label {
    left: 0;
    top: 0;
  }
</style>
