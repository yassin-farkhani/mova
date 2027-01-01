# Decisions

Short records of the choices behind Mova and why they were made.

## Same base as Onda

Tauri 2 with a Rust core, SvelteKit 3 + Svelte 5 as a static SPA, SQLite, plain CSS on design tokens. The two projects share their structure, conventions and tooling, so lessons from one apply to the other, and the installer and memory use stay small.

## libmpv for playback, inside the main window

WebView2 alone does not play MKV, many audio codecs (AC3, DTS) or embedded ASS subtitles. mpv plays everything, uses the graphics chip for decoding, and exposes audio and subtitle tracks. `tauri-plugin-libmpv` embeds it in the Tauri window: mpv draws below the page, which turns transparent while a video plays and draws the controls on top.

Costs and risks:

- The plugin has one maintainer and no release since November 2025 (0.3.2). It is pinned with `=0.3.2`. Phase 1 proves it works on the owner's laptop before anything else is built on it. If it fails, the fallback is to embed libmpv directly from Rust (the `libmpv2` crate, rendering into the window handle) behind the same commands.
- Nothing in the player can blur what is behind it, because the WebView cannot see the video. The player uses solid and gradient fills.
- The window is frameless and solid black; only the page inside it is transparent. A transparent window let the desktop show through for a moment when a video started.
- libmpv is LGPL. Mova links it dynamically as a separate DLL and ships its license with every release.

## One Mova folder with Movies and Shows

The owner picks one folder. Mova creates `Movies` and `Shows` in it and reads a fixed shape: one level in `Movies` (a folder with two or more videos is a saga), two levels in `Shows` (show, then season; a show folder with videos directly inside is a miniseries). A fixed shape is predictable, easy to explain on the first-run screen, and needs no guessing from file tags, which video files rarely have. Anything that does not fit (a season without a number, an episode without one, loose episodes next to seasons) goes to the review queue instead of being guessed silently.

## Files are read-only, edits stay in Mova

Mova never renames, moves or deletes anything under the Mova folder. Every change the owner makes, from an episode's title to a show's name or which folder is which season, is an override stored in the database and applied on top of what the folders and TMDB say. Overrides are keyed by the path relative to the Mova folder, so they survive rescans; they are lost only if the file or folder is renamed outside Mova. Another player still sees the original files, and no bug in Mova can damage them.

## TMDB for metadata

TMDB has movies, shows, seasons and episodes with images, and is free for non-commercial use with attribution. Requests are made only from Rust. Images are cached once at the sizes the screens need, so the library works offline after the first scan. The API key lives in Windows Credential Manager, never in the repo or on disk in plain text.

## A 1920 × 1080 stage, scaled

The screens are composed like a console home screen: one large selected tile, fixed positions, big targets. They are laid out on a 1920 × 1080 stage and scaled uniformly to the window, so the composition never reflows and the mockups can be matched exactly. The window starts maximized.

## Mouse and keyboard first

Mova is used on a laptop without a gamepad. Every control is clickable and hoverable, and every screen also works from the keyboard. Sections switch with Ctrl+Tab and Ctrl+Shift+Tab, the browser convention, instead of console shoulder buttons.

## Subtitle fonts as TTF files

Subtitles use the font of the interface, but libmpv draws them, and its build reads neither WOFF2 nor the weights of a variable font. `scripts/subtitle-fonts.mjs` unpacks the files of `@fontsource-variable/exo-2` and fixes them at Medium and Bold, with nothing but Node, so no other font tool or download is needed. The result is in `src-tauri/fonts/` and ships with the app.

## Exo 2 instead of Aero

The owner's reference typeface, Aero, is donationware that its author says is not free for commercial use, so it cannot ship in a public repo. Exo 2 (SIL Open Font License) is the closest open match: italic 800–900 for display, upright for the interface. The logo's wordmark is an image and keeps its own letters.

## Raster icon palette

The icons are a set of 35 glossy PNGs made for Mova (128 px, transparent). They give the console-like, volumetric look that flat SVG icons cannot. They are used at 32 px and above; below that, line icons drawn as SVG stay sharp.

## A custom title bar

As in Onda: `decorations: false`, with minimize, maximize and close in the top-right glass pill and the empty space around it as the drag area. The cost is Windows 11 Snap Layouts on the maximize button.

## Duration and tracks read by libmpv

Mova needs the length and the tracks of every file. libmpv already reads both, so a second, invisible instance opens each file once, without video or sound, instead of adding a parser. The result is kept until the file's size or date changes.

## One background thread for the library

Scanning, matching, images and probing run one after another on one thread with its own database connection. It reads all folders first, so the library shows up in seconds, and then completes the entries one by one. What the owner edits goes to the front of the queue.

## When a TMDB match is applied without asking

The name has to be the same (ignoring case, accents, punctuation and a leading article) and the year equal or one apart. A second title with the same name sends it to review, unless it has fifty times fewer votes. When the year fits but the name does not, Mova asks TMDB for the title's other names, so folders in another language also match. Everything else waits in the review queue with up to five candidates.

## No chapter marks on the seek bar

The mockups show a mark where each chapter starts. Some films have around sixty, which reads as noise over the picture, so the bar stays clean.

## Background music is the owner's own file

Mova ships no music, so nothing with someone else's rights ends up in the repo or the installer. The owner picks a file, Mova keeps only its path, and Rust opens that one file to the page after checking that it is there and is audio. The page plays it with a plain audio element, because libmpv is busy with the videos and a second instance would be a lot for a loop.

## Menu sounds made by a script

`scripts/menu-sounds.mjs` computes the sounds with nothing but Node: sine tones, filtered noise and a small reverb. Anyone can read how they are made, and there are no samples whose license would have to be checked.

## A saga borrows from a collection, but keeps its name

TMDB has collections, with an overview and pictures of a saga as a whole. The owner picks one by hand, since a folder with several movies is often not exactly one of them. The name stays that of the folder: on TMDB they are all called "The … Collection".

## Own pictures go through the page

The page reads the picture the owner picks, turns and cuts it, and hands Rust a small JPEG. WebView2 already reads WebP, AVIF and the rest, so Mova needs no more image formats in Rust, and no command opens a file by a path the page gives it. Rust still checks that what it gets is an image.
