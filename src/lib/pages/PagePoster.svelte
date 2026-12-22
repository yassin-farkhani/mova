<script lang="ts">
  // The poster of a page, or the title on a plain tile when there is none.
  import Icon from "#lib/components/Icon.svelte";

  let { src, title }: { src?: string; title: string } = $props();
</script>

<span class="mv-info__poster page-poster">
  {#if src}<img {src} alt="{title} poster" draggable="false" />{:else}<span class="blank"><Icon name="film" size={48} /></span>{/if}
</span>

<style>
  .blank {
    display: flex;
    align-items: center;
    justify-content: center;
    height: 100%;
    color: var(--text-muted);
    background: linear-gradient(180deg, var(--solid-3), var(--solid));
  }
</style>
