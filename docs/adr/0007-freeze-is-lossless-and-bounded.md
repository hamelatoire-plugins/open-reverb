---
status: accepted (built)
---

# Freeze is lossless, and bounded

Freeze holds the tail forever and lets no new sound in. Over 30 ms, so it doesn't click:

- the input to the late reverb and the early reflections fade out;
- each line's gain goes to exactly 1 and its damping low-pass opens to a plain wire;
- the lines' wandering fades out, so each line is read at a whole number of samples, exactly. Interpolating a moving read position loses a little treble on every pass; frozen, that would be audible within seconds (it was 1.8 dB in 10 s before this rule).

With an orthogonal matrix, unit gains and exact reads, the network neither gains nor loses energy: a frozen tail stays within 0.1 dB over 10 s (`freeze_sustains_without_blowing_up`). The plate's tank freezes the same way ([ADR 0010](0010-a-figure-of-eight-plate-tank.md)): unit gains, an open low-pass, no wander, and allpasses, which are lossless too.

Bounded: every state in the network and the tank is held within ±32, so whatever rounding does over hours, a frozen tail can't grow without limit (`freeze_stays_bounded_with_loud_input_and_every_setting`). Unfreezing brings the gains, damping and wander back over 30 ms, and the tail decays again.

The gated mode has no tail to hold, so freeze doesn't apply to it and its button is disabled ([ADR 0011](0011-the-gated-mode-is-a-tap-cloud.md)).

## Consequences

- The wet filters, width, ducking and mix still apply to a frozen tail.
- Any new processing inside the loop must be lossless when frozen, or be faded out with the wandering.
