---
status: accepted (built)
---

# Each mode voices one of three engines

The modes (`src/space.rs`) are what most people reach for first: rooms, chambers, halls, plates, big modulated spaces, lo-fi and vintage sounds, and a gated one. Each mode is a `Voicing`, a set of numbers for one of three engines: the network ([ADR 0003](0003-a-16-line-feedback-delay-network.md)), the plate's tank ([ADR 0010](0010-a-figure-of-eight-plate-tank.md)) or the gated cloud ([ADR 0011](0011-the-gated-mode-is-a-tap-cloud.md)). A voicing sets:

- the lines' shortest and longest lengths, which the size knob scales from a quarter to twice;
- the early reflections' count, spread and level ([ADR 0005](0005-diffusion-and-early-reflections.md));
- how strong and how long the input diffusers are, so the late reverb starts sparse and builds, or is dense from the first moment, and an extra delay before the late reverb for a slow attack;
- how far the lines wander, and whether smoothly or at random ([ADR 0008](0008-modulation-smooth-or-random.md));
- how the damping knob scales, plus a damping floor for air absorption in big spaces;
- for the lo-fi and vintage modes, a low-pass on the reverb's input at 8 to 11 kHz, and rounding of the wet signal to 10, 12 or 14 bits, as early converters had. The tails fade out into grain.

The knobs mean the same in every mode: the decay knob is always the RT60 of the lows and mids, the size knob always scales the lengths, so switching modes keeps a sound recognisably in place.

The modes' names describe the sound (Large Room, Dirty Hall, Chorus Space, 80s Digital), never a product or a brand. The list covers the characters people ask for from well-known algorithmic reverbs, but every voicing is our own.

## Considered Options

- **A separate algorithm per mode:** more variety, much more code to keep stable and tested. Three engines and numbers cover the characters.
- **Few modes and more knobs:** the voicing numbers would make a confusing panel; modes are quicker to choose by ear.

## Consequences

- The mode is saved by its `#[id]` in `src/space.rs`. Never rename one or reorder in a way that changes an id; add new modes beside the old ones, and keep the groups in order (`every_mode_has_a_voicing_a_group_and_a_description`).
- Switching between engines lets the old engine's tail ring out: only the active engine takes input.
- The display reads the same voicing as the engine, so a new voicing field that changes the sound may need drawing.
