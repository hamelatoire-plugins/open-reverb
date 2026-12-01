//! The factory presets (ADR 0016).
//!
//! A preset is a list of parameter values by ID, in plain units (switches 0 or 1, choices by
//! their index). Any parameter a preset leaves out goes back to its default, so applying a
//! preset always lands on the same sound. The editor applies them through the host like any
//! other knob move, so they're undoable and automatable, and it shows a preset's name for as
//! long as every parameter still matches it.

use nice_plug::context::gui::GuiContext;
use nice_plug::prelude::*;

pub struct Preset {
    pub name: &'static str,
    pub description: &'static str,
    pub values: &'static [(&'static str, f32)],
}

// The modes by index into `Space` (src/space.rs), and the note lengths into `Division`.
const ROOM: f32 = 0.0;
const LARGE_ROOM: f32 = 1.0;
const AMBIENCE: f32 = 6.0;
const HALL: f32 = 11.0;
const CATHEDRAL: f32 = 16.0;
const PLATE: f32 = 18.0;
const DARK_SPACE: f32 = 25.0;
const NONLINEAR: f32 = 28.0;
const EIGHTH: f32 = 8.0;

pub const PRESETS: [Preset; 8] = [
    Preset {
        name: "Small Room",
        description: "A small, lively room: close early reflections and a short, natural tail",
        values: &[
            ("algorithm", ROOM), ("predelay", 4.0), ("size", 0.3), ("decay", 0.6), ("damping", 0.5),
            ("diffusion", 0.7), ("balance", 0.4), ("mod_rate", 0.5), ("mod_depth", 0.15),
            ("low_cut", 150.0), ("high_cut", 10_000.0), ("width", 1.0),
        ],
    },
    Preset {
        name: "Short Ambience",
        description: "Air around a dry sound without an audible tail: early reflections, a fraction of a second",
        values: &[
            ("algorithm", AMBIENCE), ("predelay", 0.0), ("size", 0.25), ("decay", 0.35), ("damping", 0.3),
            ("diffusion", 0.9), ("balance", 0.3), ("mod_rate", 0.4), ("mod_depth", 0.1),
            ("low_cut", 200.0), ("high_cut", 14_000.0), ("width", 1.2),
        ],
    },
    Preset {
        name: "Drum Room",
        description: "A punchy, wide live room for kits: low diffusion keeps the attack, the low cut keeps the kick clean",
        values: &[
            ("algorithm", LARGE_ROOM), ("predelay", 0.0), ("size", 0.6), ("decay", 1.1), ("damping", 0.3),
            ("diffusion", 0.45), ("balance", 0.45), ("mod_rate", 0.5), ("mod_depth", 0.1),
            ("low_cut", 120.0), ("high_cut", 14_000.0), ("width", 1.3),
        ],
    },
    Preset {
        name: "Gated Drums",
        description: "A dense burst that stops dead after about 300 ms: big snares and toms",
        values: &[
            ("algorithm", NONLINEAR), ("predelay", 0.0), ("size", 0.5), ("decay", 1.5), ("damping", 0.2),
            ("diffusion", 0.7), ("balance", 0.9), ("low_cut", 150.0), ("high_cut", 9_000.0), ("width", 1.2),
        ],
    },
    Preset {
        name: "Vocal Plate",
        description: "A smooth, bright plate with pre-delay to keep the words clear, ducked under the singing",
        values: &[
            ("algorithm", PLATE), ("predelay", 60.0), ("size", 0.5), ("decay", 1.8), ("damping", 0.35),
            ("diffusion", 0.8), ("balance", 0.8), ("mod_rate", 0.8), ("mod_depth", 0.35),
            ("low_cut", 200.0), ("high_cut", 10_000.0), ("duck", 0.3), ("width", 1.1),
        ],
    },
    Preset {
        name: "Concert Hall",
        description: "A large, warm hall for strings, piano and orchestral sounds",
        values: &[
            ("algorithm", HALL), ("predelay", 30.0), ("size", 0.7), ("decay", 2.8), ("damping", 0.45),
            ("diffusion", 0.8), ("balance", 0.6), ("mod_rate", 0.5), ("mod_depth", 0.3),
            ("low_cut", 80.0), ("high_cut", 9_000.0), ("width", 1.2),
        ],
    },
    Preset {
        name: "Cathedral",
        description: "A huge stone space: a long, dark, slowly fading tail",
        values: &[
            ("algorithm", CATHEDRAL), ("predelay", 50.0), ("size", 0.9), ("decay", 7.0), ("damping", 0.55),
            ("diffusion", 0.85), ("balance", 0.7), ("mod_rate", 0.3), ("mod_depth", 0.35),
            ("low_cut", 60.0), ("high_cut", 7_000.0), ("width", 1.3),
        ],
    },
    Preset {
        name: "Dark Ambient Tail",
        description: "An endless, murky wash for pads and drones, an eighth note behind the beat and ducked while you play",
        values: &[
            ("algorithm", DARK_SPACE), ("predelay_sync", 1.0), ("predelay_note", EIGHTH), ("size", 1.0), ("decay", 12.0),
            ("damping", 0.7), ("diffusion", 1.0), ("balance", 0.95), ("mod_rate", 0.2), ("mod_depth", 0.6),
            ("low_cut", 150.0), ("high_cut", 4_000.0), ("duck", 0.4), ("width", 1.5),
        ],
    },
];

/// The parameters a preset doesn't set itself: the global ones, which stay where the user
/// put them. The mix stays too, since it depends on how the reverb is used (fully wet on a
/// send, partly wet on an insert), not on the space (ADR 0016).
pub const KEPT: [&str; 2] = ["mix", "output"];

impl Preset {
    /// The normalized value this preset gives the parameter, or `None` for one it keeps.
    ///
    /// # Safety
    ///
    /// `param` must point into parameters that are still alive.
    pub unsafe fn target(&self, id: &str, param: ParamPtr) -> Option<f32> {
        if KEPT.contains(&id) {
            return None;
        }
        unsafe {
            Some(match self.values.iter().find(|(i, _)| *i == id) {
                Some(&(_, plain)) => param.preview_normalized(plain),
                None => param.default_normalized_value(),
            })
        }
    }

    /// Whether every parameter matches this preset.
    pub fn matches(&self, params: &dyn Params) -> bool {
        params.param_map().into_iter().all(|(id, ptr, _)| unsafe {
            self.target(&id, ptr).is_none_or(|t| (ptr.unmodulated_normalized_value() - t).abs() < 1e-4)
        })
    }

    /// Sets every parameter through the host, as one gesture per parameter.
    pub fn apply(&self, params: &dyn Params, gui: &GuiContext) {
        for (id, ptr, _) in params.param_map() {
            unsafe {
                if let Some(t) = self.target(&id, ptr) {
                    gui.raw_begin_set_parameter(ptr);
                    gui.raw_set_parameter_normalized(ptr, t);
                    gui.raw_end_set_parameter(ptr);
                }
            }
        }
    }
}

/// The preset the parameters match, if any.
pub fn current(params: &dyn Params) -> Option<&'static Preset> {
    PRESETS.iter().find(|p| p.matches(params))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reverb::{Reverb, SampleSettings};
    use crate::space::{Engine, Space};
    use crate::sync::Division;
    use crate::ReverbParams;

    fn set_to(params: &ReverbParams, preset: &Preset) {
        for (id, ptr, _) in params.param_map() {
            unsafe {
                if let Some(t) = preset.target(&id, ptr) {
                    ptr._internal_set_normalized_value(t);
                }
            }
        }
    }

    fn set_plain<P: Param>(param: &P, plain: P::Plain) {
        unsafe { param.as_ptr()._internal_set_normalized_value(param.preview_normalized(plain)) };
    }

    #[test]
    fn the_mode_constants_name_the_right_modes() {
        let space = |i: f32| Space::from_index(i as usize);
        assert_eq!(space(ROOM), Space::Room);
        assert_eq!(space(LARGE_ROOM), Space::LargeRoom);
        assert_eq!(space(AMBIENCE), Space::Ambience);
        assert_eq!(space(HALL), Space::Hall);
        assert_eq!(space(CATHEDRAL), Space::Cathedral);
        assert_eq!(space(PLATE), Space::Plate);
        assert_eq!(space(DARK_SPACE), Space::DarkSpace);
        assert_eq!(space(NONLINEAR), Space::Nonlinear);
        assert_eq!(Space::Nonlinear.engine(), Engine::Gated);
        assert_eq!(Division::from_index(EIGHTH as usize), Division::Eighth);
    }

    #[test]
    fn nan_free_through_every_preset() {
        for preset in &PRESETS {
            let params = ReverbParams::default();
            set_to(&params, preset);
            let mut reverb = Reverb::new(48_000.0);
            reverb.set_block(&params.block_settings(Some(120.0)));
            let s = SampleSettings {
                balance: params.balance.value(),
                low_cut_hz: params.low_cut.value(),
                high_cut_hz: params.high_cut.value(),
                duck: params.duck.value(),
                width: params.width.value(),
                mix: 1.0,
                output_gain: 1.0,
            };
            let mut state = 1u32;
            let mut any = false;
            for i in 0..96_000 {
                let x = if i < 24_000 {
                    state ^= state << 13;
                    state ^= state >> 17;
                    state ^= state << 5;
                    (state >> 8) as f32 / (1u32 << 24) as f32 - 0.5
                } else {
                    0.0
                };
                let mut out = [0.0; 2];
                reverb.process(&s, &[x, x], &mut out);
                for y in out {
                    assert!(y.is_finite(), "{}", preset.name);
                    assert!(y == 0.0 || y.abs() >= f32::MIN_POSITIVE, "{}: denormal {y:e}", preset.name);
                    any |= y != 0.0;
                }
            }
            assert!(any, "{} is silent", preset.name);
        }
    }

    #[test]
    fn presets_name_real_parameters_in_range() {
        let params = ReverbParams::default();
        let map = params.param_map();
        let names: Vec<_> = PRESETS.iter().map(|p| p.name).collect();
        for (i, name) in names.iter().enumerate() {
            assert!(!names[..i].contains(name), "{name} twice");
        }
        for preset in &PRESETS {
            for (i, &(id, plain)) in preset.values.iter().enumerate() {
                assert!(!KEPT.contains(&id), "{}: sets the kept {id}", preset.name);
                assert!(preset.values[..i].iter().all(|(other, _)| *other != id), "{}: {id} twice", preset.name);
                let (_, ptr, _) = map.iter().find(|(i, _, _)| i == id).unwrap_or_else(|| panic!("{}: no parameter {id}", preset.name));
                let back = unsafe { ptr.preview_plain(ptr.preview_normalized(plain)) };
                assert!((back - plain).abs() <= plain.abs() * 1e-3 + 1e-3, "{}: {id} = {plain} comes back as {back}", preset.name);
            }
        }
    }

    #[test]
    fn an_applied_preset_is_recognised_until_a_knob_moves() {
        let params = ReverbParams::default();
        assert!(current(&params).is_none());
        for preset in &PRESETS {
            set_to(&params, preset);
            assert_eq!(current(&params).map(|p| p.name), Some(preset.name));
            // The global controls don't count.
            set_plain(&params.mix, 1.0);
            set_plain(&params.output, -3.0);
            assert_eq!(current(&params).map(|p| p.name), Some(preset.name));
        }
        set_plain(&params.decay, 19.0);
        assert!(current(&params).is_none());
    }
}
