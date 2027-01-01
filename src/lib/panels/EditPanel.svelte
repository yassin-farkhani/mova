<script lang="ts">
  // Edits a movie, a saga or a show. Nothing is saved until Save, and only in
  // Mova's own database (design/mockups/show-edit.html).
  import { onMount, tick, untrack } from "svelte";
  import { SvelteMap } from "svelte/reactivity";
  import type { Entry, Episode, Placed, Sourced } from "#lib/api/library.ts";
  import { keepFolderName, pickMatch, saveEdits, type Candidate, type Edit, type Field } from "#lib/api/review.ts";
  import Icon from "#lib/components/Icon.svelte";
  import { plural } from "#lib/library/describe.ts";
  import { seasonChoices } from "#lib/library/review.ts";
  import { stepFocus } from "#lib/nav/layers.svelte.ts";
  import EditField from "./EditField.svelte";
  import { byYear, episodeNumber, orderEdits, originalPlace, placeEdits, placeOf, toEdits, viewField, type Draft, type Draftable, type Place } from "./edits.ts";
  import EpisodesEditor from "./EpisodesEditor.svelte";
  import FieldRow from "./FieldRow.svelte";
  import MatchPicker from "./MatchPicker.svelte";
  import Overlay from "./Overlay.svelte";
  import PicturePicker, { type Pictures } from "./PicturePicker.svelte";
  import SagaOrder from "./SagaOrder.svelte";
  import SeasonPick from "./SeasonPick.svelte";

  let { entry: current, onclose }: { entry: Entry; onclose: () => void } = $props();

  /** As it was when the panel opened: a scan must not change what is being edited. */
  const entry = untrack(() => current);
  const { kind } = entry;
  const saga = entry.kind === "saga" ? entry : undefined;
  const show = entry.kind === "show" ? entry : undefined;

  let view: "main" | "match" | "pictures" | "overview" | "episodes" = $state("main");
  let busy = $state(false);
  let error = $state("");
  let body: HTMLDivElement;
  let episodesEditor: EpisodesEditor | undefined = $state();

  // What has been changed and not saved yet.
  const drafts = new SvelteMap<string, Draft>();
  const places = new SvelteMap<string, Place>();
  const left = new SvelteMap<string, boolean>();
  let order: string[] | undefined = $state.raw();
  /** The new match, or null for "Not on TMDB". */
  let match: Candidate | null | undefined = $state.raw();
  let found: Candidate | undefined = $state.raw();
  /** Chosen pictures as TMDB paths; null goes back to TMDB's own. */
  let pictures: Pictures | null = $state.raw({});

  const id = (key: string, field: Field) => `${field} ${key}`;
  const draftOf = (key: string, field: Field) => drafts.get(id(key, field));
  const draft = (key: string, field: Field) => (value: Draft) => {
    drafts.set(id(key, field), value);
    error = "";
  };

  const allEpisodes: Episode[] = show ? [...show.seasons.flatMap((s) => s.episodes), ...show.excluded] : [];
  const field = (key: string, name: Field, sourced: Sourced<string | number | null>): Omit<Draftable, "draft"> => ({ key, field: name, sourced });
  /** With the description of the saga just chosen on TMDB, before it is saved. */
  const overview: Sourced<string | null> = $derived.by(() => {
    if (!saga || match === undefined) return entry.overview;
    const original = { value: match?.overview ?? null, source: match ? "tmdb" : "folder" } as const;
    return entry.overview.source === "edited" ? { ...entry.overview, original } : original;
  });
  const all = [
    field(entry.key, "name", entry.title),
    // A saga has no year of its own: it starts with its first movie.
    ...(saga ? [] : [field(entry.key, "year", entry.year)]),
    field(entry.key, "overview", entry.overview),
    ...(show?.seasons ?? []).flatMap((s) => s.keys.slice(0, 1).map((key) => field(key, "name", s.title))),
    ...allEpisodes.flatMap((e) => [field(e.key, "number", episodeNumber(e)), field(e.key, "name", e.title), field(e.key, "overview", e.overview)]),
  ];
  const fields: Draftable[] = $derived(all.map((f) => ({ ...f, sourced: f.field === "overview" && f.key === entry.key ? overview : f.sourced, draft: draftOf(f.key, f.field) })));

  const placeNow = (item: Placed) => (places.has(item.key) ? (places.get(item.key) ?? null) : placeOf(item));
  const wasOut = (episode: Episode) => show?.excluded.includes(episode) ?? false;
  const isOut = (episode: Episode) => left.get(episode.key) ?? wasOut(episode);
  const movies = $derived(saga ? (order ? order.flatMap((key) => saga.movies.find((m) => m.key === key) ?? []) : saga.movies) : []);
  const artEdited = $derived(pictures !== null && (entry.artEdited || pictures.poster !== undefined || pictures.backdrop !== undefined));

  const pictureEdits = (): Edit[] => {
    if (pictures === null) return entry.artEdited ? (["poster", "backdrop"] as const).map((name) => ({ key: entry.key, field: name, value: null })) : [];
    const { poster, backdrop } = pictures;
    return Object.entries({ poster, backdrop }).flatMap(([name, value]) => (value === undefined ? [] : { key: entry.key, field: name as Field, value }));
  };
  const edits = $derived([
    ...toEdits(fields),
    ...pictureEdits(),
    // A saga is matched like any other edit; movies and shows have the review queue.
    ...(saga && match !== undefined && (match?.tmdbId ?? null) !== entry.tmdbId ? [{ key: entry.key, field: "collection", value: match ? String(match.tmdbId) : null } as const] : []),
    ...(show?.placed ?? []).flatMap((item) => placeEdits(item, placeNow(item))),
    ...allEpisodes.filter((e) => isOut(e) !== wasOut(e)).map((e): Edit => ({ key: e.key, field: "excluded", value: isOut(e) ? "1" : null })),
    ...(saga && order ? orderEdits(saga.movies, saga.customOrder, order) : []),
  ]);
  const canReset = $derived(
    artEdited ||
      fields.some((f) => viewField(f.sourced, f.draft).source === "edited") ||
      (show?.placed ?? []).some((item) => placeNow(item) !== originalPlace(item)) ||
      allEpisodes.some(isOut) ||
      (saga !== undefined && movies.some((m, i) => m.key !== byYear(saga.movies)[i])),
  );

  /** Everything the panel edits, except which title it is on TMDB. */
  function resetAll() {
    for (const f of all) drafts.set(id(f.key, f.field), null);
    for (const item of show?.placed ?? []) places.set(item.key, originalPlace(item));
    for (const episode of allEpisodes) left.set(episode.key, false);
    if (saga) order = byYear(saga.movies);
    pictures = null;
    error = "";
  }

  async function save() {
    if (busy) return;
    busy = true;
    error = "";
    try {
      if (!saga) {
        if (match) await pickMatch(entry.key, match.tmdbId);
        else if (match === null) await keepFolderName(entry.key);
        match = undefined;
      }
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

  // ---- Matching ----
  const originalTitle = entry.title.original?.value ?? entry.title.value;
  const originalYear = entry.year.original?.value ?? entry.year.value;
  const named = (title: string, year: number | null) => (year ? `${title} (${year})` : title);
  const matched = $derived.by(() => {
    if (saga) {
      if (match !== undefined) return match?.title ?? "None";
      return saga.collection ?? (entry.tmdbId === null ? "None" : "Loading from TMDB…");
    }
    if (match) return `${named(match.title, match.year)} · TMDB`;
    if (match === null || (entry.tmdbId === null && entry.matchState === "none")) return "Not on TMDB";
    if (entry.tmdbId !== null) return `${named(originalTitle, originalYear)} · TMDB`;
    return entry.matchState === "review" ? "Waiting for your choice" : "Not matched yet";
  });
  const matchedFrom = $derived.by(() => {
    if (match !== undefined) return "Applied when you save";
    if (saga) return entry.tmdbId === null ? "Look for a description and pictures of the whole saga" : "Its description and pictures";
    if (entry.tmdbId === null) return "It keeps the name of its folder";
    if (!show) return entry.matchState === "confirmed" ? "Chosen by you" : "Found by its name and year";
    const listed = show.tmdbSeasons.filter((s) => s.number > 0).reduce((sum, s) => sum + s.episodes, 0);
    const here = show.seasons.filter((s) => s.number !== null && s.number > 0).reduce((sum, s) => sum + s.episodes.length, 0);
    return `${plural(listed, "episode")} on TMDB · ${here} found`;
  });
  const isMatched = $derived(match === undefined ? entry.tmdbId !== null : match !== null);
  function useMatch(candidate: Candidate | null) {
    match = candidate;
    void open("main");
  }

  // ---- Seasons ----
  const seasonNumbers = seasonChoices(show, show?.placed);
  /** The season "Edit episodes" opens: that of the row last used. */
  let seasonIndex = $state(0);
  const season = $derived(show?.seasons[seasonIndex]);
  function lookAt(item: Placed) {
    const at = show?.seasons.findIndex((s) => s.keys.includes(item.key)) ?? -1;
    if (at !== -1) seasonIndex = at;
  }

  // ---- Views and keys ----
  /** The first field itself, not its Reset. */
  const focusFirst = () => body.querySelector<HTMLElement>(".mova-btn:not(.mova-btn--quiet):not(:disabled), input")?.focus();
  let cameFrom: string | undefined;

  async function open(to: typeof view) {
    if (to !== "main") cameFrom = document.activeElement?.closest("[data-view]")?.getAttribute("data-view") ?? undefined;
    view = to;
    await tick();
    if (to === "main") (body.querySelector<HTMLElement>(`[data-view="${cameFrom}"] .mova-btn:not(.mova-btn--quiet)`) ?? { focus: focusFirst }).focus();
    else if (to === "episodes") episodesEditor?.focus();
    else if (to === "pictures") body.querySelector<HTMLElement>("[data-main]")?.focus();
    else focusFirst();
  }
  onMount(focusFirst);

  const back = () => (view === "main" ? onclose() : void open("main"));

  function onkey(event: KeyboardEvent): boolean {
    if (event.ctrlKey && event.key.toLowerCase() === "s") {
      saveSoon();
      return true;
    }
    if (event.key === "Escape") {
      back();
      return true;
    }
    if (view === "episodes" && episodesEditor?.onkey(event)) return true;
    if (event.key !== "ArrowDown" && event.key !== "ArrowUp") return false;
    stepFocus(body, event.key === "ArrowDown" ? 1 : -1);
    return true;
  }

  const hints = () => ({
    left: [
      { key: "Esc", text: view === "main" ? "Cancel" : "Back to the panel", run: back },
      ...(view === "main" ? [{ key: "Enter", text: "Change", run: () => document.activeElement instanceof HTMLButtonElement && document.activeElement.click() }] : []),
    ],
    right: [
      { key: "Ctrl S", text: "Save", run: saveSoon },
      { key: "Tab", text: "Next field", run: () => stepFocus(body, 1) },
    ],
  });
  const VIEW_TITLES = { main: "", match: saga ? "Saga on TMDB" : "Matched to", pictures: "Poster and backdrop", overview: "Overview", episodes: "Episodes" };
</script>

<Overlay {hints} {onkey} {onclose}>
  <div class="mv-edit" role="dialog" aria-modal="true" aria-label="Edit {kind}">
    <header class="mv-panel__head">
      <img class="mova-gicon big" src="/brand/icons/edit-metadata.png" width="112" height="112" alt="" draggable="false" />
      <div class="titles">
        <div class="mv-panel__kicker">Edit {kind}{view === "main" ? "" : ` · ${VIEW_TITLES[view]}`}</div>
        <h2 class="mv-panel__title">{viewField(entry.title, draftOf(entry.key, "name")).text}</h2>
      </div>
      <div class="mv-edit__note">
        <img class="mova-gicon" src="/brand/icons/details.png" width="44" height="44" alt="" draggable="false" />
        <span>Changes stay inside Mova. Your files and folders are never renamed, moved or touched.</span>
      </div>
    </header>
    <div bind:this={body}>
      {#if view === "main"}
        <div class="mv-edit__body">
          <div class="mv-col">
            <h3>{kind}</h3>
            <EditField label="Name in Mova" action="Rename" sourced={entry.title} disk={entry.folderName} draft={draftOf(entry.key, "name")} ondraft={draft(entry.key, "name")} />
            {#if !saga}
              <EditField label="Year" kind="year" empty="Unknown" sourced={entry.year} draft={draftOf(entry.key, "year")} ondraft={draft(entry.key, "year")} />
              <div data-view="match"><FieldRow label="Matched to" value={matched} from={matchedFrom} onaction={() => open("match")} /></div>
            {:else}
              <div data-view="match">
                <FieldRow label="Saga on TMDB" value={matched} from={matchedFrom} edited={isMatched} action={isMatched ? "Change" : "Search"} onaction={() => open("match")} onreset={() => (match = null)} />
              </div>
            {/if}
            <div data-view="pictures">
              <FieldRow
                label="Poster and backdrop"
                value={artEdited ? "Chosen by you" : isMatched ? "From TMDB" : saga ? "From its first movie" : "None"}
                from="From TMDB or from this PC"
                edited={artEdited}
                action="Choose"
                onaction={() => open("pictures")}
                onreset={() => (pictures = null)}
              />
            </div>
            {#if kind !== "movie"}
              <div class="brief" data-view="overview">
                <EditField label="Overview" sourced={overview} empty={saga ? "That of its first movie" : undefined} draft={draftOf(entry.key, "overview")} ondraft={draft(entry.key, "overview")} onopen={() => open("overview")} />
              </div>
            {/if}
          </div>
          <div class="mv-col">
            {#if saga}
              <h3>Order of the movies</h3>
              <div class="scroll"><SagaOrder {movies} onorder={(keys) => (order = keys)} /></div>
            {:else if show && show.placed.length > 0}
              <h3>Seasons · folders inside the show</h3>
              <div class="scroll">
                {#each show.placed as item (item.key)}
                  {const place = $derived(placeNow(item))}
                  <div class="mv-field place" onfocusin={() => lookAt(item)}>
                    <div class="mv-map">
                      <span class="mv-folder">
                        <span class="icon"><Icon name={item.videos === null ? "film" : "folder"} size={26} /></span>
                        <span>{item.name}<small>{item.videos === null ? "A video outside the season folders" : plural(item.videos, "video")}</small></span>
                      </span>
                      <span class="mv-arrowr"><Icon name="right" size={22} /></span>
                      <SeasonPick {place} seasons={seasonNumbers} label="Season of {item.name}" edited={place !== originalPlace(item)} onpick={(to) => places.set(item.key, to)} />
                    </div>
                  </div>
                {/each}
              </div>
            {:else if show}
              <h3>Seasons</h3>
              <p class="plain">This show has no season folders, so its videos are one season.</p>
            {:else}
              <h3>About</h3>
              <EditField label="Overview" kind="long" sourced={entry.overview} draft={draftOf(entry.key, "overview")} ondraft={draft(entry.key, "overview")} />
            {/if}
            {#if season}
              <div data-view="episodes">
                <button class="mova-btn mova-ring episodes" onclick={() => open("episodes")}>
                  <Icon name="pencil" size={20} />{show?.miniseries ? "Edit its episodes" : `Edit episodes of ${season.title.value}`}
                </button>
              </div>
            {/if}
          </div>
        </div>
      {:else if view === "match"}
        <div class="wide">
          <MatchPicker itemKey={entry.key} query={match?.title ?? originalTitle} bind:selected={found} onuse={useMatch} />
        </div>
      {:else if view === "pictures"}
        <div class="wide">
          <PicturePicker {entry} tmdbId={match === undefined ? undefined : (match?.tmdbId ?? (saga ? undefined : null))} chosen={pictures ?? {}} onchoose={(name, path) => (pictures = { ...pictures, [name]: path })} />
        </div>
      {:else if view === "overview"}
        <div class="wide">
          <EditField label="Overview" kind="long" sourced={overview} draft={draftOf(entry.key, "overview")} ondraft={draft(entry.key, "overview")} />
        </div>
      {:else if show && season}
        <EpisodesEditor
          bind:this={episodesEditor}
          {show}
          {season}
          {draftOf}
          ondraft={draft}
          {isOut}
          onout={(episode, out) => left.set(episode.key, out)}
          onseason={(index) => (seasonIndex = index)}
        />
      {/if}
      <div class="mv-edit__foot">
        {#if view === "main"}
          <button class="mova-btn mova-btn--quiet mova-ring" disabled={!canReset} onclick={resetAll}><Icon name="refresh" />Reset to folder{show ? "s" : ""} and TMDB</button>
        {:else}
          <button class="mova-btn mova-ring" data-main onclick={() => open("main")}><Icon name="left" />Back to the panel</button>
        {/if}
        <p role="alert">{error}</p>
        {#if view === "match"}
          <button class="mova-btn mova-ring" onclick={() => useMatch(null)}>{saga ? "Use none" : "Not on TMDB: keep the folder name"}</button>
          <button class="mova-btn mova-btn--primary mova-ring" disabled={!found} onclick={() => found && useMatch(found)}><Icon name="check" />Use this {saga ? "saga" : "match"}</button>
        {:else}
          <button class="mova-btn mova-ring" onclick={onclose}>Cancel</button>
          <button class="mova-btn mova-btn--primary mova-ring" disabled={busy} onclick={save}><Icon name="check" />Save</button>
        {/if}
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
  /* Clipped, not hidden: moving the focus must never scroll the panel itself. */
  .mv-edit {
    overflow: clip;
  }
  .mv-edit :global(.mv-col) {
    min-width: 0;
  }
  /* Five fields fit above the buttons, with or without their badges. */
  .mv-edit :global(.mv-field) {
    margin-bottom: 9px;
  }
  .mv-edit :global(.mv-edited) {
    margin-block: -2px;
  }
  .wide {
    padding: 28px 40px 0;
  }
  .brief :global(.mv-field) {
    margin: 0;
  }
  .scroll {
    max-height: 440px;
    margin: 0 -8px;
    padding: 4px 8px 0;
    overflow-y: auto;
    scrollbar-width: none;
  }
  .place {
    min-height: 76px;
    margin-bottom: 14px;
  }
  .mv-map {
    flex: 1;
    min-width: 0;
  }
  .mv-folder .icon {
    display: inline-flex;
    color: var(--accent-hi);
  }
  .plain {
    margin: 0 6px 16px;
    font-size: 17px;
    line-height: 26px;
    color: var(--text-muted);
  }
  .episodes {
    height: 48px;
    margin: 8px 0 0 6px;
    padding: 0 20px;
    font-size: 16px;
  }
</style>
