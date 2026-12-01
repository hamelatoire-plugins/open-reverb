//! The reverb modes (ADR 0004). Every mode voices one of three engines: the 16-line network
//! (ADR 0003), the plate's tank (ADR 0010) or the gated cloud (ADR 0011). A voicing sets how
//! long the lines are, where the early reflections fall, how soon and how densely the late
//! reverb builds, how the lines wander, how bright the decay is and, for the lo-fi modes, the
//! bandwidth and bit depth. The size knob scales every length together.

use nice_plug::prelude::Enum;

/// The engine a mode runs on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Engine {
    Network,
    Plate,
    Gated,
}

/// A reverb mode. The order is the order of the menu, group by group. The `#[id]`s are saved
/// by hosts, so never rename them; add new modes beside the old ones.
#[derive(Enum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Space {
    #[id = "room"]
    #[name = "Room"]
    Room,
    #[id = "large_room"]
    #[name = "Large Room"]
    LargeRoom,
    #[id = "dense_room"]
    #[name = "Dense Room"]
    DenseRoom,
    #[id = "bright_room"]
    #[name = "Bright Room"]
    BrightRoom,
    #[id = "dark_room"]
    #[name = "Dark Room"]
    DarkRoom,
    #[id = "smooth_room"]
    #[name = "Smooth Room"]
    SmoothRoom,
    #[id = "ambience"]
    #[name = "Ambience"]
    Ambience,
    #[id = "chamber"]
    #[name = "Chamber"]
    Chamber,
    #[id = "large_chamber"]
    #[name = "Large Chamber"]
    LargeChamber,
    #[id = "dark_chamber"]
    #[name = "Dark Chamber"]
    DarkChamber,
    #[id = "chamber_70s"]
    #[name = "70s Chamber"]
    Chamber70s,
    #[id = "hall"]
    #[name = "Concert Hall"]
    Hall,
    #[id = "bright_hall"]
    #[name = "Bright Hall"]
    BrightHall,
    #[id = "dirty_hall"]
    #[name = "Dirty Hall"]
    DirtyHall,
    #[id = "chaotic_hall"]
    #[name = "Chaotic Hall"]
    ChaoticHall,
    #[id = "digital_80s"]
    #[name = "80s Digital"]
    Digital80s,
    #[id = "cathedral"]
    #[name = "Cathedral"]
    Cathedral,
    #[id = "sanctuary"]
    #[name = "Sanctuary"]
    Sanctuary,
    #[id = "plate"]
    #[name = "Plate"]
    Plate,
    #[id = "smooth_plate"]
    #[name = "Smooth Plate"]
    SmoothPlate,
    #[id = "dirty_plate"]
    #[name = "Dirty Plate"]
    DirtyPlate,
    #[id = "ambient"]
    #[name = "Ambient"]
    Ambient,
    #[id = "random_space"]
    #[name = "Random Space"]
    RandomSpace,
    #[id = "smooth_random"]
    #[name = "Smooth Random"]
    SmoothRandom,
    #[id = "chorus_space"]
    #[name = "Chorus Space"]
    ChorusSpace,
    #[id = "dark_space"]
    #[name = "Dark Space"]
    DarkSpace,
    #[id = "dense_space"]
    #[name = "Dense Space"]
    DenseSpace,
    #[id = "deep_space"]
    #[name = "Deep Space"]
    DeepSpace,
    #[id = "nonlinear"]
    #[name = "Nonlinear"]
    Nonlinear,
}

/// The menu's groups, in order.
pub const GROUPS: [&str; 6] = ["Rooms", "Chambers", "Halls", "Plates", "Spaces", "Special"];

impl Space {
    pub fn all() -> impl Iterator<Item = Space> {
        (0..Space::variants().len()).map(Space::from_index)
    }

    pub fn voicing(self) -> &'static Voicing {
        &VOICINGS[self.to_index()]
    }

    pub fn engine(self) -> Engine {
        self.voicing().engine
    }

    pub fn name(self) -> &'static str {
        Space::variants()[self.to_index()]
    }

    /// The menu group, an index into `GROUPS`.
    pub fn group(self) -> usize {
        self.voicing().group
    }

    pub fn description(self) -> &'static str {
        self.voicing().description
    }
}

/// A mode's character, at a size scale of 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Voicing {
    pub engine: Engine,
    /// An index into `GROUPS`.
    pub group: usize,
    pub description: &'static str,
    /// The shortest and longest of the network's 16 lines, in ms. For the plate, only the
    /// display reads them.
    pub line_ms: (f32, f32),
    /// How many early reflections each side has, at most `MAX_EARLY`.
    pub early_count: usize,
    /// When the first and the last early reflection arrive after the pre-delay, in ms.
    pub early_ms: (f32, f32),
    /// The early reflections' overall level.
    pub early_level: f32,
    /// Scales the diffusers' allpass lengths: longer smears the onset more.
    pub diffuser_scale: f32,
    /// Scales the diffusion knob: below 1 the late reverb starts sparse and builds, above 1 it
    /// is dense from the start.
    pub diffusion_scale: f32,
    /// How much later than the early reflections the late reverb starts, in ms: a slow attack.
    pub late_delay_ms: f32,
    /// Scales the modulation depth.
    pub mod_scale: f32,
    /// 0 is a smooth, regular wander (chorus-like), 1 a random one that drifts the pitch.
    pub mod_random: f32,
    /// Scales the damping knob: below 1 the decay keeps more highs.
    pub damping_scale: f32,
    /// Damping always there, whatever the knob: air absorbing highs in a big space.
    pub damping_floor: f32,
    /// A low-pass on everything going into the reverb, as early converters had; at or above
    /// 20 kHz there's none.
    pub bandwidth_hz: f32,
    /// The wet signal is rounded to this many bits, as early converters did; 0 leaves it.
    pub bits: u32,
}

impl Voicing {
    /// The damping the engine uses for a damping knob of 0 to 1.
    pub fn damping(&self, knob: f32) -> f32 {
        let knob = if knob.is_finite() { knob.clamp(0.0, 1.0) } else { 0.0 };
        (knob * self.damping_scale + self.damping_floor).min(1.0)
    }

    /// The input diffusers' allpass coefficient for a diffusion knob of 0 to 1.
    pub fn diffuser_gain(&self, knob: f32) -> f32 {
        let knob = if knob.is_finite() { knob.clamp(0.0, 1.0) } else { 0.0 };
        (0.75 * knob * self.diffusion_scale).min(0.85)
    }
}

const BASE: Voicing = Voicing {
    engine: Engine::Network,
    group: 0,
    description: "",
    line_ms: (10.0, 38.0),
    early_count: 12,
    early_ms: (3.0, 35.0),
    early_level: 1.0,
    diffuser_scale: 1.0,
    diffusion_scale: 1.0,
    late_delay_ms: 0.0,
    mod_scale: 1.0,
    mod_random: 0.0,
    damping_scale: 1.0,
    damping_floor: 0.0,
    bandwidth_hz: 20_000.0,
    bits: 0,
};

/// One voicing per mode, in the order of `Space`'s variants.
const VOICINGS: [Voicing; 29] = [
    // Rooms.
    Voicing {
        description: "A lively room: close, distinct reflections and a short, natural tail",
        diffuser_scale: 0.6,
        mod_scale: 0.6,
        ..BASE
    },
    Voicing {
        description: "A big shoebox room: sparse at first, quickly dense, with a little air absorption",
        line_ms: (16.0, 60.0),
        early_count: 10,
        early_ms: (5.0, 50.0),
        diffuser_scale: 0.8,
        diffusion_scale: 0.7,
        mod_scale: 0.8,
        damping_floor: 0.15,
        ..BASE
    },
    Voicing {
        description: "Dense early reflections and a bright, tight decay: made for snares",
        line_ms: (12.0, 44.0),
        early_count: 16,
        early_ms: (2.0, 30.0),
        diffuser_scale: 0.7,
        diffusion_scale: 1.2,
        mod_scale: 0.5,
        mod_random: 0.2,
        damping_scale: 0.7,
        ..BASE
    },
    Voicing {
        description: "Shinier than life: a slow attack, extra air and deep, random chorusing",
        line_ms: (18.0, 64.0),
        early_count: 10,
        early_ms: (6.0, 45.0),
        early_level: 0.8,
        diffuser_scale: 1.2,
        diffusion_scale: 1.1,
        late_delay_ms: 15.0,
        mod_scale: 2.0,
        mod_random: 0.8,
        damping_scale: 0.4,
        ..BASE
    },
    Voicing {
        description: "Deliberately lo-fi: nothing above 11 kHz, a grainy 14-bit tail and lush wander",
        line_ms: (14.0, 52.0),
        early_count: 10,
        early_ms: (4.0, 40.0),
        early_level: 0.9,
        diffuser_scale: 0.8,
        diffusion_scale: 0.8,
        mod_scale: 1.5,
        mod_random: 0.7,
        damping_floor: 0.2,
        bandwidth_hz: 11_000.0,
        bits: 14,
        ..BASE
    },
    Voicing {
        description: "An even, dense room with a smooth, steady decay and almost no wander",
        line_ms: (12.0, 46.0),
        early_count: 14,
        early_ms: (2.0, 32.0),
        early_level: 0.9,
        diffusion_scale: 1.3,
        mod_scale: 0.3,
        ..BASE
    },
    Voicing {
        description: "A small space that adds presence more than reverb: mostly early reflections",
        line_ms: (4.0, 16.0),
        early_count: 16,
        early_ms: (1.0, 20.0),
        early_level: 1.2,
        diffuser_scale: 0.5,
        mod_scale: 0.4,
        ..BASE
    },
    // Chambers.
    Voicing {
        group: 1,
        description: "A reverb chamber: a dense room with plenty of early reflections",
        line_ms: (18.0, 60.0),
        early_count: 14,
        early_ms: (5.0, 55.0),
        diffuser_scale: 0.8,
        mod_scale: 0.8,
        ..BASE
    },
    Voicing {
        group: 1,
        description: "Larger than life: a small room's density with a big hall's modes",
        line_ms: (26.0, 90.0),
        early_count: 16,
        early_ms: (2.0, 40.0),
        diffusion_scale: 1.3,
        mod_scale: 0.8,
        mod_random: 0.2,
        ..BASE
    },
    Voicing {
        group: 1,
        description: "A bigger, darker chamber with deeper wander",
        line_ms: (40.0, 130.0),
        early_count: 16,
        early_ms: (3.0, 60.0),
        early_level: 0.9,
        diffuser_scale: 1.2,
        diffusion_scale: 1.3,
        mod_scale: 2.0,
        mod_random: 0.5,
        damping_floor: 0.3,
        bandwidth_hz: 9_000.0,
        ..BASE
    },
    Voicing {
        group: 1,
        description: "An early digital chamber: 10 kHz bandwidth and 12-bit converters",
        line_ms: (20.0, 70.0),
        early_count: 12,
        early_ms: (4.0, 50.0),
        diffuser_scale: 0.9,
        diffusion_scale: 1.1,
        mod_scale: 0.5,
        mod_random: 0.3,
        damping_floor: 0.2,
        bandwidth_hz: 10_000.0,
        bits: 12,
        ..BASE
    },
    // Halls.
    Voicing {
        group: 2,
        description: "A concert hall: later reflections and a long, smooth tail",
        line_ms: (32.0, 120.0),
        early_count: 12,
        early_ms: (10.0, 85.0),
        early_level: 0.9,
        ..BASE
    },
    Voicing {
        group: 2,
        description: "A hall with a slower attack, more sheen and chorusing in the tail",
        line_ms: (30.0, 115.0),
        early_count: 12,
        early_ms: (8.0, 80.0),
        early_level: 0.9,
        late_delay_ms: 10.0,
        mod_scale: 1.2,
        mod_random: 0.5,
        damping_scale: 0.4,
        ..BASE
    },
    Voicing {
        group: 2,
        description: "A hall through cheap converters: 8 kHz bandwidth and a gritty 10-bit tail",
        line_ms: (30.0, 110.0),
        early_count: 10,
        early_ms: (8.0, 70.0),
        early_level: 0.9,
        diffusion_scale: 0.9,
        mod_scale: 1.5,
        mod_random: 0.6,
        bandwidth_hz: 8_000.0,
        bits: 10,
        ..BASE
    },
    Voicing {
        group: 2,
        description: "A hall whose lines wander far and at random: the pitch drifts as it decays",
        line_ms: (32.0, 120.0),
        early_count: 12,
        early_ms: (10.0, 85.0),
        early_level: 0.9,
        mod_scale: 4.0,
        mod_random: 1.0,
        ..BASE
    },
    Voicing {
        group: 2,
        description: "An early digital hall: lush and chorused, band-limited, with a grainy 12-bit tail",
        line_ms: (28.0, 100.0),
        early_count: 10,
        early_ms: (4.0, 60.0),
        early_level: 0.8,
        diffuser_scale: 1.1,
        mod_scale: 2.0,
        mod_random: 0.3,
        bandwidth_hz: 9_000.0,
        bits: 12,
        ..BASE
    },
    Voicing {
        group: 2,
        description: "Stone and height: distant reflections, a slow build and a long, darkening tail",
        line_ms: (70.0, 160.0),
        early_count: 10,
        early_ms: (20.0, 140.0),
        early_level: 0.7,
        diffuser_scale: 1.4,
        diffusion_scale: 1.1,
        late_delay_ms: 30.0,
        mod_random: 0.3,
        damping_floor: 0.25,
        ..BASE
    },
    Voicing {
        group: 2,
        description: "A large, smooth, warm space with a gentle bloom",
        line_ms: (55.0, 150.0),
        early_count: 14,
        early_ms: (10.0, 110.0),
        early_level: 0.8,
        diffuser_scale: 1.3,
        diffusion_scale: 1.2,
        late_delay_ms: 20.0,
        mod_scale: 0.7,
        mod_random: 0.2,
        damping_scale: 0.8,
        ..BASE
    },
    // Plates.
    Voicing {
        engine: Engine::Plate,
        group: 3,
        description: "A plate: its own figure-of-eight tank, no walls, an instant, dense and bright wash",
        line_ms: (9.0, 52.0),
        early_count: 6,
        early_ms: (1.0, 12.0),
        early_level: 0.8,
        diffuser_scale: 1.3,
        mod_scale: 0.8,
        ..BASE
    },
    Voicing {
        engine: Engine::Plate,
        group: 3,
        description: "A plate with the densest onset and the gentlest wander",
        line_ms: (9.0, 52.0),
        early_count: 6,
        early_ms: (1.0, 12.0),
        early_level: 0.7,
        diffuser_scale: 1.4,
        diffusion_scale: 1.3,
        mod_scale: 0.3,
        damping_scale: 0.8,
        ..BASE
    },
    Voicing {
        engine: Engine::Plate,
        group: 3,
        description: "A plate through early converters: 9 kHz bandwidth and a 10-bit tail",
        line_ms: (9.0, 52.0),
        early_count: 6,
        early_ms: (1.0, 12.0),
        early_level: 0.8,
        diffuser_scale: 1.2,
        mod_scale: 1.5,
        bandwidth_hz: 9_000.0,
        bits: 10,
        ..BASE
    },
    // Spaces.
    Voicing {
        group: 4,
        description: "A huge, slowly moving space for pads and washes",
        line_ms: (45.0, 160.0),
        early_count: 16,
        early_ms: (15.0, 140.0),
        early_level: 0.6,
        diffuser_scale: 1.4,
        mod_scale: 1.6,
        ..BASE
    },
    Voicing {
        group: 4,
        description: "Every line wanders at random: the decay shimmers and drifts",
        line_ms: (30.0, 110.0),
        early_count: 12,
        early_ms: (8.0, 80.0),
        early_level: 0.8,
        diffuser_scale: 1.1,
        mod_scale: 2.0,
        mod_random: 1.0,
        ..BASE
    },
    Voicing {
        group: 4,
        description: "Random wander, but dense and even from the first moment",
        line_ms: (30.0, 110.0),
        early_count: 12,
        early_ms: (6.0, 70.0),
        early_level: 0.8,
        diffuser_scale: 1.2,
        diffusion_scale: 1.3,
        mod_scale: 1.5,
        mod_random: 1.0,
        damping_scale: 0.9,
        ..BASE
    },
    Voicing {
        group: 4,
        description: "Deep, regular wander: the tail sounds like a chorus ensemble",
        line_ms: (28.0, 100.0),
        early_count: 10,
        early_ms: (6.0, 70.0),
        early_level: 0.8,
        diffuser_scale: 1.1,
        mod_scale: 3.0,
        ..BASE
    },
    Voicing {
        group: 4,
        description: "A huge dark space with a sparse start, a late onset and deep wander",
        line_ms: (60.0, 160.0),
        early_count: 8,
        early_ms: (20.0, 140.0),
        early_level: 0.6,
        diffuser_scale: 1.4,
        diffusion_scale: 0.7,
        late_delay_ms: 40.0,
        mod_scale: 2.5,
        mod_random: 0.7,
        damping_floor: 0.3,
        bandwidth_hz: 8_000.0,
        ..BASE
    },
    Voicing {
        group: 4,
        description: "A dark, deep space that is dense from the start, with a slow attack",
        line_ms: (50.0, 150.0),
        early_count: 16,
        early_ms: (5.0, 80.0),
        early_level: 0.8,
        diffuser_scale: 1.4,
        diffusion_scale: 1.4,
        late_delay_ms: 25.0,
        mod_scale: 2.0,
        mod_random: 1.0,
        damping_floor: 0.3,
        bandwidth_hz: 10_000.0,
        ..BASE
    },
    Voicing {
        group: 4,
        description: "The biggest: audible echoes at large sizes that slowly melt into a rich decay",
        line_ms: (80.0, 160.0),
        early_count: 6,
        early_ms: (30.0, 150.0),
        early_level: 0.5,
        diffusion_scale: 0.4,
        late_delay_ms: 60.0,
        mod_scale: 2.0,
        mod_random: 1.0,
        damping_floor: 0.2,
        ..BASE
    },
    // Special.
    Voicing {
        engine: Engine::Gated,
        group: 5,
        description: "Gated: a dense burst that holds, then stops dead. The decay knob sets how long",
        early_count: 0,
        diffuser_scale: 1.2,
        diffusion_scale: 1.3,
        mod_scale: 0.0,
        ..BASE
    },
];

pub const MAX_EARLY: usize = 16;
/// The size knob scales every length from a quarter to twice the mode's own.
pub const MIN_SIZE_SCALE: f32 = 0.25;
pub const MAX_SIZE_SCALE: f32 = 2.0;
/// The longest line any mode and size asks for, in ms.
pub const MAX_LINE_MS: f32 = 160.0 * MAX_SIZE_SCALE;
/// The latest early reflection any mode and size asks for, in ms.
pub const MAX_EARLY_MS: f32 = 150.0 * MAX_SIZE_SCALE;
/// The latest late onset any mode and size asks for, in ms.
pub const MAX_LATE_DELAY_MS: f32 = 60.0 * MAX_SIZE_SCALE;
/// The longest diffuser allpass, in ms, at the largest diffuser scale.
pub const MAX_DIFFUSER_MS: f32 = 12.8 * 1.4;
/// The deepest modulation scale any mode has.
pub const MAX_MOD_SCALE: f32 = 4.0;

/// The size knob (0 to 1) as a length scale: a quarter at 0, about 0.7 at the middle, 2 at 1.
pub fn size_scale(size: f32) -> f32 {
    let size = if size.is_finite() { size.clamp(0.0, 1.0) } else { 0.5 };
    MIN_SIZE_SCALE * (MAX_SIZE_SCALE / MIN_SIZE_SCALE).powf(size)
}

/// Where each of the 16 lines sits between the shortest and the longest, shuffled so that
/// neighbouring lines in the Hadamard mix aren't neighbours in length, with a small irregular
/// spread so no two lengths share a simple ratio.
const LINE_SPREAD: [(f32, f32); 16] = [
    (0.0, 1.000),
    (9.0, 1.013),
    (4.0, 0.991),
    (13.0, 1.007),
    (2.0, 1.021),
    (11.0, 0.986),
    (6.0, 1.017),
    (15.0, 0.995),
    (1.0, 0.982),
    (8.0, 1.011),
    (5.0, 1.024),
    (12.0, 0.989),
    (3.0, 1.004),
    (10.0, 0.978),
    (7.0, 1.009),
    (14.0, 1.000),
];

/// The length of line `i` (0 to 15) in ms at a size scale.
pub fn line_ms(voicing: &Voicing, scale: f32, i: usize) -> f32 {
    let (lo, hi) = voicing.line_ms;
    let (rank, spread) = LINE_SPREAD[i % 16];
    lo * (hi / lo).powf(rank / 15.0) * spread * scale
}

/// The diffusers' allpass lengths in ms, left and right, at a diffuser scale of 1.
pub const DIFFUSER_MS: [[f32; 4]; 2] = [[4.77, 3.59, 12.73, 9.30], [4.31, 3.83, 11.83, 8.71]];

/// One early reflection, or one tap of the gated cloud.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EarlyTap {
    /// After the pre-delay, in ms.
    pub time_ms: f32,
    /// Signed: the reflections alternate in polarity, as walls of different materials do.
    pub gain: f32,
}

/// A small fixed pseudo-random sequence in 0 to 1, so the patterns are the same every time.
pub fn jitter(seed: u32, k: usize) -> f32 {
    let mut x = seed.wrapping_mul(747_796_405).wrapping_add((k as u32).wrapping_mul(2_891_336_453).wrapping_add(1));
    x ^= x >> 15;
    x = x.wrapping_mul(2_246_822_519);
    x ^= x >> 13;
    (x >> 8) as f32 / (1u32 << 24) as f32
}

/// The early reflections of one side (0 left, 1 right) at a size scale, first to last. The two
/// sides have different patterns, which is most of the reverb's early width. Their energy adds
/// up to the mode's early level squared, whatever the count.
pub fn early_taps(space: Space, scale: f32, channel: usize, mut emit: impl FnMut(EarlyTap)) {
    let v = space.voicing();
    let n = v.early_count.min(MAX_EARLY);
    if n == 0 {
        return;
    }
    let (first, last) = v.early_ms;
    let seed = 17 + channel as u32 * 101 + space.to_index() as u32 * 7;
    let mut shapes = [0.0f32; MAX_EARLY];
    let mut energy = 0.0;
    for (k, shape) in shapes.iter_mut().enumerate().take(n) {
        // Later reflections are quieter: they've travelled further and hit more walls.
        *shape = (1.0 - 0.7 * k as f32 / n as f32) * (0.75 + 0.5 * jitter(seed + 3, k));
        energy += *shape * *shape;
    }
    let norm = v.early_level / energy.sqrt().max(1e-9);
    for (k, shape) in shapes.iter().enumerate().take(n) {
        // Spread evenly with a jitter of up to most of a slot, so they never line up.
        let position = (k as f32 + 0.15 + 0.7 * jitter(seed, k)) / n as f32;
        let time_ms = (first + (last - first) * position) * scale;
        let sign = if (k + channel) % 3 == 1 { -1.0 } else { 1.0 };
        emit(EarlyTap { time_ms, gain: sign * shape * norm });
    }
}

/// The gated cloud's taps.
pub const GATED_TAPS: usize = 48;
pub const MIN_GATE_MS: f32 = 50.0;
pub const MAX_GATE_MS: f32 = 800.0;

/// How long the gated cloud lasts for a decay knob in seconds: a fifth of it, held to 50 to
/// 800 ms (500 ms at 2.5 s).
pub fn gate_ms(decay_s: f32) -> f32 {
    let decay = if decay_s.is_finite() { decay_s } else { 2.5 };
    (decay * 200.0).clamp(MIN_GATE_MS, MAX_GATE_MS)
}

/// The gated cloud of one side: taps spread evenly over the gate, all about as loud (falling
/// by only 6 dB), with random signs, then nothing. Their energy adds up to 1.
pub fn gated_taps(decay_s: f32, channel: usize, mut emit: impl FnMut(EarlyTap)) {
    let gate = gate_ms(decay_s);
    let seed = 991 + channel as u32 * 31;
    let mut shapes = [0.0f32; GATED_TAPS];
    let mut energy = 0.0;
    for (k, shape) in shapes.iter_mut().enumerate() {
        *shape = (1.0 - 0.5 * k as f32 / GATED_TAPS as f32) * (0.8 + 0.4 * jitter(seed + 5, k));
        energy += *shape * *shape;
    }
    let norm = 1.0 / energy.sqrt();
    for (k, shape) in shapes.iter().enumerate() {
        let position = (k as f32 + 0.1 + 0.8 * jitter(seed, k)) / GATED_TAPS as f32;
        let sign = if jitter(seed + 9, k) < 0.5 { -1.0 } else { 1.0 };
        emit(EarlyTap { time_ms: gate * position, gain: sign * shape * norm });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_mode_has_a_voicing_a_group_and_a_description() {
        assert_eq!(Space::variants().len(), VOICINGS.len());
        let mut last_group = 0;
        for space in Space::all() {
            let v = space.voicing();
            assert!(v.group < GROUPS.len());
            // The menu lists the groups in order.
            assert!(v.group >= last_group, "{space:?}");
            last_group = v.group;
            assert!(!space.description().is_empty(), "{space:?}");
            assert!(v.line_ms.1 * MAX_SIZE_SCALE <= MAX_LINE_MS);
            assert!(v.early_ms.1 * MAX_SIZE_SCALE <= MAX_EARLY_MS);
            assert!(v.late_delay_ms * MAX_SIZE_SCALE <= MAX_LATE_DELAY_MS);
            assert!(v.diffuser_scale * 12.73 <= MAX_DIFFUSER_MS);
            assert!(v.mod_scale <= MAX_MOD_SCALE);
            assert!(v.bits == 0 || (8..=16).contains(&v.bits));
            assert!(v.diffuser_gain(1.0) < 0.9);
            assert!(v.damping(1.0) <= 1.0 && v.damping(0.0) >= 0.0);
        }
        assert_eq!(Space::Hall.name(), "Concert Hall");
    }

    #[test]
    fn size_scale_covers_a_quarter_to_twice() {
        assert!((size_scale(0.0) - MIN_SIZE_SCALE).abs() < 1e-6);
        assert!((size_scale(1.0) - MAX_SIZE_SCALE).abs() < 1e-5);
        assert!((size_scale(0.5) - std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-4);
        assert_eq!(size_scale(f32::NAN), size_scale(0.5));
    }

    #[test]
    fn lines_fit_the_buffer_and_are_all_different() {
        for space in Space::all() {
            let v = space.voicing();
            let mut lengths: Vec<f32> = (0..16).map(|i| line_ms(v, MAX_SIZE_SCALE, i)).collect();
            assert!(lengths.iter().all(|&l| l <= MAX_LINE_MS * 1.03), "{space:?}");
            lengths.sort_by(f32::total_cmp);
            for w in lengths.windows(2) {
                assert!(w[1] > w[0] * 1.01, "{space:?} {w:?}");
            }
        }
    }

    #[test]
    fn early_taps_are_in_order_in_range_and_keep_their_level() {
        for space in Space::all() {
            let v = space.voicing();
            for channel in 0..2 {
                let mut taps = Vec::new();
                early_taps(space, 1.5, channel, |t| taps.push(t));
                assert_eq!(taps.len(), v.early_count);
                for w in taps.windows(2) {
                    assert!(w[1].time_ms > w[0].time_ms, "{space:?}");
                }
                assert!(taps.iter().all(|t| t.time_ms > 0.0 && t.time_ms <= MAX_EARLY_MS), "{space:?}");
                if !taps.is_empty() {
                    let energy: f32 = taps.iter().map(|t| t.gain * t.gain).sum();
                    assert!((energy.sqrt() - v.early_level).abs() < 1e-4, "{space:?}");
                }
            }
            if v.early_count > 0 {
                // The two sides differ.
                let (mut l, mut r) = (Vec::new(), Vec::new());
                early_taps(space, 1.0, 0, |t| l.push(t.time_ms));
                early_taps(space, 1.0, 1, |t| r.push(t.time_ms));
                assert_ne!(l, r);
            }
        }
    }

    #[test]
    fn the_gate_follows_the_decay_knob_and_keeps_its_level() {
        assert_eq!(gate_ms(2.5), 500.0);
        assert_eq!(gate_ms(0.1), MIN_GATE_MS);
        assert_eq!(gate_ms(20.0), MAX_GATE_MS);
        for channel in 0..2 {
            let mut taps = Vec::new();
            gated_taps(2.5, channel, |t| taps.push(t));
            assert_eq!(taps.len(), GATED_TAPS);
            assert!(taps.windows(2).all(|w| w[1].time_ms > w[0].time_ms));
            assert!(taps.last().unwrap().time_ms < 500.0);
            let energy: f32 = taps.iter().map(|t| t.gain * t.gain).sum();
            assert!((energy - 1.0).abs() < 1e-4);
        }
    }
}
