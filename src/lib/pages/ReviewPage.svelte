<script lang="ts">
  // What Mova could not decide by itself, one question at a time
  // (design/mockups/review.html).
  import { onMount, tick } from "svelte";
  import { assignSeason, keepFolderName, numberEpisodes, pickMatch, reasonText, saveEdits, setExcluded, type Candidate, type ReviewItem } from "#lib/api/review.ts";
  import Icon from "#lib/components/Icon.svelte";
  import { plural } from "#lib/library/describe.ts";
  import { library } from "#lib/library/library.svelte.ts";
  import { question, REVIEW_KINDS, reviewId, searchName, seasonChoices, showOf, suggestNumbers } from "#lib/library/review.ts";
  import { openLayer, stepFocus } from "#lib/nav/layers.svelte.ts";
  import { notify } from "#lib/nav/notice.svelte.ts";
  import type { Place } from "#lib/panels/edits.ts";
  import MatchPicker from "#lib/panels/MatchPicker.svelte";
  import SeasonPick from "#lib/panels/SeasonPick.svelte";
  import EmptyShelf from "#lib/shelf/EmptyShelf.svelte";

  let { onback }: { onback: () => void } = $props();

  let chosenId: string | undefined = $state();
  let index = $state(0);
  let busy = $state(false);
  let list: HTMLDivElement | undefined = $state();
  let panel: HTMLElement | undefined = $state();
  let picker: MatchPicker | undefined = $state();
  let inPanel = $state(false);

  const items = $derived(library.review);
  /** An answered question leaves the list, and the next one takes its place. */
  const at = $derived.by(() => {
    const found = items.findIndex((i) => reviewId(i) === chosenId);
    return found !== -1 ? found : Math.min(index, items.length - 1);
  });
  const item: ReviewItem | undefined = $derived(items[at]);
  const id = $derived(item && reviewId(item));
  const show = $derived(item && showOf(library.all, item.key));
  const asksMatch = $derived(item?.kind === "movie" || item?.kind === "movieInSaga" || item?.kind === "show");

  // The answer being prepared, for the item on screen.
  let match: Candidate | undefined = $state.raw();
  let places: Record<string, Place> = $state({});
  let numbers: Record<string, string> = $state({});
  $effect.pre(() => {
    void id;
    match = undefined;
    places = {};
    numbers = item?.kind === "episodes" ? suggestNumbers(show, item) : {};
  });

  const focusList = () => list?.querySelector<HTMLElement>("[aria-current=true]")?.focus();
  function focusPanel() {
    if (asksMatch) picker?.focus();
    else panel?.querySelector<HTMLElement>("select, input, .choice")?.focus();
  }

  async function select(to: number) {
    if (to < 0 || to >= items.length) return;
    index = to;
    chosenId = reviewId(items[to]);
    await tick();
    focusList();
  }
  const skip = () => void select((at + 1) % items.length);

  async function answer(action: () => Promise<unknown>) {
    if (busy) return;
    busy = true;
    index = at;
    const before = items;
    try {
      await action();
      chosenId = undefined;
      // Until the list says so, the answered item would still ask.
      for (let i = 0; i < 20 && library.review === before; i++) await new Promise((resolve) => setTimeout(resolve, 100));
      await tick();
      focusList();
    } catch (error) {
      notify(error);
    } finally {
      busy = false;
    }
  }
  const use = (candidate: Candidate) => void answer(() => pickMatch(item.key, candidate.tmdbId));
  const keepName = () => void answer(() => keepFolderName(item.key));
  const placeFolder = (place: number | "out") => void answer(() => (place === "out" ? setExcluded(item.key, true) : assignSeason(item.key, place)));

  const placed = $derived(Object.entries(places));
  const savePlaces = () =>
    void answer(() =>
      saveEdits(
        item.key,
        placed.map(([key, place]) => (place === "out" ? { key, field: "excluded" as const, value: "1" } : { key, field: "season" as const, value: String(place) })),
      ),
    );
  const typed = $derived(item?.files.map((f) => ({ key: f.key, number: numbers[f.key]?.trim() ?? "" })) ?? []);
  const numbersReady = $derived(typed.some((t) => t.number !== "") && typed.every((t) => t.number === "" || /^\d{1,4}$/.test(t.number)));
  const saveNumbers = () => void answer(() => numberEpisodes(typed.filter((t) => t.number !== "").map((t) => ({ key: t.key, number: Number(t.number) }))));

  onMount(() => {
    void tick().then(focusList);
    return openLayer({
      hints: () => ({
        left: [
          { key: "Esc", text: "Back", run: onback },
          ...(items.length > 1 ? [{ key: "↑↓", text: "Item", run: skip }] : []),
        ],
        right: item
          ? [
              { key: "Enter", text: inPanel && asksMatch ? "Use match" : inPanel ? "Choose" : "Answer", run: () => (inPanel && match ? use(match) : focusPanel()) },
              { key: "Tab", text: asksMatch ? "Candidates" : "Answers", run: focusPanel },
            ]
          : [],
      }),
      focus: focusList,
      onkey(event) {
        const inList = list?.contains(document.activeElement);
        if (event.key === "Escape") {
          if (inList || !inPanel) onback();
          else focusList();
          return true;
        }
        if (inList) {
          if (event.key === "ArrowDown" && at === items.length - 1) return false;
          if (event.key === "ArrowUp" || event.key === "ArrowDown") {
            void select(at + (event.key === "ArrowDown" ? 1 : -1));
            return true;
          }
          if (event.key === "ArrowRight" || (event.key === "Tab" && !event.shiftKey && !event.ctrlKey)) {
            focusPanel();
            return true;
          }
          return false;
        }
        if (!inPanel || !panel) {
          // Nothing has the focus.
          if (document.activeElement === document.body && event.key.startsWith("Arrow") && item) {
            focusList();
            return true;
          }
          return false;
        }
        if (event.key === "ArrowUp" || event.key === "ArrowDown") {
          stepFocus(panel, event.key === "ArrowDown" ? 1 : -1);
          return true;
        }
        if (event.key === "ArrowLeft") {
          focusList();
          return true;
        }
        return false;
      },
    });
  });

  /** ← and → between the seasons to choose from. */
  function onchoicekey(event: KeyboardEvent & { currentTarget: HTMLElement }) {
    const step = event.key === "ArrowRight" ? 1 : event.key === "ArrowLeft" ? -1 : 0;
    const buttons = [...event.currentTarget.querySelectorAll<HTMLElement>("button")];
    const to = buttons[buttons.indexOf(document.activeElement as HTMLElement) + step];
    if (step === 0 || !to) return;
    to.focus();
    event.preventDefault();
    event.stopPropagation();
  }
</script>

<header class="rv-head">
  <img class="mova-gicon" src="/brand/icons/review-matches.png" width="84" height="84" alt="" draggable="false" />
  <div>
    <h1>Review matches</h1>
    {#if items.length > 0}<span>{items.length === 1 ? "1 item needs" : `${items.length} items need`} your choice. Nothing on disk changes.</span>{/if}
  </div>
</header>

{#if item}
  <div class="rv-list" role="group" aria-label="To review" bind:this={list}>
    {#each items as entry, i (reviewId(entry))}
      {const kind = $derived(REVIEW_KINDS[entry.kind])}
      <button class={["mv-field rv-item", { "is-selected": i === at }]} tabindex={i === at ? 0 : -1} aria-current={i === at} onclick={(event) => (event.detail === 0 && i === at ? focusPanel() : void select(i))}>
        <img class="mova-gicon" src="/brand/icons/{kind.icon}.png" width="56" height="56" alt="" draggable="false" />
        <span class="mv-field__text">
          <span class="mv-field__label">{kind.name} · {entry.folder.replaceAll("/", "\\")}</span>
          <span class="mv-field__value">{entry.title}{entry.files.length > 0 ? ` · ${plural(entry.files.length, entry.kind === "episodes" ? "episode" : "video")}` : ""}</span>
          <span class="mv-field__from">{reasonText(entry.reason)}</span>
        </span>
      </button>
    {/each}
  </div>

  <section class="rv-panel mova-glass" aria-labelledby="question" bind:this={panel} onfocusin={() => (inPanel = true)} onfocusout={() => (inPanel = false)}>
    <h2 id="question">{question(item)}</h2>
    {#key id}
      {#if asksMatch}
        <MatchPicker bind:this={picker} itemKey={item.key} query={searchName(library.all, item)} candidates={item.candidates} bind:selected={match} onuse={use} />
      {:else if item.kind === "season"}
        <p>{item.reason.kind === "seasonNotListed" ? "It has a number that TMDB does not know for this show. Keep it, or choose the right one." : "Its name does not say which season it is."}</p>
        <div class="choices" role="toolbar" tabindex="-1" aria-label="Season" onkeydown={onchoicekey}>
          {#each seasonChoices(show) as number (number)}
            <button class="choice mova-btn mova-ring" disabled={busy} onclick={() => placeFolder(number)}>Season {number}</button>
          {/each}
          <button class="choice mova-btn mova-ring" disabled={busy} onclick={() => placeFolder(0)}>Specials</button>
          <button class="choice mova-btn mova-ring" disabled={busy} onclick={() => placeFolder("out")}>Not part of the show</button>
        </div>
      {:else if item.kind === "loose"}
        <p>They are next to the season folders, not inside one.</p>
        <div class="files">
          {#each item.files as file (file.key)}
            <div class="mv-field file">
              <span class="mv-folder"><span class="icon"><Icon name="film" size={26} /></span><span>{file.name}</span></span>
              <div class="pick"><SeasonPick place={places[file.key] ?? null} seasons={seasonChoices(show)} label="Season of {file.name}" edited={file.key in places} onpick={(place) => (places[file.key] = place)} /></div>
            </div>
          {/each}
        </div>
      {:else}
        <p>Their file names have no number, so these are the free ones in order. Change what is wrong.</p>
        <div class="files">
          {#each item.files as file (file.key)}
            <label class="mv-field file">
              <span class="mv-folder"><span class="icon"><Icon name="film" size={26} /></span><span>{file.name}</span></span>
              <span class="number">Episode <input class="mova-well" inputmode="numeric" maxlength="4" aria-label="Number of {file.name}" bind:value={numbers[file.key]} onkeydown={(event) => event.key === "Enter" && numbersReady && saveNumbers()} /></span>
            </label>
          {/each}
        </div>
      {/if}
    {/key}
    <div class="rv-foot">
      {#if asksMatch}
        <button class="mova-btn mova-btn--primary mova-ring" disabled={busy || !match} onclick={() => match && use(match)}><Icon name="check" />Use this match</button>
        <button class="mova-btn mova-ring" disabled={busy} onclick={keepName}>Not on TMDB: keep the folder name</button>
      {:else if item.kind === "loose"}
        <button class="mova-btn mova-btn--primary mova-ring" disabled={busy || placed.length === 0} onclick={savePlaces}><Icon name="check" />Save seasons</button>
      {:else if item.kind === "episodes"}
        <button class="mova-btn mova-btn--primary mova-ring" disabled={busy || !numbersReady} onclick={saveNumbers}><Icon name="check" />Save numbers</button>
      {/if}
      <span class="gap"></span>
      {#if items.length > 1}<button class="mova-btn mova-btn--quiet mova-ring" onclick={skip}>Skip for now</button>{/if}
    </div>
  </section>
{:else if library.loaded}
  <EmptyShelf icon="confirm" title="Nothing to review">Every movie, show and episode has its place.</EmptyShelf>
{/if}

<style>
  .rv-head {
    /* In the window's corner, where the other screens have Continue. */
    top: calc(40px - var(--bleed-y));
  }
  .rv-list {
    max-height: 760px;
    margin: -8px;
    padding: 8px;
    overflow-y: auto;
    scrollbar-width: none;
  }
  .rv-item {
    flex: none;
    width: 100%;
    margin: 0;
    color: inherit;
    text-align: left;
    cursor: pointer;
    outline: none;
    transition: border-color var(--duration-fast) var(--ease-out);
  }
  .rv-item:hover {
    border-color: rgba(220, 205, 255, 0.35);
  }
  /* The violet frame is the focus ring; without the focus only the light stays. */
  .rv-item.is-selected:not(:focus-visible) {
    border-color: rgba(214, 195, 255, 0.4);
    box-shadow: none;
  }
  .rv-panel {
    /* Not a blur over all that moves behind it. */
    backdrop-filter: none;
    background: linear-gradient(180deg, var(--glass-shine) 0%, rgba(255, 255, 255, 0) 38%), var(--glass-strong);
    overflow: clip;
  }
  h2 {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    padding: 0 10px 4px 0;
  }
  p {
    margin: 0 0 20px;
    font-size: 18px;
    line-height: 26px;
    font-weight: 600;
    color: var(--text-muted);
  }
  .choices {
    display: flex;
    flex-wrap: wrap;
    gap: 14px;
    max-height: 480px;
    margin: -8px;
    padding: 8px;
    overflow-y: auto;
    outline: none;
  }
  .choice {
    height: 60px;
    padding: 0 28px;
    font-size: 19px;
  }
  .files {
    max-height: 480px;
    margin: 0 -8px;
    padding: 4px 8px;
    overflow-y: auto;
    scrollbar-width: none;
  }
  .file {
    min-height: 76px;
    justify-content: space-between;
  }
  .icon {
    display: inline-flex;
    color: var(--accent-hi);
  }
  .pick {
    flex: none;
    width: 280px;
  }
  .number {
    display: flex;
    align-items: center;
    gap: 12px;
    flex: none;
    font-weight: 700;
    color: var(--text-muted);
  }
  input {
    width: 88px;
    height: 46px;
    border-radius: 14px;
    outline: none;
    text-align: center;
    color: var(--text);
    font-family: var(--font-ui);
    font-size: 20px;
    font-weight: 800;
    user-select: text;
  }
  .file:focus-within {
    border-color: rgba(214, 195, 255, 0.85);
    box-shadow: 0 0 0 3px rgba(185, 155, 255, 0.5);
  }
  .gap {
    flex: 1;
  }
</style>
