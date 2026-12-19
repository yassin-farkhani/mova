# Player proof

Phase 1 go/no-go for playing video with libmpv inside Mova's main window (`tauri-plugin-libmpv` 0.3.2). If checks 2, 4, 7, 9 or 14 fail, the fallbacks are in `docs/decisions.md`.

## Setup

- Laptop: GIGABYTE G5 KF5, i5-13500H, Intel Iris Xe (internal panel) + RTX 4060 Laptop, 1920 × 1080 at 100 %, Windows 11.
- Mova 0.1.0, `npm run tauri dev` unless noted. Page: `/player-test` (temporary). It also opens `?file=<path>&start=<seconds>` directly, so checks can be scripted over the WebView2 DevTools port (`WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9222`, local only).
- Libraries, fetched by `npx tauri-plugin-libmpv-api setup-lib` into `src-tauri/lib/` (git-ignored, bundled as resources):

| File | Build | SHA-256 |
| --- | --- | --- |
| `libmpv-2.dll` | `mpv-dev-lgpl-x86_64-20261219-git-af46702b05.7z` from [zhongfly/mpv-winbuild 2026-12-19-af46702b05](https://github.com/zhongfly/mpv-winbuild/releases/tag/2026-12-19-af46702b05) (LGPL, not v3) | `CF0C240D16CB0C0761C700E9F1BA0A93F0722B77E2241B6521C1CD625665D069` |
| `libmpv-wrapper.dll` | `libmpv-wrapper-windows-x86_64.zip` from [nini22P/libmpv-wrapper v0.1.1](https://github.com/nini22P/libmpv-wrapper/releases/tag/v0.1.1) | `0D5ADEAD5F175C55E0790A80924EC0A2636F72E3675C79A6D9D9568B2ED2384A` |

The setup script always takes the latest release and does not verify the checksums it downloads; the hashes above pin what was tested.

- mpv options: `src/lib/player/options.ts` (`vo=gpu-next`, `hwdec=auto-safe`, `keep-open=yes`, `alang`/`slang=eng,en`, `sub-auto=fuzzy`, mpv's own input and OSD off).
- Samples in `samples/` (git-ignored):
  - A: 4K HEVC 10-bit MKV, several audio and subtitle tracks
  - B: 1080p H.264 MP4
  - C: MKV with a `.srt` next to it

## Checks

Status: **Pass**, **Fail**, **Partial** (verified in part, the rest pending), **Pending**.

| # | Check | Status | Notes |
| --- | --- | --- | --- |
| 1 | The window opens without a white flash | Pending | Window is created hidden and shown by the page after its second animation frame; html background is `--abyss`. Needs eyes. |
| 2 | Both formats play inside the window, under the controls | Partial | mpv embeds in the main window and plays (lavfi `testsrc2` 1920 × 1080, 24 fps). Samples A and B pending. |
| 3 | Hardware decoding on (`hwdec-current`), CPU use on the 4K file | Pending | Shown live in the player's meta line. Test pattern is not decoded, so it reports `no`. |
| 4 | Controls draw above the video and stay readable | Pending | |
| 5 | Seeking accurate; time updates about 4 times a second | Partial | `time-pos` arrives once per frame (24/s on the pattern); the page shows it every 250 ms (4/s). Seeks use `absolute+exact`. Accuracy pending with a real file (the pattern is not seekable). |
| 6 | Audio and subtitle tracks listed from `track-list`, switch live; external `.srt` shown | Pending | |
| 7 | Fullscreen on and off (F, double-click) keeps the video sized right; also resize and maximize | Partial | F turns fullscreen on, Esc turns it off (driven over DevTools). Video sizing needs eyes. |
| 8 | Keys: Space, ← →, ↑ ↓, M, F, A, S, Esc | Partial | ↑ ↓ and M change mpv's `volume` and `mute`; F and Esc as above; Esc leaves the player. Space, ← →, A, S pending with a real file. |
| 9 | Frameless transparent window drags, resizes, keeps shadow and rounded corners | Pending | |
| 10 | Controls and cursor hide after 3 s without input, come back on movement | Pending | |
| 11 | Stop and open another file; closing the window releases mpv without a crash | Partial | Stop returns to the test page and its background comes back. The plugin destroys mpv on `CloseRequested` before closing. Reopen and close pending. |
| 12 | Start at a saved position (`start=`); position read back on stop | Partial | `start=30` honoured (0:33 three seconds in); stop read back the position (`time-pos`). Pending with a real file. |
| 13 | Strict CSP does not block the plugin | Partial | Dev: init, commands, property events and dialogs work under the CSP. Release build pending (check 14). |
| 14 | `npm run tauri build` installer plays a file with the bundled DLLs | Partial | Builds clean: `Mova_0.1.0_x64-setup.exe` (NSIS, 37.8 MiB) and `Mova_0.1.0_x64_en-US.msi` (48.8 MiB), with `lib/libmpv-2.dll` and `lib/libmpv-wrapper.dll` as resources. Install and play pending. |

## Findings

- `tauri-plugin-libmpv-api` 0.3.2 depends on `@tauri-apps/api` 2.8.0 exactly, so npm installs a second, nested copy. It only uses `invoke` and events, which work with the app's 2.13.
- `npm run tauri add libmpv` does not apply: `tauri add` only knows official plugins. The crate and the npm package were added directly.
- mpv starts at volume 75 rather than mpv's usual 100; Mova will set its own saved volume in phase 4.
