<script lang="ts">
  import { imageUrl } from "#lib/api/images.ts";
  import { fileTracks, type MovieEntry } from "#lib/api/library.ts";
  import { movieLabel, plural, sagaLabel, videoQuality } from "#lib/library/describe.ts";
  import { library } from "#lib/library/library.svelte.ts";
  import { MOVIE_SORTS, newMovies, newSince, sortMovies } from "#lib/library/movies.ts";
  import { moviesPlace as place } from "#lib/library/places.svelte.ts";
  import { moviesOf, watchedShare } from "#lib/library/watching.ts";
  import { notify } from "#lib/nav/notice.svelte.ts";
  import LibraryShelf from "#lib/shelf/LibraryShelf.svelte";
  import type { ShelfItem } from "#lib/shelf/ShelfTile.svelte";

  const movies = $derived(library.all.movies);
  const since = $derived(newSince(library.all, Date.now() / 1000));
  const entries = $derived(sortMovies(movies, place.sort));

  /** "4K HEVC" by file, asked for when a movie is selected. */
  let qualities: Record<string, string | undefined> = $state({});
  function readQuality(entry: MovieEntry | undefined) {
    const path = entry?.kind === "movie" ? entry.file?.path : undefined;
    if (!path || path in qualities) return;
    fileTracks(path).then((tracks) => (qualities[path] = videoQuality(tracks)), notify);
  }

  function badgeOf(entry: MovieEntry): ShelfItem["badge"] {
    if (moviesOf(entry).some((m) => library.toReview.has(m.key))) return { text: "Review", tone: "orange" };
    const fresh = newMovies(entry, since);
    if (fresh === 0) return undefined;
    return { text: entry.kind === "saga" ? `${fresh} new` : "New", tone: "lime" };
  }

  function toItem(entry: MovieEntry): ShelfItem {
    const base = {
      id: entry.key,
      title: entry.title.value,
      poster: imageUrl(entry.poster),
      backdrop: imageUrl(entry.backdrop),
      badge: badgeOf(entry),
    };
    if (entry.kind === "saga") {
      const count = entry.movies.length;
      return { ...base, saga: count, meta: plural(count, "movie"), ...sagaLabel(entry) };
    }
    const progress = watchedShare(entry.file);
    return {
      ...base,
      meta: entry.year.value?.toString() ?? "",
      progress,
      progressText: progress === undefined ? undefined : `${Math.round(progress)}%`,
      ...movieLabel(entry, entry.file ? qualities[entry.file.path] : undefined),
    };
  }
</script>

<LibraryShelf
  name="Movies"
  icon="all-films"
  path="/movies"
  {entries}
  {toItem}
  {place}
  sorts={MOVIE_SORTS}
  empty={{ icon: "all-films", title: "No movies yet", text: "Put your movies in the Movies folder and they show up here." }}
  onselected={readQuality}
/>
