# Phase 4 kickoff prompt: player and release

Paste everything below the line into Claude Code, opened in `C:\dev\projects\mova`.

---

We are starting phase 4 of Mova, the last one: the full player, settings, polish and the v1.0.0 release. Re-read "Player defaults" and "Keys" in `CLAUDE.md`, `docs/player-proof.md`, and open `design/mockups/player-episode.html`, `player-tracks.html` and `settings.html`.

How we work: same as before. One step at a time; checks clean, commit, **go on without waiting**. Stop only at a **Checkpoint**, when something is unclear, or before a new dependency. PowerShell 5.1. Commits carry only my git identity.

## Steps

1. **Player.** Build the player screen from the mockups on top of `src/lib/player/` from phase 1: header with back and title, seek bar with chapter ticks, ±10 s, play/pause, volume, next episode, audio and subtitle menus (labels from `track-list`: language, codec, channels, "Default", external file name), speed (0.75–2×), fullscreen, all the player keys, auto-hide after 3 s. Play from any screen (Enter or the Play buttons) in the same window, and come back to where I was with Esc.

2. **Progress and resume.** Save position every 5 s, on pause, on stop and on close. Resume from the saved position; "Play from start" ignores it. Mark watched past 92 % or with less than 3 minutes left. Remember the audio and subtitle choice per show and per movie.

3. **Up next.** For episodes, near the end show the Up next card with the 10 s countdown (Enter plays now, Esc stays); at the end of a season it moves to the next season. For sagas, offer the next movie the same way.

4. **Settings.** `settings.html`: Library (Mova folder, rescan, watch the folder, skip samples and extras, review matches, edits made in Mova with a list and reset), Playback (hardware decoding, seek step, auto-play next, up-next countdown), Languages (audio and subtitle preferences, subtitles on or off by default), Appearance (animations: on by default, off, or follow Windows), TMDB (key status, replace key, clear image cache), About (version, licenses for libmpv, Exo 2 and the TMDB attribution text).

5. **Polish.** Empty states (no movies, no shows, no results) with the large glossy icons, errors in plain words (missing file, TMDB unreachable, key rejected), loading states, `data-motion` respected, focus visible everywhere, contrast checked. Performance: the library opens fast with 1000 items, shelves scroll smoothly, no blur on large areas.

6. **Release.** NSIS installer with the libmpv DLLs, the libmpv license and a link to the source of the exact build; product version 1.0.0. Update the README (status, screenshots of the real app in place of the mockups, how to get a TMDB key, build steps), keeping the AI assistance badge and section exactly as `CLAUDE.md` says.

7. **Checkpoint.** Show me the installer working on my laptop from a clean install: first run, scan, browse, play, resume, edit. When I say OK, tag `v1.0.0` and prepare the GitHub release notes (no AI attribution in them).
