---
status: accepted (built)
---

# Low and high cut, ducking and width act on the wet signal; the family's mix law

After the reverb, and never on the dry signal:

- **Low cut and high cut:** 12 dB/octave Butterworth filters (the delay's), off at their ends (20 Hz, 20 kHz). They keep a reverb out of the low end and push it back, without touching its decay.
- **Ducking:** a peak follower on the input (10 ms attack, 250 ms release) pushes the reverb down by up to the duck amount, fully at -12 dBFS. The reverb steps back while you play and blooms in the gaps.
- **Width:** mid/side, from 0 (mono) through 1 (as is) to 2.
- **Mix:** the family's law: the dry stays at full level up to 50%, then fades out, while the wet fades in up to 50%, then stays at full level. At 0 the dry is passed bit for bit.

The plugin reports no tail end: `process` returns `KeepAlive`, so hosts keep calling it while a tail rings out.

## Consequences

- Mix 0 stays bit-transparent only if the dry path stays untouched: no filter, delay or gain on it except the output gain, exactly 1 at 0 dB (`unity_output_gain_is_exact`).
