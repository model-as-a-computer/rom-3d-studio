//! ROM-3D Studio v3 Real Physics-Driven Multi-Perspective GPU Vector Canvas.
//! Supports:
//! - True optical 2D camera zoom (`0.5×..20×`), cursor-centered zoom, drag pan, box-zoom marquee, Fit (`F`),
//!   and 2D spatial measurement ruler (`M`) with calibrated dynamic mm rulers.
//! - Smooth 8×8 solved heatmap grids on 3D/2.5D tiers with full 360° orbit and back-to-front painter sorting.
//! - Interactive internal splitters on Explore & Verify + per-sub-pane Maximize/Restore (`⤢` / double-click).
//! - Auto-ranging custom-axis Pareto trade-space plot.
//! - Interactive A/B oscilloscope waveform cursors (`Δt`/`ΔV`/`dV/dt`) on SPICE3 transient.
//! - All 10 Tier-2 artifacts clickable to launch inline file inspection.

use crate::i18n::{gate_name_tr, pareto_axis_label, pareto_axis_short, tr};
use crate::model::{
    CadTool, DocTab, DockMode, FieldOverlay, PaneId, StudioState, ViewMode, ViewportLayout,
};
use crate::theme::CanvasPalette;
use makepad_widgets::*;
use rom_studio::physics::{
    detect_native_eda_engines, sample_timecursor, DesignParams, ParetoAxisMetric, ScopeFilter,
    ScopeSignalGroup, ScopeSignalKind, TsvTopology, UepPlacement,
};
use rom_studio::workspace::{UiLang, UiTheme};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InternalSplitKind {
    ExploreX,
    ExploreY,
    VerifyX,
    VerifyY,
    ScopeX,
    Split2UpX,
    Split2UpY,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum EdaCanvasAction {
    #[default]
    None,
    SelectParetoDesign(DesignParams, String),
    SelectDieZ(usize),
    ProbeCell { x: usize, y: usize, block: Option<String> },
    OrbitChanged(f64, f64),
    Camera2DChanged { zoom: f64, pan_x: f64, pan_y: f64 },
    ZoomChanged(f64),
    RulerUpdated(Option<((f64, f64), (f64, f64))>),
    UpdateInternalSplit { kind: InternalSplitKind, frac: f64 },
    ResetInternalSplit(InternalSplitKind),
    ToggleMaximize(PaneId),
    SpiceCursorsChanged(f64, f64),
    InspectArtifact(usize),
    ScopeCursorsChanged(f64, f64),
    ScopeWindowChanged(f64, f64),
    ScopeSelectChannel(usize),
    ScopeToggleGroup(usize),
    ScopeResizeSigPane(f64),
    ScopeScrollY(f64),
}

script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*
    use mod.draw.*

    mod.widgets.EdaCanvasBase = #(EdaCanvas::register_widget(vm))

    mod.widgets.EdaCanvas = set_type_default() do mod.widgets.EdaCanvasBase{
        width: Fill height: Fill
        draw_bg +: {
            light_on: instance(0.0)
            pixel: fn() { return mix(#x090C11, #xECF1F7, self.light_on) }
        }
        draw_vec: DrawVector{}
        draw_hud: DrawVector{}
        draw_txt: DrawText{
            text_style: mod.widgets.eda.FONT_MONO{font_size: 9.0}
            color: #xDCE6F5
        }
        draw_bold: DrawText{
            text_style: mod.widgets.eda.FONT_BOLD{font_size: 10.0}
            color: #xEDF3FC
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum DragMode {
    #[default]
    None,
    Orbit,
    Pan2D,
    BoxZoom,
    Ruler,
    Split(InternalSplitKind),
    SpiceCursorA,
    SpiceCursorB,
    ScopeCursorA,
    ScopeCursorB,
    ScopePan,
    ScopeMinimap,
}

#[derive(Script, ScriptHook, Widget)]
pub struct EdaCanvas {
    #[uid]
    uid: WidgetUid,
    #[walk]
    walk: Walk,
    #[layout]
    layout: Layout,
    #[redraw]
    #[live]
    draw_bg: DrawQuad,
    #[redraw]
    #[live]
    draw_vec: DrawVector,
    #[redraw]
    #[live]
    draw_hud: DrawVector,
    #[redraw]
    #[live]
    draw_txt: DrawText,
    #[redraw]
    #[live]
    draw_bold: DrawText,
    #[live(false)]
    scope_only: bool,
    #[rust]
    area: Area,
    #[rust]
    last_rect: Rect,
    #[rust]
    state: Option<StudioState>,
    #[rust]
    pareto_hits: Vec<(DVec2, usize)>,
    #[rust]
    die_2d_rect: Rect,
    #[rust]
    die_2d_vp: Rect,
    #[rust]
    die_2d_fit_sz: f64,
    #[rust]
    cad_3d_rect: Rect,
    #[rust]
    base_block_rects: Vec<(String, Rect)>,
    #[rust]
    spice_plot_rect: Rect,
    #[rust]
    max_btn_rects: Vec<(PaneId, Rect)>,
    #[rust]
    hdr_rects: Vec<(PaneId, Rect)>,
    #[rust]
    split_rects: Vec<(InternalSplitKind, Rect, Rect)>, // (kind, hit_rect, parent_rect)
    #[rust]
    manifest_row_rects: Vec<(usize, Rect)>,
    #[rust]
    die_z_btn_rects: Vec<(usize, Rect)>,
    #[rust]
    signoff_code_rect: Rect,
    #[rust]
    signoff_scroll_line: usize,
    #[rust]
    signoff_max_scroll_line: usize,
    #[rust]
    last_signoff_idx: usize,
    #[rust]
    drag_mode: DragMode,
    #[rust]
    drag_start: DVec2,
    #[rust]
    drag_cur: DVec2,
    #[rust]
    drag_yaw0: f64,
    #[rust]
    drag_pitch0: f64,
    #[rust]
    drag_pan0: (f64, f64),
    #[rust]
    hovered_pareto: Option<usize>,
    #[rust]
    space_held: bool,
    #[rust]
    spice_x_zoom: f64,
    #[rust]
    spice_x_center: f64,
    #[rust]
    scope_wave_rect: Rect,
    #[rust]
    scope_sig_rect: Rect,
    #[rust]
    scope_minimap_rect: Rect,
    #[rust]
    scope_max_scroll_y: f64,
    #[rust]
    scope_row_rects: Vec<(usize, Rect)>,
    #[rust]
    scope_grp_rects: Vec<(usize, Rect)>,
    #[rust]
    scope_pan_t0: (f64, f64),
    #[rust]
    vec_y_offset: f64,
    #[rust]
    cur_theme: UiTheme,
    #[rust]
    cur_lang: UiLang,
    #[rust]
    texts: Vec<(f64, f64, Vec4, bool, String)>,
}

#[inline]
fn text_px_w(s: &str, ascii_w: f64) -> f64 {
    s.chars()
        .map(|c| if c >= '\u{2E80}' { ascii_w * 1.72 } else { ascii_w })
        .sum()
}

/// Calibrates oscilloscope trace colors so bright dark-mode neons become deep, crisp
/// high-contrast engineering inks on white Daylight Light Mode canvases.
#[inline]
fn scope_trace_color(raw: [f32; 4], is_light: bool) -> Vec4 {
    if !is_light {
        return vec4(raw[0], raw[1], raw[2], raw[3]);
    }
    // Preserve hue while deepening luminance for ≥5.5:1 contrast on #FFFFFF!
    let r = raw[0];
    let g = raw[1];
    let b = raw[2];
    let lum = 0.299 * r + 0.587 * g + 0.114 * b;
    if lum > 0.42 {
        let scale = (0.40 / lum).clamp(0.45, 0.80);
        // Slightly boost dominant channel saturation so colors stay distinct
        let mx = r.max(g).max(b);
        let boost = |c: f32| if (c - mx).abs() < 0.08 { (c * (scale + 0.16)).min(0.84) } else { c * scale * 0.78 };
        vec4(boost(r), boost(g), boost(b), raw[3])
    } else {
        vec4(r, g, b, raw[3])
    }
}

fn scope_group_label(grp: ScopeSignalGroup, lang: UiLang) -> &'static str {
    match grp {
        ScopeSignalGroup::Control => tr(lang, "RTL CONTROL", "RTL 控制信号"),
        ScopeSignalGroup::RtlBus => tr(lang, "RTL BUSES", "RTL 总线"),
        ScopeSignalGroup::AnalogScope => tr(lang, "ANALOG AMS", "模拟混合信号"),
    }
}

fn cad_tool_label(tool: CadTool, lang: UiLang) -> &'static str {
    match tool {
        CadTool::Probe => tr(lang, "Probe", "探针"),
        CadTool::Pan => tr(lang, "Pan", "平移"),
        CadTool::BoxZoom => tr(lang, "Box-Zoom", "框选缩放"),
        CadTool::MeasureRuler => tr(lang, "Ruler", "标尺"),
    }
}

#[inline]
fn safe_clamp(v: f64, lo: f64, hi: f64) -> f64 {
    let lo = if lo.is_finite() { lo } else { 0.0 };
    let hi = if hi.is_finite() { hi.max(lo) } else { lo };
    if !v.is_finite() {
        return lo;
    }
    v.clamp(lo, hi)
}

/// Perceptual scientific colormap (Inferno/Thermal ramp).
fn sci_color(u: f64, alpha: f32) -> Vec4 {
    let t = u.clamp(0.0, 1.0) as f32;
    if t < 0.35 {
        let k = t / 0.35;
        vec4(0.08 + k * 0.10, 0.14 + k * 0.24, 0.32 + k * 0.24, alpha)
    } else if t < 0.72 {
        let k = (t - 0.35) / 0.37;
        vec4(0.18 + k * 0.68, 0.38 + k * 0.22, 0.56 - k * 0.42, alpha)
    } else {
        let k = (t - 0.72) / 0.28;
        vec4(0.86 + k * 0.13, 0.60 - k * 0.36, 0.14 - k * 0.08, alpha)
    }
}

/// Viridis-teal ramp for PDN IR-drop / BER.
fn ir_color(u: f64, alpha: f32) -> Vec4 {
    let t = u.clamp(0.0, 1.0) as f32;
    if t < 0.5 {
        let k = t / 0.5;
        vec4(0.07 + k * 0.10, 0.20 + k * 0.45, 0.34 + k * 0.32, alpha)
    } else {
        let k = (t - 0.5) / 0.5;
        vec4(0.17 + k * 0.79, 0.65 - k * 0.20, 0.66 - k * 0.52, alpha)
    }
}

fn sample_overlay_norm(st: &StudioState, x: usize, y: usize, z: usize) -> (f64, f64) {
    let n = st.sol.thermal.grid_n;
    let xc = x.min(n - 1);
    let yc = y.min(n - 1);
    let zc = z.min(st.sol.thermal.num_z - 1);
    let idx = yc * n + xc;
    match st.overlay {
        FieldOverlay::Thermal => {
            let v = st.sol.thermal.temp_c[zc][idx];
            let lo = st.sol.thermal.t_sink_c;
            let hi = (st.sol.thermal.t_peak_c + 0.5).max(lo + 4.0);
            (v, ((v - lo) / (hi - lo)).clamp(0.0, 1.0))
        }
        FieldOverlay::IrDrop => {
            let v = st.sol.circuit.pdn.ir_drop_mv[zc][idx];
            let hi = st.sol.circuit.pdn.peak_ir_mv.max(20.0);
            (v, (v / hi).clamp(0.0, 1.0))
        }
        FieldOverlay::BerUep => {
            let b = st
                .sol
                .circuit
                .raw_ber_grid_layers
                .get(zc)
                .and_then(|g| g.get(idx))
                .copied()
                .unwrap_or_else(|| st.sol.circuit.raw_ber_grid[idx]);
            let lb = b.max(1e-8).log10();
            (b, ((lb + 6.4) / 2.2).clamp(0.0, 1.0))
        }
        FieldOverlay::Warpage => {
            let nx = (xc as f64 + 0.5) / n as f64 - 0.5;
            let ny = (yc as f64 + 0.5) / n as f64 - 0.5;
            let r2 = ((nx * nx + ny * ny) * 2.0).clamp(0.0, 1.0);
            let w = st.sol.warpage.bow_um * r2;
            (w, (w / st.params.constraints.max_bow_um.max(10.0)).clamp(0.0, 1.0))
        }
    }
}

fn overlay_color(overlay: FieldOverlay, u: f64, alpha: f32) -> Vec4 {
    match overlay {
        FieldOverlay::Thermal | FieldOverlay::Warpage => sci_color(u, alpha),
        FieldOverlay::IrDrop | FieldOverlay::BerUep => ir_color(u, alpha),
    }
}

fn interp_waveform(wf: &[(f64, f64)], t_ns: f64) -> f64 {
    if wf.is_empty() {
        return 0.0;
    }
    if t_ns <= wf[0].0 {
        return wf[0].1;
    }
    for w in wf.windows(2) {
        let (t0, v0) = w[0];
        let (t1, v1) = w[1];
        if t_ns >= t0 && t_ns <= t1 && (t1 - t0).abs() > 1e-9 {
            let u = (t_ns - t0) / (t1 - t0);
            return v0 + u * (v1 - v0);
        }
    }
    wf.last().map(|x| x.1).unwrap_or(0.0)
}

fn format_axis_tick(metric: ParetoAxisMetric, v: f64) -> String {
    match metric {
        ParetoAxisMetric::BomRmb => {
            if v >= 1000.0 {
                format!("¥{:.1}K", v / 1000.0)
            } else {
                format!("¥{:.0}", v)
            }
        }
        ParetoAxisMetric::SkydiveTps | ParetoAxisMetric::DecodeTps | ParetoAxisMetric::TtftMs => {
            format!("{:.0}", v)
        }
        ParetoAxisMetric::HotspotDtC | ParetoAxisMetric::PdnIrMv | ParetoAxisMetric::BowUm => {
            format!("{:.1}", v)
        }
        ParetoAxisMetric::RomCapGb => format!("{:.0}G", v),
        ParetoAxisMetric::PowerBurstW => format!("{:.0}W", v),
    }
}

impl EdaCanvas {
    #[inline]
    fn pal(&self) -> CanvasPalette {
        CanvasPalette::for_theme(self.cur_theme)
    }

    pub fn sync_state(&mut self, cx: &mut Cx, state: &StudioState) {
        if self.cur_theme != state.layout.theme || self.state.is_none() {
            self.cur_theme = state.layout.theme;
            let lt = state.layout.theme.light_f();
            script_apply_eval!(cx, self.draw_bg, { light_on: #(lt) });
        }
        self.cur_lang = state.layout.lang;
        self.state = Some(state.clone());
        self.area.redraw(cx);
    }

    pub fn collect_rects(&self, out: &mut BTreeMap<String, crate::ux_probe::ControlSnapshot>) {
        let dy = self.vec_y_offset;
        let mut add = |k: &str, r: Rect| {
            let sr = Rect { pos: dvec2(r.pos.x, r.pos.y + dy), size: r.size };
            out.insert(
                k.to_string(),
                crate::ux_probe::ControlSnapshot {
                    rect: crate::ux_probe::rect_arr(sr),
                    visible: sr.size.x > 1.0 && sr.size.y > 1.0,
                },
            );
        };
        if self.scope_only {
            add("scope_canvas_rect", self.last_rect);
            add("scope_wave_rect", self.scope_wave_rect);
            add("scope_minimap_rect", self.scope_minimap_rect);
        } else {
            add("canvas_rect", self.last_rect);
            add("die_2d_rect", self.die_2d_rect);
            add("die_2d_vp", self.die_2d_vp);
            add("spice_plot_rect", self.spice_plot_rect);
            if self.scope_wave_rect.size.x > 1.0 {
                add("scope_wave_rect", self.scope_wave_rect);
                add("scope_minimap_rect", self.scope_minimap_rect);
            }
        }
        for &(pane, r) in &self.max_btn_rects {
            let k = match pane {
                PaneId::CadTwin => "max_cad",
                PaneId::ParetoPlot => "max_pareto",
                PaneId::DiffMatrix => "max_diff",
                PaneId::VerifySpice => "max_spice",
                PaneId::VerifyPdnBow => "max_pdn",
                PaneId::VerifyBerEcc => "max_ber",
                PaneId::VerifyManifest => "max_manifest",
                PaneId::ScopeWaveform => "max_scope",
                _ => "max_other",
            };
            add(k, r);
        }
        for &(kind, r, _) in &self.split_rects {
            let k = match kind {
                InternalSplitKind::ExploreX => "split_explore_x",
                InternalSplitKind::ExploreY => "split_explore_y",
                InternalSplitKind::VerifyX => "split_verify_x",
                InternalSplitKind::VerifyY => "split_verify_y",
                InternalSplitKind::ScopeX => "split_scope_x",
                InternalSplitKind::Split2UpX => "split_2up_x",
                InternalSplitKind::Split2UpY => "split_2up_y",
            };
            add(k, r);
        }
        for &(idx, r) in &self.manifest_row_rects {
            add(&format!("manifest_row_{idx}"), r);
        }
        for &(idx, r) in &self.scope_row_rects {
            add(&format!("scope_ch_{idx}"), r);
        }
        for &(z, r) in &self.die_z_btn_rects {
            add(&format!("die_z_hud_{z}"), r);
        }
    }

    fn v_rect(&mut self, x: f64, y: f64, w: f64, h: f64, col: Vec4, stroke: Option<Vec4>) {
        if w <= 0.1 || h <= 0.1 {
            return;
        }
        let vy = y + self.vec_y_offset;
        if col.w > 0.0 {
            self.draw_vec.set_color(col.x, col.y, col.z, col.w);
            self.draw_vec.rect(x as f32, vy as f32, w as f32, h as f32);
            self.draw_vec.fill();
        }
        if let Some(sc) = stroke {
            self.draw_vec.set_color(sc.x, sc.y, sc.z, sc.w);
            self.draw_vec.rect(x as f32, vy as f32, w as f32, h as f32);
            self.draw_vec.stroke(1.0);
        }
    }

    fn v_rect_clipped(&mut self, clip: Rect, x: f64, y: f64, w: f64, h: f64, col: Vec4, stroke: Option<Vec4>) {
        let x0 = x.max(clip.pos.x);
        let y0 = y.max(clip.pos.y);
        let x1 = (x + w).min(clip.pos.x + clip.size.x);
        let y1 = (y + h).min(clip.pos.y + clip.size.y);
        if x1 > x0 + 0.2 && y1 > y0 + 0.2 {
            self.v_rect(x0, y0, x1 - x0, y1 - y0, col, stroke);
        }
    }

    fn v_rbox(&mut self, x: f64, y: f64, w: f64, h: f64, r: f64, fill: Vec4, stroke: Option<Vec4>) {
        if w <= 0.5 || h <= 0.5 {
            return;
        }
        let vy = y + self.vec_y_offset;
        self.draw_vec.set_color(fill.x, fill.y, fill.z, fill.w);
        self.draw_vec.rounded_rect(x as f32, vy as f32, w as f32, h as f32, r as f32);
        self.draw_vec.fill();
        if let Some(sc) = stroke {
            self.draw_vec.set_color(sc.x, sc.y, sc.z, sc.w);
            self.draw_vec.rounded_rect(x as f32, vy as f32, w as f32, h as f32, r as f32);
            self.draw_vec.stroke(1.0);
        }
    }

    fn hud_rbox(&mut self, x: f64, y: f64, w: f64, h: f64, r: f64, fill: Vec4, stroke: Vec4) {
        if w <= 0.5 || h <= 0.5 {
            return;
        }
        let vy = y + self.vec_y_offset;
        self.draw_hud.set_color(fill.x, fill.y, fill.z, fill.w);
        self.draw_hud.rounded_rect(x as f32, vy as f32, w as f32, h as f32, r as f32);
        self.draw_hud.fill();
        self.draw_hud.set_color(stroke.x, stroke.y, stroke.z, stroke.w);
        self.draw_hud.rounded_rect(x as f32, vy as f32, w as f32, h as f32, r as f32);
        self.draw_hud.stroke(1.0);
    }

    fn hud_line(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, w: f32, col: Vec4) {
        let dy = self.vec_y_offset;
        self.draw_hud.set_color(col.x, col.y, col.z, col.w);
        self.draw_hud.move_to(x1 as f32, (y1 + dy) as f32);
        self.draw_hud.line_to(x2 as f32, (y2 + dy) as f32);
        self.draw_hud.stroke(w);
    }

    fn v_line(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, w: f32, col: Vec4) {
        let dy = self.vec_y_offset;
        self.draw_vec.set_color(col.x, col.y, col.z, col.w);
        self.draw_vec.move_to(x1 as f32, (y1 + dy) as f32);
        self.draw_vec.line_to(x2 as f32, (y2 + dy) as f32);
        self.draw_vec.stroke(w);
    }

    fn v_poly(&mut self, pts: &[(f64, f64)], fill: Vec4, stroke: Option<(Vec4, f32)>) {
        if pts.len() < 3 {
            return;
        }
        let dy = self.vec_y_offset;
        self.draw_vec.set_color(fill.x, fill.y, fill.z, fill.w);
        self.draw_vec.move_to(pts[0].0 as f32, (pts[0].1 + dy) as f32);
        for &(px, py) in &pts[1..] {
            self.draw_vec.line_to(px as f32, (py + dy) as f32);
        }
        self.draw_vec.close();
        self.draw_vec.fill();
        if let Some((sc, sw)) = stroke {
            self.draw_vec.set_color(sc.x, sc.y, sc.z, sc.w);
            self.draw_vec.move_to(pts[0].0 as f32, (pts[0].1 + dy) as f32);
            for &(px, py) in &pts[1..] {
                self.draw_vec.line_to(px as f32, (py + dy) as f32);
            }
            self.draw_vec.close();
            self.draw_vec.stroke(sw);
        }
    }

    fn v_circle(&mut self, cxp: f64, cyp: f64, r: f64, fill: Option<Vec4>, stroke: Option<(Vec4, f32)>) {
        let vy = cyp + self.vec_y_offset;
        if let Some(fc) = fill {
            self.draw_vec.set_color(fc.x, fc.y, fc.z, fc.w);
            self.draw_vec.circle(cxp as f32, vy as f32, r as f32);
            self.draw_vec.fill();
        }
        if let Some((sc, sw)) = stroke {
            self.draw_vec.set_color(sc.x, sc.y, sc.z, sc.w);
            self.draw_vec.circle(cxp as f32, vy as f32, r as f32);
            self.draw_vec.stroke(sw);
        }
    }

    fn txt(&mut self, _cx: &mut Cx2d, x: f64, y: f64, col: Vec4, s: &str) {
        self.texts.push((x, y, col, false, s.to_string()));
    }

    fn bold(&mut self, _cx: &mut Cx2d, x: f64, y: f64, col: Vec4, s: &str) {
        self.texts.push((x, y, col, true, s.to_string()));
    }

    /// Draws a consistent sub-pane maximize/restore button (`⤢` / `⤡ Esc`) and records its hit rect.
    fn draw_max_btn(&mut self, cx: &mut Cx2d, pane: PaneId, is_max: bool, rx_right: f64, y: f64) -> f64 {
        let pal = self.pal();
        let lbl = if is_max { "⤡ Esc" } else { "⤢" };
        let w = if is_max { 48.0 } else { 22.0 };
        let h = 18.0;
        let x = rx_right - w - 6.0;
        let r = Rect { pos: dvec2(x, y), size: dvec2(w, h) };
        self.max_btn_rects.push((pane, r));
        let fill = if is_max { pal.bg_row_hi } else { pal.bg_btn };
        let stroke = if is_max { pal.txt_accent } else { pal.border_card };
        self.hud_rbox(x, y, w, h, 3.0, fill, stroke);
        self.txt(
            cx,
            x + if is_max { 7.0 } else { 6.0 },
            y + 2.5,
            if is_max { pal.txt_accent } else { pal.txt_secondary },
            lbl,
        );
        w + 10.0
    }

    fn draw_internal_splitter(&mut self, kind: InternalSplitKind, r: Rect, parent: Rect, vertical: bool) {
        let pal = self.pal();
        self.split_rects.push((kind, r, parent));
        let active = self.drag_mode == DragMode::Split(kind);
        let bg = if active { pal.bg_row_hi } else { pal.bg_outer };
        let seam = if active { pal.txt_accent } else { pal.border_split };
        let dot_col = if active { pal.txt_accent } else { pal.txt_dim };
        self.v_rect(r.pos.x, r.pos.y, r.size.x, r.size.y, bg, None);
        if vertical {
            let cx = r.pos.x + r.size.x * 0.5;
            let cy = r.pos.y + r.size.y * 0.5;
            self.v_line(cx, r.pos.y, cx, r.pos.y + r.size.y, if active { 2.0 } else { 1.0 }, seam);
            for dy in [-6.0, 0.0, 6.0] {
                self.v_circle(cx, cy + dy, 1.4, Some(dot_col), None);
            }
        } else {
            let cx = r.pos.x + r.size.x * 0.5;
            let cy = r.pos.y + r.size.y * 0.5;
            self.v_line(r.pos.x, cy, r.pos.x + r.size.x, cy, if active { 2.0 } else { 1.0 }, seam);
            for dx in [-6.0, 0.0, 6.0] {
                self.v_circle(cx + dx, cy, 1.4, Some(dot_col), None);
            }
        }
    }

    /// Right-handed isometric 3D projection (`X × Y = +Z`). Returns `(sx, sy, depth)` for painter sort!
    fn iso_pt_depth(x: f64, y: f64, z: f64, yaw_deg: f64, pitch_deg: f64, scale: f64, ox: f64, oy: f64) -> (f64, f64, f64) {
        let a = (45.0 + yaw_deg).to_radians();
        let p = pitch_deg.to_radians();
        let rx = -x * a.cos() + y * a.sin();
        let ry = x * a.sin() + y * a.cos();
        let sx = ox + rx * scale;
        let sy = oy + (ry * p.sin() - z * p.cos()) * scale;
        // Larger ry = closer to viewer (drawn last); larger z = higher (drawn after lower tiers)
        let depth = ry * p.cos() + z * p.sin();
        (sx, sy, depth)
    }

    fn iso_pt(x: f64, y: f64, z: f64, yaw_deg: f64, pitch_deg: f64, scale: f64, ox: f64, oy: f64) -> (f64, f64) {
        let (sx, sy, _) = Self::iso_pt_depth(x, y, z, yaw_deg, pitch_deg, scale, ox, oy);
        (sx, sy)
    }

    fn draw_colorbar(&mut self, cx: &mut Cx2d, st: &StudioState, rx: f64, ry: f64, rh: f64) {
        let pal = self.pal();
        let cb_w = 48.0;
        let cb_x = rx - cb_w - 8.0;
        self.hud_rbox(cb_x, ry, cb_w, rh, 4.0, pal.bg_hud, pal.border_card);
        let steps = 14usize;
        let bar_y0 = ry + 22.0;
        let bar_h = (rh - 44.0).max(40.0);
        let sh = bar_h / steps as f64;
        for i in 0..steps {
            let u = 1.0 - (i as f64 / (steps - 1) as f64);
            let col = overlay_color(st.overlay, u, 1.0);
            self.draw_hud.set_color(col.x, col.y, col.z, col.w);
            self.draw_hud.rect((cb_x + 19.0) as f32, (bar_y0 + i as f64 * sh) as f32, 10.0, (sh + 0.8) as f32);
            self.draw_hud.fill();
        }
        let (top_lbl, bot_lbl) = match st.overlay {
            FieldOverlay::Thermal => (
                format!("{:.0}°C", st.sol.thermal.t_peak_c.ceil()),
                format!("{:.0}°C", st.sol.thermal.t_sink_c),
            ),
            FieldOverlay::IrDrop => (
                format!("{:.0}mV", st.sol.circuit.pdn.peak_ir_mv.ceil()),
                "0mV".into(),
            ),
            FieldOverlay::BerUep => ("1e-4".into(), "1e-6".into()),
            FieldOverlay::Warpage => (format!("{:.1}µm", st.sol.warpage.bow_um.max(st.params.constraints.max_bow_um)), "0µm".into()),
        };
        self.txt(cx, cb_x + 5.0, ry + 5.0, pal.txt_secondary, &top_lbl);
        self.txt(cx, cb_x + 5.0, ry + rh - 16.0, pal.txt_muted, &bot_lbl);
    }

    // -------------------------------------------------------------------------
    // Isometric 3D Cutaway / 2.5D Exploded Renderer (8x8 Solved Field Grid + 360° Painter Sort!)
    // -------------------------------------------------------------------------
    fn draw_iso_stack(&mut self, cx: &mut Cx2d, st: &StudioState, r: Rect, exploded: bool) {
        let pal = self.pal();
        let lang = st.layout.lang;
        let is_max = st.maximized_pane == Some(PaneId::CadTwin);
        self.cad_3d_rect = r;
        self.v_rect(r.pos.x, r.pos.y, r.size.x, r.size.y, pal.bg_cad, None);
        self.hdr_rects.push((PaneId::CadTwin, Rect { pos: r.pos, size: dvec2(r.size.x, 30.0) }));

        let ox = r.pos.x + r.size.x * 0.47;
        let oy = r.pos.y + r.size.y * (if exploded { 0.65 } else { 0.61 });
        let base_sc = (r.size.x.min(r.size.y) * (if exploded { 0.33 } else { 0.37 })) * st.zoom.clamp(0.5, 4.0);
        let yaw = st.orbit_yaw;
        let pitch = st.orbit_pitch;
        let h_tiers = st.params.effective_stack_layers();
        let z_scale = (4.0 / (h_tiers as f64).max(4.0)).clamp(0.42, 1.0);
        let z_step = (if exploded { 0.125 * (st.z_spread / 2.5) } else { 0.075 }) * z_scale;
        let slab_h = (if exploded { 0.026 } else { 0.050 }) * z_scale;

        // Base Logic Die (z = 0) with 8x8 real solved heatmap cells sorted back-to-front!
        let gn = 8usize;
        let step = 2.0 / gn as f64;
        let mut base_cells: Vec<(f64, usize, usize)> = Vec::with_capacity(gn * gn);
        for gy in 0..gn {
            for gx in 0..gn {
                let x_c = -1.0 + (gx as f64 + 0.5) * step;
                let y_c = -1.0 + (gy as f64 + 0.5) * step;
                let (_, _, d) = Self::iso_pt_depth(x_c, y_c, 0.0, yaw, pitch, base_sc, ox, oy);
                base_cells.push((d, gx, gy));
            }
        }
        base_cells.sort_by(|a, b| a.0.total_cmp(&b.0));

        // Base die side walls (draw all 4, sorted by depth!)
        let base_walls = if pal.is_light {
            [
                ((-1.0, 1.0), (1.0, 1.0), vec4(0.42, 0.49, 0.60, 1.0)),
                ((1.0, 1.0), (1.0, -1.0), vec4(0.32, 0.39, 0.50, 1.0)),
                ((1.0, -1.0), (-1.0, -1.0), vec4(0.36, 0.43, 0.54, 1.0)),
                ((-1.0, -1.0), (-1.0, 1.0), vec4(0.39, 0.46, 0.57, 1.0)),
            ]
        } else {
            [
                ((-1.0, 1.0), (1.0, 1.0), vec4(0.11, 0.15, 0.22, 1.0)),
                ((1.0, 1.0), (1.0, -1.0), vec4(0.08, 0.11, 0.17, 1.0)),
                ((1.0, -1.0), (-1.0, -1.0), vec4(0.09, 0.12, 0.19, 1.0)),
                ((-1.0, -1.0), (-1.0, 1.0), vec4(0.10, 0.14, 0.21, 1.0)),
            ]
        };
        let mut sorted_walls: Vec<(f64, (f64, f64), (f64, f64), Vec4)> = base_walls
            .iter()
            .map(|&(a, b, col)| {
                let (_, _, d) = Self::iso_pt_depth((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5, -0.05, yaw, pitch, base_sc, ox, oy);
                (d, a, b, col)
            })
            .collect();
        sorted_walls.sort_by(|a, b| a.0.total_cmp(&b.0));
        let wall_stroke = if pal.is_light { vec4(0.22, 0.28, 0.38, 0.85) } else { vec4(0.26, 0.34, 0.46, 0.75) };
        for &(_, a, b, col) in &sorted_walls {
            let p0 = Self::iso_pt(a.0, a.1, 0.0, yaw, pitch, base_sc, ox, oy);
            let p1 = Self::iso_pt(b.0, b.1, 0.0, yaw, pitch, base_sc, ox, oy);
            let p1b = Self::iso_pt(b.0, b.1, -0.10, yaw, pitch, base_sc, ox, oy);
            let p0b = Self::iso_pt(a.0, a.1, -0.10, yaw, pitch, base_sc, ox, oy);
            self.v_poly(&[p0, p1, p1b, p0b], col, Some((wall_stroke, 0.9)));
        }

        let base_edge = if st.die_z == 0 {
            pal.txt_accent
        } else if pal.is_light {
            vec4(0.20, 0.26, 0.36, 0.45)
        } else {
            vec4(0.10, 0.14, 0.20, 0.45)
        };
        for (_, gx, gy) in base_cells {
            let cx16 = (gx * 16) / gn + 1;
            let cy16 = (gy * 16) / gn + 1;
            let (_, u) = sample_overlay_norm(st, cx16, cy16, 0);
            let col = overlay_color(st.overlay, u, 0.94);
            let x0 = -1.0 + gx as f64 * step;
            let y0 = -1.0 + gy as f64 * step;
            let p0 = Self::iso_pt(x0, y0, 0.0, yaw, pitch, base_sc, ox, oy);
            let p1 = Self::iso_pt(x0 + step, y0, 0.0, yaw, pitch, base_sc, ox, oy);
            let p2 = Self::iso_pt(x0 + step, y0 + step, 0.0, yaw, pitch, base_sc, ox, oy);
            let p3 = Self::iso_pt(x0, y0 + step, 0.0, yaw, pitch, base_sc, ox, oy);
            self.v_poly(&[p0, p1, p2, p3], col, Some((base_edge, 0.55)));
        }

        // Dynamic Copper TSV vertical pillars matching st.params.tsv!
        let tsv_pts: Vec<(f64, f64)> = match st.params.tsv {
            TsvTopology::Central => vec![(-0.08, -0.08), (0.08, -0.08), (-0.08, 0.08), (0.08, 0.08)],
            TsvTopology::SemiDist => vec![(-0.48, -0.48), (0.48, -0.48), (-0.48, 0.48), (0.48, 0.48)],
            TsvTopology::Dist16 => vec![
                (-0.66, -0.66), (0.0, -0.66), (0.66, -0.66),
                (-0.66, 0.0), (0.66, 0.0),
                (-0.66, 0.66), (0.0, 0.66), (0.66, 0.66),
            ],
        };
        let top_z = (h_tiers as f64) * z_step;
        let tsv_col = if pal.is_light { vec4(0.76, 0.42, 0.08, 0.88) } else { vec4(0.88, 0.62, 0.26, 0.78) };
        for &(tx, ty) in &tsv_pts {
            let p_bot = Self::iso_pt(tx, ty, 0.0, yaw, pitch, base_sc, ox, oy);
            let p_top = Self::iso_pt(tx, ty, top_z, yaw, pitch, base_sc, ox, oy);
            self.v_line(p_bot.0, p_bot.1, p_top.0, p_top.1, 2.0, tsv_col);
        }

        // Stacked ROM Tiers (z = 1..=H): 1..=4 configurable quadrant tiles, each subdivided into 4x4 solved heatmap cells!
        let n_quads = st.params.effective_rom_quadrants();
        let all_quads: &[(f64, f64)] = &[(-0.96, -0.96), (0.04, -0.96), (-0.96, 0.04), (0.04, 0.04)];
        let raw_quads: &[(f64, f64)] = if exploded {
            &all_quads[..n_quads.min(4)]
        } else {
            &all_quads[..n_quads.min(3)] // 90° cutaway exposes (+X, +Y) Base MAC core!
        };
        let mut quads: Vec<(f64, f64, f64)> = raw_quads
            .iter()
            .map(|&(qx0, qy0)| {
                let (_, _, d) = Self::iso_pt_depth(qx0 + 0.46, qy0 + 0.46, 0.0, yaw, pitch, base_sc, ox, oy);
                (d, qx0, qy0)
            })
            .collect();
        quads.sort_by(|a, b| a.0.total_cmp(&b.0));

        let sub = 4usize; // 4x4 per quadrant => 8x8 per tier!
        let qsize = 0.92;
        let sub_step = qsize / sub as f64;
        for tier in 1..=h_tiers {
            let zt = (tier as f64) * z_step;
            let zb = zt - slab_h;
            let is_sel_tier = tier == st.die_z;
            let edge = if is_sel_tier {
                pal.txt_accent
            } else if pal.is_light {
                vec4(0.24, 0.34, 0.48, 0.72)
            } else {
                vec4(0.32, 0.44, 0.60, 0.62)
            };
            let alpha = if exploded { 0.80 } else { 0.90 };

            for &(_, qx0, qy0) in &quads {
                let qx1 = qx0 + qsize;
                let qy1 = qy0 + qsize;
                // Side skirts sorted by depth for clean 360° orbit!
                let sides = if pal.is_light {
                    [
                        ((qx0, qy1), (qx1, qy1), vec4(0.46, 0.54, 0.66, 0.94)),
                        ((qx1, qy1), (qx1, qy0), vec4(0.36, 0.44, 0.56, 0.94)),
                        ((qx1, qy0), (qx0, qy0), vec4(0.40, 0.48, 0.60, 0.94)),
                        ((qx0, qy0), (qx0, qy1), vec4(0.43, 0.51, 0.63, 0.94)),
                    ]
                } else {
                    [
                        ((qx0, qy1), (qx1, qy1), vec4(0.12, 0.17, 0.25, 0.92)),
                        ((qx1, qy1), (qx1, qy0), vec4(0.09, 0.13, 0.20, 0.92)),
                        ((qx1, qy0), (qx0, qy0), vec4(0.10, 0.14, 0.22, 0.92)),
                        ((qx0, qy0), (qx0, qy1), vec4(0.11, 0.15, 0.23, 0.92)),
                    ]
                };
                let mut sw: Vec<(f64, (f64, f64), (f64, f64), Vec4)> = sides
                    .iter()
                    .map(|&(a, b, col)| {
                        let (_, _, d) = Self::iso_pt_depth((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5, zb, yaw, pitch, base_sc, ox, oy);
                        (d, a, b, col)
                    })
                    .collect();
                sw.sort_by(|a, b| a.0.total_cmp(&b.0));
                for &(_, a, b, col) in sw.iter().skip(2) {
                    let pt0 = Self::iso_pt(a.0, a.1, zt, yaw, pitch, base_sc, ox, oy);
                    let pt1 = Self::iso_pt(b.0, b.1, zt, yaw, pitch, base_sc, ox, oy);
                    let pb1 = Self::iso_pt(b.0, b.1, zb, yaw, pitch, base_sc, ox, oy);
                    let pb0 = Self::iso_pt(a.0, a.1, zb, yaw, pitch, base_sc, ox, oy);
                    self.v_poly(&[pt0, pt1, pb1, pb0], col, Some((edge, 0.75)));
                }

                // 4x4 smooth solved heatmap cells on top of each quadrant!
                for sy in 0..sub {
                    for sx in 0..sub {
                        let cx0 = qx0 + sx as f64 * sub_step;
                        let cy0 = qy0 + sy as f64 * sub_step;
                        let gx16 = (((cx0 + sub_step * 0.5 + 1.0) * 0.5) * 15.0).clamp(0.0, 15.0) as usize;
                        let gy16 = (((cy0 + sub_step * 0.5 + 1.0) * 0.5) * 15.0).clamp(0.0, 15.0) as usize;
                        let (_, u) = sample_overlay_norm(st, gx16, gy16, tier);
                        let c = overlay_color(st.overlay, u, alpha);
                        let p0 = Self::iso_pt(cx0, cy0, zt, yaw, pitch, base_sc, ox, oy);
                        let p1 = Self::iso_pt(cx0 + sub_step, cy0, zt, yaw, pitch, base_sc, ox, oy);
                        let p2 = Self::iso_pt(cx0 + sub_step, cy0 + sub_step, zt, yaw, pitch, base_sc, ox, oy);
                        let p3 = Self::iso_pt(cx0, cy0 + sub_step, zt, yaw, pitch, base_sc, ox, oy);
                        self.v_poly(&[p0, p1, p2, p3], c, None);
                    }
                }
                // Crisp outer quadrant outline
                let o0 = Self::iso_pt(qx0, qy0, zt, yaw, pitch, base_sc, ox, oy);
                let o1 = Self::iso_pt(qx1, qy0, zt, yaw, pitch, base_sc, ox, oy);
                let o2 = Self::iso_pt(qx1, qy1, zt, yaw, pitch, base_sc, ox, oy);
                let o3 = Self::iso_pt(qx0, qy1, zt, yaw, pitch, base_sc, ox, oy);
                self.v_poly(&[o0, o1, o2, o3], vec4(0.0, 0.0, 0.0, 0.0), Some((edge, if is_sel_tier { 1.6 } else { 1.0 })));
            }
        }

        // Right-handed RGB Axis Triad
        let ax_ox = if r.size.x < 560.0 { r.pos.x + r.size.x - 52.0 } else { r.pos.x + r.size.x - 102.0 };
        let ax_oy = if r.size.x < 560.0 { r.pos.y + r.size.y - 96.0 } else { r.pos.y + r.size.y - 42.0 };
        let a_len = if r.size.x < 560.0 { 20.0 } else { 24.0 };
        let p_o = Self::iso_pt(0.0, 0.0, 0.0, yaw, pitch, a_len, ax_ox, ax_oy);
        let p_x = Self::iso_pt(1.0, 0.0, 0.0, yaw, pitch, a_len, ax_ox, ax_oy);
        let p_y = Self::iso_pt(0.0, 1.0, 0.0, yaw, pitch, a_len, ax_ox, ax_oy);
        let p_z = Self::iso_pt(0.0, 0.0, 1.0, yaw, pitch, a_len, ax_ox, ax_oy);
        self.v_line(p_o.0, p_o.1, p_x.0, p_x.1, 1.6, pal.txt_fail);
        self.v_line(p_o.0, p_o.1, p_y.0, p_y.1, 1.6, pal.txt_pass);
        self.v_line(p_o.0, p_o.1, p_z.0, p_z.1, 1.6, pal.txt_accent);
        self.txt(cx, p_x.0 - 10.0, p_x.1, pal.txt_fail, "+X");
        self.txt(cx, p_y.0 + 3.0, p_y.1, pal.txt_pass, "+Y");
        self.txt(cx, p_z.0 - 5.0, p_z.1 - 12.0, pal.txt_accent, "+Z");

        // Top-right Maximize button (only in multi-pane Split2Up/Overview4Up!) + Colorbar cleanly below it / Exit-Zen pill
        let cb_top = if st.viewport_layout == ViewportLayout::Zen {
            r.pos.y + 42.0
        } else if st.viewport_layout == ViewportLayout::Focus1Up && st.maximized_pane.is_none() {
            r.pos.y + 12.0
        } else {
            self.draw_max_btn(cx, PaneId::CadTwin, is_max, r.pos.x + r.size.x, r.pos.y + 8.0);
            r.pos.y + 32.0
        };
        self.draw_colorbar(cx, st, r.pos.x + r.size.x, cb_top, (r.size.y - 54.0).min(220.0));

        // Top-Left HUD Pill (strictly clears right colorbar at ALL widths down to 1280x800!)
        let h1_w = safe_clamp(r.size.x - 102.0, 140.0, 316.0);
        let narrow = h1_w < 295.0;
        let ultra_narrow = h1_w < 210.0;
        self.hud_rbox(r.pos.x + 10.0, r.pos.y + 8.0, h1_w, 44.0, 5.0, pal.bg_hud, pal.border_hud);
        if exploded {
            let stk_c = st.params.effective_stack_code();
            let q_n = st.params.effective_rom_quadrants();
            let l1 = if narrow {
                format!("{q_n}×{stk_c} · Z {:.1}× · {:.0}°", st.z_spread, st.orbit_yaw)
            } else {
                format!(
                    "{q_n}×{stk_c} {} ({}D · Z {:.1}× · {:.0}°)",
                    if st.params.via_only_rom { tr(lang, "Via-Only", "单通孔") } else { tr(lang, "Multi-M", "多层金属") },
                    st.params.effective_n_dies(),
                    st.z_spread,
                    st.orbit_yaw
                )
            };
            let l2 = if ultra_narrow {
                format!("{:.1}GB · {} {:.1}µm", st.sol.tile.rom_cap_gb, tr(lang, "Bow", "翘曲"), st.sol.warpage.bow_um)
            } else if narrow {
                format!("{:.1}/{:.1}GB · {} {:.1}µm", st.sol.tile.rom_cap_gb, st.sol.tile.model_req_gb, tr(lang, "Bow", "翘曲"), st.sol.warpage.bow_um)
            } else {
                format!(
                    "{} {:.1}/{:.1}GB · {:.0}µm ({:.0}%) · {} {:.1}µm",
                    tr(lang, "Cap", "容量"),
                    st.sol.tile.rom_cap_gb,
                    st.sol.tile.model_req_gb,
                    st.sol.tile.bond_pitch_um,
                    st.sol.econ.y_stack_pct,
                    tr(lang, "Bow", "翘曲"),
                    st.sol.warpage.bow_um
                )
            };
            self.bold(cx, r.pos.x + 18.0, r.pos.y + 13.0, pal.txt_cyan, &l1);
            self.txt(cx, r.pos.x + 18.0, r.pos.y + 31.0, pal.txt_secondary, &l2);
        } else {
            let z_lbl = if st.die_z == 0 { tr(lang, "Base", "底层").to_string() } else { format!("D{}", st.die_z - 1) };
            let l1 = if ultra_narrow {
                let short_m: String = st.params.model.name.chars().take(11).collect();
                let short_c = st.params.corner.code().split_whitespace().next().unwrap_or("TT");
                format!("{short_m} · {short_c} · {z_lbl}")
            } else {
                format!("{} · {} · {}", st.params.model.name, st.params.corner.code(), z_lbl)
            };
            let l2 = if ultra_narrow {
                format!("UEP {:.1}°C · {:.0}%", st.sol.thermal.t_uep_avg_c, st.sol.ecc.die_yield_pct)
            } else if narrow {
                format!("UEP {:.1}°C · {:.1e} · {:.0}%", st.sol.thermal.t_uep_avg_c, st.sol.circuit.active_raw_ber, st.sol.ecc.die_yield_pct)
            } else {
                format!(
                    "UEP {:.1}°C · BER {:.1e} · {} {:.1}%",
                    st.sol.thermal.t_uep_avg_c,
                    st.sol.circuit.active_raw_ber,
                    st.params.ecc.code(),
                    st.sol.ecc.die_yield_pct
                )
            };
            self.bold(cx, r.pos.x + 18.0, r.pos.y + 13.0, pal.txt_cyan, &l1);
            self.txt(cx, r.pos.x + 18.0, r.pos.y + 31.0, pal.txt_pass, &l2);
        }

        // Bottom-Left HUD Pill (dynamic CJK-aware width — zero border overflow in EN or ZH!)
        let max_h2_w = (r.size.x - 24.0).max(180.0);
        let full_b1 = format!(
            "{} {} @ {:.0}MHz · {} {:.1}°C (+{:.1}°C)",
            tr(lang, "Base", "底层"),
            st.params.effective_mac_label(),
            st.params.clock_mhz,
            tr(lang, "Peak", "峰值"),
            st.sol.thermal.t_peak_c,
            st.sol.thermal.dt_hotspot_c
        );
        let full_b2 = format!(
            "IR {:.1}mV · {:.1}W {} / {:.1}W {} ({} {:.1}W)",
            st.sol.circuit.pdn.peak_ir_mv,
            st.sol.timing.p_chip_burst_w,
            st.params.skydive.code(),
            st.sol.timing.p_chip_dec_w,
            tr(lang, "Dec", "解码"),
            tr(lang, "lk", "漏电"),
            st.sol.timing.p_leak_w
        );
        let full_w = text_px_w(&full_b1, 7.6).max(text_px_w(&full_b2, 7.2)) + 28.0;
        let narrow2 = full_w > max_h2_w;
        let (b1, b2) = if narrow2 {
            (
                format!("{} · {:.1}°C (+{:.1}°C)", st.params.effective_mac_label(), st.sol.thermal.t_peak_c, st.sol.thermal.dt_hotspot_c),
                format!("IR {:.1}mV · {:.1}W / {:.1}W", st.sol.circuit.pdn.peak_ir_mv, st.sol.timing.p_chip_burst_w, st.sol.timing.p_chip_dec_w),
            )
        } else {
            (full_b1, full_b2)
        };
        let h2_w = (text_px_w(&b1, 7.6).max(text_px_w(&b2, 7.2)) + 28.0).clamp(180.0, max_h2_w);
        let bot_br = if pal.is_light { vec4(0.84, 0.65, 0.36, 0.90) } else { vec4(0.28, 0.25, 0.16, 1.0) };
        self.hud_rbox(r.pos.x + 10.0, r.pos.y + r.size.y - 56.0, h2_w, 46.0, 5.0, pal.bg_hud, bot_br);
        self.bold(cx, r.pos.x + 18.0, r.pos.y + r.size.y - 51.0, pal.txt_warn, &b1);
        self.txt(cx, r.pos.x + 18.0, r.pos.y + r.size.y - 33.0, pal.txt_secondary, &b2);
    }

    // -------------------------------------------------------------------------
    // EXPLORE PERSPECTIVE (Live Twin + Draggable Splitters + Pareto + Diff Matrix)
    // -------------------------------------------------------------------------
    #[allow(dead_code)]
    fn draw_explore(&mut self, cx: &mut Cx2d, st: &StudioState, r: Rect) {
        if let Some(max_p) = st.maximized_pane {
            match max_p {
                PaneId::CadTwin => {
                    match st.view_mode {
                        ViewMode::Floorplan2D => self.draw_2d_floorplan(cx, st, r, false),
                        ViewMode::Exploded25D => self.draw_iso_stack(cx, st, r, true),
                        ViewMode::Cutaway3D => self.draw_iso_stack(cx, st, r, false),
                    }
                    return;
                }
                PaneId::ParetoPlot => {
                    self.draw_pareto_plot(cx, st, r);
                    return;
                }
                PaneId::DiffMatrix => {
                    self.draw_diff_matrix(cx, st, r);
                    return;
                }
                _ => {}
            }
        }

        let sp_w = 6.0;
        let frac_x = st.layout.explore_split_x.clamp(0.25, 0.75);
        let left_w = ((r.size.x - sp_w) * frac_x).round();
        let left_r = Rect { pos: r.pos, size: dvec2(left_w, r.size.y) };
        let sp_v = Rect { pos: dvec2(r.pos.x + left_w, r.pos.y), size: dvec2(sp_w, r.size.y) };
        let right_r = Rect {
            pos: dvec2(r.pos.x + left_w + sp_w, r.pos.y),
            size: dvec2((r.size.x - left_w - sp_w).max(120.0), r.size.y),
        };

        // Left: Live Physical Twin
        match st.view_mode {
            ViewMode::Floorplan2D => self.draw_2d_floorplan(cx, st, left_r, true),
            ViewMode::Exploded25D => self.draw_iso_stack(cx, st, left_r, true),
            ViewMode::Cutaway3D => self.draw_iso_stack(cx, st, left_r, false),
        }
        self.draw_internal_splitter(InternalSplitKind::ExploreX, sp_v, r, true);

        // Right Top/Bottom with Draggable Horizontal Splitter
        let sp_h = 6.0;
        let frac_y = st.layout.explore_split_y.clamp(0.28, 0.78);
        let plot_h = ((right_r.size.y - sp_h) * frac_y).round();
        let pr = Rect { pos: right_r.pos, size: dvec2(right_r.size.x, plot_h) };
        let sp_hor = Rect { pos: dvec2(right_r.pos.x, right_r.pos.y + plot_h), size: dvec2(right_r.size.x, sp_h) };
        let dr = Rect {
            pos: dvec2(right_r.pos.x, right_r.pos.y + plot_h + sp_h),
            size: dvec2(right_r.size.x, (right_r.size.y - plot_h - sp_h).max(72.0)),
        };

        self.draw_pareto_plot(cx, st, pr);
        self.draw_internal_splitter(InternalSplitKind::ExploreY, sp_hor, right_r, false);
        self.draw_diff_matrix(cx, st, dr);
    }

    fn draw_diff_matrix(&mut self, cx: &mut Cx2d, st: &StudioState, dr: Rect) {
        let pal = self.pal();
        let lang = st.layout.lang;
        let is_max = st.maximized_pane == Some(PaneId::DiffMatrix);
        self.v_rect(dr.pos.x, dr.pos.y, dr.size.x, dr.size.y, pal.bg_card, None);
        self.hdr_rects.push((PaneId::DiffMatrix, Rect { pos: dr.pos, size: dvec2(dr.size.x, 24.0) }));
        let diff_title = if dr.size.x >= 405.0 {
            format!(
                "{} ({} · {} · {})",
                tr(lang, "Profile Diff Matrix", "方案物理差异对比"),
                st.params.model.name,
                st.params.effective_volume_label(),
                st.params.bonding.code()
            )
        } else {
            format!(
                "{} ({})",
                tr(lang, "Profile Diff", "方案差异对比"),
                st.params.model.name
            )
        };
        self.bold(cx, dr.pos.x + 10.0, dr.pos.y + 6.0, pal.txt_primary, &diff_title);
        self.draw_max_btn(cx, PaneId::DiffMatrix, is_max, dr.pos.x + dr.size.x, dr.pos.y + 4.0);

        let c0 = dr.pos.x + 10.0;
        let c1 = dr.pos.x + dr.size.x * 0.35;
        let c2 = dr.pos.x + dr.size.x * 0.61;
        let c3 = (dr.pos.x + dr.size.x - 54.0).min(dr.pos.x + dr.size.x * 0.85);
        let hy = dr.pos.y + 25.0;
        let mut_c = pal.txt_dim;
        self.txt(cx, c0, hy, mut_c, tr(lang, "METRIC", "指标"));
        self.txt(cx, c1, hy, mut_c, &format!("{}: {}", tr(lang, "BASE", "基线"), st.baseline_branch.to_uppercase()));
        self.txt(cx, c2, hy, mut_c, &st.active_branch.to_uppercase());
        self.txt(cx, c3, hy, mut_c, tr(lang, "DELTA", "差值"));
        self.v_line(dr.pos.x + 8.0, hy + 13.0, dr.pos.x + dr.size.x - 8.0, hy + 13.0, 1.0, pal.border_card);

        let s = &st.sol;
        let m = &st.main_sol;
        let rows = [
            (
                format!("{} {}", st.params.effective_volume_label(), tr(lang, "All-In BOM", "总 BOM")),
                format!("¥{:.0}", m.econ.som_all_in_rmb),
                format!("¥{:.0}", s.econ.som_all_in_rmb),
                format!("{:+.0}¥", s.econ.som_all_in_rmb - m.econ.som_all_in_rmb),
                s.econ.som_all_in_rmb <= st.params.constraints.max_bom_rmb,
            ),
            (
                format!("Skydive {}", st.params.skydive.code()),
                format!("{:.0} t/s", m.timing.skydive_concurrent_tps),
                format!("{:.0} t/s", s.timing.skydive_concurrent_tps),
                format!("{:+.0}", s.timing.skydive_concurrent_tps - m.timing.skydive_concurrent_tps),
                s.timing.skydive_concurrent_tps >= st.params.constraints.min_skydive_tps,
            ),
            (
                format!("{} {}", st.params.context.code(), tr(lang, "Dec / MTP", "解码/MTP")),
                format!("{:.0} t/s", m.timing.decode_tps),
                format!("{:.0}/{:.0}", s.timing.decode_tps, s.timing.decode_mtp_tps),
                format!("{:+.0}", s.timing.decode_tps - m.timing.decode_tps),
                s.timing.decode_tps >= m.timing.decode_tps,
            ),
            (
                tr(lang, "ΔT / PDN IR", "温升 / PDN 压降").into(),
                format!("+{:.1}°/{:.0}mV", m.thermal.dt_hotspot_c, m.circuit.pdn.peak_ir_mv),
                format!("+{:.1}°/{:.0}mV", s.thermal.dt_hotspot_c, s.circuit.pdn.peak_ir_mv),
                format!("{:+.1}°C", s.thermal.dt_hotspot_c - m.thermal.dt_hotspot_c),
                s.thermal.dt_hotspot_c <= st.params.constraints.max_dt_c,
            ),
            (
                tr(lang, "Bow / Bond Yld", "翘曲 / 键合良率").into(),
                format!("{:.1}µm/{:.0}%", m.warpage.bow_um, m.econ.y_stack_pct),
                format!("{:.1}µm/{:.0}%", s.warpage.bow_um, s.econ.y_stack_pct),
                format!("{:+.1}µm", s.warpage.bow_um - m.warpage.bow_um),
                s.warpage.bow_um <= st.params.constraints.max_bow_um,
            ),
        ];

        let rh = ((dr.size.y - 47.0) / 5.0).clamp(16.0, 32.0);
        for (i, (k, v_m, v_c, v_d, good)) in rows.into_iter().enumerate() {
            let ry = hy + 19.0 + (i as f64) * rh;
            if ry + rh > dr.pos.y + dr.size.y + 2.0 {
                break;
            }
            if i == 0 {
                self.v_rect(dr.pos.x + 8.0, ry - 2.0, dr.size.x - 16.0, rh - 1.0, pal.bg_row_hi, None);
            }
            self.txt(cx, c0, ry + 2.0, pal.txt_secondary, &k);
            self.txt(cx, c1, ry + 2.0, pal.txt_muted, &v_m);
            self.txt(cx, c2, ry + 2.0, pal.txt_primary, &v_c);
            self.txt(cx, c3, ry + 2.0, if good { pal.txt_pass } else { pal.txt_fail }, &v_d);
        }
    }

    fn draw_pareto_plot(&mut self, cx: &mut Cx2d, st: &StudioState, pr: Rect) {
        let pal = self.pal();
        let lang = st.layout.lang;
        self.pareto_hits.clear();
        let is_max = st.maximized_pane == Some(PaneId::ParetoPlot);
        self.v_rect(pr.pos.x, pr.pos.y, pr.size.x, pr.size.y, pal.bg_card, None);
        self.hdr_rects.push((PaneId::ParetoPlot, Rect { pos: pr.pos, size: dvec2(pr.size.x, 26.0) }));

        let x_ax = st.pareto.x_axis;
        let y_ax = st.pareto.y_axis;
        let pareto_title = if pr.size.x >= 435.0 {
            format!(
                "{} ({} {} · {} {} · {} vs {} · {:.0}ms)",
                tr(lang, "Pareto", "帕累托前沿"),
                st.pareto.points.len(),
                tr(lang, "pts", "点"),
                st.pareto.frontier_indices.len(),
                tr(lang, "knees", "前沿"),
                pareto_axis_short(lang, y_ax),
                pareto_axis_short(lang, x_ax),
                st.pareto.elapsed_ms
            )
        } else if pr.size.x >= 305.0 {
            format!(
                "{} ({}{} · {} vs {})",
                tr(lang, "Pareto", "帕累托"),
                st.pareto.points.len(),
                tr(lang, "pts", "点"),
                pareto_axis_short(lang, y_ax),
                pareto_axis_short(lang, x_ax)
            )
        } else {
            format!(
                "{} ({} vs {})",
                tr(lang, "Pareto", "帕累托"),
                pareto_axis_short(lang, y_ax),
                pareto_axis_short(lang, x_ax)
            )
        };
        self.bold(cx, pr.pos.x + 10.0, pr.pos.y + 6.0, pal.txt_primary, &pareto_title);
        self.draw_max_btn(cx, PaneId::ParetoPlot, is_max, pr.pos.x + pr.size.x, pr.pos.y + 4.0);

        let ml = pr.pos.x + 54.0;
        let mr = pr.pos.x + pr.size.x - 16.0;
        let mt = pr.pos.y + 28.0;
        let mb = pr.pos.y + pr.size.y - 34.0;
        let pw = (mr - ml).max(100.0);
        let ph = (mb - mt).max(70.0);

        // Auto-range X and Y cleanly from actual swept points with 12% margin (ZERO border clamping!)
        let (mut xmin, mut xmax) = (f64::MAX, f64::MIN);
        let (mut ymin, mut ymax) = (f64::MAX, f64::MIN);
        for pt in &st.pareto.points {
            let xv = pt.metric(x_ax);
            let yv = pt.metric(y_ax);
            xmin = xmin.min(xv);
            xmax = xmax.max(xv);
            ymin = ymin.min(yv);
            ymax = ymax.max(yv);
        }
        if !xmin.is_finite() || (xmax - xmin).abs() < 1e-6 {
            xmin = 0.0;
            xmax = 100.0;
        }
        if !ymin.is_finite() || (ymax - ymin).abs() < 1e-6 {
            ymin = 0.0;
            ymax = 100.0;
        }
        let xpad = (xmax - xmin) * 0.10;
        let ypad = (ymax - ymin) * 0.12;
        let x_lo = (xmin - xpad).max(0.0);
        let x_hi = xmax + xpad;
        let y_lo = if y_ax == ParetoAxisMetric::SkydiveTps { 0.0 } else { (ymin - ypad).max(0.0) };
        let y_hi = ymax + ypad;

        let sx = |v: f64| ml + ((v - x_lo) / (x_hi - x_lo).max(1e-6)).clamp(0.0, 1.0) * pw;
        let sy = |v: f64| mt + (1.0 - ((v - y_lo) / (y_hi - y_lo).max(1e-6)).clamp(0.0, 1.0)) * ph;

        self.v_rect(ml, mt, pw, ph, pal.bg_plot, Some(pal.border_plot));

        // Optional BOM reference band when X == BomRmb (dynamically scaled by live FX!)
        let d3_lo = st.sol.econ.dram3d_low_rmb;
        let d3_hi = st.sol.econ.dram3d_high_rmb;
        if x_ax == ParetoAxisMetric::BomRmb && x_lo < d3_hi + 200.0 && x_hi > d3_lo - 200.0 {
            let xd1 = sx(safe_clamp(d3_lo, x_lo, x_hi));
            let xd2 = sx(safe_clamp(d3_hi, x_lo, x_hi));
            if xd2 > xd1 + 4.0 {
                let band_bg = if pal.is_light { vec4(0.01, 0.41, 0.63, 0.08) } else { vec4(0.22, 0.74, 0.97, 0.07) };
                self.v_rect(xd1, mt, xd2 - xd1, ph, band_bg, None);
                self.v_line(xd1, mt, xd1, mb, 1.0, pal.border_hud);
                self.txt(cx, xd1 + 4.0, mt + 4.0, pal.txt_cyan, tr(lang, "3D-DRAM Ref", "3D-DRAM 参考"));
            }
        }
        // Optional 5fps feasibility floor when Y == SkydiveTps (defer label placement to avoid sel callout overlap!)
        let mut gate_lbl_info: Option<(f64, String)> = None;
        if y_ax == ParetoAxisMetric::SkydiveTps {
            let lim = st.params.constraints.min_skydive_tps;
            if lim >= y_lo && lim <= y_hi {
                let yl = sy(lim);
                let ok_band = if pal.is_light { vec4(0.08, 0.50, 0.24, 0.06) } else { vec4(0.18, 0.80, 0.44, 0.05) };
                self.v_rect(ml, mt, pw, yl - mt, ok_band, None);
                self.v_line(ml, yl, mr, yl, 1.1, pal.txt_pass);
                gate_lbl_info = Some((yl, format!("≥ {:.0} t/s {}", lim, tr(lang, "gate", "门限"))));
            }
        }

        // Dynamic auto-ranged grid ticks (5 ticks each axis)
        for k in 0..=4 {
            let u = k as f64 / 4.0;
            let xv = x_lo + u * (x_hi - x_lo);
            let gx = sx(xv);
            self.v_line(gx, mt, gx, mb, 1.0, pal.border_grid);
            self.txt(cx, safe_clamp(gx - 14.0, ml - 8.0, mr - 26.0), mb + 2.0, pal.txt_dim, &format_axis_tick(x_ax, xv));

            let yv = y_lo + u * (y_hi - y_lo);
            let gy = sy(yv);
            self.v_line(ml, gy, mr, gy, 1.0, pal.border_grid);
            self.txt(cx, ml - 42.0, gy - 5.0, pal.txt_dim, &format_axis_tick(y_ax, yv));
        }
        let dir_lbl = if !x_ax.maximize() {
            tr(lang, "lower better", "越低越好")
        } else {
            tr(lang, "higher better", "越高越好")
        };
        let x_cap = if pw < 250.0 {
            format!("{} ({})", pareto_axis_short(lang, x_ax), dir_lbl)
        } else {
            format!("{} ({})", pareto_axis_label(lang, x_ax), dir_lbl)
        };
        let cap_est_w = text_px_w(&x_cap, 6.2);
        let cap_x = safe_clamp(ml + (pw - cap_est_w) * 0.5, ml, (mr - cap_est_w).max(ml));
        self.txt(
            cx,
            cap_x,
            pr.pos.y + pr.size.y - 13.0,
            pal.txt_muted,
            &x_cap,
        );

        // Strictly monotonic Pareto frontier line
        if st.pareto.frontier_indices.len() >= 2 {
            let fc = pal.txt_pass;
            self.draw_vec.set_color(fc.x, fc.y, fc.z, fc.w);
            for (k, &idx) in st.pareto.frontier_indices.iter().enumerate() {
                let pt = &st.pareto.points[idx];
                let px = sx(pt.metric(x_ax));
                let py = sy(pt.metric(y_ax));
                if k == 0 { self.draw_vec.move_to(px as f32, py as f32); } else { self.draw_vec.line_to(px as f32, py as f32); }
            }
            self.draw_vec.stroke(1.9);
        }

        let mut sel_pos: Option<(f64, f64, String, String)> = None;
        let mut v1_pos: Option<(f64, f64, String)> = None;
        for (i, pt) in st.pareto.points.iter().enumerate() {
            let px = sx(pt.metric(x_ax));
            let py = sy(pt.metric(y_ax));
            self.pareto_hits.push((dvec2(px, py), i));

            let dt_col = if pt.dt_hotspot_c <= 6.5 {
                pal.txt_accent
            } else if pt.dt_hotspot_c <= 8.0 {
                pal.txt_warn
            } else {
                pal.txt_fail
            };

            if pt.is_selected {
                let ac = pal.txt_accent;
                self.v_line(px, mt, px, mb, 1.0, vec4(ac.x, ac.y, ac.z, 0.35));
                self.v_line(ml, py, mr, py, 1.0, vec4(ac.x, ac.y, ac.z, 0.35));
                self.v_circle(px, py, 8.5, Some(vec4(ac.x, ac.y, ac.z, 0.22)), Some((ac, 1.8)));
                self.v_circle(px, py, 3.8, Some(vec4(1.0, 1.0, 1.0, 1.0)), Some((ac, 1.5)));
                sel_pos = Some((
                    px,
                    py,
                    format!("{}: {} ★", st.active_branch, pt.id),
                    format!("¥{:.0} · {:.0}t/s · +{:.1}°C", pt.bom_rmb, pt.tps_5fps, pt.dt_hotspot_c),
                ));
            } else if pt.is_baseline_v1 {
                let vy = safe_clamp(py - 4.0, mt + 6.0, mb - 6.0);
                let fc = pal.txt_fail;
                self.v_circle(px, vy, 5.5, Some(vec4(fc.x, fc.y, fc.z, 0.22)), Some((fc, 1.4)));
                self.v_line(px - 3.0, vy - 3.0, px + 3.0, vy + 3.0, 1.5, fc);
                self.v_line(px + 3.0, vy - 3.0, px - 3.0, vy + 3.0, 1.5, fc);
                v1_pos = Some((px, vy, format!("¥{:.0} · {:.0}t/s · {:.1}µm", pt.bom_rmb, pt.tps_5fps, pt.bow_um)));
            } else if pt.on_pareto_frontier {
                let ring = if pal.is_light { vec4(0.06, 0.12, 0.22, 0.90) } else { vec4(0.92, 0.97, 1.0, 1.0) };
                self.v_circle(px, py, 4.2, Some(dt_col), Some((ring, 1.1)));
            } else if pt.all_hw_gates_pass && !pt.ppl_pass {
                self.v_circle(px, py, 4.0, None, Some((pal.txt_warn, 1.5)));
            } else if pt.all_hw_gates_pass {
                self.v_circle(px, py, 3.3, Some(dt_col), None);
            } else {
                self.v_circle(px, py, 2.7, None, Some((vec4(dt_col.x, dt_col.y, dt_col.z, 0.55), 1.0)));
            }
        }

        // Auto-sized non-overflowing HUD Callouts (panic-proof at any pane width!)
        let mut sel_box: Option<(f64, f64, f64, f64)> = None;
        if let Some((px, py, l1, l2)) = sel_pos {
            let bw = safe_clamp(text_px_w(&l1, 6.8).max(text_px_w(&l2, 6.8)) + 16.0, 96.0, (pw - 12.0).max(96.0));
            let bx = if px + bw + 14.0 < mr { px + 10.0 } else { (px - bw - 10.0).max(ml + 4.0) };
            let by = safe_clamp(py + 6.0, mt + 4.0, mb - 38.0);
            sel_box = Some((bx, by, bw, 32.0));
            self.hud_rbox(bx, by, bw, 32.0, 4.0, pal.bg_hud, pal.txt_accent);
            self.txt(cx, bx + 6.0, by + 3.0, pal.txt_primary, &l1);
            self.txt(cx, bx + 6.0, by + 17.0, pal.txt_pass, &l2);
        }
        if let Some((yl, gate_lbl_full)) = gate_lbl_info {
            let mut gate_lbl = gate_lbl_full;
            let mut gw = text_px_w(&gate_lbl, 6.8);
            let left_hits_sel = sel_box.map_or(false, |(bx, by, bw, bh)| {
                bx < ml + gw + 18.0 && (bx + bw) > ml && by < yl + 20.0 && (by + bh) > yl - 4.0
            });
            let (gx, gy) = if left_hits_sel {
                if let Some((bx, by, bw, _)) = sel_box {
                    if mr - (bx + bw) < gw + 12.0 {
                        gate_lbl = format!("≥ {:.0} t/s", st.params.constraints.min_skydive_tps);
                        gw = text_px_w(&gate_lbl, 6.8);
                    }
                    let y_top = (yl - 15.0).min(by - 14.0).max(mt + 4.0);
                    ((mr - gw - 6.0).max(ml + 6.0), y_top)
                } else {
                    ((mr - gw - 6.0).max(ml + 6.0), (yl - 15.0).max(mt + 4.0))
                }
            } else {
                (ml + 6.0, (yl + 4.0).min(mb - 14.0))
            };
            self.txt(cx, gx, gy, pal.txt_pass, &gate_lbl);
        }
        if let Some((vx, vy, sub)) = v1_pos {
            let l1 = "main: V1-6H";
            let bw = safe_clamp(text_px_w(l1, 6.8).max(text_px_w(&sub, 6.8)) + 16.0, 96.0, (pw - 12.0).max(96.0));
            let bx = safe_clamp(vx - bw - 6.0, ml + 4.0, mr - bw - 4.0);
            let by = safe_clamp(vy - 34.0, mt + 4.0, mb - 34.0);
            let v1_bg = if pal.is_light { vec4(0.996, 0.945, 0.945, 0.96) } else { vec4(0.11, 0.06, 0.08, 0.94) };
            let v1_br = if pal.is_light { vec4(0.86, 0.42, 0.42, 1.0) } else { vec4(0.60, 0.20, 0.24, 1.0) };
            self.hud_rbox(bx, by, bw, 29.0, 4.0, v1_bg, v1_br);
            self.txt(cx, bx + 6.0, by + 2.0, pal.txt_fail, l1);
            self.txt(cx, bx + 6.0, by + 15.0, pal.txt_secondary, &sub);
        }

        // Live Pareto Scatter Point Hover Tooltip (`D4` craft enhancement)
        if let Some(hidx) = self.hovered_pareto {
            if let Some(pt) = st.pareto.points.get(hidx) {
                let hx = sx(pt.metric(x_ax));
                let hy = sy(pt.metric(y_ax));
                self.v_circle(hx, hy, 7.2, None, Some((pal.txt_accent, 1.6)));
                let hl1 = format!(
                    "{}: {} ({})",
                    tr(lang, "Hover", "悬停"),
                    pt.id,
                    if pt.all_hw_gates_pass { tr(lang, "PASS", "通过") } else { tr(lang, "GATE FAIL", "未达标") }
                );
                let hl2 = format!("¥{:.0} · {:.0}t/s · +{:.1}°C · {:.1}µm", pt.bom_rmb, pt.tps_5fps, pt.dt_hotspot_c, pt.bow_um);
                let hbw = safe_clamp(text_px_w(&hl1, 6.8).max(text_px_w(&hl2, 6.8)) + 16.0, 124.0, (pw - 12.0).max(124.0));
                let hbx = safe_clamp(hx + 10.0, ml + 4.0, mr - hbw - 4.0);
                let hby = safe_clamp(hy - 36.0, mt + 4.0, mb - 34.0);
                self.hud_rbox(hbx, hby, hbw, 31.0, 4.0, pal.bg_hud, pal.txt_accent);
                self.txt(cx, hbx + 6.0, hby + 2.5, pal.txt_primary, &hl1);
                self.txt(cx, hbx + 6.0, hby + 16.0, pal.txt_cyan, &hl2);
            }
        }

        // Compact Top-Right Legend
        if pw > 280.0 {
            let lx = mr - 156.0;
            let ly = mt + 6.0;
            self.hud_rbox(lx, ly, 150.0, 46.0, 4.0, pal.bg_hud, pal.border_card);
            self.txt(cx, lx + 7.0, ly + 4.0, pal.txt_pass, tr(lang, "● Feasible Pareto", "● 可行帕累托解"));
            self.txt(cx, lx + 7.0, ly + 17.0, pal.txt_warn, tr(lang, "○ Q1 W4 (ΔPPL)", "○ Q1 W4 (精度告警)"));
            self.txt(cx, lx + 7.0, ly + 30.0, pal.txt_muted, tr(lang, "○ Infeasible gate", "○ 未满足约束"));
        }
    }

    // -------------------------------------------------------------------------
    // PHYSICAL 2D FLOORPLAN (TRUE 0.5x..20x Optical Zoom + Pan + BoxZoom + Ruler!)
    // -------------------------------------------------------------------------
    fn draw_2d_floorplan(&mut self, cx: &mut Cx2d, st: &StudioState, r: Rect, compact: bool) {
        let pal = self.pal();
        let lang = st.layout.lang;
        let is_max = st.maximized_pane == Some(PaneId::CadTwin);
        self.v_rect(r.pos.x, r.pos.y, r.size.x, r.size.y, pal.bg_cad, None);
        self.hdr_rects.push((PaneId::CadTwin, Rect { pos: r.pos, size: dvec2(r.size.x, 22.0) }));

        let ruler_l = 34.0;
        let ruler_t = 22.0;
        let right_margin = if compact { 62.0 } else { 276.0 };
        let vp = Rect {
            pos: dvec2(r.pos.x + ruler_l, r.pos.y + ruler_t),
            size: dvec2((r.size.x - ruler_l - right_margin).max(120.0), (r.size.y - ruler_t - 10.0).max(120.0)),
        };
        self.die_2d_vp = vp;

        let fit_sz = (vp.size.x.min(vp.size.y) * 0.88).max(140.0);
        self.die_2d_fit_sz = fit_sz;
        let zoom = st.zoom.clamp(0.5, 20.0);
        let sz = fit_sz * zoom; // NO UPPER CLAMP — TRUE 0.5x..20x OPTICAL ZOOM!
        let vp_cx = vp.pos.x + vp.size.x * 0.5;
        let vp_cy = vp.pos.y + vp.size.y * 0.5;
        let ox = vp_cx - sz * 0.5 + st.pan_2d.0 * fit_sz * zoom;
        let oy = vp_cy - sz * 0.5 + st.pan_2d.1 * fit_sz * zoom;
        self.die_2d_rect = Rect { pos: dvec2(ox, oy), size: dvec2(sz, sz) };

        let die_side_mm = (st.params.base_area_mm2 as f64).sqrt();
        let active_z = st.die_z.min(st.sol.thermal.num_z - 1);
        let vp_x1 = vp.pos.x + vp.size.x;
        let vp_y1 = vp.pos.y + vp.size.y;

        // Dark silicon die substrate under the scientific heatmap so Inferno/Viridis + block text keep >=8:1 contrast even on Daylight Light viewport!
        self.v_rect_clipped(vp, ox, oy, sz, sz, vec4(0.06, 0.08, 0.12, 1.0), None);

        // 16x16 real solved heatmap cells strictly clipped to `vp`!
        let hn = 16usize;
        let cell = sz / hn as f64;
        for gy in 0..hn {
            for gx in 0..hn {
                let (_, u) = sample_overlay_norm(st, gx, gy, active_z);
                let col = overlay_color(st.overlay, u, 0.78);
                self.v_rect_clipped(vp, ox + gx as f64 * cell, oy + gy as f64 * cell, cell + 0.5, cell + 0.5, col, None);
            }
        }
        let die_outline = if pal.is_light { vec4(0.18, 0.25, 0.36, 0.95) } else { vec4(0.45, 0.56, 0.72, 0.95) };
        self.v_rect_clipped(vp, ox, oy, sz, sz, vec4(0.0, 0.0, 0.0, 0.0), Some(die_outline));

        self.base_block_rects.clear();
        if active_z == 0 {
            // Dynamic Base Logic Die 8-Block Floorplan driven by actual base_area_mm2 & effective_mac_area_mm2!
            let total_a = st.params.base_area_mm2 as f64;
            let mac_a = st.params.effective_mac_area_mm2();
            let sram_a = st.params.effective_sram_area_mm2();
            let io_a = (total_a * 0.107).max(28.0);
            let rtr_a = (total_a * 0.084).max(20.0);
            let noc_a = (total_a * 0.084).max(20.0);
            let phy_a = (total_a * 0.080).max(24.0);
            let cpu_a = (total_a * 0.049).max(16.0);
            let pdn_a = (total_a - mac_a - sram_a - io_a - rtr_a - noc_a - phy_a - cpu_a).max(12.0);
            let mac_w_frac = (0.34 + (mac_a / total_a) * 0.60).clamp(0.32, 0.58);
            let mac_x0 = 0.50 - mac_w_frac * 0.5;
            let left_w = (mac_x0 - 0.04).max(0.14);
            let right_x = mac_x0 + mac_w_frac + 0.02;
            let right_w = (0.98 - right_x).max(0.14);

            let mac_lbl = format!("{} MAC ({})", st.params.effective_mac_label(), st.params.logic_node.code());
            let mac_sub = format!("{:.0}mm² · {:.0}MHz", mac_a, st.params.clock_mhz);
            let sram_lbl = format!("{} MiB SRAM", st.params.memory.sram_mb);
            let sram_sub = format!("{:.0}mm² · {}", sram_a, if st.params.uep == UepPlacement::CoolSramPerimeter { "UEP Cool" } else { "SRAM" });
            let (phy_lbl, phy_sub) = if st.params.memory.ssd_gb > 0 {
                (
                    "LPDDR/NVMe I/O".to_string(),
                    format!("{}G RAM · {}G SSD", st.params.memory.sdram_gb, st.params.memory.ssd_gb),
                )
            } else {
                (
                    "LPDDR5X PHY".to_string(),
                    format!("{}GB · {:.0}GB/s", st.params.memory.sdram_gb, st.params.memory.sdram_bw_gbs),
                )
            };
            let blocks: [(String, String, f64, f64, f64, f64, Vec4); 8] = [
                (sram_lbl, sram_sub, 0.02, 0.02, 0.96, 0.24, vec4(0.08, 0.48, 0.72, 0.34)),
                (mac_lbl, mac_sub, mac_x0, 0.28, mac_w_frac, 0.40, vec4(0.95, 0.46, 0.16, 0.36)),
                ("ROM Vert I/O".into(), format!("{:.0}mm² · {:.1}µm", io_a, st.sol.tile.bond_pitch_um), 0.02, 0.28, left_w, 0.40, vec4(0.22, 0.70, 0.48, 0.28)),
                ("Router/GDN".into(), format!("{:.0}mm² · {}L", rtr_a, st.params.model.num_layers), right_x, 0.28, right_w, 0.21, vec4(0.45, 0.56, 0.92, 0.30)),
                ("NoC Mesh".into(), format!("{:.0}mm² · {}", noc_a, st.params.tsv.code()), right_x, 0.51, right_w, 0.17, vec4(0.32, 0.66, 0.84, 0.28)),
                (phy_lbl, phy_sub, 0.02, 0.70, 0.44, 0.28, vec4(0.62, 0.44, 0.88, 0.28)),
                ("CPU/DMA/BIST".into(), format!("{:.0}mm² · Ctrl", cpu_a), 0.48, 0.70, 0.26, 0.28, vec4(0.24, 0.58, 0.66, 0.28)),
                ("PDN & Spare".into(), format!("{:.0}mm² · C4", pdn_a), 0.76, 0.70, 0.22, 0.28, vec4(0.76, 0.56, 0.20, 0.28)),
            ];
            for (name, sub, bx, by, bw, bh, col) in blocks {
                let x = ox + bx * sz;
                let y = oy + by * sz;
                let w = bw * sz;
                let h = bh * sz;
                let r_blk = Rect { pos: dvec2(x, y), size: dvec2(w, h) };
                self.base_block_rects.push((name.clone(), r_blk));
                let is_sel = st.selected_block.as_deref() == Some(name.as_str());
                let stroke = if is_sel {
                    vec4(0.22, 0.78, 1.0, 1.0)
                } else {
                    vec4(0.75, 0.86, 0.98, 0.65)
                };
                self.v_rect_clipped(vp, x, y, w, h, col, Some(stroke));
                let avail_w = ((x + w).min(vp_x1) - (x + 5.0) - 4.0).max(0.0);
                if x + 5.0 >= vp.pos.x && avail_w > 24.0 && y + 6.0 >= vp.pos.y && y + 18.0 <= vp_y1 {
                    let max_n = (avail_w / 7.6).floor().max(0.0) as usize;
                    if max_n >= 3 {
                        let disp_name: String = if name.chars().count() > max_n {
                            let cut = max_n.saturating_sub(1);
                            format!("{}…", name.chars().take(cut).collect::<String>())
                        } else {
                            name.clone()
                        };
                        self.bold(cx, x + 5.0, y + 5.0, vec4(0.95, 0.98, 1.0, 1.0), &disp_name);
                    }
                    if h > 34.0 && avail_w > 34.0 && y + 32.0 <= vp_y1 {
                        let max_s = (avail_w / 6.9).floor().max(0.0) as usize;
                        if max_s >= 4 {
                            let disp_sub: String = if sub.chars().count() > max_s {
                                let cut = max_s.saturating_sub(1);
                                format!("{}…", sub.chars().take(cut).collect::<String>())
                            } else {
                                sub.clone()
                            };
                            self.txt(cx, x + 5.0, y + 20.0, vec4(0.78, 0.86, 0.95, 1.0), &disp_sub);
                        }
                    }
                }
            }
        } else {
            // ROM Tier D0..D(H-1): 1..=4 Quadrant Tiles x 16 Sub-Banks + Dynamic TSV Islands + Dynamic UEP!
            let sample = sample_timecursor(&st.sol, st.time_cursor);
            let die_idx = active_z - 1;
            let n_quads = st.params.effective_rom_quadrants();
            let qsz = sz * 0.5;
            for ty in 0..2usize {
                for tx in 0..2usize {
                    let tile_id = ty * 2 + tx;
                    let qx = ox + tx as f64 * qsz + 4.0;
                    let qy = oy + ty as f64 * qsz + 4.0;
                    let qw = (qsz - 8.0).max(8.0);
                    if tile_id >= n_quads {
                        self.v_rect_clipped(vp, qx, qy, qw, qw, vec4(0.04, 0.055, 0.085, 0.65), Some(vec4(0.32, 0.38, 0.48, 0.35)));
                        if qx + 10.0 >= vp.pos.x && qx + 80.0 <= vp_x1 && qy + 10.0 >= vp.pos.y && qy + 24.0 <= vp_y1 {
                            self.txt(cx, qx + 8.0, qy + 8.0, vec4(0.55, 0.64, 0.76, 0.95), &format!("T{tile_id} ({})", tr(lang, "Unpopulated", "未配置")));
                        }
                        continue;
                    }
                    self.v_rect_clipped(vp, qx, qy, qw, qw, vec4(0.0, 0.0, 0.0, 0.0), Some(vec4(0.80, 0.88, 0.98, 0.42)));

                    let bw = qw / 4.0;
                    for b in 1..4 {
                        let lx = qx + b as f64 * bw;
                        if lx > vp.pos.x && lx < vp_x1 {
                            self.v_line(lx, qy.max(vp.pos.y), lx, (qy + qw).min(vp_y1), 0.7, vec4(0.68, 0.78, 0.92, 0.24));
                        }
                        let ly = qy + b as f64 * bw;
                        if ly > vp.pos.y && ly < vp_y1 {
                            self.v_line(qx.max(vp.pos.x), ly, (qx + qw).min(vp_x1), ly, 0.7, vec4(0.68, 0.78, 0.92, 0.24));
                        }
                    }

                    // Highlight active ROM bank: when Scope is visible, decode live from Scope `rom_addr` on `die_idx`!
                    // Otherwise highlight from TimeCursor ONLY when `die_idx == sample.active_die`!
                    let scope_bank_hi: Option<(usize, usize, bool, String)> = if st.is_scope_visible() {
                        st.scope_session.as_ref().and_then(|sess| {
                            let ca = safe_clamp(st.scope_cursor_a_ns, 0.0, sess.t_end_ns.max(1.0));
                            let sd = sess.channels.iter().find(|c| c.id.contains("active_die"))
                                .and_then(|c| c.digital_at_ns(ca)).and_then(|d| d.u64_val)? as usize;
                            if sd != die_idx {
                                return None;
                            }
                            let addr = sess.channels.iter().find(|c| c.id.contains("rom_addr"))
                                .and_then(|c| c.digital_at_ns(ca)).and_then(|d| d.u64_val).unwrap_or(0);
                            let ecc_hit = sess.channels.iter().find(|c| c.id.contains("bch_err"))
                                .and_then(|c| c.digital_at_ns(ca)).map(|d| d.is_alert).unwrap_or(false);
                            let s_tile = ((addr >> 6) & 0x3) as usize;
                            let s_bank = ((addr >> 2) & 0xF) as usize;
                            Some((s_tile, s_bank, ecc_hit, if ecc_hit { "ECC!".into() } else { format!("B{s_bank}") }))
                        })
                    } else if die_idx == sample.active_die {
                        Some((sample.active_tile, sample.active_bank, false, format!("B{}", sample.active_bank)))
                    } else {
                        None
                    };
                    if let Some((htile, hbank, is_ecc, b_lbl)) = scope_bank_hi {
                        if tile_id == htile {
                            let br = hbank / 4;
                            let bc = hbank % 4;
                            let abx = qx + bc as f64 * bw + 1.5;
                            let aby = qy + br as f64 * bw + 1.5;
                            let (fc, sc) = if is_ecc {
                                (vec4(0.96, 0.28, 0.32, 0.44), vec4(1.0, 0.46, 0.46, 1.0))
                            } else {
                                (vec4(0.22, 0.74, 0.97, 0.36), vec4(0.22, 0.74, 0.97, 1.0))
                            };
                            self.v_rect_clipped(vp, abx, aby, bw - 3.0, bw - 3.0, fc, Some(sc));
                            if abx + 4.0 >= vp.pos.x && abx + 36.0 <= vp_x1 && aby + 4.0 >= vp.pos.y && aby + 22.0 <= vp_y1 {
                                self.bold(cx, abx + 5.0, aby + 4.0, vec4(1.0, 1.0, 1.0, 1.0), &b_lbl);
                                if !st.is_scope_visible() && bw > 40.0 && aby + 34.0 <= vp_y1 {
                                    self.txt(cx, abx + 5.0, aby + 19.0, vec4(0.55, 0.86, 1.0, 1.0), &format!("L{}", sample.layer_idx + 1));
                                }
                            }
                        }
                    }

                    let tag_x = if tx == 0 { qx + 4.0 } else { qx + qw - 78.0 };
                    let uep_bot = st.params.uep == UepPlacement::CoolSramPerimeter;
                    // Keep bottom tile tags T2/T3 strictly above the UEP Cool Perimeter bar even in docked split-screen!
                    let tag_y = if ty == 0 {
                        qy + 4.0
                    } else if uep_bot {
                        (qy + qw - 42.0).max(qy + 4.0)
                    } else {
                        qy + qw - 22.0
                    };
                    if tag_x >= vp.pos.x && tag_x + 76.0 <= vp_x1 && tag_y >= vp.pos.y && tag_y + 18.0 <= vp_y1 {
                        self.hud_rbox(tag_x, tag_y, 74.0, 16.0, 2.0, vec4(0.04, 0.055, 0.085, 0.88), vec4(0.18, 0.24, 0.35, 1.0));
                        self.txt(cx, tag_x + 5.0, tag_y + 2.0, vec4(0.86, 0.91, 0.98, 1.0), &format!("T{} · D{}", tile_id, die_idx));
                    }
                }
            }

            // Projected Base MAC Core Footprint (sized dynamically from effective_mac_area_mm2!)
            let mac_frac = (st.params.effective_mac_area_mm2() / st.params.base_area_mm2 as f64).sqrt().clamp(0.26, 0.65);
            let mc = sz * mac_frac;
            let mcx = ox + (sz - mc) * 0.5;
            let mcy = oy + (sz - mc) * 0.5;
            self.v_rect_clipped(vp, mcx, mcy, mc, mc, vec4(0.95, 0.36, 0.22, 0.14), Some(vec4(1.0, 0.62, 0.30, 0.90)));
            let lbl_x = mcx + mc * 0.5 - 66.0;
            let lbl_y = mcy + mc * 0.5 - 15.0;
            if lbl_x >= vp.pos.x && lbl_x + 132.0 <= vp_x1 && lbl_y >= vp.pos.y && lbl_y + 30.0 <= vp_y1 {
                self.hud_rbox(lbl_x, lbl_y, 132.0, 30.0, 3.0, vec4(0.06, 0.07, 0.11, 0.92), vec4(0.84, 0.48, 0.20, 1.0));
                self.bold(cx, lbl_x + 7.0, lbl_y + 2.0, vec4(1.0, 0.84, 0.66, 1.0), &format!("Base {} MAC", st.params.effective_mac_label()));
                self.txt(cx, lbl_x + 7.0, lbl_y + 16.0, vec4(0.96, 0.66, 0.16, 1.0), &format!("{:.1}°C · {:.1}mV", st.sol.thermal.t_peak_c, st.sol.circuit.pdn.peak_ir_mv));
            }

            // Dynamic Copper TSV Islands (Central=1 trunk, SemiDist=2x2, Dist16=4x4)
            let isz = (8.0 * zoom.sqrt()).clamp(6.0, 22.0);
            match st.params.tsv {
                TsvTopology::Central => {
                    self.v_rect_clipped(vp, ox + sz * 0.5 - isz * 1.4, oy + sz * 0.5 - isz * 1.4, isz * 2.8, isz * 2.8, vec4(0.05, 0.08, 0.13, 0.92), Some(vec4(0.95, 0.58, 0.22, 0.98)));
                }
                TsvTopology::SemiDist => {
                    for r_i in 0..2 {
                        for c_i in 0..2 {
                            let tx = ox + (c_i as f64 + 0.5) * (sz * 0.5);
                            let ty = oy + (r_i as f64 + 0.5) * (sz * 0.5);
                            self.v_rect_clipped(vp, tx - isz * 0.8, ty - isz * 0.8, isz * 1.6, isz * 1.6, vec4(0.05, 0.08, 0.13, 0.95), Some(vec4(0.92, 0.70, 0.26, 0.95)));
                        }
                    }
                }
                TsvTopology::Dist16 => {
                    for r_i in 0..4 {
                        for c_i in 0..4 {
                            let tx = ox + (c_i as f64 + 0.5) * (sz * 0.25);
                            let ty = oy + (r_i as f64 + 0.5) * (sz * 0.25);
                            self.v_rect_clipped(vp, tx - isz * 0.5, ty - isz * 0.5, isz, isz, vec4(0.05, 0.08, 0.13, 0.95), Some(vec4(0.92, 0.70, 0.26, 0.95)));
                        }
                    }
                }
            }

            // Dynamic UEP Placement Indicator (responsive text width so zero right-edge overflow in split-screen!)
            if st.params.uep == UepPlacement::CoolSramPerimeter {
                let uy = oy + sz - 22.0;
                if uy >= vp.pos.y && uy + 18.0 <= vp_y1 {
                    let ux0 = (ox + 6.0).max(vp.pos.x + 2.0);
                    let ux1 = (ox + sz - 6.0).min(vp_x1 - 2.0);
                    let uw = ux1 - ux0;
                    if uw > 80.0 {
                        let uep_txt = if uw >= 330.0 {
                            format!("UEP Cool Perimeter · {:.1}°C · Pitch {:.1}µm", st.sol.thermal.t_uep_avg_c, st.sol.tile.bond_pitch_um)
                        } else if uw >= 180.0 {
                            format!("UEP Cool · {:.1}°C · {:.1}µm", st.sol.thermal.t_uep_avg_c, st.sol.tile.bond_pitch_um)
                        } else {
                            format!("UEP {:.1}°C", st.sol.thermal.t_uep_avg_c)
                        };
                        self.hud_rbox(ux0, uy, uw, 17.0, 2.5, vec4(0.06, 0.18, 0.28, 0.90), vec4(0.22, 0.74, 0.97, 0.85));
                        self.txt(cx, ux0 + 6.0, uy + 2.5, vec4(0.75, 0.92, 1.0, 1.0), &uep_txt);
                    }
                }
            } else {
                // OverMacCore warning ring
                self.v_rect_clipped(vp, mcx - 4.0, mcy - 4.0, mc + 8.0, mc + 8.0, vec4(0.95, 0.25, 0.25, 0.12), Some(vec4(0.98, 0.36, 0.36, 0.95)));
            }

            // Unified Cross-Probe Banner: Scope wins when Scope is open (1:1 die_z coherence!), else TimeCursor!
            if st.is_scope_visible() {
                if let Some(sess) = &st.scope_session {
                    let ca = safe_clamp(st.scope_cursor_a_ns, 0.0, sess.t_end_ns.max(1.0));
                    let fsm = sess.channels.iter().find(|c| c.id.contains("mac_state"))
                        .and_then(|c| c.digital_at_ns(ca).map(|d| c.format_digital_val(d, st.scope_radix)))
                        .unwrap_or_else(|| "ACTIVE".into());
                    let ecc_hit = sess.channels.iter().find(|c| c.id.contains("bch_err"))
                        .and_then(|c| c.digital_at_ns(ca)).map(|d| d.is_alert).unwrap_or(false);
                    let slbl = if ecc_hit {
                        format!("⚡ {} · D{} @ {:.2}ns ({})", tr(lang, "Scope ECC", "示波器 ECC 告警"), die_idx, ca, fsm)
                    } else {
                        format!("〜 {} · D{} @ {:.2}ns ({})", tr(lang, "Scope Cross-Probe", "示波器交叉探针"), die_idx, ca, fsm)
                    };
                    let sw = (text_px_w(&slbl, 7.6) + 26.0).clamp(190.0, (vp.size.x - 16.0).max(190.0));
                    let (bg, br, tc) = if ecc_hit {
                        if pal.is_light {
                            (vec4(0.996, 0.925, 0.925, 0.96), pal.txt_fail, pal.txt_fail)
                        } else {
                            (vec4(0.24, 0.06, 0.08, 0.94), vec4(0.96, 0.36, 0.38, 0.95), vec4(1.0, 0.80, 0.80, 1.0))
                        }
                    } else {
                        (pal.bg_hud, pal.txt_accent, pal.txt_cyan)
                    };
                    self.hud_rbox(vp.pos.x + 8.0, vp.pos.y + 6.0, sw, 18.0, 3.0, bg, br);
                    self.txt(cx, vp.pos.x + 14.0, vp.pos.y + 9.0, tc, &slbl);
                }
            } else if die_idx != sample.active_die {
                let tc_lbl = format!("{} D{} T{} B{}", tr(lang, "TimeCursor active on", "时间游标活跃于"), sample.active_die, sample.active_tile, sample.active_bank);
                let tc_w = (text_px_w(&tc_lbl, 6.8) + 18.0).clamp(180.0, (vp.size.x * 0.72).max(180.0));
                self.hud_rbox(vp.pos.x + 8.0, vp.pos.y + 6.0, tc_w, 18.0, 3.0, pal.bg_hud, pal.border_hud);
                self.txt(cx, vp.pos.x + 14.0, vp.pos.y + 9.0, pal.txt_cyan, &tc_lbl);
            }
        }

        // Spatial Probe Crosshair
        let (px_c, py_c) = st.probe_cell;
        let probe_x = ox + ((px_c as f64 + 0.5) / 16.0) * sz;
        let probe_y = oy + ((py_c as f64 + 0.5) / 16.0) * sz;
        if vp.contains(dvec2(probe_x, probe_y)) {
            self.v_circle(probe_x, probe_y, 7.5, None, Some((vec4(0.22, 0.74, 0.97, 1.0), 1.6)));
            self.v_line(probe_x - 11.0, probe_y, probe_x + 11.0, probe_y, 1.0, vec4(0.22, 0.74, 0.97, 0.80));
            self.v_line(probe_x, probe_y - 11.0, probe_x, probe_y + 11.0, 1.0, vec4(0.22, 0.74, 0.97, 0.80));
        }

        // Interactive Box-Zoom Marquee Overlay
        if self.drag_mode == DragMode::BoxZoom {
            let bx0 = safe_clamp(self.drag_start.x.min(self.drag_cur.x), vp.pos.x, vp_x1);
            let by0 = safe_clamp(self.drag_start.y.min(self.drag_cur.y), vp.pos.y, vp_y1);
            let bx1 = safe_clamp(self.drag_start.x.max(self.drag_cur.x), vp.pos.x, vp_x1);
            let by1 = safe_clamp(self.drag_start.y.max(self.drag_cur.y), vp.pos.y, vp_y1);
            self.hud_rbox(bx0, by0, (bx1 - bx0).max(2.0), (by1 - by0).max(2.0), 1.0, vec4(0.04, 0.52, 1.0, 0.18), vec4(0.22, 0.78, 1.0, 0.98));
        }

        // Interactive 2D Spatial Measurement Ruler (`M`)!
        if let Some(((x0_mm, y0_mm), (x1_mm, y1_mm))) = st.ruler_pts {
            let sx0 = ox + (x0_mm / die_side_mm) * sz;
            let sy0 = oy + (y0_mm / die_side_mm) * sz;
            let sx1 = ox + (x1_mm / die_side_mm) * sz;
            let sy1 = oy + (y1_mm / die_side_mm) * sz;
            let dx_mm = (x1_mm - x0_mm).abs();
            let dy_mm = (y1_mm - y0_mm).abs();
            let dist_mm = (dx_mm * dx_mm + dy_mm * dy_mm).sqrt();
            // Right-angle projection legs + main measurement hypotenuse
            self.hud_line(sx0, sy0, sx1, sy0, 1.0, vec4(0.22, 0.74, 0.97, 0.45));
            self.hud_line(sx1, sy0, sx1, sy1, 1.0, vec4(0.22, 0.74, 0.97, 0.45));
            self.hud_line(sx0, sy0, sx1, sy1, 2.0, vec4(0.28, 0.92, 0.72, 0.98));
            self.hud_rbox(sx0 - 3.5, sy0 - 3.5, 7.0, 7.0, 3.5, vec4(0.28, 0.92, 0.72, 1.0), vec4(0.05, 0.08, 0.12, 1.0));
            self.hud_rbox(sx1 - 3.5, sy1 - 3.5, 7.0, 7.0, 3.5, vec4(0.28, 0.92, 0.72, 1.0), vec4(0.05, 0.08, 0.12, 1.0));
            let mlbl = format!("d={:.2}mm ({:.0}µm) Δx={:.2} Δy={:.2}", dist_mm, dist_mm * 1000.0, dx_mm, dy_mm);
            let mbw = safe_clamp(text_px_w(&mlbl, 7.4) + 22.0, 130.0, (vp.size.x - 16.0).max(130.0));
            let mx = safe_clamp((sx0 + sx1) * 0.5 - mbw * 0.5, vp.pos.x + 6.0, vp_x1 - mbw - 6.0);
            // Auto-offset pill vertically away from die center so it never collides with `Base 16K MAC` label!
            let mid_y = (sy0 + sy1) * 0.5;
            let die_cy = oy + sz * 0.5;
            let raw_my = if (mid_y - die_cy).abs() < 34.0 {
                let above = sy0.min(sy1) - 28.0;
                if above >= vp.pos.y + 6.0 { above } else { sy0.max(sy1) + 10.0 }
            } else {
                mid_y - 24.0
            };
            let my = safe_clamp(raw_my, vp.pos.y + 6.0, vp_y1 - 24.0);
            self.hud_rbox(mx, my, mbw, 20.0, 3.5, vec4(0.04, 0.14, 0.14, 0.95), vec4(0.28, 0.92, 0.72, 0.95));
            self.txt(cx, mx + 7.0, my + 4.0, vec4(0.86, 1.0, 0.94, 1.0), &mlbl);
        }

        // Full-width Right Floating Cross-Probe Readout & Legend (honest Base vs ROM telemetry!)
        if !compact {
            let t_probe = st.sol.thermal.sample_c(px_c, py_c, active_z);
            let ir_probe = st.sol.circuit.pdn.ir_drop_mv[active_z][py_c * 16 + px_c];
            let ber_probe = st
                .sol
                .circuit
                .raw_ber_grid_layers
                .get(active_z)
                .and_then(|g| g.get(py_c * 16 + px_c))
                .copied()
                .unwrap_or_else(|| st.sol.circuit.raw_ber_grid[py_c * 16 + px_c]);
            let x_mm = (px_c as f64 + 0.5) / 16.0 * die_side_mm;
            let y_mm = (py_c as f64 + 0.5) / 16.0 * die_side_mm;

            let pbox_w = 224.0;
            let px_box = r.pos.x + r.size.x - 62.0 - pbox_w;
            let py_box = r.pos.y + 34.0;
            self.hud_rbox(px_box, py_box, pbox_w, 120.0, 5.0, pal.bg_hud, pal.txt_accent);
            let z_name = if active_z == 0 {
                tr(lang, "Base Logic", "底层逻辑").to_string()
            } else {
                format!("{} D{}", tr(lang, "ROM Die", "ROM 芯片"), active_z - 1)
            };
            self.bold(cx, px_box + 9.0, py_box + 7.0, pal.txt_cyan, &format!("{} · {z_name}", tr(lang, "Cross-Probe", "交叉探针")));
            self.txt(cx, px_box + 9.0, py_box + 25.0, pal.txt_secondary, &format!("XY: ({:.2}, {:.2}) mm · {:.1}×", x_mm, y_mm, zoom));
            self.txt(cx, px_box + 9.0, py_box + 41.0, pal.txt_pass, &format!("{}: {:.2}°C · IR: {:.1}mV", tr(lang, "Temp", "温度"), t_probe, ir_probe));
            if active_z == 0 {
                // Honest Base die readout (ZERO ROM BER/ΔVs confusion!)
                let blk = st.selected_block.as_deref().unwrap_or(tr(lang, "Base Floorplan", "底层布局"));
                self.txt(cx, px_box + 9.0, py_box + 57.0, pal.txt_warn, &format!("{}: {}", tr(lang, "Block", "模块"), blk));
                self.txt(cx, px_box + 9.0, py_box + 73.0, pal.txt_secondary, &format!("{}: {:.1}W · {} · {}mm²", tr(lang, "Power", "功耗"), st.sol.timing.p_chip_burst_w, st.params.logic_node.code(), st.params.base_area_mm2));
            } else {
                self.txt(cx, px_box + 9.0, py_box + 57.0, pal.txt_primary, &format!("ΔVs: {:.1}mV · BER: {:.1e}", st.sol.circuit.bitline.dv_sense_strobe_mv, ber_probe));
                self.txt(cx, px_box + 9.0, py_box + 73.0, pal.txt_secondary, &format!("TSV: {} · BEOL {}", st.params.tsv.code(), st.params.beol.code()));
            }
            self.txt(cx, px_box + 9.0, py_box + 95.0, pal.txt_muted, &format!("{}: {} ({})", tr(lang, "Tool", "工具"), cad_tool_label(st.cad_tool, lang), tr(lang, "F=Fit M=Ruler", "F=适配 M=标尺")));

            // Compact Layer Legend Card below Cross-Probe
            let ly_box = py_box + 128.0;
            if ly_box + 104.0 < r.pos.y + r.size.y {
                self.hud_rbox(px_box, ly_box, pbox_w, 102.0, 5.0, pal.bg_hud, pal.border_card);
                self.bold(cx, px_box + 9.0, ly_box + 7.0, pal.txt_primary, &format!("{} ({})", tr(lang, "Physical Stack", "物理堆叠"), st.params.corner.code()));
                self.txt(cx, px_box + 9.0, ly_box + 26.0, pal.txt_cyan, &format!("■ {} ({}L)", st.params.model.name, st.params.model.num_layers));
                self.txt(cx, px_box + 9.0, ly_box + 42.0, pal.txt_warn, &format!("■ {}×{} · {} / {}", st.params.effective_rom_quadrants(), st.params.effective_stack_code(), st.params.logic_node.code(), st.params.beol.code()));
                self.txt(cx, px_box + 9.0, ly_box + 58.0, pal.txt_pass, &format!("■ {} {:.1}µm · {}", tr(lang, "Pitch", "间距"), st.sol.tile.bond_pitch_um, if st.params.via_only_rom { tr(lang, "Via-Only", "单通孔") } else { tr(lang, "Multi-M", "多层金属") }));
                self.txt(cx, px_box + 9.0, ly_box + 74.0, pal.txt_muted, &format!("{} {:.1}×{:.1}mm ({}mm²)", tr(lang, "Die", "裸片"), die_side_mm, die_side_mm, st.params.base_area_mm2));
            }
        }

        // Calibrated Dynamic Millimeter Rulers (live zoom-aware mm coordinates!)
        self.draw_hud.set_color(pal.ruler_bg.x, pal.ruler_bg.y, pal.ruler_bg.z, pal.ruler_bg.w);
        self.draw_hud.rect(r.pos.x as f32, r.pos.y as f32, r.size.x as f32, ruler_t as f32);
        self.draw_hud.fill();
        self.draw_hud.set_color(pal.ruler_bg.x, pal.ruler_bg.y, pal.ruler_bg.z, pal.ruler_bg.w);
        self.draw_hud.rect(r.pos.x as f32, r.pos.y as f32, ruler_l as f32, r.size.y as f32);
        self.draw_hud.fill();
        self.hud_line(r.pos.x, r.pos.y + ruler_t, r.pos.x + r.size.x, r.pos.y + ruler_t, 1.0, pal.border_card);
        self.hud_line(r.pos.x + ruler_l, r.pos.y, r.pos.x + ruler_l, r.pos.y + r.size.y, 1.0, pal.border_card);
        self.txt(cx, r.pos.x + 6.0, r.pos.y + 4.0, pal.txt_dim, "mm");

        // Top & left tick marks spanning visible viewport!
        for k in 0..=5 {
            let u = k as f64 / 5.0;
            let sx_t = vp.pos.x + u * vp.size.x;
            let mm_x = ((sx_t - ox) / sz) * die_side_mm;
            self.txt(cx, safe_clamp(sx_t - 10.0, vp.pos.x, vp_x1 - 24.0), r.pos.y + 4.0, pal.txt_muted, &format!("{mm_x:.1}"));

            let sy_t = vp.pos.y + u * vp.size.y;
            let mm_y = ((sy_t - oy) / sz) * die_side_mm;
            self.txt(cx, r.pos.x + 3.0, safe_clamp(sy_t - 5.0, vp.pos.y, vp_y1 - 12.0), pal.txt_muted, &format!("{mm_y:.1}"));
        }

        // Zoom badge + Maximize button in top-right ruler header + Colorbar
        let used = self.draw_max_btn(cx, PaneId::CadTwin, is_max, r.pos.x + r.size.x, r.pos.y + 2.0);
        self.txt(cx, r.pos.x + r.size.x - used - 52.0, r.pos.y + 4.0, pal.txt_cyan, &format!("{:.1}×", zoom));
        self.draw_colorbar(cx, st, r.pos.x + r.size.x, r.pos.y + 28.0, (r.size.y - 40.0).min(230.0));
    }

    // -------------------------------------------------------------------------
    // VERIFY PERSPECTIVE (Draggable 2x2 Splitters + Maximize + A/B Cursors + 10 Clickable Artifacts)
    // -------------------------------------------------------------------------
    fn draw_verify(&mut self, cx: &mut Cx2d, st: &StudioState, r: Rect) {
        let pal = self.pal();
        let lang = st.layout.lang;
        self.v_rect(r.pos.x, r.pos.y, r.size.x, r.size.y, pal.bg_outer, None);

        // Fullscreen single verify card when maximized!
        if let Some(max_p) = st.maximized_pane {
            let full = Rect { pos: dvec2(r.pos.x + 8.0, r.pos.y + 8.0), size: dvec2(r.size.x - 16.0, r.size.y - 16.0) };
            match max_p {
                PaneId::VerifySpice => { self.draw_verify_spice(cx, st, full); return; }
                PaneId::VerifyPdnBow => { self.draw_verify_irdrop_warpage(cx, st, full); return; }
                PaneId::VerifyBerEcc => { self.draw_verify_ber_cliff(cx, st, full); return; }
                PaneId::VerifyManifest => { self.draw_verify_manifest(cx, st, full); return; }
                _ => {}
            }
        }

        // Top 3-Tier Multi-Fidelity Solver Status Strip (52px)
        let strip_h = 52.0;
        let cw = (r.size.x - 36.0) / 3.0;
        let cy = r.pos.y + 6.0;
        let t0_b = format!("{:.1}ms {}", st.sol.total_solve_us as f64 / 1000.0, tr(lang, "LIVE", "实时"));
        let t1_b = if st.tier1_running {
            tr(lang, "RUNNING", "运行中").into()
        } else if st.calibration.calibrated {
            format!("{}ms {} ✓", st.calibration.last_elapsed_ms, tr(lang, "CAL", "已校准"))
        } else {
            tr(lang, "READY", "就绪").into()
        };
        let t2_b = if st.last_tier2.is_some() { tr(lang, "EXPORTED ✓", "已导出 ✓").into() } else { tr(lang, "GATED", "待签核").into() };

        let compact_strip = cw < 245.0;
        let tier_cards = [
            (
                if compact_strip {
                    tr(lang, "Tier 0 · CTM", "Tier 0 · 实时物理")
                } else {
                    tr(lang, "Tier 0 · Live CTM", "Tier 0 · 实时 CTM 物理场")
                },
                t0_b,
                pal.txt_pass,
                pal.border_card,
                format!("CTM {:.1e}°C · PDN {:.1e}mV", st.sol.thermal.residual_c, st.sol.circuit.pdn.residual_mv),
            ),
            (
                tr(lang, "Tier 1 · Calibration", "Tier 1 · 高精校准"),
                t1_b,
                if st.calibration.calibrated { pal.txt_pass } else { pal.txt_warn },
                if st.calibration.calibrated { pal.txt_pass } else { pal.border_card },
                if let Some(rep) = &st.last_tier1 {
                    let ccx = if rep.used_external_calculix {
                        format!("CCX {:.1}µm", rep.fea_bow_um)
                    } else {
                        format!("FEM {:+.2}°C", rep.thermal_err_c)
                    };
                    let sp = if rep.used_external_ngspice && rep.spice_mc_runs > 0 {
                        if compact_strip {
                            format!("{}MC", rep.spice_mc_runs)
                        } else {
                            format!("BSIM4 {}MC", rep.spice_mc_runs)
                        }
                    } else if rep.used_external_ngspice {
                        format!("ngsp {:.1}mV", rep.spice_dv_sense_mv)
                    } else {
                        format!("MNA {:.1}mV", rep.spice_dv_sense_mv)
                    };
                    let vl = if rep.used_external_verilator && rep.rtl_hw_selftest_pass {
                        "BCH ✓"
                    } else if rep.used_external_verilator {
                        "Verilator ✓"
                    } else {
                        "BCH-MC"
                    };
                    format!("{ccx} · {sp} · {vl}")
                } else {
                    let eng = detect_native_eda_engines();
                    if eng.ccx_version.is_some() || eng.ngspice_version.is_some() || eng.verilator_version.is_some() {
                        format!("{} · {} · {}", eng.ccx_short(), eng.ngspice_short(), eng.verilator_short())
                    } else {
                        tr(lang, "48×48 FEM · 200N SPICE · 10K BCH", "48×48 FEM · 200N SPICE · 万次 BCH").into()
                    }
                },
            ),
            (
                if compact_strip {
                    tr(lang, "Tier 2 · Signoff", "Tier 2 · 流片签核")
                } else {
                    tr(lang, "Tier 2 · Signoff", "Tier 2 · 流片签核包")
                },
                t2_b,
                if st.last_tier2.is_some() { pal.txt_pass } else { pal.txt_warn },
                if st.last_tier2.is_some() { pal.txt_pass } else { pal.txt_warn },
                if let Some(m) = &st.last_tier2 {
                    format!("{} {} + SHA256 -> {}/", m.artifacts.len(), tr(lang, "files", "文件"), m.branch_name)
                } else {
                    "RedHawk-SC · HSPICE · Calibre".into()
                },
            ),
        ];
        let sub_max = ((cw - 20.0) / 6.8).max(16.0) as usize;
        for (i, (title, badge, bcol, sc, sub)) in tier_cards.into_iter().enumerate() {
            let x = r.pos.x + 10.0 + (i as f64) * (cw + 8.0);
            self.v_rbox(x, cy, cw, strip_h - 4.0, 5.0, pal.bg_card, Some(sc));
            self.bold(cx, x + 10.0, cy + 6.0, pal.txt_primary, title);
            let bw = text_px_w(&badge, 6.5) + 12.0;
            self.txt(cx, (x + cw - bw).max(x + 112.0), cy + 7.0, bcol, &badge);
            let sub_clip: String = if sub.chars().count() > sub_max {
                format!("{}…", sub.chars().take(sub_max.saturating_sub(1)).collect::<String>())
            } else {
                sub
            };
            self.txt(cx, x + 10.0, cy + 26.0, pal.txt_muted, &sub_clip);
        }

        // Draggable 2x2 Engineering Verification Grid
        let grid_r = Rect {
            pos: dvec2(r.pos.x + 10.0, r.pos.y + strip_h + 8.0),
            size: dvec2(r.size.x - 20.0, (r.size.y - strip_h - 16.0).max(160.0)),
        };
        let sp = 6.0;
        let fx = st.layout.verify_split_x.clamp(0.28, 0.72);
        let fy = st.layout.verify_split_y.clamp(0.28, 0.72);
        let lw = ((grid_r.size.x - sp) * fx).round();
        let rw = (grid_r.size.x - sp - lw).max(120.0);
        let th = ((grid_r.size.y - sp) * fy).round();
        let bh = (grid_r.size.y - sp - th).max(100.0);

        let p1 = Rect { pos: grid_r.pos, size: dvec2(lw, th) };
        let p2 = Rect { pos: dvec2(grid_r.pos.x + lw + sp, grid_r.pos.y), size: dvec2(rw, th) };
        let p3 = Rect { pos: dvec2(grid_r.pos.x, grid_r.pos.y + th + sp), size: dvec2(lw, bh) };
        let p4 = Rect { pos: dvec2(grid_r.pos.x + lw + sp, grid_r.pos.y + th + sp), size: dvec2(rw, bh) };

        let sp_v = Rect { pos: dvec2(grid_r.pos.x + lw, grid_r.pos.y), size: dvec2(sp, grid_r.size.y) };
        let sp_h = Rect { pos: dvec2(grid_r.pos.x, grid_r.pos.y + th), size: dvec2(grid_r.size.x, sp) };

        self.draw_verify_spice(cx, st, p1);
        self.draw_verify_irdrop_warpage(cx, st, p2);
        self.draw_verify_ber_cliff(cx, st, p3);
        self.draw_verify_manifest(cx, st, p4);

        self.draw_internal_splitter(InternalSplitKind::VerifyX, sp_v, grid_r, true);
        self.draw_internal_splitter(InternalSplitKind::VerifyY, sp_h, grid_r, false);
    }

    fn draw_verify_card(&mut self, cx: &mut Cx2d, pane: PaneId, is_max: bool, r: Rect, title: &str, badge: &str, badge_col: Vec4) -> Rect {
        let pal = self.pal();
        self.v_rbox(r.pos.x, r.pos.y, r.size.x, r.size.y, 5.0, pal.bg_card, Some(if is_max { pal.txt_accent } else { pal.border_card }));
        self.v_rect(r.pos.x + 1.0, r.pos.y + 1.0, (r.size.x - 2.0).max(1.0), 25.0, pal.bg_card_hdr, None);
        self.v_line(r.pos.x, r.pos.y + 26.0, r.pos.x + r.size.x, r.pos.y + 26.0, 1.0, pal.border_card);
        self.hdr_rects.push((pane, Rect { pos: r.pos, size: dvec2(r.size.x, 26.0) }));
        self.bold(cx, r.pos.x + 10.0, r.pos.y + 6.0, pal.txt_primary, title);
        let btn_space = self.draw_max_btn(cx, pane, is_max, r.pos.x + r.size.x, r.pos.y + 4.0);
        let bw = text_px_w(badge, 6.4) + 12.0;
        self.txt(cx, r.pos.x + r.size.x - btn_space - bw, r.pos.y + 7.0, badge_col, badge);
        Rect { pos: dvec2(r.pos.x + 8.0, r.pos.y + 30.0), size: dvec2(r.size.x - 16.0, r.size.y - 36.0) }
    }

    fn draw_verify_spice(&mut self, cx: &mut Cx2d, st: &StudioState, r: Rect) {
        let pal = self.pal();
        let lang = st.layout.lang;
        let bl = &st.sol.circuit.bitline;
        let pass = bl.dv_sense_strobe_mv >= bl.sense_margin_limit_mv;
        let is_max = st.maximized_pane == Some(PaneId::VerifySpice);
        let sp_title = if is_max {
            format!("1. {} ({} vs TT)", tr(lang, "SPICE3 Bitline Transient", "SPICE3 位线瞬态波形"), st.params.corner.code())
        } else {
            format!("1. {} ({})", tr(lang, "SPICE3 Bitline", "SPICE3 位线瞬态"), st.params.corner.code())
        };
        let inner = self.draw_verify_card(
            cx,
            PaneId::VerifySpice,
            is_max,
            r,
            &sp_title,
            &format!("{:.1}mV > 80mV", bl.dv_sense_strobe_mv),
            if pass { pal.txt_pass } else { pal.txt_fail },
        );
        let ml = inner.pos.x + 34.0;
        let mr = inner.pos.x + inner.size.x - 10.0;
        let mt = inner.pos.y + 22.0; // space for A/B cursor readout ribbon!
        let mb = inner.pos.y + inner.size.y - 20.0;
        let pw = (mr - ml).max(80.0);
        let ph = (mb - mt).max(56.0);
        self.spice_plot_rect = Rect { pos: dvec2(ml, mt), size: dvec2(pw, ph) };

        let szoom = if self.spice_x_zoom >= 1.0 { self.spice_x_zoom } else { 1.0 };
        let half_span = (1.0 / szoom).clamp(0.125, 1.0);
        let center = (if self.spice_x_zoom >= 1.0 { self.spice_x_center } else { 1.0 }).clamp(half_span, 2.0 - half_span);
        let t_lo = (center - half_span).max(0.0);
        let t_hi = (center + half_span).min(2.0);
        let t_span = (t_hi - t_lo).max(0.05);

        let sx = |t: f64| ml + ((t - t_lo) / t_span).clamp(0.0, 1.0) * pw;
        let sy = |mv: f64| mt + (1.0 - (mv / 210.0).clamp(0.0, 1.0)) * ph;

        self.v_rect(ml, mt, pw, ph, pal.bg_plot, Some(pal.border_plot));
        let y80 = sy(80.0);
        self.v_rect(ml, y80, pw, mb - y80, vec4(pal.txt_fail.x, pal.txt_fail.y, pal.txt_fail.z, 0.08), None);
        self.v_line(ml, y80, mr, y80, 1.1, pal.txt_fail);
        let lim_lbl = tr(lang, "3σ Limit (80 mV)", "3σ 门限 (80 mV)");
        let lim_w = text_px_w(lim_lbl, 6.8);
        self.txt(cx, (mr - lim_w - 6.0).max(ml + 6.0), (y80 + 5.0).min(mb - 14.0), pal.txt_fail, lim_lbl);

        let matched_t1 = st
            .last_tier1
            .as_ref()
            .filter(|rep| rep.corner_label == st.params.corner.full_label());
        let active_wf: &[(f64, f64)] = matched_t1
            .filter(|rep| rep.spice_waveform_mv.len() >= 2)
            .map(|rep| rep.spice_waveform_mv.as_slice())
            .unwrap_or(bl.waveform_mv.as_slice());
        let wf_48nm: &[(f64, f64)] = matched_t1
            .filter(|rep| rep.spice_waveform_48nm_mv.len() >= 2)
            .map(|rep| rep.spice_waveform_48nm_mv.as_slice())
            .unwrap_or(bl.waveform_48nm_mv.as_slice());
        let act_dv_lbl = matched_t1
            .filter(|rep| rep.used_external_ngspice)
            .map(|rep| rep.spice_dv_sense_mv)
            .unwrap_or(bl.dv_sense_strobe_mv);
        let dv48_lbl = matched_t1
            .filter(|rep| rep.used_external_ngspice && rep.spice_48nm_dv_mv > 1.0)
            .map(|rep| rep.spice_48nm_dv_mv)
            .unwrap_or(bl.dv_sense_48nm_mv);
        let used_ng = matched_t1.map(|r| r.used_external_ngspice).unwrap_or(false);

        let curves: [(&[(f64, f64)], Vec4, f32); 3] = [
            (&bl.waveform_tt_ref_mv, pal.txt_cyan, 1.5),
            (active_wf, pal.txt_pass, 2.2),
            (wf_48nm, pal.txt_fail, 1.5),
        ];
        for (wf, col, sw) in curves {
            if wf.len() < 2 { continue; }
            self.draw_vec.set_color(col.x, col.y, col.z, col.w);
            let mut started = false;
            for seg in wf.windows(2) {
                let (t0, v0) = seg[0];
                let (t1, v1) = seg[1];
                if t1 < t_lo || t0 > t_hi {
                    continue;
                }
                let dt_seg = (t1 - t0).max(1e-9);
                let (ct0, cv0) = if t0 < t_lo {
                    let u = (t_lo - t0) / dt_seg;
                    (t_lo, v0 + (v1 - v0) * u)
                } else {
                    (t0, v0)
                };
                let (ct1, cv1) = if t1 > t_hi {
                    let u = (t_hi - t0) / dt_seg;
                    (t_hi, v0 + (v1 - v0) * u)
                } else {
                    (t1, v1)
                };
                if !started {
                    self.draw_vec.move_to(sx(ct0) as f32, sy(cv0) as f32);
                    started = true;
                } else {
                    self.draw_vec.line_to(sx(ct0) as f32, sy(cv0) as f32);
                }
                self.draw_vec.line_to(sx(ct1) as f32, sy(cv1) as f32);
            }
            if started {
                self.draw_vec.stroke(sw);
            }
        }

        // Interactive A / B Waveform Cursors (`G4.2`)!
        let ta = st.spice_cursor_a_ns.clamp(0.0, 2.0);
        let tb = st.spice_cursor_b_ns.clamp(0.0, 2.0);
        let va = interp_waveform(active_wf, ta);
        let vb = interp_waveform(active_wf, tb);
        let dt = tb - ta;
        let dv = vb - va;
        let slew = if dt.abs() > 1e-4 { dv / dt } else { 0.0 };

        let xa = sx(ta);
        let ya = sy(va);
        let xb = sx(tb);
        let yb = sy(vb);
        self.v_line(xa, mt, xa, mb, 1.4, pal.txt_accent);
        self.v_circle(xa, ya, 4.2, Some(pal.txt_accent), Some((vec4(1.0, 1.0, 1.0, 0.9), 1.0)));
        self.txt(cx, (xa + 3.0).min(mr - 14.0), mt + 3.0, pal.txt_accent, "A");

        self.v_line(xb, mt, xb, mb, 1.4, pal.txt_warn);
        self.v_circle(xb, yb, 4.2, Some(pal.txt_warn), Some((vec4(1.0, 1.0, 1.0, 0.9), 1.0)));
        self.txt(cx, (xb + 3.0).min(mr - 14.0), mt + 3.0, pal.txt_warn, "B");

        // Top A/B Delta Readout Ribbon (auto-compact for narrow 1440x880/1280x800 cards — ZERO overflow!)
        let ab_txt = if pw >= 470.0 {
            format!(
                "A:{:.2}ns({:.1}mV)  B:{:.2}ns({:.1}mV)  Δt={:+.2}ns  ΔV={:+.1}mV ({:.0}mV/ns)",
                ta, va, tb, vb, dt, dv, slew
            )
        } else if pw >= 380.0 {
            format!(
                "A:{:.2}ns({:.0}mV) B:{:.2}ns({:.0}mV) Δt={:+.2}ns ΔV={:+.1}mV",
                ta, va, tb, vb, dt, dv
            )
        } else {
            format!(
                "A:{:.2} B:{:.2}ns · Δt={:+.2}ns · ΔV={:+.1}mV",
                ta, tb, dt, dv
            )
        };
        self.hud_rbox(ml, inner.pos.y + 1.0, pw, 18.0, 3.0, pal.bg_pill, pal.border_card);
        self.txt(cx, ml + 6.0, inner.pos.y + 4.0, pal.txt_primary, &ab_txt);

        // Compact legend inside plot
        if pw > 240.0 {
            let lx = ml + 6.0;
            let ly = mt + 16.0;
            let l_tt = format!("— TT Ref ({:.1}mV)", bl.dv_sense_tt_ref_mv);
            let l_act = if used_ng {
                format!("— ngspice {} ({:.1}mV)", st.params.corner.code(), act_dv_lbl)
            } else {
                format!("— {} ({:.1}mV)", st.params.corner.code(), act_dv_lbl)
            };
            let l_48 = if used_ng {
                format!(
                    "{} ({:.1}mV)",
                    tr(lang, "— 48nm Tight-Pitch Ref", "— 48nm 紧节距对比"),
                    dv48_lbl
                )
            } else {
                format!(
                    "{} ({:.1}mV)",
                    tr(lang, "— 48nm Tight Ref", "— 48nm 紧节距对比"),
                    dv48_lbl
                )
            };
            let lw = text_px_w(&l_tt, 7.0)
                .max(text_px_w(&l_act, 7.0))
                .max(text_px_w(&l_48, 7.0))
                .max(156.0)
                + 18.0;
            self.hud_rbox(lx, ly, lw.min(pw - 12.0), 42.0, 3.0, pal.bg_hud, pal.border_card);
            self.txt(cx, lx + 6.0, ly + 3.0, pal.txt_cyan, &l_tt);
            self.txt(cx, lx + 6.0, ly + 15.0, pal.txt_pass, &l_act);
            self.txt(cx, lx + 6.0, ly + 27.0, pal.txt_fail, &l_48);
        }

        for &mv in &[0.0, 80.0, 160.0] {
            self.txt(cx, ml - 28.0, sy(mv) - 5.0, pal.txt_dim, &format!("{mv:.0}"));
        }
        let foot = if pw >= 410.0 {
            format!("{} {:.1}× ({:.2}..{:.2}ns · {})", tr(lang, "Drag A/B · Wheel X-Zoom", "拖动 A/B · 滚轮 X 缩放"), szoom, t_lo, t_hi, tr(lang, "dbl-clk reset", "双击重置"))
        } else {
            format!("{} {:.1}× ({:.1}..{:.1}ns)", tr(lang, "Drag A/B · Wheel Zoom", "拖动 A/B · 滚轮缩放"), szoom, t_lo, t_hi)
        };
        self.txt(cx, ml + 6.0, mb + 4.0, pal.txt_muted, &foot);
    }

    fn draw_verify_irdrop_warpage(&mut self, cx: &mut Cx2d, st: &StudioState, r: Rect) {
        let pal = self.pal();
        let lang = st.layout.lang;
        let ir_pk = st.sol.circuit.pdn.peak_ir_mv;
        let bow = st.sol.warpage.bow_um;
        let lim_ir = st.params.constraints.max_ir_mv;
        let lim_bow = st.params.constraints.max_bow_um;
        let ok = ir_pk <= lim_ir && bow <= lim_bow;
        let is_max = st.maximized_pane == Some(PaneId::VerifyPdnBow);
        let pdn_title = if is_max {
            format!("2. {} ({}) & {}", tr(lang, "KCL 3D PDN IR", "KCL 3D 供电网络压降"), st.params.corner.code(), tr(lang, "Suhir Bow", "Suhir 翘曲"))
        } else {
            format!("2. {} ({}) & {}", tr(lang, "KCL PDN", "KCL 供电压降"), st.params.corner.code(), tr(lang, "Bow", "翘曲"))
        };
        let inner = self.draw_verify_card(
            cx,
            PaneId::VerifyPdnBow,
            is_max,
            r,
            &pdn_title,
            &format!("{:.1}mV · {:.1}µm", ir_pk, bow),
            if ok { pal.txt_pass } else { pal.txt_fail },
        );

        let hw = (inner.size.x - 16.0) * 0.5;
        let ly = inner.pos.y + 18.0;
        let lh = (inner.size.y - 38.0).max(50.0);

        // Left Sub-Chart: ALL tiers (supports Base + D0..D5 on 6H — removed .min(5)!)
        let lx = inner.pos.x + 6.0;
        self.txt(cx, lx + 4.0, inner.pos.y + 2.0, pal.txt_secondary, tr(lang, "KCL PDN IR/Tier (tick=TT)", "每层 PDN 压降 (刻度=TT)"));
        self.v_rect(lx, ly, hw, lh, pal.bg_plot, Some(pal.border_plot));
        let max_ir = (lim_ir + 8.0).max(ir_pk * 1.20 + 4.0);
        let y_lim = ly + lh * (1.0 - (lim_ir / max_ir).clamp(0.0, 1.0));
        self.v_line(lx, y_lim, lx + hw, y_lim, 1.1, pal.txt_fail);
        let ir_lim_y = if ir_pk > lim_ir {
            (ly + 2.0).min((y_lim - 14.5).max(ly + 2.0))
        } else {
            (y_lim - 14.5).max(ly + 2.0)
        };
        let ir_lim_lbl = format!("{lim_ir:.0}mV {}", tr(lang, "lim", "限值"));
        let ir_lim_w = text_px_w(&ir_lim_lbl, 6.8);
        self.txt(cx, (lx + hw - ir_lim_w - 6.0).max(lx + 4.0), ir_lim_y, pal.txt_fail, &ir_lim_lbl);

        let n_t = st.sol.circuit.pdn.per_tier_peak_mv.len();
        let slot = (hw - 12.0) / n_t.max(1) as f64;
        let tick_col = if pal.is_light { vec4(0.06, 0.10, 0.16, 0.95) } else { vec4(0.94, 0.98, 1.0, 0.95) };
        for i in 0..n_t {
            let v = st.sol.circuit.pdn.per_tier_peak_mv[i];
            let v_tt = st.sol.circuit.pdn.per_tier_tt_ref_mv.get(i).copied().unwrap_or(v);
            let bw = (slot * 0.60).clamp(10.0, 28.0);
            let bx = lx + 8.0 + i as f64 * slot;
            let bh = safe_clamp((v / max_ir) * (lh - 20.0), 3.0, (lh - 20.0).max(4.0));
            let col = if i == 0 { pal.txt_warn } else if v > lim_ir { pal.txt_fail } else { pal.txt_accent };
            self.v_rbox(bx, ly + lh - bh, bw, bh, 2.0, col, None);
            let ytt = ly + lh - safe_clamp((v_tt / max_ir) * (lh - 20.0), 2.0, (lh - 20.0).max(4.0));
            self.v_line(bx - 1.5, ytt, bx + bw + 1.5, ytt, 1.4, tick_col);
            self.txt(cx, bx - 1.0, (ly + lh - bh - 14.0).max(ly + 2.0), pal.txt_primary, &format!("{v:.0}"));
            let lbl = if i == 0 { "B".into() } else { format!("D{}", i - 1) };
            self.txt(cx, bx + 2.0, ly + lh + 3.0, pal.txt_muted, &lbl);
        }

        // Right Sub-Chart: Suhir CTE Warpage
        let rx = lx + hw + 10.0;
        let bow_hdr = if hw < 210.0 {
            format!("{} ({:.1}ppm/K)", tr(lang, "Suhir Bow", "Suhir 翘曲"), st.sol.warpage.alpha_eff_ppm_k)
        } else {
            format!("{} (α_eff {:.1}ppm/K)", tr(lang, "Suhir Bow", "Suhir 热翘曲"), st.sol.warpage.alpha_eff_ppm_k)
        };
        self.txt(cx, rx + 4.0, inner.pos.y + 2.0, pal.txt_secondary, &bow_hdr);
        self.v_rect(rx, ly, hw, lh, pal.bg_plot, Some(pal.border_plot));
        let max_b = (lim_bow * 1.45)
            .max(st.sol.warpage.bow_6h_um * 1.18 + 1.0)
            .max(st.sol.warpage.bow_um * 1.18 + 1.0);
        let y_blim = ly + lh * (1.0 - (lim_bow / max_b).clamp(0.0, 1.0));
        self.v_rect(rx, ly, hw, y_blim - ly, vec4(pal.txt_fail.x, pal.txt_fail.y, pal.txt_fail.z, 0.09), None);
        self.v_line(rx, y_blim, rx + hw, y_blim, 1.1, pal.txt_fail);
        self.txt(cx, rx + 6.0, (y_blim - 14.5).max(ly + 2.0), pal.txt_fail, &format!("{lim_bow:.1}µm {}", tr(lang, "lim", "限值")));

        let eff_h = st.params.effective_stack_layers();
        let mut bows: Vec<(String, f64, usize, Vec4)> = vec![
            ("3H".into(), st.sol.warpage.bow_3h_um, 3, pal.txt_pass),
            ("4H".into(), st.sol.warpage.bow_4h_um, 4, pal.txt_accent),
            ("6H".into(), st.sol.warpage.bow_6h_um, 6, pal.txt_fail),
        ];
        if eff_h != 3 && eff_h != 4 && eff_h != 6 {
            let col = if st.sol.warpage.bow_um <= lim_bow { pal.txt_cyan } else { pal.txt_warn };
            bows.push((st.params.effective_stack_code(), st.sol.warpage.bow_um, eff_h, col));
            bows.sort_by_key(|b| b.2);
        }
        let bslot = (hw - 18.0) / bows.len() as f64;
        for (i, (lbl, val, h_id, col)) in bows.into_iter().enumerate() {
            let bx = rx + 12.0 + i as f64 * bslot;
            let bw = (bslot * 0.62).clamp(16.0, 42.0);
            let bh = safe_clamp((val / max_b) * (lh - 20.0), 4.0, (lh - 20.0).max(5.0));
            let is_cur = eff_h == h_id;
            let stroke = if is_cur { Some(tick_col) } else { None };
            self.v_rbox(bx, ly + lh - bh, bw, bh, 2.5, col, stroke);
            self.txt(cx, bx, (ly + lh - bh - 14.0).max(ly + 2.0), pal.txt_primary, &format!("{val:.1}µm"));
            let x_lbl = if is_cur { format!("{lbl} ★") } else { lbl };
            self.txt(cx, bx + 1.0, ly + lh + 3.0, if is_cur { pal.txt_primary } else { pal.txt_muted }, &x_lbl);
        }
    }

    fn draw_verify_ber_cliff(&mut self, cx: &mut Cx2d, st: &StudioState, r: Rect) {
        let pal = self.pal();
        let lang = st.layout.lang;
        let pass = st.sol.ecc.die_yield_pct >= st.params.constraints.min_ecc_yield_pct;
        let is_max = st.maximized_pane == Some(PaneId::VerifyBerEcc);
        let ber_title = if is_max {
            tr(lang, "3. Thermal-BER → Exact Binomial ECC Yield", "3. 热误码率 → 精确二项分布 ECC 良率")
        } else {
            tr(lang, "3. Thermal-BER → ECC Yield", "3. 热误码率 → ECC 良率")
        };
        let inner = self.draw_verify_card(
            cx,
            PaneId::VerifyBerEcc,
            is_max,
            r,
            ber_title,
            &format!("{:.1e} → {:.2}%", st.sol.circuit.active_raw_ber, st.sol.ecc.die_yield_pct),
            if pass { pal.txt_pass } else { pal.txt_fail },
        );
        let ml = inner.pos.x + 36.0;
        let mr = inner.pos.x + inner.size.x - 10.0;
        let mt = inner.pos.y + 8.0;
        let mb = inner.pos.y + inner.size.y - 20.0;
        let pw = (mr - ml).max(80.0);
        let ph = (mb - mt).max(56.0);

        let sx = |lb: f64| ml + ((lb + 8.0) / 5.0).clamp(0.0, 1.0) * pw;
        let sy = |yp: f64| mt + (1.0 - (yp / 100.0).clamp(0.0, 1.0)) * ph;

        self.v_rect(ml, mt, pw, ph, pal.bg_plot, Some(pal.border_plot));
        for &lb in &[-8.0, -7.0, -6.0, -5.0, -4.0, -3.0] {
            let gx = sx(lb);
            self.v_line(gx, mt, gx, mb, 1.0, pal.border_grid);
            self.txt(cx, gx - 10.0, mb + 3.0, pal.txt_dim, &format!("1e{}", lb as i32));
        }
        for &yp in &[0.0, 50.0, 100.0] {
            self.txt(cx, ml - 32.0, sy(yp) - 5.0, pal.txt_dim, &format!("{yp:.0}%"));
        }

        for &(pick, col) in &[(0usize, pal.txt_fail), (1, pal.txt_pass), (2, pal.txt_cyan)] {
            self.draw_vec.set_color(col.x, col.y, col.z, col.w);
            for (i, &(lb, s_p, b4_p, b6_p)) in st.sol.ecc.yield_cliff.iter().enumerate() {
                let yp = match pick { 0 => s_p, 1 => b4_p, _ => b6_p };
                let px = sx(lb);
                let py = sy(yp);
                if i == 0 { self.draw_vec.move_to(px as f32, py as f32); } else { self.draw_vec.line_to(px as f32, py as f32); }
            }
            self.draw_vec.stroke(1.9);
        }

        let x_tt = sx(st.sol.circuit.uep_raw_ber_tt_ref.max(1e-8).log10());
        let x_act = sx(st.sol.circuit.active_raw_ber.max(1e-8).log10());
        self.v_line(x_tt, mt, x_tt, mb, 1.0, vec4(pal.txt_cyan.x, pal.txt_cyan.y, pal.txt_cyan.z, 0.55));
        self.v_line(x_act, mt, x_act, mb, 1.4, pal.txt_warn);
        self.v_circle(x_act, sy(st.sol.ecc.die_yield_pct), 4.5, Some(pal.txt_pass), Some((pal.txt_warn, 1.5)));

        let l1 = format!("{} BER: {:.1e}", st.params.corner.code(), st.sol.circuit.active_raw_ber);
        let l2 = format!("TT Ref: {:.1e}", st.sol.circuit.uep_raw_ber_tt_ref);
        let l3 = format!("{} → {:.2}%", st.params.ecc.code(), st.sol.ecc.die_yield_pct);
        let bw = safe_clamp(text_px_w(&l1, 6.8).max(text_px_w(&l2, 6.8)).max(text_px_w(&l3, 6.8)) + 16.0, 96.0, (pw - 12.0).max(96.0));
        // Place BER callout in the open curve-free pocket between SEC drop (~1e-6.5) and BCH-4 drop (~1e-4.2)
        let sec_clear_x = sx(-6.45) + 4.0;
        let bch4_clear_r = sx(-4.15) - 4.0;
        let bx = if bch4_clear_r - sec_clear_x >= bw {
            safe_clamp(x_tt - bw * 0.5, sec_clear_x, bch4_clear_r - bw)
        } else {
            safe_clamp(sec_clear_x, ml + 5.0, mr - bw - 5.0)
        };
        let by = safe_clamp(mt + ph * 0.44, mt + 12.0, mb - 46.0);
        self.hud_rbox(bx, by, bw, 42.0, 4.0, pal.bg_hud, pal.txt_warn);
        self.txt(cx, bx + 6.0, by + 3.0, pal.txt_warn, &l1);
        self.txt(cx, bx + 6.0, by + 16.0, pal.txt_cyan, &l2);
        self.txt(cx, bx + 6.0, by + 29.0, pal.txt_pass, &l3);

        self.txt(cx, ml + 6.0, mb - 22.0, pal.txt_fail, "SEC");
        self.txt(cx, (sx(-4.1)).min(mr - 40.0), sy(52.0), pal.txt_pass, "BCH-4");
        self.txt(cx, (sx(-3.75)).min(mr - 38.0), sy(82.0), pal.txt_cyan, "BCH-6");
    }

    fn draw_verify_manifest(&mut self, cx: &mut Cx2d, st: &StudioState, r: Rect) {
        let pal = self.pal();
        let lang = st.layout.lang;
        self.manifest_row_rects.clear();
        let exported = st.last_tier2.is_some();
        let is_max = st.maximized_pane == Some(PaneId::VerifyManifest);
        let title = if is_max {
            tr(lang, "4. Tier-2 Signoff Pack (All 10 Artifacts · Click Any Row to Inspect)", "4. Tier-2 流片签核包 (全部 10 项交付件 · 点击查看)")
        } else {
            tr(lang, "4. Tier-2 Signoff Pack (10 Files)", "4. Tier-2 签核交付包 (10 文件)")
        };
        let badge = if exported { "SHA256 ✓" } else { tr(lang, "PREVIEW", "预览") };
        let inner = self.draw_verify_card(
            cx,
            PaneId::VerifyManifest,
            is_max,
            r,
            title,
            badge,
            if exported { pal.txt_pass } else { pal.txt_warn },
        );

        let c0 = inner.pos.x + 6.0;
        let c1 = inner.pos.x + inner.size.x * 0.52;
        let c2 = inner.pos.x + inner.size.x - 62.0;
        let hy = inner.pos.y + 3.0;
        self.txt(cx, c0, hy, pal.txt_dim, if is_max { tr(lang, "ARTIFACT FILE (CLICK TO VIEW)", "交付件文件 (点击预览)") } else { tr(lang, "ARTIFACT (CLICK)", "交付件 (点击)") });
        self.txt(cx, c1, hy, pal.txt_dim, tr(lang, "ROLE", "用途"));
        self.txt(cx, c2, hy, pal.txt_dim, "SHA256");
        self.v_line(inner.pos.x + 4.0, hy + 13.0, inner.pos.x + inner.size.x - 4.0, hy + 13.0, 1.0, pal.border_card);

        let slug = st.params.model.id.clone();
        let mac_slug = st.params.effective_mac_label().to_ascii_lowercase();
        let rows: Vec<(String, String, String)> = if let Some(m) = &st.last_tier2 {
            // SHOW ALL 10 ARTIFACTS (removed `.take(8)`!)
            m.artifacts
                .iter()
                .map(|a| {
                    let fn_short = if a.filename.len() > 21 && !is_max {
                        format!("{}..", &a.filename[..19])
                    } else {
                        a.filename.clone()
                    };
                    let role_short: String = a.role.chars().take(if is_max { 32 } else { 10 }).collect();
                    (fn_short, role_short, format!("{}..", &a.sha256_hex[..7]))
                })
                .collect()
        } else {
            let pv = tr(lang, "preview", "待导出");
            vec![
                ("tier2_redhawk_sea..".into(), tr(lang, "3DIC Therm", "3DIC 热分析").into(), pv.into()),
                ("power_map_3d.csv".into(), tr(lang, "3D Power", "3D 功耗图").into(), pv.into()),
                ("tier2_hspice_bitl..".into(), tr(lang, "PVT SPICE", "PVT 仿真").into(), pv.into()),
                ("tier2_calibre_3di..".into(), tr(lang, "3DIC DRC", "3DIC 规则").into(), pv.into()),
                (format!("{}_via..", &slug[..slug.len().min(10)]), tr(lang, "1. ROM Msk", "1. ROM 掩模").into(), pv.into()),
                (format!("base_{mac_slug}_sched.."), tr(lang, "2. BaseASM", "2. 底层指令").into(), pv.into()),
                ("layer_phys_addr..".into(), tr(lang, "3. AddrMap", "3. 地址映射").into(), pv.into()),
                ("fpga_rtl_verify..".into(), tr(lang, "4. RTL Vec", "4. RTL 验证").into(), pv.into()),
                ("ppa_yield_signoff..".into(), tr(lang, "5. PPA Rep", "5. PPA 报告").into(), pv.into()),
                ("qat_constraints..".into(), tr(lang, "6. QAT Spc", "6. 量化约束").into(), pv.into()),
            ]
        };

        let rh = ((inner.size.y - 20.0) / rows.len().max(1) as f64).clamp(13.5, 28.0);
        for (i, (fname, role, sha)) in rows.into_iter().enumerate() {
            let ry = hy + 16.0 + i as f64 * rh;
            let row_rect = Rect { pos: dvec2(inner.pos.x + 4.0, ry - 1.0), size: dvec2(inner.size.x - 8.0, rh - 0.5) };
            self.manifest_row_rects.push((i, row_rect));
            let is_sel = st.doc_tab == DocTab::SignoffPack && st.selected_signoff_idx == i;
            if is_sel {
                self.v_rect(row_rect.pos.x, row_rect.pos.y, row_rect.size.x, row_rect.size.y, pal.bg_row_hi, Some(pal.txt_accent));
            } else if i % 2 == 1 {
                self.v_rect(row_rect.pos.x, row_rect.pos.y, row_rect.size.x, row_rect.size.y, pal.bg_row_alt, None);
            }
            self.txt(cx, c0, ry + 0.5, if is_sel { pal.txt_primary } else { pal.txt_cyan }, &fname);
            self.txt(cx, c1, ry + 0.5, pal.txt_muted, &role);
            self.txt(
                cx,
                c2,
                ry + 0.5,
                if exported { pal.txt_pass } else { pal.txt_warn },
                &sha,
            );
        }
    }

    // -------------------------------------------------------------------------
    // V5.0 HERO DEEP-DIVE DOCUMENT RENDERERS (1-Up Focus / 2-Up Split / 4-Up / Zen)
    // -------------------------------------------------------------------------
    fn draw_doc_tab(&mut self, cx: &mut Cx2d, st: &StudioState, tab: DocTab, r: Rect, is_hero: bool) {
        match tab {
            DocTab::PhysicalTwin => {
                match st.view_mode {
                    ViewMode::Floorplan2D => self.draw_2d_floorplan(cx, st, r, false),
                    ViewMode::Exploded25D => {
                        self.draw_iso_stack(cx, st, r, true);
                        if is_hero && r.size.x >= 820.0 {
                            self.draw_hero_cad_hud(cx, st, r);
                        }
                    }
                    ViewMode::Cutaway3D => {
                        self.draw_iso_stack(cx, st, r, false);
                        if is_hero && r.size.x >= 820.0 {
                            self.draw_hero_cad_hud(cx, st, r);
                        }
                    }
                }
            }
            DocTab::ParetoDse => {
                if is_hero && r.size.x >= 820.0 {
                    self.draw_hero_pareto(cx, st, r);
                } else {
                    self.draw_pareto_plot(cx, st, r);
                }
            }
            DocTab::SpiceBitline => {
                if is_hero && r.size.x >= 820.0 {
                    self.draw_hero_spice(cx, st, r);
                } else {
                    self.draw_verify_spice(cx, st, r);
                }
            }
            DocTab::PdnWarpage => {
                if is_hero && r.size.y >= 460.0 {
                    self.draw_hero_pdn_warpage(cx, st, r);
                } else {
                    self.draw_verify_irdrop_warpage(cx, st, r);
                }
            }
            DocTab::BerEcc => {
                if is_hero && r.size.x >= 820.0 {
                    self.draw_hero_ber_ecc(cx, st, r);
                } else {
                    self.draw_verify_ber_cliff(cx, st, r);
                }
            }
            DocTab::MixedScope => {
                self.draw_scope(cx, st, r);
            }
            DocTab::SignoffPack => {
                if r.size.x >= 720.0 {
                    self.draw_hero_signoff_master_detail(cx, st, r);
                } else {
                    self.draw_verify_manifest(cx, st, r);
                }
            }
        }
    }

    /// Floating Cross-Probe + Direct Die-Z Mini-Selector HUD on 3D/2.5D Hero Viewport!
    fn draw_hero_cad_hud(&mut self, cx: &mut Cx2d, st: &StudioState, r: Rect) {
        let pal = self.pal();
        let lang = st.layout.lang;
        let active_z = st.die_z.min(st.sol.thermal.num_z.saturating_sub(1));
        let (px_c, py_c) = (st.probe_cell.0.min(15), st.probe_cell.1.min(15));
        let t_probe = st.sol.thermal.sample_c(px_c, py_c, active_z);
        let ir_probe = st.sol.circuit.pdn.ir_drop_mv[active_z][py_c * 16 + px_c];
        let ber_probe = st
            .sol
            .circuit
            .raw_ber_grid_layers
            .get(active_z)
            .and_then(|g| g.get(py_c * 16 + px_c))
            .copied()
            .unwrap_or_else(|| st.sol.circuit.raw_ber_grid[py_c * 16 + px_c]);

        let tier_peak_ir = st
            .sol
            .circuit
            .pdn
            .per_tier_peak_mv
            .get(active_z)
            .copied()
            .unwrap_or(st.sol.circuit.pdn.peak_ir_mv);
        let pbox_w = 264.0;
        let px_box = r.pos.x + r.size.x - 66.0 - pbox_w;
        let py_box = if st.viewport_layout == ViewportLayout::Zen {
            r.pos.y + 42.0
        } else {
            r.pos.y + 12.0
        };
        self.hud_rbox(px_box, py_box, pbox_w, 134.0, 5.0, pal.bg_hud, pal.txt_accent);
        let z_name = if active_z == 0 {
            tr(lang, "Base Logic Die", "底层算力芯片").to_string()
        } else {
            format!("{} D{}", tr(lang, "ROM Tier", "ROM 堆叠层"), active_z - 1)
        };
        self.bold(cx, px_box + 10.0, py_box + 8.0, pal.txt_cyan, &format!("{} · {z_name}", tr(lang, "3D Telemetry", "3D 实时遥测")));
        self.txt(cx, px_box + 10.0, py_box + 27.0, pal.txt_pass, &format!("{}: {:.1}°C (+{:.1}°C) · {:.1}mV", tr(lang, "Tier", "本层"), t_probe, st.sol.thermal.dt_hotspot_c, tier_peak_ir));
        self.txt(cx, px_box + 10.0, py_box + 44.0, pal.txt_primary, &format!("{} IR: {:.1}mV · Bow: {:.1}µm", tr(lang, "Probe", "探针"), ir_probe, st.sol.warpage.bow_um));
        self.txt(cx, px_box + 10.0, py_box + 61.0, pal.txt_secondary, &format!("ΔVs: {:.1}mV · BER: {:.1e}", st.sol.circuit.bitline.dv_sense_strobe_mv, ber_probe));
        self.txt(cx, px_box + 10.0, py_box + 78.0, pal.txt_warn, &format!("{} · {} · {}", st.params.corner.code(), st.params.beol.code(), st.params.logic_node.code()));
        self.txt(cx, px_box + 10.0, py_box + 96.0, pal.txt_muted, &format!("5fps: {:.0} t/s · BOM: ¥{:.0}", st.sol.timing.skydive_concurrent_tps, st.sol.econ.som_all_in_rmb));
        self.txt(cx, px_box + 10.0, py_box + 114.0, pal.txt_dim, tr(lang, "Drag 360° Orbit · Scroll Zoom", "左键 360° 旋转 · 滚轮缩放"));

        // Direct Clickable Die Z-Stack Mini-Selector right below telemetry HUD (supports full 1H..12H!)
        let h_tiers = st.params.effective_stack_layers().clamp(1, 12);
        let zbox_y = py_box + 144.0;
        let row_step = if h_tiers <= 6 { 22.0 } else { 17.0 };
        let btn_h = if h_tiers <= 6 { 19.0 } else { 15.0 };
        let zbox_h = 30.0 + ((h_tiers + 1) as f64) * row_step;
        if zbox_y + zbox_h < r.pos.y + r.size.y - 12.0 {
            self.hud_rbox(px_box, zbox_y, pbox_w, zbox_h, 5.0, pal.bg_hud, pal.border_card);
            self.bold(cx, px_box + 10.0, zbox_y + 7.0, pal.txt_primary, tr(lang, "Direct Die Z-Stack Selector", "逐层裸片直选 (点击切换)"));
            for z in (0..=h_tiers).rev() {
                let row_i = h_tiers - z;
                let ry = zbox_y + 26.0 + row_i as f64 * row_step;
                let br = Rect { pos: dvec2(px_box + 8.0, ry), size: dvec2(pbox_w - 16.0, btn_h) };
                self.die_z_btn_rects.push((z, br));
                let sel = active_z == z;
                let bg = if sel { pal.bg_row_hi } else { pal.bg_pill };
                let st_c = if sel { pal.txt_accent } else { pal.border_card };
                self.hud_rbox(br.pos.x, br.pos.y, br.size.x, br.size.y, 3.0, bg, st_c);
                let z_t = st.sol.thermal.sample_c(px_c, py_c, z.min(st.sol.thermal.num_z - 1));
                let z_ir = st.sol.circuit.pdn.per_tier_peak_mv.get(z).copied().unwrap_or(0.0);
                let lbl = if z == 0 {
                    format!("B  {}  · {:.1}°C · {:.0}mV", tr(lang, "Base Logic", "底层逻辑"), z_t, z_ir)
                } else {
                    format!("D{} {} · {:.1}°C · {:.0}mV", z - 1, tr(lang, "ROM Tier", "ROM 层"), z_t, z_ir)
                };
                self.txt(cx, br.pos.x + 7.0, br.pos.y + if h_tiers <= 6 { 3.0 } else { 1.5 }, if sel { pal.txt_primary } else { pal.txt_secondary }, &lbl);
            }
        }
    }

    /// Hero 1-Up Pareto Trade-Space (64% Plot + 36% Selected Architecture vs Main Deep-Dive Card!)
    fn draw_hero_pareto(&mut self, cx: &mut Cx2d, st: &StudioState, r: Rect) {
        let pal = self.pal();
        let lang = st.layout.lang;
        self.v_rect(r.pos.x, r.pos.y, r.size.x, r.size.y, pal.bg_outer, None);
        let pad = 8.0;
        let gap = 8.0;
        let lw = ((r.size.x - pad * 2.0 - gap) * 0.64).round();
        let rw = (r.size.x - pad * 2.0 - gap - lw).max(260.0);
        let lr = Rect { pos: dvec2(r.pos.x + pad, r.pos.y + pad), size: dvec2(lw, r.size.y - pad * 2.0) };
        let rr = Rect { pos: dvec2(lr.pos.x + lw + gap, r.pos.y + pad), size: dvec2(rw, r.size.y - pad * 2.0) };

        self.draw_pareto_plot(cx, st, lr);

        // Right Deep-Dive Card: Selected Knee vs Baseline + All 8 Signed Deltas + Cost Breakdown!
        self.v_rbox(rr.pos.x, rr.pos.y, rr.size.x, rr.size.y, 6.0, pal.bg_card, Some(pal.border_card));
        let x0 = rr.pos.x + 12.0;
        let mut y = rr.pos.y + 10.0;
        self.bold(cx, x0, y, pal.txt_primary, tr(lang, "Selected Architecture Deep-Dive", "当前架构深度剖析 (对比基线)"));
        let status_badge = format!("{}/8 {}", st.sol.pass_count, if st.sol.all_pass { tr(lang, "PASS", "通过") } else { tr(lang, "FAIL", "未通过") });
        self.bold(cx, rr.pos.x + rr.size.x - 76.0, y, if st.sol.all_pass { pal.txt_pass } else { pal.txt_fail }, &status_badge);
        y += 22.0;

        // Architecture summary box
        self.v_rbox(x0, y, rr.size.x - 24.0, 56.0, 4.0, pal.bg_plot, Some(pal.border_plot));
        self.bold(cx, x0 + 8.0, y + 6.0, pal.txt_cyan, &format!("{} ({}) · {}", st.active_branch, st.params.model.name, st.params.corner.code()));
        self.txt(cx, x0 + 8.0, y + 23.0, pal.txt_secondary, &format!("{}×{} · {} · {} · {}", st.params.effective_rom_quadrants(), st.params.effective_stack_code(), st.params.quant.code(), st.params.beol.code(), st.params.logic_node.code()));
        self.txt(cx, x0 + 8.0, y + 39.0, pal.txt_muted, &format!("{} @ {:.0}MHz · {} · {}", st.params.effective_mac_label(), st.params.clock_mhz, st.params.ecc.code(), if st.params.via_only_rom { tr(lang, "Via-Only 1×", "单通孔 1×") } else { tr(lang, "Multi-M", "多层金属") }));
        y += 66.0;

        // Full 8-Gate Signed Delta Table
        self.bold(cx, x0, y, pal.txt_secondary, tr(lang, "8-Gate Spec Comparison (vs Baseline)", "8 项设计约束全量余量明细"));
        y += 18.0;
        let c_val = rr.pos.x + rr.size.x * 0.48;
        let c_lim = rr.pos.x + rr.size.x * 0.72;
        self.txt(cx, x0, y, pal.txt_dim, tr(lang, "GATE", "约束门限"));
        self.txt(cx, c_val, y, pal.txt_dim, tr(lang, "CURRENT", "当前值"));
        self.txt(cx, c_lim, y, pal.txt_dim, tr(lang, "SLACK", "余量"));
        self.v_line(x0, y + 14.0, rr.pos.x + rr.size.x - 12.0, y + 14.0, 1.0, pal.border_card);
        y += 18.0;

        let rh = ((rr.size.y - 260.0) / 8.0).clamp(18.0, 30.0);
        for (i, g) in st.sol.gates.iter().enumerate() {
            if y + rh > rr.pos.y + rr.size.y - 120.0 {
                break;
            }
            if i % 2 == 0 {
                self.v_rect(x0 - 2.0, y - 2.0, rr.size.x - 20.0, rh - 1.0, pal.bg_row_alt, None);
            }
            let gname = gate_name_tr(lang, g.id, &g.name);
            let short_g: String = gname.chars().take(22).collect();
            self.txt(cx, x0 + 2.0, y + 2.0, pal.txt_secondary, &short_g);
            self.txt(cx, c_val, y + 2.0, pal.txt_primary, &g.value_str);
            self.txt(cx, c_lim, y + 2.0, if g.pass { pal.txt_pass } else { pal.txt_fail }, &g.slack_str);
            y += rh;
        }

        // Economics Breakdown Box at bottom
        let ey = (rr.pos.y + rr.size.y - 112.0).max(y + 8.0);
        if ey + 100.0 <= rr.pos.y + rr.size.y {
            let ec = &st.sol.econ;
            let mc = &st.main_sol.econ;
            self.v_rbox(x0, ey, rr.size.x - 24.0, 100.0, 4.0, pal.bg_plot, Some(pal.border_plot));
            self.bold(cx, x0 + 8.0, ey + 6.0, pal.txt_cyan, tr(lang, "TCO & Manufacturing Cost Breakdown", "量产制造成本拆解 (vs 基线)"));
            self.txt(cx, x0 + 8.0, ey + 25.0, pal.txt_primary, &format!("{}: ¥{:.0}  ({:+.0}¥ vs main)", tr(lang, "All-In BOM", "整板总成本"), ec.som_all_in_rmb, ec.som_all_in_rmb - mc.som_all_in_rmb));
            self.txt(cx, x0 + 8.0, ey + 43.0, pal.txt_secondary, &format!("{}: ¥{:.0} · NRE/u: ¥{:.0}", tr(lang, "3D Si Chip", "3D 芯片成本"), ec.c_chip_rmb, ec.nre_amort_rmb));
            self.txt(cx, x0 + 8.0, ey + 61.0, pal.txt_muted, &format!("Mask NRE: ${:.2}M · Stack Yld: {:.1}%", ec.mask_nre_usd / 1e6, ec.y_stack_pct));
            let ref_mid = 0.5 * (ec.dram3d_low_rmb + ec.dram3d_high_rmb);
            let save_pct = (1.0 - ec.som_all_in_rmb / ref_mid.max(1.0)) * 100.0;
            let ref_tag = if save_pct >= 0.5 {
                format!("3D-DRAM Ref: ¥{:.0}..{:.0} (-{:.0}% vs mid)", ec.dram3d_low_rmb, ec.dram3d_high_rmb, save_pct)
            } else {
                format!("3D-DRAM Ref: ¥{:.0}..{:.0} ({:+.0}% vs mid)", ec.dram3d_low_rmb, ec.dram3d_high_rmb, -save_pct)
            };
            self.txt(cx, x0 + 8.0, ey + 79.0, if save_pct >= 0.0 { pal.txt_pass } else { pal.txt_warn }, &ref_tag);
        }
    }

    /// Hero 1-Up SPICE Bitline Transient (67% Full-PVT Plot + 33% RC & BSIM4 Sense-Amp Extraction Card!)
    fn draw_hero_spice(&mut self, cx: &mut Cx2d, st: &StudioState, r: Rect) {
        let pal = self.pal();
        let lang = st.layout.lang;
        self.v_rect(r.pos.x, r.pos.y, r.size.x, r.size.y, pal.bg_outer, None);
        let pad = 8.0;
        let gap = 8.0;
        let lw = ((r.size.x - pad * 2.0 - gap) * 0.67).round();
        let rw = (r.size.x - pad * 2.0 - gap - lw).max(260.0);
        let lr = Rect { pos: dvec2(r.pos.x + pad, r.pos.y + pad), size: dvec2(lw, r.size.y - pad * 2.0) };
        let rr = Rect { pos: dvec2(lr.pos.x + lw + gap, r.pos.y + pad), size: dvec2(rw, r.size.y - pad * 2.0) };

        self.draw_verify_spice(cx, st, lr);

        // Right Deep-Dive Card: Bitline RC Extraction & 13T BSIM4 StrongARM Monte-Carlo!
        let bl = &st.sol.circuit.bitline;
        let tau_ps = bl.r_line_ohm * bl.c_line_ff * 1e-3; // Ohm * fF = fs -> *1e-3 = ps
        let margin_mv = bl.dv_sense_strobe_mv - bl.sense_margin_limit_mv;
        let ok = margin_mv >= 0.0;

        self.v_rbox(rr.pos.x, rr.pos.y, rr.size.x, rr.size.y, 6.0, pal.bg_card, Some(pal.border_card));
        let x0 = rr.pos.x + 12.0;
        let mut y = rr.pos.y + 10.0;
        self.bold(cx, x0, y, pal.txt_primary, tr(lang, "Bitline RC & BSIM4 Extraction", "位线 RC 与 BSIM4 灵敏放大器参数"));
        y += 24.0;

        // Status banner
        self.v_rbox(x0, y, rr.size.x - 24.0, 44.0, 4.0, pal.bg_plot, Some(if ok { pal.txt_pass } else { pal.txt_fail }));
        self.bold(cx, x0 + 8.0, y + 6.0, if ok { pal.txt_pass } else { pal.txt_fail }, &format!("ΔV_sense = {:.1} mV  ({:+.1} mV vs 80mV)", bl.dv_sense_strobe_mv, margin_mv));
        self.txt(cx, x0 + 8.0, y + 24.0, pal.txt_muted, &format!("{} · Vdd={:.2}V · T={:.0}°C · 48nm Ref={:.1}mV", st.params.corner.code(), st.params.effective_vdd_v(), st.params.effective_t_sink_c(), bl.dv_sense_48nm_mv));
        y += 54.0;

        let rows: Vec<(&str, String)> = vec![
            (tr(lang, "BEOL Pitch", "后道金属节距"), format!("{:.0} nm ({})", bl.pitch_nm, st.params.beol.code())),
            (tr(lang, "Bitline R_tot", "位线总电阻 R"), format!("{:.1} Ω ({}N RC)", bl.r_line_ohm, bl.nodes)),
            (tr(lang, "Bitline C_tot", "位线总电容 C"), format!("{:.1} fF (Cc + Cg)", bl.c_line_ff)),
            (tr(lang, "Elmore τ_RC", "RC 时间常数 τ"), format!("{:.1} ps", tau_ps)),
            (tr(lang, "Strobe Time", "灵敏采样时刻"), "1.20 ns".into()),
            (tr(lang, "3σ Mismatch Floor", "3σ 失配门限"), format!("{:.1} mV (σ≈26.6mV)", bl.sense_margin_limit_mv)),
            (tr(lang, "TT Nominal Ref", "TT 常温参考"), format!("{:.1} mV", bl.dv_sense_tt_ref_mv)),
            (tr(lang, "48nm Tight Ref", "48nm 紧节距对比"), format!("{:.1} mV (FAIL <80mV)", bl.dv_sense_48nm_mv)),
        ];
        for (i, (k, v)) in rows.into_iter().enumerate() {
            if i % 2 == 0 {
                self.v_rect(x0 - 2.0, y - 2.0, rr.size.x - 20.0, 22.0, pal.bg_row_alt, None);
            }
            self.txt(cx, x0 + 4.0, y + 2.0, pal.txt_secondary, k);
            self.txt(cx, rr.pos.x + rr.size.x * 0.48, y + 2.0, pal.txt_primary, &v);
            y += 23.0;
        }
        y += 8.0;

        // Native ngspice-47 13T BSIM4 StrongARM Monte-Carlo card!
        if y + 108.0 < rr.pos.y + rr.size.y {
            let (mc_hdr, mc_l1, mc_l2, mc_col) = if let Some(rep) = &st.last_tier1 {
                if rep.used_external_ngspice && rep.spice_mc_runs > 0 {
                    (
                        tr(lang, "ngspice-47 13T BSIM4 Monte-Carlo ✓", "ngspice-47 13管 BSIM4 蒙特卡洛 ✓"),
                        format!("{}/{} MC PASS · Latch={:.2}V ({}ms)", rep.spice_mc_pass, rep.spice_mc_runs, rep.spice_sa_latch_v, rep.spice_ms),
                        format!("200N RC: {:.2}mV · {}", rep.spice_dv_sense_mv, rep.spice_version),
                        pal.txt_pass,
                    )
                } else {
                    (
                        tr(lang, "Tier-1 SPICE Calibrated", "Tier-1 SPICE 已校准"),
                        format!("dV = {:.2}mV · err {:+.2}mV", rep.spice_dv_sense_mv, rep.spice_err_mv),
                        rep.spice_engine_label.clone(),
                        pal.txt_cyan,
                    )
                }
            } else {
                (
                    tr(lang, "Native ngspice-47 Ready (Tier-1)", "原生 ngspice-47 已就绪 (点运行 Tier-1)"),
                    tr(lang, "Runs 200-node RC + 13T BSIM4 100-MC", "一键运行 200 节点 RC + 13管 BSIM4 100次 MC").into(),
                    tr(lang, "Pelgrom Vth sigma = 26.6mV @ strobe", "Pelgrom 阈值失配 σ=26.6mV 灵敏放大验证").into(),
                    pal.txt_warn,
                )
            };
            self.v_rbox(x0, y, rr.size.x - 24.0, 74.0, 4.0, pal.bg_plot, Some(mc_col));
            self.bold(cx, x0 + 8.0, y + 7.0, mc_col, mc_hdr);
            self.txt(cx, x0 + 8.0, y + 27.0, pal.txt_primary, &mc_l1);
            self.txt(cx, x0 + 8.0, y + 46.0, pal.txt_muted, &mc_l2);
        }
    }

    /// Hero 1-Up PDN IR-Drop & CalculiX/Suhir Warpage (Full Split Charts + Bottom Telemetry Strip!)
    fn draw_hero_pdn_warpage(&mut self, cx: &mut Cx2d, st: &StudioState, r: Rect) {
        let pal = self.pal();
        let lang = st.layout.lang;
        self.v_rect(r.pos.x, r.pos.y, r.size.x, r.size.y, pal.bg_outer, None);
        let pad = 8.0;
        let strip_h = 112.0;
        let top_h = (r.size.y - pad * 2.0 - strip_h - 8.0).max(240.0);
        let top_r = Rect { pos: dvec2(r.pos.x + pad, r.pos.y + pad), size: dvec2(r.size.x - pad * 2.0, top_h) };
        self.draw_verify_irdrop_warpage(cx, st, top_r);

        // Two rich bottom deep-dive cards directly aligned beneath PDN (left) and Warpage (right)!
        let by = top_r.pos.y + top_r.size.y + 8.0;
        let hw = ((r.size.x - pad * 2.0 - 8.0) * 0.5).round();
        let pdn = &st.sol.circuit.pdn;
        let wp = &st.sol.warpage;

        // Left: KCL 3D PDN Telemetry
        self.v_rbox(r.pos.x + pad, by, hw, strip_h, 5.0, pal.bg_card, Some(pal.border_card));
        let lx = r.pos.x + pad + 12.0;
        self.bold(cx, lx, by + 9.0, pal.txt_cyan, tr(lang, "3D KCL Power Delivery Network (PDN) Breakdown", "3D KCL 供电网络 (PDN) 深度剖析"));
        self.txt(cx, lx, by + 30.0, pal.txt_primary, &format!("Peak IR: {:.1}mV (Lim ≤ {:.0}mV) · UEP Edge IR: {:.1}mV · TT Ref: {:.1}mV", pdn.peak_ir_mv, st.params.constraints.max_ir_mv, pdn.uep_ir_mv, pdn.peak_ir_tt_ref_mv));
        self.txt(cx, lx, by + 50.0, pal.txt_secondary, &format!("TSV Grid: {} · Burst Power: {:.1}W (Leak {:.1}W) · Vdd: {:.2}V ({:.1}% droop)", st.params.tsv.code(), st.sol.timing.p_chip_burst_w, st.sol.timing.p_leak_w, st.params.effective_vdd_v(), (pdn.peak_ir_mv / (st.params.effective_vdd_v() * 1000.0)) * 100.0));
        self.txt(cx, lx, by + 70.0, pal.txt_muted, &format!("KCL Gauss-Seidel: {} iter · Residual {:.2e} mV · {} tiers", pdn.iterations, pdn.residual_mv, pdn.num_z));
        self.txt(cx, lx, by + 89.0, if pdn.peak_ir_mv <= st.params.constraints.max_ir_mv { pal.txt_pass } else { pal.txt_fail }, if pdn.peak_ir_mv <= st.params.constraints.max_ir_mv { tr(lang, "● PDN Signoff PASS — sufficient C4/TSV decap headroom", "● PDN 压降达标 — C4 焊球与 TSV 供电网络余量充足") } else { tr(lang, "▲ PDN Violation — raise Vdd, use Dist16 TSV, or move Base to 7nm", "▲ PDN 超限 — 建议抬高 Vdd、改 Dist16 TSV 或底层升 7nm") });

        // Right: CalculiX 2.24 C3D8 FEA & Suhir CTE Warpage Telemetry
        let rx = r.pos.x + pad + hw + 8.0;
        self.v_rbox(rx, by, hw, strip_h, 5.0, pal.bg_card, Some(pal.border_card));
        let rx0 = rx + 12.0;
        self.bold(cx, rx0, by + 9.0, pal.txt_cyan, tr(lang, "CalculiX 2.24 C3D8 FEA & Suhir Warpage Breakdown", "CalculiX 2.24 3D 有限元与 Suhir 热翘曲剖析"));
        self.txt(cx, rx0, by + 30.0, pal.txt_primary, &format!("Active {} Bow: {:.2}µm (Lim ≤ {:.1}µm) · 3H={:.1} · 4H={:.1} · 6H={:.1}µm", st.params.effective_stack_code(), wp.bow_um, wp.limit_um, wp.bow_3h_um, wp.bow_4h_um, wp.bow_6h_um));
        self.txt(cx, rx0, by + 50.0, pal.txt_secondary, &format!("α_eff: {:.2} ppm/K (Si 2.6 vs Cu-BEOL) · Max Peel Stress: {:.1} MPa", wp.alpha_eff_ppm_k, wp.max_peel_stress_mpa));
        let fea_line = if let Some(rep) = &st.last_tier1 {
            if rep.used_external_calculix {
                format!("CalculiX {}: {} C3D8 solid elems · T_peak {:.1}°C · Bow {:.2}µm ({}ms)", rep.ccx_version, rep.fea_elements, rep.fea_t_peak_c, rep.fea_bow_um, rep.fea_ms)
            } else {
                format!("48×48 Fine FEM calibrated · err {:+.2}°C", rep.thermal_err_c)
            }
        } else {
            tr(lang, "Run Tier-1 Verify to launch 720-elem CalculiX C3D8 3D FEA", "运行 Tier-1 校验即可启动 720 单元 CalculiX 3D 实体热-翘曲有限元").into()
        };
        self.txt(cx, rx0, by + 70.0, pal.txt_muted, &fea_line);
        self.txt(cx, rx0, by + 89.0, if wp.bow_um <= wp.limit_um { pal.txt_pass } else { pal.txt_fail }, &format!("Stack Hybrid-Bond Yield: {:.1}% · Die Area: {} mm²", st.sol.econ.y_stack_pct, st.params.base_area_mm2));
    }

    /// Hero 1-Up Thermal-BER & Verilator BCH-512 ECC (66% Cliff Plot + 34% UEP/BCH Breakdown Card!)
    fn draw_hero_ber_ecc(&mut self, cx: &mut Cx2d, st: &StudioState, r: Rect) {
        let pal = self.pal();
        let lang = st.layout.lang;
        self.v_rect(r.pos.x, r.pos.y, r.size.x, r.size.y, pal.bg_outer, None);
        let pad = 8.0;
        let gap = 8.0;
        let lw = ((r.size.x - pad * 2.0 - gap) * 0.66).round();
        let rw = (r.size.x - pad * 2.0 - gap - lw).max(260.0);
        let lr = Rect { pos: dvec2(r.pos.x + pad, r.pos.y + pad), size: dvec2(lw, r.size.y - pad * 2.0) };
        let rr = Rect { pos: dvec2(lr.pos.x + lw + gap, r.pos.y + pad), size: dvec2(rw, r.size.y - pad * 2.0) };

        self.draw_verify_ber_cliff(cx, st, lr);

        // Right Deep-Dive Card: UEP Zone Gain & Synthesizable BCH-512 Hardware RTL
        let ecc = &st.sol.ecc;
        let ok = ecc.die_yield_pct >= st.params.constraints.min_ecc_yield_pct;
        self.v_rbox(rr.pos.x, rr.pos.y, rr.size.x, rr.size.y, 6.0, pal.bg_card, Some(pal.border_card));
        let x0 = rr.pos.x + 12.0;
        let mut y = rr.pos.y + 10.0;
        self.bold(cx, x0, y, pal.txt_primary, tr(lang, "UEP Thermal-BER & BCH-512 Hardware", "UEP 热误码与 BCH-512 硬件纠错剖析"));
        y += 24.0;

        self.v_rbox(x0, y, rr.size.x - 24.0, 44.0, 4.0, pal.bg_plot, Some(if ok { pal.txt_pass } else { pal.txt_fail }));
        self.bold(cx, x0 + 8.0, y + 6.0, if ok { pal.txt_pass } else { pal.txt_fail }, &format!("{} Yield = {:.2}%  (SEC = {:.1}%)", ecc.scheme.code(), ecc.die_yield_pct, ecc.secded_yield_pct));
        self.txt(cx, x0 + 8.0, y + 24.0, pal.txt_muted, &format!("Active Raw BER = {:.2e} · Overhead = {:.1}%", st.sol.circuit.active_raw_ber, ecc.overhead_pct));
        y += 54.0;

        let uep_on = st.params.uep == UepPlacement::CoolSramPerimeter;
        let rows: Vec<(&str, String)> = vec![
            (tr(lang, "ECC Scheme", "纠错编码方案"), format!("{} (512b CW)", ecc.scheme.code())),
            (tr(lang, "Parity Overhead", "校验位开销"), format!("{:.1}% · Eff BW {:.1} TB/s", ecc.overhead_pct, ecc.base_ecc_eff_bw_tbs)),
            (tr(lang, "Hot Core BER", "中央热点误码率"), format!("{:.2e}", st.sol.circuit.core_raw_ber)),
            (tr(lang, "UEP Cool Zone BER", "外缘低温区误码率"), format!("{:.2e}", st.sol.circuit.uep_raw_ber)),
            (tr(lang, "UEP Placement", "外缘敏感权重布局"), if uep_on { tr(lang, "ON (Outer Cool Zone)", "开启 (外缘低温区)").into() } else { tr(lang, "OFF (Uniform)", "关闭 (均匀分布)").into() }),
            (tr(lang, "UEP BER Reduction", "UEP 热降误码倍率"), format!("{:.2}× lower BER", (st.sol.circuit.core_raw_ber / st.sol.circuit.uep_raw_ber.max(1e-18)).max(1.0))),
            (tr(lang, "GF(2^10) BCH Poly", "硬件生成多项式"), "41'h182ebe91e9b (t=4)".into()),
        ];
        for (i, (k, v)) in rows.into_iter().enumerate() {
            if i % 2 == 0 {
                self.v_rect(x0 - 2.0, y - 2.0, rr.size.x - 20.0, 22.0, pal.bg_row_alt, None);
            }
            self.txt(cx, x0 + 4.0, y + 2.0, pal.txt_secondary, k);
            self.txt(cx, rr.pos.x + rr.size.x * 0.48, y + 2.0, pal.txt_primary, &v);
            y += 23.0;
        }
        y += 10.0;

        if y + 76.0 < rr.pos.y + rr.size.y {
            let (vh, vl1, vl2, vc) = if let Some(rep) = &st.last_tier1 {
                if rep.used_external_verilator {
                    (
                        format!("{} Synth-BCH512 ✓", rep.verilator_version),
                        format!("HW Self-Test 1..4b Fix + 5b Uncorr: {}", if rep.rtl_hw_selftest_pass { "PASS ✓" } else { "CHECK" }),
                        format!("{} cycles · {}k toggles · .vcd loaded in Scope", rep.rtl_cycles_simulated, (rep.rtl_toggles / 1000).max(1)),
                        pal.txt_pass,
                    )
                } else {
                    (
                        "10K-CW BCH Monte-Carlo".into(),
                        format!("{}/{} uncorrectable", rep.rtl_uncorrectable_cws, rep.rtl_codewords_tested),
                        rep.ecc_engine_label.clone(),
                        pal.txt_cyan,
                    )
                }
            } else {
                (
                    tr(lang, "Verilator 5.054 Synth-BCH Ready", "Verilator 5.054 硬件 BCH 已就绪").into(),
                    tr(lang, "Synthesizable Berlekamp-Massey + Chien", "可综合 Berlekamp-Massey + 512 路钱搜索").into(),
                    tr(lang, "Run Tier-1 to emit 11-ch VerilatedVcd", "运行 Tier-1 自动生成 11 通道真实 .vcd 波形").into(),
                    pal.txt_warn,
                )
            };
            self.v_rbox(x0, y, rr.size.x - 24.0, 74.0, 4.0, pal.bg_plot, Some(vc));
            self.bold(cx, x0 + 8.0, y + 7.0, vc, &vh);
            self.txt(cx, x0 + 8.0, y + 27.0, pal.txt_primary, &vl1);
            self.txt(cx, x0 + 8.0, y + 46.0, pal.txt_muted, &vl2);
        }
    }

    /// Hero 1-Up Tier-2 Foundry Signoff Pack — MASTER-DETAIL INLINE DECK CODE VIEWER (Showstopper!)
    fn draw_hero_signoff_master_detail(&mut self, cx: &mut Cx2d, st: &StudioState, r: Rect) {
        let pal = self.pal();
        let lang = st.layout.lang;
        self.v_rect(r.pos.x, r.pos.y, r.size.x, r.size.y, pal.bg_outer, None);
        let pad = 8.0;
        let gap = 8.0;
        let lw = ((r.size.x - pad * 2.0 - gap) * 0.37).clamp(300.0, 480.0).round();
        let rw = (r.size.x - pad * 2.0 - gap - lw).max(320.0);
        let lr = Rect { pos: dvec2(r.pos.x + pad, r.pos.y + pad), size: dvec2(lw, r.size.y - pad * 2.0) };
        let rr = Rect { pos: dvec2(lr.pos.x + lw + gap, r.pos.y + pad), size: dvec2(rw, r.size.y - pad * 2.0) };

        // Left 37%: Interactive 10-Artifact Manifest List
        self.draw_verify_manifest(cx, st, lr);

        // Right 63%: LIVE INLINE FOUNDRY DECK CODE PREVIEWER (Zero Modal Required!)
        self.v_rbox(rr.pos.x, rr.pos.y, rr.size.x, rr.size.y, 6.0, pal.bg_card, Some(pal.border_card));
        self.v_rect(rr.pos.x + 1.0, rr.pos.y + 1.0, rr.size.x - 2.0, 30.0, pal.bg_hud, None);
        self.v_line(rr.pos.x, rr.pos.y + 31.0, rr.pos.x + rr.size.x, rr.pos.y + 31.0, 1.0, pal.border_card);

        let (fname, sha, content) = if let Some((_, f, s, c)) = &st.signoff_preview {
            (f.as_str(), s.as_str(), c.as_str())
        } else {
            (
                tr(lang, "Select any Tier-2 artifact row on the left to inspect live source", "点击左侧任意一条 Tier-2 交付件，实时在线预览生成网表/脚本源码"),
                "",
                "",
            )
        };
        let exported = st.last_tier2.is_some();
        self.bold(cx, rr.pos.x + 12.0, rr.pos.y + 8.0, pal.txt_cyan, fname);
        if !sha.is_empty() {
            let sha_tag = format!("SHA256: {}  [{}]", &sha[..sha.len().min(16)], if exported { tr(lang, "EXPORTED ✓", "已签核导出 ✓") } else { tr(lang, "LIVE PREVIEW", "实时预览") });
            let sw = text_px_w(&sha_tag, 6.6) + 12.0;
            self.txt(cx, (rr.pos.x + rr.size.x - sw).max(rr.pos.x + 220.0), rr.pos.y + 9.0, if exported { pal.txt_pass } else { pal.txt_warn }, &sha_tag);
        }

        // Line-numbered syntax-tinted code body with mouse-wheel vertical scroll!
        if self.last_signoff_idx != st.selected_signoff_idx {
            self.last_signoff_idx = st.selected_signoff_idx;
            self.signoff_scroll_line = 0;
        }
        let code_r = Rect {
            pos: dvec2(rr.pos.x + 8.0, rr.pos.y + 36.0),
            size: dvec2(rr.size.x - 16.0, (rr.size.y - 60.0).max(60.0)),
        };
        self.signoff_code_rect = code_r;
        self.v_rect(code_r.pos.x, code_r.pos.y, code_r.size.x, code_r.size.y, pal.bg_plot, Some(pal.border_plot));
        // Gutter
        self.v_rect(code_r.pos.x + 1.0, code_r.pos.y + 1.0, 38.0, code_r.size.y - 2.0, pal.bg_hud, None);
        self.v_line(code_r.pos.x + 39.0, code_r.pos.y, code_r.pos.x + 39.0, code_r.pos.y + code_r.size.y, 1.0, pal.border_card);

        let all_lines: Vec<&str> = content.lines().collect();
        let total_lines = all_lines.len();
        let max_chars = ((code_r.size.x - 52.0) / 6.4).max(32.0) as usize;
        let lh = 15.5;
        let max_lines = ((code_r.size.y - 10.0) / lh).max(1.0) as usize;
        self.signoff_max_scroll_line = total_lines.saturating_sub(max_lines);
        let start_ln = self.signoff_scroll_line.min(self.signoff_max_scroll_line);
        for (vi, raw_line) in all_lines.iter().skip(start_ln).take(max_lines).enumerate() {
            let ly = code_r.pos.y + 6.0 + vi as f64 * lh;
            self.txt(cx, code_r.pos.x + 6.0, ly, pal.txt_dim, &format!("{:3}", start_ln + vi + 1));
            let trimmed = raw_line.trim_start();
            let col = if trimmed.starts_with('#') || trimmed.starts_with('*') || trimmed.starts_with("//") || trimmed.starts_with("--") {
                pal.txt_muted
            } else if trimmed.starts_with('.') || trimmed.starts_with("def ") || trimmed.starts_with("module ") || trimmed.starts_with("LAYER ") {
                pal.txt_cyan
            } else if trimmed.contains("PASS") || trimmed.contains("OK") {
                pal.txt_pass
            } else if trimmed.contains("FAIL") || trimmed.contains("ERR") {
                pal.txt_fail
            } else {
                pal.txt_primary
            };
            let line_clip: String = if raw_line.chars().count() > max_chars {
                format!("{}…", raw_line.chars().take(max_chars.saturating_sub(1)).collect::<String>())
            } else {
                raw_line.to_string()
            };
            self.txt(cx, code_r.pos.x + 46.0, ly, col, &line_clip);
        }
        // Compact line-range footer
        let end_ln = (start_ln + max_lines).min(total_lines);
        let foot = if total_lines > 0 {
            format!(
                "{} {}–{} / {}  ·  {}",
                tr(lang, "Lines", "行号"),
                start_ln + 1,
                end_ln,
                total_lines,
                tr(lang, "Scroll wheel to inspect full deck", "滚轮上下翻阅完整交付源码")
            )
        } else {
            String::new()
        };
        self.txt(cx, code_r.pos.x + 6.0, code_r.pos.y + code_r.size.y + 4.0, pal.txt_dim, &foot);
    }

    /// 4-Up Overview Mode (`⊞`): holistic 2×2 engineering dashboard on demand!
    fn draw_overview_4up(&mut self, cx: &mut Cx2d, st: &StudioState, r: Rect) {
        if matches!(st.doc_tab, DocTab::SpiceBitline | DocTab::PdnWarpage | DocTab::BerEcc | DocTab::SignoffPack) {
            self.draw_verify(cx, st, r);
            return;
        }
        // Explore/Physical 2×2 Architecture Overview: Top (3D/2D Twin | Pareto), Bottom (SPICE | PDN & Bow)
        let pal = self.pal();
        self.v_rect(r.pos.x, r.pos.y, r.size.x, r.size.y, pal.bg_outer, None);
        let pad = 6.0;
        let sp = 6.0;
        let fx = st.layout.verify_split_x.clamp(0.30, 0.70);
        let fy = st.layout.verify_split_y.clamp(0.30, 0.70);
        let inner = Rect { pos: dvec2(r.pos.x + pad, r.pos.y + pad), size: dvec2(r.size.x - pad * 2.0, r.size.y - pad * 2.0) };
        let lw = ((inner.size.x - sp) * fx).round();
        let rw = (inner.size.x - sp - lw).max(160.0);
        let th = ((inner.size.y - sp) * fy).round();
        let bh = (inner.size.y - sp - th).max(140.0);

        let p1 = Rect { pos: inner.pos, size: dvec2(lw, th) };
        let p2 = Rect { pos: dvec2(inner.pos.x + lw + sp, inner.pos.y), size: dvec2(rw, th) };
        let p3 = Rect { pos: dvec2(inner.pos.x, inner.pos.y + th + sp), size: dvec2(lw, bh) };
        let p4 = Rect { pos: dvec2(inner.pos.x + lw + sp, inner.pos.y + th + sp), size: dvec2(rw, bh) };

        match st.view_mode {
            ViewMode::Floorplan2D => self.draw_2d_floorplan(cx, st, p1, true),
            ViewMode::Exploded25D => self.draw_iso_stack(cx, st, p1, true),
            ViewMode::Cutaway3D => self.draw_iso_stack(cx, st, p1, false),
        }
        self.draw_pareto_plot(cx, st, p2);
        self.draw_verify_spice(cx, st, p3);
        self.draw_verify_irdrop_warpage(cx, st, p4);

        let sp_v = Rect { pos: dvec2(inner.pos.x + lw, inner.pos.y), size: dvec2(sp, inner.size.y) };
        let sp_h = Rect { pos: dvec2(inner.pos.x, inner.pos.y + th), size: dvec2(inner.size.x, sp) };
        self.draw_internal_splitter(InternalSplitKind::VerifyX, sp_v, inner, true);
        self.draw_internal_splitter(InternalSplitKind::VerifyY, sp_h, inner, false);
    }

    /// Pro-EDA Mixed-Signal Oscilloscope & RTL Logic Analyzer Tool (dockable & maximizable, powered by real `wellen v0.25`!)
    /// Starts directly at the Signal Table + Calibrated Time Ruler (zero duplicate header chrome; `scope_bar` hosts toolbar + A/B Δt readout,
    /// and `BottomDrawer` owns the single unified `[⤢]`/`[⤡ Esc]` maximize button!).
    fn draw_scope(&mut self, cx: &mut Cx2d, st: &StudioState, r: Rect) {
        let pal = self.pal();
        let lang = st.layout.lang;
        self.scope_row_rects.clear();
        self.scope_grp_rects.clear();
        let is_max = st.maximized_pane == Some(PaneId::ScopeWaveform);
        let compact_dock = !is_max && r.size.y < 420.0;

        self.v_rect(r.pos.x, r.pos.y, r.size.x, r.size.y, pal.scope_wave_bg, None);

        let Some(sess) = &st.scope_session else {
            self.bold(cx, r.pos.x + 24.0, r.pos.y + 32.0, pal.txt_primary, tr(lang, "No Scope waveform loaded — click ▶ Run Sim or Open .vcd", "未加载示波器波形 — 点击 ▶ 运行仿真 或 打开 .vcd"));
            return;
        };

        let t_end = sess.t_end_ns.max(1.0);
        let t_lo = safe_clamp(st.scope_t_lo_ns, 0.0, t_end - 0.5);
        let t_hi = safe_clamp(st.scope_t_hi_ns, t_lo + 0.5, t_end);
        let t_span = (t_hi - t_lo).max(0.5);
        let ca = safe_clamp(st.scope_cursor_a_ns, 0.0, t_end);
        let cb = safe_clamp(st.scope_cursor_b_ns, 0.0, t_end);

        // 1. Main Split Area: Left Signal/Value Table | Draggable Split | Right GPU Waveform Canvas
        // Full vertical height reclaimed (+28px) by merging header & maximize controls into BottomDrawer + scope_bar!
        let body_y = r.pos.y;
        let minimap_h = if compact_dock { 19.0 } else { 22.0 };
        let body_h = (r.size.y - minimap_h).max(80.0);
        let sp_w = 5.0;
        let sig_w = safe_clamp(st.scope_sig_w, 176.0, (r.size.x * 0.42).max(180.0));
        let wave_x = r.pos.x + sig_w + sp_w;
        let wave_w = (r.size.x - sig_w - sp_w).max(160.0);
        let ruler_h = if compact_dock { 19.0 } else { 22.0 };

        let sp_rect = Rect { pos: dvec2(r.pos.x + sig_w, body_y), size: dvec2(sp_w, body_h) };
        self.split_rects.push((InternalSplitKind::ScopeX, sp_rect, Rect { pos: dvec2(r.pos.x, body_y), size: dvec2(r.size.x, body_h) }));

        self.scope_sig_rect = Rect {
            pos: dvec2(r.pos.x, body_y + ruler_h),
            size: dvec2(sig_w, (body_h - ruler_h).max(40.0)),
        };
        self.scope_wave_rect = Rect {
            pos: dvec2(wave_x, body_y + ruler_h),
            size: dvec2(wave_w, (body_h - ruler_h).max(40.0)),
        };
        self.scope_minimap_rect = Rect {
            pos: dvec2(wave_x, body_y + body_h),
            size: dvec2(wave_w, minimap_h),
        };

        // Left Signal Table Background & Column Headers
        self.v_rect(r.pos.x, body_y, sig_w, body_h + minimap_h, pal.scope_sig_bg, None);
        self.v_rect(r.pos.x, body_y, sig_w, ruler_h, pal.scope_hdr_bg, None);
        self.v_line(r.pos.x, body_y + ruler_h, r.pos.x + r.size.x, body_y + ruler_h, 1.0, pal.border_card);
        let col_a_x = r.pos.x + sig_w * 0.45;
        let col_b_x = r.pos.x + sig_w * 0.73;
        let r_ty = body_y + if compact_dock { 3.5 } else { 5.0 };
        self.txt(cx, r.pos.x + 8.0, r_ty, pal.txt_muted, tr(lang, "SIGNAL", "信号"));
        self.txt(cx, col_a_x, r_ty, pal.txt_accent, tr(lang, "VAL@A", "A处值"));
        self.txt(cx, col_b_x, r_ty, pal.txt_warn, tr(lang, "VAL@B", "B处值"));

        // Splitter grip line
        self.v_rect(sp_rect.pos.x, sp_rect.pos.y, sp_w, body_h + minimap_h, pal.bg_outer, None);
        self.v_line(sp_rect.pos.x + 2.0, body_y + 6.0, sp_rect.pos.x + 2.0, body_y + body_h - 6.0, 1.2, pal.border_split);

        // 3. Top Calibrated Time Ruler & Full-Height Vertical Gridlines
        self.v_rect(wave_x, body_y, wave_w, ruler_h, pal.scope_hdr_bg, None);
        let sx = |t: f64| wave_x + ((t - t_lo) / t_span) * wave_w;

        // Pick nice human-readable tick interval (0.2, 0.5, 1, 2, 5, 10, 20 ns)
        let target_ticks = (wave_w / 82.0).clamp(4.0, 14.0);
        let raw_step = t_span / target_ticks;
        let nice_steps = [0.2, 0.5, 1.0, 2.0, 5.0, 10.0, 20.0, 50.0];
        let tick_step = nice_steps.iter().copied().find(|&s| s >= raw_step).unwrap_or(50.0);
        let first_tick = (t_lo / tick_step).ceil() * tick_step;
        let mut tk = first_tick;
        let mut guard = 0usize;
        while tk <= t_hi + 1e-6 && guard < 64 {
            guard += 1;
            let gx = sx(tk);
            if gx >= wave_x + 2.0 && gx <= wave_x + wave_w - 2.0 {
                self.v_line(gx, body_y + ruler_h - 5.0, gx, body_y + body_h, 1.0, pal.scope_grid);
                let lbl = if tick_step < 1.0 { format!("{tk:.1}ns") } else { format!("{tk:.0}ns") };
                let near_a = ca >= t_lo && ca <= t_hi && (gx + 16.0 - sx(ca)).abs() < 26.0;
                let near_b = cb >= t_lo && cb <= t_hi && (gx + 16.0 - sx(cb)).abs() < 26.0;
                if gx + 38.0 < wave_x + wave_w && !near_a && !near_b {
                    self.txt(cx, gx + 3.0, r_ty, pal.txt_muted, &lbl);
                }
            }
            tk += tick_step;
        }

        // 4. Filter visible channels, adaptive docked/full row heights & smooth vertical scroll!
        let filter = st.scope_filter;
        let groups = [
            (0usize, ScopeSignalGroup::Control),
            (1usize, ScopeSignalGroup::RtlBus),
            (2usize, ScopeSignalGroup::AnalogScope),
        ];
        let mut vis_dig = 0usize;
        let mut vis_ana = 0usize;
        let mut vis_grps = 0usize;
        for &(gi, grp) in &groups {
            let cnt = sess.channels.iter().filter(|c| {
                c.group == grp && match filter {
                    ScopeFilter::All => true,
                    ScopeFilter::DigitalOnly => !c.is_analog(),
                    ScopeFilter::AnalogOnly => c.is_analog(),
                    ScopeFilter::ErrorsOnly => c.is_err_related(),
                }
            }).count();
            if cnt > 0 {
                vis_grps += 1;
                if st.scope_groups_open[gi] {
                    if grp == ScopeSignalGroup::AnalogScope { vis_ana += cnt; } else { vis_dig += cnt; }
                }
            }
        }
        let grp_h = if compact_dock { 16.0 } else { 18.0 };
        let lanes_top = body_y + ruler_h + 1.0;
        let max_y = body_y + body_h - 1.0;
        let lanes_vp_h = (max_y - lanes_top).max(40.0);
        let avail_h = (lanes_vp_h - vis_grps as f64 * grp_h - 2.0).max(40.0);
        let ana_weight = if compact_dock { 1.75 } else { 2.15 };
        let weight_sum = (vis_dig as f64) + (vis_ana as f64) * ana_weight;
        let min_dig = if compact_dock { 15.0 } else { 19.0 };
        let min_ana = if compact_dock { 26.0 } else { 40.0 };
        let unit_h = if weight_sum > 0.1 { (avail_h / weight_sum).clamp(min_dig, 34.0) } else { 22.0 };
        let dig_h = unit_h.clamp(min_dig, 30.0);
        let ana_h = (unit_h * ana_weight).clamp(min_ana, 74.0);

        let total_content_h = vis_grps as f64 * grp_h + vis_dig as f64 * dig_h + vis_ana as f64 * ana_h;
        let max_scroll = (total_content_h - lanes_vp_h).max(0.0);
        self.scope_max_scroll_y = max_scroll;
        let scroll_y = safe_clamp(st.scope_scroll_y, 0.0, max_scroll);
        let mut cur_y = lanes_top - scroll_y;

        for &(gi, grp) in &groups {
            let group_chs: Vec<(usize, &rom_studio::physics::ScopeChannel)> = sess
                .channels
                .iter()
                .enumerate()
                .filter(|(_, c)| {
                    c.group == grp && match filter {
                        ScopeFilter::All => true,
                        ScopeFilter::DigitalOnly => !c.is_analog(),
                        ScopeFilter::AnalogOnly => c.is_analog(),
                        ScopeFilter::ErrorsOnly => c.is_err_related(),
                    }
                })
                .collect();
            if group_chs.is_empty() {
                continue;
            }
            let is_open = st.scope_groups_open[gi];
            if cur_y >= lanes_top - 1.0 && cur_y + grp_h <= max_y + 1.0 {
                // Collapsible group header bar spanning left & right!
                let g_rect = Rect { pos: dvec2(r.pos.x, cur_y), size: dvec2(sig_w, grp_h) };
                self.scope_grp_rects.push((gi, g_rect));
                self.v_rect(r.pos.x, cur_y, sig_w, grp_h, pal.scope_grp_bg, None);
                self.v_rect(wave_x, cur_y, wave_w, grp_h, pal.scope_hdr_bg, None);
                self.v_line(r.pos.x, cur_y + grp_h, r.pos.x + r.size.x, cur_y + grp_h, 1.0, pal.border_card);
                let caret = if is_open { "▾" } else { "▸" };
                self.bold(cx, r.pos.x + 8.0, cur_y + if compact_dock { 2.0 } else { 3.0 }, pal.txt_accent, &format!("{caret} {}", scope_group_label(grp, lang)));
            }
            cur_y += grp_h;

            if !is_open {
                continue;
            }

            for (ch_idx, ch) in group_chs {
                let rh = if ch.is_analog() { ana_h } else { dig_h };
                if cur_y < lanes_top - 1.0 || cur_y + rh > max_y + 2.0 {
                    cur_y += rh;
                    continue;
                }
                let is_sel = st.scope_selected_ch == ch_idx;
                let row_l = Rect { pos: dvec2(r.pos.x, cur_y), size: dvec2(sig_w, rh) };
                self.scope_row_rects.push((ch_idx, row_l));

                // Zebra + active selection highlight across BOTH signal table and waveform lane!
                if is_sel {
                    self.v_rect(r.pos.x, cur_y, sig_w, rh, pal.bg_row_hi, None);
                    self.v_rect(r.pos.x, cur_y, 3.0, rh, pal.txt_accent, None);
                    let w_hi = if pal.is_light { vec4(0.847, 0.918, 0.996, 0.45) } else { vec4(0.04, 0.14, 0.26, 0.26) };
                    self.v_rect(wave_x, cur_y, wave_w, rh, w_hi, None);
                } else if ch_idx % 2 == 1 {
                    self.v_rect(r.pos.x, cur_y, sig_w, rh, pal.bg_row_alt, None);
                    let w_alt = if pal.is_light { vec4(0.969, 0.978, 0.990, 0.70) } else { vec4(0.042, 0.056, 0.086, 0.35) };
                    self.v_rect(wave_x, cur_y, wave_w, rh, w_alt, None);
                }
                self.v_line(r.pos.x, cur_y + rh, r.pos.x + r.size.x, cur_y + rh, 1.0, pal.scope_grid);

                let col = scope_trace_color(ch.color, pal.is_light);
                let text_y = cur_y + (rh * 0.5 - 5.5).max(1.5);
                // Color swatch + signal name + live VAL@A & VAL@B!
                self.v_rect(r.pos.x + 7.0, text_y + 2.0, 5.0, 8.0, col, None);
                let name_max = ((col_a_x - (r.pos.x + 22.0)) / 6.9).max(8.0) as usize;
                let disp_id = match ch.id.as_str() {
                    "bl_dv_sense_mv" => "bl_dv_sense",
                    "pdn_ir_droop_mv" => "pdn_ir_droop",
                    "p_chip_inst_w" => "p_chip_inst",
                    other => other,
                };
                let short_name: String = if disp_id.chars().count() > name_max {
                    format!("{}…", disp_id.chars().take(name_max.saturating_sub(1)).collect::<String>())
                } else {
                    disp_id.to_string()
                };
                self.txt(cx, r.pos.x + 16.0, text_y, if is_sel { pal.txt_primary } else { pal.txt_secondary }, &short_name);

                let compact_val = |raw: String| -> String {
                    if raw.starts_with("0x00") && raw.len() == 10 {
                        format!("0x{}", &raw[4..])
                    } else {
                        raw
                    }
                };
                let val_a = compact_val(ch.value_str_at_ns(ca, st.scope_radix));
                let val_b = compact_val(ch.value_str_at_ns(cb, st.scope_radix));
                let val_max = ((col_b_x - col_a_x - 6.0) / 6.8).max(6.0) as usize;
                let va_s: String = val_a.chars().take(val_max).collect();
                let vb_s: String = val_b.chars().take(val_max).collect();
                let a_alert = ch.digital_at_ns(ca).map(|d| d.is_alert).unwrap_or(false);
                let b_alert = ch.digital_at_ns(cb).map(|d| d.is_alert).unwrap_or(false);
                self.txt(cx, col_a_x, text_y, if a_alert { pal.txt_fail } else { pal.txt_accent }, &va_s);
                self.txt(cx, col_b_x, text_y, if b_alert { pal.txt_fail } else { pal.txt_warn }, &vb_s);

                // 5. Render Waveform Track inside [wave_x .. wave_x + wave_w]
                match &ch.kind {
                    ScopeSignalKind::DigitalBit => {
                        let y_hi = cur_y + 3.0;
                        let y_lo = cur_y + rh - 3.0;
                        let y_mid = (y_hi + y_lo) * 0.5;
                        let changes = &ch.digital;
                        if !changes.is_empty() {
                            // Draw shaded high/alert/4-state X/Z fills first, then crisp square-wave stroke
                            for i in 0..changes.len() {
                                let t0 = changes[i].t_ns;
                                let t1 = changes.get(i + 1).map(|c| c.t_ns).unwrap_or(t_end);
                                if t1 < t_lo || t0 > t_hi {
                                    continue;
                                }
                                let x0 = sx(t0.max(t_lo));
                                let x1 = sx(t1.min(t_hi));
                                if x1 <= x0 + 0.5 {
                                    continue;
                                }
                                let b = changes[i].bits.as_str();
                                if b.contains('x') || b.contains('X') {
                                    self.v_rect(x0, y_hi, x1 - x0, y_lo - y_hi, vec4(0.95, 0.22, 0.28, 0.42), Some(vec4(1.0, 0.35, 0.38, 0.90)));
                                } else if b.contains('z') || b.contains('Z') {
                                    self.v_line(x0, y_mid, x1, y_mid, 1.8, vec4(0.32, 0.72, 1.0, 0.90));
                                } else if changes[i].u64_val == Some(1) || b == "1" {
                                    let fc = if changes[i].is_alert {
                                        vec4(0.96, 0.24, 0.28, 0.30)
                                    } else {
                                        vec4(col.x, col.y, col.z, 0.13)
                                    };
                                    self.v_rect(x0, y_hi, x1 - x0, y_lo - y_hi, fc, None);
                                }
                            }
                            self.draw_vec.set_color(col.x, col.y, col.z, col.w);
                            let dy = self.vec_y_offset;
                            let mut started = false;
                            let mut last_y = y_lo;
                            for i in 0..changes.len() {
                                let t0 = changes[i].t_ns;
                                let t1 = changes.get(i + 1).map(|c| c.t_ns).unwrap_or(t_end);
                                if t1 < t_lo || t0 > t_hi {
                                    continue;
                                }
                                let b = changes[i].bits.as_str();
                                if b.contains('x') || b.contains('X') || b.contains('z') || b.contains('Z') {
                                    started = false;
                                    continue;
                                }
                                let x0 = sx(t0.max(t_lo));
                                let x1 = sx(t1.min(t_hi));
                                let is_high = changes[i].u64_val == Some(1) || b == "1";
                                let yv = if is_high { y_hi } else { y_lo };
                                if !started {
                                    self.draw_vec.move_to(x0 as f32, (yv + dy) as f32);
                                    started = true;
                                } else {
                                    if (yv - last_y).abs() > 0.5 {
                                        self.draw_vec.line_to(x0 as f32, (last_y + dy) as f32);
                                        self.draw_vec.line_to(x0 as f32, (yv + dy) as f32);
                                    } else {
                                        self.draw_vec.line_to(x0 as f32, (yv + dy) as f32);
                                    }
                                }
                                self.draw_vec.line_to(x1 as f32, (yv + dy) as f32);
                                last_y = yv;
                            }
                            if started {
                                self.draw_vec.stroke(1.6);
                            }
                        }
                    }
                    ScopeSignalKind::DigitalBus { .. } => {
                        let y_top = cur_y + 2.5;
                        let y_bot = cur_y + rh - 2.5;
                        let y_mid = (y_top + y_bot) * 0.5;
                        let changes = &ch.digital;
                        for i in 0..changes.len() {
                            let t0 = changes[i].t_ns;
                            let t1 = changes.get(i + 1).map(|c| c.t_ns).unwrap_or(t_end);
                            if t1 < t_lo || t0 > t_hi {
                                continue;
                            }
                            let x0 = sx(t0.max(t_lo));
                            let x1 = sx(t1.min(t_hi));
                            let seg_w = x1 - x0;
                            if seg_w < 1.0 {
                                continue;
                            }
                            let sl = (seg_w * 0.25).min(3.5);
                            let alert = changes[i].is_alert || (ch.id.contains("state") && changes[i].u64_val == Some(5));
                            let is_burst = ch.id.contains("state") && changes[i].u64_val == Some(4);
                            let sc = if alert {
                                pal.txt_fail
                            } else if is_burst {
                                pal.txt_warn
                            } else {
                                col
                            };
                            let fc = vec4(sc.x, sc.y, sc.z, if alert { 0.22 } else if is_burst { 0.16 } else { 0.11 });
                            let pts = [
                                (x0, y_mid),
                                (x0 + sl, y_top),
                                (x1 - sl, y_top),
                                (x1, y_mid),
                                (x1 - sl, y_bot),
                                (x0 + sl, y_bot),
                            ];
                            self.v_poly(&pts, fc, Some((sc, 1.25)));

                            // Centered decoded bus value ONLY when it fits comfortably inside the hexagon!
                            let lbl = ch.format_digital_val(&changes[i], st.scope_radix);
                            let lbl_w = (lbl.chars().count() as f64) * 6.4;
                            if seg_w >= lbl_w + 10.0 && rh >= 15.0 {
                                self.txt(
                                    cx,
                                    x0 + (seg_w - lbl_w) * 0.5,
                                    y_mid - 5.5,
                                    if alert { pal.txt_fail } else { pal.txt_primary },
                                    &lbl,
                                );
                            }
                        }
                    }
                    ScopeSignalKind::AnalogReal { unit, y_min, y_max, limit_hi, limit_lo } => {
                        let pad_y = 3.0;
                        let yt = cur_y + pad_y;
                        let yb = cur_y + rh - pad_y;
                        let ah = (yb - yt).max(12.0);
                        let y_span = (y_max - y_min).max(1e-6);
                        let sy = |v: f64| yt + (1.0 - ((v - y_min) / y_span).clamp(0.0, 1.0)) * ah;

                        // Subtle oscilloscope graticule (25%, 50%, 75%)
                        for &u in &[0.25, 0.5, 0.75] {
                            let gy = yt + u * ah;
                            self.v_line(wave_x, gy, wave_x + wave_w, gy, 0.8, pal.scope_grid);
                        }
                        // Limit line & violation band (80mV sense floor or 35mV IR ceiling!)
                        if let Some(lim) = *limit_lo {
                            let yl = sy(lim);
                            self.v_rect(wave_x, yl, wave_w, (yb - yl).max(0.0), vec4(pal.txt_fail.x, pal.txt_fail.y, pal.txt_fail.z, 0.08), None);
                            self.v_line(wave_x, yl, wave_x + wave_w, yl, 1.0, pal.txt_fail);
                        }
                        if let Some(lim) = *limit_hi {
                            let yl = sy(lim);
                            self.v_rect(wave_x, yt, wave_w, (yl - yt).max(0.0), vec4(pal.txt_fail.x, pal.txt_fail.y, pal.txt_fail.z, 0.08), None);
                            self.v_line(wave_x, yl, wave_x + wave_w, yl, 1.0, pal.txt_fail);
                        }

                        // Exact boundary-clipped smooth analog curve!
                        if ch.analog.len() >= 2 {
                            self.draw_vec.set_color(col.x, col.y, col.z, col.w);
                            let dy = self.vec_y_offset;
                            let mut started = false;
                            for seg in ch.analog.windows(2) {
                                let (t0, v0) = (seg[0].t_ns, seg[0].value);
                                let (t1, v1) = (seg[1].t_ns, seg[1].value);
                                if t1 < t_lo || t0 > t_hi {
                                    continue;
                                }
                                let dt_seg = (t1 - t0).max(1e-9);
                                let (ct0, cv0) = if t0 < t_lo {
                                    let u = (t_lo - t0) / dt_seg;
                                    (t_lo, v0 + (v1 - v0) * u)
                                } else {
                                    (t0, v0)
                                };
                                let (ct1, cv1) = if t1 > t_hi {
                                    let u = (t_hi - t0) / dt_seg;
                                    (t_hi, v0 + (v1 - v0) * u)
                                } else {
                                    (t1, v1)
                                };
                                if !started {
                                    self.draw_vec.move_to(sx(ct0) as f32, (sy(cv0) + dy) as f32);
                                    started = true;
                                } else {
                                    self.draw_vec.line_to(sx(ct0) as f32, (sy(cv0) + dy) as f32);
                                }
                                self.draw_vec.line_to(sx(ct1) as f32, (sy(cv1) + dy) as f32);
                            }
                            if started {
                                self.draw_vec.stroke(1.9);
                            }
                        }

                        // Opaque pill backing behind Y-axis & limit labels placed on the danger-band side so traces NEVER strike through text!
                        let pill_bg = vec4(pal.bg_hud.x, pal.bg_hud.y, pal.bg_hud.z, 0.99);
                        let pill_br = pal.border_card;
                        let max_lbl = format!("{y_max:.0}{unit}");
                        let max_pw = text_px_w(&max_lbl, 6.8) + 10.0;
                        self.hud_rbox(wave_x + 2.0, yt - 1.0, max_pw, 12.0, 2.0, pill_bg, pill_br);
                        self.txt(cx, wave_x + 5.0, yt - 0.5, pal.txt_muted, &max_lbl);
                        if rh >= 30.0 {
                            let min_lbl = format!("{y_min:.0}{unit}");
                            let min_pw = text_px_w(&min_lbl, 6.8) + 10.0;
                            self.hud_rbox(wave_x + 2.0, yb - 11.0, min_pw, 12.0, 2.0, pill_bg, pill_br);
                            self.txt(cx, wave_x + 5.0, yb - 10.5, pal.txt_muted, &min_lbl);
                        }
                        if let Some(lim) = *limit_lo {
                            let yl = sy(lim);
                            let ll = format!("≥{lim:.0}{unit}");
                            let lw = text_px_w(&ll, 6.8) + 10.0;
                            // Place inside lower danger zone BELOW yl so upper wave peaks never collide
                            let ly = (yl + 2.0).min(yb - 12.0).max(yt);
                            self.hud_rbox(wave_x + wave_w - lw - 4.0, ly, lw, 12.0, 2.0, pill_bg, pal.txt_fail);
                            self.txt(cx, wave_x + wave_w - lw - 1.0, ly + 0.5, pal.txt_fail, &ll);
                        }
                        if let Some(lim) = *limit_hi {
                            let yl = sy(lim);
                            let ll = format!("≤{lim:.0}{unit}");
                            let lw = text_px_w(&ll, 6.8) + 10.0;
                            // Place inside upper danger zone ABOVE yl so lower wave values never collide
                            let ly = (yl - 13.0).max(yt).min(yb - 12.0);
                            self.hud_rbox(wave_x + wave_w - lw - 4.0, ly, lw, 12.0, 2.0, pill_bg, pal.txt_fail);
                            self.txt(cx, wave_x + wave_w - lw - 1.0, ly + 0.5, pal.txt_fail, &ll);
                        }

                        // Glowing intersection dots at Cursor A & Cursor B!
                        if ca >= t_lo && ca <= t_hi {
                            if let Some(va) = ch.analog_at_ns(ca) {
                                self.v_circle(sx(ca), sy(va), 3.4, Some(pal.txt_accent), Some((vec4(1.0, 1.0, 1.0, 0.9), 1.0)));
                            }
                        }
                        if cb >= t_lo && cb <= t_hi {
                            if let Some(vb) = ch.analog_at_ns(cb) {
                                self.v_circle(sx(cb), sy(vb), 3.4, Some(pal.txt_warn), Some((vec4(1.0, 1.0, 1.0, 0.9), 1.0)));
                            }
                        }
                    }
                }
                cur_y += rh;
            }
        }

        // Subtle vertical scrollbar thumb on the signal panel when docked shorter than total lane height!
        if max_scroll > 1.0 {
            let thumb_h = (lanes_vp_h * (lanes_vp_h / total_content_h.max(1.0))).clamp(22.0, lanes_vp_h);
            let thumb_y = lanes_top + (scroll_y / max_scroll) * (lanes_vp_h - thumb_h);
            self.hud_rbox(r.pos.x + sig_w - 5.0, thumb_y, 3.5, thumb_h, 1.5, pal.txt_accent, pal.txt_accent);
        }

        // 6. Full-Height Vertical Cursor A (Cobalt/Cyan) & Cursor B (Amber) + Ruler Flags
        let flag_a_bg = if pal.is_light { pal.txt_accent } else { vec4(0.06, 0.24, 0.38, 0.98) };
        let flag_b_bg = if pal.is_light { pal.txt_warn } else { vec4(0.28, 0.18, 0.04, 0.98) };
        if ca >= t_lo && ca <= t_hi {
            let xa = sx(ca);
            self.hud_line(xa, body_y, xa, body_y + body_h, 1.5, pal.txt_accent);
            self.hud_rbox(safe_clamp(xa - 7.0, wave_x, wave_x + wave_w - 14.0), body_y + 1.5, 14.0, 14.5, 2.5, flag_a_bg, pal.txt_accent);
            self.txt(cx, safe_clamp(xa - 3.5, wave_x + 3.0, wave_x + wave_w - 11.0), body_y + 2.5, vec4(1.0, 1.0, 1.0, 1.0), "A");
        }
        if cb >= t_lo && cb <= t_hi {
            let xb = sx(cb);
            self.hud_line(xb, body_y, xb, body_y + body_h, 1.5, pal.txt_warn);
            self.hud_rbox(safe_clamp(xb - 7.0, wave_x, wave_x + wave_w - 14.0), body_y + 1.5, 14.0, 14.5, 2.5, flag_b_bg, pal.txt_warn);
            self.txt(cx, safe_clamp(xb - 3.5, wave_x + 3.0, wave_x + wave_w - 11.0), body_y + 2.5, vec4(1.0, 1.0, 1.0, 1.0), "B");
        }

        // 7. Bottom Interactive Time Overview Minimap / Zoom Thumb
        let mm_y = body_y + body_h;
        self.v_rect(wave_x, mm_y, wave_w, minimap_h, pal.scope_hdr_bg, None);
        self.v_line(r.pos.x, mm_y, r.pos.x + r.size.x, mm_y, 1.0, pal.border_card);
        self.txt(cx, r.pos.x + 8.0, mm_y + if compact_dock { 3.5 } else { 5.0 }, pal.txt_muted, &format!("{} · {}", tr(lang, "Wheel Zoom · Shift+Drag Pan", "滚轮缩放 · Shift+拖拽平移"), st.scope_radix.label()));

        // Plot crimson ECC error markers across full [0..t_end] on minimap
        if let Some(err_ch) = sess.channels.iter().find(|c| c.id.contains("bch_err")) {
            for c in &err_ch.digital {
                if c.is_alert {
                    let ex = wave_x + (c.t_ns / t_end).clamp(0.0, 1.0) * wave_w;
                    self.v_rect(ex, mm_y + 3.0, 2.5, minimap_h - 6.0, pal.txt_fail, None);
                }
            }
        }
        // Current visible window thumb on minimap
        let tx0 = wave_x + (t_lo / t_end).clamp(0.0, 1.0) * wave_w;
        let tx1 = wave_x + (t_hi / t_end).clamp(0.0, 1.0) * wave_w;
        let mm_fill = if pal.is_light { vec4(0.012, 0.412, 0.631, 0.18) } else { vec4(0.14, 0.44, 0.72, 0.30) };
        self.v_rbox(tx0, mm_y + 2.0, (tx1 - tx0).max(16.0), minimap_h - 4.0, 3.0, mm_fill, Some(pal.txt_accent));
        // Mini cursor ticks on minimap
        let mxa = wave_x + (ca / t_end).clamp(0.0, 1.0) * wave_w;
        let mxb = wave_x + (cb / t_end).clamp(0.0, 1.0) * wave_w;
        self.v_line(mxa, mm_y + 2.0, mxa, mm_y + minimap_h - 2.0, 1.2, pal.txt_accent);
        self.v_line(mxb, mm_y + 2.0, mxb, mm_y + minimap_h - 2.0, 1.2, pal.txt_warn);
    }

    fn screen_to_die_mm(&self, pt: DVec2, die_side_mm: f64) -> (f64, f64) {
        let fx = ((pt.x - self.die_2d_rect.pos.x) / self.die_2d_rect.size.x.max(1.0)).clamp(0.0, 1.0);
        let fy = ((pt.y - self.die_2d_rect.pos.y) / self.die_2d_rect.size.y.max(1.0)).clamp(0.0, 1.0);
        (fx * die_side_mm, fy * die_side_mm)
    }
}

impl Widget for EdaCanvas {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        if let Some(st) = &self.state {
            if st.workspace_modal_open
                || st.cmdk_open
                || st.onboarding_open
                || st.help_modal_open
                || st.artifact_viewer.is_some()
                || st.pending_approval.is_some()
            {
                return;
            }
        }
        let uid = self.widget_uid();
        match event {
            Event::KeyDown(ke) if ke.key_code == KeyCode::Space => { self.space_held = true; }
            Event::KeyUp(ke) if ke.key_code == KeyCode::Space => { self.space_held = false; }
            _ => {}
        }
        match event.hits(cx, self.area) {
            Hit::FingerHoverIn(fe) | Hit::FingerHoverOver(fe) => {
                let p = dvec2(fe.abs.x, fe.abs.y - self.vec_y_offset);
                for &(kind, r, _) in &self.split_rects {
                    if r.contains(p) {
                        let vert = matches!(
                            kind,
                            InternalSplitKind::ExploreX
                                | InternalSplitKind::VerifyX
                                | InternalSplitKind::ScopeX
                                | InternalSplitKind::Split2UpX
                        );
                        cx.set_cursor(if vert { MouseCursor::ColResize } else { MouseCursor::RowResize });
                        return;
                    }
                }
                if !self.pareto_hits.is_empty() {
                    let mut best: Option<(f64, usize)> = None;
                    for &(pos, idx) in &self.pareto_hits {
                        let d = ((fe.abs.x - pos.x).powi(2) + (fe.abs.y - pos.y).powi(2)).sqrt();
                        if d < 13.0 && best.map(|(bd, _)| d < bd).unwrap_or(true) {
                            best = Some((d, idx));
                        }
                    }
                    let new_h = best.map(|(_, idx)| idx);
                    if new_h != self.hovered_pareto {
                        self.hovered_pareto = new_h;
                        self.area.redraw(cx);
                    }
                } else if self.hovered_pareto.is_some() {
                    self.hovered_pareto = None;
                    self.area.redraw(cx);
                }
                cx.set_cursor(MouseCursor::Default);
            }
            Hit::FingerHoverOut(_) => {
                if self.hovered_pareto.is_some() {
                    self.hovered_pareto = None;
                    self.area.redraw(cx);
                }
            }
            Hit::FingerDown(fe) => {
                let p = dvec2(fe.abs.x, fe.abs.y - self.vec_y_offset);
                // 0. Maximize/Restore `[⤢]` buttons
                for &(pane, r) in &self.max_btn_rects {
                    if r.contains(p) {
                        cx.widget_action(uid, EdaCanvasAction::ToggleMaximize(pane));
                        return;
                    }
                }

                // 0b. Double-click any sub-pane header bar -> Maximize / Restore!
                if fe.tap_count >= 2 {
                    for &(pane, r) in &self.hdr_rects {
                        if r.contains(p) {
                            cx.widget_action(uid, EdaCanvasAction::ToggleMaximize(pane));
                            return;
                        }
                    }
                }

                // 0c. Direct 3D/2.5D Hero Die-Z Mini-Selector HUD Buttons
                for &(z, r) in &self.die_z_btn_rects {
                    if r.contains(p) {
                        cx.widget_action(uid, EdaCanvasAction::SelectDieZ(z));
                        return;
                    }
                }

                // 1. Internal Draggable Splitters (4-Up / 2-Up / Scope Signal-Table)
                for &(kind, r, _) in &self.split_rects {
                    if r.contains(p) {
                        if fe.tap_count >= 2 {
                            cx.widget_action(uid, EdaCanvasAction::ResetInternalSplit(kind));
                        } else {
                            self.drag_mode = DragMode::Split(kind);
                            self.drag_start = p;
                        }
                        return;
                    }
                }

                let Some(st) = self.state.clone() else {
                    return;
                };

                // 2. SPICE3 A/B Cursors (works in 1-Up SPICE, 2-Up, or 4-Up!)
                if self.spice_plot_rect.size.x > 1.0 && self.spice_plot_rect.contains(fe.abs) {
                    if fe.tap_count >= 2 {
                        self.spice_x_zoom = 1.0;
                        self.spice_x_center = 1.0;
                        self.area.redraw(cx);
                        return;
                    }
                    let szoom = if self.spice_x_zoom >= 1.0 { self.spice_x_zoom } else { 1.0 };
                    let half_span = (1.0 / szoom).clamp(0.125, 1.0);
                    let center = (if self.spice_x_zoom >= 1.0 { self.spice_x_center } else { 1.0 }).clamp(half_span, 2.0 - half_span);
                    let t_lo = (center - half_span).max(0.0);
                    let t_span = ((center + half_span).min(2.0) - t_lo).max(0.05);
                    let frac = ((fe.abs.x - self.spice_plot_rect.pos.x) / self.spice_plot_rect.size.x.max(1.0)).clamp(0.0, 1.0);
                    let t = (t_lo + frac * t_span).clamp(0.0, 2.0);
                    let da = (t - st.spice_cursor_a_ns).abs();
                    let db = (t - st.spice_cursor_b_ns).abs();
                    if da <= db {
                        self.drag_mode = DragMode::SpiceCursorA;
                        cx.widget_action(uid, EdaCanvasAction::SpiceCursorsChanged(t, st.spice_cursor_b_ns));
                    } else {
                        self.drag_mode = DragMode::SpiceCursorB;
                        cx.widget_action(uid, EdaCanvasAction::SpiceCursorsChanged(st.spice_cursor_a_ns, t));
                    }
                    return;
                }

                // 2a. Clickable Tier-2 Signoff Manifest Rows (Master-Detail inline preview or modal!)
                for &(idx, r) in &self.manifest_row_rects {
                    if r.contains(fe.abs) {
                        cx.widget_action(uid, EdaCanvasAction::InspectArtifact(idx));
                        return;
                    }
                }

                // 2b. Scope Instrument Canvas (Hero Document Tab, 2-Up Co-Debug, OR Bottom Dock!)
                if self.scope_only || self.scope_wave_rect.size.x > 1.0 {
                    for &(gi, r) in &self.scope_grp_rects {
                        if r.contains(p) {
                            cx.widget_action(uid, EdaCanvasAction::ScopeToggleGroup(gi));
                            return;
                        }
                    }
                    for &(ci, r) in &self.scope_row_rects {
                        if r.contains(p) {
                            cx.widget_action(uid, EdaCanvasAction::ScopeSelectChannel(ci));
                            return;
                        }
                    }
                    if let Some(sess) = &st.scope_session {
                        let t_end = sess.t_end_ns.max(1.0);
                        let t_lo = safe_clamp(st.scope_t_lo_ns, 0.0, t_end - 0.5);
                        let t_hi = safe_clamp(st.scope_t_hi_ns, t_lo + 0.5, t_end);
                        let t_span = (t_hi - t_lo).max(0.5);

                        if self.scope_minimap_rect.contains(p) {
                            self.drag_mode = DragMode::ScopeMinimap;
                            let frac = ((p.x - self.scope_minimap_rect.pos.x) / self.scope_minimap_rect.size.x.max(1.0)).clamp(0.0, 1.0);
                            let center = frac * t_end;
                            let new_lo = (center - t_span * 0.5).clamp(0.0, (t_end - t_span).max(0.0));
                            cx.widget_action(uid, EdaCanvasAction::ScopeWindowChanged(new_lo, (new_lo + t_span).min(t_end)));
                            return;
                        }
                        if self.scope_wave_rect.contains(p) {
                            if fe.tap_count >= 2 {
                                cx.widget_action(uid, EdaCanvasAction::ScopeWindowChanged(0.0, t_end));
                                return;
                            }
                            let do_pan = self.space_held
                                || fe.modifiers.shift
                                || fe.modifiers.alt
                                || fe.device.mouse_button() == Some(MouseButton::MIDDLE);
                            if do_pan {
                                self.drag_mode = DragMode::ScopePan;
                                self.drag_start = p;
                                self.scope_pan_t0 = (t_lo, t_hi);
                                return;
                            }
                            let frac = ((p.x - self.scope_wave_rect.pos.x) / self.scope_wave_rect.size.x.max(1.0)).clamp(0.0, 1.0);
                            let t = (t_lo + frac * t_span).clamp(0.0, t_end);
                            let da = (t - st.scope_cursor_a_ns).abs();
                            let db = (t - st.scope_cursor_b_ns).abs();
                            if da <= db {
                                self.drag_mode = DragMode::ScopeCursorA;
                                cx.widget_action(uid, EdaCanvasAction::ScopeCursorsChanged(t, st.scope_cursor_b_ns));
                            } else {
                                self.drag_mode = DragMode::ScopeCursorB;
                                cx.widget_action(uid, EdaCanvasAction::ScopeCursorsChanged(st.scope_cursor_a_ns, t));
                            }
                            return;
                        }
                    }
                    if self.scope_only {
                        return;
                    }
                }

                // 3. Pareto dot click (Hero 1-Up, 2-Up, or 4-Up!)
                if !self.pareto_hits.is_empty() {
                    let mut best: Option<(f64, usize)> = None;
                    for &(pos, idx) in &self.pareto_hits {
                        let d = ((fe.abs.x - pos.x).powi(2) + (fe.abs.y - pos.y).powi(2)).sqrt();
                        if d < 14.0 && best.map(|(bd, _)| d < bd).unwrap_or(true) {
                            best = Some((d, idx));
                        }
                    }
                    if let Some((_, idx)) = best {
                        if let Some(pt) = st.pareto.points.get(idx) {
                            cx.widget_action(uid, EdaCanvasAction::SelectParetoDesign(pt.params.clone(), pt.id.clone()));
                            return;
                        }
                    }
                }

                // 4. Physical 2D Floorplan Tools (Probe, Pan, BoxZoom, MeasureRuler + Space/Alt/Middle temp Pan!)
                if st.view_mode == ViewMode::Floorplan2D && self.die_2d_vp.size.x > 1.0 && self.die_2d_vp.contains(fe.abs) {
                    let temp_pan = self.space_held
                        || fe.modifiers.alt
                        || fe.device.mouse_button() == Some(MouseButton::MIDDLE);
                    if temp_pan {
                        self.drag_mode = DragMode::Pan2D;
                        self.drag_start = fe.abs;
                        self.drag_pan0 = st.pan_2d;
                        return;
                    }
                    let die_side_mm = (st.params.base_area_mm2 as f64).sqrt();
                    match st.cad_tool {
                        CadTool::Probe => {
                            if self.die_2d_rect.contains(fe.abs) {
                                let fx = ((fe.abs.x - self.die_2d_rect.pos.x) / self.die_2d_rect.size.x.max(1.0)).clamp(0.0, 0.999);
                                let fy = ((fe.abs.y - self.die_2d_rect.pos.y) / self.die_2d_rect.size.y.max(1.0)).clamp(0.0, 0.999);
                                let mut hit_blk = None;
                                if st.die_z == 0 {
                                    for (name, r) in &self.base_block_rects {
                                        if r.contains(fe.abs) {
                                            hit_blk = Some(name.clone());
                                            break;
                                        }
                                    }
                                }
                                cx.widget_action(
                                    uid,
                                    EdaCanvasAction::ProbeCell {
                                        x: (fx * 16.0) as usize,
                                        y: (fy * 16.0) as usize,
                                        block: hit_blk,
                                    },
                                );
                            }
                            return;
                        }
                        CadTool::Pan => {
                            self.drag_mode = DragMode::Pan2D;
                            self.drag_start = fe.abs;
                            self.drag_pan0 = st.pan_2d;
                            return;
                        }
                        CadTool::BoxZoom => {
                            self.drag_mode = DragMode::BoxZoom;
                            self.drag_start = fe.abs;
                            self.drag_cur = fe.abs;
                            self.area.redraw(cx);
                            return;
                        }
                        CadTool::MeasureRuler => {
                            self.drag_mode = DragMode::Ruler;
                            let p0 = self.screen_to_die_mm(fe.abs, die_side_mm);
                            self.drag_start = dvec2(p0.0, p0.1);
                            cx.widget_action(uid, EdaCanvasAction::RulerUpdated(Some((p0, p0))));
                            return;
                        }
                    }
                }

                // 5. 2.5D / 3D full 360° drag-to-orbit (strictly inside 3D pane!)
                if matches!(st.view_mode, ViewMode::Exploded25D | ViewMode::Cutaway3D)
                    && self.cad_3d_rect.size.x > 1.0
                    && self.cad_3d_rect.contains(fe.abs)
                {
                    self.drag_mode = DragMode::Orbit;
                    self.drag_start = fe.abs;
                    self.drag_yaw0 = st.orbit_yaw;
                    self.drag_pitch0 = st.orbit_pitch;
                }
            }
            Hit::FingerMove(fe) => {
                let Some(st) = self.state.clone() else { return; };
                match self.drag_mode {
                    DragMode::Orbit => {
                        let dx = fe.abs.x - self.drag_start.x;
                        let dy = fe.abs.y - self.drag_start.y;
                        let mut yaw = (self.drag_yaw0 + dx * 0.45) % 360.0;
                        if yaw > 180.0 { yaw -= 360.0; }
                        if yaw < -180.0 { yaw += 360.0; }
                        let pitch = (self.drag_pitch0 + dy * 0.24).clamp(12.0, 62.0);
                        cx.widget_action(uid, EdaCanvasAction::OrbitChanged(yaw, pitch));
                    }
                    DragMode::Pan2D => {
                        let denom = (self.die_2d_fit_sz * st.zoom.max(0.5)).max(1.0);
                        let px = (self.drag_pan0.0 + (fe.abs.x - self.drag_start.x) / denom).clamp(-1.5, 1.5);
                        let py = (self.drag_pan0.1 + (fe.abs.y - self.drag_start.y) / denom).clamp(-1.5, 1.5);
                        cx.widget_action(uid, EdaCanvasAction::Camera2DChanged { zoom: st.zoom, pan_x: px, pan_y: py });
                    }
                    DragMode::BoxZoom => {
                        self.drag_cur = fe.abs;
                        self.area.redraw(cx);
                    }
                    DragMode::Ruler => {
                        let die_side_mm = (st.params.base_area_mm2 as f64).sqrt();
                        let p0 = (self.drag_start.x, self.drag_start.y);
                        let p1 = self.screen_to_die_mm(fe.abs, die_side_mm);
                        cx.widget_action(uid, EdaCanvasAction::RulerUpdated(Some((p0, p1))));
                    }
                    DragMode::Split(kind) => {
                        if let Some(&(_, _, parent)) = self.split_rects.iter().find(|x| x.0 == kind) {
                            if kind == InternalSplitKind::ScopeX {
                                let w = (fe.abs.x - parent.pos.x).clamp(176.0, (parent.size.x * 0.42).max(180.0));
                                cx.widget_action(uid, EdaCanvasAction::ScopeResizeSigPane(w));
                            } else {
                                let frac = match kind {
                                    InternalSplitKind::ExploreX
                                    | InternalSplitKind::VerifyX
                                    | InternalSplitKind::Split2UpX => {
                                        ((fe.abs.x - parent.pos.x) / parent.size.x.max(1.0)).clamp(0.25, 0.75)
                                    }
                                    InternalSplitKind::ExploreY
                                    | InternalSplitKind::VerifyY
                                    | InternalSplitKind::Split2UpY => {
                                        ((fe.abs.y - parent.pos.y) / parent.size.y.max(1.0)).clamp(0.25, 0.75)
                                    }
                                    InternalSplitKind::ScopeX => 0.25,
                                };
                                cx.widget_action(uid, EdaCanvasAction::UpdateInternalSplit { kind, frac });
                            }
                        }
                    }
                    DragMode::ScopeCursorA => {
                        if let Some(sess) = &st.scope_session {
                            let t_end = sess.t_end_ns.max(1.0);
                            let t_lo = safe_clamp(st.scope_t_lo_ns, 0.0, t_end - 0.5);
                            let t_hi = safe_clamp(st.scope_t_hi_ns, t_lo + 0.5, t_end);
                            let frac = ((fe.abs.x - self.scope_wave_rect.pos.x) / self.scope_wave_rect.size.x.max(1.0)).clamp(0.0, 1.0);
                            let t = (t_lo + frac * (t_hi - t_lo)).clamp(0.0, t_end);
                            cx.widget_action(uid, EdaCanvasAction::ScopeCursorsChanged(t, st.scope_cursor_b_ns));
                        }
                    }
                    DragMode::ScopeCursorB => {
                        if let Some(sess) = &st.scope_session {
                            let t_end = sess.t_end_ns.max(1.0);
                            let t_lo = safe_clamp(st.scope_t_lo_ns, 0.0, t_end - 0.5);
                            let t_hi = safe_clamp(st.scope_t_hi_ns, t_lo + 0.5, t_end);
                            let frac = ((fe.abs.x - self.scope_wave_rect.pos.x) / self.scope_wave_rect.size.x.max(1.0)).clamp(0.0, 1.0);
                            let t = (t_lo + frac * (t_hi - t_lo)).clamp(0.0, t_end);
                            cx.widget_action(uid, EdaCanvasAction::ScopeCursorsChanged(st.scope_cursor_a_ns, t));
                        }
                    }
                    DragMode::ScopePan => {
                        if let Some(sess) = &st.scope_session {
                            let t_end = sess.t_end_ns.max(1.0);
                            let span = (self.scope_pan_t0.1 - self.scope_pan_t0.0).max(0.5);
                            let dx_frac = (fe.abs.x - self.drag_start.x) / self.scope_wave_rect.size.x.max(1.0);
                            let new_lo = (self.scope_pan_t0.0 - dx_frac * span).clamp(0.0, (t_end - span).max(0.0));
                            cx.widget_action(uid, EdaCanvasAction::ScopeWindowChanged(new_lo, (new_lo + span).min(t_end)));
                        }
                    }
                    DragMode::ScopeMinimap => {
                        if let Some(sess) = &st.scope_session {
                            let t_end = sess.t_end_ns.max(1.0);
                            let span = (st.scope_t_hi_ns - st.scope_t_lo_ns).max(0.5);
                            let frac = ((fe.abs.x - self.scope_minimap_rect.pos.x) / self.scope_minimap_rect.size.x.max(1.0)).clamp(0.0, 1.0);
                            let new_lo = (frac * t_end - span * 0.5).clamp(0.0, (t_end - span).max(0.0));
                            cx.widget_action(uid, EdaCanvasAction::ScopeWindowChanged(new_lo, (new_lo + span).min(t_end)));
                        }
                    }
                    DragMode::SpiceCursorA => {
                        let szoom = if self.spice_x_zoom >= 1.0 { self.spice_x_zoom } else { 1.0 };
                        let half_span = (1.0 / szoom).clamp(0.125, 1.0);
                        let center = (if self.spice_x_zoom >= 1.0 { self.spice_x_center } else { 1.0 }).clamp(half_span, 2.0 - half_span);
                        let t_lo = (center - half_span).max(0.0);
                        let t_span = ((center + half_span).min(2.0) - t_lo).max(0.05);
                        let frac = ((fe.abs.x - self.spice_plot_rect.pos.x) / self.spice_plot_rect.size.x.max(1.0)).clamp(0.0, 1.0);
                        let t = (t_lo + frac * t_span).clamp(0.0, 2.0);
                        cx.widget_action(uid, EdaCanvasAction::SpiceCursorsChanged(t, st.spice_cursor_b_ns));
                    }
                    DragMode::SpiceCursorB => {
                        let szoom = if self.spice_x_zoom >= 1.0 { self.spice_x_zoom } else { 1.0 };
                        let half_span = (1.0 / szoom).clamp(0.125, 1.0);
                        let center = (if self.spice_x_zoom >= 1.0 { self.spice_x_center } else { 1.0 }).clamp(half_span, 2.0 - half_span);
                        let t_lo = (center - half_span).max(0.0);
                        let t_span = ((center + half_span).min(2.0) - t_lo).max(0.05);
                        let frac = ((fe.abs.x - self.spice_plot_rect.pos.x) / self.spice_plot_rect.size.x.max(1.0)).clamp(0.0, 1.0);
                        let t = (t_lo + frac * t_span).clamp(0.0, 2.0);
                        cx.widget_action(uid, EdaCanvasAction::SpiceCursorsChanged(st.spice_cursor_a_ns, t));
                    }
                    DragMode::None => {}
                }
            }
            Hit::FingerUp(fe) => {
                if self.drag_mode == DragMode::BoxZoom {
                    if let Some(st) = self.state.clone() {
                        let bx0 = self.drag_start.x.min(fe.abs.x);
                        let by0 = self.drag_start.y.min(fe.abs.y);
                        let bw = (self.drag_start.x - fe.abs.x).abs();
                        let bh = (self.drag_start.y - fe.abs.y).abs();
                        if bw > 14.0 && bh > 14.0 && self.die_2d_rect.size.x > 1.0 {
                            let bcx = bx0 + bw * 0.5;
                            let bcy = by0 + bh * 0.5;
                            // Die-space normalized coordinate [-0.5..0.5] of box center
                            let nx = (bcx - self.die_2d_rect.pos.x) / self.die_2d_rect.size.x - 0.5;
                            let ny = (bcy - self.die_2d_rect.pos.y) / self.die_2d_rect.size.y - 0.5;
                            let factor = (self.die_2d_vp.size.x / bw).min(self.die_2d_vp.size.y / bh);
                            let nz = (st.zoom * factor * 0.90).clamp(0.5, 20.0);
                            cx.widget_action(uid, EdaCanvasAction::Camera2DChanged { zoom: nz, pan_x: -nx, pan_y: -ny });
                        }
                    }
                    self.area.redraw(cx);
                }
                self.drag_mode = DragMode::None;
            }
            Hit::FingerScroll(fs) => {
                if let Some(st) = self.state.clone() {
                    let mult = if fs.scroll.y < 0.0 { 1.18 } else { 1.0 / 1.18 };
                    let p = dvec2(fs.abs.x, fs.abs.y - self.vec_y_offset);
                    if self.scope_only || self.scope_wave_rect.size.x > 1.0 {
                        if self.scope_sig_rect.contains(p) && self.scope_max_scroll_y > 0.5 {
                            let next_y = (st.scope_scroll_y - fs.scroll.y * 0.5).clamp(0.0, self.scope_max_scroll_y);
                            cx.widget_action(uid, EdaCanvasAction::ScopeScrollY(next_y));
                            return;
                        }
                        if self.scope_wave_rect.contains(p) {
                            if let Some(sess) = &st.scope_session {
                                let t_end = sess.t_end_ns.max(1.0);
                                let t_lo = safe_clamp(st.scope_t_lo_ns, 0.0, t_end - 0.5);
                                let t_hi = safe_clamp(st.scope_t_hi_ns, t_lo + 0.5, t_end);
                                let old_span = (t_hi - t_lo).max(0.5);
                                let frac = ((p.x - self.scope_wave_rect.pos.x) / self.scope_wave_rect.size.x.max(1.0)).clamp(0.0, 1.0);
                                let anchor = t_lo + frac * old_span;
                                let new_span = (old_span / mult).clamp((t_end / 32.0).max(1.2), t_end);
                                let new_lo = (anchor - frac * new_span).clamp(0.0, (t_end - new_span).max(0.0));
                                cx.widget_action(uid, EdaCanvasAction::ScopeWindowChanged(new_lo, (new_lo + new_span).min(t_end)));
                            }
                            return;
                        }
                        if self.scope_only {
                            return;
                        }
                    }
                    if self.signoff_code_rect.size.x > 1.0 && self.signoff_code_rect.contains(fs.abs) {
                        let step = if fs.scroll.y < 0.0 { 3isize } else { -3isize };
                        let next = (self.signoff_scroll_line as isize + step)
                            .clamp(0, self.signoff_max_scroll_line as isize) as usize;
                        if next != self.signoff_scroll_line {
                            self.signoff_scroll_line = next;
                            self.area.redraw(cx);
                        }
                        return;
                    }
                    if self.spice_plot_rect.size.x > 1.0 && self.spice_plot_rect.contains(fs.abs) {
                        // SPICE3 waveform interactive X-axis zoom (1x..8x around cursor)!
                        let old_z = if self.spice_x_zoom >= 1.0 { self.spice_x_zoom } else { 1.0 };
                        let old_c = if self.spice_x_zoom >= 1.0 { self.spice_x_center } else { 1.0 };
                        let old_h = (1.0 / old_z).clamp(0.125, 1.0);
                        let t_lo = (old_c - old_h).max(0.0);
                        let t_hi = (old_c + old_h).min(2.0);
                        let frac = ((fs.abs.x - self.spice_plot_rect.pos.x) / self.spice_plot_rect.size.x.max(1.0)).clamp(0.0, 1.0);
                        let anchor_t = t_lo + frac * (t_hi - t_lo);
                        let new_z = (old_z * mult).clamp(1.0, 8.0);
                        let new_h = (1.0 / new_z).clamp(0.125, 1.0);
                        self.spice_x_zoom = new_z;
                        self.spice_x_center = anchor_t.clamp(new_h, 2.0 - new_h);
                        self.area.redraw(cx);
                        return;
                    }
                    if st.view_mode == ViewMode::Floorplan2D && self.die_2d_vp.size.x > 1.0 && self.die_2d_vp.contains(fs.abs) {
                        // True cursor-centered optical zoom (0.5x..20x)!
                        let nz = (st.zoom * mult).clamp(0.5, 20.0);
                        let vp_cx = self.die_2d_vp.pos.x + self.die_2d_vp.size.x * 0.5;
                        let vp_cy = self.die_2d_vp.pos.y + self.die_2d_vp.size.y * 0.5;
                        let die_nx = (fs.abs.x - (vp_cx + st.pan_2d.0 * self.die_2d_fit_sz * st.zoom)) / (self.die_2d_fit_sz * st.zoom).max(1.0);
                        let die_ny = (fs.abs.y - (vp_cy + st.pan_2d.1 * self.die_2d_fit_sz * st.zoom)) / (self.die_2d_fit_sz * st.zoom).max(1.0);
                        let new_pan_x = ((fs.abs.x - vp_cx) / (self.die_2d_fit_sz * nz) - die_nx).clamp(-1.5, 1.5);
                        let new_pan_y = ((fs.abs.y - vp_cy) / (self.die_2d_fit_sz * nz) - die_ny).clamp(-1.5, 1.5);
                        cx.widget_action(uid, EdaCanvasAction::Camera2DChanged { zoom: nz, pan_x: new_pan_x, pan_y: new_pan_y });
                    } else if self.cad_3d_rect.size.x > 1.0 && self.cad_3d_rect.contains(fs.abs) {
                        let nz = (st.zoom * mult).clamp(0.5, 4.0);
                        cx.widget_action(uid, EdaCanvasAction::ZoomChanged(nz));
                    }
                }
            }
            _ => {}
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        let rect = cx.walk_turtle(walk);
        self.last_rect = rect;
        self.draw_bg.draw_abs(cx, rect);
        self.area = self.draw_bg.area();

        let Some(st) = self.state.clone() else {
            return DrawStep::done();
        };
        self.cur_theme = st.layout.theme;
        self.cur_lang = st.layout.lang;

        // Makepad `flow: Down` with a `Fill` sibling above shifts DrawQuad/DrawText via align_list;
        // mirror the exact bottom-aligned offset for DrawVector (`draw_vec`/`draw_hud`) when docked!
        let (aligned_y, vec_dy) = if self.scope_only {
            let pass_h = cx.current_pass_size().y.max(500.0);
            let scope_max = st.maximized_pane == Some(PaneId::ScopeWaveform);
            let dock_h = if st.agent_open && st.dock_mode == DockMode::Bottom && !scope_max {
                st.layout.codex_bottom_h + 6.0
            } else {
                0.0
            };
            let ay = if scope_max {
                rect.pos.y
            } else {
                (pass_h - 24.0 - dock_h - rect.size.y).max(rect.pos.y)
            };
            (ay, ay - rect.pos.y)
        } else {
            (rect.pos.y, 0.0)
        };
        self.vec_y_offset = vec_dy;
        if self.scope_only {
            let clip = vec4(
                rect.pos.x as f32,
                aligned_y as f32,
                (rect.pos.x + rect.size.x) as f32,
                (aligned_y + rect.size.y) as f32,
            );
            self.draw_vec.draw_clip = clip;
            self.draw_hud.draw_clip = clip;
        }

        self.texts.clear();
        self.max_btn_rects.clear();
        self.hdr_rects.clear();
        self.split_rects.clear();
        self.manifest_row_rects.clear();
        self.pareto_hits.clear();
        self.die_z_btn_rects.clear();
        self.scope_row_rects.clear();
        self.scope_grp_rects.clear();
        self.spice_plot_rect = Rect::default();
        self.die_2d_vp = Rect::default();
        self.die_2d_rect = Rect::default();
        self.cad_3d_rect = Rect::default();
        self.signoff_code_rect = Rect::default();
        self.scope_wave_rect = Rect::default();
        self.scope_minimap_rect = Rect::default();
        self.scope_sig_rect = Rect::default();
        self.draw_vec.begin();
        self.draw_hud.begin();

        if self.scope_only {
            self.draw_scope(cx, &st, rect);
        } else if let Some(max_p) = st.maximized_pane {
            match max_p {
                PaneId::CadTwin => self.draw_doc_tab(cx, &st, DocTab::PhysicalTwin, rect, true),
                PaneId::ParetoPlot => self.draw_doc_tab(cx, &st, DocTab::ParetoDse, rect, true),
                PaneId::DiffMatrix => self.draw_diff_matrix(cx, &st, rect),
                PaneId::VerifySpice => self.draw_doc_tab(cx, &st, DocTab::SpiceBitline, rect, true),
                PaneId::VerifyPdnBow => self.draw_doc_tab(cx, &st, DocTab::PdnWarpage, rect, true),
                PaneId::VerifyBerEcc => self.draw_doc_tab(cx, &st, DocTab::BerEcc, rect, true),
                PaneId::VerifyManifest => self.draw_doc_tab(cx, &st, DocTab::SignoffPack, rect, true),
                _ => self.draw_doc_tab(cx, &st, st.doc_tab, rect, true),
            }
        } else {
            match st.viewport_layout {
                ViewportLayout::Focus1Up | ViewportLayout::Zen => {
                    self.draw_doc_tab(cx, &st, st.doc_tab, rect, true);
                }
                ViewportLayout::Split2Up => {
                    let sec = if st.secondary_doc_tab == st.doc_tab {
                        DocTab::next_pair_excluding(st.doc_tab, st.secondary_doc_tab)
                    } else {
                        st.secondary_doc_tab
                    };
                    let sp = 6.0;
                    let frac = st.layout.split_2up_ratio.clamp(0.25, 0.75);
                    if st.layout.split_2up_vertical {
                        let w1 = ((rect.size.x - sp) * frac).round();
                        let w2 = (rect.size.x - sp - w1).max(160.0);
                        let r1 = Rect { pos: rect.pos, size: dvec2(w1, rect.size.y) };
                        let sp_r = Rect { pos: dvec2(rect.pos.x + w1, rect.pos.y), size: dvec2(sp, rect.size.y) };
                        let r2 = Rect { pos: dvec2(rect.pos.x + w1 + sp, rect.pos.y), size: dvec2(w2, rect.size.y) };
                        self.draw_doc_tab(cx, &st, st.doc_tab, r1, false);
                        self.draw_doc_tab(cx, &st, sec, r2, false);
                        self.draw_internal_splitter(InternalSplitKind::Split2UpX, sp_r, rect, true);
                    } else {
                        let h1 = ((rect.size.y - sp) * frac).round();
                        let h2 = (rect.size.y - sp - h1).max(140.0);
                        let r1 = Rect { pos: rect.pos, size: dvec2(rect.size.x, h1) };
                        let sp_r = Rect { pos: dvec2(rect.pos.x, rect.pos.y + h1), size: dvec2(rect.size.x, sp) };
                        let r2 = Rect { pos: dvec2(rect.pos.x, rect.pos.y + h1 + sp), size: dvec2(rect.size.x, h2) };
                        self.draw_doc_tab(cx, &st, st.doc_tab, r1, false);
                        self.draw_doc_tab(cx, &st, sec, r2, false);
                        self.draw_internal_splitter(InternalSplitKind::Split2UpY, sp_r, rect, false);
                    }
                }
                ViewportLayout::Overview4Up => {
                    self.draw_overview_4up(cx, &st, rect);
                }
            }
        }

        self.draw_vec.end(cx);
        self.draw_hud.end(cx);
        let texts = std::mem::take(&mut self.texts);
        for (x, y, col, is_bold, s) in texts {
            if is_bold {
                self.draw_bold.color = col;
                self.draw_bold.draw_abs(cx, dvec2(x, y), &s);
            } else {
                self.draw_txt.color = col;
                self.draw_txt.draw_abs(cx, dvec2(x, y), &s);
            }
        }
        DrawStep::done()
    }
}

impl EdaCanvasRef {
    pub fn sync_state(&self, cx: &mut Cx, state: &StudioState) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.sync_state(cx, state);
        }
    }
    pub fn action(&self, actions: &Actions) -> EdaCanvasAction {
        if let Some(item) = actions.find_widget_action(self.widget_uid()) {
            return item.cast();
        }
        EdaCanvasAction::None
    }
    pub fn collect_rects(&self, out: &mut BTreeMap<String, crate::ux_probe::ControlSnapshot>) {
        if let Some(inner) = self.borrow() {
            inner.collect_rects(out);
        }
    }
}
