<script lang="ts">
  // Half-watched movies and the next episode of each show, last played first.
  import { onMount } from "svelte";
  import { goto } from "$app/navigation";
  import { imageUrl } from "#lib/api/images.ts";
  import { continueLabel, episodeCode, formatLength } from "#lib/library/describe.ts";
  import { library } from "#lib/library/library.svelte.ts";
  import { continuePlace as place } from "#lib/library/places.svelte.ts";
  import { inProgress, resumePoint, timeLeft, watchedShare, type InProgress } from "#lib/library/watching.ts";
  import { openLayer, plainKey } from "#lib/nav/layers.svelte.ts";
  import { play } from "#lib/player/playing.svelte.ts";
  import EmptyShelf from "#lib/shelf/EmptyShelf.svelte";
  import Shelf from "#lib/shelf/Shelf.svelte";
  import type { ShelfItem } from "#lib/shelf/ShelfTile.svelte";

  let shelf: Shelf | undefined = $state();

  const list = $derived(inProgress(library.all));
  const items = $derived(list.map(toItem));
  const selected = $derived(place.indexIn(list.map((item) => item.key)));
  const current: InProgress | undefined = $derived(list[selected]);

  const fileOf = (item: InProgress) => (item.kind === "movie" ? item.entry.file : item.next.episode.file);

  function toItem(item: InProgress): ShelfItem {
    const file = fileOf(item);
    const left = timeLeft(file);
    const progress = watchedShare(file);
    return {
      id: item.key,
      title: item.title,
      poster: imageUrl(item.poster),
      backdrop: imageUrl(item.entry.backdrop),
      meta: (item.kind === "show" && episodeCode(item.next.season, item.next.episode)) || (left === undefined ? "" : `${formatLength(left)} left`),
      progress,
      progressText: progress === undefined ? undefined : `${Math.round(progress)}%`,
      ...continueLabel(item),
    };
  }

  function start(item: InProgress | undefined) {
    const file = item && fileOf(item);
    if (!file) return;
    const from = { path: file.path, start: resumePoint(file), back: "Continue" };
    if (item.kind === "movie") {
      void play({ ...from, title: item.title, meta: item.entry.year.value?.toString() });
    } else {
      const code = episodeCode(item.next.season, item.next.episode);
      void play({ ...from, title: item.next.episode.title.value, meta: code ? `${item.title} · ${code}` : item.title });
    }
  }
  const details = () => current && void goto(`/${current.kind === "movie" ? "movies" : "shows"}/${encodeURIComponent(current.key)}`);

  onMount(() =>
    openLayer({
      hints: () => ({
        left: current ? [{ key: "I", text: "Details", run: details }] : [],
        right: current ? [{ key: "Enter", text: resumePoint(fileOf(current)) === undefined ? "Play" : "Resume", run: () => start(current) }] : [],
      }),
      focus: () => shelf?.focus(),
      onkey(event) {
        if (shelf?.onkey(event)) return true;
        if (plainKey(event) !== "i" || !current) return false;
        details();
        return true;
      },
    }),
  );
</script>

{#if items.length > 0}
  <Shelf bind:this={shelf} {items} {selected} label="Continue watching" onselect={(index) => place.select(items[index].id, index)} onopen={(item) => start(list.find((entry) => entry.key === item.id))} />
{:else if library.loaded}
  <EmptyShelf icon="continue-watching" title="Nothing in progress">What you start watching waits here.</EmptyShelf>
{/if}
