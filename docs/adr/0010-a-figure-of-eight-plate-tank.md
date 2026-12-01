---
status: accepted (built)
---

# The plates run their own figure-of-eight tank

A plate has no walls: its onset is instant and dense, and its tail is bright and even. The network can be voiced towards that, but the classic plate sound comes from a specific topology, so the plate modes run their own tank (`src/plate.rs`), after Jon Dattorro's "Effect Design, Part 1" (J. Audio Eng. Soc., 1997): two halves in a ring, each a modulated allpass, a delay, a damping low-pass, a second allpass and a second delay, with the output summed from seven taps spread over both halves on each side. The lengths are the published ones, scaled to the sample rate and by the size knob (the largest size is the published tank; smaller sizes shrink it).

To keep the family's guarantees:

- **The decay knob is the RT60.** Each half applies its gain twice, each for a quarter of the trip round the ring. The allpasses make the slowest modes ring about 10% longer than the delays alone say, so the gains are set for a decay 1/1.10 of the knob; the measured RT60 then matches it (`measured_rt60_follows_the_decay` covers the plate modes).
- **Damping** is a one-pole per half, set like the network's ([ADR 0003](0003-a-16-line-feedback-delay-network.md)).
- **Freeze** takes the gains to 1, opens the low-pass and stops the wander, and every remaining part is a whole-sample delay or an allpass: lossless ([ADR 0007](0007-freeze-is-lossless-and-bounded.md)).
- Every state is held within ±32.

## Consequences

- The plate modes keep the shared pre-delay, diffusers, early reflections and wet path; only the late reverb differs.
- The tank's lengths and taps are the published design: change them together, or the taps read the wrong places.
