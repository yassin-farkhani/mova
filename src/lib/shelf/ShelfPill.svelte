<script lang="ts" generics="Id extends string">
  // The shelf's filters, centred at the top: the current one by name, the
  // others as dots. F steps through them.
  let {
    filters,
    current,
    label,
    onpick,
  }: {
    filters: readonly { id: Id; label: string; count: number }[];
    current: Id;
    label: string;
    onpick: (id: Id) => void;
  } = $props();
</script>

<div class="mv-shelfpill mova-glass" role="group" aria-label={label}>
  {#each filters as filter (filter.id)}
    {#if filter.id === current}
      <span class="is-on" aria-current="true">{filter.label} <b>{filter.count}</b></span>
    {:else}
      <button tabindex="-1" aria-label="{filter.label}, {filter.count}" title={filter.label} onclick={() => onpick(filter.id)}><i></i></button>
    {/if}
  {/each}
  <span class="mv-tag" style="right: 16px">F</span>
</div>

<style>
  .is-on {
    animation: pop-in var(--duration-label) var(--ease-spring);
  }
  /* The dots are 12 px; the button around each is easier to hit. */
  button {
    display: inline-flex;
    padding: 12px;
    margin: -12px;
    border: 0;
    background: none;
    cursor: pointer;
  }
  i {
    transition:
      background-color var(--duration-fast) var(--ease-out),
      transform var(--duration-fast) var(--ease-spring);
  }
  button:hover i {
    background: var(--accent-hi);
    transform: scale(1.25);
  }
</style>
