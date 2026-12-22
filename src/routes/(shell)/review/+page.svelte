<script lang="ts">
  import { goto } from "$app/navigation";
  import { wayBack } from "#lib/nav/trail.svelte.ts";
  import ReviewPage from "#lib/pages/ReviewPage.svelte";
</script>

<ReviewPage onback={() => void goto(wayBack("/review"))} />
