---
status: accepted (built)
---

# The pre-delay can follow the host's tempo, and the dry path is never delayed

A pre-delay set to a note length keeps the reverb's onset in the groove. With Sync on, the pre-delay is a note from 1 bar down to 1/32 (straight, dotted or triplet) at the host's tempo, read every block (`ReverbParams::predelay_ms`). Without a tempo from the host it's measured at 120 BPM, and the editor says so. Free pre-delays go from 0 to 2 s on a skewed knob; a synced one longer than 2 s is held there. The note lengths are the delay's (`src/sync.rs`).

The pre-delay glides to a new time over about 80 ms rather than jumping, and settles on a whole number of samples.

The dry signal goes straight to the mix, untouched, and the reverb only adds to it, so the plugin adds no latency and reports none. At mix 0 the output is the input bit for bit (`mix_zero_is_bit_transparent`, `the_dry_signal_is_not_delayed`).

## Consequences

- A tempo change moves the pre-delay with a short glide, which bends the pitch of what's in the pre-delay line for a moment.
- The note lengths' `#[id]`s are saved by hosts, so never rename them.
