// The keyboard, shared by every screen. Each screen adds a layer with its keys
// and its corner hints; a menu or a dialog adds a modal one on top, and what
// lies below gets no keys until it closes.

export interface Hint {
  /** As on the keycap: "Esc", "Ctrl K". */
  key: string;
  text: string;
  /** Does what the key does when the hint is clicked. */
  run?: () => void;
}

export interface Hints {
  left?: Hint[];
  right?: Hint[];
}

export interface Layer {
  hints?: () => Hints;
  /** The way back, shown in the top-left corner instead of Continue. */
  back?: () => { text: string; run: () => void };
  /** Returns whether it used the key. */
  onkey?: (event: KeyboardEvent) => boolean;
  /** Takes the focus back when a modal layer above it closes. */
  focus?: () => void;
  modal?: boolean;
}

// Not state itself: a component being removed would read an old list, and put
// it back without the layer that has just opened.
let layers: readonly Layer[] = [];
/** The same list, for what is on screen. */
let shown: readonly Layer[] = $state.raw([]);

function setLayers(to: readonly Layer[]) {
  layers = to;
  shown = to;
}

/** Puts a layer on top and returns what takes it away: made for `onMount`. */
export function openLayer(layer: Layer): () => void {
  setLayers([...layers, layer]);
  return () => {
    const wasTop = layers.at(-1) === layer;
    setLayers(layers.filter((l) => l !== layer));
    // Once Svelte is done: the page below may be going away too, and its layer with it.
    if (wasTop && layer.modal) queueMicrotask(focusContent);
  };
}

export const focusContent = () => layers.at(-1)?.focus?.();
export const currentHints = (): Hints => shown.findLast((l) => l.hints)?.hints?.() ?? {};
export const currentBack = () => shown.findLast((l) => l.back)?.back?.();
export const modalOpen = () => shown.some((l) => l.modal);

const isTyping = (target: EventTarget | null) => target instanceof Element && target.closest("input:not([type='color']), textarea") !== null;
const EDITING = /^(.|Arrow.*|Home|End|Backspace|Delete)$/u;

/** Offers a key to the layers from the top down, then to `base`. Returns whether it was used. */
export function routeKey(event: KeyboardEvent, base: (event: KeyboardEvent) => boolean): boolean {
  if (event.altKey || event.metaKey) return false;
  const letter = event.key.length === 1 && event.key !== " ";
  if (isTyping(event.target) && !event.ctrlKey && EDITING.test(event.key)) return false;
  // Held arrows travel; a held letter would only toggle back and forth.
  if (event.repeat && letter) return true;
  for (const layer of layers.toReversed()) {
    if (layer.onkey?.(event)) return true;
    // Ctrl+Tab would otherwise change the section behind the dialog.
    if (layer.modal) return event.ctrlKey && event.key === "Tab";
  }
  return base(event);
}

/** Moves the focus to the next or previous control inside `container`, wrapping around. */
export function stepFocus(container: HTMLElement, step: 1 | -1) {
  const stops = [...container.querySelectorAll<HTMLElement>("button, input, textarea, select")].filter((el) => !el.matches(":disabled") && el.tabIndex >= 0);
  if (stops.length === 0) return;
  const at = stops.indexOf(document.activeElement as HTMLElement);
  const from = at === -1 && step === -1 ? 0 : at;
  stops[(from + step + stops.length) % stops.length].focus();
}

/** Keeps Tab inside a dialog. */
export function trapTab(event: KeyboardEvent, container: HTMLElement): boolean {
  if (event.key !== "Tab" || event.ctrlKey) return false;
  stepFocus(container, event.shiftKey ? -1 : 1);
  return true;
}

/** The letter of a plain key press in lower case, or the key's name. */
export const plainKey = (event: KeyboardEvent) => (event.ctrlKey ? "" : event.key.length === 1 ? event.key.toLowerCase() : event.key);
