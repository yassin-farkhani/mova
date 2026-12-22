<script lang="ts">
  import { page } from "$app/state";
  import { library } from "#lib/library/library.svelte.ts";
  import { moviesOf } from "#lib/library/watching.ts";

  const entry = $derived(library.all.movies.flatMap((e) => [e, ...moviesOf(e)]).find((e) => e.key === page.params.key));
</script>

<h1 class="screen-title type-display-lg">{entry?.title.value}</h1>
