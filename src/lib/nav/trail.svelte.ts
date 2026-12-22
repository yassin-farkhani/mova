// The way back from a screen that can be opened from several places: a movie
// opened from its saga goes back to the saga, one opened from Search goes back
// to the results.

const PAGE = /^\/(movies|shows)\/.+/;
const REVIEW = "/review";

export const isPage = (path: string) => PAGE.test(path);

let trail: readonly string[] = $state.raw([]);

/** Follows every navigation between screens. */
export function follow(from: string, to: string) {
  if (!isPage(to) && to !== REVIEW) trail = [];
  else if (trail.at(-1) === to) trail = trail.slice(0, -1);
  else if (from !== to) trail = [...trail, from];
}

/** Where Esc goes: where the screen was opened from, or the section it belongs to. */
export const wayBack = (path: string) => trail.at(-1) ?? (path === REVIEW ? "/movies" : `/${path.split("/")[1]}`);
