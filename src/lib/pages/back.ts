import { library } from "#lib/library/library.svelte.ts";
import { sections } from "#lib/nav/sections.ts";
import { wayBack } from "#lib/nav/trail.svelte.ts";

/** Where a page goes back to, by name: its section, a saga, the search. */
export function backFrom(pathname: string): { text: string; path: string } {
  const path = wayBack(pathname);
  const section = sections.find((s) => s.path === path);
  const saga = library.all.movies.find((e) => path === `/movies/${encodeURIComponent(e.key)}`);
  return { path, text: section?.label ?? saga?.title.value ?? "Back" };
}
