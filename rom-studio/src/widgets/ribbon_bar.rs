//! Office / Ansys-AEDT Fluent Menu & Contextual Command Ribbon Widget (V5.0).
//!
//! Architecture:
//!   - Row 1 (`26px`): Brand + Quick Access Toolbar (`Save/Undo/Redo/Project·Model·Branch`) +
//!     5 Office Fluent Ribbon Tabs (`Home`, `Explore`, `Physical`, `Verify`, `View & AI`) +
//!     Compact Tier-1 pill, `⌘K`, `?`, and Ribbon Collapse (`▴/▾`).
//!   - Row 2 (`64px`, collapses cleanly to `0px`!): Grouped command clusters with hairline dividers,
//!     centered bottom group captions, tall primary CTAs (`42px`) + stacked 2-row micro buttons (`20px`).
//!   - Every tab strictly budgets `<= 985px` in both English and Simplified Chinese so `1280×800`
//!     always retains `>= 250px` safety margin with ZERO clipping.
//!   - Strictly decoupled from Document Tabs: switching Ribbon Tabs changes available tools without
//!     forcibly yanking away the engineer's active engineering viewport.

use crate::i18n::tr;
use crate::model::{
    CadTool, DocTab, DrawerTab, FieldOverlay, RibbonTab, StudioState, ViewMode, ViewportLayout,
};
use crate::theme::{set_btn_light, set_label_light, set_view_light};
use makepad_widgets::*;
use rom_studio::physics::{
    BeolProfile, BondingTier, ContextLen, EccScheme, LogicNode, PvtCorner, QuantProfile,
    TsvTopology, UepPlacement,
};
use rom_studio::workspace::{UiLang, UiTheme};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default)]
pub enum RibbonAction {
    #[default]
    None,
    SelectRibbonTab(RibbonTab),
    ToggleCollapse,
    // Quick Access & Workspace
    SaveProject,
    Undo,
    Redo,
    OpenProjects,
    OpenModels,
    OpenProfiles,
    OpenConfig,
    // Home: Architecture & PVT
    SetQuant(QuantProfile),
    SetStackLayers(usize),
    SetBeol(BeolProfile),
    SetLogicNode(LogicNode),
    SetViaOnly(bool),
    SetCorner(PvtCorner),
    LoadBaselineV1,
    LoadRecommendedCand01,
    // Explore: Sweep, Context, Memory, TCO
    RunParetoSweep,
    CycleSweepX,
    CycleSweepY,
    SetContext(ContextLen),
    ToggleMtp,
    ApplyMemoryPreset { rom_pct: f64, sdram_pct: f64, ssd_pct: f64 },
    SetSramMb(u32),
    SetVolume(u32),
    SetBonding(BondingTier),
    OpenDocTab(DocTab),
    ToggleLeftInspector,
    // Physical: Mode, 2D Tools, Die Z, Z-Spread, Overlays, Co-Debug
    SetViewMode(ViewMode),
    SetCadTool(CadTool),
    Fit2DView,
    ZoomIn,
    ZoomOut,
    FocusHotspot,
    SetDieZ(usize),
    ZSpreadDec,
    ZSpreadInc,
    SetOverlay(FieldOverlay),
    SetTsv(TsvTopology),
    ToggleUep,
    Open2UpScopeCoDebug,
    OpenBottomDrawerTab(DrawerTab),
    // Verify: Tier-1, ECC, Tier-2, VCD
    RunTier1Verify,
    SetEcc(EccScheme),
    ExportTier2Pack,
    RunScopeSim,
    OpenVcdDialog,
    // View & AI: Layouts, Panels, Prefs, Help
    SetViewportLayout(ViewportLayout),
    ToggleCodexPane,
    ToggleBottomDrawer,
    ToggleProofStrip,
    ToggleLang,
    ToggleTheme,
    OpenCmdK,
    OpenHelp,
    OpenSetup,
    ResetLayout,
}

script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*

    mod.widgets.RibbonBarBase = #(RibbonBar::register_widget(vm))

    let RibbonTabBtn = Button{
        width: Fit height: 24
        padding: Inset{left: 10 right: 10 top: 0 bottom: 0}
        draw_bg +: {
            active_on: instance(0.0)
            light_on: instance(0.0)
            pixel: fn() {
                let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                sdf.box(0.5, 1.0, self.rect_size.x - 1.0, self.rect_size.y + 4.0, 4.0)
                let idle_bg = mix(#x0B0F1700, #xEEF2F700, self.light_on)
                let hov_bg  = mix(#x172030, #xE2E8F0, self.light_on)
                let act_bg  = mix(#x121926, #xFFFFFF, self.light_on)
                let bg = mix(mix(idle_bg, hov_bg, self.hover), act_bg, self.active_on)
                sdf.fill_keep(bg)
                let br = mix(#x00000000, mix(#x28354D, #xCBD5E1, self.light_on), self.active_on)
                sdf.stroke(br, 1.0)
                // Crisp Office/AEDT top accent stripe when active
                let top_bar = (1.0 - step(2.0, self.pos.y * self.rect_size.y)) * self.active_on
                let acc = mix(#x38BDF8, #x0284C7, self.light_on)
                return mix(sdf.result, acc, top_bar)
            }
        }
        draw_text +: {
            active_on: instance(0.0)
            light_on: instance(0.0)
            text_style: mod.widgets.eda.FONT_BOLD{font_size: 9.8}
            get_color: fn() {
                let idle_c = mix(#x96A4BC, #x475569, self.light_on)
                let act_c  = mix(#xF1F6FF, #x0284C7, self.light_on)
                return mix(idle_c, act_c, self.active_on)
            }
        }
    }

    let RibbonBigBtn = Button{
        width: Fit height: 39
        padding: Inset{left: 8 right: 8 top: 1 bottom: 1}
        draw_bg +: {
            active_on: instance(0.0)
            primary_on: instance(0.0)
            light_on: instance(0.0)
            pixel: fn() {
                let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                sdf.box(0.5, 0.5, self.rect_size.x - 1.0, self.rect_size.y - 1.0, 4.5)
                let idle_bg = mix(#x161F30, #xF1F5F9, self.light_on)
                let hov_bg  = mix(#x1F2C44, #xE2E8F0, self.light_on)
                let act_bg  = mix(#x103558, #xDBEAFE, self.light_on)
                let pri_bg  = mix(#x0B6BCB, #x0284C7, self.light_on)
                let pri_hov = mix(#x1B7EE0, #x0369A1, self.light_on)
                let base_bg = mix(mix(idle_bg, hov_bg, self.hover), act_bg, self.active_on)
                let final_bg = mix(base_bg, mix(pri_bg, pri_hov, self.hover), self.primary_on)
                sdf.fill_keep(final_bg)
                let idle_br = mix(#x27344D, #xCBD5E1, self.light_on)
                let act_br  = mix(#x38BDF8, #x0284C7, self.light_on)
                let pri_br  = mix(#x60A5FA, #x0369A1, self.light_on)
                let br = mix(mix(idle_br, act_br, self.active_on), pri_br, self.primary_on)
                sdf.stroke(br, 1.0)
                return sdf.result
            }
        }
        draw_text +: {
            active_on: instance(0.0)
            primary_on: instance(0.0)
            light_on: instance(0.0)
            text_style: mod.widgets.eda.FONT_BOLD{font_size: 9.4 line_spacing: 1.18}
            get_color: fn() {
                let idle_c = mix(#xDCE6F5, #x1E293B, self.light_on)
                let act_c  = mix(#x7DD3FC, #x0369A1, self.light_on)
                return mix(mix(idle_c, act_c, self.active_on), #xFFFFFF, self.primary_on)
            }
        }
    }

    let RibbonSmallBtn = mod.widgets.eda.MiniSegBtn{
        height: 19
        padding: Inset{left: 5 right: 5 top: 0 bottom: 0}
    }

    let RibbonGroupLbl = Label{
        width: Fill height: 15
        align: Align{x: 0.5 y: 0.5}
        max_lines: 1
        draw_text +: {
            light_on: instance(0.0)
            text_style: mod.widgets.eda.FONT_REG{font_size: 8.2}
            get_color: fn() { return mix(#x6E7F9B, #x64748B, self.light_on) }
        }
    }

    let RibbonSep = View{
        width: 1 height: 52
        margin: Inset{left: 3 right: 3 top: 4 bottom: 4}
        show_bg: true
        draw_bg +: {
            light_on: instance(0.0)
            pixel: fn() { return mix(#x232F44, #xCBD5E1, self.light_on) }
        }
    }

    mod.widgets.RibbonBar = set_type_default() do mod.widgets.RibbonBarBase{
        width: Fill height: Fit flow: Down spacing: 0

        // ── ROW 1: 26px OFFICE / AEDT TITLE & RIBBON TAB STRIP ──
        ribbon_top := View{
            width: Fill height: 26 flow: Right align: Align{y: 0.5} spacing: 3
            padding: Inset{left: 6 right: 6 top: 0 bottom: 0}
            show_bg: true
            draw_bg +: {
                light_on: instance(0.0)
                pixel: fn() {
                    let b = step(self.rect_size.y - 1.0, self.pos.y * self.rect_size.y)
                    return mix(mix(#x0B0F17, #xEEF2F7, self.light_on), mix(#x1E2738, #xCBD5E1, self.light_on), b)
                }
            }

            // Brand + Quick Access Toolbar (QAT)
            View{
                width: 18 height: 18 align: Align{x: 0.5 y: 0.5} show_bg: true
                draw_bg +: {
                    pixel: fn() {
                        let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                        sdf.box(0.0, 0.0, self.rect_size.x, self.rect_size.y, 4.0)
                        sdf.fill(#x0A78E6)
                        return sdf.result
                    }
                }
                Label{
                    width: Fit text: "R3"
                    draw_text +: { text_style: mod.widgets.eda.FONT_BOLD{font_size: 8.8} get_color: fn() { return #xFFFFFF } }
                }
            }
            btn_save := mod.widgets.eda.EdaBtn{ width: 44 height: 20 padding: Inset{left: 3 right: 3 top: 0 bottom: 0} text: "Save" }
            btn_undo := mod.widgets.eda.EdaBtn{ height: 20 padding: Inset{left: 4 right: 4 top: 0 bottom: 0} text: "↶" }
            btn_redo := mod.widgets.eda.EdaBtn{ height: 20 padding: Inset{left: 4 right: 4 top: 0 bottom: 0} text: "↷" }
            btn_proj_badge := mod.widgets.eda.EdaBtn{
                height: 20 padding: Inset{left: 6 right: 6 top: 0 bottom: 0}
                text: "qwen4_skydive_v3 · Qwen4-35B · cand-01 ▾"
            }

            View{ width: 8 height: 1 }

            // 5 Office Fluent Ribbon Tabs (Verbs — Decoupled from Document Tabs!)
            rtab_home := RibbonTabBtn{ text: "Home" }
            rtab_explore := RibbonTabBtn{ text: "Explore" }
            rtab_physical := RibbonTabBtn{ text: "Physical" }
            rtab_verify := RibbonTabBtn{ text: "Verify" }
            rtab_view := RibbonTabBtn{ text: "View & AI" }

            View{ width: Fill height: 1 }

            // Right Global Quick Pills (fixed widths = 0.0px Tier-1 jitter!)
            btn_tier_pill := mod.widgets.eda.EdaBtn{ width: 108 height: 20 padding: Inset{left: 5 right: 5 top: 0 bottom: 0} text: "T0 1.2ms" }
            btn_cmdk := mod.widgets.eda.CmdKPillBtn{ height: 20 padding: Inset{left: 6 right: 6 top: 0 bottom: 0} text: "⌘K" }
            btn_lang := mod.widgets.eda.EdaBtn{ width: 26 height: 20 padding: Inset{left: 2 right: 2 top: 0 bottom: 0} text: "中" }
            btn_theme := mod.widgets.eda.EdaBtn{ width: 24 height: 20 padding: Inset{left: 2 right: 2 top: 0 bottom: 0} text: "☀" }
            btn_help := mod.widgets.eda.EdaBtn{ width: 24 height: 20 padding: Inset{left: 2 right: 2 top: 0 bottom: 0} text: "?" }
            btn_collapse := mod.widgets.eda.EdaBtn{ width: 24 height: 20 padding: Inset{left: 2 right: 2 top: 0 bottom: 0} text: "▴" }
        }

        // ── ROW 2: 68px COLLAPSIBLE CONTEXTUAL COMMAND RIBBON ──
        ribbon_body := View{
            width: Fill height: 68 flow: Right align: Align{y: 0.5} spacing: 0
            padding: Inset{left: 6 right: 6 top: 3 bottom: 3}
            show_bg: true
            draw_bg +: {
                light_on: instance(0.0)
                pixel: fn() {
                    let b = step(self.rect_size.y - 1.0, self.pos.y * self.rect_size.y)
                    return mix(mix(#x121926, #xFFFFFF, self.light_on), mix(#x222E44, #xCBD5E1, self.light_on), b)
                }
            }

            // ══ TAB 1: HOME (Project · Model/Quant · 3D Stack/BEOL · Base/Mask · PVT) ══
            pane_home := View{
                width: Fill height: Fill flow: Right align: Align{y: 0.5} spacing: 0

                // Group 1: Project
                View{
                    width: Fit height: Fill flow: Down spacing: 1 padding: Inset{left: 4 right: 4}
                    View{
                        width: Fit height: 44 flow: Right align: Align{y: 0.5} spacing: 4
                        h_cfg := RibbonBigBtn{ text: "⚙\nConfig" }
                        View{
                            width: Fit height: 42 flow: Down spacing: 2
                            h_proj := RibbonSmallBtn{ text: "Projects ⌘O" }
                            h_prof := RibbonSmallBtn{ text: "Profiles" }
                        }
                    }
                    gl_h1 := RibbonGroupLbl{ text: "Project" }
                }
                sep_h1 := RibbonSep{}

                // Group 2: Model & Quant
                View{
                    width: Fit height: Fill flow: Down spacing: 1 padding: Inset{left: 4 right: 4}
                    View{
                        width: Fit height: 44 flow: Right align: Align{y: 0.5} spacing: 4
                        h_model := RibbonBigBtn{ text: "◈\nModels" }
                        View{
                            width: Fit height: 42 flow: Down spacing: 2
                            View{
                                width: Fit height: 20 flow: Right spacing: 2
                                h_q1 := RibbonSmallBtn{ text: "Q1" }
                                h_q2 := RibbonSmallBtn{ text: "Q2" }
                                h_q3 := RibbonSmallBtn{ text: "Q3" }
                            }
                            View{
                                width: Fit height: 20 flow: Right spacing: 2
                                h_q4 := RibbonSmallBtn{ text: "Q4" }
                                h_q5 := RibbonSmallBtn{ text: "Q5" }
                            }
                        }
                    }
                    gl_h2 := RibbonGroupLbl{ text: "Model & Quant" }
                }
                sep_h2 := RibbonSep{}

                // Group 3: 3D Stack & BEOL
                View{
                    width: Fit height: Fill flow: Down spacing: 1 padding: Inset{left: 4 right: 4}
                    View{
                        width: Fit height: 44 flow: Down spacing: 2
                        View{
                            width: Fit height: 20 flow: Right spacing: 2
                            h_2h := RibbonSmallBtn{ text: "2H" }
                            h_3h := RibbonSmallBtn{ text: "3H" }
                            h_4h := RibbonSmallBtn{ text: "4H" }
                            h_6h := RibbonSmallBtn{ text: "6H" }
                            h_8h := RibbonSmallBtn{ text: "8H" }
                        }
                        View{
                            width: Fit height: 20 flow: Right spacing: 2
                            h_7a := RibbonSmallBtn{ text: "7A" }
                            h_14b := RibbonSmallBtn{ text: "14B" }
                            h_14b2 := RibbonSmallBtn{ text: "14B2" }
                            h_20d := RibbonSmallBtn{ text: "20D" }
                            h_28e := RibbonSmallBtn{ text: "28E" }
                        }
                    }
                    gl_h3 := RibbonGroupLbl{ text: "3D Stack & BEOL" }
                }
                sep_h3 := RibbonSep{}

                // Group 4: Base Logic & Mask
                View{
                    width: Fit height: Fill flow: Down spacing: 1 padding: Inset{left: 4 right: 4}
                    View{
                        width: Fit height: 44 flow: Down spacing: 2
                        View{
                            width: Fit height: 20 flow: Right spacing: 2
                            h_n7 := RibbonSmallBtn{ text: "7nm" }
                            h_n14 := RibbonSmallBtn{ text: "14nm" }
                            h_n20 := RibbonSmallBtn{ text: "20nm" }
                            h_n28 := RibbonSmallBtn{ text: "28nm" }
                        }
                        View{
                            width: Fit height: 20 flow: Right spacing: 2
                            h_via_on := RibbonSmallBtn{ text: "Via-Only 1×" }
                            h_via_off := RibbonSmallBtn{ text: "Multi-M" }
                        }
                    }
                    gl_h4 := RibbonGroupLbl{ text: "Base & Mask" }
                }
                sep_h4 := RibbonSep{}

                // Group 5: PVT & Presets
                View{
                    width: Fit height: Fill flow: Down spacing: 1 padding: Inset{left: 4 right: 4}
                    View{
                        width: Fit height: 44 flow: Down spacing: 2
                        View{
                            width: Fit height: 20 flow: Right spacing: 2
                            h_tt := RibbonSmallBtn{ text: "TT 55°" }
                            h_ss := RibbonSmallBtn{ text: "SS 85°" }
                            h_ff := RibbonSmallBtn{ text: "FF 25°" }
                        }
                        View{
                            width: Fit height: 20 flow: Right spacing: 2
                            h_v1 := RibbonSmallBtn{ text: "V1-6H" }
                            h_cand := RibbonSmallBtn{ text: "cand-01 ★" }
                        }
                    }
                    gl_h5 := RibbonGroupLbl{ text: "PVT & Presets" }
                }
            }

            // ══ TAB 2: EXPLORE (Sweep · Context · Memory · TCO · Views) ══
            pane_explore := View{
                visible: false
                width: Fill height: Fill flow: Right align: Align{y: 0.5} spacing: 0

                View{
                    width: Fit height: Fill flow: Down spacing: 1 padding: Inset{left: 4 right: 4}
                    View{
                        width: Fit height: 44 flow: Right align: Align{y: 0.5} spacing: 4
                        e_sweep := RibbonBigBtn{ draw_bg +: { primary_on: 1.0 } draw_text +: { primary_on: 1.0 } text: "▶\nSweep" }
                        View{
                            width: Fit height: 42 flow: Down spacing: 2
                            e_ax_x := RibbonSmallBtn{ text: "X: BOM ↻" }
                            e_ax_y := RibbonSmallBtn{ text: "Y: 5fps ↻" }
                        }
                    }
                    gl_e1 := RibbonGroupLbl{ text: "Pareto Sweep" }
                }
                sep_e1 := RibbonSep{}

                View{
                    width: Fit height: Fill flow: Down spacing: 1 padding: Inset{left: 4 right: 4}
                    View{
                        width: Fit height: 44 flow: Down spacing: 2
                        View{
                            width: Fit height: 20 flow: Right spacing: 2
                            e_c32 := RibbonSmallBtn{ text: "32K" }
                            e_c128 := RibbonSmallBtn{ text: "128K" }
                        }
                        e_mtp := RibbonSmallBtn{ text: "MTP: ON" }
                    }
                    gl_e2 := RibbonGroupLbl{ text: "Workload" }
                }
                sep_e2 := RibbonSep{}

                View{
                    width: Fit height: Fill flow: Down spacing: 1 padding: Inset{left: 4 right: 4}
                    View{
                        width: Fit height: 44 flow: Down spacing: 2
                        View{
                            width: Fit height: 20 flow: Right spacing: 2
                            e_m100 := RibbonSmallBtn{ text: "100% ROM" }
                            e_m80 := RibbonSmallBtn{ text: "80/20" }
                            e_m70 := RibbonSmallBtn{ text: "70/20/10" }
                        }
                        View{
                            width: Fit height: 20 flow: Right spacing: 2
                            e_s64 := RibbonSmallBtn{ text: "64M" }
                            e_s128 := RibbonSmallBtn{ text: "128M" }
                            e_s256 := RibbonSmallBtn{ text: "256M" }
                            e_s512 := RibbonSmallBtn{ text: "512M" }
                        }
                    }
                    gl_e3 := RibbonGroupLbl{ text: "Memory Split & SRAM" }
                }
                sep_e3 := RibbonSep{}

                View{
                    width: Fit height: Fill flow: Down spacing: 1 padding: Inset{left: 4 right: 4}
                    View{
                        width: Fit height: 44 flow: Down spacing: 2
                        View{
                            width: Fit height: 20 flow: Right spacing: 2
                            e_v1k := RibbonSmallBtn{ text: "1K" }
                            e_v10k := RibbonSmallBtn{ text: "10K" }
                            e_v50k := RibbonSmallBtn{ text: "50K" }
                            e_v100k := RibbonSmallBtn{ text: "100K" }
                        }
                        View{
                            width: Fit height: 20 flow: Right spacing: 2
                            e_bhv := RibbonSmallBtn{ text: "$2 HV" }
                            e_bmv := RibbonSmallBtn{ text: "$6 MV" }
                            e_blv := RibbonSmallBtn{ text: "$10 LV" }
                        }
                    }
                    gl_e4 := RibbonGroupLbl{ text: "Volume & Bonding" }
                }
                sep_e4 := RibbonSep{}

                View{
                    width: Fit height: Fill flow: Down spacing: 1 padding: Inset{left: 4 right: 4}
                    View{
                        width: Fit height: 44 flow: Right align: Align{y: 0.5} spacing: 4
                        e_open_pareto := RibbonBigBtn{ text: "◎\nPareto" }
                        View{
                            width: Fit height: 42 flow: Down spacing: 2
                            e_open_tree := RibbonSmallBtn{ text: "Tree ⌘I" }
                            e_open_cfg := RibbonSmallBtn{ text: "Prices ⚙" }
                        }
                    }
                    gl_e5 := RibbonGroupLbl{ text: "Explore Views" }
                }
            }

            // ══ TAB 3: PHYSICAL (Mode · 2D Tools · Die Z/Spread · Overlay/TSV · Co-Debug) ══
            pane_physical := View{
                visible: false
                width: Fill height: Fill flow: Right align: Align{y: 0.5} spacing: 0

                View{
                    width: Fit height: Fill flow: Down spacing: 1 padding: Inset{left: 4 right: 4}
                    View{
                        width: Fit height: 44 flow: Right align: Align{y: 0.5} spacing: 3
                        p_2d := RibbonBigBtn{ text: "2D\nPlan" }
                        p_25d := RibbonBigBtn{ text: "2.5D\nStack" }
                        p_3d := RibbonBigBtn{ text: "3D\nCut" }
                    }
                    gl_p1 := RibbonGroupLbl{ text: "View Mode" }
                }
                sep_p1 := RibbonSep{}

                View{
                    width: Fit height: Fill flow: Down spacing: 1 padding: Inset{left: 4 right: 4}
                    View{
                        width: Fit height: 44 flow: Down spacing: 2
                        View{
                            width: Fit height: 20 flow: Right spacing: 2
                            p_prb := RibbonSmallBtn{ text: "Prb" }
                            p_pan := RibbonSmallBtn{ text: "Pan" }
                            p_box := RibbonSmallBtn{ text: "Box" }
                            p_rul := RibbonSmallBtn{ text: "Rul" }
                            p_fit := RibbonSmallBtn{ text: "Fit" }
                        }
                        View{
                            width: Fit height: 20 flow: Right align: Align{y: 0.5} spacing: 2
                            p_zout := RibbonSmallBtn{ text: "−" }
                            p_zoom_lbl := Label{
                                width: 36 align: Align{x: 0.5 y: 0.5} max_lines: 1 text: "1.0×"
                                draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_MONO{font_size: 9.0} get_color: fn() { return mix(#x7DD3FC, #x0369A1, self.light_on) } }
                            }
                            p_zin := RibbonSmallBtn{ text: "+" }
                            p_hot := RibbonSmallBtn{ text: "Hotspot" }
                        }
                    }
                    gl_p2 := RibbonGroupLbl{ text: "2D CAD & Zoom" }
                }
                sep_p2 := RibbonSep{}

                View{
                    width: Fit height: Fill flow: Down spacing: 1 padding: Inset{left: 4 right: 4}
                    View{
                        width: Fit height: 44 flow: Down spacing: 2
                        View{
                            width: Fit height: 20 flow: Right spacing: 2
                            p_dz_b := RibbonSmallBtn{ text: "B" }
                            p_dz_0 := RibbonSmallBtn{ text: "D0" }
                            p_dz_1 := RibbonSmallBtn{ text: "D1" }
                            p_dz_2 := RibbonSmallBtn{ text: "D2" }
                            p_dz_3 := RibbonSmallBtn{ text: "D3" }
                            p_dz_4 := RibbonSmallBtn{ visible: false text: "D4" }
                            p_dz_5 := RibbonSmallBtn{ visible: false text: "D5" }
                        }
                        View{
                            width: Fit height: 20 flow: Right align: Align{y: 0.5} spacing: 2
                            p_zs_dec := RibbonSmallBtn{ text: "Z-" }
                            p_zs_lbl := Label{
                                width: 34 align: Align{x: 0.5 y: 0.5} max_lines: 1 text: "3.2×"
                                draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_MONO{font_size: 9.0} get_color: fn() { return mix(#x7DD3FC, #x0369A1, self.light_on) } }
                            }
                            p_zs_inc := RibbonSmallBtn{ text: "Z+" }
                        }
                    }
                    gl_p3 := RibbonGroupLbl{ text: "Die Tier & Z-Spread" }
                }
                sep_p3 := RibbonSep{}

                View{
                    width: Fit height: Fill flow: Down spacing: 1 padding: Inset{left: 4 right: 4}
                    View{
                        width: Fit height: 44 flow: Down spacing: 2
                        View{
                            width: Fit height: 20 flow: Right spacing: 2
                            p_ov_th := RibbonSmallBtn{ text: "Therm" }
                            p_ov_ir := RibbonSmallBtn{ text: "IR" }
                            p_ov_ber := RibbonSmallBtn{ text: "BER" }
                            p_ov_bow := RibbonSmallBtn{ text: "Bow" }
                        }
                        View{
                            width: Fit height: 20 flow: Right spacing: 2
                            p_tsv_c := RibbonSmallBtn{ text: "Cent" }
                            p_tsv_s := RibbonSmallBtn{ text: "Semi" }
                            p_tsv_d := RibbonSmallBtn{ text: "Dist16" }
                            p_uep := RibbonSmallBtn{ text: "UEP" }
                        }
                    }
                    gl_p4 := RibbonGroupLbl{ text: "Field Overlay & TSV" }
                }
                sep_p4 := RibbonSep{}

                View{
                    width: Fit height: Fill flow: Down spacing: 1 padding: Inset{left: 4 right: 4}
                    View{
                        width: Fit height: 44 flow: Right align: Align{y: 0.5} spacing: 4
                        p_2d_scope := RibbonBigBtn{ text: "〜\n2D+Scope" }
                        View{
                            width: Fit height: 42 flow: Down spacing: 2
                            p_tc := RibbonSmallBtn{ text: "TimeCursor" }
                            p_sc_full := RibbonSmallBtn{ text: "Scope Tab" }
                        }
                    }
                    gl_p5 := RibbonGroupLbl{ text: "Co-Debug" }
                }
            }

            // ══ TAB 4: VERIFY (Tier-1 · Stress/ECC · Plots · Signoff · Wave) ══
            pane_verify := View{
                visible: false
                width: Fill height: Fill flow: Right align: Align{y: 0.5} spacing: 0

                View{
                    width: Fit height: Fill flow: Down spacing: 1 padding: Inset{left: 4 right: 4}
                    View{
                        width: Fit height: 44 flow: Right align: Align{y: 0.5} spacing: 5
                        v_run_t1 := RibbonBigBtn{ draw_bg +: { primary_on: 1.0 } draw_text +: { primary_on: 1.0 } text: "▶\nTier-1" }
                        View{
                            width: Fit height: 42 flow: Down align: Align{y: 0.5} spacing: 1
                            v_t1_l1 := Label{
                                width: Fit height: 17 max_lines: 1 text: "CalculiX + ngspice"
                                draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_MONO{font_size: 8.5} get_color: fn() { return mix(#x96AFC9, #x334155, self.light_on) } }
                            }
                            v_t1_l2 := Label{
                                width: Fit height: 17 max_lines: 1 text: "Verilator BCH · Ready"
                                draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_MONO{font_size: 8.5} get_color: fn() { return mix(#x5BE393, #x15803D, self.light_on) } }
                            }
                        }
                    }
                    gl_v1 := RibbonGroupLbl{ text: "3-Engine Tier-1 Verify" }
                }
                sep_v1 := RibbonSep{}

                View{
                    width: Fit height: Fill flow: Down spacing: 1 padding: Inset{left: 4 right: 4}
                    View{
                        width: Fit height: 44 flow: Down spacing: 2
                        View{
                            width: Fit height: 20 flow: Right spacing: 2
                            v_tt := RibbonSmallBtn{ text: "TT 55°" }
                            v_ss := RibbonSmallBtn{ text: "SS 85°" }
                            v_ff := RibbonSmallBtn{ text: "FF 25°" }
                        }
                        View{
                            width: Fit height: 20 flow: Right spacing: 2
                            v_sec := RibbonSmallBtn{ text: "SEC" }
                            v_bch4 := RibbonSmallBtn{ text: "BCH-4" }
                            v_bch6 := RibbonSmallBtn{ text: "BCH-6" }
                        }
                    }
                    gl_v2 := RibbonGroupLbl{ text: "PVT Stress & ECC" }
                }
                sep_v2 := RibbonSep{}

                View{
                    width: Fit height: Fill flow: Down spacing: 1 padding: Inset{left: 4 right: 4}
                    View{
                        width: Fit height: 44 flow: Down spacing: 2
                        View{
                            width: Fit height: 20 flow: Right spacing: 2
                            v_tab_spice := RibbonSmallBtn{ text: "SPICE Bitline" }
                            v_tab_pdn := RibbonSmallBtn{ text: "PDN & Bow" }
                        }
                        View{
                            width: Fit height: 20 flow: Right spacing: 2
                            v_tab_ber := RibbonSmallBtn{ text: "BER & ECC" }
                            v_tab_scope := RibbonSmallBtn{ text: "Scope Sim" }
                        }
                    }
                    gl_v3 := RibbonGroupLbl{ text: "Deep-Dive Views" }
                }
                sep_v3 := RibbonSep{}

                View{
                    width: Fit height: Fill flow: Down spacing: 1 padding: Inset{left: 4 right: 4}
                    View{
                        width: Fit height: 44 flow: Right align: Align{y: 0.5} spacing: 4
                        v_export_t2 := RibbonBigBtn{ draw_bg +: { primary_on: 1.0 } draw_text +: { primary_on: 1.0 } text: "✦\nTier-2" }
                        View{
                            width: Fit height: 42 flow: Down spacing: 2
                            v_tab_signoff := RibbonSmallBtn{ text: "10 Decks Tab" }
                            v_solvers := RibbonSmallBtn{ text: "Solvers" }
                        }
                    }
                    gl_v4 := RibbonGroupLbl{ text: "Foundry Signoff" }
                }
                sep_v4 := RibbonSep{}

                View{
                    width: Fit height: Fill flow: Down spacing: 1 padding: Inset{left: 4 right: 4}
                    View{
                        width: Fit height: 44 flow: Down spacing: 2
                        v_open_vcd := RibbonSmallBtn{ text: "Open .vcd" }
                        v_4up := RibbonSmallBtn{ text: "4-Up Grid ⊞" }
                    }
                    gl_v5 := RibbonGroupLbl{ text: "Wave & Grid" }
                }
            }

            // ══ TAB 5: VIEW & AI (Layout · Panels · Prefs · Help) ══
            pane_view := View{
                visible: false
                width: Fill height: Fill flow: Right align: Align{y: 0.5} spacing: 0

                View{
                    width: Fit height: Fill flow: Down spacing: 1 padding: Inset{left: 4 right: 4}
                    View{
                        width: Fit height: 44 flow: Right align: Align{y: 0.5} spacing: 3
                        w_focus := RibbonBigBtn{ text: "▣\nFocus" }
                        w_2up := RibbonBigBtn{ text: "◫\n2-Up" }
                        w_4up := RibbonBigBtn{ text: "⊞\n4-Up" }
                        w_zen := RibbonBigBtn{ text: "⤢\nZen" }
                    }
                    gl_w1 := RibbonGroupLbl{ text: "Viewport Layout" }
                }
                sep_w1 := RibbonSep{}

                View{
                    width: Fit height: Fill flow: Down spacing: 1 padding: Inset{left: 4 right: 4}
                    View{
                        width: Fit height: 44 flow: Down spacing: 2
                        View{
                            width: Fit height: 20 flow: Right spacing: 2
                            w_tree := RibbonSmallBtn{ text: "Tree ⌘I" }
                            w_codex := RibbonSmallBtn{ text: "Codex ⌘J" }
                        }
                        View{
                            width: Fit height: 20 flow: Right spacing: 2
                            w_dock := RibbonSmallBtn{ text: "Dock ⌘B" }
                            w_proof := RibbonSmallBtn{ text: "8-Gate Strip" }
                        }
                    }
                    gl_w2 := RibbonGroupLbl{ text: "Tool Drawers" }
                }
                sep_w2 := RibbonSep{}

                View{
                    width: Fit height: Fill flow: Down spacing: 1 padding: Inset{left: 4 right: 4}
                    View{
                        width: Fit height: 44 flow: Down spacing: 2
                        View{
                            width: Fit height: 20 flow: Right spacing: 2
                            w_lang := RibbonSmallBtn{ text: "中 / EN" }
                            w_theme := RibbonSmallBtn{ text: "☀ / ☾" }
                        }
                        w_col_rb := RibbonSmallBtn{ text: "Collapse Ribbon ▴" }
                    }
                    gl_w3 := RibbonGroupLbl{ text: "Appearance" }
                }
                sep_w3 := RibbonSep{}

                View{
                    width: Fit height: Fill flow: Down spacing: 1 padding: Inset{left: 4 right: 4}
                    View{
                        width: Fit height: 44 flow: Down spacing: 2
                        View{
                            width: Fit height: 20 flow: Right spacing: 2
                            w_cmdk := RibbonSmallBtn{ text: "Cmd ⌘K" }
                            w_help := RibbonSmallBtn{ text: "Help ? F1" }
                        }
                        View{
                            width: Fit height: 20 flow: Right spacing: 2
                            w_setup := RibbonSmallBtn{ text: "Setup ⚙" }
                            w_reset := RibbonSmallBtn{ text: "Reset Layout" }
                        }
                    }
                    gl_w4 := RibbonGroupLbl{ text: "Command & Help" }
                }
            }
        }
    }
}

#[derive(Script, ScriptHook, Widget)]
pub struct RibbonBar {
    #[deref]
    view: View,
    #[rust]
    last_theme: Option<UiTheme>,
    #[rust]
    last_lang: Option<UiLang>,
}

impl RibbonBar {
    fn set_seg(&self, cx: &mut Cx, id: &[LiveId], active: bool) {
        let on: f64 = if active { 1.0 } else { 0.0 };
        let mut b = self.view.button(cx, id);
        script_apply_eval!(cx, b, { draw_bg +: { active_on: #(on) } draw_text +: { active_on: #(on) } });
    }

    fn apply_theme(&mut self, cx: &mut Cx, theme: UiTheme) {
        if self.last_theme == Some(theme) {
            return;
        }
        self.last_theme = Some(theme);
        let lt = theme.light_f();
        for id in [
            ids!(ribbon_top), ids!(ribbon_body),
            ids!(sep_h1), ids!(sep_h2), ids!(sep_h3), ids!(sep_h4),
            ids!(sep_e1), ids!(sep_e2), ids!(sep_e3), ids!(sep_e4),
            ids!(sep_p1), ids!(sep_p2), ids!(sep_p3), ids!(sep_p4),
            ids!(sep_v1), ids!(sep_v2), ids!(sep_v3), ids!(sep_v4),
            ids!(sep_w1), ids!(sep_w2), ids!(sep_w3),
        ] {
            set_view_light(cx, self.view.view(cx, id), lt);
        }
        for id in [
            ids!(gl_h1), ids!(gl_h2), ids!(gl_h3), ids!(gl_h4), ids!(gl_h5),
            ids!(gl_e1), ids!(gl_e2), ids!(gl_e3), ids!(gl_e4), ids!(gl_e5),
            ids!(gl_p1), ids!(gl_p2), ids!(gl_p3), ids!(gl_p4), ids!(gl_p5),
            ids!(gl_v1), ids!(gl_v2), ids!(gl_v3), ids!(gl_v4), ids!(gl_v5),
            ids!(gl_w1), ids!(gl_w2), ids!(gl_w3), ids!(gl_w4),
            ids!(p_zoom_lbl), ids!(p_zs_lbl), ids!(v_t1_l1), ids!(v_t1_l2),
        ] {
            set_label_light(cx, self.view.label(cx, id), lt);
        }
        let btns: [&[LiveId]; 130] = [
            ids!(btn_save), ids!(btn_undo), ids!(btn_redo), ids!(btn_proj_badge),
            ids!(rtab_home), ids!(rtab_explore), ids!(rtab_physical), ids!(rtab_verify), ids!(rtab_view),
            ids!(btn_tier_pill), ids!(btn_cmdk), ids!(btn_lang), ids!(btn_theme), ids!(btn_help), ids!(btn_collapse),
            // Home
            ids!(h_cfg), ids!(h_proj), ids!(h_prof), ids!(h_model),
            ids!(h_q1), ids!(h_q2), ids!(h_q3), ids!(h_q4), ids!(h_q5),
            ids!(h_2h), ids!(h_3h), ids!(h_4h), ids!(h_6h), ids!(h_8h),
            ids!(h_7a), ids!(h_14b), ids!(h_14b2), ids!(h_20d), ids!(h_28e),
            ids!(h_n7), ids!(h_n14), ids!(h_n20), ids!(h_n28),
            ids!(h_via_on), ids!(h_via_off),
            ids!(h_tt), ids!(h_ss), ids!(h_ff), ids!(h_v1), ids!(h_cand),
            // Explore
            ids!(e_sweep), ids!(e_ax_x), ids!(e_ax_y),
            ids!(e_c32), ids!(e_c128), ids!(e_mtp),
            ids!(e_m100), ids!(e_m80), ids!(e_m70),
            ids!(e_s64), ids!(e_s128), ids!(e_s256), ids!(e_s512),
            ids!(e_v1k), ids!(e_v10k), ids!(e_v50k), ids!(e_v100k),
            ids!(e_bhv), ids!(e_bmv), ids!(e_blv),
            ids!(e_open_pareto), ids!(e_open_tree), ids!(e_open_cfg),
            // Physical
            ids!(p_2d), ids!(p_25d), ids!(p_3d),
            ids!(p_prb), ids!(p_pan), ids!(p_box), ids!(p_rul), ids!(p_fit),
            ids!(p_zout), ids!(p_zin), ids!(p_hot),
            ids!(p_dz_b), ids!(p_dz_0), ids!(p_dz_1), ids!(p_dz_2), ids!(p_dz_3), ids!(p_dz_4), ids!(p_dz_5),
            ids!(p_zs_dec), ids!(p_zs_inc),
            ids!(p_ov_th), ids!(p_ov_ir), ids!(p_ov_ber), ids!(p_ov_bow),
            ids!(p_tsv_c), ids!(p_tsv_s), ids!(p_tsv_d), ids!(p_uep),
            ids!(p_2d_scope), ids!(p_tc), ids!(p_sc_full),
            // Verify
            ids!(v_run_t1), ids!(v_tt), ids!(v_ss), ids!(v_ff),
            ids!(v_sec), ids!(v_bch4), ids!(v_bch6),
            ids!(v_tab_spice), ids!(v_tab_pdn), ids!(v_tab_ber), ids!(v_tab_scope),
            ids!(v_export_t2), ids!(v_tab_signoff), ids!(v_solvers),
            ids!(v_open_vcd), ids!(v_4up),
            // View & AI
            ids!(w_focus), ids!(w_2up), ids!(w_4up), ids!(w_zen),
            ids!(w_tree), ids!(w_codex), ids!(w_dock), ids!(w_proof),
            ids!(w_lang), ids!(w_theme), ids!(w_col_rb),
            ids!(w_cmdk), ids!(w_help), ids!(w_setup), ids!(w_reset),
        ];
        for id in btns {
            set_btn_light(cx, self.view.button(cx, id), lt);
        }
    }

    fn apply_lang(&mut self, cx: &mut Cx, lang: UiLang) {
        if self.last_lang == Some(lang) {
            return;
        }
        self.last_lang = Some(lang);
        // Ribbon tabs
        self.view.button(cx, ids!(rtab_home)).set_text(cx, tr(lang, "Home", "主页"));
        self.view.button(cx, ids!(rtab_explore)).set_text(cx, tr(lang, "Explore", "探索"));
        self.view.button(cx, ids!(rtab_physical)).set_text(cx, tr(lang, "Physical", "物理"));
        self.view.button(cx, ids!(rtab_verify)).set_text(cx, tr(lang, "Verify", "验证"));
        self.view.button(cx, ids!(rtab_view)).set_text(cx, tr(lang, "View & AI", "视图与 AI"));

        // Home
        self.view.button(cx, ids!(h_cfg)).set_text(cx, tr(lang, "⚙\nConfig", "⚙\n配置"));
        self.view.button(cx, ids!(h_proj)).set_text(cx, tr(lang, "Projects ⌘O", "工程 ⌘O"));
        self.view.button(cx, ids!(h_prof)).set_text(cx, tr(lang, "Profiles", "方案快照"));
        self.view.button(cx, ids!(h_model)).set_text(cx, tr(lang, "◈\nModels", "◈\n模型库"));
        self.view.button(cx, ids!(h_via_on)).set_text(cx, tr(lang, "Via-Only 1×", "单通孔 1×"));
        self.view.button(cx, ids!(h_via_off)).set_text(cx, tr(lang, "Multi-M", "多层金属"));
        self.view.label(cx, ids!(gl_h1)).set_text(cx, tr(lang, "Project", "工程管理"));
        self.view.label(cx, ids!(gl_h2)).set_text(cx, tr(lang, "Model & Quant", "模型与量化"));
        self.view.label(cx, ids!(gl_h3)).set_text(cx, tr(lang, "3D Stack & BEOL", "3D 堆叠与后道"));
        self.view.label(cx, ids!(gl_h4)).set_text(cx, tr(lang, "Base & Mask", "底层与掩模"));
        self.view.label(cx, ids!(gl_h5)).set_text(cx, tr(lang, "PVT & Presets", "工艺角与预设"));

        // Explore
        self.view.button(cx, ids!(e_sweep)).set_text(cx, tr(lang, "▶\nSweep", "▶\n扫参"));
        self.view.button(cx, ids!(e_open_pareto)).set_text(cx, tr(lang, "◎\nPareto", "◎\n帕累托"));
        self.view.button(cx, ids!(e_open_tree)).set_text(cx, tr(lang, "Tree ⌘I", "参数树 ⌘I"));
        self.view.button(cx, ids!(e_open_cfg)).set_text(cx, tr(lang, "Prices ⚙", "价格表 ⚙"));
        self.view.label(cx, ids!(gl_e1)).set_text(cx, tr(lang, "Pareto Sweep", "帕累托扫参"));
        self.view.label(cx, ids!(gl_e2)).set_text(cx, tr(lang, "Workload", "负载上下文"));
        self.view.label(cx, ids!(gl_e3)).set_text(cx, tr(lang, "Memory Split & SRAM", "存储配比与 SRAM"));
        self.view.label(cx, ids!(gl_e4)).set_text(cx, tr(lang, "Volume & Bonding", "量产与键合"));
        self.view.label(cx, ids!(gl_e5)).set_text(cx, tr(lang, "Explore Views", "探索视图"));

        // Physical
        self.view.button(cx, ids!(p_2d)).set_text(cx, tr(lang, "2D\nPlan", "2D\n平面"));
        self.view.button(cx, ids!(p_25d)).set_text(cx, tr(lang, "2.5D\nStack", "2.5D\n爆炸"));
        self.view.button(cx, ids!(p_3d)).set_text(cx, tr(lang, "3D\nCut", "3D\n剖面"));
        self.view.button(cx, ids!(p_prb)).set_text(cx, tr(lang, "Prb", "探针"));
        self.view.button(cx, ids!(p_pan)).set_text(cx, tr(lang, "Pan", "平移"));
        self.view.button(cx, ids!(p_box)).set_text(cx, tr(lang, "Box", "框选"));
        self.view.button(cx, ids!(p_rul)).set_text(cx, tr(lang, "Rul", "标尺"));
        self.view.button(cx, ids!(p_fit)).set_text(cx, tr(lang, "Fit", "适配"));
        self.view.button(cx, ids!(p_hot)).set_text(cx, tr(lang, "Hotspot", "热点"));
        self.view.button(cx, ids!(p_ov_th)).set_text(cx, tr(lang, "Therm", "热场"));
        self.view.button(cx, ids!(p_ov_bow)).set_text(cx, tr(lang, "Bow", "翘曲"));
        self.view.button(cx, ids!(p_2d_scope)).set_text(cx, tr(lang, "〜\n2D+Scope", "〜\n2D+示波"));
        self.view.button(cx, ids!(p_tc)).set_text(cx, tr(lang, "TimeCursor", "时序游标"));
        self.view.button(cx, ids!(p_sc_full)).set_text(cx, tr(lang, "Scope Tab", "全屏示波"));
        self.view.label(cx, ids!(gl_p1)).set_text(cx, tr(lang, "View Mode", "视角模式"));
        self.view.label(cx, ids!(gl_p2)).set_text(cx, tr(lang, "2D CAD & Zoom", "2D 工具与缩放"));
        self.view.label(cx, ids!(gl_p3)).set_text(cx, tr(lang, "Die Tier & Z-Spread", "裸片层与间距"));
        self.view.label(cx, ids!(gl_p4)).set_text(cx, tr(lang, "Field Overlay & TSV", "物理场与 TSV"));
        self.view.label(cx, ids!(gl_p5)).set_text(cx, tr(lang, "Co-Debug", "波形联调"));

        // Verify
        self.view.button(cx, ids!(v_run_t1)).set_text(cx, tr(lang, "▶\nTier-1", "▶\n三引擎"));
        self.view.button(cx, ids!(v_tab_spice)).set_text(cx, tr(lang, "SPICE Bitline", "SPICE 位线"));
        self.view.button(cx, ids!(v_tab_pdn)).set_text(cx, tr(lang, "PDN & Bow", "供电与翘曲"));
        self.view.button(cx, ids!(v_tab_ber)).set_text(cx, tr(lang, "BER & ECC", "误码与 ECC"));
        self.view.button(cx, ids!(v_tab_scope)).set_text(cx, tr(lang, "Scope Sim", "运行示波"));
        self.view.button(cx, ids!(v_export_t2)).set_text(cx, tr(lang, "✦\nTier-2", "✦\n流片包"));
        self.view.button(cx, ids!(v_tab_signoff)).set_text(cx, tr(lang, "10 Decks Tab", "10 份交付包"));
        self.view.button(cx, ids!(v_solvers)).set_text(cx, tr(lang, "Solvers", "求解器状态"));
        self.view.button(cx, ids!(v_open_vcd)).set_text(cx, tr(lang, "Open .vcd", "打开 .vcd"));
        self.view.button(cx, ids!(v_4up)).set_text(cx, tr(lang, "4-Up Grid ⊞", "四格总览 ⊞"));
        self.view.label(cx, ids!(gl_v1)).set_text(cx, tr(lang, "3-Engine Tier-1 Verify", "原生三引擎校准"));
        self.view.label(cx, ids!(gl_v2)).set_text(cx, tr(lang, "PVT Stress & ECC", "压测角与纠错"));
        self.view.label(cx, ids!(gl_v3)).set_text(cx, tr(lang, "Deep-Dive Views", "深度仿真视图"));
        self.view.label(cx, ids!(gl_v4)).set_text(cx, tr(lang, "Foundry Signoff", "流片签核交付"));
        self.view.label(cx, ids!(gl_v5)).set_text(cx, tr(lang, "Wave & Grid", "波形与总览"));

        // View & AI
        self.view.button(cx, ids!(w_focus)).set_text(cx, tr(lang, "▣\nFocus", "▣\n聚焦"));
        self.view.button(cx, ids!(w_2up)).set_text(cx, tr(lang, "◫\n2-Up", "◫\n双屏"));
        self.view.button(cx, ids!(w_4up)).set_text(cx, tr(lang, "⊞\n4-Up", "⊞\n四格"));
        self.view.button(cx, ids!(w_zen)).set_text(cx, tr(lang, "⤢\nZen", "⤢\n禅模式"));
        self.view.button(cx, ids!(w_tree)).set_text(cx, tr(lang, "Tree ⌘I", "参数树 ⌘I"));
        self.view.button(cx, ids!(w_codex)).set_text(cx, tr(lang, "Codex ⌘J", "Codex ⌘J"));
        self.view.button(cx, ids!(w_dock)).set_text(cx, tr(lang, "Dock ⌘B", "抽屉 ⌘B"));
        self.view.button(cx, ids!(w_proof)).set_text(cx, tr(lang, "8-Gate Strip", "8 门限条"));
        self.view.button(cx, ids!(w_cmdk)).set_text(cx, tr(lang, "Cmd ⌘K", "命令 ⌘K"));
        self.view.button(cx, ids!(w_help)).set_text(cx, tr(lang, "Help ? F1", "辞典 ? F1"));
        self.view.button(cx, ids!(w_setup)).set_text(cx, tr(lang, "Setup ⚙", "配置 ⚙"));
        self.view.button(cx, ids!(w_reset)).set_text(cx, tr(lang, "Reset Layout", "重置布局"));
        self.view.label(cx, ids!(gl_w1)).set_text(cx, tr(lang, "Viewport Layout", "画布布局模式"));
        self.view.label(cx, ids!(gl_w2)).set_text(cx, tr(lang, "Tool Drawers", "工具侧栏"));
        self.view.label(cx, ids!(gl_w3)).set_text(cx, tr(lang, "Appearance", "外观与语言"));
        self.view.label(cx, ids!(gl_w4)).set_text(cx, tr(lang, "Command & Help", "命令与帮助"));
    }

    pub fn sync_state(&mut self, cx: &mut Cx, st: &StudioState) {
        let zen = st.viewport_layout == ViewportLayout::Zen;
        self.view.set_visible(cx, !zen);
        if zen {
            return;
        }
        let lang = st.layout.lang;
        self.apply_theme(cx, st.layout.theme);
        self.apply_lang(cx, lang);

        // Top Row QAT + Project Badge + Tier-1 Pill
        let save_txt = if st.dirty { tr(lang, "Save*", "保存*") } else { tr(lang, "Save", "保存") };
        self.view.button(cx, ids!(btn_save)).set_text(cx, save_txt);
        self.set_seg(cx, ids!(btn_save), st.dirty);
        self.set_seg(cx, ids!(btn_undo), st.can_undo);
        self.set_seg(cx, ids!(btn_redo), st.can_redo);
        self.view.button(cx, ids!(btn_proj_badge)).set_text(
            cx,
            &format!(
                "{}{} · {} · {} ▾",
                st.project_name,
                if st.dirty { "*" } else { "" },
                st.params.model.name,
                st.active_branch
            ),
        );
        let t_pill = if st.tier1_running {
            "◌ Tier-1...".into()
        } else if st.calibration.calibrated {
            format!("T0 {:.1}ms · T1✓", st.sol.total_solve_us as f64 / 1000.0)
        } else {
            format!("T0 {:.1}ms", st.sol.total_solve_us as f64 / 1000.0)
        };
        self.view.button(cx, ids!(btn_tier_pill)).set_text(cx, &t_pill);
        self.set_seg(cx, ids!(btn_tier_pill), st.tier1_running || st.calibration.calibrated);
        self.view.button(cx, ids!(btn_lang)).set_text(cx, lang.pill_text());
        self.set_seg(cx, ids!(btn_lang), lang.is_zh());
        self.view.button(cx, ids!(btn_theme)).set_text(cx, st.layout.theme.pill_text());
        self.set_seg(cx, ids!(btn_theme), st.layout.theme.is_light());
        self.set_seg(cx, ids!(btn_help), st.help_modal_open);
        self.view.button(cx, ids!(btn_collapse)).set_text(cx, if st.layout.ribbon_collapsed { "▾" } else { "▴" });
        self.view.button(cx, ids!(w_col_rb)).set_text(
            cx,
            if st.layout.ribbon_collapsed {
                tr(lang, "Expand Ribbon ▾", "展开功能区 ▾")
            } else {
                tr(lang, "Collapse Ribbon ▴", "收起功能区 ▴")
            },
        );

        // Ribbon Tabs & Collapsible Body
        let show_body = !st.layout.ribbon_collapsed;
        self.view.view(cx, ids!(ribbon_body)).set_visible(cx, show_body);
        for (id, rt) in [
            (ids!(rtab_home), RibbonTab::Home),
            (ids!(rtab_explore), RibbonTab::Explore),
            (ids!(rtab_physical), RibbonTab::Physical),
            (ids!(rtab_verify), RibbonTab::Verify),
            (ids!(rtab_view), RibbonTab::ViewAi),
        ] {
            self.set_seg(cx, id, show_body && st.ribbon_tab == rt);
        }
        if !show_body {
            return;
        }

        self.view.view(cx, ids!(pane_home)).set_visible(cx, st.ribbon_tab == RibbonTab::Home);
        self.view.view(cx, ids!(pane_explore)).set_visible(cx, st.ribbon_tab == RibbonTab::Explore);
        self.view.view(cx, ids!(pane_physical)).set_visible(cx, st.ribbon_tab == RibbonTab::Physical);
        self.view.view(cx, ids!(pane_verify)).set_visible(cx, st.ribbon_tab == RibbonTab::Verify);
        self.view.view(cx, ids!(pane_view)).set_visible(cx, st.ribbon_tab == RibbonTab::ViewAi);

        let p = &st.params;
        match st.ribbon_tab {
            RibbonTab::Home => {
                self.set_seg(cx, ids!(h_q1), p.quant == QuantProfile::Q1PureW4);
                self.set_seg(cx, ids!(h_q2), p.quant == QuantProfile::Q2Qat45);
                self.set_seg(cx, ids!(h_q3), p.quant == QuantProfile::Q3Qat50);
                self.set_seg(cx, ids!(h_q4), p.quant == QuantProfile::Q4W8);
                self.set_seg(cx, ids!(h_q5), p.quant == QuantProfile::Q5W8Slim);
                let h = p.effective_stack_layers();
                self.set_seg(cx, ids!(h_2h), h == 2);
                self.set_seg(cx, ids!(h_3h), h == 3);
                self.set_seg(cx, ids!(h_4h), h == 4);
                self.set_seg(cx, ids!(h_6h), h == 6);
                self.set_seg(cx, ids!(h_8h), h == 8);
                self.set_seg(cx, ids!(h_7a), p.beol == BeolProfile::B7A);
                self.set_seg(cx, ids!(h_14b), p.beol == BeolProfile::B14Custom);
                self.set_seg(cx, ids!(h_14b2), p.beol == BeolProfile::B14B2);
                self.set_seg(cx, ids!(h_20d), p.beol == BeolProfile::B20D);
                self.set_seg(cx, ids!(h_28e), p.beol == BeolProfile::B28E);
                self.set_seg(cx, ids!(h_n7), p.logic_node == LogicNode::N7);
                self.set_seg(cx, ids!(h_n14), p.logic_node == LogicNode::N14);
                self.set_seg(cx, ids!(h_n20), p.logic_node == LogicNode::N20);
                self.set_seg(cx, ids!(h_n28), p.logic_node == LogicNode::N28);
                self.set_seg(cx, ids!(h_via_on), p.via_only_rom);
                self.set_seg(cx, ids!(h_via_off), !p.via_only_rom);
                self.set_seg(cx, ids!(h_tt), p.corner == PvtCorner::Tt55);
                self.set_seg(cx, ids!(h_ss), p.corner == PvtCorner::Ss85);
                self.set_seg(cx, ids!(h_ff), p.corner == PvtCorner::Ff25);
                self.set_seg(cx, ids!(h_v1), st.active_branch == "v1-6h");
                self.set_seg(cx, ids!(h_cand), st.active_branch == "cand-01");
            }
            RibbonTab::Explore => {
                self.view.button(cx, ids!(e_ax_x)).set_text(cx, &format!("X: {} ↻", crate::i18n::pareto_axis_short(lang, st.sweep_config.x_axis)));
                self.view.button(cx, ids!(e_ax_y)).set_text(cx, &format!("Y: {} ↻", crate::i18n::pareto_axis_short(lang, st.sweep_config.y_axis)));
                self.set_seg(cx, ids!(e_c32), p.context == ContextLen::Ctx32K);
                self.set_seg(cx, ids!(e_c128), p.context == ContextLen::Ctx128K);
                self.view.button(cx, ids!(e_mtp)).set_text(cx, if p.mtp_enabled { tr(lang, "MTP: ON", "MTP: 开") } else { tr(lang, "MTP: OFF", "MTP: 关") });
                self.set_seg(cx, ids!(e_mtp), p.mtp_enabled);
                let (fr, fd, _) = p.memory.normalized_weight_fractions();
                self.set_seg(cx, ids!(e_m100), fr > 0.95);
                self.set_seg(cx, ids!(e_m80), (fr - 0.80).abs() < 0.05 && (fd - 0.20).abs() < 0.05);
                self.set_seg(cx, ids!(e_m70), (fr - 0.70).abs() < 0.05);
                self.set_seg(cx, ids!(e_s64), p.memory.sram_mb == 64);
                self.set_seg(cx, ids!(e_s128), p.memory.sram_mb == 128);
                self.set_seg(cx, ids!(e_s256), p.memory.sram_mb == 256);
                self.set_seg(cx, ids!(e_s512), p.memory.sram_mb == 512);
                let vol = p.effective_volume_units() as u32;
                self.set_seg(cx, ids!(e_v1k), vol == 1_000);
                self.set_seg(cx, ids!(e_v10k), vol == 10_000);
                self.set_seg(cx, ids!(e_v50k), vol == 50_000);
                self.set_seg(cx, ids!(e_v100k), vol == 100_000);
                self.set_seg(cx, ids!(e_bhv), p.bonding == BondingTier::HighVol2);
                self.set_seg(cx, ids!(e_bmv), p.bonding == BondingTier::MidVol6);
                self.set_seg(cx, ids!(e_blv), p.bonding == BondingTier::LowVol10);
                self.set_seg(cx, ids!(e_open_pareto), st.doc_tab == DocTab::ParetoDse);
                self.set_seg(cx, ids!(e_open_tree), st.inspector_open);
            }
            RibbonTab::Physical => {
                self.set_seg(cx, ids!(p_2d), st.view_mode == ViewMode::Floorplan2D);
                self.set_seg(cx, ids!(p_25d), st.view_mode == ViewMode::Exploded25D);
                self.set_seg(cx, ids!(p_3d), st.view_mode == ViewMode::Cutaway3D);
                self.set_seg(cx, ids!(p_prb), st.cad_tool == CadTool::Probe);
                self.set_seg(cx, ids!(p_pan), st.cad_tool == CadTool::Pan);
                self.set_seg(cx, ids!(p_box), st.cad_tool == CadTool::BoxZoom);
                self.set_seg(cx, ids!(p_rul), st.cad_tool == CadTool::MeasureRuler);
                self.view.label(cx, ids!(p_zoom_lbl)).set_text(cx, &format!("{:.1}×", st.zoom));
                self.view.label(cx, ids!(p_zs_lbl)).set_text(cx, &format!("{:.1}×", st.z_spread));
                let h = p.effective_stack_layers();
                self.view.button(cx, ids!(p_dz_1)).set_visible(cx, h >= 2);
                self.view.button(cx, ids!(p_dz_2)).set_visible(cx, h >= 3);
                self.view.button(cx, ids!(p_dz_3)).set_visible(cx, h >= 4);
                self.view.button(cx, ids!(p_dz_4)).set_visible(cx, h >= 5);
                self.view.button(cx, ids!(p_dz_5)).set_visible(cx, h >= 6);
                self.set_seg(cx, ids!(p_dz_b), st.die_z == 0);
                self.set_seg(cx, ids!(p_dz_0), st.die_z == 1);
                self.set_seg(cx, ids!(p_dz_1), st.die_z == 2);
                self.set_seg(cx, ids!(p_dz_2), st.die_z == 3);
                self.set_seg(cx, ids!(p_dz_3), st.die_z == 4);
                self.set_seg(cx, ids!(p_dz_4), st.die_z == 5);
                self.set_seg(cx, ids!(p_dz_5), st.die_z >= 6);
                self.set_seg(cx, ids!(p_ov_th), st.overlay == FieldOverlay::Thermal);
                self.set_seg(cx, ids!(p_ov_ir), st.overlay == FieldOverlay::IrDrop);
                self.set_seg(cx, ids!(p_ov_ber), st.overlay == FieldOverlay::BerUep);
                self.set_seg(cx, ids!(p_ov_bow), st.overlay == FieldOverlay::Warpage);
                self.set_seg(cx, ids!(p_tsv_c), p.tsv == TsvTopology::Central);
                self.set_seg(cx, ids!(p_tsv_s), p.tsv == TsvTopology::SemiDist);
                self.set_seg(cx, ids!(p_tsv_d), p.tsv == TsvTopology::Dist16);
                self.set_seg(cx, ids!(p_uep), p.uep == UepPlacement::CoolSramPerimeter);
                self.set_seg(cx, ids!(p_2d_scope), st.viewport_layout == ViewportLayout::Split2Up && st.secondary_doc_tab == DocTab::MixedScope);
            }
            RibbonTab::Verify => {
                if let Some(rep) = &st.last_tier1 {
                    self.view.label(cx, ids!(v_t1_l1)).set_text(
                        cx,
                        &format!("CCX {:.1}µm · BSIM4 {}MC", rep.fea_bow_um, rep.spice_mc_runs),
                    );
                    self.view.label(cx, ids!(v_t1_l2)).set_text(
                        cx,
                        &format!("BCH ✓ · {}ms ({})", rep.total_ms, p.corner.code()),
                    );
                } else {
                    self.view.label(cx, ids!(v_t1_l1)).set_text(cx, "CalculiX + ngspice-47");
                    self.view.label(cx, ids!(v_t1_l2)).set_text(cx, tr(lang, "Verilator BCH · Ready", "Verilator BCH · 就绪"));
                }
                self.set_seg(cx, ids!(v_tt), p.corner == PvtCorner::Tt55);
                self.set_seg(cx, ids!(v_ss), p.corner == PvtCorner::Ss85);
                self.set_seg(cx, ids!(v_ff), p.corner == PvtCorner::Ff25);
                self.set_seg(cx, ids!(v_sec), p.ecc == EccScheme::SecdedG32);
                self.set_seg(cx, ids!(v_bch4), p.ecc == EccScheme::Bch512T4);
                self.set_seg(cx, ids!(v_bch6), p.ecc == EccScheme::Bch512T6);
                self.set_seg(cx, ids!(v_tab_spice), st.doc_tab == DocTab::SpiceBitline);
                self.set_seg(cx, ids!(v_tab_pdn), st.doc_tab == DocTab::PdnWarpage);
                self.set_seg(cx, ids!(v_tab_ber), st.doc_tab == DocTab::BerEcc);
                self.set_seg(cx, ids!(v_tab_signoff), st.doc_tab == DocTab::SignoffPack);
                self.set_seg(cx, ids!(v_4up), st.viewport_layout == ViewportLayout::Overview4Up);
            }
            RibbonTab::ViewAi => {
                self.set_seg(cx, ids!(w_focus), st.viewport_layout == ViewportLayout::Focus1Up);
                self.set_seg(cx, ids!(w_2up), st.viewport_layout == ViewportLayout::Split2Up);
                self.set_seg(cx, ids!(w_4up), st.viewport_layout == ViewportLayout::Overview4Up);
                self.set_seg(cx, ids!(w_zen), st.viewport_layout == ViewportLayout::Zen);
                self.set_seg(cx, ids!(w_tree), st.inspector_open);
                self.set_seg(cx, ids!(w_codex), st.agent_open);
                self.set_seg(cx, ids!(w_dock), st.drawer_open);
                self.set_seg(cx, ids!(w_proof), st.layout.proof_strip_visible);
                self.set_seg(cx, ids!(w_lang), lang.is_zh());
                self.set_seg(cx, ids!(w_theme), st.layout.theme.is_light());
            }
        }
    }

    pub fn collect_rects(&self, cx: &Cx, out: &mut BTreeMap<String, crate::ux_probe::ControlSnapshot>) {
        let items: [(&str, &[LiveId]); 40] = [
            ("ribbon_top", ids!(ribbon_top)),
            ("ribbon_body", ids!(ribbon_body)),
            ("btn_save", ids!(btn_save)),
            ("btn_undo", ids!(btn_undo)),
            ("btn_redo", ids!(btn_redo)),
            ("btn_proj_badge", ids!(btn_proj_badge)),
            ("rtab_home", ids!(rtab_home)),
            ("rtab_explore", ids!(rtab_explore)),
            ("rtab_physical", ids!(rtab_physical)),
            ("rtab_verify", ids!(rtab_verify)),
            ("rtab_view", ids!(rtab_view)),
            ("btn_tier_pill", ids!(btn_tier_pill)),
            ("btn_cmdk", ids!(btn_cmdk)),
            ("btn_lang", ids!(btn_lang)),
            ("btn_theme", ids!(btn_theme)),
            ("btn_help", ids!(btn_help)),
            ("btn_ribbon_collapse", ids!(btn_collapse)),
            // Active-tab sentinel right-most buttons for automated 1280x800 zero-clipping proof!
            ("rb_h_cand", ids!(h_cand)),
            ("rb_h_6h", ids!(h_6h)),
            ("rb_h_ss", ids!(h_ss)),
            ("rb_h_tt", ids!(h_tt)),
            ("rb_e_cfg", ids!(e_open_cfg)),
            ("rb_e_sweep", ids!(e_sweep)),
            ("rb_p_2d", ids!(p_2d)),
            ("rb_p_25d", ids!(p_25d)),
            ("rb_p_3d", ids!(p_3d)),
            ("rb_p_2d_scope", ids!(p_2d_scope)),
            ("rb_p_sc_full", ids!(p_sc_full)),
            ("rb_v_run_t1", ids!(v_run_t1)),
            ("rb_v_export_t2", ids!(v_export_t2)),
            ("rb_v_4up", ids!(v_4up)),
            ("rb_w_focus", ids!(w_focus)),
            ("rb_w_2up", ids!(w_2up)),
            ("rb_w_4up", ids!(w_4up)),
            ("rb_w_zen", ids!(w_zen)),
            ("rb_w_tree", ids!(w_tree)),
            ("rb_w_codex", ids!(w_codex)),
            ("rb_w_dock", ids!(w_dock)),
            ("rb_w_reset", ids!(w_reset)),
            ("rb_w_setup", ids!(w_setup)),
        ];
        for (k, id) in items {
            let w = self.view.widget(cx, id);
            let r = w.area().rect(cx);
            out.insert(
                k.to_string(),
                crate::ux_probe::ControlSnapshot {
                    rect: crate::ux_probe::rect_arr(r),
                    visible: self.view.visible() && w.visible() && r.size.x > 1.0 && r.size.y > 1.0,
                },
            );
        }
    }
}

impl Widget for RibbonBar {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if !self.view.visible() {
            return;
        }
        let actions = cx.capture_actions(|cx| self.view.handle_event(cx, event, scope));
        let uid = self.widget_uid();
        let emit = |cx: &mut Cx, act: RibbonAction| cx.widget_action(uid, act);

        // Top row & Ribbon tabs
        if self.view.button(cx, ids!(btn_save)).clicked(&actions) { emit(cx, RibbonAction::SaveProject); return; }
        if self.view.button(cx, ids!(btn_undo)).clicked(&actions) { emit(cx, RibbonAction::Undo); return; }
        if self.view.button(cx, ids!(btn_redo)).clicked(&actions) { emit(cx, RibbonAction::Redo); return; }
        if self.view.button(cx, ids!(btn_proj_badge)).clicked(&actions) { emit(cx, RibbonAction::OpenProjects); return; }
        if self.view.button(cx, ids!(rtab_home)).clicked(&actions) { emit(cx, RibbonAction::SelectRibbonTab(RibbonTab::Home)); return; }
        if self.view.button(cx, ids!(rtab_explore)).clicked(&actions) { emit(cx, RibbonAction::SelectRibbonTab(RibbonTab::Explore)); return; }
        if self.view.button(cx, ids!(rtab_physical)).clicked(&actions) { emit(cx, RibbonAction::SelectRibbonTab(RibbonTab::Physical)); return; }
        if self.view.button(cx, ids!(rtab_verify)).clicked(&actions) { emit(cx, RibbonAction::SelectRibbonTab(RibbonTab::Verify)); return; }
        if self.view.button(cx, ids!(rtab_view)).clicked(&actions) { emit(cx, RibbonAction::SelectRibbonTab(RibbonTab::ViewAi)); return; }
        if self.view.button(cx, ids!(btn_tier_pill)).clicked(&actions) { emit(cx, RibbonAction::SelectRibbonTab(RibbonTab::Verify)); return; }
        if self.view.button(cx, ids!(btn_cmdk)).clicked(&actions) { emit(cx, RibbonAction::OpenCmdK); return; }
        if self.view.button(cx, ids!(btn_lang)).clicked(&actions) { emit(cx, RibbonAction::ToggleLang); return; }
        if self.view.button(cx, ids!(btn_theme)).clicked(&actions) { emit(cx, RibbonAction::ToggleTheme); return; }
        if self.view.button(cx, ids!(btn_help)).clicked(&actions) { emit(cx, RibbonAction::OpenHelp); return; }
        if self.view.button(cx, ids!(btn_collapse)).clicked(&actions) { emit(cx, RibbonAction::ToggleCollapse); return; }

        // Home
        if self.view.button(cx, ids!(h_cfg)).clicked(&actions) { emit(cx, RibbonAction::OpenConfig); return; }
        if self.view.button(cx, ids!(h_proj)).clicked(&actions) { emit(cx, RibbonAction::OpenProjects); return; }
        if self.view.button(cx, ids!(h_prof)).clicked(&actions) { emit(cx, RibbonAction::OpenProfiles); return; }
        if self.view.button(cx, ids!(h_model)).clicked(&actions) { emit(cx, RibbonAction::OpenModels); return; }
        for (id, q) in [
            (ids!(h_q1), QuantProfile::Q1PureW4), (ids!(h_q2), QuantProfile::Q2Qat45),
            (ids!(h_q3), QuantProfile::Q3Qat50), (ids!(h_q4), QuantProfile::Q4W8), (ids!(h_q5), QuantProfile::Q5W8Slim),
        ] {
            if self.view.button(cx, id).clicked(&actions) { emit(cx, RibbonAction::SetQuant(q)); return; }
        }
        for (id, s) in [
            (ids!(h_2h), 2usize), (ids!(h_3h), 3),
            (ids!(h_4h), 4), (ids!(h_6h), 6), (ids!(h_8h), 8),
        ] {
            if self.view.button(cx, id).clicked(&actions) { emit(cx, RibbonAction::SetStackLayers(s)); return; }
        }
        for (id, b) in [
            (ids!(h_7a), BeolProfile::B7A), (ids!(h_14b), BeolProfile::B14Custom),
            (ids!(h_14b2), BeolProfile::B14B2), (ids!(h_20d), BeolProfile::B20D), (ids!(h_28e), BeolProfile::B28E),
        ] {
            if self.view.button(cx, id).clicked(&actions) { emit(cx, RibbonAction::SetBeol(b)); return; }
        }
        for (id, n) in [
            (ids!(h_n7), LogicNode::N7), (ids!(h_n14), LogicNode::N14),
            (ids!(h_n20), LogicNode::N20), (ids!(h_n28), LogicNode::N28),
        ] {
            if self.view.button(cx, id).clicked(&actions) { emit(cx, RibbonAction::SetLogicNode(n)); return; }
        }
        if self.view.button(cx, ids!(h_via_on)).clicked(&actions) { emit(cx, RibbonAction::SetViaOnly(true)); return; }
        if self.view.button(cx, ids!(h_via_off)).clicked(&actions) { emit(cx, RibbonAction::SetViaOnly(false)); return; }
        if self.view.button(cx, ids!(h_tt)).clicked(&actions) { emit(cx, RibbonAction::SetCorner(PvtCorner::Tt55)); return; }
        if self.view.button(cx, ids!(h_ss)).clicked(&actions) { emit(cx, RibbonAction::SetCorner(PvtCorner::Ss85)); return; }
        if self.view.button(cx, ids!(h_ff)).clicked(&actions) { emit(cx, RibbonAction::SetCorner(PvtCorner::Ff25)); return; }
        if self.view.button(cx, ids!(h_v1)).clicked(&actions) { emit(cx, RibbonAction::LoadBaselineV1); return; }
        if self.view.button(cx, ids!(h_cand)).clicked(&actions) { emit(cx, RibbonAction::LoadRecommendedCand01); return; }

        // Explore
        if self.view.button(cx, ids!(e_sweep)).clicked(&actions) { emit(cx, RibbonAction::RunParetoSweep); return; }
        if self.view.button(cx, ids!(e_ax_x)).clicked(&actions) { emit(cx, RibbonAction::CycleSweepX); return; }
        if self.view.button(cx, ids!(e_ax_y)).clicked(&actions) { emit(cx, RibbonAction::CycleSweepY); return; }
        if self.view.button(cx, ids!(e_c32)).clicked(&actions) { emit(cx, RibbonAction::SetContext(ContextLen::Ctx32K)); return; }
        if self.view.button(cx, ids!(e_c128)).clicked(&actions) { emit(cx, RibbonAction::SetContext(ContextLen::Ctx128K)); return; }
        if self.view.button(cx, ids!(e_mtp)).clicked(&actions) { emit(cx, RibbonAction::ToggleMtp); return; }
        if self.view.button(cx, ids!(e_m100)).clicked(&actions) { emit(cx, RibbonAction::ApplyMemoryPreset { rom_pct: 100.0, sdram_pct: 0.0, ssd_pct: 0.0 }); return; }
        if self.view.button(cx, ids!(e_m80)).clicked(&actions) { emit(cx, RibbonAction::ApplyMemoryPreset { rom_pct: 80.0, sdram_pct: 20.0, ssd_pct: 0.0 }); return; }
        if self.view.button(cx, ids!(e_m70)).clicked(&actions) { emit(cx, RibbonAction::ApplyMemoryPreset { rom_pct: 70.0, sdram_pct: 20.0, ssd_pct: 10.0 }); return; }
        for (id, mb) in [(ids!(e_s64), 64u32), (ids!(e_s128), 128), (ids!(e_s256), 256), (ids!(e_s512), 512)] {
            if self.view.button(cx, id).clicked(&actions) { emit(cx, RibbonAction::SetSramMb(mb)); return; }
        }
        for (id, vol) in [(ids!(e_v1k), 1_000u32), (ids!(e_v10k), 10_000), (ids!(e_v50k), 50_000), (ids!(e_v100k), 100_000)] {
            if self.view.button(cx, id).clicked(&actions) { emit(cx, RibbonAction::SetVolume(vol)); return; }
        }
        if self.view.button(cx, ids!(e_bhv)).clicked(&actions) { emit(cx, RibbonAction::SetBonding(BondingTier::HighVol2)); return; }
        if self.view.button(cx, ids!(e_bmv)).clicked(&actions) { emit(cx, RibbonAction::SetBonding(BondingTier::MidVol6)); return; }
        if self.view.button(cx, ids!(e_blv)).clicked(&actions) { emit(cx, RibbonAction::SetBonding(BondingTier::LowVol10)); return; }
        if self.view.button(cx, ids!(e_open_pareto)).clicked(&actions) { emit(cx, RibbonAction::OpenDocTab(DocTab::ParetoDse)); return; }
        if self.view.button(cx, ids!(e_open_tree)).clicked(&actions) { emit(cx, RibbonAction::ToggleLeftInspector); return; }
        if self.view.button(cx, ids!(e_open_cfg)).clicked(&actions) { emit(cx, RibbonAction::OpenConfig); return; }

        // Physical
        if self.view.button(cx, ids!(p_2d)).clicked(&actions) { emit(cx, RibbonAction::SetViewMode(ViewMode::Floorplan2D)); return; }
        if self.view.button(cx, ids!(p_25d)).clicked(&actions) { emit(cx, RibbonAction::SetViewMode(ViewMode::Exploded25D)); return; }
        if self.view.button(cx, ids!(p_3d)).clicked(&actions) { emit(cx, RibbonAction::SetViewMode(ViewMode::Cutaway3D)); return; }
        if self.view.button(cx, ids!(p_prb)).clicked(&actions) { emit(cx, RibbonAction::SetCadTool(CadTool::Probe)); return; }
        if self.view.button(cx, ids!(p_pan)).clicked(&actions) { emit(cx, RibbonAction::SetCadTool(CadTool::Pan)); return; }
        if self.view.button(cx, ids!(p_box)).clicked(&actions) { emit(cx, RibbonAction::SetCadTool(CadTool::BoxZoom)); return; }
        if self.view.button(cx, ids!(p_rul)).clicked(&actions) { emit(cx, RibbonAction::SetCadTool(CadTool::MeasureRuler)); return; }
        if self.view.button(cx, ids!(p_fit)).clicked(&actions) { emit(cx, RibbonAction::Fit2DView); return; }
        if self.view.button(cx, ids!(p_zout)).clicked(&actions) { emit(cx, RibbonAction::ZoomOut); return; }
        if self.view.button(cx, ids!(p_zin)).clicked(&actions) { emit(cx, RibbonAction::ZoomIn); return; }
        if self.view.button(cx, ids!(p_hot)).clicked(&actions) { emit(cx, RibbonAction::FocusHotspot); return; }
        for (id, z) in [
            (ids!(p_dz_b), 0usize), (ids!(p_dz_0), 1), (ids!(p_dz_1), 2),
            (ids!(p_dz_2), 3), (ids!(p_dz_3), 4), (ids!(p_dz_4), 5), (ids!(p_dz_5), 6),
        ] {
            if self.view.button(cx, id).clicked(&actions) { emit(cx, RibbonAction::SetDieZ(z)); return; }
        }
        if self.view.button(cx, ids!(p_zs_dec)).clicked(&actions) { emit(cx, RibbonAction::ZSpreadDec); return; }
        if self.view.button(cx, ids!(p_zs_inc)).clicked(&actions) { emit(cx, RibbonAction::ZSpreadInc); return; }
        if self.view.button(cx, ids!(p_ov_th)).clicked(&actions) { emit(cx, RibbonAction::SetOverlay(FieldOverlay::Thermal)); return; }
        if self.view.button(cx, ids!(p_ov_ir)).clicked(&actions) { emit(cx, RibbonAction::SetOverlay(FieldOverlay::IrDrop)); return; }
        if self.view.button(cx, ids!(p_ov_ber)).clicked(&actions) { emit(cx, RibbonAction::SetOverlay(FieldOverlay::BerUep)); return; }
        if self.view.button(cx, ids!(p_ov_bow)).clicked(&actions) { emit(cx, RibbonAction::SetOverlay(FieldOverlay::Warpage)); return; }
        if self.view.button(cx, ids!(p_tsv_c)).clicked(&actions) { emit(cx, RibbonAction::SetTsv(TsvTopology::Central)); return; }
        if self.view.button(cx, ids!(p_tsv_s)).clicked(&actions) { emit(cx, RibbonAction::SetTsv(TsvTopology::SemiDist)); return; }
        if self.view.button(cx, ids!(p_tsv_d)).clicked(&actions) { emit(cx, RibbonAction::SetTsv(TsvTopology::Dist16)); return; }
        if self.view.button(cx, ids!(p_uep)).clicked(&actions) { emit(cx, RibbonAction::ToggleUep); return; }
        if self.view.button(cx, ids!(p_2d_scope)).clicked(&actions) { emit(cx, RibbonAction::Open2UpScopeCoDebug); return; }
        if self.view.button(cx, ids!(p_tc)).clicked(&actions) { emit(cx, RibbonAction::OpenBottomDrawerTab(DrawerTab::TimeCursor40L)); return; }
        if self.view.button(cx, ids!(p_sc_full)).clicked(&actions) { emit(cx, RibbonAction::OpenDocTab(DocTab::MixedScope)); return; }

        // Verify
        if self.view.button(cx, ids!(v_run_t1)).clicked(&actions) { emit(cx, RibbonAction::RunTier1Verify); return; }
        if self.view.button(cx, ids!(v_tt)).clicked(&actions) { emit(cx, RibbonAction::SetCorner(PvtCorner::Tt55)); return; }
        if self.view.button(cx, ids!(v_ss)).clicked(&actions) { emit(cx, RibbonAction::SetCorner(PvtCorner::Ss85)); return; }
        if self.view.button(cx, ids!(v_ff)).clicked(&actions) { emit(cx, RibbonAction::SetCorner(PvtCorner::Ff25)); return; }
        if self.view.button(cx, ids!(v_sec)).clicked(&actions) { emit(cx, RibbonAction::SetEcc(EccScheme::SecdedG32)); return; }
        if self.view.button(cx, ids!(v_bch4)).clicked(&actions) { emit(cx, RibbonAction::SetEcc(EccScheme::Bch512T4)); return; }
        if self.view.button(cx, ids!(v_bch6)).clicked(&actions) { emit(cx, RibbonAction::SetEcc(EccScheme::Bch512T6)); return; }
        if self.view.button(cx, ids!(v_tab_spice)).clicked(&actions) { emit(cx, RibbonAction::OpenDocTab(DocTab::SpiceBitline)); return; }
        if self.view.button(cx, ids!(v_tab_pdn)).clicked(&actions) { emit(cx, RibbonAction::OpenDocTab(DocTab::PdnWarpage)); return; }
        if self.view.button(cx, ids!(v_tab_ber)).clicked(&actions) { emit(cx, RibbonAction::OpenDocTab(DocTab::BerEcc)); return; }
        if self.view.button(cx, ids!(v_tab_scope)).clicked(&actions) { emit(cx, RibbonAction::RunScopeSim); return; }
        if self.view.button(cx, ids!(v_export_t2)).clicked(&actions) { emit(cx, RibbonAction::ExportTier2Pack); return; }
        if self.view.button(cx, ids!(v_tab_signoff)).clicked(&actions) { emit(cx, RibbonAction::OpenDocTab(DocTab::SignoffPack)); return; }
        if self.view.button(cx, ids!(v_solvers)).clicked(&actions) { emit(cx, RibbonAction::OpenBottomDrawerTab(DrawerTab::SolversTier012)); return; }
        if self.view.button(cx, ids!(v_open_vcd)).clicked(&actions) { emit(cx, RibbonAction::OpenVcdDialog); return; }
        if self.view.button(cx, ids!(v_4up)).clicked(&actions) { emit(cx, RibbonAction::SetViewportLayout(ViewportLayout::Overview4Up)); return; }

        // View & AI
        if self.view.button(cx, ids!(w_focus)).clicked(&actions) { emit(cx, RibbonAction::SetViewportLayout(ViewportLayout::Focus1Up)); return; }
        if self.view.button(cx, ids!(w_2up)).clicked(&actions) { emit(cx, RibbonAction::SetViewportLayout(ViewportLayout::Split2Up)); return; }
        if self.view.button(cx, ids!(w_4up)).clicked(&actions) { emit(cx, RibbonAction::SetViewportLayout(ViewportLayout::Overview4Up)); return; }
        if self.view.button(cx, ids!(w_zen)).clicked(&actions) { emit(cx, RibbonAction::SetViewportLayout(ViewportLayout::Zen)); return; }
        if self.view.button(cx, ids!(w_tree)).clicked(&actions) { emit(cx, RibbonAction::ToggleLeftInspector); return; }
        if self.view.button(cx, ids!(w_codex)).clicked(&actions) { emit(cx, RibbonAction::ToggleCodexPane); return; }
        if self.view.button(cx, ids!(w_dock)).clicked(&actions) { emit(cx, RibbonAction::ToggleBottomDrawer); return; }
        if self.view.button(cx, ids!(w_proof)).clicked(&actions) { emit(cx, RibbonAction::ToggleProofStrip); return; }
        if self.view.button(cx, ids!(w_lang)).clicked(&actions) { emit(cx, RibbonAction::ToggleLang); return; }
        if self.view.button(cx, ids!(w_theme)).clicked(&actions) { emit(cx, RibbonAction::ToggleTheme); return; }
        if self.view.button(cx, ids!(w_col_rb)).clicked(&actions) { emit(cx, RibbonAction::ToggleCollapse); return; }
        if self.view.button(cx, ids!(w_cmdk)).clicked(&actions) { emit(cx, RibbonAction::OpenCmdK); return; }
        if self.view.button(cx, ids!(w_help)).clicked(&actions) { emit(cx, RibbonAction::OpenHelp); return; }
        if self.view.button(cx, ids!(w_setup)).clicked(&actions) { emit(cx, RibbonAction::OpenSetup); return; }
        if self.view.button(cx, ids!(w_reset)).clicked(&actions) { emit(cx, RibbonAction::ResetLayout); return; }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        self.view.draw_walk(cx, scope, walk)
    }
}

impl RibbonBarRef {
    pub fn sync_state(&self, cx: &mut Cx, st: &StudioState) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.sync_state(cx, st);
        }
    }
    pub fn action(&self, actions: &Actions) -> RibbonAction {
        if let Some(item) = actions.find_widget_action(self.widget_uid()) {
            return item.cast();
        }
        RibbonAction::None
    }
    pub fn collect_rects(&self, cx: &Cx, out: &mut BTreeMap<String, crate::ux_probe::ControlSnapshot>) {
        if let Some(inner) = self.borrow() {
            inner.collect_rects(cx, out);
        }
    }
}
