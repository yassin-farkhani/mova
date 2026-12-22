<script lang="ts">
  // Which season something is: a number, "Specials" or "Not part of the show".
  import Choice from "#lib/components/Choice.svelte";
  import type { Place } from "./edits.ts";

  let { place, seasons, label, edited = false, onpick }: { place: Place; seasons: readonly number[]; label: string; edited?: boolean; onpick: (place: Place) => void } = $props();

  const options = $derived([...seasons.map((number) => ({ value: String(number), text: `Season ${number}` })), { value: "0", text: "Specials" }, { value: "out", text: "Not part of the show" }]);
</script>

<Choice
  value={place === null ? null : String(place)}
  {options}
  {label}
  tone={place === "out" || place === null ? "muted" : edited ? "violet" : undefined}
  placeholder="Choose a season"
  onpick={(value) => onpick(value === "out" ? "out" : Number(value))}
/>
