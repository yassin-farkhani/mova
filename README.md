<p align="center">
  <img src="design/brand/logo/mova-logo.png" alt="Mova" width="420">
</p>

<p align="center">
  <img src="https://img.shields.io/badge/built%20with-AI%20assistance-8a5cf6?labelColor=141219" alt="Built with AI assistance">
</p>

<p align="center">A personal movie and show library for Windows, with a console-style home screen.</p>

Mova plays the movies and shows you own from one folder on your PC. It reads `Movies` and `Shows`, finds posters and details on TMDB, groups sagas and seasons, and plays everything in its own window with mpv. Edits you make stay in Mova: your files are never renamed or moved.

## Status

Early development. Two of four phases are done. The base: libmpv plays inside the Mova window with hardware decoding ([`docs/player-proof.md`](docs/player-proof.md)), and the motion of the home screen is in place. The library engine: Mova scans the folder, matches titles on TMDB, caches images, watches for changes and keeps a review queue for what it cannot place. The screens that show all this come next, then the full player and the first release.

## Stack

Tauri 2 (Rust) with a SvelteKit + Svelte 5 + TypeScript frontend. SQLite for the library, libmpv for playback through `tauri-plugin-libmpv`, TMDB for metadata. Plain CSS on the design tokens in [`design/`](design/).

## Development

Requires Node.js LTS, Rust stable (MSVC) and the Microsoft C++ Build Tools.

```powershell
npm install
npx tauri-plugin-libmpv-api setup-lib
npm run tauri dev
```

A TMDB API key is asked for on first run and stored in Windows Credential Manager.

## AI assistance

The visual design, icons and logo were made with AI tools, and the code is written with Claude Code. Design direction, decisions and the review of every change are by Yassin Farkhani.

## Credits

This product uses the TMDB API but is not endorsed or certified by TMDB. Playback by [mpv](https://mpv.io) (libmpv, LGPL). Type set in Exo 2 (SIL Open Font License).

## License

[MIT](LICENSE)
