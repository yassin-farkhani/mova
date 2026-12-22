<script lang="ts" module>
  import type { IconName } from "#lib/components/Icon.svelte";

  export interface Chip {
    text: string;
    tone?: "accent" | "rose" | "orange" | "success";
  }
  /** Leaves out the chips with nothing to say. */
  export const toChips = (list: (Omit<Chip, "text"> & { text: string | undefined })[]): Chip[] =>
    list.flatMap(({ text, tone }) => (text === undefined ? [] : { text, tone }));

  export interface Action {
    text: string;
    icon: IconName;
    primary?: boolean;
    run: () => void;
  }
</script>

<script lang="ts">
  // The top half of a movie, saga or show page: its art, facts and buttons.
  import type { Snippet } from "svelte";
  import Icon from "#lib/components/Icon.svelte";

  let {
    title,
    backdrop,
    chips,
    overview,
    lines = 3,
    actions,
    row = $bindable(),
    art,
  }: {
    title: string;
    backdrop?: string;
    chips: Chip[];
    overview: string | null;
    /** How much of the overview fits above what follows. */
    lines?: number;
    actions: Action[];
    /** The buttons, as a zone for the arrows. */
    row?: HTMLElement;
    /** Goes where the poster is. */
    art: Snippet;
  } = $props();

  /** Long names get smaller before they wrap. */
  const size = $derived(title.length <= 22 ? "" : title.length <= 32 ? "medium" : "small");
</script>

{#if backdrop}<div class="mv-backdrop page-art"><img src={backdrop} alt="" draggable="false" /></div>{/if}
<section class="mv-info">
  {@render art()}
  <div class="mv-info__text">
    <h1 class={["mv-info__title", "page-title", size]}>{title}</h1>
    <div class="mv-info__meta rise" style:--delay="120ms">
      {#each chips as chip (chip.text)}<span class={["mova-chip", chip.tone && `mova-chip--${chip.tone}`]}>{chip.text}</span>{/each}
    </div>
    {#if overview}<p class="mv-info__over rise" style:--delay="160ms" style:--lines={size === "small" ? lines - 1 : lines}>{overview}</p>{/if}
    <div class="mv-info__actions rise" style:--delay="200ms" bind:this={row}>
      {#each actions as action (action.icon)}
        <button class={["mova-btn", "mova-ring", action.primary && "mova-btn--primary mova-btn--lg"]} onclick={action.run}>
          <Icon name={action.icon} size={action.primary ? 26 : 22} /><span class="text">{action.text}</span>
        </button>
      {/each}
    </div>
  </div>
</section>

<style>
  /* It reaches the window's edges, whatever the window's shape. */
  .mv-backdrop {
    left: calc(0px - var(--bleed-x));
    right: calc(0px - var(--bleed-x));
    top: calc(0px - var(--bleed-y));
  }
  .mv-info__text {
    max-width: 1040px;
  }
  .mv-info__title {
    width: fit-content;
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    overflow: hidden;
    /* Room for the slant and the shadow inside the clipped box. */
    padding: 0 14px 8px 0;
    margin-bottom: -8px;
  }
  .medium {
    font-size: 64px;
    line-height: 70px;
  }
  .small {
    font-size: 50px;
    line-height: 54px;
  }
  .mv-info__over {
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: var(--lines);
    line-clamp: var(--lines);
    overflow: hidden;
  }
  .text {
    max-width: 520px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
