//! Collapsible Hierarchical Design Exploration Parameter Tree (ROM-3D Studio v4 — Zero-Hardcode).
//! 9 collapsible EDA hierarchy nodes: Model & Quantization, 3D Stack & ROM Process (1H..12H, 7nm/14nm/20nm/28nm),
//! Base Logic & Compute (7nm/14nm/20nm/28nm), Memory Hierarchy (ROM/SRAM/SDRAM/SSD ratios & capacities),
//! Workload & Context, Reliability/ECC/TSV, PVT Corner, Manufacturing & Live BOM Price Sheet, and Gate Limits / Pareto Axes.

use crate::i18n::{pareto_axis_short, tr};
use crate::model::StudioState;
use crate::theme::{set_btn_light, set_input_light, set_label_light, set_view_light};
use makepad_widgets::*;
use rom_studio::physics::{
    BeolProfile, BondingTier, ConstraintLimits, ContextLen, CostModelSpec, EccScheme, LogicNode,
    MacArray, MemoryHierarchySpec, ParetoAxisMetric, PvtCorner, QuantProfile, SkydiveFps,
    StackHeight, TsvTopology, UepPlacement, VolumeTier,
};
use rom_studio::workspace::{UiLang, UiTheme};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, PartialEq)]
pub enum ParamTreeAction {
    #[default]
    None,
    HideInspector,
    OpenModelModal,
    ToggleNode(usize),
    ExpandAll,
    CollapseAll,
    SearchChanged(String),

    SetQuant(QuantProfile),
    SetStack(StackHeight),
    SetCustomStack { layers: Option<u32>, quadrants: u32 },
    SetBeol(BeolProfile),
    SetViaOnly(bool),
    SetLogicNode(LogicNode),
    SetBaseArea(u32),
    SetMac(MacArray),
    SetCustomCompute { macs: Option<u32>, clock_mhz: f64 },
    SetMemoryHierarchy(MemoryHierarchySpec),
    SetFps(SkydiveFps),
    SetContext(ContextLen),
    ToggleMtp,
    SetEcc(EccScheme),
    SetTsv(TsvTopology),
    ToggleUep,
    SetCorner(PvtCorner),
    SetCustomPvt { t_sink: Option<f64>, vdd: Option<f64> },
    SetVolume(VolumeTier),
    SetCustomVolume(Option<u32>),
    SetBonding(BondingTier),
    SetCostModel(CostModelSpec),
    ResetCostModel,

    ApplyConstraints(ConstraintLimits),
    CycleSweepXAxis,
    CycleSweepYAxis,
    ToggleSweepStack(StackHeight),
    RunCustomSweep,

    LoadV1Baseline,
    LoadCand01,
}

script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*

    mod.widgets.ParamTreeBase = #(ParamTree::register_widget(vm))

    mod.widgets.ParamTree = set_type_default() do mod.widgets.ParamTreeBase{
        width: Fill height: Fill flow: Down spacing: 0
        show_bg: true
        draw_bg +: {
            light_on: instance(0.0)
            pixel: fn() { return mix(#x10151E, #xF5F8FC, self.light_on) }
        }

        // Top Inspector Header
        pt_hdr_bar := View{
            width: Fill height: 30 flow: Right align: Align{y: 0.5} spacing: 5
            padding: Inset{left: 10 right: 8 top: 0 bottom: 0}
            show_bg: true
            draw_bg +: {
                light_on: instance(0.0)
                pixel: fn() {
                    let b = step(self.rect_size.y - 1.0, self.pos.y * self.rect_size.y)
                    let bg = mix(#x0E131C, #xEDF2F8, self.light_on)
                    let ln = mix(#x1C2332, #xCBD5E1, self.light_on)
                    return mix(bg, ln, b)
                }
            }
            pt_hdr_lbl := Label{
                width: Fill max_lines: 1 text: "PARAM TREE"
                draw_text +: {
                    light_on: instance(0.0)
                    text_style: mod.widgets.eda.FONT_BOLD{font_size: 9.4}
                    get_color: fn() { return mix(#x8A96AB, #x475569, self.light_on) }
                }
            }
            btn_exp_all := mod.widgets.eda.MiniSegBtn{ height: 19 padding: Inset{left: 5 right: 5 top: 0 bottom: 0} text: "+All" }
            btn_col_all := mod.widgets.eda.MiniSegBtn{ height: 19 padding: Inset{left: 5 right: 5 top: 0 bottom: 0} text: "−All" }
            btn_hide_insp := mod.widgets.eda.MiniSegBtn{ height: 19 padding: Inset{left: 5 right: 5 top: 0 bottom: 0} text: "⌘I" }
        }

        // Live Parameter Search / Filter Strip
        pt_search_bar := View{
            width: Fill height: 32 flow: Right align: Align{y: 0.5} spacing: 5
            padding: Inset{left: 8 right: 8 top: 4 bottom: 4}
            show_bg: true
            draw_bg +: {
                light_on: instance(0.0)
                pixel: fn() {
                    let b = step(self.rect_size.y - 1.0, self.pos.y * self.rect_size.y)
                    let bg = mix(#x0C1018, #xE8EEF6, self.light_on)
                    let ln = mix(#x1B2231, #xCBD5E1, self.light_on)
                    return mix(bg, ln, b)
                }
            }
            View{
                width: Fill height: Fit
                search_input := mod.widgets.eda.EdaTextInput{
                    empty_text: "Filter params (7nm, sram, ssd, price, ecc)…"
                }
            }
            btn_clear_search := mod.widgets.eda.MiniSegBtn{ visible: false height: 20 padding: Inset{left: 5 right: 5 top: 0 bottom: 0} text: "×" }
        }

        // Scrollable Collapsible Tree Body
        tree_scroll := View{
            width: Fill height: Fill flow: Down spacing: 5
            padding: Inset{left: 8 right: 8 top: 6 bottom: 8}
            scroll_bars: ScrollBars{ show_scroll_x: false show_scroll_y: true }

            // ── NODE 0: MODEL & QUANTIZATION ──
            grp_0 := View{
                width: Fill height: Fit flow: Down spacing: 4
                hdr_0 := mod.widgets.eda.TreeNodeBtn{ text: "▾  Model & Quantization" }
                body_0 := View{
                    width: Fill height: Fit flow: Down spacing: 5
                    padding: Inset{left: 8 right: 2 top: 2 bottom: 4}
                    View{
                        width: Fill height: Fit flow: Right align: Align{y: 0.5} spacing: 5
                        val_model := Label{
                            width: Fill max_lines: 1 text_overflow: Ellipsis text: "Qwen4-35B-A3B · 40L"
                            draw_text +: {
                                light_on: instance(0.0)
                                text_style: mod.widgets.eda.FONT_BOLD{font_size: 9.6}
                                get_color: fn() { return mix(#x7DD3FC, #x0369A1, self.light_on) }
                            }
                        }
                        btn_switch_model := mod.widgets.eda.MiniSegBtn{ height: 20 text: "Models ▾" }
                    }
                    View{ width: Fill height: Fit flow: Right t_quant := mod.widgets.eda.ParamTitle{ text: "Quant Profile" } val_quant := mod.widgets.eda.ParamVal{ text: "Q2 · 20.8GB" } }
                    sg_q := mod.widgets.eda.SegGroup{
                        p_q1 := mod.widgets.eda.SegBtn{ text: "Q1" }
                        p_q2 := mod.widgets.eda.SegBtn{ text: "Q2" }
                        p_q3 := mod.widgets.eda.SegBtn{ text: "Q3" }
                        p_q4 := mod.widgets.eda.SegBtn{ text: "Q4" }
                        p_q5 := mod.widgets.eda.SegBtn{ text: "Q5" }
                    }
                }
            }

            // ── NODE 1: 3D STACK & ROM PROCESS (1H..12H, 7/14/20/28nm) ──
            grp_1 := View{
                width: Fill height: Fit flow: Down spacing: 4
                hdr_1 := mod.widgets.eda.TreeNodeBtn{ text: "▾  3D Stack & ROM Process" }
                body_1 := View{
                    width: Fill height: Fit flow: Down spacing: 5
                    padding: Inset{left: 8 right: 2 top: 2 bottom: 4}
                    View{ width: Fill height: Fit flow: Right t_stack := mod.widgets.eda.ParamTitle{ text: "3D Stack Height" } val_stack := mod.widgets.eda.ParamVal{ text: "4×4H · 16 dies" } }
                    sg_stk := mod.widgets.eda.SegGroup{
                        p_2h := mod.widgets.eda.SegBtn{ text: "2H" }
                        p_3h := mod.widgets.eda.SegBtn{ text: "3H" }
                        p_4h := mod.widgets.eda.SegBtn{ text: "4H" }
                        p_6h := mod.widgets.eda.SegBtn{ text: "6H" }
                        p_8h := mod.widgets.eda.SegBtn{ text: "8H" }
                    }
                    View{
                        width: Fill height: Fit flow: Right align: Align{y: 0.5} spacing: 3
                        lbl_hq := Label{ width: Fit text: "H" draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_MONO{font_size: 8.8} get_color: fn() { return mix(#x7B8A9F, #x475569, self.light_on) } } }
                        View{ width: Fill height: Fit in_stack_h := mod.widgets.eda.EdaTextInput{ empty_text: "1..12" } }
                        lbl_q := Label{ width: Fit text: "Q" draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_MONO{font_size: 8.8} get_color: fn() { return mix(#x7B8A9F, #x475569, self.light_on) } } }
                        View{ width: Fill height: Fit in_quads := mod.widgets.eda.EdaTextInput{ empty_text: "1..4" } }
                        btn_set_stack := mod.widgets.eda.MiniSegBtn{ height: 21 text: "Set" }
                    }
                    View{ width: Fill height: Fit flow: Right t_beol := mod.widgets.eda.ParamTitle{ text: "ROM BEOL Node" } val_beol := mod.widgets.eda.ParamVal{ text: "14B2 · 64nm" } }
                    sg_beol1 := mod.widgets.eda.SegGroup{
                        p_7a := mod.widgets.eda.SegBtn{ text: "7A" }
                        p_14b := mod.widgets.eda.SegBtn{ text: "14B" }
                        p_14b2 := mod.widgets.eda.SegBtn{ text: "14B2" }
                        p_14c := mod.widgets.eda.SegBtn{ text: "14C" }
                    }
                    sg_beol2 := mod.widgets.eda.SegGroup{
                        p_14d := mod.widgets.eda.SegBtn{ text: "14D" }
                        p_20d := mod.widgets.eda.SegBtn{ text: "20D" }
                        p_28e := mod.widgets.eda.SegBtn{ text: "28E" }
                    }
                    View{ width: Fill height: Fit flow: Right t_via := mod.widgets.eda.ParamTitle{ text: "ROM Mask" } val_via := mod.widgets.eda.ParamVal{ text: "Via-Only" } }
                    sg_via := mod.widgets.eda.SegGroup{
                        p_via_on := mod.widgets.eda.SegBtn{ text: "Via-Only Mask" }
                        p_via_off := mod.widgets.eda.SegBtn{ text: "Multi-Metal" }
                    }
                }
            }

            // ── NODE 2: BASE LOGIC & COMPUTE (7/14/20/28nm) ──
            grp_2 := View{
                width: Fill height: Fit flow: Down spacing: 4
                hdr_2 := mod.widgets.eda.TreeNodeBtn{ text: "▾  Base Logic & Compute" }
                body_2 := View{
                    width: Fill height: Fit flow: Down spacing: 5
                    padding: Inset{left: 8 right: 2 top: 2 bottom: 4}
                    View{ width: Fill height: Fit flow: Right t_lnode := mod.widgets.eda.ParamTitle{ text: "Base Logic Node" } val_lnode := mod.widgets.eda.ParamVal{ text: "14nm · 0.80V" } }
                    sg_lnode := mod.widgets.eda.SegGroup{
                        p_n7 := mod.widgets.eda.SegBtn{ text: "7nm" }
                        p_n14 := mod.widgets.eda.SegBtn{ text: "14nm" }
                        p_n20 := mod.widgets.eda.SegBtn{ text: "20nm" }
                        p_n28 := mod.widgets.eda.SegBtn{ text: "28nm" }
                    }
                    View{ width: Fill height: Fit flow: Right t_base := mod.widgets.eda.ParamTitle{ text: "Base Logic Area" } val_base := mod.widgets.eda.ParamVal{ text: "450 mm²" } }
                    sg_area := mod.widgets.eda.SegGroup{
                        p_a400 := mod.widgets.eda.SegBtn{ text: "400" }
                        p_a450 := mod.widgets.eda.SegBtn{ text: "450" }
                        p_a500 := mod.widgets.eda.SegBtn{ text: "500" }
                    }
                    View{
                        width: Fill height: Fit flow: Right align: Align{y: 0.5} spacing: 4
                        lbl_mm2 := Label{ width: Fit text: "mm²" draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_MONO{font_size: 9.0} get_color: fn() { return mix(#x7B8A9F, #x475569, self.light_on) } } }
                        View{ width: Fill height: Fit in_base_area := mod.widgets.eda.EdaTextInput{ empty_text: "200..800" } }
                        btn_set_area := mod.widgets.eda.MiniSegBtn{ height: 21 text: "Set" }
                    }
                    View{ width: Fill height: Fit flow: Right t_mac := mod.widgets.eda.ParamTitle{ text: "MAC Array / Clock" } val_mac := mod.widgets.eda.ParamVal{ text: "16K @ 800MHz" } }
                    sg_mac := mod.widgets.eda.SegGroup{
                        p_m4k := mod.widgets.eda.SegBtn{ text: "4K" }
                        p_m8k := mod.widgets.eda.SegBtn{ text: "8K" }
                        p_m12k := mod.widgets.eda.SegBtn{ text: "12K" }
                        p_m16k := mod.widgets.eda.SegBtn{ text: "16K" }
                    }
                    View{
                        width: Fill height: Fit flow: Right align: Align{y: 0.5} spacing: 4
                        View{ width: Fill height: Fit in_mac_cnt := mod.widgets.eda.EdaTextInput{ empty_text: "MACs" } }
                        View{ width: Fill height: Fit in_clk_mhz := mod.widgets.eda.EdaTextInput{ empty_text: "MHz" } }
                        btn_set_comp := mod.widgets.eda.MiniSegBtn{ height: 21 text: "Set" }
                    }
                }
            }

            // ── NODE 8: MEMORY HIERARCHY (ROM / SRAM / SDRAM / SSD) ──
            grp_8 := View{
                width: Fill height: Fit flow: Down spacing: 4
                hdr_8 := mod.widgets.eda.TreeNodeBtn{ text: "▸  Memory Hierarchy (ROM/RAM/SSD)" }
                body_8 := View{
                    visible: false
                    width: Fill height: Fit flow: Down spacing: 5
                    padding: Inset{left: 8 right: 2 top: 2 bottom: 4}
                    View{ width: Fill height: Fit flow: Right t_mem_split := mod.widgets.eda.ParamTitle{ text: "Weight Split" } val_mem_split := mod.widgets.eda.ParamVal{ text: "100/0/0%" } }
                    sg_mem := mod.widgets.eda.SegGroup{
                        p_mem_100 := mod.widgets.eda.SegBtn{ text: "100% ROM" }
                        p_mem_80_20 := mod.widgets.eda.SegBtn{ text: "80/20 RAM" }
                        p_mem_70_20_10 := mod.widgets.eda.SegBtn{ text: "70/20/10" }
                    }
                    lbl_wt_pct := Label{ width: Fill text: "Weight % (ROM / SDRAM / SSD)" draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_MONO{font_size: 8.8} get_color: fn() { return mix(#x7B8A9F, #x475569, self.light_on) } } }
                    View{
                        width: Fill height: Fit flow: Right align: Align{y: 0.5} spacing: 4
                        View{ width: Fill height: Fit in_rom_pct := mod.widgets.eda.EdaTextInput{ empty_text: "ROM%" } }
                        View{ width: Fill height: Fit in_sdram_pct := mod.widgets.eda.EdaTextInput{ empty_text: "RAM%" } }
                        View{ width: Fill height: Fit in_ssd_pct := mod.widgets.eda.EdaTextInput{ empty_text: "SSD%" } }
                    }
                    View{ width: Fill height: Fit flow: Right t_sram := mod.widgets.eda.ParamTitle{ text: "On-Die SRAM" } val_sram := mod.widgets.eda.ParamVal{ text: "128M · 108mm²" } }
                    sg_sram := mod.widgets.eda.SegGroup{
                        p_sr64 := mod.widgets.eda.SegBtn{ text: "64M" }
                        p_sr128 := mod.widgets.eda.SegBtn{ text: "128M" }
                        p_sr256 := mod.widgets.eda.SegBtn{ text: "256M" }
                        p_sr512 := mod.widgets.eda.SegBtn{ text: "512M" }
                    }
                    View{ width: Fill height: Fit flow: Right t_ext_mem := mod.widgets.eda.ParamTitle{ text: "SDRAM / NVMe SSD" } val_ext_mem := mod.widgets.eda.ParamVal{ text: "16GB · 0GB SSD" } }
                    View{
                        width: Fill height: Fit flow: Right align: Align{y: 0.5} spacing: 4
                        lbl_ram := Label{ width: Fit text: "RAM" draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_MONO{font_size: 8.8} get_color: fn() { return mix(#x7B8A9F, #x475569, self.light_on) } } }
                        View{ width: Fill height: Fit in_sdram_gb := mod.widgets.eda.EdaTextInput{ empty_text: "GB" } }
                        View{ width: Fill height: Fit in_sdram_bw := mod.widgets.eda.EdaTextInput{ empty_text: "GB/s" } }
                    }
                    View{
                        width: Fill height: Fit flow: Right align: Align{y: 0.5} spacing: 4
                        lbl_ssd := Label{ width: Fit text: "SSD" draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_MONO{font_size: 8.8} get_color: fn() { return mix(#x7B8A9F, #x475569, self.light_on) } } }
                        View{ width: Fill height: Fit in_ssd_gb := mod.widgets.eda.EdaTextInput{ empty_text: "GB" } }
                        View{ width: Fill height: Fit in_ssd_bw := mod.widgets.eda.EdaTextInput{ empty_text: "GB/s" } }
                    }
                    btn_apply_mem := mod.widgets.eda.EdaBtn{ width: Fill height: 22 text: "Apply Memory & Ratios" }
                }
            }

            // ── NODE 3: WORKLOAD & CONTEXT ──
            grp_3 := View{
                width: Fill height: Fit flow: Down spacing: 4
                hdr_3 := mod.widgets.eda.TreeNodeBtn{ text: "▸  Workload & Context" }
                body_3 := View{
                    visible: false
                    width: Fill height: Fit flow: Down spacing: 5
                    padding: Inset{left: 8 right: 2 top: 2 bottom: 4}
                    View{ width: Fill height: Fit flow: Right t_fps := mod.widgets.eda.ParamTitle{ text: "Vision Stream" } val_fps := mod.widgets.eda.ParamVal{ text: "5fps · 26.5W" } }
                    sg_fps := mod.widgets.eda.SegGroup{
                        p_f1 := mod.widgets.eda.SegBtn{ text: "1fps" }
                        p_f2 := mod.widgets.eda.SegBtn{ text: "2fps" }
                        p_f5 := mod.widgets.eda.SegBtn{ text: "5fps" }
                    }
                    View{ width: Fill height: Fit flow: Right t_ctx := mod.widgets.eda.ParamTitle{ text: "Context / MTP Spec" } val_ctx := mod.widgets.eda.ParamVal{ text: "32K · 1.0×" } }
                    sg_ctx := mod.widgets.eda.SegGroup{
                        p_c32 := mod.widgets.eda.SegBtn{ text: "32K" }
                        p_c128 := mod.widgets.eda.SegBtn{ text: "128K" }
                        p_mtp := mod.widgets.eda.SegBtn{ text: "+MTP" }
                    }
                }
            }

            // ── NODE 4: RELIABILITY, ECC & TSV ──
            grp_4 := View{
                width: Fill height: Fit flow: Down spacing: 4
                hdr_4 := mod.widgets.eda.TreeNodeBtn{ text: "▸  Reliability, ECC & TSV" }
                body_4 := View{
                    visible: false
                    width: Fill height: Fit flow: Down spacing: 5
                    padding: Inset{left: 8 right: 2 top: 2 bottom: 4}
                    View{ width: Fill height: Fit flow: Right t_ecc := mod.widgets.eda.ParamTitle{ text: "ECC Protection" } val_ecc := mod.widgets.eda.ParamVal{ text: "BCH-4 · 7.8%" } }
                    sg_ecc := mod.widgets.eda.SegGroup{
                        p_sec := mod.widgets.eda.SegBtn{ text: "SEC" }
                        p_bch4 := mod.widgets.eda.SegBtn{ text: "BCH-4" }
                        p_bch6 := mod.widgets.eda.SegBtn{ text: "BCH-6" }
                    }
                    View{ width: Fill height: Fit flow: Right t_tsv := mod.widgets.eda.ParamTitle{ text: "TSV Mesh / UEP" } val_tsv := mod.widgets.eda.ParamVal{ text: "Dist16 · Cool" } }
                    sg_tsv := mod.widgets.eda.SegGroup{
                        p_cent := mod.widgets.eda.SegBtn{ text: "Cent" }
                        p_semi := mod.widgets.eda.SegBtn{ text: "Semi" }
                        p_d16 := mod.widgets.eda.SegBtn{ text: "Dist16" }
                        p_uep := mod.widgets.eda.SegBtn{ text: "UEP" }
                    }
                }
            }

            // ── NODE 5: PVT SIGNOFF CORNER ──
            grp_5 := View{
                width: Fill height: Fit flow: Down spacing: 4
                hdr_5 := mod.widgets.eda.TreeNodeBtn{ text: "▾  PVT Signoff Corner" }
                body_5 := View{
                    width: Fill height: Fit flow: Down spacing: 5
                    padding: Inset{left: 8 right: 2 top: 2 bottom: 4}
                    View{ width: Fill height: Fit flow: Right t_corner := mod.widgets.eda.ParamTitle{ text: "Process / Thermal" } val_corner := mod.widgets.eda.ParamVal{ text: "TT 55° · 0.80V" } }
                    sg_pvt := mod.widgets.eda.SegGroup{
                        p_tt := mod.widgets.eda.SegBtn{ text: "TT 55°" }
                        p_ss := mod.widgets.eda.SegBtn{ text: "SS 85°" }
                        p_ff := mod.widgets.eda.SegBtn{ text: "FF 25°" }
                    }
                    View{
                        width: Fill height: Fit flow: Right align: Align{y: 0.5} spacing: 3
                        lbl_ts := Label{ width: Fit text: "°C" draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_MONO{font_size: 8.8} get_color: fn() { return mix(#x7B8A9F, #x475569, self.light_on) } } }
                        View{ width: Fill height: Fit in_tsink := mod.widgets.eda.EdaTextInput{ empty_text: "T°C" } }
                        lbl_vd := Label{ width: Fit text: "V" draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_MONO{font_size: 8.8} get_color: fn() { return mix(#x7B8A9F, #x475569, self.light_on) } } }
                        View{ width: Fill height: Fit in_vdd := mod.widgets.eda.EdaTextInput{ empty_text: "Vdd" } }
                        btn_set_pvt := mod.widgets.eda.MiniSegBtn{ height: 21 text: "Set" }
                    }
                }
            }

            // ── NODE 6: MANUFACTURING, PRICES & TCO ──
            grp_6 := View{
                width: Fill height: Fit flow: Down spacing: 4
                hdr_6 := mod.widgets.eda.TreeNodeBtn{ text: "▸  Manufacturing, Prices & TCO" }
                body_6 := View{
                    visible: false
                    width: Fill height: Fit flow: Down spacing: 5
                    padding: Inset{left: 8 right: 2 top: 2 bottom: 4}
                    View{ width: Fill height: Fit flow: Right t_vol := mod.widgets.eda.ParamTitle{ text: "Production Volume" } val_vol := mod.widgets.eda.ParamVal{ text: "10K · ¥503/u" } }
                    sg_vol := mod.widgets.eda.SegGroup{
                        p_v1k := mod.widgets.eda.SegBtn{ text: "1K" }
                        p_v5k := mod.widgets.eda.SegBtn{ text: "5K" }
                        p_v10k := mod.widgets.eda.SegBtn{ text: "10K" }
                        p_v50k := mod.widgets.eda.SegBtn{ text: "50K" }
                        p_v100k := mod.widgets.eda.SegBtn{ text: "100K" }
                    }
                    View{
                        width: Fill height: Fit flow: Right align: Align{y: 0.5} spacing: 4
                        lbl_units := Label{ width: Fit text: "Units" draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_MONO{font_size: 9.0} get_color: fn() { return mix(#x7B8A9F, #x475569, self.light_on) } } }
                        View{ width: Fill height: Fit in_volume := mod.widgets.eda.EdaTextInput{ empty_text: "100..1000000" } }
                        btn_set_vol := mod.widgets.eda.MiniSegBtn{ height: 21 text: "Set" }
                    }
                    View{ width: Fill height: Fit flow: Right t_bond := mod.widgets.eda.ParamTitle{ text: "D2W Hybrid Bonding" } val_bond := mod.widgets.eda.ParamVal{ text: "$6 MV" } }
                    sg_bond := mod.widgets.eda.SegGroup{
                        p_b2 := mod.widgets.eda.SegBtn{ text: "$2 HV" }
                        p_b6 := mod.widgets.eda.SegBtn{ text: "$6 MV" }
                        p_b10 := mod.widgets.eda.SegBtn{ text: "$10 LV" }
                    }
                    lbl_wafer := Label{ padding: Inset{top: 2} width: Fill text: "Wafer (Logic$ / ROM$ / FX ¥/$)" draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_MONO{font_size: 8.8} get_color: fn() { return mix(#x7B8A9F, #x475569, self.light_on) } } }
                    View{
                        width: Fill height: Fit flow: Right align: Align{y: 0.5} spacing: 4
                        View{ width: Fill height: Fit in_wfr_logic := mod.widgets.eda.EdaTextInput{ empty_text: "Logic$" } }
                        View{ width: Fill height: Fit in_wfr_rom := mod.widgets.eda.EdaTextInput{ empty_text: "ROM$" } }
                        View{ width: Fill height: Fit in_fx := mod.widgets.eda.EdaTextInput{ empty_text: "FX" } }
                    }
                    lbl_comp_px := Label{ width: Fill text: "RAM$/GB · SSD$/GB · Pkg$ · Brd$" draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_MONO{font_size: 8.8} get_color: fn() { return mix(#x7B8A9F, #x475569, self.light_on) } } }
                    View{
                        width: Fill height: Fit flow: Right align: Align{y: 0.5} spacing: 3
                        View{ width: Fill height: Fit in_sdram_px := mod.widgets.eda.EdaTextInput{ empty_text: "RAM$" } }
                        View{ width: Fill height: Fit in_ssd_px := mod.widgets.eda.EdaTextInput{ empty_text: "SSD$" } }
                        View{ width: Fill height: Fit in_pkg_px := mod.widgets.eda.EdaTextInput{ empty_text: "Pkg$" } }
                        View{ width: Fill height: Fit in_brd_px := mod.widgets.eda.EdaTextInput{ empty_text: "Brd$" } }
                    }
                    View{
                        width: Fill height: Fit flow: Right spacing: 4
                        btn_apply_cost := mod.widgets.eda.EdaBtn{ width: Fill height: 22 text: "Apply Live Prices" }
                        btn_reset_cost := mod.widgets.eda.EdaBtn{ width: Fit height: 22 padding: Inset{left: 6 right: 6 top: 0 bottom: 0} text: "↺" }
                    }
                }
            }

            // ── NODE 7: GATE LIMITS & PARETO SWEEP ──
            grp_7 := View{
                width: Fill height: Fit flow: Down spacing: 4
                hdr_7 := mod.widgets.eda.TreeNodeBtn{ text: "▸  Gate Limits & Sweep Axes" }
                body_7 := View{
                    visible: false
                    width: Fill height: Fit flow: Down spacing: 5
                    padding: Inset{left: 8 right: 2 top: 2 bottom: 4}
                    lbl_lim_a := Label{ width: Fill text: "Design Spec Limits (BOM ¥ / 5fps / Bow µm)" draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_MONO{font_size: 8.8} get_color: fn() { return mix(#x7B8A9F, #x475569, self.light_on) } } }
                    View{
                        width: Fill height: Fit flow: Right align: Align{y: 0.5} spacing: 4
                        View{ width: Fill height: Fit in_lim_bom := mod.widgets.eda.EdaTextInput{ empty_text: "BOM ¥" } }
                        View{ width: Fill height: Fit in_lim_tps := mod.widgets.eda.EdaTextInput{ empty_text: "t/s" } }
                        View{ width: Fill height: Fit in_lim_bow := mod.widgets.eda.EdaTextInput{ empty_text: "µm" } }
                    }
                    lbl_lim_b := Label{ width: Fill text: "TTFT ms / ECC % / ΔT °C / IR mV" draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_MONO{font_size: 8.8} get_color: fn() { return mix(#x7B8A9F, #x475569, self.light_on) } } }
                    View{
                        width: Fill height: Fit flow: Right align: Align{y: 0.5} spacing: 3
                        View{ width: Fill height: Fit in_lim_ttft := mod.widgets.eda.EdaTextInput{ empty_text: "ms" } }
                        View{ width: Fill height: Fit in_lim_ecc := mod.widgets.eda.EdaTextInput{ empty_text: "ECC%" } }
                        View{ width: Fill height: Fit in_lim_dt := mod.widgets.eda.EdaTextInput{ empty_text: "ΔT" } }
                        View{ width: Fill height: Fit in_lim_ir := mod.widgets.eda.EdaTextInput{ empty_text: "IR" } }
                    }
                    View{
                        width: Fill height: Fit flow: Right spacing: 4
                        btn_apply_limits := mod.widgets.eda.EdaBtn{ width: Fill height: 22 text: "Apply All 7 Limits" }
                        btn_reset_limits := mod.widgets.eda.EdaBtn{ width: Fit height: 22 padding: Inset{left: 6 right: 6 top: 0 bottom: 0} text: "↺" }
                    }

                    lbl_sweep_ax := Label{ padding: Inset{top: 2} width: Fill text: "Pareto Sweep Axes & Stack Range" draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_MONO{font_size: 8.8} get_color: fn() { return mix(#x7B8A9F, #x475569, self.light_on) } } }
                    View{
                        width: Fill height: Fit flow: Right spacing: 4
                        btn_axis_x := mod.widgets.eda.MiniSegBtn{ width: Fill text: "X: BOM ¥ ↻" }
                        btn_axis_y := mod.widgets.eda.MiniSegBtn{ width: Fill text: "Y: 5fps ↻" }
                    }
                    sg_sw := mod.widgets.eda.SegGroup{
                        sw_3h := mod.widgets.eda.SegBtn{ text: "3H" }
                        sw_4h := mod.widgets.eda.SegBtn{ text: "4H" }
                        sw_6h := mod.widgets.eda.SegBtn{ text: "6H" }
                    }
                    btn_run_sweep := mod.widgets.eda.PrimaryBtn{ width: Fill height: 22 text: "Run Custom Pareto Sweep" }
                }
            }
        }

        // Pinned Inspector Footer
        pt_footer := View{
            width: Fill height: Fit flow: Down spacing: 5
            padding: Inset{left: 10 right: 10 top: 7 bottom: 8}
            show_bg: true
            draw_bg +: {
                light_on: instance(0.0)
                pixel: fn() {
                    let t = 1.0 - step(1.0, self.pos.y * self.rect_size.y)
                    let bg = mix(#x0D1119, #xEDF2F8, self.light_on)
                    let ln = mix(#x1C2332, #xCBD5E1, self.light_on)
                    return mix(bg, ln, t)
                }
            }
            View{
                width: Fill height: Fit flow: Right
                lbl_t0_title := Label{ width: Fill text: "Tier-0 Coupled Solve" draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_MONO{font_size: 9.2} get_color: fn() { return mix(#x7E8BA3, #x475569, self.light_on) } } }
                t0_ms_lbl := Label{ width: Fit text: "1.8 ms" draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_MONO{font_size: 9.4} get_color: fn() { return mix(#x5BE393, #x15803D, self.light_on) } } }
            }
            View{
                width: Fill height: Fit flow: Right spacing: 6
                btn_reset_v1 := mod.widgets.eda.EdaBtn{ width: Fill height: 24 text: "Load V1-6H" }
                btn_load_v2 := mod.widgets.eda.PrimaryBtn{ width: Fill height: 24 text: "cand-01 ★" }
            }
        }
    }
}

const NODE_META: [(&str, &str, &str); 9] = [
    ("Model & Quantization", "模型与量化配置", "model quant q1 q2 q3 q4 q5 gb weights qwen deepseek llama mistral 27b 3.8 模型 量化 权重"),
    ("3D Stack & ROM Process", "3D 堆叠与 ROM 工艺", "stack 1h 2h 3h 4h 6h 8h 12h quad beol 7a 7nm 14b 14b2 14c 14d 20d 20nm 28e 28nm via mask metal 堆叠 工艺 层数 掩模"),
    ("Base Logic & Compute", "底层逻辑与算力核心", "base logic node 7nm 14nm 20nm 28nm area mm2 mac 4k 8k 12k 16k clock mhz compute 底层 逻辑 面积 算力 主频"),
    ("Workload & Context", "负载场景与上下文", "workload skydive fps 1fps 2fps 5fps context 32k 128k mtp vision 负载 帧率 上下文 视觉"),
    ("Reliability, ECC & TSV", "可靠性、ECC 与 TSV", "reliability ecc sec bch4 bch6 tsv central semi dist16 uep ber 可靠性 纠错 硅通孔 误码"),
    ("PVT Signoff Corner", "PVT 签核工艺角", "pvt corner tt ss ff 55 85 25 tsink vdd voltage temp leakage 工艺角 温度 电压 漏电"),
    ("Manufacturing, Prices & TCO", "制造良率、单价与 TCO", "manufacturing tco volume 1k 5k 10k 50k 100k bonding d2w bom price wafer fx sdram ssd pkg board cost 制造 产能 价格 晶圆 汇率 成本 键合"),
    ("Gate Limits & Sweep Axes", "门限约束与帕累托扫参", "gate limits constraint bom tps bow ir pareto sweep axis x y 门限 约束 扫参 帕累托"),
    ("Memory Hierarchy (ROM/RAM/SSD)", "存储层次 (ROM/内存/SSD)", "memory hierarchy rom sram sdram lpddr dram ssd nvme flash ratio split weight capacity bandwidth 存储 内存 闪存 配比 带宽 缓存"),
];

#[derive(Script, ScriptHook, Widget)]
pub struct ParamTree {
    #[deref]
    view: View,
    #[rust]
    last_limits: ConstraintLimits,
    #[rust]
    last_memory: MemoryHierarchySpec,
    #[rust]
    last_cost: CostModelSpec,
    #[rust]
    last_quads: u32,
    #[rust]
    last_default_logic_wfr: f64,
    #[rust]
    last_default_rom_wfr: f64,
    #[rust]
    inputs_seeded: bool,
    #[rust]
    last_params_tag: String,
    #[rust]
    last_theme: Option<UiTheme>,
    #[rust]
    last_lang: Option<UiLang>,
}

impl ParamTree {
    fn set_seg(cx: &mut Cx, mut btn: ButtonRef, on: bool) {
        let v = if on { 1.0 } else { 0.0 };
        script_apply_eval!(cx, btn, {
            draw_bg +: { active_on: #(v) }
            draw_text +: { active_on: #(v) }
        });
    }

    fn apply_theme(&mut self, cx: &mut Cx, theme: UiTheme) {
        if self.last_theme == Some(theme) {
            return;
        }
        self.last_theme = Some(theme);
        let lt = theme.light_f();
        script_apply_eval!(cx, self.view, {
            draw_bg +: { light_on: #(lt) }
        });
        let views: [&[LiveId]; 21] = [
            ids!(pt_hdr_bar), ids!(pt_search_bar), ids!(pt_footer),
            ids!(sg_q), ids!(sg_stk), ids!(sg_beol1), ids!(sg_beol2), ids!(sg_via),
            ids!(sg_lnode), ids!(sg_area), ids!(sg_mac), ids!(sg_mem), ids!(sg_sram),
            ids!(sg_fps), ids!(sg_ctx), ids!(sg_ecc), ids!(sg_tsv), ids!(sg_pvt),
            ids!(sg_vol), ids!(sg_bond), ids!(sg_sw),
        ];
        for id in views {
            set_view_light(cx, self.view.view(cx, id), lt);
        }
        let labels: [&[LiveId]; 48] = [
            ids!(pt_hdr_lbl), ids!(val_model), ids!(t0_ms_lbl),
            ids!(lbl_hq), ids!(lbl_mm2), ids!(lbl_wt_pct), ids!(lbl_ram), ids!(lbl_ssd),
            ids!(lbl_units), ids!(lbl_wafer), ids!(lbl_comp_px), ids!(lbl_lim_a),
            ids!(lbl_lim_b), ids!(lbl_sweep_ax), ids!(lbl_t0_title),
            ids!(t_quant), ids!(t_stack), ids!(t_beol), ids!(t_via), ids!(t_lnode),
            ids!(t_base), ids!(t_mac), ids!(t_mem_split), ids!(t_sram), ids!(t_ext_mem),
            ids!(t_fps), ids!(t_ctx), ids!(t_ecc), ids!(t_tsv), ids!(t_corner),
            ids!(t_vol), ids!(t_bond),
            ids!(val_quant), ids!(val_stack), ids!(val_beol), ids!(val_via), ids!(val_lnode),
            ids!(val_base), ids!(val_mac), ids!(val_mem_split), ids!(val_sram), ids!(val_ext_mem),
            ids!(val_fps), ids!(val_ctx), ids!(val_ecc), ids!(val_tsv), ids!(val_corner),
            ids!(val_vol),
        ];
        for id in labels {
            set_label_light(cx, self.view.label(cx, id), lt);
        }
        set_label_light(cx, self.view.label(cx, ids!(val_bond)), lt);
        for id in [ids!(lbl_q), ids!(lbl_ts), ids!(lbl_vd)] {
            set_label_light(cx, self.view.label(cx, id), lt);
        }

        let btns: [&[LiveId]; 80] = [
            ids!(btn_exp_all), ids!(btn_col_all), ids!(btn_hide_insp), ids!(btn_clear_search),
            ids!(hdr_0), ids!(hdr_1), ids!(hdr_2), ids!(hdr_3), ids!(hdr_4),
            ids!(hdr_5), ids!(hdr_6), ids!(hdr_7), ids!(hdr_8),
            ids!(btn_switch_model),
            ids!(p_q1), ids!(p_q2), ids!(p_q3), ids!(p_q4), ids!(p_q5),
            ids!(p_2h), ids!(p_3h), ids!(p_4h), ids!(p_6h), ids!(p_8h), ids!(btn_set_stack),
            ids!(p_7a), ids!(p_14b), ids!(p_14b2), ids!(p_14c), ids!(p_14d), ids!(p_20d), ids!(p_28e),
            ids!(p_via_on), ids!(p_via_off),
            ids!(p_n7), ids!(p_n14), ids!(p_n20), ids!(p_n28),
            ids!(p_a400), ids!(p_a450), ids!(p_a500), ids!(btn_set_area),
            ids!(p_m4k), ids!(p_m8k), ids!(p_m12k), ids!(p_m16k), ids!(btn_set_comp),
            ids!(p_mem_100), ids!(p_mem_80_20), ids!(p_mem_70_20_10),
            ids!(p_sr64), ids!(p_sr128), ids!(p_sr256), ids!(p_sr512), ids!(btn_apply_mem),
            ids!(p_f1), ids!(p_f2), ids!(p_f5), ids!(p_c32), ids!(p_c128), ids!(p_mtp),
            ids!(p_sec), ids!(p_bch4), ids!(p_bch6),
            ids!(p_cent), ids!(p_semi), ids!(p_d16), ids!(p_uep),
            ids!(p_tt), ids!(p_ss), ids!(p_ff), ids!(btn_set_pvt),
            ids!(p_v1k), ids!(p_v5k), ids!(p_v10k), ids!(p_v50k), ids!(p_v100k), ids!(btn_set_vol),
            ids!(p_b2), ids!(p_b6),
        ];
        for id in btns {
            set_btn_light(cx, self.view.button(cx, id), lt);
        }
        for id in [
            ids!(p_b10), ids!(btn_apply_cost), ids!(btn_reset_cost),
            ids!(btn_apply_limits), ids!(btn_reset_limits),
            ids!(btn_axis_x), ids!(btn_axis_y),
            ids!(sw_3h), ids!(sw_4h), ids!(sw_6h), ids!(btn_reset_v1),
        ] {
            set_btn_light(cx, self.view.button(cx, id), lt);
        }
        let inputs: [&[LiveId]; 30] = [
            ids!(search_input), ids!(in_stack_h), ids!(in_quads), ids!(in_base_area),
            ids!(in_mac_cnt), ids!(in_clk_mhz), ids!(in_rom_pct), ids!(in_sdram_pct),
            ids!(in_ssd_pct), ids!(in_sdram_gb), ids!(in_sdram_bw), ids!(in_ssd_gb),
            ids!(in_ssd_bw), ids!(in_tsink), ids!(in_vdd), ids!(in_volume),
            ids!(in_wfr_logic), ids!(in_wfr_rom), ids!(in_fx), ids!(in_sdram_px),
            ids!(in_ssd_px), ids!(in_pkg_px), ids!(in_brd_px), ids!(in_lim_bom),
            ids!(in_lim_tps), ids!(in_lim_bow), ids!(in_lim_ttft), ids!(in_lim_ecc),
            ids!(in_lim_dt), ids!(in_lim_ir),
        ];
        for id in inputs {
            set_input_light(cx, self.view.text_input(cx, id), lt);
        }
    }

    fn apply_lang(&mut self, cx: &mut Cx, lang: UiLang) {
        if self.last_lang == Some(lang) {
            return;
        }
        self.last_lang = Some(lang);
        self.view.label(cx, ids!(pt_hdr_lbl)).set_text(cx, tr(lang, "PARAM TREE", "参数树"));
        self.view.button(cx, ids!(btn_exp_all)).set_text(cx, tr(lang, "+All", "全展"));
        self.view.button(cx, ids!(btn_col_all)).set_text(cx, tr(lang, "−All", "全折"));
        self.view.button(cx, ids!(btn_switch_model)).set_text(cx, tr(lang, "Models ▾", "模型 ▾"));
        self.view.label(cx, ids!(t_quant)).set_text(cx, tr(lang, "Quant Profile", "量化档位"));
        self.view.label(cx, ids!(t_stack)).set_text(cx, tr(lang, "3D Stack Height", "3D 堆叠层数"));
        self.view.label(cx, ids!(lbl_hq)).set_text(cx, tr(lang, "H", "层"));
        self.view.label(cx, ids!(lbl_q)).set_text(cx, tr(lang, "Q", "块"));
        self.view.label(cx, ids!(lbl_ts)).set_text(cx, "°C");
        self.view.label(cx, ids!(lbl_vd)).set_text(cx, "V");
        self.view.button(cx, ids!(btn_set_stack)).set_text(cx, tr(lang, "Set", "应用"));
        self.view.label(cx, ids!(t_beol)).set_text(cx, tr(lang, "ROM BEOL", "ROM 后道"));
        self.view.label(cx, ids!(t_via)).set_text(cx, tr(lang, "ROM Mask", "ROM 掩模方式"));
        self.view.button(cx, ids!(p_via_on)).set_text(cx, tr(lang, "Via-Only Mask", "单通孔掩模"));
        self.view.button(cx, ids!(p_via_off)).set_text(cx, tr(lang, "Multi-Metal", "多层金属"));
        self.view.label(cx, ids!(t_lnode)).set_text(cx, tr(lang, "Base Logic Node", "底层逻辑工艺"));
        self.view.label(cx, ids!(t_base)).set_text(cx, tr(lang, "Base Logic Area", "底层逻辑面积"));
        self.view.button(cx, ids!(btn_set_area)).set_text(cx, tr(lang, "Set", "应用"));
        self.view.label(cx, ids!(t_mac)).set_text(cx, tr(lang, "MAC Array / Clock", "MAC 阵列 / 主频"));
        self.view.button(cx, ids!(btn_set_comp)).set_text(cx, tr(lang, "Set", "应用"));
        self.view.label(cx, ids!(t_mem_split)).set_text(cx, tr(lang, "Weight Split", "权重存储配比"));
        self.view.label(cx, ids!(lbl_wt_pct)).set_text(cx, tr(lang, "Weight % (ROM / SDRAM / SSD)", "权重占比 % (ROM / 内存 / SSD)"));
        self.view.label(cx, ids!(t_sram)).set_text(cx, tr(lang, "On-Die SRAM", "片上 SRAM 缓存"));
        self.view.label(cx, ids!(t_ext_mem)).set_text(cx, tr(lang, "SDRAM / NVMe SSD", "片外内存 / NVMe SSD"));
        self.view.button(cx, ids!(btn_apply_mem)).set_text(cx, tr(lang, "Apply Memory & Ratios", "应用存储配比与带宽"));
        self.view.label(cx, ids!(t_fps)).set_text(cx, tr(lang, "Vision Stream", "视觉流帧率"));
        self.view.label(cx, ids!(t_ctx)).set_text(cx, tr(lang, "Context / MTP Spec", "上下文 / MTP 预测"));
        self.view.label(cx, ids!(t_ecc)).set_text(cx, tr(lang, "ECC Protection", "ECC 纠错保护"));
        self.view.label(cx, ids!(t_tsv)).set_text(cx, tr(lang, "TSV Mesh / UEP", "TSV 网格 / UEP 布局"));
        self.view.label(cx, ids!(t_corner)).set_text(cx, tr(lang, "Process / Thermal", "工艺角 / 散热温度"));
        self.view.button(cx, ids!(btn_set_pvt)).set_text(cx, tr(lang, "Set", "应用"));
        self.view.label(cx, ids!(t_vol)).set_text(cx, tr(lang, "Production Volume", "量产规模"));
        self.view.label(cx, ids!(lbl_units)).set_text(cx, tr(lang, "Units", "片数"));
        self.view.button(cx, ids!(btn_set_vol)).set_text(cx, tr(lang, "Set", "应用"));
        self.view.label(cx, ids!(t_bond)).set_text(cx, tr(lang, "D2W Hybrid Bonding", "D2W 混合键合工艺"));
        self.view.label(cx, ids!(lbl_wafer)).set_text(cx, tr(lang, "Wafer (Logic$ / ROM$ / FX ¥/$)", "晶圆单价 (逻辑$ / ROM$ / 汇率)"));
        self.view.label(cx, ids!(lbl_comp_px)).set_text(cx, tr(lang, "RAM$/GB · SSD$/GB · Pkg$ · Brd$", "内存$/GB · SSD$/GB · 封装$ · 板卡$"));
        self.view.button(cx, ids!(btn_apply_cost)).set_text(cx, tr(lang, "Apply Live Prices", "应用实时价格表"));
        self.view.label(cx, ids!(lbl_lim_a)).set_text(cx, tr(lang, "Gate Limits (BOM ¥ / 5fps / Bow µm)", "门限约束 (BOM ¥ / 5fps / 翘曲 µm)"));
        self.view.label(cx, ids!(lbl_lim_b)).set_text(cx, tr(lang, "TTFT ms / ECC % / ΔT °C / IR mV", "首字 ms / ECC 良率% / 温升 / 压降"));
        self.view.button(cx, ids!(btn_apply_limits)).set_text(cx, tr(lang, "Apply All 7 Limits", "应用全部 7 项门限"));
        self.view.label(cx, ids!(lbl_sweep_ax)).set_text(cx, tr(lang, "Pareto Sweep Axes & Stack Range", "帕累托扫参坐标轴与堆叠范围"));
        self.view.button(cx, ids!(btn_run_sweep)).set_text(cx, tr(lang, "Run Custom Pareto Sweep", "运行自定义帕累托扫参"));
        self.view.label(cx, ids!(lbl_t0_title)).set_text(cx, tr(lang, "Tier-0 Coupled Solve", "Tier-0 多物理场求解"));
        self.view.button(cx, ids!(btn_reset_v1)).set_text(cx, tr(lang, "Load V1-6H", "加载 V1-6H"));
        let ph = tr(lang, "Filter params (7nm, sram, ssd, price, ecc)…", "搜索参数 (7nm、内存、价格、ECC)…");
        let mut si = self.view.text_input(cx, ids!(search_input));
        script_apply_eval!(cx, si, { empty_text: #(ph) });
    }

    pub fn sync_state(&mut self, cx: &mut Cx, st: &StudioState) {
        self.apply_theme(cx, st.layout.theme);
        self.apply_lang(cx, st.layout.lang);
        let lang = st.layout.lang;
        let p = &st.params;
        let base = st.baseline_params();
        self.last_limits = p.constraints.clone();
        self.last_memory = p.memory.clone();
        self.last_cost = p.cost.clone();
        self.last_quads = p.effective_rom_quadrants() as u32;
        self.last_default_logic_wfr = p.logic_node.wafer_cost_usd();
        self.last_default_rom_wfr = p.beol.wafer_cost_usd();

        let tag = format!(
            "{}|{}|{}|{}|{}|{:.0}|{:.0}|{:.1}|{:.2}|{:.0}|{:.0}|{:.0}|{:.1}|{}|{}|{:.0}|{}|{:.1}|{:.0}|{:.0}|{:.0}|{:.0}|{:.0}|{:.3}|{:.2}|{:.3}|{:.0}|{:.0}",
            p.model.id,
            p.effective_stack_layers(),
            p.effective_rom_quadrants(),
            p.logic_node.code(),
            p.base_area_mm2,
            p.effective_mac_count(),
            p.clock_mhz,
            p.effective_t_sink_c(),
            p.effective_vdd_v(),
            p.effective_volume_units(),
            p.constraints.max_bom_rmb,
            p.constraints.min_skydive_tps,
            p.constraints.max_bow_um,
            p.memory.sram_mb,
            p.memory.sdram_gb,
            p.memory.sdram_bw_gbs,
            p.memory.ssd_gb,
            p.memory.ssd_bw_gbs,
            p.memory.rom_weight_pct,
            p.memory.sdram_weight_pct,
            p.memory.ssd_weight_pct,
            p.effective_logic_wafer_usd(),
            p.effective_rom_wafer_usd(),
            p.cost.fx_rmb_per_usd,
            p.cost.sdram_usd_per_gb,
            p.cost.ssd_usd_per_gb,
            p.cost.pkg_substrate_usd,
            p.cost.board_bom_usd,
        );
        if !self.inputs_seeded || self.last_params_tag != tag {
            self.inputs_seeded = true;
            self.last_params_tag = tag;
            self.view.text_input(cx, ids!(in_stack_h)).set_text(cx, &format!("{}", p.effective_stack_layers()));
            self.view.text_input(cx, ids!(in_quads)).set_text(cx, &format!("{}", p.effective_rom_quadrants()));
            self.view.text_input(cx, ids!(in_base_area)).set_text(cx, &format!("{}", p.base_area_mm2));
            self.view.text_input(cx, ids!(in_mac_cnt)).set_text(cx, &format!("{:.0}", p.effective_mac_count()));
            self.view.text_input(cx, ids!(in_clk_mhz)).set_text(cx, &format!("{:.0}", p.clock_mhz));
            self.view.text_input(cx, ids!(in_rom_pct)).set_text(cx, &format!("{:.0}", p.memory.rom_weight_pct));
            self.view.text_input(cx, ids!(in_sdram_pct)).set_text(cx, &format!("{:.0}", p.memory.sdram_weight_pct));
            self.view.text_input(cx, ids!(in_ssd_pct)).set_text(cx, &format!("{:.0}", p.memory.ssd_weight_pct));
            self.view.text_input(cx, ids!(in_sdram_gb)).set_text(cx, &format!("{}", p.memory.sdram_gb));
            self.view.text_input(cx, ids!(in_sdram_bw)).set_text(cx, &format!("{:.0}", p.memory.sdram_bw_gbs));
            self.view.text_input(cx, ids!(in_ssd_gb)).set_text(cx, &format!("{}", p.memory.ssd_gb));
            self.view.text_input(cx, ids!(in_ssd_bw)).set_text(cx, &format!("{:.1}", p.memory.ssd_bw_gbs));
            self.view.text_input(cx, ids!(in_tsink)).set_text(cx, &format!("{:.1}", p.effective_t_sink_c()));
            self.view.text_input(cx, ids!(in_vdd)).set_text(cx, &format!("{:.2}", p.effective_vdd_v()));
            self.view.text_input(cx, ids!(in_volume)).set_text(cx, &format!("{:.0}", p.effective_volume_units()));
            self.view.text_input(cx, ids!(in_wfr_logic)).set_text(cx, &format!("{:.0}", p.effective_logic_wafer_usd()));
            self.view.text_input(cx, ids!(in_wfr_rom)).set_text(cx, &format!("{:.0}", p.effective_rom_wafer_usd()));
            self.view.text_input(cx, ids!(in_fx)).set_text(cx, &format!("{:.3}", p.cost.fx_rmb_per_usd));
            self.view.text_input(cx, ids!(in_sdram_px)).set_text(cx, &format!("{:.2}", p.cost.sdram_usd_per_gb));
            self.view.text_input(cx, ids!(in_ssd_px)).set_text(cx, &format!("{:.3}", p.cost.ssd_usd_per_gb));
            self.view.text_input(cx, ids!(in_pkg_px)).set_text(cx, &format!("{:.0}", p.cost.pkg_substrate_usd));
            self.view.text_input(cx, ids!(in_brd_px)).set_text(cx, &format!("{:.0}", p.cost.board_bom_usd));
            self.view.text_input(cx, ids!(in_lim_bom)).set_text(cx, &format!("{:.0}", p.constraints.max_bom_rmb));
            self.view.text_input(cx, ids!(in_lim_tps)).set_text(cx, &format!("{:.0}", p.constraints.min_skydive_tps));
            self.view.text_input(cx, ids!(in_lim_bow)).set_text(cx, &format!("{:.1}", p.constraints.max_bow_um));
            self.view.text_input(cx, ids!(in_lim_ttft)).set_text(cx, &format!("{:.0}", p.constraints.max_ttft_ms));
            self.view.text_input(cx, ids!(in_lim_ecc)).set_text(cx, &format!("{:.2}", p.constraints.min_ecc_yield_pct));
            self.view.text_input(cx, ids!(in_lim_dt)).set_text(cx, &format!("{:.1}", p.constraints.max_dt_c));
            self.view.text_input(cx, ids!(in_lim_ir)).set_text(cx, &format!("{:.0}", p.constraints.max_ir_mv));
        }

        let node_diffs = [
            p.model.id != base.model.id || p.quant != base.quant,
            p.effective_stack_layers() != base.effective_stack_layers()
                || p.effective_rom_quadrants() != base.effective_rom_quadrants()
                || p.beol != base.beol
                || p.via_only_rom != base.via_only_rom,
            p.logic_node != base.logic_node
                || p.base_area_mm2 != base.base_area_mm2
                || (p.effective_mac_count() - base.effective_mac_count()).abs() > 1.0
                || (p.clock_mhz - base.clock_mhz).abs() > 1.0,
            p.skydive != base.skydive || p.context != base.context || p.mtp_enabled != base.mtp_enabled,
            p.ecc != base.ecc || p.tsv != base.tsv || p.uep != base.uep,
            p.corner != base.corner
                || p.t_sink_override_c != base.t_sink_override_c
                || p.vdd_override_v != base.vdd_override_v,
            (p.effective_volume_units() - base.effective_volume_units()).abs() > 1.0
                || p.bonding != base.bonding
                || p.cost != base.cost,
            p.constraints != base.constraints,
            p.memory != base.memory,
        ];

        let q = st.param_search.trim().to_ascii_lowercase();
        self.view.button(cx, ids!(btn_clear_search)).set_visible(cx, !q.is_empty());

        let grps = [
            (ids!(grp_0), ids!(hdr_0), ids!(body_0)),
            (ids!(grp_1), ids!(hdr_1), ids!(body_1)),
            (ids!(grp_2), ids!(hdr_2), ids!(body_2)),
            (ids!(grp_3), ids!(hdr_3), ids!(body_3)),
            (ids!(grp_4), ids!(hdr_4), ids!(body_4)),
            (ids!(grp_5), ids!(hdr_5), ids!(body_5)),
            (ids!(grp_6), ids!(hdr_6), ids!(body_6)),
            (ids!(grp_7), ids!(hdr_7), ids!(body_7)),
            (ids!(grp_8), ids!(hdr_8), ids!(body_8)),
        ];
        for (idx, (g_id, h_id, b_id)) in grps.iter().enumerate() {
            let (title_en, title_zh, kw) = NODE_META[idx];
            let title = tr(lang, title_en, title_zh);
            let matches = q.is_empty()
                || title_en.to_ascii_lowercase().contains(&q)
                || title_zh.contains(&q)
                || kw.contains(&q);
            self.view.view(cx, *g_id).set_visible(cx, matches);
            let is_open = if !q.is_empty() { matches } else { st.tree_expanded[idx] };
            self.view.view(cx, *b_id).set_visible(cx, is_open);
            let caret = if is_open { "▾" } else { "▸" };
            let mut hbtn = self.view.button(cx, *h_id);
            hbtn.set_text(cx, &format!("{}  {}", caret, title));
            let open_f = if is_open { 1.0 } else { 0.0 };
            let diff_f = if node_diffs[idx] { 1.0 } else { 0.0 };
            script_apply_eval!(cx, hbtn, {
                draw_bg +: { is_open: #(open_f), has_diff: #(diff_f) }
                draw_text +: { is_open: #(open_f) }
            });
        }

        let (f_rom, f_ram, f_ssd) = p.memory.normalized_weight_fractions();
        self.view.label(cx, ids!(val_model)).set_text(cx, &format!("{} · {}L", p.model.name, p.model.num_layers));
        let q_bits = match p.quant {
            QuantProfile::Q1PureW4 => "4.0b",
            QuantProfile::Q2Qat45 => "4.5b QAT",
            QuantProfile::Q3Qat50 => "5.0b",
            QuantProfile::Q4W8 => "8.0b",
            QuantProfile::Q5W8Slim => "8b Slim",
        };
        self.view.label(cx, ids!(val_quant)).set_text(cx, &format!("{} ({q_bits}) · {:.1}GB", p.quant.code(), st.sol.tile.model_req_gb));
        self.view.label(cx, ids!(val_stack)).set_text(
            cx,
            &format!("{}×{} · {} {}", p.effective_rom_quadrants(), p.effective_stack_code(), p.effective_n_dies(), tr(lang, "dies", "裸片")),
        );
        self.view.label(cx, ids!(val_beol)).set_text(cx, &format!("{} ({:.0}nm{})", p.beol.code(), p.beol.min_pitch_nm(), tr(lang, " pitch", "节距")));
        self.view.label(cx, ids!(val_via)).set_text(cx, if p.via_only_rom { tr(lang, "Via-Only · 1× NRE", "单通孔 · 1×省NRE") } else { tr(lang, "Multi-M · 2× NRE", "多层 · 2×NRE") });
        self.view.label(cx, ids!(val_lnode)).set_text(cx, &format!("{} · ${:.0}", p.logic_node.code(), p.effective_logic_wafer_usd()));
        self.view.label(cx, ids!(val_base)).set_text(cx, &format!("{} mm²{}", p.base_area_mm2, if st.sol.tile.tile_fit_ok { "" } else { " ⚠" }));
        self.view.label(cx, ids!(val_mac)).set_text(cx, &format!("{} @ {:.0}MHz", p.effective_mac_label(), p.clock_mhz));
        self.view.label(cx, ids!(val_mem_split)).set_text(cx, &format!("{:.0}/{:.0}/{:.0}%", f_rom * 100.0, f_ram * 100.0, f_ssd * 100.0));
        self.view.label(cx, ids!(val_sram)).set_text(cx, &format!("{}M · {:.0}mm²", p.memory.sram_mb, p.effective_sram_area_mm2()));
        self.view.label(cx, ids!(val_ext_mem)).set_text(cx, &format!("{}G@{:.0} · {}G SSD", p.memory.sdram_gb, p.memory.sdram_bw_gbs, p.memory.ssd_gb));
        self.view.label(cx, ids!(val_fps)).set_text(cx, &format!("{} · {:.1}W", p.skydive.code(), st.sol.timing.p_chip_burst_w));
        self.view.label(cx, ids!(val_ctx)).set_text(cx, &format!("{} · {}", p.context.code(), if p.mtp_enabled { "MTP 1.5×" } else { "1.0×" }));
        self.view.label(cx, ids!(val_ecc)).set_text(cx, &format!("{} · {:.1}%", p.ecc.code(), st.sol.ecc.overhead_pct));
        self.view.label(cx, ids!(val_tsv)).set_text(cx, &format!("{} · {}", p.tsv.code(), if p.uep == UepPlacement::CoolSramPerimeter { tr(lang, "Cool", "外圈冷区") } else { tr(lang, "Core", "核心区") }));
        self.view.label(cx, ids!(val_corner)).set_text(cx, &format!("{:.0}°C · {:.2}V", p.effective_t_sink_c(), p.effective_vdd_v()));
        self.view.label(cx, ids!(val_vol)).set_text(cx, &format!("{} · ¥{:.0}/u", p.effective_volume_label(), st.sol.econ.nre_amort_rmb));
        self.view.label(cx, ids!(val_bond)).set_text(cx, p.bonding.code());
        self.view.label(cx, ids!(t0_ms_lbl)).set_text(cx, &format!("{:.2} ms", st.sol.total_solve_us as f64 / 1000.0));

        self.view.button(cx, ids!(btn_axis_x)).set_text(cx, &format!("X: {} ↻", pareto_axis_short(lang, st.sweep_config.x_axis)));
        self.view.button(cx, ids!(btn_axis_y)).set_text(cx, &format!("Y: {} ↻", pareto_axis_short(lang, st.sweep_config.y_axis)));

        Self::set_seg(cx, self.view.button(cx, ids!(p_q1)), p.quant == QuantProfile::Q1PureW4);
        Self::set_seg(cx, self.view.button(cx, ids!(p_q2)), p.quant == QuantProfile::Q2Qat45);
        Self::set_seg(cx, self.view.button(cx, ids!(p_q3)), p.quant == QuantProfile::Q3Qat50);
        Self::set_seg(cx, self.view.button(cx, ids!(p_q4)), p.quant == QuantProfile::Q4W8);
        Self::set_seg(cx, self.view.button(cx, ids!(p_q5)), p.quant == QuantProfile::Q5W8Slim);

        let eff_h = p.effective_stack_layers();
        Self::set_seg(cx, self.view.button(cx, ids!(p_2h)), eff_h == 2);
        Self::set_seg(cx, self.view.button(cx, ids!(p_3h)), eff_h == 3);
        Self::set_seg(cx, self.view.button(cx, ids!(p_4h)), eff_h == 4);
        Self::set_seg(cx, self.view.button(cx, ids!(p_6h)), eff_h == 6);
        Self::set_seg(cx, self.view.button(cx, ids!(p_8h)), eff_h == 8);

        Self::set_seg(cx, self.view.button(cx, ids!(p_7a)), p.beol == BeolProfile::B7A);
        Self::set_seg(cx, self.view.button(cx, ids!(p_14b)), p.beol == BeolProfile::B14Custom);
        Self::set_seg(cx, self.view.button(cx, ids!(p_14b2)), p.beol == BeolProfile::B14B2);
        Self::set_seg(cx, self.view.button(cx, ids!(p_14c)), p.beol == BeolProfile::B14C);
        Self::set_seg(cx, self.view.button(cx, ids!(p_14d)), p.beol == BeolProfile::B14D);
        Self::set_seg(cx, self.view.button(cx, ids!(p_20d)), p.beol == BeolProfile::B20D);
        Self::set_seg(cx, self.view.button(cx, ids!(p_28e)), p.beol == BeolProfile::B28E);

        Self::set_seg(cx, self.view.button(cx, ids!(p_via_on)), p.via_only_rom);
        Self::set_seg(cx, self.view.button(cx, ids!(p_via_off)), !p.via_only_rom);

        Self::set_seg(cx, self.view.button(cx, ids!(p_n7)), p.logic_node == LogicNode::N7);
        Self::set_seg(cx, self.view.button(cx, ids!(p_n14)), p.logic_node == LogicNode::N14);
        Self::set_seg(cx, self.view.button(cx, ids!(p_n20)), p.logic_node == LogicNode::N20);
        Self::set_seg(cx, self.view.button(cx, ids!(p_n28)), p.logic_node == LogicNode::N28);

        Self::set_seg(cx, self.view.button(cx, ids!(p_a400)), p.base_area_mm2 == 400);
        Self::set_seg(cx, self.view.button(cx, ids!(p_a450)), p.base_area_mm2 == 450);
        Self::set_seg(cx, self.view.button(cx, ids!(p_a500)), p.base_area_mm2 == 500);

        Self::set_seg(cx, self.view.button(cx, ids!(p_m4k)), p.mac_count_override.is_none() && p.mac == MacArray::Mac4K);
        Self::set_seg(cx, self.view.button(cx, ids!(p_m8k)), p.mac_count_override.is_none() && p.mac == MacArray::Mac8K);
        Self::set_seg(cx, self.view.button(cx, ids!(p_m12k)), p.mac_count_override.is_none() && p.mac == MacArray::Mac12K);
        Self::set_seg(cx, self.view.button(cx, ids!(p_m16k)), p.mac_count_override.is_none() && p.mac == MacArray::Mac16K);

        Self::set_seg(cx, self.view.button(cx, ids!(p_mem_100)), (f_rom - 1.0).abs() < 0.01);
        Self::set_seg(cx, self.view.button(cx, ids!(p_mem_80_20)), (f_rom - 0.80).abs() < 0.02 && (f_ram - 0.20).abs() < 0.02);
        Self::set_seg(cx, self.view.button(cx, ids!(p_mem_70_20_10)), (f_rom - 0.70).abs() < 0.02 && (f_ssd - 0.10).abs() < 0.02);

        Self::set_seg(cx, self.view.button(cx, ids!(p_sr64)), p.memory.sram_mb == 64);
        Self::set_seg(cx, self.view.button(cx, ids!(p_sr128)), p.memory.sram_mb == 128);
        Self::set_seg(cx, self.view.button(cx, ids!(p_sr256)), p.memory.sram_mb == 256);
        Self::set_seg(cx, self.view.button(cx, ids!(p_sr512)), p.memory.sram_mb == 512);

        Self::set_seg(cx, self.view.button(cx, ids!(p_f1)), p.skydive == SkydiveFps::Fps1);
        Self::set_seg(cx, self.view.button(cx, ids!(p_f2)), p.skydive == SkydiveFps::Fps2);
        Self::set_seg(cx, self.view.button(cx, ids!(p_f5)), p.skydive == SkydiveFps::Fps5);

        Self::set_seg(cx, self.view.button(cx, ids!(p_c32)), p.context == ContextLen::Ctx32K);
        Self::set_seg(cx, self.view.button(cx, ids!(p_c128)), p.context == ContextLen::Ctx128K);
        Self::set_seg(cx, self.view.button(cx, ids!(p_mtp)), p.mtp_enabled);

        Self::set_seg(cx, self.view.button(cx, ids!(p_sec)), p.ecc == EccScheme::SecdedG32);
        Self::set_seg(cx, self.view.button(cx, ids!(p_bch4)), p.ecc == EccScheme::Bch512T4);
        Self::set_seg(cx, self.view.button(cx, ids!(p_bch6)), p.ecc == EccScheme::Bch512T6);

        Self::set_seg(cx, self.view.button(cx, ids!(p_cent)), p.tsv == TsvTopology::Central);
        Self::set_seg(cx, self.view.button(cx, ids!(p_semi)), p.tsv == TsvTopology::SemiDist);
        Self::set_seg(cx, self.view.button(cx, ids!(p_d16)), p.tsv == TsvTopology::Dist16);
        Self::set_seg(cx, self.view.button(cx, ids!(p_uep)), p.uep == UepPlacement::CoolSramPerimeter);

        Self::set_seg(cx, self.view.button(cx, ids!(p_tt)), p.corner == PvtCorner::Tt55);
        Self::set_seg(cx, self.view.button(cx, ids!(p_ss)), p.corner == PvtCorner::Ss85);
        Self::set_seg(cx, self.view.button(cx, ids!(p_ff)), p.corner == PvtCorner::Ff25);

        Self::set_seg(cx, self.view.button(cx, ids!(p_v1k)), p.volume_override.is_none() && p.volume == VolumeTier::V1K);
        Self::set_seg(cx, self.view.button(cx, ids!(p_v5k)), p.volume_override.is_none() && p.volume == VolumeTier::V5K);
        Self::set_seg(cx, self.view.button(cx, ids!(p_v10k)), p.volume_override.is_none() && p.volume == VolumeTier::V10K);
        Self::set_seg(cx, self.view.button(cx, ids!(p_v50k)), p.volume_override.is_none() && p.volume == VolumeTier::V50K);
        Self::set_seg(cx, self.view.button(cx, ids!(p_v100k)), p.volume_override.is_none() && p.volume == VolumeTier::V100K);

        Self::set_seg(cx, self.view.button(cx, ids!(p_b2)), p.bonding == BondingTier::HighVol2);
        Self::set_seg(cx, self.view.button(cx, ids!(p_b6)), p.bonding == BondingTier::MidVol6);
        Self::set_seg(cx, self.view.button(cx, ids!(p_b10)), p.bonding == BondingTier::LowVol10);

        Self::set_seg(cx, self.view.button(cx, ids!(sw_3h)), st.sweep_config.stacks.contains(&StackHeight::H3));
        Self::set_seg(cx, self.view.button(cx, ids!(sw_4h)), st.sweep_config.stacks.contains(&StackHeight::H4));
        Self::set_seg(cx, self.view.button(cx, ids!(sw_6h)), st.sweep_config.stacks.contains(&StackHeight::H6));

        self.view.redraw(cx);
    }

    /// True when ANY TextInput inside ParamTree currently holds keyboard focus (prevents single-key shortcuts from hijacking numeric edits!).
    pub fn has_text_focus(&self, cx: &Cx) -> bool {
        let all_inputs: [&[LiveId]; 30] = [
            ids!(search_input),
            ids!(in_stack_h),
            ids!(in_quads),
            ids!(in_base_area),
            ids!(in_mac_cnt),
            ids!(in_clk_mhz),
            ids!(in_rom_pct),
            ids!(in_sdram_pct),
            ids!(in_ssd_pct),
            ids!(in_sdram_gb),
            ids!(in_sdram_bw),
            ids!(in_ssd_gb),
            ids!(in_ssd_bw),
            ids!(in_tsink),
            ids!(in_vdd),
            ids!(in_volume),
            ids!(in_wfr_logic),
            ids!(in_wfr_rom),
            ids!(in_fx),
            ids!(in_sdram_px),
            ids!(in_ssd_px),
            ids!(in_pkg_px),
            ids!(in_brd_px),
            ids!(in_lim_bom),
            ids!(in_lim_tps),
            ids!(in_lim_bow),
            ids!(in_lim_ttft),
            ids!(in_lim_ecc),
            ids!(in_lim_dt),
            ids!(in_lim_ir),
        ];
        all_inputs
            .iter()
            .any(|id| cx.has_key_focus(self.view.text_input(cx, *id).area()))
    }

    pub fn collect_rects(&self, cx: &Cx, out: &mut BTreeMap<String, crate::ux_probe::ControlSnapshot>) {
        let items: [(&str, &[LiveId]); 32] = [
            ("tree_exp_all", ids!(btn_exp_all)),
            ("tree_col_all", ids!(btn_col_all)),
            ("tree_search", ids!(search_input)),
            ("tree_clear_search", ids!(btn_clear_search)),
            ("tree_hdr_0", ids!(hdr_0)),
            ("tree_hdr_1", ids!(hdr_1)),
            ("tree_hdr_2", ids!(hdr_2)),
            ("tree_hdr_3", ids!(hdr_3)),
            ("tree_hdr_4", ids!(hdr_4)),
            ("tree_hdr_5", ids!(hdr_5)),
            ("tree_hdr_6", ids!(hdr_6)),
            ("tree_hdr_7", ids!(hdr_7)),
            ("tree_hdr_8", ids!(hdr_8)),
            ("tree_switch_model", ids!(btn_switch_model)),
            ("p_q2", ids!(p_q2)),
            ("p_4h", ids!(p_4h)),
            ("p_6h", ids!(p_6h)),
            ("p_7a", ids!(p_7a)),
            ("p_20d", ids!(p_20d)),
            ("p_via_off", ids!(p_via_off)),
            ("p_n7", ids!(p_n7)),
            ("in_base_area", ids!(in_base_area)),
            ("btn_set_area", ids!(btn_set_area)),
            ("btn_apply_mem", ids!(btn_apply_mem)),
            ("btn_apply_cost", ids!(btn_apply_cost)),
            ("p_ss", ids!(p_ss)),
            ("p_tt", ids!(p_tt)),
            ("in_lim_bom", ids!(in_lim_bom)),
            ("btn_apply_limits", ids!(btn_apply_limits)),
            ("btn_axis_x", ids!(btn_axis_x)),
            ("btn_axis_y", ids!(btn_axis_y)),
            ("btn_run_sweep", ids!(btn_run_sweep)),
        ];
        for (name, id) in items {
            let w = self.view.widget(cx, id);
            let r = w.area().rect(cx);
            out.insert(
                name.to_string(),
                crate::ux_probe::ControlSnapshot {
                    rect: crate::ux_probe::rect_arr(r),
                    visible: r.size.x > 1.0 && r.size.y > 1.0,
                },
            );
        }
        // Keep btn_reset_v1 in probe map too
        let w = self.view.widget(cx, ids!(btn_reset_v1));
        let r = w.area().rect(cx);
        out.insert(
            "btn_reset_v1".to_string(),
            crate::ux_probe::ControlSnapshot {
                rect: crate::ux_probe::rect_arr(r),
                visible: r.size.x > 1.0 && r.size.y > 1.0,
            },
        );
    }
}

impl Widget for ParamTree {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        self.view.handle_event(cx, event, scope);
        let Event::Actions(actions) = event else {
            return;
        };
        let uid = self.widget_uid();

        if let Some(txt) = self.view.text_input(cx, ids!(search_input)).changed(actions) {
            cx.widget_action(uid, ParamTreeAction::SearchChanged(txt));
        }
        if self.view.button(cx, ids!(btn_clear_search)).clicked(actions) {
            self.view.text_input(cx, ids!(search_input)).set_text(cx, "");
            cx.widget_action(uid, ParamTreeAction::SearchChanged(String::new()));
        }
        if self.view.button(cx, ids!(btn_hide_insp)).clicked(actions) {
            cx.widget_action(uid, ParamTreeAction::HideInspector);
        }
        if self.view.button(cx, ids!(btn_exp_all)).clicked(actions) {
            cx.widget_action(uid, ParamTreeAction::ExpandAll);
        }
        if self.view.button(cx, ids!(btn_col_all)).clicked(actions) {
            cx.widget_action(uid, ParamTreeAction::CollapseAll);
        }
        if self.view.button(cx, ids!(btn_switch_model)).clicked(actions) {
            cx.widget_action(uid, ParamTreeAction::OpenModelModal);
        }

        let hdrs = [
            ids!(hdr_0), ids!(hdr_1), ids!(hdr_2), ids!(hdr_3),
            ids!(hdr_4), ids!(hdr_5), ids!(hdr_6), ids!(hdr_7),
            ids!(hdr_8),
        ];
        for (i, h) in hdrs.iter().enumerate() {
            if self.view.button(cx, *h).clicked(actions) {
                cx.widget_action(uid, ParamTreeAction::ToggleNode(i));
            }
        }

        if self.view.button(cx, ids!(p_q1)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::SetQuant(QuantProfile::Q1PureW4)); }
        if self.view.button(cx, ids!(p_q2)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::SetQuant(QuantProfile::Q2Qat45)); }
        if self.view.button(cx, ids!(p_q3)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::SetQuant(QuantProfile::Q3Qat50)); }
        if self.view.button(cx, ids!(p_q4)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::SetQuant(QuantProfile::Q4W8)); }
        if self.view.button(cx, ids!(p_q5)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::SetQuant(QuantProfile::Q5W8Slim)); }

        if self.view.button(cx, ids!(p_2h)).clicked(actions) {
            cx.widget_action(uid, ParamTreeAction::SetCustomStack { layers: Some(2), quadrants: self.last_quads.clamp(1, 4) });
        }
        if self.view.button(cx, ids!(p_3h)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::SetStack(StackHeight::H3)); }
        if self.view.button(cx, ids!(p_4h)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::SetStack(StackHeight::H4)); }
        if self.view.button(cx, ids!(p_6h)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::SetStack(StackHeight::H6)); }
        if self.view.button(cx, ids!(p_8h)).clicked(actions) {
            cx.widget_action(uid, ParamTreeAction::SetCustomStack { layers: Some(8), quadrants: self.last_quads.clamp(1, 4) });
        }
        let stk_ret = self.view.text_input(cx, ids!(in_stack_h)).returned(actions).is_some()
            || self.view.text_input(cx, ids!(in_quads)).returned(actions).is_some();
        if self.view.button(cx, ids!(btn_set_stack)).clicked(actions) || stk_ret {
            let layers = self.view.text_input(cx, ids!(in_stack_h)).text().trim().trim_end_matches(|c: char| c == 'h' || c == 'H').parse::<u32>().ok().map(|v| v.clamp(1, 12));
            let quads = self.view.text_input(cx, ids!(in_quads)).text().trim().parse::<u32>().unwrap_or(self.last_quads.clamp(1, 4)).clamp(1, 4);
            cx.widget_action(uid, ParamTreeAction::SetCustomStack { layers, quadrants: quads });
        }

        if self.view.button(cx, ids!(p_7a)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::SetBeol(BeolProfile::B7A)); }
        if self.view.button(cx, ids!(p_14b)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::SetBeol(BeolProfile::B14Custom)); }
        if self.view.button(cx, ids!(p_14b2)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::SetBeol(BeolProfile::B14B2)); }
        if self.view.button(cx, ids!(p_14c)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::SetBeol(BeolProfile::B14C)); }
        if self.view.button(cx, ids!(p_14d)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::SetBeol(BeolProfile::B14D)); }
        if self.view.button(cx, ids!(p_20d)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::SetBeol(BeolProfile::B20D)); }
        if self.view.button(cx, ids!(p_28e)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::SetBeol(BeolProfile::B28E)); }

        if self.view.button(cx, ids!(p_via_on)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::SetViaOnly(true)); }
        if self.view.button(cx, ids!(p_via_off)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::SetViaOnly(false)); }

        if self.view.button(cx, ids!(p_n7)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::SetLogicNode(LogicNode::N7)); }
        if self.view.button(cx, ids!(p_n14)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::SetLogicNode(LogicNode::N14)); }
        if self.view.button(cx, ids!(p_n20)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::SetLogicNode(LogicNode::N20)); }
        if self.view.button(cx, ids!(p_n28)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::SetLogicNode(LogicNode::N28)); }

        if self.view.button(cx, ids!(p_a400)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::SetBaseArea(400)); }
        if self.view.button(cx, ids!(p_a450)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::SetBaseArea(450)); }
        if self.view.button(cx, ids!(p_a500)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::SetBaseArea(500)); }
        let area_ret = self.view.text_input(cx, ids!(in_base_area)).returned(actions).is_some();
        if self.view.button(cx, ids!(btn_set_area)).clicked(actions) || area_ret {
            if let Ok(v) = self.view.text_input(cx, ids!(in_base_area)).text().trim().parse::<u32>() {
                cx.widget_action(uid, ParamTreeAction::SetBaseArea(v.clamp(200, 800)));
            }
        }

        if self.view.button(cx, ids!(p_m4k)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::SetMac(MacArray::Mac4K)); }
        if self.view.button(cx, ids!(p_m8k)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::SetMac(MacArray::Mac8K)); }
        if self.view.button(cx, ids!(p_m12k)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::SetMac(MacArray::Mac12K)); }
        if self.view.button(cx, ids!(p_m16k)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::SetMac(MacArray::Mac16K)); }
        let comp_ret = self.view.text_input(cx, ids!(in_mac_cnt)).returned(actions).is_some()
            || self.view.text_input(cx, ids!(in_clk_mhz)).returned(actions).is_some();
        if self.view.button(cx, ids!(btn_set_comp)).clicked(actions) || comp_ret {
            let macs = self.view.text_input(cx, ids!(in_mac_cnt)).text().trim().parse::<u32>().ok().map(|v| v.clamp(2048, 65536));
            let clk = self.view.text_input(cx, ids!(in_clk_mhz)).text().trim().parse::<f64>().unwrap_or(800.0).clamp(400.0, 2200.0);
            cx.widget_action(uid, ParamTreeAction::SetCustomCompute { macs, clock_mhz: clk });
        }

        // Memory Hierarchy (ROM/SRAM/SDRAM/SSD) quick presets & custom apply
        if self.view.button(cx, ids!(p_mem_100)).clicked(actions) {
            let mut m = self.last_memory.clone();
            m.rom_weight_pct = 100.0;
            m.sdram_weight_pct = 0.0;
            m.ssd_weight_pct = 0.0;
            cx.widget_action(uid, ParamTreeAction::SetMemoryHierarchy(m));
        }
        if self.view.button(cx, ids!(p_mem_80_20)).clicked(actions) {
            let mut m = self.last_memory.clone();
            m.rom_weight_pct = 80.0;
            m.sdram_weight_pct = 20.0;
            m.ssd_weight_pct = 0.0;
            if m.sdram_gb < 16 { m.sdram_gb = 32; }
            cx.widget_action(uid, ParamTreeAction::SetMemoryHierarchy(m));
        }
        if self.view.button(cx, ids!(p_mem_70_20_10)).clicked(actions) {
            let mut m = self.last_memory.clone();
            m.rom_weight_pct = 70.0;
            m.sdram_weight_pct = 20.0;
            m.ssd_weight_pct = 10.0;
            if m.sdram_gb < 16 { m.sdram_gb = 32; }
            if m.ssd_gb == 0 { m.ssd_gb = 256; }
            cx.widget_action(uid, ParamTreeAction::SetMemoryHierarchy(m));
        }
        for (btn_id, mb) in [
            (ids!(p_sr64), 64u32),
            (ids!(p_sr128), 128),
            (ids!(p_sr256), 256),
            (ids!(p_sr512), 512),
        ] {
            if self.view.button(cx, btn_id).clicked(actions) {
                let mut m = self.last_memory.clone();
                m.sram_mb = mb;
                cx.widget_action(uid, ParamTreeAction::SetMemoryHierarchy(m));
            }
        }
        let mem_ret = self.view.text_input(cx, ids!(in_rom_pct)).returned(actions).is_some()
            || self.view.text_input(cx, ids!(in_sdram_pct)).returned(actions).is_some()
            || self.view.text_input(cx, ids!(in_ssd_pct)).returned(actions).is_some()
            || self.view.text_input(cx, ids!(in_sdram_gb)).returned(actions).is_some()
            || self.view.text_input(cx, ids!(in_sdram_bw)).returned(actions).is_some()
            || self.view.text_input(cx, ids!(in_ssd_gb)).returned(actions).is_some()
            || self.view.text_input(cx, ids!(in_ssd_bw)).returned(actions).is_some();
        if self.view.button(cx, ids!(btn_apply_mem)).clicked(actions) || mem_ret {
            let mut m = self.last_memory.clone();
            if let Ok(v) = self.view.text_input(cx, ids!(in_rom_pct)).text().trim().parse::<f64>() { m.rom_weight_pct = v.clamp(0.0, 100.0); }
            if let Ok(v) = self.view.text_input(cx, ids!(in_sdram_pct)).text().trim().parse::<f64>() { m.sdram_weight_pct = v.clamp(0.0, 100.0); }
            if let Ok(v) = self.view.text_input(cx, ids!(in_ssd_pct)).text().trim().parse::<f64>() { m.ssd_weight_pct = v.clamp(0.0, 100.0); }
            if let Ok(v) = self.view.text_input(cx, ids!(in_sdram_gb)).text().trim().parse::<u32>() { m.sdram_gb = v.clamp(0, 512); }
            if let Ok(v) = self.view.text_input(cx, ids!(in_sdram_bw)).text().trim().parse::<f64>() { m.sdram_bw_gbs = v.clamp(10.0, 2048.0); }
            if let Ok(v) = self.view.text_input(cx, ids!(in_ssd_gb)).text().trim().parse::<u32>() { m.ssd_gb = v.clamp(0, 8192); }
            if let Ok(v) = self.view.text_input(cx, ids!(in_ssd_bw)).text().trim().parse::<f64>() { m.ssd_bw_gbs = v.clamp(0.5, 64.0); }
            cx.widget_action(uid, ParamTreeAction::SetMemoryHierarchy(m));
        }

        if self.view.button(cx, ids!(p_f1)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::SetFps(SkydiveFps::Fps1)); }
        if self.view.button(cx, ids!(p_f2)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::SetFps(SkydiveFps::Fps2)); }
        if self.view.button(cx, ids!(p_f5)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::SetFps(SkydiveFps::Fps5)); }
        if self.view.button(cx, ids!(p_c32)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::SetContext(ContextLen::Ctx32K)); }
        if self.view.button(cx, ids!(p_c128)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::SetContext(ContextLen::Ctx128K)); }
        if self.view.button(cx, ids!(p_mtp)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::ToggleMtp); }

        if self.view.button(cx, ids!(p_sec)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::SetEcc(EccScheme::SecdedG32)); }
        if self.view.button(cx, ids!(p_bch4)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::SetEcc(EccScheme::Bch512T4)); }
        if self.view.button(cx, ids!(p_bch6)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::SetEcc(EccScheme::Bch512T6)); }
        if self.view.button(cx, ids!(p_cent)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::SetTsv(TsvTopology::Central)); }
        if self.view.button(cx, ids!(p_semi)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::SetTsv(TsvTopology::SemiDist)); }
        if self.view.button(cx, ids!(p_d16)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::SetTsv(TsvTopology::Dist16)); }
        if self.view.button(cx, ids!(p_uep)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::ToggleUep); }

        if self.view.button(cx, ids!(p_tt)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::SetCorner(PvtCorner::Tt55)); }
        if self.view.button(cx, ids!(p_ss)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::SetCorner(PvtCorner::Ss85)); }
        if self.view.button(cx, ids!(p_ff)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::SetCorner(PvtCorner::Ff25)); }
        let pvt_ret = self.view.text_input(cx, ids!(in_tsink)).returned(actions).is_some()
            || self.view.text_input(cx, ids!(in_vdd)).returned(actions).is_some();
        if self.view.button(cx, ids!(btn_set_pvt)).clicked(actions) || pvt_ret {
            let t_sink = self.view.text_input(cx, ids!(in_tsink)).text().trim().parse::<f64>().ok().map(|v| v.clamp(10.0, 115.0));
            let vdd = self.view.text_input(cx, ids!(in_vdd)).text().trim().parse::<f64>().ok().map(|v| v.clamp(0.60, 1.05));
            cx.widget_action(uid, ParamTreeAction::SetCustomPvt { t_sink, vdd });
        }

        if self.view.button(cx, ids!(p_v1k)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::SetVolume(VolumeTier::V1K)); }
        if self.view.button(cx, ids!(p_v5k)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::SetVolume(VolumeTier::V5K)); }
        if self.view.button(cx, ids!(p_v10k)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::SetVolume(VolumeTier::V10K)); }
        if self.view.button(cx, ids!(p_v50k)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::SetVolume(VolumeTier::V50K)); }
        if self.view.button(cx, ids!(p_v100k)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::SetVolume(VolumeTier::V100K)); }
        let vol_ret = self.view.text_input(cx, ids!(in_volume)).returned(actions).is_some();
        if self.view.button(cx, ids!(btn_set_vol)).clicked(actions) || vol_ret {
            let vol = self.view.text_input(cx, ids!(in_volume)).text().trim().parse::<u32>().ok().map(|v| v.clamp(500, 500_000));
            cx.widget_action(uid, ParamTreeAction::SetCustomVolume(vol));
        }
        if self.view.button(cx, ids!(p_b2)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::SetBonding(BondingTier::HighVol2)); }
        if self.view.button(cx, ids!(p_b6)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::SetBonding(BondingTier::MidVol6)); }
        if self.view.button(cx, ids!(p_b10)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::SetBonding(BondingTier::LowVol10)); }

        if self.view.button(cx, ids!(btn_reset_cost)).clicked(actions) {
            cx.widget_action(uid, ParamTreeAction::ResetCostModel);
        }
        let cost_ret = self.view.text_input(cx, ids!(in_wfr_logic)).returned(actions).is_some()
            || self.view.text_input(cx, ids!(in_wfr_rom)).returned(actions).is_some()
            || self.view.text_input(cx, ids!(in_fx)).returned(actions).is_some()
            || self.view.text_input(cx, ids!(in_sdram_px)).returned(actions).is_some()
            || self.view.text_input(cx, ids!(in_ssd_px)).returned(actions).is_some()
            || self.view.text_input(cx, ids!(in_pkg_px)).returned(actions).is_some()
            || self.view.text_input(cx, ids!(in_brd_px)).returned(actions).is_some();
        if self.view.button(cx, ids!(btn_apply_cost)).clicked(actions) || cost_ret {
            let mut c = self.last_cost.clone();
            if let Ok(v) = self.view.text_input(cx, ids!(in_wfr_logic)).text().trim().parse::<f64>() {
                let vc = v.clamp(500.0, 50_000.0);
                c.logic_wafer_usd_override = if (vc - self.last_default_logic_wfr).abs() > 0.5 { Some(vc) } else { None };
            }
            if let Ok(v) = self.view.text_input(cx, ids!(in_wfr_rom)).text().trim().parse::<f64>() {
                let vc = v.clamp(500.0, 50_000.0);
                c.rom_wafer_usd_override = if (vc - self.last_default_rom_wfr).abs() > 0.5 { Some(vc) } else { None };
            }
            if let Ok(v) = self.view.text_input(cx, ids!(in_fx)).text().trim().parse::<f64>() { c.fx_rmb_per_usd = v.clamp(1.0, 20.0); }
            if let Ok(v) = self.view.text_input(cx, ids!(in_sdram_px)).text().trim().parse::<f64>() { c.sdram_usd_per_gb = v.clamp(0.5, 50.0); }
            if let Ok(v) = self.view.text_input(cx, ids!(in_ssd_px)).text().trim().parse::<f64>() { c.ssd_usd_per_gb = v.clamp(0.01, 5.0); }
            if let Ok(v) = self.view.text_input(cx, ids!(in_pkg_px)).text().trim().parse::<f64>() { c.pkg_substrate_usd = v.clamp(5.0, 500.0); }
            if let Ok(v) = self.view.text_input(cx, ids!(in_brd_px)).text().trim().parse::<f64>() { c.board_bom_usd = v.clamp(20.0, 2000.0); }
            cx.widget_action(uid, ParamTreeAction::SetCostModel(c));
        }

        if self.view.button(cx, ids!(btn_reset_limits)).clicked(actions) {
            let def = ConstraintLimits::default();
            self.view.text_input(cx, ids!(in_lim_bom)).set_text(cx, &format!("{:.0}", def.max_bom_rmb));
            self.view.text_input(cx, ids!(in_lim_tps)).set_text(cx, &format!("{:.0}", def.min_skydive_tps));
            self.view.text_input(cx, ids!(in_lim_bow)).set_text(cx, &format!("{:.1}", def.max_bow_um));
            self.view.text_input(cx, ids!(in_lim_ttft)).set_text(cx, &format!("{:.0}", def.max_ttft_ms));
            self.view.text_input(cx, ids!(in_lim_ecc)).set_text(cx, &format!("{:.2}", def.min_ecc_yield_pct));
            self.view.text_input(cx, ids!(in_lim_dt)).set_text(cx, &format!("{:.1}", def.max_dt_c));
            self.view.text_input(cx, ids!(in_lim_ir)).set_text(cx, &format!("{:.0}", def.max_ir_mv));
            cx.widget_action(uid, ParamTreeAction::ApplyConstraints(def));
        }
        if self.view.button(cx, ids!(btn_apply_limits)).clicked(actions) {
            let mut lim = self.last_limits.clone();
            if let Ok(v) = self.view.text_input(cx, ids!(in_lim_bom)).text().trim().parse::<f64>() {
                lim.max_bom_rmb = v.clamp(1000.0, 50_000.0);
            }
            if let Ok(v) = self.view.text_input(cx, ids!(in_lim_tps)).text().trim().parse::<f64>() {
                lim.min_skydive_tps = v.clamp(50.0, 5000.0);
            }
            if let Ok(v) = self.view.text_input(cx, ids!(in_lim_bow)).text().trim().parse::<f64>() {
                lim.max_bow_um = v.clamp(1.0, 50.0);
            }
            if let Ok(v) = self.view.text_input(cx, ids!(in_lim_ttft)).text().trim().parse::<f64>() {
                lim.max_ttft_ms = v.clamp(50.0, 5000.0);
            }
            if let Ok(v) = self.view.text_input(cx, ids!(in_lim_ecc)).text().trim().parse::<f64>() {
                lim.min_ecc_yield_pct = v.clamp(90.0, 99.99);
            }
            if let Ok(v) = self.view.text_input(cx, ids!(in_lim_dt)).text().trim().parse::<f64>() {
                lim.max_dt_c = v.clamp(2.0, 30.0);
            }
            if let Ok(v) = self.view.text_input(cx, ids!(in_lim_ir)).text().trim().parse::<f64>() {
                lim.max_ir_mv = v.clamp(10.0, 80.0);
            }
            cx.widget_action(uid, ParamTreeAction::ApplyConstraints(lim));
        }
        if self.view.button(cx, ids!(btn_axis_x)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::CycleSweepXAxis); }
        if self.view.button(cx, ids!(btn_axis_y)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::CycleSweepYAxis); }
        if self.view.button(cx, ids!(sw_3h)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::ToggleSweepStack(StackHeight::H3)); }
        if self.view.button(cx, ids!(sw_4h)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::ToggleSweepStack(StackHeight::H4)); }
        if self.view.button(cx, ids!(sw_6h)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::ToggleSweepStack(StackHeight::H6)); }
        if self.view.button(cx, ids!(btn_run_sweep)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::RunCustomSweep); }

        if self.view.button(cx, ids!(btn_reset_v1)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::LoadV1Baseline); }
        if self.view.button(cx, ids!(btn_load_v2)).clicked(actions) { cx.widget_action(uid, ParamTreeAction::LoadCand01); }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        self.view.draw_walk(cx, scope, walk)
    }
}

impl ParamTreeRef {
    pub fn sync_state(&self, cx: &mut Cx, st: &StudioState) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.sync_state(cx, st);
        }
    }
    pub fn action(&self, actions: &Actions) -> ParamTreeAction {
        if let Some(item) = actions.find_widget_action(self.widget_uid()) {
            return item.cast();
        }
        ParamTreeAction::None
    }
    pub fn collect_rects(&self, cx: &Cx, out: &mut BTreeMap<String, crate::ux_probe::ControlSnapshot>) {
        if let Some(inner) = self.borrow() {
            inner.collect_rects(cx, out);
        }
    }
    pub fn has_text_focus(&self, cx: &Cx) -> bool {
        self.borrow().map(|inner| inner.has_text_focus(cx)).unwrap_or(false)
    }
}

pub fn next_pareto_axis(cur: ParetoAxisMetric) -> ParetoAxisMetric {
    let all = ParetoAxisMetric::ALL;
    let idx = all.iter().position(|&m| m == cur).unwrap_or(0);
    all[(idx + 1) % all.len()]
}
