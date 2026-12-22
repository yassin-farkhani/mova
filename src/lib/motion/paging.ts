// Opening a movie or show: the tile's art, thumbnail and title fly to their
// places on the page, and back (design/motion.md, Opening a movie or show).

import type { OnNavigate } from "$app/navigation";
import { motionOn } from "./motion.ts";

const root = document.documentElement;

/** Whether a page is being opened or closed right now. */
export const isPaging = () => root.classList.contains("paging");

/** For `onNavigate`: resolves once the old screen has been captured. */
export function turnPage(navigation: OnNavigate): Promise<void> | undefined {
  if (!motionOn() || !document.startViewTransition) return undefined;
  // The names are only there during the transition: at rest they would cost layers.
  root.classList.add("paging");
  return new Promise((resolve) => {
    const transition = document.startViewTransition(async () => {
      resolve();
      await navigation.complete;
    });
    latest = transition;
    void transition.finished.finally(() => {
      if (latest === transition) root.classList.remove("paging");
    });
  });
}

let latest: ViewTransition | undefined;
