<script lang="ts">
  import { goto } from "$app/navigation";
  import { page } from "$app/state";
  import { library } from "#lib/library/library.svelte.ts";
  import { backFrom } from "#lib/pages/back.ts";
  import ShowPage from "#lib/pages/ShowPage.svelte";

  const key = $derived(page.params.key);
  const show = $derived(library.all.shows.find((s) => s.key === key));

  // Its folder is gone: back to the shelf.
  $effect(() => {
    if (library.loaded && !show) void goto("/shows");
  });
</script>

{#key key}
  {#if show}<ShowPage {show} back={backFrom(page.url.pathname)} />{/if}
{/key}
