<script lang="ts">
  import { onMount } from "svelte";
  import { openWebPage } from "#lib/api/settings.ts";
  import { stepFocus } from "#lib/nav/layers.svelte.ts";
  import { notify } from "#lib/nav/notice.svelte.ts";
  import Dialog from "#lib/panels/Dialog.svelte";

  let { onclose }: { onclose: () => void } = $props();

  const LICENSES = [
    { name: "libmpv", file: "lgpl-2.1.txt", about: "Plays the videos, with FFmpeg inside. Mova uses it unchanged, as a file of its own that you can replace." },
    { name: "Exo 2", file: "ofl-1.1.txt", about: "The font, by Natanael Gama and the Exo 2 project authors." },
    { name: "Mova", file: "mova.txt", about: "Mova itself, by Yassin Farkhani." },
    { name: "All", file: "third-party.txt", about: "What else is inside, with where it comes from. The same files are in the folder where Mova is installed." },
  ];
  const SCROLL_STEP = 90;

  let choices: HTMLDivElement;
  let page: HTMLPreElement;
  let shown = $state.raw(LICENSES[0]);
  let text = $state("");

  onMount(() => choices.querySelector("button")?.focus());

  $effect(() => {
    const { file } = shown;
    fetch(`/licenses/${file}`)
      .then((response) => response.text())
      .then((body) => {
        if (file !== shown.file) return;
        text = body;
        page.scrollTop = 0;
      }, notify);
  });

  function onkey(event: KeyboardEvent): boolean {
    if (event.key === "ArrowLeft" || event.key === "ArrowRight") stepFocus(choices, event.key === "ArrowLeft" ? -1 : 1);
    else if (event.key === "ArrowUp" || event.key === "ArrowDown") page.scrollBy({ top: event.key === "ArrowUp" ? -SCROLL_STEP : SCROLL_STEP });
    else return false;
    return true;
  }

  const hints = () => ({
    left: [
      { key: "Esc", text: "Close", run: onclose },
      { key: "↑↓", text: "Read" },
    ],
    right: [{ key: "Enter", text: "Select", run: () => (document.activeElement as HTMLElement | null)?.click() }],
  });
</script>

<Dialog title="Licenses" width={1000} {hints} {onkey} {onclose}>
  <div class="choices" bind:this={choices}>
    {#each LICENSES as license (license.name)}
      <button class={["mova-btn mova-ring", { "mova-btn--primary": license === shown }]} aria-pressed={license === shown} onclick={() => (shown = license)}>{license.name}</button>
    {/each}
    <button class="mova-btn mova-ring source" onclick={() => void openWebPage("mpvSource").catch(notify)}>Source of this libmpv</button>
  </div>
  <p class="mova-dialog__body">{shown.about}</p>
  <pre class="mova-well" bind:this={page}>{text}</pre>
</Dialog>

<style>
  .choices {
    display: flex;
    gap: 12px;
  }
  button {
    outline: none;
  }
  .source {
    margin-left: auto;
  }
  pre {
    height: 460px;
    margin: 0;
    padding: 20px 26px;
    border-radius: 24px;
    overflow-y: auto;
    scrollbar-width: none;
    font-family: var(--font-ui);
    font-size: 14px;
    line-height: 20px;
    font-weight: 500;
    white-space: pre-wrap;
    color: var(--text-muted);
  }
</style>
