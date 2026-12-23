<script lang="ts">
  // The M menu of a movie, saga or show page.
  import { goto } from "$app/navigation";
  import { imageUrl } from "#lib/api/images.ts";
  import { rescan, type Info } from "#lib/api/library.ts";
  import { openMovaFolder } from "#lib/api/settings.ts";
  import { library } from "#lib/library/library.svelte.ts";
  import { notify } from "#lib/nav/notice.svelte.ts";
  import MenuPanel, { type MenuOption } from "#lib/panels/MenuPanel.svelte";
  import ResetDialog from "#lib/panels/ResetDialog.svelte";
  import ShortcutsDialog from "#lib/panels/ShortcutsDialog.svelte";

  let {
    entry,
    name,
    resets,
    ondetails,
    onedit,
    onclose,
  }: {
    entry: Info;
    name: "Movie" | "Saga" | "Show";
    /** What has progress to forget, if anything. */
    resets: { text: string; key: string }[];
    /** Opens the page of the selected movie of a saga. */
    ondetails?: () => void;
    onedit: () => void;
    onclose: () => void;
  } = $props();

  let dialog: "help" | "reset" | null = $state(null);

  /** The folder or file that a scan reads: "Movies/Saga/Movie" belongs to "Movies/Saga". */
  const top = $derived(entry.key.split("/").slice(0, 2).join("/"));
  const andClose = (action: () => Promise<unknown>) => () => {
    onclose();
    action().catch(notify);
  };

  const options: MenuOption[] = $derived([
    { icon: "edit-metadata", label: `Edit ${name.toLowerCase()}`, run: onedit },
    ...(ondetails ? [{ icon: "details", label: "Movie details", run: ondetails }] : []),
    { icon: "unwatched", label: "Reset progress", disabled: resets.length === 0, run: () => (dialog = "reset") },
    { icon: "rescan-library", label: `Rescan this ${name.toLowerCase()}`, run: andClose(() => rescan(top)) },
    { icon: "add-folder", label: "Open the Mova folder", run: andClose(openMovaFolder) },
    { icon: "review-matches", label: "Review matches", count: library.review.length, run: () => void goto("/review") },
  ]);
</script>

{#if dialog === "help"}
  <ShortcutsDialog {onclose} />
{:else if dialog === "reset"}
  <ResetDialog title={entry.title.value} choices={resets} {onclose} />
{:else}
  <MenuPanel {name} title={entry.title.value} icon="/brand/icons/{name === 'Movie' ? 'all-films' : name === 'Saga' ? 'sagas' : 'library'}.png" posters={[imageUrl(entry.poster)].filter((p) => p !== undefined)} {options} onhelp={() => (dialog = "help")} {onclose} />
{/if}
