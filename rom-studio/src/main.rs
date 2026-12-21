//! ROM-3D Studio v3 — Principal-Grade Agentic 3D-ROM Co-Design & Multi-Physics EDA Workbench.
//!
//! Full V3 Architecture:
//! - Multi-Model Architecture Decoupling (4 built-ins + HuggingFace `config.json` / custom JSON import).
//! - `.romproj` Project Persistence (New / Open / Save / Save As + dirty `*` + cold-restart restore)
//!   + Multi-Snapshot Profile Manager (`.romparam.json` + A/B/C Diff) + 64-Step Undo/Redo (`⌘Z`/`⇧⌘Z`).
//! - Real Draggable Splitters on EVERY pane & sub-pane + Per-Viewport Maximize & Restore (`⤢`/`Esc`).
//! - Collapsible 8-Node Parameter Hierarchy Tree with live search, custom numeric entry, editable gate limits,
//!   `via_only_rom` strategy, and custom Pareto sweep axes.
//! - True Optical 2D Zoom (`0.5×..20×`), Pan, Box-Zoom, Fit (`F`), 2D Measurement Ruler (`M`),
//!   SPICE3 & TimeCursor A/B Cursors, Bidirectional Cross-Probing, and Inline Tier-2 Artifact Viewer.
//! - Local OpenAI Codex ONLY (`codex app-server --listen stdio://` + 18-tool `0600` Unix MCP socket).

mod i18n;
mod model;
mod theme;
mod ux_probe;
mod widgets;

use i18n::{build_diagnose_fix_prompt, gate_hover_explanation, tr};
use makepad_widgets::*;
use model::{
    CadTool, ChatMessage, ChatRole, DocTab, DockMode, DrawerTab, FieldOverlay, PaneId, Perspective,
    StudioState, ViewMode, ViewportLayout,
};
use rom_studio::codex_bridge::{
    CodexRuntimeManager, CodexUiEvent, CodexWorkerCmd, HostBridgeEvent, HostRomDispatcher,
    SharedHostState,
};
use rom_studio::physics::{
    export_tier2_signoff_pack, load_scope_from_waveform_file,
    run_custom_pareto_sweep, run_mixed_signal_scope_sim, run_tier1_verification, solve_tier0_full,
    CostModelSpec, DesignParams, ModelArchitectureSpec, PvtCorner, ScopeFilter, ScopeSignalKind,
    StackHeight, Tier1VerifyReport, UepPlacement, VolumeTier,
};
use rom_studio::workspace::{
    list_config_files, list_model_files, list_workspace_files, load_config_json, load_workspace,
    now_unix_s, read_last_workspace_path, sanitize_filename, save_config_json, save_profile_file,
    save_workspace, write_last_workspace_path, LayoutPrefs, UiLang, UiTheme, UndoSnapshot,
    WorkspaceFile,
};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::sync::{mpsc, Arc, Mutex};
use theme::{set_btn_light, set_label_light, set_view_light};
use ux_probe::{rect_arr, write_snapshot, ControlSnapshot, StudioUxSnapshot};
use widgets::{
    agent_onboarding::{AgentOnboardingPaneWidgetRefExt, OnboardingAction},
    agent_pane::{AgentPaneAction, AgentPaneWidgetRefExt},
    approval_modal::{ApprovalAction, ApprovalModalWidgetRefExt},
    artifact_viewer::{ArtifactViewerAction, ArtifactViewerWidgetRefExt},
    bottom_drawer::{BottomDrawerAction, BottomDrawerWidgetRefExt},
    command_palette::{CommandPaletteAction, CommandPaletteWidgetRefExt},
    eda_canvas::{EdaCanvasAction, EdaCanvasWidgetRefExt, InternalSplitKind},
    help_modal::{HelpModalAction, HelpModalWidgetRefExt},
    param_tree::{next_pareto_axis, ParamTreeAction, ParamTreeWidgetRefExt},
    ribbon_bar::{RibbonAction, RibbonBarWidgetRefExt},
    splitter::{DragSplitterWidgetRefExt, ResizableSlotWidgetRefExt, SplitterAction},
    workspace_modal::{WorkspaceModalAction, WorkspaceModalWidgetRefExt},
};

app_main!(App);

script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*

    let DocTabBtn = Button{
        width: Fit height: 22
        padding: Inset{left: 5 right: 5 top: 0 bottom: 0}
        draw_bg +: {
            active_on: instance(0.0)
            light_on: instance(0.0)
            pixel: fn() {
                let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                sdf.box(0.5, 0.5, self.rect_size.x - 1.0, self.rect_size.y - 1.0, 3.5)
                let idle_bg = mix(#x11172300, #xF1F5F900, self.light_on)
                let hov_bg  = mix(#x192336, #xE2E8F0, self.light_on)
                let act_bg  = mix(#x152236, #xFFFFFF, self.light_on)
                sdf.fill_keep(mix(mix(idle_bg, hov_bg, self.hover), act_bg, self.active_on))
                let br = mix(#x00000000, mix(#x2B3F5E, #xCBD5E1, self.light_on), self.active_on)
                sdf.stroke(br, 1.0)
                let bot = step(self.rect_size.y - 2.0, self.pos.y * self.rect_size.y) * self.active_on
                let acc = mix(#x38BDF8, #x0284C7, self.light_on)
                return mix(sdf.result, acc, bot)
            }
        }
        draw_text +: {
            active_on: instance(0.0)
            light_on: instance(0.0)
            text_style: mod.widgets.eda.FONT_BOLD{font_size: 9.2}
            get_color: fn() {
                let idle_c = mix(#x8A99B3, #x475569, self.light_on)
                let act_c  = mix(#xF1F6FF, #x0284C7, self.light_on)
                return mix(idle_c, act_c, self.active_on)
            }
        }
    }

    let RailBtn = Button{
        width: 36 height: 42
        padding: Inset{left: 2 right: 2 top: 2 bottom: 2}
        draw_bg +: {
            active_on: instance(0.0)
            alert_on: instance(0.0)
            light_on: instance(0.0)
            pixel: fn() {
                let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                sdf.box(0.5, 0.5, self.rect_size.x - 1.0, self.rect_size.y - 1.0, 5.0)
                let idle_bg = mix(#x111723, #xF1F5F9, self.light_on)
                let hov_bg  = mix(#x1B263B, #xE2E8F0, self.light_on)
                let act_bg  = mix(#x0F3356, #xDBEAFE, self.light_on)
                let alt_bg  = mix(#x4B141E, #xFEE2E2, self.light_on)
                let base_bg = mix(mix(idle_bg, hov_bg, self.hover), act_bg, self.active_on)
                sdf.fill_keep(mix(base_bg, alt_bg, self.alert_on))
                let idle_br = mix(#x202A3D, #xCBD5E1, self.light_on)
                let act_br  = mix(#x38BDF8, #x0284C7, self.light_on)
                let alt_br  = mix(#xF87171, #xDC2626, self.light_on)
                sdf.stroke(mix(mix(idle_br, act_br, self.active_on), alt_br, self.alert_on), 1.0)
                return sdf.result
            }
        }
        draw_text +: {
            active_on: instance(0.0)
            alert_on: instance(0.0)
            light_on: instance(0.0)
            text_style: mod.widgets.eda.FONT_BOLD{font_size: 8.6}
            get_color: fn() {
                let idle_c = mix(#x96A4BC, #x334155, self.light_on)
                let act_c  = mix(#xE6F4FF, #x0369A1, self.light_on)
                let alt_c  = mix(#xFCA5A5, #xB91C1C, self.light_on)
                return mix(mix(idle_c, act_c, self.active_on), alt_c, self.alert_on)
            }
        }
    }

    startup() do #(App::script_component(vm)){
        ui: Root{
            main_window := Window{
                window.title: "ROM-3D Studio v5 · Canvas-First Ribbon & Focus Pro-EDA Workbench"
                window.inner_size: vec2(1440, 880)
                pass.clear_color: #x090C11

                body +: {
                    flow: Overlay
                    show_bg: true
                    draw_bg +: { pixel: fn() { return #x090C11 } }

                    // ══ MAIN VERTICAL WORKBENCH SHELL (V5.0 Office/AEDT Ribbon + Tabbed MDI Focus!) ══
                    shell_col := View{
                        width: Fill height: Fill flow: Down spacing: 0
                        show_bg: true
                        draw_bg +: {
                            light_on: instance(0.0)
                            pixel: fn() { return mix(#x090C11, #xECF1F7, self.light_on) }
                        }

                        // ── 26px FLUENT MENU + 64px COLLAPSIBLE 5-TAB CONTEXTUAL RIBBON ──
                        ribbon_bar := mod.widgets.RibbonBar{}

                        // ── 24px ATOMIC *.req.splash 8-GATE MICRO PROOF STRIP (All 8 Chips Cross-Probed!) ──
                        proofbar := View{
                            width: Fill height: 24 flow: Right align: Align{y: 0.5} spacing: 4
                            padding: Inset{left: 8 right: 8 top: 0 bottom: 0}
                            show_bg: true
                            draw_bg +: {
                                light_on: instance(0.0)
                                pixel: fn() {
                                    let b = step(self.rect_size.y - 1.0, self.pos.y * self.rect_size.y)
                                    return mix(mix(#x0B0E15, #xF8FAFC, self.light_on), mix(#x1C2332, #xCBD5E1, self.light_on), b)
                                }
                            }
                            g_cap := mod.widgets.eda.GateChip{ height: 18 text: "CAP 22.5GB" }
                            g_5fps := mod.widgets.eda.GateChip{ height: 18 text: "5FPS 540t/s" }
                            g_ttft := mod.widgets.eda.GateChip{ height: 18 text: "TTFT 375ms" }
                            g_ecc := mod.widgets.eda.GateChip{ height: 18 text: "ECC 100.00%" }
                            g_dt := mod.widgets.eda.GateChip{ height: 18 text: "ΔT +4.4°C" }
                            g_ir := mod.widgets.eda.GateChip{ height: 18 text: "IR 21.1mV" }
                            g_bow := mod.widgets.eda.GateChip{ height: 18 text: "BOW 4.8µm" }
                            g_bom := mod.widgets.eda.GateChip{ height: 18 text: "BOM ¥5,859" }
                            View{width: Fill height: 1}
                            proof_corner_lbl := Label{
                                width: Fit max_lines: 1 text: "TT 55°C · 0.75V · 14nm"
                                draw_text +: {
                                    light_on: instance(0.0)
                                    text_style: mod.widgets.eda.FONT_MONO{font_size: 9.0}
                                    get_color: fn() { return mix(#x6F7D94, #x475569, self.light_on) }
                                }
                            }
                            proof_pass_lbl := Label{
                                width: Fit max_lines: 1 text: "8/8 PASS"
                                draw_text +: {
                                    pass_ok: instance(1.0)
                                    light_on: instance(0.0)
                                    text_style: mod.widgets.eda.FONT_MONO{font_size: 9.3}
                                    get_color: fn() {
                                        let bad_c = mix(#xFF7B7B, #xB91C1C, self.light_on)
                                        let ok_c = mix(#x5BE393, #x15803D, self.light_on)
                                        return mix(bad_c, ok_c, self.pass_ok)
                                    }
                                }
                            }
                        }

                        // ── MAIN WORKBENCH BODY (44px Edge Rails + Collapsible Drawers + Hero MDI Canvas!) ──
                        work_col := View{
                            width: Fill height: Fill flow: Down spacing: 0

                            work_row := View{
                                width: Fill height: Fill flow: Right spacing: 0

                                // Left 44px Collapsible Edge Tool Rail (Zero Cramped Always-Open Sidebars!)
                                left_rail := View{
                                    width: 44 height: Fill flow: Down align: Align{x: 0.5} spacing: 6
                                    padding: Inset{left: 4 right: 4 top: 8 bottom: 8}
                                    show_bg: true
                                    draw_bg +: {
                                        light_on: instance(0.0)
                                        pixel: fn() {
                                            let r = step(self.rect_size.x - 1.0, self.pos.x * self.rect_size.x)
                                            return mix(mix(#x0B0F17, #xF1F5F9, self.light_on), mix(#x1C2434, #xCBD5E1, self.light_on), r)
                                        }
                                    }
                                    r_l_tree := RailBtn{ text: "☰\nTree" }
                                    r_l_gates := RailBtn{ text: "8G\nSpec" }
                                    r_l_diff := RailBtn{ text: "Δ\nDiff" }
                                    View{ width: 1 height: Fill }
                                    r_l_cfg := RailBtn{ text: "⚙\nCfg" }
                                }

                                // Left Collapsible & Resizable Parameter Hierarchy Tree (Defaults CLOSED for >=76% Canvas!)
                                inspector_slot := mod.widgets.ResizableSlot{
                                    visible: false
                                    width: 268 height: Fill
                                    param_tree := mod.widgets.ParamTree{}
                                }

                                // Draggable Vertical Splitter: Inspector | Center
                                split_insp := mod.widgets.DragSplitterV{ visible: false }

                                // Center Workbench Column (28px Document Tab Bar + Optional Scope Bar + Hero Canvas + On-Demand Dock)
                                center_col := View{
                                    width: Fill height: Fill flow: Down spacing: 0

                                    // 28px Document Viewport Tab Bar + 1-Up / 2-Up / 4-Up / Zen Switcher
                                    doc_tab_bar := View{
                                        width: Fill height: 28 flow: Right align: Align{y: 0.5} spacing: 2
                                        padding: Inset{left: 6 right: 6 top: 0 bottom: 0}
                                        show_bg: true
                                        draw_bg +: {
                                            light_on: instance(0.0)
                                            pixel: fn() {
                                                let b = step(self.rect_size.y - 1.0, self.pos.y * self.rect_size.y)
                                                return mix(mix(#x0E131D, #xF1F5F9, self.light_on), mix(#x1E2738, #xCBD5E1, self.light_on), b)
                                            }
                                        }
                                        dt_twin := DocTabBtn{ text: "3D Twin" }
                                        dt_pareto := DocTabBtn{ text: "Pareto" }
                                        dt_spice := DocTabBtn{ text: "SPICE" }
                                        dt_pdn := DocTabBtn{ text: "PDN/Bow" }
                                        dt_ber := DocTabBtn{ text: "BER/ECC" }
                                        dt_scope := DocTabBtn{ text: "Scope" }
                                        dt_signoff := DocTabBtn{ text: "Signoff" }
                                        btn_restore_max := mod.widgets.eda.PrimaryBtn{ visible: false height: 20 padding: Inset{left: 6 right: 6} text: "⤡ Restore" }
                                        View{ width: Fill height: 1 }
                                        grp_2up_ctrls := View{
                                            visible: false
                                            width: Fit height: Fit flow: Right align: Align{y: 0.5} spacing: 2
                                            btn_pair_tab := mod.widgets.eda.MiniSegBtn{ padding: Inset{left: 5 right: 5} text: "+ Pareto ▾" }
                                            btn_split_dir := mod.widgets.eda.MiniSegBtn{ padding: Inset{left: 5 right: 5} text: "◫ L/R" }
                                        }
                                        vl_focus := mod.widgets.eda.MiniSegBtn{ padding: Inset{left: 4 right: 4} text: "▣ 1-Up" }
                                        vl_2up := mod.widgets.eda.MiniSegBtn{ padding: Inset{left: 4 right: 4} text: "◫ 2-Up" }
                                        vl_4up := mod.widgets.eda.MiniSegBtn{ padding: Inset{left: 4 right: 4} text: "⊞ 4-Up" }
                                        vl_zen := mod.widgets.eda.MiniSegBtn{ padding: Inset{left: 4 right: 4} text: "⤢ Zen" }
                                    }

                                    // Contextual 26px Mixed-Signal Scope Bar (visible ONLY when Scope is active in Hero, 2-Up, or Bottom Dock!)
                                    scope_bar := View{
                                        visible: false
                                        width: Fill height: 26 flow: Right align: Align{y: 0.5} spacing: 3
                                        padding: Inset{left: 8 right: 8 top: 0 bottom: 0}
                                        show_bg: true
                                        draw_bg +: {
                                            light_on: instance(0.0)
                                            pixel: fn() {
                                                let b = step(self.rect_size.y - 1.0, self.pos.y * self.rect_size.y)
                                                return mix(mix(#x0B1019, #xF1F5F9, self.light_on), mix(#x1B2538, #xCBD5E1, self.light_on), b)
                                            }
                                        }
                                        btn_scope_run := mod.widgets.eda.PrimaryBtn{ height: 20 padding: Inset{left: 7 right: 7} text: "▶ Run Sim" }
                                        btn_scope_open := mod.widgets.eda.EdaBtn{ height: 20 padding: Inset{left: 6 right: 6 top: 0 bottom: 0} text: "Open .vcd" }
                                        sc_f_all := mod.widgets.eda.MiniSegBtn{ padding: Inset{left: 5 right: 5} text: "All" }
                                        sc_f_dig := mod.widgets.eda.MiniSegBtn{ padding: Inset{left: 5 right: 5} text: "Dig" }
                                        sc_f_ana := mod.widgets.eda.MiniSegBtn{ padding: Inset{left: 5 right: 5} text: "Ana" }
                                        sc_f_err := mod.widgets.eda.MiniSegBtn{ padding: Inset{left: 5 right: 5} text: "ECC" }
                                        sc_radix := mod.widgets.eda.MiniSegBtn{ padding: Inset{left: 6 right: 6} text: "HEX" }
                                        sc_prev_edge := mod.widgets.eda.MiniSegBtn{ padding: Inset{left: 5 right: 5} text: "◄ Edge" }
                                        sc_next_edge := mod.widgets.eda.MiniSegBtn{ padding: Inset{left: 5 right: 5} text: "Edge ►" }
                                        sc_zm_out := mod.widgets.eda.MiniSegBtn{ padding: Inset{left: 5 right: 5} text: "−" }
                                        sc_zm_in := mod.widgets.eda.MiniSegBtn{ padding: Inset{left: 5 right: 5} text: "+" }
                                        sc_fit := mod.widgets.eda.MiniSegBtn{ padding: Inset{left: 5 right: 5} text: "Fit" }
                                        scope_meas_pill := View{
                                            width: Fill height: 19 align: Align{x: 1.0 y: 0.5}
                                            padding: Inset{left: 7 right: 12 top: 0 bottom: 0}
                                            show_bg: true
                                            draw_bg +: {
                                                light_on: instance(0.0)
                                                pixel: fn() {
                                                    let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                                                    sdf.box(0.5, 0.5, self.rect_size.x - 1.0, self.rect_size.y - 1.0, 3.0)
                                                    sdf.fill_keep(mix(#x0A1424, #xE0F2FE, self.light_on))
                                                    sdf.stroke(mix(#x2B4B74, #x7DD3FC, self.light_on), 1.0)
                                                    return sdf.result
                                                }
                                            }
                                            scope_bar_info := Label{
                                                width: Fit max_lines: 1 text_overflow: Ellipsis
                                                text: "Δt=+15.1ns · wellen v0.25"
                                                draw_text +: {
                                                    light_on: instance(0.0)
                                                    text_style: mod.widgets.eda.FONT_MONO{font_size: 8.8}
                                                    get_color: fn() { return mix(#xD4ECFF, #x0369A1, self.light_on) }
                                                }
                                            }
                                        }
                                    }

                                    // GPU Physics & CAD Hero Viewport (+ Floating Exit-Zen Pill in Zen Mode!)
                                    canvas_wrap := View{
                                        width: Fill height: Fill flow: Overlay
                                        eda_canvas := mod.widgets.EdaCanvas{}
                                        zen_exit_wrap := View{
                                            visible: false
                                            width: Fill height: Fit
                                            align: Align{x: 1.0 y: 0.0}
                                            padding: Inset{top: 8 right: 10 left: 0 bottom: 0}
                                            btn_exit_zen := mod.widgets.eda.PrimaryBtn{
                                                height: 24 padding: Inset{left: 10 right: 10}
                                                text: "⤡ Exit Zen (Esc)"
                                            }
                                        }
                                    }

                                    // Draggable Horizontal Splitter: Canvas / Bottom Instrument Dock
                                    split_drawer := mod.widgets.DragSplitterH{ visible: false }

                                    // On-Demand Collapsible, Resizable & Maximizable Bottom Instrument Dock (0px when closed!)
                                    bottom_drawer_slot := mod.widgets.ResizableSlot{
                                        visible: false
                                        width: Fill height: 222
                                        flow: Down spacing: 0
                                        bottom_drawer := mod.widgets.BottomDrawer{}

                                        // Dockable Mixed-Signal Scope Instrument
                                        scope_dock_wrap := View{
                                            visible: false
                                            width: Fill height: Fill flow: Down spacing: 0
                                            scope_canvas := mod.widgets.EdaCanvas{ scope_only: true }
                                        }
                                    }
                                }

                                // Draggable Vertical Splitter: Center | Right Codex
                                split_codex_r := mod.widgets.DragSplitterV{ visible: false }

                                // Right Push-Docked Resizable & Maximizable Codex Pane (Defaults CLOSED!)
                                right_agent_slot := mod.widgets.ResizableSlot{
                                    visible: false
                                    width: 368 height: Fill
                                    agent_right := mod.widgets.AgentPane{}
                                }

                                // Right 44px Collapsible Edge Tool Rail (AI Copilot + Live Gate Failure Alert + 2D+Scope!)
                                right_rail := View{
                                    width: 44 height: Fill flow: Down align: Align{x: 0.5} spacing: 6
                                    padding: Inset{left: 4 right: 4 top: 8 bottom: 8}
                                    show_bg: true
                                    draw_bg +: {
                                        light_on: instance(0.0)
                                        pixel: fn() {
                                            let l = 1.0 - step(1.0, self.pos.x * self.rect_size.x)
                                            return mix(mix(#x0B0F17, #xF1F5F9, self.light_on), mix(#x1C2434, #xCBD5E1, self.light_on), l)
                                        }
                                    }
                                    r_r_ai := RailBtn{ text: "✦\nAI" }
                                    r_r_diag := RailBtn{ text: "✓\n8/8" }
                                    r_r_wave := RailBtn{ text: "〜\n2D+W" }
                                }
                            }

                            // Draggable Horizontal Splitter: WorkRow / Bottom Codex
                            split_codex_b := mod.widgets.DragSplitterH{ visible: false }

                            // Wide Bottom Push-Docked Resizable Codex Pane
                            bottom_agent_slot := mod.widgets.ResizableSlot{
                                visible: false
                                width: Fill height: 214
                                agent_bottom := mod.widgets.AgentPane{}
                            }
                        }

                        // ── 24px STATUS BAR (+ 1-Click Bottom Instrument Dock Launchers) ──
                        statusbar := View{
                            width: Fill height: 24 flow: Right align: Align{y: 0.5} spacing: 6
                            padding: Inset{left: 10 right: 10 top: 0 bottom: 0}
                            show_bg: true
                            draw_bg +: {
                                light_on: instance(0.0)
                                pixel: fn() {
                                    let t = 1.0 - step(1.0, self.pos.y * self.rect_size.y)
                                    return mix(mix(#x0B0E15, #xF1F5F9, self.light_on), mix(#x1D2434, #xCBD5E1, self.light_on), t)
                                }
                            }
                            status_left := Label{
                                width: Fill max_lines: 1 text_overflow: Ellipsis
                                text: "● Tier-0 Coupled Ready"
                                draw_text +: {
                                    light_on: instance(0.0)
                                    text_style: mod.widgets.eda.FONT_MONO{font_size: 9.2}
                                    get_color: fn() { return mix(#x7B8A9F, #x334155, self.light_on) }
                                }
                            }
                            sb_tc := mod.widgets.eda.MiniSegBtn{ height: 17 padding: Inset{left: 5 right: 5} text: "⏱ 40L" }
                            sb_gates := mod.widgets.eda.MiniSegBtn{ height: 17 padding: Inset{left: 5 right: 5} text: "8-Gates" }
                            sb_solv := mod.widgets.eda.MiniSegBtn{ height: 17 padding: Inset{left: 5 right: 5} text: "Solvers" }
                            status_right := Label{
                                width: Fit max_lines: 1
                                text: "Codex Local: probing · MCP 18"
                                draw_text +: {
                                    light_on: instance(0.0)
                                    text_style: mod.widgets.eda.FONT_MONO{font_size: 9.2}
                                    get_color: fn() { return mix(#x68768C, #x475569, self.light_on) }
                                }
                            }
                        }
                    }

                    // ══ OVERLAY LAYERS ══
                    onboarding_pane := mod.widgets.AgentOnboardingPane{}
                    workspace_modal := mod.widgets.WorkspaceModal{}
                    help_modal := mod.widgets.HelpModal{}
                    artifact_viewer := mod.widgets.ArtifactViewer{}
                    cmd_palette := mod.widgets.CommandPalette{}
                    approval_modal := mod.widgets.ApprovalModal{}
                }
            }
        }
    }
}

#[derive(Script, ScriptHook)]
pub struct App {
    #[live]
    ui: WidgetRef,
    #[rust]
    state: Option<StudioState>,
    #[rust]
    host_state: Option<Arc<Mutex<SharedHostState>>>,
    #[rust]
    dispatcher: Option<Arc<HostRomDispatcher>>,
    #[rust]
    host_rx: Option<mpsc::Receiver<HostBridgeEvent>>,
    #[rust]
    codex_mgr: Option<CodexRuntimeManager>,
    #[rust]
    tier1_rx: Option<mpsc::Receiver<Tier1VerifyReport>>,
    #[rust]
    poll_timer: Timer,
    #[rust]
    initialized: bool,
    #[rust]
    snapshot_path: Option<PathBuf>,
    #[rust]
    last_theme: Option<UiTheme>,
    #[rust]
    last_lang: Option<UiLang>,
}

impl App {
    fn is_text_input_focused(&self, cx: &Cx) -> bool {
        if self.ui.param_tree(cx, ids!(param_tree)).has_text_focus(cx) {
            return true;
        }
        if cx.has_key_focus(self.ui.view(cx, ids!(agent_right)).text_input(cx, ids!(prompt_input)).area()) {
            return true;
        }
        if cx.has_key_focus(self.ui.view(cx, ids!(agent_bottom)).text_input(cx, ids!(prompt_input)).area()) {
            return true;
        }
        false
    }

    /// Keep baseline & all branches synchronized with the active AI model whenever a Config JSON
    /// switches models (prevents stale cross-model diffs in Profile Diff Matrix & Constraints!).
    fn sync_model_across_branches(st: &mut StudioState) {
        let m = st.params.model.clone();
        if !ModelArchitectureSpec::builtins().iter().any(|b| b.id == m.id)
            && !st.custom_models.iter().any(|c| c.id == m.id)
        {
            st.custom_models.push(m.clone());
        }
        for p in st.branches.values_mut() {
            p.model = m.clone();
        }
    }

    fn named_paths(paths: Vec<PathBuf>) -> Vec<(String, PathBuf)> {
        paths
            .into_iter()
            .map(|p| {
                let name = p
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("file")
                    .to_string();
                (name, p)
            })
            .collect()
    }

    fn resolve_workspace_root() -> PathBuf {
        let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        if cwd.join("Cargo.toml").exists() {
            cwd
        } else {
            PathBuf::from("/Users/ychen/home/model-as-a-computer/rom-studio")
        }
    }

    fn resolve_mcp_bridge_exe(workspace_root: &PathBuf) -> PathBuf {
        if let Ok(cur) = std::env::current_exe() {
            if let Some(dir) = cur.parent() {
                let sibling = dir.join("rom_mcp_bridge");
                if sibling.exists() {
                    return sibling;
                }
            }
        }
        let dbg = workspace_root.join("target/debug/rom_mcp_bridge");
        if dbg.exists() {
            return dbg;
        }
        workspace_root.join("target/release/rom_mcp_bridge")
    }

    fn init_once(&mut self, cx: &mut Cx) {
        if self.initialized {
            return;
        }
        self.initialized = true;
        self.snapshot_path = std::env::var("ROM_STUDIO_UX_SNAPSHOT").ok().map(PathBuf::from);

        let ws_root = Self::resolve_workspace_root();
        let signoff_root = ws_root.join("signoff_out");
        let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".into());
        let audit_path = PathBuf::from(home).join(".rom-studio/audit/session_live.jsonl");

        let mut host = SharedHostState::new(signoff_root, audit_path, "studio-v3-live".into());
        let mut initial_layout = LayoutPrefs::default();

        // Auto-restore last saved `.romproj` workspace on cold restart (unless ROM_STUDIO_FRESH=1)!
        let fresh = std::env::var("ROM_STUDIO_FRESH").ok().as_deref() == Some("1");
        if !fresh {
            if let Some(last_p) = read_last_workspace_path(&host.projects_dir) {
                if let Ok(wf) = load_workspace(&last_p) {
                    initial_layout = wf.layout_prefs.clone();
                    host.project_name = wf.project_name;
                    host.project_path = Some(last_p);
                    host.active_branch = wf.active_profile.clone();
                    host.baseline_branch = wf.baseline_profile.clone();
                    host.branches = wf.profiles;
                    host.custom_models = wf.custom_models;
                    host.sweep_config = wf.sweep_config;
                    host.calibration = wf.calibration;
                    if let Some(p) = host.branches.get(&host.active_branch).cloned() {
                        host.active_params = p;
                    }
                    if let Some(m) = host.branches.get(&host.baseline_branch).cloned() {
                        host.main_params = m;
                    }
                    host.dirty = false;
                    host.active_sol = solve_tier0_full(&host.active_params, &host.calibration);
                    host.main_sol = solve_tier0_full(&host.main_params, &host.calibration);
                    host.pareto = run_custom_pareto_sweep(&host.active_params, &host.calibration, &host.sweep_config);
                }
            }
        }

        let (host_tx, host_rx) = mpsc::channel::<HostBridgeEvent>();
        host.ui_tx = Some(host_tx);

        let avail_projs = Self::named_paths(list_workspace_files(&host.projects_dir));
        let avail_models = Self::named_paths(list_model_files(&host.projects_dir));

        let ui_state = StudioState::initial(
            host.project_name.clone(),
            host.project_path.clone(),
            host.projects_dir.clone(),
            host.active_branch.clone(),
            host.baseline_branch.clone(),
            host.branches.clone(),
            host.custom_models.clone(),
            avail_projs,
            avail_models,
            initial_layout,
            host.sweep_config.clone(),
            host.active_params.clone(),
            host.active_sol.clone(),
            host.main_sol.clone(),
            host.pareto.clone(),
            host.calibration.clone(),
        );
        let shared = Arc::new(Mutex::new(host));
        let dispatcher = Arc::new(HostRomDispatcher::new(Arc::clone(&shared)));
        let bridge_exe = Self::resolve_mcp_bridge_exe(&ws_root);
        let codex_mgr = CodexRuntimeManager::spawn(ws_root, bridge_exe, Arc::clone(&dispatcher));

        let _ = codex_mgr.cmd_tx.send(CodexWorkerCmd::Qualify { custom_path: None });

        self.state = Some(ui_state);
        self.host_state = Some(shared);
        self.dispatcher = Some(dispatcher);
        self.host_rx = Some(host_rx);
        self.codex_mgr = Some(codex_mgr);
        self.poll_timer = cx.start_interval(0.05);

        self.sync_ui(cx);
    }

    fn push_undo_snapshot(&mut self, label: &str) {
        let Some(hs) = &self.host_state else { return };
        let Some(st) = self.state.as_mut() else { return };
        let mut h = hs.lock().unwrap_or_else(|e| e.into_inner());
        h.undo.push(UndoSnapshot {
            label: label.to_string(),
            active_profile: st.active_branch.clone(),
            params: st.params.clone(),
        });
        st.can_undo = h.undo.can_undo();
        st.can_redo = h.undo.can_redo();
        st.undo_label = format!("Undo ({})", h.undo.undo_len());
        st.redo_label = format!("Redo ({})", h.undo.redo_len());
    }

    fn sync_undo_flags(&mut self) {
        let Some(hs) = &self.host_state else { return };
        let Some(st) = self.state.as_mut() else { return };
        let h = hs.lock().unwrap_or_else(|e| e.into_inner());
        st.can_undo = h.undo.can_undo();
        st.can_redo = h.undo.can_redo();
        st.undo_label = format!("Undo ({})", h.undo.undo_len());
        st.redo_label = format!("Redo ({})", h.undo.redo_len());
    }

    fn do_undo(&mut self, cx: &mut Cx) {
        let Some(hs) = &self.host_state else { return };
        let Some(st) = self.state.as_mut() else { return };
        let current = UndoSnapshot {
            label: "current".into(),
            active_profile: st.active_branch.clone(),
            params: st.params.clone(),
        };
        let restored = {
            let mut h = hs.lock().unwrap_or_else(|e| e.into_inner());
            h.undo.undo(current)
        };
        if let Some(snap) = restored {
            st.active_branch = snap.active_profile;
            st.params = snap.params;
            st.dirty = true;
            st.status_banner = if st.layout.lang.is_zh() {
                format!("撤销：已恢复 `{}` ({})", snap.label, st.params.summary_tag())
            } else {
                format!("Undo: restored `{}` ({})", snap.label, st.params.summary_tag())
            };
            self.sync_undo_flags();
            self.recompute_after_param_change(cx, true, false);
        }
    }

    fn do_redo(&mut self, cx: &mut Cx) {
        let Some(hs) = &self.host_state else { return };
        let Some(st) = self.state.as_mut() else { return };
        let current = UndoSnapshot {
            label: "current".into(),
            active_profile: st.active_branch.clone(),
            params: st.params.clone(),
        };
        let restored = {
            let mut h = hs.lock().unwrap_or_else(|e| e.into_inner());
            h.undo.redo(current)
        };
        if let Some(snap) = restored {
            st.active_branch = snap.active_profile;
            st.params = snap.params;
            st.dirty = true;
            st.status_banner = if st.layout.lang.is_zh() {
                format!("重做：已应用 `{}` ({})", snap.label, st.params.summary_tag())
            } else {
                format!("Redo: applied `{}` ({})", snap.label, st.params.summary_tag())
            };
            self.sync_undo_flags();
            self.recompute_after_param_change(cx, true, false);
        }
    }

    fn recompute_after_param_change(&mut self, cx: &mut Cx, refresh_pareto: bool, mark_dirty: bool) {
        let Some(st) = self.state.as_mut() else { return };
        if mark_dirty {
            st.dirty = true;
            // Protect immutable baseline branch (`main`) from accidental in-place edits (`P1-01`).
            if st.active_branch == st.baseline_branch {
                st.active_branch = "draft-01".into();
            }
        }
        st.die_z = st.die_z.min(st.params.effective_stack_layers());
        st.branches.insert(st.active_branch.clone(), st.params.clone());
        st.sol = solve_tier0_full(&st.params, &st.calibration);
        let base_p = st.baseline_params();
        st.main_sol = solve_tier0_full(&base_p, &st.calibration);
        if refresh_pareto {
            st.pareto = run_custom_pareto_sweep(&st.params, &st.calibration, &st.sweep_config);
        } else {
            for pt in &mut st.pareto.points {
                pt.is_selected = pt.params.effective_stack_layers() == st.params.effective_stack_layers()
                    && pt.params.quant == st.params.quant
                    && pt.params.mac == st.params.mac
                    && pt.params.base_area_mm2 == st.params.base_area_mm2
                    && pt.params.mtp_enabled == st.params.mtp_enabled;
            }
        }
        if st.is_scope_visible() {
            let scope_dir = st.projects_dir.parent().unwrap_or(std::path::Path::new(".")).join("signoff_out/scope_runs");
            if let Ok(sess) = run_mixed_signal_scope_sim(&st.sol, &st.active_branch, &scope_dir) {
                let tend = sess.t_end_ns.max(1.0);
                st.scope_t_lo_ns = st.scope_t_lo_ns.clamp(0.0, tend - 1.0);
                st.scope_t_hi_ns = st.scope_t_hi_ns.clamp(st.scope_t_lo_ns + 1.0, tend);
                st.scope_cursor_a_ns = st.scope_cursor_a_ns.clamp(0.0, tend);
                st.scope_cursor_b_ns = st.scope_cursor_b_ns.clamp(0.0, tend);
                st.scope_session = Some(sess);
                Self::sync_scope_cross_probe(st, false);
            }
        }
        st.signoff_preview = None;
        if st.doc_tab == DocTab::SignoffPack
            || (st.viewport_layout == ViewportLayout::Split2Up && st.secondary_doc_tab == DocTab::SignoffPack)
        {
            Self::refresh_signoff_preview(st, true);
        }
        if let Some(hs) = &self.host_state {
            let mut h = hs.lock().unwrap_or_else(|e| e.into_inner());
            h.active_branch = st.active_branch.clone();
            h.baseline_branch = st.baseline_branch.clone();
            h.active_params = st.params.clone();
            h.main_params = base_p;
            h.branches = st.branches.clone();
            h.sweep_config = st.sweep_config.clone();
            h.active_sol = st.sol.clone();
            h.main_sol = st.main_sol.clone();
            h.pareto = st.pareto.clone();
            h.dirty = st.dirty;
        }
        self.sync_undo_flags();
        self.sync_ui(cx);
    }

    /// Ensure `scope_session` is populated (preserving real Verilator VCD if corner matches!).
    fn ensure_scope_loaded(st: &mut StudioState) {
        let keep_verilator = st
            .scope_session
            .as_ref()
            .map(|s| {
                s.engine_label.contains("Verilator")
                    && s.corner_code == st.params.corner.code()
                    && std::path::Path::new(&s.vcd_path).exists()
            })
            .unwrap_or(false);
        if keep_verilator || st.scope_session.is_some() {
            Self::sync_scope_cross_probe(st, false);
            return;
        }
        let scope_dir = st
            .projects_dir
            .parent()
            .unwrap_or(std::path::Path::new("."))
            .join("signoff_out/scope_runs");
        if let Ok(sess) = run_mixed_signal_scope_sim(&st.sol, &st.active_branch, &scope_dir) {
            let tend = sess.t_end_ns.max(1.0);
            st.scope_t_lo_ns = 0.0;
            st.scope_t_hi_ns = (tend * 0.55).max(10.0).min(tend);
            st.scope_cursor_a_ns = (tend * 0.16).min(tend);
            st.scope_cursor_b_ns = (tend * 0.36).min(tend);
            st.scope_scroll_y = 0.0;
            st.scope_session = Some(sess);
            Self::sync_scope_cross_probe(st, false);
        }
    }

    /// Populate inline Master-Detail Tier-2 deck code preview (zero modal required on Signoff Pack tab!).
    fn refresh_signoff_preview(st: &mut StudioState, force: bool) {
        let idx = st.selected_signoff_idx.min(9);
        if !force {
            if let Some((cur_idx, _, _, _)) = &st.signoff_preview {
                if *cur_idx == idx {
                    return;
                }
            }
        }
        if let Some(man) = &st.last_tier2 {
            if let Some(a) = man.artifacts.get(idx) {
                let p = PathBuf::from(&man.output_dir).join(&a.filename);
                let content = fs::read_to_string(&p)
                    .unwrap_or_else(|e| format!("(Could not read {}: {e})", p.display()));
                st.signoff_preview = Some((idx, a.filename.clone(), a.sha256_hex.clone(), content));
                return;
            }
        }
        let preview_root = std::env::temp_dir().join("rom_studio_v5_preview");
        if let Ok(man) = export_tier2_signoff_pack(&st.active_branch, &st.sol, &preview_root) {
            if let Some(a) = man.artifacts.get(idx) {
                let p = PathBuf::from(&man.output_dir).join(&a.filename);
                let content = fs::read_to_string(&p)
                    .unwrap_or_else(|e| format!("(Preview error: {e})"));
                st.signoff_preview = Some((idx, a.filename.clone(), a.sha256_hex.clone(), content));
            }
        }
    }

    fn open_doc_tab(&mut self, cx: &mut Cx, tab: DocTab) {
        if let Some(st) = self.state.as_mut() {
            st.doc_tab = tab;
            st.layout.active_doc_tab = tab.code().into();
            st.maximized_pane = None;
            if st.secondary_doc_tab == tab {
                st.secondary_doc_tab = DocTab::next_pair_excluding(tab, st.secondary_doc_tab);
                st.layout.secondary_doc_tab = st.secondary_doc_tab.code().into();
            }
            st.perspective = match tab {
                DocTab::ParetoDse => Perspective::Explore,
                DocTab::PhysicalTwin | DocTab::MixedScope => Perspective::Physical,
                DocTab::SpiceBitline | DocTab::PdnWarpage | DocTab::BerEcc | DocTab::SignoffPack => Perspective::Verify,
            };
            if tab == DocTab::MixedScope {
                Self::ensure_scope_loaded(st);
            } else if tab == DocTab::SignoffPack {
                Self::refresh_signoff_preview(st, false);
            }
        }
        self.sync_ui(cx);
    }

    fn open_2up_scope_codebug(&mut self, cx: &mut Cx) {
        if let Some(st) = self.state.as_mut() {
            st.maximized_pane = None;
            st.doc_tab = DocTab::PhysicalTwin;
            st.view_mode = ViewMode::Floorplan2D;
            st.secondary_doc_tab = DocTab::MixedScope;
            st.viewport_layout = ViewportLayout::Split2Up;
            st.layout.active_doc_tab = DocTab::PhysicalTwin.code().into();
            st.layout.secondary_doc_tab = DocTab::MixedScope.code().into();
            st.layout.viewport_layout = "2up".into();
            st.layout.split_2up_vertical = true;
            st.perspective = Perspective::Physical;
            Self::ensure_scope_loaded(st);
            st.status_banner = tr(
                st.layout.lang,
                "2-Up Co-Debug: Physical 2D Floorplan + Mixed-Signal Scope (click/drag Cursor A to cross-probe active die!)",
                "双屏联合调试：2D 物理版图 + 混合信号示波器（拖动游标 A 实时联动高亮激活层！）",
            ).into();
        }
        self.sync_ui(cx);
    }

    fn set_viewport_layout(&mut self, cx: &mut Cx, vl: ViewportLayout) {
        if let Some(st) = self.state.as_mut() {
            st.viewport_layout = vl;
            st.maximized_pane = None;
            st.layout.viewport_layout = match vl {
                ViewportLayout::Focus1Up => "focus",
                ViewportLayout::Split2Up => "2up",
                ViewportLayout::Overview4Up => "4up",
                ViewportLayout::Zen => "zen",
            }.into();
            if vl == ViewportLayout::Split2Up {
                if st.secondary_doc_tab == st.doc_tab {
                    st.secondary_doc_tab = DocTab::next_pair_excluding(st.doc_tab, st.secondary_doc_tab);
                    st.layout.secondary_doc_tab = st.secondary_doc_tab.code().into();
                }
                if st.secondary_doc_tab == DocTab::MixedScope || st.doc_tab == DocTab::MixedScope {
                    Self::ensure_scope_loaded(st);
                }
                if st.secondary_doc_tab == DocTab::SignoffPack || st.doc_tab == DocTab::SignoffPack {
                    Self::refresh_signoff_preview(st, false);
                }
            }
            if vl == ViewportLayout::Zen {
                st.status_banner = tr(
                    st.layout.lang,
                    "Zen Focus Mode (97% pure viewport) — press Esc or click ⤡ Exit Zen to restore Ribbon & Rails",
                    "禅模式（97% 纯净视口）— 按 Esc 或点击右上角「⤡ 退出禅模式」还原功能区与工具轨",
                ).into();
            }
        }
        self.sync_ui(cx);
    }

    fn open_vcd_file_picker(&mut self, cx: &mut Cx) {
        if let Some(st) = self.state.as_mut() {
            let root = st.projects_dir.parent().unwrap_or(std::path::Path::new("."));
            let mut vcds: Vec<std::path::PathBuf> = Vec::new();
            for dir in [
                root.join("signoff_out/scope_runs"),
                root.join("signoff_out/tier1"),
                st.projects_dir.clone(),
            ] {
                if let Ok(rd) = std::fs::read_dir(&dir) {
                    for ent in rd.flatten() {
                        let p = ent.path();
                        let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
                        if ext == "vcd" || ext == "fst" {
                            vcds.push(p);
                        }
                    }
                }
            }
            vcds.sort();
            let cur = st.scope_session.as_ref().map(|s| s.vcd_path.clone()).unwrap_or_default();
            let picked = if !vcds.is_empty() {
                let cur_idx = vcds.iter().position(|p| p.display().to_string() == cur);
                let next_idx = cur_idx.map(|i| (i + 1) % vcds.len()).unwrap_or(0);
                Some(vcds[next_idx].clone())
            } else {
                std::process::Command::new("osascript")
                    .args(["-e", "POSIX path of (choose file with prompt \"Select .vcd or .fst waveform file\" of type {\"vcd\", \"fst\"})"])
                    .output()
                    .ok()
                    .filter(|o| o.status.success())
                    .map(|o| std::path::PathBuf::from(String::from_utf8_lossy(&o.stdout).trim()))
            };
            if let Some(vp) = picked {
                match load_scope_from_waveform_file(&vp, Some(&st.sol)) {
                    Ok(sess) => {
                        let tend = sess.t_end_ns.max(1.0);
                        st.scope_t_lo_ns = 0.0;
                        st.scope_t_hi_ns = (tend * 0.55).max(10.0).min(tend);
                        st.scope_cursor_a_ns = (tend * 0.16).min(tend);
                        st.scope_cursor_b_ns = (tend * 0.36).min(tend);
                        st.scope_scroll_y = 0.0;
                        st.status_banner = format!(
                            "Loaded external waveform via wellen v0.25 -> {} ({} ch · {:.1}ns)",
                            sess.source_label, sess.channels.len(), sess.t_end_ns
                        );
                        st.scope_session = Some(sess);
                        Self::sync_scope_cross_probe(st, false);
                    }
                    Err(e) => {
                        st.status_banner = format!("wellen open error: {e}");
                    }
                }
            }
        }
        self.sync_ui(cx);
    }

    fn run_scope_sim_now(&mut self, cx: &mut Cx) {
        if let Some(st) = self.state.as_mut() {
            let scope_dir = st.projects_dir.parent().unwrap_or(std::path::Path::new(".")).join("signoff_out/scope_runs");
            match run_mixed_signal_scope_sim(&st.sol, &st.active_branch, &scope_dir) {
                Ok(sess) => {
                    let tend = sess.t_end_ns.max(1.0);
                    st.scope_t_lo_ns = 0.0;
                    st.scope_t_hi_ns = (tend * 0.55).max(10.0).min(tend);
                    st.scope_cursor_a_ns = (tend * 0.16).min(tend);
                    st.scope_cursor_b_ns = (tend * 0.36).min(tend);
                    st.status_banner = format!(
                        "Ran Mixed-Signal Scope Sim -> {} ({} cyc · {} ECC fix · IR {:.1}mV)",
                        sess.vcd_path, sess.total_cycles, sess.ecc_flips_corrected, sess.peak_ir_mv
                    );
                    st.scope_session = Some(sess);
                    Self::sync_scope_cross_probe(st, false);
                }
                Err(e) => {
                    st.status_banner = format!("Scope sim error: {e}");
                }
            }
        }
        self.sync_ui(cx);
    }

    /// Global Workbench Tool toggle: docks the Mixed-Signal Oscilloscope cleanly
    /// underneath the active Document Tab, or toggles closed.
    #[allow(dead_code)]
    fn toggle_scope_tool(&mut self, cx: &mut Cx, force_open: bool) {
        if let Some(st) = self.state.as_mut() {
            if !force_open && st.maximized_pane == Some(PaneId::ScopeWaveform) {
                st.maximized_pane = None;
                st.drawer_open = true;
                st.drawer_tab = DrawerTab::ScopeVcd;
                st.status_banner = tr(st.layout.lang, "Restored Mixed-Signal Scope to docked co-debug mode", "已将混合信号示波器恢复为底部停靠联动模式").into();
            } else if !force_open && st.drawer_open && st.drawer_tab == DrawerTab::ScopeVcd {
                st.drawer_open = false;
                st.status_banner = tr(st.layout.lang, "Closed Mixed-Signal Scope instrument dock", "已关闭混合信号示波器面板").into();
            } else {
                st.drawer_open = true;
                st.drawer_tab = DrawerTab::ScopeVcd;
                if st.scope_dock_h < 320.0 {
                    st.scope_dock_h = 380.0;
                }
                if st.maximized_pane.is_some() && st.maximized_pane != Some(PaneId::ScopeWaveform) {
                    st.maximized_pane = None;
                }
                let keep_verilator = st
                    .scope_session
                    .as_ref()
                    .map(|s| {
                        s.engine_label.contains("Verilator")
                            && s.corner_code == st.params.corner.code()
                            && std::path::Path::new(&s.vcd_path).exists()
                    })
                    .unwrap_or(false);
                let pl = match st.perspective {
                    Perspective::Explore => tr(st.layout.lang, "Explore", "探索"),
                    Perspective::Physical => tr(st.layout.lang, "Physical", "物理"),
                    Perspective::Verify => tr(st.layout.lang, "Verify", "验证"),
                };
                if keep_verilator {
                    if let Some(sess) = &st.scope_session {
                        let tend = sess.t_end_ns.max(1.0);
                        st.scope_t_lo_ns = 0.0;
                        st.scope_t_hi_ns = (tend * 0.55).max(10.0).min(tend);
                        st.scope_cursor_a_ns = (tend * 0.16).min(tend);
                        st.scope_cursor_b_ns = (tend * 0.36).min(tend);
                        st.scope_scroll_y = 0.0;
                        st.status_banner = if st.layout.lang.is_zh() {
                            format!(
                                "示波器已停靠 ({}) -> {} ({} 通道 · Verilator + ngspice · 纠正 {} 次 ECC)",
                                pl, sess.source_label, sess.channels.len(), sess.ecc_flips_corrected
                            )
                        } else {
                            format!(
                                "Scope Instrument Docked ({}) -> {} ({} ch · Verilator + ngspice · {} ECC fixed)",
                                pl, sess.source_label, sess.channels.len(), sess.ecc_flips_corrected
                            )
                        };
                    }
                    Self::sync_scope_cross_probe(st, false);
                } else {
                    let scope_dir = st
                        .projects_dir
                        .parent()
                        .unwrap_or(std::path::Path::new("."))
                        .join("signoff_out/scope_runs");
                    if let Ok(sess) = run_mixed_signal_scope_sim(&st.sol, &st.active_branch, &scope_dir) {
                        let tend = sess.t_end_ns.max(1.0);
                        st.scope_t_lo_ns = 0.0;
                        st.scope_t_hi_ns = (tend * 0.55).max(10.0).min(tend);
                        st.scope_cursor_a_ns = (tend * 0.16).min(tend);
                        st.scope_cursor_b_ns = (tend * 0.36).min(tend);
                        st.scope_scroll_y = 0.0;
                        st.status_banner = if st.layout.lang.is_zh() {
                            format!(
                                "示波器已停靠 ({}) -> {} ({} 通道 · wellen v0.25 · 纠正 {} 次 ECC)",
                                pl, sess.source_label, sess.channels.len(), sess.ecc_flips_corrected
                            )
                        } else {
                            format!(
                                "Scope Instrument Docked ({}) -> {} ({} ch · wellen v0.25 · {} ECC fixed)",
                                pl, sess.source_label, sess.channels.len(), sess.ecc_flips_corrected
                            )
                        };
                        st.scope_session = Some(sess);
                        Self::sync_scope_cross_probe(st, false);
                    }
                }
            }
        }
        self.sync_ui(cx);
    }

    /// Live bidirectional cross-probe: when Cursor A moves in Scope, sync `die_z` (`active_die`) ONLY
    /// (preserving `time_cursor` ms layer timeline so Scope & TimeCursor never contradict each other!).
    fn sync_scope_cross_probe(st: &mut StudioState, announce_ecc: bool) {
        let Some(sess) = &st.scope_session else { return };
        let ca = st.scope_cursor_a_ns.clamp(0.0, sess.t_end_ns.max(1.0));
        let active_die = sess
            .channels
            .iter()
            .find(|c| c.id.contains("active_die"))
            .and_then(|c| c.digital_at_ns(ca))
            .and_then(|d| d.u64_val);
        if let Some(d) = active_die {
            let max_z = st.params.effective_stack_layers();
            st.die_z = (d as usize + 1).min(max_z);
            if announce_ecc {
                let ecc_hit = sess
                    .channels
                    .iter()
                    .find(|c| c.id.contains("bch_err"))
                    .and_then(|c| c.digital_at_ns(ca))
                    .map(|v| v.is_alert)
                    .unwrap_or(false);
                if ecc_hit {
                    st.status_banner = format!(
                        "⚡ Scope ECC Hit @ {:.2}ns -> Cross-probed Physical Die D{}",
                        ca, d
                    );
                }
            }
        }
    }

    fn save_current_workspace(&mut self, cx: &mut Cx, save_as_name: Option<String>) {
        let Some(st) = self.state.as_mut() else { return };
        let name = match save_as_name {
            Some(n) if !n.trim().is_empty() => sanitize_filename(&n),
            _ => st.project_name.clone(),
        };
        let path = st.projects_dir.join(format!("{name}.romproj"));
        let mut profiles = st.branches.clone();
        profiles.insert(st.active_branch.clone(), st.params.clone());
        let wf = WorkspaceFile {
            schema_version: 3,
            project_name: name.clone(),
            active_model: st.params.model.clone(),
            custom_models: st.custom_models.clone(),
            active_profile: st.active_branch.clone(),
            baseline_profile: st.baseline_branch.clone(),
            profiles,
            sweep_config: st.sweep_config.clone(),
            calibration: st.calibration.clone(),
            layout_prefs: st.layout.clone(),
            saved_at_unix_s: now_unix_s(),
        };
        match save_workspace(&path, &wf) {
            Ok(_) => {
                write_last_workspace_path(&st.projects_dir, &path);
                st.project_name = name.clone();
                st.project_path = Some(path.clone());
                st.dirty = false;
                st.available_projects = Self::named_paths(list_workspace_files(&st.projects_dir));
                st.status_banner = format!("Saved workspace `{name}.romproj` -> {}", path.display());
                if let Some(hs) = &self.host_state {
                    let mut h = hs.lock().unwrap_or_else(|e| e.into_inner());
                    h.project_name = name;
                    h.project_path = Some(path);
                    h.dirty = false;
                }
            }
            Err(e) => {
                st.status_banner = format!("Save failed: {e}");
            }
        }
        self.sync_ui(cx);
    }

    fn open_workspace_file(&mut self, cx: &mut Cx, path: PathBuf) {
        let Some(st) = self.state.as_mut() else { return };
        match load_workspace(&path) {
            Ok(wf) => {
                write_last_workspace_path(&st.projects_dir, &path);
                st.project_name = wf.project_name.clone();
                st.project_path = Some(path.clone());
                st.active_branch = wf.active_profile.clone();
                st.baseline_branch = wf.baseline_profile.clone();
                st.branches = wf.profiles.clone();
                st.custom_models = wf.custom_models.clone();
                st.sweep_config = wf.sweep_config.clone();
                st.calibration = wf.calibration.clone();
                st.layout = wf.layout_prefs.clone();
                if let Some(p) = st.branches.get(&st.active_branch).cloned() {
                    st.params = p;
                } else {
                    st.params.model = wf.active_model;
                }
                st.dirty = false;
                st.workspace_modal_open = false;
                st.available_projects = Self::named_paths(list_workspace_files(&st.projects_dir));
                st.status_banner = format!("Loaded workspace `{}` ({} · {})", st.project_name, st.params.model.name, st.active_branch);
                self.recompute_after_param_change(cx, true, false);
            }
            Err(e) => {
                st.status_banner = format!("Open workspace failed: {e}");
                self.sync_ui(cx);
            }
        }
    }

    fn apply_loaded_model(&mut self, cx: &mut Cx, spec: ModelArchitectureSpec) {
        self.push_undo_snapshot(&format!("Load model {}", spec.name));
        let Some(st) = self.state.as_mut() else { return };
        if !ModelArchitectureSpec::builtins().iter().any(|m| m.id == spec.id)
            && !st.custom_models.iter().any(|m| m.id == spec.id)
        {
            st.custom_models.push(spec.clone());
        }
        st.params.model = spec.clone();
        // Also adapt baseline branch model so diffs are apples-to-apples on the new model!
        if let Some(base) = st.branches.get_mut(&st.baseline_branch) {
            base.model = spec.clone();
        }
        st.workspace_modal_open = false;
        st.status_banner = format!(
            "Loaded AI Model `{}` ({:.1}B · {}L · {:.1}GB @ {})",
            spec.name,
            spec.total_params_b,
            spec.num_layers,
            spec.quant_metrics(st.params.quant).2,
            st.params.quant.code()
        );
        self.recompute_after_param_change(cx, true, true);
    }

    fn cross_probe_gate(&mut self, cx: &mut Cx, gate_id: u8) {
        let Some(st) = self.state.as_mut() else { return };
        let lang = st.layout.lang;
        st.maximized_pane = None;
        let idx = (gate_id.saturating_sub(1) as usize).min(7);
        let explain = st
            .sol
            .gates
            .get(idx)
            .map(|g| gate_hover_explanation(lang, idx, g, &st.params))
            .unwrap_or_default();
        match gate_id {
            1 => {
                st.perspective = Perspective::Explore;
                st.doc_tab = DocTab::ParetoDse;
                st.layout.active_doc_tab = DocTab::ParetoDse.code().into();
                st.inspector_open = true;
                st.tree_expanded[0] = true;
                st.tree_expanded[1] = true;
            }
            2 | 3 => {
                st.perspective = Perspective::Physical;
                st.doc_tab = DocTab::PhysicalTwin;
                st.layout.active_doc_tab = DocTab::PhysicalTwin.code().into();
                st.drawer_open = true;
                st.drawer_tab = DrawerTab::TimeCursor40L;
            }
            4 => {
                st.perspective = Perspective::Verify;
                st.doc_tab = DocTab::BerEcc;
                st.layout.active_doc_tab = DocTab::BerEcc.code().into();
            }
            5 => {
                st.perspective = Perspective::Physical;
                st.doc_tab = DocTab::PhysicalTwin;
                st.layout.active_doc_tab = DocTab::PhysicalTwin.code().into();
                st.view_mode = ViewMode::Floorplan2D;
                st.overlay = FieldOverlay::Thermal;
                st.die_z = 0;
                st.probe_cell = (st.sol.thermal.peak_cell.0, st.sol.thermal.peak_cell.1);
            }
            6 => {
                st.perspective = Perspective::Physical;
                st.doc_tab = DocTab::PhysicalTwin;
                st.layout.active_doc_tab = DocTab::PhysicalTwin.code().into();
                st.view_mode = ViewMode::Floorplan2D;
                st.overlay = FieldOverlay::IrDrop;
                st.die_z = st.params.effective_stack_layers(); // top tier has highest KCL IR-drop!
            }
            7 => {
                st.perspective = Perspective::Physical;
                st.doc_tab = DocTab::PhysicalTwin;
                st.layout.active_doc_tab = DocTab::PhysicalTwin.code().into();
                st.view_mode = ViewMode::Exploded25D;
                st.overlay = FieldOverlay::Warpage;
            }
            _ => {
                st.perspective = Perspective::Explore;
                st.doc_tab = DocTab::ParetoDse;
                st.layout.active_doc_tab = DocTab::ParetoDse.code().into();
                st.inspector_open = true;
                st.tree_expanded[6] = true;
            }
        }
        st.status_banner = explain;
        self.sync_ui(cx);
    }

    fn open_artifact_inspector(&mut self, cx: &mut Cx, idx: usize) {
        let Some(st) = self.state.as_mut() else { return };
        if let Some(man) = &st.last_tier2 {
            if let Some(a) = man.artifacts.get(idx) {
                let p = PathBuf::from(&man.output_dir).join(&a.filename);
                let content = fs::read_to_string(&p)
                    .unwrap_or_else(|e| format!("(Could not read {}: {e})", p.display()));
                st.artifact_viewer = Some((a.filename.clone(), a.sha256_hex.clone(), content));
                self.sync_ui(cx);
                return;
            }
        }
        // Not yet formally exported: generate a live read-only preview into a scratch dir so engineers can inspect every deck immediately!
        let preview_root = std::env::temp_dir().join("rom_studio_v3_preview");
        if let Ok(man) = export_tier2_signoff_pack(
            &st.active_branch,
            &st.sol,
            &preview_root,
        ) {
            if let Some(a) = man.artifacts.get(idx) {
                let p = PathBuf::from(&man.output_dir).join(&a.filename);
                let content = fs::read_to_string(&p)
                    .unwrap_or_else(|e| format!("(Preview error: {e})"));
                st.artifact_viewer = Some((
                    format!("{}  (LIVE PREVIEW — not yet formally exported)", a.filename),
                    a.sha256_hex.clone(),
                    content,
                ));
                self.sync_ui(cx);
            }
        }
    }

    fn launch_tier1_async(&mut self, cx: &mut Cx) {
        let Some(st) = self.state.as_mut() else { return };
        if st.tier1_running {
            return;
        }
        st.tier1_running = true;
        let lang = st.layout.lang;
        st.status_banner = if lang.is_zh() {
            format!(
                "正在并行运行 Tier-1 三引擎校验 (CalculiX 3D FEA + ngspice BSIM4 蒙特卡洛 + Verilator BCH RTL) @ {}...",
                st.params.corner.full_label()
            )
        } else {
            format!(
                "Running Tier-1 3-Engine Verification (CalculiX C3D8 FEA + ngspice BSIM4 MC + Verilator BCH RTL) at {}...",
                st.params.corner.full_label()
            )
        };
        let params = st.params.clone();
        let out_root = Self::resolve_workspace_root().join("signoff_out");
        let (tx, rx) = mpsc::channel::<Tier1VerifyReport>();
        self.tier1_rx = Some(rx);
        std::thread::Builder::new()
            .name("rom-tier1-verify".into())
            .spawn(move || {
                let rep = run_tier1_verification(&params, &out_root);
                let _ = tx.send(rep);
            })
            .ok();
        self.sync_ui(cx);
    }

    fn request_gated_tool(&mut self, cx: &mut Cx, tool: &str) {
        let Some(disp) = self.dispatcher.clone() else { return };
        let branch = self
            .state
            .as_ref()
            .map(|s| s.active_branch.clone())
            .unwrap_or_else(|| "cand-01".into());
        let _ = disp.dispatch(tool, &serde_json::json!({ "branch_name": branch }), None);
        self.drain_async_events(cx);
    }

    fn send_codex_prompt(&mut self, cx: &mut Cx, prompt: String) {
        let Some(st) = self.state.as_mut() else { return };
        let lang = st.layout.lang;
        if st.offline_mode {
            st.push_chat(ChatMessage {
                role: ChatRole::Assistant,
                title: tr(lang, "Offline EDA Mode Active", "已处于离线 EDA 模式").into(),
                body: tr(
                    lang,
                    "Codex is paused in Offline Mode. Open Setup (⚙) to reconnect local `codex app-server`.",
                    "离线模式下 Codex 暂停调用。点击右上角配置 (⚙) 可重新连接本地 `codex app-server`。",
                ).into(),
            });
            self.sync_ui(cx);
            return;
        }
        st.push_chat(ChatMessage {
            role: ChatRole::User,
            title: tr(lang, "You", "我").into(),
            body: prompt.clone(),
        });
        st.codex_busy = true;
        st.streaming_assistant.clear();
        st.status_banner = tr(
            lang,
            "Local Codex (codex app-server) running turn with 18 MCP tools...",
            "本地 Codex 正在通过 18 个 MCP 工具执行分析与物理求解…",
        ).into();
        if let Some(mgr) = &self.codex_mgr {
            let _ = mgr.cmd_tx.send(CodexWorkerCmd::SendPrompt { prompt });
        }
        self.sync_ui(cx);
    }

    fn drain_async_events(&mut self, cx: &mut Cx) {
        let mut dirty = false;

        // 1. Tier-1 completion
        if let Some(rx) = &self.tier1_rx {
            if let Ok(rep) = rx.try_recv() {
                if let Some(st) = self.state.as_mut() {
                    st.tier1_running = false;
                    st.calibration = rep.updated_calibration.clone();
                    st.sol = solve_tier0_full(&st.params, &st.calibration);
                    let lang = st.layout.lang;
                    let fea_txt = if rep.used_external_calculix {
                        if lang.is_zh() {
                            format!(
                                "{} ({} 单元 3D FEA: 峰值 {:.1}°C, 翘曲 {:.1}µm)",
                                if rep.ccx_version.is_empty() { "CalculiX" } else { rep.ccx_version.as_str() },
                                rep.fea_elements,
                                rep.fea_t_peak_c,
                                rep.fea_bow_um
                            )
                        } else {
                            format!(
                                "{} ({} C3D8: T={:.1}°C, Bow={:.1}µm)",
                                if rep.ccx_version.is_empty() { "CalculiX" } else { rep.ccx_version.as_str() },
                                rep.fea_elements,
                                rep.fea_t_peak_c,
                                rep.fea_bow_um
                            )
                        }
                    } else if lang.is_zh() {
                        format!("48×48 精细有限元 温差 {:+.2}°C", rep.thermal_err_c)
                    } else {
                        format!("48×48 FEM ΔT err {:+.2}°C", rep.thermal_err_c)
                    };
                    st.push_chat(ChatMessage {
                        role: ChatRole::Tool {
                            ok: true,
                            latency: format!("{}ms", rep.total_ms),
                        },
                        title: if lang.is_zh() {
                            format!("Tier-1 三引擎并行校准完成 ({})", rep.corner_label)
                        } else {
                            format!("Tier-1 Calibrated ({})", rep.corner_label)
                        },
                        body: if lang.is_zh() {
                            format!(
                                "{fea_txt} · {} 灵敏裕度 ΔVs={:.1}mV · {} ({}/{} 不可纠错误，波形已载入示波器)。",
                                rep.spice_engine_label,
                                rep.spice_dv_sense_mv,
                                rep.ecc_engine_label,
                                rep.rtl_uncorrectable_cws,
                                rep.rtl_codewords_tested
                            )
                        } else {
                            format!(
                                "{fea_txt} · {} dV={:.1}mV · {} ({}/{} uncorr).",
                                rep.spice_engine_label,
                                rep.spice_dv_sense_mv,
                                rep.ecc_engine_label,
                                rep.rtl_uncorrectable_cws,
                                rep.rtl_codewords_tested
                            )
                        },
                    });
                    let sp_tag = if rep.used_external_ngspice {
                        if rep.spice_mc_runs > 0 {
                            format!("ngspice BSIM4 {}/{}MC", rep.spice_mc_pass, rep.spice_mc_runs)
                        } else if rep.spice_version.is_empty() {
                            "ngspice".into()
                        } else {
                            rep.spice_version.clone()
                        }
                    } else {
                        "MNA-200".into()
                    };
                    let vl_tag = if rep.used_external_verilator {
                        format!(
                            "{} BCH-RTL{}",
                            if rep.verilator_version.is_empty() { "Verilator" } else { rep.verilator_version.as_str() },
                            if rep.rtl_hw_selftest_pass { " ✓" } else { "" }
                        )
                    } else {
                        "BCH-MC".into()
                    };
                    let ccx_tag = if rep.used_external_calculix {
                        format!("CCX Bow {:.1}µm", rep.fea_bow_um)
                    } else {
                        format!("FEM {:+.2}°C", rep.thermal_err_c)
                    };
                    st.status_banner = if st.layout.lang.is_zh() {
                        format!(
                            "Tier-1 三引擎并行校准 ({}) · {ccx_tag} · {sp_tag} ({:.1}mV) · {vl_tag}",
                            rep.corner_label, rep.spice_dv_sense_mv
                        )
                    } else {
                        format!(
                            "Tier-1 3-Engine Calibrated ({}) · {ccx_tag} · {sp_tag} ({:.1}mV) · {vl_tag}",
                            rep.corner_label, rep.spice_dv_sense_mv
                        )
                    };
                    // Auto-load real compiled Verilator RTL + ngspice-47 AMS `.vcd` into Scope via wellen v0.25!
                    if rep.used_external_verilator && !rep.rtl_vcd_path.is_empty() {
                        let vp = std::path::PathBuf::from(&rep.rtl_vcd_path);
                        if let Ok(mut sess) = load_scope_from_waveform_file(&vp, Some(&st.sol)) {
                            if rep.rtl_win_ecc_fixed > 0 {
                                sess.ecc_flips_corrected = rep.rtl_win_ecc_fixed;
                            }
                            sess.ecc_uncorrectable = rep.rtl_win_ecc_uncorr;
                            let tend = sess.t_end_ns.max(1.0);
                            st.scope_t_lo_ns = 0.0;
                            st.scope_t_hi_ns = (tend * 0.55).max(10.0).min(tend);
                            st.scope_cursor_a_ns = (tend * 0.16).min(tend);
                            st.scope_cursor_b_ns = (tend * 0.36).min(tend);
                            st.scope_session = Some(sess);
                            Self::sync_scope_cross_probe(st, false);
                        }
                    }
                    st.last_tier1 = Some(rep.clone());
                    if let Some(hs) = &self.host_state {
                        let mut h = hs.lock().unwrap_or_else(|e| e.into_inner());
                        h.calibration = st.calibration.clone();
                        h.active_sol = st.sol.clone();
                        h.last_tier1 = Some(rep);
                    }
                    dirty = true;
                }
            }
        }

        // 2. Host MCP Socket events (17 tools!)
        let mut host_events = Vec::new();
        if let Some(rx) = &self.host_rx {
            while let Ok(ev) = rx.try_recv() {
                host_events.push(ev);
            }
        }
        for ev in host_events {
            dirty = true;
            let Some(st) = self.state.as_mut() else { continue };
            match ev {
                HostBridgeEvent::ParamsUpdated { branch, params, sol, dirty: d } => {
                    st.active_branch = branch.clone();
                    st.params = params.clone();
                    st.branches.insert(branch, params);
                    st.sol = *sol;
                    st.dirty = d;
                    st.die_z = st.die_z.min(st.params.effective_stack_layers());
                }
                HostBridgeEvent::WorkspaceLoaded {
                    project_name,
                    project_path,
                    active_branch,
                    baseline_branch,
                    branches,
                    custom_models,
                    sweep_config,
                    calibration,
                    active_sol,
                    main_sol,
                    pareto,
                    dirty: d,
                } => {
                    st.project_name = project_name;
                    st.project_path = project_path;
                    st.active_branch = active_branch.clone();
                    st.baseline_branch = baseline_branch;
                    if let Some(p) = branches.get(&active_branch).cloned() {
                        st.params = p;
                    }
                    st.branches = branches;
                    st.custom_models = custom_models;
                    st.sweep_config = sweep_config;
                    st.calibration = calibration;
                    st.sol = *active_sol;
                    st.main_sol = *main_sol;
                    st.pareto = *pareto;
                    st.dirty = d;
                    st.available_projects = Self::named_paths(list_workspace_files(&st.projects_dir));
                }
                HostBridgeEvent::WorkspaceSaved { project_name, path } => {
                    st.project_name = project_name;
                    st.project_path = Some(PathBuf::from(&path));
                    st.dirty = false;
                    st.available_projects = Self::named_paths(list_workspace_files(&st.projects_dir));
                    st.status_banner = format!("Codex saved workspace -> {path}");
                }
                HostBridgeEvent::ProfilesChanged {
                    active_branch,
                    baseline_branch,
                    branches,
                    active_sol,
                    main_sol,
                    dirty: d,
                } => {
                    st.active_branch = active_branch.clone();
                    st.baseline_branch = baseline_branch;
                    if let Some(p) = branches.get(&active_branch).cloned() {
                        st.params = p;
                    }
                    st.branches = branches;
                    st.sol = *active_sol;
                    st.main_sol = *main_sol;
                    st.dirty = d;
                }
                HostBridgeEvent::ParetoUpdated(sweep) => {
                    st.sweep_config.x_axis = sweep.x_axis;
                    st.sweep_config.y_axis = sweep.y_axis;
                    st.pareto = *sweep;
                }
                HostBridgeEvent::ViewportSteered(cmd) => {
                    if let Some(p) = cmd.perspective {
                        match p.to_lowercase().as_str() {
                            "physical" => {
                                st.perspective = Perspective::Physical;
                                st.doc_tab = DocTab::PhysicalTwin;
                                st.layout.active_doc_tab = DocTab::PhysicalTwin.code().into();
                            }
                            "verify" => {
                                st.perspective = Perspective::Verify;
                                st.doc_tab = DocTab::SpiceBitline;
                                st.layout.active_doc_tab = DocTab::SpiceBitline.code().into();
                            }
                            "scope" => {
                                st.doc_tab = DocTab::MixedScope;
                                st.layout.active_doc_tab = DocTab::MixedScope.code().into();
                                Self::ensure_scope_loaded(st);
                            }
                            _ => {
                                st.perspective = Perspective::Explore;
                                st.doc_tab = DocTab::ParetoDse;
                                st.layout.active_doc_tab = DocTab::ParetoDse.code().into();
                            }
                        }
                    }
                    if let Some(vm) = cmd.view_mode {
                        st.view_mode = match vm.to_uppercase().as_str() {
                            "2D" => ViewMode::Floorplan2D,
                            "2.5D" => ViewMode::Exploded25D,
                            _ => ViewMode::Cutaway3D,
                        };
                    }
                    if let Some(ov) = cmd.overlay {
                        st.overlay = match ov.to_lowercase().as_str() {
                            "ir" | "ir_drop" => FieldOverlay::IrDrop,
                            "ber" | "uep" => FieldOverlay::BerUep,
                            "bow" | "warpage" => FieldOverlay::Warpage,
                            _ => FieldOverlay::Thermal,
                        };
                    }
                    if let Some(z) = cmd.die_z {
                        st.die_z = z.min(st.params.effective_stack_layers());
                    }
                    if let Some(zs) = cmd.z_spread {
                        st.z_spread = zs.clamp(1.0, 4.0);
                    }
                    if let Some(zm) = cmd.zoom {
                        st.zoom = zm.clamp(0.5, 20.0);
                    }
                    if cmd.fit_view == Some(true) {
                        st.zoom = 1.0;
                        st.pan_2d = (0.0, 0.0);
                    }
                    if cmd.focus_hotspot == Some(true) {
                        st.probe_cell = (st.sol.thermal.peak_cell.0, st.sol.thermal.peak_cell.1);
                    }
                    if let Some(mp) = cmd.maximize_pane {
                        if mp.eq_ignore_ascii_case("none") || mp.eq_ignore_ascii_case("restore") {
                            st.maximized_pane = None;
                        } else if let Some(pid) = PaneId::from_code(&mp) {
                            st.maximized_pane = Some(pid);
                        }
                    }
                }
                HostBridgeEvent::TimeCursorScrubbed { t_norm, t_ms } => {
                    st.time_cursor = t_norm;
                    st.drawer_open = true;
                    st.drawer_tab = DrawerTab::TimeCursor40L;
                    st.status_banner = format!("Codex scrubbed TimeCursor to t = {:.2} ms", t_ms);
                }
                HostBridgeEvent::PointProbed { x_mm, y_mm, die_z, temp_c, ir_mv, ber } => {
                    let side = (st.params.base_area_mm2 as f64).sqrt();
                    st.die_z = die_z.min(st.params.effective_stack_layers());
                    st.probe_cell = (
                        ((x_mm / side).clamp(0.0, 0.999) * 16.0) as usize,
                        ((y_mm / side).clamp(0.0, 0.999) * 16.0) as usize,
                    );
                    st.status_banner = format!(
                        "Cross-Probe ({:.1}, {:.1}mm · Z={}): T={:.2}°C · IR={:.1}mV · BER={:.2e}",
                        x_mm, y_mm, die_z, temp_c, ir_mv, ber
                    );
                }
                HostBridgeEvent::Tier1Completed(rep) => {
                    st.calibration = rep.updated_calibration.clone();
                    st.sol = solve_tier0_full(&st.params, &st.calibration);
                    if rep.used_external_verilator && !rep.rtl_vcd_path.is_empty() {
                        let vp = std::path::PathBuf::from(&rep.rtl_vcd_path);
                        if let Ok(mut sess) = load_scope_from_waveform_file(&vp, Some(&st.sol)) {
                            if rep.rtl_win_ecc_fixed > 0 {
                                sess.ecc_flips_corrected = rep.rtl_win_ecc_fixed;
                            }
                            sess.ecc_uncorrectable = rep.rtl_win_ecc_uncorr;
                            st.scope_session = Some(sess);
                        }
                    }
                    st.last_tier1 = Some(*rep);
                }
                HostBridgeEvent::ScopeSimCompleted(sess) => {
                    let tend = sess.t_end_ns.max(1.0);
                    st.drawer_open = true;
                    st.drawer_tab = DrawerTab::ScopeVcd;
                    st.scope_t_lo_ns = 0.0;
                    st.scope_t_hi_ns = (tend * 0.55).max(10.0).min(tend);
                    st.scope_cursor_a_ns = (tend * 0.16).min(tend);
                    st.scope_cursor_b_ns = (tend * 0.36).min(tend);
                    st.status_banner = format!(
                        "Codex MCP ran Scope Instrument Sim -> {} ({} ECC fix)",
                        sess.source_label, sess.ecc_flips_corrected
                    );
                    st.scope_session = Some(*sess);
                    Self::sync_scope_cross_probe(st, false);
                }
                HostBridgeEvent::BranchCommitted { branch } => {
                    st.main_sol = st.sol.clone();
                    st.branches.insert(st.baseline_branch.clone(), st.params.clone());
                    st.dirty = true;
                    st.status_banner = format!("Committed `{branch}` to `{}` baseline (Host Approved)", st.baseline_branch);
                    st.push_chat(ChatMessage {
                        role: ChatRole::Tool { ok: true, latency: "approved".into() },
                        title: format!("rom_commit_branch({branch})"),
                        body: format!("Promoted `{branch}` to baseline via Host ApprovalModal."),
                    });
                }
                HostBridgeEvent::Tier2Exported(man) => {
                    st.status_banner = format!(
                        "Exported {} Tier-2 Foundry Decks & Deliverables + manifest.sha256 -> {}",
                        man.artifacts.len(),
                        man.output_dir
                    );
                    st.push_chat(ChatMessage {
                        role: ChatRole::Tool { ok: true, latency: "SHA256 ✓".into() },
                        title: format!("rom_export_tier2_signoff({})", man.branch_name),
                        body: format!("Wrote {} files + manifest.sha256 to {}", man.artifacts.len(), man.output_dir),
                    });
                    st.last_tier2 = Some(*man);
                    Self::refresh_signoff_preview(st, true);
                }
                HostBridgeEvent::ApprovalRequested(pending) => {
                    st.status_banner = format!("⏸ Host Approval Required: {}", pending.tool);
                    st.pending_approval = Some(pending);
                }
                HostBridgeEvent::ToolAuditNote { tool, detail, latency_ms } => {
                    st.push_chat(ChatMessage {
                        role: ChatRole::Tool {
                            ok: true,
                            latency: format!("{latency_ms}ms"),
                        },
                        title: tool,
                        body: format!("Executed via 0600 Unix MCP socket ({detail})"),
                    });
                }
            }
        }

        // 3. Live Local Codex App-Server streaming events
        let mut cx_events = Vec::new();
        if let Some(mgr) = &self.codex_mgr {
            while let Ok(ev) = mgr.ui_rx.try_recv() {
                cx_events.push(ev);
            }
        }
        for ev in cx_events {
            dirty = true;
            let Some(st) = self.state.as_mut() else { continue };
            match ev {
                CodexUiEvent::QualificationDone(q) => {
                    let ok = q.found && q.initialized && q.authenticated;
                    let lang = st.layout.lang;
                    st.status_banner = if ok {
                        if lang.is_zh() {
                            format!("本地 Codex 已就绪 ({} · {} · 18 个 MCP 工具)", q.version, q.selected_model)
                        } else {
                            format!("Local Codex Ready ({} · {} · mcp:18)", q.version, q.selected_model)
                        }
                    } else {
                        tr(
                            lang,
                            "Local Codex needs `codex login` (or use Offline EDA Mode)",
                            "本地 Codex 需要执行 `codex login`（也可在 ⚙ 中使用离线 EDA 模式）",
                        ).into()
                    };
                    st.codex_qual = q;
                }
                CodexUiEvent::SessionStarted { thread_id, model } => {
                    st.codex_thread_id = Some(thread_id);
                    st.status_banner = if st.layout.lang.is_zh() {
                        format!("本地 Codex 服务已连接 ({model} · 18 个 MCP 工具 · 按 ? 查看新手指南)")
                    } else {
                        format!("Local codex app-server live ({model} · mcp:18 · press ? for Quick Start)")
                    };
                }
                CodexUiEvent::AssistantDelta(d) => {
                    st.streaming_assistant.push_str(&d);
                }
                CodexUiEvent::AssistantFinal(txt) => {
                    st.streaming_assistant.clear();
                    st.push_chat(ChatMessage {
                        role: ChatRole::Assistant,
                        title: format!("Codex · {}", st.codex_qual.selected_model),
                        body: txt,
                    });
                }
                CodexUiEvent::McpToolStarted { tool, args_brief } => {
                    st.status_banner = format!("Codex invoking MCP `{tool}({args_brief})`...");
                }
                CodexUiEvent::McpToolFinished { tool, ok, summary } => {
                    st.status_banner = format!("Codex MCP `{tool}` -> {summary} ({})", if ok { "ok" } else { "blocked" });
                }
                CodexUiEvent::TurnCompleted { status } => {
                    st.codex_busy = false;
                    if !st.streaming_assistant.is_empty() {
                        let txt = std::mem::take(&mut st.streaming_assistant);
                        st.push_chat(ChatMessage {
                            role: ChatRole::Assistant,
                            title: format!("Codex · {}", st.codex_qual.selected_model),
                            body: txt,
                        });
                    }
                    st.status_banner = format!("Codex turn {status} · Tier-0 Coupled Ready");
                }
                CodexUiEvent::Error(e) => {
                    st.codex_busy = false;
                    st.streaming_assistant.clear();
                    st.push_chat(ChatMessage {
                        role: ChatRole::Assistant,
                        title: "Codex Runtime Notice".into(),
                        body: e.clone(),
                    });
                    st.status_banner = format!("Codex notice: {e}");
                }
            }
        }

        if dirty {
            self.sync_undo_flags();
            self.sync_ui(cx);
        }
    }

    fn set_seg(&self, cx: &mut Cx, id: &[LiveId], active: bool) {
        let on: f64 = if active { 1.0 } else { 0.0 };
        let mut b = self.ui.button(cx, id);
        script_apply_eval!(cx, b, { draw_bg +: { active_on: #(on) } draw_text +: { active_on: #(on) } });
    }

    fn set_rail_alert(&self, cx: &mut Cx, id: &[LiveId], alert: bool) {
        let on: f64 = if alert { 1.0 } else { 0.0 };
        let mut b = self.ui.button(cx, id);
        script_apply_eval!(cx, b, { draw_bg +: { alert_on: #(on) } draw_text +: { alert_on: #(on) } });
    }

    fn apply_chrome_theme(&mut self, cx: &mut Cx, theme: UiTheme) {
        if self.last_theme == Some(theme) {
            return;
        }
        self.last_theme = Some(theme);
        let lt = theme.light_f();
        for id in [
            ids!(shell_col), ids!(proofbar), ids!(left_rail), ids!(right_rail),
            ids!(doc_tab_bar), ids!(scope_bar), ids!(scope_meas_pill), ids!(statusbar),
        ] {
            set_view_light(cx, self.ui.view(cx, id), lt);
        }
        for id in [
            ids!(proof_corner_lbl), ids!(proof_pass_lbl),
            ids!(scope_bar_info), ids!(status_left), ids!(status_right),
        ] {
            set_label_light(cx, self.ui.label(cx, id), lt);
        }
        let btns: [&[LiveId]; 44] = [
            ids!(g_cap), ids!(g_5fps), ids!(g_ttft), ids!(g_ecc),
            ids!(g_dt), ids!(g_ir), ids!(g_bow), ids!(g_bom),
            ids!(r_l_tree), ids!(r_l_gates), ids!(r_l_diff), ids!(r_l_cfg),
            ids!(r_r_ai), ids!(r_r_diag), ids!(r_r_wave),
            ids!(dt_twin), ids!(dt_pareto), ids!(dt_spice), ids!(dt_pdn),
            ids!(dt_ber), ids!(dt_scope), ids!(dt_signoff),
            ids!(btn_pair_tab), ids!(btn_split_dir),
            ids!(vl_focus), ids!(vl_2up), ids!(vl_4up), ids!(vl_zen),
            ids!(btn_scope_open),
            ids!(sc_f_all), ids!(sc_f_dig), ids!(sc_f_ana), ids!(sc_f_err),
            ids!(sc_radix), ids!(sc_prev_edge), ids!(sc_next_edge),
            ids!(sc_zm_out), ids!(sc_zm_in), ids!(sc_fit),
            ids!(sb_tc), ids!(sb_gates), ids!(sb_solv),
            ids!(btn_restore_max), ids!(btn_exit_zen),
        ];
        for id in btns {
            set_btn_light(cx, self.ui.button(cx, id), lt);
        }
        for id in [ids!(split_insp), ids!(split_drawer), ids!(split_codex_r), ids!(split_codex_b)] {
            self.ui.drag_splitter(cx, id).set_light(cx, lt);
        }
    }

    fn apply_chrome_lang(&mut self, cx: &mut Cx, lang: UiLang) {
        if self.last_lang == Some(lang) {
            return;
        }
        self.last_lang = Some(lang);
        self.ui.button(cx, ids!(r_l_tree)).set_text(cx, tr(lang, "☰\nTree", "☰\n参数"));
        self.ui.button(cx, ids!(r_l_gates)).set_text(cx, tr(lang, "8G\nSpec", "8门\n约束"));
        self.ui.button(cx, ids!(r_l_diff)).set_text(cx, tr(lang, "Δ\nDiff", "Δ\n对比"));
        self.ui.button(cx, ids!(r_l_cfg)).set_text(cx, tr(lang, "⚙\nCfg", "⚙\n配置"));
        self.ui.button(cx, ids!(r_r_ai)).set_text(cx, tr(lang, "✦\nAI", "✦\n助手"));
        self.ui.button(cx, ids!(r_r_wave)).set_text(cx, tr(lang, "〜\n2D+W", "〜\n波形"));

        let zh = lang.is_zh();
        self.ui.button(cx, ids!(dt_twin)).set_text(cx, DocTab::PhysicalTwin.short_label(zh));
        self.ui.button(cx, ids!(dt_pareto)).set_text(cx, DocTab::ParetoDse.short_label(zh));
        self.ui.button(cx, ids!(dt_spice)).set_text(cx, DocTab::SpiceBitline.short_label(zh));
        self.ui.button(cx, ids!(dt_pdn)).set_text(cx, DocTab::PdnWarpage.short_label(zh));
        self.ui.button(cx, ids!(dt_ber)).set_text(cx, DocTab::BerEcc.short_label(zh));
        self.ui.button(cx, ids!(dt_scope)).set_text(cx, DocTab::MixedScope.short_label(zh));
        self.ui.button(cx, ids!(dt_signoff)).set_text(cx, DocTab::SignoffPack.short_label(zh));

        self.ui.button(cx, ids!(vl_focus)).set_text(cx, tr(lang, "▣ 1-Up", "▣ 专注"));
        self.ui.button(cx, ids!(vl_2up)).set_text(cx, tr(lang, "◫ 2-Up", "◫ 双屏"));
        self.ui.button(cx, ids!(vl_4up)).set_text(cx, tr(lang, "⊞ 4-Up", "⊞ 四宫"));
        self.ui.button(cx, ids!(vl_zen)).set_text(cx, tr(lang, "⤢ Zen", "⤢ 禅"));
        self.ui.button(cx, ids!(btn_exit_zen)).set_text(cx, tr(lang, "⤡ Exit Zen (Esc)", "⤡ 退出禅模式 (Esc)"));

        self.ui.button(cx, ids!(btn_scope_run)).set_text(cx, tr(lang, "▶ Run Sim", "▶ 运行仿真"));
        self.ui.button(cx, ids!(btn_scope_open)).set_text(cx, tr(lang, "Open .vcd", "打开 .vcd"));
        self.ui.button(cx, ids!(sc_f_all)).set_text(cx, tr(lang, "All", "全部"));
        self.ui.button(cx, ids!(sc_f_dig)).set_text(cx, tr(lang, "Dig", "数字"));
        self.ui.button(cx, ids!(sc_f_ana)).set_text(cx, tr(lang, "Ana", "模拟"));
        self.ui.button(cx, ids!(sc_prev_edge)).set_text(cx, tr(lang, "◄ Edge", "◄ 跳变"));
        self.ui.button(cx, ids!(sc_next_edge)).set_text(cx, tr(lang, "Edge ►", "跳变 ►"));
        self.ui.button(cx, ids!(sc_fit)).set_text(cx, tr(lang, "Fit", "适配"));

        self.ui.button(cx, ids!(sb_tc)).set_text(cx, tr(lang, "⏱ 40L", "⏱ 时序"));
        self.ui.button(cx, ids!(sb_gates)).set_text(cx, tr(lang, "8-Gates", "8项门限"));
        self.ui.button(cx, ids!(sb_solv)).set_text(cx, tr(lang, "Solvers", "求解器"));
    }

    fn toggle_ui_lang(&mut self, cx: &mut Cx) {
        if let Some(st) = self.state.as_mut() {
            st.layout.lang = st.layout.lang.toggle();
            st.dirty = true;
            st.hover_hint = None;
            st.refresh_welcome_language();
            st.status_banner = tr(
                st.layout.lang,
                "Switched UI language to English (press ? / F1 for Quick-Start & EE Glossary)",
                "已切换界面语言为简体中文（点击顶部 ? 或按 F1 打开新手指南与 EE 术语辞典）",
            ).into();
        }
        self.sync_ui(cx);
    }

    fn toggle_ui_theme(&mut self, cx: &mut Cx) {
        if let Some(st) = self.state.as_mut() {
            st.layout.theme = st.layout.theme.toggle();
            st.dirty = true;
            let lang = st.layout.lang;
            st.status_banner = match st.layout.theme {
                UiTheme::Light => tr(lang, "Switched to Daylight Light Pro-EDA Theme", "已切换为亮色日光 Pro-EDA 配色主题").into(),
                UiTheme::Dark => tr(lang, "Switched to Obsidian Dark Pro-EDA Theme", "已切换为暗色曜石 Pro-EDA 配色主题").into(),
            };
        }
        self.sync_ui(cx);
    }

    fn sync_ui(&mut self, cx: &mut Cx) {
        // Keep inline Signoff Pack preview populated whenever Signoff tab is displayed!
        if let Some(st) = self.state.as_mut() {
            let signoff_visible = st.doc_tab == DocTab::SignoffPack
                || (st.viewport_layout == ViewportLayout::Split2Up && st.secondary_doc_tab == DocTab::SignoffPack)
                || st.maximized_pane == Some(PaneId::VerifyManifest);
            if signoff_visible && st.signoff_preview.is_none() {
                Self::refresh_signoff_preview(st, false);
            }
            if st.is_scope_visible() && st.scope_session.is_none() {
                Self::ensure_scope_loaded(st);
            }
            // Mirror open drawer/rail states into LayoutPrefs for cold-restart persistence
            st.layout.left_rail_open = st.inspector_open;
            st.layout.right_rail_open = st.agent_open;
            st.layout.bottom_dock_open = st.drawer_open;
            st.layout.active_doc_tab = st.doc_tab.code().into();
            st.layout.secondary_doc_tab = st.secondary_doc_tab.code().into();
            st.layout.viewport_layout = st.viewport_layout.code().into();
        }

        let Some(st) = self.state.clone() else { return };
        let lang = st.layout.lang;
        let theme = st.layout.theme;
        let zen = st.viewport_layout == ViewportLayout::Zen;
        self.apply_chrome_theme(cx, theme);
        self.apply_chrome_lang(cx, lang);
        // Keep SharedHostState.layout_prefs in sync so MCP `rom_project_save` preserves V5 layout & lang/theme.
        if let Some(hs) = &self.host_state {
            if let Ok(mut h) = hs.try_lock() {
                h.layout_prefs = st.layout.clone();
            }
        }

        // 1. Office / AEDT Fluent Ribbon Bar
        self.ui.ribbon_bar(cx, ids!(ribbon_bar)).sync_state(cx, &st);

        // 2. 24px 8-Gate Micro Proof Strip (togglable in View & AI, hidden in Zen!)
        let show_proof = !zen && st.layout.proof_strip_visible;
        self.ui.view(cx, ids!(proofbar)).set_visible(cx, show_proof);
        if show_proof {
            let gate_ids = [
                ids!(g_cap), ids!(g_5fps), ids!(g_ttft), ids!(g_ecc),
                ids!(g_dt), ids!(g_ir), ids!(g_bow), ids!(g_bom),
            ];
            let short_tags = ["CAP", "5FPS", "TTFT", "ECC", "ΔT", "IR", "BOW", "BOM"];
            for (i, gid) in gate_ids.iter().enumerate() {
                if let Some(g) = st.sol.gates.get(i) {
                    let mut b = self.ui.button(cx, *gid);
                    b.set_text(cx, &format!("{} {}", short_tags[i], g.value_str));
                    let p_on: f64 = if g.pass { 1.0 } else { 0.0 };
                    script_apply_eval!(cx, b, { draw_bg +: { pass_on: #(p_on) } draw_text +: { pass_on: #(p_on) } });
                }
            }
            let c_tag = st.params.corner.code().split_whitespace().next().unwrap_or("TT");
            self.ui.label(cx, ids!(proof_corner_lbl)).set_text(
                cx,
                &format!(
                    "{c_tag} {:.0}°C · {:.2}V · {}",
                    st.params.effective_t_sink_c(),
                    st.params.effective_vdd_v(),
                    st.params.logic_node.code(),
                ),
            );
            let mut pass_lbl = self.ui.label(cx, ids!(proof_pass_lbl));
            pass_lbl.set_text(
                cx,
                &format!("{}/8 {}", st.sol.pass_count, if st.sol.all_pass { tr(lang, "PASS", "通过") } else { tr(lang, "FAIL", "未通过") }),
            );
            let p_ok_f: f64 = if st.sol.all_pass { 1.0 } else { 0.0 };
            script_apply_eval!(cx, pass_lbl, { draw_text +: { pass_ok: #(p_ok_f) } });
        }

        // 3. Draggable Layout Dimensions, Edge Rails & Viewport Layout Orchestration!
        let max_p = st.maximized_pane;
        let codex_max = max_p == Some(PaneId::CodexPane) && !zen;
        let drawer_max = max_p == Some(PaneId::BottomDrawer) && !zen;
        let scope_max = max_p == Some(PaneId::ScopeWaveform) && !zen;
        let scope_dock_active = !zen && st.drawer_tab == DrawerTab::ScopeVcd && (st.drawer_open || scope_max);

        // Left & Right 44px Collapsible Edge Tool Rails
        self.ui.view(cx, ids!(left_rail)).set_visible(cx, !zen && !codex_max);
        self.ui.view(cx, ids!(right_rail)).set_visible(cx, !zen && !codex_max);
        self.set_seg(cx, ids!(r_l_tree), st.inspector_open);
        self.set_seg(cx, ids!(r_l_gates), st.drawer_open && st.drawer_tab == DrawerTab::Constraints8);
        self.set_seg(cx, ids!(r_l_diff), st.maximized_pane == Some(PaneId::DiffMatrix));
        self.set_seg(cx, ids!(r_r_ai), st.agent_open);
        let fail_cnt = 8usize.saturating_sub(st.sol.pass_count);
        if fail_cnt > 0 {
            self.ui.button(cx, ids!(r_r_diag)).set_text(
                cx,
                &format!("⚠{}\n{}", fail_cnt, tr(lang, "Fix", "修复")),
            );
            self.set_rail_alert(cx, ids!(r_r_diag), true);
            self.set_seg(cx, ids!(r_r_diag), false);
        } else {
            self.ui.button(cx, ids!(r_r_diag)).set_text(cx, "✓\n8/8");
            self.set_rail_alert(cx, ids!(r_r_diag), false);
            self.set_seg(cx, ids!(r_r_diag), false);
        }
        self.set_seg(
            cx,
            ids!(r_r_wave),
            st.viewport_layout == ViewportLayout::Split2Up && st.secondary_doc_tab == DocTab::MixedScope,
        );

        // Left Parameter Hierarchy Tree Slot + Splitter (hidden in Zen!)
        let show_insp = !zen && if scope_max {
            st.scope_max_show_insp && !codex_max
        } else {
            st.inspector_open && !codex_max
        };
        let insp_slot = self.ui.resizable_slot(cx, ids!(inspector_slot));
        insp_slot.set_slot_visible(cx, show_insp);
        if show_insp {
            insp_slot.set_slot_width(cx, st.layout.inspector_w.clamp(210.0, 420.0));
            self.ui.param_tree(cx, ids!(param_tree)).sync_state(cx, &st);
        }
        self.ui.drag_splitter(cx, ids!(split_insp)).set_splitter_visible(cx, show_insp);

        // Center Column
        self.ui.view(cx, ids!(center_col)).set_visible(cx, !codex_max);
        let show_doc_bar = !zen && !drawer_max && !scope_max && !codex_max;
        self.ui.view(cx, ids!(doc_tab_bar)).set_visible(cx, show_doc_bar);
        self.ui.view(cx, ids!(canvas_wrap)).set_visible(cx, !drawer_max && !scope_max && !codex_max);
        self.ui.view(cx, ids!(zen_exit_wrap)).set_visible(cx, zen);

        // Document Tab Bar Active States & 2-Up Pair Controls
        if show_doc_bar {
            let dt_map = [
                (ids!(dt_twin), DocTab::PhysicalTwin),
                (ids!(dt_pareto), DocTab::ParetoDse),
                (ids!(dt_spice), DocTab::SpiceBitline),
                (ids!(dt_pdn), DocTab::PdnWarpage),
                (ids!(dt_ber), DocTab::BerEcc),
                (ids!(dt_scope), DocTab::MixedScope),
                (ids!(dt_signoff), DocTab::SignoffPack),
            ];
            for (bid, dt) in dt_map {
                self.set_seg(cx, bid, max_p.is_none() && st.doc_tab == dt);
            }
            self.ui.button(cx, ids!(btn_restore_max)).set_visible(cx, max_p.is_some());
            if max_p.is_some() {
                self.ui.button(cx, ids!(btn_restore_max)).set_text(cx, tr(lang, "⤡ Restore", "⤡ 还原"));
            }
            let is_2up = st.viewport_layout == ViewportLayout::Split2Up;
            self.ui.view(cx, ids!(grp_2up_ctrls)).set_visible(cx, is_2up);
            if is_2up {
                self.ui.button(cx, ids!(btn_pair_tab)).set_text(
                    cx,
                    &format!("+ {} ▾", st.secondary_doc_tab.short_label(lang.is_zh())),
                );
                self.ui.button(cx, ids!(btn_split_dir)).set_text(
                    cx,
                    if st.layout.split_2up_vertical { "◫ L/R" } else { "⊟ T/B" },
                );
            }
            self.set_seg(cx, ids!(vl_focus), st.viewport_layout == ViewportLayout::Focus1Up);
            self.set_seg(cx, ids!(vl_2up), st.viewport_layout == ViewportLayout::Split2Up);
            self.set_seg(cx, ids!(vl_4up), st.viewport_layout == ViewportLayout::Overview4Up);
            self.set_seg(cx, ids!(vl_zen), st.viewport_layout == ViewportLayout::Zen);
        }

        // Contextual Mixed-Signal Scope Bar (ONLY shown when Scope is active in Hero, 2-Up, or Bottom Dock!)
        let show_scope_bar = st.is_scope_visible() && !zen && !codex_max && !drawer_max;
        self.ui.view(cx, ids!(scope_bar)).set_visible(cx, show_scope_bar);
        if show_scope_bar {
            self.ui.button(cx, ids!(sc_radix)).set_text(cx, st.scope_radix.label());
            self.set_seg(cx, ids!(sc_f_all), st.scope_filter == ScopeFilter::All);
            self.set_seg(cx, ids!(sc_f_dig), st.scope_filter == ScopeFilter::DigitalOnly);
            self.set_seg(cx, ids!(sc_f_ana), st.scope_filter == ScopeFilter::AnalogOnly);
            self.set_seg(cx, ids!(sc_f_err), st.scope_filter == ScopeFilter::ErrorsOnly);
            let die_lbl = if st.die_z == 0 { "Base".into() } else { format!("D{}", st.die_z - 1) };
            let meas_line = if let Some(sess) = &st.scope_session {
                let tend = sess.t_end_ns.max(1.0);
                let ca = st.scope_cursor_a_ns.clamp(0.0, tend);
                let cb = st.scope_cursor_b_ns.clamp(0.0, tend);
                let dt_ns = cb - ca;
                let cyc_p = 1000.0 / sess.clock_mhz.max(100.0);
                let d_cyc = dt_ns / cyc_p;
                let sel_delta = sess.channels.get(st.scope_selected_ch).and_then(|ch| {
                    if let ScopeSignalKind::AnalogReal { unit, .. } = &ch.kind {
                        let va = ch.analog_at_ns(ca)?;
                        let vb = ch.analog_at_ns(cb)?;
                        Some(format!(" Δ{}={:+.0}{}", ch.id.split('_').next().unwrap_or("V"), vb - va, unit))
                    } else {
                        None
                    }
                }).unwrap_or_default();
                format!(
                    "{} A:{:.1} B:{:.1} Δt={:+.1}ns({:+.1}c){} ECC:{}/{} {}",
                    sess.corner_code, ca, cb, dt_ns, d_cyc, sel_delta, sess.ecc_flips_corrected, sess.ecc_uncorrectable, die_lbl
                )
            } else {
                format!("wellen v0.25 · Cross-Probe → {die_lbl}")
            };
            self.ui.label(cx, ids!(scope_bar_info)).set_text(cx, &meas_line);
        }

        // On-Demand Bottom Instrument Dock (0px when closed for maximum canvas height!)
        let show_drawer = !zen && !codex_max && (st.drawer_open || drawer_max || scope_max);
        let drawer_slot = self.ui.resizable_slot(cx, ids!(bottom_drawer_slot));
        drawer_slot.set_slot_visible(cx, show_drawer);
        self.ui
            .drag_splitter(cx, ids!(split_drawer))
            .set_splitter_visible(cx, show_drawer && !drawer_max && !scope_max);
        self.ui
            .view(cx, ids!(scope_dock_wrap))
            .set_visible(cx, show_drawer && scope_dock_active);
        if show_drawer {
            if drawer_max || scope_max {
                drawer_slot.set_slot_fill(cx);
            } else {
                let h = if scope_dock_active {
                    st.scope_dock_h.clamp(180.0, 580.0)
                } else {
                    st.layout.drawer_h.clamp(110.0, 480.0)
                };
                drawer_slot.set_slot_height(cx, h);
            }
            self.ui.bottom_drawer(cx, ids!(bottom_drawer)).sync_state(cx, &st);
            if scope_dock_active {
                self.ui.eda_canvas(cx, ids!(scope_canvas)).sync_state(cx, &st);
            }
        }

        // Right vs Bottom Push-Docked Codex Agent Pane + Draggable Splitters (hidden in Zen!)
        let show_right = !zen && st.agent_open && st.dock_mode == DockMode::Right;
        let show_bot = !zen && st.agent_open && st.dock_mode == DockMode::Bottom;
        let right_slot = self.ui.resizable_slot(cx, ids!(right_agent_slot));
        let bot_slot = self.ui.resizable_slot(cx, ids!(bottom_agent_slot));

        right_slot.set_slot_visible(cx, show_right);
        self.ui
            .drag_splitter(cx, ids!(split_codex_r))
            .set_splitter_visible(cx, show_right && !codex_max);
        if show_right {
            if codex_max {
                right_slot.set_slot_fill(cx);
            } else {
                right_slot.set_slot_width(cx, st.layout.codex_right_w.clamp(260.0, 560.0));
            }
            self.ui.agent_pane(cx, ids!(agent_right)).sync_state(cx, &st);
        }

        bot_slot.set_slot_visible(cx, show_bot);
        self.ui
            .drag_splitter(cx, ids!(split_codex_b))
            .set_splitter_visible(cx, show_bot && !codex_max);
        if show_bot {
            if codex_max {
                bot_slot.set_slot_fill(cx);
            } else {
                bot_slot.set_slot_height(cx, st.layout.codex_bottom_h.clamp(140.0, 420.0));
            }
            self.ui.agent_pane(cx, ids!(agent_bottom)).sync_state(cx, &st);
        }
        self.ui.view(cx, ids!(work_row)).set_visible(cx, !(codex_max && show_bot));

        // Canvas + Overlays
        self.ui.eda_canvas(cx, ids!(eda_canvas)).sync_state(cx, &st);
        self.ui.agent_onboarding_pane(cx, ids!(onboarding_pane)).sync_state(cx, &st);
        self.ui.workspace_modal(cx, ids!(workspace_modal)).sync_state(cx, &st);
        self.ui.help_modal(cx, ids!(help_modal)).sync_state(cx, &st);
        self.ui.artifact_viewer(cx, ids!(artifact_viewer)).sync_state(cx, &st);
        self.ui.command_palette(cx, ids!(cmd_palette)).set_open(cx, st.cmdk_open, theme, lang);
        self.ui
            .approval_modal(cx, ids!(approval_modal))
            .sync_pending(cx, st.pending_approval.as_ref(), theme, lang);

        // Bottom Status Bar (live hover hint + quick bottom-dock pills!)
        let sl_txt = st.hover_hint.as_deref().unwrap_or(&st.status_banner);
        self.ui.label(cx, ids!(status_left)).set_text(cx, sl_txt);
        self.ui.button(cx, ids!(sb_tc)).set_visible(cx, !zen);
        self.ui.button(cx, ids!(sb_gates)).set_visible(cx, !zen);
        self.ui.button(cx, ids!(sb_solv)).set_visible(cx, !zen);
        self.set_seg(cx, ids!(sb_tc), st.drawer_open && st.drawer_tab == DrawerTab::TimeCursor40L);
        self.set_seg(cx, ids!(sb_gates), st.drawer_open && st.drawer_tab == DrawerTab::Constraints8);
        self.set_seg(cx, ids!(sb_solv), st.drawer_open && st.drawer_tab == DrawerTab::SolversTier012);
        let sr = if st.offline_mode {
            tr(lang, "Codex: Offline EDA", "Codex: 离线 EDA").into()
        } else if st.codex_qual.authenticated {
            format!(
                "{}: {} ({} · mcp:18)",
                tr(lang, "Codex", "本地 Codex"),
                st.codex_qual.version, st.codex_qual.selected_model
            )
        } else {
            tr(lang, "Codex: probing (⚙)", "Codex: 探测中 (⚙)").into()
        };
        self.ui.label(cx, ids!(status_right)).set_text(cx, &sr);

        self.ui.redraw(cx);
        self.dump_ux_snapshot(cx);
    }

    fn dump_ux_snapshot(&self, cx: &Cx) {
        let Some(path) = &self.snapshot_path else { return };
        let Some(st) = &self.state else { return };
        let mut controls = BTreeMap::new();
        let entries: [(&str, &[LiveId]); 47] = [
            ("proofbar", ids!(proofbar)),
            ("left_rail", ids!(left_rail)),
            ("right_rail", ids!(right_rail)),
            ("doc_tab_bar", ids!(doc_tab_bar)),
            ("statusbar", ids!(statusbar)),
            ("g_cap", ids!(g_cap)),
            ("g_5fps", ids!(g_5fps)),
            ("g_ttft", ids!(g_ttft)),
            ("g_ecc", ids!(g_ecc)),
            ("g_dt", ids!(g_dt)),
            ("g_ir", ids!(g_ir)),
            ("g_bow", ids!(g_bow)),
            ("g_bom", ids!(g_bom)),
            ("r_l_tree", ids!(r_l_tree)),
            ("r_l_gates", ids!(r_l_gates)),
            ("r_l_diff", ids!(r_l_diff)),
            ("r_l_cfg", ids!(r_l_cfg)),
            ("r_r_ai", ids!(r_r_ai)),
            ("r_r_diag", ids!(r_r_diag)),
            ("r_r_wave", ids!(r_r_wave)),
            ("dt_twin", ids!(dt_twin)),
            ("dt_pareto", ids!(dt_pareto)),
            ("dt_spice", ids!(dt_spice)),
            ("dt_pdn", ids!(dt_pdn)),
            ("dt_ber", ids!(dt_ber)),
            ("dt_scope", ids!(dt_scope)),
            ("dt_signoff", ids!(dt_signoff)),
            ("btn_restore_max", ids!(btn_restore_max)),
            ("btn_pair_tab", ids!(btn_pair_tab)),
            ("btn_split_dir", ids!(btn_split_dir)),
            ("vl_focus", ids!(vl_focus)),
            ("vl_2up", ids!(vl_2up)),
            ("vl_4up", ids!(vl_4up)),
            ("vl_zen", ids!(vl_zen)),
            ("btn_exit_zen", ids!(btn_exit_zen)),
            ("btn_scope_run", ids!(btn_scope_run)),
            ("btn_scope_open", ids!(btn_scope_open)),
            ("sc_f_err", ids!(sc_f_err)),
            ("sc_radix", ids!(sc_radix)),
            ("sc_next_edge", ids!(sc_next_edge)),
            ("sc_zm_in", ids!(sc_zm_in)),
            ("sc_fit", ids!(sc_fit)),
            ("sb_tc", ids!(sb_tc)),
            ("sb_gates", ids!(sb_gates)),
            ("sb_solv", ids!(sb_solv)),
            ("eda_canvas", ids!(eda_canvas)),
            ("shell_col", ids!(shell_col)),
        ];
        for (name, id) in entries {
            let w = self.ui.widget(cx, id);
            controls.insert(
                name.to_string(),
                ControlSnapshot {
                    rect: rect_arr(w.area().rect(cx)),
                    visible: w.visible(),
                },
            );
        }
        // Ribbon Bar controls (including right-most sentinel buttons on all 5 tabs for automated 1280x800 check!)
        self.ui.ribbon_bar(cx, ids!(ribbon_bar)).collect_rects(cx, &mut controls);

        // Draggable outer splitters
        for (name, id) in [
            ("split_insp", ids!(split_insp)),
            ("split_drawer", ids!(split_drawer)),
            ("split_codex_r", ids!(split_codex_r)),
            ("split_codex_b", ids!(split_codex_b)),
        ] {
            let r = self.ui.drag_splitter(cx, id).rect(cx);
            controls.insert(
                name.to_string(),
                ControlSnapshot {
                    rect: rect_arr(r),
                    visible: r.size.x > 0.5 && r.size.y > 0.5,
                },
            );
        }
        // Nested buttons
        for (name, id) in [
            ("chip_sweep", ids!(agent_right.chip_sweep)),
            ("chip_explain", ids!(agent_right.chip_explain)),
            ("chip_ss85", ids!(agent_right.chip_ss85)),
            ("btn_diagnose", ids!(agent_right.btn_diagnose)),
            ("btn_commit", ids!(agent_right.btn_commit)),
            ("btn_max_codex", ids!(agent_right.btn_max)),
            ("btn_dock_right", ids!(agent_right.btn_dock)),
            ("btn_dock_bot", ids!(agent_bottom.btn_dock)),
            ("btn_approve", ids!(approval_modal.btn_approve)),
            ("btn_deny", ids!(approval_modal.btn_deny)),
            ("cmd_ir", ids!(cmd_palette.cmd_ir)),
            ("cmd_help", ids!(cmd_palette.cmd_help)),
            ("cmd_esc", ids!(cmd_palette.btn_esc)),
            ("onb_back", ids!(onboarding_pane.btn_back)),
            ("av_close", ids!(artifact_viewer.btn_close)),
        ] {
            let w = self.ui.widget(cx, id);
            controls.insert(
                name.to_string(),
                ControlSnapshot {
                    rect: rect_arr(w.area().rect(cx)),
                    visible: w.visible(),
                },
            );
        }
        // Sub-widget interactive hit rects (Parameter Tree, Main Canvas, Docked Scope Canvas, Drawer, Workspace Modal)
        self.ui.param_tree(cx, ids!(param_tree)).collect_rects(cx, &mut controls);
        self.ui.eda_canvas(cx, ids!(eda_canvas)).collect_rects(&mut controls);
        if st.drawer_open && st.drawer_tab == DrawerTab::ScopeVcd {
            self.ui.eda_canvas(cx, ids!(scope_canvas)).collect_rects(&mut controls);
        }
        self.ui.bottom_drawer(cx, ids!(bottom_drawer)).collect_rects(&mut controls);
        self.ui.workspace_modal(cx, ids!(workspace_modal)).collect_rects(cx, &mut controls);
        self.ui.help_modal(cx, ids!(help_modal)).collect_rects(cx, &mut controls);

        let snap = StudioUxSnapshot {
            project_name: st.project_name.clone(),
            model_id: st.params.model.id.clone(),
            dirty: st.dirty,
            perspective: st.perspective.label().into(),
            ribbon_tab: st.ribbon_tab.code().into(),
            ribbon_collapsed: st.layout.ribbon_collapsed,
            doc_tab: st.doc_tab.code().into(),
            secondary_doc_tab: st.secondary_doc_tab.code().into(),
            viewport_layout: st.viewport_layout.code().into(),
            inspector_open: st.inspector_open,
            agent_open: st.agent_open,
            drawer_open: st.drawer_open,
            view_mode: st.view_mode.code().into(),
            overlay: st.overlay.label().into(),
            branch: st.active_branch.clone(),
            corner: st.params.corner.full_label().into(),
            die_z: st.die_z,
            zoom: st.zoom,
            pan_2d: [st.pan_2d.0, st.pan_2d.1],
            cad_tool: st.cad_tool.code().into(),
            maximized_pane: st.maximized_pane.map(|p| p.label().into()),
            layout: st.layout.clone(),
            can_undo: st.can_undo,
            can_redo: st.can_redo,
            pass_count: st.sol.pass_count,
            bom_rmb: st.sol.econ.som_all_in_rmb,
            tps_5fps: st.sol.timing.skydive_concurrent_tps,
            pdn_peak_mv: st.sol.circuit.pdn.peak_ir_mv,
            delta_t_c: st.sol.thermal.dt_hotspot_c,
            tier1_calibrated: st.calibration.calibrated,
            tier2_exported: st.last_tier2.is_some(),
            scope_open: st.is_scope_visible(),
            scope_channels: st.scope_session.as_ref().map(|s| s.channels.len()).unwrap_or(0),
            scope_vcd_path: st.scope_session.as_ref().map(|s| s.vcd_path.clone()).unwrap_or_default(),
            scope_ecc_fixed: st.scope_session.as_ref().map(|s| s.ecc_flips_corrected).unwrap_or(0),
            scope_cursor_a_ns: st.scope_cursor_a_ns,
            scope_cursor_b_ns: st.scope_cursor_b_ns,
            codex_connected: st.codex_qual.authenticated,
            codex_busy: st.codex_busy,
            cmdk_open: st.cmdk_open,
            onboarding_open: st.onboarding_open,
            workspace_modal_open: st.workspace_modal_open,
            help_modal_open: st.help_modal_open,
            artifact_viewer_open: st.artifact_viewer.is_some(),
            approval_open: st.pending_approval.is_some(),
            dock_mode: match st.dock_mode {
                DockMode::Right => "Right".into(),
                DockMode::Bottom => "Bottom".into(),
            },
            controls,
        };
        write_snapshot(path, &snap);
    }
}

impl MatchEvent for App {
    fn handle_startup(&mut self, cx: &mut Cx) {
        self.init_once(cx);
    }

    fn handle_timer(&mut self, cx: &mut Cx, te: &TimerEvent) {
        if self.poll_timer.is_timer(te).is_some() {
            self.drain_async_events(cx);
            self.dump_ux_snapshot(cx);
        }
    }

    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        self.init_once(cx);

        // ── 0. Outer Draggable Splitters (G2.1) ──
        match self.ui.drag_splitter(cx, ids!(split_insp)).action(actions) {
            SplitterAction::DragDelta(dx) => {
                if let Some(st) = self.state.as_mut() {
                    st.layout.inspector_w = (st.layout.inspector_w + dx).clamp(210.0, 420.0);
                    st.dirty = true;
                }
                self.sync_ui(cx);
                return;
            }
            SplitterAction::Reset => {
                if let Some(st) = self.state.as_mut() { st.layout.inspector_w = 268.0; }
                self.sync_ui(cx);
                return;
            }
            SplitterAction::None => {}
        }
        match self.ui.drag_splitter(cx, ids!(split_drawer)).action(actions) {
            SplitterAction::DragDelta(dy) => {
                if let Some(st) = self.state.as_mut() {
                    if st.drawer_tab == DrawerTab::ScopeVcd {
                        st.scope_dock_h = (st.scope_dock_h - dy).clamp(180.0, 580.0);
                    } else {
                        st.layout.drawer_h = (st.layout.drawer_h - dy).clamp(110.0, 480.0);
                    }
                    st.dirty = true;
                }
                self.sync_ui(cx);
                return;
            }
            SplitterAction::Reset => {
                if let Some(st) = self.state.as_mut() {
                    if st.drawer_tab == DrawerTab::ScopeVcd {
                        st.scope_dock_h = 380.0;
                    } else {
                        st.layout.drawer_h = 222.0;
                    }
                }
                self.sync_ui(cx);
                return;
            }
            SplitterAction::None => {}
        }
        match self.ui.drag_splitter(cx, ids!(split_codex_r)).action(actions) {
            SplitterAction::DragDelta(dx) => {
                if let Some(st) = self.state.as_mut() {
                    st.layout.codex_right_w = (st.layout.codex_right_w - dx).clamp(260.0, 560.0);
                    st.dirty = true;
                }
                self.sync_ui(cx);
                return;
            }
            SplitterAction::Reset => {
                if let Some(st) = self.state.as_mut() { st.layout.codex_right_w = 368.0; }
                self.sync_ui(cx);
                return;
            }
            SplitterAction::None => {}
        }
        match self.ui.drag_splitter(cx, ids!(split_codex_b)).action(actions) {
            SplitterAction::DragDelta(dy) => {
                if let Some(st) = self.state.as_mut() {
                    st.layout.codex_bottom_h = (st.layout.codex_bottom_h - dy).clamp(140.0, 420.0);
                    st.dirty = true;
                }
                self.sync_ui(cx);
                return;
            }
            SplitterAction::Reset => {
                if let Some(st) = self.state.as_mut() { st.layout.codex_bottom_h = 214.0; }
                self.sync_ui(cx);
                return;
            }
            SplitterAction::None => {}
        }

        // ── 1. V5.0 Office / AEDT Fluent Ribbon Bar Actions ──
        match self.ui.ribbon_bar(cx, ids!(ribbon_bar)).action(actions) {
            RibbonAction::None => {}
            RibbonAction::SelectRibbonTab(rt) => {
                if let Some(st) = self.state.as_mut() {
                    // Strictly decoupled from Document Tabs! Clicking Ribbon tab expands body & switches tools ONLY.
                    if st.layout.ribbon_collapsed {
                        st.layout.ribbon_collapsed = false;
                    }
                    st.ribbon_tab = rt;
                }
                self.sync_ui(cx);
                return;
            }
            RibbonAction::ToggleCollapse => {
                if let Some(st) = self.state.as_mut() {
                    st.layout.ribbon_collapsed = !st.layout.ribbon_collapsed;
                    st.dirty = true;
                    st.status_banner = if st.layout.ribbon_collapsed {
                        tr(st.layout.lang, "Collapsed Ribbon (+64px viewport height · click any tab to expand)", "已收起功能区（+64px 画布高度 · 点击任意标签可展开）").into()
                    } else {
                        tr(st.layout.lang, "Expanded Contextual Command Ribbon", "已展开上下文命令功能区").into()
                    };
                }
                self.sync_ui(cx);
                return;
            }
            RibbonAction::SaveProject => {
                self.save_current_workspace(cx, None);
                return;
            }
            RibbonAction::Undo => {
                self.do_undo(cx);
                return;
            }
            RibbonAction::Redo => {
                self.do_redo(cx);
                return;
            }
            RibbonAction::OpenProjects => {
                if let Some(st) = self.state.as_mut() {
                    st.available_projects = Self::named_paths(list_workspace_files(&st.projects_dir));
                    st.workspace_modal_tab = 0;
                    st.workspace_modal_open = true;
                }
                self.sync_ui(cx);
                return;
            }
            RibbonAction::OpenModels => {
                if let Some(st) = self.state.as_mut() {
                    st.available_model_files = Self::named_paths(list_model_files(&st.projects_dir));
                    st.workspace_modal_tab = 1;
                    st.workspace_modal_open = true;
                }
                self.sync_ui(cx);
                return;
            }
            RibbonAction::OpenProfiles => {
                if let Some(st) = self.state.as_mut() {
                    st.workspace_modal_tab = 2;
                    st.workspace_modal_open = true;
                }
                self.sync_ui(cx);
                return;
            }
            RibbonAction::OpenConfig => {
                if let Some(st) = self.state.as_mut() {
                    st.available_config_files = Self::named_paths(list_config_files(&st.projects_dir));
                    st.config_modal_feedback = None;
                    st.workspace_modal_tab = 3;
                    st.workspace_modal_open = true;
                }
                self.sync_ui(cx);
                return;
            }
            RibbonAction::SetQuant(q) => {
                self.push_undo_snapshot(&format!("Quant {}", q.code()));
                if let Some(st) = self.state.as_mut() { st.params.quant = q; }
                self.recompute_after_param_change(cx, false, true);
                return;
            }
            RibbonAction::SetStackLayers(h) => {
                self.push_undo_snapshot(&format!("Stack {h}H"));
                if let Some(st) = self.state.as_mut() {
                    match h {
                        3 => { st.params.stack = StackHeight::H3; st.params.stack_layers_override = None; }
                        4 => { st.params.stack = StackHeight::H4; st.params.stack_layers_override = None; }
                        6 => { st.params.stack = StackHeight::H6; st.params.stack_layers_override = None; }
                        other => { st.params.stack_layers_override = Some(other as u32); }
                    }
                }
                self.recompute_after_param_change(cx, false, true);
                return;
            }
            RibbonAction::SetBeol(b) => {
                self.push_undo_snapshot(&format!("BEOL {}", b.code()));
                if let Some(st) = self.state.as_mut() { st.params.beol = b; }
                self.recompute_after_param_change(cx, true, true);
                return;
            }
            RibbonAction::SetLogicNode(node) => {
                self.push_undo_snapshot(&format!("Base Logic {}", node.code()));
                if let Some(st) = self.state.as_mut() { st.params.logic_node = node; }
                self.recompute_after_param_change(cx, true, true);
                return;
            }
            RibbonAction::SetViaOnly(v) => {
                self.push_undo_snapshot(if v { "Via-Only Mask" } else { "Multi-Metal Mask" });
                if let Some(st) = self.state.as_mut() { st.params.via_only_rom = v; }
                self.recompute_after_param_change(cx, true, true);
                return;
            }
            RibbonAction::SetCorner(c) => {
                self.push_undo_snapshot(&format!("Corner {}", c.code()));
                if let Some(st) = self.state.as_mut() {
                    st.params.corner = c;
                    st.params.t_sink_override_c = None;
                    st.params.vdd_override_v = None;
                }
                self.recompute_after_param_change(cx, false, true);
                return;
            }
            RibbonAction::LoadBaselineV1 => {
                self.push_undo_snapshot("Load V1-6H");
                if let Some(st) = self.state.as_mut() {
                    let m = st.params.model.clone();
                    st.active_branch = "v1-6h".into();
                    st.params = DesignParams::baseline_v1_6h();
                    st.params.model = m;
                }
                self.recompute_after_param_change(cx, false, true);
                return;
            }
            RibbonAction::LoadRecommendedCand01 => {
                self.push_undo_snapshot("Load cand-01");
                if let Some(st) = self.state.as_mut() {
                    let m = st.params.model.clone();
                    st.active_branch = "cand-01".into();
                    st.params = DesignParams::candidate_v2_4h();
                    st.params.model = m;
                }
                self.recompute_after_param_change(cx, false, true);
                return;
            }
            RibbonAction::RunParetoSweep => {
                if let Some(st) = self.state.as_mut() {
                    st.doc_tab = DocTab::ParetoDse;
                    st.perspective = Perspective::Explore;
                    st.maximized_pane = None;
                    st.status_banner = format!(
                        "Ran Pareto DSE Sweep ({} vs {})",
                        st.sweep_config.y_axis.short(),
                        st.sweep_config.x_axis.short()
                    );
                }
                self.recompute_after_param_change(cx, true, false);
                return;
            }
            RibbonAction::CycleSweepX => {
                if let Some(st) = self.state.as_mut() {
                    let mut nx = next_pareto_axis(st.sweep_config.x_axis);
                    if nx == st.sweep_config.y_axis { nx = next_pareto_axis(nx); }
                    st.sweep_config.x_axis = nx;
                }
                self.recompute_after_param_change(cx, true, true);
                return;
            }
            RibbonAction::CycleSweepY => {
                if let Some(st) = self.state.as_mut() {
                    let mut ny = next_pareto_axis(st.sweep_config.y_axis);
                    if ny == st.sweep_config.x_axis { ny = next_pareto_axis(ny); }
                    st.sweep_config.y_axis = ny;
                }
                self.recompute_after_param_change(cx, true, true);
                return;
            }
            RibbonAction::SetContext(c) => {
                self.push_undo_snapshot(&format!("Context {}", c.code()));
                if let Some(st) = self.state.as_mut() { st.params.context = c; }
                self.recompute_after_param_change(cx, false, true);
                return;
            }
            RibbonAction::ToggleMtp => {
                self.push_undo_snapshot("Toggle MTP");
                if let Some(st) = self.state.as_mut() { st.params.mtp_enabled = !st.params.mtp_enabled; }
                self.recompute_after_param_change(cx, false, true);
                return;
            }
            RibbonAction::ApplyMemoryPreset { rom_pct, sdram_pct, ssd_pct } => {
                self.push_undo_snapshot(&format!("Mem {rom_pct:.0}/{sdram_pct:.0}/{ssd_pct:.0}"));
                if let Some(st) = self.state.as_mut() {
                    st.params.memory.rom_weight_pct = rom_pct;
                    st.params.memory.sdram_weight_pct = sdram_pct;
                    st.params.memory.ssd_weight_pct = ssd_pct;
                }
                self.recompute_after_param_change(cx, true, true);
                return;
            }
            RibbonAction::SetSramMb(mb) => {
                self.push_undo_snapshot(&format!("SRAM {mb}MiB"));
                if let Some(st) = self.state.as_mut() { st.params.memory.sram_mb = mb; }
                self.recompute_after_param_change(cx, true, true);
                return;
            }
            RibbonAction::SetVolume(units) => {
                self.push_undo_snapshot(&format!("Volume {units}"));
                if let Some(st) = self.state.as_mut() {
                    st.params.volume = match units {
                        1_000 => VolumeTier::V1K,
                        10_000 => VolumeTier::V10K,
                        50_000 => VolumeTier::V50K,
                        _ => VolumeTier::V100K,
                    };
                    st.params.volume_override = None;
                }
                self.recompute_after_param_change(cx, true, true);
                return;
            }
            RibbonAction::SetBonding(b) => {
                self.push_undo_snapshot(&format!("Bonding {}", b.code()));
                if let Some(st) = self.state.as_mut() { st.params.bonding = b; }
                self.recompute_after_param_change(cx, true, true);
                return;
            }
            RibbonAction::OpenDocTab(dt) => {
                self.open_doc_tab(cx, dt);
                return;
            }
            RibbonAction::ToggleLeftInspector => {
                if let Some(st) = self.state.as_mut() { st.inspector_open = !st.inspector_open; }
                self.sync_ui(cx);
                return;
            }
            RibbonAction::SetViewMode(vm) => {
                if let Some(st) = self.state.as_mut() {
                    st.view_mode = vm;
                    if st.doc_tab != DocTab::PhysicalTwin
                        && !(st.viewport_layout == ViewportLayout::Split2Up && st.secondary_doc_tab == DocTab::PhysicalTwin)
                    {
                        st.doc_tab = DocTab::PhysicalTwin;
                        st.perspective = Perspective::Physical;
                    }
                    st.maximized_pane = None;
                }
                self.sync_ui(cx);
                return;
            }
            RibbonAction::SetCadTool(t) => {
                if let Some(st) = self.state.as_mut() {
                    st.view_mode = ViewMode::Floorplan2D;
                    st.cad_tool = t;
                    if st.doc_tab != DocTab::PhysicalTwin {
                        st.doc_tab = DocTab::PhysicalTwin;
                    }
                }
                self.sync_ui(cx);
                return;
            }
            RibbonAction::Fit2DView => {
                if let Some(st) = self.state.as_mut() {
                    st.zoom = 1.0;
                    st.pan_2d = (0.0, 0.0);
                    st.ruler_pts = None;
                    st.status_banner = tr(st.layout.lang, "Camera Fit-to-View (1.0× centered)", "视口已一键居中适配 (1.0×)").into();
                }
                self.sync_ui(cx);
                return;
            }
            RibbonAction::ZoomIn => {
                if let Some(st) = self.state.as_mut() {
                    let hi = if st.view_mode == ViewMode::Floorplan2D { 20.0 } else { 4.0 };
                    st.zoom = (st.zoom * 1.35).clamp(0.5, hi);
                }
                self.sync_ui(cx);
                return;
            }
            RibbonAction::ZoomOut => {
                if let Some(st) = self.state.as_mut() {
                    let hi = if st.view_mode == ViewMode::Floorplan2D { 20.0 } else { 4.0 };
                    st.zoom = (st.zoom / 1.35).clamp(0.5, hi);
                }
                self.sync_ui(cx);
                return;
            }
            RibbonAction::FocusHotspot => {
                if let Some(st) = self.state.as_mut() {
                    st.doc_tab = DocTab::PhysicalTwin;
                    st.view_mode = ViewMode::Floorplan2D;
                    st.overlay = FieldOverlay::Thermal;
                    st.die_z = 0;
                    st.probe_cell = (st.sol.thermal.peak_cell.0, st.sol.thermal.peak_cell.1);
                }
                self.sync_ui(cx);
                return;
            }
            RibbonAction::SetDieZ(z) => {
                if let Some(st) = self.state.as_mut() {
                    let h = st.params.effective_stack_layers();
                    st.die_z = if z == 6 && h > 6 { h } else { z.min(h) };
                }
                self.sync_ui(cx);
                return;
            }
            RibbonAction::ZSpreadDec => {
                if let Some(st) = self.state.as_mut() {
                    st.view_mode = ViewMode::Exploded25D;
                    st.z_spread = (st.z_spread - 0.5).clamp(1.0, 4.0);
                }
                self.sync_ui(cx);
                return;
            }
            RibbonAction::ZSpreadInc => {
                if let Some(st) = self.state.as_mut() {
                    st.view_mode = ViewMode::Exploded25D;
                    st.z_spread = (st.z_spread + 0.5).clamp(1.0, 4.0);
                }
                self.sync_ui(cx);
                return;
            }
            RibbonAction::SetOverlay(ov) => {
                if let Some(st) = self.state.as_mut() { st.overlay = ov; }
                self.sync_ui(cx);
                return;
            }
            RibbonAction::SetTsv(t) => {
                self.push_undo_snapshot(&format!("TSV {}", t.code()));
                if let Some(st) = self.state.as_mut() { st.params.tsv = t; }
                self.recompute_after_param_change(cx, false, true);
                return;
            }
            RibbonAction::ToggleUep => {
                self.push_undo_snapshot("Toggle UEP");
                if let Some(st) = self.state.as_mut() {
                    st.params.uep = if st.params.uep == UepPlacement::CoolSramPerimeter {
                        UepPlacement::OverMacCore
                    } else {
                        UepPlacement::CoolSramPerimeter
                    };
                }
                self.recompute_after_param_change(cx, false, true);
                return;
            }
            RibbonAction::Open2UpScopeCoDebug => {
                self.open_2up_scope_codebug(cx);
                return;
            }
            RibbonAction::OpenBottomDrawerTab(tab) => {
                if let Some(st) = self.state.as_mut() {
                    if st.drawer_open && st.drawer_tab == tab {
                        st.drawer_open = false;
                    } else {
                        st.drawer_open = true;
                        st.drawer_tab = tab;
                        if tab == DrawerTab::ScopeVcd {
                            Self::ensure_scope_loaded(st);
                        }
                    }
                }
                self.sync_ui(cx);
                return;
            }
            RibbonAction::RunTier1Verify => {
                self.launch_tier1_async(cx);
                return;
            }
            RibbonAction::SetEcc(e) => {
                self.push_undo_snapshot(&format!("ECC {}", e.code()));
                if let Some(st) = self.state.as_mut() { st.params.ecc = e; }
                self.recompute_after_param_change(cx, true, true);
                return;
            }
            RibbonAction::ExportTier2Pack => {
                self.request_gated_tool(cx, "rom_export_tier2_signoff");
                return;
            }
            RibbonAction::RunScopeSim => {
                self.run_scope_sim_now(cx);
                return;
            }
            RibbonAction::OpenVcdDialog => {
                self.open_vcd_file_picker(cx);
                return;
            }
            RibbonAction::SetViewportLayout(vl) => {
                self.set_viewport_layout(cx, vl);
                return;
            }
            RibbonAction::ToggleCodexPane => {
                if let Some(st) = self.state.as_mut() {
                    st.agent_open = !st.agent_open;
                    if !st.agent_open && st.maximized_pane == Some(PaneId::CodexPane) {
                        st.maximized_pane = None;
                    }
                }
                self.sync_ui(cx);
                return;
            }
            RibbonAction::ToggleBottomDrawer => {
                if let Some(st) = self.state.as_mut() { st.drawer_open = !st.drawer_open; }
                self.sync_ui(cx);
                return;
            }
            RibbonAction::ToggleProofStrip => {
                if let Some(st) = self.state.as_mut() {
                    st.layout.proof_strip_visible = !st.layout.proof_strip_visible;
                    st.dirty = true;
                }
                self.sync_ui(cx);
                return;
            }
            RibbonAction::ToggleLang => {
                self.toggle_ui_lang(cx);
                return;
            }
            RibbonAction::ToggleTheme => {
                self.toggle_ui_theme(cx);
                return;
            }
            RibbonAction::OpenCmdK => {
                if let Some(st) = self.state.as_mut() { st.cmdk_open = !st.cmdk_open; }
                self.sync_ui(cx);
                return;
            }
            RibbonAction::OpenHelp => {
                if let Some(st) = self.state.as_mut() {
                    st.help_modal_open = !st.help_modal_open;
                    st.hover_hint = None;
                }
                self.sync_ui(cx);
                return;
            }
            RibbonAction::OpenSetup => {
                if let Some(st) = self.state.as_mut() { st.onboarding_open = true; }
                self.sync_ui(cx);
                return;
            }
            RibbonAction::ResetLayout => {
                if let Some(st) = self.state.as_mut() {
                    st.layout.ribbon_collapsed = false;
                    st.layout.proof_strip_visible = true;
                    st.viewport_layout = ViewportLayout::Focus1Up;
                    st.doc_tab = DocTab::PhysicalTwin;
                    st.inspector_open = false;
                    st.agent_open = false;
                    st.drawer_open = false;
                    st.maximized_pane = None;
                    st.status_banner = tr(st.layout.lang, "Reset to Canvas-First 1-Up Focus Workbench", "已重置为画布优先 1-Up 专注工作台").into();
                }
                self.sync_ui(cx);
                return;
            }
        }

        // ── 1a. Left & Right 44px Collapsible Edge Tool Rails ──
        if self.ui.button(cx, ids!(r_l_tree)).clicked(actions) {
            if let Some(st) = self.state.as_mut() { st.inspector_open = !st.inspector_open; }
            self.sync_ui(cx);
            return;
        }
        if self.ui.button(cx, ids!(r_l_gates)).clicked(actions) {
            if let Some(st) = self.state.as_mut() {
                if st.drawer_open && st.drawer_tab == DrawerTab::Constraints8 {
                    st.drawer_open = false;
                } else {
                    st.drawer_open = true;
                    st.drawer_tab = DrawerTab::Constraints8;
                }
            }
            self.sync_ui(cx);
            return;
        }
        if self.ui.button(cx, ids!(r_l_diff)).clicked(actions) {
            if let Some(st) = self.state.as_mut() {
                st.maximized_pane = if st.maximized_pane == Some(PaneId::DiffMatrix) {
                    None
                } else {
                    Some(PaneId::DiffMatrix)
                };
            }
            self.sync_ui(cx);
            return;
        }
        if self.ui.button(cx, ids!(r_l_cfg)).clicked(actions) {
            if let Some(st) = self.state.as_mut() {
                st.available_config_files = Self::named_paths(list_config_files(&st.projects_dir));
                st.config_modal_feedback = None;
                st.workspace_modal_tab = 3;
                st.workspace_modal_open = true;
            }
            self.sync_ui(cx);
            return;
        }
        if self.ui.button(cx, ids!(r_r_ai)).clicked(actions) {
            if let Some(st) = self.state.as_mut() {
                st.agent_open = !st.agent_open;
                if !st.agent_open && st.maximized_pane == Some(PaneId::CodexPane) {
                    st.maximized_pane = None;
                }
            }
            self.sync_ui(cx);
            return;
        }
        if self.ui.button(cx, ids!(r_r_diag)).clicked(actions) {
            let has_fail = self.state.as_ref().map(|s| s.sol.pass_count < 8).unwrap_or(false);
            if has_fail {
                let prompt = self
                    .state
                    .as_ref()
                    .map(|st| build_diagnose_fix_prompt(st.layout.lang, &st.params, &st.sol))
                    .unwrap_or_default();
                if let Some(st) = self.state.as_mut() {
                    st.agent_open = true;
                }
                if !prompt.is_empty() {
                    self.send_codex_prompt(cx, prompt);
                } else {
                    self.sync_ui(cx);
                }
            } else {
                if let Some(st) = self.state.as_mut() {
                    st.drawer_open = !(st.drawer_open && st.drawer_tab == DrawerTab::Constraints8);
                    st.drawer_tab = DrawerTab::Constraints8;
                }
                self.sync_ui(cx);
            }
            return;
        }
        if self.ui.button(cx, ids!(r_r_wave)).clicked(actions) {
            self.open_2up_scope_codebug(cx);
            return;
        }

        // ── 1b. Document Tab Bar + 1-Up / 2-Up / 4-Up / Zen Switcher + Status Dock Launchers ──
        for (bid, dt) in [
            (ids!(dt_twin), DocTab::PhysicalTwin),
            (ids!(dt_pareto), DocTab::ParetoDse),
            (ids!(dt_spice), DocTab::SpiceBitline),
            (ids!(dt_pdn), DocTab::PdnWarpage),
            (ids!(dt_ber), DocTab::BerEcc),
            (ids!(dt_scope), DocTab::MixedScope),
            (ids!(dt_signoff), DocTab::SignoffPack),
        ] {
            if self.ui.button(cx, bid).clicked(actions) {
                self.open_doc_tab(cx, dt);
                return;
            }
        }
        if self.ui.button(cx, ids!(btn_restore_max)).clicked(actions) {
            if let Some(st) = self.state.as_mut() { st.maximized_pane = None; }
            self.sync_ui(cx);
            return;
        }
        if self.ui.button(cx, ids!(btn_pair_tab)).clicked(actions) {
            if let Some(st) = self.state.as_mut() {
                st.secondary_doc_tab = DocTab::next_pair_excluding(st.doc_tab, st.secondary_doc_tab);
                st.layout.secondary_doc_tab = st.secondary_doc_tab.code().into();
                if st.secondary_doc_tab == DocTab::MixedScope {
                    Self::ensure_scope_loaded(st);
                } else if st.secondary_doc_tab == DocTab::SignoffPack {
                    Self::refresh_signoff_preview(st, false);
                }
            }
            self.sync_ui(cx);
            return;
        }
        if self.ui.button(cx, ids!(btn_split_dir)).clicked(actions) {
            if let Some(st) = self.state.as_mut() {
                st.layout.split_2up_vertical = !st.layout.split_2up_vertical;
                st.dirty = true;
            }
            self.sync_ui(cx);
            return;
        }
        if self.ui.button(cx, ids!(vl_focus)).clicked(actions) {
            self.set_viewport_layout(cx, ViewportLayout::Focus1Up);
            return;
        }
        if self.ui.button(cx, ids!(vl_2up)).clicked(actions) {
            self.set_viewport_layout(cx, ViewportLayout::Split2Up);
            return;
        }
        if self.ui.button(cx, ids!(vl_4up)).clicked(actions) {
            self.set_viewport_layout(cx, ViewportLayout::Overview4Up);
            return;
        }
        if self.ui.button(cx, ids!(vl_zen)).clicked(actions) {
            self.set_viewport_layout(cx, ViewportLayout::Zen);
            return;
        }
        if self.ui.button(cx, ids!(btn_exit_zen)).clicked(actions) {
            self.set_viewport_layout(cx, ViewportLayout::Focus1Up);
            return;
        }
        for (bid, tab) in [
            (ids!(sb_tc), DrawerTab::TimeCursor40L),
            (ids!(sb_gates), DrawerTab::Constraints8),
            (ids!(sb_solv), DrawerTab::SolversTier012),
        ] {
            if self.ui.button(cx, bid).clicked(actions) {
                if let Some(st) = self.state.as_mut() {
                    if st.drawer_open && st.drawer_tab == tab {
                        st.drawer_open = false;
                    } else {
                        st.drawer_open = true;
                        st.drawer_tab = tab;
                    }
                }
                self.sync_ui(cx);
                return;
            }
        }

        // ── 1c. All 8 Proof Strip GateChips Wired for Bidirectional Cross-Probing (P1-02 / G4.2)! ──
        let gate_btns = [
            (ids!(g_cap), 1u8), (ids!(g_5fps), 2), (ids!(g_ttft), 3), (ids!(g_ecc), 4),
            (ids!(g_dt), 5), (ids!(g_ir), 6), (ids!(g_bow), 7), (ids!(g_bom), 8),
        ];
        for (bid, gid) in gate_btns {
            if self.ui.button(cx, bid).clicked(actions) {
                self.cross_probe_gate(cx, gid);
                return;
            }
        }

        // ── 2. Collapsible Parameter Hierarchy Tree Actions (G3.1) ──
        match self.ui.param_tree(cx, ids!(param_tree)).action(actions) {
            ParamTreeAction::None => {}
            ParamTreeAction::HideInspector => {
                if let Some(st) = self.state.as_mut() { st.inspector_open = false; }
                self.sync_ui(cx);
                return;
            }
            ParamTreeAction::OpenModelModal => {
                if let Some(st) = self.state.as_mut() {
                    st.available_model_files = Self::named_paths(list_model_files(&st.projects_dir));
                    st.workspace_modal_tab = 1;
                    st.workspace_modal_open = true;
                }
                self.sync_ui(cx);
                return;
            }
            ParamTreeAction::ToggleNode(idx) => {
                if let Some(st) = self.state.as_mut() {
                    if idx < st.tree_expanded.len() { st.tree_expanded[idx] = !st.tree_expanded[idx]; }
                }
                self.sync_ui(cx);
                return;
            }
            ParamTreeAction::ExpandAll => {
                if let Some(st) = self.state.as_mut() { st.tree_expanded = [true; 9]; }
                self.sync_ui(cx);
                return;
            }
            ParamTreeAction::CollapseAll => {
                if let Some(st) = self.state.as_mut() { st.tree_expanded = [false; 9]; }
                self.sync_ui(cx);
                return;
            }
            ParamTreeAction::SearchChanged(q) => {
                if let Some(st) = self.state.as_mut() { st.param_search = q; }
                self.sync_ui(cx);
                return;
            }
            ParamTreeAction::SetQuant(q) => {
                self.push_undo_snapshot(&format!("Quant {}", q.code()));
                if let Some(st) = self.state.as_mut() { st.params.quant = q; }
                self.recompute_after_param_change(cx, false, true);
                return;
            }
            ParamTreeAction::SetStack(s) => {
                self.push_undo_snapshot(&format!("Stack {}", s.code()));
                if let Some(st) = self.state.as_mut() {
                    st.params.stack = s;
                    st.params.stack_layers_override = None;
                }
                self.recompute_after_param_change(cx, false, true);
                return;
            }
            ParamTreeAction::SetCustomStack { layers, quadrants } => {
                let h_lbl = layers.map(|h| format!("{h}H")).unwrap_or_else(|| "Custom".into());
                self.push_undo_snapshot(&format!("Stack {quadrants}×{h_lbl}"));
                if let Some(st) = self.state.as_mut() {
                    st.params.stack_layers_override = layers;
                    st.params.rom_quadrants = quadrants.clamp(1, 4);
                    st.status_banner = format!(
                        "Updated 3D ROM stack to {}×{} ({} dies)",
                        st.params.effective_rom_quadrants(),
                        st.params.effective_stack_code(),
                        st.params.effective_n_dies()
                    );
                }
                self.recompute_after_param_change(cx, true, true);
                return;
            }
            ParamTreeAction::SetBeol(b) => {
                self.push_undo_snapshot(&format!("BEOL {}", b.code()));
                if let Some(st) = self.state.as_mut() { st.params.beol = b; }
                self.recompute_after_param_change(cx, true, true);
                return;
            }
            ParamTreeAction::SetViaOnly(v) => {
                self.push_undo_snapshot(if v { "Via-Only Mask" } else { "Multi-Metal Mask" });
                if let Some(st) = self.state.as_mut() { st.params.via_only_rom = v; }
                self.recompute_after_param_change(cx, true, true);
                return;
            }
            ParamTreeAction::SetLogicNode(node) => {
                self.push_undo_snapshot(&format!("Base Logic {}", node.code()));
                if let Some(st) = self.state.as_mut() {
                    st.params.logic_node = node;
                    st.status_banner = format!(
                        "Switched Base Logic Die to {} (Vdd_nom {:.2}V, wafer ${:.0})",
                        node.code(),
                        node.vdd_nom_v(),
                        st.params.effective_logic_wafer_usd()
                    );
                }
                self.recompute_after_param_change(cx, true, true);
                return;
            }
            ParamTreeAction::SetBaseArea(a) => {
                self.push_undo_snapshot(&format!("Base Area {a}mm²"));
                if let Some(st) = self.state.as_mut() { st.params.base_area_mm2 = a; }
                self.recompute_after_param_change(cx, true, true);
                return;
            }
            ParamTreeAction::SetMac(m) => {
                self.push_undo_snapshot(&format!("MAC {}", m.code()));
                if let Some(st) = self.state.as_mut() {
                    st.params.mac = m;
                    st.params.mac_count_override = None;
                }
                self.recompute_after_param_change(cx, false, true);
                return;
            }
            ParamTreeAction::SetCustomCompute { macs, clock_mhz } => {
                self.push_undo_snapshot(&format!("Compute {clock_mhz:.0}MHz"));
                if let Some(st) = self.state.as_mut() {
                    st.params.mac_count_override = macs;
                    st.params.clock_mhz = clock_mhz;
                }
                self.recompute_after_param_change(cx, true, true);
                return;
            }
            ParamTreeAction::SetMemoryHierarchy(mem) => {
                let (fr, fd, fs) = mem.normalized_weight_fractions();
                self.push_undo_snapshot(&format!(
                    "Memory {:.0}/{:.0}/{:.0}% · {}M SRAM",
                    fr * 100.0,
                    fd * 100.0,
                    fs * 100.0,
                    mem.sram_mb
                ));
                if let Some(st) = self.state.as_mut() {
                    st.params.memory = mem;
                    st.status_banner = format!(
                        "Memory Hierarchy: {:.0}% ROM / {:.0}% SDRAM ({}GB@{:.0}GB/s) / {:.0}% SSD ({}GB) · {}MiB SRAM",
                        fr * 100.0,
                        fd * 100.0,
                        st.params.memory.sdram_gb,
                        st.params.memory.sdram_bw_gbs,
                        fs * 100.0,
                        st.params.memory.ssd_gb,
                        st.params.memory.sram_mb
                    );
                }
                self.recompute_after_param_change(cx, true, true);
                return;
            }
            ParamTreeAction::SetFps(f) => {
                self.push_undo_snapshot(&format!("Skydive {}", f.code()));
                if let Some(st) = self.state.as_mut() { st.params.skydive = f; }
                self.recompute_after_param_change(cx, true, true);
                return;
            }
            ParamTreeAction::SetContext(c) => {
                self.push_undo_snapshot(&format!("Context {}", c.code()));
                if let Some(st) = self.state.as_mut() { st.params.context = c; }
                self.recompute_after_param_change(cx, false, true);
                return;
            }
            ParamTreeAction::ToggleMtp => {
                self.push_undo_snapshot("Toggle MTP");
                if let Some(st) = self.state.as_mut() { st.params.mtp_enabled = !st.params.mtp_enabled; }
                self.recompute_after_param_change(cx, false, true);
                return;
            }
            ParamTreeAction::SetEcc(e) => {
                self.push_undo_snapshot(&format!("ECC {}", e.code()));
                if let Some(st) = self.state.as_mut() { st.params.ecc = e; }
                self.recompute_after_param_change(cx, true, true);
                return;
            }
            ParamTreeAction::SetTsv(t) => {
                self.push_undo_snapshot(&format!("TSV {}", t.code()));
                if let Some(st) = self.state.as_mut() { st.params.tsv = t; }
                self.recompute_after_param_change(cx, false, true);
                return;
            }
            ParamTreeAction::ToggleUep => {
                self.push_undo_snapshot("Toggle UEP");
                if let Some(st) = self.state.as_mut() {
                    st.params.uep = if st.params.uep == UepPlacement::CoolSramPerimeter {
                        UepPlacement::OverMacCore
                    } else {
                        UepPlacement::CoolSramPerimeter
                    };
                }
                self.recompute_after_param_change(cx, false, true);
                return;
            }
            ParamTreeAction::SetCorner(c) => {
                self.push_undo_snapshot(&format!("Corner {}", c.code()));
                if let Some(st) = self.state.as_mut() {
                    st.params.corner = c;
                    st.params.t_sink_override_c = None;
                    st.params.vdd_override_v = None;
                }
                self.recompute_after_param_change(cx, false, true);
                return;
            }
            ParamTreeAction::SetCustomPvt { t_sink, vdd } => {
                self.push_undo_snapshot("Custom PVT");
                if let Some(st) = self.state.as_mut() {
                    st.params.t_sink_override_c = t_sink;
                    st.params.vdd_override_v = vdd;
                }
                self.recompute_after_param_change(cx, false, true);
                return;
            }
            ParamTreeAction::SetVolume(v) => {
                self.push_undo_snapshot(&format!("Volume {}", v.code()));
                if let Some(st) = self.state.as_mut() {
                    st.params.volume = v;
                    st.params.volume_override = None;
                }
                self.recompute_after_param_change(cx, true, true);
                return;
            }
            ParamTreeAction::SetCustomVolume(v) => {
                self.push_undo_snapshot("Custom Volume");
                if let Some(st) = self.state.as_mut() { st.params.volume_override = v; }
                self.recompute_after_param_change(cx, true, true);
                return;
            }
            ParamTreeAction::SetBonding(b) => {
                self.push_undo_snapshot(&format!("Bonding {}", b.code()));
                if let Some(st) = self.state.as_mut() { st.params.bonding = b; }
                self.recompute_after_param_change(cx, true, true);
                return;
            }
            ParamTreeAction::SetCostModel(cost) => {
                self.push_undo_snapshot("Update Live BOM Price Sheet");
                if let Some(st) = self.state.as_mut() {
                    st.params.cost = cost;
                    st.status_banner = format!(
                        "Updated Live BOM Prices (FX {:.3}, Logic ${:.0}, ROM ${:.0}, RAM ${:.2}/GB, SSD ${:.3}/GB)",
                        st.params.cost.fx_rmb_per_usd,
                        st.params.effective_logic_wafer_usd(),
                        st.params.effective_rom_wafer_usd(),
                        st.params.cost.sdram_usd_per_gb,
                        st.params.cost.ssd_usd_per_gb
                    );
                }
                self.recompute_after_param_change(cx, true, true);
                return;
            }
            ParamTreeAction::ResetCostModel => {
                self.push_undo_snapshot("Reset BOM Price Sheet");
                if let Some(st) = self.state.as_mut() {
                    st.params.cost = CostModelSpec::default();
                    st.status_banner = "Reset foundry & BOM price sheet to PDK defaults".into();
                }
                self.recompute_after_param_change(cx, true, true);
                return;
            }
            ParamTreeAction::ApplyConstraints(lim) => {
                self.push_undo_snapshot("Custom Gate Limits");
                if let Some(st) = self.state.as_mut() {
                    st.params.constraints = lim;
                    st.status_banner = tr(
                        st.layout.lang,
                        "Updated 8-gate design specification limits & re-evaluated physics",
                        "已更新 8 项设计门限约束并重新求解物理场",
                    ).into();
                }
                self.recompute_after_param_change(cx, true, true);
                return;
            }
            ParamTreeAction::CycleSweepXAxis => {
                if let Some(st) = self.state.as_mut() {
                    let mut nx = next_pareto_axis(st.sweep_config.x_axis);
                    if nx == st.sweep_config.y_axis {
                        nx = next_pareto_axis(nx);
                    }
                    st.sweep_config.x_axis = nx;
                }
                self.recompute_after_param_change(cx, true, true);
                return;
            }
            ParamTreeAction::CycleSweepYAxis => {
                if let Some(st) = self.state.as_mut() {
                    let mut ny = next_pareto_axis(st.sweep_config.y_axis);
                    if ny == st.sweep_config.x_axis {
                        ny = next_pareto_axis(ny);
                    }
                    st.sweep_config.y_axis = ny;
                }
                self.recompute_after_param_change(cx, true, true);
                return;
            }
            ParamTreeAction::ToggleSweepStack(sh) => {
                if let Some(st) = self.state.as_mut() {
                    if let Some(pos) = st.sweep_config.stacks.iter().position(|&x| x == sh) {
                        if st.sweep_config.stacks.len() > 1 {
                            st.sweep_config.stacks.remove(pos);
                        }
                    } else {
                        st.sweep_config.stacks.push(sh);
                    }
                }
                self.recompute_after_param_change(cx, true, true);
                return;
            }
            ParamTreeAction::RunCustomSweep => {
                if let Some(st) = self.state.as_mut() {
                    st.perspective = Perspective::Explore;
                    st.status_banner = format!(
                        "Ran custom Pareto sweep ({} vs {})",
                        st.sweep_config.y_axis.short(),
                        st.sweep_config.x_axis.short()
                    );
                }
                self.recompute_after_param_change(cx, true, false);
                return;
            }
            ParamTreeAction::LoadV1Baseline => {
                self.push_undo_snapshot("Load V1-6H");
                if let Some(st) = self.state.as_mut() {
                    let m = st.params.model.clone();
                    st.active_branch = "v1-draft".into();
                    st.params = DesignParams::baseline_v1_6h();
                    st.params.model = m;
                }
                self.recompute_after_param_change(cx, false, true);
                return;
            }
            ParamTreeAction::LoadCand01 => {
                self.push_undo_snapshot("Load cand-01");
                if let Some(st) = self.state.as_mut() {
                    let m = st.params.model.clone();
                    st.active_branch = "cand-01".into();
                    st.params = DesignParams::candidate_v2_4h();
                    st.params.model = m;
                }
                self.recompute_after_param_change(cx, false, true);
                return;
            }
        }

        // ── 3. Contextual Mixed-Signal Scope Toolbar Actions ──
        if self.ui.button(cx, ids!(btn_scope_open)).clicked(actions) {
            self.open_vcd_file_picker(cx);
            return;
        }
        if self.ui.button(cx, ids!(btn_scope_run)).clicked(actions) {
            self.run_scope_sim_now(cx);
            return;
        }
        if let Some(st) = self.state.as_mut() {
            let mut sc_dirty = false;
            if self.ui.button(cx, ids!(sc_f_all)).clicked(actions) { st.scope_filter = ScopeFilter::All; st.scope_scroll_y = 0.0; sc_dirty = true; }
            if self.ui.button(cx, ids!(sc_f_dig)).clicked(actions) { st.scope_filter = ScopeFilter::DigitalOnly; st.scope_scroll_y = 0.0; sc_dirty = true; }
            if self.ui.button(cx, ids!(sc_f_ana)).clicked(actions) { st.scope_filter = ScopeFilter::AnalogOnly; st.scope_scroll_y = 0.0; sc_dirty = true; }
            if self.ui.button(cx, ids!(sc_f_err)).clicked(actions) { st.scope_filter = ScopeFilter::ErrorsOnly; st.scope_scroll_y = 0.0; sc_dirty = true; }
            if self.ui.button(cx, ids!(sc_radix)).clicked(actions) { st.scope_radix = st.scope_radix.next(); sc_dirty = true; }
            if self.ui.button(cx, ids!(sc_prev_edge)).clicked(actions) {
                if let Some((ch_id, nt, t_end)) = st.scope_session.as_ref().and_then(|sess| {
                    let ch = sess.channels.get(st.scope_selected_ch)?;
                    Some((ch.id.clone(), ch.find_prev_edge(st.scope_cursor_a_ns)?, sess.t_end_ns))
                }) {
                    st.scope_cursor_a_ns = nt;
                    let span = (st.scope_t_hi_ns - st.scope_t_lo_ns).max(1.0);
                    if nt < st.scope_t_lo_ns || nt > st.scope_t_hi_ns {
                        st.scope_t_lo_ns = (nt - span * 0.35).clamp(0.0, (t_end - span).max(0.0));
                        st.scope_t_hi_ns = (st.scope_t_lo_ns + span).min(t_end);
                    }
                    st.status_banner = if st.layout.lang.is_zh() {
                        format!("游标 A 已吸附到 `{}` 上一跳变沿 @ {:.2}ns", ch_id, nt)
                    } else {
                        format!("Snapped Cursor A to prev edge on `{}` @ {:.2}ns", ch_id, nt)
                    };
                    Self::sync_scope_cross_probe(st, true);
                    sc_dirty = true;
                }
            }
            if self.ui.button(cx, ids!(sc_next_edge)).clicked(actions) {
                if let Some((ch_id, nt, t_end)) = st.scope_session.as_ref().and_then(|sess| {
                    let ch = sess.channels.get(st.scope_selected_ch)?;
                    Some((ch.id.clone(), ch.find_next_edge(st.scope_cursor_a_ns)?, sess.t_end_ns))
                }) {
                    st.scope_cursor_a_ns = nt;
                    let span = (st.scope_t_hi_ns - st.scope_t_lo_ns).max(1.0);
                    if nt < st.scope_t_lo_ns || nt > st.scope_t_hi_ns {
                        st.scope_t_lo_ns = (nt - span * 0.35).clamp(0.0, (t_end - span).max(0.0));
                        st.scope_t_hi_ns = (st.scope_t_lo_ns + span).min(t_end);
                    }
                    st.status_banner = if st.layout.lang.is_zh() {
                        format!("游标 A 已吸附到 `{}` 下一跳变沿 @ {:.2}ns", ch_id, nt)
                    } else {
                        format!("Snapped Cursor A to next edge on `{}` @ {:.2}ns", ch_id, nt)
                    };
                    Self::sync_scope_cross_probe(st, true);
                    sc_dirty = true;
                }
            }
            if self.ui.button(cx, ids!(sc_zm_in)).clicked(actions) {
                if let Some(sess) = &st.scope_session {
                    let tend = sess.t_end_ns.max(1.0);
                    let mid = (st.scope_t_lo_ns + st.scope_t_hi_ns) * 0.5;
                    let nspan = ((st.scope_t_hi_ns - st.scope_t_lo_ns) / 1.5).clamp((tend / 32.0).max(1.2), tend);
                    st.scope_t_lo_ns = (mid - nspan * 0.5).clamp(0.0, (tend - nspan).max(0.0));
                    st.scope_t_hi_ns = (st.scope_t_lo_ns + nspan).min(tend);
                    sc_dirty = true;
                }
            }
            if self.ui.button(cx, ids!(sc_zm_out)).clicked(actions) {
                if let Some(sess) = &st.scope_session {
                    let tend = sess.t_end_ns.max(1.0);
                    let mid = (st.scope_t_lo_ns + st.scope_t_hi_ns) * 0.5;
                    let nspan = ((st.scope_t_hi_ns - st.scope_t_lo_ns) * 1.5).clamp(1.2, tend);
                    st.scope_t_lo_ns = (mid - nspan * 0.5).clamp(0.0, (tend - nspan).max(0.0));
                    st.scope_t_hi_ns = (st.scope_t_lo_ns + nspan).min(tend);
                    sc_dirty = true;
                }
            }
            if self.ui.button(cx, ids!(sc_fit)).clicked(actions) {
                if let Some(sess) = &st.scope_session {
                    st.scope_t_lo_ns = 0.0;
                    st.scope_t_hi_ns = sess.t_end_ns.max(1.0);
                    sc_dirty = true;
                }
            }
            if sc_dirty {
                self.sync_ui(cx);
                return;
            }
        }

        // ── 4. EdaCanvas (Main + Docked Scope) & BottomDrawer Actions ──
        let canvas_act = match self.ui.eda_canvas(cx, ids!(eda_canvas)).action(actions) {
            EdaCanvasAction::None => self.ui.eda_canvas(cx, ids!(scope_canvas)).action(actions),
            other => other,
        };
        match canvas_act {
            EdaCanvasAction::None => {}
            EdaCanvasAction::SelectParetoDesign(p, id) => {
                self.push_undo_snapshot(&format!("Pareto {id}"));
                if let Some(st) = self.state.as_mut() {
                    st.active_branch = format!("pareto:{id}");
                    st.params = p;
                    st.status_banner = if st.layout.lang.is_zh() {
                        format!("已交叉定位帕累托方案 `{id}` — 实时物理场与 3D 孪生体已更新")
                    } else {
                        format!("Cross-probed Pareto design `{id}` — Tier-0 & 3D Twin updated")
                    };
                }
                self.recompute_after_param_change(cx, false, true);
                return;
            }
            EdaCanvasAction::ProbeCell { x, y, block } => {
                if let Some(st) = self.state.as_mut() {
                    st.probe_cell = (x, y);
                    st.selected_block = block.clone();
                    if let Some(b) = block {
                        st.status_banner = if st.layout.lang.is_zh() {
                            format!("已选中底层逻辑模块 `{b}` · 坐标格 ({x},{y})")
                        } else {
                            format!("Selected Base Logic Block `{b}` at cell ({x},{y})")
                        };
                    }
                }
                self.sync_ui(cx);
                return;
            }
            EdaCanvasAction::OrbitChanged(yaw, pitch) => {
                if let Some(st) = self.state.as_mut() {
                    st.orbit_yaw = yaw;
                    st.orbit_pitch = pitch;
                }
                self.sync_ui(cx);
                return;
            }
            EdaCanvasAction::Camera2DChanged { zoom, pan_x, pan_y } => {
                if let Some(st) = self.state.as_mut() {
                    st.zoom = zoom.clamp(0.5, 20.0);
                    st.pan_2d = (pan_x, pan_y);
                }
                self.sync_ui(cx);
                return;
            }
            EdaCanvasAction::ZoomChanged(z) => {
                if let Some(st) = self.state.as_mut() { st.zoom = z; }
                self.sync_ui(cx);
                return;
            }
            EdaCanvasAction::RulerUpdated(pts) => {
                if let Some(st) = self.state.as_mut() {
                    st.ruler_pts = pts;
                    if let Some(((x0, y0), (x1, y1))) = pts {
                        let d = ((x1 - x0).powi(2) + (y1 - y0).powi(2)).sqrt();
                        st.status_banner = if st.layout.lang.is_zh() {
                            format!("2D 标尺测量：距离 d={d:.2} mm ({:.0} µm) · Δx={:.2} mm · Δy={:.2} mm", d * 1000.0, (x1 - x0).abs(), (y1 - y0).abs())
                        } else {
                            format!("2D Ruler: d={d:.2} mm ({:.0} µm) · Δx={:.2} mm · Δy={:.2} mm", d * 1000.0, (x1 - x0).abs(), (y1 - y0).abs())
                        };
                    }
                }
                self.sync_ui(cx);
                return;
            }
            EdaCanvasAction::UpdateInternalSplit { kind, frac } => {
                if let Some(st) = self.state.as_mut() {
                    match kind {
                        InternalSplitKind::ExploreX => st.layout.explore_split_x = frac,
                        InternalSplitKind::ExploreY => st.layout.explore_split_y = frac,
                        InternalSplitKind::VerifyX => st.layout.verify_split_x = frac,
                        InternalSplitKind::VerifyY => st.layout.verify_split_y = frac,
                        InternalSplitKind::Split2UpX | InternalSplitKind::Split2UpY => {
                            st.layout.split_2up_ratio = frac;
                        }
                        InternalSplitKind::ScopeX => {}
                    }
                    st.dirty = true;
                }
                self.sync_ui(cx);
                return;
            }
            EdaCanvasAction::ResetInternalSplit(kind) => {
                if let Some(st) = self.state.as_mut() {
                    match kind {
                        InternalSplitKind::ExploreX => st.layout.explore_split_x = 0.46,
                        InternalSplitKind::ExploreY => st.layout.explore_split_y = 0.59,
                        InternalSplitKind::VerifyX => st.layout.verify_split_x = 0.50,
                        InternalSplitKind::VerifyY => st.layout.verify_split_y = 0.50,
                        InternalSplitKind::Split2UpX | InternalSplitKind::Split2UpY => {
                            st.layout.split_2up_ratio = 0.50;
                        }
                        InternalSplitKind::ScopeX => st.scope_sig_w = 248.0,
                    }
                }
                self.sync_ui(cx);
                return;
            }
            EdaCanvasAction::SelectDieZ(z) => {
                if let Some(st) = self.state.as_mut() {
                    st.die_z = z.min(st.params.effective_stack_layers());
                    st.status_banner = if st.die_z == 0 {
                        tr(st.layout.lang, "Selected Base Logic Die (Z=0)", "已切换至底层计算芯片 (Z=0)").into()
                    } else {
                        format!("Selected 3D ROM Tier D{} (Z={})", st.die_z - 1, st.die_z)
                    };
                }
                self.sync_ui(cx);
                return;
            }
            EdaCanvasAction::ToggleMaximize(pane) => {
                if let Some(st) = self.state.as_mut() {
                    st.maximized_pane = if st.maximized_pane == Some(pane) { None } else { Some(pane) };
                }
                self.sync_ui(cx);
                return;
            }
            EdaCanvasAction::SpiceCursorsChanged(a, b) => {
                if let Some(st) = self.state.as_mut() {
                    st.spice_cursor_a_ns = a;
                    st.spice_cursor_b_ns = b;
                }
                self.sync_ui(cx);
                return;
            }
            EdaCanvasAction::InspectArtifact(idx) => {
                let inline_signoff = self.state.as_ref().map(|s| {
                    s.doc_tab == DocTab::SignoffPack && s.viewport_layout != ViewportLayout::Overview4Up
                }).unwrap_or(false);
                if inline_signoff {
                    if let Some(st) = self.state.as_mut() {
                        st.selected_signoff_idx = idx.min(9);
                        Self::refresh_signoff_preview(st, true);
                    }
                    self.sync_ui(cx);
                } else {
                    self.open_artifact_inspector(cx, idx);
                }
                return;
            }
            EdaCanvasAction::ScopeCursorsChanged(a, b) => {
                if let Some(st) = self.state.as_mut() {
                    st.scope_cursor_a_ns = a;
                    st.scope_cursor_b_ns = b;
                    Self::sync_scope_cross_probe(st, true);
                }
                self.sync_ui(cx);
                return;
            }
            EdaCanvasAction::ScopeWindowChanged(lo, hi) => {
                if let Some(st) = self.state.as_mut() {
                    st.scope_t_lo_ns = lo;
                    st.scope_t_hi_ns = hi;
                }
                self.sync_ui(cx);
                return;
            }
            EdaCanvasAction::ScopeSelectChannel(ci) => {
                if let Some(st) = self.state.as_mut() {
                    st.scope_selected_ch = ci;
                    if let Some(ch) = st.scope_session.as_ref().and_then(|s| s.channels.get(ci)) {
                        st.status_banner = if st.layout.lang.is_zh() {
                            format!("示波器选中信号：{}（按 ←/→ 跳转信号跳变沿）", ch.full_path)
                        } else {
                            format!("Scope Signal: {} (use ←/→ to jump edges)", ch.full_path)
                        };
                    }
                }
                self.sync_ui(cx);
                return;
            }
            EdaCanvasAction::ScopeToggleGroup(gi) => {
                if let Some(st) = self.state.as_mut() {
                    if gi < 3 {
                        st.scope_groups_open[gi] = !st.scope_groups_open[gi];
                    }
                }
                self.sync_ui(cx);
                return;
            }
            EdaCanvasAction::ScopeResizeSigPane(w) => {
                if let Some(st) = self.state.as_mut() {
                    st.scope_sig_w = w;
                }
                self.sync_ui(cx);
                return;
            }
            EdaCanvasAction::ScopeScrollY(y) => {
                if let Some(st) = self.state.as_mut() {
                    st.scope_scroll_y = y;
                }
                self.sync_ui(cx);
                return;
            }
        }

        match self.ui.bottom_drawer(cx, ids!(bottom_drawer)).action(actions) {
            BottomDrawerAction::None => {}
            BottomDrawerAction::SelectTab(tab) => {
                if let Some(st) = self.state.as_mut() {
                    st.drawer_open = true;
                    st.drawer_tab = tab;
                    if tab == DrawerTab::ScopeVcd {
                        if st.maximized_pane == Some(PaneId::BottomDrawer) {
                            st.maximized_pane = Some(PaneId::ScopeWaveform);
                        }
                        Self::sync_scope_cross_probe(st, false);
                    } else if st.maximized_pane == Some(PaneId::ScopeWaveform) {
                        st.maximized_pane = Some(PaneId::BottomDrawer);
                    }
                }
                self.sync_ui(cx);
                return;
            }
            BottomDrawerAction::ToggleCollapse => {
                if let Some(st) = self.state.as_mut() {
                    if matches!(st.maximized_pane, Some(PaneId::BottomDrawer | PaneId::ScopeWaveform)) {
                        st.maximized_pane = None;
                    } else {
                        st.drawer_open = !st.drawer_open;
                    }
                }
                self.sync_ui(cx);
                return;
            }
            BottomDrawerAction::ToggleMaximize => {
                if let Some(st) = self.state.as_mut() {
                    let target = if st.drawer_tab == DrawerTab::ScopeVcd {
                        PaneId::ScopeWaveform
                    } else {
                        PaneId::BottomDrawer
                    };
                    st.drawer_open = true;
                    st.maximized_pane = if st.maximized_pane == Some(target) {
                        None
                    } else {
                        Some(target)
                    };
                }
                self.sync_ui(cx);
                return;
            }
            BottomDrawerAction::ScrubTime(u) => {
                if let Some(st) = self.state.as_mut() { st.time_cursor = u; }
                self.sync_ui(cx);
                return;
            }
            BottomDrawerAction::SetTimeCursors(a, b) => {
                if let Some(st) = self.state.as_mut() {
                    st.tc_cursor_a = a;
                    st.tc_cursor_b = b;
                }
                self.sync_ui(cx);
                return;
            }
            BottomDrawerAction::CrossProbeGate(gid) => {
                self.cross_probe_gate(cx, gid);
                return;
            }
        }

        // ── 5. Workspace / Model / Profile Hub Modal Actions (G1.1 / G1.2 / G1.3) ──
        match self.ui.workspace_modal(cx, ids!(workspace_modal)).action(actions) {
            WorkspaceModalAction::None => {}
            WorkspaceModalAction::Close => {
                if let Some(st) = self.state.as_mut() { st.workspace_modal_open = false; }
                self.sync_ui(cx);
                return;
            }
            WorkspaceModalAction::SelectTab(t) => {
                if let Some(st) = self.state.as_mut() {
                    if t == 3 {
                        st.available_config_files = Self::named_paths(list_config_files(&st.projects_dir));
                        st.config_modal_feedback = None;
                    }
                    st.workspace_modal_tab = t;
                }
                self.sync_ui(cx);
                return;
            }
            WorkspaceModalAction::SaveProject => {
                self.save_current_workspace(cx, None);
                return;
            }
            WorkspaceModalAction::SaveProjectAs(name) => {
                self.save_current_workspace(cx, Some(name));
                return;
            }
            WorkspaceModalAction::NewProject(name) => {
                let clean = if name.trim().is_empty() {
                    "new_rom_study".to_string()
                } else {
                    sanitize_filename(&name)
                };
                if let Some(st) = self.state.as_mut() {
                    let m = ModelArchitectureSpec::qwen4_35b_a3b();
                    let base = DesignParams::baseline_v1_6h();
                    let cand = DesignParams::candidate_v2_4h();
                    st.project_name = clean;
                    st.project_path = None;
                    st.active_branch = "cand-01".into();
                    st.baseline_branch = "main".into();
                    st.branches.clear();
                    st.branches.insert("main".into(), base);
                    st.branches.insert("cand-01".into(), cand.clone());
                    st.params = cand;
                    st.params.model = m;
                    st.workspace_modal_open = false;
                    st.status_banner = format!("Created fresh workspace `{}`", st.project_name);
                }
                self.recompute_after_param_change(cx, true, true);
                return;
            }
            WorkspaceModalAction::OpenProject(path) => {
                self.open_workspace_file(cx, path);
                return;
            }
            WorkspaceModalAction::SelectBuiltinModel(id) => {
                if let Some(spec) = ModelArchitectureSpec::by_id(&id) {
                    self.apply_loaded_model(cx, spec);
                }
                return;
            }
            WorkspaceModalAction::ImportModelFile(path) => {
                match ModelArchitectureSpec::from_file(&path) {
                    Ok(spec) => self.apply_loaded_model(cx, spec),
                    Err(e) => {
                        if let Some(st) = self.state.as_mut() {
                            st.status_banner = format!("Model import error: {e}");
                        }
                        self.sync_ui(cx);
                    }
                }
                return;
            }
            WorkspaceModalAction::SaveProfile(name) => {
                self.push_undo_snapshot(&format!("Save profile {name}"));
                if let Some(st) = self.state.as_mut() {
                    let key = if name.trim().is_empty() {
                        format!("profile-{}", st.branches.len() + 1)
                    } else {
                        sanitize_filename(&name)
                    };
                    st.branches.insert(key.clone(), st.params.clone());
                    st.active_branch = key.clone();
                    st.status_banner = format!("Saved named parameter profile `{key}`");
                }
                self.recompute_after_param_change(cx, false, true);
                return;
            }
            WorkspaceModalAction::LoadProfile(name) => {
                self.push_undo_snapshot(&format!("Load profile {name}"));
                if let Some(st) = self.state.as_mut() {
                    if let Some(p) = st.branches.get(&name).cloned() {
                        st.active_branch = name.clone();
                        st.params = p;
                        st.workspace_modal_open = false;
                        st.status_banner = format!("Loaded parameter profile `{name}`");
                    }
                }
                self.recompute_after_param_change(cx, true, true);
                return;
            }
            WorkspaceModalAction::DeleteProfile(name) => {
                if let Some(st) = self.state.as_mut() {
                    if name != st.baseline_branch && name != st.active_branch {
                        st.branches.remove(&name);
                        st.dirty = true;
                        st.status_banner = format!("Deleted profile `{name}`");
                    }
                }
                self.sync_ui(cx);
                return;
            }
            WorkspaceModalAction::ExportProfileJson(name) => {
                if let Some(st) = self.state.as_mut() {
                    if let Some(p) = st.branches.get(&name).cloned() {
                        let out_p = st.projects_dir.join(format!("{}.romparam.json", sanitize_filename(&name)));
                        match save_profile_file(&out_p, &name, &p) {
                            Ok(_) => st.status_banner = format!("Exported `{name}` -> {}", out_p.display()),
                            Err(e) => st.status_banner = format!("Export error: {e}"),
                        }
                    }
                }
                self.sync_ui(cx);
                return;
            }
            WorkspaceModalAction::LoadConfigJson(raw_path) => {
                let (resolved, fallback, projects_dir) = {
                    let Some(st) = self.state.as_ref() else { return };
                    let p = if raw_path.is_absolute() {
                        raw_path
                    } else {
                        let in_cfg = st.projects_dir.join("configs").join(&raw_path);
                        if in_cfg.exists() {
                            in_cfg
                        } else {
                            let with_ext = st.projects_dir.join("configs").join(format!("{}.json", raw_path.display()));
                            if with_ext.exists() { with_ext } else { st.projects_dir.join(&raw_path) }
                        }
                    };
                    (p, st.params.clone(), st.projects_dir.clone())
                };
                match load_config_json(&resolved, &fallback, Some(&projects_dir)) {
                    Ok(loaded) => {
                        let fname = resolved
                            .file_name()
                            .and_then(|s| s.to_str())
                            .unwrap_or("config.json")
                            .to_string();
                        self.push_undo_snapshot(&format!("Load Config {fname}"));
                        if let Some(st) = self.state.as_mut() {
                            st.params = loaded;
                            Self::sync_model_across_branches(st);
                            st.last_config_json_path = Some(resolved.clone());
                            st.available_config_files = Self::named_paths(list_config_files(&st.projects_dir));
                            st.config_modal_feedback = None;
                            st.status_banner = format!(
                                "Loaded JSON config `{fname}` -> {}",
                                st.params.summary_tag()
                            );
                        }
                        self.recompute_after_param_change(cx, true, true);
                    }
                    Err(e) => {
                        if let Some(st) = self.state.as_mut() {
                            let msg = format!("⚠ Load JSON error: {e}");
                            st.config_modal_feedback = Some((true, msg.clone()));
                            st.status_banner = msg;
                        }
                        self.sync_ui(cx);
                    }
                }
                return;
            }
            WorkspaceModalAction::ApplyConfigParams { params: new_params, warnings } => {
                self.push_undo_snapshot("Apply Project Config Sheet");
                if let Some(st) = self.state.as_mut() {
                    st.params = *new_params;
                    Self::sync_model_across_branches(st);
                    if warnings.is_empty() {
                        st.config_modal_feedback = None;
                        st.status_banner = format!("Applied Project Config -> {}", st.params.summary_tag());
                    } else {
                        let msg = format!("⚠ Applied with warnings: {}", warnings.join(" · "));
                        st.config_modal_feedback = Some((true, msg.clone()));
                        st.status_banner = msg;
                    }
                }
                self.recompute_after_param_change(cx, true, true);
                return;
            }
            WorkspaceModalAction::SaveConfigJson { params, path_or_name, warnings } => {
                self.push_undo_snapshot("Apply & Save Config JSON");
                let out_path = {
                    let Some(st) = self.state.as_ref() else { return };
                    let trimmed = path_or_name.trim();
                    if trimmed.is_empty() {
                        st.projects_dir.join("configs").join(format!("{}.json", sanitize_filename(&st.project_name)))
                    } else {
                        let pb = PathBuf::from(trimmed);
                        if pb.is_absolute() {
                            pb
                        } else if trimmed.contains('/') {
                            st.projects_dir.join(pb)
                        } else {
                            let stem = sanitize_filename(trimmed.trim_end_matches(".json"));
                            st.projects_dir.join("configs").join(format!("{stem}.json"))
                        }
                    }
                };
                match save_config_json(&out_path, &params) {
                    Ok(()) => {
                        if let Some(st) = self.state.as_mut() {
                            st.params = *params;
                            Self::sync_model_across_branches(st);
                            st.last_config_json_path = Some(out_path.clone());
                            st.available_config_files = Self::named_paths(list_config_files(&st.projects_dir));
                            let fname = out_path.file_name().and_then(|s| s.to_str()).unwrap_or("config.json");
                            if warnings.is_empty() {
                                st.config_modal_feedback = Some((false, format!("✓ Saved `{fname}` & re-solved")));
                            } else {
                                st.config_modal_feedback = Some((true, format!("⚠ Saved `{fname}` (warnings: {})", warnings.join(" · "))));
                            }
                            st.status_banner = format!("Saved & applied Config JSON -> {}", out_path.display());
                        }
                        self.recompute_after_param_change(cx, true, true);
                    }
                    Err(e) => {
                        if let Some(st) = self.state.as_mut() {
                            let msg = format!("⚠ Save JSON error: {e}");
                            st.config_modal_feedback = Some((true, msg.clone()));
                            st.status_banner = msg;
                        }
                        self.sync_ui(cx);
                    }
                }
                return;
            }
            WorkspaceModalAction::ResetConfigDefaults => {
                self.push_undo_snapshot("Reset Config Defaults");
                if let Some(st) = self.state.as_mut() {
                    let m = st.params.model.clone();
                    st.params = DesignParams::candidate_v2_4h();
                    st.params.model = m;
                    Self::sync_model_across_branches(st);
                    st.config_modal_feedback = None;
                    st.status_banner = "Reset Project Config parameters to cand-01 defaults".into();
                }
                self.recompute_after_param_change(cx, true, true);
                return;
            }
        }

        // ── 5b. Inline Artifact Viewer Action ──
        if let ArtifactViewerAction::Close = self.ui.artifact_viewer(cx, ids!(artifact_viewer)).action(actions) {
            if let Some(st) = self.state.as_mut() { st.artifact_viewer = None; }
            self.sync_ui(cx);
            return;
        }

        // ── 6. Codex Agent Pane Actions ──
        let ag_act = match self.ui.agent_pane(cx, ids!(agent_right)).action(actions) {
            AgentPaneAction::None => self.ui.agent_pane(cx, ids!(agent_bottom)).action(actions),
            other => other,
        };
        match ag_act {
            AgentPaneAction::None => {}
            AgentPaneAction::OpenSetup => {
                if let Some(st) = self.state.as_mut() { st.onboarding_open = true; }
                self.sync_ui(cx);
                return;
            }
            AgentPaneAction::ToggleDock => {
                if let Some(st) = self.state.as_mut() {
                    st.dock_mode = if st.dock_mode == DockMode::Right { DockMode::Bottom } else { DockMode::Right };
                }
                self.sync_ui(cx);
                return;
            }
            AgentPaneAction::ToggleMaximize => {
                if let Some(st) = self.state.as_mut() {
                    st.maximized_pane = if st.maximized_pane == Some(PaneId::CodexPane) {
                        None
                    } else {
                        Some(PaneId::CodexPane)
                    };
                }
                self.sync_ui(cx);
                return;
            }
            AgentPaneAction::NewThread => {
                if let Some(mgr) = &self.codex_mgr {
                    let _ = mgr.cmd_tx.send(CodexWorkerCmd::ResetSession);
                }
                if let Some(st) = self.state.as_mut() {
                    st.chat_log.clear();
                    st.streaming_assistant.clear();
                    st.codex_busy = false;
                    st.push_chat(ChatMessage {
                        role: ChatRole::Assistant,
                        title: "Codex · New Thread Ready (mcp:18)".into(),
                        body: format!(
                            "Started a clean Codex session on project `{}` ({} · {}).",
                            st.project_name, st.params.model.name, st.active_branch
                        ),
                    });
                }
                self.sync_ui(cx);
                return;
            }
            AgentPaneAction::CancelTurn => {
                if let Some(mgr) = &self.codex_mgr {
                    mgr.cancel_current_turn();
                }
                if let Some(st) = self.state.as_mut() {
                    st.codex_busy = false;
                    st.status_banner = "Cancelled in-flight Codex turn".into();
                }
                self.sync_ui(cx);
                return;
            }
            AgentPaneAction::CopyLastMessage => {
                if let Some(st) = self.state.as_mut() {
                    let clip = st
                        .chat_log
                        .iter()
                        .rev()
                        .find(|m| matches!(m.role, ChatRole::Assistant))
                        .map(|m| format!("{}\n{}", m.title, m.body))
                        .unwrap_or_else(|| "No Codex response to copy yet.".into());
                    if let Ok(mut child) = std::process::Command::new("pbcopy")
                        .stdin(std::process::Stdio::piped())
                        .spawn()
                    {
                        if let Some(mut stdin) = child.stdin.take() {
                            use std::io::Write;
                            let _ = stdin.write_all(clip.as_bytes());
                        }
                        let _ = child.wait();
                    }
                    st.status_banner = format!("Copied last Codex response ({} chars) to clipboard", clip.len());
                }
                self.sync_ui(cx);
                return;
            }
            AgentPaneAction::Close => {
                if let Some(st) = self.state.as_mut() {
                    st.agent_open = false;
                    if st.maximized_pane == Some(PaneId::CodexPane) { st.maximized_pane = None; }
                }
                self.sync_ui(cx);
                return;
            }
            AgentPaneAction::SendPrompt(prompt) => {
                self.send_codex_prompt(cx, prompt);
                return;
            }
            AgentPaneAction::RequestCommitBranch => {
                self.request_gated_tool(cx, "rom_commit_branch");
                return;
            }
            AgentPaneAction::DiagnoseAndFix => {
                let prompt = self
                    .state
                    .as_ref()
                    .map(|st| build_diagnose_fix_prompt(st.layout.lang, &st.params, &st.sol))
                    .unwrap_or_default();
                if !prompt.is_empty() {
                    if let Some(st) = self.state.as_mut() {
                        st.agent_open = true;
                    }
                    self.send_codex_prompt(cx, prompt);
                }
                return;
            }
            AgentPaneAction::RunTier1Verify => {
                if let Some(st) = self.state.as_mut() { st.perspective = Perspective::Verify; }
                self.launch_tier1_async(cx);
                return;
            }
            AgentPaneAction::ResetToBaseline => {
                self.push_undo_snapshot("Reset to Baseline");
                if let Some(st) = self.state.as_mut() {
                    let base = st.baseline_params();
                    st.active_branch = "v1-draft".into();
                    st.params = base;
                }
                self.recompute_after_param_change(cx, false, true);
                return;
            }
        }

        // ── 7. Codex-Only Local Onboarding Actions ──
        match self.ui.agent_onboarding_pane(cx, ids!(onboarding_pane)).action(actions) {
            OnboardingAction::None => {}
            OnboardingAction::BackToWorkbench => {
                if let Some(st) = self.state.as_mut() { st.onboarding_open = false; st.offline_mode = false; }
                self.sync_ui(cx);
                return;
            }
            OnboardingAction::ContinueOffline => {
                if let Some(st) = self.state.as_mut() {
                    st.onboarding_open = false;
                    st.offline_mode = true;
                    st.status_banner = "Running in Standalone Offline EDA Mode (No Agent)".into();
                }
                self.sync_ui(cx);
                return;
            }
            OnboardingAction::ReprobeCodex => {
                if let Some(mgr) = &self.codex_mgr {
                    let _ = mgr.cmd_tx.send(CodexWorkerCmd::Qualify { custom_path: None });
                }
                if let Some(st) = self.state.as_mut() { st.status_banner = "Re-probing local `codex app-server`...".into(); }
                self.sync_ui(cx);
                return;
            }
            OnboardingAction::SelectModel(m) => {
                if let Some(st) = self.state.as_mut() {
                    st.codex_qual.selected_model = m.clone();
                    let eff = st.codex_qual.reasoning_effort.clone();
                    if let Some(mgr) = &self.codex_mgr {
                        let _ = mgr.cmd_tx.send(CodexWorkerCmd::Configure { model: m, effort: eff });
                    }
                }
                self.sync_ui(cx);
                return;
            }
            OnboardingAction::SelectEffort(e) => {
                if let Some(st) = self.state.as_mut() {
                    st.codex_qual.reasoning_effort = e.clone();
                    let m = st.codex_qual.selected_model.clone();
                    if let Some(mgr) = &self.codex_mgr {
                        let _ = mgr.cmd_tx.send(CodexWorkerCmd::Configure { model: m, effort: e });
                    }
                }
                self.sync_ui(cx);
                return;
            }
        }

        // ── 8. Cmd+K Command Palette Actions (ALL 15 Wired!) ──
        match self.ui.command_palette(cx, ids!(cmd_palette)).action(actions) {
            CommandPaletteAction::None => {}
            CommandPaletteAction::Close => {
                if let Some(st) = self.state.as_mut() { st.cmdk_open = false; }
                self.sync_ui(cx);
                return;
            }
            CommandPaletteAction::SaveProject => {
                if let Some(st) = self.state.as_mut() { st.cmdk_open = false; }
                self.save_current_workspace(cx, None);
                return;
            }
            CommandPaletteAction::OpenWorkspaceModal => {
                if let Some(st) = self.state.as_mut() {
                    st.cmdk_open = false;
                    st.available_projects = Self::named_paths(list_workspace_files(&st.projects_dir));
                    st.workspace_modal_tab = 0;
                    st.workspace_modal_open = true;
                }
                self.sync_ui(cx);
                return;
            }
            CommandPaletteAction::OpenModelsTab => {
                if let Some(st) = self.state.as_mut() {
                    st.cmdk_open = false;
                    st.available_model_files = Self::named_paths(list_model_files(&st.projects_dir));
                    st.workspace_modal_tab = 1;
                    st.workspace_modal_open = true;
                }
                self.sync_ui(cx);
                return;
            }
            CommandPaletteAction::OpenConfigWindow => {
                if let Some(st) = self.state.as_mut() {
                    st.cmdk_open = false;
                    st.available_config_files = Self::named_paths(list_config_files(&st.projects_dir));
                    st.workspace_modal_tab = 3;
                    st.workspace_modal_open = true;
                }
                self.sync_ui(cx);
                return;
            }
            CommandPaletteAction::Undo => {
                if let Some(st) = self.state.as_mut() { st.cmdk_open = false; }
                self.do_undo(cx);
                return;
            }
            CommandPaletteAction::Redo => {
                if let Some(st) = self.state.as_mut() { st.cmdk_open = false; }
                self.do_redo(cx);
                return;
            }
            CommandPaletteAction::Fit2DView => {
                if let Some(st) = self.state.as_mut() {
                    st.cmdk_open = false;
                    st.perspective = Perspective::Physical;
                    st.doc_tab = DocTab::PhysicalTwin;
                    st.view_mode = ViewMode::Floorplan2D;
                    st.zoom = 1.0;
                    st.pan_2d = (0.0, 0.0);
                }
                self.sync_ui(cx);
                return;
            }
            CommandPaletteAction::ToggleRulerTool => {
                if let Some(st) = self.state.as_mut() {
                    st.cmdk_open = false;
                    st.perspective = Perspective::Physical;
                    st.doc_tab = DocTab::PhysicalTwin;
                    st.view_mode = ViewMode::Floorplan2D;
                    st.cad_tool = CadTool::MeasureRuler;
                }
                self.sync_ui(cx);
                return;
            }
            CommandPaletteAction::RunTier1Ss85 => {
                self.push_undo_snapshot("SS 85°C Tier-1");
                if let Some(st) = self.state.as_mut() {
                    st.cmdk_open = false;
                    st.params.corner = PvtCorner::Ss85;
                    st.perspective = Perspective::Verify;
                    st.doc_tab = DocTab::SpiceBitline;
                }
                self.recompute_after_param_change(cx, false, true);
                self.launch_tier1_async(cx);
                return;
            }
            CommandPaletteAction::ToggleScopeTool => {
                if let Some(st) = self.state.as_mut() { st.cmdk_open = false; }
                self.open_2up_scope_codebug(cx);
                return;
            }
            CommandPaletteAction::RunParetoSweep => {
                if let Some(st) = self.state.as_mut() {
                    st.cmdk_open = false;
                    st.perspective = Perspective::Explore;
                    st.doc_tab = DocTab::ParetoDse;
                }
                self.recompute_after_param_change(cx, true, false);
                return;
            }
            CommandPaletteAction::OverlayIrDrop => {
                if let Some(st) = self.state.as_mut() {
                    st.cmdk_open = false;
                    st.perspective = Perspective::Physical;
                    st.doc_tab = DocTab::PhysicalTwin;
                    st.overlay = FieldOverlay::IrDrop;
                }
                self.sync_ui(cx);
                return;
            }
            CommandPaletteAction::View25dExploded => {
                if let Some(st) = self.state.as_mut() {
                    st.cmdk_open = false;
                    st.perspective = Perspective::Physical;
                    st.doc_tab = DocTab::PhysicalTwin;
                    st.view_mode = ViewMode::Exploded25D;
                }
                self.sync_ui(cx);
                return;
            }
            CommandPaletteAction::FocusHotspot => {
                if let Some(st) = self.state.as_mut() {
                    st.cmdk_open = false;
                    st.perspective = Perspective::Physical;
                    st.doc_tab = DocTab::PhysicalTwin;
                    st.view_mode = ViewMode::Floorplan2D;
                    st.probe_cell = (st.sol.thermal.peak_cell.0, st.sol.thermal.peak_cell.1);
                }
                self.sync_ui(cx);
                return;
            }
            CommandPaletteAction::SwitchCornerSs85 => {
                self.push_undo_snapshot("Corner SS 85°C");
                if let Some(st) = self.state.as_mut() {
                    st.cmdk_open = false;
                    st.params.corner = PvtCorner::Ss85;
                }
                self.recompute_after_param_change(cx, false, true);
                return;
            }
            CommandPaletteAction::AskCodexOptimizeBom => {
                let is_zh = self.state.as_ref().map(|s| s.layout.lang.is_zh()).unwrap_or(false);
                if let Some(st) = self.state.as_mut() {
                    st.cmdk_open = false;
                    st.agent_open = true;
                }
                self.send_codex_prompt(
                    cx,
                    if is_zh {
                        "请调用 rom_sweep_pareto 和 rom_get_design_state，用通俗中文对比哪一个帕累托方案在满足 5fps 吞吐与热翘曲门限的前提下整机 BOM 成本最低。".into()
                    } else {
                        "Call rom_sweep_pareto and rom_get_design_state to explain which Pareto point minimizes BOM while passing Skydive 5fps and Bow gates.".into()
                    },
                );
                return;
            }
            CommandPaletteAction::OpenCodexSetup => {
                if let Some(st) = self.state.as_mut() {
                    st.cmdk_open = false;
                    st.onboarding_open = true;
                }
                self.sync_ui(cx);
                return;
            }
            CommandPaletteAction::ToggleLanguage => {
                if let Some(st) = self.state.as_mut() {
                    st.cmdk_open = false;
                }
                self.toggle_ui_lang(cx);
                return;
            }
            CommandPaletteAction::ToggleTheme => {
                if let Some(st) = self.state.as_mut() {
                    st.cmdk_open = false;
                }
                self.toggle_ui_theme(cx);
                return;
            }
            CommandPaletteAction::OpenHelpModal => {
                if let Some(st) = self.state.as_mut() {
                    st.cmdk_open = false;
                    st.help_modal_open = true;
                }
                self.sync_ui(cx);
                return;
            }
        }

        // ── 8b. Beginner Quick-Start & EE Physics Glossary Modal Actions ──
        match self.ui.help_modal(cx, ids!(help_modal)).action(actions) {
            HelpModalAction::None => {}
            HelpModalAction::Close => {
                if let Some(st) = self.state.as_mut() {
                    st.help_modal_open = false;
                }
                self.sync_ui(cx);
                return;
            }
            HelpModalAction::SelectTab(t) => {
                if let Some(st) = self.state.as_mut() {
                    st.help_modal_tab = t.min(2);
                }
                self.sync_ui(cx);
                return;
            }
            HelpModalAction::GuideExplorePareto => {
                if let Some(st) = self.state.as_mut() {
                    st.help_modal_open = false;
                    st.perspective = Perspective::Explore;
                    st.doc_tab = DocTab::ParetoDse;
                    st.maximized_pane = None;
                    st.status_banner = tr(
                        st.layout.lang,
                        "Guided Step 1: Click any green dot on the Pareto Plot to compare cost vs speed!",
                        "引导步骤 1：点击帕累托散点图中的任意绿色方案点，实时对比成本与速度！",
                    ).into();
                }
                self.recompute_after_param_change(cx, true, false);
                return;
            }
            HelpModalAction::GuideDiagnoseSs85 => {
                self.push_undo_snapshot("Guided SS 85°C Diagnosis");
                if let Some(st) = self.state.as_mut() {
                    st.help_modal_open = false;
                    st.params.corner = PvtCorner::Ss85;
                    st.perspective = Perspective::Verify;
                    st.doc_tab = DocTab::SpiceBitline;
                    st.maximized_pane = None;
                    st.agent_open = true;
                    st.status_banner = tr(
                        st.layout.lang,
                        "Guided Step 2: Switched to worst-case SS 85°C — inspect red gates & click ✦ Diagnose & Fix in Codex!",
                        "引导步骤 2：已切换至最严苛 SS 85°C 工艺角——查看顶部红灯与右侧「✦ 诊断并修复」建议！",
                    ).into();
                }
                self.recompute_after_param_change(cx, false, true);
                return;
            }
            HelpModalAction::GuideRunTier1 => {
                if let Some(st) = self.state.as_mut() {
                    st.help_modal_open = false;
                    st.perspective = Perspective::Verify;
                    st.doc_tab = DocTab::SpiceBitline;
                    st.maximized_pane = None;
                }
                self.launch_tier1_async(cx);
                return;
            }
            HelpModalAction::GuideOpenScope => {
                if let Some(st) = self.state.as_mut() {
                    st.help_modal_open = false;
                }
                self.open_2up_scope_codebug(cx);
                return;
            }
        }

        // ── 9. Host Default-Deny Operator Approval Modal Actions ──
        match self.ui.approval_modal(cx, ids!(approval_modal)).action(actions) {
            ApprovalAction::None => {}
            ApprovalAction::Deny => {
                if let Some(st) = self.state.as_mut() {
                    if let Some(p) = st.pending_approval.take() {
                        if let Some(hs) = &self.host_state {
                            let mut h = hs.lock().unwrap_or_else(|e| e.into_inner());
                            h.approval_gate.reject(&p.id);
                        }
                        st.status_banner = format!("Rejected host-gated tool `{}` (default-deny preserved)", p.tool);
                    }
                }
                self.sync_ui(cx);
            }
            ApprovalAction::ApproveOnce => {
                let pending = self.state.as_mut().and_then(|s| s.pending_approval.take());
                if let Some(p) = pending {
                    let has_parked_mcp_waiter = if let Some(hs) = &self.host_state {
                        let mut h = hs.lock().unwrap_or_else(|e| e.into_inner());
                        let parked = h.approval_gate.has_waiter(&p.id);
                        let _ = h.approval_gate.approve_once(&p.id);
                        parked
                    } else {
                        false
                    };
                    // If initiated from Codex MCP over the Unix socket, the parked worker thread
                    // immediately wakes on the Condvar, redeems & executes, and resumes Codex's
                    // pending `tools/call`! If initiated directly by a GUI button, execute here.
                    if !has_parked_mcp_waiter {
                        if let Some(disp) = self.dispatcher.clone() {
                            let _ = disp.dispatch(&p.tool, &p.arguments, Some(&p.id));
                        }
                    } else if let Some(st) = self.state.as_mut() {
                        st.status_banner = format!(
                            "Approved `{}` — resuming Codex MCP turn with live result...",
                            p.tool
                        );
                    }
                    self.drain_async_events(cx);
                }
                self.sync_ui(cx);
            }
        }
    }
}

impl AppMain for App {
    fn script_mod(vm: &mut ScriptVm) -> ScriptValue {
        makepad_widgets::script_mod(vm);
        theme::script_mod(vm);
        widgets::splitter::script_mod(vm);
        widgets::ribbon_bar::script_mod(vm);
        widgets::param_tree::script_mod(vm);
        widgets::eda_canvas::script_mod(vm);
        widgets::bottom_drawer::script_mod(vm);
        widgets::agent_pane::script_mod(vm);
        widgets::agent_onboarding::script_mod(vm);
        widgets::workspace_modal::script_mod(vm);
        widgets::help_modal::script_mod(vm);
        widgets::artifact_viewer::script_mod(vm);
        widgets::command_palette::script_mod(vm);
        widgets::approval_modal::script_mod(vm);
        self::script_mod(vm)
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event) {
        // Lightweight live plain-EE hover hints on top Proof-Strip GateChips & Perspective Tabs!
        if let Event::MouseMove(mm) = event {
            let no_modal = self.state.as_ref().map(|s| {
                !s.cmdk_open
                    && !s.workspace_modal_open
                    && !s.onboarding_open
                    && !s.help_modal_open
                    && s.artifact_viewer.is_none()
                    && s.pending_approval.is_none()
            }).unwrap_or(false);
            if no_modal {
                let mut hint: Option<String> = None;
                if let Some(st) = &self.state {
                    let lang = st.layout.lang;
                    let gate_ids = [
                        ids!(g_cap), ids!(g_5fps), ids!(g_ttft), ids!(g_ecc),
                        ids!(g_dt), ids!(g_ir), ids!(g_bow), ids!(g_bom),
                    ];
                    for (idx, gid) in gate_ids.iter().enumerate() {
                        if self.ui.button(cx, *gid).area().rect(cx).contains(mm.abs) {
                            if let Some(g) = st.sol.gates.get(idx) {
                                hint = Some(gate_hover_explanation(lang, idx, g, &st.params));
                            }
                            break;
                        }
                    }
                    if hint.is_none() {
                        if self.ui.button(cx, ids!(r_r_diag)).area().rect(cx).contains(mm.abs) {
                            hint = Some(if st.sol.pass_count < 8 {
                                tr(
                                    lang,
                                    "Red Gate Alert: Click to open Codex AI & run 1-click Diagnose & Fix on failing gates!",
                                    "红灯告警：点击立即呼出 Codex AI 并对未通过门限执行「一键诊断并修复」！",
                                ).into()
                            } else {
                                tr(lang, "All 8 Design Gates PASS — click to inspect constraint table.", "全部 8 项物理门限均通过 — 点击查看约束详情表。").into()
                            });
                        } else if self.ui.button(cx, ids!(r_r_wave)).area().rect(cx).contains(mm.abs) {
                            hint = Some(tr(
                                lang,
                                "1-Click 2-Up Co-Debug: Opens Physical 2D Floorplan alongside Mixed-Signal Scope .vcd.",
                                "一键双屏联动：左侧打开 2D 物理版图，右侧同步打开混合信号示波器波形。",
                            ).into());
                        } else if self.ui.button(cx, ids!(vl_zen)).area().rect(cx).contains(mm.abs) {
                            hint = Some(tr(
                                lang,
                                "Zen Mode: Hides Ribbon & Rails for 97% pure viewport (press Esc to exit).",
                                "禅模式：隐藏功能区与边栏，释放 97% 纯净画布（按 Esc 随时还原）。",
                            ).into());
                        }
                    }
                }
                if let Some(st) = self.state.as_mut() {
                    if st.hover_hint != hint {
                        st.hover_hint = hint;
                        let txt = st.hover_hint.as_deref().unwrap_or(&st.status_banner).to_string();
                        self.ui.label(cx, ids!(status_left)).set_text(cx, &txt);
                        self.ui.label(cx, ids!(status_left)).redraw(cx);
                    }
                }
            }
        }
        if let Event::KeyDown(ke) = event {
            // F1 toggles Beginner Quick-Start & EE Glossary modal!
            if ke.key_code == KeyCode::F1 {
                if let Some(st) = self.state.as_mut() {
                    st.help_modal_open = !st.help_modal_open;
                    st.hover_hint = None;
                }
                self.sync_ui(cx);
                return;
            }
            // Escape ALWAYS restores maximized panes or closes open overlays!
            if ke.key_code == KeyCode::Escape {
                let mut handled = false;
                if let Some(st) = self.state.as_mut() {
                    if st.artifact_viewer.is_some() {
                        st.artifact_viewer = None;
                        handled = true;
                    } else if st.help_modal_open {
                        st.help_modal_open = false;
                        handled = true;
                    } else if st.workspace_modal_open {
                        st.workspace_modal_open = false;
                        handled = true;
                    } else if st.cmdk_open {
                        st.cmdk_open = false;
                        handled = true;
                    } else if st.onboarding_open {
                        st.onboarding_open = false;
                        handled = true;
                    } else if st.viewport_layout == ViewportLayout::Zen {
                        st.viewport_layout = ViewportLayout::Focus1Up;
                        st.layout.viewport_layout = "focus".into();
                        st.status_banner = tr(st.layout.lang, "Exited Zen Mode -> restored Ribbon & Edge Rails", "已退出禅模式 -> 已还原功能区与侧边工具轨").into();
                        handled = true;
                    } else if st.maximized_pane.is_some() {
                        st.maximized_pane = None;
                        st.status_banner = tr(st.layout.lang, "Restored split workbench layout", "已还原分屏工作台布局").into();
                        handled = true;
                    }
                }
                if handled {
                    self.sync_ui(cx);
                    return;
                }
            }

            // Cmd / Ctrl Global Shortcuts (ALL advertised shortcuts genuinely wired!)
            if ke.modifiers.logo || ke.modifiers.control {
                match (ke.key_code, ke.modifiers.shift) {
                    (KeyCode::KeyK, _) => {
                        if let Some(st) = self.state.as_mut() { st.cmdk_open = !st.cmdk_open; }
                        self.sync_ui(cx);
                        return;
                    }
                    (KeyCode::KeyJ, _) => {
                        if let Some(st) = self.state.as_mut() { st.agent_open = !st.agent_open; }
                        self.sync_ui(cx);
                        return;
                    }
                    (KeyCode::KeyB, _) => {
                        if let Some(st) = self.state.as_mut() { st.drawer_open = !st.drawer_open; }
                        self.sync_ui(cx);
                        return;
                    }
                    (KeyCode::KeyI, _) => {
                        if let Some(st) = self.state.as_mut() {
                            if st.maximized_pane == Some(PaneId::ScopeWaveform) {
                                st.scope_max_show_insp = !st.scope_max_show_insp;
                                st.status_banner = if st.scope_max_show_insp {
                                    "Opened Parameter Tree alongside Maximized Scope (⌘I)".into()
                                } else {
                                    "Collapsed Parameter Tree for full-width Scope (⌘I)".into()
                                };
                            } else {
                                st.inspector_open = !st.inspector_open;
                            }
                        }
                        self.sync_ui(cx);
                        return;
                    }
                    (KeyCode::Backslash, _) => {
                        if let Some(st) = self.state.as_mut() {
                            st.layout.ribbon_collapsed = !st.layout.ribbon_collapsed;
                            st.dirty = true;
                        }
                        self.sync_ui(cx);
                        return;
                    }
                    (KeyCode::Key4, _) => {
                        self.open_2up_scope_codebug(cx);
                        return;
                    }
                    (KeyCode::KeyS, false) => {
                        self.save_current_workspace(cx, None);
                        return;
                    }
                    (KeyCode::KeyS, true) | (KeyCode::KeyO, _) | (KeyCode::KeyN, _) => {
                        if let Some(st) = self.state.as_mut() {
                            st.available_projects = Self::named_paths(list_workspace_files(&st.projects_dir));
                            st.workspace_modal_tab = 0;
                            st.workspace_modal_open = true;
                        }
                        self.sync_ui(cx);
                        return;
                    }
                    (KeyCode::KeyM, true) => {
                        if let Some(st) = self.state.as_mut() {
                            st.available_model_files = Self::named_paths(list_model_files(&st.projects_dir));
                            st.workspace_modal_tab = 1;
                            st.workspace_modal_open = true;
                        }
                        self.sync_ui(cx);
                        return;
                    }
                    (KeyCode::KeyZ, false) => {
                        self.do_undo(cx);
                        return;
                    }
                    (KeyCode::KeyZ, true) => {
                        self.do_redo(cx);
                        return;
                    }
                    (KeyCode::KeyV, true) => {
                        self.push_undo_snapshot("SS 85°C Tier-1");
                        if let Some(st) = self.state.as_mut() {
                            st.params.corner = PvtCorner::Ss85;
                            st.perspective = Perspective::Verify;
                        }
                        self.recompute_after_param_change(cx, false, true);
                        self.launch_tier1_async(cx);
                        return;
                    }
                    (KeyCode::KeyP, true) => {
                        if let Some(st) = self.state.as_mut() { st.perspective = Perspective::Explore; }
                        self.recompute_after_param_change(cx, true, false);
                        return;
                    }
                    (KeyCode::Period, _) => {
                        if let Some(st) = self.state.as_mut() {
                            st.perspective = Perspective::Physical;
                            st.view_mode = ViewMode::Floorplan2D;
                            st.overlay = FieldOverlay::Thermal;
                            st.probe_cell = (st.sol.thermal.peak_cell.0, st.sol.thermal.peak_cell.1);
                        }
                        self.sync_ui(cx);
                        return;
                    }
                    (KeyCode::Comma, true) => {
                        if let Some(st) = self.state.as_mut() {
                            st.available_config_files = Self::named_paths(list_config_files(&st.projects_dir));
                            st.workspace_modal_tab = 3;
                            st.workspace_modal_open = true;
                        }
                        self.sync_ui(cx);
                        return;
                    }
                    (KeyCode::Comma, false) => {
                        if let Some(st) = self.state.as_mut() { st.onboarding_open = true; }
                        self.sync_ui(cx);
                        return;
                    }
                    _ => {}
                }
            }

            // Alt / Option Shortcuts (`⌥2`, `⌥5`, `⌥S`)
            if ke.modifiers.alt && !ke.modifiers.logo && !ke.modifiers.control {
                match ke.key_code {
                    KeyCode::Key2 => {
                        if let Some(st) = self.state.as_mut() {
                            st.perspective = Perspective::Physical;
                            st.overlay = FieldOverlay::IrDrop;
                        }
                        self.sync_ui(cx);
                        return;
                    }
                    KeyCode::Key5 => {
                        if let Some(st) = self.state.as_mut() {
                            st.perspective = Perspective::Physical;
                            st.view_mode = ViewMode::Exploded25D;
                        }
                        self.sync_ui(cx);
                        return;
                    }
                    KeyCode::KeyS => {
                        self.push_undo_snapshot("Corner SS 85°C");
                        if let Some(st) = self.state.as_mut() { st.params.corner = PvtCorner::Ss85; }
                        self.recompute_after_param_change(cx, false, true);
                        return;
                    }
                    _ => {}
                }
            }

            // Single-Key CAD & Perspective Shortcuts (`1/2/3`, `F`, `M`) when no modal/text input is active!
            let modal_open = self.state.as_ref().map(|s| {
                s.cmdk_open || s.workspace_modal_open || s.onboarding_open || s.help_modal_open || s.artifact_viewer.is_some()
            }).unwrap_or(false);
            if !modal_open && !ke.modifiers.logo && !ke.modifiers.control && !ke.modifiers.alt && !self.is_text_input_focused(cx) {
                // Only fire when keyboard focus is not inside a TextInput (check via no focus or simple key handling)
                let no_text_focus = !matches!(
                    ke.key_code,
                    KeyCode::Backspace | KeyCode::ReturnKey | KeyCode::Space
                );
                if no_text_focus {
                    match ke.key_code {
                        KeyCode::Key1 => {
                            self.open_doc_tab(cx, DocTab::PhysicalTwin);
                            return;
                        }
                        KeyCode::Key2 => {
                            self.open_doc_tab(cx, DocTab::ParetoDse);
                            return;
                        }
                        KeyCode::Key3 => {
                            self.open_doc_tab(cx, DocTab::SpiceBitline);
                            return;
                        }
                        KeyCode::Key4 => {
                            self.open_doc_tab(cx, DocTab::PdnWarpage);
                            return;
                        }
                        KeyCode::Key5 => {
                            self.open_doc_tab(cx, DocTab::BerEcc);
                            return;
                        }
                        KeyCode::Key6 => {
                            self.open_doc_tab(cx, DocTab::MixedScope);
                            return;
                        }
                        KeyCode::Key7 => {
                            self.open_doc_tab(cx, DocTab::SignoffPack);
                            return;
                        }
                        KeyCode::KeyF => {
                            if let Some(st) = self.state.as_mut() {
                                if st.maximized_pane == Some(PaneId::ScopeWaveform) {
                                    if let Some(sess) = &st.scope_session {
                                        st.scope_t_lo_ns = 0.0;
                                        st.scope_t_hi_ns = sess.t_end_ns.max(1.0);
                                        st.status_banner = format!("Scope Fit (0..{:.1}ns)", sess.t_end_ns);
                                        self.sync_ui(cx);
                                        return;
                                    }
                                } else if st.view_mode == ViewMode::Floorplan2D {
                                    st.zoom = 1.0;
                                    st.pan_2d = (0.0, 0.0);
                                    st.ruler_pts = None;
                                    st.status_banner = tr(st.layout.lang, "Fit 2D View (1.0×)", "2D 视图已一键适配 (1.0×)").into();
                                    self.sync_ui(cx);
                                    return;
                                } else if st.is_scope_visible() {
                                    if let Some(sess) = &st.scope_session {
                                        st.scope_t_lo_ns = 0.0;
                                        st.scope_t_hi_ns = sess.t_end_ns.max(1.0);
                                        st.status_banner = format!("Scope Fit (0..{:.1}ns)", sess.t_end_ns);
                                        self.sync_ui(cx);
                                        return;
                                    }
                                }
                            }
                        }
                        KeyCode::ArrowRight => {
                            if let Some(st) = self.state.as_mut() {
                                if st.is_scope_visible() {
                                    if let Some((ch_id, nt, t_end)) = st.scope_session.as_ref().and_then(|sess| {
                                        let ch = sess.channels.get(st.scope_selected_ch)?;
                                        Some((ch.id.clone(), ch.find_next_edge(st.scope_cursor_a_ns)?, sess.t_end_ns))
                                    }) {
                                        st.scope_cursor_a_ns = nt;
                                        let span = (st.scope_t_hi_ns - st.scope_t_lo_ns).max(1.0);
                                        if nt < st.scope_t_lo_ns || nt > st.scope_t_hi_ns {
                                            st.scope_t_lo_ns = (nt - span * 0.35).clamp(0.0, (t_end - span).max(0.0));
                                            st.scope_t_hi_ns = (st.scope_t_lo_ns + span).min(t_end);
                                        }
                                        st.status_banner = if st.layout.lang.is_zh() {
                        format!("游标 A 已吸附到 `{}` 下一跳变沿 @ {:.2}ns", ch_id, nt)
                    } else {
                        format!("Snapped Cursor A to next edge on `{}` @ {:.2}ns", ch_id, nt)
                    };
                                        Self::sync_scope_cross_probe(st, true);
                                        self.sync_ui(cx);
                                        return;
                                    }
                                }
                            }
                        }
                        KeyCode::ArrowLeft => {
                            if let Some(st) = self.state.as_mut() {
                                if st.is_scope_visible() {
                                    if let Some((ch_id, nt, t_end)) = st.scope_session.as_ref().and_then(|sess| {
                                        let ch = sess.channels.get(st.scope_selected_ch)?;
                                        Some((ch.id.clone(), ch.find_prev_edge(st.scope_cursor_a_ns)?, sess.t_end_ns))
                                    }) {
                                        st.scope_cursor_a_ns = nt;
                                        let span = (st.scope_t_hi_ns - st.scope_t_lo_ns).max(1.0);
                                        if nt < st.scope_t_lo_ns || nt > st.scope_t_hi_ns {
                                            st.scope_t_lo_ns = (nt - span * 0.35).clamp(0.0, (t_end - span).max(0.0));
                                            st.scope_t_hi_ns = (st.scope_t_lo_ns + span).min(t_end);
                                        }
                                        st.status_banner = if st.layout.lang.is_zh() {
                        format!("游标 A 已吸附到 `{}` 上一跳变沿 @ {:.2}ns", ch_id, nt)
                    } else {
                        format!("Snapped Cursor A to prev edge on `{}` @ {:.2}ns", ch_id, nt)
                    };
                                        Self::sync_scope_cross_probe(st, true);
                                        self.sync_ui(cx);
                                        return;
                                    }
                                }
                            }
                        }
                        KeyCode::KeyM => {
                            if let Some(st) = self.state.as_mut() {
                                if st.view_mode == ViewMode::Floorplan2D {
                                    st.cad_tool = if st.cad_tool == CadTool::MeasureRuler { CadTool::Probe } else { CadTool::MeasureRuler };
                                    st.status_banner = if st.layout.lang.is_zh() {
                                        format!("2D 绘图工具：{}", if st.cad_tool == CadTool::MeasureRuler { "空间标尺 (M)" } else { "交叉探针" })
                                    } else {
                                        format!("2D CAD Tool: {}", st.cad_tool.code())
                                    };
                                    self.sync_ui(cx);
                                    return;
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        self.match_event(cx, event);
        self.ui.handle_event(cx, event, &mut Scope::empty());
    }
}
