<p align="center">
  <img src="design/brand/logo/mova-logo.png" alt="Mova" width="420">
</p>

<p align="center">
  <img src="https://img.shields.io/badge/built%20with-AI%20assistance-8a5cf6?labelColor=141219" alt="Built with AI assistance">
</p>

<p align="center">A personal movie and show library for Windows, with a console-style home screen.</p>

![The Movies shelf with Sintel selected](docs/screenshots/movies.jpg)

Mova plays the movies and shows you own from one folder on your PC. It reads `Movies` and `Shows`, finds posters and details on TMDB, groups sagas and seasons, and plays everything in its own window with mpv. Edits you make stay in Mova: your files are never renamed, moved or deleted.

- **A shelf, not a file list.** Everything works with the arrow keys, Enter and Esc, and with the mouse.
- **Sagas and seasons.** Two or more movies in a folder make a saga. Shows are read by season, and miniseries need no season folder.
- **Its own player.** Hardware decoding, audio and subtitle tracks, speed, and the next episode at the end of each one. It goes on where you left off, with the tracks you chose. Subtitles look the way you want (font, size, colors, outline, place) and load from the video's folder or from anywhere on the PC.
- **Sound.** Soft tones when you move, open and go back, and your own background music if you pick a file. Both stay quiet while you watch something.
- **Yours to correct.** Change names, matches, episode numbers or the order of a saga. Sagas can take their description from TMDB, and any picture on your PC can be a poster or a backdrop. What Mova is not sure about waits in a review list.
- **Works offline.** Details and pictures are fetched once and kept.
- **Private.** No account and no telemetry. Mova only talks to TMDB and, when it starts, asks GitHub whether there is a newer version.

| | |
| --- | --- |
| ![A saga](docs/screenshots/saga.jpg) | ![A show](docs/screenshots/show.jpg) |
| ![A movie](docs/screenshots/movie.jpg) | ![Subtitle settings](docs/screenshots/settings.jpg) |

The screenshots show the real app with a demo library: placeholder files named after open and public domain films.

## Install

Mova runs on Windows 11 (64-bit). Download the installer (`…x64-setup.exe`) from the [latest release](https://github.com/yassin-farkhani/mova/releases/latest) and run it. It installs for your user only and needs no administrator rights.

The installer is not signed, so Windows may say that the publisher is unknown. Choose **More info**, then **Run anyway**.

### Your folder

On the first run you choose one folder. Mova creates `Movies` and `Shows` inside it if they are missing.

```text
Mova\
├─ Movies\
│  ├─ Sintel (2010)\sintel.mkv        a movie
│  ├─ Charade (1963).mp4              a movie too
│  └─ Caminandes\                     a saga: several videos in one folder
└─ Shows\
   ├─ Pioneer One (2010)\
   │  └─ Season 1\S01E01.mkv …
   └─ A miniseries\E01.mkv …          no season folder needed
```

Videos are `.mkv` or `.mp4`. A year in the name helps to find the right title. Subtitles (`.srt`, `.ass`) go next to the video with the same name, and can say their language: `sintel.en.srt`.

### A TMDB key

Titles, overviews and pictures come from TMDB, with a free key of your own:

1. Create an account at [themoviedb.org](https://www.themoviedb.org/signup).
2. Open [Settings → API](https://www.themoviedb.org/settings/api) and ask for a key for personal use.
3. Paste the API Key or the API Read Access Token into Mova. Either works.

The key is kept in Windows Credential Manager. Without one, Mova works with the names of your folders.

## Keys

| Where | Keys |
| --- | --- |
| Everywhere | Arrows move · Enter opens or plays · Esc goes back · Ctrl+Tab next section · Ctrl+K search |
| Shelves | M menu · C continue watching · R review matches |
| Pages | F next season · E edit · M menu |
| Player | Space pause · ← → skip · ↑ ↓ volume · M mute · F fullscreen · A audio · S subtitles · N next |

## How it is built

Tauri 2 (Rust) with a SvelteKit + Svelte 5 + TypeScript frontend, SQLite for the library, and libmpv for playback through `tauri-plugin-libmpv`. Plain CSS on the design tokens in [`design/`](design/).

Rust owns the state: it scans and watches the folder, asks TMDB, caches pictures and saves progress. The page draws it and sends commands. mpv draws below the page, which turns transparent while a video plays. [`docs/player-proof.md`](docs/player-proof.md) has the tests behind that, and [`docs/decisions.md`](docs/decisions.md) the reasons for the main choices.

### Build it yourself

Requires Node.js LTS, Rust stable (MSVC) and the Microsoft C++ Build Tools.

```powershell
npm install
npx tauri-plugin-libmpv-api setup-lib
npm run tauri dev
```

`npm run tauri build` makes the installer in `src-tauri/target/release/bundle/nsis/`. The setup script downloads the latest libmpv; releases use the exact build named in [`static/licenses/third-party.txt`](static/licenses/third-party.txt).

Checks: `npm run check` and `npm test`, and in `src-tauri`, `cargo test` and `cargo clippy --all-targets -- -D warnings`.

## AI assistance

The visual design, icons and logo were made with AI tools, and the code is written with Claude Code. Design direction, decisions and the review of every change are by Yassin Farkhani.

## Credits

<a href="https://www.themoviedb.org"><img src="static/brand/tmdb.svg" alt="TMDB" width="180"></a>

This product uses TMDB and the TMDB APIs but is not endorsed, certified, or otherwise approved by TMDB. Playback by [mpv](https://mpv.io) (libmpv, LGPL 2.1 or later), type set in Exo 2 (SIL Open Font License 1.1). The exact versions, licenses and sources are in [`static/licenses/`](static/licenses/).

## License

[MIT](LICENSE)
