<script lang="ts">
  // Which season something is: a number, "Specials" or "Not part of the show".
  import type { Place } from "./edits.ts";

  let { place, seasons, label, edited = false, onpick }: { place: Place; seasons: readonly number[]; label: string; edited?: boolean; onpick: (place: Place) => void } = $props();

  /** An open list keeps its keys: the panel would close, or go to the next field. */
  function onkeydown(event: KeyboardEvent & { currentTarget: HTMLSelectElement }) {
    if (event.currentTarget.matches(":open")) event.stopPropagation();
  }
</script>

<select
  class={["mv-pick mova-ring", { "is-violet": edited && place !== "out", "is-muted": place === "out" || place === null }]}
  aria-label={label}
  value={String(place)}
  onchange={(event) => {
    const { value } = event.currentTarget;
    onpick(value === "out" ? "out" : Number(value));
  }}
  {onkeydown}
>
  {#if place === null}<option value="null" disabled hidden>Choose a season</option>{/if}
  {#each seasons as number (number)}<option value={String(number)}>Season {number}</option>{/each}
  <option value="0">Specials</option>
  <option value="out">Not part of the show</option>
</select>

<style>
  /* Chromium's stylable select: the list looks like the rest of Mova. */
  select,
  select::picker(select) {
    appearance: base-select;
  }
  select {
    width: 100%;
    outline: none;
    cursor: pointer;
  }
  select::picker-icon {
    content: "";
    width: 10px;
    height: 10px;
    margin: -5px 4px 0 0;
    border: solid currentColor;
    border-width: 0 2.5px 2.5px 0;
    transform: rotate(45deg);
  }
  select::picker(select) {
    max-height: 340px;
    margin: 8px 0;
    padding: 8px;
    border: 1px solid var(--glass-edge);
    border-radius: 24px;
    background: var(--solid-3);
    box-shadow: var(--shadow-3);
    overflow-y: auto;
    scrollbar-width: none;
  }
  option {
    padding: 9px 14px;
    border-radius: 16px;
    outline: none;
    font-family: var(--font-ui);
    font-size: 17px;
    line-height: 22px;
    font-weight: 700;
    color: var(--text);
    cursor: pointer;
  }
  option::checkmark {
    display: none;
  }
  option:hover,
  option:focus {
    background: rgba(255, 255, 255, 0.1);
  }
  option:checked {
    color: #fff;
    background: linear-gradient(180deg, var(--accent-top), var(--accent-deep));
  }
</style>
