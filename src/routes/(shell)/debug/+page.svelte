<script lang="ts">
  // Temporary: the library as text, to check phase 2 against the real folder.
  import { onMount } from "svelte";
  import {
    getLibrary,
    onLibraryChanged,
    onScanProgress,
    rescan,
    scanStatus,
    type Episode,
    type Info,
    type Library,
    type Movie,
    type ScanStatus,
    type VideoFile,
  } from "#lib/api/library.ts";
  import { getReviewList, reasonText, type ReviewItem } from "#lib/api/review.ts";

  let library: Library | undefined = $state();
  let review: ReviewItem[] = $state([]);
  let status: ScanStatus | undefined = $state();
  let error = $state("");

  async function load() {
    try {
      [library, review, status] = await Promise.all([getLibrary(), getReviewList(), scanStatus()]);
    } catch (reason) {
      error = String(reason);
    }
  }

  onMount(() => {
    void load();
    const stops = [onLibraryChanged(() => void load()), onScanProgress((s) => (status = s))];
    return () => stops.forEach((stop) => void stop.then((f) => f()));
  });

  const time = (file: VideoFile | null) => {
    if (!file?.duration) return "unreadable";
    const minutes = Math.round(file.duration / 60);
    return minutes ? `${minutes} min` : `${Math.round(file.duration)} s`;
  };
  const line = (i: Info) =>
    `${i.title.value} (${i.year.value ?? "no year"}) · ${i.matchState ? `TMDB ${i.matchState}` : "not matched"} · ${i.poster ? "poster" : "no poster"} · ${i.folderName}`;
  const movieLine = (m: Movie) => `${line(m)} · ${time(m.file)}`;
  const episodeLine = (e: Episode) =>
    `${e.number ?? "?"}${e.numberEnd ? `–${e.numberEnd}` : ""}. ${e.title.value} · ${time(e.file)}${e.still ? "" : " · no still"}`;

  const counts = $derived.by(() => {
    if (!library) return "";
    const sagas = library.movies.filter((m) => m.kind === "saga");
    const movies = library.movies.length - sagas.length + sagas.reduce((n, s) => n + s.movies.length, 0);
    const seasons = library.shows.flatMap((s) => s.seasons);
    const episodes = seasons.reduce((n, s) => n + s.episodes.length, 0);
    return `${movies} movies (${sagas.length} sagas) · ${library.shows.length} shows · ${seasons.length} seasons · ${episodes} episodes · ${review.length} to review`;
  });
</script>

<div class="debug">
  <h1 class="type-display-lg">Library as text</h1>
  <p>
    {counts}
    {#if status}
      · {status.running ? `Scanning · ${status.done} of ${status.total}` : "Up to date"}
      {#if status.seconds}· last scan took {status.seconds.toFixed(1)} s{/if}
    {/if}
    <button class="mova-btn mova-ring" onclick={() => void rescan()}>Rescan</button>
  </p>
  {#if status?.problem || error}<p class="problem" role="alert">{status?.problem ?? error}</p>{/if}

  <h2>To review</h2>
  <ul>
    {#each review as item (item.kind + item.key)}
      <li>
        <b>{item.kind}</b> · {item.title} · {reasonText(item.reason)} · {item.folder}
        {#if item.candidates.length}<br />Candidates: {item.candidates.map((c) => `${c.title} (${c.year ?? "?"})`).join(", ")}{/if}
        {#if item.files.length}<br />Files: {item.files.map((f) => f.name).join(", ")}{/if}
      </li>
    {:else}<li>Nothing</li>{/each}
  </ul>

  <h2>Movies</h2>
  <ul>
    {#each library?.movies as entry (entry.key)}
      {#if entry.kind === "movie"}
        <li>{movieLine(entry)}</li>
      {:else}
        <li>
          <b>Saga</b> · {entry.title.value} · {entry.movies.length} movies
          <ul>{#each entry.movies as movie (movie.key)}<li>{movieLine(movie)}</li>{/each}</ul>
        </li>
      {/if}
    {/each}
  </ul>

  <h2>Shows</h2>
  <ul>
    {#each library?.shows as show (show.key)}
      <li>
        {line(show)}{show.miniseries ? " · miniseries" : ""}
        <ul>
          {#each show.seasons as season (season.number ?? season.keys[0])}
            <li>
              <details>
                <summary>{season.title.value} · {season.episodes.length} episodes, TMDB lists {season.tmdbEpisodes ?? "none"}</summary>
                <ul>{#each season.episodes as episode (episode.key)}<li>{episodeLine(episode)}</li>{/each}</ul>
              </details>
            </li>
          {/each}
          {#each show.loose as video (video.key)}<li>Not in a season: {video.folderName}</li>{/each}
        </ul>
      </li>
    {/each}
  </ul>
</div>

<style>
  .debug {
    position: absolute;
    inset: 130px 96px 150px;
    overflow: auto;
    user-select: text;
    font-size: 18px;
    line-height: 28px;
  }
  .problem {
    color: var(--danger);
  }
</style>
