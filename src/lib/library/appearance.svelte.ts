// How the owner wants Mova to look, as saved in the settings.

import { setShowMeter, type Settings } from "#lib/api/settings.ts";
import { notify } from "#lib/nav/notice.svelte.ts";

class Appearance {
  /** The library meter in the top-right corner. */
  meter = $state(false);

  load(settings: Settings) {
    this.meter = settings.showMeter;
  }

  async setMeter(on: boolean) {
    this.meter = on;
    try {
      await setShowMeter(on);
    } catch (error) {
      this.meter = !on;
      notify(error);
    }
  }
}

export const appearance = new Appearance();
