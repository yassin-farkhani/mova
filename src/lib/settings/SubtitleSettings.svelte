<script lang="ts">
  // Everything about subtitles that is the same for every video. A file loaded
  // for one video and its timing are in the player.
  import { chooseFolder } from "#lib/api/settings.ts";
  import { notify } from "#lib/nav/notice.svelte.ts";
  import ColorRow from "./ColorRow.svelte";
  import { AS_IN_VIDEO, LANGUAGES } from "./languages.ts";
  import Pick from "./Pick.svelte";
  import { prefer, preferences, preferSubtitles } from "./preferences.svelte.ts";
  import Row from "./Row.svelte";
  import { FONTS, OWN_STYLE, previewCss, SIZES } from "./subtitles.ts";
  import Toggle from "./Toggle.svelte";

  const percents = (...list: number[]) => list.map((value) => ({ value, text: `${value}%` }));
  const steps = (...list: [value: number, text: string][]) => list.map(([value, text]) => ({ value, text }));

  const FONT_NAMES = FONTS.map((value) => ({ value, text: value === OWN_STYLE.font ? `${value} (Mova)` : value }));
  const OUTLINES = steps([0, "None"], [8, "Thin"], [16, "Normal"], [26, "Thick"], [40, "Very thick"]);
  const SHADOWS = steps([0, "None"], [10, "Small"], [20, "Medium"], [35, "Large"]);
  const LETTERS = steps([-5, "Tight"], [0, "Normal"], [10, "Wide"], [20, "Very wide"]);
  const LINES = steps([-80, "Tight"], [0, "Normal"], [60, "Wide"], [120, "Very wide"]);
  const PLACES = [
    { value: "bottom", text: "Bottom" },
    { value: "top", text: "Top" },
  ];
  const SIDES = [
    { value: "left", text: "Left" },
    { value: "center", text: "Center" },
    { value: "right", text: "Right" },
  ] as const;

  const style = $derived(preferences().subtitleStyle);
  const folder = $derived(preferences().subtitleFolder);
  const mine = $derived(JSON.stringify(style) !== JSON.stringify(OWN_STYLE));

  async function changeFolder() {
    try {
      const picked = await chooseFolder(folder || undefined, "Choose a folder with subtitles");
      if (picked) await prefer({ subtitleFolder: picked });
    } catch (error) {
      notify(error);
    }
  }
</script>

<div class="preview" style:align-items={style.atTop ? "start" : "end"} style:justify-content={style.align} role="img" aria-label="How subtitles look">
  <p style={previewCss(style)}>This is how your subtitles look.<br />¿Se ve bien? Ça va, schön!</p>
</div>

<div class="list">
  <Toggle title="Subtitles" text="Show them when a video starts. S turns them on or off while it plays" on={preferences().subtitlesOn} onchange={(subtitlesOn) => void prefer({ subtitlesOn })} />
  <Pick title="Language" text="A file named like the video, next to it, always goes first. This decides among the rest" value={preferences().subtitleLanguage} options={[AS_IN_VIDEO, ...LANGUAGES]} onpick={(subtitleLanguage) => void prefer({ subtitleLanguage })} />
  <Row title="Another folder" text={folder ? `${folder} · files named like the video` : "Also look for files named like the video in a folder of yours. For a single file, press S in the player"}>
    {#if folder}<button class="mova-btn mova-ring" onclick={() => void prefer({ subtitleFolder: "" })}>Remove</button>{/if}
    <button class="mova-btn mova-ring" onclick={changeFolder}>{folder ? "Change" : "Choose"}</button>
  </Row>

  <h3>Text</h3>
  <Pick title="Font" text="Exo 2 is the one Mova uses. Letters it does not have come from Windows" value={style.font} options={FONT_NAMES} onpick={(font) => void preferSubtitles({ font })} />
  <Pick title="Size" text="It grows and shrinks with the window. You can also change it in the player" value={style.size} options={percents(...SIZES)} onpick={(size) => void preferSubtitles({ size })} />
  <Toggle title="Bold" text="Heavier letters" on={style.bold} onchange={(bold) => void preferSubtitles({ bold })} />
  <Toggle title="Italic" text="Slanted letters, for every line" on={style.italic} onchange={(italic) => void preferSubtitles({ italic })} />
  <ColorRow title="Color" text="Of the letters" value={style.color} onpick={(color) => void preferSubtitles({ color })} />
  <Pick title="Opacity" text="Lower lets the picture through" value={style.opacity} options={percents(100, 90, 80, 70, 60, 50)} onpick={(opacity) => void preferSubtitles({ opacity })} />
  <Pick title="Space between letters" text="In every line" value={style.letterSpacing} options={LETTERS} onpick={(letterSpacing) => void preferSubtitles({ letterSpacing })} />
  <Pick title="Space between lines" text="When there are two or more" value={style.lineSpacing} options={LINES} onpick={(lineSpacing) => void preferSubtitles({ lineSpacing })} />

  <h3>Around the text</h3>
  <Pick title="Outline" text="A line around each letter, so it reads on any picture" value={style.outline} options={OUTLINES} onpick={(outline) => void preferSubtitles({ outline })} />
  <ColorRow title="Outline color" text="Black reads best with light letters" value={style.outlineColor} onpick={(outlineColor) => void preferSubtitles({ outlineColor })} />
  <Pick title="Shadow" text={style.background > 0 ? "Not seen while there is a background" : "Below and to the right of the letters"} value={style.shadow} options={SHADOWS} onpick={(shadow) => void preferSubtitles({ shadow })} />
  <Pick title="Background" text="A box behind the text, and how solid it is" value={style.background} options={[{ value: 0, text: "None" }, ...percents(25, 50, 75, 100)]} onpick={(background) => void preferSubtitles({ background })} />
  <ColorRow title="Background color" text={style.background > 0 ? "Of the box" : "Only seen with a background"} value={style.backgroundColor} onpick={(backgroundColor) => void preferSubtitles({ backgroundColor })} />

  <h3>Place</h3>
  <Pick title="Position" text="Where on the screen" value={style.atTop ? "top" : "bottom"} options={PLACES} onpick={(place) => void preferSubtitles({ atTop: place === "top" })} />
  <Pick title="Distance from the edge" text="In percent of the height of the screen" value={style.distance} options={percents(1, 3, 5, 8, 12, 18, 25)} onpick={(distance) => void preferSubtitles({ distance })} />
  <Pick title="Alignment" text="To one side or in the middle" value={style.align} options={SIDES} onpick={(align) => void preferSubtitles({ align })} />
  <Toggle title="Use the black bars" text="Subtitles may go below the picture of a wide movie, instead of on top of it" on={style.blackBars} onchange={(blackBars) => void preferSubtitles({ blackBars })} />

  <h3>Other</h3>
  <Toggle title="Change styled subtitles too" text="Some .ass files come with their own fonts, colors and signs. On, they look like the rest" on={style.restyle} onchange={(restyle) => void preferSubtitles({ restyle })} />
  <Row title="Back to the look of Mova" text="Everything from Text down goes back to how it came. Subtitles that are pictures, as on many discs, always keep their own look">
    <button class="mova-btn mova-ring" aria-disabled={!mine} onclick={() => mine && void preferSubtitles(OWN_STYLE)}>Reset</button>
  </Row>
</div>

<style>
  /* Dark on one side and bright on the other: subtitles meet both. */
  .preview {
    flex: none;
    display: flex;
    height: 150px;
    padding: 14px 28px;
    border: 1px solid var(--glass-edge);
    border-radius: 26px;
    background: linear-gradient(100deg, #15131f 0%, #3b2f5c 38%, #7f8fb0 68%, #dfe6ea 100%);
    overflow: hidden;
  }
  .preview p {
    margin: 0;
    paint-order: stroke fill;
    white-space: nowrap;
  }
  .list {
    display: flex;
    flex-direction: column;
    gap: 12px;
    min-height: 0;
    /* Room for the frame of the selected row. */
    margin: 0 -14px;
    padding: 8px 14px 14px;
    overflow-y: auto;
    scrollbar-width: none;
    scroll-padding: 60px 0;
  }
  .list > :global(*) {
    flex: none;
  }
  h3 {
    margin: 14px 0 0 6px;
    font-size: 15px;
    line-height: 20px;
    font-weight: 800;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--accent-hi);
  }
</style>
