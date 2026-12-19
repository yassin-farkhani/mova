# Phase 2 kickoff prompt: library engine

Paste everything below the line into Claude Code, opened in `C:\dev\projects\mova`.

---

We are starting phase 2 of Mova: the library engine. Re-read `CLAUDE.md` (Architecture, Folder rules, TMDB) and `docs/decisions.md`, and open `design/mockups/first-run.html`, `review.html` and `show-edit.html`.

How we work: same as phase 1. One step at a time; two or three lines before each step; after each step, `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test` and `npm run check` clean, commit, and **go on without waiting**. Stop only at a **Checkpoint**, when something is unclear, or before a new dependency. PowerShell 5.1. Commits carry only my git identity.

## Steps

1. **Database.** SQLite in the app data dir, WAL, migrations with `PRAGMA user_version`. Tables for: settings; scanned items (movies, sagas, shows, seasons, episodes, video files with relative path, size, mtime, duration, video/audio/subtitle tracks); TMDB matches (id, kind, confidence, state: auto, confirmed, needs review, not on TMDB); TMDB details per item; overrides (item key, field, value, updated_at); progress (file key, position, duration, watched, updated_at); image cache entries. An FTS5 index over titles, original names and episode titles. Queries return items with overrides already applied. Tests for the queries and the override merge.

2. **Settings and secrets.** The Mova folder path in settings. The TMDB key in Windows Credential Manager through `keyring` (store a key, read it, replace it, delete it; never log it). Commands to set the folder and key, and a test call that validates the key against TMDB.

3. **First run.** The `first-run` screen from the mockup, shown while no Mova folder is set: choose the folder with the dialog plugin, show what will be created, "Create folders and start" creates `Movies` and `Shows` if missing (nothing else is ever written there), then asks for the TMDB key with a link to where to get one. Real data, real buttons.

4. **Scanner.** Walk the Mova folder in a background task with the folder rules in `CLAUDE.md` exactly: movies, sagas, shows, seasons, miniseries, episodes, subtitles next to files, skipped samples and extras. Parse years, season numbers and episode numbers from names (tests for each pattern in the rules, plus odd names). Read duration and tracks for each file with libmpv's or a small probe you propose (ask before adding one). Diff against the database by path, size and mtime: add, update, remove. Emit `library://scan-progress` and `library://changed`. Items the rules cannot place go to the review queue with a reason.

5. **TMDB.** A Rust client: search movie and TV by name and year, movie details, show details, season details (episodes). Respect TMDB's rate limits, retry politely, never block the UI. Match rules: one clear result (name and year) is applied automatically; several close results or none go to review with the candidates stored. Language `en-US`. Tests on the matching logic with recorded JSON fixtures (no network in tests).

6. **Image cache.** Download posters (w500), backdrops (w1280) and episode stills (w300) once, resize with `image` to the sizes the screens use, store in the app cache dir, serve through the asset protocol scoped to that dir. Missing images fall back to the "no art" tile from the design.

7. **Review queue backend.** Commands to list items needing review (with kind, folder, reason, candidates), pick a candidate, search TMDB again with a new query, mark "Not on TMDB" (keeps the folder name), assign a season number to a folder, mark a folder or file "not part of the show", and set episode numbers. All of them write overrides or match rows only. Emit `review://changed`.

8. **Watcher.** `notify` + debouncer on the Mova folder while the app is open (setting, on by default): changes trigger an incremental rescan of the affected show or movie only.

9. **Checkpoint.** A temporary debug page that lists the library as text (movies, sagas, shows with seasons and episode counts, review items with reasons), so I can check it against my real folder. Show me the results of a full scan of my folder: counts, review items, time taken. Then remove the debug page and tag `v0.2.0`.
