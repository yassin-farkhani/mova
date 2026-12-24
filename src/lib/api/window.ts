// The main window. Mova draws its own title bar because the native frame is
// off (decorations: false).

import { getCurrentWindow } from "@tauri-apps/api/window";
import type { UnlistenFn } from "@tauri-apps/api/event";

const appWindow = () => getCurrentWindow();

export const showWindow = async () => {
  await appWindow().show();
  await appWindow().setFocus();
};

export const minimize = () => appWindow().minimize();
export const toggleMaximize = () => appWindow().toggleMaximize();
export const close = () => appWindow().close();
export const isMaximized = () => appWindow().isMaximized();

/** Calls `handler` with the maximized state whenever the window is resized. */
export const onMaximizedChange = (handler: (maximized: boolean) => void): Promise<UnlistenFn> =>
  appWindow().onResized(async () => handler(await isMaximized()));

export const isFullscreen = () => appWindow().isFullscreen();
export const setFullscreen = (on: boolean) => appWindow().setFullscreen(on);
/** Calls `handler` with the fullscreen state whenever the window is resized. */
export const onFullscreenChange = (handler: (fullscreen: boolean) => void): Promise<UnlistenFn> =>
  appWindow().onResized(async () => handler(await isFullscreen()));

/** Calls `handler` with the minimized state whenever the window is resized. The page is not told: it never counts as hidden. */
export const onMinimizedChange = (handler: (minimized: boolean) => void): Promise<UnlistenFn> =>
  appWindow().onResized(async () => handler(await appWindow().isMinimized()));
