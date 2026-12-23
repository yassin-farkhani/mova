// Where the owner was on each shelf, kept while Mova is open, so coming back
// to a section or from a page lands on the same title.

import { SvelteMap } from "svelte/reactivity";
import type { MovieSort } from "./movies.ts";
import type { ShowSort } from "./shows.ts";

export class Place<Sort> {
  sort: Sort;
  #key: string | undefined = $state();
  #index = 0;

  constructor(sort: Sort) {
    this.sort = $state(sort);
  }

  /** The place of the selected title in `keys`, or the nearest one if it has gone. */
  indexIn(keys: readonly string[]): number {
    const at = this.#key === undefined ? 0 : keys.indexOf(this.#key);
    return at === -1 ? Math.max(0, Math.min(this.#index, keys.length - 1)) : at;
  }

  select(key: string, index: number) {
    this.#key = key;
    this.#index = index;
  }
}

/** The movie last selected on each saga page. */
export const sagasPlace = new SvelteMap<string, string>();

/** The season and episode last chosen on each show page. */
export const showsPages = new SvelteMap<string, { tab: string; episode?: string }>();

/** Continue has one order. */
export const continuePlace = new Place(null);
export const showsPlace = new Place<ShowSort>("recent");
export const moviesPlace = new Place<MovieSort>("recent");
