<script lang="ts">
  import { onMount } from "svelte";
  import { goto } from "$app/navigation";
  import { imageUrl } from "#lib/api/images.ts";
  import { fileTracks, rescan, type MovieEntry } from "#lib/api/library.ts";
  import { openMovaFolder } from "#lib/api/settings.ts";
  import EmptyShelf from "#lib/shelf/EmptyShelf.svelte";
  import Shelf from "#lib/shelf/Shelf.svelte";
  import ShelfPill from "#lib/shelf/ShelfPill.svelte";
  import type { ShelfItem } from "#lib/shelf/ShelfTile.svelte";
  import { movieLabel, plural, sagaLabel, videoQuality } from "#lib/library/describe.ts";
  import { library } from "#lib/library/library.svelte.ts";
  import { arrangeMovies, countIn, filterCount, following, MOVIE_FILTERS, MOVIE_SORTS, newSince, type MovieFilter } from "#lib/library/movies.ts";
  import { moviesPlace as place } from "#lib/library/places.svelte.ts";
  import { moviesOf, watchedShare } from "#lib/library/watching.ts";
  import { openLayer, plainKey } from "#lib/nav/layers.svelte.ts";
  import { notify } from "#lib/nav/notice.svelte.ts";
  import EditPanel from "#lib/panels/EditPanel.svelte";
  import MenuPanel, { type MenuOption } from "#lib/panels/MenuPanel.svelte";
  import ShortcutsDialog from "#lib/panels/ShortcutsDialog.svelte";

  let shelf: Shelf | undefined = $state();
  let panel: "menu" | "edit" | "help" | null = $state(null);

  const movies = $derived(library.all.movies);
  const since = $derived(newSince(library.all, Date.now() / 1000));
  const filters = $derived(MOVIE_FILTERS.map((f) => ({ ...f, count: filterCount(movies, f.id, since) })));
  const filter = $derived(filters.find((f) => f.id === place.filter) ?? filters[0]);
  const entries = $derived(arrangeMovies(movies, place.filter, place.sort, since));
  const selected = $derived(place.indexIn(entries.map((entry) => entry.key)));
  const current: MovieEntry | undefined = $derived(entries[selected]);

  /** "4K HEVC" by file, asked for when a movie is selected. */
  let qualities: Record<string, string | undefined> = $state({});
  $effect(() => {
    const path = current?.kind === "movie" ? current.file?.path : undefined;
    if (!path || path in qualities) return;
    fileTracks(path).then((tracks) => (qualities[path] = videoQuality(tracks)), notify);
  });

  function badgeOf(entry: MovieEntry): ShelfItem["badge"] {
    if (moviesOf(entry).some((m) => library.toReview.has(m.key))) return { text: "Review", tone: "orange" };
    const fresh = countIn(entry, "new", since);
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
  const items = $derived(entries.map(toItem));

  const open = (key: string) => void goto(`/movies/${encodeURIComponent(key)}`);
  const pick = (id: MovieFilter) => (place.filter = id);
  const nextFilter = () => pick(following(MOVIE_FILTERS, place.filter).id);
  const sort = $derived(MOVIE_SORTS.find((s) => s.id === place.sort) ?? MOVIE_SORTS[0]);

  /** Leaves the menu before doing something that shows elsewhere. */
  const andClose = (action: () => unknown) => () => {
    panel = null;
    void action();
  };

  const options: MenuOption[] = $derived([
    { icon: "sort", label: "Sort movies", value: sort.label, run: () => (place.sort = following(MOVIE_SORTS, place.sort).id) },
    { icon: "filter", label: "Filter movies", value: filter.label, run: nextFilter },
    { icon: "add-folder", label: "Add folder", run: andClose(() => openMovaFolder().catch(notify)) },
    { icon: "rescan-library", label: "Rescan library", run: andClose(() => rescan().catch(notify)) },
    { icon: "review-matches", label: "Review matches", count: library.review.length, run: () => void goto("/review") },
    {
      icon: "edit-metadata",
      label: current ? `Edit ${current.title.value}` : "Edit movie",
      disabled: !current,
      run: () => (panel = "edit"),
    },
  ]);

  onMount(() =>
    openLayer({
      hints: () => ({
        left: [
          ...(place.filter === "all" ? [] : [{ key: "Esc", text: "All movies", run: () => pick("all") }]),
          ...(current ? [{ key: "I", text: "Details", run: () => open(current.key) }] : []),
        ],
        right: [
          ...(current ? [{ key: "Enter", text: current.kind === "saga" ? "Open saga" : "Open", run: () => open(current.key) }] : []),
          { key: "M", text: "Menu", run: () => (panel = "menu") },
        ],
      }),
      focus: () => shelf?.focus(),
      onkey(event) {
        if (shelf?.onkey(event)) return true;
        switch (plainKey(event)) {
          case "f":
            nextFilter();
            return true;
          case "m":
            panel = "menu";
            return true;
          case "i":
            if (current) open(current.key);
            return true;
          case "Escape":
            if (place.filter === "all") return false;
            pick("all");
            return true;
          default:
            return false;
        }
      },
    }),
  );
</script>

<ShelfPill {filters} current={place.filter} label="Filter movies" onpick={pick} />

{#if items.length > 0}
  <Shelf bind:this={shelf} {items} {selected} label="Movies" onselect={(index) => place.select(items[index].id, index)} onopen={(item) => open(item.id)} />
{:else if library.loaded}
  {#if place.filter !== "all"}
    <EmptyShelf icon={place.filter === "sagas" ? "sagas" : "unwatched"} title={place.filter === "sagas" ? "No sagas" : `No ${filter.label.toLowerCase()} movies`}>
      {place.filter === "sagas" ? "A folder with two or more movies becomes a saga." : "Press Esc to see all movies."}
    </EmptyShelf>
  {:else if !library.scan.running}
    <EmptyShelf icon="all-films" title="No movies yet" action="Open the Mova folder" onaction={() => void openMovaFolder().catch(notify)}>
      Put your movies in the Movies folder and they show up here.
    </EmptyShelf>
  {/if}
{/if}

{#if panel === "menu"}
  <MenuPanel
    name="Movies"
    title={filter.label}
    icon="/brand/icons/all-films.png"
    posters={items.flatMap((item) => item.poster ?? []).slice(0, 5)}
    {options}
    onhelp={() => (panel = "help")}
    onclose={() => (panel = null)}
  />
{:else if panel === "edit" && current}
  <EditPanel entry={current} onclose={() => (panel = null)} />
{:else if panel === "help"}
  <ShortcutsDialog onclose={() => (panel = null)} />
{/if}
