<script lang="ts">
  import { LANGUAGES } from "./languages.ts";
  import Pick from "./Pick.svelte";
  import { prefer, preferences } from "./preferences.svelte.ts";
  import Toggle from "./Toggle.svelte";

  const OWN = { value: "", text: "As in the video" };
</script>

<Pick title="Audio" text="Played when a video has it, unless you chose another track for that movie or show" value={preferences().audioLanguage} options={[OWN, ...LANGUAGES]} onpick={(audioLanguage) => void prefer({ audioLanguage })} />
<Toggle title="Subtitles" text="Show them when a video starts. S turns them on or off while it plays" on={preferences().subtitlesOn} onchange={(subtitlesOn) => void prefer({ subtitlesOn })} />
<Pick title="Subtitle language" text="From inside the video, or from an .srt or .ass file next to it" value={preferences().subtitleLanguage} options={[OWN, ...LANGUAGES]} onpick={(subtitleLanguage) => void prefer({ subtitleLanguage })} />
