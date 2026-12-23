<script lang="ts" module>
  export interface Empty {
    icon: string;
    title: string;
    text: string;
  }
</script>

<script lang="ts" generics="T extends Entry, S extends string">
  // A section of the library as a shelf: Movies and Shows, with their orders,
  // menu and keys.
  import { onMount } from "svelte";
  import { goto } from "$app/navigation";
  import { rescan, type Entry } from "#lib/api/library.ts";
  import { openMovaFolder } from "#lib/api/settings.ts";
  import { library } from "#lib/library/library.svelte.ts";
  import { following } from "#lib/library/movies.ts";
  import type { Place } from "#lib/library/places.svelte.ts";
  import { hasProgress } from "#lib/library/watching.ts";
  import { openLayer, plainKey } from "#lib/nav/layers.svelte.ts";
  import { notify } from "#lib/nav/notice.svelte.ts";
  import { askToQuit } from "#lib/nav/quit.svelte.ts";
  import EditPanel from "#lib/panels/EditPanel.svelte";
  import MenuPanel, { type MenuOption } from "#lib/panels/MenuPanel.svelte";
  import ResetDialog from "#lib/panels/ResetDialog.svelte";
  import ShortcutsDialog from "#lib/panels/ShortcutsDialog.svelte";
  import EmptyShelf from "./EmptyShelf.svelte";
  import Shelf from "./Shelf.svelte";
  import type { ShelfItem } from "./ShelfTile.svelte";

  let {
    name,
    icon,
    path,
    entries,
    toItem,
    place,
    sorts,
    empty,
    onselected,
  }: {
    /** "Movies" */
    name: string;
    /** The large icon of its menu. */
    icon: string;
    /** Where the pages of its titles are: "/movies". */
    path: string;
    /** In order. */
    entries: readonly T[];
    toItem: (entry: T) => ShelfItem;
    place: Place<S>;
    sorts: readonly { id: S; label: string }[];
    /** When there is nothing at all. */
    empty: Empty;
    onselected?: (entry: T | undefined) => void;
  } = $props();

  let shelf: Shelf | undefined = $state();
  let panel: "menu" | "edit" | "reset" | "help" | null = $state(null);

  const noun = $derived(name.toLowerCase());
  const sort = $derived(sorts.find((s) => s.id === place.sort) ?? sorts[0]);
  const items = $derived(entries.map(toItem));
  const selected = $derived(place.indexIn(entries.map((entry) => entry.key)));
  const current: T | undefined = $derived(entries[selected]);
  $effect(() => onselected?.(current));

  const open = (key: string) => void goto(`${path}/${encodeURIComponent(key)}`);

  /** Leaves the menu before doing something that shows elsewhere. */
  const andClose = (action: () => Promise<unknown>) => () => {
    panel = null;
    action().catch(notify);
  };

  const options: MenuOption[] = $derived([
    { icon: "sort", label: `Sort ${noun}`, value: sort.label, run: () => (place.sort = following(sorts, place.sort).id) },
    { icon: "add-folder", label: "Add folder", run: andClose(openMovaFolder) },
    { icon: "rescan-library", label: "Rescan library", run: andClose(rescan) },
    { icon: "review-matches", label: "Review matches", count: library.review.length, run: () => void goto("/review") },
    { icon: "edit-metadata", label: current ? `Edit ${current.title.value}` : "Edit", disabled: !current, run: () => (panel = "edit") },
    { icon: "unwatched", label: "Reset progress", disabled: !current || !hasProgress(current), run: () => (panel = "reset") },
  ]);

  onMount(() =>
    openLayer({
      hints: () => ({
        // The other sections go back to Movies first.
        left: path === "/movies" ? [{ key: "Esc", text: "Quit", run: askToQuit }] : [],
        right: [
          ...(current ? [{ key: "Enter", text: current.kind === "saga" ? "Open saga" : "Open", run: () => open(current.key) }] : []),
          { key: "M", text: "Menu", run: () => (panel = "menu") },
        ],
      }),
      focus: () => shelf?.focus(),
      onkey(event) {
        if (shelf?.onkey(event)) return true;
        if (plainKey(event) !== "m") return false;
        panel = "menu";
        return true;
      },
    }),
  );
</script>

{#if items.length > 0}
  <Shelf bind:this={shelf} {items} {selected} label={name} onselect={(index) => place.select(items[index].id, index)} onopen={(item) => open(item.id)} />
{:else if library.loaded}
  {#if library.scan.running}
    <EmptyShelf icon="rescan-library" title="Reading your folders">Your {noun} show up here as Mova finds them.</EmptyShelf>
  {:else if library.scan.problem}
    <EmptyShelf icon="add-folder" title="Your library could not be read" action="Open Settings" onaction={() => void goto("/settings")}>{library.scan.problem}</EmptyShelf>
  {:else}
    <EmptyShelf icon={empty.icon} title={empty.title} action="Open the Mova folder" onaction={() => void openMovaFolder().catch(notify)}>{empty.text}</EmptyShelf>
  {/if}
{/if}

{#if panel === "menu"}
  <MenuPanel
    name="Library"
    title={name}
    icon="/brand/icons/{icon}.png"
    posters={items.flatMap((item) => item.poster ?? []).slice(0, 5)}
    {options}
    onhelp={() => (panel = "help")}
    onclose={() => (panel = null)}
  />
{:else if panel === "edit" && current}
  <EditPanel entry={current} onclose={() => (panel = null)} />
{:else if panel === "reset" && current}
  <ResetDialog title={current.title.value} choices={[{ text: "Reset", key: current.key }]} onclose={() => (panel = null)} />
{:else if panel === "help"}
  <ShortcutsDialog onclose={() => (panel = null)} />
{/if}
