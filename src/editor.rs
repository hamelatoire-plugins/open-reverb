use crate::presets::{current, KEPT, PRESETS};
use crate::reverb::{balance_gains, high_decay_s, mix_gains, MAX_DECAY_S};
use crate::space::{early_taps, gate_ms, gated_taps, line_ms, size_scale, Engine, Space, GROUPS};
use crate::user_presets::{Factory, PresetMenu};
use crate::{ms_to_string, seconds_to_string, OpenReverb, ReverbParams, Shared, FLOOR_DB};
use egui::{self, Align2, Color32, FontId, Pos2, Rect, RichText, Sense, Shape as Path, Stroke, Vec2};
use nice_plug::{context::gui::GuiContext, editor::dpi::LogicalSize, prelude::*};
use nice_plug_egui::{
    create_egui_editor, resizable_window::ResizableWindow, EguiEditor, EguiEditorState,
    EguiNiceSettings, NiceEguiApp, RepaintNotifier,
};
use std::f32::consts::PI;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Instant;

const BACKGROUND: Color32 = Color32::from_rgb(18, 20, 28);
const PANEL: Color32 = Color32::from_rgb(29, 32, 45);
const GRAPH: Color32 = Color32::from_rgb(13, 15, 23);
const GRID: Color32 = Color32::from_rgb(46, 50, 68);
const FAINT: Color32 = Color32::from_rgb(29, 32, 45);
const LABEL: Color32 = Color32::from_rgb(136, 142, 165);
const TEXT: Color32 = Color32::from_gray(220);
const ACCENT: Color32 = Color32::from_rgb(150, 140, 240);
/// The highs' decay, drawn beside the lows'.
const HIGH: Color32 = Color32::from_rgb(240, 180, 110);
const EARLY: Color32 = Color32::from_rgb(110, 210, 220);
const FROZEN: Color32 = Color32::from_rgb(140, 210, 255);
const NEGATIVE: Color32 = Color32::from_rgb(240, 160, 70);
const LEVEL: Color32 = Color32::from_rgb(90, 200, 130);
const HOT: Color32 = Color32::from_rgb(235, 80, 70);
const DIM: Color32 = Color32::from_gray(80);

const WINDOW_SIZE: LogicalSize<f32> = LogicalSize::new(1180.0, 660.0);
const MIN_SIZE: LogicalSize<f32> = LogicalSize::new(1120.0, 620.0);

const METER_MIN: f32 = -60.0;
const METER_MAX: f32 = 6.0;
const FALL_DB_PER_SECOND: f32 = 30.0;
/// How fast the drawn ducking recovers, in units of gain per second.
const DUCK_RISE_PER_SECOND: f32 = 3.0;
/// The decay display's floor.
const GRAPH_FLOOR_DB: f32 = -66.0;

pub type Editor = EguiEditor<ReverbEditor>;

pub fn default_state() -> Arc<EguiEditorState> {
    EguiEditorState::from_size(WINDOW_SIZE, 1.0)
}

pub fn create(editor_state: Arc<EguiEditorState>, params: Arc<ReverbParams>, shared: Arc<Shared>) -> Option<Editor> {
    create_egui_editor(
        editor_state,
        RepaintNotifier::new(),
        EguiNiceSettings::new().with_resize_hint(ResizeHint::resizable().with_min_logical_size(MIN_SIZE)),
        ReverbEditor {
            presets: PresetMenu::new(OpenReverb::NAME, OpenReverb::CLAP_ID, &KEPT, params.user_preset.clone()),
            params,
            shared,
            gui: None,
            meters: Meters::default(),
        },
    )
}

/// The meters as drawn: they jump up to a new peak and fall back slowly, and the ducking jumps
/// down and comes back up slowly.
struct Meters {
    input: [f32; 2],
    output: [f32; 2],
    wet: f32,
    duck: f32,
    last: Option<Instant>,
}

impl Default for Meters {
    fn default() -> Self {
        Self { input: [FLOOR_DB; 2], output: [FLOOR_DB; 2], wet: FLOOR_DB, duck: 1.0, last: None }
    }
}

impl Meters {
    fn update(&mut self, shared: &Shared) {
        let now = Instant::now();
        let seconds = self.last.map_or(0.0, |t| (now - t).as_secs_f32());
        self.last = Some(now);
        let fall = seconds * FALL_DB_PER_SECOND;
        for c in 0..2 {
            self.input[c] = (self.input[c] - fall).max(shared.input_peak[c].swap(FLOOR_DB, Ordering::Relaxed));
            self.output[c] = (self.output[c] - fall).max(shared.output_peak[c].swap(FLOOR_DB, Ordering::Relaxed));
        }
        self.wet = (self.wet - fall).max(shared.wet_peak.swap(FLOOR_DB, Ordering::Relaxed));
        let duck = shared.duck_gain.swap(1.0, Ordering::Relaxed);
        self.duck = (self.duck + seconds * DUCK_RISE_PER_SECOND).min(duck).min(1.0);
    }
}

pub struct ReverbEditor {
    params: Arc<ReverbParams>,
    shared: Arc<Shared>,
    /// Only set while the window is open.
    gui: Option<GuiContext>,
    meters: Meters,
    /// The preset menu, with the user presets (ADR 0018).
    presets: PresetMenu,
}

impl NiceEguiApp for ReverbEditor {
    fn build(
        &mut self,
        ctx: egui::Context,
        gui: GuiContext,
        _frame: &mut nice_plug_egui::Frame,
    ) -> Result<(), nice_plug_egui::baseview::HandlerError> {
        let mut style = (*ctx.global_style()).clone();
        style.visuals = egui::Visuals::dark();
        style.visuals.panel_fill = BACKGROUND;
        style.visuals.selection.bg_fill = ACCENT.gamma_multiply(0.6);
        ctx.set_global_style(style);
        self.gui = Some(gui);
        self.presets.refresh();
        Ok(())
    }

    fn editor_closed(&mut self) {
        self.gui = None;
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut nice_plug_egui::Frame) {
        let Some(gui) = self.gui.as_ref() else {
            return;
        };
        let setter = &gui.param_setter();
        let (params, shared) = (&*self.params, &*self.shared);
        self.meters.update(shared);
        let meters = &self.meters;
        let presets = &mut self.presets;
        ui.ctx().request_repaint();

        ResizableWindow::new("resize")
            .min_size(Vec2::new(MIN_SIZE.width, MIN_SIZE.height))
            .show(ui, |ui| {
                egui::Frame::default().inner_margin(10.0).show(ui, |ui| {
                    top_bar(ui, gui, setter, params, shared, presets);
                    ui.add_space(6.0);

                    let full = ui.available_rect_before_wrap();
                    ui.allocate_rect(full, Sense::hover());
                    let gap = 10.0;
                    let bottom = Rect::from_min_max(Pos2::new(full.left(), full.bottom() - 150.0), full.max);
                    let top = Rect::from_min_max(full.min, Pos2::new(full.right(), bottom.top() - gap));
                    let meters_rect = Rect::from_min_max(Pos2::new(top.right() - 170.0, top.top()), top.max);
                    let decay_rect = Rect::from_min_max(top.min, Pos2::new(meters_rect.left() - gap, top.bottom()));

                    decay_view(ui, decay_rect, params, shared, meters);
                    level_meters(ui, meters_rect, meters, shared, params);
                    let advanced = params.advanced_view.load(Ordering::Relaxed);
                    controls(ui, setter, bottom, params, shared, advanced);
                });
            });
    }
}

fn set<P: Param>(setter: &ParamSetter, param: &P, value: P::Plain) {
    setter.begin_set_parameter(param);
    setter.set_parameter(param, value);
    setter.end_set_parameter(param);
}

/// The host's tempo, if it gives one.
fn host_tempo(shared: &Shared) -> Option<f64> {
    let tempo = shared.tempo.load(Ordering::Relaxed);
    (tempo > 0.0).then_some(tempo as f64)
}

fn top_bar(
    ui: &mut egui::Ui,
    gui: &GuiContext,
    setter: &ParamSetter,
    params: &ReverbParams,
    shared: &Shared,
    presets: &mut PresetMenu,
) {
    ui.horizontal(|ui| {
        ui.label(RichText::new("OPEN REVERB").size(17.0).strong().color(Color32::from_gray(225)));
        ui.add_space(20.0);
        let advanced = params.advanced_view.load(Ordering::Relaxed);
        for (text, value, hover) in [
            ("SIMPLE", false, "The main controls only. The hidden ones keep working as set"),
            ("ADVANCED", true, "Every control: diffusion, early/late, modulation, ducking, width and output too"),
        ] {
            if ui.add_sized([84.0, 22.0], egui::Button::selectable(advanced == value, text)).on_hover_text(hover).clicked() {
                params.advanced_view.store(value, Ordering::Relaxed);
            }
        }
        ui.add_space(20.0);
        ui.label(RichText::new("PRESET").color(LABEL));
        let factory: Vec<Factory> = PRESETS.iter().map(|p| Factory { name: p.name, description: p.description }).collect();
        let selected = current(params).and_then(|c| PRESETS.iter().position(|p| p.name == c.name));
        if let Some(preset) = presets.ui(ui, params, gui, &factory, selected).and_then(|i| PRESETS.get(i)) {
            preset.apply(params, gui);
        }
        ui.add_space(20.0);
        ui.label(RichText::new("MODE").color(LABEL));
        let current = params.algorithm.value();
        let count = Space::variants().len();
        let step = |delta: usize| Space::from_index((current.to_index() + delta) % count);
        if ui.add_sized([24.0, 22.0], egui::Button::new("<")).on_hover_text("The previous mode").clicked() {
            set(setter, &params.algorithm, step(count - 1));
        }
        egui::ComboBox::from_id_salt("mode")
            .width(170.0)
            .height(600.0)
            .selected_text(RichText::new(current.name()).strong())
            .show_ui(ui, |ui| {
                for (g, group) in GROUPS.iter().enumerate() {
                    if g > 0 {
                        ui.separator();
                    }
                    ui.label(RichText::new(group.to_uppercase()).size(10.0).color(LABEL));
                    for space in Space::all().filter(|m| m.group() == g) {
                        if ui.selectable_label(space == current, space.name()).on_hover_text(space.description()).clicked() && space != current {
                            set(setter, &params.algorithm, space);
                        }
                    }
                }
            })
            .response
            .on_hover_text("The reverb mode");
        if ui.add_sized([24.0, 22.0], egui::Button::new(">")).on_hover_text("The next mode").clicked() {
            set(setter, &params.algorithm, step(1));
        }
        ui.add_space(10.0);
        // Leave room for the tempo on the right: a long description is cut short, and shown
        // in full on hover.
        let room = (ui.available_width() - 180.0).max(0.0);
        ui.scope(|ui| {
            ui.set_max_width(room);
            ui.add(egui::Label::new(RichText::new(current.description()).color(LABEL)).truncate());
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let playing = shared.playing.load(Ordering::Relaxed);
            let text = match host_tempo(shared) {
                Some(tempo) => format!("{tempo:.1} BPM"),
                None => "no host tempo (120 BPM)".to_owned(),
            };
            ui.label(RichText::new(text).color(if playing { ACCENT } else { LABEL }));
        });
    });
}

/// A grid step that gives about `lines` lines across `span`.
fn nice_step(span: f32, lines: f32) -> f32 {
    let raw = span / lines;
    let power = 10f32.powf(raw.log10().floor());
    let m = raw / power;
    power * if m < 1.5 { 1.0 } else if m < 3.5 { 2.0 } else if m < 7.5 { 5.0 } else { 10.0 }
}

/// The reverb of one hit, in dB against time: the early reflections as stems after the
/// pre-delay, then the late reverb building up and falling at the decay time, with the highs'
/// faster fall beside it. A marker on the right shows the reverb's level now.
fn decay_view(ui: &mut egui::Ui, rect: Rect, params: &ReverbParams, shared: &Shared, meters: &Meters) {
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 6.0, GRAPH);
    let plot = Rect::from_min_max(rect.min + Vec2::new(40.0, 34.0), rect.max - Vec2::new(34.0, 26.0));
    let block = params.block_settings(host_tempo(shared));
    let voicing = block.space.voicing();
    let gated = voicing.engine == Engine::Gated;
    // The gated mode has no tail to hold.
    let freeze = block.freeze && !gated;
    let decay = block.decay_s.clamp(0.0, MAX_DECAY_S);
    let damping = voicing.damping(block.damping);
    let high_decay = high_decay_s(decay, damping);
    let predelay_s = block.predelay_ms / 1000.0;
    let scale = size_scale(block.size);
    // The late reverb starts building with the shortest line, after the mode's late onset, and
    // peaks around the longest.
    let late_delay_s = voicing.late_delay_ms * scale / 1000.0;
    let onset_s = late_delay_s + line_ms(voicing, scale, 0) / 1000.0;
    let peak_s = late_delay_s + voicing.line_ms.1 * scale / 1000.0 * 1.2;
    let (early_gain, late_gain) = balance_gains(params.balance.value());
    let gate_s = gate_ms(decay) / 1000.0;

    let span = if gated {
        predelay_s + gate_s * 1.3 + 0.05
    } else {
        (predelay_s + peak_s + if freeze { 3.0 } else { decay * 1.15 }).max(0.3)
    };
    let x_of = |s: f32| plot.left() + (s / span).clamp(0.0, 1.0) * plot.width();
    let y_of = |db: f32| plot.top() + (db / GRAPH_FLOOR_DB).clamp(0.0, 1.0) * plot.height();

    // The grid: seconds across, 12 dB steps down.
    let step = nice_step(span, 8.0);
    let mut t = 0.0;
    while t <= span + 1e-6 {
        let x = x_of(t);
        painter.line_segment([Pos2::new(x, plot.top()), Pos2::new(x, plot.bottom())], Stroke::new(1.0, FAINT));
        if t > 0.0 {
            let text = if step < 0.1 { format!("{:.0} ms", t * 1000.0) } else { format!("{t:.1} s") };
            painter.text(Pos2::new(x, plot.bottom() + 4.0), Align2::CENTER_TOP, text, FontId::proportional(10.0), DIM);
        }
        t += step;
    }
    for k in 0..=5 {
        let db = -12 * k;
        let y = y_of(db as f32);
        painter.line_segment([Pos2::new(plot.left(), y), Pos2::new(plot.right(), y)], Stroke::new(1.0, if k == 5 { GRID } else { FAINT }));
        painter.text(Pos2::new(plot.left() - 6.0, y), Align2::RIGHT_CENTER, db.to_string(), FontId::proportional(10.0), DIM);
    }
    painter.text(Pos2::new(plot.left() - 6.0, plot.bottom() + 4.0), Align2::RIGHT_TOP, "dB", FontId::proportional(10.0), DIM);

    // The pre-delay.
    if predelay_s > 0.0 {
        let x = x_of(predelay_s);
        painter.line_segment([Pos2::new(x, plot.top()), Pos2::new(x, plot.bottom())], Stroke::new(1.0, GRID));
    }

    // The late reverb: a fade-in over the network's first passes, then a straight fall in dB.
    // `envelope` is in dB at a time after the pre-delay, for a decay time.
    let late_db = if late_gain > 0.0 { 20.0 * late_gain.log10() - 6.0 } else { f32::NEG_INFINITY };
    let envelope = |t: f32, rt: f32| -> f32 {
        if t < onset_s {
            return f32::NEG_INFINITY;
        }
        let rise = ((t - onset_s) / (peak_s - onset_s).max(1e-3)).min(1.0);
        let fall = if freeze { 0.0 } else { -60.0 * (t - peak_s).max(0.0) / rt.max(1e-3) };
        late_db + 20.0 * (0.05 + 0.95 * rise).log10() + fall
    };
    let points = 160;
    let curve = |rt: f32| -> Vec<Pos2> {
        (0..=points)
            .filter_map(|i| {
                let t = span * i as f32 / points as f32;
                let db = envelope(t - predelay_s, rt);
                (db.is_finite() && db >= GRAPH_FLOOR_DB).then(|| Pos2::new(x_of(t), y_of(db)))
            })
            .collect()
    };
    let lows = if gated { Vec::new() } else { curve(decay) };
    if lows.len() > 1 {
        let color = if freeze { FROZEN } else { ACCENT };
        // Drawn as thin vertical strips: an egui polygon must be convex.
        for w in lows.windows(2) {
            painter.add(Path::convex_polygon(
                vec![w[0], w[1], Pos2::new(w[1].x, plot.bottom()), Pos2::new(w[0].x, plot.bottom())],
                color.gamma_multiply(0.18),
                Stroke::NONE,
            ));
        }
        painter.add(Path::line(lows, Stroke::new(2.0, color)));
    }
    if !freeze && !gated && damping > 0.0 {
        let highs = curve(high_decay);
        if highs.len() > 1 {
            painter.add(Path::line(highs, Stroke::new(1.5, HIGH)));
        }
    }

    // The early reflections, both sides, from the same taps the engine reads.
    if early_gain > 0.0 && !freeze {
        for c in 0..2 {
            early_taps(block.space, scale, c, |tap| {
                let db = 20.0 * (tap.gain.abs() * early_gain).max(1e-6).log10();
                let x = x_of(predelay_s + tap.time_ms / 1000.0) + if c == 0 { -1.0 } else { 1.0 };
                painter.line_segment([Pos2::new(x, y_of(db)), Pos2::new(x, plot.bottom())], Stroke::new(1.5, EARLY.gamma_multiply(if c == 0 { 1.0 } else { 0.6 })));
            });
        }
    }

    // The gated cloud: every tap of both sides, from the same taps the engine reads.
    if gated && late_gain > 0.0 {
        for c in 0..2 {
            gated_taps(decay, c, |tap| {
                let db = 20.0 * (tap.gain.abs() * late_gain).max(1e-6).log10() + 6.0;
                let x = x_of(predelay_s + tap.time_ms / 1000.0);
                painter.line_segment([Pos2::new(x, y_of(db)), Pos2::new(x, plot.bottom())], Stroke::new(1.5, ACCENT.gamma_multiply(if c == 0 { 1.0 } else { 0.6 })));
            });
        }
        let end = x_of(predelay_s + gate_s);
        painter.line_segment([Pos2::new(end, plot.top()), Pos2::new(end, plot.bottom())], Stroke::new(1.0, HIGH));
    }

    // The reverb's level now, on the right edge.
    if meters.wet > GRAPH_FLOOR_DB {
        let y = y_of(meters.wet);
        let x = plot.right() + 6.0;
        painter.add(Path::convex_polygon(vec![Pos2::new(x, y), Pos2::new(x + 8.0, y - 5.0), Pos2::new(x + 8.0, y + 5.0)], TEXT, Stroke::NONE));
    }

    painter.text(rect.left_top() + Vec2::new(12.0, 8.0), Align2::LEFT_TOP, "DECAY", FontId::proportional(12.0), LABEL);
    let summary = if gated {
        format!("GATE {}", ms_to_string(gate_s * 1000.0))
    } else if freeze {
        "FROZEN: the tail holds".to_owned()
    } else {
        let mut s = format!("RT60 {}", seconds_to_string(decay));
        if damping > 0.0 {
            s.push_str(&format!("   highs {}", seconds_to_string(high_decay)));
        }
        s
    };
    painter.text(rect.right_top() + Vec2::new(-12.0, 8.0), Align2::RIGHT_TOP, summary, FontId::proportional(12.0), if freeze { FROZEN } else { TEXT });
    let mut legend = vec![("early", EARLY), ("late", if freeze { FROZEN } else { ACCENT })];
    if !freeze && !gated && damping > 0.0 {
        legend.push(("highs", HIGH));
    }
    let mut x = rect.left() + 70.0;
    for (name, color) in legend {
        painter.circle_filled(Pos2::new(x, rect.top() + 15.0), 4.0, color);
        let r = painter.text(Pos2::new(x + 8.0, rect.top() + 8.0), Align2::LEFT_TOP, name, FontId::proportional(12.0), LABEL);
        x = r.right() + 16.0;
    }
    let predelay_text = format!("pre-delay {}", ms_to_string(block.predelay_ms));
    painter.text(Pos2::new(x + 8.0, rect.top() + 8.0), Align2::LEFT_TOP, predelay_text, FontId::proportional(12.0), DIM);
}

fn level_meters(ui: &mut egui::Ui, rect: Rect, meters: &Meters, shared: &Shared, params: &ReverbParams) {
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 6.0, PANEL);
    let channels = shared.channels.load(Ordering::Relaxed).clamp(1, 2);
    // The mix as a dry/wet bar along the bottom.
    let mix_bar = Rect::from_min_max(Pos2::new(rect.left() + 10.0, rect.bottom() - 18.0), Pos2::new(rect.right() - 10.0, rect.bottom() - 12.0));
    let bars = Rect::from_min_max(rect.min + Vec2::new(8.0, 30.0), Pos2::new(rect.right() - 8.0, mix_bar.top() - 44.0));
    let column = bars.width() / 3.0;
    let y_of = |db: f32| bars.bottom() - ((db - METER_MIN) / (METER_MAX - METER_MIN)).clamp(0.0, 1.0) * bars.height();
    for (index, (title, values)) in [("IN", &meters.input), ("OUT", &meters.output)].into_iter().enumerate() {
        let area = Rect::from_min_size(Pos2::new(bars.left() + column * index as f32, bars.top()), Vec2::new(column, bars.height()));
        let width = (column - 14.0) / channels as f32;
        for (c, &db) in values[..channels].iter().enumerate() {
            let left = area.left() + 5.0 + c as f32 * (width + 3.0);
            let bar = Rect::from_min_max(Pos2::new(left, area.top()), Pos2::new(left + width, area.bottom()));
            painter.rect_filled(bar, 2.0, GRAPH);
            let color = if db > 0.0 { HOT } else if db > -6.0 { Color32::from_rgb(230, 200, 80) } else { LEVEL };
            painter.rect_filled(Rect::from_min_max(Pos2::new(bar.left(), y_of(db)), bar.max), 2.0, color);
        }
        let y0 = y_of(0.0);
        painter.line_segment([Pos2::new(area.left() + 3.0, y0), Pos2::new(area.right() - 3.0, y0)], Stroke::new(1.0, LABEL));
        painter.text(Pos2::new(area.center().x, rect.top() + 10.0), Align2::CENTER_TOP, title, FontId::proportional(12.0), LABEL);
        let peak = values[..channels].iter().copied().fold(FLOOR_DB, f32::max);
        let text = if peak <= METER_MIN { "-∞".to_owned() } else { format!("{peak:.1}") };
        painter.text(Pos2::new(area.center().x, bars.bottom() + 6.0), Align2::CENTER_TOP, text, FontId::proportional(12.0), TEXT);
    }
    // The ducking, hanging down from the top: how far the reverb is pushed down.
    {
        let area = Rect::from_min_size(Pos2::new(bars.left() + column * 2.0, bars.top()), Vec2::new(column, bars.height()));
        let bar = Rect::from_min_max(Pos2::new(area.left() + 8.0, area.top()), Pos2::new(area.right() - 8.0, area.bottom()));
        painter.rect_filled(bar, 2.0, GRAPH);
        let reduction = 1.0 - meters.duck;
        painter.rect_filled(Rect::from_min_max(bar.min, Pos2::new(bar.right(), bar.top() + reduction * bar.height())), 2.0, NEGATIVE);
        painter.text(Pos2::new(area.center().x, rect.top() + 10.0), Align2::CENTER_TOP, "DUCK", FontId::proportional(12.0), LABEL);
        let text = if reduction < 0.005 { "0".to_owned() } else { format!("-{:.0}%", reduction * 100.0) };
        painter.text(Pos2::new(area.center().x, bars.bottom() + 6.0), Align2::CENTER_TOP, text, FontId::proportional(12.0), TEXT);
    }
    let mix = params.mix.value();
    let (dry, wet) = mix_gains(mix);
    painter.text(Pos2::new(mix_bar.left(), mix_bar.top() - 4.0), Align2::LEFT_BOTTOM, format!("DRY {:.0}%", dry * 100.0), FontId::proportional(10.0), LABEL);
    painter.text(Pos2::new(mix_bar.right(), mix_bar.top() - 4.0), Align2::RIGHT_BOTTOM, format!("WET {:.0}%", wet * 100.0), FontId::proportional(10.0), LABEL);
    painter.rect_filled(mix_bar, 2.0, GRAPH);
    painter.rect_filled(Rect::from_min_max(mix_bar.min, Pos2::new(mix_bar.left() + mix * mix_bar.width(), mix_bar.bottom())), 2.0, ACCENT);
}

/// The sections of knobs along the bottom: all five in the advanced view, and in the simple
/// view (ADR 0017) the main controls, with a line under them naming the hidden ones.
fn controls(ui: &mut egui::Ui, setter: &ParamSetter, rect: Rect, params: &ReverbParams, shared: &Shared, advanced: bool) {
    let gap = 10.0;
    // The simple view keeps the same height, so the window and the decay display don't move,
    // and uses the last line for what it hides.
    let (rect, note_rect) = if advanced {
        (rect, None)
    } else {
        let note = Rect::from_min_max(Pos2::new(rect.left(), rect.bottom() - 20.0), rect.max);
        (Rect::from_min_max(rect.min, Pos2::new(rect.right(), note.top() - 6.0)), Some(note))
    };
    let sections: &[(&str, f32)] = if advanced {
        &[("SPACE", 5.0), ("DECAY", 3.0), ("TONE", 2.0), ("MODULATION", 2.0), ("OUTPUT", 4.0)]
    } else {
        &[("SPACE", 3.0), ("DECAY", 3.0), ("TONE", 2.0), ("OUTPUT", 1.0)]
    };
    let cells: f32 = sections.iter().map(|(_, cells)| cells).sum();
    let cell = (rect.width() - (sections.len() - 1) as f32 * gap) / cells;
    let mut left = rect.left();
    let rects: Vec<Rect> = sections
        .iter()
        .map(|&(title, cells)| {
            let r = Rect::from_min_max(Pos2::new(left, rect.top()), Pos2::new(left + cells * cell, rect.bottom()));
            left = r.right() + gap;
            ui.painter().rect_filled(r, 6.0, PANEL);
            ui.painter().text(r.left_top() + Vec2::new(12.0, 8.0), Align2::LEFT_TOP, title, FontId::proportional(12.0), LABEL);
            r
        })
        .collect();
    let (space_rect, decay_rect, tone_rect) = (rects[0], rects[1], rects[2]);
    let out_rect = rects[rects.len() - 1];
    let knob_area = |r: Rect, i: usize| Rect::from_min_size(Pos2::new(r.left() + cell * i as f32, r.top() + 30.0), Vec2::new(cell, 84.0));
    let stereo = shared.channels.load(Ordering::Relaxed) > 1;
    let gated = params.algorithm.value().engine() == Engine::Gated;
    let freeze = params.freeze.value() && !gated;

    // Space: the pre-delay with its MS/SYNC switch, then size, diffusion and early/late.
    let sync = params.predelay_sync.value();
    if sync {
        knob(ui, setter, &params.predelay_note, "PRE-DELAY", "The pre-delay as a note length at the host's tempo", true, 0.0, knob_area(space_rect, 0));
    } else {
        knob(ui, setter, &params.predelay, "PRE-DELAY", "How long before the reverb starts. Type a value like 30 ms", true, 0.0, knob_area(space_rect, 0));
    }
    {
        let w = (cell - 8.0).min(64.0);
        let x = space_rect.left() + cell * 1.5;
        let area = Rect::from_min_max(Pos2::new(x - w / 2.0, space_rect.top() + 34.0), Pos2::new(x + w / 2.0, space_rect.top() + 100.0));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(area));
        child.spacing_mut().item_spacing = Vec2::new(4.0, 8.0);
        if child.add_sized([w, 24.0], egui::Button::selectable(!sync, "MS")).on_hover_text("A free pre-delay in ms").clicked() && sync {
            set(setter, &params.predelay_sync, false);
        }
        if child
            .add_sized([w, 24.0], egui::Button::selectable(sync, "SYNC"))
            .on_hover_text("A pre-delay as a note length at the host's tempo")
            .clicked()
            && !sync
        {
            set(setter, &params.predelay_sync, true);
        }
    }
    knob(ui, setter, &params.size, "SIZE", "How big the space is: scales every reflection and line together", true, 0.0, knob_area(space_rect, 2));
    if advanced {
        knob(ui, setter, &params.diffusion, "DIFFUSION", "How far the input is smeared before the reverb: low keeps the attack, high is smooth", true, 0.0, knob_area(space_rect, 3));
        let middle = params.balance.preview_normalized(0.5);
        knob(ui, setter, &params.balance, "EARLY/LATE", "Early reflections against the late reverb: both at full level at 50%", true, middle, knob_area(space_rect, 4));
    }

    // Decay: the decay time, the damping and the freeze switch.
    let decay_hover = if gated { "How long the gate stays open: a fifth of the decay time, 50 to 800 ms" } else { "RT60: how long the reverb takes to fall by 60 dB" };
    knob(ui, setter, &params.decay, "DECAY", decay_hover, !freeze, 0.0, knob_area(decay_rect, 0));
    knob(ui, setter, &params.damping, "DAMPING", "How much faster the highs die: at 100%, sound at 5 kHz dies 10 times faster. Some modes add air absorption of their own", !freeze && !gated, 0.0, knob_area(decay_rect, 1));
    {
        let area = knob_area(decay_rect, 2);
        let button = Rect::from_center_size(Pos2::new(area.center().x, area.top() + 22.0), Vec2::new((cell - 10.0).min(70.0), 40.0));
        let text = RichText::new("FREEZE").color(if freeze { BACKGROUND } else { TEXT });
        let mut b = egui::Button::new(text).wrap_mode(egui::TextWrapMode::Extend);
        if freeze {
            b = b.fill(FROZEN);
        }
        let hover = if gated { "The gated mode has no tail to hold" } else { "Holds the tail forever and lets no new sound in" };
        if ui.add_enabled_ui(!gated, |ui| ui.put(button, b)).inner.on_hover_text(hover).on_disabled_hover_text(hover).clicked() {
            set(setter, &params.freeze, !params.freeze.value());
        }
        ui.painter().text(Pos2::new(area.center().x, area.top() + 49.0), Align2::CENTER_TOP, if freeze { "ON" } else { "OFF" }, FontId::proportional(12.0), if freeze { FROZEN } else { LABEL });
    }

    knob(ui, setter, &params.low_cut, "LOW CUT", "A high-pass on the reverb: keeps the low end clear", true, 0.0, knob_area(tone_rect, 0));
    knob(ui, setter, &params.high_cut, "HIGH CUT", "A low-pass on the reverb: darker and further away", true, 0.0, knob_area(tone_rect, 1));

    let mix_hover = "Dry against wet: the dry stays full up to 50%, the wet is full from 50%. 0% is the dry signal untouched";
    if !advanced {
        knob(ui, setter, &params.mix, "MIX", mix_hover, true, 0.0, knob_area(out_rect, 0));
        if let Some(note) = note_rect {
            hidden_note(ui, note, params);
        }
        return;
    }

    let mod_rect = rects[3];
    knob(ui, setter, &params.mod_rate, "RATE", "How fast the reverb's lines wander", true, 0.0, knob_area(mod_rect, 0));
    knob(ui, setter, &params.mod_depth, "DEPTH", "How far the lines wander: smooths out metallic ringing, adds a gentle chorus", true, 0.0, knob_area(mod_rect, 1));

    knob(ui, setter, &params.duck, "DUCK", "Pushes the reverb down while you play, and lets it bloom in the gaps", true, 0.0, knob_area(out_rect, 0));
    let unity = params.width.preview_normalized(1.0);
    knob(ui, setter, &params.width, "WIDTH", "The reverb's stereo width. 0% is mono, 200% twice as wide", stereo, unity, knob_area(out_rect, 1));
    knob(ui, setter, &params.mix, "MIX", mix_hover, true, 0.0, knob_area(out_rect, 2));
    let zero = params.output.preview_normalized(0.0);
    knob(ui, setter, &params.output, "OUTPUT", "The level after the mix", true, zero, knob_area(out_rect, 3));
}

/// The simple view's last line: in orange, the controls it hides that are shaping the sound,
/// or else a quiet reminder of what the advanced view has. Clicking it opens the advanced view.
fn hidden_note(ui: &mut egui::Ui, rect: Rect, params: &ReverbParams) {
    let hidden = params.hidden_changes();
    let (text, color, hover) = if hidden.is_empty() {
        (
            "Diffusion, early/late, modulation, ducking, width and output are in Advanced".to_owned(),
            DIM,
            "Click to show every control",
        )
    } else {
        (
            format!("Also set in Advanced: {}", hidden.join(", ")),
            NEGATIVE,
            "These controls are hidden here but still shape the sound. Click to show them",
        )
    };
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink2(Vec2::new(4.0, 0.0))));
    let label = egui::Label::new(RichText::new(text).size(12.0).color(color)).truncate().sense(Sense::click());
    if child.add(label).on_hover_text(hover).clicked() {
        params.advanced_view.store(true, Ordering::Relaxed);
    }
}

/// A knob: drag up or down to change it (shift for fine steps), double-click to reset it. The
/// arc fills from `origin`, a normalized value.
#[allow(clippy::too_many_arguments)]
fn knob<P: Param>(ui: &mut egui::Ui, setter: &ParamSetter, param: &P, label: &str, hover: &str, enabled: bool, origin: f32, area: Rect) {
    let size = 44.0;
    let knob_rect = Rect::from_center_size(Pos2::new(area.center().x, area.top() + size / 2.0), Vec2::splat(size));
    let id = ui.scope_id().with(label);
    let response = ui.interact(knob_rect, id, Sense::click_and_drag()).on_hover_text(hover);

    if response.double_clicked() {
        set(setter, param, param.default_plain_value());
    } else if response.drag_started() {
        setter.begin_set_parameter(param);
        let start = param.unmodulated_normalized_value();
        ui.data_mut(|d| d.insert_temp(id, start));
    } else if response.dragged() {
        // Accumulate the drag separately, since the parameter rounds to its step size.
        let fine = ui.input(|i| i.modifiers.shift);
        let delta = -response.drag_delta().y / if fine { 1000.0 } else { 200.0 };
        let normalized = ui.data_mut(|d| {
            let value = d.get_temp_mut_or(id, param.unmodulated_normalized_value());
            *value = (*value + delta).clamp(0.0, 1.0);
            *value
        });
        setter.set_parameter_normalized(param, normalized);
    }
    if response.drag_stopped() {
        setter.end_set_parameter(param);
    }

    let painter = ui.painter();
    let centre = knob_rect.center();
    let radius = size / 2.0 - 3.0;
    let (start, sweep) = (0.75 * PI, 1.5 * PI);
    let arc = |from: f32, to: f32| -> Vec<Pos2> {
        (0..=32)
            .map(|i| centre + Vec2::angled(start + sweep * (from + (to - from) * i as f32 / 32.0)) * radius)
            .collect()
    };
    let value = param.unmodulated_normalized_value();
    let accent = if !enabled {
        DIM
    } else if value < origin {
        NEGATIVE
    } else {
        ACCENT
    };
    painter.add(Path::line(arc(0.0, 1.0), Stroke::new(4.0, GRID)));
    painter.add(Path::line(arc(origin.min(value), origin.max(value)), Stroke::new(4.0, accent)));
    let hovered = response.hovered() || response.dragged();
    painter.circle_filled(centre, radius - 6.0, Color32::from_gray(if hovered { 70 } else { 55 }));
    let angle = start + sweep * value;
    painter.line_segment(
        [centre + Vec2::angled(angle) * (radius - 14.0), centre + Vec2::angled(angle) * (radius - 7.0)],
        Stroke::new(3.0, if enabled { Color32::WHITE } else { DIM }),
    );
    painter.text(
        Pos2::new(area.center().x, knob_rect.bottom() + 5.0),
        Align2::CENTER_TOP,
        label,
        FontId::proportional(11.0),
        if enabled { Color32::from_gray(225) } else { DIM },
    );
    painter.text(
        Pos2::new(area.center().x, knob_rect.bottom() + 21.0),
        Align2::CENTER_TOP,
        param.to_string(),
        FontId::proportional(12.0),
        if enabled { LABEL } else { DIM },
    );
}
