<script lang="ts">
  // A line of the edit panel whose value is chosen somewhere else.
  let {
    label,
    value,
    from,
    edited = false,
    action = "Change",
    disabled = false,
    onaction,
    onreset,
  }: {
    label: string;
    value: string;
    from: string;
    edited?: boolean;
    action?: string;
    disabled?: boolean;
    onaction: () => void;
    onreset?: () => void;
  } = $props();

  let focused = $state(false);
</script>

<div class={["mv-field", { "is-selected": focused }]} onfocusin={() => (focused = true)} onfocusout={() => (focused = false)}>
  <div class="mv-field__text">
    <span class="mv-field__label">{label}{#if edited}<span class="mv-edited">Edited</span>{/if}</span>
    <span class="mv-field__value">{value}</span>
    <span class="mv-field__from">{from}</span>
  </div>
  {#if edited && onreset}<button class="mova-btn mova-btn--quiet mova-ring" onclick={onreset}>Reset</button>{/if}
  <button class="mova-btn mova-ring" {disabled} onclick={onaction}>{action}</button>
</div>
