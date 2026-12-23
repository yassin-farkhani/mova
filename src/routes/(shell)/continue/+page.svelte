<script lang="ts">
  // Half-watched movies and the next episode of each show, last played first.
  import { onMount } from "svelte";
  import { goto } from "$app/navigation";
  import { imageUrl } from "#lib/api/images.ts";
  import { continueLabel, episodeCode, formatLength } from "#lib/library/describe.ts";
  import { library } from "#lib/library/library.svelte.ts";
  import { continuePlace as place } from "#lib/library/places.svelte.ts";
  import { inProgress, isStarted, resumePoint, timeLeft, watchedShare, type InProgress } from "#lib/library/watching.ts";
  import { openLayer, plainKey } from "#lib/nav/layers.svelte.ts";
  import { removeFromContinue } from "#lib/api/playback.ts";
  import { notify } from "#lib/nav/notice.svelte.ts";
  import MenuPanel, { type MenuOption } from "#lib/panels/MenuPanel.svelte";
  import ResetDialog from "#lib/panels/ResetDialog.svelte";
  import ShortcutsDialog from "#lib/panels/ShortcutsDialog.svelte";
  import { play } from "#lib/player/playing.svelte.ts";
  import EmptyShelf from "#lib/shelf/EmptyShelf.svelte";
  import Shelf from "#lib/shelf/Shelf.svelte";
  import type { ShelfItem } from "#lib/shelf/ShelfTile.svelte";

  let shelf: Shelf | undefined = $state();
  let panel: "menu" | "reset" | "help" | null = $state(null);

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
    if (file) void play(file.path, "Continue", resumePoint(file));
  }
  const details = () => current && void goto(`/${current.kind === "movie" ? "movies" : "shows"}/${encodeURIComponent(current.key)}`);

  function playFromStart() {
    const file = current && fileOf(current);
    panel = null;
    if (file) void play(file.path, "Continue");
  }

  function remove() {
    panel = null;
    if (current) removeFromContinue(current.key).catch(notify);
  }

  /** The next episode of a show has progress of its own only when it is halfway. */
  const resets = $derived.by(() => {
    if (!current) return [];
    if (current.kind === "movie") return [{ text: "Reset", key: current.key }];
    const { episode } = current.next;
    return [...(isStarted(episode.file) ? [{ text: "This episode", key: episode.key }] : []), { text: "Whole show", key: current.key }];
  });

  const options: MenuOption[] = $derived([
    { icon: "refresh", label: "Play from start", run: playFromStart },
    { icon: "details", label: "Details", run: details },
    { icon: "close", label: "Remove from Continue", run: remove },
    { icon: "unwatched", label: "Reset progress", run: () => (panel = "reset") },
  ]);

  onMount(() =>
    openLayer({
      hints: () => ({
        left: [],
        right: current ? [{ key: "Enter", text: resumePoint(fileOf(current)) === undefined ? "Play" : "Resume", run: () => start(current) }, { key: "M", text: "Menu", run: () => (panel = "menu") }] : [],
      }),
      focus: () => shelf?.focus(),
      onkey(event) {
        if (shelf?.onkey(event)) return true;
        if (!current) return false;
        if (plainKey(event) !== "m") return false;
        panel = "menu";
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

{#if panel === "menu" && current}
  <MenuPanel
    name="Continue"
    title={current.title}
    icon="/brand/icons/continue-watching.png"
    posters={[imageUrl(current.poster)].filter((p) => p !== undefined)}
    {options}
    onhelp={() => (panel = "help")}
    onclose={() => (panel = null)}
  />
{:else if panel === "reset" && current}
  <ResetDialog title={current.title} choices={resets} onclose={() => (panel = null)} />
{:else if panel === "help"}
  <ShortcutsDialog onclose={() => (panel = null)} />
{/if}
