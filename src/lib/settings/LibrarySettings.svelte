<script lang="ts">
  import { onMount } from "svelte";
  import { goto } from "$app/navigation";
  import { listEdits, type EditedEntry } from "#lib/api/review.ts";
  import { rescan } from "#lib/api/library.ts";
  import { chooseFolder, inspectFolder, setMovaFolder, setWatchFolder } from "#lib/api/settings.ts";
  import { plural } from "#lib/library/describe.ts";
  import { library } from "#lib/library/library.svelte.ts";
  import { episodesOf, moviesOf } from "#lib/library/watching.ts";
  import { notify } from "#lib/nav/notice.svelte.ts";
  import { prefer, preferences } from "./preferences.svelte.ts";
  import Row from "./Row.svelte";
  import Toggle from "./Toggle.svelte";
  import { ago, countEdits, type SettingsDialog } from "./words.ts";

  let { onopen }: { onopen: (dialog: SettingsDialog) => void } = $props();

  let edits: EditedEntry[] = $state.raw([]);
  let now = $state(Date.now() / 1000);

  // Asked again after every change of the library: an edit is one.
  $effect(() => {
    void library.all;
    listEdits().then((found) => (edits = found), notify);
  });
  onMount(() => {
    const timer = setInterval(() => (now = Date.now() / 1000), 20_000);
    return () => clearInterval(timer);
  });

  const scan = $derived(library.scan);
  const found = $derived.by(() => {
    const { movies, shows } = library.all;
    const sagas = movies.filter((m) => m.kind === "saga").length;
    const parts = [
      plural(movies.flatMap(moviesOf).length, "movie"),
      sagas > 0 && plural(sagas, "saga"),
      plural(shows.length, "show"),
      plural(shows.flatMap(episodesOf).length, "episode"),
      scan.running ? "scanning now" : scan.finishedAt !== null && `last scan ${ago(now - scan.finishedAt)}`,
    ];
    return parts.filter(Boolean).join(" · ");
  });

  async function changeFolder() {
    try {
      const folder = await chooseFolder(library.folder ?? undefined);
      if (!folder) return;
      await inspectFolder(folder);
      await setMovaFolder(folder);
      library.folder = folder;
    } catch (error) {
      notify(error);
    }
  }

  async function watch(on: boolean) {
    library.watching = on;
    try {
      await setWatchFolder(on);
    } catch (error) {
      library.watching = !on;
      notify(error);
    }
  }
</script>

<Row title="Mova folder" text="{library.folder ?? 'None yet'} · contains Movies and Shows">
  <button class="mova-btn mova-ring" onclick={changeFolder}>Change</button>
</Row>
<Row title="Rescan" text={scan.problem && !scan.running ? scan.problem : found}>
  <button class="mova-btn mova-ring" aria-disabled={scan.running} onclick={() => !scan.running && void rescan().catch(notify)}>{scan.running ? "Scanning" : "Rescan now"}</button>
</Row>
<Toggle title="Watch the folder" text="Pick up new and removed files while Mova is open" on={library.watching} onchange={watch} />
<Toggle title="Skip samples and extras" text="Leave out files and folders named sample, trailer or extras" on={preferences().skipExtras} onchange={(skipExtras) => void prefer({ skipExtras })} />
<Row title="Review matches" text={library.review.length === 0 ? "Everything has its match" : `${plural(library.review.length, "item")} ${library.review.length === 1 ? "needs" : "need"} your choice`}>
  <button class="mova-btn mova-ring" onclick={() => void goto("/review")}>Review</button>
</Row>
<Row title="Edits made in Mova" text="{countEdits(edits)} Files on disk are never changed.">
  <button class="mova-btn mova-ring" aria-disabled={edits.length === 0} onclick={() => edits.length > 0 && onopen("edits")}>Show</button>
</Row>
