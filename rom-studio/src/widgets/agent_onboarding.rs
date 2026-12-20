//! Strict Codex-Only Local Onboarding & MCP Bridge Diagnostics (Aisle Studio Architecture).
//! Zero Octos, zero Claude Code, zero cloud API key form!
//! Supports BOTH connected/qualified state AND degraded/unauthenticated recovery + Offline EDA fallback.

use crate::i18n::tr;
use crate::model::StudioState;
use crate::theme::{set_btn_light, set_label_light, set_view_light};
use makepad_widgets::*;
use rom_studio::workspace::{UiLang, UiTheme};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum OnboardingAction {
    #[default]
    None,
    BackToWorkbench,
    ContinueOffline,
    ReprobeCodex,
    SelectModel(String),
    SelectEffort(String),
}

script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*

    mod.widgets.AgentOnboardingPaneBase = #(AgentOnboardingPane::register_widget(vm))

    let CheckRow = View{
        width: Fill height: 28 flow: Right align: Align{y: 0.5} spacing: 8
        padding: Inset{left: 10 right: 10 top: 0 bottom: 0}
        show_bg: true
        draw_bg +: {
            light_on: instance(0.0)
            pixel: fn() {
                let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                sdf.box(0.5, 0.5, self.rect_size.x - 1.0, self.rect_size.y - 1.0, 4.0)
                sdf.fill_keep(mix(#x0B0F17, #xF8FAFC, self.light_on))
                sdf.stroke(mix(#x1C2434, #xCBD5E1, self.light_on), 1.0)
                return sdf.result
            }
        }
        k := Label{
            width: Fit max_lines: 1 text: ""
            draw_text +: {
                light_on: instance(0.0)
                text_style: mod.widgets.eda.FONT_MONO{font_size: 10.2}
                get_color: fn() { return mix(#xDCE6F5, #x0F172A, self.light_on) }
            }
        }
        View{width: Fill height: 1}
        v := Label{
            width: Fit max_lines: 1 text_overflow: Ellipsis text: ""
            draw_text +: {
                ok_on: instance(1.0)
                light_on: instance(0.0)
                text_style: mod.widgets.eda.FONT_MONO{font_size: 9.6}
                get_color: fn() {
                    let bad_c = mix(#xF5A623, #xB45309, self.light_on)
                    let ok_c = mix(#x5BE393, #x15803D, self.light_on)
                    return mix(bad_c, ok_c, self.ok_on)
                }
            }
        }
    }

    let ToolRow = View{
        width: Fill height: 24 flow: Right align: Align{y: 0.5} spacing: 8
        padding: Inset{left: 6 right: 6 top: 0 bottom: 0}
        show_bg: true
        draw_bg +: {
            light_on: instance(0.0)
            pixel: fn() {
                let b = step(self.rect_size.y - 1.0, self.pos.y * self.rect_size.y)
                return mix(mix(#x10151F, #xFFFFFF, self.light_on), mix(#x18202F, #xE2E8F0, self.light_on), b)
            }
        }
        name := Label{
            width: 196 max_lines: 1 text: ""
            draw_text +: {
                light_on: instance(0.0)
                text_style: mod.widgets.eda.FONT_MONO{font_size: 9.6}
                get_color: fn() { return mix(#x5EA8FF, #x0369A1, self.light_on) }
            }
        }
        desc := Label{
            width: Fill max_lines: 1 text_overflow: Ellipsis text: ""
            draw_text +: {
                light_on: instance(0.0)
                text_style: mod.widgets.eda.FONT_REG{font_size: 10.0}
                get_color: fn() { return mix(#x9BA6B8, #x475569, self.light_on) }
            }
        }
        tier := Label{
            width: 124 max_lines: 1 text: ""
            draw_text +: {
                tier_kind: instance(0.0)
                light_on: instance(0.0)
                text_style: mod.widgets.eda.FONT_MONO{font_size: 9.4}
                get_color: fn() {
                    let c0 = mix(#x7DD3FC, #x0369A1, self.light_on)
                    let c1 = mix(#x82BFFF, #x1D4ED8, self.light_on)
                    let c2 = mix(#x5BE393, #x15803D, self.light_on)
                    let c3 = mix(#xF7BE5B, #xB45309, self.light_on)
                    let a = mix(c0, c1, step(0.5, self.tier_kind))
                    let b = mix(a, c2, step(1.5, self.tier_kind))
                    return mix(b, c3, step(2.5, self.tier_kind))
                }
            }
        }
    }

    mod.widgets.AgentOnboardingPane = set_type_default() do mod.widgets.AgentOnboardingPaneBase{
        visible: false
        width: Fill height: Fill flow: Down spacing: 0
        show_bg: true
        draw_bg +: {
            light_on: instance(0.0)
            pixel: fn() { return mix(#x090C11, #xECF1F7, self.light_on) }
        }

        // Top Bar
        ob_top := View{
            width: Fill height: 38 flow: Right align: Align{y: 0.5} spacing: 10
            padding: Inset{left: 14 right: 14 top: 0 bottom: 0}
            show_bg: true
            draw_bg +: {
                light_on: instance(0.0)
                pixel: fn() {
                    let b = step(self.rect_size.y - 1.0, self.pos.y * self.rect_size.y)
                    return mix(mix(#x0E121A, #xF8FAFC, self.light_on), mix(#x1F2636, #xCBD5E1, self.light_on), b)
                }
            }
            btn_back := mod.widgets.eda.EdaBtn{ text: "← Back to Workbench" }
            View{width: Fill height: 1}
            ob_title := Label{
                width: Fit max_lines: 1 text: "Local OpenAI Codex Runtime & MCP Bridge Setup (Codex Only)"
                draw_text +: {
                    light_on: instance(0.0)
                    text_style: mod.widgets.eda.FONT_BOLD{font_size: 11.8}
                    get_color: fn() { return mix(#xE6ECF5, #x0F172A, self.light_on) }
                }
            }
            View{width: Fill height: 1}
            top_status := Label{
                width: Fit max_lines: 1 text: "● codex-cli detected"
                draw_text +: {
                    light_on: instance(0.0)
                    text_style: mod.widgets.eda.FONT_MONO{font_size: 10.0}
                    get_color: fn() { return mix(#x5BE393, #x15803D, self.light_on) }
                }
            }
        }

        // Centered Main Body
        View{
            width: Fill height: Fill align: Align{x: 0.5 y: 0.5}
            padding: Inset{left: 36 right: 36 top: 20 bottom: 20}

            View{
                width: 1240 height: Fit flow: Down spacing: 14

                // Zero-Credential Connection Banner
                banner := View{
                    width: Fill height: Fit flow: Right align: Align{y: 0.5} spacing: 16
                    padding: Inset{left: 18 right: 18 top: 14 bottom: 14}
                    show_bg: true
                    draw_bg +: {
                        light_on: instance(0.0)
                        pixel: fn() {
                            let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                            sdf.box(0.5, 0.5, self.rect_size.x - 1.0, self.rect_size.y - 1.0, 6.0)
                            sdf.fill_keep(mix(#x101724, #xFFFFFF, self.light_on))
                            sdf.stroke(mix(#x223B5C, #x93C5FD, self.light_on), 1.0)
                            let bar = 1.0 - step(3.0, self.pos.x * self.rect_size.x)
                            return mix(sdf.result, #x0A84FF, bar)
                        }
                    }
                    View{
                        width: Fill height: Fit flow: Down spacing: 4
                        banner_title := Label{
                            width: Fill max_lines: 1 text: "● Local OpenAI Codex Connected (Zero API Keys Stored)"
                            draw_text +: {
                                light_on: instance(0.0)
                                text_style: mod.widgets.eda.FONT_BOLD{font_size: 13.0}
                                get_color: fn() { return mix(#xF0F6FF, #x0F172A, self.light_on) }
                            }
                        }
                        banner_sub := Label{
                            width: Fill max_lines: 2
                            text: "ROM-3D Studio attaches directly to your locally installed & signed-in codex CLI via `codex app-server --listen stdio://` (Aisle Studio architecture). No other agent engines or external API keys are used."
                            draw_text +: {
                                light_on: instance(0.0)
                                text_style: mod.widgets.eda.FONT_REG{font_size: 11.0}
                                get_color: fn() { return mix(#x9BA6B8, #x475569, self.light_on) }
                            }
                        }
                    }
                    btn_offline := mod.widgets.eda.EdaBtn{ height: 28 text: "Continue Offline (No Agent)" }
                    btn_reprobe := mod.widgets.eda.EdaBtn{ height: 28 text: "Re-probe Binary" }
                    btn_launch := mod.widgets.eda.PrimaryBtn{ height: 28 text: "Open Workbench →" }
                }

                // 2-Column Diagnostics & 18-Tool Registry
                View{
                    width: Fill height: Fit flow: Right spacing: 14

                    // Left Card: Handshake, Model/Effort & Host Security Boundary
                    left_card := View{
                        width: Fill height: Fit flow: Down spacing: 10
                        padding: Inset{left: 16 right: 16 top: 14 bottom: 14}
                        show_bg: true
                        draw_bg +: {
                            light_on: instance(0.0)
                            pixel: fn() {
                                let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                                sdf.box(0.5, 0.5, self.rect_size.x - 1.0, self.rect_size.y - 1.0, 6.0)
                                sdf.fill_keep(mix(#x10151F, #xFFFFFF, self.light_on))
                                sdf.stroke(mix(#x1F283A, #xCBD5E1, self.light_on), 1.0)
                                return sdf.result
                            }
                        }
                        View{
                            width: Fill height: Fit flow: Right align: Align{y: 0.5}
                            ob_s1 := Label{
                                width: Fill max_lines: 1 text: "1. Local codex app-server Handshake"
                                draw_text +: {
                                    light_on: instance(0.0)
                                    text_style: mod.widgets.eda.FONT_BOLD{font_size: 12.0}
                                    get_color: fn() { return mix(#xECF2FA, #x0F172A, self.light_on) }
                                }
                            }
                            qual_badge := Label{
                                width: Fit max_lines: 1 text: "● QUALIFIED"
                                draw_text +: {
                                    light_on: instance(0.0)
                                    text_style: mod.widgets.eda.FONT_MONO{font_size: 10.2}
                                    get_color: fn() { return mix(#x5BE393, #x15803D, self.light_on) }
                                }
                            }
                        }
                        chk_bin := CheckRow{ k +: { text: "✓ Binary Discovery" } v +: { text: "probing..." } }
                        chk_init := CheckRow{ k +: { text: "✓ JSON-RPC initialize" } v +: { text: "app-server stdio" } }
                        chk_acct := CheckRow{ k +: { text: "✓ account/read" } v +: { text: "checking ~/.codex..." } }
                        chk_models := CheckRow{ k +: { text: "✓ model/list" } v +: { text: "discovering..." } }
                        chk_mcp := CheckRow{ k +: { text: "✓ MCP Injection" } v +: { text: "rom_mcp_bridge (0600 sock)" } }

                        // Model & Effort selectors
                        View{
                            width: Fill height: Fit flow: Right spacing: 10
                            View{
                                width: Fill height: Fit flow: Down spacing: 3
                                lbl_codex_model := Label{
                                    width: Fill text: "Codex Model (from model/list)"
                                    draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_REG{font_size: 10.0} get_color: fn() { return mix(#x9BA6B8, #x475569, self.light_on) } }
                                }
                                sg_models := mod.widgets.eda.SegGroup{
                                    m_btn_0 := mod.widgets.eda.SegBtn{ text: "gpt-6.3-astra" }
                                    m_btn_1 := mod.widgets.eda.SegBtn{ text: "gpt-6.2-astra" }
                                    m_btn_2 := mod.widgets.eda.SegBtn{ text: "gpt-6.1-sol" }
                                }
                            }
                            View{
                                width: 220 height: Fit flow: Down spacing: 3
                                lbl_effort := Label{
                                    width: Fill text: "Reasoning Effort"
                                    draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_REG{font_size: 10.0} get_color: fn() { return mix(#x9BA6B8, #x475569, self.light_on) } }
                                }
                                sg_effort := mod.widgets.eda.SegGroup{
                                    e_low := mod.widgets.eda.SegBtn{ text: "Low" }
                                    e_med := mod.widgets.eda.SegBtn{ text: "Med" }
                                    e_high := mod.widgets.eda.SegBtn{ text: "High" }
                                    e_xhigh := mod.widgets.eda.SegBtn{ text: "Xhigh" }
                                }
                            }
                        }

                        ob_s2 := Label{
                            width: Fill max_lines: 1 text: "2. Host-Enforced Security Boundary (Aisle Studio ADR 0003)"
                            draw_text +: {
                                light_on: instance(0.0)
                                text_style: mod.widgets.eda.FONT_BOLD{font_size: 11.4}
                                get_color: fn() { return mix(#xECF2FA, #x0F172A, self.light_on) }
                            }
                        }
                        sec_box := View{
                            width: Fill height: Fit flow: Down spacing: 3
                            padding: Inset{left: 10 right: 10 top: 8 bottom: 8}
                            show_bg: true
                            draw_bg +: {
                                light_on: instance(0.0)
                                pixel: fn() {
                                    let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                                    sdf.box(0.5, 0.5, self.rect_size.x - 1.0, self.rect_size.y - 1.0, 4.0)
                                    sdf.fill_keep(mix(#x0B0F17, #xF8FAFC, self.light_on))
                                    sdf.stroke(mix(#x1C2536, #xCBD5E1, self.light_on), 1.0)
                                    return sdf.result
                                }
                            }
                            sec_l0 := Label{ width: Fill max_lines: 1 text: "● Sandbox: read-only (thread) / readOnly · networkAccess:false" draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_MONO{font_size: 9.4} get_color: fn() { return mix(#x9EB0C9, #x334155, self.light_on) } } }
                            sec_l1 := Label{ width: Fill max_lines: 1 text: "● Socket: 0600 Unix domain + ROM_AGENT_CAPABILITY + FENCE_GEN" draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_MONO{font_size: 9.4} get_color: fn() { return mix(#x9EB0C9, #x334155, self.light_on) } } }
                            sec_l2 := Label{ width: Fill max_lines: 1 text: "● Env Isolation: Sanitized allowlist (host secrets stripped)" draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_MONO{font_size: 9.4} get_color: fn() { return mix(#x9EB0C9, #x334155, self.light_on) } } }
                            sec_l3 := Label{ width: Fill max_lines: 1 text: "● Commit / Tier-2: Blocked until human approves in Host Modal" draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_MONO{font_size: 9.4} get_color: fn() { return mix(#xF5B841, #xB45309, self.light_on) } } }
                        }
                    }

                    // Right Card: 18-Tool Host MCP Registry
                    right_card := View{
                        width: Fill height: Fit flow: Down spacing: 4
                        padding: Inset{left: 16 right: 16 top: 14 bottom: 14}
                        show_bg: true
                        draw_bg +: {
                            light_on: instance(0.0)
                            pixel: fn() {
                                let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                                sdf.box(0.5, 0.5, self.rect_size.x - 1.0, self.rect_size.y - 1.0, 6.0)
                                sdf.fill_keep(mix(#x10151F, #xFFFFFF, self.light_on))
                                sdf.stroke(mix(#x1F283A, #xCBD5E1, self.light_on), 1.0)
                                return sdf.result
                            }
                        }
                        View{
                            width: Fill height: Fit flow: Right align: Align{y: 0.5}
                            padding: Inset{bottom: 6}
                            ob_s3 := Label{
                                width: Fill max_lines: 1 text: "3. rom_mcp_bridge Tool Registry"
                                draw_text +: {
                                    light_on: instance(0.0)
                                    text_style: mod.widgets.eda.FONT_BOLD{font_size: 12.0}
                                    get_color: fn() { return mix(#xECF2FA, #x0F172A, self.light_on) }
                                }
                            }
                            ob_s3_badge := Label{
                                width: Fit max_lines: 1 text: "MCP 2024-11-05 · 18 Tools"
                                draw_text +: {
                                    light_on: instance(0.0)
                                    text_style: mod.widgets.eda.FONT_MONO{font_size: 10.0}
                                    get_color: fn() { return mix(#x3898FF, #x0284C7, self.light_on) }
                                }
                            }
                        }
                        View{
                            width: Fill height: 300 flow: Down spacing: 2
                            scroll_bars: ScrollBars{ show_scroll_x: false show_scroll_y: true }
                            tr_0 := ToolRow{ name +: { text: "rom_get_design_state" } desc +: { text: "Read model, params, Tier-0 metrics, 8 gates, profiles" } tier +: { text: "ReadOnly" draw_text +: { tier_kind: 0.0 } } }
                            tr_1 := ToolRow{ name +: { text: "rom_sweep_pareto" } desc +: { text: "Run custom or default Pareto DSE sweep (any X/Y axes)" } tier +: { text: "ReadOnly" draw_text +: { tier_kind: 0.0 } } }
                            tr_2 := ToolRow{ name +: { text: "rom_probe_point" } desc +: { text: "Query solved T(x,y,z), KCL PDN IR-drop, dV_sense, BER" } tier +: { text: "ReadOnly" draw_text +: { tier_kind: 0.0 } } }
                            tr_3 := ToolRow{ name +: { text: "rom_set_viewport" } desc +: { text: "Steer 2D/2.5D/3D, overlay, Die Z, zoom, fit, maximize" } tier +: { text: "ReadOnly" draw_text +: { tier_kind: 0.0 } } }
                            tr_4 := ToolRow{ name +: { text: "rom_scrub_timecursor" } desc +: { text: "Lock N-layer model + Skydive playhead to t_ms" } tier +: { text: "ReadOnly" draw_text +: { tier_kind: 0.0 } } }
                            tr_5 := ToolRow{ name +: { text: "rom_set_params" } desc +: { text: "Mutate any continuous/discrete param + push undo" } tier +: { text: "DraftMutation" draw_text +: { tier_kind: 1.0 } } }
                            tr_6 := ToolRow{ name +: { text: "rom_set_constraints" } desc +: { text: "Update editable 8-gate design specification thresholds" } tier +: { text: "DraftMutation" draw_text +: { tier_kind: 1.0 } } }
                            tr_7 := ToolRow{ name +: { text: "rom_load_model" } desc +: { text: "Switch built-in AI model or import HF config.json" } tier +: { text: "DraftMutation" draw_text +: { tier_kind: 1.0 } } }
                            tr_8 := ToolRow{ name +: { text: "rom_profile_manage" } desc +: { text: "List, save, load, duplicate, delete, or diff profiles" } tier +: { text: "DraftMutation" draw_text +: { tier_kind: 1.0 } } }
                            tr_9 := ToolRow{ name +: { text: "rom_undo_redo" } desc +: { text: "Undo or redo design mutations cleanly" } tier +: { text: "DraftMutation" draw_text +: { tier_kind: 1.0 } } }
                            tr_10 := ToolRow{ name +: { text: "rom_stage_branch_diff" } desc +: { text: "Stage candidate branch & compute signed deltas vs main" } tier +: { text: "DraftMutation" draw_text +: { tier_kind: 1.0 } } }
                            tr_11 := ToolRow{ name +: { text: "rom_project_new" } desc +: { text: "Create fresh .romproj workspace for a chosen AI model" } tier +: { text: "DraftMutation" draw_text +: { tier_kind: 1.0 } } }
                            tr_12 := ToolRow{ name +: { text: "rom_project_open" } desc +: { text: "Load .romproj workspace from projects/ directory" } tier +: { text: "DraftMutation" draw_text +: { tier_kind: 1.0 } } }
                            tr_13 := ToolRow{ name +: { text: "rom_project_save" } desc +: { text: "Atomic save / save-as .romproj to projects/" } tier +: { text: "DraftMutation" draw_text +: { tier_kind: 1.0 } } }
                            tr_14 := ToolRow{ name +: { text: "rom_run_tier1_verify" } desc +: { text: "Parallel CalculiX C3D8 FEA + ngspice BSIM4 MC + Verilator BCH" } tier +: { text: "ComputeJob" draw_text +: { tier_kind: 2.0 } } }
                            tr_15 := ToolRow{ name +: { text: "rom_run_scope_sim" } desc +: { text: "Run mixed-signal RTL+AMS .vcd sim & open Scope tool" } tier +: { text: "ComputeJob" draw_text +: { tier_kind: 2.0 } } }
                            tr_16 := ToolRow{ name +: { text: "rom_commit_branch" } desc +: { text: "Promote staged candidate branch to main baseline" } tier +: { text: "RequiresApproval" draw_text +: { tier_kind: 3.0 } } }
                            tr_17 := ToolRow{ name +: { text: "rom_export_tier2_signoff" } desc +: { text: "Write RedHawk/HSPICE/Calibre + 6 Deliverables + SHA256" } tier +: { text: "RequiresApproval" draw_text +: { tier_kind: 3.0 } } }
                        }

                        View{
                            width: Fill height: Fit flow: Right align: Align{y: 0.5}
                            padding: Inset{top: 8}
                            ob_audit := Label{
                                width: Fill max_lines: 1 text: "Audit: ~/.rom-studio/audit/ (0600)"
                                draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_MONO{font_size: 9.5} get_color: fn() { return mix(#x6B778D, #x475569, self.light_on) } }
                            }
                            ob_auth := Label{
                                width: Fit max_lines: 1 text: "18/18 authorized by Host ToolRegistry"
                                draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_MONO{font_size: 9.5} get_color: fn() { return mix(#x5BE393, #x15803D, self.light_on) } }
                            }
                        }
                    }
                }

                // Bottom Live JSON-RPC Trace & Unauth Recovery Bar
                trace_bar := View{
                    width: Fill height: 32 flow: Right align: Align{y: 0.5} spacing: 12
                    padding: Inset{left: 14 right: 14 top: 0 bottom: 0}
                    show_bg: true
                    draw_bg +: {
                        light_on: instance(0.0)
                        pixel: fn() {
                            let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                            sdf.box(0.5, 0.5, self.rect_size.x - 1.0, self.rect_size.y - 1.0, 5.0)
                            sdf.fill_keep(mix(#x0B0F17, #xFFFFFF, self.light_on))
                            sdf.stroke(mix(#x1C2536, #xCBD5E1, self.light_on), 1.0)
                            return sdf.result
                        }
                    }
                    trace_lbl := Label{
                        width: Fill max_lines: 1 text_overflow: Ellipsis
                        text: "● JSON-RPC Trace: probing local codex app-server..."
                        draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_MONO{font_size: 9.8} get_color: fn() { return mix(#x5BE393, #x15803D, self.light_on) } }
                    }
                    recovery_lbl := Label{
                        width: Fit max_lines: 1
                        text: "Unauthenticated? Run `codex login` or click Continue Offline (No Agent)."
                        draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_MONO{font_size: 9.6} get_color: fn() { return mix(#x9BA6B8, #x475569, self.light_on) } }
                    }
                }
            }
        }
    }
}

#[derive(Script, ScriptHook, Widget)]
pub struct AgentOnboardingPane {
    #[deref]
    view: View,
    #[rust]
    model_labels: [String; 3],
    #[rust]
    last_theme: Option<UiTheme>,
    #[rust]
    last_lang: Option<UiLang>,
}

impl AgentOnboardingPane {
    fn apply_theme(&mut self, cx: &mut Cx, theme: UiTheme) {
        if self.last_theme == Some(theme) {
            return;
        }
        self.last_theme = Some(theme);
        let lt = theme.light_f();
        script_apply_eval!(cx, self.view, { draw_bg +: { light_on: #(lt) } });
        for id in [
            ids!(ob_top), ids!(banner), ids!(left_card), ids!(right_card), ids!(sec_box), ids!(trace_bar),
            ids!(sg_models), ids!(sg_effort),
        ] {
            set_view_light(cx, self.view.view(cx, id), lt);
        }
        for id in [
            ids!(ob_title), ids!(top_status), ids!(banner_title), ids!(banner_sub),
            ids!(ob_s1), ids!(qual_badge), ids!(lbl_codex_model), ids!(lbl_effort),
            ids!(ob_s2), ids!(sec_l0), ids!(sec_l1), ids!(sec_l2), ids!(sec_l3),
            ids!(ob_s3), ids!(ob_s3_badge), ids!(ob_audit), ids!(ob_auth),
            ids!(trace_lbl), ids!(recovery_lbl),
        ] {
            set_label_light(cx, self.view.label(cx, id), lt);
        }
        for id in [
            ids!(btn_back), ids!(btn_offline), ids!(btn_reprobe),
            ids!(m_btn_0), ids!(m_btn_1), ids!(m_btn_2),
            ids!(e_low), ids!(e_med), ids!(e_high), ids!(e_xhigh),
        ] {
            set_btn_light(cx, self.view.button(cx, id), lt);
        }
        for id in [ids!(chk_bin), ids!(chk_init), ids!(chk_acct), ids!(chk_models), ids!(chk_mcp)] {
            let rv = self.view.view(cx, id);
            set_view_light(cx, rv.clone(), lt);
            set_label_light(cx, rv.label(cx, ids!(k)), lt);
            set_label_light(cx, rv.label(cx, ids!(v)), lt);
        }
        for id in [
            ids!(tr_0), ids!(tr_1), ids!(tr_2), ids!(tr_3), ids!(tr_4), ids!(tr_5),
            ids!(tr_6), ids!(tr_7), ids!(tr_8), ids!(tr_9), ids!(tr_10), ids!(tr_11),
            ids!(tr_12), ids!(tr_13), ids!(tr_14), ids!(tr_15), ids!(tr_16), ids!(tr_17),
        ] {
            let rv = self.view.view(cx, id);
            set_view_light(cx, rv.clone(), lt);
            set_label_light(cx, rv.label(cx, ids!(name)), lt);
            set_label_light(cx, rv.label(cx, ids!(desc)), lt);
            set_label_light(cx, rv.label(cx, ids!(tier)), lt);
        }
    }

    fn apply_lang(&mut self, cx: &mut Cx, lang: UiLang) {
        if self.last_lang == Some(lang) {
            return;
        }
        self.last_lang = Some(lang);
        self.view.button(cx, ids!(btn_back)).set_text(cx, tr(lang, "← Back to Workbench", "← 返回工作台"));
        self.view.label(cx, ids!(ob_title)).set_text(cx, tr(lang, "Local OpenAI Codex Runtime & MCP Bridge Setup (Codex Only)", "本地 OpenAI Codex 运行时与 MCP 桥接诊断 (仅限本地 Codex)"));
        self.view.button(cx, ids!(btn_offline)).set_text(cx, tr(lang, "Continue Offline (No Agent)", "离线模式 (无智能体)"));
        self.view.button(cx, ids!(btn_reprobe)).set_text(cx, tr(lang, "Re-probe Binary", "重新探测"));
        self.view.button(cx, ids!(btn_launch)).set_text(cx, tr(lang, "Open Workbench →", "进入工作台 →"));
        self.view.label(cx, ids!(ob_s1)).set_text(cx, tr(lang, "1. Local codex app-server Handshake", "1. 本地 Codex 服务连接检查"));
        self.view.label(cx, ids!(ob_s2)).set_text(cx, tr(lang, "2. Host-Enforced Security Boundary", "2. 本地沙箱与审批安全边界"));
        self.view.label(cx, ids!(ob_s3)).set_text(cx, tr(lang, "3. rom_mcp_bridge Tool Registry", "3. 本地 EDA 物理工具注册表 (18 项)"));
        self.view.label(cx, ids!(ob_s3_badge)).set_text(cx, tr(lang, "MCP 2024-11-05 · 18 Tools", "本地 MCP · 18 项工具"));
        self.view.label(cx, ids!(lbl_codex_model)).set_text(cx, tr(lang, "Codex Model (from model/list)", "Codex 模型选择"));
        self.view.label(cx, ids!(lbl_effort)).set_text(cx, tr(lang, "Reasoning Effort", "思考推理深度"));
        self.view.label(cx, ids!(banner_sub)).set_text(
            cx,
            tr(
                lang,
                "ROM-3D Studio attaches directly to your locally signed-in `codex` CLI (no cloud API keys stored). Looking for the EE Quick-Start or Glossary? Click `?` (F1) in the top bar!",
                "本界面用于检查本地 OpenAI Codex 助手连接状态（零云端 API 密钥，所有修改与流片导出均需人工确认）。如需查看新手上手指南或 EE 术语表，请点顶部 `?`（F1）按钮！",
            ),
        );
        self.view.label(cx, ids!(chk_bin.k)).set_text(cx, tr(lang, "✓ Binary Discovery", "✓ 本地程序探测"));
        self.view.label(cx, ids!(chk_init.k)).set_text(cx, tr(lang, "✓ JSON-RPC initialize", "✓ 本地服务握手"));
        self.view.label(cx, ids!(chk_acct.k)).set_text(cx, tr(lang, "✓ account/read", "✓ 本地账号登录"));
        self.view.label(cx, ids!(chk_models.k)).set_text(cx, tr(lang, "✓ model/list", "✓ 可用模型列表"));
        self.view.label(cx, ids!(chk_mcp.k)).set_text(cx, tr(lang, "✓ MCP Injection", "✓ EDA 工具桥接"));
        self.view.label(cx, ids!(sec_l0)).set_text(cx, tr(lang, "● Sandbox: read-only · networkAccess:false", "● 沙箱隔离：仅允许只读分析与调用受控 EDA 工具，禁止外网直连"));
        self.view.label(cx, ids!(sec_l1)).set_text(cx, tr(lang, "● Socket: 0600 Unix domain + capability token", "● 本地通信：仅限本机 0600 权限私有套接字与一次性令牌"));
        self.view.label(cx, ids!(sec_l2)).set_text(cx, tr(lang, "● Env Isolation: Sanitized allowlist (secrets stripped)", "● 环境变量净化：自动剔除宿主机敏感密钥"));
        self.view.label(cx, ids!(sec_l3)).set_text(cx, tr(lang, "● Commit / Tier-2: Blocked until human approves in Host Modal", "● 提交与流片导出：必须经用户在审批弹窗中手动同意后才会落盘"));
    }

    pub fn sync_state(&mut self, cx: &mut Cx, state: &StudioState) {
        self.view.set_visible(cx, state.onboarding_open);
        if !state.onboarding_open {
            return;
        }
        self.apply_theme(cx, state.layout.theme);
        self.apply_lang(cx, state.layout.lang);
        let lang = state.layout.lang;
        let q = &state.codex_qual;
        let ok = q.found && q.initialized && q.authenticated;

        self.view.label(cx, ids!(top_status)).set_text(
            cx,
            &if ok {
                format!("● {} · {}", q.version, tr(lang, "Ready", "就绪"))
            } else if q.found {
                format!("⚠ {} · {}", q.version, tr(lang, "Login Required", "需登录"))
            } else {
                tr(lang, "⚠ codex binary not found · Offline Mode available", "⚠ 未检测到本地 codex · 可用离线模式").into()
            },
        );
        self.view.label(cx, ids!(banner_title)).set_text(
            cx,
            if ok {
                tr(lang, "● Local OpenAI Codex Connected (Zero API Keys Stored)", "● 已连接本地 OpenAI Codex (零云端 API 密钥)")
            } else if q.found {
                tr(lang, "⚠ Local Codex Found — Run `codex login` or Continue Offline", "⚠ 已检测到本地 Codex — 请运行 `codex login` 或离线继续")
            } else {
                tr(lang, "⚠ Local `codex` CLI Not Found — Continue in Offline EDA Mode", "⚠ 未找到本地 `codex` CLI — 可进入离线 EDA 模式")
            },
        );
        self.view.label(cx, ids!(qual_badge)).set_text(
            cx,
            if ok { tr(lang, "● QUALIFIED", "● 校验通过") } else { tr(lang, "⚠ DEGRADED / OFFLINE", "⚠ 降级/离线") },
        );

        self.view.label(cx, ids!(chk_bin.v)).set_text(
            cx,
            &if q.found {
                format!("{} ({})", q.binary_path, q.version)
            } else {
                "not found in PATH or ~/.local/bin".into()
            },
        );
        self.view.label(cx, ids!(chk_init.v)).set_text(
            cx,
            &if q.initialized {
                format!("app-server stdio · {} ms", q.init_latency_ms)
            } else {
                q.error.clone().unwrap_or_else(|| "pending".into())
            },
        );
        self.view.label(cx, ids!(chk_acct.v)).set_text(cx, &q.account_summary);

        let m_summary = q.models.iter().take(3).cloned().collect::<Vec<_>>().join(" · ");
        self.view.label(cx, ids!(chk_models.v)).set_text(
            cx,
            &format!("{} ({} total)", m_summary, q.models.len()),
        );
        self.view
            .label(cx, ids!(trace_lbl))
            .set_text(cx, &format!("● JSON-RPC Trace: {}", q.trace_line));

        // Populate top 3 discovered models into selector buttons
        let fallback = ["gpt-5.4", "gpt-5.3-codex", "gpt-5.4-mini"];
        let m_ids = [ids!(m_btn_0), ids!(m_btn_1), ids!(m_btn_2)];
        for i in 0..3 {
            let name = q
                .models
                .get(i)
                .cloned()
                .unwrap_or_else(|| fallback[i].to_string());
            self.model_labels[i] = name.clone();
            let mut b = self.view.button(cx, m_ids[i]);
            b.set_text(cx, &name);
            let on: f64 = if q.selected_model == name { 1.0 } else { 0.0 };
            script_apply_eval!(cx, b, { draw_bg +: { active_on: #(on) } draw_text +: { active_on: #(on) } });
        }

        let efforts = [
            (ids!(e_low), "low"),
            (ids!(e_med), "medium"),
            (ids!(e_high), "high"),
            (ids!(e_xhigh), "xhigh"),
        ];
        for (id, key) in efforts {
            let on: f64 = if q.reasoning_effort == key { 1.0 } else { 0.0 };
            let mut b = self.view.button(cx, id);
            script_apply_eval!(cx, b, { draw_bg +: { active_on: #(on) } draw_text +: { active_on: #(on) } });
        }
        self.view.redraw(cx);
    }
}

impl Widget for AgentOnboardingPane {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        self.view.handle_event(cx, event, scope);
        if !self.view.visible() {
            return;
        }
        if let Event::Actions(actions) = event {
            let uid = self.widget_uid();
            if self.view.button(cx, ids!(btn_back)).clicked(actions)
                || self.view.button(cx, ids!(btn_launch)).clicked(actions)
            {
                cx.widget_action(uid, OnboardingAction::BackToWorkbench);
            } else if self.view.button(cx, ids!(btn_offline)).clicked(actions) {
                cx.widget_action(uid, OnboardingAction::ContinueOffline);
            } else if self.view.button(cx, ids!(btn_reprobe)).clicked(actions) {
                cx.widget_action(uid, OnboardingAction::ReprobeCodex);
            } else if self.view.button(cx, ids!(m_btn_0)).clicked(actions) {
                cx.widget_action(uid, OnboardingAction::SelectModel(self.model_labels[0].clone()));
            } else if self.view.button(cx, ids!(m_btn_1)).clicked(actions) {
                cx.widget_action(uid, OnboardingAction::SelectModel(self.model_labels[1].clone()));
            } else if self.view.button(cx, ids!(m_btn_2)).clicked(actions) {
                cx.widget_action(uid, OnboardingAction::SelectModel(self.model_labels[2].clone()));
            } else if self.view.button(cx, ids!(e_low)).clicked(actions) {
                cx.widget_action(uid, OnboardingAction::SelectEffort("low".into()));
            } else if self.view.button(cx, ids!(e_med)).clicked(actions) {
                cx.widget_action(uid, OnboardingAction::SelectEffort("medium".into()));
            } else if self.view.button(cx, ids!(e_high)).clicked(actions) {
                cx.widget_action(uid, OnboardingAction::SelectEffort("high".into()));
            } else if self.view.button(cx, ids!(e_xhigh)).clicked(actions) {
                cx.widget_action(uid, OnboardingAction::SelectEffort("xhigh".into()));
            }
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        self.view.draw_walk(cx, scope, walk)
    }
}

impl AgentOnboardingPaneRef {
    pub fn sync_state(&self, cx: &mut Cx, state: &StudioState) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.sync_state(cx, state);
        }
    }
    pub fn action(&self, actions: &Actions) -> OnboardingAction {
        if let Some(item) = actions.find_widget_action(self.widget_uid()) {
            return item.cast();
        }
        OnboardingAction::None
    }
}
