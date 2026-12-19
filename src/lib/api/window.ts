// The main window. Mova draws its own title bar because the native frame is
// off (decorations: false).

import { getCurrentWindow } from "@tauri-apps/api/window";

const appWindow = () => getCurrentWindow();

export const showWindow = async () => {
  await appWindow().show();
  await appWindow().setFocus();
};
