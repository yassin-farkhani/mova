<script lang="ts">
  // Forgets where a movie, saga, show or episode was left. Asks first: it cannot be undone.
  import { resetProgress } from "#lib/api/playback.ts";
  import { notify } from "#lib/nav/notice.svelte.ts";
  import ConfirmDialog from "./ConfirmDialog.svelte";

  let {
    title,
    choices,
    onclose,
  }: {
    title: string;
    /** What can be reset, by key: "Episode 5" and "Whole show". */
    choices: { text: string; key: string }[];
    onclose: () => void;
  } = $props();

  function reset(key: string) {
    onclose();
    resetProgress(key).catch(notify);
  }
</script>

<ConfirmDialog
  title="Reset progress of {title}?"
  text="Mova forgets where you stopped and what you watched. Your files are not touched."
  safe="Keep"
  choices={choices.map(({ text, key }) => ({ text, run: () => reset(key) }))}
  {onclose}
/>
