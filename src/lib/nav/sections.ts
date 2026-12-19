// The five sections of the NavDock, in dock order.

export interface Section {
  path: string;
  label: string;
  icon: string;
}

export const sections: readonly Section[] = [
  { path: "/movies", label: "Movies", icon: "/brand/icons/all-films.png" },
  { path: "/shows", label: "Shows", icon: "/brand/icons/library.png" },
  { path: "/continue", label: "Continue", icon: "/brand/icons/continue-watching.png" },
  { path: "/search", label: "Search", icon: "/brand/icons/search.png" },
  { path: "/settings", label: "Settings", icon: "/brand/icons/settings.png" },
];

/** The section a path belongs to, or -1 outside the five sections. */
export function sectionIndex(pathname: string): number {
  return sections.findIndex((s) => pathname === s.path || pathname.startsWith(`${s.path}/`));
}

/** The section `step` places after the current one, wrapping around (Ctrl+Tab, Ctrl+Shift+Tab). */
export function stepSection(pathname: string, step: 1 | -1): Section {
  const current = sectionIndex(pathname);
  const from = current === -1 ? (step === 1 ? -1 : 0) : current;
  return sections[(from + step + sections.length) % sections.length];
}
