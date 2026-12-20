//! Interactive Quick-Start Guide, Plain-EE Physics Glossary & Shortcut Cheat-Sheet Modal (V4.5).
//! Designed specifically so 1st-year EE grad students immediately understand the 3-step 3D-ROM
//! co-design workflow, every semiconductor acronym, and can jump straight into live interactive demos!

use crate::i18n::tr;
use crate::model::StudioState;
use crate::theme::{set_btn_light, set_label_light, set_view_light};
use makepad_widgets::*;
use rom_studio::workspace::{UiLang, UiTheme};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum HelpModalAction {
    #[default]
    None,
    Close,
    SelectTab(usize),
    GuideExplorePareto,
    GuideDiagnoseSs85,
    GuideRunTier1,
    GuideOpenScope,
}

script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*

    mod.widgets.HelpModalBase = #(HelpModal::register_widget(vm))

    let GlossCard = View{
        width: Fill height: Fit flow: Down spacing: 1
        padding: Inset{left: 8 right: 8 top: 4 bottom: 4}
        show_bg: true
        draw_bg +: {
            light_on: instance(0.0)
            pixel: fn() {
                let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                sdf.box(0.5, 0.5, self.rect_size.x - 1.0, self.rect_size.y - 1.0, 5.0)
                sdf.fill_keep(mix(#x111928, #xF8FAFC, self.light_on))
                sdf.stroke(mix(#x23334D, #xCBD5E1, self.light_on), 1.0)
                return sdf.result
            }
        }
        gt := Label{
            width: Fill max_lines: 1 text: ""
            draw_text +: {
                light_on: instance(0.0)
                text_style: mod.widgets.eda.FONT_BOLD{font_size: 9.2}
                get_color: fn() { return mix(#x7DD3FC, #x0369A1, self.light_on) }
            }
        }
        gd := Label{
            width: Fill text: ""
            draw_text +: {
                light_on: instance(0.0)
                text_style: mod.widgets.eda.FONT_REG{font_size: 8.6 line_spacing: 1.22}
                get_color: fn() { return mix(#xCBD8EC, #x334155, self.light_on) }
            }
        }
    }

    mod.widgets.HelpModal = set_type_default() do mod.widgets.HelpModalBase{
        visible: false
        width: Fill height: Fill
        align: Align{x: 0.5 y: 0.5}
        padding: 14
        show_bg: true
        draw_bg +: { pixel: fn() { return #x05080DC8 } }

        help_box := View{
            width: 920 height: 690 flow: Down spacing: 0
            show_bg: true
            draw_bg +: {
                light_on: instance(0.0)
                pixel: fn() {
                    let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                    sdf.box(0.5, 0.5, self.rect_size.x - 1.0, self.rect_size.y - 1.0, 9.0)
                    sdf.fill_keep(mix(#x0E1420, #xFFFFFF, self.light_on))
                    sdf.stroke(mix(#x2B4266, #x94A3B8, self.light_on), 1.2)
                    return sdf.result
                }
            }

            help_hdr := View{
                width: Fill height: 40 flow: Right align: Align{y: 0.5} spacing: 10
                padding: Inset{left: 16 right: 12 top: 0 bottom: 0}
                show_bg: true
                draw_bg +: {
                    light_on: instance(0.0)
                    pixel: fn() {
                        let b = step(self.rect_size.y - 1.0, self.pos.y * self.rect_size.y)
                        return mix(mix(#x0B1019, #xF1F5F9, self.light_on), mix(#x1F2A3F, #xCBD5E1, self.light_on), b)
                    }
                }
                help_title := Label{
                    width: Fill text: "ROM-3D Studio · EE Quick-Start & Physics Glossary"
                    draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_BOLD{font_size: 12.0} get_color: fn() { return mix(#x7DD3FC, #x0369A1, self.light_on) } }
                }
                btn_close := mod.widgets.eda.EdaBtn{ height: 24 text: "Close Esc" }
            }

            help_tabs := View{
                width: Fill height: 34 flow: Right align: Align{y: 0.5} spacing: 6
                padding: Inset{left: 14 right: 14 top: 0 bottom: 0}
                show_bg: true
                draw_bg +: {
                    light_on: instance(0.0)
                    pixel: fn() {
                        let b = step(self.rect_size.y - 1.0, self.pos.y * self.rect_size.y)
                        return mix(mix(#x0C111B, #xF8FAFC, self.light_on), mix(#x1C2538, #xE2E8F0, self.light_on), b)
                    }
                }
                tab_0 := mod.widgets.eda.EdaBtn{ height: 24 text: "1. 3-Step Quick Start" }
                tab_1 := mod.widgets.eda.EdaBtn{ height: 24 text: "2. EE Glossary (14 Terms)" }
                tab_2 := mod.widgets.eda.EdaBtn{ height: 24 text: "3. Controls & Shortcuts" }
            }

            // ── TAB 0: 3-Step Guided Workflow + V1-6H FAQ ──
            pane_0 := View{
                width: Fill height: Fill flow: Down spacing: 7
                padding: Inset{left: 16 right: 16 top: 9 bottom: 8}
                scroll_bars: ScrollBars{ show_scroll_x: false show_scroll_y: true }

                p0_intro := Label{
                    width: Fill text: ""
                    draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_REG{font_size: 10.2 line_spacing: 1.38} get_color: fn() { return mix(#xDCE7F7, #x1E293B, self.light_on) } }
                }

                card_s1 := View{
                    width: Fill height: Fit flow: Down spacing: 2 padding: Inset{left: 11 right: 11 top: 8 bottom: 8} show_bg: true
                    draw_bg +: {
                        light_on: instance(0.0)
                        pixel: fn() {
                            let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                            sdf.box(0.5, 0.5, self.rect_size.x - 1.0, self.rect_size.y - 1.0, 6.0)
                            sdf.fill_keep(mix(#x111A2B, #xF0F7FF, self.light_on))
                            sdf.stroke(mix(#x25446B, #xBFDBFE, self.light_on), 1.0)
                            return sdf.result
                        }
                    }
                    s1_title := Label{ width: Fill text: "" draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_BOLD{font_size: 10.6} get_color: fn() { return mix(#x7DD3FC, #x0369A1, self.light_on) } } }
                    s1_body := Label{ width: Fill text: "" draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_REG{font_size: 9.8 line_spacing: 1.34} get_color: fn() { return mix(#xC9D7EA, #x334155, self.light_on) } } }
                }

                card_s2 := View{
                    width: Fill height: Fit flow: Down spacing: 2 padding: Inset{left: 11 right: 11 top: 8 bottom: 8} show_bg: true
                    draw_bg +: {
                        light_on: instance(0.0)
                        pixel: fn() {
                            let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                            sdf.box(0.5, 0.5, self.rect_size.x - 1.0, self.rect_size.y - 1.0, 6.0)
                            sdf.fill_keep(mix(#x101C26, #xF0FDF4, self.light_on))
                            sdf.stroke(mix(#x1F4D42, #xBBF7D0, self.light_on), 1.0)
                            return sdf.result
                        }
                    }
                    s2_title := Label{ width: Fill text: "" draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_BOLD{font_size: 10.6} get_color: fn() { return mix(#x5BE393, #x15803D, self.light_on) } } }
                    s2_body := Label{ width: Fill text: "" draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_REG{font_size: 9.8 line_spacing: 1.34} get_color: fn() { return mix(#xC9D7EA, #x334155, self.light_on) } } }
                }

                card_s3 := View{
                    width: Fill height: Fit flow: Down spacing: 2 padding: Inset{left: 11 right: 11 top: 8 bottom: 8} show_bg: true
                    draw_bg +: {
                        light_on: instance(0.0)
                        pixel: fn() {
                            let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                            sdf.box(0.5, 0.5, self.rect_size.x - 1.0, self.rect_size.y - 1.0, 6.0)
                            sdf.fill_keep(mix(#x1A1624, #xFFFBEB, self.light_on))
                            sdf.stroke(mix(#x4E3D6B, #xFDE68A, self.light_on), 1.0)
                            return sdf.result
                        }
                    }
                    s3_title := Label{ width: Fill text: "" draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_BOLD{font_size: 10.6} get_color: fn() { return mix(#xFBBF24, #xB45309, self.light_on) } } }
                    s3_body := Label{ width: Fill text: "" draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_REG{font_size: 9.8 line_spacing: 1.34} get_color: fn() { return mix(#xC9D7EA, #x334155, self.light_on) } } }
                }

                card_v1 := View{
                    width: Fill height: Fit flow: Down spacing: 2 padding: Inset{left: 11 right: 11 top: 7 bottom: 7} show_bg: true
                    draw_bg +: {
                        light_on: instance(0.0)
                        pixel: fn() {
                            let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                            sdf.box(0.5, 0.5, self.rect_size.x - 1.0, self.rect_size.y - 1.0, 6.0)
                            sdf.fill_keep(mix(#x141822, #xF8FAFC, self.light_on))
                            sdf.stroke(mix(#x283247, #xCBD5E1, self.light_on), 1.0)
                            return sdf.result
                        }
                    }
                    v1_note := Label{ width: Fill text: "" draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_REG{font_size: 9.6 line_spacing: 1.34} get_color: fn() { return mix(#xB8C7DD, #x475569, self.light_on) } } }
                }
            }

            // ── TAB 1: Complete 14-Term 2-Column Plain-EE Physics Glossary (All Visible at Once!) ──
            pane_1 := View{
                visible: false
                width: Fill height: Fill flow: Down spacing: 4
                padding: Inset{left: 14 right: 14 top: 6 bottom: 6}
                scroll_bars: ScrollBars{ show_scroll_x: false show_scroll_y: true }

                g_intro := Label{
                    width: Fill text: ""
                    draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_REG{font_size: 9.2} get_color: fn() { return mix(#x9AB0CC, #x475569, self.light_on) } }
                }
                View{ width: Fill height: Fit flow: Right spacing: 6 gl_0 := GlossCard{} gl_1 := GlossCard{} }
                View{ width: Fill height: Fit flow: Right spacing: 6 gl_2 := GlossCard{} gl_3 := GlossCard{} }
                View{ width: Fill height: Fit flow: Right spacing: 6 gl_4 := GlossCard{} gl_5 := GlossCard{} }
                View{ width: Fill height: Fit flow: Right spacing: 6 gl_6 := GlossCard{} gl_7 := GlossCard{} }
                View{ width: Fill height: Fit flow: Right spacing: 6 gl_8 := GlossCard{} gl_9 := GlossCard{} }
                View{ width: Fill height: Fit flow: Right spacing: 6 gl_10 := GlossCard{} gl_11 := GlossCard{} }
                View{ width: Fill height: Fit flow: Right spacing: 6 gl_12 := GlossCard{} gl_13 := GlossCard{} }
            }

            // ── TAB 2: Controls, Cursors & Keyboard Shortcuts ──
            pane_2 := View{
                visible: false
                width: Fill height: Fill flow: Down spacing: 8
                padding: Inset{left: 16 right: 16 top: 10 bottom: 10}
                scroll_bars: ScrollBars{ show_scroll_x: false show_scroll_y: true }

                k_body := Label{
                    width: Fill text: ""
                    draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_MONO{font_size: 9.8 line_spacing: 1.48} get_color: fn() { return mix(#xDCE7F7, #x1E293B, self.light_on) } }
                }
            }

            // ── PINNED BOTTOM INTERACTIVE GUIDED ACTION BAR (Always 100% Visible, Zero Scroll!) ──
            guide_footer := View{
                width: Fill height: Fit flow: Down spacing: 6
                padding: Inset{left: 16 right: 16 top: 9 bottom: 12}
                show_bg: true
                draw_bg +: {
                    light_on: instance(0.0)
                    pixel: fn() {
                        let t = 1.0 - step(1.0, self.pos.y * self.rect_size.y)
                        return mix(mix(#x0B1019, #xF1F5F9, self.light_on), mix(#x1F2A3F, #xCBD5E1, self.light_on), t)
                    }
                }
                guide_hdr := Label{
                    width: Fill text: ""
                    draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_BOLD{font_size: 10.2} get_color: fn() { return mix(#xEDF3FC, #x0F172A, self.light_on) } }
                }
                View{
                    width: Fill height: Fit flow: Right spacing: 8
                    btn_g0 := mod.widgets.eda.PrimaryBtn{ width: Fill height: 27 text: "1. Explore Pareto" }
                    btn_g1 := mod.widgets.eda.EdaBtn{ width: Fill height: 27 text: "2. Diagnose SS 85°C Fail" }
                }
                View{
                    width: Fill height: Fit flow: Right spacing: 8
                    btn_g2 := mod.widgets.eda.EdaBtn{ width: Fill height: 27 text: "3. Run 3-Engine Tier-1" }
                    btn_g3 := mod.widgets.eda.EdaBtn{ width: Fill height: 27 text: "4. Open Verilator Scope" }
                }
            }
        }
    }
}

#[derive(Script, ScriptHook, Widget)]
pub struct HelpModal {
    #[deref]
    view: View,
    #[rust]
    last_theme: Option<UiTheme>,
    #[rust]
    last_lang: Option<UiLang>,
}

const GLOSS_IDS: [&[LiveId]; 14] = [
    ids!(gl_0), ids!(gl_1), ids!(gl_2), ids!(gl_3),
    ids!(gl_4), ids!(gl_5), ids!(gl_6), ids!(gl_7),
    ids!(gl_8), ids!(gl_9), ids!(gl_10), ids!(gl_11),
    ids!(gl_12), ids!(gl_13),
];

impl HelpModal {
    pub fn sync_state(&mut self, cx: &mut Cx, st: &StudioState) {
        self.view.set_visible(cx, st.help_modal_open);
        if !st.help_modal_open {
            return;
        }
        let theme = st.layout.theme;
        let lang = st.layout.lang;
        if self.last_theme != Some(theme) {
            self.last_theme = Some(theme);
            let lt = theme.light_f();
            for id in [
                ids!(help_box), ids!(help_hdr), ids!(help_tabs), ids!(guide_footer),
                ids!(card_s1), ids!(card_s2), ids!(card_s3), ids!(card_v1),
            ] {
                set_view_light(cx, self.view.view(cx, id), lt);
            }
            for gid in GLOSS_IDS {
                let gv = self.view.view(cx, gid);
                set_view_light(cx, gv.clone(), lt);
                set_label_light(cx, gv.label(cx, ids!(gt)), lt);
                set_label_light(cx, gv.label(cx, ids!(gd)), lt);
            }
            for id in [
                ids!(help_title), ids!(p0_intro),
                ids!(s1_title), ids!(s1_body), ids!(s2_title), ids!(s2_body),
                ids!(s3_title), ids!(s3_body), ids!(v1_note), ids!(guide_hdr),
                ids!(g_intro), ids!(k_body),
            ] {
                set_label_light(cx, self.view.label(cx, id), lt);
            }
            for id in [
                ids!(btn_close), ids!(tab_0), ids!(tab_1), ids!(tab_2),
                ids!(btn_g1), ids!(btn_g2), ids!(btn_g3),
            ] {
                set_btn_light(cx, self.view.button(cx, id), lt);
            }
        }
        if self.last_lang != Some(lang) {
            self.last_lang = Some(lang);
            self.apply_lang(cx, lang);
        }

        let tab = st.help_modal_tab.min(2);
        self.view.view(cx, ids!(pane_0)).set_visible(cx, tab == 0);
        self.view.view(cx, ids!(pane_1)).set_visible(cx, tab == 1);
        self.view.view(cx, ids!(pane_2)).set_visible(cx, tab == 2);
        for (i, id) in [ids!(tab_0), ids!(tab_1), ids!(tab_2)].into_iter().enumerate() {
            let on = if tab == i { 1.0_f64 } else { 0.0_f64 };
            let mut b = self.view.button(cx, id);
            script_apply_eval!(cx, b, { draw_bg +: { active_on: #(on) } draw_text +: { active_on: #(on) } });
        }
    }

    fn apply_lang(&mut self, cx: &mut Cx, lang: UiLang) {
        self.view.label(cx, ids!(help_title)).set_text(
            cx,
            tr(
                lang,
                "ROM-3D Studio · EE Quick-Start, Physics Glossary & Shortcuts (F1)",
                "ROM-3D Studio · EE 研一快速上手、物理术语辞典与快捷键 (F1)",
            ),
        );
        self.view.button(cx, ids!(btn_close)).set_text(cx, tr(lang, "Close Esc", "关闭 Esc"));
        self.view.button(cx, ids!(tab_0)).set_text(cx, tr(lang, "1. 3-Step Quick Start", "1. 3 步快速上手"));
        self.view.button(cx, ids!(tab_1)).set_text(cx, tr(lang, "2. EE Glossary (14 Terms)", "2. EE 术语与物理辞典 (14条)"));
        self.view.button(cx, ids!(tab_2)).set_text(cx, tr(lang, "3. Controls & Shortcuts", "3. 交互与快捷键"));

        self.view.label(cx, ids!(p0_intro)).set_text(
            cx,
            tr(
                lang,
                "What does ROM-3D Studio do? Instead of storing LLM weights in expensive DRAM/HBM, we bake quantized weights into 3D-stacked mask-ROM dies bonded atop a Logic Base Die. Every change solves coupled 3D heat, PDN IR-drop, bitline RC, wafer warpage, ECC yield, speed, and BOM in ~1 ms — then verifies with real CalculiX, ngspice, and Verilator!",
                "这个软件做什么？把大模型量化权重直接刻在 3D 堆叠掩模 ROM 裸片上，混合键合在底层逻辑算力芯片上方。每次在左侧调参数，系统都会在 ~1ms 内联动求解 3D 热场、供电网络压降 (IR-Drop)、位线 RC 摆幅、热翘曲、ECC 良率、吞吐与成本，并调用原生 CalculiX / ngspice / Verilator 真物理引擎做高精校准！",
            ),
        );
        self.view.label(cx, ids!(s1_title)).set_text(cx, tr(lang, "Step 1 · Explore (Architecture & Pareto Trade-Offs)", "第 1 步 · 探索 1（架构权衡与帕累托前沿）"));
        self.view.label(cx, ids!(s1_body)).set_text(
            cx,
            tr(
                lang,
                "Use the left Parameter Tree to tune stack layers (4H/6H), quantization (Q1–Q5), ROM pitch (14B2 64nm vs 14D 48nm), and Base MAC size. Watch the 8 green/red Design Spec chips at top and click any point on the Pareto Frontier to jump straight to that architecture.",
                "在左侧参数树调整堆叠层数 (4H/6H)、量化位宽 (Q1–Q5)、ROM 后道节距 (14B2 64nm vs 14D 48nm) 与底层 MAC 规模。观察顶部 8 个绿色/红色设计约束门限，并直接点击帕累托散点图上的候选点做多目标权衡。",
            ),
        );
        self.view.label(cx, ids!(s2_title)).set_text(cx, tr(lang, "Step 2 · Physical (2D/3D Die Twin, TimeCursor & Verilator Scope)", "第 2 步 · 物理 2（2D/3D 热力与压降布局 + 真实混合信号示波器）"));
        self.view.label(cx, ids!(s2_body)).set_text(
            cx,
            tr(
                lang,
                "Switch between 2D Floorplan, 2.5D Exploded Stack, and 3D Cutaway to inspect per-tier Thermal, IR-Drop, and BER maps (B = Base Logic, D0..D3 = ROM Tiers). Toggle 〜 Scope (⌘4) to inspect real Verilator + ngspice waveforms with A/B cursors cross-probed to the active die.",
                "在 2D 平面、2.5D 爆炸图与 3D 剖面间切换，逐层查看热场、供电压降与误码率 (B=底层逻辑芯片，D0..D3=ROM 堆叠层)。点击顶部 〜 示波器 (⌘4) 可停靠真实 Verilator + ngspice 混合信号示波器，拖动 A/B 游标实时联动定位活跃裸片。",
            ),
        );
        self.view.label(cx, ids!(s3_title)).set_text(cx, tr(lang, "Step 3 · Verify (3-Engine Real Physics Calibration & Signoff)", "第 3 步 · 验证 3（三引擎真物理校准 + 流片签核包）"));
        self.view.label(cx, ids!(s3_body)).set_text(
            cx,
            tr(
                lang,
                "Click Run Tier-1 Verify to launch 3 native physics engines in parallel: CalculiX 2.24 (720-elem 3D C3D8 thermal+warpage FEA), ngspice-47 (200-node RC + 13T BSIM4 StrongARM 100-run MC), and Verilator 5.054 (Synthesizable GF(2^10) BCH-512 RTL). Stress-test SS 85°C, then export SHA-256 Tier-2 packs.",
                "点击运行 Tier-1 校验，同步启动三大原生引擎：CalculiX 2.24（720 单元 3D 热-翘曲 FEA）、ngspice-47（200 节点位线 + 13 管 BSIM4 灵敏放大器 100 次蒙特卡洛）、Verilator 5.054（可综合 GF(2^10) BCH-512 硬件 RTL）。切 SS 85°C 压测后可导出带 SHA-256 校验的 10 份签核包。",
            ),
        );
        self.view.label(cx, ids!(v1_note)).set_text(
            cx,
            tr(
                lang,
                "Beginner FAQ — Why does baseline `main (V1-6H)` show 0 t/s on Skydive 5fps? That is NOT a bug! V1-6H uses a small 4K MAC + bulky W8A16 weights, so 5fps vision fills 100% of compute budget leaving 0 t/s for concurrent decode — that is why cand-01 upgrades to 4H + Q2 + 16K MAC (540 t/s)!",
                "新手答疑 — 为什么基线方案 `main (V1-6H)` 的 Skydive 5fps 显示 0 t/s？这不是 Bug！V1-6H 使用较小的 4K MAC 与 W8A16 权重，5fps 视觉前处理就把算力占满，导致剩余并发文本生成吞吐掉到 0 t/s——这正是我们要升级到 cand-01 (4H + Q2 + 16K MAC = 540 t/s) 的核心原因。",
            ),
        );

        self.view.label(cx, ids!(guide_hdr)).set_text(
            cx,
            tr(lang, "Try a 1-Click Guided Lab Exercise Right Now:", "一键体验四大核心实操任务（点击自动跳转并演示）："),
        );
        self.view.button(cx, ids!(btn_g0)).set_text(cx, tr(lang, "1. Explore Pareto Frontier", "1. 探索帕累托架构前沿"));
        self.view.button(cx, ids!(btn_g1)).set_text(cx, tr(lang, "2. Trigger SS 85°C Fail & Diagnose", "2. 触发 SS 85°C 压测并查看失败诊断"));
        self.view.button(cx, ids!(btn_g2)).set_text(cx, tr(lang, "3. Run 3-Engine Tier-1 Verify", "3. 一键运行三引擎真物理校验"));
        self.view.button(cx, ids!(btn_g3)).set_text(cx, tr(lang, "4. Open Verilator + ngspice Scope", "4. 打开 Verilator + ngspice 示波器"));

        self.view.label(cx, ids!(g_intro)).set_text(
            cx,
            tr(
                lang,
                "All 14 core IC / 3D-ROM terms translated into plain EE intuition (scroll down for terms 11–14 ↓):",
                "界面中全部 14 条核心芯片 / 3D-IC 物理缩略语的 EE 研一白话速查卡片（滚轮向下可看第 11–14 条 ↓）：",
            ),
        );

        let gloss: [(&str, &str, &str, &str); 14] = [
            (
                "BEOL Pitch (14B2 vs 14D)",
                "Metal wiring pitch. 14B2 = 64nm (safe RC); 14D = 48nm tight pitch (RC jumps, ΔVs drops below 80mV cliff).",
                "BEOL 后道工艺 (14B2 / 14D)",
                "金属互连节距：14B2 为 64nm 安全节距；14D 为 48nm 紧节距，寄生 RC 暴增会跌破 80mV 位线摆幅悬崖。",
            ),
            (
                "Via-Only Mask (1× NRE)",
                "Encodes new LLM weights by changing only 1 via mask layer instead of multiple metal masks — slashes mask NRE cost.",
                "单通孔掩模 (Via-Only 1×)",
                "仅改 1 层金属通孔光罩即可烧录新一代模型权重，相比多层金属掩模大幅降低改版流片 NRE 费用。",
            ),
            (
                "Quant Profiles (Q1–Q5)",
                "Weight bit-width: Q1 (4.0b), Q2 (4.5b QAT sweet-spot), Q3 (5.0b), Q4 (8.0b), Q5 (8b Slim).",
                "量化档位 (Q1–Q5)",
                "模型权重位宽：Q1(4.0b) · Q2(4.5b QAT 推荐甜点) · Q3(5.0b) · Q4(8.0b) · Q5(8b 精简，体积最大)。",
            ),
            (
                "4H / 6H Stack & Base Die",
                "Number of ROM dies hybrid-bonded atop the Base Logic die (B = Base compute, D0..D3 = stacked ROM tiers).",
                "4H / 6H 堆叠与底层芯片",
                "垂直混合键合在算力芯片上方的 ROM 裸片层数（B=底层逻辑算力，D0..D3=上方堆叠 ROM 层）。",
            ),
            (
                "PVT Corners (TT / SS / FF)",
                "Process-Voltage-Temp signoff: TT 55°C 0.80V (typical); SS 85°C 0.72V (slow/hot/low-Vdd worst case); FF 25°C.",
                "PVT 工艺角 (TT / SS / FF)",
                "工艺-电压-温度签核角：TT 55°C 0.80V 为常温典型；SS 85°C 0.72V 为高温低压最严苛签核条件。",
            ),
            (
                "UEP (Outer Cool Zone)",
                "Placing sensitive LLM weights at cooler die edges away from the central MAC hotspot cuts thermal noise & raw BER.",
                "UEP (外缘低温区布局)",
                "把高敏感权重放在远离中央 MAC 热点的芯片外缘，温度更低、热噪声与原始误码率显著下降。",
            ),
            (
                "CTM Thermal & KCL IR-Drop",
                "3D resistive thermal network solves hotspot ΔT (≤8°C); 3D KCL nodal solver computes C4-to-ROM power droop (≤35mV).",
                "CTM 热阻网与 KCL 压降",
                "3D 热阻网络求解热点温升（门限 ≤8°C）；KCL 节点法求解供电网络压降 IR-Drop（门限 ≤35mV）。",
            ),
            (
                "Suhir Bow & CalculiX C3D8",
                "CTE mismatch between Si (2.6ppm/K) and Cu BEOL bows the bonded stack (≤10µm); CalculiX verifies with 3D solid FEA.",
                "Suhir 热翘曲与 CalculiX FEA",
                "硅片与铜后道层热膨胀失配导致冷却弓翘（≤10µm），由 CalculiX 2.24 720 单元 3D 有限元实算校准。",
            ),
            (
                "Bitline ΔVs & 3σ (80mV)",
                "Sense-amp mismatch σ≈26.6mV requires bitline swing ΔVs ≥ 80mV (3σ) at strobe; ngspice runs 13T BSIM4 100-MC.",
                "位线摆幅 ΔVs 与 3σ (80mV)",
                "灵敏放大器失配 σ≈26.6mV，要求采样点压差 ΔVs ≥ 80mV(3σ)；ngspice 用 13 管 BSIM4 跑 100 次蒙特卡洛。",
            ),
            (
                "BCH-512 ECC vs SEC & BER",
                "SEC fixes only 1 bit/512b (fails >1e-7 BER); synthesizable Verilator BCH-4 fixes 4 bits/word for >99.9% die yield.",
                "BCH-512 纠错与热误码悬崖",
                "SEC 仅纠 1 bit/512b；Verilator 硬件级 BCH-4 可纠 4 bit/字，使 1e-5 原始误码下裸片良率仍 >99.9%。",
            ),
            (
                "Skydive 5fps / TTFT / MTP",
                "5fps vision + concurrent decode tok/s (≥500 t/s); TTFT = 1K-context first-token latency (≤500ms); MTP = multi-token.",
                "Skydive 5fps / TTFT / MTP",
                "5fps 视觉流并发文本生成吞吐（≥500 t/s）；TTFT 为 1K 上下文首字延迟（≤500ms）；MTP 为多 Token 预测。",
            ),
            (
                "GDN_MAC / QSA / ViT_5FPS",
                "Scope workload phases: GDN_MAC = ROM matrix op, QSA_ATTN = KV-cache attention, ViT_5FPS = vision frame ingest.",
                "GDN_MAC / QSA / ViT_5FPS",
                "示波器负载状态机：GDN_MAC(ROM 矩阵读)、QSA_ATTN(KV-Cache 注意力访存)、ViT_5FPS(视觉帧编码)。",
            ),
            (
                "Tier 0 / Tier 1 / Tier 2",
                "Tier 0 (~1ms interactive) -> Tier 1 (CalculiX + ngspice + Verilator calibration) -> Tier 2 (SHA-256 signoff decks).",
                "Tier 0 / Tier 1 / Tier 2 三级",
                "Tier 0(~1ms 交互求解) → Tier 1(CalculiX+ngspice+Verilator 真物理校准) → Tier 2(SHA-256 流片签核包)。",
            ),
            (
                "Pareto & TimeCursor / Scope",
                "Pareto plots optimal cost-vs-speed trade-offs; TimeCursor scrubs 40L pipeline; Scope views real Verilator .vcd waves.",
                "帕累托、时序游标与示波器",
                "帕累托展示成本-吞吐最优前沿；时序游标回放 40 层流水线；示波器经 wellen 解析 Verilator 真实 .vcd 波形。",
            ),
        ];

        for (i, (et, ed, zt, zd)) in gloss.iter().enumerate() {
            let gv = self.view.view(cx, GLOSS_IDS[i]);
            gv.label(cx, ids!(gt)).set_text(cx, tr(lang, et, zt));
            gv.label(cx, ids!(gd)).set_text(cx, tr(lang, ed, zd));
        }

        self.view.label(cx, ids!(k_body)).set_text(
            cx,
            tr(
                lang,
                "NAVIGATION & WORKFLOW\n\
                   1 / 2 / 3             Switch Explore / Physical / Verify perspectives\n\
                   Cmd+K                 Open fuzzy Command Palette (EN / 中文)\n\
                   Cmd+4                 Toggle docked Verilator + ngspice Mixed-Signal Scope\n\
                   Cmd+J                 Toggle right-side Local Codex AI Mentor pane\n\
                   Cmd+I / Cmd+B         Toggle left Parameter Tree / bottom Engineering Drawer\n\
                   F1 (or topbar ?)      Open or close this Quick-Start & EE Glossary modal\n\
                   ⤢ / Double-Click Hdr  Maximize any chart, CAD view, or Scope (Esc restores)\n\n\
                 2D / 3D CAD & WAVEFORM CONTROLS\n\
                   3D / 2.5D Viewport    Drag to orbit 360° · Scroll wheel to zoom\n\
                   2D Floorplan          Scroll to zoom · Drag to pan · F = Fit · M = Spatial Ruler\n\
                   TimeCursor Drawer     Click = move Cursor B · Shift+Click = move Cursor A\n\
                   SPICE & Scope Wave    Drag A/B vertical cursors · Scroll = X-axis zoom · Edge ◄/► snap\n\
                   Top 8 Spec Chips      Hover for plain-EE meaning · Click to cross-probe & diagnose\n\n\
                 PROJECT & PVT STRESS-TEST\n\
                   Cmd+S                 Save .romproj workspace (persists splitters, lang, theme)\n\
                   Cmd+Z / Shift+Cmd+Z   Undo / Redo any architecture parameter change\n\
                   Option+S              Toggle SS 85°C · 0.72V worst-case PVT signoff corner",
                "导航与视角切换\n\
                   探索 1 / 物理 2 / 验证 3   切换三大核心设计阶段（支持键盘 1 / 2 / 3）\n\
                   ⌘K                         打开全局命令面板（支持中英文模糊搜索）\n\
                   ⌘4                         打开 / 收起底部停靠混合信号示波器（Verilator + ngspice）\n\
                   ⌘J                         打开 / 收起右侧本地 Codex AI 协同导师\n\
                   ⌘I / ⌘B                    折叠 / 展开左侧参数树与底部工程抽屉\n\
                   F1（或顶栏 ? 按钮）        随时打开 / 关闭本《新手上手与 EE 术语辞典》\n\
                   卡片右上 ⤢ / 双击标题栏    最大化任意物理图/示波器/面板（按 Esc 还原）\n\n\
                 2D / 3D CAD 画布与示波器操作\n\
                   3D / 2.5D 视图             左键拖拽 360° 旋转 · 滚轮缩放\n\
                   2D 平面视图                滚轮光学缩放 · 拖拽平移 · F 键一键适配 · M 键空间标尺\n\
                   时序游标 (TimeCursor)      直接点击移动 B 游标 · Shift+点击移动 A 游标\n\
                   SPICE 与示波器波形         拖拽 A/B 竖直游标测 Δt/ΔV · 滚轮 X 轴缩放 · 跳变 ◄/► 吸附\n\
                   顶部 8 约束门限胶囊        鼠标悬停看大白话解释 · 点击立刻交叉探针定位物理根因\n\n\
                 工程保存与工艺角压测\n\
                   ⌘S                         保存 .romproj 工程（记住布局、中英文与浅色/深色主题）\n\
                   ⌘Z / ⇧⌘Z                   撤销 / 重做任意架构参数改动\n\
                   ⌥S                         一键切换 SS 85°C · 0.72V 最坏签核工艺角",
            ),
        );
    }

    pub fn collect_rects(&self, cx: &Cx, out: &mut BTreeMap<String, crate::ux_probe::ControlSnapshot>) {
        let items: [(&str, &[LiveId]); 8] = [
            ("help_close", ids!(btn_close)),
            ("help_tab_0", ids!(tab_0)),
            ("help_tab_1", ids!(tab_1)),
            ("help_tab_2", ids!(tab_2)),
            ("help_guide_0", ids!(btn_g0)),
            ("help_guide_1", ids!(btn_g1)),
            ("help_guide_2", ids!(btn_g2)),
            ("help_guide_3", ids!(btn_g3)),
        ];
        for (name, id) in items {
            let w = self.view.widget(cx, id);
            let r = w.area().rect(cx);
            out.insert(
                name.to_string(),
                crate::ux_probe::ControlSnapshot {
                    rect: crate::ux_probe::rect_arr(r),
                    visible: self.view.visible() && r.size.x > 1.0 && r.size.y > 1.0,
                },
            );
        }
    }
}

impl Widget for HelpModal {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if !self.view.visible() {
            return;
        }
        let actions = cx.capture_actions(|cx| self.view.handle_event(cx, event, scope));
        let uid = self.widget_uid();
        if self.view.button(cx, ids!(btn_close)).clicked(&actions) {
            cx.widget_action(uid, HelpModalAction::Close);
            return;
        }
        for (i, id) in [ids!(tab_0), ids!(tab_1), ids!(tab_2)].into_iter().enumerate() {
            if self.view.button(cx, id).clicked(&actions) {
                cx.widget_action(uid, HelpModalAction::SelectTab(i));
                return;
            }
        }
        if self.view.button(cx, ids!(btn_g0)).clicked(&actions) {
            cx.widget_action(uid, HelpModalAction::GuideExplorePareto);
        } else if self.view.button(cx, ids!(btn_g1)).clicked(&actions) {
            cx.widget_action(uid, HelpModalAction::GuideDiagnoseSs85);
        } else if self.view.button(cx, ids!(btn_g2)).clicked(&actions) {
            cx.widget_action(uid, HelpModalAction::GuideRunTier1);
        } else if self.view.button(cx, ids!(btn_g3)).clicked(&actions) {
            cx.widget_action(uid, HelpModalAction::GuideOpenScope);
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        self.view.draw_walk(cx, scope, walk)
    }
}

impl HelpModalRef {
    pub fn sync_state(&self, cx: &mut Cx, st: &StudioState) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.sync_state(cx, st);
        }
    }
    pub fn action(&self, actions: &Actions) -> HelpModalAction {
        if let Some(item) = actions.find_widget_action(self.widget_uid()) {
            return item.cast();
        }
        HelpModalAction::None
    }
    pub fn collect_rects(&self, cx: &Cx, out: &mut BTreeMap<String, crate::ux_probe::ControlSnapshot>) {
        if let Some(inner) = self.borrow() {
            inner.collect_rects(cx, out);
        }
    }
}
