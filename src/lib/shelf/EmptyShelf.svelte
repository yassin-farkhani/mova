<script lang="ts">
  // What a shelf says when it has nothing to show.
  import type { Snippet } from "svelte";

  let {
    icon,
    title,
    action,
    onaction,
    children,
  }: { icon: string; title: string; action?: string; onaction?: () => void; children: Snippet } = $props();
</script>

<div class="empty">
  <img class="mova-gicon" src="/brand/icons/{icon}.png" width="128" height="128" alt="" draggable="false" />
  <h1 class="type-display-lg">{title}</h1>
  <p>{@render children()}</p>
  {#if action}<button class="mova-btn mova-btn--primary mova-btn--lg mova-ring" onclick={onaction}>{action}</button>{/if}
</div>

<style>
  .empty {
    position: absolute;
    left: 0;
    right: 0;
    top: 300px;
    z-index: 2;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 14px;
    text-align: center;
    animation: rise-in 460ms var(--ease-spring);
  }
  h1,
  p {
    margin: 0;
  }
  p {
    margin-bottom: 14px;
    font-size: 20px;
    line-height: 28px;
    color: var(--text-muted);
  }
</style>
