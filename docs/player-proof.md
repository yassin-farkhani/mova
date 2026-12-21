# Player proof

Phase 1 go/no-go for playing video with libmpv inside Mova's main window (`tauri-plugin-libmpv` 0.3.2). If checks 2, 4, 7, 9 or 14 fail, the fallbacks are in `docs/decisions.md`.

## Setup

- Laptop: GIGABYTE G5 KF5, i5-13500H, Intel Iris Xe (internal panel) + RTX 4060 Laptop, 1920 × 1080 at 100 %, Windows 11.
- Mova 0.1.0, `npm run tauri dev` unless noted. Page: `/player-test` (temporary, removed after the proof). It also opened `?file=<path>&start=<seconds>` directly, so checks could be scripted over the WebView2 DevTools port (`WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9222`, local only).
- Libraries, fetched by `npx tauri-plugin-libmpv-api setup-lib` into `src-tauri/lib/` (git-ignored, bundled as resources):

| File | Build | SHA-256 |
| --- | --- | --- |
| `libmpv-2.dll` | `mpv-dev-lgpl-x86_64-20261219-git-af46702b05.7z` from [zhongfly/mpv-winbuild 2026-12-19-af46702b05](https://github.com/zhongfly/mpv-winbuild/releases/tag/2026-12-19-af46702b05) (LGPL, not v3) | `CF0C240D16CB0C0761C700E9F1BA0A93F0722B77E2241B6521C1CD625665D069` |
| `libmpv-wrapper.dll` | `libmpv-wrapper-windows-x86_64.zip` from [nini22P/libmpv-wrapper v0.1.1](https://github.com/nini22P/libmpv-wrapper/releases/tag/v0.1.1) | `0D5ADEAD5F175C55E0790A80924EC0A2636F72E3675C79A6D9D9568B2ED2384A` |

The setup script always takes the latest release and does not verify the checksums it downloads; the hashes above pin what was tested.

- mpv options: `src/lib/player/options.ts` (`vo=gpu-next`, `hwdec=auto-safe`, `keep-open=yes`, `alang`/`slang=eng,en`, `sub-auto=fuzzy`, mpv's own input and OSD off).
- Samples in `samples/` (git-ignored):
  - A: `4K HEVC 59.940 Broadcast Capture Sample.mkv`: HEVC Main 10 (`p010`), 3840 × 2160, 59.94 fps, 60 s, one audio track (Korean AAC stereo), no subtitles
  - B: `Avatar (2009).mp4`: H.264, 1916 × 1078, 23.976 fps, 2 h 58 min, one audio track (AAC 5.1)
  - C: `Avatar (2009).srt` next to B (the planned MKV with a `.srt` was not available; the external-subtitle path is the same)
  - No sample has several audio or embedded subtitle tracks yet.

Most checks were driven over the DevTools port and read back from mpv's own properties (`get_property`); the ones that need eyes are marked.

## Checks

Status: **Pass**, **Fail**, **Partial** (verified in part), **Pending** (needs the owner at the screen).

| # | Check | Status | Notes |
| --- | --- | --- | --- |
| 1 | The window opens without a white flash | Pass | Window is created hidden and shown by the page after its second animation frame, over an `--abyss` background. Confirmed by the owner. |
| 2 | Both formats play inside the window, under the controls | Pass | A and B play inside the main window (mpv `wid` embedding, `vo=gpu-next`), the page transparent above them. |
| 3 | Hardware decoding on (`hwdec-current`), CPU use on the 4K file | Pass | A: `d3d11va`, `p010` (10-bit), 0 dropped and 0 delayed frames. B: `d3d11va`, `nv12`. CPU while playing A, 10 s sample: 2.4 % of the whole CPU (16 threads): `mova.exe` incl. mpv 1.7 % (27 % of one core), WebView2 0.7 %. |
| 4 | Controls draw above the video and stay readable | Pass | Controls are in the page above mpv (DOM verified). Readability confirmed by the owner. |
| 5 | Seeking accurate; time updates about 4 times a second | Pass | Seek bar at 50 % of A (60.07 s) → `time-pos` 30.05; → +10 s 40.06; ← −10 s 30.06 (paused). `time-pos` events arrive once per frame (60/s on A, 24/s on B); the page shows the time every 250 ms (4/s). |
| 6 | Audio and subtitle tracks listed from `track-list`, switch live; external `.srt` shown | Partial | B: audio "Track 1 · AAC · 5.1 · Default"; subtitles "Off" and "External · SRT · Avatar (2009).srt", loaded by `sub-auto=fuzzy`, selected by default and rendering (`sub-text` read back). Off ↔ SRT switch live with ↑ ↓ Enter. Switching between several audio or embedded subtitle tracks is untested: no sample has them. |
| 7 | Fullscreen on and off (F, double-click) keeps the video sized right; also resize and maximize | Pass | F, Esc and double-click on the video toggle fullscreen (double-click on controls does not). Video sizing confirmed by the owner. |
| 8 | Keys: Space, ← →, ↑ ↓, M, F, A, S, Esc | Pass | Space pauses and holds the position; ← → ±10 s (Shift ±60 s); ↑ ↓ ±5 volume; M mutes; F fullscreen; A and S open the menus, ↑ ↓ Enter pick, Esc closes the menu, then leaves fullscreen, then leaves the player. |
| 9 | Frameless transparent window drags, resizes, keeps shadow and rounded corners | Pass | The owner found the title and the window buttons drifting from the corners when resizing. Fixed: window chrome is now pinned to the window's edges (`--bleed-x`, `--bleed-y` in `Stage.svelte`) and holds its place on every frame of a live resize. Confirmed by the owner after the fix. |
| 10 | Controls and cursor hide after 3 s without input, come back on movement | Pass | After 3 s of playback with no input: `is-hidden`, controls opacity 0, `cursor: none`; a pointer move restores them at once. They stay while paused or a menu is open. |
| 11 | Stop and open another file; closing the window releases mpv without a crash | Pass | Esc stops (`idle-active` true, page background back), opening A afterwards in the same page plays on `d3d11va`. Closing the window while playing: the plugin destroys mpv first, the app exits with code 0 (dev) and cleanly (release), no Application Error event. |
| 12 | Start at a saved position (`start=`); position read back on stop | Pass | B opened with `start=600` plays from 10:00; A reopened with `start=20`. Stop reads `time-pos` back ("Stopped at 10:35 (635.13 s)"). |
| 13 | Strict CSP does not block the plugin | Pass | Dev and the installed release build: mpv init, commands, property events and the bundled Exo 2 fonts (upright and italic) all work under the CSP. |
| 14 | `npm run tauri build` installer plays a file with the bundled DLLs | Pass | `Mova_0.1.0_x64-setup.exe` (NSIS) installed per-user with `/S` to `%LOCALAPPDATA%\Mova` (`mova.exe`, `lib\libmpv-2.dll`, `lib\libmpv-wrapper.dll`); the installed app played A at `start=10` on `d3d11va`. The MSI builds too. |

## Findings

- **`getProperty(name, "node")` crashes the app** (access violation in `libmpv-wrapper` 0.1.1) when reading `track-list` once. Observing node properties works. Mova never reads a node property directly; reading a single field as a string (`track-list/2/title`) is fine.
- **Track ids must be sent as strings.** The wrapper passes JS numbers to mpv as doubles, and mpv refuses them for `aid` and `sid` ("error accessing property").
- **A page reload leaves the old mpv instance alive** and the plugin skips `init`, so its current state is never re-sent. The player destroys any old instance before `init`.
- mpv titles an external subtitle with its extension ("srt"); the menu names external tracks by language, or "External".
- `tauri-plugin-libmpv-api` 0.3.2 depends on `@tauri-apps/api` 2.8.0 exactly, so npm installs a second, nested copy. It only uses `invoke` and events, which work with the app's 2.13.
- `npm run tauri add libmpv` does not apply: `tauri add` only knows official plugins. The crate and the npm package were added directly.
- The MSI's manufacturer reads "github" (from the identifier); set `bundle.publisher` before release.
