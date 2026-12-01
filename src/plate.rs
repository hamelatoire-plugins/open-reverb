//! The plate (ADR 0010): a figure-of-eight tank after Jon Dattorro's "Effect Design, Part 1"
//! (J. Audio Eng. Soc., 1997). Two halves, each a modulated allpass, a delay, a damping
//! low-pass, a second allpass and a second delay, feed each other in a ring. The output is a sum
//! of taps spread over both halves, which is what gives a plate its instant, dense onset.
//!
//! Like the network, it decays at the decay time at every size, and freezes without loss: with
//! the gain at 1, the low-pass open and the wandering stopped, every part of the ring is a
//! whole-sample delay or an allpass, and neither loses energy.

use crate::line::{flush, DelayLine};
use crate::reverb::{clamp_decay, damping_pole, line_gain, LIMIT};

/// The sample rate the published lengths are given at.
const REFERENCE_RATE: f32 = 29_761.0;
/// Per half (left, right): the modulated allpass, the first delay, the second allpass and the
/// second delay, in samples at the reference rate.
const LENGTHS: [[f32; 4]; 2] = [[672.0, 4453.0, 1800.0, 3720.0], [908.0, 4217.0, 2656.0, 3163.0]];
/// How far the first allpass of each half wanders, in samples at the reference rate.
const EXCURSION: f32 = 16.0;
const DECAY_DIFFUSION_1: f32 = 0.70;
const DECAY_DIFFUSION_2: f32 = 0.50;
/// The output taps: which half, which part (1 first delay, 2 second allpass, 3 second delay),
/// where in it (reference samples) and the sign. Left output first, then right.
const TAPS: [[(usize, usize, f32, f32); 7]; 2] = [
    [(1, 1, 266.0, 1.0), (1, 1, 2974.0, 1.0), (1, 2, 1913.0, -1.0), (1, 3, 1996.0, 1.0), (0, 1, 1990.0, -1.0), (0, 2, 187.0, -1.0), (0, 3, 1066.0, -1.0)],
    [(0, 1, 353.0, 1.0), (0, 1, 3627.0, 1.0), (0, 2, 1228.0, -1.0), (0, 3, 2673.0, 1.0), (1, 1, 2111.0, -1.0), (1, 2, 335.0, -1.0), (1, 3, 121.0, -1.0)],
];
/// The published output scaling.
const OUTPUT_GAIN: f32 = 0.6;
/// An allpass's echoes ring on after the signal passes, so the ring takes longer to lose 60 dB
/// than its delays alone say. Measured: shortening the decay used for the gains by this much
/// makes the measured RT60 match the knob.
const ALLPASS_STRETCH: f32 = 1.0 / 1.10;
/// The plate's size at a size scale of 1: half the published tank, so the largest size is the
/// published tank itself.
const SIZE_RATIO: f32 = 0.5;

/// An allpass whose delay can be fractional (read with Hermite interpolation), for the
/// wandering first allpass of each half. At a whole number of samples it's read exactly.
#[derive(Clone, Debug)]
struct Allpass {
    line: DelayLine,
}

impl Allpass {
    fn new(max_delay: usize) -> Self {
        Self { line: DelayLine::new(max_delay + 2) }
    }

    /// `w[n] = x[n] + g w[n-D]`, `y[n] = w[n-D] - g w[n]`.
    #[inline]
    fn process(&mut self, x: f32, delay: f32, g: f32) -> f32 {
        // Before the push the newest sample is w[n-1], so w[n-D] is D - 1 further back.
        let delayed = self.line.read(delay - 1.0);
        let w = flush(x + g * delayed).clamp(-LIMIT, LIMIT);
        self.line.push(w);
        delayed - g * w
    }

    /// The tank's state `back` samples into the allpass, for the output taps.
    #[inline]
    fn tap(&self, back: f32) -> f32 {
        self.line.read(back)
    }

    fn reset(&mut self) {
        self.line.reset();
    }
}

pub struct Plate {
    sample_rate: f32,
    first: [Allpass; 2],
    delay1: [DelayLine; 2],
    second: [Allpass; 2],
    delay2: [DelayLine; 2],
    /// The lengths in samples at the current size: per half, the four parts.
    lengths: [[f32; 4]; 2],
    /// Where each output tap reads, in samples at the current size.
    taps: [[f32; 7]; 2],
    excursion: f32,
    gain: f32,
    pole: f32,
    damp_state: [f32; 2],
    /// What the end of each half fed into the other, a sample ago.
    feedback: [f32; 2],
    phase: [f32; 2],
    phase_step: f32,
}

/// The longest size scale the buffers are made for.
const MAX_SCALE: f32 = crate::space::MAX_SIZE_SCALE * SIZE_RATIO;

impl Plate {
    pub fn new(sample_rate: f32) -> Self {
        let ratio = sample_rate / REFERENCE_RATE * MAX_SCALE;
        let len = |samples: f32| (samples * ratio).ceil() as usize + 4;
        let mut plate = Self {
            sample_rate,
            first: [Allpass::new(len(LENGTHS[0][0] + EXCURSION * 2.0)), Allpass::new(len(LENGTHS[1][0] + EXCURSION * 2.0))],
            delay1: [DelayLine::new(len(LENGTHS[0][1])), DelayLine::new(len(LENGTHS[1][1]))],
            second: [Allpass::new(len(LENGTHS[0][2])), Allpass::new(len(LENGTHS[1][2]))],
            delay2: [DelayLine::new(len(LENGTHS[0][3])), DelayLine::new(len(LENGTHS[1][3]))],
            lengths: LENGTHS,
            taps: [[0.0; 7]; 2],
            excursion: 0.0,
            gain: 0.5,
            pole: 0.0,
            damp_state: [0.0; 2],
            feedback: [0.0; 2],
            phase: [0.0, 0.25],
            phase_step: 0.0,
        };
        plate.set(1.0, 2.0, 2.0, 1.0, 0.0);
        plate
    }

    /// Sets the size scale, the decay time and the highs' decay time in seconds, the
    /// wandering's rate in Hz and its depth (0 to 1, already scaled by the space).
    pub fn set(&mut self, scale: f32, decay_s: f32, high_decay_s: f32, mod_hz: f32, mod_depth: f32) {
        let sr = self.sample_rate;
        let ratio = sr / REFERENCE_RATE * (scale * SIZE_RATIO).clamp(0.0, MAX_SCALE);
        for h in 0..2 {
            for (length, reference) in self.lengths[h].iter_mut().zip(LENGTHS[h]) {
                // Whole samples, so a settled, unmodulated ring is read exactly.
                *length = (reference * ratio).round().max(2.0);
            }
            for (t, tap) in TAPS[h].iter().enumerate() {
                self.taps[h][t] = (tap.2 * ratio).round().max(1.0);
            }
        }
        self.excursion = EXCURSION * sr / REFERENCE_RATE * mod_depth.clamp(0.0, 2.0);
        self.phase_step = mod_hz / sr;
        // Each half takes half the trip round the ring, and applies the gain twice (after the
        // first delay and after the second), so each application covers a quarter of the trip.
        let half = 0.5 * (self.lengths[0].iter().sum::<f32>() + self.lengths[1].iter().sum::<f32>());
        let decay = clamp_decay(decay_s) * ALLPASS_STRETCH;
        let high = clamp_decay(high_decay_s) * ALLPASS_STRETCH;
        self.gain = line_gain(0.5 * half, decay, sr);
        // The low-pass, once per half, takes the highs from the half's gain down to theirs.
        self.pole = damping_pole(line_gain(half, decay, sr), line_gain(half, high, sr), sr);
    }

    pub fn reset(&mut self) {
        for h in 0..2 {
            self.first[h].reset();
            self.delay1[h].reset();
            self.second[h].reset();
            self.delay2[h].reset();
        }
        self.damp_state = [0.0; 2];
        self.feedback = [0.0; 2];
    }

    /// Runs the ring one sample with each half's input, already diffused, and returns the left
    /// and right outputs. `freeze` (0 to 1) takes the gain to 1 and opens the low-pass and stops
    /// the wandering.
    #[inline]
    pub fn process(&mut self, input: [f32; 2], freeze: f32) -> [f32; 2] {
        let open = 1.0 - freeze;
        let gain = self.gain + (1.0 - self.gain) * freeze;
        let pole = self.pole * open;
        let mut ends = [0.0f32; 2];
        for h in 0..2 {
            self.phase[h] += self.phase_step;
            if self.phase[h] >= 1.0 {
                self.phase[h] -= 1.0;
            }
            let wander = if open > 0.0 { self.excursion * open * (std::f32::consts::TAU * self.phase[h]).sin() } else { 0.0 };
            // Each half takes the input plus what the other half's end gave a sample ago.
            let x = input[h] + self.feedback[1 - h];
            // The first allpass's sign is negative in the published design.
            let a = self.first[h].process(x, self.lengths[h][0] + wander, -DECAY_DIFFUSION_1);
            self.delay1[h].push(flush(a));
            let d = self.delay1[h].read(self.lengths[h][1] - 1.0);
            let damped = (1.0 - pole) * d + pole * self.damp_state[h];
            self.damp_state[h] = flush(damped);
            let b = self.second[h].process(damped * gain, self.lengths[h][2], DECAY_DIFFUSION_2);
            self.delay2[h].push(flush(b));
            ends[h] = self.delay2[h].read(self.lengths[h][3] - 1.0) * gain;
        }
        for (feedback, end) in self.feedback.iter_mut().zip(ends) {
            *feedback = flush(end).clamp(-LIMIT, LIMIT);
        }

        let mut out = [0.0f32; 2];
        for (side, taps) in TAPS.iter().enumerate() {
            let mut sum = 0.0;
            for (t, &(h, part, _, sign)) in taps.iter().enumerate() {
                let back = self.taps[side][t];
                let v = match part {
                    1 => self.delay1[h].read(back),
                    2 => self.second[h].tap(back),
                    _ => self.delay2[h].read(back),
                };
                sum += sign * v;
            }
            out[side] = OUTPUT_GAIN * sum;
        }
        out
    }
}
