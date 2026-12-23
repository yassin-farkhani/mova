<script lang="ts">
  import Row from "./Row.svelte";

  let { title, text, value, onpick }: { title: string; text: string; value: string; onpick: (value: string) => void } = $props();

  /** Offered first; any other color is one step further. */
  const COLORS = ["#ffffff", "#d9d4e3", "#ffe45c", "#ffb35c", "#7ee7ff", "#9dff8a", "#c9b2ff", "#000000"];
  const id = $props.id();
</script>

<Row {title} {text}>
  <input type="color" list="{id}-colors" aria-label={title} {value} onchange={(event) => onpick(event.currentTarget.value)} />
  <datalist id="{id}-colors">
    {#each COLORS as color (color)}<option value={color}></option>{/each}
  </datalist>
</Row>

<style>
  input {
    width: 96px;
    height: 48px;
    padding: 5px;
    border: 1px solid var(--glass-edge);
    border-radius: 24px;
    background: var(--graphite);
    cursor: pointer;
  }
  input::-webkit-color-swatch-wrapper {
    padding: 0;
  }
  input::-webkit-color-swatch {
    border: 1px solid rgba(255, 255, 255, 0.25);
    border-radius: 18px;
  }
</style>
