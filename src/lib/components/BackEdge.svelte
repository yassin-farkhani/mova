<script lang="ts">
  // The top-left corner of a page: the way back.
  import Icon from "./Icon.svelte";

  let { text, run }: { text: string; run: () => void } = $props();
</script>

<button class="mv-edge mv-edge--left mova-glass" tabindex="-1" onmousedown={(event) => event.preventDefault()} onclick={run}>
  <span class="mv-back"><span class="mv-k">Esc</span><Icon name="left" size={26} /><span class="text">{text}</span></span>
</button>

<style>
  button {
    height: 84px;
    border: 0;
    cursor: pointer;
    transition: filter var(--duration-fast) var(--ease-out);
  }
  button:hover {
    filter: brightness(1.12);
  }
  .text {
    max-width: 420px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
