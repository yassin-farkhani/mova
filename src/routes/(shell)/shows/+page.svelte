<script lang="ts">
  import { imageUrl } from "#lib/api/images.ts";
  import type { Entry, Show } from "#lib/api/library.ts";
  import { episodeCode, showLabel, showMeta } from "#lib/library/describe.ts";
  import { library } from "#lib/library/library.svelte.ts";
  import { newSince } from "#lib/library/movies.ts";
  import { showsPlace as place } from "#lib/library/places.svelte.ts";
  import { arrangeShows, fitsShow, newEpisodes, SHOW_FILTERS, SHOW_SORTS, showKeys, showShare } from "#lib/library/shows.ts";
  import { nextEpisode } from "#lib/library/watching.ts";
  import LibraryShelf from "#lib/shelf/LibraryShelf.svelte";
  import type { ShelfItem } from "#lib/shelf/ShelfTile.svelte";

  type ShowEntry = Extract<Entry, { kind: "show" }>;

  const shows = $derived(library.all.shows);
  const since = $derived(newSince(library.all, Date.now() / 1000));
  const filters = $derived(SHOW_FILTERS.map((f) => ({ ...f, count: shows.filter((show) => fitsShow(show, f.id)).length })));
  const entries: ShowEntry[] = $derived(arrangeShows(shows, place.filter, place.sort).map((show) => ({ kind: "show", ...show })));

  function badgeOf(show: Show): ShelfItem["badge"] {
    if (showKeys(show).some((key) => library.toReview.has(key))) return { text: "Review", tone: "orange" };
    const fresh = newEpisodes(show, since);
    if (fresh === 0) return undefined;
    // All of a show that has just arrived is new, not a number of episodes.
    return { text: show.addedAt > since ? "New" : `${fresh} new`, tone: "lime" };
  }

  function toItem(show: ShowEntry): ShelfItem {
    const next = nextEpisode(show);
    return {
      id: show.key,
      title: show.title.value,
      poster: imageUrl(show.poster),
      backdrop: imageUrl(show.backdrop),
      badge: badgeOf(show),
      meta: showMeta(show),
      progress: showShare(show),
      progressText: next && episodeCode(next.season, next.episode)?.replace(" ", " · "),
      ...showLabel(show),
    };
  }
</script>

<LibraryShelf
  name="Shows"
  icon="library"
  path="/shows"
  {entries}
  {toItem}
  {place}
  {filters}
  sorts={SHOW_SORTS}
  empty={{ icon: "library", title: "No shows yet", text: "Give each show its own folder in the Shows folder and it shows up here." }}
  emptyFilter={(filter) =>
    filter === "miniseries"
      ? { icon: "library", title: "No miniseries", text: "A show without season folders is a miniseries." }
      : filter === "watching"
        ? { icon: "continue-watching", title: "Nothing you are watching", text: "Shows you start and have not finished stay here." }
        : { icon: "unwatched", title: "No unwatched shows", text: "Press Esc to see all shows." }}
/>
