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
    CadTool, ChatMessage, ChatRole, DockMode, DrawerTab, FieldOverlay, PaneId, Perspective,
    StudioState, ViewMode,
};
use rom_studio::codex_bridge::{
    CodexRuntimeManager, CodexUiEvent, CodexWorkerCmd, HostBridgeEvent, HostRomDispatcher,
    SharedHostState,
};
use rom_studio::physics::{
    detect_native_eda_engines, export_tier2_signoff_pack, load_scope_from_waveform_file,
    run_custom_pareto_sweep, run_mixed_signal_scope_sim, run_tier1_verification, solve_tier0_full,
    CostModelSpec, DesignParams, ModelArchitectureSpec, PvtCorner, ScopeFilter, ScopeSignalKind,
    Tier1VerifyReport, UepPlacement,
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
    splitter::{DragSplitterWidgetRefExt, ResizableSlotWidgetRefExt, SplitterAction},
    workspace_modal::{WorkspaceModalAction, WorkspaceModalWidgetRefExt},
};

app_main!(App);

script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*

    startup() do #(App::script_component(vm)){
        ui: Root{
            main_window := Window{
                window.title: "ROM-3D Studio v4 · Zero-Hardcode Agentic 3D-ROM Co-Design & Multi-Physics EDA"
                window.inner_size: vec2(1440, 880)
                pass.clear_color: #x090C11

                body +: {
                    flow: Overlay
                    show_bg: true
                    draw_bg +: { pixel: fn() { return #x090C11 } }

                    // ══ MAIN VERTICAL WORKBENCH SHELL ══
                    shell_col := View{
                        width: Fill height: Fill flow: Down spacing: 0
                        show_bg: true
                        draw_bg +: {
                            light_on: instance(0.0)
                            pixel: fn() { return mix(#x090C11, #xECF1F7, self.light_on) }
                        }

                        // ── 38px PRO-EDA TOP BAR (Obsidian Dark / Daylight Light · Zero Legacy Menu Bar!) ──
                        topbar := View{
                            width: Fill height: 38 flow: Right align: Align{y: 0.5} spacing: 4
                            padding: Inset{left: 7 right: 7 top: 0 bottom: 0}
                            show_bg: true
                            draw_bg +: {
                                light_on: instance(0.0)
                                pixel: fn() {
                                    let b = step(self.rect_size.y - 1.0, self.pos.y * self.rect_size.y)
                                    return mix(mix(#x0E121A, #xFFFFFF, self.light_on), mix(#x1F2636, #xCBD5E1, self.light_on), b)
                                }
                            }

                            // Left: Brand + Workspace / Model / Profile / Config Pills + Save / Undo / Redo
                            View{
                                width: Fit height: Fill flow: Right align: Align{y: 0.5} spacing: 3
                                View{
                                    width: 20 height: 20 align: Align{x: 0.5 y: 0.5} show_bg: true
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
                                        draw_text +: { text_style: mod.widgets.eda.FONT_BOLD{font_size: 9.6} get_color: fn() { return #xFFFFFF } }
                                    }
                                }
                                btn_project := mod.widgets.eda.EdaBtn{
                                    height: 24 padding: Inset{left: 5 right: 5 top: 0 bottom: 0}
                                    text: "qwen4_skydive_v3 ▾"
                                }
                                btn_model := mod.widgets.eda.EdaBtn{
                                    height: 24 padding: Inset{left: 5 right: 5 top: 0 bottom: 0}
                                    text: "Qwen4-35B-A3B ▾"
                                }
                                btn_profile := mod.widgets.eda.EdaBtn{
                                    height: 24 padding: Inset{left: 5 right: 5 top: 0 bottom: 0}
                                    text: "● cand-01 ▾"
                                }
                                btn_config := mod.widgets.eda.EdaBtn{
                                    height: 24 padding: Inset{left: 5 right: 5 top: 0 bottom: 0}
                                    text: "Config"
                                }
                                btn_save := mod.widgets.eda.EdaBtn{
                                    width: 48 height: 24 padding: Inset{left: 4 right: 4 top: 0 bottom: 0}
                                    text: "Save"
                                }
                                btn_undo := mod.widgets.eda.EdaBtn{
                                    height: 24 padding: Inset{left: 4 right: 4 top: 0 bottom: 0}
                                    text: "↶"
                                }
                                btn_redo := mod.widgets.eda.EdaBtn{
                                    height: 24 padding: Inset{left: 4 right: 4 top: 0 bottom: 0}
                                    text: "↷"
                                }
                            }

                            View{width: Fill height: 1}

                            // Center: 3-Perspective Segmented Switcher
                            persp_bar := View{
                                width: Fit height: 28 flow: Right align: Align{y: 0.5} spacing: 2
                                padding: Inset{left: 2 right: 2 top: 2 bottom: 2}
                                show_bg: true
                                draw_bg +: {
                                    light_on: instance(0.0)
                                    pixel: fn() {
                                        let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                                        sdf.box(0.5, 0.5, self.rect_size.x - 1.0, self.rect_size.y - 1.0, 5.0)
                                        sdf.fill_keep(mix(#x0A0D13, #xE2E8F0, self.light_on))
                                        sdf.stroke(mix(#x1F2636, #xCBD5E1, self.light_on), 1.0)
                                        return sdf.result
                                    }
                                }
                                tab_explore := mod.widgets.eda.PerspTabBtn{ padding: Inset{left: 7 right: 7} text: "Explore 1" }
                                tab_physical := mod.widgets.eda.PerspTabBtn{ padding: Inset{left: 7 right: 7} text: "Physical 2" }
                                tab_verify := mod.widgets.eda.PerspTabBtn{ padding: Inset{left: 7 right: 7} text: "Verify 3" }
                            }

                            View{width: Fill height: 1}

                            // Right: Global Workbench Tools & Instruments (Cmd+K, Tier, Scope, Codex, i18n, Theme, Setup)
                            View{
                                width: Fit height: Fill flow: Right align: Align{y: 0.5} spacing: 3
                                btn_cmdk := mod.widgets.eda.CmdKPillBtn{ padding: Inset{left: 6 right: 6} text: "Cmd… ⌘K" }
                                btn_tier_pill := mod.widgets.eda.EdaBtn{ width: 102 padding: Inset{left: 4 right: 4} text: "T0 1.8ms" }
                                btn_scope := mod.widgets.eda.CodexPillBtn{ padding: Inset{left: 6 right: 6} text: "〜 Scope ⌘4" }
                                btn_codex := mod.widgets.eda.CodexPillBtn{ padding: Inset{left: 6 right: 6} text: "● Codex ⌘J" }
                                btn_lang := mod.widgets.eda.EdaBtn{ width: 28 height: 24 padding: Inset{left: 3 right: 3 top: 0 bottom: 0} text: "中" }
                                btn_theme := mod.widgets.eda.EdaBtn{ width: 26 height: 24 padding: Inset{left: 3 right: 3 top: 0 bottom: 0} text: "☀" }
                                btn_help := mod.widgets.eda.EdaBtn{ width: 26 height: 24 padding: Inset{left: 3 right: 3 top: 0 bottom: 0} text: "?" }
                                btn_setup := mod.widgets.eda.EdaBtn{ width: 26 height: 24 padding: Inset{left: 3 right: 3 top: 0 bottom: 0} text: "⚙" }
                            }
                        }

                        // ── 28px ATOMIC *.req.splash PROOF STRIP (All 8 Chips Wired for Cross-Probing!) ──
                        proofbar := View{
                            width: Fill height: 28 flow: Right align: Align{y: 0.5} spacing: 5
                            padding: Inset{left: 10 right: 10 top: 0 bottom: 0}
                            show_bg: true
                            draw_bg +: {
                                light_on: instance(0.0)
                                pixel: fn() {
                                    let b = step(self.rect_size.y - 1.0, self.pos.y * self.rect_size.y)
                                    return mix(mix(#x0B0E15, #xF8FAFC, self.light_on), mix(#x1C2332, #xCBD5E1, self.light_on), b)
                                }
                            }
                            g_cap := mod.widgets.eda.GateChip{ text: "CAP 22.5GB" }
                            g_5fps := mod.widgets.eda.GateChip{ text: "5FPS 540t/s" }
                            g_ttft := mod.widgets.eda.GateChip{ text: "TTFT 375ms" }
                            g_ecc := mod.widgets.eda.GateChip{ text: "ECC 100.00%" }
                            g_dt := mod.widgets.eda.GateChip{ text: "ΔT +4.4°C" }
                            g_ir := mod.widgets.eda.GateChip{ text: "IR 21.1mV" }
                            g_bow := mod.widgets.eda.GateChip{ text: "BOW 4.8µm" }
                            g_bom := mod.widgets.eda.GateChip{ text: "BOM ¥5,859" }
                            View{width: Fill height: 1}
                            proof_corner_lbl := Label{
                                width: Fit max_lines: 1 text: "TT 55°C · Design Spec"
                                draw_text +: {
                                    light_on: instance(0.0)
                                    text_style: mod.widgets.eda.FONT_MONO{font_size: 9.4}
                                    get_color: fn() { return mix(#x6F7D94, #x475569, self.light_on) }
                                }
                            }
                            proof_pass_lbl := Label{
                                width: Fit max_lines: 1 text: "8/8 PASS"
                                draw_text +: {
                                    pass_ok: instance(1.0)
                                    light_on: instance(0.0)
                                    text_style: mod.widgets.eda.FONT_MONO{font_size: 9.6}
                                    get_color: fn() {
                                        let bad_c = mix(#xFF7B7B, #xB91C1C, self.light_on)
                                        let ok_c = mix(#x5BE393, #x15803D, self.light_on)
                                        return mix(bad_c, ok_c, self.pass_ok)
                                    }
                                }
                            }
                        }

                        // ── MAIN WORKBENCH BODY (Draggable Splitters + Per-Pane Maximize!) ──
                        work_col := View{
                            width: Fill height: Fill flow: Down spacing: 0

                            work_row := View{
                                width: Fill height: Fill flow: Right spacing: 0

                                // Left Collapsible & Resizable Parameter Hierarchy Tree
                                inspector_slot := mod.widgets.ResizableSlot{
                                    width: 268 height: Fill
                                    param_tree := mod.widgets.ParamTree{}
                                }

                                // Draggable Vertical Splitter: Inspector | Center
                                split_insp := mod.widgets.DragSplitterV{}

                                // Center Workbench Column (Responsive Toolbar + Canvas + Splitter + Drawer)
                                center_col := View{
                                    width: Fill height: Fill flow: Down spacing: 0

                                    // Context CAD & Solver Toolbar (32px, compact so ZERO clipping even on 6H/8H at 1280×800!)
                                    ctx_bar := View{
                                        width: Fill height: 32 flow: Right align: Align{y: 0.5} spacing: 3
                                        padding: Inset{left: 6 right: 6 top: 0 bottom: 0}
                                        show_bg: true
                                        draw_bg +: {
                                            light_on: instance(0.0)
                                            pixel: fn() {
                                                let b = step(self.rect_size.y - 1.0, self.pos.y * self.rect_size.y)
                                                return mix(mix(#x0E131C, #xF1F5F9, self.light_on), mix(#x1D2434, #xCBD5E1, self.light_on), b)
                                            }
                                        }
                                        btn_show_insp := mod.widgets.eda.MiniSegBtn{ visible: false text: "Tree ⌘I" }
                                        btn_restore_max := mod.widgets.eda.PrimaryBtn{ visible: false height: 21 padding: Inset{left: 7 right: 7} text: "⤡ Restore Esc" }
                                        view_title := Label{
                                            width: Fit max_lines: 1 text: "Explore · 3D Twin"
                                            draw_text +: {
                                                light_on: instance(0.0)
                                                text_style: mod.widgets.eda.FONT_BOLD{font_size: 10.0}
                                                get_color: fn() { return mix(#xD4DFEE, #x0F172A, self.light_on) }
                                            }
                                        }
                                        View{width: Fill height: 1}

                                        // 2D / 2.5D / 3D Switcher
                                        grp_view_mode := View{
                                            width: Fit height: Fit flow: Right spacing: 1
                                            vm_2d := mod.widgets.eda.MiniSegBtn{ padding: Inset{left: 4 right: 4} text: "2D" }
                                            vm_25d := mod.widgets.eda.MiniSegBtn{ padding: Inset{left: 4 right: 4} text: "2.5D" }
                                            vm_3d := mod.widgets.eda.MiniSegBtn{ padding: Inset{left: 4 right: 4} text: "3D" }
                                        }

                                        // Interactive 2D CAD Tools (Probe | Pan | Box | Ruler | Fit)
                                        grp_2d_tools := View{
                                            visible: false
                                            width: Fit height: Fit flow: Right spacing: 1
                                            t_probe := mod.widgets.eda.MiniSegBtn{ padding: Inset{left: 4 right: 4} text: "Prb" }
                                            t_pan := mod.widgets.eda.MiniSegBtn{ padding: Inset{left: 4 right: 4} text: "Pan" }
                                            t_box := mod.widgets.eda.MiniSegBtn{ padding: Inset{left: 4 right: 4} text: "Box" }
                                            t_ruler := mod.widgets.eda.MiniSegBtn{ padding: Inset{left: 4 right: 4} text: "Rul" }
                                            t_fit := mod.widgets.eda.MiniSegBtn{ padding: Inset{left: 4 right: 4} text: "Fit" }
                                        }

                                        // Dynamic Die Z-Tier Selector (Base | D0..D5; D4/D5 auto-visible on 6H+!)
                                        grp_die_z := View{
                                            visible: false
                                            width: Fit height: Fit flow: Right spacing: 1
                                            dz_base := mod.widgets.eda.MiniSegBtn{ padding: Inset{left: 3 right: 3} text: "B" }
                                            dz_0 := mod.widgets.eda.MiniSegBtn{ padding: Inset{left: 3 right: 3} text: "D0" }
                                            dz_1 := mod.widgets.eda.MiniSegBtn{ padding: Inset{left: 3 right: 3} text: "D1" }
                                            dz_2 := mod.widgets.eda.MiniSegBtn{ padding: Inset{left: 3 right: 3} text: "D2" }
                                            dz_3 := mod.widgets.eda.MiniSegBtn{ padding: Inset{left: 3 right: 3} text: "D3" }
                                            dz_4 := mod.widgets.eda.MiniSegBtn{ visible: false padding: Inset{left: 3 right: 3} text: "D4" }
                                            dz_5 := mod.widgets.eda.MiniSegBtn{ visible: false padding: Inset{left: 3 right: 3} text: "D5" }
                                        }

                                        // Interactive Z-Spread Controls (2.5D Exploded Mode)
                                        grp_zspread := View{
                                            visible: false
                                            width: Fit height: Fit flow: Right align: Align{y: 0.5} spacing: 2
                                            zs_dec := mod.widgets.eda.MiniSegBtn{ padding: Inset{left: 4 right: 4} text: "Z-" }
                                            zs_lbl := Label{
                                                width: Fit max_lines: 1 text: "3.2×"
                                                draw_text +: {
                                                    light_on: instance(0.0)
                                                    text_style: mod.widgets.eda.FONT_MONO{font_size: 9.2}
                                                    get_color: fn() { return mix(#x7DD3FC, #x0369A1, self.light_on) }
                                                }
                                            }
                                            zs_inc := mod.widgets.eda.MiniSegBtn{ padding: Inset{left: 4 right: 4} text: "Z+" }
                                        }

                                        // Concise Physics Overlay Strip (ZERO right-edge clipping!)
                                        grp_overlay := View{
                                            width: Fit height: Fit flow: Right spacing: 1
                                            ov_therm := mod.widgets.eda.MiniSegBtn{ padding: Inset{left: 4 right: 4} text: "Therm" }
                                            ov_ir := mod.widgets.eda.MiniSegBtn{ padding: Inset{left: 4 right: 4} text: "IR" }
                                            ov_ber := mod.widgets.eda.MiniSegBtn{ padding: Inset{left: 4 right: 4} text: "BER" }
                                            ov_bow := mod.widgets.eda.MiniSegBtn{ padding: Inset{left: 4 right: 4} text: "Bow" }
                                        }

                                        // Zoom Step Controls
                                        grp_zoom := View{
                                            width: Fit height: Fit flow: Right spacing: 1
                                            zm_out := mod.widgets.eda.MiniSegBtn{ padding: Inset{left: 5 right: 5} text: "−" }
                                            zm_in := mod.widgets.eda.MiniSegBtn{ padding: Inset{left: 5 right: 5} text: "+" }
                                        }

                                        // Verify Perspective Direct Solver Controls
                                        grp_verify_btns := View{
                                            visible: false
                                            width: Fit height: Fit flow: Right spacing: 6
                                            btn_run_tier1 := mod.widgets.eda.EdaBtn{ text: "▶ Run Tier-1 Verify (48×48 FEM + SPICE3)" }
                                            btn_export_tier2 := mod.widgets.eda.PrimaryBtn{ height: 23 text: "Export Tier-2 Foundry Pack" }
                                        }
                                    }

                                    // GPU Physics & CAD Canvas (wrapped so BottomDrawer / Scope maximize hides cleanly!)
                                    canvas_wrap := View{
                                        width: Fill height: Fill
                                        eda_canvas := mod.widgets.EdaCanvas{}
                                    }

                                    // Draggable Horizontal Splitter: Canvas / Bottom Instrument Dock
                                    split_drawer := mod.widgets.DragSplitterH{}

                                    // Persistent Collapsible, Resizable & Maximizable Bottom Instrument Dock
                                    bottom_drawer_slot := mod.widgets.ResizableSlot{
                                        width: Fill height: Fit
                                        flow: Down spacing: 0
                                        bottom_drawer := mod.widgets.BottomDrawer{}

                                        // Dockable Mixed-Signal Scope Instrument (live co-debug underneath Explore/Physical/Verify, or [⤢] full-canvas!)
                                        scope_dock_wrap := View{
                                            visible: false
                                            width: Fill height: Fill flow: Down spacing: 0

                                            scope_bar := View{
                                                width: Fill height: 28 flow: Right align: Align{y: 0.5} spacing: 3
                                                padding: Inset{left: 8 right: 8 top: 0 bottom: 0}
                                                show_bg: true
                                                draw_bg +: {
                                                    light_on: instance(0.0)
                                                    pixel: fn() {
                                                        let b = step(self.rect_size.y - 1.0, self.pos.y * self.rect_size.y)
                                                        return mix(mix(#x0B1019, #xF1F5F9, self.light_on), mix(#x1B2538, #xCBD5E1, self.light_on), b)
                                                    }
                                                }
                                                btn_scope_run := mod.widgets.eda.PrimaryBtn{ height: 21 padding: Inset{left: 7 right: 7} text: "▶ Run Sim" }
                                                btn_scope_open := mod.widgets.eda.EdaBtn{ height: 21 padding: Inset{left: 6 right: 6 top: 0 bottom: 0} text: "Open .vcd" }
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
                                                    width: Fill height: 20 align: Align{x: 1.0 y: 0.5}
                                                    padding: Inset{left: 7 right: 15 top: 0 bottom: 0}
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
                                                            text_style: mod.widgets.eda.FONT_MONO{font_size: 9.0}
                                                            get_color: fn() { return mix(#xD4ECFF, #x0369A1, self.light_on) }
                                                        }
                                                    }
                                                }
                                            }

                                            scope_canvas := mod.widgets.EdaCanvas{ scope_only: true }
                                        }
                                    }
                                }

                                // Draggable Vertical Splitter: Center | Right Codex
                                split_codex_r := mod.widgets.DragSplitterV{}

                                // Right Push-Docked Resizable & Maximizable Codex Pane
                                right_agent_slot := mod.widgets.ResizableSlot{
                                    width: 368 height: Fill
                                    agent_right := mod.widgets.AgentPane{}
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

                        // ── 24px STATUS BAR ──
                        statusbar := View{
                            width: Fill height: 24 flow: Right align: Align{y: 0.5} spacing: 10
                            padding: Inset{left: 12 right: 12 top: 0 bottom: 0}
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
                                    text_style: mod.widgets.eda.FONT_MONO{font_size: 9.4}
                                    get_color: fn() { return mix(#x7B8A9F, #x334155, self.light_on) }
                                }
                            }
                            status_right := Label{
                                width: Fit max_lines: 1
                                text: "Codex Local: probing app-server · MCP 18 tools"
                                draw_text +: {
                                    light_on: instance(0.0)
                                    text_style: mod.widgets.eda.FONT_MONO{font_size: 9.4}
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

    /// Global Workbench Tool toggle (`〜 Scope ⌘4`): docks the Mixed-Signal Oscilloscope cleanly
    /// underneath Explore / Physical / Verify (preserving the active design workflow step!), or toggles closed.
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
                st.tree_expanded[0] = true;
                st.tree_expanded[1] = true;
            }
            2 | 3 => {
                st.perspective = Perspective::Physical;
                st.drawer_open = true;
                st.drawer_tab = DrawerTab::TimeCursor40L;
            }
            4 => {
                st.perspective = Perspective::Verify;
            }
            5 => {
                st.perspective = Perspective::Physical;
                st.view_mode = ViewMode::Floorplan2D;
                st.overlay = FieldOverlay::Thermal;
                st.die_z = 0;
                st.probe_cell = (st.sol.thermal.peak_cell.0, st.sol.thermal.peak_cell.1);
            }
            6 => {
                st.perspective = Perspective::Physical;
                st.view_mode = ViewMode::Floorplan2D;
                st.overlay = FieldOverlay::IrDrop;
                st.die_z = st.params.effective_stack_layers(); // top tier has highest KCL IR-drop!
            }
            7 => {
                st.perspective = Perspective::Physical;
                st.view_mode = ViewMode::Exploded25D;
                st.overlay = FieldOverlay::Warpage;
            }
            _ => {
                st.perspective = Perspective::Explore;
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
                            "physical" => st.perspective = Perspective::Physical,
                            "verify" => st.perspective = Perspective::Verify,
                            "scope" => {
                                st.drawer_open = true;
                                st.drawer_tab = DrawerTab::ScopeVcd;
                            }
                            _ => st.perspective = Perspective::Explore,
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

    fn apply_chrome_theme(&mut self, cx: &mut Cx, theme: UiTheme) {
        if self.last_theme == Some(theme) {
            return;
        }
        self.last_theme = Some(theme);
        let lt = theme.light_f();
        for id in [
            ids!(shell_col), ids!(topbar), ids!(persp_bar), ids!(proofbar),
            ids!(ctx_bar), ids!(scope_bar), ids!(scope_meas_pill), ids!(statusbar),
        ] {
            set_view_light(cx, self.ui.view(cx, id), lt);
        }
        for id in [
            ids!(proof_corner_lbl), ids!(proof_pass_lbl), ids!(view_title),
            ids!(zs_lbl), ids!(scope_bar_info), ids!(status_left), ids!(status_right),
        ] {
            set_label_light(cx, self.ui.label(cx, id), lt);
        }
        let btns: [&[LiveId]; 62] = [
            ids!(btn_project), ids!(btn_model), ids!(btn_profile), ids!(btn_config),
            ids!(btn_save), ids!(btn_undo), ids!(btn_redo),
            ids!(tab_explore), ids!(tab_physical), ids!(tab_verify),
            ids!(btn_cmdk), ids!(btn_tier_pill), ids!(btn_scope), ids!(btn_codex),
            ids!(btn_lang), ids!(btn_theme), ids!(btn_help), ids!(btn_setup),
            ids!(g_cap), ids!(g_5fps), ids!(g_ttft), ids!(g_ecc),
            ids!(g_dt), ids!(g_ir), ids!(g_bow), ids!(g_bom),
            ids!(btn_show_insp),
            ids!(vm_2d), ids!(vm_25d), ids!(vm_3d),
            ids!(t_probe), ids!(t_pan), ids!(t_box), ids!(t_ruler), ids!(t_fit),
            ids!(dz_base), ids!(dz_0), ids!(dz_1), ids!(dz_2), ids!(dz_3), ids!(dz_4), ids!(dz_5),
            ids!(zs_dec), ids!(zs_inc),
            ids!(ov_therm), ids!(ov_ir), ids!(ov_ber), ids!(ov_bow),
            ids!(zm_out), ids!(zm_in), ids!(btn_run_tier1),
            ids!(btn_scope_open),
            ids!(sc_f_all), ids!(sc_f_dig), ids!(sc_f_ana), ids!(sc_f_err),
            ids!(sc_radix), ids!(sc_prev_edge), ids!(sc_next_edge),
            ids!(sc_zm_out), ids!(sc_zm_in), ids!(sc_fit),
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
        self.ui.button(cx, ids!(btn_config)).set_text(cx, tr(lang, "Config", "配置"));
        self.ui.button(cx, ids!(tab_explore)).set_text(cx, tr(lang, "Explore 1", "探索 1"));
        self.ui.button(cx, ids!(tab_physical)).set_text(cx, tr(lang, "Physical 2", "物理 2"));
        self.ui.button(cx, ids!(tab_verify)).set_text(cx, tr(lang, "Verify 3", "验证 3"));
        self.ui.button(cx, ids!(btn_cmdk)).set_text(cx, tr(lang, "Cmd… ⌘K", "命令 ⌘K"));
        self.ui.button(cx, ids!(btn_scope)).set_text(cx, tr(lang, "〜 Scope ⌘4", "〜 示波器 ⌘4"));
        self.ui.button(cx, ids!(btn_show_insp)).set_text(cx, tr(lang, "Tree ⌘I", "参数树 ⌘I"));
        self.ui.button(cx, ids!(t_probe)).set_text(cx, tr(lang, "Prb", "探针"));
        self.ui.button(cx, ids!(t_pan)).set_text(cx, tr(lang, "Pan", "平移"));
        self.ui.button(cx, ids!(t_box)).set_text(cx, tr(lang, "Box", "框选"));
        self.ui.button(cx, ids!(t_ruler)).set_text(cx, tr(lang, "Rul", "标尺"));
        self.ui.button(cx, ids!(t_fit)).set_text(cx, tr(lang, "Fit", "适配"));
        self.ui.button(cx, ids!(ov_therm)).set_text(cx, tr(lang, "Therm", "热场"));
        self.ui.button(cx, ids!(ov_bow)).set_text(cx, tr(lang, "Bow", "翘曲"));
        self.ui.button(cx, ids!(btn_scope_run)).set_text(cx, tr(lang, "▶ Run Sim", "▶ 运行仿真"));
        self.ui.button(cx, ids!(btn_scope_open)).set_text(cx, tr(lang, "Open .vcd", "打开 .vcd"));
        self.ui.button(cx, ids!(sc_f_all)).set_text(cx, tr(lang, "All", "全部"));
        self.ui.button(cx, ids!(sc_f_dig)).set_text(cx, tr(lang, "Dig", "数字"));
        self.ui.button(cx, ids!(sc_f_ana)).set_text(cx, tr(lang, "Ana", "模拟"));
        self.ui.button(cx, ids!(sc_prev_edge)).set_text(cx, tr(lang, "◄ Edge", "◄ 跳变"));
        self.ui.button(cx, ids!(sc_next_edge)).set_text(cx, tr(lang, "Edge ►", "跳变 ►"));
        self.ui.button(cx, ids!(sc_fit)).set_text(cx, tr(lang, "Fit", "适配"));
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
        let Some(st) = self.state.clone() else { return };
        let lang = st.layout.lang;
        let theme = st.layout.theme;
        self.apply_chrome_theme(cx, theme);
        self.apply_chrome_lang(cx, lang);
        // Keep SharedHostState.layout_prefs in sync so MCP `rom_project_save` preserves dragged splitters & lang/theme (`P1-04`).
        if let Some(hs) = &self.host_state {
            if let Ok(mut h) = hs.try_lock() {
                h.layout_prefs = st.layout.clone();
            }
        }

        // 1. Top Bar Workspace / Model / Profile / Undo / Perspectives / i18n / Theme
        self.ui.button(cx, ids!(btn_project)).set_text(
            cx,
            &format!("{}{} ▾", st.project_name, if st.dirty { "*" } else { "" }),
        );
        self.ui.button(cx, ids!(btn_model)).set_text(cx, &format!("{} ▾", st.params.model.name));
        self.ui.button(cx, ids!(btn_profile)).set_text(cx, &format!("● {} ▾", st.active_branch));
        let save_txt = if st.dirty { tr(lang, "Save*", "保存*") } else { tr(lang, "Save", "保存") };
        self.ui.button(cx, ids!(btn_save)).set_text(cx, save_txt);
        self.set_seg(cx, ids!(btn_save), st.dirty);
        self.set_seg(cx, ids!(btn_undo), st.can_undo);
        self.set_seg(cx, ids!(btn_redo), st.can_redo);
        self.ui.button(cx, ids!(btn_lang)).set_text(cx, lang.pill_text());
        self.set_seg(cx, ids!(btn_lang), lang.is_zh());
        self.ui.button(cx, ids!(btn_theme)).set_text(cx, theme.pill_text());
        self.set_seg(cx, ids!(btn_theme), theme.is_light());
        self.set_seg(cx, ids!(btn_help), st.help_modal_open);

        for (id, p) in [
            (ids!(tab_explore), Perspective::Explore),
            (ids!(tab_physical), Perspective::Physical),
            (ids!(tab_verify), Perspective::Verify),
        ] {
            let on: f64 = if st.perspective == p { 1.0 } else { 0.0 };
            let mut b = self.ui.button(cx, id);
            script_apply_eval!(cx, b, { draw_bg +: { is_active: #(on) } draw_text +: { is_active: #(on) } });
        }

        let t_pill = if st.tier1_running {
            "◌ Tier-1...".into()
        } else if st.calibration.calibrated {
            format!("T0 {:.1}ms · T1✓", st.sol.total_solve_us as f64 / 1000.0)
        } else {
            format!("T0 {:.1}ms", st.sol.total_solve_us as f64 / 1000.0)
        };
        self.ui.button(cx, ids!(btn_tier_pill)).set_text(cx, &t_pill);
        self.set_seg(cx, ids!(btn_tier_pill), st.tier1_running || st.calibration.calibrated);
        let sc_on: f64 = if st.is_scope_visible() { 1.0 } else { 0.0 };
        let mut b_sc = self.ui.button(cx, ids!(btn_scope));
        script_apply_eval!(cx, b_sc, { draw_bg +: { open_on: #(sc_on) } });
        let cx_on: f64 = if st.agent_open { 1.0 } else { 0.0 };
        let mut b_cx = self.ui.button(cx, ids!(btn_codex));
        script_apply_eval!(cx, b_cx, { draw_bg +: { open_on: #(cx_on) } });

        // 2. 8 Atomic *.req.splash Gate Chips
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
                "{c_tag} {:.0}°C · {:.2}V · {} · {}",
                st.params.effective_t_sink_c(),
                st.params.effective_vdd_v(),
                st.params.logic_node.code(),
                tr(lang, "Design Spec", "设计约束")
            ),
        );
        let mut pass_lbl = self.ui.label(cx, ids!(proof_pass_lbl));
        pass_lbl.set_text(
            cx,
            &format!("{}/8 {}", st.sol.pass_count, if st.sol.all_pass { tr(lang, "PASS", "通过") } else { tr(lang, "FAIL", "未通过") }),
        );
        let p_ok_f: f64 = if st.sol.all_pass { 1.0 } else { 0.0 };
        script_apply_eval!(cx, pass_lbl, { draw_text +: { pass_ok: #(p_ok_f) } });

        // 3. Draggable Layout Dimensions & Per-Pane Maximize Orchestration!
        let max_p = st.maximized_pane;
        let codex_max = max_p == Some(PaneId::CodexPane);
        let drawer_max = max_p == Some(PaneId::BottomDrawer);
        let scope_max = max_p == Some(PaneId::ScopeWaveform);
        let canvas_pane_max = matches!(
            max_p,
            Some(PaneId::CadTwin | PaneId::ParetoPlot | PaneId::DiffMatrix | PaneId::VerifySpice | PaneId::VerifyPdnBow | PaneId::VerifyBerEcc | PaneId::VerifyManifest)
        );
        let scope_dock_active = st.drawer_tab == DrawerTab::ScopeVcd && (st.drawer_open || scope_max);

        // Left Parameter Hierarchy Tree Slot + Splitter (defaults hidden when Scope is maximized, but Cmd+I can toggle it live!)
        let show_insp = if scope_max {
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
        self.ui.button(cx, ids!(btn_show_insp)).set_visible(cx, !show_insp && !codex_max);
        self.ui.button(cx, ids!(btn_restore_max)).set_visible(cx, max_p.is_some());
        if max_p.is_some() {
            // Compact restore pill so Verify/Explore ctx_bar buttons NEVER clip (`G2.3` `P1-01`)!
            self.ui
                .button(cx, ids!(btn_restore_max))
                .set_text(cx, tr(lang, "⤡ Restore (Esc)", "⤡ 还原 (Esc)"));
        }

        // Center Column
        self.ui.view(cx, ids!(center_col)).set_visible(cx, !codex_max);
        self.ui.view(cx, ids!(ctx_bar)).set_visible(cx, !drawer_max && !scope_max && !codex_max);
        self.ui.view(cx, ids!(canvas_wrap)).set_visible(cx, !drawer_max && !scope_max && !codex_max);

        // Context CAD / Verify Toolbar (strictly for the 3 Workflow Stages: Explore / Physical / Verify!)
        let is_verify = st.perspective == Perspective::Verify;
        let is_cad = !is_verify;
        let is_2d = st.view_mode == ViewMode::Floorplan2D;
        self.ui.view(cx, ids!(grp_view_mode)).set_visible(cx, is_cad);
        self.ui.view(cx, ids!(grp_2d_tools)).set_visible(cx, is_cad && is_2d);
        self.ui.view(cx, ids!(grp_die_z)).set_visible(cx, is_cad);
        self.ui.view(cx, ids!(grp_zspread)).set_visible(cx, is_cad && st.view_mode == ViewMode::Exploded25D);
        self.ui.view(cx, ids!(grp_overlay)).set_visible(cx, is_cad);
        self.ui.view(cx, ids!(grp_zoom)).set_visible(cx, is_cad);
        self.ui.view(cx, ids!(grp_verify_btns)).set_visible(cx, is_verify);
        if is_verify {
            let compact_v = max_p.is_some();
            let eng = detect_native_eda_engines();
            let has_native = eng.ccx_version.is_some() || eng.ngspice_version.is_some() || eng.verilator_version.is_some();
            self.ui.button(cx, ids!(btn_run_tier1)).set_text(
                cx,
                if compact_v {
                    tr(lang, "▶ Tier-1 Verify", "▶ Tier-1 校验")
                } else if has_native {
                    tr(
                        lang,
                        "▶ Run Tier-1 Verify (CalculiX + ngspice + Verilator)",
                        "▶ 运行 Tier-1 校验 (CalculiX + ngspice + Verilator)",
                    )
                } else {
                    tr(lang, "▶ Run Tier-1 Verify (48×48 FEM + SPICE3)", "▶ 运行 Tier-1 校验 (48×48 FEM + SPICE3)")
                },
            );
            self.ui.button(cx, ids!(btn_export_tier2)).set_text(
                cx,
                if compact_v {
                    tr(lang, "Export Tier-2", "导出 Tier-2")
                } else {
                    tr(lang, "Export Tier-2 Foundry Pack", "导出 Tier-2 流片签核包")
                },
            );
        }
        if scope_dock_active {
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
                if scope_max {
                    format!(
                        "{} A:{:.1} B:{:.1} Δt={:+.1}ns({:+.1}c){} ECC:{}/{} {}",
                        sess.corner_code, ca, cb, dt_ns, d_cyc, sel_delta, sess.ecc_flips_corrected, sess.ecc_uncorrectable, die_lbl
                    )
                } else {
                    format!(
                        "Δt={:+.1}ns{} ECC:{}f {}",
                        dt_ns, sel_delta, sess.ecc_flips_corrected, die_lbl
                    )
                }
            } else {
                format!("wellen v0.25 · Cross-Probe → {die_lbl}")
            };
            self.ui.label(cx, ids!(scope_bar_info)).set_text(cx, &meas_line);
        }
        self.ui.label(cx, ids!(zs_lbl)).set_text(cx, &format!("{:.1}×", st.z_spread));

        // Dynamic D0..D(H-1) visibility (supports arbitrary 1H..12H stacks; dz_5 tracks top tier when H > 6!)
        let h_tiers = st.params.effective_stack_layers();
        self.ui.button(cx, ids!(dz_1)).set_visible(cx, h_tiers >= 2);
        self.ui.button(cx, ids!(dz_2)).set_visible(cx, h_tiers >= 3);
        self.ui.button(cx, ids!(dz_3)).set_visible(cx, h_tiers >= 4);
        self.ui.button(cx, ids!(dz_4)).set_visible(cx, h_tiers >= 5);
        self.ui.button(cx, ids!(dz_5)).set_visible(cx, h_tiers >= 6);
        let top_btn_z = if h_tiers > 6 { h_tiers } else { 6 };
        self.ui.button(cx, ids!(dz_5)).set_text(cx, &format!("D{}", top_btn_z - 1));

        let vt = match st.perspective {
            Perspective::Explore => {
                if h_tiers >= 5 {
                    format!("{} {} {:.1}×", tr(lang, "Exp", "探索"), st.view_mode.code(), st.zoom)
                } else {
                    format!("{} · {} ({:.1}×)", tr(lang, "Explore", "探索"), st.view_mode.code(), st.zoom)
                }
            }
            Perspective::Physical => format!(
                "CAD {} · {} · {:.1}×",
                st.view_mode.code(),
                if st.die_z == 0 { tr(lang, "Base", "底层").to_string() } else { format!("D{}", st.die_z - 1) },
                st.zoom
            ),
            Perspective::Verify => format!("{} · {}", tr(lang, "Verify", "验证"), st.params.corner.code()),
        };
        self.ui.label(cx, ids!(view_title)).set_text(cx, &vt);

        self.set_seg(cx, ids!(vm_2d), st.view_mode == ViewMode::Floorplan2D);
        self.set_seg(cx, ids!(vm_25d), st.view_mode == ViewMode::Exploded25D);
        self.set_seg(cx, ids!(vm_3d), st.view_mode == ViewMode::Cutaway3D);
        self.set_seg(cx, ids!(t_probe), st.cad_tool == CadTool::Probe);
        self.set_seg(cx, ids!(t_pan), st.cad_tool == CadTool::Pan);
        self.set_seg(cx, ids!(t_box), st.cad_tool == CadTool::BoxZoom);
        self.set_seg(cx, ids!(t_ruler), st.cad_tool == CadTool::MeasureRuler);
        self.set_seg(cx, ids!(dz_base), st.die_z == 0);
        self.set_seg(cx, ids!(dz_0), st.die_z == 1);
        self.set_seg(cx, ids!(dz_1), st.die_z == 2);
        self.set_seg(cx, ids!(dz_2), st.die_z == 3);
        self.set_seg(cx, ids!(dz_3), st.die_z == 4);
        self.set_seg(cx, ids!(dz_4), st.die_z == 5);
        self.set_seg(cx, ids!(dz_5), st.die_z == top_btn_z);
        self.set_seg(cx, ids!(ov_therm), st.overlay == FieldOverlay::Thermal);
        self.set_seg(cx, ids!(ov_ir), st.overlay == FieldOverlay::IrDrop);
        self.set_seg(cx, ids!(ov_ber), st.overlay == FieldOverlay::BerUep);
        self.set_seg(cx, ids!(ov_bow), st.overlay == FieldOverlay::Warpage);

        // Bottom Instrument Dock + Dockable Mixed-Signal Scope + Draggable Horizontal Splitter
        // Remembers independent heights (`scope_dock_h` vs `drawer_h`) and stays open smoothly on Verify tab clicks!
        let show_drawer = ((!is_verify || st.drawer_open) && !codex_max && !canvas_pane_max) || scope_max || drawer_max;
        let drawer_slot = self.ui.resizable_slot(cx, ids!(bottom_drawer_slot));
        drawer_slot.set_slot_visible(cx, show_drawer);
        self.ui
            .drag_splitter(cx, ids!(split_drawer))
            .set_splitter_visible(cx, show_drawer && st.drawer_open && !drawer_max && !scope_max);
        self.ui
            .view(cx, ids!(scope_dock_wrap))
            .set_visible(cx, show_drawer && scope_dock_active);
        if show_drawer {
            if drawer_max || scope_max {
                drawer_slot.set_slot_fill(cx);
            } else if st.drawer_open {
                let h = if scope_dock_active {
                    st.scope_dock_h.clamp(180.0, 580.0)
                } else {
                    st.layout.drawer_h.clamp(110.0, 480.0)
                };
                drawer_slot.set_slot_height(cx, h);
            } else {
                drawer_slot.set_slot_height(cx, 28.0);
            }
            self.ui.bottom_drawer(cx, ids!(bottom_drawer)).sync_state(cx, &st);
            if scope_dock_active {
                self.ui.eda_canvas(cx, ids!(scope_canvas)).sync_state(cx, &st);
            }
        }

        // Right vs Bottom Push-Docked Codex Agent Pane + Draggable Splitters
        let show_right = st.agent_open && st.dock_mode == DockMode::Right;
        let show_bot = st.agent_open && st.dock_mode == DockMode::Bottom;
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

        // Bottom Status Bar (live hover hint takes priority over persistent status banner!)
        let sl_txt = st.hover_hint.as_deref().unwrap_or(&st.status_banner);
        self.ui.label(cx, ids!(status_left)).set_text(cx, sl_txt);
        let sr = if st.offline_mode {
            tr(lang, "Codex: Offline EDA Mode (Standalone Tier-0/1/2)", "Codex: 离线 EDA 模式 (独立 Tier-0/1/2)").into()
        } else if st.codex_qual.authenticated {
            format!(
                "{}: {} ({} · mcp:18 · 0600 sock)",
                tr(lang, "Codex Local", "本地 Codex"),
                st.codex_qual.version, st.codex_qual.selected_model
            )
        } else {
            tr(lang, "Codex Local: probing / setup required (⚙)", "本地 Codex: 探测中 / 需配置 (⚙)").into()
        };
        self.ui.label(cx, ids!(status_right)).set_text(cx, &sr);

        self.ui.redraw(cx);
        self.dump_ux_snapshot(cx);
    }

    fn dump_ux_snapshot(&self, cx: &Cx) {
        let Some(path) = &self.snapshot_path else { return };
        let Some(st) = &self.state else { return };
        let mut controls = BTreeMap::new();
        let entries: [(&str, &[LiveId]); 55] = [
            ("btn_project", ids!(btn_project)),
            ("btn_model", ids!(btn_model)),
            ("btn_profile", ids!(btn_profile)),
            ("btn_config", ids!(btn_config)),
            ("btn_save", ids!(btn_save)),
            ("btn_undo", ids!(btn_undo)),
            ("btn_redo", ids!(btn_redo)),
            ("tab_explore", ids!(tab_explore)),
            ("tab_physical", ids!(tab_physical)),
            ("tab_verify", ids!(tab_verify)),
            ("btn_scope", ids!(btn_scope)),
            ("btn_cmdk", ids!(btn_cmdk)),
            ("btn_codex", ids!(btn_codex)),
            ("btn_lang", ids!(btn_lang)),
            ("btn_theme", ids!(btn_theme)),
            ("btn_help", ids!(btn_help)),
            ("btn_setup", ids!(btn_setup)),
            ("btn_restore_max", ids!(btn_restore_max)),
            ("g_cap", ids!(g_cap)),
            ("g_5fps", ids!(g_5fps)),
            ("g_ecc", ids!(g_ecc)),
            ("g_dt", ids!(g_dt)),
            ("g_ir", ids!(g_ir)),
            ("g_bow", ids!(g_bow)),
            ("g_bom", ids!(g_bom)),
            ("vm_2d", ids!(vm_2d)),
            ("vm_25d", ids!(vm_25d)),
            ("vm_3d", ids!(vm_3d)),
            ("t_probe", ids!(t_probe)),
            ("t_pan", ids!(t_pan)),
            ("t_box", ids!(t_box)),
            ("t_ruler", ids!(t_ruler)),
            ("t_fit", ids!(t_fit)),
            ("dz_base", ids!(dz_base)),
            ("dz_0", ids!(dz_0)),
            ("dz_2", ids!(dz_2)),
            ("dz_4", ids!(dz_4)),
            ("dz_5", ids!(dz_5)),
            ("zs_inc", ids!(zs_inc)),
            ("ov_therm", ids!(ov_therm)),
            ("ov_ir", ids!(ov_ir)),
            ("ov_ber", ids!(ov_ber)),
            ("ov_bow", ids!(ov_bow)),
            ("zm_out", ids!(zm_out)),
            ("zm_in", ids!(zm_in)),
            ("btn_run_tier1", ids!(btn_run_tier1)),
            ("btn_export_tier2", ids!(btn_export_tier2)),
            ("btn_scope_run", ids!(btn_scope_run)),
            ("btn_scope_open", ids!(btn_scope_open)),
            ("sc_f_err", ids!(sc_f_err)),
            ("sc_radix", ids!(sc_radix)),
            ("sc_next_edge", ids!(sc_next_edge)),
            ("sc_zm_in", ids!(sc_zm_in)),
            ("sc_fit", ids!(sc_fit)),
            ("eda_canvas", ids!(eda_canvas)),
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
        if st.is_scope_visible() {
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

        // ── 1. Top Bar Workspace / Model / Profile / Undo / Navigation ──
        if self.ui.button(cx, ids!(btn_project)).clicked(actions) {
            if let Some(st) = self.state.as_mut() {
                st.available_projects = Self::named_paths(list_workspace_files(&st.projects_dir));
                st.workspace_modal_tab = 0;
                st.workspace_modal_open = true;
            }
            self.sync_ui(cx);
            return;
        }
        if self.ui.button(cx, ids!(btn_model)).clicked(actions) {
            if let Some(st) = self.state.as_mut() {
                st.available_model_files = Self::named_paths(list_model_files(&st.projects_dir));
                st.workspace_modal_tab = 1;
                st.workspace_modal_open = true;
            }
            self.sync_ui(cx);
            return;
        }
        if self.ui.button(cx, ids!(btn_profile)).clicked(actions) {
            if let Some(st) = self.state.as_mut() {
                st.workspace_modal_tab = 2;
                st.workspace_modal_open = true;
            }
            self.sync_ui(cx);
            return;
        }
        if self.ui.button(cx, ids!(btn_config)).clicked(actions) {
            if let Some(st) = self.state.as_mut() {
                st.available_config_files = Self::named_paths(list_config_files(&st.projects_dir));
                st.config_modal_feedback = None;
                st.workspace_modal_tab = 3;
                st.workspace_modal_open = true;
            }
            self.sync_ui(cx);
            return;
        }
        if self.ui.button(cx, ids!(btn_save)).clicked(actions) {
            self.save_current_workspace(cx, None);
            return;
        }
        if self.ui.button(cx, ids!(btn_undo)).clicked(actions) {
            self.do_undo(cx);
            return;
        }
        if self.ui.button(cx, ids!(btn_redo)).clicked(actions) {
            self.do_redo(cx);
            return;
        }
        if self.ui.button(cx, ids!(btn_restore_max)).clicked(actions) {
            if let Some(st) = self.state.as_mut() { st.maximized_pane = None; }
            self.sync_ui(cx);
            return;
        }
        if self.ui.button(cx, ids!(tab_explore)).clicked(actions) {
            if let Some(st) = self.state.as_mut() {
                st.perspective = Perspective::Explore;
                st.maximized_pane = None;
                st.view_mode = ViewMode::Cutaway3D;
                if st.drawer_tab != DrawerTab::ScopeVcd {
                    st.drawer_tab = DrawerTab::Constraints8;
                }
            }
            self.sync_ui(cx);
            return;
        }
        if self.ui.button(cx, ids!(tab_physical)).clicked(actions) {
            if let Some(st) = self.state.as_mut() {
                st.perspective = Perspective::Physical;
                st.maximized_pane = None;
                st.view_mode = ViewMode::Floorplan2D;
                if st.drawer_tab != DrawerTab::ScopeVcd {
                    st.drawer_tab = DrawerTab::TimeCursor40L;
                }
            }
            self.sync_ui(cx);
            return;
        }
        if self.ui.button(cx, ids!(tab_verify)).clicked(actions) {
            if let Some(st) = self.state.as_mut() {
                st.perspective = Perspective::Verify;
                st.maximized_pane = None;
                // Keep Scope docked if open, otherwise give Verify 3 full height cleanly!
                if st.drawer_tab != DrawerTab::ScopeVcd {
                    st.drawer_open = false;
                }
            }
            self.sync_ui(cx);
            return;
        }
        if self.ui.button(cx, ids!(btn_scope)).clicked(actions) {
            self.toggle_scope_tool(cx, false);
            return;
        }
        if self.ui.button(cx, ids!(btn_cmdk)).clicked(actions) {
            if let Some(st) = self.state.as_mut() { st.cmdk_open = !st.cmdk_open; }
            self.sync_ui(cx);
            return;
        }
        if self.ui.button(cx, ids!(btn_tier_pill)).clicked(actions) {
            if let Some(st) = self.state.as_mut() { st.perspective = Perspective::Verify; st.maximized_pane = None; }
            self.sync_ui(cx);
            return;
        }
        if self.ui.button(cx, ids!(btn_codex)).clicked(actions) {
            if let Some(st) = self.state.as_mut() {
                st.agent_open = !st.agent_open;
                if !st.agent_open && st.maximized_pane == Some(PaneId::CodexPane) {
                    st.maximized_pane = None;
                }
            }
            self.sync_ui(cx);
            return;
        }
        if self.ui.button(cx, ids!(btn_lang)).clicked(actions) {
            self.toggle_ui_lang(cx);
            return;
        }
        if self.ui.button(cx, ids!(btn_theme)).clicked(actions) {
            self.toggle_ui_theme(cx);
            return;
        }
        if self.ui.button(cx, ids!(btn_help)).clicked(actions) {
            if let Some(st) = self.state.as_mut() {
                st.help_modal_open = !st.help_modal_open;
                st.hover_hint = None;
            }
            self.sync_ui(cx);
            return;
        }
        if self.ui.button(cx, ids!(btn_setup)).clicked(actions) {
            if let Some(st) = self.state.as_mut() { st.onboarding_open = true; }
            self.sync_ui(cx);
            return;
        }
        if self.ui.button(cx, ids!(btn_show_insp)).clicked(actions) {
            if let Some(st) = self.state.as_mut() { st.inspector_open = true; }
            self.sync_ui(cx);
            return;
        }

        // ── 1b. All 8 Proof Strip GateChips Wired for Bidirectional Cross-Probing (P1-02 / G4.2)! ──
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

        // ── 3. Context CAD & Verify Toolbar ──
        if let Some(st) = self.state.as_mut() {
            let mut ui_dirty = false;
            if self.ui.button(cx, ids!(vm_2d)).clicked(actions) { st.view_mode = ViewMode::Floorplan2D; ui_dirty = true; }
            if self.ui.button(cx, ids!(vm_25d)).clicked(actions) { st.view_mode = ViewMode::Exploded25D; ui_dirty = true; }
            if self.ui.button(cx, ids!(vm_3d)).clicked(actions) { st.view_mode = ViewMode::Cutaway3D; ui_dirty = true; }
            if self.ui.button(cx, ids!(t_probe)).clicked(actions) { st.cad_tool = CadTool::Probe; ui_dirty = true; }
            if self.ui.button(cx, ids!(t_pan)).clicked(actions) { st.cad_tool = CadTool::Pan; ui_dirty = true; }
            if self.ui.button(cx, ids!(t_box)).clicked(actions) { st.cad_tool = CadTool::BoxZoom; ui_dirty = true; }
            if self.ui.button(cx, ids!(t_ruler)).clicked(actions) {
                st.cad_tool = if st.cad_tool == CadTool::MeasureRuler { CadTool::Probe } else { CadTool::MeasureRuler };
                ui_dirty = true;
            }
            if self.ui.button(cx, ids!(t_fit)).clicked(actions) {
                st.zoom = 1.0;
                st.pan_2d = (0.0, 0.0);
                st.ruler_pts = None;
                st.status_banner = "2D Camera Fit-to-View (1.0× centered)".into();
                ui_dirty = true;
            }
            if self.ui.button(cx, ids!(dz_base)).clicked(actions) { st.die_z = 0; ui_dirty = true; }
            if self.ui.button(cx, ids!(dz_0)).clicked(actions) { st.die_z = 1.min(st.params.effective_stack_layers()); ui_dirty = true; }
            if self.ui.button(cx, ids!(dz_1)).clicked(actions) { st.die_z = 2.min(st.params.effective_stack_layers()); ui_dirty = true; }
            if self.ui.button(cx, ids!(dz_2)).clicked(actions) { st.die_z = 3.min(st.params.effective_stack_layers()); ui_dirty = true; }
            if self.ui.button(cx, ids!(dz_3)).clicked(actions) { st.die_z = 4.min(st.params.effective_stack_layers()); ui_dirty = true; }
            if self.ui.button(cx, ids!(dz_4)).clicked(actions) { st.die_z = 5.min(st.params.effective_stack_layers()); ui_dirty = true; }
            if self.ui.button(cx, ids!(dz_5)).clicked(actions) {
                let h = st.params.effective_stack_layers();
                st.die_z = if h > 6 { h } else { 6.min(h) };
                ui_dirty = true;
            }
            if self.ui.button(cx, ids!(zs_dec)).clicked(actions) { st.z_spread = (st.z_spread - 0.5).clamp(1.0, 4.0); ui_dirty = true; }
            if self.ui.button(cx, ids!(zs_inc)).clicked(actions) { st.z_spread = (st.z_spread + 0.5).clamp(1.0, 4.0); ui_dirty = true; }
            if self.ui.button(cx, ids!(ov_therm)).clicked(actions) { st.overlay = FieldOverlay::Thermal; ui_dirty = true; }
            if self.ui.button(cx, ids!(ov_ir)).clicked(actions) { st.overlay = FieldOverlay::IrDrop; ui_dirty = true; }
            if self.ui.button(cx, ids!(ov_ber)).clicked(actions) { st.overlay = FieldOverlay::BerUep; ui_dirty = true; }
            if self.ui.button(cx, ids!(ov_bow)).clicked(actions) { st.overlay = FieldOverlay::Warpage; ui_dirty = true; }
            if self.ui.button(cx, ids!(zm_out)).clicked(actions) {
                let hi = if st.view_mode == ViewMode::Floorplan2D { 20.0 } else { 4.0 };
                st.zoom = (st.zoom / 1.35).clamp(0.5, hi);
                ui_dirty = true;
            }
            if self.ui.button(cx, ids!(zm_in)).clicked(actions) {
                let hi = if st.view_mode == ViewMode::Floorplan2D { 20.0 } else { 4.0 };
                st.zoom = (st.zoom * 1.35).clamp(0.5, hi);
                ui_dirty = true;
            }
            if ui_dirty {
                self.sync_ui(cx);
                return;
            }
        }
        if self.ui.button(cx, ids!(btn_run_tier1)).clicked(actions) {
            self.launch_tier1_async(cx);
            return;
        }
        if self.ui.button(cx, ids!(btn_export_tier2)).clicked(actions) {
            self.request_gated_tool(cx, "rom_export_tier2_signoff");
            return;
        }
        // Scope Instrument Toolbar Actions (`▶ Run Sim` + `Open .vcd` external VCD/FST loader via wellen v0.25!)
        if self.ui.button(cx, ids!(btn_scope_open)).clicked(actions) {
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
                    // Fallback: native macOS file chooser for any external Verilator .vcd/.fst!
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
            return;
        }
        if self.ui.button(cx, ids!(btn_scope_run)).clicked(actions) {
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
                        InternalSplitKind::ScopeX => st.scope_sig_w = 248.0,
                    }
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
                self.open_artifact_inspector(cx, idx);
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
                }
                self.recompute_after_param_change(cx, false, true);
                self.launch_tier1_async(cx);
                return;
            }
            CommandPaletteAction::ToggleScopeTool => {
                if let Some(st) = self.state.as_mut() { st.cmdk_open = false; }
                self.toggle_scope_tool(cx, false);
                return;
            }
            CommandPaletteAction::RunParetoSweep => {
                if let Some(st) = self.state.as_mut() {
                    st.cmdk_open = false;
                    st.perspective = Perspective::Explore;
                }
                self.recompute_after_param_change(cx, true, false);
                return;
            }
            CommandPaletteAction::OverlayIrDrop => {
                if let Some(st) = self.state.as_mut() {
                    st.cmdk_open = false;
                    st.perspective = Perspective::Physical;
                    st.overlay = FieldOverlay::IrDrop;
                }
                self.sync_ui(cx);
                return;
            }
            CommandPaletteAction::View25dExploded => {
                if let Some(st) = self.state.as_mut() {
                    st.cmdk_open = false;
                    st.perspective = Perspective::Physical;
                    st.view_mode = ViewMode::Exploded25D;
                }
                self.sync_ui(cx);
                return;
            }
            CommandPaletteAction::FocusHotspot => {
                if let Some(st) = self.state.as_mut() {
                    st.cmdk_open = false;
                    st.perspective = Perspective::Physical;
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
                    st.maximized_pane = None;
                    st.status_banner = tr(
                        st.layout.lang,
                        "Guided Step 1: Click any green dot on the Pareto Plot to compare cost vs speed!",
                        "引导步骤 1：点击右侧帕累托散点图中的任意绿色方案点，实时对比成本与速度！",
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
                    st.maximized_pane = None;
                }
                self.launch_tier1_async(cx);
                return;
            }
            HelpModalAction::GuideOpenScope => {
                if let Some(st) = self.state.as_mut() {
                    st.help_modal_open = false;
                    st.perspective = Perspective::Physical;
                    st.maximized_pane = None;
                }
                self.toggle_scope_tool(cx, true);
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
                        if self.ui.button(cx, ids!(tab_explore)).area().rect(cx).contains(mm.abs) {
                            hint = Some(tr(
                                lang,
                                "Step 1 · Explore (1): Compare AI quantization, 3D stack & BOM cost across Pareto trade-space.",
                                "步骤 1 · 探索 (1)：在帕累托图上权衡模型量化、3D 堆叠层数与整机 BOM 成本。",
                            ).into());
                        } else if self.ui.button(cx, ids!(tab_physical)).area().rect(cx).contains(mm.abs) {
                            hint = Some(tr(
                                lang,
                                "Step 2 · Physical (2): Inspect 2D/2.5D/3D die thermal, IR-drop, BER & warpage maps (F=Fit, M=Ruler).",
                                "步骤 2 · 物理 (2)：查看 2D/2.5D/3D 芯片热场、压降、误码率与翘曲云图（F 适配，M 标尺）。",
                            ).into());
                        } else if self.ui.button(cx, ids!(tab_verify)).area().rect(cx).contains(mm.abs) {
                            hint = Some(tr(
                                lang,
                                "Step 3 · Verify (3): Run CalculiX 3D FEA + ngspice BSIM4 MC + Verilator BCH RTL & inspect signoff.",
                                "步骤 3 · 验证 (3)：运行 CalculiX 3D 有限元 + ngspice BSIM4 蒙特卡洛 + Verilator BCH 硬件验证。",
                            ).into());
                        } else if self.ui.button(cx, ids!(btn_help)).area().rect(cx).contains(mm.abs) {
                            hint = Some(tr(
                                lang,
                                "Quick-Start Guide, 14-term Plain-EE Physics Glossary & Shortcuts (F1).",
                                "新手 3 步上手引导、14 条 EE 物理术语白话辞典与快捷键手册（F1）。",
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
                    (KeyCode::Key4, _) => {
                        self.toggle_scope_tool(cx, false);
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
                            if let Some(st) = self.state.as_mut() { st.perspective = Perspective::Explore; st.maximized_pane = None; }
                            self.sync_ui(cx);
                            return;
                        }
                        KeyCode::Key2 => {
                            if let Some(st) = self.state.as_mut() { st.perspective = Perspective::Physical; st.maximized_pane = None; }
                            self.sync_ui(cx);
                            return;
                        }
                        KeyCode::Key3 => {
                            if let Some(st) = self.state.as_mut() {
                                st.perspective = Perspective::Verify;
                                st.maximized_pane = None;
                                if st.drawer_tab != DrawerTab::ScopeVcd {
                                    st.drawer_open = false;
                                }
                            }
                            self.sync_ui(cx);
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
