//! Draggable EDA Panel Splitters & Dynamic Resizable Container Slots (ROM-3D Studio v3).
//! Eliminates all fixed pixel pane locks (`inspector_w`, `codex_right_w`, `codex_bottom_h`, `drawer_h`)
//! and enables seamless live mouse dragging + double-click reset + per-pane Maximize (`Fill`).

use makepad_widgets::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub enum SplitterAction {
    #[default]
    None,
    DragDelta(f64),
    Reset,
}

script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*
    use mod.draw.*

    mod.widgets.ResizableSlotBase = #(ResizableSlot::register_widget(vm))
    mod.widgets.ResizableSlot = set_type_default() do mod.widgets.ResizableSlotBase{
        width: Fill height: Fill
    }

    mod.widgets.DragSplitterBase = #(DragSplitter::register_widget(vm))

    mod.widgets.DragSplitterV = set_type_default() do mod.widgets.DragSplitterBase{
        width: 6 height: Fill
        vertical: true
        draw_bg: DrawColor{ color: #x0B0F17 }
        draw_seam: DrawColor{ color: #x1F2738 }
        draw_dot: DrawColor{ color: #x4B5972 }
    }

    mod.widgets.DragSplitterH = set_type_default() do mod.widgets.DragSplitterBase{
        width: Fill height: 6
        vertical: false
        draw_bg: DrawColor{ color: #x0B0F17 }
        draw_seam: DrawColor{ color: #x1F2738 }
        draw_dot: DrawColor{ color: #x4B5972 }
    }
}

/// Thin wrapper around Makepad `View` whose `width`/`height` can be mutated live in Rust
/// without recreating widgets or relying on script-eval hacks.
#[derive(Script, ScriptHook, Widget)]
pub struct ResizableSlot {
    #[deref]
    view: View,
    #[rust]
    fixed_w: Option<f64>,
    #[rust]
    fixed_h: Option<f64>,
    #[rust]
    fill_both: bool,
}

impl ResizableSlot {
    pub fn set_slot_width(&mut self, cx: &mut Cx, w: f64) {
        self.fill_both = false;
        self.fixed_w = Some(w);
        self.fixed_h = None;
        self.view.redraw(cx);
    }

    pub fn set_slot_height(&mut self, cx: &mut Cx, h: f64) {
        self.fill_both = false;
        self.fixed_w = None;
        self.fixed_h = Some(h);
        self.view.redraw(cx);
    }

    pub fn set_slot_fill(&mut self, cx: &mut Cx) {
        self.fill_both = true;
        self.fixed_w = None;
        self.fixed_h = None;
        self.view.redraw(cx);
    }

    pub fn set_slot_visible(&mut self, cx: &mut Cx, visible: bool) {
        self.view.set_visible(cx, visible);
    }
}

impl Widget for ResizableSlot {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        self.view.handle_event(cx, event, scope);
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, mut walk: Walk) -> DrawStep {
        if !self.view.visible {
            return DrawStep::done();
        }
        if self.fill_both {
            walk.width = Size::fill();
            walk.height = Size::fill();
        } else {
            if let Some(w) = self.fixed_w {
                walk.width = Size::Fixed(w);
            }
            if let Some(h) = self.fixed_h {
                walk.height = Size::Fixed(h);
            }
        }
        self.view.draw_walk(cx, scope, walk)
    }
}

impl ResizableSlotRef {
    pub fn set_slot_width(&self, cx: &mut Cx, w: f64) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_slot_width(cx, w);
        }
    }
    pub fn set_slot_height(&self, cx: &mut Cx, h: f64) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_slot_height(cx, h);
        }
    }
    pub fn set_slot_fill(&self, cx: &mut Cx) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_slot_fill(cx);
        }
    }
    pub fn set_slot_visible(&self, cx: &mut Cx, visible: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_slot_visible(cx, visible);
        }
    }
}

/// Interactive vertical or horizontal splitter handle.
#[derive(Script, ScriptHook, Widget)]
pub struct DragSplitter {
    #[uid]
    uid: WidgetUid,
    #[walk]
    walk: Walk,
    #[redraw]
    #[live]
    draw_bg: DrawColor,
    #[redraw]
    #[live]
    draw_seam: DrawColor,
    #[redraw]
    #[live]
    draw_dot: DrawColor,
    #[live(true)]
    vertical: bool,
    #[live(true)]
    visible: bool,
    #[rust]
    area: Area,
    #[rust]
    hovered: bool,
    #[rust]
    dragging: bool,
    #[rust]
    last_pos: DVec2,
    #[rust]
    light_on: f64,
}

impl DragSplitter {
    pub fn set_splitter_visible(&mut self, cx: &mut Cx, v: bool) {
        if self.visible != v {
            self.visible = v;
            self.area.redraw(cx);
        }
    }

    pub fn rect(&self, cx: &Cx) -> Rect {
        if !self.visible {
            return Rect::default();
        }
        self.area.rect(cx)
    }

    fn set_visual_state(&mut self, cx: &mut Cx, hover: f64, drag: f64) {
        self.hovered = hover > 0.5;
        self.dragging = drag > 0.5;
        self.area.redraw(cx);
    }
}

impl Widget for DragSplitter {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        if !self.visible {
            return;
        }
        let uid = self.widget_uid();
        match event.hits(cx, self.area) {
            Hit::FingerHoverIn(_) | Hit::FingerHoverOver(_) => {
                cx.set_cursor(if self.vertical {
                    MouseCursor::ColResize
                } else {
                    MouseCursor::RowResize
                });
                self.set_visual_state(cx, 1.0, if self.dragging { 1.0 } else { 0.0 });
            }
            Hit::FingerHoverOut(_) => {
                if !self.dragging {
                    self.set_visual_state(cx, 0.0, 0.0);
                }
            }
            Hit::FingerDown(fe) => {
                if fe.tap_count >= 2 {
                    self.dragging = false;
                    self.set_visual_state(cx, 0.0, 0.0);
                    cx.widget_action(uid, SplitterAction::Reset);
                    return;
                }
                self.dragging = true;
                self.last_pos = fe.abs;
                cx.set_cursor(if self.vertical {
                    MouseCursor::ColResize
                } else {
                    MouseCursor::RowResize
                });
                self.set_visual_state(cx, 1.0, 1.0);
            }
            Hit::FingerMove(fe) => {
                if self.dragging {
                    let delta = if self.vertical {
                        fe.abs.x - self.last_pos.x
                    } else {
                        fe.abs.y - self.last_pos.y
                    };
                    if delta.abs() >= 0.5 {
                        self.last_pos = fe.abs;
                        cx.widget_action(uid, SplitterAction::DragDelta(delta));
                    }
                }
            }
            Hit::FingerUp(_) => {
                if self.dragging {
                    self.dragging = false;
                    self.set_visual_state(cx, 0.0, 0.0);
                }
            }
            _ => {}
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.visible {
            return DrawStep::done();
        }
        let rect = cx.walk_turtle(walk);
        let light = self.light_on > 0.5;
        let hi = self.hovered || self.dragging;
        self.draw_bg.color = if light {
            if hi { vec4(0.859, 0.918, 0.996, 1.0) } else { vec4(0.902, 0.925, 0.957, 1.0) }
        } else if hi {
            vec4(0.067, 0.110, 0.180, 1.0)
        } else {
            vec4(0.043, 0.059, 0.090, 1.0)
        };
        self.draw_seam.color = if hi {
            vec4(0.039, 0.518, 1.000, 1.0)
        } else if light {
            vec4(0.796, 0.835, 0.882, 1.0)
        } else {
            vec4(0.122, 0.153, 0.220, 1.0)
        };
        self.draw_dot.color = if hi {
            vec4(0.008, 0.518, 0.780, 1.0)
        } else if light {
            vec4(0.392, 0.455, 0.545, 1.0)
        } else {
            vec4(0.294, 0.349, 0.447, 1.0)
        };
        self.draw_bg.draw_abs(cx, rect);
        self.area = self.draw_bg.area();

        let cxp = rect.pos.x + rect.size.x * 0.5;
        let cyp = rect.pos.y + rect.size.y * 0.5;
        if self.vertical {
            self.draw_seam.draw_abs(cx, Rect { pos: dvec2(cxp - 0.5, rect.pos.y), size: dvec2(1.0, rect.size.y) });
            for dy in [-5.0, 0.0, 5.0] {
                self.draw_dot.draw_abs(cx, Rect { pos: dvec2(cxp - 1.0, cyp + dy - 1.0), size: dvec2(2.0, 2.0) });
            }
        } else {
            self.draw_seam.draw_abs(cx, Rect { pos: dvec2(rect.pos.x, cyp - 0.5), size: dvec2(rect.size.x, 1.0) });
            for dx in [-5.0, 0.0, 5.0] {
                self.draw_dot.draw_abs(cx, Rect { pos: dvec2(cxp + dx - 1.0, cyp - 1.0), size: dvec2(2.0, 2.0) });
            }
        }
        DrawStep::done()
    }
}

impl DragSplitterRef {
    pub fn set_light(&self, cx: &mut Cx, lt: f64) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.light_on = lt;
            inner.area.redraw(cx);
        }
    }
    pub fn set_splitter_visible(&self, cx: &mut Cx, v: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_splitter_visible(cx, v);
        }
    }
    pub fn action(&self, actions: &Actions) -> SplitterAction {
        if let Some(item) = actions.find_widget_action(self.widget_uid()) {
            return item.cast();
        }
        SplitterAction::None
    }
    pub fn rect(&self, cx: &Cx) -> Rect {
        if let Some(inner) = self.borrow() {
            return inner.rect(cx);
        }
        Rect::default()
    }
}
