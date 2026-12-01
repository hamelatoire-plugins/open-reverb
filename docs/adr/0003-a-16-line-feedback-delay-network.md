---
status: accepted (built)
---

# The late reverb is a 16-line feedback delay network

An algorithmic reverb, not a convolution one: it has to change size, decay and character while it plays, freeze, and cost little. Most modes run a feedback delay network (`src/reverb.rs`): 16 delay lines whose outputs are mixed by a 16x16 Hadamard matrix scaled by 1/4 and fed back into the lines with the input.

- **The matrix is orthogonal** (`hadamard_is_orthogonal`): it moves energy between the lines without adding or losing any, so every echo spreads into all 16 lines and the echo density grows fast. A fast Walsh-Hadamard transform does it in 64 additions, and 1/4 is exact in floating point.
- **Each line has its own gain, `10^(-3 d / T)`** for a length of `d` samples and a decay time `T` (`line_gain`), so every line loses 60 dB in `T` whatever its length. Every gain is below 1 at every size and decay, so the network always decays (`a_long_decay_still_dies_away`, `output_is_bounded_at_max_size_and_decay`), and the measured RT60 matches the knob within a few percent (`measured_rt60_follows_the_decay`).
- **Each line has a one-pole low-pass** whose gain is the line's gain at DC and the gain for a shorter decay time at 5 kHz (`damping_pole`). It falls monotonically between, so it never adds gain. At full damping, sound at 5 kHz dies ten times faster than the lows.
- **The lengths are whole samples** once settled, and glide to a new size or mode over about 80 ms. With no modulation, a settled network is read exactly and only the damping darkens it.
- The input goes into the lines with alternating signs, and the left and right outputs are two orthogonal rows of the matrix, so they are uncorrelated: the stereo image comes from the network itself.
- Every state is held within ±32 (about +30 dBFS), a backstop that never engages in normal use.

## Considered Options

- **Eight lines:** half the cost, but audibly grainier tails at short sizes.
- **A Householder matrix:** cheaper still, but it mixes less per pass, so density builds more slowly.
- **Schroeder or Moorer comb-and-allpass designs:** simpler, but metallic and hard to keep even across sizes.

## Consequences

- Change `line_gain` and `damping_pole` together: the display's decay and highs lines use the same formulas.
- A gain at 1 only comes from freeze ([ADR 0007](0007-freeze-is-lossless-and-bounded.md)).
