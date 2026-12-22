<script lang="ts" module>
  export interface Empty {
    icon: string;
    title: string;
    text: string;
  }
</script>

<script lang="ts" generics="T extends Entry, F extends string, S extends string">
  // A section of the library as a shelf: Movies and Shows, with their filters,
  // orders, menu and keys.
  import { onMount } from "svelte";
  import { goto } from "$app/navigation";
  import { rescan, type Entry } from "#lib/api/library.ts";
  import { openMovaFolder } from "#lib/api/settings.ts";
  import { library } from "#lib/library/library.svelte.ts";
  import { following } from "#lib/library/movies.ts";
  import type { Place } from "#lib/library/places.svelte.ts";
  import { openLayer, plainKey } from "#lib/nav/layers.svelte.ts";
  import { notify } from "#lib/nav/notice.svelte.ts";
  import { askToQuit } from "#lib/nav/quit.svelte.ts";
  import EditPanel from "#lib/panels/EditPanel.svelte";
  import MenuPanel, { type MenuOption } from "#lib/panels/MenuPanel.svelte";
  import ShortcutsDialog from "#lib/panels/ShortcutsDialog.svelte";
  import EmptyShelf from "./EmptyShelf.svelte";
  import Shelf from "./Shelf.svelte";
  import ShelfPill from "./ShelfPill.svelte";
  import type { ShelfItem } from "./ShelfTile.svelte";

  let {
    name,
    icon,
    path,
    entries,
    toItem,
    place,
    filters,
    sorts,
    empty,
    emptyFilter,
    onselected,
  }: {
    /** "Movies" */
    name: string;
    /** The large icon of its menu. */
    icon: string;
    /** Where the pages of its titles are: "/movies". */
    path: string;
    /** Filtered and sorted. */
    entries: T[];
    toItem: (entry: T) => ShelfItem;
    place: Place<F, S>;
    /** The first one lets everything through. */
    filters: readonly { id: F; label: string; count: number }[];
    sorts: readonly { id: S; label: string }[];
    /** When there is nothing at all. */
    empty: Empty;
    /** When a filter leaves nothing. */
    emptyFilter: (filter: F) => Empty;
    onselected?: (entry: T | undefined) => void;
  } = $props();

  let shelf: Shelf | undefined = $state();
  let panel: "menu" | "edit" | "help" | null = $state(null);

  const noun = $derived(name.toLowerCase());
  const all = $derived(filters[0]);
  const filter = $derived(filters.find((f) => f.id === place.filter) ?? all);
  const sort = $derived(sorts.find((s) => s.id === place.sort) ?? sorts[0]);
  const items = $derived(entries.map(toItem));
  const selected = $derived(place.indexIn(entries.map((entry) => entry.key)));
  const current: T | undefined = $derived(entries[selected]);
  $effect(() => onselected?.(current));

  const open = (key: string) => void goto(`${path}/${encodeURIComponent(key)}`);
  const pick = (id: F) => (place.filter = id);
  const nextFilter = () => pick(following(filters, place.filter).id);

  /** Leaves the menu before doing something that shows elsewhere. */
  const andClose = (action: () => Promise<unknown>) => () => {
    panel = null;
    action().catch(notify);
  };

  const options: MenuOption[] = $derived([
    { icon: "sort", label: `Sort ${noun}`, value: sort.label, run: () => (place.sort = following(sorts, place.sort).id) },
    { icon: "filter", label: `Filter ${noun}`, value: filter.label, run: nextFilter },
    { icon: "add-folder", label: "Add folder", run: andClose(openMovaFolder) },
    { icon: "rescan-library", label: "Rescan library", run: andClose(rescan) },
    { icon: "review-matches", label: "Review matches", count: library.review.length, run: () => void goto("/review") },
    { icon: "edit-metadata", label: current ? `Edit ${current.title.value}` : "Edit", disabled: !current, run: () => (panel = "edit") },
  ]);

  onMount(() =>
    openLayer({
      hints: () => ({
        left: [
          ...(filter === all ? [] : [{ key: "Esc", text: all.label, run: () => pick(all.id) }]),
          // The other sections go back to Movies first.
          ...(filter === all && path === "/movies" ? [{ key: "Esc", text: "Quit", run: askToQuit }] : []),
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
          case "Escape":
            if (filter === all) return false;
            pick(all.id);
            return true;
          default:
            return false;
        }
      },
    }),
  );
</script>

<ShelfPill {filters} current={place.filter} label="Filter {noun}" onpick={pick} />

{#if items.length > 0}
  <Shelf bind:this={shelf} {items} {selected} label={name} onselect={(index) => place.select(items[index].id, index)} onopen={(item) => open(item.id)} />
{:else if library.loaded}
  {#if filter !== all}
    {const nothing = $derived(emptyFilter(place.filter))}
    <EmptyShelf icon={nothing.icon} title={nothing.title}>{nothing.text}</EmptyShelf>
  {:else if library.scan.running}
    <EmptyShelf icon="rescan-library" title="Reading your folders">Your {noun} show up here as Mova finds them.</EmptyShelf>
  {:else if library.scan.problem}
    <EmptyShelf icon="add-folder" title="Your library could not be read" action="Open Settings" onaction={() => void goto("/settings")}>{library.scan.problem}</EmptyShelf>
  {:else}
    <EmptyShelf icon={empty.icon} title={empty.title} action="Open the Mova folder" onaction={() => void openMovaFolder().catch(notify)}>{empty.text}</EmptyShelf>
  {/if}
{/if}

{#if panel === "menu"}
  <MenuPanel
    {name}
    title={filter.label}
    icon="/brand/icons/{icon}.png"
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
