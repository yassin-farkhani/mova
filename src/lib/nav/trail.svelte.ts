// The way back from a page: a movie opened from its saga goes back to the saga,
// one opened from Search goes back to the results.

const PAGE = /^\/(movies|shows)\/.+/;

export const isPage = (path: string) => PAGE.test(path);

let trail: readonly string[] = $state.raw([]);

/** Follows every navigation between screens. */
export function follow(from: string, to: string) {
  if (!isPage(to)) trail = [];
  else if (trail.at(-1) === to) trail = trail.slice(0, -1);
  else if (from !== to) trail = [...trail, from];
}

/** Where Esc goes on a page: where it was opened from, or its section. */
export const wayBack = (path: string) => trail.at(-1) ?? `/${path.split("/")[1]}`;
