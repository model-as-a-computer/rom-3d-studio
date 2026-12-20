//! Instant `⌘K` Searchable Command Palette Modal (ROM-3D Studio v3).
//! Covers Workspace (Save/SaveAs/Open/Models/Profiles/Undo/Redo), Viewports (Fit/Ruler/Maximize/2.5D/IR-Drop),
//! Multi-Physics Solvers, and Local Codex MCP with working ArrowUp/ArrowDown keyboard selection!

use crate::i18n::tr;
use crate::theme::{set_btn_light, set_label_light, set_view_light};
use makepad_widgets::*;
use rom_studio::workspace::{UiLang, UiTheme};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CommandPaletteAction {
    #[default]
    None,
    Close,
    SaveProject,
    OpenWorkspaceModal,
    OpenModelsTab,
    OpenConfigWindow,
    Undo,
    Redo,
    RunTier1Ss85,
    ToggleScopeTool,
    RunParetoSweep,
    OverlayIrDrop,
    Fit2DView,
    ToggleRulerTool,
    View25dExploded,
    FocusHotspot,
    SwitchCornerSs85,
    AskCodexOptimizeBom,
    OpenCodexSetup,
    OpenHelpModal,
    ToggleLanguage,
    ToggleTheme,
}

script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*

    mod.widgets.CommandPaletteBase = #(CommandPalette::register_widget(vm))

    let CmdRow = Button{
        width: Fill height: 28
        align: Align{x: 0.0 y: 0.5}
        padding: Inset{left: 14 right: 14 top: 0 bottom: 0}
        margin: 0
        draw_bg +: {
            hi: instance(0.0)
            light_on: instance(0.0)
            pixel: fn() {
                let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                let bg = mix(mix(#x121824, #xFFFFFF, self.light_on), mix(#x152742, #xE0F2FE, self.light_on), max(self.hi, self.hover))
                sdf.rect(0.0, 0.0, self.rect_size.x, self.rect_size.y)
                sdf.fill(bg)
                let bar = 1.0 - step(2.0, self.pos.x * self.rect_size.x)
                let accent = mix(#x00000000, #x0A84FF, max(self.hi, self.hover) * bar)
                return mix(bg, accent, accent.w)
            }
        }
        draw_text +: {
            light_on: instance(0.0)
            text_style: mod.widgets.eda.FONT_REG{font_size: 10.6}
            get_color: fn() {
                let base = mix(#xC9D5E8, #x1E293B, self.light_on)
                let hi_c = mix(#xFFFFFF, #x0369A1, self.light_on)
                return mix(base, hi_c, self.hover)
            }
        }
    }

    mod.widgets.CommandPalette = set_type_default() do mod.widgets.CommandPaletteBase{
        visible: false
        width: Fill height: Fill
        align: Align{x: 0.5 y: 0.12}
        padding: 20
        show_bg: true
        draw_bg +: {
            pixel: fn() { return #x05080DA8 }
        }

        palette_box := View{
            width: 630 height: Fit flow: Down spacing: 0
            show_bg: true
            draw_bg +: {
                light_on: instance(0.0)
                pixel: fn() {
                    let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                    sdf.box(0.5, 0.5, self.rect_size.x - 1.0, self.rect_size.y - 1.0, 8.0)
                    sdf.fill_keep(mix(#x121824, #xFFFFFF, self.light_on))
                    sdf.stroke(mix(#x2E4060, #x94A3B8, self.light_on), 1.2)
                    return sdf.result
                }
            }

            // Search Input Row
            search_row := View{
                width: Fill height: 40 flow: Right align: Align{y: 0.5} spacing: 8
                padding: Inset{left: 14 right: 12 top: 0 bottom: 0}
                show_bg: true
                draw_bg +: {
                    light_on: instance(0.0)
                    pixel: fn() {
                        let b = step(self.rect_size.y - 1.0, self.pos.y * self.rect_size.y)
                        return mix(mix(#x0D121B, #xF1F5F9, self.light_on), mix(#x222D42, #xCBD5E1, self.light_on), b)
                    }
                }
                cmdk_badge := Label{
                    width: Fit max_lines: 1 text: "⌘K"
                    draw_text +: {
                        light_on: instance(0.0)
                        text_style: mod.widgets.eda.FONT_MONO{font_size: 11.2}
                        get_color: fn() { return mix(#x3898FF, #x0284C7, self.light_on) }
                    }
                }
                search_wrap := View{
                    width: Fill height: Fit
                    search_input := TextInput{
                        width: Fill height: 26
                        text: ""
                        empty_text: "Type a command (save, model, theme, 中文, undo, ruler, tier-1)…"
                        draw_bg +: { pixel: fn() { return #x00000000 } }
                        draw_text +: {
                            light_on: instance(0.0)
                            get_color: fn() {
                                let ink = mix(#xE6EEF8, #x0F172A, self.light_on)
                                let emp = mix(#x5A677D, #x94A3B8, self.light_on)
                                return mix(ink, emp, self.empty)
                            }
                        }
                    }
                }
                btn_esc := mod.widgets.eda.EdaBtn{ height: 22 text: "ESC" }
            }

            // Scrollable Categorized Instant Actions (19 wired commands!)
            View{
                width: Fill height: 430 flow: Down spacing: 0
                padding: Inset{top: 5 bottom: 5 left: 0 right: 0}
                scroll_bars: ScrollBars{ show_scroll_x: false show_scroll_y: true }

                cat_0 := Label{ width: Fill padding: Inset{left: 14 right: 14 top: 3 bottom: 2} text: "PROJECT, MODELS & HISTORY" draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_BOLD{font_size: 8.8} get_color: fn() { return mix(#x5F6E88, #x64748B, self.light_on) } } }
                cmd_save := CmdRow{ text: "💾  Save Active Workspace (.romproj)                                    ⌘S" }
                cmd_open := CmdRow{ text: "📂  Open / Save As Project & Profile Hub                                ⌘O" }
                cmd_models := CmdRow{ text: "🧠  Switch AI Model or Import HuggingFace config.json                   ⇧⌘M" }
                cmd_config := CmdRow{ text: "⚙  Open Project Config Window (Load / Edit / Save JSON)                ⇧⌘," }
                cmd_undo := CmdRow{ text: "↶  Undo Last Design Mutation                                           ⌘Z" }
                cmd_redo := CmdRow{ text: "↷  Redo Design Mutation                                               ⇧⌘Z" }

                cat_1 := Label{ width: Fill padding: Inset{left: 14 right: 14 top: 6 bottom: 2} text: "PHYSICS & MULTI-FIDELITY INSTRUMENTS" draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_BOLD{font_size: 8.8} get_color: fn() { return mix(#x5F6E88, #x64748B, self.light_on) } } }
                cmd_tier1 := CmdRow{ text: "▶  Run Tier-1 Fine-FEM (48×48) & SPICE3 Calibration (SS 85°C)        ⇧⌘V" }
                cmd_scope := CmdRow{ text: "〜  Toggle Mixed-Signal Scope Oscilloscope & RTL Analyzer (VCD)        ⌘4" }
                cmd_pareto := CmdRow{ text: "▶  Run Live Pareto DSE Sweep                                         ⇧⌘P" }
                cmd_ir := CmdRow{ text: "▶  Overlay: Switch Physical Viewport to 3D PDN IR-Drop (mV)           ⌥2" }

                cat_2 := Label{ width: Fill padding: Inset{left: 14 right: 14 top: 6 bottom: 2} text: "CAD VIEWPORT, RULER & CORNERS" draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_BOLD{font_size: 8.8} get_color: fn() { return mix(#x5F6E88, #x64748B, self.light_on) } } }
                cmd_fit := CmdRow{ text: "⌖  2D Floorplan: Fit Die to View (Reset Zoom & Pan)                    F" }
                cmd_ruler := CmdRow{ text: "📏  2D Floorplan: Toggle Spatial Measurement Ruler (mm / µm)            M" }
                cmd_25d := CmdRow{ text: "▶  Switch Physical Viewport to 2.5D Exploded Stack (Z-Spread)         ⌥5" }
                cmd_hot := CmdRow{ text: "▶  Focus Worst Thermal Hotspot (Base MAC Core)                        ⌘." }
                cmd_ss85 := CmdRow{ text: "▶  Switch Active PVT Corner to SS 85°C · 0.72V Worst-Case             ⌥S" }

                cat_3 := Label{ width: Fill padding: Inset{left: 14 right: 14 top: 6 bottom: 2} text: "LOCAL CODEX AGENT & APPEARANCE" draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_BOLD{font_size: 8.8} get_color: fn() { return mix(#x5F6E88, #x64748B, self.light_on) } } }
                cmd_codex_opt := CmdRow{ text: "✦  Ask Codex: Minimize 10K BOM under Skydive 5fps ≥ 500 t/s            ↵" }
                cmd_codex_setup := CmdRow{ text: "⚙  Open Local Codex Connection & MCP Bridge Diagnostics               ⌘," }
                cmd_help := CmdRow{ text: "📖  Open EE Quick-Start Guide, Physics Glossary & Shortcuts            F1" }
                cmd_lang := CmdRow{ text: "🌐  Toggle UI Language: English / 简体中文                              EN/中" }
                cmd_theme := CmdRow{ text: "☀  Toggle Color Theme: Obsidian Dark / Daylight Light                 ☾/☀" }
            }

            // Footer
            cmd_footer := View{
                width: Fill height: 26 flow: Right align: Align{y: 0.5}
                padding: Inset{left: 14 right: 14 top: 0 bottom: 0}
                show_bg: true
                draw_bg +: {
                    light_on: instance(0.0)
                    pixel: fn() {
                        let t = 1.0 - step(1.0, self.pos.y * self.rect_size.y)
                        return mix(mix(#x0B0F17, #xF1F5F9, self.light_on), mix(#x1E2738, #xCBD5E1, self.light_on), t)
                    }
                }
                foot_l := Label{
                    width: Fill max_lines: 1 text: "↑/↓ select · Enter run · Esc close"
                    draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_MONO{font_size: 9.2} get_color: fn() { return mix(#x6D7B94, #x475569, self.light_on) } }
                }
                foot_r := Label{
                    width: Fit max_lines: 1 text: "All 19 shortcuts wired · Local Codex MCP"
                    draw_text +: { light_on: instance(0.0) text_style: mod.widgets.eda.FONT_MONO{font_size: 9.2} get_color: fn() { return mix(#x5C9EE6, #x0284C7, self.light_on) } }
                }
            }
        }
    }
}

#[derive(Script, ScriptHook, Widget)]
pub struct CommandPalette {
    #[deref]
    view: View,
    #[rust]
    visible_indices: Vec<usize>,
    #[rust]
    selected_pos: usize,
    #[rust]
    last_theme: Option<UiTheme>,
    #[rust]
    last_lang: Option<UiLang>,
}

const CMD_SPEC: [(&str, &str, &str, CommandPaletteAction); 20] = [
    ("save workspace romproj project 保存 工作区", "💾  Save Active Workspace (.romproj)                                    ⌘S", "💾  保存当前工作区 (.romproj)  [⌘S]", CommandPaletteAction::SaveProject),
    ("open save as project profile hub romproj 打开 另存为 项目", "📂  Open / Save As Project & Profile Hub                                ⌘O", "📂  打开 / 另存为项目与方案中心  [⌘O]", CommandPaletteAction::OpenWorkspaceModal),
    ("switch ai model import huggingface config json qwen deepseek llama mistral 模型 导入", "🧠  Switch AI Model or Import HuggingFace config.json                   ⇧⌘M", "🧠  切换 AI 模型或导入 HuggingFace config.json  [⇧⌘M]", CommandPaletteAction::OpenModelsTab),
    ("config configuration window json parameters process 7nm 14nm 20nm price sram sdram ssd 配置 参数 价格", "⚙  Open Project Config Window (Load / Edit / Save JSON)                ⇧⌘,", "⚙  打开项目参数配置窗口 (加载 / 编辑 / 保存 JSON)  [⇧⌘,]", CommandPaletteAction::OpenConfigWindow),
    ("undo history design mutation 撤销", "↶  Undo Last Design Mutation                                           ⌘Z", "↶  撤销上一步设计修改  [⌘Z]", CommandPaletteAction::Undo),
    ("redo history design mutation 重做", "↷  Redo Design Mutation                                               ⇧⌘Z", "↷  重做设计修改  [⇧⌘Z]", CommandPaletteAction::Redo),
    ("tier1 calculix ngspice bsim4 verilator bch calibration ss 85 verify 校验 校准 三引擎", "▶  Run Tier-1 (CalculiX 3D FEA + ngspice BSIM4 + Verilator BCH)      ⇧⌘V", "▶  运行 Tier-1 三引擎校验 (CalculiX + ngspice + Verilator)  [⇧⌘V]", CommandPaletteAction::RunTier1Ss85),
    ("scope oscilloscope waveform vcd fst wellen logic analyzer tool rtl 示波器 波形", "〜  Toggle Mixed-Signal Scope Oscilloscope & RTL Analyzer (VCD)        ⌘4", "〜  打开/关闭 混合信号示波器与 RTL 波形分析器 (VCD)  [⌘4]", CommandPaletteAction::ToggleScopeTool),
    ("pareto dse sweep frontier 帕累托 扫参", "▶  Run Live Pareto DSE Sweep                                         ⇧⌘P", "▶  运行实时帕累托设计空间扫参 (Pareto DSE)  [⇧⌘P]", CommandPaletteAction::RunParetoSweep),
    ("overlay pdn ir drop mv 压降", "▶  Overlay: Switch Physical Viewport to 3D PDN IR-Drop (mV)           ⌥2", "▶  物理场叠加: 切换为 3D PDN 供电压降 (IR-Drop mV)  [⌥2]", CommandPaletteAction::OverlayIrDrop),
    ("fit view 2d floorplan zoom reset 适配 缩放", "⌖  2D Floorplan: Fit Die to View (Reset Zoom & Pan)                    F", "⌖  2D 平面布局: 裸片自适应居中 (重置缩放与平移)  [F]", CommandPaletteAction::Fit2DView),
    ("ruler measure distance mm um 2d floorplan 标尺 测量", "📏  2D Floorplan: Toggle Spatial Measurement Ruler (mm / µm)            M", "📏  2D 平面布局: 切换空间测距标尺 (mm / µm)  [M]", CommandPaletteAction::ToggleRulerTool),
    ("2.5d exploded stack z-spread 爆炸 堆叠", "▶  Switch Physical Viewport to 2.5D Exploded Stack (Z-Spread)         ⌥5", "▶  切换物理视口为 2.5D 堆叠爆炸图 (Z 轴展开)  [⌥5]", CommandPaletteAction::View25dExploded),
    ("focus thermal hotspot base mac 热点", "▶  Focus Worst Thermal Hotspot (Base MAC Core)                        ⌘.", "▶  聚焦最严峻热斑位置 (底层 MAC 核心)  [⌘.]", CommandPaletteAction::FocusHotspot),
    ("corner ss 85 worst pvt 工艺角", "▶  Switch Active PVT Corner to SS 85°C · 0.72V Worst-Case             ⌥S", "▶  切换当前 PVT 工艺角至最恶劣 SS 85°C · 0.72V  [⌥S]", CommandPaletteAction::SwitchCornerSs85),
    ("ask codex optimize bom skydive 5fps 优化", "✦  Ask Codex: Minimize 10K BOM under Skydive 5fps ≥ 500 t/s            ↵", "✦  让 Codex 在 Skydive 5fps ≥ 500 t/s 下最小化 10K BOM  [↵]", CommandPaletteAction::AskCodexOptimizeBom),
    ("codex setup mcp diagnostics onboarding 诊断", "⚙  Open Local Codex Connection & MCP Bridge Diagnostics               ⌘,", "⚙  打开本地 Codex 连接与 MCP 桥接诊断面板  [⌘,]", CommandPaletteAction::OpenCodexSetup),
    ("help guide glossary quick start tutorial acronym shortcut 帮助 新手 上手 术语 辞典 快捷键", "📖  Open EE Quick-Start Guide, Physics Glossary & Shortcuts            F1", "📖  打开 EE 研一快速上手指南、物理术语辞典与快捷键  [F1]", CommandPaletteAction::OpenHelpModal),
    ("language i18n chinese english zh en 中文 英文 语言", "🌐  Toggle UI Language: English / 简体中文                              EN/中", "🌐  切换界面语言: 简体中文 / English  [中/EN]", CommandPaletteAction::ToggleLanguage),
    ("theme light dark color appearance daylight obsidian 主题 亮色 暗色 配色", "☀  Toggle Color Theme: Obsidian Dark / Daylight Light                 ☾/☀", "☀  切换配色主题: 亮色日光模式 / 暗色曜石模式  [☀/☾]", CommandPaletteAction::ToggleTheme),
];

impl CommandPalette {
    fn row_ids() -> [&'static [LiveId]; 20] {
        [
            ids!(cmd_save), ids!(cmd_open), ids!(cmd_models), ids!(cmd_config), ids!(cmd_undo), ids!(cmd_redo),
            ids!(cmd_tier1), ids!(cmd_scope), ids!(cmd_pareto), ids!(cmd_ir), ids!(cmd_fit), ids!(cmd_ruler),
            ids!(cmd_25d), ids!(cmd_hot), ids!(cmd_ss85), ids!(cmd_codex_opt), ids!(cmd_codex_setup),
            ids!(cmd_help), ids!(cmd_lang), ids!(cmd_theme),
        ]
    }

    pub fn apply_prefs(&mut self, cx: &mut Cx, theme: UiTheme, lang: UiLang) {
        if self.last_theme != Some(theme) {
            self.last_theme = Some(theme);
            let lt = theme.light_f();
            for id in [ids!(palette_box), ids!(search_row), ids!(cmd_footer)] {
                set_view_light(cx, self.view.view(cx, id), lt);
            }
            for id in [ids!(cmdk_badge), ids!(cat_0), ids!(cat_1), ids!(cat_2), ids!(cat_3), ids!(foot_l), ids!(foot_r)] {
                set_label_light(cx, self.view.label(cx, id), lt);
            }
            set_btn_light(cx, self.view.button(cx, ids!(btn_esc)), lt);
            for rid in Self::row_ids() {
                set_btn_light(cx, self.view.button(cx, rid), lt);
            }
            let mut si = self.view.text_input(cx, ids!(search_input));
            script_apply_eval!(cx, si, { draw_text +: { light_on: #(lt) } });
        }
        if self.last_lang != Some(lang) {
            self.last_lang = Some(lang);
            self.view.label(cx, ids!(cat_0)).set_text(cx, tr(lang, "PROJECT, MODELS & HISTORY", "项目、模型与历史"));
            self.view.label(cx, ids!(cat_1)).set_text(cx, tr(lang, "PHYSICS & MULTI-FIDELITY INSTRUMENTS", "多物理场与仪器工具"));
            self.view.label(cx, ids!(cat_2)).set_text(cx, tr(lang, "CAD VIEWPORT, RULER & CORNERS", "CAD 视口、标尺与工艺角"));
            self.view.label(cx, ids!(cat_3)).set_text(cx, tr(lang, "LOCAL CODEX AGENT & APPEARANCE", "本地 Codex 智能体与外观语言"));
            self.view.label(cx, ids!(foot_l)).set_text(cx, tr(lang, "↑/↓ select · Enter run · Esc close", "↑/↓ 选择 · Enter 执行 · Esc 关闭"));
            self.view.label(cx, ids!(foot_r)).set_text(cx, tr(lang, "All 20 shortcuts wired · Local Codex MCP", "20 项命令全部联通 · 本地 Codex MCP"));
            let ph = tr(lang, "Type a command (save, model, theme, 中文, undo, ruler, tier-1)…", "输入命令 (保存、模型、主题、中文、标尺、示波器、tier-1)…");
            let mut si = self.view.text_input(cx, ids!(search_input));
            script_apply_eval!(cx, si, { empty_text: #(ph) });
            for (idx, rid) in Self::row_ids().iter().enumerate() {
                self.view.button(cx, *rid).set_text(cx, tr(lang, CMD_SPEC[idx].1, CMD_SPEC[idx].2));
            }
        }
    }

    pub fn set_open(&mut self, cx: &mut Cx, open: bool, theme: UiTheme, lang: UiLang) {
        self.apply_prefs(cx, theme, lang);
        self.view.set_visible(cx, open);
        if open {
            self.view.text_input(cx, ids!(search_input)).set_text(cx, "");
            self.selected_pos = 0;
            self.apply_filter(cx, "");
        }
        self.view.redraw(cx);
    }

    fn apply_filter(&mut self, cx: &mut Cx, query: &str) {
        let q = query.trim().to_lowercase();
        let row_ids = Self::row_ids();
        self.visible_indices.clear();
        for (idx, (hay, _, _, _)) in CMD_SPEC.iter().enumerate() {
            let show = q.is_empty() || q.split_whitespace().all(|tok| hay.contains(tok));
            self.view.widget(cx, row_ids[idx]).set_visible(cx, show);
            if show {
                self.visible_indices.push(idx);
            }
        }
        if self.selected_pos >= self.visible_indices.len() {
            self.selected_pos = 0;
        }
        self.sync_highlight(cx);
    }

    fn sync_highlight(&mut self, cx: &mut Cx) {
        let row_ids = Self::row_ids();
        let active_idx = self.visible_indices.get(self.selected_pos).copied();
        for (idx, id) in row_ids.iter().enumerate() {
            let hi = if Some(idx) == active_idx { 1.0 } else { 0.0 };
            let mut btn = self.view.button(cx, *id);
            script_apply_eval!(cx, btn, { draw_bg +: { hi: #(hi) } });
        }
        self.view.redraw(cx);
    }
}

impl Widget for CommandPalette {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        self.view.handle_event(cx, event, scope);
        if !self.view.visible() {
            return;
        }
        if let Event::KeyDown(ke) = event {
            match ke.key_code {
                KeyCode::Escape => {
                    cx.widget_action(self.widget_uid(), CommandPaletteAction::Close);
                    return;
                }
                KeyCode::ArrowDown => {
                    if !self.visible_indices.is_empty() {
                        self.selected_pos = (self.selected_pos + 1) % self.visible_indices.len();
                        self.sync_highlight(cx);
                    }
                    return;
                }
                KeyCode::ArrowUp => {
                    if !self.visible_indices.is_empty() {
                        self.selected_pos = if self.selected_pos == 0 {
                            self.visible_indices.len() - 1
                        } else {
                            self.selected_pos - 1
                        };
                        self.sync_highlight(cx);
                    }
                    return;
                }
                _ => {}
            }
        }
        if let Event::Actions(actions) = event {
            let uid = self.widget_uid();
            if let Some(txt) = self.view.text_input(cx, ids!(search_input)).changed(actions) {
                self.selected_pos = 0;
                self.apply_filter(cx, &txt);
            }
            if self.view.text_input(cx, ids!(search_input)).returned(actions).is_some() {
                if let Some(&idx) = self.visible_indices.get(self.selected_pos) {
                    cx.widget_action(uid, CMD_SPEC[idx].3);
                } else {
                    cx.widget_action(uid, CommandPaletteAction::Close);
                }
                return;
            }
            if self.view.button(cx, ids!(btn_esc)).clicked(actions) {
                cx.widget_action(uid, CommandPaletteAction::Close);
                return;
            }
            let row_ids = Self::row_ids();
            for (idx, id) in row_ids.iter().enumerate() {
                if self.view.button(cx, *id).clicked(actions) {
                    cx.widget_action(uid, CMD_SPEC[idx].3);
                    return;
                }
            }
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        self.view.draw_walk(cx, scope, walk)
    }
}

impl CommandPaletteRef {
    pub fn set_open(&self, cx: &mut Cx, open: bool, theme: UiTheme, lang: UiLang) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_open(cx, open, theme, lang);
        }
    }
    pub fn action(&self, actions: &Actions) -> CommandPaletteAction {
        if let Some(item) = actions.find_widget_action(self.widget_uid()) {
            return item.cast();
        }
        CommandPaletteAction::None
    }
}
