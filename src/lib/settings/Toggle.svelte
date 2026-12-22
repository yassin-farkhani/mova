<script lang="ts">
  import Row from "./Row.svelte";

  let { title, text, on, onchange }: { title: string; text: string; on: boolean; onchange: (on: boolean) => void } = $props();
</script>

<Row {title} {text}>
  <button class="mova-toggle" role="switch" aria-checked={on} aria-label={title} onclick={() => onchange(!on)}></button>
</Row>

<style>
  button {
    padding: 0;
  }
</style>
