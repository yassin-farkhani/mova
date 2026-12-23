# Button

Rounded, glossy pills that look pressable: a colour gradient, a sheen that fades out from the top edge (in the app; the mockups have a curved highlight inside), a bevel (bright top lip, dark lower edge) and a soft shadow.

- **Primary** `.mova-btn--primary` (violet gloss, `on-accent` label): the one main action of a view, usually Play or Resume. `--lg` (60 px) for the hero action on film and saga pages.
- **Secondary** `.mova-btn`: blue graphite gloss. **Lime** `.mova-btn--lime`: confirm a choice (Use this match). **Quiet**: no body, for Cancel. **Danger**: red label, always behind a confirmation.
- **Icon** (48 px) and **round large** (76 px, the player's play/pause).
- States: hover lifts 2 px and brightens; selected lifts, scales 1.05 and gains the violet rim and under-glow; pressed sinks 1 px, scales 0.96 and inverts the bevel for `duration-press`. Disabled fades to 45% with no depth.
- Labels: verb first, sentence case. Icon-only buttons need `aria-label`.
