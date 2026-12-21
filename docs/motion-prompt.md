# Motion prompt

Paste everything below the line into Claude Code when it is between two steps.

---

Add the motion layer to Mova. Read `design/motion.md` and `design/motion-lab/index.html` first. The lab is the reference for how it should feel and `motion.md` has the numbers.

How we work: same as the current phase. One commit per step, checks clean, go on without waiting. No new dependencies: use Svelte transitions, CSS and the View Transitions API. Commits carry only my git identity.

Port the behaviour into the existing Svelte components. Do not copy the lab's HTML or its global script. Skip any screen that does not exist yet, and apply its section of `motion.md` when that screen is built.

1. **Base.** Put the curves and durations in one stylesheet and one small TypeScript module (the spring loop and a reduced-motion check that follows `data-motion` and Windows). Add a line to the Design section of `CLAUDE.md`: "Motion follows `design/motion.md`; the reference is `design/motion-lab/`."
2. **Shelf and camera.** The fixed grid, the hero growing in place, the stretched column mate, the stretched last tile, and the camera. Unit-test the slot function: no empty cells for odd and even lists, with the first, middle and last item selected.
3. **World.** The waves, and the bubbles with the guest. Copy `claude-bubble.png` to `static/brand/` and keep `design/brand/NOTICE.md`.
4. **Press, dock, sections, menus and status.**
5. **Page transitions**, then the player if it exists.
6. **Checkpoint.** Run it on my laptop. Tell me the frame rate while holding → on a long shelf, the CPU use at rest, and that everything is instant with `data-motion="off"`. Wait for my OK.
