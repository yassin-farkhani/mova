<script lang="ts">
  import { close } from "#lib/api/window.ts";
  import { stay } from "#lib/nav/quit.svelte.ts";
  import ConfirmDialog from "./ConfirmDialog.svelte";
</script>

<ConfirmDialog title="Quit Mova?" safe="Stay" choices={[{ text: "Quit", run: () => void close() }]} onclose={stay} />
