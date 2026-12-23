<script lang="ts">
  // One movie: what TMDB and the owner say, and what is in the file
  // (design/mockups/movie.html).
  import { onMount } from "svelte";
  import { goto } from "$app/navigation";
  import { imageUrl } from "#lib/api/images.ts";
  import { fileTracks, type Movie, type Track } from "#lib/api/library.ts";
  import { audioFacts, fileFacts, formatLength, movieLength, subtitleFacts, videoFacts, videoQuality } from "#lib/library/describe.ts";
  import { library } from "#lib/library/library.svelte.ts";
  import { isStarted, isWatched, resumePoint } from "#lib/library/watching.ts";
  import { openLayer, plainKey } from "#lib/nav/layers.svelte.ts";
  import { notify } from "#lib/nav/notice.svelte.ts";
  import { enterZone, zoneKey } from "#lib/nav/zones.ts";
  import { formatTime } from "#lib/player/format.ts";
  import { play } from "#lib/player/playing.svelte.ts";
  import EditPanel from "#lib/panels/EditPanel.svelte";
  import PageInfo, { toChips, type Action } from "./PageInfo.svelte";
  import PageMenu from "./PageMenu.svelte";
  import PagePoster from "./PagePoster.svelte";

  let { movie, back }: { movie: Movie; back: { text: string; path: string } } = $props();

  let panel: "menu" | "edit" | null = $state(null);
  let row: HTMLElement | undefined = $state();
  let tracks: Track[] = $state.raw([]);

  const file = $derived(movie.file);
  const path = $derived(file?.path);
  // Asked again when the library changes: a file is read some time after it is found.
  const read = $derived(file?.duration);
  $effect(() => {
    void read;
    if (path) fileTracks(path).then((found) => (tracks = found), notify);
  });

  const title = $derived(movie.title.value);
  const resume = $derived(resumePoint(file));
  const length = $derived(movieLength(movie));
  const chips = $derived(
    toChips([
      { text: movie.year.value?.toString() },
      { text: movie.genres[0] },
      { text: length === undefined ? undefined : formatLength(length) },
      { text: videoQuality(tracks) },
      { text: movie.tmdbId === null ? undefined : "TMDB", tone: "accent" },
      { text: library.toReview.has(movie.key) ? "Review" : undefined, tone: "orange" },
      { text: isWatched(file) ? "Watched" : undefined, tone: "success" },
    ]),
  );

  const start = (at?: number) => path && void play(path, title, at);
  const edit = () => (panel = "edit");
  const actions: Action[] = $derived([
    ...(path ? [{ text: resume === undefined ? "Play" : `Resume from ${formatTime(resume)}`, icon: "play" as const, primary: true, run: () => start(resume) }] : []),
    ...(path && resume !== undefined ? [{ text: "Play from start", icon: "refresh" as const, run: () => start() }] : []),
    { text: "Edit movie", icon: "pencil", run: edit },
  ]);

  const cards = $derived(
    file
      ? [
          { icon: "play", name: "Video", facts: videoFacts(tracks) },
          { icon: "audio-tracks", name: "Audio", facts: audioFacts(tracks) },
          { icon: "subtitles", name: "Subtitles", facts: subtitleFacts(tracks) },
          { icon: "add-folder", name: "File", facts: fileFacts(file, movie.addedAt), code: true },
        ]
      : [],
  );

  const goBack = () => void goto(back.path);
  const zones = [{ root: () => row }];

  onMount(() => {
    enterZone(zones[0]);
    return openLayer({
      hints: () => ({
        left: [
          { key: "Esc", text: "Back", run: goBack },
          { key: "E", text: "Edit", run: edit },
        ],
        right: [
          ...(path ? [{ key: "Enter", text: resume === undefined ? "Play" : "Resume", run: () => start(resume) }] : []),
          { key: "M", text: "Menu", run: () => (panel = "menu") },
        ],
      }),
      back: () => ({ text: back.text, run: goBack }),
      focus: () => enterZone(zones[0]),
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

<PageInfo {title} backdrop={imageUrl(movie.backdrop)} {chips} overview={movie.overview.value} lines={5} {actions} bind:row>
  {#snippet art()}<PagePoster src={imageUrl(movie.poster)} {title} />{/snippet}
</PageInfo>

<div class="mp-details">
  {#each cards as { icon, name, facts, code }, i (name)}
    <div class="mp-card mova-glass rise" style:--delay="{180 + i * 50}ms">
      <h3><img class="mova-gicon" src="/brand/icons/{icon}.png" width="40" height="40" alt="" draggable="false" />{name}</h3>
      <p>
        {#if code}<code>{facts.main}</code>{:else}{facts.main}{/if}<br /><small>{facts.more}</small>
      </p>
    </div>
  {/each}
</div>

{#if panel === "menu"}
  <PageMenu entry={movie} name="Movie" resets={isStarted(file) ? [{ text: "Reset", key: movie.key }] : []} onedit={edit} onclose={() => (panel = null)} />
{:else if panel === "edit"}
  <EditPanel entry={{ kind: "movie", ...movie }} onclose={() => (panel = null)} />
{/if}

<style>
  .mp-card {
    /* Four large blurs that would follow the page as it rises. */
    backdrop-filter: none;
    background: linear-gradient(180deg, var(--glass-shine) 0%, rgba(255, 255, 255, 0) 38%), var(--glass-strong);
  }
  .mp-card p {
    overflow-wrap: anywhere;
  }
</style>
