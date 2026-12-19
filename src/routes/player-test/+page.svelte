<script lang="ts">
  // Temporary page for the phase 1 player proof (docs/player-proof.md).
  import { onMount } from "svelte";
  import { open } from "@tauri-apps/plugin-dialog";
  import Stage from "#lib/components/Stage.svelte";
  import World from "#lib/components/World.svelte";
  import WindowButtons from "#lib/components/WindowButtons.svelte";
  import { player } from "#lib/player/player.svelte.ts";
  import { formatTime } from "#lib/player/format.ts";
  import PlayerView from "#lib/player/PlayerView.svelte";

  let path = $state("");
  let startAt = $state(0);
  let stoppedAt: number | null = $state(null);
  let error = $state("");

  const name = $derived(path.split(/[\\/]/).pop() ?? "");
  const diagnostics = $derived(
    [player.codec, player.size, `hwdec ${player.hwdec || "no"}`, `time-pos ${player.positionEventsPerSecond}/s`]
      .filter(Boolean)
      .join(" · "),
  );

  async function pick() {
    error = "";
    try {
      const picked = await open({ multiple: false, directory: false, filters: [{ name: "Videos", extensions: ["mkv", "mp4"] }] });
      if (typeof picked !== "string") return;
      path = picked;
      await player.open(picked, startAt);
    } catch (e) {
      error = String(e);
    }
  }

  async function leave() {
    const at = await player.stop();
    stoppedAt = at;
    startAt = Math.floor(at);
  }

  onMount(() => {
    // ?file=…&start=… opens a file directly, so the proof can be scripted.
    const query = new URLSearchParams(location.search);
    const file = query.get("file");
    startAt = Number(query.get("start") ?? 0) || 0;
    player
      .start()
      .then(() => {
        if (file) {
          path = file;
          return player.open(file, startAt);
        }
      })
      .catch((e) => (error = String(e)));
    return () => void player.dispose();
  });

  // mpv draws below the page: while a file is loaded, the page has no background.
  $effect(() => {
    document.documentElement.classList.toggle("is-playing", player.active);
  });
</script>

{#if player.active}
  <PlayerView title={name} meta={diagnostics} backLabel="Player test" onexit={() => void leave()} />
{:else}
  <div class="mova-root app">
    <World ambient="calm" />
    <Stage>
      <div class="drag" style="height: 140px" data-tauri-drag-region></div>
      <div class="mv-edge mv-edge--right mova-glass"><WindowButtons /></div>
      <section class="panel mova-solid">
        <h1 class="type-display-lg">Player test</h1>
        <p class="type-body">Opens a video inside this window with libmpv. Temporary, for the phase 1 proof.</p>
        <label class="type-label">
          Start at (seconds)
          <input class="mova-well" type="number" min="0" step="1" bind:value={startAt} />
        </label>
        <button class="mova-btn mova-btn--primary" onclick={() => void pick()}>Open file…</button>
        {#if stoppedAt !== null}
          <p class="type-secondary">Stopped at {formatTime(stoppedAt)} ({stoppedAt.toFixed(2)} s)</p>
        {/if}
        <p class="type-secondary">mpv {player.ready ? "ready" : "starting"}</p>
        {#if error}<p class="type-secondary error">{error}</p>{/if}
      </section>
      <a class="back type-label" href="/movies">Back to Movies</a>
    </Stage>
  </div>
{/if}

<style>
  .panel {
    position: absolute;
    left: 560px;
    top: 260px;
    width: 800px;
    padding: 48px;
    border-radius: var(--radius-xl);
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 20px;
  }
  h1,
  p {
    margin: 0;
  }
  p {
    color: var(--text-muted);
  }
  label {
    display: flex;
    align-items: center;
    gap: 16px;
  }
  input {
    width: 140px;
    height: 44px;
    padding: 0 16px;
    border-radius: var(--radius-pill);
    border: 1px solid var(--line-strong);
    color: var(--text);
    font: inherit;
  }
  .error {
    color: var(--danger);
  }
  .back {
    position: absolute;
    left: 96px;
    top: 60px;
    color: var(--text-muted);
  }
</style>
