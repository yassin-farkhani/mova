<script lang="ts" generics="T extends string | number">
  import Choice from "#lib/components/Choice.svelte";
  import Row from "./Row.svelte";

  let { title, text, value, options, onpick }: { title: string; text: string; value: T; options: readonly { value: T; text: string }[]; onpick: (value: T) => void } = $props();
</script>

<Row {title} {text}>
  <Choice
    value={String(value)}
    options={options.map((o) => ({ value: String(o.value), text: o.text }))}
    label={title}
    onpick={(picked) => {
      const option = options.find((o) => String(o.value) === picked);
      if (option) onpick(option.value);
    }}
  />
</Row>
