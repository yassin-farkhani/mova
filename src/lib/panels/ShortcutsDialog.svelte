<script lang="ts">
  // "Shortcuts and help": the keys of CLAUDE.md, by where they work.
  import Overlay from "./Overlay.svelte";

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
        ["← →", "10 seconds"],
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

<Overlay {onclose} hints={() => ({ left: [{ key: "Esc", text: "Close", run: onclose }] })}>
  <div class="mova-dialog" role="dialog" aria-modal="true" aria-label="Shortcuts">
    <h2 class="mova-dialog__title">Shortcuts</h2>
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
  </div>
</Overlay>

<style>
  .mova-dialog {
    position: absolute;
    left: 50%;
    top: 50%;
    z-index: 8;
    width: 1180px;
    padding: 40px 48px 44px;
    background: linear-gradient(180deg, rgba(255, 255, 255, 0.07) 0%, rgba(255, 255, 255, 0) 30%), rgba(26, 23, 33, 0.95);
    translate: -50% -56%;
    animation: panel-in var(--duration-panel) var(--ease-spring);
  }
  @keyframes panel-in {
    from {
      opacity: 0;
      transform: translateY(24px) scale(0.94);
    }
    to {
      opacity: 1;
      transform: none;
    }
  }
  .mova-dialog__title {
    font-size: 40px;
    line-height: 46px;
  }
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
