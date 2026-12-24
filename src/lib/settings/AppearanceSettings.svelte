<script lang="ts">
  import { chooseMusic } from "#lib/api/settings.ts";
  import { cue } from "#lib/sound/cues.ts";
  import { notify } from "#lib/nav/notice.svelte.ts";
  import Pick from "./Pick.svelte";
  import { prefer, preferences } from "./preferences.svelte.ts";
  import Row from "./Row.svelte";
  import Toggle from "./Toggle.svelte";

  const MOTION = [
    { value: "on", text: "On" },
    { value: "off", text: "Off" },
    { value: "system", text: "Same as Windows" },
  ] as const;
  const VOLUMES = [{ value: 0, text: "Off" }, ...[10, 20, 30, 40, 50, 75, 100].map((value) => ({ value, text: `${value}%` }))];

  const music = $derived(preferences().musicFile);

  async function changeMusic() {
    try {
      const picked = await chooseMusic(music || undefined);
      if (picked) await prefer({ musicFile: picked });
    } catch (error) {
      notify(error);
    }
  }
</script>

<Pick title="Animations" text="The waves, the bubbles and how screens move" value={preferences().motion} options={MOTION} onpick={(motion) => void prefer({ motion })} />
<Toggle title="Shortcut keys on buttons" text="Show the small white keys on top of the buttons, here and in the player. The keys work either way" on={preferences().showKeys} onchange={(showKeys) => void prefer({ showKeys })} />
<Pick
  title="Menu sounds"
  text="When you move, open something or go back. Never over a video"
  value={preferences().soundVolume}
  options={VOLUMES}
  onpick={(soundVolume) => {
    void prefer({ soundVolume });
    cue("confirm");
  }}
/>
<Row title="Background music" text={music || "A music file of yours, in a loop. It stops while you watch something"}>
  {#if music}<button class="mova-btn mova-ring" onclick={() => void prefer({ musicFile: "" })}>Remove</button>{/if}
  <button class="mova-btn mova-ring" onclick={changeMusic}>{music ? "Change" : "Choose"}</button>
</Row>
{#if music}
  <Pick title="Music volume" text="Only of the background music, not of your videos" value={preferences().musicVolume} options={VOLUMES} onpick={(musicVolume) => void prefer({ musicVolume })} />
{/if}
