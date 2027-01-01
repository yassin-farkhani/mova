# Mova

Mova is a personal movie and show library for Windows. It reads the owner's own video files from one folder, identifies them on TMDB, groups movies into sagas and episodes into seasons, and plays them inside its own window with libmpv. The look is a console-style home screen: dark lilac Frutiger Aero, glossy Wii-like buttons, Switch-like navigation. It is a personal project in a public repo, so code, commits and docs should read well to someone browsing the portfolio.

Owner: Yassin Farkhani (github.com/yassin-farkhani). Final-year Computer Engineering student, security-minded.

**Mova is finished and released** (v1.0.0 on 22 December 2026). Work is now maintenance: fixes, small upgrades and the occasional feature. Keep each change small and leave the rest as it is. Stop when something is unclear, or before anything that needs the owner's OK: installs, new dependencies, pushes and releases.

## Environment

- Windows 11, **PowerShell 5.1**. Do not chain commands with `&&` or `||` (not supported in 5.1). Use separate commands, or `;` plus `if ($?) { ... }`. Environment variables are `$env:NAME`.
- Laptop: GIGABYTE G5 KF5, i5-13500H, 32 GB RAM, Intel Iris Xe (drives the internal panel) + RTX 4060 Laptop. Screen 1920 × 1080 at 100 % scaling. Mouse and keyboard, no gamepad.
- Installed: VS Code, Git, GitHub CLI (`gh`), Python (run it as `py`), Node.js + npm, Rust stable with the MSVC toolchain (rustup), Microsoft C++ Build Tools, WebView2 (built into Windows 11).
- Repo: `C:\dev\projects\mova`. Test videos go in `samples/` (git-ignored). Never commit video files.
- Before a long or system-wide install, say what and why, and wait for an OK.

## Stack

Stay within these major versions when updating, and check the docs if an API differs from what you expect. A new major version needs the owner's OK.

| Area | Choice |
| --- | --- |
| Shell | Tauri 2 (2.13) |
| Frontend | SvelteKit 3 + Svelte 5 + TypeScript, `@sveltejs/adapter-static` in SPA mode, Vite. Same setup as Onda (`#lib/*` import alias, config in `vite.config.js`) |
| Styling | Plain CSS on the design tokens in `design/`. No CSS or component framework |
| Font | Exo 2 via `@fontsource-variable/exo-2` (upright and italic, OFL). Never load fonts from the web. libmpv cannot read those files, so `src-tauri/fonts/` has them as TTF for subtitles, made by `node scripts/subtitle-fonts.mjs` |
| Playback | `tauri-plugin-libmpv` **pinned `=0.3.2`** + `tauri-plugin-libmpv-api` 0.3.2. DLLs `libmpv-2.dll` (LGPL build, not v3) and `libmpv-wrapper.dll` in `src-tauri/lib/`, fetched with `npx tauri-plugin-libmpv-api setup-lib`, bundled as resources, git-ignored |
| Database | SQLite via `rusqlite` 0.44 (`bundled`), WAL, FTS5 for search, migrations with `PRAGMA user_version` |
| TMDB | `reqwest` 0.13 with rustls, JSON via `serde` |
| Secrets | `keyring` 4 with the Windows Credential Manager store (check the v4 docs: stores are chosen explicitly) |
| Folder watching | `notify` 9 + `notify-debouncer-full` |
| Images | `image` 0.25, to resize and cache posters, backdrops and stills |
| Errors | `thiserror` 2 |
| Tauri plugins | `dialog` (folder picker), `single-instance`, `window-state`, `libmpv` |

Ask before adding any dependency that is not listed here.

## Architecture

- **Rust owns state and I/O**: database, scanning, watching, TMDB, image cache, playback state and progress. The frontend renders state and sends commands.
- **IPC**: thin `#[tauri::command]` functions returning typed serde DTOs. One `thiserror` error enum serialised to a message. Mirror every DTO in `src/lib/api/` and only call `invoke()` from there.
- **Events** Rust → UI: `library://scan-progress`, `library://changed`, `review://changed`. The player's own events come from the libmpv plugin.
- **Playback** runs through libmpv inside the main window: the window is solid black (`transparent: false`, so the desktop never shows through), mpv draws below the WebView, whose own background is transparent, and the page turns transparent while a video plays. Nothing may use `backdrop-filter` over the video (the WebView cannot see it): player UI uses solid or gradient fills, as in the player mockups. Rust listens to the same mpv events as the page and saves progress every 5 s, on pause, on stop and when the window closes (`playback.rs`).
- **Video files and folders are read-only.** Never write, rename, move or delete anything under the Mova folder, except creating `Movies` and `Shows` when they are missing.
- **Edits stay in Mova**: every user edit (name, year, overview, match, images, season or episode number, saga order, "not part of the show") is an override row in the database, applied on top of what the folders and TMDB say. Resetting a field deletes its override. A saga has no match of its own: the owner can choose a TMDB collection for it, kept as an override, which gives its overview and pictures but never its name.
- **Identity**: every item is keyed by its path relative to the Mova folder (folder for movies-in-folders, sagas, shows and seasons; file for movies and episodes), plus size and mtime for files. Overrides use the same key so they survive rescans.
- **Data locations**: database, settings and image cache under Tauri's app data, config and cache dirs, never next to the videos. Pictures the owner picks from the PC are copied, shrunk, to `pictures` in the app data dir, so emptying the cache never loses them; copies no edit uses are deleted when Mova starts. Images load through the asset protocol, scoped to those two folders.
- **CSP**: a strict `security.csp` (no `csp: null`): self, Tauri IPC, the asset protocol for the image cache and the background music. TMDB and GitHub are only called from Rust.

### Folder rules

The owner picks one **Mova folder** on first run. Mova creates `Movies` and `Shows` inside it if they are missing. Video files are `.mkv` and `.mp4`. Files or folders named sample, trailer or extras are skipped. Subtitles (`.srt`, `.ass`) next to a video belong to it.

- `Movies\` is read **one level** deep.
  - A video file directly in `Movies` is one movie.
  - A folder with one video is one movie. A folder with two or more videos is a **saga**, ordered by year (the order can be edited).
  - Anything below that level is ignored.
- `Shows\` is read **two levels** deep: show, then season.
  - Each folder in `Shows` is one show.
  - Folders inside a show are seasons. The season number comes from the folder name (`Season 1`, `S02`, `Temporada 3`, `Series 4`, a bare number). If none can be read, the folder goes to review.
  - Videos directly inside a show folder with no season folders form a single season (a miniseries). Loose videos next to season folders are marked "not in a season" and go to review.
  - Episode numbers come from the file name (`S01E02`, `1x02`, `E02`, `Episode 2`, a leading number). Files without one are ordered by name and go to review.
  - Anything below the season level is ignored.

### TMDB

- Free for non-commercial use with attribution. Show "This product uses TMDB and the TMDB APIs but is not endorsed, certified, or otherwise approved by TMDB." with the TMDB logo, in Settings and in the README. The wording comes from their API terms; check the current terms before a release.
- Movies by folder or file name plus year; shows by folder name plus year; then the season details endpoint gives episode titles, overviews and stills. Language `en-US`.
- One confident match is applied automatically. Close calls and misses go to the review queue (the Review matches screen); the owner can pick a candidate, search again, or keep the folder name ("Not on TMDB").
- Posters (w500), backdrops (w1280) and stills (w300) are downloaded once, resized and cached for offline use.
- The API key never goes in the repo, the database, the logs or the settings file: it lives in Windows Credential Manager via `keyring`, entered on first run or in Settings.

## Design

The look comes from `design/`. Read `design/README.md` and `design/components/*.md` before touching UI. **Where the app and the mockups differ, the app is right**: the owner changed things while trying it (see "Decided while building" below).

- `design/tokens.json` is the source of truth; `design/tokens.css` is generated from it; `design/components.css` holds the component classes (prefix `mova-`); `design/screens.css` holds the screen-level classes used by the mockups (`mv-`, `pl-`, `mp-`, `sg-`, `rv-`, `st-`, `se-`). The app uses its own copies in `src/lib/styles/`, which have changed since: edit those, and never overwrite them with the files in `design/`. Exo 2 comes from `@fontsource-variable/exo-2` (upright and italic), not from `@font-face` rules.
- `design/mockups/*.html` are the screens as plain HTML (open them in a browser, 1920 × 1080); `design/screens/*.png` are the same screens as pictures. They are the starting point for new UI.
- Icons: `design/brand/icons/*.png` (128 px, transparent, no baked shadow; `.mova-gicon` adds the shadow) at 32 px and above. Line icons (inline SVG, 24 px grid, 2 px round strokes, `currentColor`, see `design/components/Icon.md`) only for small UI under 32 px: window buttons, chevrons, chips, keycaps.
- Logo: `design/brand/logo/`. The app icon is generated from `mova-mark.png` with `npx tauri icon`. The wordmark is an image, never typed text.
- **Stage**: every screen is laid out on a 1920 × 1080 stage, scaled uniformly to fit the window (CSS `zoom` on the stage), centered, with the ambient background filling the rest. Window chrome (title, top pills, corner hints, dock) is pinned to the window's edges with the stage's `--bleed-x` and `--bleed-y`, so it stays in place at any window shape. The window starts maximized; minimum 1280 × 720. Custom title bar as in Onda (`decorations: false`, window buttons in the top-right pill).
- Motion follows `design/motion.md`; the reference is `design/motion-lab/`.
- One theme, `<html data-theme="dark">`. Motion follows `data-motion="on|off|system"`: on by default, whatever Windows says; "system" follows Windows' animation setting.
- Accessibility: 4.5:1 text contrast, visible focus (the violet selection frame is the focus ring), native `<button>`/`<input>`, `aria-label` on icon-only buttons. Everything works with the mouse too: hovering a movie or show tile only highlights it, a click selects it and a click on the selected tile opens it; in menus and the dock, hover selects and click activates. The wheel scrolls shelves.
- UI copy in English, sentence case.

### Decided while building

The owner chose these while trying the app. Do not undo them.

- Enter on a shelf opens the page; on Continue it plays.
- Searching for a show's name does not list all its episodes.
- Player controls are smaller than in the mockups. Keep new player UI compact too.
- While the controls are hidden, the arrows and M do not bring them up: seeking shows only the seconds (quick presses add up), and the volume only its own bar.
- No chapter marks on the seek bar and no library meter in the top pill.
- White keycaps on buttons (`mv-tag`) are off by default, with a setting. The corner hints stay, and no hint names two keys that do the same thing.
- Esc on Movies asks whether to quit, with Stay selected first.
- Corner animations play only at launch and after a video.
- Shelves have no filters, only an order (in the M menu). There is no key for details either: they are in the M menu of Continue and of a saga.
- "Reset progress" (M menu) forgets where a video, saga or show was left and that it was watched. It always asks first, with Keep selected.
- Menu sounds come from `node scripts/menu-sounds.mjs`, never from recordings or samples. They are short, round pops, and the section change is only a whoosh: quiet, no clicks, little treble. `src/lib/sound/cues.ts` plays one per key press, and none over a video.
- No theme setting: black, light and green themes were started and the owner dropped them.
- Background music (Settings, Appearance) is a file the owner picks. It loops in the menus and stops while a video is open or Mova is minimized. Mova ships no music and never downloads any.
- Buttons have one sheen from edge to edge, not a lighter shape inside.

### Keys

| Where | Keys |
| --- | --- |
| Everywhere | Ctrl+Tab / Ctrl+Shift+Tab next and previous section (Movies, Shows, Continue, Search, Settings) · arrows move · Enter open or play · Esc back, and on Movies asks whether to quit · Ctrl+K search |
| Shelves | M menu · C continue watching · R review matches |
| Pages | F next season · E edit · M menu |
| Player | Space play or pause · ← → 10 s · ↑ ↓ volume · M mute · F fullscreen · A audio · S subtitles · N next episode · Esc leave |

## Player defaults

These are the defaults; decoding, seek step, autoplay, countdown and languages can be changed in Settings. Audio and subtitles in English (`alang=eng,en`, `slang=eng,en`, subtitles on). `hwdec=auto-safe` (d3d11va on the Iris Xe; the Windows graphics preference for Mova should be "Power saving"). `keep-open=yes`. External subtitles next to the file are loaded (`sub-auto=fuzzy`), and the one with the video's own name goes first, before those inside the video. Subtitles use Exo 2 at 75 % of mpv's size; their whole look is in Settings, Subtitles (`src/lib/settings/subtitles.ts`). S in the player also loads a file from anywhere and moves the timing, both kept for that one video. A movie or episode counts as watched past 92 % or with less than 3 minutes left (the second only from 20 minutes long). The first 10 s are only a look and are not saved. The audio and subtitles the owner picks are remembered per movie and per show. At the end of an episode, "Up next" counts down 10 s and plays the next one.

## Conventions

- Code, comments, docs, commit messages and UI text in English.
- Comments only where the reason is not obvious from the code.
- Commits are small and imperative: `Add movie scanner`, `Fix season number parsing`. One logical change per commit.
- Rust: `cargo fmt`; `cargo clippy -- -D warnings` clean. No `unwrap()` or `expect()` on fallible paths outside tests.
- TypeScript strict; `npm run check` clean.
- Tests for pure logic: name parsing (seasons, episodes, years), folder rules, override merging, progress rules, DB queries. Fixtures are generated in the test (empty or tiny files with the right names), never real videos.
- A change is done when it builds, checks and tests are clean, it works in `npm run tauri dev`, and it is committed.
- Test the app under another identifier, so the owner's library stays untouched: `npm run tauri dev -- --config <file>`, where the file holds `{"identifier": "io.github.yassinfarkhani.mova.test"}`. Credential Manager is shared, so the test app uses the same TMDB key.

## Authorship

Yassin is the only author and contributor of this repo. Every commit must show him, and only him, on GitHub.

- Commit with the git identity already configured (`git config user.name` / `user.email`). Never pass `--author`, never change the git config, never use `-c user.*`.
- No AI attribution in commits, tags or PRs: no `Co-Authored-By: Claude …` trailer, no "Generated with Claude Code" line. `.claude/settings.json` turns attribution off (`"attribution": {"commit": "", "pr": ""}`), and the `commit-msg` hook in `.githooks/` strips those lines as a safety net. Keep both, and never commit with `--no-verify`.
- Before the first commit, check that `git config core.hooksPath` is `.githooks` and that `user.name` and `user.email` are set. If they are not, stop and ask.

AI assistance is mentioned in the README instead.

## README

Mention AI assistance in exactly two places, and nowhere else in the README:

1. The badge under the logo: `https://img.shields.io/badge/built%20with-AI%20assistance-8a5cf6?labelColor=141219`.
2. The "AI assistance" section, kept to this text:

> The visual design, icons and logo were made with AI tools, and the code is written with Claude Code. Design direction, decisions and the review of every change are by Yassin Farkhani.

## Hard rules

- Mova only plays files the owner already has. Never add anything that downloads, rips or streams video from any service.
- No paid services, no special hardware.
- No telemetry and no network calls the owner did not ask for. The only network traffic is TMDB (metadata and images) and one question to GitHub when Mova starts: whether a newer release is out. Mova says so and opens the release page; it never downloads an update by itself.
- Secrets never go in the repo, the database, logs or the settings file.
- libmpv is LGPL: ship its license text and a link to the source of the exact build with every release.
- Before stating a current fact about a tool, API or service (version, limit, price, terms), check its official docs.

## Releases

Ask before each release. The update check in Mova only sees published GitHub releases, not tags.

1. Set the version in `package.json`, `package-lock.json`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml` and `src-tauri/Cargo.lock`, and commit it as `Set version x.y.z`.
2. Check that the DLLs in `src-tauri/lib/` match the SHA-256 values in `static/licenses/third-party.txt`. The setup script downloads the latest libmpv, so after running it, update the build, source and hash there and in the release notes.
3. Run all the checks, then `npm run tauri build`. The installer lands in `src-tauri/target/release/bundle/nsis/`.
4. Let the owner try the installer.
5. With their OK, push `main` and an annotated tag `vx.y.z`, and publish the release with the installer attached. The notes follow the last release: what changed, how to update, the installer's SHA-256, the licenses and the TMDB notice.

## History and later

Mova was built in four phases; their prompts are kept in `docs/phase-*-prompt.md` as a record, not as instructions. The reasons for the main choices are in `docs/decisions.md`: add to it when a choice changes.

Later, only when the owner asks: Windows media controls, an intro-skip marker.
