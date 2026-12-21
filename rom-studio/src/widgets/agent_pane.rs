//! Codex-Only Push-Layout Dockable, Resizable & Maximizable Agent Panel (`⌘J`, `2px #0A84FF` accent divider).
//! ZERO Octos, ZERO Claude Code, ZERO runtime switcher dropdown inside chat!
//! V3 Upgrades:
//! - Full-history scrollable transcript (16 unwrapped slots, ZERO `max_lines: 6` truncation!).
//! - Clean markdown `**` stripping, accurate crimson `0/8 FAIL` badge, `⤢` Maximize/Restore, `New Thread`, and `mcp:17`.

use crate::i18n::{build_failure_diagnosis_text, tr};
use crate::model::{ChatRole, DockMode, PaneId, StudioState};
use crate::theme::{set_btn_light, set_label_light, set_view_light};
use makepad_widgets::*;
use rom_studio::workspace::{UiLang, UiTheme};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum AgentPaneAction {
    #[default]
    None,
    OpenSetup,
    ToggleDock,
    ToggleMaximize,
    NewThread,
    CancelTurn,
    CopyLastMessage,
    Close,
    SendPrompt(String),
    RequestCommitBranch,
    DiagnoseAndFix,
    RunTier1Verify,
    ResetToBaseline,
}

fn clean_markdown(raw: &str) -> String {
    raw.replace("**", "").replace("### ", "").replace("## ", "")
}

script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*

    mod.widgets.AgentPaneBase = #(AgentPane::register_widget(vm))

    let FeedSlot = View{
        visible: false
        width: Fill height: Fit flow: Down spacing: 3
        padding: Inset{left: 9 right: 9 top: 7 bottom: 7}
        show_bg: true
        draw_bg +: {
            kind: instance(0.0) // 0=user, 1=tool, 2=assistant
            light_on: instance(0.0)
            pixel: fn() {
                let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                sdf.box(0.5, 0.5, self.rect_size.x - 1.0, self.rect_size.y - 1.0, 5.0)
                let bg_u = mix(#x162235, #xE8F2FE, self.light_on)
                let bg_t = mix(#x0B1018, #xF1F5F9, self.light_on)
                let bg_a = mix(#x131926, #xFFFFFF, self.light_on)
                let bg = mix(mix(bg_u, bg_t, step(0.5, self.kind)), bg_a, step(1.5, self.kind))
                let bd_u = mix(#x283D5E, #x93C5FD, self.light_on)
                let bd_t = mix(#x1D2B42, #xCBD5E1, self.light_on)
                let bd_a = mix(#x222C40, #xCBD5E1, self.light_on)
                let bd = mix(mix(bd_u, bd_t, step(0.5, self.kind)), bd_a, step(1.5, self.kind))
                sdf.fill_keep(bg)
                sdf.stroke(bd, 1.0)
                let is_tool = step(0.5, self.kind) * (1.0 - step(1.5, self.kind))
                let stripe = (1.0 - step(2.0, self.pos.x * self.rect_size.x)) * is_tool
                let accent = mix(#x38BDF8, #x0284C7, self.light_on)
                return mix(sdf.result, accent, stripe)
            }
        }
        hdr := Label{
            width: Fill max_lines: 1 text_overflow: Ellipsis text: ""
            draw_text +: {
                kind: instance(0.0)
                light_on: instance(0.0)
                text_style: mod.widgets.eda.FONT_MONO{font_size: 9.2}
                get_color: fn() {
                    let c_u = mix(#x82BFFF, #x0369A1, self.light_on)
                    let c_t = mix(#x7DD3FC, #x0284C7, self.light_on)
                    let c_a = mix(#x5BE393, #x15803D, self.light_on)
                    return mix(mix(c_u, c_t, step(0.5, self.kind)), c_a, step(1.5, self.kind))
                }
            }
        }
        // Full unwrapped multiline body (ZERO max_lines truncation!)
        body := Label{
            width: Fill text: ""
            draw_text +: {
                light_on: instance(0.0)
                text_style: mod.widgets.eda.FONT_REG{font_size: 10.4}
                get_color: fn() { return mix(#xDCE5F2, #x1E293B, self.light_on) }
            }
        }
    }

    mod.widgets.AgentPane = set_type_default() do mod.widgets.AgentPaneBase{
        width: Fill height: Fill flow: Down spacing: 0
        show_bg: true
        draw_bg +: {
            bottom_dock: instance(0.0)
            light_on: instance(0.0)
            pixel: fn() {
                let base = mix(#x10151F, #xF5F8FC, self.light_on)
                let edge_left = 1.0 - step(2.0, self.pos.x * self.rect_size.x)
                let edge_top = 1.0 - step(2.0, self.pos.y * self.rect_size.y)
                let accent = mix(edge_left, edge_top, self.bottom_dock)
                return mix(base, #x0A84FF, accent)
            }
        }

        // Clean Codex-Only Header
        ag_head := View{
            width: Fill height: 32 flow: Right align: Align{y: 0.5} spacing: 3
            padding: Inset{left: 8 right: 6 top: 0 bottom: 0}
            show_bg: true
            draw_bg +: {
                light_on: instance(0.0)
                pixel: fn() {
                    let b = step(self.rect_size.y - 1.0, self.pos.y * self.rect_size.y)
                    return mix(mix(#x0D121B, #xEDF2F8, self.light_on), mix(#x1E273A, #xCBD5E1, self.light_on), b)
                }
            }
            codex_title := Label{
                width: Fit max_lines: 1 text: "● Codex"
                draw_text +: {
                    light_on: instance(0.0)
                    text_style: mod.widgets.eda.FONT_BOLD{font_size: 11.0}
                    get_color: fn() { return mix(#xECF2FA, #x0F172A, self.light_on) }
                }
            }
            model_pill := Label{
                width: Fill max_lines: 1 text_overflow: Ellipsis text: "gpt-6.3-astra · mcp:18"
                draw_text +: {
                    light_on: instance(0.0)
                    text_style: mod.widgets.eda.FONT_MONO{font_size: 9.0}
                    get_color: fn() { return mix(#x8EB2DB, #x0369A1, self.light_on) }
                }
            }
            btn_copy := mod.widgets.eda.EdaBtn{ height: 22 padding: Inset{left: 5 right: 5 top: 0 bottom: 0} text: "Copy" }
            btn_new_thread := mod.widgets.eda.EdaBtn{ height: 22 padding: Inset{left: 5 right: 5 top: 0 bottom: 0} text: "New" }
            btn_max := mod.widgets.eda.EdaBtn{ height: 22 padding: Inset{left: 5 right: 5 top: 0 bottom: 0} text: "⤢" }
            btn_dock := mod.widgets.eda.EdaBtn{ height: 22 padding: Inset{left: 5 right: 5 top: 0 bottom: 0} text: "⬓" }
            btn_setup := mod.widgets.eda.EdaBtn{ height: 22 padding: Inset{left: 5 right: 5 top: 0 bottom: 0} text: "⚙" }
            btn_close := mod.widgets.eda.EdaBtn{ height: 22 padding: Inset{left: 5 right: 5 top: 0 bottom: 0} text: "×" }
        }

        // Context & Safety Ribbon
        ctx_strip := View{
            width: Fill height: 24 flow: Right align: Align{y: 0.5} spacing: 8
            padding: Inset{left: 10 right: 10 top: 0 bottom: 0}
            show_bg: true
            draw_bg +: {
                light_on: instance(0.0)
                pixel: fn() {
                    let b = step(self.rect_size.y - 1.0, self.pos.y * self.rect_size.y)
                    return mix(mix(#x0B0F17, #xE8EEF6, self.light_on), mix(#x1A2232, #xCBD5E1, self.light_on), b)
                }
            }
            ctx_lbl := Label{
                width: Fill max_lines: 1 text_overflow: Ellipsis
                text: "Explore · cand-01 · TT 55° · T0 1.8ms"
                draw_text +: {
                    light_on: instance(0.0)
                    text_style: mod.widgets.eda.FONT_MONO{font_size: 9.2}
                    get_color: fn() { return mix(#x7F8DA6, #x475569, self.light_on) }
                }
            }
            policy_lbl := Label{
                width: Fit max_lines: 1 text: "Ask on commit/export"
                draw_text +: {
                    light_on: instance(0.0)
                    text_style: mod.widgets.eda.FONT_MONO{font_size: 9.2}
                    get_color: fn() { return mix(#xEAB354, #xB45309, self.light_on) }
                }
            }
        }

        // Scrollable Full-History Live Transcript (16 unwrapped slots) + Inline Staged Diff Card
        feed_scroll := View{
            width: Fill height: Fill flow: Down spacing: 6
            padding: Inset{left: 10 right: 10 top: 7 bottom: 7}
            scroll_bars: ScrollBars{ show_scroll_x: false show_scroll_y: true }

            slot_0 := FeedSlot{}
            slot_1 := FeedSlot{}
            slot_2 := FeedSlot{}
            slot_3 := FeedSlot{}
            slot_4 := FeedSlot{}
            slot_5 := FeedSlot{}
            slot_6 := FeedSlot{}
            slot_7 := FeedSlot{}
            slot_8 := FeedSlot{}
            slot_9 := FeedSlot{}
            slot_10 := FeedSlot{}
            slot_11 := FeedSlot{}
            slot_12 := FeedSlot{}
            slot_13 := FeedSlot{}
            slot_14 := FeedSlot{}
            slot_15 := FeedSlot{}
            slot_16 := FeedSlot{}
            slot_17 := FeedSlot{}
            slot_18 := FeedSlot{}
            slot_19 := FeedSlot{}
            slot_20 := FeedSlot{}
            slot_21 := FeedSlot{}
            slot_22 := FeedSlot{}
            slot_23 := FeedSlot{}
            slot_24 := FeedSlot{}
            slot_25 := FeedSlot{}
            slot_26 := FeedSlot{}
            slot_27 := FeedSlot{}
            slot_28 := FeedSlot{}
            slot_29 := FeedSlot{}
            slot_30 := FeedSlot{}
            slot_31 := FeedSlot{}
            slot_32 := FeedSlot{}
            slot_33 := FeedSlot{}
            slot_34 := FeedSlot{}
            slot_35 := FeedSlot{}
            slot_36 := FeedSlot{}
            slot_37 := FeedSlot{}
            slot_38 := FeedSlot{}
            slot_39 := FeedSlot{}
            slot_40 := FeedSlot{}
            slot_41 := FeedSlot{}
            slot_42 := FeedSlot{}
            slot_43 := FeedSlot{}
            slot_44 := FeedSlot{}
            slot_45 := FeedSlot{}
            slot_46 := FeedSlot{}
            slot_47 := FeedSlot{}
            slot_stream := FeedSlot{
                hdr +: { text: "● Codex streaming..." }
            }
        }

        // Pinned Live Staged Branch Diff Card (permanently 1-click accessible above composer!)
        diff_tray := View{
            width: Fill height: Fit flow: Down
            padding: Inset{left: 10 right: 10 top: 4 bottom: 4}
            diff_card := View{
                width: Fill height: Fit flow: Down spacing: 4
                padding: Inset{left: 9 right: 9 top: 6 bottom: 7}
                show_bg: true
                draw_bg +: {
                    light_on: instance(0.0)
                    pixel: fn() {
                        let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                        sdf.box(0.5, 0.5, self.rect_size.x - 1.0, self.rect_size.y - 1.0, 5.0)
                        sdf.fill_keep(mix(#x0C111A, #xFFFFFF, self.light_on))
                        sdf.stroke(mix(#x263550, #xCBD5E1, self.light_on), 1.0)
                        return sdf.result
                    }
                }
                View{
                    width: Fill height: Fit flow: Right align: Align{y: 0.5}
                    diff_hdr := Label{
                        width: Fill max_lines: 1 text: "Live Diff: main → cand-01"
                        draw_text +: {
                            light_on: instance(0.0)
                            text_style: mod.widgets.eda.FONT_MONO{font_size: 9.4}
                            get_color: fn() { return mix(#xDCE7F7, #x0F172A, self.light_on) }
                        }
                    }
                    diff_tag := Label{
                        width: Fit max_lines: 1 text: "8/8 PASS"
                        draw_text +: {
                            pass_ok: instance(1.0)
                            light_on: instance(0.0)
                            text_style: mod.widgets.eda.FONT_MONO{font_size: 9.4}
                            get_color: fn() {
                                let fail_c = mix(#xFF7B7B, #xB91C1C, self.light_on)
                                let ok_c = mix(#x5BE393, #x15803D, self.light_on)
                                return mix(fail_c, ok_c, self.pass_ok)
                            }
                        }
                    }
                }
                diff_row1 := Label{
                    width: Fill max_lines: 1 text: "BOM -¥2,109 (¥5,859)  ·  5fps +540 t/s"
                    draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_MONO{font_size: 9.4} get_color: fn() { return mix(#x5BE393, #x15803D, self.light_on) } }
                }
                diff_row2 := Label{
                    width: Fill max_lines: 1 text: "Bow -7.5µm (4.8µm)    ·  ECC 100.00%"
                    draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_MONO{font_size: 9.4} get_color: fn() { return mix(#x7DD3FC, #x0369A1, self.light_on) } }
                }
                diag_box := View{
                    visible: false
                    width: Fill height: Fit flow: Down spacing: 2
                    padding: Inset{left: 7 right: 7 top: 5 bottom: 5}
                    margin: Inset{top: 2 bottom: 1}
                    show_bg: true
                    draw_bg +: {
                        light_on: instance(0.0)
                        pixel: fn() {
                            let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                            sdf.box(0.5, 0.5, self.rect_size.x - 1.0, self.rect_size.y - 1.0, 4.0)
                            sdf.fill_keep(mix(#x241218, #xFEF2F2, self.light_on))
                            sdf.stroke(mix(#x7A2738, #xFCA5A5, self.light_on), 1.0)
                            return sdf.result
                        }
                    }
                    diag_hdr := Label{
                        width: Fill text: "Failure Diagnosis & Fix Hints:"
                        draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_BOLD{font_size: 9.4} get_color: fn() { return mix(#xFF8A8A, #xB91C1C, self.light_on) } }
                    }
                    diag_lbl := Label{
                        width: Fill text: ""
                        draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_REG{font_size: 9.3 line_spacing: 1.30} get_color: fn() { return mix(#xF5C2C7, #x7F1D1D, self.light_on) } }
                    }
                }
                View{
                    width: Fill height: Fit flow: Right spacing: 4
                    padding: Inset{top: 3}
                    btn_commit := mod.widgets.eda.PrimaryBtn{ width: Fill height: 22 padding: Inset{left: 6 right: 6} text: "Commit ✓" }
                    btn_diagnose := mod.widgets.eda.PrimaryBtn{ visible: false width: Fit height: 22 padding: Inset{left: 7 right: 7} text: "✦ Diagnose & Fix" }
                    btn_tier1 := mod.widgets.eda.EdaBtn{ width: Fill height: 22 padding: Inset{left: 5 right: 5} text: "Run Tier-1" }
                    btn_reset := mod.widgets.eda.EdaBtn{ width: Fit height: 22 padding: Inset{left: 6 right: 6} text: "Reset V1" }
                }
            }
        }

        // Quick-Action Chips + Live Editable TextInput Composer
        composer := View{
            width: Fill height: Fit flow: Down spacing: 6
            padding: Inset{left: 10 right: 10 top: 7 bottom: 8}
            show_bg: true
            draw_bg +: {
                light_on: instance(0.0)
                pixel: fn() {
                    let t = 1.0 - step(1.0, self.pos.y * self.rect_size.y)
                    return mix(mix(#x0C1018, #xEDF2F8, self.light_on), mix(#x1E273A, #xCBD5E1, self.light_on), t)
                }
            }
            chip_row := View{
                width: Fill height: Fit flow: Right spacing: 5
                chip_sweep := mod.widgets.eda.PromptChip{ text: "Sweep Pareto" }
                chip_probe := mod.widgets.eda.PromptChip{ text: "Probe L24" }
                chip_t1 := mod.widgets.eda.PromptChip{ text: "Verify SS 85°C" }
            }
            input_row := View{
                width: Fill height: 32 flow: Right align: Align{y: 0.5} spacing: 6
                padding: Inset{left: 8 right: 6 top: 0 bottom: 0}
                show_bg: true
                draw_bg +: {
                    light_on: instance(0.0)
                    pixel: fn() {
                        let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                        sdf.box(0.5, 0.5, self.rect_size.x - 1.0, self.rect_size.y - 1.0, 5.0)
                        sdf.fill_keep(mix(#x121824, #xFFFFFF, self.light_on))
                        sdf.stroke(mix(#x283652, #x94A3B8, self.light_on), 1.0)
                        return sdf.result
                    }
                }
                prompt_wrap := View{
                    width: Fill height: Fit
                    prompt_input := TextInput{
                        width: Fill height: 26
                        text: ""
                        empty_text: "Ask Codex (18 MCP tools) to load models, sweep, or verify..."
                        draw_bg +: { pixel: fn() { return #x00000000 } }
                        draw_text +: {
                            light_on: instance(0.0)
                            get_color: fn() {
                                let ink = mix(#xE6EEF8, #x0F172A, self.light_on)
                                let emp = mix(#x5A677D, #x94A3B8, self.light_on)
                                return mix(ink, emp, self.empty)
                            }
                        }
                    }
                }
                btn_stop := mod.widgets.eda.EdaBtn{
                    visible: false height: 23 padding: Inset{left: 8 right: 8 top: 0 bottom: 0} text: "■ Stop"
                    draw_text +: { get_color: fn() { return #xFF8B8B } }
                }
                btn_send := mod.widgets.eda.PrimaryBtn{ height: 23 padding: Inset{left: 9 right: 9 top: 0 bottom: 0} text: "Send ↵" }
            }
        }
    }
}

#[derive(Script, ScriptHook, Widget)]
pub struct AgentPane {
    #[deref]
    view: View,
    #[rust]
    last_theme: Option<UiTheme>,
    #[rust]
    last_lang: Option<UiLang>,
    #[rust]
    cur_lang: UiLang,
    #[rust]
    cur_all_ok: bool,
}

impl AgentPane {
    fn apply_theme(&mut self, cx: &mut Cx, theme: UiTheme) {
        if self.last_theme == Some(theme) {
            return;
        }
        self.last_theme = Some(theme);
        let lt = theme.light_f();
        script_apply_eval!(cx, self.view, { draw_bg +: { light_on: #(lt) } });
        for id in [ids!(ag_head), ids!(ctx_strip), ids!(diff_card), ids!(diag_box), ids!(composer), ids!(input_row)] {
            set_view_light(cx, self.view.view(cx, id), lt);
        }
        for id in [
            ids!(codex_title), ids!(model_pill), ids!(ctx_lbl), ids!(policy_lbl),
            ids!(diff_hdr), ids!(diff_tag), ids!(diff_row1), ids!(diff_row2),
            ids!(diag_hdr), ids!(diag_lbl),
        ] {
            set_label_light(cx, self.view.label(cx, id), lt);
        }
        for id in [
            ids!(btn_copy), ids!(btn_new_thread), ids!(btn_max), ids!(btn_dock), ids!(btn_setup), ids!(btn_close),
            ids!(btn_tier1), ids!(btn_reset), ids!(chip_sweep), ids!(chip_probe), ids!(chip_t1), ids!(btn_stop),
        ] {
            set_btn_light(cx, self.view.button(cx, id), lt);
        }
        let mut pi = self.view.text_input(cx, ids!(prompt_input));
        script_apply_eval!(cx, pi, { draw_text +: { light_on: #(lt) } });

        let slots = [
            ids!(slot_0), ids!(slot_1), ids!(slot_2), ids!(slot_3), ids!(slot_4), ids!(slot_5),
            ids!(slot_6), ids!(slot_7), ids!(slot_8), ids!(slot_9), ids!(slot_10), ids!(slot_11),
            ids!(slot_12), ids!(slot_13), ids!(slot_14), ids!(slot_15), ids!(slot_16), ids!(slot_17),
            ids!(slot_18), ids!(slot_19), ids!(slot_20), ids!(slot_21), ids!(slot_22), ids!(slot_23),
            ids!(slot_24), ids!(slot_25), ids!(slot_26), ids!(slot_27), ids!(slot_28), ids!(slot_29),
            ids!(slot_30), ids!(slot_31), ids!(slot_32), ids!(slot_33), ids!(slot_34), ids!(slot_35),
            ids!(slot_36), ids!(slot_37), ids!(slot_38), ids!(slot_39), ids!(slot_40), ids!(slot_41),
            ids!(slot_42), ids!(slot_43), ids!(slot_44), ids!(slot_45), ids!(slot_46), ids!(slot_47),
            ids!(slot_stream),
        ];
        for sid in slots {
            let sv = self.view.view(cx, sid);
            set_view_light(cx, sv.clone(), lt);
            set_label_light(cx, sv.label(cx, ids!(hdr)), lt);
            set_label_light(cx, sv.label(cx, ids!(body)), lt);
        }
    }

    fn apply_lang(&mut self, cx: &mut Cx, lang: UiLang) {
        if self.last_lang == Some(lang) {
            return;
        }
        self.last_lang = Some(lang);
        self.view.button(cx, ids!(btn_copy)).set_text(cx, tr(lang, "Copy", "复制"));
        self.view.button(cx, ids!(btn_new_thread)).set_text(cx, tr(lang, "New", "新对话"));
        self.view.label(cx, ids!(policy_lbl)).set_text(cx, tr(lang, "Ask on commit/export", "提交/导出需审批"));
        self.view.button(cx, ids!(btn_commit)).set_text(cx, tr(lang, "Commit ✓", "提交分支 ✓"));
        self.view.button(cx, ids!(btn_diagnose)).set_text(cx, tr(lang, "✦ Diagnose & Fix", "✦ 诊断并修复"));
        self.view.label(cx, ids!(diag_hdr)).set_text(cx, tr(lang, "Why Gates Failed & How to Fix:", "门限未通过原因与修复建议："));
        self.view.button(cx, ids!(btn_tier1)).set_text(cx, tr(lang, "Run Tier-1", "运行 Tier-1"));
        self.view.button(cx, ids!(btn_reset)).set_text(cx, tr(lang, "Reset V1", "重置 V1"));
        self.view.button(cx, ids!(btn_send)).set_text(cx, tr(lang, "Send ↵", "发送 ↵"));
        self.view.button(cx, ids!(btn_stop)).set_text(cx, tr(lang, "■ Stop", "■ 停止"));
        let ph = tr(lang, "Ask Codex to explain terms, diagnose fails, or sweep...", "向 Codex 提问：解释术语、诊断失败或扫参…");
        let mut pi = self.view.text_input(cx, ids!(prompt_input));
        script_apply_eval!(cx, pi, { empty_text: #(ph) });
    }

    pub fn sync_state(&mut self, cx: &mut Cx, state: &StudioState) {
        self.apply_theme(cx, state.layout.theme);
        self.apply_lang(cx, state.layout.lang);
        let lang = state.layout.lang;
        self.cur_lang = lang;
        self.cur_all_ok = state.sol.pass_count == 8;
        let is_bot: f64 = if state.dock_mode == DockMode::Bottom { 1.0 } else { 0.0 };
        script_apply_eval!(cx, self.view, { draw_bg +: { bottom_dock: #(is_bot) } });
        self.view.button(cx, ids!(btn_dock)).set_text(
            cx,
            if state.dock_mode == DockMode::Bottom { "⬒" } else { "⬓" },
        );
        self.view.button(cx, ids!(btn_max)).set_text(
            cx,
            if state.maximized_pane == Some(PaneId::CodexPane) { "⤡" } else { "⤢" },
        );

        let status_dot = if state.offline_mode {
            tr(lang, "○ Codex (Offline)", "○ Codex (离线)")
        } else if state.codex_busy {
            tr(lang, "◌ Codex · working", "◌ Codex · 运行中")
        } else if state.codex_qual.authenticated {
            "● Codex"
        } else {
            tr(lang, "⚠ Codex · Setup", "⚠ Codex · 未配置")
        };
        self.view.label(cx, ids!(codex_title)).set_text(cx, status_dot);
        self.view.button(cx, ids!(btn_stop)).set_visible(cx, state.codex_busy);
        self.view.button(cx, ids!(btn_send)).set_visible(cx, !state.codex_busy);
        let full_m = if state.codex_qual.selected_model.trim().is_empty() {
            "codex"
        } else {
            state.codex_qual.selected_model.as_str()
        };
        self.view.label(cx, ids!(model_pill)).set_text(
            cx,
            &format!("{} · mcp:18", full_m),
        );
        let persp_lbl = match state.perspective {
            crate::model::Perspective::Explore => tr(lang, "Explore", "探索"),
            crate::model::Perspective::Physical => tr(lang, "Physical", "物理"),
            crate::model::Perspective::Verify => tr(lang, "Verify", "验证"),
        };
        self.view.label(cx, ids!(ctx_lbl)).set_text(
            cx,
            &format!(
                "{} · {} · {} · T0 {:.1}ms",
                persp_lbl,
                state.params.model.name,
                state.active_branch,
                state.sol.total_solve_us as f64 / 1000.0
            ),
        );

        let slots = [
            ids!(slot_0), ids!(slot_1), ids!(slot_2), ids!(slot_3),
            ids!(slot_4), ids!(slot_5), ids!(slot_6), ids!(slot_7),
            ids!(slot_8), ids!(slot_9), ids!(slot_10), ids!(slot_11),
            ids!(slot_12), ids!(slot_13), ids!(slot_14), ids!(slot_15),
            ids!(slot_16), ids!(slot_17), ids!(slot_18), ids!(slot_19),
            ids!(slot_20), ids!(slot_21), ids!(slot_22), ids!(slot_23),
            ids!(slot_24), ids!(slot_25), ids!(slot_26), ids!(slot_27),
            ids!(slot_28), ids!(slot_29), ids!(slot_30), ids!(slot_31),
            ids!(slot_32), ids!(slot_33), ids!(slot_34), ids!(slot_35),
            ids!(slot_36), ids!(slot_37), ids!(slot_38), ids!(slot_39),
            ids!(slot_40), ids!(slot_41), ids!(slot_42), ids!(slot_43),
            ids!(slot_44), ids!(slot_45), ids!(slot_46), ids!(slot_47),
        ];
        let start = state.chat_log.len().saturating_sub(slots.len());
        let visible_msgs = &state.chat_log[start..];

        for (i, sid) in slots.iter().enumerate() {
            let mut slot_view = self.view.view(cx, *sid);
            if let Some(m) = visible_msgs.get(i) {
                slot_view.set_visible(cx, true);
                let kind: f64 = match &m.role {
                    ChatRole::User => 0.0,
                    ChatRole::Tool { .. } => 1.0,
                    ChatRole::Assistant => 2.0,
                };
                script_apply_eval!(cx, slot_view, { draw_bg +: { kind: #(kind) } });
                let hdr_txt = match &m.role {
                    ChatRole::User => tr(lang, "You", "我").to_string(),
                    ChatRole::Tool { ok, latency } => {
                        format!("{} {}  ({})", if *ok { "▶" } else { "⏸" }, m.title, latency)
                    }
                    ChatRole::Assistant => m.title.clone(),
                };
                let mut hdr_lbl = slot_view.label(cx, ids!(hdr));
                hdr_lbl.set_text(cx, &hdr_txt);
                script_apply_eval!(cx, hdr_lbl, { draw_text +: { kind: #(kind) } });
                slot_view.label(cx, ids!(body)).set_text(cx, &clean_markdown(&m.body));
            } else {
                slot_view.set_visible(cx, false);
            }
        }

        let mut stream_v = self.view.view(cx, ids!(slot_stream));
        if state.codex_busy {
            stream_v.set_visible(cx, true);
            let k_ast: f64 = 2.0;
            script_apply_eval!(cx, stream_v, { draw_bg +: { kind: #(k_ast) } });
            stream_v.label(cx, ids!(hdr)).set_text(cx, tr(lang, "● Codex streaming...", "● Codex 正在分析与调用工具…"));
            let preview = if state.streaming_assistant.is_empty() {
                tr(lang, "Calling local codex app-server (18 MCP tools)...", "正在调用本地 Codex 与 18 项 EDA 物理工具…").to_string()
            } else {
                clean_markdown(&state.streaming_assistant)
            };
            stream_v.label(cx, ids!(body)).set_text(cx, &preview);
        } else {
            stream_v.set_visible(cx, false);
        }

        // Live Branch Diff Card (ALWAYS visible in scrollable feed, accurate PASS/FAIL color!)
        let diff_v = self.view.view(cx, ids!(diff_card));
        diff_v.set_visible(cx, true);
        let s = &state.sol;
        let m = &state.main_sol;
        let dbom = s.econ.som_all_in_rmb - m.econ.som_all_in_rmb;
        let d5 = s.timing.skydive_concurrent_tps - m.timing.skydive_concurrent_tps;
        let dbow = s.warpage.bow_um - m.warpage.bow_um;
        diff_v.label(cx, ids!(diff_hdr)).set_text(
            cx,
            &format!("{}: {} → {}", tr(lang, "Live Diff", "实时差异"), state.baseline_branch, state.active_branch),
        );
        let mut tag_lbl = diff_v.label(cx, ids!(diff_tag));
        let all_ok = s.pass_count == 8;
        tag_lbl.set_text(
            cx,
            &format!("{}/8 {}", s.pass_count, if all_ok { tr(lang, "PASS", "通过") } else { tr(lang, "FAIL", "未通过") }),
        );
        let ok_f = if all_ok { 1.0 } else { 0.0 };
        script_apply_eval!(cx, tag_lbl, { draw_text +: { pass_ok: #(ok_f) } });
        diff_v.label(cx, ids!(diff_row1)).set_text(
            cx,
            &format!(
                "BOM {:+.0}¥ (¥{:.0}) · 5fps {:+.0} ({:.0} t/s)",
                dbom, s.econ.som_all_in_rmb, d5, s.timing.skydive_concurrent_tps
            ),
        );
        diff_v.label(cx, ids!(diff_row2)).set_text(
            cx,
            &format!(
                "Bow {:.1}µm ({:+.1}) · IR {:.1}mV · ECC {:.2}%",
                s.warpage.bow_um, dbow, s.circuit.pdn.peak_ir_mv, s.ecc.die_yield_pct
            ),
        );
        // Smart Gate Guardrail & Plain-EE Root-Cause Diagnosis when ANY gate fails (`< 8/8`)!
        let diag_v = diff_v.view(cx, ids!(diag_box));
        diag_v.set_visible(cx, !all_ok);
        if !all_ok {
            let diag_txt = build_failure_diagnosis_text(lang, &state.params, s);
            diag_v.label(cx, ids!(diag_lbl)).set_text(cx, &diag_txt);
        }
        diff_v.button(cx, ids!(btn_commit)).set_visible(cx, all_ok);
        diff_v.button(cx, ids!(btn_diagnose)).set_visible(cx, !all_ok);

        // Adaptive student-friendly Quick-Prompt Chips (change cleanly between Passing vs Failing states!)
        if all_ok {
            self.view.button(cx, ids!(chip_sweep)).set_text(cx, tr(lang, "Sweep Pareto", "帕累托寻优"));
            self.view.button(cx, ids!(chip_probe)).set_text(cx, tr(lang, "Explain Design", "解读当前方案"));
            self.view.button(cx, ids!(chip_t1)).set_text(cx, tr(lang, "Verify SS 85°C", "验证 SS 85°C"));
        } else {
            self.view.button(cx, ids!(chip_sweep)).set_text(cx, tr(lang, "Sweep Pareto", "帕累托寻优"));
            self.view.button(cx, ids!(chip_probe)).set_text(cx, tr(lang, "Diagnose Fail", "诊断失败原因"));
            self.view.button(cx, ids!(chip_t1)).set_text(cx, tr(lang, "3-Engine Verify", "三引擎校验"));
        }

        self.view.redraw(cx);
    }

    fn submit_composer(&mut self, cx: &mut Cx) {
        let inp = self.view.text_input(cx, ids!(prompt_input));
        let txt = inp.text().trim().to_string();
        if !txt.is_empty() {
            inp.set_text(cx, "");
            cx.widget_action(self.widget_uid(), AgentPaneAction::SendPrompt(txt));
        }
    }
}

impl Widget for AgentPane {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        self.view.handle_event(cx, event, scope);
        if let Event::Actions(actions) = event {
            let uid = self.widget_uid();
            if self.view.button(cx, ids!(btn_setup)).clicked(actions) {
                cx.widget_action(uid, AgentPaneAction::OpenSetup);
            } else if self.view.button(cx, ids!(btn_dock)).clicked(actions) {
                cx.widget_action(uid, AgentPaneAction::ToggleDock);
            } else if self.view.button(cx, ids!(btn_max)).clicked(actions) {
                cx.widget_action(uid, AgentPaneAction::ToggleMaximize);
            } else if self.view.button(cx, ids!(btn_new_thread)).clicked(actions) {
                cx.widget_action(uid, AgentPaneAction::NewThread);
            } else if self.view.button(cx, ids!(btn_copy)).clicked(actions) {
                cx.widget_action(uid, AgentPaneAction::CopyLastMessage);
            } else if self.view.button(cx, ids!(btn_stop)).clicked(actions) {
                cx.widget_action(uid, AgentPaneAction::CancelTurn);
            } else if self.view.button(cx, ids!(btn_close)).clicked(actions) {
                cx.widget_action(uid, AgentPaneAction::Close);
            } else if self.view.button(cx, ids!(btn_commit)).clicked(actions) {
                cx.widget_action(uid, AgentPaneAction::RequestCommitBranch);
            } else if self.view.button(cx, ids!(btn_diagnose)).clicked(actions) {
                cx.widget_action(uid, AgentPaneAction::DiagnoseAndFix);
            } else if self.view.button(cx, ids!(btn_tier1)).clicked(actions) {
                cx.widget_action(uid, AgentPaneAction::RunTier1Verify);
            } else if self.view.button(cx, ids!(btn_reset)).clicked(actions) {
                cx.widget_action(uid, AgentPaneAction::ResetToBaseline);
            } else if self.view.button(cx, ids!(btn_send)).clicked(actions) {
                self.submit_composer(cx);
            } else if let Some((txt, _)) = self.view.text_input(cx, ids!(prompt_input)).returned(actions) {
                let clean = txt.trim().to_string();
                if !clean.is_empty() {
                    self.view.text_input(cx, ids!(prompt_input)).set_text(cx, "");
                    cx.widget_action(uid, AgentPaneAction::SendPrompt(clean));
                }
            } else if self.view.button(cx, ids!(chip_sweep)).clicked(actions) {
                let prompt = if self.cur_lang.is_zh() {
                    "请调用 rom_sweep_pareto 和 rom_get_design_state，然后用简体中文简明对比当前帕累托最优方案与基线的成本、吞吐与热翘曲权衡（2~3 行大白话总结）。"
                } else {
                    "Call rom_sweep_pareto and rom_get_design_state, then summarize the Pareto frontier vs baseline in 2-3 concise plain-EE lines."
                };
                cx.widget_action(uid, AgentPaneAction::SendPrompt(prompt.into()));
            } else if self.view.button(cx, ids!(chip_probe)).clicked(actions) {
                if !self.cur_all_ok {
                    cx.widget_action(uid, AgentPaneAction::DiagnoseAndFix);
                } else {
                    let prompt = if self.cur_lang.is_zh() {
                        "请调用 rom_get_design_state，用 EE 研一学生能听懂的大白话，简明解读当前 3D-ROM 方案的热场、PDN 压降、位线裕量、ECC 良率与吞吐为什么全部通过，以及接下来最值得探索的参数方向（简体中文回复）。"
                    } else {
                        "Call rom_get_design_state and explain the current 3D-ROM design's thermal, PDN IR, bitline margin, ECC yield, and throughput in approachable 1st-year EE grad student terms, plus 1-2 smart experiments to try next."
                    };
                    cx.widget_action(uid, AgentPaneAction::SendPrompt(prompt.into()));
                }
            } else if self.view.button(cx, ids!(chip_t1)).clicked(actions) {
                if !self.cur_all_ok {
                    cx.widget_action(uid, AgentPaneAction::RunTier1Verify);
                } else {
                    let prompt = if self.cur_lang.is_zh() {
                        "请调用 rom_run_tier1_verify(corner=\"SS\")，并用简体中文简明解读最坏工艺角 SS 85°C 下 CalculiX 3D 有限元温度/翘曲、ngspice BSIM4 蒙特卡洛位线摆幅、以及 Verilator BCH-512 纠错结果。"
                    } else {
                        "Call rom_run_tier1_verify(corner=\"SS\") and explain the worst-case SS 85°C CalculiX 3D FEA temperature/bow, ngspice BSIM4 Monte-Carlo bitline margin, and Verilator BCH-512 RTL verification clearly."
                    };
                    cx.widget_action(uid, AgentPaneAction::SendPrompt(prompt.into()));
                }
            }
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        self.view.draw_walk(cx, scope, walk)
    }
}

impl AgentPaneRef {
    pub fn sync_state(&self, cx: &mut Cx, state: &StudioState) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.sync_state(cx, state);
        }
    }
    pub fn action(&self, actions: &Actions) -> AgentPaneAction {
        if let Some(item) = actions.find_widget_action(self.widget_uid()) {
            return item.cast();
        }
        AgentPaneAction::None
    }
}
