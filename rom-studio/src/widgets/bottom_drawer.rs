//! Collapsible, Draggable & Maximizable Persistent Bottom Engineering Drawer (`⌘B`) (ROM-3D Studio v3).
//! Tabs:
//! 1. `Constraints (X/8 Atomic)` — clickable rows cross-probe straight to failing overlay/plot!
//! 2. `TimeCursor NL` — model-agnostic N-layer decode & Skydive pipeline + interactive A/B Δt cursors!
//! 3. `Physics Curves` — live bitline transient & BER→ECC cliff!
//! 4. `Solvers & Assumptions` — thermal conductivity k_Si/k_BEOL/R_TIM, SOR residuals, α_eff, & Tier-1 scales!

use crate::i18n::{gate_name_tr, tr};
use crate::model::{DockMode, DrawerTab, PaneId, StudioState};
use crate::theme::CanvasPalette;
use makepad_widgets::*;
use rom_studio::physics::{detect_native_eda_engines, sample_timecursor};
use std::collections::BTreeMap;

fn display_px_w(s: &str, ascii_px: f64) -> f64 {
    s.chars()
        .map(|c| if c.is_ascii() { ascii_px } else { ascii_px * 1.55 })
        .sum()
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum BottomDrawerAction {
    #[default]
    None,
    SelectTab(DrawerTab),
    ToggleCollapse,
    ToggleMaximize,
    ScrubTime(f64),
    SetTimeCursors(f64, f64),
    CrossProbeGate(u8),
}

script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*
    use mod.draw.*

    mod.widgets.BottomDrawerBase = #(BottomDrawer::register_widget(vm))

    mod.widgets.BottomDrawer = set_type_default() do mod.widgets.BottomDrawerBase{
        width: Fill height: 222
        draw_bg +: { pixel: fn() { return #x090C11 } }
        draw_vec: DrawVector{}
        draw_lbl: DrawText{
            text_style: mod.widgets.eda.FONT_MONO{font_size: 9.0}
            color: #xCFD9E8
        }
        draw_hdr: DrawText{
            text_style: mod.widgets.eda.FONT_BOLD{font_size: 9.0}
            color: #x738199
        }
    }
}

#[derive(Script, ScriptHook, Widget)]
pub struct BottomDrawer {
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
    draw_lbl: DrawText,
    #[redraw]
    #[live]
    draw_hdr: DrawText,
    #[rust]
    area: Area,
    #[rust]
    state: Option<StudioState>,
    #[rust]
    tab_rects: [(DrawerTab, Rect); 5],
    #[rust]
    max_rect: Rect,
    #[rust]
    collapse_rect: Rect,
    #[rust]
    scrub_rect: Rect,
    #[rust]
    gate_row_rects: Vec<(u8, Rect)>,
    #[rust]
    scrubbing: bool,
    #[rust]
    vec_y_offset: f64,
    #[rust]
    last_aligned_rect: Rect,
    #[rust]
    texts: Vec<(f64, f64, Vec4, bool, String)>,
}

impl BottomDrawer {
    pub fn sync_state(&mut self, cx: &mut Cx, state: &StudioState) {
        self.state = Some(state.clone());
        let scope_dock = state.drawer_tab == DrawerTab::ScopeVcd
            && (state.drawer_open || state.maximized_pane == Some(PaneId::ScopeWaveform));
        self.walk.height = if scope_dock {
            // Render only the 28px dock tab bar; `scope_dock_wrap` underneath hosts the live GPU oscilloscope!
            Size::Fixed(28.0)
        } else if state.maximized_pane == Some(PaneId::BottomDrawer) {
            Size::fill()
        } else if state.drawer_open {
            Size::Fixed(state.layout.drawer_h.clamp(110.0, 560.0))
        } else {
            Size::Fixed(28.0)
        };
        self.area.redraw(cx);
    }

    pub fn collect_rects(&self, out: &mut BTreeMap<String, crate::ux_probe::ControlSnapshot>) {
        let dy = self.vec_y_offset;
        let shift = |r: Rect| Rect { pos: dvec2(r.pos.x, r.pos.y + dy), size: r.size };
        let mut add = |k: &str, r: Rect| {
            out.insert(
                k.to_string(),
                crate::ux_probe::ControlSnapshot {
                    rect: crate::ux_probe::rect_arr(r),
                    visible: r.size.x > 1.0 && r.size.y > 1.0,
                },
            );
        };
        add("drawer_rect", self.last_aligned_rect);
        add("drawer_max", shift(self.max_rect));
        add("drawer_collapse", shift(self.collapse_rect));
        for (tab, r) in self.tab_rects {
            let k = match tab {
                DrawerTab::Constraints8 => "drawer_tab_constraints",
                DrawerTab::TimeCursor40L => "drawer_tab_timecursor",
                DrawerTab::ScopeVcd => "drawer_tab_scope",
                DrawerTab::PhysicsCurves => "drawer_tab_curves",
                DrawerTab::SolversTier012 => "drawer_tab_solvers",
            };
            add(k, shift(r));
        }
        add("drawer_scrub_rect", shift(self.scrub_rect));
    }

    fn fill_rect(&mut self, x: f64, y: f64, w: f64, h: f64, col: Vec4) {
        let vy = y + self.vec_y_offset;
        self.draw_vec.set_color(col.x, col.y, col.z, col.w);
        self.draw_vec.rect(x as f32, vy as f32, w as f32, h as f32);
        self.draw_vec.fill();
    }

    fn round_box(&mut self, x: f64, y: f64, w: f64, h: f64, r: f64, fill: Vec4, stroke: Option<Vec4>) {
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

    fn draw_line(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, w: f32, col: Vec4) {
        let dy = self.vec_y_offset;
        self.draw_vec.set_color(col.x, col.y, col.z, col.w);
        self.draw_vec.move_to(x1 as f32, (y1 + dy) as f32);
        self.draw_vec.line_to(x2 as f32, (y2 + dy) as f32);
        self.draw_vec.stroke(w);
    }

    fn text(&mut self, _cx: &mut Cx2d, x: f64, y: f64, col: Vec4, s: &str) {
        self.texts.push((x, y, col, false, s.to_string()));
    }

    fn text_hdr(&mut self, _cx: &mut Cx2d, x: f64, y: f64, col: Vec4, s: &str) {
        self.texts.push((x, y, col, true, s.to_string()));
    }

    fn draw_constraints_8(&mut self, cx: &mut Cx2d, st: &StudioState, bx: f64, by: f64, bw: f64, bh: f64) {
        self.gate_row_rects.clear();
        let pal = CanvasPalette::for_theme(st.layout.theme);
        let lang = st.layout.lang;
        let compact = bw < 740.0;
        let c_id = bx + 10.0;
        let c_name = bx + 26.0;
        let c_eng = bx + bw * 0.30;
        let c_base = bx + bw * if compact { 0.38 } else { 0.47 };
        let c_cand = bx + bw * if compact { 0.52 } else { 0.60 };
        let c_lim = bx + bw * if compact { 0.65 } else { 0.72 };
        let c_slk = bx + bw * if compact { 0.79 } else { 0.83 };
        let c_gate = bx + bw - 48.0;

        let hy = by + 4.0;
        let mut_col = pal.txt_dim;
        self.text_hdr(cx, c_id, hy, mut_col, "#");
        self.text_hdr(
            cx,
            c_name,
            hy,
            mut_col,
            if compact {
                tr(lang, "ATOMIC GATE (PROBE)", "原子门限 (定位)")
            } else {
                tr(lang, "ATOMIC GATE (CLICK TO PROBE)", "原子门限 (点击联动定位)")
            },
        );
        if !compact {
            self.text_hdr(cx, c_eng, hy, mut_col, tr(lang, "PHYSICS ENGINE", "物理求解引擎"));
        }
        self.text_hdr(cx, c_base, hy, mut_col, &format!("{}: {}", tr(lang, "BASE", "基线"), st.baseline_branch.to_uppercase()));
        self.text_hdr(cx, c_cand, hy, mut_col, &st.active_branch.to_uppercase());
        self.text_hdr(cx, c_lim, hy, mut_col, tr(lang, "LIMIT", "门限"));
        self.text_hdr(cx, c_slk, hy, mut_col, if compact { tr(lang, "SLACK", "余量") } else { tr(lang, "EDA SLACK", "EDA 余量") });
        self.text_hdr(cx, c_gate, hy, mut_col, tr(lang, "GATE", "状态"));
        self.draw_line(bx + 8.0, by + 19.0, bx + bw - 8.0, by + 19.0, 1.0, pal.border_card);

        let name_max = if compact { ((c_base - c_name - 8.0) / 6.7).max(12.0) as usize } else { 32 };
        let row_h = ((bh - 22.0) / 8.0).clamp(15.0, 34.0);
        for (i, g) in st.sol.gates.iter().enumerate() {
            let ry = by + 21.0 + (i as f64) * row_h;
            if ry + row_h > by + bh + 2.0 {
                break;
            }
            let rr = Rect { pos: dvec2(bx + 8.0, ry - 1.0), size: dvec2(bw - 16.0, row_h - 1.0) };
            self.gate_row_rects.push((g.id as u8, rr));
            if i % 2 == 1 {
                self.fill_rect(rr.pos.x, rr.pos.y, rr.size.x, rr.size.y, pal.bg_row_alt);
            }
            let bg_val = st.main_sol.gates.get(i).map(|x| x.value_str.as_str()).unwrap_or("-");
            let bg_pass = st.main_sol.gates.get(i).map(|x| x.pass).unwrap_or(false);
            let ok_c = pal.txt_pass;
            let err_c = pal.txt_fail;
            let txt_c = pal.txt_primary;
            let sec_c = pal.txt_muted;

            let raw_name = gate_name_tr(lang, g.id, &g.name);
            let gname: String = if raw_name.chars().count() > name_max {
                format!("{}…", raw_name.chars().take(name_max.saturating_sub(1)).collect::<String>())
            } else {
                raw_name
            };
            self.text(cx, c_id, ry + 1.5, mut_col, &format!("{}", g.id));
            self.text(cx, c_name, ry + 1.5, txt_c, &gname);
            if !compact {
                self.text(cx, c_eng, ry + 1.5, sec_c, &g.engine);
            }
            self.text(cx, c_base, ry + 1.5, if bg_pass { sec_c } else { err_c }, bg_val);
            self.text(cx, c_cand, ry + 1.5, txt_c, &g.value_str);
            self.text(cx, c_lim, ry + 1.5, mut_col, &g.limit_str);
            self.text(cx, c_slk, ry + 1.5, if g.pass { ok_c } else { err_c }, &g.slack_str);
            self.text(
                cx,
                c_gate,
                ry + 1.5,
                if g.pass { ok_c } else { err_c },
                if g.pass { tr(lang, "PASS", "通过") } else { tr(lang, "FAIL", "失败") },
            );
        }
    }

    fn draw_timecursor_nl(&mut self, cx: &mut Cx2d, st: &StudioState, bx: f64, by: f64, bw: f64, bh: f64) {
        let pal = CanvasPalette::for_theme(st.layout.theme);
        let lang = st.layout.lang;
        let ml = bx + 150.0;
        let mr = bx + bw - 16.0;
        let pw = (mr - ml).max(120.0);
        self.scrub_rect = Rect {
            pos: dvec2(ml, by + 6.0),
            size: dvec2(pw, bh - 12.0),
        };

        let sample = sample_timecursor(&st.sol, st.time_cursor);
        let t_tot_ms = sample.t_total_ms;
        let play_x = ml + st.time_cursor.clamp(0.0, 1.0) * pw;
        let ca_x = ml + st.tc_cursor_a.clamp(0.0, 1.0) * pw;
        let dt_ab_ms = (st.time_cursor - st.tc_cursor_a) * t_tot_ms;

        let dt_lbl = format!("Δt(A→B) {:+.3}ms", dt_ab_ms);
        let dt_w = ((dt_lbl.chars().count() as f64) * 7.4 + 18.0).clamp(108.0, 204.0);
        let dt_x = (mr - dt_w).max(ml);
        let pill_max_r = (dt_x - 6.0).max(ml + 120.0);
        let pill_w = ((sample.label.len() as f64) * 6.9 + 20.0).clamp(120.0, (pill_max_r - ml).max(120.0).min(310.0));
        let pill_x = (play_x - pill_w * 0.5).clamp(ml, (pill_max_r - pill_w).max(ml));

        // Time ticks — hide any label that would overlap either the playhead pill or Δt(A→B) pill!
        for k in 0..=5 {
            let u = k as f64 / 5.0;
            let tx = ml + u * pw;
            self.draw_line(tx, by + 20.0, tx, by + bh - 8.0, 1.0, pal.border_grid);
            let lx = if k == 5 { tx - 38.0 } else if k == 0 { tx } else { tx - 16.0 };
            let tick_r = lx + 44.0;
            let hits_pill = tick_r > pill_x - 6.0 && lx < pill_x + pill_w + 6.0;
            let hits_dt = tick_r > dt_x - 6.0 && lx < dt_x + dt_w + 6.0;
            if !hits_pill && !hits_dt {
                self.text(cx, lx, by + 4.0, pal.txt_dim, &format!("{:.2}ms", u * t_tot_ms));
            }
        }

        let n_layers = st.params.model.num_layers.max(1);
        let n_attn = st.params.model.num_attn_layers().max(1);
        let n_lin = n_layers.saturating_sub(n_attn);
        let lane_h = ((bh - 26.0) / 5.0).clamp(22.0, 44.0);
        let lanes = [
            (tr(lang, "L0 Embed / Prefetch", "L0 嵌入 / 预取").to_string(), by + 24.0),
            (format!("{n_lin}× {} {}", st.params.model.fast_layer_tag, tr(lang, "ROM Reads", "ROM 读取")), by + 24.0 + lane_h),
            (format!("{n_attn}× {} + {}", st.params.model.attn_layer_tag, tr(lang, "KV Stall", "KV 阻塞")), by + 24.0 + lane_h * 2.0),
            (format!("{} MAC + {}", st.params.effective_mac_label(), st.params.skydive.code()), by + 24.0 + lane_h * 3.0),
            (tr(lang, "Power (Dec / Burst)", "功耗 (解码 / 峰值)").to_string(), by + 24.0 + lane_h * 4.0),
        ];
        for (lbl, ly) in &lanes {
            self.text(cx, bx + 10.0, ly + 2.0, pal.txt_secondary, lbl);
            self.draw_line(ml, ly + lane_h - 4.0, mr, ly + lane_h - 4.0, 1.0, pal.border_grid);
        }

        // Dynamic live legend
        let bar_h = (lane_h - 10.0).clamp(11.0, 18.0);
        self.fill_rect(ml, lanes[0].1 + 2.0, (pw * 0.035).max(16.0), bar_h, vec4(0.22, 0.74, 0.97, 0.90));
        self.text(
            cx,
            ml + 24.0,
            lanes[0].1 + 2.0,
            pal.txt_cyan,
            &format!("{} ({})", st.params.model.name, tr(lang, "Click=B · Shift+Click=A", "点击移B · Shift+点移A")),
        );
        self.fill_rect(mr - 236.0, lanes[0].1 + 5.0, 8.0, 7.0, vec4(0.14, 0.62, 0.36, 1.0));
        self.text(cx, mr - 224.0, lanes[0].1 + 2.0, pal.txt_pass, &format!("{:.1}% {}", st.sol.timing.real_kv_overlap_pct, tr(lang, "ROM Ov", "ROM 重叠")));
        self.fill_rect(mr - 122.0, lanes[0].1 + 5.0, 8.0, 7.0, vec4(0.70, 0.46, 0.14, 1.0));
        self.text(cx, mr - 110.0, lanes[0].1 + 2.0, pal.txt_warn, &format!("{:.1}µs {}", st.sol.timing.kv_stall_per_attn_us, tr(lang, "KV Stall", "KV 等待")));

        // Dynamic N-layer rendering matching active model!
        let step = pw / n_layers as f64;
        let cadence = st.params.model.qsa_cadence.max(1);
        let ov_frac = (st.sol.timing.real_kv_overlap_pct / 100.0).clamp(0.10, 0.65);
        for i in 0..n_layers {
            let x = ml + (i as f64) * step;
            let w = (step - 1.5).max(2.0);
            let is_attn = cadence == 1 || (i + 1) % cadence == 0;
            let is_cur = i == sample.layer_idx;
            if is_attn {
                let ov_w = (w * ov_frac).max(2.0);
                let kv_w = (w - ov_w).max(1.5);
                let col_ov = if is_cur { vec4(0.36, 0.92, 0.59, 1.0) } else { vec4(0.14, 0.62, 0.36, 0.95) };
                let col_kv = if is_cur { vec4(0.97, 0.68, 0.16, 1.0) } else { vec4(0.64, 0.42, 0.13, 0.78) };
                self.fill_rect(x, lanes[2].1 + 2.0, ov_w, bar_h, col_ov);
                self.fill_rect(x + ov_w + 0.5, lanes[2].1 + 2.0, kv_w, bar_h, col_kv);
            } else {
                let col = if is_cur { vec4(0.24, 0.58, 0.96, 1.0) } else { vec4(0.17, 0.40, 0.72, 0.92) };
                self.fill_rect(x, lanes[1].1 + 2.0, w, bar_h, col);
            }
        }

        // Dynamic MAC continuous bar + ViT vision burst windows
        self.fill_rect(ml, lanes[3].1 + 2.0, pw, bar_h, if pal.is_light { vec4(0.92, 0.78, 0.50, 0.72) } else { vec4(0.55, 0.37, 0.09, 0.68) });
        for &bf in &[0.12_f64, 0.58] {
            let vx = ml + bf * pw;
            let vw = pw * 0.10;
            self.fill_rect(vx, lanes[3].1 + 2.0, vw, bar_h, vec4(0.96, 0.65, 0.14, 0.96));
            self.text(cx, vx + 4.0, lanes[3].1 + 2.0, vec4(0.06, 0.08, 0.11, 1.0), &format!("ViT {}", st.params.skydive.code()));
        }

        // Instantaneous chip power waveform
        let p_dec = st.sol.timing.p_chip_dec_w;
        let p_bst = st.sol.timing.p_chip_burst_w;
        let pcol = pal.txt_fail;
        self.draw_vec.set_color(pcol.x, pcol.y, pcol.z, 1.0);
        let p_base_y = lanes[4].1 + lane_h - 6.0;
        for k in 0..=64 {
            let u = k as f64 / 64.0;
            let px = ml + u * pw;
            let burst = (0.12..=0.22).contains(&u) || (0.58..=0.68).contains(&u);
            let wv = if burst { p_bst } else { p_dec };
            let py = p_base_y - ((wv - 8.0) / 36.0).clamp(0.0, 1.0) * (bar_h + 2.0) + self.vec_y_offset;
            if k == 0 { self.draw_vec.move_to(px as f32, py as f32); } else { self.draw_vec.line_to(px as f32, py as f32); }
        }
        self.draw_vec.stroke(1.6);
        self.text(cx, mr - 114.0, lanes[4].1 + 2.0, pal.txt_fail, &format!("{:.1}W / {:.1}W", p_dec, p_bst));

        // Reference Cursor A (amber) + Playhead Cursor B (cyan/blue)
        self.draw_line(ca_x, by + 20.0, ca_x, by + bh - 6.0, 1.3, pal.txt_warn);
        self.text(cx, ca_x + 3.0, by + 20.0, pal.txt_warn, "A");

        self.draw_line(play_x, by + 20.0, play_x, by + bh - 6.0, 2.0, pal.txt_accent);
        let pill_fill = if pal.is_light { vec4(0.86, 0.94, 1.0, 0.98) } else { vec4(0.06, 0.15, 0.25, 0.98) };
        let dt_fill = if pal.is_light { vec4(1.0, 0.95, 0.84, 0.98) } else { vec4(0.14, 0.10, 0.04, 0.96) };
        self.round_box(pill_x, by + 2.0, pill_w, 16.0, 3.0, pill_fill, Some(pal.txt_accent));
        self.text(cx, pill_x + 7.0, by + 3.5, pal.txt_primary, &sample.label);
        if dt_x > pill_x + pill_w + 4.0 {
            self.round_box(dt_x, by + 2.0, dt_w, 16.0, 3.0, dt_fill, Some(pal.txt_warn));
            self.text(cx, dt_x + 7.0, by + 3.5, pal.txt_warn, &dt_lbl);
        }
    }

    fn draw_physics_curves_mini(&mut self, cx: &mut Cx2d, st: &StudioState, bx: f64, by: f64, bw: f64, bh: f64) {
        let pal = CanvasPalette::for_theme(st.layout.theme);
        let lang = st.layout.lang;
        let half = (bw - 30.0) * 0.5;
        let lx = bx + 12.0;
        let ly = by + 22.0;
        let lh = (bh - 32.0).max(50.0);
        self.round_box(lx, ly, half, lh, 4.0, pal.bg_plot, Some(pal.border_plot));
        self.text_hdr(
            cx,
            lx + 4.0,
            by + 5.0,
            pal.txt_secondary,
            &format!("{} ({}) · dV = {:.1} mV", tr(lang, "MNA Bitline", "MNA 位线仿真"), st.params.corner.code(), st.sol.circuit.bitline.dv_sense_strobe_mv),
        );
        let y80 = ly + lh * (1.0 - 80.0 / 210.0);
        self.draw_line(lx + 4.0, y80, lx + half - 4.0, y80, 1.0, vec4(0.92, 0.32, 0.32, 0.75));
        let ok_c = pal.txt_pass;
        self.draw_vec.set_color(ok_c.x, ok_c.y, ok_c.z, 1.0);
        for (i, &(tn, mv)) in st.sol.circuit.bitline.waveform_mv.iter().enumerate() {
            let px = lx + 6.0 + (tn / 2.0) * (half - 12.0);
            let py = ly + lh - (mv / 210.0).clamp(0.0, 1.0) * lh + self.vec_y_offset;
            if i == 0 { self.draw_vec.move_to(px as f32, py as f32); } else { self.draw_vec.line_to(px as f32, py as f32); }
        }
        self.draw_vec.stroke(1.8);

        let rx = lx + half + 10.0;
        self.round_box(rx, ly, half, lh, 4.0, pal.bg_plot, Some(pal.border_plot));
        self.text_hdr(
            cx,
            rx + 4.0,
            by + 5.0,
            pal.txt_secondary,
            &format!("{} · BER {:.2e} → {:.2}% ({})", tr(lang, "ECC Yield Cliff", "ECC 良率悬崖"), st.sol.circuit.active_raw_ber, st.sol.ecc.die_yield_pct, st.params.ecc.code()),
        );
        for &(col, pick) in &[(pal.txt_fail, 0usize), (pal.txt_pass, 1usize)] {
            self.draw_vec.set_color(col.x, col.y, col.z, 0.92);
            for (i, &(lb, y_sec, y_b4, _)) in st.sol.ecc.yield_cliff.iter().enumerate() {
                let px = rx + 6.0 + ((lb + 8.0) / 5.0) * (half - 12.0);
                let yp = if pick == 0 { y_sec } else { y_b4 };
                let py = ly + lh - (yp / 100.0) * (lh - 8.0) - 4.0 + self.vec_y_offset;
                if i == 0 { self.draw_vec.move_to(px as f32, py as f32); } else { self.draw_vec.line_to(px as f32, py as f32); }
            }
            self.draw_vec.stroke(1.8);
        }
    }

    /// Expanded Solver Assumptions, Convergence Residuals & Tier-1 Calibration Inspector (`P1-08` / `G6.1`)!
    fn draw_solvers_tier012(&mut self, cx: &mut Cx2d, st: &StudioState, bx: f64, by: f64, bw: f64, bh: f64) {
        let pal = CanvasPalette::for_theme(st.layout.theme);
        let lang = st.layout.lang;
        let cw = (bw - 36.0) / 3.0;
        let ch = (bh - 18.0).max(80.0);
        let y = by + 9.0;
        let th = &st.sol.thermal;
        let pdn = &st.sol.circuit.pdn;
        let wp = &st.sol.warpage;
        let cards = [
            (
                tr(lang, "TIER 0 · CTM & PDN", "TIER 0 · 实时热网与供电"),
                format!("{:.1}ms {}", st.sol.total_solve_us as f64 / 1000.0, tr(lang, "LIVE", "实时")),
                pal.txt_pass,
                if lang.is_zh() {
                    vec![
                        format!("3D热网 {}步 · 残差 {:.1e}°C", th.iterations, th.residual_c),
                        format!("供电KCL {}步 · 压降 {:.1}mV", pdn.iterations, pdn.peak_ir_mv),
                        format!("Suhir翘曲 {:.1}µm · α={:.1}ppm", wp.bow_um, wp.alpha_eff_ppm_k),
                        format!("{} {:.2}V {:.0}°C · 漏电 {:.1}W", st.params.corner.code(), st.params.effective_vdd_v(), st.params.effective_t_sink_c(), st.sol.timing.p_leak_w),
                    ]
                } else {
                    vec![
                        format!("CTM {}it · {:.1e}°C (kSi {:.0}/kB {:.1})", th.iterations, th.residual_c, th.k_si_w_mk, th.k_beol_w_mk),
                        format!("KCL PDN {}it · {:.1e}mV · {:.1}mV", pdn.iterations, pdn.residual_mv, pdn.peak_ir_mv),
                        format!("Suhir α {:.1}ppm · TIM {:.2} · {:.1}µm", wp.alpha_eff_ppm_k, th.r_tim_k_cm2_w, wp.bow_um),
                        format!("{} {:.2}V {:.0}°C · Lk {:.1}W · {:.2}×", st.params.corner.code(), st.params.effective_vdd_v(), st.params.effective_t_sink_c(), st.sol.timing.p_leak_w, st.params.corner.fmax_scale()),
                    ]
                },
            ),
            (
                tr(lang, "TIER 1 · 3-ENGINE CAL", "TIER 1 · 三引擎高精校准"),
                if st.calibration.calibrated {
                    format!("{}ms {} ✓", st.calibration.last_elapsed_ms, tr(lang, "CAL", "已校准"))
                } else {
                    tr(lang, "READY", "就绪").into()
                },
                if st.calibration.calibrated { pal.txt_pass } else { pal.txt_warn },
                if let Some(r) = &st.last_tier1 {
                    let sp = if r.used_external_ngspice {
                        if r.spice_version.is_empty() { "ngspice" } else { r.spice_version.as_str() }
                    } else {
                        "MNA-200"
                    };
                    let vl = if r.used_external_verilator {
                        if r.verilator_version.is_empty() { "Verilator" } else { r.verilator_version.as_str() }
                    } else {
                        "BCH-512 MC"
                    };
                    let ccx = if r.ccx_version.is_empty() { "CCX" } else { r.ccx_version.as_str() };
                    if lang.is_zh() {
                        vec![
                            if r.used_external_calculix {
                                format!("CCX 2.24: {:.1}°C · 翘曲 {:.1}µm", r.fea_t_peak_c, r.fea_bow_um)
                            } else {
                                format!("{}×{} 热网: {:.1}°C ({:+.2}°C)", r.fine_fem_grid, r.fine_fem_grid, r.fine_fem_t_peak_c, r.thermal_err_c)
                            },
                            if r.used_external_ngspice && r.spice_mc_runs > 0 {
                                format!("ngspice {:.1}mV · BSIM4 {}/{}MC", r.spice_dv_sense_mv, r.spice_mc_pass, r.spice_mc_runs)
                            } else {
                                format!("SPICE {:.1}mV ({:+.1}mV · {}点)", r.spice_dv_sense_mv, r.spice_err_mv, r.spice_waveform_mv.len())
                            },
                            if r.used_external_verilator && r.rtl_hw_selftest_pass {
                                format!("Verilator BCH ✓ ({}c · {}k)", r.rtl_cycles_simulated, (r.rtl_toggles / 1000).max(1))
                            } else {
                                format!("RTL {vl} ({}c · {}/{})", r.rtl_cycles_simulated, r.rtl_uncorrectable_cws, r.rtl_codewords_tested)
                            },
                            format!("校准: 热 ×{:.3} · 位线 ×{:.3}", st.calibration.thermal_scale, st.calibration.spice_dv_scale),
                        ]
                    } else {
                        vec![
                            if r.used_external_calculix {
                                format!("FEA: {ccx} ({} C3D8): {:.1}°C · Bow {:.1}µm", r.fea_elements, r.fea_t_peak_c, r.fea_bow_um)
                            } else {
                                format!("{}×{} FEM ({}ms): {:.1}°C (err {:+.2}°C)", r.fine_fem_grid, r.fine_fem_grid, r.fine_fem_ms, r.fine_fem_t_peak_c, r.thermal_err_c)
                            },
                            if r.used_external_ngspice && r.spice_mc_runs > 0 {
                                format!("SPICE: {sp} {:.1}mV · BSIM4 {}/{}MC ({:.2}V)", r.spice_dv_sense_mv, r.spice_mc_pass, r.spice_mc_runs, r.spice_sa_latch_v)
                            } else {
                                format!("SPICE: {sp} {:.1}mV ({:+.1}mV · {}pts)", r.spice_dv_sense_mv, r.spice_err_mv, r.spice_waveform_mv.len())
                            },
                            if r.used_external_verilator && r.rtl_hw_selftest_pass {
                                format!("RTL: {vl} Synth-BCH ✓ ({}c · {}k tog)", r.rtl_cycles_simulated, (r.rtl_toggles / 1000).max(1))
                            } else {
                                format!("RTL: {vl} ({}c .vcd · {}/{} err)", r.rtl_cycles_simulated, r.rtl_uncorrectable_cws, r.rtl_codewords_tested)
                            },
                            format!("Scales: therm ×{:.4} · bl ×{:.4}", st.calibration.thermal_scale, st.calibration.spice_dv_scale),
                        ]
                    }
                } else {
                    let eng = detect_native_eda_engines();
                    if lang.is_zh() {
                        vec![
                            match &eng.ccx_version {
                                Some(v) => format!("原生有限元: {v} ✓ (3D 热与翘曲就绪)"),
                                None => "热学: 内置 48×48 3D 有限差分".into(),
                            },
                            match &eng.ngspice_version {
                                Some(v) => format!("原生 SPICE: {v} ✓ (BSIM4 100次蒙特卡洛)"),
                                None => "SPICE: 内置 200 节点 MNA 求解器".into(),
                            },
                            match &eng.verilator_version {
                                Some(v) => format!("原生 RTL: {v} ✓ (可综合 BCH-512 硬件)"),
                                None => "RTL: 万次 BCH 蒙特卡洛".into(),
                            },
                            format!("校准系数: 热场 ×{:.4} · 位线 ×{:.4}", st.calibration.thermal_scale, st.calibration.spice_dv_scale),
                        ]
                    } else {
                        vec![
                            match &eng.ccx_version {
                                Some(v) => format!("Native FEA: {v} ✓ (C3D8 3D Thermal+Bow)"),
                                None => "Thermal: Built-in 48×48 3D FDM".into(),
                            },
                            match &eng.ngspice_version {
                                Some(v) => format!("Native SPICE: {v} ✓ (BSIM4 100-MC ready)"),
                                None => "SPICE: Built-in 200N Backward-Euler MNA".into(),
                            },
                            match &eng.verilator_version {
                                Some(v) => format!("Native RTL: {v} ✓ (Synth GF(2^10) BCH)"),
                                None => "RTL: 10K-CW Poisson/BCH Monte-Carlo".into(),
                            },
                            format!("Scales: therm ×{:.4} · bl ×{:.4}", st.calibration.thermal_scale, st.calibration.spice_dv_scale),
                        ]
                    }
                },
            ),
            (
                tr(lang, "TIER 2 · MODEL & PACK", "TIER 2 · 模型与流片包"),
                if st.last_tier2.is_some() { tr(lang, "10 FILES ✓", "10 文件 ✓").into() } else { tr(lang, "GATED", "需审批").into() },
                if st.last_tier2.is_some() { pal.txt_pass } else { pal.txt_warn },
                if lang.is_zh() {
                    vec![
                        format!("模型: {} ({}L · {:.1}GB)", st.params.model.name, st.params.model.num_layers, st.sol.tile.model_req_gb),
                        "签核: RedHawk · HSPICE · Calibre".into(),
                        if let Some(m) = &st.last_tier2 {
                            format!("已导出 {} 文件 + SHA256", m.artifacts.len())
                        } else {
                            "点击验证卡片 4 即可预览文件".into()
                        },
                        format!("工程: {}{} · {}", st.project_name, if st.dirty { "*" } else { "" }, st.active_branch),
                    ]
                } else {
                    vec![
                        format!("Model: {} ({}L · {:.1}B · {:.1}GB)", st.params.model.name, st.params.model.num_layers, st.params.model.total_params_b, st.sol.tile.model_req_gb),
                        "RedHawk-SC .py · HSPICE .sp · SVRF".into(),
                        if let Some(m) = &st.last_tier2 {
                            format!("Exported {} files + SHA256 -> {}", m.artifacts.len(), m.branch_name)
                        } else {
                            "Click Verify Card 4 rows to inspect".into()
                        },
                        format!("Proj: {}{} · {}", st.project_name, if st.dirty { "*" } else { "" }, st.active_branch),
                    ]
                },
            ),
        ];

        let max_px = (cw - 20.0).max(110.0);
        for (i, (title, badge, bcol, lines)) in cards.into_iter().enumerate() {
            let x = bx + 12.0 + (i as f64) * (cw + 6.0);
            self.round_box(x, y, cw, ch, 5.0, pal.bg_card, Some(pal.border_card));
            self.text_hdr(cx, x + 10.0, y + 8.0, pal.txt_primary, title);
            let bw_b = display_px_w(&badge, 6.4) + 10.0;
            self.text(cx, x + cw - bw_b, y + 8.0, bcol, &badge);
            let lstep = ((ch - 34.0) / 4.0).clamp(15.0, 26.0);
            for (li, l) in lines.iter().enumerate() {
                let ly = y + 30.0 + li as f64 * lstep;
                if ly + 14.0 <= y + ch {
                    let col = if li == 0 { pal.txt_secondary } else { pal.txt_muted };
                    let clipped = if display_px_w(l, 6.4) <= max_px {
                        l.clone()
                    } else {
                        let mut acc = String::new();
                        let mut w = 7.0;
                        for ch in l.chars() {
                            let cw_ch = if ch.is_ascii() { 6.4 } else { 11.4 };
                            if w + cw_ch > max_px {
                                break;
                            }
                            w += cw_ch;
                            acc.push(ch);
                        }
                        acc.push('…');
                        acc
                    };
                    self.text(cx, x + 10.0, ly, col, &clipped);
                }
            }
        }
    }
}

impl Widget for BottomDrawer {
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
        match event.hits(cx, self.area) {
            Hit::FingerDown(fe) => {
                let p = dvec2(fe.abs.x, fe.abs.y - self.vec_y_offset);
                if self.max_rect.contains(p) {
                    cx.widget_action(uid, BottomDrawerAction::ToggleMaximize);
                    return;
                }
                if self.collapse_rect.contains(p) {
                    cx.widget_action(uid, BottomDrawerAction::ToggleCollapse);
                    return;
                }
                for (tab, r) in self.tab_rects {
                    if r.contains(p) {
                        if fe.tap_count >= 2 {
                            cx.widget_action(uid, BottomDrawerAction::ToggleMaximize);
                        } else {
                            cx.widget_action(uid, BottomDrawerAction::SelectTab(tab));
                        }
                        return;
                    }
                }
                if let Some(st) = &self.state {
                    if st.drawer_open && st.drawer_tab == DrawerTab::Constraints8 {
                        for &(gid, rr) in &self.gate_row_rects {
                            if rr.contains(p) {
                                cx.widget_action(uid, BottomDrawerAction::CrossProbeGate(gid));
                                return;
                            }
                        }
                    }
                    if st.drawer_open && st.drawer_tab == DrawerTab::TimeCursor40L && self.scrub_rect.contains(p) {
                        let u = ((p.x - self.scrub_rect.pos.x) / self.scrub_rect.size.x.max(1.0)).clamp(0.0, 1.0);
                        if fe.modifiers.shift {
                            cx.widget_action(uid, BottomDrawerAction::SetTimeCursors(u, st.time_cursor));
                        } else {
                            self.scrubbing = true;
                            cx.widget_action(uid, BottomDrawerAction::ScrubTime(u));
                        }
                    }
                }
            }
            Hit::FingerMove(fe) => {
                if self.scrubbing {
                    let u = ((fe.abs.x - self.scrub_rect.pos.x) / self.scrub_rect.size.x.max(1.0)).clamp(0.0, 1.0);
                    cx.widget_action(uid, BottomDrawerAction::ScrubTime(u));
                }
            }
            Hit::FingerUp(_) => {
                self.scrubbing = false;
            }
            _ => {}
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        let rect = cx.walk_turtle(walk);
        cx.add_aligned_rect_area(&mut self.area, rect);

        let Some(st) = self.state.clone() else {
            return DrawStep::done();
        };

        let pass_h = cx.current_pass_size().y.max(500.0);
        let scope_dock = st.drawer_tab == DrawerTab::ScopeVcd
            && (st.drawer_open || st.maximized_pane == Some(PaneId::ScopeWaveform));
        let is_max = st.maximized_pane == Some(PaneId::BottomDrawer)
            || (st.drawer_tab == DrawerTab::ScopeVcd && st.maximized_pane == Some(PaneId::ScopeWaveform));
        let dock_h = if st.agent_open && st.dock_mode == DockMode::Bottom && !is_max {
            st.layout.codex_bottom_h + 6.0
        } else {
            0.0
        };
        let aligned_y = if is_max {
            rect.pos.y
        } else if scope_dock {
            let slot_h = st.scope_dock_h.clamp(180.0, 580.0);
            (pass_h - 24.0 - dock_h - slot_h).max(rect.pos.y)
        } else {
            (pass_h - 24.0 - dock_h - rect.size.y).max(rect.pos.y)
        };
        self.vec_y_offset = aligned_y - rect.pos.y;
        self.last_aligned_rect = Rect { pos: dvec2(rect.pos.x, aligned_y), size: rect.size };

        self.texts.clear();
        let x0 = rect.pos.x;
        let y0 = rect.pos.y;
        let w = rect.size.x;
        let h = rect.size.y;
        self.draw_vec.draw_clip = vec4(x0 as f32, aligned_y as f32, (x0 + w) as f32, (aligned_y + h) as f32);
        self.draw_vec.begin();

        let pal = CanvasPalette::for_theme(st.layout.theme);
        let lang = st.layout.lang;
        self.fill_rect(x0, y0, w, h, pal.bg_card);
        self.fill_rect(x0, y0, w, 1.0, pal.border_card);
        self.fill_rect(x0, y0 + 1.0, w, 27.0, pal.bg_card_hdr);
        self.draw_line(x0, y0 + 28.0, x0 + w, y0 + 28.0, 1.0, pal.border_card);

        let narrow_tabs = w < 780.0;
        let tabs = if narrow_tabs {
            [
                (DrawerTab::Constraints8, format!("{} {}/8", tr(lang, "Gates", "门限"), st.sol.pass_count)),
                (DrawerTab::TimeCursor40L, format!("{} {}L", tr(lang, "Time", "时序"), st.params.model.num_layers)),
                (DrawerTab::ScopeVcd, tr(lang, "〜 Scope", "〜 示波器").into()),
                (DrawerTab::PhysicsCurves, tr(lang, "Curves", "曲线").into()),
                (DrawerTab::SolversTier012, tr(lang, "Solvers", "求解器").into()),
            ]
        } else {
            [
                (DrawerTab::Constraints8, format!("{} ({}/8)", tr(lang, "Constraints", "约束门限"), st.sol.pass_count)),
                (DrawerTab::TimeCursor40L, format!("{} {}L", tr(lang, "TimeCursor", "时序游标"), st.params.model.num_layers)),
                (DrawerTab::ScopeVcd, tr(lang, "〜 Scope (VCD)", "〜 示波器 (VCD)").into()),
                (DrawerTab::PhysicsCurves, tr(lang, "Physics Curves", "物理曲线").into()),
                (DrawerTab::SolversTier012, tr(lang, "Solvers", "求解器").into()),
            ]
        };

        let mut tx = x0 + 10.0;
        for (i, (tab, lbl)) in tabs.into_iter().enumerate() {
            let tw = display_px_w(&lbl, 7.1) + 18.0;
            let tr_r = Rect { pos: dvec2(tx, y0 + 4.0), size: dvec2(tw, 20.0) };
            self.tab_rects[i] = (tab, tr_r);
            let active = st.drawer_tab == tab && (st.drawer_open || is_max);
            if active {
                let (fill_c, stroke_c) = if tab == DrawerTab::ScopeVcd {
                    (pal.bg_row_hi, pal.txt_accent)
                } else {
                    (pal.bg_btn, pal.border_hud)
                };
                self.round_box(tr_r.pos.x, tr_r.pos.y, tr_r.size.x, tr_r.size.y, 3.5, fill_c, Some(stroke_c));
            }
            self.text(
                cx,
                tr_r.pos.x + 8.0,
                tr_r.pos.y + 4.0,
                if active {
                    pal.txt_primary
                } else if tab == DrawerTab::ScopeVcd {
                    pal.txt_accent
                } else {
                    pal.txt_muted
                },
                &lbl,
            );
            tx += tw + 5.0;
        }

        // Right Collapse Button + Maximize/Restore (`⤢` / `⤡ Esc`) Button!
        let cw = if narrow_tabs { 52.0 } else { 90.0 };
        self.collapse_rect = Rect { pos: dvec2(x0 + w - cw - 8.0, y0 + 4.0), size: dvec2(cw, 20.0) };
        self.text(
            cx,
            self.collapse_rect.pos.x + 6.0,
            self.collapse_rect.pos.y + 4.0,
            pal.txt_muted,
            if narrow_tabs {
                if st.drawer_open { "▾ ⌘B" } else { "▸ ⌘B" }
            } else if st.drawer_open {
                tr(lang, "Collapse ⌘B", "收起 ⌘B")
            } else {
                tr(lang, "Expand ⌘B", "展开 ⌘B")
            },
        );

        let mw = if is_max { 52.0 } else { 24.0 };
        self.max_rect = Rect { pos: dvec2(self.collapse_rect.pos.x - mw - 6.0, y0 + 4.0), size: dvec2(mw, 20.0) };
        self.round_box(
            self.max_rect.pos.x,
            self.max_rect.pos.y,
            mw,
            20.0,
            3.0,
            if is_max { pal.bg_row_hi } else { pal.bg_btn },
            Some(if is_max { pal.txt_accent } else { pal.border_card }),
        );
        self.text(
            cx,
            self.max_rect.pos.x + 6.0,
            self.max_rect.pos.y + 4.0,
            if is_max { pal.txt_accent } else { pal.txt_secondary },
            if is_max { "⤡ Esc" } else { "⤢" },
        );

        if !scope_dock && (st.drawer_open || is_max) && h > 40.0 {
            let by = y0 + 29.0;
            let bh = h - 30.0;
            match st.drawer_tab {
                DrawerTab::Constraints8 => self.draw_constraints_8(cx, &st, x0, by, w, bh),
                DrawerTab::TimeCursor40L => self.draw_timecursor_nl(cx, &st, x0, by, w, bh),
                DrawerTab::ScopeVcd => {}
                DrawerTab::PhysicsCurves => self.draw_physics_curves_mini(cx, &st, x0, by, w, bh),
                DrawerTab::SolversTier012 => self.draw_solvers_tier012(cx, &st, x0, by, w, bh),
            }
        }

        self.draw_vec.end(cx);
        let texts = std::mem::take(&mut self.texts);
        for (x, y, col, is_hdr, s) in texts {
            if is_hdr {
                self.draw_hdr.color = col;
                self.draw_hdr.draw_abs(cx, dvec2(x, y), &s);
            } else {
                self.draw_lbl.color = col;
                self.draw_lbl.draw_abs(cx, dvec2(x, y), &s);
            }
        }
        DrawStep::done()
    }
}

impl BottomDrawerRef {
    pub fn sync_state(&self, cx: &mut Cx, state: &StudioState) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.sync_state(cx, state);
        }
    }
    pub fn action(&self, actions: &Actions) -> BottomDrawerAction {
        if let Some(item) = actions.find_widget_action(self.widget_uid()) {
            return item.cast();
        }
        BottomDrawerAction::None
    }
    pub fn collect_rects(&self, out: &mut BTreeMap<String, crate::ux_probe::ControlSnapshot>) {
        if let Some(inner) = self.borrow() {
            inner.collect_rects(out);
        }
    }
}
