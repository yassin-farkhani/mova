<script lang="ts">
  // A bar over video (design/components/SeekBar.md): track, buffered range,
  // violet fill, chapter ticks, pearl thumb and a bubble under the pointer.
  // Also the volume bar, without buffer, ticks or bubble.
  let {
    value,
    max,
    buffered = 0,
    ticks = [],
    label,
    bubble,
    onchange,
  }: {
    value: number;
    max: number;
    buffered?: number;
    ticks?: number[];
    label: string;
    /** Text for the bubble at a value under the pointer; no bubble when missing. */
    bubble?: (value: number) => string;
    /** Called on release (and on click) with the new value. */
    onchange: (value: number) => void;
  } = $props();

  let bar: HTMLDivElement | undefined = $state();
  let hover: number | null = $state(null);
  let dragging = $state(false);

  const pct = (v: number) => (max > 0 ? Math.max(0, Math.min(100, (v / max) * 100)) : 0);
  const shown = $derived(dragging && hover !== null ? hover : value);

  // Pointer and bar rectangle are both in zoomed (visual) pixels, so the
  // ratio is right whatever the stage's zoom is.
  function valueAt(event: PointerEvent): number {
    if (!bar) return 0;
    const r = bar.getBoundingClientRect();
    return (Math.max(0, Math.min(1, (event.clientX - r.left) / r.width)) || 0) * max;
  }

  function down(event: PointerEvent) {
    if (event.button !== 0) return;
    bar?.setPointerCapture(event.pointerId);
    dragging = true;
    hover = valueAt(event);
  }
  function up(event: PointerEvent) {
    if (!dragging) return;
    dragging = false;
    onchange(valueAt(event));
  }
</script>

<div
  bind:this={bar}
  class={["mova-seek", { "is-active": dragging }]}
  role="slider"
  tabindex="-1"
  aria-label={label}
  aria-valuemin={0}
  aria-valuemax={Math.round(max)}
  aria-valuenow={Math.round(value)}
  onpointerdown={down}
  onpointerup={up}
  onpointermove={(e) => (hover = valueAt(e))}
  onpointerleave={() => !dragging && (hover = null)}
>
  <div class="mova-seek__track">
    {#if buffered > 0}<div class="mova-seek__buffer" style:width="{pct(buffered)}%"></div>{/if}
    <div class="mova-seek__fill" style:width="{pct(shown)}%"></div>
    {#each ticks as t, i (i)}<span class="mova-seek__tick" style:left="{pct(t)}%"></span>{/each}
  </div>
  <span class="mova-seek__thumb" style:left="{pct(shown)}%"></span>
  {#if bubble && hover !== null}
    <span class="mova-seek__bubble" style:left="{pct(hover)}%">{bubble(hover)}</span>
  {/if}
</div>
