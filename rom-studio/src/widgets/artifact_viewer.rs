//! Inline Read-Only Foundry Deck & Tier-2 Signoff Artifact Viewer Modal (ROM-3D Studio v3).
//! Clicking ANY of the 10 artifacts in Verify Card 4 opens this viewer showing the exact generated
//! HSPICE / Ansys RedHawk / Calibre SVRF / ASM / OASIS / JSON / Markdown text + SHA-256 digest!

use crate::i18n::tr;
use crate::model::StudioState;
use crate::theme::{set_btn_light, set_label_light, set_view_light};
use makepad_widgets::*;
use rom_studio::workspace::UiTheme;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum ArtifactViewerAction {
    #[default]
    None,
    Close,
}

script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*

    mod.widgets.ArtifactViewerBase = #(ArtifactViewer::register_widget(vm))

    mod.widgets.ArtifactViewer = set_type_default() do mod.widgets.ArtifactViewerBase{
        visible: false
        width: Fill height: Fill
        align: Align{x: 0.5 y: 0.5}
        padding: 28
        show_bg: true
        draw_bg +: { pixel: fn() { return #x05080DC8 } }

        viewer_box := View{
            width: 860 height: 560 flow: Down spacing: 0
            show_bg: true
            draw_bg +: {
                light_on: instance(0.0)
                pixel: fn() {
                    let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                    sdf.box(0.5, 0.5, self.rect_size.x - 1.0, self.rect_size.y - 1.0, 8.0)
                    sdf.fill_keep(mix(#x0E1420, #xFFFFFF, self.light_on))
                    sdf.stroke(mix(#x2B4266, #x94A3B8, self.light_on), 1.2)
                    return sdf.result
                }
            }
            viewer_hdr := View{
                width: Fill height: 40 flow: Right align: Align{y: 0.5} spacing: 10
                padding: Inset{left: 14 right: 12 top: 0 bottom: 0}
                show_bg: true
                draw_bg +: {
                    light_on: instance(0.0)
                    pixel: fn() {
                        let b = step(self.rect_size.y - 1.0, self.pos.y * self.rect_size.y)
                        return mix(mix(#x0B1019, #xF1F5F9, self.light_on), mix(#x1F2A3F, #xCBD5E1, self.light_on), b)
                    }
                }
                file_title := Label{
                    width: Fill max_lines: 1 text_overflow: Ellipsis text: "tier2_hspice_bitline_tt_ss_ff.sp"
                    draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_BOLD{font_size: 11.4} get_color: fn() { return mix(#x7DD3FC, #x0369A1, self.light_on) } }
                }
                sha_lbl := Label{
                    width: Fit max_lines: 1 text: "SHA256: ..."
                    draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_MONO{font_size: 9.4} get_color: fn() { return mix(#x5BE393, #x15803D, self.light_on) } }
                }
                btn_close := mod.widgets.eda.EdaBtn{ height: 24 text: "Close Esc" }
            }
            View{
                width: Fill height: Fill flow: Down
                padding: Inset{left: 14 right: 14 top: 10 bottom: 12}
                scroll_bars: ScrollBars{ show_scroll_x: true show_scroll_y: true }
                code_body := Label{
                    width: Fill text: ""
                    draw_text +: {
                        light_on: instance(0.0)
                        text_style: mod.widgets.eda.FONT_MONO{font_size: 9.8}
                        get_color: fn() { return mix(#xD8E3F2, #x1E293B, self.light_on) }
                    }
                }
            }
        }
    }
}

#[derive(Script, ScriptHook, Widget)]
pub struct ArtifactViewer {
    #[deref]
    view: View,
    #[rust]
    last_theme: Option<UiTheme>,
}

impl ArtifactViewer {
    pub fn sync_state(&mut self, cx: &mut Cx, st: &StudioState) {
        if self.last_theme != Some(st.layout.theme) {
            self.last_theme = Some(st.layout.theme);
            let lt = st.layout.theme.light_f();
            set_view_light(cx, self.view.view(cx, ids!(viewer_box)), lt);
            set_view_light(cx, self.view.view(cx, ids!(viewer_hdr)), lt);
            set_label_light(cx, self.view.label(cx, ids!(file_title)), lt);
            set_label_light(cx, self.view.label(cx, ids!(sha_lbl)), lt);
            set_label_light(cx, self.view.label(cx, ids!(code_body)), lt);
            set_btn_light(cx, self.view.button(cx, ids!(btn_close)), lt);
        }
        self.view.button(cx, ids!(btn_close)).set_text(cx, tr(st.layout.lang, "Close Esc", "关闭 Esc"));
        if let Some((fname, sha, content)) = &st.artifact_viewer {
            self.view.set_visible(cx, true);
            self.view.label(cx, ids!(file_title)).set_text(cx, fname);
            self.view.label(cx, ids!(sha_lbl)).set_text(cx, &format!("SHA256: {}", sha));
            self.view.label(cx, ids!(code_body)).set_text(cx, content);
            self.view.redraw(cx);
        } else {
            self.view.set_visible(cx, false);
        }
    }
}

impl Widget for ArtifactViewer {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        self.view.handle_event(cx, event, scope);
        if !self.view.visible() {
            return;
        }
        if let Event::KeyDown(ke) = event {
            if ke.key_code == KeyCode::Escape {
                cx.widget_action(self.widget_uid(), ArtifactViewerAction::Close);
                return;
            }
        }
        if let Event::Actions(actions) = event {
            if self.view.button(cx, ids!(btn_close)).clicked(actions) {
                cx.widget_action(self.widget_uid(), ArtifactViewerAction::Close);
            }
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        self.view.draw_walk(cx, scope, walk)
    }
}

impl ArtifactViewerRef {
    pub fn sync_state(&self, cx: &mut Cx, st: &StudioState) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.sync_state(cx, st);
        }
    }
    pub fn action(&self, actions: &Actions) -> ArtifactViewerAction {
        if let Some(item) = actions.find_widget_action(self.widget_uid()) {
            return item.cast();
        }
        ArtifactViewerAction::None
    }
}
