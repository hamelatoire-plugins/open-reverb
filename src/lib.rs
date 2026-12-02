use nice_plug::prelude::*;
use nice_plug_egui::EguiEditorState;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, RwLock};

mod editor;
pub mod line;
pub mod plate;
pub mod presets;
pub mod reverb;
pub mod space;
pub mod sync;
pub mod user_presets;

use reverb::{
    BlockSettings, Reverb, SampleSettings, HIGH_CUT_OFF_HZ, LOW_CUT_OFF_HZ, MAX_CHANNELS, MAX_DECAY_S, MAX_MOD_HZ,
    MAX_PREDELAY_MS, MIN_DECAY_S, MIN_MOD_HZ,
};
use space::Space;
use sync::{tempo_or_default, Division};

/// The meters' floor, in dB.
pub const FLOOR_DB: f32 = -120.0;

pub fn gain_to_db(gain: f32) -> f32 {
    if gain > 0.0 {
        (20.0 * gain.log10()).max(FLOOR_DB)
    } else {
        FLOOR_DB
    }
}

/// What the audio thread hands to the editor.
pub struct Shared {
    /// The peak of each input and output channel since the editor last read it, in dB. The
    /// editor swaps them back to the floor, so peaks between frames aren't lost.
    pub input_peak: [AtomicF32; MAX_CHANNELS],
    pub output_peak: [AtomicF32; MAX_CHANNELS],
    /// The reverb's own peak (before the mix) since the editor last read it, in dB.
    pub wet_peak: AtomicF32,
    /// The lowest ducking gain since the editor last read it, 1 when not ducked.
    pub duck_gain: AtomicF32,
    pub sample_rate: AtomicF32,
    pub channels: AtomicUsize,
    /// The host's tempo, or 0 when it gives none.
    pub tempo: AtomicF32,
    pub playing: AtomicBool,
}

impl Default for Shared {
    fn default() -> Self {
        Self {
            input_peak: std::array::from_fn(|_| AtomicF32::new(FLOOR_DB)),
            output_peak: std::array::from_fn(|_| AtomicF32::new(FLOOR_DB)),
            wet_peak: AtomicF32::new(FLOOR_DB),
            duck_gain: AtomicF32::new(1.0),
            sample_rate: AtomicF32::new(48_000.0),
            channels: AtomicUsize::new(2),
            tempo: AtomicF32::new(0.0),
            playing: AtomicBool::new(false),
        }
    }
}

fn store_max(atomic: &AtomicF32, value: f32) {
    if value > atomic.load(Ordering::Relaxed) {
        atomic.store(value, Ordering::Relaxed);
    }
}

fn store_min(atomic: &AtomicF32, value: f32) {
    if value < atomic.load(Ordering::Relaxed) {
        atomic.store(value, Ordering::Relaxed);
    }
}

#[derive(Params)]
pub struct ReverbParams {
    /// Whether the editor shows every control or only the main ones (ADR 0017). Saved with
    /// the session but not a parameter: it changes nothing in the sound.
    #[persist = "advanced_view"]
    pub advanced_view: Arc<AtomicBool>,
    /// The user preset last loaded or saved, so the menu still shows it after the editor or
    /// the project is reopened (ADR 0018).
    #[persist = "user-preset"]
    pub user_preset: Arc<RwLock<String>>,
    /// The reverb mode (ADR 0004).
    #[id = "algorithm"]
    pub algorithm: EnumParam<Space>,
    /// Lock the pre-delay to the host's tempo instead of ms.
    #[id = "predelay_sync"]
    pub predelay_sync: BoolParam,
    #[id = "predelay"]
    pub predelay: FloatParam,
    #[id = "predelay_note"]
    pub predelay_note: EnumParam<Division>,
    #[id = "size"]
    pub size: FloatParam,
    /// RT60 in seconds.
    #[id = "decay"]
    pub decay: FloatParam,
    /// How much faster the highs die.
    #[id = "damping"]
    pub damping: FloatParam,
    #[id = "diffusion"]
    pub diffusion: FloatParam,
    /// Early reflections against the late reverb.
    #[id = "balance"]
    pub balance: FloatParam,
    #[id = "mod_rate"]
    pub mod_rate: FloatParam,
    #[id = "mod_depth"]
    pub mod_depth: FloatParam,
    /// The high-pass on the wet signal.
    #[id = "low_cut"]
    pub low_cut: FloatParam,
    /// The low-pass on the wet signal.
    #[id = "high_cut"]
    pub high_cut: FloatParam,
    #[id = "freeze"]
    pub freeze: BoolParam,
    /// How far the input pushes the reverb down.
    #[id = "duck"]
    pub duck: FloatParam,
    #[id = "width"]
    pub width: FloatParam,
    #[id = "mix"]
    pub mix: FloatParam,
    #[id = "output"]
    pub output: FloatParam,
}

pub fn hz_to_string(v: f32) -> String {
    if v >= 1000.0 {
        format!("{:.2} kHz", v / 1000.0)
    } else if v >= 100.0 {
        format!("{v:.0} Hz")
    } else {
        format!("{v:.1} Hz")
    }
}

fn string_to_hz(text: &str, off: f32) -> Option<f32> {
    let t = text.trim().to_lowercase();
    if t == "off" {
        return Some(off);
    }
    if let Some(k) = t.strip_suffix("khz").or_else(|| t.strip_suffix('k')) {
        return k.trim().parse::<f32>().ok().map(|v| v * 1000.0);
    }
    t.trim_end_matches("hz").trim().parse().ok()
}

pub fn ms_to_string(v: f32) -> String {
    if v >= 1000.0 {
        format!("{:.3} s", v / 1000.0)
    } else if v < 10.0 {
        format!("{v:.2} ms")
    } else {
        format!("{v:.1} ms")
    }
}

fn string_to_ms(text: &str) -> Option<f32> {
    let t = text.trim().to_lowercase();
    if let Some(ms) = t.strip_suffix("ms") {
        return ms.trim().parse().ok();
    }
    if let Some(s) = t.strip_suffix('s') {
        return s.trim().parse::<f32>().ok().map(|v| v * 1000.0);
    }
    t.parse().ok()
}

pub fn seconds_to_string(v: f32) -> String {
    if v < 10.0 {
        format!("{v:.2} s")
    } else {
        format!("{v:.1} s")
    }
}

fn string_to_seconds(text: &str) -> Option<f32> {
    let t = text.trim().to_lowercase();
    if let Some(ms) = t.strip_suffix("ms") {
        return ms.trim().parse::<f32>().ok().map(|v| v / 1000.0);
    }
    t.trim_end_matches('s').trim().parse().ok()
}

fn percent(name: &str, default: f32, min: f32, max: f32) -> FloatParam {
    FloatParam::new(name, default, FloatRange::Linear { min, max })
        .with_smoother(SmoothingStyle::Linear(30.0))
        .with_unit("%")
        .with_value_to_string(formatters::v2s_f32_percentage(0))
        .with_string_to_value(formatters::s2v_f32_percentage())
}

impl Default for ReverbParams {
    fn default() -> Self {
        Self {
            advanced_view: Arc::new(AtomicBool::new(false)),
            user_preset: Arc::new(RwLock::new(String::new())),
            algorithm: EnumParam::new("Mode", Space::Hall),
            predelay_sync: BoolParam::new("Pre-delay sync", false),
            predelay: FloatParam::new(
                "Pre-delay",
                20.0,
                FloatRange::Skewed { min: 0.0, max: MAX_PREDELAY_MS, factor: FloatRange::skew_factor(-2.5) },
            )
            .with_value_to_string(Arc::new(ms_to_string))
            .with_string_to_value(Arc::new(string_to_ms)),
            predelay_note: EnumParam::new("Pre-delay note", Division::Sixteenth),
            size: percent("Size", 0.5, 0.0, 1.0),
            decay: FloatParam::new(
                "Decay",
                2.5,
                FloatRange::Skewed { min: MIN_DECAY_S, max: MAX_DECAY_S, factor: FloatRange::skew_factor(-2.0) },
            )
            .with_value_to_string(Arc::new(seconds_to_string))
            .with_string_to_value(Arc::new(string_to_seconds)),
            damping: percent("Damping", 0.4, 0.0, 1.0),
            diffusion: percent("Diffusion", 0.75, 0.0, 1.0),
            balance: percent("Early/late", 0.5, 0.0, 1.0),
            mod_rate: FloatParam::new(
                "Mod rate",
                0.6,
                FloatRange::Skewed { min: MIN_MOD_HZ, max: MAX_MOD_HZ, factor: FloatRange::skew_factor(-1.5) },
            )
            .with_value_to_string(Arc::new(|v| format!("{v:.2} Hz")))
            .with_string_to_value(Arc::new(|t| t.trim().to_lowercase().trim_end_matches("hz").trim().parse().ok())),
            mod_depth: percent("Mod depth", 0.3, 0.0, 1.0),
            low_cut: FloatParam::new(
                "Low cut",
                100.0,
                FloatRange::Skewed { min: LOW_CUT_OFF_HZ, max: 1_000.0, factor: FloatRange::skew_factor(-1.5) },
            )
            .with_smoother(SmoothingStyle::Logarithmic(30.0))
            .with_value_to_string(Arc::new(|v| if v <= LOW_CUT_OFF_HZ + 0.01 { "Off".to_owned() } else { hz_to_string(v) }))
            .with_string_to_value(Arc::new(|t| string_to_hz(t, LOW_CUT_OFF_HZ))),
            high_cut: FloatParam::new(
                "High cut",
                12_000.0,
                FloatRange::Skewed { min: 1_000.0, max: HIGH_CUT_OFF_HZ, factor: FloatRange::skew_factor(-1.0) },
            )
            .with_smoother(SmoothingStyle::Logarithmic(30.0))
            .with_value_to_string(Arc::new(|v| if v >= HIGH_CUT_OFF_HZ - 0.5 { "Off".to_owned() } else { hz_to_string(v) }))
            .with_string_to_value(Arc::new(|t| string_to_hz(t, HIGH_CUT_OFF_HZ))),
            freeze: BoolParam::new("Freeze", false),
            duck: percent("Duck", 0.0, 0.0, 1.0),
            width: percent("Width", 1.0, 0.0, 2.0),
            mix: percent("Mix", 0.3, 0.0, 1.0),
            output: FloatParam::new("Output", 0.0, FloatRange::Linear { min: -24.0, max: 12.0 })
                .with_smoother(SmoothingStyle::Linear(30.0))
                .with_step_size(0.1)
                .with_unit(" dB"),
        }
    }
}

/// A note's length in ms at the host's tempo, held to the pre-delay's range.
pub fn synced_ms(division: Division, tempo: Option<f64>) -> f32 {
    (division.ms(tempo_or_default(tempo)) as f32).clamp(0.0, MAX_PREDELAY_MS)
}

impl ReverbParams {
    /// The names of the controls only the advanced view shows that are away from their
    /// defaults, so the simple view can say that something it hides is shaping the sound.
    pub fn hidden_changes(&self) -> Vec<&'static str> {
        fn changed<P: Param>(param: &P) -> bool {
            param.unmodulated_normalized_value() != param.default_normalized_value()
        }
        [
            ("Diffusion", changed(&self.diffusion)),
            ("Early/late", changed(&self.balance)),
            ("Modulation", changed(&self.mod_rate) || changed(&self.mod_depth)),
            ("Duck", changed(&self.duck)),
            ("Width", changed(&self.width)),
            ("Output", changed(&self.output)),
        ]
        .into_iter()
        .filter_map(|(name, changed)| changed.then_some(name))
        .collect()
    }

    /// The pre-delay in ms at the host's tempo (ADR 0006).
    pub fn predelay_ms(&self, tempo: Option<f64>) -> f32 {
        if self.predelay_sync.value() {
            synced_ms(self.predelay_note.value(), tempo)
        } else {
            self.predelay.value()
        }
    }

    pub fn block_settings(&self, tempo: Option<f64>) -> BlockSettings {
        BlockSettings {
            space: self.algorithm.value(),
            size: self.size.value(),
            predelay_ms: self.predelay_ms(tempo),
            decay_s: self.decay.value(),
            damping: self.damping.value(),
            diffusion: self.diffusion.value(),
            mod_hz: self.mod_rate.value(),
            mod_depth: self.mod_depth.value(),
            freeze: self.freeze.value(),
        }
    }

    /// The smoothed settings for the next sample, advancing every smoother by one.
    fn next_sample_settings(&self) -> SampleSettings {
        SampleSettings {
            balance: self.balance.smoothed.next(),
            low_cut_hz: self.low_cut.smoothed.next(),
            high_cut_hz: self.high_cut.smoothed.next(),
            duck: self.duck.smoothed.next(),
            width: self.width.smoothed.next(),
            mix: self.mix.smoothed.next(),
            output_gain: util::db_to_gain(self.output.smoothed.next()),
        }
    }
}

pub struct OpenReverb {
    params: Arc<ReverbParams>,
    editor_state: Arc<EguiEditorState>,
    shared: Arc<Shared>,
    /// Created in `activate()`, once the sample rate is known.
    engine: Option<Reverb>,
}

impl Default for OpenReverb {
    fn default() -> Self {
        Self {
            params: Arc::new(ReverbParams::default()),
            editor_state: editor::default_state(),
            shared: Arc::new(Shared::default()),
            engine: None,
        }
    }
}

const fn layout(channels: u32) -> AudioIOLayout {
    AudioIOLayout {
        main_input_channels: NonZeroU32::new(channels),
        main_output_channels: NonZeroU32::new(channels),
        names: PortNames { layout: None, main_input: Some("Input"), main_output: Some("Output"), aux_inputs: &[], aux_outputs: &[] },
        ..AudioIOLayout::const_default()
    }
}

impl Plugin for OpenReverb {
    const NAME: &'static str = "Open Reverb";
    const VENDOR: &'static str = "hamelatoire";
    const URL: &'static str = "";
    const EMAIL: &'static str = "";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[layout(2), layout(1)];

    const SAMPLE_ACCURATE_AUTOMATION: bool = false;

    type Editor = editor::Editor;
    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Self::Editor> {
        editor::create(self.editor_state.clone(), self.params.clone(), self.shared.clone())
    }

    fn activate(
        &mut self,
        audio_io_layout: &AudioIOLayout,
        buffer_config: &BufferConfig,
        context: &mut impl ActivateContext<Self>,
    ) -> bool {
        // The dry signal is never delayed, so there's no latency to report (ADR 0006).
        context.set_latency_samples(0);
        // The lines are allocated here, never in `process`.
        self.engine = Some(Reverb::new(buffer_config.sample_rate));
        self.shared.sample_rate.store(buffer_config.sample_rate, Ordering::Relaxed);
        let channels = audio_io_layout.main_output_channels.map_or(2, |c| c.get() as usize);
        self.shared.channels.store(channels.min(MAX_CHANNELS), Ordering::Relaxed);
        true
    }

    fn reset(&mut self) {
        if let Some(engine) = self.engine.as_mut() {
            engine.reset();
        }
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        let Some(engine) = self.engine.as_mut() else {
            return ProcessStatus::Normal;
        };
        let params = &*self.params;
        let shared = &*self.shared;

        let transport = context.transport();
        shared.tempo.store(transport.tempo.unwrap_or(0.0) as f32, Ordering::Relaxed);
        shared.playing.store(transport.playing, Ordering::Relaxed);
        engine.set_block(&params.block_settings(transport.tempo));

        let mut input = [0.0; MAX_CHANNELS];
        let mut output = [0.0; MAX_CHANNELS];
        let mut in_peak = [0.0f32; MAX_CHANNELS];
        let mut out_peak = [0.0f32; MAX_CHANNELS];
        let mut wet_peak = 0.0f32;
        let mut duck = 1.0f32;
        for mut samples in buffer.iter_samples() {
            let settings = params.next_sample_settings();
            let channels = samples.len().min(MAX_CHANNELS);
            for c in 0..channels {
                input[c] = samples.get_mut(c).copied().unwrap_or(0.0);
                in_peak[c] = in_peak[c].max(input[c].abs());
            }
            let frame = engine.process(&settings, &input[..channels], &mut output[..channels]);
            duck = duck.min(frame.duck_gain);
            wet_peak = wet_peak.max(frame.wet_level);
            for c in 0..channels {
                if let Some(sample) = samples.get_mut(c) {
                    *sample = output[c];
                }
                out_peak[c] = out_peak[c].max(output[c].abs());
            }
        }

        for c in 0..MAX_CHANNELS {
            store_max(&shared.input_peak[c], gain_to_db(in_peak[c]));
            store_max(&shared.output_peak[c], gain_to_db(out_peak[c]));
        }
        store_max(&shared.wet_peak, gain_to_db(wet_peak));
        store_min(&shared.duck_gain, duck);
        // A reverb tail goes on after the input stops, so never report silence.
        ProcessStatus::KeepAlive
    }
}

impl ClapPlugin for OpenReverb {
    const CLAP_ID: &'static str = "com.hamelatoire.reverb";
    const CLAP_DESCRIPTION: Option<&'static str> =
        Some("An algorithmic stereo reverb: rooms, chambers, halls, plates, spaces and a gated mode, with freeze and ducking");
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[
        ClapFeature::AudioEffect,
        ClapFeature::Reverb,
        ClapFeature::Mono,
        ClapFeature::Stereo,
    ];
}

impl Vst3Plugin for OpenReverb {
    const VST3_CLASS_ID: [u8; 16] = *b"HamelatoireRvrb_";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = &[Vst3SubCategory::Fx, Vst3SubCategory::Reverb];
}

nice_export_clap!(OpenReverb);
nice_export_vst3!(OpenReverb);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_round_trips() {
        assert_eq!(hz_to_string(800.0), "800 Hz");
        assert_eq!(string_to_hz("off", LOW_CUT_OFF_HZ), Some(LOW_CUT_OFF_HZ));
        assert_eq!(string_to_hz("2k", 0.0), Some(2000.0));
        assert_eq!(ms_to_string(20.0), "20.0 ms");
        assert_eq!(string_to_ms("1.5 s"), Some(1500.0));
        assert_eq!(seconds_to_string(2.5), "2.50 s");
        assert_eq!(string_to_seconds("2.5 s"), Some(2.5));
        assert_eq!(string_to_seconds("800 ms"), Some(0.8));
        assert_eq!(string_to_seconds("12"), Some(12.0));
    }

    #[test]
    fn defaults() {
        let params = ReverbParams::default();
        assert_eq!(params.predelay_ms(None), 20.0);
        let block = params.block_settings(None);
        assert_eq!(block.space, Space::Hall);
        assert_eq!(block.decay_s, 2.5);
        assert!(!block.freeze);
        assert_eq!(params.output.value(), 0.0);
    }

    #[test]
    fn synced_predelay_follows_the_tempo_and_is_held_in_range() {
        // A sixteenth at 120 BPM is 125 ms; at 100 BPM, 150 ms.
        assert_eq!(synced_ms(Division::Sixteenth, None), 125.0);
        assert_eq!(synced_ms(Division::Sixteenth, Some(100.0)), 150.0);
        // A bar at 60 BPM is 4 s, longer than the pre-delay line.
        assert_eq!(synced_ms(Division::Bar1, Some(60.0)), MAX_PREDELAY_MS);
    }

    /// Sets a parameter the way a host does.
    fn set_plain<P: Param>(param: &P, value: P::Plain) {
        // SAFETY: the parameter outlives the call, and nothing else reads it meanwhile.
        unsafe { param.as_ptr()._internal_set_normalized_value(param.preview_normalized(value)) };
    }

    #[test]
    fn simple_view_flags_hidden_controls_that_shape_the_sound() {
        let params = ReverbParams::default();
        assert!(params.hidden_changes().is_empty());
        set_plain(&params.mod_rate, 2.0);
        set_plain(&params.duck, 0.5);
        assert_eq!(params.hidden_changes(), ["Modulation", "Duck"]);
        // Controls the simple view shows don't count.
        set_plain(&params.decay, 8.0);
        set_plain(&params.mix, 0.8);
        set_plain(&params.high_cut, 5_000.0);
        assert_eq!(params.hidden_changes().len(), 2);
    }

    #[test]
    fn the_view_is_saved_with_the_session() {
        let params = ReverbParams::default();
        params.advanced_view.store(true, Ordering::Relaxed);
        let saved = params.serialize_fields();
        let loaded = ReverbParams::default();
        assert!(!loaded.advanced_view.load(Ordering::Relaxed));
        loaded.deserialize_fields(&saved);
        assert!(loaded.advanced_view.load(Ordering::Relaxed));
    }

    #[test]
    fn unity_output_gain_is_exact() {
        // Mix 0 is only bit-transparent if 0 dB is exactly 1.
        assert_eq!(util::db_to_gain(0.0), 1.0);
    }
}
