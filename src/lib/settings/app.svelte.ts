// Mova itself: its version, and whether a newer one is out.

import { appStatus, type AppStatus } from "#lib/api/updates.ts";
import { notify } from "#lib/nav/notice.svelte.ts";

let status: AppStatus | undefined = $state.raw();

/** Nothing while GitHub is being asked. */
export const mova = () => status;

/** Once when Mova starts, and when the owner asks. */
export async function checkForUpdates() {
  status = undefined;
  try {
    status = await appStatus();
  } catch (error) {
    notify(error);
  }
}
