<script lang="ts">
  // Sections on the left, their settings on the right (design/mockups/settings.html).
  import { onMount } from "svelte";
  import { goto } from "$app/navigation";
  import { openLayer, stepFocus } from "#lib/nav/layers.svelte.ts";
  import AboutSettings from "#lib/settings/AboutSettings.svelte";
  import AppearanceSettings from "#lib/settings/AppearanceSettings.svelte";
  import EditsDialog from "#lib/settings/EditsDialog.svelte";
  import KeyDialog from "#lib/settings/KeyDialog.svelte";
  import LibrarySettings from "#lib/settings/LibrarySettings.svelte";
  import LicensesDialog from "#lib/settings/LicensesDialog.svelte";
  import PlaybackSettings from "#lib/settings/PlaybackSettings.svelte";
  import SubtitleSettings from "#lib/settings/SubtitleSettings.svelte";
  import TmdbSettings from "#lib/settings/TmdbSettings.svelte";
  import type { SettingsDialog } from "#lib/settings/words.ts";

  const SECTIONS = [
    { name: "Library", icon: "add-folder" },
    { name: "Playback", icon: "play" },
    { name: "Subtitles", icon: "subtitles" },
    { name: "Appearance", icon: "favorites" },
    { name: "TMDB", icon: "search" },
    { name: "About", icon: "details" },
  ];
  const DIALOGS = { edits: EditsDialog, key: KeyDialog, licenses: LicensesDialog };

  const CONTROLS = "button, select, input";

  let sections: HTMLElement;
  let panel: HTMLElement;
  let shown = $state.raw(SECTIONS[0]);
  let dialog: SettingsDialog | undefined = $state();
  const onopen = (which: SettingsDialog) => void (dialog = which);
  const Dialog = $derived(dialog && DIALOGS[dialog]);
  /** The control the keys act on, or nothing while a section has the focus. */
  let control: HTMLElement | undefined = $state.raw();

  const toSections = () => sections.querySelector<HTMLElement>("[aria-current]")?.focus();
  const toPanel = () => panel.querySelector<HTMLElement>(CONTROLS)?.focus();

  function use() {
    if (control instanceof HTMLSelectElement || control instanceof HTMLInputElement) control.showPicker();
    else control?.click();
  }

  /** ↑ and ↓ without wrapping around: below the last one is the dock. */
  function step(container: HTMLElement, by: 1 | -1): boolean {
    const stops = [...container.querySelectorAll(CONTROLS)];
    const to = stops.indexOf(document.activeElement as HTMLElement) + by;
    if (to >= stops.length) return false;
    if (to >= 0) stepFocus(container, by);
    return true;
  }

  function onkey(event: KeyboardEvent): boolean {
    if (event.ctrlKey) return false;
    const { activeElement } = document;
    const inPanel = panel.contains(activeElement);
    if (!inPanel && !sections.contains(activeElement)) return false;
    switch (event.key) {
      case "ArrowUp":
        return step(inPanel ? panel : sections, -1);
      case "ArrowDown":
        return step(inPanel ? panel : sections, 1);
      case "ArrowRight":
        if (!inPanel) toPanel();
        return true;
      case "ArrowLeft":
        if (inPanel) toSections();
        return true;
      case "Enter":
        // A button would do it by itself; a select or a color would not.
        if (inPanel) use();
        else toPanel();
        return true;
      case "Escape":
        if (inPanel) toSections();
        return inPanel;
      default:
        return false;
    }
  }

  onMount(() => {
    toSections();
    return openLayer({
      hints: () => ({
        left: [{ key: "Esc", text: "Back", run: () => (control ? toSections() : void goto("/movies")) }],
        right: control ? [{ key: "Enter", text: "Change", run: use }] : [{ key: "→", text: "Options", run: toPanel }],
      }),
      onkey,
      focus: () => (control?.isConnected ? control.focus() : toSections()),
    });
  });
</script>

<header class="rv-head">
  <img class="mova-gicon" src="/brand/icons/settings.png" width="84" height="84" alt="" draggable="false" />
  <div>
    <h1>Settings</h1>
    <span>Changes are saved as you make them.</span>
  </div>
</header>

<nav class="st-cats" aria-label="Settings" bind:this={sections}>
  {#each SECTIONS as section (section.name)}
    <button
      class={["st-cat", { "is-on": section === shown }]}
      aria-current={section === shown ? "true" : undefined}
      onfocus={() => {
        shown = section;
        control = undefined;
      }}
    >
      <img class="mova-gicon" src="/brand/icons/{section.icon}.png" width="64" height="64" alt="" draggable="false" />{section.name}
    </button>
  {/each}
</nav>

<section class="st-panel mova-glass" aria-labelledby="section" bind:this={panel} onfocusin={(event) => (control = event.target as HTMLElement)}>
  {#key shown}
    <div class="view">
      <h2 id="section">{shown.name}</h2>
      {#if shown.name === "Library"}
        <LibrarySettings {onopen} />
      {:else if shown.name === "Playback"}
        <PlaybackSettings />
      {:else if shown.name === "Subtitles"}
        <SubtitleSettings />
      {:else if shown.name === "Appearance"}
        <AppearanceSettings />
      {:else if shown.name === "TMDB"}
        <TmdbSettings {onopen} />
      {:else}
        <AboutSettings {onopen} />
      {/if}
    </div>
  {/key}
  <p class="st-legal">
    <img src="/brand/tmdb.svg" width="180" height="13" alt="TMDB" draggable="false" />This product uses TMDB and the TMDB APIs but is not endorsed, certified, or otherwise approved by TMDB.
  </p>
</section>

{#if Dialog}<Dialog onclose={() => (dialog = undefined)} />{/if}

<style>
  .rv-head {
    /* In the window's corner, where the other screens have Continue. */
    top: calc(40px - var(--bleed-y));
  }
  .st-panel {
    /* Not a blur over all that moves behind it. */
    backdrop-filter: none;
    background: linear-gradient(180deg, var(--glass-shine) 0%, rgba(255, 255, 255, 0) 38%), var(--glass-strong);
  }
  .st-cat {
    outline: none;
    cursor: pointer;
    text-align: left;
    transition:
      transform var(--duration-hover) var(--ease-spring),
      box-shadow var(--duration-fast) var(--ease-out);
  }
  .st-cat:focus {
    transform: scale(1.02);
  }
  /* The keys are in the settings: the section only stays marked. */
  .st-cat.is-on:not(:focus) {
    box-shadow: none;
  }
  .view {
    display: flex;
    flex-direction: column;
    gap: 12px;
    /* Long ones scroll inside. */
    min-height: 0;
    animation: view-in 320ms var(--ease-out);
  }
  @keyframes view-in {
    from {
      opacity: 0;
      transform: translateX(28px);
    }
  }
  .st-legal {
    margin-bottom: 0;
    gap: 16px;
  }
</style>
