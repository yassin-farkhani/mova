<script lang="ts">
  import { openWebPage } from "#lib/api/settings.ts";
  import { notify } from "#lib/nav/notice.svelte.ts";
  import { checkForUpdates, mova } from "./app.svelte.ts";
  import Row from "./Row.svelte";
  import type { SettingsDialog } from "./words.ts";

  let { onopen }: { onopen: (dialog: SettingsDialog) => void } = $props();

  const open = (page: Parameters<typeof openWebPage>[0]) => () => void openWebPage(page).catch(notify);
  const status = $derived.by(() => {
    const release = mova()?.release;
    if (!release) return "Checking for updates…";
    return release.kind === "newer" ? `Mova ${release.version} is out` : release.kind === "upToDate" ? "Up to date" : "GitHub could not be asked";
  });
</script>

<Row title="Mova {mova()?.version ?? ''}" text={status}>
  {#if mova()?.release.kind === "newer"}
    <button class="mova-btn mova-ring" onclick={open("release")}>Get it</button>
  {:else}
    <button class="mova-btn mova-ring" aria-disabled={!mova()} onclick={() => mova() && void checkForUpdates()}>Check for updates</button>
  {/if}
</Row>
<Row title="Made by Yassin Farkhani" text="The code is on GitHub, under the MIT license">
  <button class="mova-btn mova-ring" onclick={open("source")}>Open</button>
</Row>
<Row title="Licenses" text="libmpv plays the videos (LGPL 2.1) and Exo 2 is the font (OFL 1.1)">
  <button class="mova-btn mova-ring" onclick={() => onopen("licenses")}>Show</button>
</Row>
<Row title="The Movie Database" text="Titles, overviews and pictures come from TMDB">
  <button class="mova-btn mova-ring" onclick={open("tmdb")}>Open</button>
</Row>
