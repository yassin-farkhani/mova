# Phase 1 kickoff prompt: base and player proof

Paste everything below the line into Claude Code, opened in `C:\dev\projects\mova`.

---

We are starting phase 1 of Mova: the base and the player proof. Read `CLAUDE.md`, `docs/decisions.md`, `design/README.md` and `design/components/*.md`, and open `design/mockups/player-episode.html` and `design/mockups/player-tracks.html` before doing anything.

How we work (this project is urgent):

- Go one step at a time, in order. Before each step, say in two or three lines what you will do.
- After each step, make sure `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test` and `npm run check` are clean, commit with a short imperative message, and **go on to the next step without waiting**.
- Stop and wait for me only where a step says **Checkpoint**, when something in the spec is unclear or contradictory, or before installing anything system-wide or adding a dependency not in `CLAUDE.md`.
- If a library behaves differently from what `CLAUDE.md` assumes, check its current docs and tell me.
- PowerShell 5.1: no `&&`.
- Commits carry only my git identity: no Co-Authored-By or "Generated with" lines (see Authorship in `CLAUDE.md`).

## Steps

0. **Toolchain and git.** Check `node -v`, `npm -v`, `rustc -V`, `cargo -V` and the MSVC build tools; list what is missing and how to install it. Check `git config user.name`, `git config user.email` and `git config core.hooksPath` (set the last one to `.githooks` in this repo if missing). **Checkpoint:** show me the name and email and what is missing.

1. **Scaffold.** Run `npm create tauri-app@latest -- --help` to see the current options, then scaffold SvelteKit + TypeScript with npm, product name `Mova`, identifier `io.github.yassinfarkhani.mova`, into a temporary folder, and move it into the repo root without overwriting `CLAUDE.md`, `README.md`, `LICENSE`, `.gitignore`, `.claude/`, `.githooks/`, `design/` or `docs/`. Upgrade to SvelteKit 3 the way Onda did (config in the `sveltekit()` plugin, `#lib/*` alias, adapter-static SPA with `fallback: 'index.html'`, root `+layout.ts` with `ssr = false`). Window: title "Mova", starts maximized, minimum 1280 × 720, `decorations: false`, `transparent: true`, `visible: false` until the first paint (no white flash). A strict CSP, not `null`. Add `single-instance`, `window-state` (not saving decorations) and `dialog`. Remove the template demo. Generate the app icons from `design/brand/logo/mova-mark.png` with `npx tauri icon`.

2. **Design foundation.** Copy `design/tokens.css`, `design/components.css` and `design/screens.css` into `src/lib/styles/`; remove the `@font-face` rules and import `@fontsource-variable/exo-2` (upright and italic). Copy `design/brand/` into `static/brand/`. Build the 1920 × 1080 stage that scales to the window (`zoom`, centered, ambient World background around it), the custom title bar pill with working minimize, maximize, close and drag, and the bottom NavDock with the five sections (Movies, Shows, Continue, Search, Settings) as empty routes. Ctrl+Tab and Ctrl+Shift+Tab switch sections. `data-theme="dark"`, `data-motion="system"`.

3. **libmpv in the window.** Add `tauri-plugin-libmpv` pinned `=0.3.2` and `tauri-plugin-libmpv-api` 0.3.2 (`npm run tauri add libmpv`, then pin). Fetch the DLLs with `npx tauri-plugin-libmpv-api setup-lib` (LGPL `mpv-dev` build, not v3; check that it picked those), keep them in `src-tauri/lib/` (git-ignored) and bundle them as resources. Add a temporary `/player-test` route: "Open file…" with the dialog plugin, then play the file inside the main window with the controls from `design/mockups/player-episode.html` drawn on top (play/pause, seek bar with time, ±10 s, volume, audio and subtitle menus, fullscreen). The page background goes transparent while playing and comes back after. mpv options from "Player defaults" in `CLAUDE.md`.

4. **Prove it.** Write `docs/player-proof.md` with a table of these checks and run each one on my laptop with a 4K HEVC 10-bit MKV with several audio and subtitle tracks, a 1080p H.264 MP4, and an MKV with a `.srt` next to it (I will put them in `samples/`):
   1. The window opens without a white flash.
   2. Both formats play inside the window, under the controls.
   3. Hardware decoding is on (`hwdec-current` reports `d3d11va` or similar); note CPU use while playing the 4K file.
   4. The controls draw above the video and stay readable.
   5. Seeking is accurate and the time updates about 4 times a second (`observeProperties`).
   6. Audio and subtitle tracks are listed from `track-list` and switch live; the external `.srt` shows up.
   7. Fullscreen on and off (F and double-click) keeps the video sized right; so do resize and maximize.
   8. Keys work: Space, ← →, ↑ ↓, M, F, A, S, Esc.
   9. The frameless transparent window still drags, resizes and has its shadow and rounded corners.
   10. Controls and the cursor hide after 3 s without input and come back on movement.
   11. Stopping and opening another file works; closing the window releases mpv without a crash.
   12. Starting at a saved position works (`start=`), and the position can be read back on stop.
   13. The strict CSP does not block the plugin.
   14. `npm run tauri build` produces an installer that plays a file on this machine with the bundled DLLs.

   **Checkpoint:** show me the table with pass or fail and notes. If any of 2, 4, 7, 9 or 14 fails, propose the fix or the fallback from `docs/decisions.md` before going on.

5. **Clean up.** Keep the player code as `src/lib/player/` (module + components) for phase 4, remove the `/player-test` route, update the README status line, and tag `v0.1.0`.
