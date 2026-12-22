<script lang="ts">
  import { onMount } from "svelte";
  import { openWebPage, setTmdbKey } from "#lib/api/settings.ts";
  import { stepFocus } from "#lib/nav/layers.svelte.ts";
  import { notify } from "#lib/nav/notice.svelte.ts";
  import Dialog from "#lib/panels/Dialog.svelte";

  let { onclose }: { onclose: () => void } = $props();

  let input: HTMLInputElement;
  let actions: HTMLDivElement;
  let key = $state("");
  let busy = $state(false);
  let error = $state("");
  const ready = $derived(!busy && key.trim() !== "");

  onMount(() => input.focus());

  async function save() {
    if (!ready) return;
    busy = true;
    error = "";
    try {
      await setTmdbKey(key);
      onclose();
    } catch (reason) {
      error = String(reason);
      input.focus();
    } finally {
      busy = false;
    }
  }

  function onkey(event: KeyboardEvent): boolean {
    const typing = document.activeElement === input;
    if (event.key === "Enter" && typing) void save();
    else if (event.key === "ArrowDown" && typing) actions.querySelector("button")?.focus();
    else if (event.key === "ArrowUp" && !typing) input.focus();
    else if ((event.key === "ArrowLeft" || event.key === "ArrowRight") && !typing) stepFocus(actions, event.key === "ArrowLeft" ? -1 : 1);
    else return false;
    return true;
  }

  const hints = () => ({
    left: [{ key: "Esc", text: "Cancel", run: onclose }],
    right: [{ key: "Enter", text: "Save", run: () => void save() }],
  });
</script>

<Dialog title="TMDB key" width={760} {hints} {onkey} {onclose}>
  <p class="mova-dialog__body">Paste the API Key or the API Read Access Token of your account at themoviedb.org. Mova tries it first, and keeps it in Windows Credential Manager.</p>
  <label class="mova-well">
    <input bind:this={input} bind:value={key} type="password" aria-label="TMDB key" placeholder="Paste your TMDB key here" autocomplete="off" spellcheck="false" readonly={busy} />
  </label>
  {#if error}<p class="error" role="alert">{error}</p>{/if}
  <div class="mova-dialog__actions" bind:this={actions}>
    <button class="mova-btn mova-ring" onclick={() => void openWebPage("tmdbKey").catch(notify)}>Get a key</button>
    <button class="mova-btn mova-btn--primary mova-ring" disabled={!ready} onclick={() => void save()}>{busy ? "Checking…" : "Save"}</button>
  </div>
</Dialog>

<style>
  label {
    display: flex;
    height: 60px;
    padding: 0 24px;
    border-radius: 30px;
  }
  label:focus-within {
    box-shadow: var(--well-inset), var(--glow);
  }
  input {
    flex: 1;
    min-width: 0;
    border: 0;
    outline: 0;
    background: none;
    color: var(--text);
    font: inherit;
    font-size: 18px;
    font-weight: 700;
  }
  input::placeholder {
    color: var(--text-muted);
  }
  .error {
    margin: 0;
    font-weight: 700;
    color: var(--orange);
  }
  button {
    outline: none;
  }
</style>
