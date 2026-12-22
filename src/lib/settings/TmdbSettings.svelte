<script lang="ts">
  import { onMount } from "svelte";
  import { checkTmdbKey, getSettings, imageCacheSize, renewImages } from "#lib/api/settings.ts";
  import { formatSize } from "#lib/library/describe.ts";
  import { library } from "#lib/library/library.svelte.ts";
  import { notify } from "#lib/nav/notice.svelte.ts";
  import Row from "./Row.svelte";
  import type { SettingsDialog } from "./words.ts";

  let { onopen }: { onopen: (dialog: SettingsDialog) => void } = $props();

  let hasKey = $state(false);
  let status = $state("Asking TMDB…");
  let size = $state(0);

  async function check() {
    status = "Asking TMDB…";
    try {
      hasKey = (await getSettings()).hasTmdbKey;
      if (!hasKey) {
        status = "No key yet: titles keep the names of their folders";
        return;
      }
      await checkTmdbKey();
      status = "Connected · the key is in Windows Credential Manager";
    } catch (error) {
      status = String(error);
    }
  }
  onMount(() => void check());
  $effect(() => {
    // Pictures come and go with the library.
    void library.all;
    imageCacheSize().then((bytes) => (size = bytes), notify);
  });
</script>

<Row title="Your TMDB key" text={status}>
  <button class="mova-btn mova-ring" onclick={() => onopen("key")}>{hasKey ? "Replace" : "Add key"}</button>
</Row>
<Row title="Pictures" text="{formatSize(size)} of posters and stills, kept so Mova works offline. Clearing downloads them again">
  <button class="mova-btn mova-ring" aria-disabled={library.scan.running} onclick={() => !library.scan.running && void renewImages().catch(notify)}>{library.scan.running ? "Scanning" : "Clear"}</button>
</Row>
