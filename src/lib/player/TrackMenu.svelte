<script lang="ts">
  // An audio or subtitle list rising from the dock (design/components/TrackMenu.md).
  import { onMount } from "svelte";
  import type { Track } from "./tracks.ts";

  let {
    header,
    tracks,
    allowOff = false,
    onpick,
  }: {
    header: string;
    tracks: Track[];
    /** Adds "Off" first (subtitles). */
    allowOff?: boolean;
    onpick: (id: number | null) => void;
  } = $props();

  interface Item {
    id: number | null;
    name: string;
    detail: string;
    checked: boolean;
    separated: boolean;
  }

  const items: Item[] = $derived.by(() => {
    const list: Item[] = [];
    if (allowOff) list.push({ id: null, name: "Off", detail: "", checked: !tracks.some((t) => t.selected), separated: false });
    tracks.forEach((t, i) => {
      list.push({ id: t.id, name: t.name, detail: t.detail, checked: t.selected, separated: t.external && !tracks[i - 1]?.external });
    });
    return list;
  });

  /** Items past this one rise together, so a long list never keeps the last ones waiting. */
  const STAGGERED = 9;

  let menu: HTMLDivElement | undefined = $state();
  let selected = $state(0);

  const buttons = () => Array.from(menu?.querySelectorAll<HTMLButtonElement>("button") ?? []);

  function select(index: number) {
    const all = buttons();
    if (all.length === 0) return;
    selected = (index + all.length) % all.length;
    all[selected].focus();
  }

  /** ↑ and ↓ move inside the menu; the player handles the rest. */
  export function move(step: 1 | -1) {
    select(selected + step);
  }

  onMount(() => select(Math.max(0, items.findIndex((i) => i.checked))));
</script>

<div bind:this={menu} class="mova-menu" role="menu" aria-label={header}>
  <div class="mova-menu__header">{header}</div>
  {#each items as item, i (item.id ?? "off")}
    {#if item.separated}<div class="mova-menu__sep"></div>{/if}
    <button
      class={["mova-menu__item mova-ring", { "is-selected": i === selected }]}
      style:--order={Math.min(i, STAGGERED)}
      role="menuitemradio"
      aria-checked={item.checked}
      onclick={() => onpick(item.id)}
      onpointerenter={() => select(i)}
      onfocus={() => (selected = i)}
    >
      {#if item.checked}
        <svg class="mova-icon mova-menu__check" viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M5 12.5l4.5 4.5L19 7.5" /></svg>
      {:else}
        <span class="mova-menu__check"></span>
      {/if}
      <span class="mova-menu__label">
        <span class="mova-menu__name">{item.name}</span>
        {#if item.detail}<span class="mova-menu__detail">{item.detail}</span>{/if}
      </span>
    </button>
  {/each}
</div>

<style>
  .mova-menu {
    max-height: 560px;
    overflow-y: auto;
    transform-origin: 80% 100%;
    animation:
      panel var(--duration-panel) var(--ease-spring),
      appear 200ms var(--ease-out);
  }
  .mova-menu__item {
    outline: none;
    animation: rise var(--duration-option) var(--ease-spring) calc(100ms + var(--order) * 35ms) backwards;
  }
  @keyframes panel {
    from {
      transform: translateY(24px) scale(0.94);
    }
  }
  @keyframes appear {
    from {
      opacity: 0;
    }
  }
  @keyframes rise {
    from {
      opacity: 0;
      transform: translateY(26px) scale(0.96);
    }
  }
</style>
