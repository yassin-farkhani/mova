<script lang="ts">
  // One of several values: Chromium's stylable select, so its list looks like
  // the rest of Mova.
  let {
    value,
    options,
    label,
    tone,
    placeholder,
    onpick,
  }: {
    /** Nothing while none is chosen. */
    value: string | null;
    options: readonly { value: string; text: string }[];
    label: string;
    tone?: "violet" | "muted";
    placeholder?: string;
    onpick: (value: string) => void;
  } = $props();

  /** An open list keeps its keys: the panel would close, or go to the next field. */
  function onkeydown(event: KeyboardEvent & { currentTarget: HTMLSelectElement }) {
    if (event.currentTarget.matches(":open")) event.stopPropagation();
  }
</script>

<select
  class={["mv-pick mova-ring", { "is-violet": tone === "violet", "is-muted": tone === "muted" }]}
  aria-label={label}
  value={value ?? ""}
  onchange={(event) => onpick(event.currentTarget.value)}
  {onkeydown}
>
  {#if value === null}<option value="" disabled hidden>{placeholder}</option>{/if}
  {#each options as option (option.value)}<option value={option.value}>{option.text}</option>{/each}
</select>

<style>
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
