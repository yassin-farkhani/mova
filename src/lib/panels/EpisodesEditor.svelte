<script lang="ts">
  // The episodes of one season: their numbers, names and overviews, and which
  // ones are not part of the show.
  import type { Episode, Season, Show } from "#lib/api/library.ts";
  import type { Field } from "#lib/api/review.ts";
  import { isWatched } from "#lib/library/watching.ts";
  import EditField from "./EditField.svelte";
  import { episodeNumber, viewField, type Draft } from "./edits.ts";

  let {
    show,
    season,
    draftOf,
    ondraft,
    isOut,
    onout,
    onseason,
  }: {
    show: Show;
    season: Season;
    draftOf: (key: string, field: Field) => Draft;
    ondraft: (key: string, field: Field) => (draft: Draft) => void;
    isOut: (episode: Episode) => boolean;
    onout: (episode: Episode, out: boolean) => void;
    onseason: (index: number) => void;
  } = $props();

  const index = $derived(show.seasons.indexOf(season));
  /** With the ones taken out, so they can come back. */
  const episodes = $derived([
    ...season.episodes,
    ...show.excluded.filter((e) => (season.keys.length === 0 ? show.placed.length === 0 : season.keys.some((key) => e.key.startsWith(`${key}/`)))),
  ]);
  let chosen: string | undefined = $state();
  const episode: Episode | undefined = $derived(episodes.find((e) => e.key === chosen) ?? episodes[0]);

  let list: HTMLDivElement;
  let fields: HTMLDivElement | undefined = $state();

  export function onkey(event: KeyboardEvent): boolean {
    const active = document.activeElement as HTMLElement;
    if (list.contains(active)) {
      if (event.key === "ArrowRight") {
        fields?.querySelector<HTMLElement>("button")?.focus();
        return true;
      }
      const step = event.key === "ArrowDown" ? 1 : event.key === "ArrowUp" ? -1 : 0;
      if (step === 0) return false;
      const rows = [...list.querySelectorAll<HTMLElement>("button")];
      rows[rows.indexOf(active) + step]?.focus();
      return true;
    }
    if (event.key === "ArrowLeft" && fields?.contains(active)) {
      list.querySelector<HTMLElement>("[tabindex='0']")?.focus();
      return true;
    }
    return false;
  }
  export const focus = () => list.querySelector<HTMLElement>("[tabindex='0']")?.focus();

  const text = (e: Episode, field: "name" | "number") => viewField(field === "name" ? e.title : episodeNumber(e), draftOf(e.key, field)).text;
</script>

<div class="mv-edit__body">
  <div class="mv-col">
    <h3>Episodes</h3>
    {#if show.seasons.length > 1}
      <div class="tabs" role="group" aria-label="Season">
        {#each show.seasons as { title }, i (i)}
          <button class={["mv-season mova-ring", { "is-on": i === index }]} aria-pressed={i === index} onclick={() => onseason(i)}>{title.value}</button>
        {/each}
      </div>
    {/if}
    <div class={["list", { short: show.seasons.length > 1 }]} role="group" aria-label="Episodes" bind:this={list}>
      {#each episodes as e (e.key)}
        <button
          class={["row", { "is-selected": e === episode, out: isOut(e) }]}
          tabindex={e === episode ? 0 : -1}
          aria-pressed={e === episode}
          onfocus={() => (chosen = e.key)}
          onclick={() => (chosen = e.key)}
        >
          <b>{text(e, "number") || "?"}</b>
          <span>{text(e, "name")}<small>{e.folderName}</small></span>
          {#if isOut(e)}<em>Left out</em>{:else if isWatched(e.file)}<em>Watched</em>{/if}
        </button>
      {/each}
    </div>
  </div>
  {#if episode}
    <div class="mv-col" bind:this={fields}>
      <h3>{season.keys.length > 0 ? "Season and episode" : "Episode"}</h3>
      {#if season.keys.length > 0}
        <EditField label="Season name" action="Rename" sourced={season.title} draft={draftOf(season.keys[0], "name")} ondraft={ondraft(season.keys[0], "name")} />
      {/if}
      {#key episode.key}
        <EditField label="Episode number" kind="number" empty="Not known" sourced={episodeNumber(episode)} draft={draftOf(episode.key, "number")} ondraft={ondraft(episode.key, "number")} />
        <EditField label="Name in Mova" action="Rename" sourced={episode.title} disk={episode.folderName} draft={draftOf(episode.key, "name")} ondraft={ondraft(episode.key, "name")} />
        <EditField label="Overview" kind="brief" sourced={episode.overview} draft={draftOf(episode.key, "overview")} ondraft={ondraft(episode.key, "overview")} />
      {/key}
      <button class="mova-btn mova-ring part" onclick={() => onout(episode, !isOut(episode))}>
        {isOut(episode) ? "Make it part of the show again" : "Not part of the show"}
      </button>
    </div>
  {/if}
</div>

<style>
  .tabs {
    display: flex;
    gap: 6px;
    height: 56px;
    margin: 0 0 10px;
    align-items: center;
    overflow-x: auto;
    scrollbar-width: none;
  }
  .mv-season {
    flex: none;
    height: 44px;
    padding: 0 18px;
    font-size: 17px;
    outline: none;
  }
  .mv-season:focus-visible {
    box-shadow: inset 0 0 0 3px #c9b2ff;
  }
  .list {
    height: 478px;
    margin: 0 -8px;
    padding: 4px 8px;
    overflow-y: auto;
    scrollbar-width: none;
  }
  .short {
    height: 412px;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 14px;
    width: 100%;
    height: 60px;
    margin-bottom: 8px;
    padding: 0 18px 0 12px;
    border: 2px solid transparent;
    border-radius: 18px;
    background: rgba(255, 255, 255, 0.04);
    color: var(--text);
    font-family: var(--font-ui);
    text-align: left;
    cursor: pointer;
    outline: none;
  }
  .row:hover {
    background: rgba(255, 255, 255, 0.08);
  }
  .row.is-selected {
    background: #3b3548;
    border-color: rgba(214, 195, 255, 0.4);
  }
  .row:focus-visible {
    border-color: rgba(214, 195, 255, 0.85);
    box-shadow:
      0 0 0 3px rgba(185, 155, 255, 0.5),
      0 0 24px rgba(150, 110, 255, 0.45);
  }
  b {
    width: 44px;
    text-align: center;
    font-family: var(--font-display);
    font-size: 24px;
    font-weight: 900;
    font-style: italic;
  }
  .row span {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 18px;
    line-height: 22px;
    font-weight: 700;
  }
  small {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
    font-size: 13px;
    line-height: 16px;
    font-weight: 600;
    color: var(--text-muted);
  }
  em {
    font-size: 13px;
    font-style: normal;
    font-weight: 700;
    color: var(--text-muted);
  }
  .out span {
    text-decoration: line-through;
    text-decoration-color: var(--text-muted);
  }
  .out small {
    display: inline-block;
    width: 100%;
  }
  .part {
    height: 48px;
    margin: 4px 0 0 6px;
    padding: 0 20px;
    font-size: 16px;
  }
</style>
