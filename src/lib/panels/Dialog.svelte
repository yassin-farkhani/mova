<script lang="ts">
  // A panel in the middle of the screen, over the scrim (design/components/Dialog.md).
  import type { Snippet } from "svelte";
  import type { Hints } from "#lib/nav/layers.svelte.ts";
  import Overlay from "./Overlay.svelte";

  let {
    title,
    width = 600,
    hints,
    onkey,
    onclose,
    children,
  }: {
    title: string;
    width?: number;
    hints: () => Hints;
    onkey?: (event: KeyboardEvent) => boolean;
    onclose: () => void;
    children: Snippet;
  } = $props();

  const id = $props.id();
</script>

<Overlay {hints} {onkey} {onclose}>
  <div class="mova-dialog" style:width="{width}px" role="dialog" aria-modal="true" aria-labelledby={id}>
    <h2 class="mova-dialog__title" {id}>{title}</h2>
    {@render children()}
  </div>
</Overlay>

<style>
  .mova-dialog {
    position: absolute;
    left: 50%;
    top: 50%;
    z-index: 8;
    padding: 36px 40px;
    background: linear-gradient(180deg, rgba(255, 255, 255, 0.07) 0%, rgba(255, 255, 255, 0) 30%), rgba(26, 23, 33, 0.95);
    translate: -50% -56%;
    animation: panel-in var(--duration-panel) var(--ease-spring);
  }
  @keyframes panel-in {
    from {
      opacity: 0;
      transform: translateY(24px) scale(0.94);
    }
    to {
      opacity: 1;
      transform: none;
    }
  }
</style>
