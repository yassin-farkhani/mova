// Arrows on a page: ↑ and ↓ go from one zone to the next (buttons, seasons, a
// row of tiles), ← and → move inside the one that has the focus.

export interface Zone {
  root: () => HTMLElement | undefined;
  /** Where the focus lands coming from another zone; its first control if not given. */
  focus?: () => void;
  /** ← and →; from one control to the next if not given. */
  move?: (step: 1 | -1) => void;
}

const controls = (zone: Zone) => [...(zone.root()?.querySelectorAll<HTMLElement>("button:not(:disabled)") ?? [])];

export const enterZone = (zone: Zone) => (zone.focus ? zone.focus() : controls(zone)[0]?.focus());

/** Returns whether it used the key; ↓ on the last zone is free to go to the dock. */
export function zoneKey(event: KeyboardEvent, zones: readonly Zone[]): boolean {
  if (event.ctrlKey || !event.key.startsWith("Arrow")) return false;
  const shown = zones.filter((zone) => controls(zone).length > 0);
  const at = shown.findIndex((zone) => zone.root()?.contains(document.activeElement));
  if (at === -1) {
    // The dock has the focus, or nothing has.
    if (document.activeElement !== document.body || shown.length === 0) return false;
    enterZone(shown[0]);
    return true;
  }
  const zone = shown[at];
  switch (event.key) {
    case "ArrowUp":
      if (at > 0) enterZone(shown[at - 1]);
      return true;
    case "ArrowDown":
      if (at === shown.length - 1) return false;
      enterZone(shown[at + 1]);
      return true;
    default: {
      const step = event.key === "ArrowRight" ? 1 : -1;
      if (zone.move) zone.move(step);
      else {
        const list = controls(zone);
        list[list.indexOf(document.activeElement as HTMLElement) + step]?.focus();
      }
      return true;
    }
  }
}
