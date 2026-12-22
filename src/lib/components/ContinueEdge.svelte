<script lang="ts">
  // The top-left corner: the mark, what is in progress and the way to Continue.
  import { imageUrl } from "#lib/api/images.ts";
  import { library } from "#lib/library/library.svelte.ts";
  import { inProgress } from "#lib/library/watching.ts";

  const FACES = 3;
  const list = $derived(inProgress(library.all));
</script>

{#if list.length > 0}
  <a class="mv-edge mv-edge--left mova-glass" href="/continue" tabindex="-1" aria-label="Continue watching, {list.length} in progress">
    <img class="mv-mark" src="/brand/logo/mova-mark-256.png" width="76" height="76" alt="" draggable="false" />
    <span class="mv-faces">
      {#each list.slice(0, FACES) as item (item.key)}
        <span class="mv-face">{#if item.poster}<img src={imageUrl(item.poster)} alt="" draggable="false" />{/if}</span>
      {/each}
    </span>
    <span class="mv-edge__label"><b>Continue</b>{list.length} in progress</span>
    <span class="mv-tag" style="right: 26px">C</span>
  </a>
{:else}
  <div class="mv-edge mv-edge--left mova-glass">
    <img class="mv-mark" src="/brand/logo/mova-mark-256.png" width="76" height="76" alt="" draggable="false" />
    <img class="word" src="/brand/logo/mova-wordmark-160.png" alt="Mova" draggable="false" />
  </div>
{/if}

<style>
  a {
    text-decoration: none;
    transition: filter var(--duration-fast) var(--ease-out);
  }
  a:hover {
    filter: brightness(1.12);
  }
  .word {
    display: block;
    height: 40px;
  }
</style>
