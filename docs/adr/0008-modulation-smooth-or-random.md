---
status: accepted (built)
---

# The lines wander, smoothly or at random

A network with fixed lengths has fixed resonances, and long tails can ring metallically. Each line's read position wanders by up to 1.5 ms (times the mode's scale, up to 4) at its own rate, from 0.7 to 1.3 times the rate knob, with its own phase, so no two lines move together. The wander is held to under half of each line, so the deepest modes stay sane at small sizes.

Each mode mixes two kinds of wander:

- **smooth:** a sine (a cheap parabolic one, within 0.2% of a true sine). Regular, chorus-like; Chorus Space is all smooth.
- **random:** each cycle the line heads for a new random place, with a smoothstep between, so there are no corners and no clicks. The pitch drifts as the tail decays, as in many classic digital reverbs; Chaotic Hall is fully random and deep.

The plate's tank wanders on its first allpass in each half, as published.

## Consequences

- Wandering reads between samples, with Hermite interpolation, which loses a touch of treble per pass: part of the sound, and why it fades out when frozen ([ADR 0007](0007-freeze-is-lossless-and-bounded.md)).
- The RT60 tests run with no modulation, so the lengths are exact.
