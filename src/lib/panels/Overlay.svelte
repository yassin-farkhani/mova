<script lang="ts">
  // The scrim behind menus and dialogs, and what they share: a modal keyboard
  // layer, Tab kept inside, a click outside and Esc to close.
  import { onMount, type Snippet } from "svelte";
  import { cubicIn } from "svelte/easing";
  import { CLOSE_MS, motionOn } from "#lib/motion/motion.ts";
  import { openLayer, trapTab, type Hints } from "#lib/nav/layers.svelte.ts";

  let {
    hints,
    onkey,
    onclose,
    children,
  }: {
    hints: () => Hints;
    onkey?: (event: KeyboardEvent) => boolean;
    onclose: () => void;
    children: Snippet;
  } = $props();

  let root: HTMLDivElement;

  onMount(() =>
    openLayer({
      modal: true,
      hints: () => hints(),
      onkey: (event) => {
        if (onkey?.(event)) return true;
        if (event.key === "Escape") {
          onclose();
          return true;
        }
        return trapTab(event, root);
      },
    }),
  );

  /** Everything closes in one piece, without the stagger it opened with. */
  const fade = (_node: Element) => ({
    duration: motionOn() ? CLOSE_MS : 0,
    easing: cubicIn,
    css: (t: number) => `opacity: ${t}`,
  });
</script>

<div class="overlay" bind:this={root} out:fade|global>
  <div class="mv-scrim" role="presentation" onclick={onclose}></div>
  {@render children()}
</div>

<style>
  /* Above the window's corner pills and the dock, below the hints that name its keys. */
  .overlay {
    position: absolute;
    inset: 0;
    z-index: 8;
  }
  .mv-scrim {
    animation: scrim-in 220ms var(--ease-out);
  }
  @keyframes scrim-in {
    from {
      opacity: 0;
    }
    to {
      opacity: 1;
    }
  }
</style>
