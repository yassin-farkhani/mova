<script lang="ts">
  // The first of the settings; the others come with phase 4
  // (design/mockups/settings.html).
  import { onMount } from "svelte";
  import { goto } from "$app/navigation";
  import { appearance } from "#lib/library/appearance.svelte.ts";
  import { openLayer } from "#lib/nav/layers.svelte.ts";

  let keys: HTMLButtonElement;
  let focused = $state(false);

  const toggle = () => void appearance.setKeys(!appearance.keys);

  onMount(() => {
    keys.focus();
    return openLayer({
      hints: () => ({
        left: [{ key: "Esc", text: "Back", run: () => void goto("/movies") }],
        right: [{ key: "Enter", text: "Change", run: toggle }],
      }),
      focus: () => keys.focus(),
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

<section class="st-panel mova-glass" aria-labelledby="appearance">
  <h2 id="appearance">Appearance</h2>
  <label class={["mova-row mova-ring", { "is-selected": focused }]}>
    <span class="mova-row__text">
      <span class="mova-row__title">Shortcut keys on buttons</span>
      <span class="mova-row__desc">Show the small white keys on top of the buttons, here and in the player. The keys work either way</span>
    </span>
    <button bind:this={keys} class="mova-toggle" role="switch" aria-checked={appearance.keys} aria-label="Shortcut keys on buttons" onclick={toggle} onfocus={() => (focused = true)} onblur={() => (focused = false)}></button>
  </label>
</section>

<style>
  .rv-head {
    /* In the window's corner, where the other screens have Continue. */
    top: calc(40px - var(--bleed-y));
  }
  .st-panel {
    left: 96px;
    height: auto;
    /* Not a blur over all that moves behind it. */
    backdrop-filter: none;
    background: linear-gradient(180deg, var(--glass-shine) 0%, rgba(255, 255, 255, 0) 38%), var(--glass-strong);
  }
  label {
    cursor: pointer;
  }
  button {
    padding: 0;
    outline: none;
  }
</style>
