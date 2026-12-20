//! Unified Workspace, Multi-Model, Profile & Project JSON Configuration Window (ROM-3D Studio v4).
//! Crisp 4-tab EDA workspace hub (`⌘O` / `⇧⌘S` / `Config` top-bar pill):
//! - Tab 0 (`1. Projects`): New, Save (`⌘S`), Save As, Open any `.romproj` from `projects/`.
//! - Tab 1 (`2. AI Models & HF`): Switch across built-in architectures + import HuggingFace `config.json`.
//! - Tab 2 (`3. Profiles & Diff`): Save named snapshots, Load, Delete, Export `.romparam.json`, A/B/C diff.
//! - Tab 3 (`4. Config (JSON)`): Full Project Parameter Configuration Window — load from JSON, edit ALL
//!   process/stack/memory/pricing/PVT/constraint parameters in one structured table, Apply live, and Save to JSON!

use crate::i18n::tr;
use crate::model::StudioState;
use crate::theme::{set_btn_light, set_input_light, set_label_light, set_view_light};
use makepad_widgets::*;
use rom_studio::physics::{
    solve_tier0_full, BeolProfile, ContextLen, DesignParams, EccScheme, LogicNode, MacArray,
    ModelArchitectureSpec, PvtCorner, QuantProfile, SkydiveFps, StackHeight, TsvTopology,
    UepPlacement, VolumeTier,
};
use rom_studio::workspace::{UiLang, UiTheme};
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Clone, Debug, Default, PartialEq)]
pub enum WorkspaceModalAction {
    #[default]
    None,
    Close,
    SelectTab(usize),
    NewProject(String),
    SaveProject,
    SaveProjectAs(String),
    OpenProject(PathBuf),
    SelectBuiltinModel(String),
    ImportModelFile(PathBuf),
    SaveProfile(String),
    LoadProfile(String),
    DeleteProfile(String),
    ExportProfileJson(String),
    LoadConfigJson(PathBuf),
    ApplyConfigParams {
        params: Box<DesignParams>,
        warnings: Vec<String>,
    },
    SaveConfigJson {
        params: Box<DesignParams>,
        path_or_name: String,
        warnings: Vec<String>,
    },
    ResetConfigDefaults,
}

script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*

    mod.widgets.WorkspaceModalBase = #(WorkspaceModal::register_widget(vm))

    let ItemRow = View{
        visible: false
        width: Fill height: 32 flow: Right align: Align{y: 0.5} spacing: 8
        padding: Inset{left: 10 right: 8 top: 0 bottom: 0}
        show_bg: true
        draw_bg +: {
            active_on: instance(0.0)
            light_on: instance(0.0)
            pixel: fn() {
                let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                sdf.box(0.5, 0.5, self.rect_size.x - 1.0, self.rect_size.y - 1.0, 4.0)
                let bg = mix(mix(#x0C111B, #xF8FAFC, self.light_on), mix(#x122238, #xE0F2FE, self.light_on), self.active_on)
                let bdr = mix(mix(#x1C2537, #xCBD5E1, self.light_on), mix(#x2E62A6, #x0284C7, self.light_on), self.active_on)
                sdf.fill_keep(bg)
                sdf.stroke(bdr, 1.0)
                return sdf.result
            }
        }
        title := Label{
            width: Fill max_lines: 1 text_overflow: Ellipsis text: ""
            draw_text +: {
                light_on: instance(0.0)
                text_style: mod.widgets.eda.FONT_BOLD{font_size: 10.2}
                get_color: fn() { return mix(#xE6EEF8, #x0F172A, self.light_on) }
            }
        }
        meta := Label{
            width: Fit max_lines: 1 text: ""
            draw_text +: {
                light_on: instance(0.0)
                text_style: mod.widgets.eda.FONT_MONO{font_size: 9.2}
                get_color: fn() { return mix(#x8FA4C2, #x475569, self.light_on) }
            }
        }
        btn_load := mod.widgets.eda.PrimaryBtn{ height: 22 padding: Inset{left: 10 right: 10 top: 0 bottom: 0} text: "Load" }
        btn_aux := mod.widgets.eda.EdaBtn{ visible: false height: 22 padding: Inset{left: 7 right: 7 top: 0 bottom: 0} text: "JSON" }
        btn_del := mod.widgets.eda.EdaBtn{ visible: false height: 22 padding: Inset{left: 6 right: 6 top: 0 bottom: 0} text: "×" }
    }

    let CfgSectionHdr = Label{
        padding: Inset{top: 6 bottom: 2}
        width: Fill
        draw_text +: {
            light_on: instance(0.0)
            text_style: mod.widgets.eda.FONT_BOLD{font_size: 9.2}
            get_color: fn() { return mix(#x7DD3FC, #x0369A1, self.light_on) }
        }
    }

    let CfgLbl = Label{
        width: 175 max_lines: 1 text_overflow: Ellipsis
        draw_text +: {
            light_on: instance(0.0)
            text_style: mod.widgets.eda.FONT_MONO{font_size: 9.2}
            get_color: fn() { return mix(#x9CB0CA, #x334155, self.light_on) }
        }
    }

    mod.widgets.WorkspaceModal = set_type_default() do mod.widgets.WorkspaceModalBase{
        visible: false
        width: Fill height: Fill
        align: Align{x: 0.5 y: 0.5}
        padding: 20
        show_bg: true
        draw_bg +: { pixel: fn() { return #x05080DC8 } }

        modal_card := View{
            width: 920 height: 590 flow: Down spacing: 0
            show_bg: true
            draw_bg +: {
                light_on: instance(0.0)
                pixel: fn() {
                    let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                    sdf.box(0.5, 0.5, self.rect_size.x - 1.0, self.rect_size.y - 1.0, 8.0)
                    sdf.fill_keep(mix(#x111723, #xFFFFFF, self.light_on))
                    sdf.stroke(mix(#x2C3E5E, #x94A3B8, self.light_on), 1.2)
                    return sdf.result
                }
            }

            // Header + 4 Tabs
            wm_hdr := View{
                width: Fill height: 44 flow: Right align: Align{y: 0.5} spacing: 7
                padding: Inset{left: 14 right: 12 top: 0 bottom: 0}
                show_bg: true
                draw_bg +: {
                    light_on: instance(0.0)
                    pixel: fn() {
                        let b = step(self.rect_size.y - 1.0, self.pos.y * self.rect_size.y)
                        let bg = mix(#x0D121C, #xF1F5F9, self.light_on)
                        let ln = mix(#x222D42, #xCBD5E1, self.light_on)
                        return mix(bg, ln, b)
                    }
                }
                wm_title := Label{
                    width: Fit text: "WORKSPACE & CONFIG"
                    draw_text +: {
                        light_on: instance(0.0)
                        text_style: mod.widgets.eda.FONT_BOLD{font_size: 11.0}
                        get_color: fn() { return mix(#xEDF3FC, #x0F172A, self.light_on) }
                    }
                }
                tab_proj := mod.widgets.eda.ModalTabBtn{ text: "1. Projects" }
                tab_models := mod.widgets.eda.ModalTabBtn{ text: "2. AI Models & HF" }
                tab_profiles := mod.widgets.eda.ModalTabBtn{ text: "3. Profiles & Diff" }
                tab_config := mod.widgets.eda.ModalTabBtn{ text: "4. Config (JSON)" }
                View{width: Fill height: 1}
                btn_close := mod.widgets.eda.EdaBtn{ height: 24 text: "× Esc" }
            }

            // ── TAB 0: PROJECTS (.romproj) ──
            pane_proj := View{
                width: Fill height: Fill flow: Down spacing: 10
                padding: Inset{left: 16 right: 16 top: 14 bottom: 14}

                proj_status := Label{
                    width: Fill max_lines: 1 text: "Active Project: qwen4_skydive_v3"
                    draw_text +: {
                        light_on: instance(0.0)
                        text_style: mod.widgets.eda.FONT_MONO{font_size: 10.2}
                        get_color: fn() { return mix(#x7DD3FC, #x0369A1, self.light_on) }
                    }
                }
                View{
                    width: Fill height: Fit flow: Right align: Align{y: 0.5} spacing: 8
                    lbl_proj_name := Label{ width: Fit text: "Project Name:" draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_REG{font_size: 10.4} get_color: fn() { return mix(#xB2C0D4, #x334155, self.light_on) } } }
                    View{
                        width: Fill height: Fit
                        in_proj_name := mod.widgets.eda.EdaTextInput{ empty_text: "e.g. deepseek_edge_study" }
                    }
                    btn_save := mod.widgets.eda.PrimaryBtn{ height: 25 text: "Save ⌘S" }
                    btn_save_as := mod.widgets.eda.EdaBtn{ height: 25 text: "Save As…" }
                    btn_new := mod.widgets.eda.EdaBtn{ height: 25 text: "New Project" }
                }

                lbl_saved_ws := Label{
                    padding: Inset{top: 4}
                    width: Fill text: "SAVED WORKSPACES IN projects/ (AUTO-RESTORED ON COLD RESTART)"
                    draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_BOLD{font_size: 9.2} get_color: fn() { return mix(#x687790, #x475569, self.light_on) } }
                }
                View{
                    width: Fill height: Fill flow: Down spacing: 6
                    scroll_bars: ScrollBars{ show_scroll_x: false show_scroll_y: true }
                    proj_row_0 := ItemRow{}
                    proj_row_1 := ItemRow{}
                    proj_row_2 := ItemRow{}
                    proj_row_3 := ItemRow{}
                    proj_row_4 := ItemRow{}
                    proj_row_5 := ItemRow{}
                    proj_row_6 := ItemRow{}
                    proj_row_7 := ItemRow{}
                    proj_row_8 := ItemRow{}
                    proj_row_9 := ItemRow{}
                    proj_row_10 := ItemRow{}
                    proj_row_11 := ItemRow{}
                    proj_row_12 := ItemRow{}
                    proj_row_13 := ItemRow{}
                    proj_row_14 := ItemRow{}
                    proj_row_15 := ItemRow{}
                }
            }

            // ── TAB 1: AI MODELS & CUSTOM HF JSON IMPORT ──
            pane_models := View{
                visible: false
                width: Fill height: Fill flow: Down spacing: 8
                padding: Inset{left: 16 right: 16 top: 12 bottom: 12}

                lbl_builtin_hdr := Label{
                    width: Fill text: "BUILT-IN MODEL ARCHITECTURES (INSTANT RE-SOLVE OF CAPACITY, TIMECURSOR, PARETO & EXPORTS)"
                    draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_BOLD{font_size: 9.2} get_color: fn() { return mix(#x687790, #x475569, self.light_on) } }
                }
                m_builtin_0 := ItemRow{}
                m_builtin_1 := ItemRow{}
                m_builtin_2 := ItemRow{}
                m_builtin_3 := ItemRow{}

                lbl_hf_hdr := Label{
                    padding: Inset{top: 4}
                    width: Fill text: "IMPORT HUGGINGFACE config.json OR CUSTOM MODEL SPEC FROM projects/models/"
                    draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_BOLD{font_size: 9.2} get_color: fn() { return mix(#x687790, #x475569, self.light_on) } }
                }
                View{
                    width: Fill height: Fit flow: Right align: Align{y: 0.5} spacing: 6
                    View{
                        width: Fill height: Fit
                        in_model_path := mod.widgets.eda.EdaTextInput{ empty_text: "Absolute path to HuggingFace config.json or ModelSpec JSON…" }
                    }
                    btn_import_path := mod.widgets.eda.PrimaryBtn{ height: 24 text: "Import JSON" }
                }
                View{
                    width: Fill height: Fill flow: Down spacing: 5
                    scroll_bars: ScrollBars{ show_scroll_x: false show_scroll_y: true }
                    m_file_0 := ItemRow{}
                    m_file_1 := ItemRow{}
                    m_file_2 := ItemRow{}
                    m_file_3 := ItemRow{}
                    m_file_4 := ItemRow{}
                    m_file_5 := ItemRow{}
                    m_file_6 := ItemRow{}
                    m_file_7 := ItemRow{}
                    m_file_8 := ItemRow{}
                    m_file_9 := ItemRow{}
                }
            }

            // ── TAB 2: PARAMETER PROFILES & A/B/C DIFF TABLE ──
            pane_profiles := View{
                visible: false
                width: Fill height: Fill flow: Down spacing: 8
                padding: Inset{left: 16 right: 16 top: 12 bottom: 12}

                View{
                    width: Fill height: Fit flow: Right align: Align{y: 0.5} spacing: 6
                    lbl_snap_name := Label{ width: Fit text: "Snapshot Name:" draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_REG{font_size: 10.2} get_color: fn() { return mix(#xB2C0D4, #x334155, self.light_on) } } }
                    View{
                        width: Fill height: Fit
                        in_prof_name := mod.widgets.eda.EdaTextInput{ empty_text: "e.g. cand-ss85-bch6" }
                    }
                    btn_save_prof := mod.widgets.eda.PrimaryBtn{ height: 24 text: "Save Profile Snapshot" }
                }
                lbl_prof_hdr := Label{
                    width: Fill text: "MULTI-PROFILE A/B/C LIVE PHYSICS COMPARISON (LOAD / EXPORT .romparam.json / DELETE)"
                    draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_BOLD{font_size: 9.2} get_color: fn() { return mix(#x687790, #x475569, self.light_on) } }
                }
                View{
                    width: Fill height: Fill flow: Down spacing: 6
                    scroll_bars: ScrollBars{ show_scroll_x: false show_scroll_y: true }
                    prof_row_0 := ItemRow{}
                    prof_row_1 := ItemRow{}
                    prof_row_2 := ItemRow{}
                    prof_row_3 := ItemRow{}
                    prof_row_4 := ItemRow{}
                    prof_row_5 := ItemRow{}
                    prof_row_6 := ItemRow{}
                    prof_row_7 := ItemRow{}
                    prof_row_8 := ItemRow{}
                    prof_row_9 := ItemRow{}
                    prof_row_10 := ItemRow{}
                    prof_row_11 := ItemRow{}
                    prof_row_12 := ItemRow{}
                    prof_row_13 := ItemRow{}
                    prof_row_14 := ItemRow{}
                    prof_row_15 := ItemRow{}
                }
            }

            // ── TAB 3: PROJECT PARAMETER CONFIGURATION WINDOW (LOAD / EDIT / SAVE JSON) ──
            pane_config := View{
                visible: false
                width: Fill height: Fill flow: Down spacing: 8
                padding: Inset{left: 16 right: 16 top: 10 bottom: 10}

                // JSON File Path Load / Save Bar
                View{
                    width: Fill height: Fit flow: Right align: Align{y: 0.5} spacing: 6
                    lbl_cfg_json := Label{ width: Fit text: "Config JSON:" draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_BOLD{font_size: 9.8} get_color: fn() { return mix(#xB2C0D4, #x334155, self.light_on) } } }
                    View{
                        width: Fill height: Fit
                        in_cfg_path := mod.widgets.eda.EdaTextInput{ empty_text: "projects/configs/my_config.json (or filename)…" }
                    }
                    btn_cfg_load := mod.widgets.eda.PrimaryBtn{ height: 24 text: "Load JSON" }
                    btn_cfg_save := mod.widgets.eda.EdaBtn{ height: 24 text: "Save JSON" }
                    btn_cfg_reset := mod.widgets.eda.EdaBtn{ height: 24 padding: Inset{left: 7 right: 7 top: 0 bottom: 0} text: "↺" }
                }

                // Discovered JSON Config Presets in projects/configs/ (up to 6 presets cleanly scrollable)
                View{
                    width: Fill height: 24 flow: Right align: Align{y: 0.5} spacing: 5
                    lbl_cfg_presets := Label{ width: Fit text: "Presets:" draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_MONO{font_size: 9.0} get_color: fn() { return mix(#x6E819C, #x475569, self.light_on) } } }
                    View{
                        width: Fill height: 24 flow: Right align: Align{y: 0.5} spacing: 4
                        scroll_bars: ScrollBars{ show_scroll_x: true show_scroll_y: false }
                        cfg_pre_0 := mod.widgets.eda.MiniSegBtn{ visible: false height: 21 padding: Inset{left: 6 right: 6} text: "" }
                        cfg_pre_1 := mod.widgets.eda.MiniSegBtn{ visible: false height: 21 padding: Inset{left: 6 right: 6} text: "" }
                        cfg_pre_2 := mod.widgets.eda.MiniSegBtn{ visible: false height: 21 padding: Inset{left: 6 right: 6} text: "" }
                        cfg_pre_3 := mod.widgets.eda.MiniSegBtn{ visible: false height: 21 padding: Inset{left: 6 right: 6} text: "" }
                        cfg_pre_4 := mod.widgets.eda.MiniSegBtn{ visible: false height: 21 padding: Inset{left: 6 right: 6} text: "" }
                        cfg_pre_5 := mod.widgets.eda.MiniSegBtn{ visible: false height: 21 padding: Inset{left: 6 right: 6} text: "" }
                    }
                    cfg_model_badge := Label{
                        width: Fit max_lines: 1 text: "Model: Qwen4-35B-A3B"
                        draw_text +: {
                            light_on: instance(0.0)
                            text_style: mod.widgets.eda.FONT_MONO{font_size: 9.2}
                            get_color: fn() { return mix(#x5BE393, #x15803D, self.light_on) }
                        }
                    }
                }

                // Scrollable Complete Project Parameter Configuration Sheet (2-Column Grid)
                cfg_sheet := View{
                    width: Fill height: Fill flow: Down spacing: 4
                    padding: Inset{left: 10 right: 10 top: 6 bottom: 8}
                    scroll_bars: ScrollBars{ show_scroll_x: false show_scroll_y: true }
                    show_bg: true
                    draw_bg +: {
                        light_on: instance(0.0)
                        pixel: fn() {
                            let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                            sdf.box(0.5, 0.5, self.rect_size.x - 1.0, self.rect_size.y - 1.0, 5.0)
                            sdf.fill_keep(mix(#x0B0F18, #xF8FAFC, self.light_on))
                            sdf.stroke(mix(#x1D273A, #xCBD5E1, self.light_on), 1.0)
                            return sdf.result
                        }
                    }

                    cfg_sec_1 := CfgSectionHdr{ text: "1. PROCESS NODES & 3D ROM STACK" }
                    View{
                        width: Fill height: Fit flow: Right align: Align{y: 0.5} spacing: 10
                        cl_0 := CfgLbl{ text: "Base Logic (7..28nm)" }
                        View{ width: Fill height: Fit cfg_logic_node := mod.widgets.eda.EdaTextInput{ empty_text: "7nm|14nm|20nm|28nm" } }
                        cl_1 := CfgLbl{ text: "ROM BEOL (7A..28E)" }
                        View{ width: Fill height: Fit cfg_beol := mod.widgets.eda.EdaTextInput{ empty_text: "7A|14B|14B2|14C|14D|20D|28E" } }
                    }
                    View{
                        width: Fill height: Fit flow: Right align: Align{y: 0.5} spacing: 10
                        cl_2 := CfgLbl{ text: "ROM Stack (1..12H)" }
                        View{ width: Fill height: Fit cfg_stack_h := mod.widgets.eda.EdaTextInput{ empty_text: "1..12" } }
                        cl_3 := CfgLbl{ text: "ROM Quadrants (1..4)" }
                        View{ width: Fill height: Fit cfg_quads := mod.widgets.eda.EdaTextInput{ empty_text: "1..4" } }
                    }
                    View{
                        width: Fill height: Fit flow: Right align: Align{y: 0.5} spacing: 10
                        cl_4 := CfgLbl{ text: "Quant Profile (Q1..Q5)" }
                        View{ width: Fill height: Fit cfg_quant := mod.widgets.eda.EdaTextInput{ empty_text: "Q1|Q2|Q3|Q4|Q5" } }
                        cl_5 := CfgLbl{ text: "Via-Only Mask (bool)" }
                        View{ width: Fill height: Fit cfg_via_only := mod.widgets.eda.EdaTextInput{ empty_text: "true|false" } }
                    }

                    cfg_sec_2 := CfgSectionHdr{ text: "2. BASE COMPUTE DIE & PVT SIGNOFF" }
                    View{
                        width: Fill height: Fit flow: Right align: Align{y: 0.5} spacing: 10
                        cl_6 := CfgLbl{ text: "Base Die Area (mm²)" }
                        View{ width: Fill height: Fit cfg_base_area := mod.widgets.eda.EdaTextInput{ empty_text: "450" } }
                        cl_7 := CfgLbl{ text: "MAC Count (2048..65536)" }
                        View{ width: Fill height: Fit cfg_mac_cnt := mod.widgets.eda.EdaTextInput{ empty_text: "16384" } }
                    }
                    View{
                        width: Fill height: Fit flow: Right align: Align{y: 0.5} spacing: 10
                        cl_8 := CfgLbl{ text: "Clock Frequency (MHz)" }
                        View{ width: Fill height: Fit cfg_clk_mhz := mod.widgets.eda.EdaTextInput{ empty_text: "800" } }
                        cl_9 := CfgLbl{ text: "PVT Corner (TT/SS/FF)" }
                        View{ width: Fill height: Fit cfg_corner := mod.widgets.eda.EdaTextInput{ empty_text: "TT|SS|FF" } }
                    }
                    View{
                        width: Fill height: Fit flow: Right align: Align{y: 0.5} spacing: 10
                        cl_10 := CfgLbl{ text: "Sink Temp T_sink (°C)" }
                        View{ width: Fill height: Fit cfg_tsink := mod.widgets.eda.EdaTextInput{ empty_text: "55.0" } }
                        cl_11 := CfgLbl{ text: "Supply Voltage Vdd (V)" }
                        View{ width: Fill height: Fit cfg_vdd := mod.widgets.eda.EdaTextInput{ empty_text: "0.80" } }
                    }

                    cfg_sec_3 := CfgSectionHdr{ text: "3. MEMORY HIERARCHY (ROM / SRAM / SDRAM / SSD)" }
                    View{
                        width: Fill height: Fit flow: Right align: Align{y: 0.5} spacing: 10
                        cl_12 := CfgLbl{ text: "ROM Weight Ratio (%)" }
                        View{ width: Fill height: Fit cfg_rom_pct := mod.widgets.eda.EdaTextInput{ empty_text: "100" } }
                        cl_13 := CfgLbl{ text: "SDRAM Weight Ratio (%)" }
                        View{ width: Fill height: Fit cfg_sdram_pct := mod.widgets.eda.EdaTextInput{ empty_text: "0" } }
                    }
                    View{
                        width: Fill height: Fit flow: Right align: Align{y: 0.5} spacing: 10
                        cl_14 := CfgLbl{ text: "SSD Weight Ratio (%)" }
                        View{ width: Fill height: Fit cfg_ssd_pct := mod.widgets.eda.EdaTextInput{ empty_text: "0" } }
                        cl_15 := CfgLbl{ text: "On-Die SRAM (MiB)" }
                        View{ width: Fill height: Fit cfg_sram_mb := mod.widgets.eda.EdaTextInput{ empty_text: "128" } }
                    }
                    View{
                        width: Fill height: Fit flow: Right align: Align{y: 0.5} spacing: 10
                        cl_16 := CfgLbl{ text: "Off-Chip SDRAM (GB)" }
                        View{ width: Fill height: Fit cfg_sdram_gb := mod.widgets.eda.EdaTextInput{ empty_text: "16" } }
                        cl_17 := CfgLbl{ text: "SDRAM Bandwidth (GB/s)" }
                        View{ width: Fill height: Fit cfg_sdram_bw := mod.widgets.eda.EdaTextInput{ empty_text: "80" } }
                    }
                    View{
                        width: Fill height: Fit flow: Right align: Align{y: 0.5} spacing: 10
                        cl_18 := CfgLbl{ text: "NVMe SSD Capacity (GB)" }
                        View{ width: Fill height: Fit cfg_ssd_gb := mod.widgets.eda.EdaTextInput{ empty_text: "0" } }
                        cl_19 := CfgLbl{ text: "NVMe SSD Read BW (GB/s)" }
                        View{ width: Fill height: Fit cfg_ssd_bw := mod.widgets.eda.EdaTextInput{ empty_text: "7.0" } }
                    }

                    cfg_sec_4 := CfgSectionHdr{ text: "4. FOUNDRY, BONDING & SUPPLY-CHAIN BOM PRICES ($ / ¥)" }
                    View{
                        width: Fill height: Fit flow: Right align: Align{y: 0.5} spacing: 10
                        cl_20 := CfgLbl{ text: "FX Rate (RMB / USD)" }
                        View{ width: Fill height: Fit cfg_fx := mod.widgets.eda.EdaTextInput{ empty_text: "6.706" } }
                        cl_21 := CfgLbl{ text: "Production Volume (Units)" }
                        View{ width: Fill height: Fit cfg_volume := mod.widgets.eda.EdaTextInput{ empty_text: "10000" } }
                    }
                    View{
                        width: Fill height: Fit flow: Right align: Align{y: 0.5} spacing: 10
                        cl_22 := CfgLbl{ text: "Logic Wafer Price ($)" }
                        View{ width: Fill height: Fit cfg_wfr_logic := mod.widgets.eda.EdaTextInput{ empty_text: "5000" } }
                        cl_23 := CfgLbl{ text: "ROM Wafer Price ($)" }
                        View{ width: Fill height: Fit cfg_wfr_rom := mod.widgets.eda.EdaTextInput{ empty_text: "5000" } }
                    }
                    View{
                        width: Fill height: Fit flow: Right align: Align{y: 0.5} spacing: 10
                        cl_24 := CfgLbl{ text: "SDRAM Unit Price ($/GB)" }
                        View{ width: Fill height: Fit cfg_sdram_px := mod.widgets.eda.EdaTextInput{ empty_text: "7.8125" } }
                        cl_25 := CfgLbl{ text: "NVMe SSD Price ($/GB)" }
                        View{ width: Fill height: Fit cfg_ssd_px := mod.widgets.eda.EdaTextInput{ empty_text: "0.075" } }
                    }
                    View{
                        width: Fill height: Fit flow: Right align: Align{y: 0.5} spacing: 10
                        cl_26 := CfgLbl{ text: "Package + OSAT ($/chip)" }
                        View{ width: Fill height: Fit cfg_pkg_px := mod.widgets.eda.EdaTextInput{ empty_text: "36" } }
                        cl_27 := CfgLbl{ text: "Board/PMIC/Therm ($)" }
                        View{ width: Fill height: Fit cfg_brd_px := mod.widgets.eda.EdaTextInput{ empty_text: "178" } }
                    }
                    View{
                        width: Fill height: Fit flow: Right align: Align{y: 0.5} spacing: 10
                        cl_28 := CfgLbl{ text: "D2W Bond Cost ($/step)" }
                        View{ width: Fill height: Fit cfg_bond_px := mod.widgets.eda.EdaTextInput{ empty_text: "6.0" } }
                        cl_29 := CfgLbl{ text: "D2W Bond Yield / Step" }
                        View{ width: Fill height: Fit cfg_bond_yld := mod.widgets.eda.EdaTextInput{ empty_text: "0.9826" } }
                    }

                    cfg_sec_5 := CfgSectionHdr{ text: "5. WORKLOAD, RELIABILITY, ECC & TSV" }
                    View{
                        width: Fill height: Fit flow: Right align: Align{y: 0.5} spacing: 10
                        cl_30 := CfgLbl{ text: "Skydive (1/2/5fps)" }
                        View{ width: Fill height: Fit cfg_fps := mod.widgets.eda.EdaTextInput{ empty_text: "5fps" } }
                        cl_31 := CfgLbl{ text: "Context (32K/128K)" }
                        View{ width: Fill height: Fit cfg_ctx := mod.widgets.eda.EdaTextInput{ empty_text: "32K" } }
                    }
                    View{
                        width: Fill height: Fit flow: Right align: Align{y: 0.5} spacing: 10
                        cl_32 := CfgLbl{ text: "MTP Decode (bool)" }
                        View{ width: Fill height: Fit cfg_mtp := mod.widgets.eda.EdaTextInput{ empty_text: "false" } }
                        cl_33 := CfgLbl{ text: "ECC (SEC/BCH-4/BCH-6)" }
                        View{ width: Fill height: Fit cfg_ecc := mod.widgets.eda.EdaTextInput{ empty_text: "BCH-4" } }
                    }
                    View{
                        width: Fill height: Fit flow: Right align: Align{y: 0.5} spacing: 10
                        cl_34 := CfgLbl{ text: "TSV (Cent/Semi/Dist16)" }
                        View{ width: Fill height: Fit cfg_tsv := mod.widgets.eda.EdaTextInput{ empty_text: "Dist16" } }
                        cl_35 := CfgLbl{ text: "UEP Cool Zone (bool)" }
                        View{ width: Fill height: Fit cfg_uep := mod.widgets.eda.EdaTextInput{ empty_text: "true" } }
                    }

                    cfg_sec_6 := CfgSectionHdr{ text: "6. SIGNOFF GATE LIMITS (DESIGN SPEC)" }
                    View{
                        width: Fill height: Fit flow: Right align: Align{y: 0.5} spacing: 10
                        cl_36 := CfgLbl{ text: "Max All-In BOM (¥)" }
                        View{ width: Fill height: Fit cfg_lim_bom := mod.widgets.eda.EdaTextInput{ empty_text: "6500" } }
                        cl_37 := CfgLbl{ text: "Min Skydive 5fps (t/s)" }
                        View{ width: Fill height: Fit cfg_lim_tps := mod.widgets.eda.EdaTextInput{ empty_text: "500" } }
                    }
                    View{
                        width: Fill height: Fit flow: Right align: Align{y: 0.5} spacing: 10
                        cl_38 := CfgLbl{ text: "Max 1K TTFT (ms)" }
                        View{ width: Fill height: Fit cfg_lim_ttft := mod.widgets.eda.EdaTextInput{ empty_text: "500" } }
                        cl_39 := CfgLbl{ text: "Min ECC Yield (%)" }
                        View{ width: Fill height: Fit cfg_lim_ecc := mod.widgets.eda.EdaTextInput{ empty_text: "99.0" } }
                    }
                    View{
                        width: Fill height: Fit flow: Right align: Align{y: 0.5} spacing: 10
                        cl_40 := CfgLbl{ text: "Max Hotspot ΔT (°C)" }
                        View{ width: Fill height: Fit cfg_lim_dt := mod.widgets.eda.EdaTextInput{ empty_text: "10.0" } }
                        cl_41 := CfgLbl{ text: "Max PDN IR-Drop (mV)" }
                        View{ width: Fill height: Fit cfg_lim_ir := mod.widgets.eda.EdaTextInput{ empty_text: "32.0" } }
                    }
                    View{
                        width: Fill height: Fit flow: Right align: Align{y: 0.5} spacing: 10
                        cl_42 := CfgLbl{ text: "Max Suhir Bow (µm)" }
                        View{ width: Fill height: Fit cfg_lim_bow := mod.widgets.eda.EdaTextInput{ empty_text: "8.0" } }
                        View{ width: 175 height: 1 }
                        View{ width: Fill height: 1 }
                    }
                }

                // Pinned Apply Footer
                View{
                    width: Fill height: Fit flow: Right align: Align{y: 0.5} spacing: 8
                    cfg_status := Label{
                        width: Fill max_lines: 1 text_overflow: Ellipsis
                        text: "Edit any parameter above or load a JSON preset, then click Apply & Solve."
                        draw_text +: {
                            status_kind: instance(0.0)
                            light_on: instance(0.0)
                            text_style: mod.widgets.eda.FONT_MONO{font_size: 9.2}
                            get_color: fn() {
                                let ok_c = mix(#x5BE393, #x15803D, self.light_on)
                                let warn_c = mix(#xF59E0B, #xB45309, self.light_on)
                                let err_c = mix(#xF87171, #xB91C1C, self.light_on)
                                return mix(mix(ok_c, warn_c, clamp(self.status_kind, 0.0, 1.0)), err_c, clamp(self.status_kind - 1.0, 0.0, 1.0))
                            }
                        }
                    }
                    btn_cfg_apply := mod.widgets.eda.PrimaryBtn{ height: 26 padding: Inset{left: 12 right: 12} text: "Apply & Solve" }
                }
            }
        }
    }
}

#[derive(Script, ScriptHook, Widget)]
pub struct WorkspaceModal {
    #[deref]
    view: View,
    #[rust]
    proj_paths: Vec<PathBuf>,
    #[rust]
    model_ids: Vec<String>,
    #[rust]
    model_files: Vec<PathBuf>,
    #[rust]
    profile_names: Vec<String>,
    #[rust]
    config_files: Vec<PathBuf>,
    #[rust]
    seeded_proj_name: String,
    #[rust]
    seeded_cfg_sig: String,
    #[rust]
    last_params: Option<DesignParams>,
    #[rust]
    is_dirty: bool,
    #[rust]
    armed_discard_target: Option<String>,
    #[rust]
    last_theme: Option<UiTheme>,
    #[rust]
    last_lang: Option<UiLang>,
}

impl WorkspaceModal {
    fn set_tab_btn(cx: &mut Cx, mut btn: ButtonRef, on: bool) {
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
        for id in [ids!(modal_card), ids!(wm_hdr), ids!(cfg_sheet)] {
            set_view_light(cx, self.view.view(cx, id), lt);
        }
        for id in [
            ids!(wm_title), ids!(proj_status), ids!(lbl_proj_name), ids!(lbl_saved_ws),
            ids!(lbl_builtin_hdr), ids!(lbl_hf_hdr), ids!(lbl_snap_name), ids!(lbl_prof_hdr),
            ids!(lbl_cfg_json), ids!(lbl_cfg_presets), ids!(cfg_model_badge), ids!(cfg_status),
            ids!(cfg_sec_1), ids!(cfg_sec_2), ids!(cfg_sec_3), ids!(cfg_sec_4), ids!(cfg_sec_5), ids!(cfg_sec_6),
            ids!(cl_0), ids!(cl_1), ids!(cl_2), ids!(cl_3), ids!(cl_4), ids!(cl_5), ids!(cl_6), ids!(cl_7),
            ids!(cl_8), ids!(cl_9), ids!(cl_10), ids!(cl_11), ids!(cl_12), ids!(cl_13), ids!(cl_14), ids!(cl_15),
            ids!(cl_16), ids!(cl_17), ids!(cl_18), ids!(cl_19), ids!(cl_20), ids!(cl_21), ids!(cl_22), ids!(cl_23),
            ids!(cl_24), ids!(cl_25), ids!(cl_26), ids!(cl_27), ids!(cl_28), ids!(cl_29), ids!(cl_30), ids!(cl_31),
            ids!(cl_32), ids!(cl_33), ids!(cl_34), ids!(cl_35), ids!(cl_36), ids!(cl_37), ids!(cl_38), ids!(cl_39),
            ids!(cl_40), ids!(cl_41), ids!(cl_42),
        ] {
            set_label_light(cx, self.view.label(cx, id), lt);
        }
        for id in [
            ids!(tab_proj), ids!(tab_models), ids!(tab_profiles), ids!(tab_config),
            ids!(btn_close), ids!(btn_save_as), ids!(btn_new), ids!(btn_cfg_save), ids!(btn_cfg_reset),
            ids!(cfg_pre_0), ids!(cfg_pre_1), ids!(cfg_pre_2), ids!(cfg_pre_3), ids!(cfg_pre_4), ids!(cfg_pre_5),
        ] {
            set_btn_light(cx, self.view.button(cx, id), lt);
        }
        let all_inputs: [&[LiveId]; 47] = [
            ids!(in_proj_name), ids!(in_model_path), ids!(in_prof_name), ids!(in_cfg_path),
            ids!(cfg_logic_node), ids!(cfg_beol), ids!(cfg_stack_h), ids!(cfg_quads),
            ids!(cfg_quant), ids!(cfg_via_only), ids!(cfg_base_area), ids!(cfg_mac_cnt),
            ids!(cfg_clk_mhz), ids!(cfg_corner), ids!(cfg_tsink), ids!(cfg_vdd),
            ids!(cfg_rom_pct), ids!(cfg_sdram_pct), ids!(cfg_ssd_pct), ids!(cfg_sram_mb),
            ids!(cfg_sdram_gb), ids!(cfg_sdram_bw), ids!(cfg_ssd_gb), ids!(cfg_ssd_bw),
            ids!(cfg_fx), ids!(cfg_volume), ids!(cfg_wfr_logic), ids!(cfg_wfr_rom),
            ids!(cfg_sdram_px), ids!(cfg_ssd_px), ids!(cfg_pkg_px), ids!(cfg_brd_px),
            ids!(cfg_bond_px), ids!(cfg_bond_yld), ids!(cfg_fps), ids!(cfg_ctx),
            ids!(cfg_mtp), ids!(cfg_ecc), ids!(cfg_tsv), ids!(cfg_uep),
            ids!(cfg_lim_bom), ids!(cfg_lim_tps), ids!(cfg_lim_ttft), ids!(cfg_lim_ecc),
            ids!(cfg_lim_dt), ids!(cfg_lim_ir), ids!(cfg_lim_bow),
        ];
        for id in all_inputs {
            set_input_light(cx, self.view.text_input(cx, id), lt);
        }
        let rows: [&[LiveId]; 46] = [
            ids!(proj_row_0), ids!(proj_row_1), ids!(proj_row_2), ids!(proj_row_3),
            ids!(proj_row_4), ids!(proj_row_5), ids!(proj_row_6), ids!(proj_row_7),
            ids!(proj_row_8), ids!(proj_row_9), ids!(proj_row_10), ids!(proj_row_11),
            ids!(proj_row_12), ids!(proj_row_13), ids!(proj_row_14), ids!(proj_row_15),
            ids!(m_builtin_0), ids!(m_builtin_1), ids!(m_builtin_2), ids!(m_builtin_3),
            ids!(m_file_0), ids!(m_file_1), ids!(m_file_2), ids!(m_file_3), ids!(m_file_4),
            ids!(m_file_5), ids!(m_file_6), ids!(m_file_7), ids!(m_file_8), ids!(m_file_9),
            ids!(prof_row_0), ids!(prof_row_1), ids!(prof_row_2), ids!(prof_row_3),
            ids!(prof_row_4), ids!(prof_row_5), ids!(prof_row_6), ids!(prof_row_7),
            ids!(prof_row_8), ids!(prof_row_9), ids!(prof_row_10), ids!(prof_row_11),
            ids!(prof_row_12), ids!(prof_row_13), ids!(prof_row_14), ids!(prof_row_15),
        ];
        for rid in rows {
            let rv = self.view.view(cx, rid);
            set_view_light(cx, rv.clone(), lt);
            set_label_light(cx, rv.label(cx, ids!(title)), lt);
            set_label_light(cx, rv.label(cx, ids!(meta)), lt);
            set_btn_light(cx, rv.button(cx, ids!(btn_aux)), lt);
            set_btn_light(cx, rv.button(cx, ids!(btn_del)), lt);
        }
    }

    fn apply_lang(&mut self, cx: &mut Cx, lang: UiLang) {
        if self.last_lang == Some(lang) {
            return;
        }
        self.last_lang = Some(lang);
        self.view.label(cx, ids!(wm_title)).set_text(cx, tr(lang, "WORKSPACE & CONFIG", "工作区与项目配置"));
        self.view.button(cx, ids!(tab_proj)).set_text(cx, tr(lang, "1. Projects", "1. 项目管理"));
        self.view.button(cx, ids!(tab_models)).set_text(cx, tr(lang, "2. AI Models & HF", "2. 模型与 HF"));
        self.view.button(cx, ids!(tab_profiles)).set_text(cx, tr(lang, "3. Profiles & Diff", "3. 方案对比"));
        self.view.button(cx, ids!(tab_config)).set_text(cx, tr(lang, "4. Config (JSON)", "4. 参数配置 (JSON)"));
        self.view.button(cx, ids!(btn_close)).set_text(cx, tr(lang, "× Esc", "× 关闭"));

        self.view.label(cx, ids!(lbl_proj_name)).set_text(cx, tr(lang, "Project Name:", "项目名称:"));
        self.view.button(cx, ids!(btn_save)).set_text(cx, tr(lang, "Save ⌘S", "保存 ⌘S"));
        self.view.button(cx, ids!(btn_save_as)).set_text(cx, tr(lang, "Save As…", "另存为…"));
        self.view.button(cx, ids!(btn_new)).set_text(cx, tr(lang, "New Project", "新建项目"));
        self.view.label(cx, ids!(lbl_saved_ws)).set_text(cx, tr(lang, "SAVED WORKSPACES IN projects/ (AUTO-RESTORED ON COLD RESTART)", "projects/ 目录已保存工作区 (冷启动自动恢复)"));

        self.view.label(cx, ids!(lbl_builtin_hdr)).set_text(cx, tr(lang, "BUILT-IN MODEL ARCHITECTURES (INSTANT RE-SOLVE OF CAPACITY, TIMECURSOR, PARETO & EXPORTS)", "内置 AI 模型架构 (切换后即时重算容量、时间轴、帕累托与签核文件)"));
        self.view.label(cx, ids!(lbl_hf_hdr)).set_text(cx, tr(lang, "IMPORT HUGGINGFACE config.json OR CUSTOM MODEL SPEC FROM projects/models/", "导入 HuggingFace config.json 或自定义模型配置 (projects/models/)"));
        self.view.button(cx, ids!(btn_import_path)).set_text(cx, tr(lang, "Import JSON", "导入 JSON"));

        self.view.label(cx, ids!(lbl_snap_name)).set_text(cx, tr(lang, "Snapshot Name:", "快照名称:"));
        self.view.button(cx, ids!(btn_save_prof)).set_text(cx, tr(lang, "Save Profile Snapshot", "保存方案快照"));
        self.view.label(cx, ids!(lbl_prof_hdr)).set_text(cx, tr(lang, "MULTI-PROFILE A/B/C LIVE PHYSICS COMPARISON (LOAD / EXPORT .romparam.json / DELETE)", "多方案 A/B/C 实时物理场对比 (加载 / 导出 JSON / 删除)"));

        self.view.label(cx, ids!(lbl_cfg_json)).set_text(cx, tr(lang, "Config JSON:", "配置 JSON:"));
        self.view.button(cx, ids!(btn_cfg_load)).set_text(cx, tr(lang, "Load JSON", "加载 JSON"));
        self.view.button(cx, ids!(btn_cfg_save)).set_text(cx, tr(lang, "Save JSON", "保存 JSON"));
        self.view.label(cx, ids!(lbl_cfg_presets)).set_text(cx, tr(lang, "Presets:", "预置:"));
        self.view.button(cx, ids!(btn_cfg_apply)).set_text(cx, tr(lang, "Apply & Solve", "应用并求解"));

        self.view.label(cx, ids!(cfg_sec_1)).set_text(cx, tr(lang, "1. PROCESS NODES & 3D ROM STACK", "1. 工艺节点与 3D ROM 堆叠"));
        self.view.label(cx, ids!(cfg_sec_2)).set_text(cx, tr(lang, "2. BASE COMPUTE DIE & PVT SIGNOFF", "2. 底层算力芯片与 PVT 签核工艺角"));
        self.view.label(cx, ids!(cfg_sec_3)).set_text(cx, tr(lang, "3. MEMORY HIERARCHY (ROM / SRAM / SDRAM / SSD)", "3. 存储层次配比 (ROM / SRAM / SDRAM / SSD)"));
        self.view.label(cx, ids!(cfg_sec_4)).set_text(cx, tr(lang, "4. FOUNDRY, BONDING & SUPPLY-CHAIN BOM PRICES ($ / ¥)", "4. 晶圆代工、键合与供应链 BOM 单价 ($ / ¥)"));
        self.view.label(cx, ids!(cfg_sec_5)).set_text(cx, tr(lang, "5. WORKLOAD, RELIABILITY, ECC & TSV", "5. 负载场景、可靠性、ECC 与 TSV 网格"));
        self.view.label(cx, ids!(cfg_sec_6)).set_text(cx, tr(lang, "6. SIGNOFF GATE LIMITS (DESIGN SPEC)", "6. 签核门限约束 (设计规格)"));

        let cfg_lbls: [(&[LiveId], &str, &str); 43] = [
            (ids!(cl_0), "Base Logic (7..28nm)", "底层逻辑工艺 (7..28nm)"),
            (ids!(cl_1), "ROM BEOL (7A..28E)", "ROM 后道工艺 (7A..28E)"),
            (ids!(cl_2), "ROM Stack (1..12H)", "ROM 堆叠层数 (1..12H)"),
            (ids!(cl_3), "ROM Quadrants (1..4)", "ROM 象限数 (1..4)"),
            (ids!(cl_4), "Quant Profile (Q1..Q5)", "量化档位 (Q1..Q5)"),
            (ids!(cl_5), "Via-Only Mask (bool)", "单通孔掩模 (bool)"),
            (ids!(cl_6), "Base Die Area (mm²)", "底层裸片面积 (mm²)"),
            (ids!(cl_7), "MAC Count (2048..65536)", "MAC 单元数 (2048..65536)"),
            (ids!(cl_8), "Clock Frequency (MHz)", "工作主频 (MHz)"),
            (ids!(cl_9), "PVT Corner (TT/SS/FF)", "PVT 工艺角 (TT/SS/FF)"),
            (ids!(cl_10), "Sink Temp T_sink (°C)", "散热结温 T_sink (°C)"),
            (ids!(cl_11), "Supply Voltage Vdd (V)", "供电电压 Vdd (V)"),
            (ids!(cl_12), "ROM Weight Ratio (%)", "ROM 权重占比 (%)"),
            (ids!(cl_13), "SDRAM Weight Ratio (%)", "SDRAM 权重占比 (%)"),
            (ids!(cl_14), "SSD Weight Ratio (%)", "SSD 权重占比 (%)"),
            (ids!(cl_15), "On-Die SRAM (MiB)", "片上 SRAM (MiB)"),
            (ids!(cl_16), "Off-Chip SDRAM (GB)", "片外 SDRAM (GB)"),
            (ids!(cl_17), "SDRAM Bandwidth (GB/s)", "SDRAM 带宽 (GB/s)"),
            (ids!(cl_18), "NVMe SSD Capacity (GB)", "NVMe SSD 容量 (GB)"),
            (ids!(cl_19), "NVMe SSD Read BW (GB/s)", "NVMe SSD 读带宽 (GB/s)"),
            (ids!(cl_20), "FX Rate (RMB / USD)", "汇率 (人民币/美元)"),
            (ids!(cl_21), "Production Volume (Units)", "量产规模 (颗)"),
            (ids!(cl_22), "Logic Wafer Price ($)", "逻辑晶圆单价 ($)"),
            (ids!(cl_23), "ROM Wafer Price ($)", "ROM 晶圆单价 ($)"),
            (ids!(cl_24), "SDRAM Unit Price ($/GB)", "SDRAM 单价 ($/GB)"),
            (ids!(cl_25), "NVMe SSD Price ($/GB)", "NVMe SSD 单价 ($/GB)"),
            (ids!(cl_26), "Package + OSAT ($/chip)", "封装 + OSAT ($/颗)"),
            (ids!(cl_27), "Board/PMIC/Therm ($)", "板卡/PMIC/散热 ($)"),
            (ids!(cl_28), "D2W Bond Cost ($/step)", "D2W 键合单价 ($/步)"),
            (ids!(cl_29), "D2W Bond Yield / Step", "D2W 单步键合良率"),
            (ids!(cl_30), "Skydive (1/2/5fps)", "视觉帧率 (1/2/5fps)"),
            (ids!(cl_31), "Context (32K/128K)", "上下文长度 (32K/128K)"),
            (ids!(cl_32), "MTP Decode (bool)", "MTP 投机解码 (bool)"),
            (ids!(cl_33), "ECC (SEC/BCH-4/BCH-6)", "ECC 纠错 (SEC/BCH-4/6)"),
            (ids!(cl_34), "TSV (Cent/Semi/Dist16)", "TSV 拓扑 (Cent/Semi/16)"),
            (ids!(cl_35), "UEP Cool Zone (bool)", "UEP 外圈冷区 (bool)"),
            (ids!(cl_36), "Max All-In BOM (¥)", "最大整机 BOM (¥)"),
            (ids!(cl_37), "Min Skydive 5fps (t/s)", "最低 5fps 吞吐 (t/s)"),
            (ids!(cl_38), "Max 1K TTFT (ms)", "最大 1K 首字延迟 (ms)"),
            (ids!(cl_39), "Min ECC Yield (%)", "最低 ECC 良率 (%)"),
            (ids!(cl_40), "Max Hotspot ΔT (°C)", "最大热点温升 ΔT (°C)"),
            (ids!(cl_41), "Max PDN IR-Drop (mV)", "最大 PDN 压降 (mV)"),
            (ids!(cl_42), "Max Suhir Bow (µm)", "最大 Suhir 翘曲 (µm)"),
        ];
        for (id, en, zh) in cfg_lbls {
            self.view.label(cx, id).set_text(cx, tr(lang, en, zh));
        }
    }

    fn seed_config_inputs(&self, cx: &mut Cx, p: &DesignParams) {
        self.view.text_input(cx, ids!(cfg_logic_node)).set_text(cx, p.logic_node.code());
        self.view.text_input(cx, ids!(cfg_beol)).set_text(cx, p.beol.code());
        self.view.text_input(cx, ids!(cfg_stack_h)).set_text(cx, &format!("{}", p.effective_stack_layers()));
        self.view.text_input(cx, ids!(cfg_quads)).set_text(cx, &format!("{}", p.effective_rom_quadrants()));
        self.view.text_input(cx, ids!(cfg_quant)).set_text(cx, p.quant.code());
        self.view.text_input(cx, ids!(cfg_via_only)).set_text(cx, if p.via_only_rom { "true" } else { "false" });

        self.view.text_input(cx, ids!(cfg_base_area)).set_text(cx, &format!("{}", p.base_area_mm2));
        self.view.text_input(cx, ids!(cfg_mac_cnt)).set_text(cx, &format!("{:.0}", p.effective_mac_count()));
        self.view.text_input(cx, ids!(cfg_clk_mhz)).set_text(cx, &format!("{:.0}", p.clock_mhz));
        self.view.text_input(cx, ids!(cfg_corner)).set_text(cx, p.corner.code());
        self.view.text_input(cx, ids!(cfg_tsink)).set_text(cx, &format!("{:.1}", p.effective_t_sink_c()));
        self.view.text_input(cx, ids!(cfg_vdd)).set_text(cx, &format!("{:.2}", p.effective_vdd_v()));

        self.view.text_input(cx, ids!(cfg_rom_pct)).set_text(cx, &format!("{:.1}", p.memory.rom_weight_pct));
        self.view.text_input(cx, ids!(cfg_sdram_pct)).set_text(cx, &format!("{:.1}", p.memory.sdram_weight_pct));
        self.view.text_input(cx, ids!(cfg_ssd_pct)).set_text(cx, &format!("{:.1}", p.memory.ssd_weight_pct));
        self.view.text_input(cx, ids!(cfg_sram_mb)).set_text(cx, &format!("{}", p.memory.sram_mb));
        self.view.text_input(cx, ids!(cfg_sdram_gb)).set_text(cx, &format!("{}", p.memory.sdram_gb));
        self.view.text_input(cx, ids!(cfg_sdram_bw)).set_text(cx, &format!("{:.0}", p.memory.sdram_bw_gbs));
        self.view.text_input(cx, ids!(cfg_ssd_gb)).set_text(cx, &format!("{}", p.memory.ssd_gb));
        self.view.text_input(cx, ids!(cfg_ssd_bw)).set_text(cx, &format!("{:.1}", p.memory.ssd_bw_gbs));

        self.view.text_input(cx, ids!(cfg_fx)).set_text(cx, &format!("{:.4}", p.cost.fx_rmb_per_usd));
        self.view.text_input(cx, ids!(cfg_volume)).set_text(cx, &format!("{:.0}", p.effective_volume_units()));
        self.view.text_input(cx, ids!(cfg_wfr_logic)).set_text(cx, &format!("{:.0}", p.effective_logic_wafer_usd()));
        self.view.text_input(cx, ids!(cfg_wfr_rom)).set_text(cx, &format!("{:.0}", p.effective_rom_wafer_usd()));
        self.view.text_input(cx, ids!(cfg_sdram_px)).set_text(cx, &format!("{:.4}", p.cost.sdram_usd_per_gb));
        self.view.text_input(cx, ids!(cfg_ssd_px)).set_text(cx, &format!("{:.3}", p.cost.ssd_usd_per_gb));
        self.view.text_input(cx, ids!(cfg_pkg_px)).set_text(cx, &format!("{:.1}", p.cost.pkg_substrate_usd));
        self.view.text_input(cx, ids!(cfg_brd_px)).set_text(cx, &format!("{:.1}", p.cost.board_bom_usd));
        let eff_bond = p.cost.bond_step_usd_override.unwrap_or_else(|| p.bonding.step_and_attach_usd().0);
        self.view.text_input(cx, ids!(cfg_bond_px)).set_text(cx, &format!("{:.2}", eff_bond));
        self.view.text_input(cx, ids!(cfg_bond_yld)).set_text(cx, &format!("{:.4}", p.cost.bond_yield_per_step));

        self.view.text_input(cx, ids!(cfg_fps)).set_text(cx, p.skydive.code());
        self.view.text_input(cx, ids!(cfg_ctx)).set_text(cx, p.context.code());
        self.view.text_input(cx, ids!(cfg_mtp)).set_text(cx, if p.mtp_enabled { "true" } else { "false" });
        self.view.text_input(cx, ids!(cfg_ecc)).set_text(cx, p.ecc.code());
        self.view.text_input(cx, ids!(cfg_tsv)).set_text(cx, p.tsv.code());
        self.view.text_input(cx, ids!(cfg_uep)).set_text(cx, if p.uep == UepPlacement::CoolSramPerimeter { "true" } else { "false" });

        self.view.text_input(cx, ids!(cfg_lim_bom)).set_text(cx, &format!("{:.0}", p.constraints.max_bom_rmb));
        self.view.text_input(cx, ids!(cfg_lim_tps)).set_text(cx, &format!("{:.0}", p.constraints.min_skydive_tps));
        self.view.text_input(cx, ids!(cfg_lim_ttft)).set_text(cx, &format!("{:.0}", p.constraints.max_ttft_ms));
        self.view.text_input(cx, ids!(cfg_lim_ecc)).set_text(cx, &format!("{:.2}", p.constraints.min_ecc_yield_pct));
        self.view.text_input(cx, ids!(cfg_lim_dt)).set_text(cx, &format!("{:.1}", p.constraints.max_dt_c));
        self.view.text_input(cx, ids!(cfg_lim_ir)).set_text(cx, &format!("{:.1}", p.constraints.max_ir_mv));
        self.view.text_input(cx, ids!(cfg_lim_bow)).set_text(cx, &format!("{:.1}", p.constraints.max_bow_um));
    }

    fn parse_bool(s: &str, fallback: bool) -> bool {
        match s.trim().to_ascii_lowercase().as_str() {
            "true" | "1" | "yes" | "on" | "via" | "cool" => true,
            "false" | "0" | "no" | "off" | "multi" | "core" => false,
            _ => fallback,
        }
    }

    fn parse_config_form(&self, cx: &Cx) -> (DesignParams, Vec<String>) {
        let mut p = self.last_params.clone().unwrap_or_else(DesignParams::candidate_v2_4h);
        let mut warns: Vec<String> = Vec::new();
        let txt = |id: &[LiveId]| self.view.text_input(cx, id).text().trim().to_string();

        let s_ln = txt(ids!(cfg_logic_node));
        if let Some(node) = LogicNode::from_code(&s_ln) {
            p.logic_node = node;
        } else if !s_ln.is_empty() {
            warns.push(format!("logic_node '{s_ln}' ignored"));
        }
        let s_beol = txt(ids!(cfg_beol));
        match s_beol.to_ascii_uppercase().as_str() {
            "7A" | "7NM" | "N7" => p.beol = BeolProfile::B7A,
            "14B" | "B" => p.beol = BeolProfile::B14Custom,
            "14B2" | "B2" => p.beol = BeolProfile::B14B2,
            "14C" | "C" => p.beol = BeolProfile::B14C,
            "14D" | "D" => p.beol = BeolProfile::B14D,
            "20D" | "20NM" | "N20" => p.beol = BeolProfile::B20D,
            "28E" | "28NM" | "E" => p.beol = BeolProfile::B28E,
            _ if !s_beol.is_empty() => warns.push(format!("beol '{s_beol}' ignored")),
            _ => {}
        }
        let s_stk = txt(ids!(cfg_stack_h));
        if let Ok(h) = s_stk.trim_end_matches(|c: char| c == 'h' || c == 'H').parse::<u32>() {
            let hc = h.clamp(1, 12);
            match hc {
                3 => { p.stack = StackHeight::H3; p.stack_layers_override = None; }
                4 => { p.stack = StackHeight::H4; p.stack_layers_override = None; }
                6 => { p.stack = StackHeight::H6; p.stack_layers_override = None; }
                other => { p.stack_layers_override = Some(other); }
            }
        } else if !s_stk.is_empty() {
            warns.push(format!("stack '{s_stk}' ignored"));
        }
        let s_q = txt(ids!(cfg_quads));
        if let Ok(q) = s_q.parse::<u32>() {
            p.rom_quadrants = q.clamp(1, 4);
        } else if !s_q.is_empty() {
            warns.push(format!("quadrants '{s_q}' ignored"));
        }
        let s_qt = txt(ids!(cfg_quant));
        match s_qt.to_ascii_uppercase().as_str() {
            "Q1" => p.quant = QuantProfile::Q1PureW4,
            "Q2" => p.quant = QuantProfile::Q2Qat45,
            "Q3" => p.quant = QuantProfile::Q3Qat50,
            "Q4" => p.quant = QuantProfile::Q4W8,
            "Q5" => p.quant = QuantProfile::Q5W8Slim,
            _ if !s_qt.is_empty() => warns.push(format!("quant '{s_qt}' ignored")),
            _ => {}
        }
        p.via_only_rom = Self::parse_bool(&txt(ids!(cfg_via_only)), p.via_only_rom);

        let parse_u32 = |id: &[LiveId], name: &str, warns: &mut Vec<String>| -> Option<u32> {
            let s = self.view.text_input(cx, id).text().trim().to_string();
            if s.is_empty() { return None; }
            match s.parse::<u32>() {
                Ok(v) => Some(v),
                Err(_) => { warns.push(format!("{name} '{s}' invalid")); None }
            }
        };
        let parse_f64 = |id: &[LiveId], name: &str, warns: &mut Vec<String>| -> Option<f64> {
            let s = self.view.text_input(cx, id).text().trim().to_string();
            if s.is_empty() { return None; }
            match s.parse::<f64>() {
                Ok(v) if v.is_finite() => Some(v),
                _ => { warns.push(format!("{name} '{s}' invalid")); None }
            }
        };

        if let Some(a) = parse_u32(ids!(cfg_base_area), "base_area", &mut warns) {
            p.base_area_mm2 = a.clamp(200, 800);
        }
        if let Some(mc) = parse_u32(ids!(cfg_mac_cnt), "mac_count", &mut warns) {
            let m = mc.clamp(2048, 65536);
            match m {
                4096 => { p.mac = MacArray::Mac4K; p.mac_count_override = None; }
                8192 => { p.mac = MacArray::Mac8K; p.mac_count_override = None; }
                12288 => { p.mac = MacArray::Mac12K; p.mac_count_override = None; }
                16384 => { p.mac = MacArray::Mac16K; p.mac_count_override = None; }
                other => { p.mac_count_override = Some(other); }
            }
        }
        if let Some(clk) = parse_f64(ids!(cfg_clk_mhz), "clock_mhz", &mut warns) {
            p.clock_mhz = clk.clamp(400.0, 2200.0);
        }
        let c_str = txt(ids!(cfg_corner)).to_ascii_uppercase();
        if c_str.contains("SS") {
            p.corner = PvtCorner::Ss85;
        } else if c_str.contains("FF") {
            p.corner = PvtCorner::Ff25;
        } else if c_str.contains("TT") {
            p.corner = PvtCorner::Tt55;
        } else if !c_str.is_empty() {
            warns.push(format!("corner '{c_str}' ignored"));
        }
        if let Some(ts) = parse_f64(ids!(cfg_tsink), "t_sink", &mut warns) {
            let tsc = ts.clamp(10.0, 115.0);
            p.t_sink_override_c = if (tsc - p.corner.t_sink_c()).abs() > 0.1 { Some(tsc) } else { None };
        }
        if let Some(vd) = parse_f64(ids!(cfg_vdd), "vdd", &mut warns) {
            let vdc = vd.clamp(0.55, 1.15);
            let nom = p.corner.vdd_v() * (p.logic_node.vdd_nom_v() / 0.80);
            p.vdd_override_v = if (vdc - nom).abs() > 0.005 { Some(vdc) } else { None };
        }

        if let Some(v) = parse_f64(ids!(cfg_rom_pct), "rom_pct", &mut warns) { p.memory.rom_weight_pct = v.clamp(0.0, 100.0); }
        if let Some(v) = parse_f64(ids!(cfg_sdram_pct), "sdram_pct", &mut warns) { p.memory.sdram_weight_pct = v.clamp(0.0, 100.0); }
        if let Some(v) = parse_f64(ids!(cfg_ssd_pct), "ssd_pct", &mut warns) { p.memory.ssd_weight_pct = v.clamp(0.0, 100.0); }
        if let Some(v) = parse_u32(ids!(cfg_sram_mb), "sram_mb", &mut warns) { p.memory.sram_mb = v.clamp(32, 1024); }
        if let Some(v) = parse_u32(ids!(cfg_sdram_gb), "sdram_gb", &mut warns) { p.memory.sdram_gb = v.clamp(0, 512); }
        if let Some(v) = parse_f64(ids!(cfg_sdram_bw), "sdram_bw", &mut warns) { p.memory.sdram_bw_gbs = v.clamp(10.0, 2048.0); }
        if let Some(v) = parse_u32(ids!(cfg_ssd_gb), "ssd_gb", &mut warns) { p.memory.ssd_gb = v.clamp(0, 8192); }
        if let Some(v) = parse_f64(ids!(cfg_ssd_bw), "ssd_bw", &mut warns) { p.memory.ssd_bw_gbs = v.clamp(0.5, 64.0); }

        if let Some(v) = parse_f64(ids!(cfg_fx), "fx", &mut warns) { p.cost.fx_rmb_per_usd = v.clamp(1.0, 20.0); }
        if let Some(vol) = parse_u32(ids!(cfg_volume), "volume", &mut warns) {
            let vc = vol.clamp(100, 1_000_000);
            match vc {
                1000 => { p.volume = VolumeTier::V1K; p.volume_override = None; }
                5000 => { p.volume = VolumeTier::V5K; p.volume_override = None; }
                10000 => { p.volume = VolumeTier::V10K; p.volume_override = None; }
                50000 => { p.volume = VolumeTier::V50K; p.volume_override = None; }
                100000 => { p.volume = VolumeTier::V100K; p.volume_override = None; }
                other => { p.volume_override = Some(other); }
            }
        }
        if let Some(v) = parse_f64(ids!(cfg_wfr_logic), "logic_wafer", &mut warns) {
            let vc = v.clamp(500.0, 50_000.0);
            p.cost.logic_wafer_usd_override = if (vc - p.logic_node.wafer_cost_usd()).abs() > 0.5 { Some(vc) } else { None };
        }
        if let Some(v) = parse_f64(ids!(cfg_wfr_rom), "rom_wafer", &mut warns) {
            let vc = v.clamp(500.0, 50_000.0);
            p.cost.rom_wafer_usd_override = if (vc - p.beol.wafer_cost_usd()).abs() > 0.5 { Some(vc) } else { None };
        }
        if let Some(v) = parse_f64(ids!(cfg_sdram_px), "sdram_px", &mut warns) { p.cost.sdram_usd_per_gb = v.clamp(0.5, 50.0); }
        if let Some(v) = parse_f64(ids!(cfg_ssd_px), "ssd_px", &mut warns) { p.cost.ssd_usd_per_gb = v.clamp(0.01, 5.0); }
        if let Some(v) = parse_f64(ids!(cfg_pkg_px), "pkg_px", &mut warns) { p.cost.pkg_substrate_usd = v.clamp(5.0, 500.0); }
        if let Some(v) = parse_f64(ids!(cfg_brd_px), "brd_px", &mut warns) { p.cost.board_bom_usd = v.clamp(20.0, 2000.0); }
        if let Some(v) = parse_f64(ids!(cfg_bond_px), "bond_px", &mut warns) {
            let vc = v.clamp(0.5, 50.0);
            p.cost.bond_step_usd_override = if (vc - p.bonding.step_and_attach_usd().0).abs() > 0.05 { Some(vc) } else { None };
        }
        if let Some(v) = parse_f64(ids!(cfg_bond_yld), "bond_yld", &mut warns) { p.cost.bond_yield_per_step = v.clamp(0.85, 0.9999); }

        let s_fps = txt(ids!(cfg_fps));
        match s_fps.to_ascii_lowercase().as_str() {
            "1" | "1fps" => p.skydive = SkydiveFps::Fps1,
            "2" | "2fps" => p.skydive = SkydiveFps::Fps2,
            "5" | "5fps" => p.skydive = SkydiveFps::Fps5,
            _ if !s_fps.is_empty() => warns.push(format!("skydive '{s_fps}' ignored")),
            _ => {}
        }
        let s_ctx = txt(ids!(cfg_ctx));
        match s_ctx.to_ascii_uppercase().as_str() {
            "32K" => p.context = ContextLen::Ctx32K,
            "128K" => p.context = ContextLen::Ctx128K,
            _ if !s_ctx.is_empty() => warns.push(format!("context '{s_ctx}' ignored")),
            _ => {}
        }
        p.mtp_enabled = Self::parse_bool(&txt(ids!(cfg_mtp)), p.mtp_enabled);
        let s_ecc = txt(ids!(cfg_ecc));
        match s_ecc.to_ascii_uppercase().as_str() {
            "SEC" | "SECDED" => p.ecc = EccScheme::SecdedG32,
            "BCH-4" | "BCH4" | "BCH-512" => p.ecc = EccScheme::Bch512T4,
            "BCH-6" | "BCH6" => p.ecc = EccScheme::Bch512T6,
            _ if !s_ecc.is_empty() => warns.push(format!("ecc '{s_ecc}' ignored")),
            _ => {}
        }
        let s_tsv = txt(ids!(cfg_tsv));
        match s_tsv.to_ascii_lowercase().as_str() {
            "cent" | "central" => p.tsv = TsvTopology::Central,
            "semi" | "semidist" => p.tsv = TsvTopology::SemiDist,
            "dist" | "dist16" => p.tsv = TsvTopology::Dist16,
            _ if !s_tsv.is_empty() => warns.push(format!("tsv '{s_tsv}' ignored")),
            _ => {}
        }
        p.uep = if Self::parse_bool(&txt(ids!(cfg_uep)), p.uep == UepPlacement::CoolSramPerimeter) {
            UepPlacement::CoolSramPerimeter
        } else {
            UepPlacement::OverMacCore
        };

        if let Some(v) = parse_f64(ids!(cfg_lim_bom), "max_bom", &mut warns) { p.constraints.max_bom_rmb = v.clamp(1000.0, 50_000.0); }
        if let Some(v) = parse_f64(ids!(cfg_lim_tps), "min_5fps", &mut warns) { p.constraints.min_skydive_tps = v.clamp(50.0, 5000.0); }
        if let Some(v) = parse_f64(ids!(cfg_lim_ttft), "max_ttft", &mut warns) { p.constraints.max_ttft_ms = v.clamp(50.0, 5000.0); }
        if let Some(v) = parse_f64(ids!(cfg_lim_ecc), "min_ecc", &mut warns) { p.constraints.min_ecc_yield_pct = v.clamp(90.0, 99.99); }
        if let Some(v) = parse_f64(ids!(cfg_lim_dt), "max_dt", &mut warns) { p.constraints.max_dt_c = v.clamp(2.0, 30.0); }
        if let Some(v) = parse_f64(ids!(cfg_lim_ir), "max_ir", &mut warns) { p.constraints.max_ir_mv = v.clamp(10.0, 80.0); }
        if let Some(v) = parse_f64(ids!(cfg_lim_bow), "max_bow", &mut warns) { p.constraints.max_bow_um = v.clamp(1.0, 50.0); }
        (p, warns)
    }

    pub fn sync_state(&mut self, cx: &mut Cx, st: &StudioState) {
        self.view.set_visible(cx, st.workspace_modal_open);
        if !st.workspace_modal_open {
            self.armed_discard_target = None;
            return;
        }
        self.apply_theme(cx, st.layout.theme);
        self.apply_lang(cx, st.layout.lang);
        let lang = st.layout.lang;
        self.is_dirty = st.dirty;
        if !st.dirty {
            self.armed_discard_target = None;
        }
        let tab = st.workspace_modal_tab.min(3);
        Self::set_tab_btn(cx, self.view.button(cx, ids!(tab_proj)), tab == 0);
        Self::set_tab_btn(cx, self.view.button(cx, ids!(tab_models)), tab == 1);
        Self::set_tab_btn(cx, self.view.button(cx, ids!(tab_profiles)), tab == 2);
        Self::set_tab_btn(cx, self.view.button(cx, ids!(tab_config)), tab == 3);
        self.view.view(cx, ids!(pane_proj)).set_visible(cx, tab == 0);
        self.view.view(cx, ids!(pane_models)).set_visible(cx, tab == 1);
        self.view.view(cx, ids!(pane_profiles)).set_visible(cx, tab == 2);
        self.view.view(cx, ids!(pane_config)).set_visible(cx, tab == 3);

        // Tab 3: Config (JSON) — re-seed whenever active params or loaded JSON changes
        let cfg_sig = serde_json::to_string(&st.params).unwrap_or_default();
        self.last_params = Some(st.params.clone());
        if self.seeded_cfg_sig != cfg_sig {
            self.seeded_cfg_sig = cfg_sig;
            self.seed_config_inputs(cx, &st.params);
            let path_in = self.view.text_input(cx, ids!(in_cfg_path));
            if !cx.has_key_focus(path_in.area()) {
                if let Some(p) = &st.last_config_json_path {
                    path_in.set_text(cx, &p.display().to_string());
                } else {
                    path_in.set_text(
                        cx,
                        &st.projects_dir.join("configs").join(format!("{}.json", st.project_name)).display().to_string(),
                    );
                }
            }
        }
        self.view.label(cx, ids!(cfg_model_badge)).set_text(
            cx,
            &format!("{}: {} ({}L)", tr(lang, "Model", "模型"), st.params.model.name, st.params.model.num_layers),
        );
        let mut st_lbl = self.view.label(cx, ids!(cfg_status));
        if let Some((is_err, msg)) = &st.config_modal_feedback {
            st_lbl.set_text(cx, msg);
            let sk: f64 = if *is_err { 2.0 } else { 0.0 };
            script_apply_eval!(cx, st_lbl, { draw_text +: { status_kind: #(sk) } });
        } else {
            let verdict = if st.sol.all_pass { tr(lang, "PASS", "通过") } else { tr(lang, "FAIL", "未通过") };
            st_lbl.set_text(
                cx,
                &format!(
                    "{}: {} · BOM ¥{:.0} · 5fps {:.0} t/s · {}/8 {}",
                    tr(lang, "Live", "实时求解"),
                    st.params.summary_tag(),
                    st.sol.econ.som_all_in_rmb,
                    st.sol.timing.skydive_concurrent_tps,
                    st.sol.pass_count,
                    verdict
                ),
            );
            let sk: f64 = if st.sol.all_pass { 0.0 } else { 1.0 };
            script_apply_eval!(cx, st_lbl, { draw_text +: { status_kind: #(sk) } });
        }
        self.config_files.clear();
        let pre_ids = [
            ids!(cfg_pre_0), ids!(cfg_pre_1), ids!(cfg_pre_2),
            ids!(cfg_pre_3), ids!(cfg_pre_4), ids!(cfg_pre_5),
        ];
        for (i, pid) in pre_ids.iter().enumerate() {
            let btn = self.view.button(cx, *pid);
            if let Some((fname, path)) = st.available_config_files.get(i) {
                btn.set_visible(cx, true);
                let short = fname.trim_end_matches(".json");
                let disp = if short.len() > 22 { format!("{}…", &short[..21]) } else { short.to_string() };
                btn.set_text(cx, &disp);
                let is_cur = st.last_config_json_path.as_ref() == Some(path);
                Self::set_tab_btn(cx, btn, is_cur);
                self.config_files.push(path.clone());
            } else {
                btn.set_visible(cx, false);
            }
        }

        // Tab 0: Projects
        if self.seeded_proj_name != st.project_name {
            self.seeded_proj_name = st.project_name.clone();
            self.view.text_input(cx, ids!(in_proj_name)).set_text(cx, &st.project_name);
        }
        let path_disp = st
            .project_path
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| tr(lang, "(unsaved)", "(未保存)").into());
        self.view.label(cx, ids!(proj_status)).set_text(
            cx,
            &format!(
                "{}: {}{} · {}",
                tr(lang, "Active", "当前项目"),
                st.project_name,
                if st.dirty { tr(lang, " * (unsaved)", " * (未保存)") } else { tr(lang, " (saved)", " (已保存)") },
                path_disp
            ),
        );
        self.proj_paths.clear();
        let proj_ids = [
            ids!(proj_row_0), ids!(proj_row_1), ids!(proj_row_2), ids!(proj_row_3),
            ids!(proj_row_4), ids!(proj_row_5), ids!(proj_row_6), ids!(proj_row_7),
            ids!(proj_row_8), ids!(proj_row_9), ids!(proj_row_10), ids!(proj_row_11),
            ids!(proj_row_12), ids!(proj_row_13), ids!(proj_row_14), ids!(proj_row_15),
        ];
        for (i, rid) in proj_ids.iter().enumerate() {
            let mut rv = self.view.view(cx, *rid);
            if let Some((name, path)) = st.available_projects.get(i) {
                rv.set_visible(cx, true);
                self.proj_paths.push(path.clone());
                let is_cur = st.project_path.as_ref() == Some(path);
                let act = if is_cur { 1.0 } else { 0.0 };
                script_apply_eval!(cx, rv, { draw_bg +: { active_on: #(act) } });
                rv.label(cx, ids!(title)).set_text(cx, &format!("{}{}", name, if is_cur { tr(lang, "  ● ACTIVE", "  ● 当前打开") } else { "" }));
                rv.label(cx, ids!(meta)).set_text(cx, ".romproj");
                rv.button(cx, ids!(btn_load)).set_text(cx, tr(lang, "Open", "打开"));
                rv.button(cx, ids!(btn_aux)).set_visible(cx, false);
                rv.button(cx, ids!(btn_del)).set_visible(cx, false);
            } else {
                rv.set_visible(cx, false);
            }
        }

        // Tab 1: Built-in AI Models + HF config.json files
        let builtins = ModelArchitectureSpec::builtins();
        self.model_ids.clear();
        let m_ids = [ids!(m_builtin_0), ids!(m_builtin_1), ids!(m_builtin_2), ids!(m_builtin_3)];
        for (i, rid) in m_ids.iter().enumerate() {
            let mut rv = self.view.view(cx, *rid);
            if let Some(m) = builtins.get(i) {
                rv.set_visible(cx, true);
                self.model_ids.push(m.id.clone());
                let is_cur = st.params.model.id == m.id;
                let act = if is_cur { 1.0 } else { 0.0 };
                script_apply_eval!(cx, rv, { draw_bg +: { active_on: #(act) } });
                rv.label(cx, ids!(title)).set_text(cx, &format!("{}{}", m.name, if is_cur { tr(lang, "  ● ACTIVE", "  ● 当前模型") } else { "" }));
                rv.label(cx, ids!(meta)).set_text(
                    cx,
                    &format!("{:.1}B ({:.1}B act) · {}L · {:.1}GB@Q2", m.total_params_b, m.active_params_b, m.num_layers, m.quant_metrics(rom_studio::physics::QuantProfile::Q2Qat45).2),
                );
                rv.button(cx, ids!(btn_load)).set_text(cx, if is_cur { tr(lang, "Active", "使用中") } else { tr(lang, "Load", "加载") });
                rv.button(cx, ids!(btn_aux)).set_visible(cx, false);
                rv.button(cx, ids!(btn_del)).set_visible(cx, false);
            } else {
                rv.set_visible(cx, false);
            }
        }

        self.model_files.clear();
        let mf_ids = [
            ids!(m_file_0), ids!(m_file_1), ids!(m_file_2), ids!(m_file_3), ids!(m_file_4),
            ids!(m_file_5), ids!(m_file_6), ids!(m_file_7), ids!(m_file_8), ids!(m_file_9),
        ];
        for (i, rid) in mf_ids.iter().enumerate() {
            let rv = self.view.view(cx, *rid);
            if let Some((fname, path)) = st.available_model_files.get(i) {
                rv.set_visible(cx, true);
                self.model_files.push(path.clone());
                rv.label(cx, ids!(title)).set_text(cx, fname);
                rv.label(cx, ids!(meta)).set_text(cx, "HF config.json / ModelSpec");
                rv.button(cx, ids!(btn_load)).set_text(cx, tr(lang, "Import", "导入"));
                rv.button(cx, ids!(btn_aux)).set_visible(cx, false);
                rv.button(cx, ids!(btn_del)).set_visible(cx, false);
            } else {
                rv.set_visible(cx, false);
            }
        }

        // Tab 2: Multi-Profile A/B/C Live Diff
        self.profile_names.clear();
        let pr_ids = [
            ids!(prof_row_0), ids!(prof_row_1), ids!(prof_row_2), ids!(prof_row_3),
            ids!(prof_row_4), ids!(prof_row_5), ids!(prof_row_6), ids!(prof_row_7),
            ids!(prof_row_8), ids!(prof_row_9), ids!(prof_row_10), ids!(prof_row_11),
            ids!(prof_row_12), ids!(prof_row_13), ids!(prof_row_14), ids!(prof_row_15),
        ];
        let entries: Vec<(&String, &rom_studio::physics::DesignParams)> = st.branches.iter().collect();
        for (i, rid) in pr_ids.iter().enumerate() {
            let mut rv = self.view.view(cx, *rid);
            if let Some((name, params)) = entries.get(i) {
                rv.set_visible(cx, true);
                self.profile_names.push((*name).clone());
                let is_act = **name == st.active_branch;
                let act = if is_act { 1.0 } else { 0.0 };
                script_apply_eval!(cx, rv, { draw_bg +: { active_on: #(act) } });
                let sol = solve_tier0_full(params, &st.calibration);
                rv.label(cx, ids!(title)).set_text(
                    cx,
                    &format!(
                        "{}{}  ({})",
                        name,
                        if is_act { " ★" } else { "" },
                        params.summary_tag()
                    ),
                );
                rv.label(cx, ids!(meta)).set_text(
                    cx,
                    &format!(
                        "¥{:.0} · {:.0}t/s · +{:.1}°C · {}/8",
                        sol.econ.som_all_in_rmb,
                        sol.timing.skydive_concurrent_tps,
                        sol.thermal.dt_hotspot_c,
                        sol.pass_count
                    ),
                );
                rv.button(cx, ids!(btn_load)).set_text(cx, if is_act { tr(lang, "Active", "当前") } else { tr(lang, "Load", "加载") });
                rv.button(cx, ids!(btn_aux)).set_visible(cx, true);
                rv.button(cx, ids!(btn_del)).set_visible(cx, *name != &st.baseline_branch && !is_act);
            } else {
                rv.set_visible(cx, false);
            }
        }
        self.view.redraw(cx);
    }

    pub fn collect_rects(&self, cx: &Cx, out: &mut BTreeMap<String, crate::ux_probe::ControlSnapshot>) {
        if !self.view.visible() {
            return;
        }
        let items: [(&str, &[LiveId]); 23] = [
            ("wm_tab_proj", ids!(tab_proj)),
            ("wm_tab_models", ids!(tab_models)),
            ("wm_tab_profiles", ids!(tab_profiles)),
            ("wm_tab_config", ids!(tab_config)),
            ("wm_close", ids!(btn_close)),
            ("wm_in_proj_name", ids!(in_proj_name)),
            ("wm_btn_save", ids!(btn_save)),
            ("wm_btn_save_as", ids!(btn_save_as)),
            ("wm_btn_new", ids!(btn_new)),
            ("wm_m_builtin_0", ids!(m_builtin_0.btn_load)),
            ("wm_m_builtin_1", ids!(m_builtin_1.btn_load)),
            ("wm_m_builtin_2", ids!(m_builtin_2.btn_load)),
            ("wm_m_builtin_3", ids!(m_builtin_3.btn_load)),
            ("wm_m_file_0", ids!(m_file_0.btn_load)),
            ("wm_m_file_1", ids!(m_file_1.btn_load)),
            ("wm_in_prof_name", ids!(in_prof_name)),
            ("wm_btn_save_prof", ids!(btn_save_prof)),
            ("wm_prof_row_0", ids!(prof_row_0.btn_load)),
            ("wm_cfg_path", ids!(in_cfg_path)),
            ("wm_cfg_load", ids!(btn_cfg_load)),
            ("wm_cfg_save", ids!(btn_cfg_save)),
            ("wm_cfg_apply", ids!(btn_cfg_apply)),
            ("wm_cfg_pre_0", ids!(cfg_pre_0)),
        ];
        for (k, id) in items {
            let r = self.view.widget(cx, id).area().rect(cx);
            out.insert(
                k.to_string(),
                crate::ux_probe::ControlSnapshot {
                    rect: crate::ux_probe::rect_arr(r),
                    visible: r.size.x > 1.0 && r.size.y > 1.0,
                },
            );
        }
    }
}

impl Widget for WorkspaceModal {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        self.view.handle_event(cx, event, scope);
        if !self.view.visible() {
            return;
        }
        if let Event::KeyDown(ke) = event {
            if ke.key_code == KeyCode::Escape {
                cx.widget_action(self.widget_uid(), WorkspaceModalAction::Close);
                return;
            }
        }
        let Event::Actions(actions) = event else {
            return;
        };
        let uid = self.widget_uid();

        if self.view.button(cx, ids!(btn_close)).clicked(actions) {
            cx.widget_action(uid, WorkspaceModalAction::Close);
            return;
        }
        if self.view.button(cx, ids!(tab_proj)).clicked(actions) {
            cx.widget_action(uid, WorkspaceModalAction::SelectTab(0));
            return;
        }
        if self.view.button(cx, ids!(tab_models)).clicked(actions) {
            cx.widget_action(uid, WorkspaceModalAction::SelectTab(1));
            return;
        }
        if self.view.button(cx, ids!(tab_profiles)).clicked(actions) {
            cx.widget_action(uid, WorkspaceModalAction::SelectTab(2));
            return;
        }
        if self.view.button(cx, ids!(tab_config)).clicked(actions) {
            cx.widget_action(uid, WorkspaceModalAction::SelectTab(3));
            return;
        }

        // Config (JSON) Tab Actions
        let cfg_path_ret = self.view.text_input(cx, ids!(in_cfg_path)).returned(actions).is_some();
        if self.view.button(cx, ids!(btn_cfg_load)).clicked(actions) || cfg_path_ret {
            let p = self.view.text_input(cx, ids!(in_cfg_path)).text().trim().to_string();
            if !p.is_empty() {
                cx.widget_action(uid, WorkspaceModalAction::LoadConfigJson(PathBuf::from(p)));
                return;
            }
        }
        if self.view.button(cx, ids!(btn_cfg_save)).clicked(actions) {
            let (parsed, warnings) = self.parse_config_form(cx);
            let path_or_name = self.view.text_input(cx, ids!(in_cfg_path)).text().trim().to_string();
            cx.widget_action(
                uid,
                WorkspaceModalAction::SaveConfigJson {
                    params: Box::new(parsed),
                    path_or_name,
                    warnings,
                },
            );
            return;
        }
        if self.view.button(cx, ids!(btn_cfg_apply)).clicked(actions) {
            let (parsed, warnings) = self.parse_config_form(cx);
            cx.widget_action(
                uid,
                WorkspaceModalAction::ApplyConfigParams {
                    params: Box::new(parsed),
                    warnings,
                },
            );
            return;
        }
        if self.view.button(cx, ids!(btn_cfg_reset)).clicked(actions) {
            cx.widget_action(uid, WorkspaceModalAction::ResetConfigDefaults);
            return;
        }
        let pre_ids = [
            ids!(cfg_pre_0), ids!(cfg_pre_1), ids!(cfg_pre_2),
            ids!(cfg_pre_3), ids!(cfg_pre_4), ids!(cfg_pre_5),
        ];
        for (i, pid) in pre_ids.iter().enumerate() {
            if self.view.button(cx, *pid).clicked(actions) {
                if let Some(p) = self.config_files.get(i) {
                    cx.widget_action(uid, WorkspaceModalAction::LoadConfigJson(p.clone()));
                    return;
                }
            }
        }

        // Project actions
        if self.view.button(cx, ids!(btn_save)).clicked(actions) {
            cx.widget_action(uid, WorkspaceModalAction::SaveProject);
            return;
        }
        if self.view.button(cx, ids!(btn_save_as)).clicked(actions) {
            let name = self.view.text_input(cx, ids!(in_proj_name)).text().trim().to_string();
            cx.widget_action(uid, WorkspaceModalAction::SaveProjectAs(name));
            return;
        }
        if self.view.button(cx, ids!(btn_new)).clicked(actions) {
            let name = self.view.text_input(cx, ids!(in_proj_name)).text().trim().to_string();
            let key = format!("new:{name}");
            if self.is_dirty && self.armed_discard_target.as_deref() != Some(key.as_str()) {
                self.armed_discard_target = Some(key);
                self.view.label(cx, ids!(proj_status)).set_text(
                    cx,
                    "⚠ UNSAVED CHANGES — Click 'New Project' again to confirm discard, or click 'Save ⌘S' first!",
                );
                self.view.redraw(cx);
                return;
            }
            self.armed_discard_target = None;
            cx.widget_action(uid, WorkspaceModalAction::NewProject(name));
            return;
        }
        let proj_ids = [
            ids!(proj_row_0), ids!(proj_row_1), ids!(proj_row_2), ids!(proj_row_3),
            ids!(proj_row_4), ids!(proj_row_5), ids!(proj_row_6), ids!(proj_row_7),
            ids!(proj_row_8), ids!(proj_row_9), ids!(proj_row_10), ids!(proj_row_11),
            ids!(proj_row_12), ids!(proj_row_13), ids!(proj_row_14), ids!(proj_row_15),
        ];
        for (i, rid) in proj_ids.iter().enumerate() {
            if self.view.view(cx, *rid).button(cx, ids!(btn_load)).clicked(actions) {
                if let Some(p) = self.proj_paths.get(i) {
                    let key = format!("open:{}", p.display());
                    if self.is_dirty && self.armed_discard_target.as_deref() != Some(key.as_str()) {
                        self.armed_discard_target = Some(key);
                        self.view.label(cx, ids!(proj_status)).set_text(
                            cx,
                            "⚠ UNSAVED CHANGES — Click 'Open' again to discard unsaved edits, or click 'Save ⌘S' first!",
                        );
                        self.view.redraw(cx);
                        return;
                    }
                    self.armed_discard_target = None;
                    cx.widget_action(uid, WorkspaceModalAction::OpenProject(p.clone()));
                    return;
                }
            }
        }

        // Model actions
        let m_ids = [ids!(m_builtin_0), ids!(m_builtin_1), ids!(m_builtin_2), ids!(m_builtin_3)];
        for (i, rid) in m_ids.iter().enumerate() {
            if self.view.view(cx, *rid).button(cx, ids!(btn_load)).clicked(actions) {
                if let Some(mid) = self.model_ids.get(i) {
                    cx.widget_action(uid, WorkspaceModalAction::SelectBuiltinModel(mid.clone()));
                    return;
                }
            }
        }
        if self.view.button(cx, ids!(btn_import_path)).clicked(actions) {
            let p = self.view.text_input(cx, ids!(in_model_path)).text().trim().to_string();
            if !p.is_empty() {
                cx.widget_action(uid, WorkspaceModalAction::ImportModelFile(PathBuf::from(p)));
                return;
            }
        }
        let mf_ids = [
            ids!(m_file_0), ids!(m_file_1), ids!(m_file_2), ids!(m_file_3), ids!(m_file_4),
            ids!(m_file_5), ids!(m_file_6), ids!(m_file_7), ids!(m_file_8), ids!(m_file_9),
        ];
        for (i, rid) in mf_ids.iter().enumerate() {
            if self.view.view(cx, *rid).button(cx, ids!(btn_load)).clicked(actions) {
                if let Some(p) = self.model_files.get(i) {
                    cx.widget_action(uid, WorkspaceModalAction::ImportModelFile(p.clone()));
                    return;
                }
            }
        }

        // Profile actions
        let prof_ret = self.view.text_input(cx, ids!(in_prof_name)).returned(actions).is_some();
        if self.view.button(cx, ids!(btn_save_prof)).clicked(actions) || prof_ret {
            let name = self.view.text_input(cx, ids!(in_prof_name)).text().trim().to_string();
            cx.widget_action(uid, WorkspaceModalAction::SaveProfile(name));
            self.view.text_input(cx, ids!(in_prof_name)).set_text(cx, "");
            return;
        }
        let pr_ids = [
            ids!(prof_row_0), ids!(prof_row_1), ids!(prof_row_2), ids!(prof_row_3),
            ids!(prof_row_4), ids!(prof_row_5), ids!(prof_row_6), ids!(prof_row_7),
            ids!(prof_row_8), ids!(prof_row_9), ids!(prof_row_10), ids!(prof_row_11),
            ids!(prof_row_12), ids!(prof_row_13), ids!(prof_row_14), ids!(prof_row_15),
        ];
        for (i, rid) in pr_ids.iter().enumerate() {
            let rv = self.view.view(cx, *rid);
            if rv.button(cx, ids!(btn_load)).clicked(actions) {
                if let Some(name) = self.profile_names.get(i) {
                    cx.widget_action(uid, WorkspaceModalAction::LoadProfile(name.clone()));
                    return;
                }
            }
            if rv.button(cx, ids!(btn_aux)).clicked(actions) {
                if let Some(name) = self.profile_names.get(i) {
                    cx.widget_action(uid, WorkspaceModalAction::ExportProfileJson(name.clone()));
                    return;
                }
            }
            if rv.button(cx, ids!(btn_del)).clicked(actions) {
                if let Some(name) = self.profile_names.get(i) {
                    cx.widget_action(uid, WorkspaceModalAction::DeleteProfile(name.clone()));
                    return;
                }
            }
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        self.view.draw_walk(cx, scope, walk)
    }
}

impl WorkspaceModalRef {
    pub fn sync_state(&self, cx: &mut Cx, st: &StudioState) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.sync_state(cx, st);
        }
    }
    pub fn action(&self, actions: &Actions) -> WorkspaceModalAction {
        if let Some(item) = actions.find_widget_action(self.widget_uid()) {
            return item.cast();
        }
        WorkspaceModalAction::None
    }
    pub fn collect_rects(&self, cx: &Cx, out: &mut BTreeMap<String, crate::ux_probe::ControlSnapshot>) {
        if let Some(inner) = self.borrow() {
            inner.collect_rects(cx, out);
        }
    }
}
