---
status: accepted (built)
---

# The gated mode is a cloud of taps

A gated reverb (the "nonlinear" sound of the 80s drum rooms) holds a dense burst for a set time, then stops dead: no exponential tail. A feedback network can't stop dead, so the Nonlinear mode runs neither tank: its diffused input goes into a plain delay line per side, read by 48 taps (`gated_taps`) spread evenly over the gate, all about as loud (falling only 6 dB), with random signs, then nothing. The diffusers smear the taps into a continuous burst, and in this mode their own ring is held to a quarter of the gate, so the end is sharp (`the_gated_mode_holds_then_stops_dead`).

The decay knob sets the gate: a fifth of the decay time, from 50 to 800 ms (500 ms at the default 2.5 s). Damping has nothing to damp and freeze nothing to hold, so both are disabled in this mode; the display draws the taps and the gate's end.

## Consequences

- The cloud's taps are fixed patterns, read at whole samples: cheap, and exactly what the display draws.
- A longer gate means a longer line, allocated in `activate` for the longest gate.
