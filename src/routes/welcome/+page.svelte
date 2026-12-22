<script lang="ts">
  // The first run: choose the Mova folder, then connect to TMDB
  // (design/mockups/first-run.html).
  import { tick, untrack } from "svelte";
  import { goto } from "$app/navigation";
  import {
    chooseFolder,
    inspectFolder,
    openWebPage,
    setMovaFolder,
    setTmdbKey,
    skipTmdbKey,
    type FolderCheck,
  } from "#lib/api/settings.ts";
  import { close } from "#lib/api/window.ts";
  import Stage from "#lib/components/Stage.svelte";
  import WindowButtons from "#lib/components/WindowButtons.svelte";
  import World from "#lib/components/World.svelte";

  let { data } = $props();

  // A first run closed halfway goes on with the key.
  let step: "folder" | "key" = $state(untrack(() => (data.settings.movaFolder ? "key" : "folder")));
  let folder: string | null = $state(null);
  let found: FolderCheck | null = $state(null);
  let key = $state("");
  let busy = $state(false);
  let error = $state("");

  let primary: HTMLButtonElement | undefined = $state();
  let keyInput: HTMLInputElement | undefined = $state();
  const ready = $derived(!busy && (step === "folder" ? found !== null : key.trim() !== ""));

  // A disabled field cannot take the focus, so it comes back after each check.
  $effect(() => {
    if (!busy) keyInput?.focus();
  });

  /** Runs one action at a time and shows what went wrong. */
  async function attempt(action: () => Promise<void>) {
    if (busy) return;
    busy = true;
    error = "";
    try {
      await action();
    } catch (reason) {
      error = String(reason);
    } finally {
      busy = false;
    }
  }

  const pick = () =>
    attempt(async () => {
      const chosen = await chooseFolder(folder ?? undefined);
      if (!chosen) return;
      folder = chosen;
      found = null;
      found = await inspectFolder(chosen);
      busy = false;
      await tick();
      primary?.focus();
    });

  const start = () =>
    attempt(async () => {
      if (!folder || !found) return;
      await setMovaFolder(folder);
      if (data.settings.hasTmdbKey) await goto("/movies");
      else step = "key";
    });

  const saveKey = () =>
    attempt(async () => {
      await setTmdbKey(key);
      key = "";
      await goto("/movies");
    });

  const skip = () =>
    attempt(async () => {
      await skipTmdbKey();
      await goto("/movies");
    });

  function submit() {
    if (ready) void (step === "folder" ? start() : saveKey());
  }

  function onKeydown(event: KeyboardEvent) {
    if (event.key === "Escape") {
      void close();
    } else if (event.key === "Enter" && !(event.target instanceof HTMLButtonElement)) {
      event.preventDefault();
      submit();
    } else if (step === "folder" && event.ctrlKey && event.key.toLowerCase() === "o") {
      event.preventDefault();
      void pick();
    }
  }
</script>

<svelte:window onkeydown={onKeydown} />

{#snippet kind(icon: string, name: string, exists: boolean | undefined, rules: string[], example: string)}
  <div class="mv-kind">
    <img class="mova-gicon" src={icon} width="92" height="92" alt="" draggable="false" />
    <div>
      <h3>
        {name}
        {#if exists !== undefined}
          <span class={["mova-chip", { "mova-chip--accent": !exists }]}>{exists ? "Already there" : "Will be created"}</span>
        {/if}
      </h3>
      <ul>
        {#each rules as rule (rule)}<li>{rule}</li>{/each}
      </ul>
      <code>{example}</code>
    </div>
  </div>
{/snippet}

{#snippet check()}
  <svg class="mova-icon" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M5 12.5l4.5 4.5L19 7.5" /></svg>
{/snippet}

{#snippet note(text: string)}
  {#if error}
    <p class="error" role="alert">{error}</p>
  {:else}
    <p><img class="mova-gicon" src="/brand/icons/details.png" width="40" height="40" alt="" draggable="false" />{text}</p>
  {/if}
{/snippet}

<div class="mova-root app">
  <World ambient="setup" />
  <div class="drag band" data-tauri-drag-region></div>
  <Stage>
    <div class="drag" style:height="340px" data-tauri-drag-region></div>
    <div class="buttons"><WindowButtons /></div>

    <div class="mv-hello">
      <div class="mv-hello__logo">
        <img class="m" src="/brand/logo/mova-mark-256.png" width="132" height="132" alt="" draggable="false" />
        <img class="w" src="/brand/logo/mova-wordmark-160.png" height="92" alt="Mova" draggable="false" />
      </div>
      <p>A small, bright world for the movies and shows you own.</p>
    </div>

    {#if step === "folder"}
      <section class="mv-setup mova-glass" aria-label="Set up Mova">
        <h2>Choose where Mova lives</h2>
        <div class="mv-path">
          <span class="mv-path__field mova-well">
            <span class="folder">
              <svg class="mova-icon" viewBox="0 0 24 24" width="30" height="30" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M3.5 7.5a2.5 2.5 0 0 1 2.5-2.5h3.6l2 2.2H18a2.5 2.5 0 0 1 2.5 2.5v7.8A2.5 2.5 0 0 1 18 20H6a2.5 2.5 0 0 1-2.5-2.5z" /></svg>
            </span>
            <span class={["path", { empty: !folder }]} title={folder}>{folder ?? "No folder chosen yet"}</span>
          </span>
          <button class={["mova-btn mova-ring", { "is-selected": !found }]} disabled={busy} onclick={() => void pick()}>
            <img class="mova-gicon" src="/brand/icons/add-folder.png" width="40" height="40" alt="" draggable="false" />Choose folder
          </button>
        </div>
        <div class="mv-kinds">
          {@render kind(
            "/brand/icons/all-films.png",
            "Movies",
            found?.hasMovies,
            [
              "One folder per movie, or the video file on its own.",
              "Two or more movies in one folder make a saga.",
              "Subtitles are picked up; samples and extras are skipped.",
            ],
            "Movies\\Sintel (2010)\\sintel.mkv\nMovies\\Caminandes\\  3 videos = saga",
          )}
          {@render kind(
            "/brand/icons/library.png",
            "Shows",
            found?.hasShows,
            [
              "One folder per show.",
              "Inside it, one folder per season, or the episodes directly for a miniseries.",
              "Mova reads two levels: show, then season.",
            ],
            "Shows\\Night Harbor\\Season 1\\…\nShows\\Moth & Moon\\  episodes = miniseries",
          )}
        </div>
        <div class="mv-setup__foot">
          {@render note(
            "Mova creates Movies and Shows inside this folder if they are missing. It only reads them: your files are never renamed, moved or deleted.",
          )}
          <button
            bind:this={primary}
            class={["mova-btn mova-btn--primary mova-ring", { "is-selected": ready }]}
            disabled={!ready}
            onclick={submit}
          >
            {@render check()}{found?.hasMovies && found.hasShows ? "Start" : "Create folders and start"}
          </button>
        </div>
      </section>
    {:else}
      <section class="mv-setup mova-glass" aria-label="Connect to TMDB">
        <h2>Connect to TMDB</h2>
        <div class="mv-path">
          <label class="mv-path__field mova-well">
            <input
              bind:this={keyInput}
              bind:value={key}
              type="password"
              aria-label="TMDB key"
              placeholder="Paste your TMDB key here"
              autocomplete="off"
              spellcheck="false"
              disabled={busy}
            />
          </label>
          <button class="mova-btn mova-ring" onclick={() => void attempt(() => openWebPage("tmdbKey"))}>
            <img class="mova-gicon" src="/brand/icons/search.png" width="40" height="40" alt="" draggable="false" />Get a key
          </button>
        </div>
        <div class="mv-kinds">
          <div class="mv-kind">
            <img class="mova-gicon" src="/brand/icons/review-matches.png" width="92" height="92" alt="" draggable="false" />
            <div>
              <h3>What it is for</h3>
              <ul>
                <li>TMDB knows the titles, posters, seasons and episode names of your videos.</li>
                <li>Mova sends it the names and years of your folders, and nothing else.</li>
                <li>What it finds is kept, so your library also works offline.</li>
              </ul>
            </div>
          </div>
          <div class="mv-kind">
            <img class="mova-gicon" src="/brand/icons/details.png" width="92" height="92" alt="" draggable="false" />
            <div>
              <h3>How to get one</h3>
              <ul>
                <li>Create a free account at themoviedb.org.</li>
                <li>Open Settings, then API, and ask for a key for personal use.</li>
                <li>Copy the API Key or the API Read Access Token. Either works.</li>
              </ul>
            </div>
          </div>
        </div>
        <div class="mv-setup__foot">
          {@render note("The key is kept in Windows Credential Manager. Without one, your titles keep the names of their folders.")}
          <button class="mova-btn mova-btn--quiet mova-ring" disabled={busy} onclick={() => void skip()}>Skip for now</button>
          <button class={["mova-btn mova-btn--primary mova-ring", { "is-selected": ready }]} disabled={!ready} onclick={submit}>
            {@render check()}{busy ? "Checking…" : "Save key and start"}
          </button>
        </div>
      </section>
    {/if}

    <div class="mv-hints mv-hints--left mova-glass">
      <span class="mv-hint"><span class="mv-k">Esc</span>Quit</span>
      <span class="mv-hint"><span class="mv-k">Tab</span>Next</span>
    </div>
    <div class="mv-hints mv-hints--right mova-glass">
      <span class="mv-hint"><span class="mv-k">Enter</span>Start</span>
      {#if step === "folder"}<span class="mv-hint"><span class="mv-k">Ctrl O</span>Choose folder</span>{/if}
    </div>
  </Stage>
</div>

<style>
  .band {
    height: 60px;
  }
  .buttons {
    position: absolute;
    right: calc(28px - var(--bleed-x));
    top: calc(28px - var(--bleed-y));
    z-index: 6;
  }
  /* The logo is part of the drag area. */
  .mv-hello {
    pointer-events: none;
  }
  .mv-path__field {
    min-width: 0;
  }
  .mv-path__field:focus-within {
    box-shadow: var(--well-inset), var(--glow);
  }
  .folder {
    display: inline-flex;
    color: var(--accent-hi);
  }
  .path {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .empty {
    color: var(--text-muted);
  }
  input {
    flex: 1;
    min-width: 0;
    border: 0;
    outline: none;
    background: none;
    color: var(--text);
    font: inherit;
  }
  input::placeholder {
    color: var(--text-muted);
  }
  h3 {
    display: flex;
    align-items: center;
    gap: 14px;
  }
  h3 .mova-chip {
    font-style: normal;
  }
  .mv-setup__foot .error {
    color: var(--danger);
  }
</style>
