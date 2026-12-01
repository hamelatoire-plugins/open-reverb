---
status: accepted (built)
---

# Early reflections are taps on the pre-delay line, and diffusers smear the late input

**Early reflections.** Each side reads 6 to 16 taps from its pre-delay line (`early_taps`): spread over the mode's early window, scaled by the size, later ones quieter, with polarities that differ the way walls of different materials do. The two sides have different patterns, which gives the early sound most of its width. The taps' energy adds up to the mode's early level, so the early/late balance means the same in every mode. They are fixed pseudo-random patterns, the same every time, and the display draws them from the same function (`early_reflections_arrive_where_drawn`).

**Diffusion.** Before the late reverb, each side goes through four Schroeder allpasses (4 to 13 ms, longer or shorter per mode). They smear each attack into a cloud without colouring its spectrum, so the network starts dense instead of as a train of echoes. The diffusion knob sets their gain (up to 0.75, scaled by the mode). Their ring is held to half the decay time, or a quarter of the gate in the gated mode, so a short decay in a big, dense mode still ends when the knob says.

**Balance.** The early/late knob uses the mix's law: both at full level at 50%, early only at 0%, late only at 100%.

## Considered Options

- **Image-source reflections from a modelled room:** more realistic for one shape, but a whole geometry model to tune per mode.
- **Feeding the early reflections into the network:** blurs the early pattern into the late reverb and makes the balance knob less clear.

## Consequences

- Changing a mode's early window changes where the display draws its stems: they come from the same function.
- The pre-delay line holds the longest pre-delay plus the latest reflection or late onset.
