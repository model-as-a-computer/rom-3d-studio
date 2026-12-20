//! Obsidian Dark & Daylight Light Pro-EDA Design System Tokens + GPU Canvas Palette (ROM-3D Studio v4.2).

use makepad_widgets::*;
use rom_studio::workspace::UiTheme;

/// Calibrated GPU canvas palette for `EdaCanvas` & `BottomDrawer` (Obsidian Dark vs Daylight Light Pro).
#[derive(Clone, Copy, Debug)]
pub struct CanvasPalette {
    pub is_light: bool,
    pub bg_outer: Vec4,
    pub bg_cad: Vec4,
    pub bg_card: Vec4,
    pub bg_card_hdr: Vec4,
    pub bg_plot: Vec4,
    pub bg_hud: Vec4,
    pub bg_pill: Vec4,
    pub bg_btn: Vec4,
    pub bg_row_alt: Vec4,
    pub bg_row_hi: Vec4,
    pub border_card: Vec4,
    pub border_plot: Vec4,
    pub border_grid: Vec4,
    pub border_hud: Vec4,
    pub border_split: Vec4,
    pub ruler_bg: Vec4,
    pub txt_primary: Vec4,
    pub txt_secondary: Vec4,
    pub txt_muted: Vec4,
    pub txt_dim: Vec4,
    pub txt_accent: Vec4,
    pub txt_pass: Vec4,
    pub txt_warn: Vec4,
    pub txt_fail: Vec4,
    pub txt_cyan: Vec4,
    pub scope_sig_bg: Vec4,
    pub scope_wave_bg: Vec4,
    pub scope_grp_bg: Vec4,
    pub scope_hdr_bg: Vec4,
    pub scope_grid: Vec4,
}

impl CanvasPalette {
    pub fn for_theme(theme: UiTheme) -> Self {
        match theme {
            UiTheme::Dark => Self {
                is_light: false,
                bg_outer: vec4(0.036, 0.047, 0.068, 1.0),
                bg_cad: vec4(0.032, 0.044, 0.068, 1.0),
                bg_card: vec4(0.047, 0.062, 0.095, 1.0),
                bg_card_hdr: vec4(0.060, 0.080, 0.122, 1.0),
                bg_plot: vec4(0.036, 0.050, 0.080, 1.0),
                bg_hud: vec4(0.043, 0.060, 0.095, 0.93),
                bg_pill: vec4(0.06, 0.09, 0.15, 0.95),
                bg_btn: vec4(0.09, 0.13, 0.21, 0.95),
                bg_row_alt: vec4(0.055, 0.072, 0.108, 0.85),
                bg_row_hi: vec4(0.09, 0.18, 0.30, 0.92),
                border_card: vec4(0.14, 0.19, 0.28, 1.0),
                border_plot: vec4(0.13, 0.17, 0.25, 1.0),
                border_grid: vec4(0.09, 0.12, 0.18, 1.0),
                border_hud: vec4(0.16, 0.30, 0.44, 1.0),
                border_split: vec4(0.15, 0.20, 0.30, 1.0),
                ruler_bg: vec4(0.052, 0.070, 0.106, 1.0),
                txt_primary: vec4(0.92, 0.96, 1.00, 1.0),
                txt_secondary: vec4(0.80, 0.86, 0.95, 1.0),
                txt_muted: vec4(0.58, 0.65, 0.76, 1.0),
                txt_dim: vec4(0.45, 0.52, 0.64, 1.0),
                txt_accent: vec4(0.28, 0.72, 1.00, 1.0),
                txt_pass: vec4(0.36, 0.89, 0.58, 1.0),
                txt_warn: vec4(0.96, 0.74, 0.28, 1.0),
                txt_fail: vec4(0.98, 0.45, 0.45, 1.0),
                txt_cyan: vec4(0.49, 0.83, 0.99, 1.0),
                scope_sig_bg: vec4(0.044, 0.058, 0.088, 1.0),
                scope_wave_bg: vec4(0.028, 0.038, 0.060, 1.0),
                scope_grp_bg: vec4(0.068, 0.090, 0.135, 1.0),
                scope_hdr_bg: vec4(0.052, 0.070, 0.105, 1.0),
                scope_grid: vec4(0.09, 0.12, 0.19, 1.0),
            },
            UiTheme::Light => Self {
                is_light: true,
                bg_outer: vec4(0.925, 0.945, 0.969, 1.0),       // #ECF1F7
                bg_cad: vec4(0.937, 0.955, 0.978, 1.0),         // #EFF4FA blueprint daylight
                bg_card: vec4(0.992, 0.996, 1.000, 1.0),        // #FDFEFF crisp white card
                bg_card_hdr: vec4(0.949, 0.965, 0.984, 1.0),    // #F2F6FB
                bg_plot: vec4(1.000, 1.000, 1.000, 1.0),        // #FFFFFF plot area
                bg_hud: vec4(0.985, 0.992, 1.000, 0.985),       // crisp frosted white HUD
                bg_pill: vec4(0.920, 0.949, 0.984, 0.96),
                bg_btn: vec4(0.910, 0.937, 0.973, 0.96),
                bg_row_alt: vec4(0.957, 0.969, 0.984, 1.0),
                bg_row_hi: vec4(0.847, 0.918, 0.996, 1.0),      // #D8EAFE
                border_card: vec4(0.780, 0.824, 0.882, 1.0),    // #C7D2E1
                border_plot: vec4(0.800, 0.839, 0.894, 1.0),
                border_grid: vec4(0.886, 0.914, 0.949, 1.0),    // #E2E9F2 hairline grid
                border_hud: vec4(0.620, 0.740, 0.865, 1.0),
                border_split: vec4(0.780, 0.824, 0.882, 1.0),
                ruler_bg: vec4(0.945, 0.961, 0.980, 1.0),
                txt_primary: vec4(0.067, 0.098, 0.157, 1.0),    // #111928 deep slate ink
                txt_secondary: vec4(0.180, 0.239, 0.329, 1.0),  // #2E3D54
                txt_muted: vec4(0.329, 0.396, 0.490, 1.0),      // #54657D
                txt_dim: vec4(0.420, 0.486, 0.580, 1.0),        // #6B7C94
                txt_accent: vec4(0.012, 0.412, 0.631, 1.0),     // #0369A1 precision cobalt
                txt_pass: vec4(0.082, 0.502, 0.239, 1.0),       // #15803D emerald
                txt_warn: vec4(0.706, 0.325, 0.035, 1.0),       // #B45309 deep amber
                txt_fail: vec4(0.725, 0.110, 0.110, 1.0),       // #B91C1C crimson
                txt_cyan: vec4(0.012, 0.412, 0.631, 1.0),       // #0369A1
                scope_sig_bg: vec4(0.969, 0.976, 0.988, 1.0),   // #F7F9FC
                scope_wave_bg: vec4(1.000, 1.000, 1.000, 1.0),  // #FFFFFF daylight print mode
                scope_grp_bg: vec4(0.922, 0.945, 0.973, 1.0),
                scope_hdr_bg: vec4(0.945, 0.961, 0.980, 1.0),
                scope_grid: vec4(0.878, 0.906, 0.941, 1.0),
            },
        }
    }
}

pub fn set_btn_light(cx: &mut Cx, mut btn: ButtonRef, lt: f64) {
    script_apply_eval!(cx, btn, {
        draw_bg +: { light_on: #(lt) }
        draw_text +: { light_on: #(lt) }
    });
}

pub fn set_view_light(cx: &mut Cx, mut v: ViewRef, lt: f64) {
    script_apply_eval!(cx, v, {
        draw_bg +: { light_on: #(lt) }
    });
}

pub fn set_label_light(cx: &mut Cx, mut l: LabelRef, lt: f64) {
    script_apply_eval!(cx, l, {
        draw_text +: { light_on: #(lt) }
    });
}

pub fn set_input_light(cx: &mut Cx, mut ti: TextInputRef, lt: f64) {
    script_apply_eval!(cx, ti, {
        draw_bg +: { light_on: #(lt) }
        draw_text +: { light_on: #(lt) }
    });
}

script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*
    use mod.text.*
    use mod.res.*

    mod.widgets.eda = {}

    mod.widgets.eda.FONT_REG = TextStyle{
        font_family: FontFamily{
            latin := FontMember{res: crate_resource("self:resources/fonts/Roboto-Regular.ttf") asc: 0.0 desc: 0.0}
            symbols := FontMember{res: crate_resource("self:resources/fonts/DejaVuSans.ttf") asc: 0.0 desc: 0.0}
        }
        font_size: 11.2
        line_spacing: 1.32
    }

    mod.widgets.eda.FONT_MED = TextStyle{
        font_family: FontFamily{
            latin := FontMember{res: crate_resource("self:resources/fonts/Roboto-Medium.ttf") asc: 0.0 desc: 0.0}
            symbols := FontMember{res: crate_resource("self:resources/fonts/DejaVuSans.ttf") asc: 0.0 desc: 0.0}
        }
        font_size: 11.0
        line_spacing: 1.32
    }

    mod.widgets.eda.FONT_BOLD = TextStyle{
        font_family: FontFamily{
            latin := FontMember{res: crate_resource("self:resources/fonts/Roboto-Bold.ttf") asc: 0.0 desc: 0.0}
            symbols := FontMember{res: crate_resource("self:resources/fonts/DejaVuSans.ttf") asc: 0.0 desc: 0.0}
        }
        font_size: 11.5
        line_spacing: 1.30
    }

    mod.widgets.eda.FONT_MONO = TextStyle{
        font_family: FontFamily{
            latin := FontMember{res: crate_resource("self:resources/fonts/RobotoMono-Regular.ttf") asc: 0.0 desc: 0.0}
            symbols := FontMember{res: crate_resource("self:resources/fonts/DejaVuSans.ttf") asc: 0.0 desc: 0.0}
        }
        font_size: 10.0
        line_spacing: 1.32
    }

    // Quiet architectural button (Dark Obsidian / Daylight Light)
    mod.widgets.eda.EdaBtn = Button{
        width: Fit height: 24
        padding: Inset{left: 9 right: 9 top: 0 bottom: 0}
        margin: 0
        draw_bg +: {
            active_on: instance(0.0)
            light_on: instance(0.0)
            pixel: fn() {
                let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                sdf.box(0.5, 0.5, self.rect_size.x - 1.0, self.rect_size.y - 1.0, 4.0)
                let d_idle = mix(#x141A26, #x1B273C, self.active_on)
                let d_hov = mix(#x1C2434, #x22334F, self.active_on)
                let d_bdr = mix(#x252F44, #x2E62A6, self.active_on)
                let l_idle = mix(#xFFFFFF, #xDBEAFE, self.active_on)
                let l_hov = mix(#xF1F5F9, #xBFDBFE, self.active_on)
                let l_bdr = mix(#xCBD5E1, #x3B82F6, self.active_on)
                let idle = mix(d_idle, l_idle, self.light_on)
                let hov = mix(d_hov, l_hov, self.light_on)
                let bdr = mix(d_bdr, l_bdr, self.light_on)
                sdf.fill_keep(mix(idle, hov, self.hover))
                sdf.stroke(mix(bdr, #x2563EB, self.hover * 0.45), 1.0)
                return sdf.result
            }
        }
        draw_text +: {
            light_on: instance(0.0)
            text_style: mod.widgets.eda.FONT_MED{font_size: 10.4}
            get_color: fn() { return mix(#xD7E0EE, #x1E293B, self.light_on) }
        }
    }

    // Compact segmented option button inside Left Parametric Inspector & Toolbars
    mod.widgets.eda.SegBtn = Button{
        width: Fill height: 20
        padding: Inset{left: 4 right: 4 top: 0 bottom: 0}
        margin: 0
        draw_bg +: {
            active_on: instance(0.0)
            light_on: instance(0.0)
            pixel: fn() {
                let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                sdf.box(0.5, 0.5, self.rect_size.x - 1.0, self.rect_size.y - 1.0, 2.8)
                let d_idle = mix(#x0B0F17, #x1B273C, self.active_on)
                let d_hov = mix(#x151D2C, #x21324E, self.active_on)
                let d_bdr = mix(#x0B0F17, #x2E5A94, self.active_on)
                let l_idle = mix(#xF1F5F9, #xFFFFFF, self.active_on)
                let l_hov = mix(#xE2E8F0, #xEFF6FF, self.active_on)
                let l_bdr = mix(#xE2E8F0, #x3B82F6, self.active_on)
                let idle = mix(d_idle, l_idle, self.light_on)
                let hov = mix(d_hov, l_hov, self.light_on)
                let bdr = mix(d_bdr, l_bdr, self.light_on)
                sdf.fill_keep(mix(idle, hov, self.hover))
                sdf.stroke(bdr, 1.0)
                return sdf.result
            }
        }
        draw_text +: {
            active_on: instance(0.0)
            light_on: instance(0.0)
            text_style: mod.widgets.eda.FONT_MONO{font_size: 9.4}
            get_color: fn() {
                let d_c = mix(#x7D8A9E, #xECF4FF, self.active_on)
                let l_c = mix(#x475569, #x0369A1, self.active_on)
                return mix(d_c, l_c, self.light_on)
            }
        }
    }

    // Fit-width mini toolbar toggle (2D/2.5D/3D, Base/D0..D5, Overlays)
    mod.widgets.eda.MiniSegBtn = Button{
        width: Fit height: 21
        padding: Inset{left: 8 right: 8 top: 0 bottom: 0}
        margin: 0
        draw_bg +: {
            active_on: instance(0.0)
            light_on: instance(0.0)
            pixel: fn() {
                let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                sdf.box(0.5, 0.5, self.rect_size.x - 1.0, self.rect_size.y - 1.0, 3.0)
                let d_idle = mix(#x090D14, #x1A2538, self.active_on)
                let d_hov = mix(#x131B29, #x21314B, self.active_on)
                let d_bdr = mix(#x1A2232, #x2E5A94, self.active_on)
                let l_idle = mix(#xF8FAFC, #xDBEAFE, self.active_on)
                let l_hov = mix(#xE2E8F0, #xBFDBFE, self.active_on)
                let l_bdr = mix(#xCBD5E1, #x3B82F6, self.active_on)
                let idle = mix(d_idle, l_idle, self.light_on)
                let hov = mix(d_hov, l_hov, self.light_on)
                let bdr = mix(d_bdr, l_bdr, self.light_on)
                sdf.fill_keep(mix(idle, hov, self.hover))
                sdf.stroke(bdr, 1.0)
                return sdf.result
            }
        }
        draw_text +: {
            active_on: instance(0.0)
            light_on: instance(0.0)
            text_style: mod.widgets.eda.FONT_MONO{font_size: 9.6}
            get_color: fn() {
                let d_c = mix(#x818EA4, #xEFF5FF, self.active_on)
                let l_c = mix(#x475569, #x0369A1, self.active_on)
                return mix(d_c, l_c, self.light_on)
            }
        }
    }

    // 3-Perspective Segmented Tab (Explore | Physical | Verify)
    mod.widgets.eda.PerspTabBtn = Button{
        width: Fit height: 24
        padding: Inset{left: 14 right: 14 top: 0 bottom: 0}
        margin: 0
        draw_bg +: {
            is_active: instance(0.0)
            light_on: instance(0.0)
            pixel: fn() {
                let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                sdf.box(0.5, 0.5, self.rect_size.x - 1.0, self.rect_size.y - 1.0, 3.5)
                let d_bg = mix(#x0A0D13, #x1A2233, self.is_active)
                let d_bdr = mix(#x0A0D13, #x2D3C58, self.is_active)
                let d_hov = #x151D2B
                let l_bg = mix(#xE2E8F0, #xFFFFFF, self.is_active)
                let l_bdr = mix(#xE2E8F0, #x94A3B8, self.is_active)
                let l_hov = #xEDF2F7
                let bg = mix(d_bg, l_bg, self.light_on)
                let bdr = mix(d_bdr, l_bdr, self.light_on)
                let hov = mix(d_hov, l_hov, self.light_on)
                sdf.fill_keep(mix(bg, hov, self.hover * (1.0 - self.is_active)))
                sdf.stroke(bdr, 1.0)
                return sdf.result
            }
        }
        draw_text +: {
            is_active: instance(0.0)
            light_on: instance(0.0)
            text_style: mod.widgets.eda.FONT_MED{font_size: 11.2}
            get_color: fn() {
                let d_c = mix(#x8A96AB, #xF2F6FC, self.is_active)
                let l_c = mix(#x475569, #x0F172A, self.is_active)
                return mix(d_c, l_c, self.light_on)
            }
        }
    }

    // Primary Precision Blue CTA
    mod.widgets.eda.PrimaryBtn = Button{
        width: Fit height: 25
        padding: Inset{left: 12 right: 12 top: 0 bottom: 0}
        margin: 0
        draw_bg +: {
            pixel: fn() {
                let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                sdf.box(0.5, 0.5, self.rect_size.x - 1.0, self.rect_size.y - 1.0, 4.0)
                sdf.fill_keep(mix(#x0A6FD6, #x1C84F0, self.hover))
                sdf.stroke(#x3898FF, 1.0)
                return sdf.result
            }
        }
        draw_text +: {
            text_style: mod.widgets.eda.FONT_BOLD{font_size: 10.6}
            get_color: fn() { return #xFFFFFF }
        }
    }

    // Amber Approval CTA
    mod.widgets.eda.AmberBtn = Button{
        width: Fit height: 28
        padding: Inset{left: 14 right: 14 top: 0 bottom: 0}
        margin: 0
        draw_bg +: {
            pixel: fn() {
                let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                sdf.box(0.5, 0.5, self.rect_size.x - 1.0, self.rect_size.y - 1.0, 4.5)
                sdf.fill_keep(mix(#xDC8B18, #xF0A028, self.hover))
                sdf.stroke(#xF8BA50, 1.0)
                return sdf.result
            }
        }
        draw_text +: {
            text_style: mod.widgets.eda.FONT_BOLD{font_size: 10.8}
            get_color: fn() { return #x090C11 }
        }
    }

    // Codex / Scope Pill Button in Top Bar
    mod.widgets.eda.CodexPillBtn = Button{
        width: Fit height: 24
        padding: Inset{left: 10 right: 10 top: 0 bottom: 0}
        margin: 0
        draw_bg +: {
            open_on: instance(1.0)
            light_on: instance(0.0)
            pixel: fn() {
                let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                sdf.box(0.5, 0.5, self.rect_size.x - 1.0, self.rect_size.y - 1.0, 4.0)
                let d_bg = mix(#x141A26, #x102540, self.open_on)
                let d_bdr = mix(#x252F44, #x0A84FF, self.open_on)
                let d_hov = #x173457
                let l_bg = mix(#xFFFFFF, #xDBEAFE, self.open_on)
                let l_bdr = mix(#xCBD5E1, #x2563EB, self.open_on)
                let l_hov = #xBFDBFE
                let bg = mix(d_bg, l_bg, self.light_on)
                let bdr = mix(d_bdr, l_bdr, self.light_on)
                let hov = mix(d_hov, l_hov, self.light_on)
                sdf.fill_keep(mix(bg, hov, self.hover))
                sdf.stroke(bdr, 1.0)
                return sdf.result
            }
        }
        draw_text +: {
            light_on: instance(0.0)
            text_style: mod.widgets.eda.FONT_BOLD{font_size: 10.6}
            get_color: fn() { return mix(#xCFE6FF, #x1D4ED8, self.light_on) }
        }
    }

    // Searchable Cmd+K trigger pill in Top Bar
    mod.widgets.eda.CmdKPillBtn = Button{
        width: Fit height: 24
        padding: Inset{left: 10 right: 10 top: 0 bottom: 0}
        margin: 0
        draw_bg +: {
            light_on: instance(0.0)
            pixel: fn() {
                let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                sdf.box(0.5, 0.5, self.rect_size.x - 1.0, self.rect_size.y - 1.0, 4.0)
                let idle = mix(#x0B0F17, #xFFFFFF, self.light_on)
                let hov = mix(#x131B2A, #xF1F5F9, self.light_on)
                let bdr = mix(#x232D42, #xCBD5E1, self.light_on)
                sdf.fill_keep(mix(idle, hov, self.hover))
                sdf.stroke(mix(bdr, #x3B82F6, self.hover * 0.6), 1.0)
                return sdf.result
            }
        }
        draw_text +: {
            light_on: instance(0.0)
            text_style: mod.widgets.eda.FONT_MONO{font_size: 10.0}
            get_color: fn() { return mix(#x8C9BB2, #x475569, self.light_on) }
        }
    }

    // Segmented group container (inset pill)
    mod.widgets.eda.SegGroup = View{
        width: Fill height: Fit flow: Right spacing: 2
        padding: Inset{left: 2 right: 2 top: 2 bottom: 2}
        show_bg: true
        draw_bg +: {
            light_on: instance(0.0)
            pixel: fn() {
                let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                sdf.box(0.5, 0.5, self.rect_size.x - 1.0, self.rect_size.y - 1.0, 4.0)
                sdf.fill_keep(mix(#x0A0E15, #xE2E8F0, self.light_on))
                sdf.stroke(mix(#x1D2536, #xCBD5E1, self.light_on), 1.0)
                return sdf.result
            }
        }
    }

    // Proofbar atomic gate chip (clickable to cross-probe)
    mod.widgets.eda.GateChip = Button{
        width: Fit height: 20
        padding: Inset{left: 6 right: 6 top: 0 bottom: 0}
        margin: 0
        draw_bg +: {
            pass_on: instance(1.0)
            light_on: instance(0.0)
            pixel: fn() {
                let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                sdf.box(0.5, 0.5, self.rect_size.x - 1.0, self.rect_size.y - 1.0, 3.0)
                let d_bg = mix(#x261216, #x0E1B16, self.pass_on)
                let d_bdr = mix(#x6E2730, #x1F4F38, self.pass_on)
                let l_bg = mix(#xFEE2E2, #xDCFCE7, self.pass_on)
                let l_bdr = mix(#xFCA5A5, #x86EFAC, self.pass_on)
                let bg = mix(d_bg, l_bg, self.light_on)
                let bdr = mix(d_bdr, l_bdr, self.light_on)
                let hov = mix(#x1A2538, #xDBEAFE, self.light_on)
                sdf.fill_keep(mix(bg, hov, self.hover * 0.5))
                sdf.stroke(bdr, 1.0)
                return sdf.result
            }
        }
        draw_text +: {
            pass_on: instance(1.0)
            light_on: instance(0.0)
            text_style: mod.widgets.eda.FONT_MONO{font_size: 9.5}
            get_color: fn() {
                let d_c = mix(#xFF8787, #x6EE7A8, self.pass_on)
                let l_c = mix(#xB91C1C, #x15803D, self.pass_on)
                return mix(d_c, l_c, self.light_on)
            }
        }
    }

    // Quick-prompt chip in Codex composer
    mod.widgets.eda.PromptChip = Button{
        width: Fit height: 22
        padding: Inset{left: 8 right: 8 top: 0 bottom: 0}
        margin: 0
        draw_bg +: {
            light_on: instance(0.0)
            pixel: fn() {
                let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                sdf.box(0.5, 0.5, self.rect_size.x - 1.0, self.rect_size.y - 1.0, 3.5)
                let idle = mix(#x141C2B, #xFFFFFF, self.light_on)
                let hov = mix(#x1B2940, #xEFF6FF, self.light_on)
                let bdr = mix(#x26344E, #xCBD5E1, self.light_on)
                sdf.fill_keep(mix(idle, hov, self.hover))
                sdf.stroke(mix(bdr, #x3B82F6, self.hover * 0.7), 1.0)
                return sdf.result
            }
        }
        draw_text +: {
            light_on: instance(0.0)
            text_style: mod.widgets.eda.FONT_REG{font_size: 9.8}
            get_color: fn() { return mix(#xB8C7DD, #x1E293B, self.light_on) }
        }
    }

    // Inspector section header label
    mod.widgets.eda.SecHdr = Label{
        width: Fill max_lines: 1 text: ""
        draw_text +: {
            light_on: instance(0.0)
            text_style: mod.widgets.eda.FONT_BOLD{font_size: 9.2}
            get_color: fn() { return mix(#x5F6D85, #x64748B, self.light_on) }
        }
    }

    // Parameter row title label
    mod.widgets.eda.ParamTitle = Label{
        width: Fill max_lines: 1 text_overflow: Ellipsis text: ""
        draw_text +: {
            light_on: instance(0.0)
            text_style: mod.widgets.eda.FONT_REG{font_size: 10.0}
            get_color: fn() { return mix(#xA9B6CA, #x334155, self.light_on) }
        }
    }

    // Parameter row value readout label
    mod.widgets.eda.ParamVal = Label{
        width: Fit max_lines: 1 text: ""
        draw_text +: {
            light_on: instance(0.0)
            text_style: mod.widgets.eda.FONT_MONO{font_size: 9.4}
            get_color: fn() { return mix(#x7E96B8, #x0369A1, self.light_on) }
        }
    }

    // Collapsible Hierarchy Tree Node Button (left inspector)
    mod.widgets.eda.TreeNodeBtn = Button{
        width: Fill height: 24
        padding: Inset{left: 6 right: 6 top: 0 bottom: 0}
        margin: 0
        align: Align{x: 0.0 y: 0.5}
        draw_bg +: {
            is_open: instance(1.0)
            has_diff: instance(0.0)
            light_on: instance(0.0)
            pixel: fn() {
                let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                sdf.box(0.5, 0.5, self.rect_size.x - 1.0, self.rect_size.y - 1.0, 3.5)
                let d_base = mix(#x0D121B, #x121926, self.is_open)
                let d_hov = mix(#x151E2E, #x192336, self.is_open)
                let d_bdr = mix(#x1A2233, #x25334C, self.is_open)
                let l_base = mix(#xEEF3F8, #xE2EBF5, self.is_open)
                let l_hov = mix(#xE2E8F0, #xD7E4F3, self.is_open)
                let l_bdr = mix(#xD4DEE9, #xB6C8DF, self.is_open)
                let base = mix(d_base, l_base, self.light_on)
                let hov = mix(d_hov, l_hov, self.light_on)
                let bdr = mix(d_bdr, l_bdr, self.light_on)
                sdf.fill_keep(mix(base, hov, self.hover))
                sdf.stroke(bdr, 1.0)
                // Right-edge cyan/blue diff dot when any child differs from baseline
                let dx = self.pos.x * self.rect_size.x - (self.rect_size.x - 9.0)
                let dy = self.pos.y * self.rect_size.y - (self.rect_size.y * 0.5)
                let d2 = dx * dx + dy * dy
                let dot = (1.0 - smoothstep(2.2, 3.2, sqrt(d2))) * self.has_diff
                let dot_col = mix(#x38BDF8, #x0284C7, self.light_on)
                return mix(sdf.result, dot_col, dot)
            }
        }
        draw_text +: {
            is_open: instance(1.0)
            light_on: instance(0.0)
            text_style: mod.widgets.eda.FONT_BOLD{font_size: 9.6}
            get_color: fn() {
                let d_c = mix(#x8A98B0, #xDCE7F7, self.is_open)
                let l_c = mix(#x475569, #x0F172A, self.is_open)
                return mix(d_c, l_c, self.light_on)
            }
        }
    }

    // Compact numeric / search text input for parameter tree & modals
    mod.widgets.eda.EdaTextInput = TextInput{
        width: Fill height: 22
        padding: Inset{left: 6 right: 6 top: 3 bottom: 3}
        is_multiline: false
        draw_bg +: {
            light_on: instance(0.0)
            pixel: fn() {
                let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                sdf.box(0.5, 0.5, self.rect_size.x - 1.0, self.rect_size.y - 1.0, 3.0)
                sdf.fill_keep(mix(#x080B10, #xFFFFFF, self.light_on))
                let idle_bdr = mix(#x212B3E, #xCBD5E1, self.light_on)
                let foc_bdr = mix(#x0A84FF, #x0284C7, self.light_on)
                sdf.stroke(mix(idle_bdr, foc_bdr, self.focus), 1.0)
                return sdf.result
            }
        }
        draw_text +: {
            light_on: instance(0.0)
            text_style: mod.widgets.eda.FONT_MONO{font_size: 9.6}
            get_color: fn() {
                let ink = mix(#xE6EEF8, #x0F172A, self.light_on)
                let emp = mix(#x5A677D, #x94A3B8, self.light_on)
                return mix(ink, emp, self.empty)
            }
        }
    }

    // Modal / Panel subtle tab pill
    mod.widgets.eda.ModalTabBtn = Button{
        width: Fit height: 26
        padding: Inset{left: 12 right: 12 top: 0 bottom: 0}
        margin: 0
        draw_bg +: {
            active_on: instance(0.0)
            light_on: instance(0.0)
            pixel: fn() {
                let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                sdf.box(0.5, 0.5, self.rect_size.x - 1.0, self.rect_size.y - 1.0, 4.0)
                let d_idle = mix(#x0D121B, #x16243A, self.active_on)
                let d_bdr = mix(#x1E2739, #x2E62A6, self.active_on)
                let d_hov = #x1B2B44
                let l_idle = mix(#xF1F5F9, #xDBEAFE, self.active_on)
                let l_bdr = mix(#xCBD5E1, #x2563EB, self.active_on)
                let l_hov = #xE2E8F0
                let idle = mix(d_idle, l_idle, self.light_on)
                let bdr = mix(d_bdr, l_bdr, self.light_on)
                let hov = mix(d_hov, l_hov, self.light_on)
                sdf.fill_keep(mix(idle, hov, self.hover * 0.6))
                sdf.stroke(bdr, 1.0)
                return sdf.result
            }
        }
        draw_text +: {
            active_on: instance(0.0)
            light_on: instance(0.0)
            text_style: mod.widgets.eda.FONT_BOLD{font_size: 10.4}
            get_color: fn() {
                let d_c = mix(#x8594AB, #xEFF5FF, self.active_on)
                let l_c = mix(#x475569, #x1D4ED8, self.active_on)
                return mix(d_c, l_c, self.light_on)
            }
        }
    }
}
