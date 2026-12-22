// How the owner wants Mova to look, as saved in the settings.

import { setShowKeys, type Settings } from "#lib/api/settings.ts";
import { notify } from "#lib/nav/notice.svelte.ts";

class Appearance {
  /** The white keycaps on top of the buttons. */
  keys = $state(false);

  load(settings: Settings) {
    this.keys = settings.showKeys;
  }

  async setKeys(on: boolean) {
    this.keys = on;
    try {
      await setShowKeys(on);
    } catch (error) {
      this.keys = !on;
      notify(error);
    }
  }
}

export const appearance = new Appearance();
