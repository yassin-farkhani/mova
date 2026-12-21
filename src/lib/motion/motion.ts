// The part of the motion layer that CSS cannot do: springs that keep their
// speed when retargeted, and the reduced-motion check (design/motion.md).

/** Whether things may move: `data-motion` on <html>, or Windows' animation setting for "system". */
export function motionOn(): boolean {
  const setting = document.documentElement.dataset.motion;
  if (setting === "on" || setting === "off") return setting === "on";
  return !matchMedia("(prefers-reduced-motion: reduce)").matches;
}

/** Durations of the two Svelte transitions; the rest are in styles/motion.css. */
export const BADGE_MS = 420;
export const CLOSE_MS = 200;

export interface Spring {
  x: number;
  v: number;
  to: number;
  /** Stiffness. */
  k: number;
  /** Damping ratio: 1 never overshoots. */
  z: number;
}

export const spring = (k: number, z: number): Spring => ({ x: 0, v: 0, to: 0, k, z });

/** Longest step in seconds, so a dropped frame never makes a spring jump. */
const MAX_DT = 0.033;

export function stepSpring(s: Spring, dt: number) {
  s.v += ((s.to - s.x) * s.k - s.v * 2 * Math.sqrt(s.k) * s.z) * dt;
  s.x += s.v * dt;
}

export const atRest = (s: Spring) => Math.abs(s.v) <= 0.5 && Math.abs(s.to - s.x) <= 0.3;

/** Runs springs in requestAnimationFrame and stops by itself once they are all at rest. */
export class SpringLoop {
  #springs: readonly Spring[];
  #draw: () => void;
  #frame = 0;
  #last = 0;

  constructor(springs: readonly Spring[], draw: () => void) {
    this.#springs = springs;
    this.#draw = draw;
  }

  /** Moves towards the current targets, or goes straight there when motion is off. */
  go() {
    if (!motionOn()) this.jump();
    else if (!this.#frame) {
      this.#last = performance.now();
      this.#frame = requestAnimationFrame(this.#step);
    }
  }

  jump() {
    this.stop();
    for (const s of this.#springs) {
      s.x = s.to;
      s.v = 0;
    }
    this.#draw();
  }

  stop() {
    cancelAnimationFrame(this.#frame);
    this.#frame = 0;
  }

  #step = (now: number) => {
    // The first frame's timestamp can be slightly older than the call to go().
    const dt = Math.min(MAX_DT, Math.max(0, (now - this.#last) / 1000));
    this.#last = now;
    for (const s of this.#springs) stepSpring(s, dt);
    if (this.#springs.every(atRest)) this.jump();
    else {
      this.#draw();
      this.#frame = requestAnimationFrame(this.#step);
    }
  };
}

/** Sinks an element for a moment, for actions that start from a key instead of the pointer. */
export function press(el: Element | null | undefined) {
  if (!el || !motionOn()) return;
  el.classList.add("is-pressed");
  setTimeout(() => el.classList.remove("is-pressed"), 90);
}
