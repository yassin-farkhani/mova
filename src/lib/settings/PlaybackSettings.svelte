<script lang="ts">
  import { AS_IN_VIDEO, LANGUAGES } from "./languages.ts";
  import Pick from "./Pick.svelte";
  import { prefer, preferences } from "./preferences.svelte.ts";
  import Toggle from "./Toggle.svelte";

  const seconds = (...list: number[]) => list.map((value) => ({ value, text: `${value} seconds` }));
</script>

<Toggle
  title="Hardware decoding"
  text="Let the graphics chip play the video: cooler, quieter and easier on the battery. Turn it off if the picture looks wrong"
  on={preferences().hardwareDecoding}
  onchange={(hardwareDecoding) => void prefer({ hardwareDecoding })}
/>
<Pick title="Audio language" text="Played when a video has it, unless you chose another track for that movie or show" value={preferences().audioLanguage} options={[AS_IN_VIDEO, ...LANGUAGES]} onpick={(audioLanguage) => void prefer({ audioLanguage })} />
<Pick title="Skip with ← and →" text="How far the arrows and the round buttons go. With Shift, always a minute" value={preferences().seekStep} options={seconds(5, 10, 15, 30)} onpick={(seekStep) => void prefer({ seekStep })} />
<Toggle title="Play the next one" text="At the end of an episode, or of a movie in a saga, go on with the next" on={preferences().autoplayNext} onchange={(autoplayNext) => void prefer({ autoplayNext })} />
<Pick title="Announce it" text="How long before the end the Up next card appears" value={preferences().countdown} options={seconds(5, 10, 20, 30)} onpick={(countdown) => void prefer({ countdown })} />
