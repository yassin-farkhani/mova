<script lang="ts">
  // The main navigation, centred at the bottom of every library screen
  // (design/components/NavDock.md, laid out as in design/mockups/movies.html).
  import { page } from "$app/state";
  import { sections, sectionIndex } from "#lib/nav/sections.ts";

  const current = $derived(sectionIndex(page.url.pathname));
</script>

<nav class="mv-dock mova-glass" aria-label="Sections">
  <span class="mv-tag" style="left: 22px">Ctrl ⇧ Tab</span>
  {#each sections as s, i (s.path)}
    <a class="mv-dock__btn dock-btn" href={s.path} aria-label={s.label} aria-current={i === current ? "page" : undefined}>
      <img class="mova-gicon" src={s.icon} width="74" height="74" alt="" draggable="false" />
      <span class="mova-dockbtn__label">{s.label}</span>
    </a>
  {/each}
  <span class="mv-tag" style="right: 22px">Ctrl Tab</span>
</nav>

<style>
  .dock-btn {
    text-decoration: none;
    border-radius: var(--radius-md);
    outline: none;
  }
  .dock-btn img {
    transition:
      transform var(--duration-fast) var(--ease-pop),
      filter var(--duration-fast) var(--ease-out);
  }
  .dock-btn:not([aria-current="page"]) img {
    filter: saturate(0.75) brightness(0.85) drop-shadow(0 6px 8px rgba(0, 0, 0, 0.45));
  }
  /* Hover equals selection: the icon rises and names itself. */
  .dock-btn:hover img,
  .dock-btn:focus-visible img {
    transform: translateY(-8px) scale(1.18);
    filter: drop-shadow(0 8px 10px rgba(150, 110, 255, 0.35));
  }
  .dock-btn:hover .mova-dockbtn__label,
  .dock-btn:focus-visible .mova-dockbtn__label {
    opacity: 1;
  }
  .dock-btn .mova-dockbtn__label {
    bottom: calc(100% + 14px);
  }
</style>
