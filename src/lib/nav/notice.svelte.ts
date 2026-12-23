// One short message above the dock, or over the video, for what went wrong in the background.

const SHOWN_MS = 6000;
let text = $state("");
let timer: ReturnType<typeof setTimeout> | undefined;

export const notice = () => text;

export function notify(message: unknown) {
  text = message instanceof Error ? message.message : String(message);
  clearTimeout(timer);
  timer = setTimeout(() => (text = ""), SHOWN_MS);
}
