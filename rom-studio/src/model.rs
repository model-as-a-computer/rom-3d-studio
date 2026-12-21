//! ROM-3D Studio v3 Unified Workbench State Model.
//! Backed 100% by real Rust Tier-0/1/2 multi-physics engines, `.romproj` workspace persistence,
//! model-agnostic `ModelArchitectureSpec`, draggable layout state, and local Codex (`codex app-server`).

use rom_studio::codex_bridge::{CodexQualification, PendingApproval};
use rom_studio::physics::{
    run_mixed_signal_scope_sim, DesignParams, ModelArchitectureSpec, ParetoSweepResult,
    ScopeFilter, ScopeRadix, ScopeSession, SweepConfig, Tier0Solution, Tier1Calibration,
    Tier1VerifyReport, Tier2ExportManifest,
};
use rom_studio::workspace::LayoutPrefs;
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RibbonTab {
    #[default]
    Home,
    Explore,
    Physical,
    Verify,
    ViewAi,
}

impl RibbonTab {
    pub fn code(self) -> &'static str {
        match self {
            Self::Home => "Home",
            Self::Explore => "Explore",
            Self::Physical => "Physical",
            Self::Verify => "Verify",
            Self::ViewAi => "ViewAi",
        }
    }
}

/// V5.0 Document Tabs (Nouns — Decoupled from Ribbon Verb Tabs!).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DocTab {
    #[default]
    PhysicalTwin,
    ParetoDse,
    SpiceBitline,
    PdnWarpage,
    BerEcc,
    MixedScope,
    SignoffPack,
}

impl DocTab {
    pub const ALL: [DocTab; 7] = [
        Self::PhysicalTwin,
        Self::ParetoDse,
        Self::SpiceBitline,
        Self::PdnWarpage,
        Self::BerEcc,
        Self::MixedScope,
        Self::SignoffPack,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Self::PhysicalTwin => "PhysicalTwin",
            Self::ParetoDse => "ParetoDse",
            Self::SpiceBitline => "SpiceBitline",
            Self::PdnWarpage => "PdnWarpage",
            Self::BerEcc => "BerEcc",
            Self::MixedScope => "MixedScope",
            Self::SignoffPack => "SignoffPack",
        }
    }

    pub fn from_code(s: &str) -> Self {
        match s {
            "ParetoDse" => Self::ParetoDse,
            "SpiceBitline" => Self::SpiceBitline,
            "PdnWarpage" => Self::PdnWarpage,
            "BerEcc" => Self::BerEcc,
            "MixedScope" => Self::MixedScope,
            "SignoffPack" => Self::SignoffPack,
            _ => Self::PhysicalTwin,
        }
    }

    pub fn next_pair_excluding(self, primary: DocTab) -> DocTab {
        let idx = Self::ALL.iter().position(|&t| t == self).unwrap_or(0);
        for step in 1..=Self::ALL.len() {
            let cand = Self::ALL[(idx + step) % Self::ALL.len()];
            if cand != primary {
                return cand;
            }
        }
        Self::ParetoDse
    }

    pub fn short_label(self, zh: bool) -> &'static str {
        match (self, zh) {
            (Self::PhysicalTwin, false) => "3D/2D",
            (Self::PhysicalTwin, true) => "3D/2D",
            (Self::ParetoDse, false) => "Pareto",
            (Self::ParetoDse, true) => "帕累托",
            (Self::SpiceBitline, false) => "SPICE",
            (Self::SpiceBitline, true) => "SPICE",
            (Self::PdnWarpage, false) => "PDN/Bow",
            (Self::PdnWarpage, true) => "压降翘曲",
            (Self::BerEcc, false) => "BER/ECC",
            (Self::BerEcc, true) => "误码ECC",
            (Self::MixedScope, false) => "Scope",
            (Self::MixedScope, true) => "示波器",
            (Self::SignoffPack, false) => "Signoff",
            (Self::SignoffPack, true) => "签核包",
        }
    }
}

/// V5.0 Spatial Viewport Mode (1-Up Hero Focus by default -> >= 75% screen estate!).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ViewportLayout {
    #[default]
    Focus1Up,
    Split2Up,
    Overview4Up,
    Zen,
}

impl ViewportLayout {
    pub fn code(self) -> &'static str {
        match self {
            Self::Focus1Up => "Focus1Up",
            Self::Split2Up => "Split2Up",
            Self::Overview4Up => "Overview4Up",
            Self::Zen => "Zen",
        }
    }

    pub fn from_code(s: &str) -> Self {
        match s {
            "Split2Up" => Self::Split2Up,
            "Overview4Up" => Self::Overview4Up,
            "Zen" => Self::Zen,
            _ => Self::Focus1Up,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Perspective {
    Explore,
    Physical,
    Verify,
}

impl Perspective {
    pub fn label(self) -> &'static str {
        match self {
            Self::Explore => "Explore",
            Self::Physical => "Physical",
            Self::Verify => "Verify",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewMode {
    Floorplan2D,
    Exploded25D,
    Cutaway3D,
}

impl ViewMode {
    pub fn code(self) -> &'static str {
        match self {
            Self::Floorplan2D => "2D",
            Self::Exploded25D => "2.5D",
            Self::Cutaway3D => "3D",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldOverlay {
    Thermal,
    IrDrop,
    BerUep,
    Warpage,
}

impl FieldOverlay {
    pub fn label(self) -> &'static str {
        match self {
            Self::Thermal => "Thermal °C",
            Self::IrDrop => "IR-Drop mV",
            Self::BerUep => "BER/UEP",
            Self::Warpage => "Warpage µm",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DrawerTab {
    #[default]
    Constraints8,
    TimeCursor40L,
    ScopeVcd,
    PhysicsCurves,
    SolversTier012,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DockMode {
    Right,
    Bottom,
}

/// Every simulation plot, CAD viewport, drawer, and agent panel supports Maximize / Restore (`⤢`/`Esc`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaneId {
    CadTwin,
    ParetoPlot,
    DiffMatrix,
    BottomDrawer,
    VerifySpice,
    VerifyPdnBow,
    VerifyBerEcc,
    VerifyManifest,
    ScopeWaveform,
    CodexPane,
}

impl PaneId {
    pub fn label(self) -> &'static str {
        match self {
            Self::CadTwin => "CAD Twin",
            Self::ParetoPlot => "Pareto Frontier",
            Self::DiffMatrix => "Live Diff Matrix",
            Self::BottomDrawer => "Engineering Drawer",
            Self::VerifySpice => "SPICE3 Bitline Transient",
            Self::VerifyPdnBow => "PDN IR-Drop & Suhir Bow",
            Self::VerifyBerEcc => "Thermal-BER & ECC Yield Cliff",
            Self::VerifyManifest => "Tier-2 Signoff Manifest",
            Self::ScopeWaveform => "Mixed-Signal Scope",
            Self::CodexPane => "Codex Co-Design Agent",
        }
    }

    pub fn from_code(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "cad" | "cad_twin" | "twin" => Some(Self::CadTwin),
            "pareto" | "pareto_plot" => Some(Self::ParetoPlot),
            "diff" | "diff_matrix" => Some(Self::DiffMatrix),
            "drawer" | "bottom_drawer" => Some(Self::BottomDrawer),
            "spice" | "verify_spice" => Some(Self::VerifySpice),
            "pdn" | "verify_pdn_bow" | "pdn_bow" => Some(Self::VerifyPdnBow),
            "ber" | "ecc" | "verify_ber_ecc" => Some(Self::VerifyBerEcc),
            "manifest" | "verify_manifest" => Some(Self::VerifyManifest),
            "scope" | "scope_waveform" | "waveform" => Some(Self::ScopeWaveform),
            "codex" | "codex_pane" => Some(Self::CodexPane),
            _ => None,
        }
    }
}

/// Interactive 2D/3D CAD viewport tool mode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CadTool {
    #[default]
    Probe,
    Pan,
    BoxZoom,
    MeasureRuler,
}

impl CadTool {
    pub fn code(self) -> &'static str {
        match self {
            Self::Probe => "Probe",
            Self::Pan => "Pan",
            Self::BoxZoom => "BoxZoom",
            Self::MeasureRuler => "Ruler",
        }
    }
}

#[derive(Clone, Debug)]
pub enum ChatRole {
    User,
    Tool { ok: bool, latency: String },
    Assistant,
}

#[derive(Clone, Debug)]
pub struct ChatMessage {
    pub role: ChatRole,
    pub title: String,
    pub body: String,
}

/// Complete live UI state synchronized with `SharedHostState` (physics + workspace + local Codex MCP).
#[derive(Clone, Debug)]
pub struct StudioState {
    pub perspective: Perspective,
    pub view_mode: ViewMode,
    pub overlay: FieldOverlay,
    pub die_z: usize,    // 0 = Base Logic, 1..=H = ROM Tiers D0..D(H-1)
    pub z_spread: f64,   // 1.0 .. 4.0
    pub zoom: f64,       // 0.5 .. 20.0 (TRUE optical camera zoom!)
    pub pan_2d: (f64, f64), // Normalized die-frame offset in 2D
    pub orbit_yaw: f64,  // Full 360 deg (-180..180)
    pub orbit_pitch: f64,
    pub probe_cell: (usize, usize), // 0..15, 0..15
    pub selected_block: Option<String>,
    pub cad_tool: CadTool,
    pub ruler_pts: Option<((f64, f64), (f64, f64))>, // in mm on die (0..side_mm)

    // Interactive A/B waveform cursors
    pub spice_cursor_a_ns: f64,
    pub spice_cursor_b_ns: f64,
    pub tc_cursor_a: f64,
    pub tc_cursor_b: f64,

    // Draggable layout dimensions & V5.0 Ribbon / Tabbed MDI / Hero Layout state
    pub layout: LayoutPrefs,
    pub ribbon_tab: RibbonTab,
    pub doc_tab: DocTab,
    pub secondary_doc_tab: DocTab,
    pub viewport_layout: ViewportLayout,
    pub maximized_pane: Option<PaneId>,
    pub selected_signoff_idx: usize,
    pub signoff_preview: Option<(usize, String, String, String)>, // (idx, filename, sha256, content)

    pub drawer_open: bool,
    pub drawer_tab: DrawerTab,
    pub inspector_open: bool,
    pub agent_open: bool,
    pub dock_mode: DockMode,
    pub cmdk_open: bool,
    pub onboarding_open: bool,
    pub help_modal_open: bool,
    pub help_modal_tab: usize, // 0=QuickStart, 1=Glossary, 2=Shortcuts
    pub workspace_modal_open: bool,
    pub workspace_modal_tab: usize, // 0=Project, 1=Models, 2=Profiles
    pub artifact_viewer: Option<(String, String, String)>, // (filename, sha256, content)
    pub offline_mode: bool,

    // Collapsible Parameter Tree state (9 hierarchical nodes, incl. Memory Hierarchy)
    pub tree_expanded: [bool; 9],
    pub param_search: String,

    pub time_cursor: f64, // 0.0 .. 1.0

    // Workspace & Multi-Model / Multi-Profile Lifecycle
    pub project_name: String,
    pub project_path: Option<PathBuf>,
    pub projects_dir: PathBuf,
    pub dirty: bool,
    pub active_branch: String,
    pub baseline_branch: String,
    pub branches: BTreeMap<String, DesignParams>,
    pub custom_models: Vec<ModelArchitectureSpec>,
    pub available_projects: Vec<(String, PathBuf)>,
    pub available_model_files: Vec<(String, PathBuf)>,
    pub available_config_files: Vec<(String, PathBuf)>,
    pub last_config_json_path: Option<PathBuf>,
    pub config_modal_feedback: Option<(bool, String)>,
    pub sweep_config: SweepConfig,
    pub can_undo: bool,
    pub can_redo: bool,
    pub undo_label: String,
    pub redo_label: String,

    // Real solved physics data
    pub params: DesignParams,
    pub sol: Tier0Solution,
    pub main_sol: Tier0Solution,
    pub pareto: ParetoSweepResult,
    pub calibration: Tier1Calibration,
    pub last_tier1: Option<Tier1VerifyReport>,
    pub last_tier2: Option<Tier2ExportManifest>,
    pub tier1_running: bool,

    // Mixed-Signal RTL + Analog Scope Instrument (dockable tool, powered by real `wellen` VCD/FST!)
    pub scope_session: Option<ScopeSession>,
    pub scope_cursor_a_ns: f64,
    pub scope_cursor_b_ns: f64,
    pub scope_t_lo_ns: f64,
    pub scope_t_hi_ns: f64,
    pub scope_selected_ch: usize,
    pub scope_radix: ScopeRadix,
    pub scope_filter: ScopeFilter,
    pub scope_groups_open: [bool; 3],
    pub scope_sig_w: f64,
    pub scope_scroll_y: f64,
    pub scope_dock_h: f64,
    pub scope_max_show_insp: bool,

    // Real local Codex state (Codex ONLY!)
    pub codex_qual: CodexQualification,
    pub codex_thread_id: Option<String>,
    pub codex_busy: bool,
    pub streaming_assistant: String,
    pub chat_log: Vec<ChatMessage>,
    pub pending_approval: Option<PendingApproval>,
    pub status_banner: String,
    pub hover_hint: Option<String>,
}

impl StudioState {
    #[allow(clippy::too_many_arguments)]
    pub fn initial(
        project_name: String,
        project_path: Option<PathBuf>,
        projects_dir: PathBuf,
        active_branch: String,
        baseline_branch: String,
        branches: BTreeMap<String, DesignParams>,
        custom_models: Vec<ModelArchitectureSpec>,
        available_projects: Vec<(String, PathBuf)>,
        available_model_files: Vec<(String, PathBuf)>,
        layout: LayoutPrefs,
        sweep_config: SweepConfig,
        params: DesignParams,
        sol: Tier0Solution,
        main_sol: Tier0Solution,
        pareto: ParetoSweepResult,
        calibration: Tier1Calibration,
    ) -> Self {
        let init_lang = layout.lang;
        let initial_chat = Self::build_initial_chat_for(
            init_lang,
            &project_name,
            &active_branch,
            &params,
            &sol,
            &pareto,
        );

        let scope_dir = projects_dir
            .parent()
            .unwrap_or_else(|| std::path::Path::new("."))
            .join("signoff_out/scope_runs");
        let scope_session = run_mixed_signal_scope_sim(&sol, &active_branch, &scope_dir).ok();
        let scope_t_end = scope_session.as_ref().map(|s| s.t_end_ns).unwrap_or(60.0);

        let available_config_files: Vec<(String, PathBuf)> = rom_studio::workspace::list_config_files(&projects_dir)
            .into_iter()
            .map(|p| {
                let name = p
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("config.json")
                    .to_string();
                (name, p)
            })
            .collect();
        let last_config_json_path = available_config_files.first().map(|(_, p)| p.clone());

        let init_doc = DocTab::from_code(&layout.active_doc_tab);
        let init_sec = DocTab::from_code(&layout.secondary_doc_tab);
        let init_vp = ViewportLayout::from_code(&layout.viewport_layout);
        let init_left = layout.left_rail_open;
        let init_right = layout.right_rail_open;
        let init_bot = layout.bottom_dock_open;

        Self {
            perspective: Perspective::Explore,
            view_mode: ViewMode::Cutaway3D,
            overlay: FieldOverlay::Thermal,
            die_z: 2.min(params.effective_stack_layers()),
            z_spread: 3.2,
            zoom: 1.0,
            pan_2d: (0.0, 0.0),
            orbit_yaw: 0.0,
            orbit_pitch: 31.0,
            probe_cell: (14, 5),
            selected_block: None,
            cad_tool: CadTool::Probe,
            ruler_pts: None,

            spice_cursor_a_ns: 0.55,
            spice_cursor_b_ns: 1.20,
            tc_cursor_a: 0.25,
            tc_cursor_b: 0.613,

            layout,
            ribbon_tab: RibbonTab::Home,
            doc_tab: init_doc,
            secondary_doc_tab: init_sec,
            viewport_layout: init_vp,
            maximized_pane: None,
            selected_signoff_idx: 0,
            signoff_preview: None,

            drawer_open: init_bot,
            drawer_tab: DrawerTab::Constraints8,
            inspector_open: init_left,
            agent_open: init_right,
            dock_mode: DockMode::Right,
            cmdk_open: false,
            onboarding_open: false,
            help_modal_open: false,
            help_modal_tab: 0,
            workspace_modal_open: false,
            workspace_modal_tab: 0,
            artifact_viewer: None,
            offline_mode: false,

            tree_expanded: [true, true, false, false, false, true, false, false, false],
            param_search: String::new(),

            time_cursor: 0.613,

            project_name,
            project_path,
            projects_dir,
            dirty: false,
            active_branch,
            baseline_branch,
            branches,
            custom_models,
            available_projects,
            available_model_files,
            available_config_files,
            last_config_json_path,
            config_modal_feedback: None,
            sweep_config,
            can_undo: false,
            can_redo: false,
            undo_label: String::new(),
            redo_label: String::new(),

            params,
            sol,
            main_sol,
            pareto,
            calibration,
            last_tier1: None,
            last_tier2: None,
            tier1_running: false,

            scope_session,
            scope_cursor_a_ns: (scope_t_end * 0.18).min(scope_t_end),
            scope_cursor_b_ns: (scope_t_end * 0.42).min(scope_t_end),
            scope_t_lo_ns: 0.0,
            scope_t_hi_ns: (scope_t_end * 0.55).max(10.0).min(scope_t_end),
            scope_selected_ch: 8, // bl_dv_sense_mv analog channel selected by default
            scope_radix: ScopeRadix::Hex,
            scope_filter: ScopeFilter::All,
            scope_groups_open: [true, true, true],
            scope_sig_w: 268.0,
            scope_scroll_y: 0.0,
            scope_dock_h: 380.0,
            scope_max_show_insp: false,

            codex_qual: CodexQualification::default(),
            codex_thread_id: None,
            codex_busy: false,
            streaming_assistant: String::new(),
            chat_log: initial_chat,
            pending_approval: None,
            status_banner: if init_lang.is_zh() {
                "就绪 · 悬停顶部 8 约束门限可看大白话解释，点右上 ? 或按 F1 打开 EE 研一快速上手指南".into()
            } else {
                "Ready · Hover top 8 Spec chips for plain-EE hints · Click ? (F1) for Quick-Start & Glossary".into()
            },
            hover_hint: None,
        }
    }

    pub fn build_initial_chat_for(
        lang: rom_studio::workspace::UiLang,
        project_name: &str,
        active_branch: &str,
        params: &DesignParams,
        sol: &Tier0Solution,
        pareto: &ParetoSweepResult,
    ) -> Vec<ChatMessage> {
        if lang.is_zh() {
            vec![
                ChatMessage {
                    role: ChatRole::Tool {
                        ok: true,
                        latency: format!("{:.0}ms", pareto.elapsed_ms),
                    },
                    title: format!("帕累托初扫 ({} 方案)", pareto.points.len()),
                    body: format!(
                        "在 {:.1}ms 内完成 {} 组 3D-ROM 架构求解：{} 组满足全部约束，找到 {} 个帕累托最优拐点。",
                        pareto.elapsed_ms,
                        pareto.points.len(),
                        pareto.feasible_count,
                        pareto.frontier_indices.len()
                    ),
                },
                ChatMessage {
                    role: ChatRole::Assistant,
                    title: "Codex AI 导师就绪（本地 18 项 EDA 工具）".into(),
                    body: format!(
                        "欢迎使用！当前工程 `{}` · 模型 `{}` · 方案 `{}` 已通过 {}/8 设计约束（BOM ¥{:.0}，5fps {:.0} t/s，热翘曲 {:.1} µm）。\n• 建议流程：① 探索 1 调参看权衡 → ② 物理 2 看热图/示波器 → ③ 验证 3 跑 CalculiX+ngspice+Verilator 三引擎校准。\n• 遇到不懂的芯片缩略语？随时点顶栏 `?`（F1）看术语辞典，或直接点下方快捷按钮问我！",
                        project_name,
                        params.model.name,
                        active_branch,
                        sol.pass_count,
                        sol.econ.som_all_in_rmb,
                        sol.timing.skydive_concurrent_tps,
                        sol.warpage.bow_um
                    ),
                },
            ]
        } else {
            vec![
                ChatMessage {
                    role: ChatRole::Tool {
                        ok: true,
                        latency: format!("{:.0}ms", pareto.elapsed_ms),
                    },
                    title: format!(
                        "rom_sweep_pareto(model={}, n={}, tier=0)",
                        params.model.id,
                        pareto.points.len()
                    ),
                    body: format!(
                        "Solved {} configs in {:.1}ms ({} feasible, {} monotonic Pareto knees).",
                        pareto.points.len(),
                        pareto.elapsed_ms,
                        pareto.feasible_count,
                        pareto.frontier_indices.len()
                    ),
                },
                ChatMessage {
                    role: ChatRole::Assistant,
                    title: "Codex AI Mentor Ready (local app-server + mcp:18)".into(),
                    body: format!(
                        "Welcome! Project `{}` · Model `{}` · Profile `{}` ({}) passes {}/8 gates (BOM ¥{:.0}, 5fps {:.0} t/s, Bow {:.1} µm).\n• Flow: 1. Explore Pareto -> 2. Physical 2D/3D + Scope -> 3. Verify (CalculiX + ngspice + Verilator).\n• Unfamiliar acronym? Click `?` (F1) anytime for the EE Glossary, or ask Codex below!",
                        project_name,
                        params.model.name,
                        active_branch,
                        params.summary_tag(),
                        sol.pass_count,
                        sol.econ.som_all_in_rmb,
                        sol.timing.skydive_concurrent_tps,
                        sol.warpage.bow_um
                    ),
                },
            ]
        }
    }

    /// Re-localize the initial startup welcome/pareto cards cleanly whenever the user switches EN <-> ZH.
    pub fn refresh_welcome_language(&mut self) {
        if self.chat_log.len() >= 2 {
            let is_init_0 = self.chat_log[0].title.starts_with("rom_sweep_pareto(")
                || self.chat_log[0].title.starts_with("帕累托初扫")
                || self.chat_log[0].title.starts_with("帕累托架构初扫");
            let is_init_1 = self.chat_log[1].title.starts_with("Codex ");
            if is_init_0 && is_init_1 {
                let fresh = Self::build_initial_chat_for(
                    self.layout.lang,
                    &self.project_name,
                    &self.active_branch,
                    &self.params,
                    &self.sol,
                    &self.pareto,
                );
                self.chat_log[0] = fresh[0].clone();
                self.chat_log[1] = fresh[1].clone();
            }
        }
    }

    /// True when the Mixed-Signal Scope Instrument is currently open (Hero tab, 2-Up split, or docked drawer).
    pub fn is_scope_visible(&self) -> bool {
        self.doc_tab == DocTab::MixedScope
            || (self.viewport_layout == ViewportLayout::Split2Up && self.secondary_doc_tab == DocTab::MixedScope)
            || self.maximized_pane == Some(PaneId::ScopeWaveform)
            || (self.drawer_open && self.drawer_tab == DrawerTab::ScopeVcd)
    }

    pub fn push_chat(&mut self, msg: ChatMessage) {
        self.chat_log.push(msg);
        if self.chat_log.len() > 48 {
            let excess = self.chat_log.len() - 48;
            self.chat_log.drain(0..excess);
        }
    }

    /// Returns baseline `DesignParams` (`baseline_branch`, usually `main`) for diff indicators.
    pub fn baseline_params(&self) -> DesignParams {
        self.branches
            .get(&self.baseline_branch)
            .cloned()
            .unwrap_or_else(|| {
                let mut d = DesignParams::baseline_v1_6h();
                d.model = self.params.model.clone();
                d
            })
    }
}
