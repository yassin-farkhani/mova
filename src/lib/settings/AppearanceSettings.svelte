<script lang="ts">
  import Pick from "./Pick.svelte";
  import { prefer, preferences } from "./preferences.svelte.ts";
  import Toggle from "./Toggle.svelte";

  const MOTION = [
    { value: "on", text: "On" },
    { value: "off", text: "Off" },
    { value: "system", text: "Same as Windows" },
  ] as const;
</script>

<Pick title="Animations" text="The waves, the bubbles and how screens move" value={preferences().motion} options={MOTION} onpick={(motion) => void prefer({ motion })} />
<Toggle title="Shortcut keys on buttons" text="Show the small white keys on top of the buttons, here and in the player. The keys work either way" on={preferences().showKeys} onchange={(showKeys) => void prefer({ showKeys })} />
