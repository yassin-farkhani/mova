<script lang="ts">
  import { goto } from "$app/navigation";
  import { page } from "$app/state";
  import type { MovieEntry } from "#lib/api/library.ts";
  import { library } from "#lib/library/library.svelte.ts";
  import { moviesOf } from "#lib/library/watching.ts";
  import { backFrom } from "#lib/pages/back.ts";
  import MoviePage from "#lib/pages/MoviePage.svelte";
  import SagaPage from "#lib/pages/SagaPage.svelte";

  const key = $derived(page.params.key);
  const entry: MovieEntry | undefined = $derived(
    library.all.movies.find((e) => e.key === key) ?? library.all.movies.flatMap(moviesOf).map((m) => ({ kind: "movie" as const, ...m })).find((m) => m.key === key),
  );

  // Its folder is gone: back to the shelf.
  $effect(() => {
    if (library.loaded && !entry) void goto("/movies");
  });

  const back = $derived(backFrom(page.url.pathname));
</script>

{#key key}
  {#if entry?.kind === "saga"}<SagaPage saga={entry} {back} />{:else if entry}<MoviePage movie={entry} {back} />{/if}
{/key}
