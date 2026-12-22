<script lang="ts">
  // The bottom corners name the keys that work right now; clicking one does the
  // same (design/components/ControlHints.md).
  import { currentHints, modalOpen, type Hint } from "#lib/nav/layers.svelte.ts";

  const hints = $derived(currentHints());
</script>

{#snippet pill(side: "left" | "right", list: Hint[] | undefined)}
  {#if list?.length}
    <div class={["mv-hints", `mv-hints--${side}`, "mova-glass", { above: modalOpen() }]}>
      {#each list as hint (hint.key)}
        <button class="mv-hint" tabindex="-1" onmousedown={(event) => event.preventDefault()} onclick={() => hint.run?.()}>
          <span class="mv-k">{hint.key}</span>{hint.text}
        </button>
      {/each}
    </div>
  {/if}
{/snippet}

{@render pill("left", hints.left)}
{@render pill("right", hints.right)}

<style>
  button {
    padding: 0;
    border: 0;
    background: none;
    cursor: pointer;
    transition:
      color var(--duration-fast) var(--ease-out),
      transform var(--duration-fast) var(--ease-spring);
  }
  button:hover {
    color: var(--accent-hi);
  }
  button:active {
    transform: scale(0.95);
  }
  /* Over the scrim of a menu, whose keys they show. */
  .above {
    z-index: 9;
  }
</style>
