//! Centered Scrimmed Host Default-Deny Operator Approval Modal (Aisle Studio ADR 0003).
//! Gates `rom_commit_branch` and `rom_export_tier2_signoff` strictly inside the Host.

use crate::i18n::tr;
use crate::theme::{set_btn_light, set_label_light, set_view_light};
use makepad_widgets::*;
use rom_studio::codex_bridge::PendingApproval;
use rom_studio::workspace::{UiLang, UiTheme};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum ApprovalAction {
    #[default]
    None,
    Deny,
    ApproveOnce,
}

script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*

    mod.widgets.ApprovalModalBase = #(ApprovalModal::register_widget(vm))

    mod.widgets.ApprovalModal = set_type_default() do mod.widgets.ApprovalModalBase{
        visible: false
        width: Fill height: Fill
        align: Align{x: 0.5 y: 0.5}
        padding: 20
        show_bg: true
        draw_bg +: {
            pixel: fn() { return #x05080DA8 }
        }

        sheet := View{
            width: 550 height: Fit flow: Down spacing: 0
            show_bg: true
            draw_bg +: {
                light_on: instance(0.0)
                pixel: fn() {
                    let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                    sdf.box(0.5, 0.5, self.rect_size.x - 1.0, self.rect_size.y - 1.0, 8.0)
                    sdf.fill_keep(mix(#x131926, #xFFFFFF, self.light_on))
                    sdf.stroke(mix(#x6B5022, #xD97706, self.light_on), 1.4)
                    return sdf.result
                }
            }

            sheet_head := View{
                width: Fill height: 42 flow: Right align: Align{y: 0.5} spacing: 10
                padding: Inset{left: 16 right: 16 top: 0 bottom: 0}
                show_bg: true
                draw_bg +: {
                    light_on: instance(0.0)
                    pixel: fn() {
                        let b = step(self.rect_size.y - 1.0, self.pos.y * self.rect_size.y)
                        return mix(mix(#x1C170F, #xFEF3C7, self.light_on), mix(#x44351A, #xF59E0B, self.light_on), b)
                    }
                }
                head_title := Label{
                    width: Fill max_lines: 1 text: "● Operator Approval Required"
                    draw_text +: {
                        light_on: instance(0.0)
                        text_style: mod.widgets.eda.FONT_BOLD{font_size: 12.2}
                        get_color: fn() { return mix(#xFFD584, #x92400E, self.light_on) }
                    }
                }
                head_badge := Label{
                    width: Fit max_lines: 1 text: "HostSecurityDispatcher · Default-Deny"
                    draw_text +: {
                        light_on: instance(0.0)
                        text_style: mod.widgets.eda.FONT_MONO{font_size: 9.8}
                        get_color: fn() { return mix(#xC99E4C, #xB45309, self.light_on) }
                    }
                }
            }

            sheet_body := View{
                width: Fill height: Fit flow: Down spacing: 10
                padding: Inset{left: 16 right: 16 top: 14 bottom: 14}

                desc_lbl := Label{
                    width: Fill max_lines: 2
                    text: "A host-gated write operation was requested via rom-studio --mcp-bridge (SafetyTier: RequiresApproval):"
                    draw_text +: {
                        light_on: instance(0.0)
                        text_style: mod.widgets.eda.FONT_REG{font_size: 11.2}
                        get_color: fn() { return mix(#xDCE6F5, #x1E293B, self.light_on) }
                    }
                }

                detail_box := View{
                    width: Fill height: Fit flow: Down spacing: 5
                    padding: Inset{left: 12 right: 12 top: 10 bottom: 10}
                    show_bg: true
                    draw_bg +: {
                        light_on: instance(0.0)
                        pixel: fn() {
                            let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                            sdf.box(0.5, 0.5, self.rect_size.x - 1.0, self.rect_size.y - 1.0, 4.5)
                            sdf.fill_keep(mix(#x0B0F17, #xF8FAFC, self.light_on))
                            sdf.stroke(mix(#x242E42, #xCBD5E1, self.light_on), 1.0)
                            return sdf.result
                        }
                    }
                    lbl_tool := Label{
                        width: Fill max_lines: 1 text: "Tool: rom_export_tier2_signoff (RequiresApproval)"
                        draw_text +: {
                            light_on: instance(0.0)
                            text_style: mod.widgets.eda.FONT_MONO{font_size: 10.2}
                            get_color: fn() { return mix(#xF5B841, #xB45309, self.light_on) }
                        }
                    }
                    lbl_branch := Label{
                        width: Fill max_lines: 1 text: "Branch: cand-01"
                        draw_text +: {
                            light_on: instance(0.0)
                            text_style: mod.widgets.eda.FONT_MONO{font_size: 10.2}
                            get_color: fn() { return mix(#x7CC4FF, #x0369A1, self.light_on) }
                        }
                    }
                    lbl_target := Label{
                        width: Fill max_lines: 2 text: "Target: ./signoff_out/cand-01/"
                        draw_text +: {
                            light_on: instance(0.0)
                            text_style: mod.widgets.eda.FONT_MONO{font_size: 10.0}
                            get_color: fn() { return mix(#xCBD7E9, #x1E293B, self.light_on) }
                        }
                    }
                    lbl_summary := Label{
                        width: Fill max_lines: 3 text: "Writes 4 Foundry Decks + 6 Compiler Deliverables + manifest.sha256"
                        draw_text +: {
                            light_on: instance(0.0)
                            text_style: mod.widgets.eda.FONT_REG{font_size: 10.5}
                            get_color: fn() { return mix(#x8FA0B8, #x475569, self.light_on) }
                        }
                    }
                }

                security_note := Label{
                    width: Fill max_lines: 2
                    text: "Spoofed safety_tier arguments from MCP clients are rejected by the Host. Approval grants a single-use token bound to this exact branch and target path."
                    draw_text +: {
                        light_on: instance(0.0)
                        text_style: mod.widgets.eda.FONT_REG{font_size: 10.4}
                        get_color: fn() { return mix(#x8B98AE, #x475569, self.light_on) }
                    }
                }
            }

            sheet_foot := View{
                width: Fill height: 46 flow: Right align: Align{y: 0.5} spacing: 8
                padding: Inset{left: 16 right: 16 top: 0 bottom: 0}
                show_bg: true
                draw_bg +: {
                    light_on: instance(0.0)
                    pixel: fn() {
                        let t = 1.0 - step(1.0, self.pos.y * self.rect_size.y)
                        return mix(mix(#x0D121B, #xF1F5F9, self.light_on), mix(#x1F283A, #xCBD5E1, self.light_on), t)
                    }
                }
                audit_lbl := Label{
                    width: Fill max_lines: 1 text: "Audit: ~/.rom-studio/audit/ (0600)"
                    draw_text +: {
                        light_on: instance(0.0)
                        text_style: mod.widgets.eda.FONT_MONO{font_size: 9.6}
                        get_color: fn() { return mix(#x6E7C94, #x64748B, self.light_on) }
                    }
                }
                btn_deny := mod.widgets.eda.EdaBtn{ height: 28 padding: Inset{left: 14 right: 14 top: 0 bottom: 0} text: "Reject" }
                btn_approve := mod.widgets.eda.AmberBtn{ text: "Approve Once & Write Pack" }
            }
        }
    }
}

#[derive(Script, ScriptHook, Widget)]
pub struct ApprovalModal {
    #[deref]
    view: View,
    #[rust]
    last_theme: Option<UiTheme>,
}

impl ApprovalModal {
    pub fn sync_pending(&mut self, cx: &mut Cx, pending: Option<&PendingApproval>, theme: UiTheme, lang: UiLang) {
        if self.last_theme != Some(theme) {
            self.last_theme = Some(theme);
            let lt = theme.light_f();
            for id in [ids!(sheet), ids!(sheet_head), ids!(detail_box), ids!(sheet_foot)] {
                set_view_light(cx, self.view.view(cx, id), lt);
            }
            for id in [
                ids!(head_title), ids!(head_badge), ids!(desc_lbl), ids!(lbl_tool),
                ids!(lbl_branch), ids!(lbl_target), ids!(lbl_summary), ids!(security_note), ids!(audit_lbl),
            ] {
                set_label_light(cx, self.view.label(cx, id), lt);
            }
            set_btn_light(cx, self.view.button(cx, ids!(btn_deny)), lt);
        }
        if let Some(p) = pending {
            self.view.set_visible(cx, true);
            self.view.label(cx, ids!(head_title)).set_text(cx, tr(lang, "● Operator Approval Required", "● 需要人工确认审批"));
            self.view.label(cx, ids!(desc_lbl)).set_text(cx, tr(
                lang,
                "A host-gated write operation was requested via rom-studio --mcp-bridge (SafetyTier: RequiresApproval):",
                "通过 rom-studio --mcp-bridge 请求了受控写入操作 (安全级别: 需人工审批):",
            ));
            self.view.label(cx, ids!(security_note)).set_text(cx, tr(
                lang,
                "Spoofed safety_tier arguments from MCP clients are rejected by the Host. Approval grants a single-use token bound to this exact branch and target path.",
                "主机安全调度器将拒绝任何伪造的安全级别参数。本次批准仅授予绑定当前分支与目标路径的一次性令牌。",
            ));
            self.view.button(cx, ids!(btn_deny)).set_text(cx, tr(lang, "Reject", "拒绝"));
            self.view.label(cx, ids!(lbl_tool)).set_text(
                cx,
                &format!("{}:   {} · RequiresApproval", tr(lang, "Tool", "工具"), p.tool),
            );
            self.view.label(cx, ids!(lbl_branch)).set_text(
                cx,
                &format!("{}: {} · ID: {}", tr(lang, "Branch", "分支"), p.branch_name, p.id),
            );
            self.view.label(cx, ids!(lbl_target)).set_text(
                cx,
                &format!("{}: {}", tr(lang, "Target", "目标"), p.target_path),
            );
            self.view.label(cx, ids!(lbl_summary)).set_text(cx, &p.summary);
            let cta = if p.tool == "rom_export_tier2_signoff" {
                tr(lang, "Approve Once & Write Pack", "批准一次并导出签核包")
            } else {
                tr(lang, "Approve Once & Commit Branch", "批准一次并提交分支")
            };
            self.view.button(cx, ids!(btn_approve)).set_text(cx, cta);
        } else {
            self.view.set_visible(cx, false);
        }
        self.view.redraw(cx);
    }
}

impl Widget for ApprovalModal {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        self.view.handle_event(cx, event, scope);
        if !self.view.visible() {
            return;
        }
        if let Event::KeyDown(ke) = event {
            if ke.key_code == KeyCode::Escape {
                cx.widget_action(self.widget_uid(), ApprovalAction::Deny);
                return;
            }
        }
        if let Event::Actions(actions) = event {
            if self.view.button(cx, ids!(btn_deny)).clicked(actions) {
                cx.widget_action(self.widget_uid(), ApprovalAction::Deny);
            } else if self.view.button(cx, ids!(btn_approve)).clicked(actions) {
                cx.widget_action(self.widget_uid(), ApprovalAction::ApproveOnce);
            }
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        self.view.draw_walk(cx, scope, walk)
    }
}

impl ApprovalModalRef {
    pub fn sync_pending(&self, cx: &mut Cx, pending: Option<&PendingApproval>, theme: UiTheme, lang: UiLang) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.sync_pending(cx, pending, theme, lang);
        }
    }
    pub fn action(&self, actions: &Actions) -> ApprovalAction {
        if let Some(item) = actions.find_widget_action(self.widget_uid()) {
            return item.cast();
        }
        ApprovalAction::None
    }
}
