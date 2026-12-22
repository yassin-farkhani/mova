# Phase 3 kickoff prompt: screens

Paste everything below the line into Claude Code, opened in `C:\dev\projects\mova`.

---

We are starting phase 3 of Mova: every screen on real data. Re-read the Design and Keys sections of `CLAUDE.md` and open every file in `design/mockups/` (and `design/screens/*.png`). They are the spec: match them closely on the 1920 × 1080 stage.

How we work: same as before. One step at a time; two or three lines before each step; checks clean, commit, **go on without waiting**. Stop only at a **Checkpoint**, when something is unclear, or before a new dependency. PowerShell 5.1. Commits carry only my git identity.

Shared rules for every screen: selection moves with the arrows; on shelves, hovering a movie or show only highlights it, a click selects it and a click on the selected one opens it; in menus and the dock, selection follows the mouse; the dock has no Ctrl+Tab keycaps, unlike in the mockups; the selected item has the violet frame, lifts, and shows its floating label; Enter opens or plays; Esc goes back; hints at the bottom corners show the keys that work on that screen; the top-right status pill shows "N movies · N shows" and "Up to date", or "Scanning · x of y" with the violet meter while a scan runs, and the bell with the review count opens Review matches.

## Steps

1. **Shared components.** Port the screen classes into Svelte components: StatusPill, ContinueEdge (top-left: mark, in-progress faces, "Continue"), ShelfPill (filters with F), Shelf (two rows, horizontal, centered selected hero tile, partial columns fading at the edges, arrows), PosterTile (title and year always under the poster, compact), HeroTile, FloatingLabel, HintPills, NavDock, MenuPanel (the M menu: header, 2 × 3 options, quick rail), EditPanel, GlossButton. Keyboard focus model shared by all of them.

2. **Movies.** `movies.html` and `movies-menu.html`: shelf of movies and sagas (saga tiles with the rose count chip), filters All · New · Unwatched · Sagas, sort in the menu, the menu's six options wired (sort, filter, add folder opens the Mova folder in Explorer, rescan, review matches, edit the selected movie).

3. **Movie and saga pages.** `movie.html`: details from TMDB with overrides, resume or play from start, the four detail cards from the real file. `saga.html`: the saga's movies in order with watched checks, "Play next", edit saga (name, order, overview, images).

4. **Shows.** `shows.html`: shelf of shows with "N seasons" or "Miniseries", "2 new" when new episodes appear, the next-episode label. `show.html`: season bar (F), episode row with stills, watched checks and progress, resume the next episode.

5. **Edits.** `show-edit.html` and the same panel for movies, sagas, seasons and episodes: every field shows where its value comes from (folder, TMDB, edited), "Edited" badges, reset per field and "Reset to folders and TMDB". The seasons list maps folders to Season N, Specials or "Not part of the show". The note "Changes stay inside Mova…" is always visible. Everything goes through the override commands from phase 2.

6. **Review matches.** `review.html`: the list of items with reasons, candidates as tiles, search again, use this match, "Not on TMDB: keep the folder name", skip.

7. **Continue and Search.** Continue: a shelf of in-progress movies and next episodes, most recent first. Search (`search.html`): Ctrl+K from anywhere, FTS5 with prefix matching, results grouped as Shows, Movies and Episodes with the matched words highlighted.

8. **Checkpoint.** Run the app on my real library and show me screenshots of each screen next to its mockup. Fix the differences I point out, then tag `v0.3.0`.

Build the motion in from the start. Read design/motion.md and design/motion-lab/index.html before step 1.
For the shelf layout and movement (fixed grid, hero growing in place, stretched column mate, camera, waves, bubbles), they win over the mockups and over the shelf description in this prompt.
Follow docs/motion-prompt.md as part of each step instead of as a separate pass: animate each screen when you build it. The player's motion waits for phase 4.
After step 2 (Movies), stop and let me try the shelf before you go on.