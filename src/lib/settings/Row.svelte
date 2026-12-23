<script lang="ts">
  // One setting: what it is, and its control on the right. The row is what gets
  // selected, not the control (design/components/Toggle.md).
  import type { Snippet } from "svelte";

  let { title, text, children }: { title: string; text: string; children?: Snippet } = $props();

  let selected = $state(false);
</script>

<!-- A label, so a click anywhere on the row uses its control. -->
<label class={["mova-row mova-ring", { "is-selected": selected, plain: !children }]} onfocusin={() => (selected = true)} onfocusout={() => (selected = false)}>
  <span class="mova-row__text">
    <span class="mova-row__title">{title}</span>
    <span class="mova-row__desc">{text}</span>
  </span>
  {#if children}<span class="control">{@render children()}</span>{/if}
</label>

<style>
  label {
    cursor: pointer;
  }
  label.plain {
    cursor: default;
  }
  .control {
    flex: none;
    display: flex;
    gap: 10px;
  }
  .control :global(:is(button, select, input)) {
    outline: none;
  }
  .control :global(.mova-btn) {
    height: 48px;
    padding: 0 20px;
    font-size: 16px;
  }
  .control :global(select) {
    width: 280px;
  }
</style>
