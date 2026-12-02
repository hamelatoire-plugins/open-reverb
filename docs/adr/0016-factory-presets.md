---
status: accepted (built)
---

# Factory presets

Eight factory presets, picked from a **Preset** menu in the header, give a starting point for the common jobs: Small Room, Short Ambience, Drum Room, Gated Drums, Vocal Plate, Concert Hall, Cathedral and Dark Ambient Tail. They're in `src/presets.rs`, the same design as the rest of the plugin family:

- **A preset sets every parameter it doesn't keep.** It lists values by parameter ID in plain units (switches 0 or 1, choices by index), and every parameter it leaves out goes back to its default. So applying a preset always lands on the same sound, whatever was set before: an earlier freeze, ducking or synced pre-delay doesn't leak into it.
- **Mix and output are kept.** A preset leaves them where the user put them. The mix is the global control a reverb most often has, but for a reverb it depends on how it's used, not on the space: fully wet on a send, partly wet on an insert. A preset that set it would throw a send's balance off, or swamp an insert, every time the user browsed. The presets set the early/late balance, ducking and width instead, which are part of the sound.
- **Presets go through the host.** The editor applies one with a begin/set/end gesture per parameter, like a knob move, so a preset change is undoable and automatable, and the host saves the result as ordinary parameter values. The session saves only the name of the last user preset (ADR 0018), never a factory preset.
- **The menu shows "Custom" once a knob moves.** It shows the preset that every non-kept parameter matches, and "Custom" when none does. There's no stored "current factory preset" to go stale. User presets sit in the same menu, from their own folder ([ADR 0018](0018-user-presets.md)).
- **Generic names:** like the modes (ADR 0004), presets describe the sound, never a product or a brand.

## Consequences

- Adding or retuning a preset is a change to `PRESETS` only. `presets_name_real_parameters_in_range` checks that every ID is a real, non-kept parameter set once, in range, and that the names are unique; `nan_free_through_every_preset` runs each one; `an_applied_preset_is_recognised_until_a_knob_moves` checks the menu's matching; `the_mode_constants_name_the_right_modes` checks the mode and note indices.
- A new parameter goes back to its default under every preset until a preset names it.
- Choices are saved by index here, so the mode constants in `src/presets.rs` follow the order of `Space`; reordering the modes means updating them (the test catches it).
