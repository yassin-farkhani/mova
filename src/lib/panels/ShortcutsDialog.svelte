<script lang="ts">
  // "Shortcuts and help": the keys of CLAUDE.md, by where they work.
  import { preferences } from "#lib/settings/preferences.svelte.ts";
  import Dialog from "./Dialog.svelte";

  let { onclose }: { onclose: () => void } = $props();

  const GROUPS: { title: string; keys: [string, string][] }[] = [
    {
      title: "Everywhere",
      keys: [
        ["Ctrl Tab", "Next section"],
        ["Ctrl ⇧ Tab", "Previous section"],
        ["← → ↑ ↓", "Move"],
        ["Enter", "Open or play"],
        ["Esc", "Back, or quit from Movies"],
        ["Ctrl K", "Search"],
      ],
    },
    {
      title: "Shelves and pages",
      keys: [
        ["F", "Next filter or season"],
        ["M", "Menu"],
        ["C", "Continue watching"],
        ["R", "Review matches"],
        ["E", "Edit"],
        ["I", "Details, where Enter plays"],
      ],
    },
    {
      title: "Player",
      keys: [
        ["Space", "Play or pause"],
        ["← →", `${preferences().seekStep} seconds`],
        ["⇧ ← →", "A minute"],
        ["↑ ↓", "Volume"],
        ["M", "Mute"],
        ["F", "Fullscreen"],
        ["A", "Audio"],
        ["S", "Subtitles"],
        ["N", "Next episode"],
      ],
    },
  ];
</script>

<Dialog title="Shortcuts" width={1180} {onclose} hints={() => ({ left: [{ key: "Esc", text: "Close", run: onclose }] })}>
  <div class="groups">
    {#each GROUPS as group (group.title)}
      <section>
        <h3>{group.title}</h3>
        <dl>
          {#each group.keys as [key, text] (text)}
            <div><dt><span class="mova-key">{key}</span></dt><dd>{text}</dd></div>
          {/each}
        </dl>
      </section>
    {/each}
  </div>
</Dialog>

<style>
  .groups {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 40px;
  }
  h3 {
    margin: 0 0 14px;
    font-size: 14px;
    line-height: 18px;
    font-weight: 800;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--accent-hi);
  }
  dl {
    margin: 0;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  dl div {
    display: flex;
    align-items: center;
    gap: 14px;
  }
  dt {
    flex: none;
    width: 104px;
  }
  dd {
    margin: 0;
    font-weight: 600;
  }
</style>
