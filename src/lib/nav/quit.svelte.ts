// Leaving Mova with the keyboard: Esc on Movies, the last stop on the way back,
// asks first.

let asking = $state(false);

export const askingToQuit = () => asking;
export const askToQuit = () => (asking = true);
export const stay = () => (asking = false);
