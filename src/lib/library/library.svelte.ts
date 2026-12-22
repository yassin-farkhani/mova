// The library on screen: what Rust last said, kept up to date by its events.

import { getLibrary, onLibraryChanged, onScanProgress, scanStatus, type Library, type ScanStatus } from "#lib/api/library.ts";
import { getReviewList, onReviewChanged, type ReviewItem } from "#lib/api/review.ts";
import { getSettings } from "#lib/api/settings.ts";
import { notify } from "#lib/nav/notice.svelte.ts";

/** A scan reports a change per entry; the screen follows a few times a second. */
const RELOAD_GAP_MS = 300;

/** Runs `load` once now and once more at the end if it was asked for again meanwhile. */
function coalesced(load: () => Promise<void>): () => void {
  let busy = false;
  let again = false;
  return async function run() {
    if (busy) {
      again = true;
      return;
    }
    busy = true;
    do {
      again = false;
      await load().catch(notify);
      await new Promise((resolve) => setTimeout(resolve, RELOAD_GAP_MS));
    } while (again);
    busy = false;
  };
}

class LibraryStore {
  all: Library = $state.raw({ movies: [], shows: [] });
  review: ReviewItem[] = $state.raw([]);
  scan: ScanStatus = $state.raw({ running: false, done: 0, total: 0, problem: null, finishedAt: null });
  folder: string | null = $state(null);
  /** New and removed files are picked up by themselves. */
  watching = $state(true);
  /** Before this, an empty shelf only means "not yet". */
  loaded = $state(false);
  reviewLoaded = $state(false);

  readonly toReview = $derived(new Set(this.review.map((item) => item.key)));

  #reload = coalesced(async () => {
    this.all = await getLibrary();
    this.loaded = true;
  });
  #reloadReview = coalesced(async () => {
    this.review = await getReviewList();
    this.reviewLoaded = true;
  });

  /** Listens until the returned function is called. */
  start(): () => void {
    const listeners = [
      onLibraryChanged(this.#reload),
      onReviewChanged(this.#reloadReview),
      onScanProgress((status) => (this.scan = status)),
    ];
    // Asked after listening, so nothing that happens in between is missed.
    void Promise.all(listeners).then(async () => {
      this.#reload();
      this.#reloadReview();
      this.scan = await scanStatus();
      const settings = await getSettings();
      this.folder = settings.movaFolder;
      this.watching = settings.watchFolder;
    }, notify);
    return () => listeners.forEach((l) => void l.then((unlisten) => unlisten()));
  }
}

export const library = new LibraryStore();
