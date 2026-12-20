//! MCP 2024-11-05 stdio bridge (`rom_mcp_bridge`) + Host `0600` Unix Control Socket Server (V4).
//! Exposes 18 real full-lifecycle ROM-3D Studio EDA/DSE tools directly to local OpenAI Codex:
//! - Read/Inspect: `rom_get_design_state`, `rom_sweep_pareto`, `rom_probe_point`, `rom_set_viewport`, `rom_scrub_timecursor`
//! - Draft Mutations & Lifecycle: `rom_set_params`, `rom_set_constraints`, `rom_load_model`, `rom_profile_manage`,
//!   `rom_undo_redo`, `rom_stage_branch_diff`, `rom_project_new`, `rom_project_open`, `rom_project_save`
//! - Compute: `rom_run_tier1_verify` (releases Host mutex during FEM+SPICE+MC!)
//! - Host Default-Deny Approval-Gated: `rom_commit_branch`, `rom_export_tier2_signoff`

use super::security::{
    append_audit_log, constant_time_eq, set_owner_only_dir, set_owner_only_file, ApprovalDecision,
    ApprovalGate, BridgeCredentials, PendingApproval, SafetyTier, ToolRegistry, ToolSpec,
    ENV_AGENT_CAPABILITY, ENV_CONTROL_SOCK, ENV_FENCE_GEN, ENV_SESSION_ID,
};
use crate::physics::{
    export_tier2_signoff_pack, run_custom_pareto_sweep, run_mixed_signal_scope_sim,
    run_tier1_verification, sample_timecursor, solve_tier0_full, BeolProfile, BondingTier,
    ContextLen, DesignParams, EccScheme, LogicNode, MacArray, ModelArchitectureSpec,
    ParetoAxisMetric, ParetoSweepResult, PvtCorner, QuantProfile, ScopeSession, SkydiveFps,
    StackHeight, SweepConfig, Tier0Solution, Tier1Calibration, Tier1VerifyReport,
    Tier2ExportManifest, TsvTopology, UepPlacement, VolumeTier,
};
use crate::workspace::{
    ensure_default_project_assets, load_workspace, sanitize_filename, save_workspace,
    write_last_workspace_path, LayoutPrefs, UndoHistory, UndoSnapshot, WorkspaceFile,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

pub const MCP_PROTOCOL_VERSION: &str = "2024-11-05";

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ViewportCommand {
    pub perspective: Option<String>,    // "explore" | "physical" | "verify"
    pub view_mode: Option<String>,      // "2D" | "2.5D" | "3D"
    pub overlay: Option<String>,        // "thermal" | "ir_drop" | "ber" | "warpage"
    pub die_z: Option<usize>,           // 0=Base, 1..=H=ROM dies
    pub z_spread: Option<f64>,          // 1.0..4.0
    pub zoom: Option<f64>,              // 0.5..20.0
    pub fit_view: Option<bool>,
    pub focus_hotspot: Option<bool>,
    pub maximize_pane: Option<String>,  // "none" | "twin" | "pareto" | "diff" | "drawer" | "spice" | "pdn_bow" | "ber_ecc" | "manifest" | "codex"
}

/// Real-time events emitted by Host MCP tool execution back to the Makepad UI thread.
#[derive(Clone, Debug)]
pub enum HostBridgeEvent {
    ParamsUpdated {
        branch: String,
        params: DesignParams,
        sol: Box<Tier0Solution>,
        dirty: bool,
    },
    WorkspaceLoaded {
        project_name: String,
        project_path: Option<PathBuf>,
        active_branch: String,
        baseline_branch: String,
        branches: BTreeMap<String, DesignParams>,
        custom_models: Vec<ModelArchitectureSpec>,
        sweep_config: SweepConfig,
        calibration: Tier1Calibration,
        active_sol: Box<Tier0Solution>,
        main_sol: Box<Tier0Solution>,
        pareto: Box<ParetoSweepResult>,
        dirty: bool,
    },
    WorkspaceSaved {
        project_name: String,
        path: String,
    },
    ProfilesChanged {
        active_branch: String,
        baseline_branch: String,
        branches: BTreeMap<String, DesignParams>,
        active_sol: Box<Tier0Solution>,
        main_sol: Box<Tier0Solution>,
        dirty: bool,
    },
    ParetoUpdated(Box<ParetoSweepResult>),
    ViewportSteered(ViewportCommand),
    TimeCursorScrubbed {
        t_norm: f64,
        t_ms: f64,
    },
    PointProbed {
        x_mm: f64,
        y_mm: f64,
        die_z: usize,
        temp_c: f64,
        ir_mv: f64,
        ber: f64,
    },
    Tier1Completed(Box<Tier1VerifyReport>),
    ScopeSimCompleted(Box<ScopeSession>),
    BranchCommitted {
        branch: String,
    },
    Tier2Exported(Box<Tier2ExportManifest>),
    ApprovalRequested(PendingApproval),
    ToolAuditNote {
        tool: String,
        detail: String,
        latency_ms: u64,
    },
}

/// Live shared Host EDA State accessed by BOTH the Makepad UI and local Codex via MCP!
pub struct SharedHostState {
    pub project_name: String,
    pub project_path: Option<PathBuf>,
    pub projects_dir: PathBuf,
    pub dirty: bool,
    pub active_branch: String,
    pub baseline_branch: String,
    pub main_params: DesignParams,
    pub branches: BTreeMap<String, DesignParams>,
    pub custom_models: Vec<ModelArchitectureSpec>,
    pub active_params: DesignParams,
    pub sweep_config: SweepConfig,
    pub undo: UndoHistory,
    pub calibration: Tier1Calibration,
    pub active_sol: Tier0Solution,
    pub main_sol: Tier0Solution,
    pub pareto: ParetoSweepResult,
    pub last_tier1: Option<Tier1VerifyReport>,
    pub last_tier2: Option<Tier2ExportManifest>,
    pub signoff_root: PathBuf,
    pub audit_path: PathBuf,
    pub session_id: String,
    pub approval_gate: ApprovalGate,
    pub layout_prefs: LayoutPrefs,
    pub ui_tx: Option<mpsc::Sender<HostBridgeEvent>>,
}

impl SharedHostState {
    pub fn new(signoff_root: PathBuf, audit_path: PathBuf, session_id: String) -> Self {
        let projects_dir = signoff_root
            .parent()
            .unwrap_or(Path::new("."))
            .join("projects");
        ensure_default_project_assets(&projects_dir);

        let cal = Tier1Calibration::default();
        let main_params = DesignParams::baseline_v1_6h();
        let cand_params = DesignParams::candidate_v2_4h();
        let sweep_config = SweepConfig::default();
        let main_sol = solve_tier0_full(&main_params, &cal);
        let active_sol = solve_tier0_full(&cand_params, &cal);
        let pareto = run_custom_pareto_sweep(&cand_params, &cal, &sweep_config);
        let mut branches = BTreeMap::new();
        branches.insert("main".into(), main_params.clone());
        branches.insert("cand-01".into(), cand_params.clone());

        Self {
            project_name: "qwen4_skydive_v3".into(),
            project_path: Some(projects_dir.join("qwen4_skydive_v3.romproj")),
            projects_dir,
            dirty: false,
            active_branch: "cand-01".into(),
            baseline_branch: "main".into(),
            main_params,
            branches,
            custom_models: Vec::new(),
            active_params: cand_params,
            sweep_config,
            undo: UndoHistory::new(64),
            calibration: cal,
            active_sol,
            main_sol,
            pareto,
            last_tier1: None,
            last_tier2: None,
            signoff_root,
            audit_path,
            session_id,
            approval_gate: ApprovalGate::default(),
            layout_prefs: LayoutPrefs::default(),
            ui_tx: None,
        }
    }

    pub fn snapshot_workspace(&self, layout_prefs: LayoutPrefs) -> WorkspaceFile {
        let mut profiles = self.branches.clone();
        profiles.insert(self.active_branch.clone(), self.active_params.clone());
        WorkspaceFile {
            schema_version: crate::workspace::WORKSPACE_SCHEMA_VERSION,
            project_name: self.project_name.clone(),
            active_model: self.active_params.model.clone(),
            custom_models: self.custom_models.clone(),
            active_profile: self.active_branch.clone(),
            baseline_profile: self.baseline_branch.clone(),
            profiles,
            sweep_config: self.sweep_config.clone(),
            calibration: self.calibration.clone(),
            layout_prefs,
            saved_at_unix_s: crate::workspace::now_unix_s(),
        }
    }

    pub fn apply_workspace(&mut self, ws: WorkspaceFile, path: Option<PathBuf>) {
        self.project_name = ws.project_name;
        self.project_path = path;
        self.dirty = false;
        self.branches = ws.profiles;
        self.custom_models = ws.custom_models;
        self.active_branch = ws.active_profile;
        self.baseline_branch = ws.baseline_profile;
        self.sweep_config = ws.sweep_config;
        self.calibration = ws.calibration;
        self.layout_prefs = ws.layout_prefs;
        self.active_params = self
            .branches
            .get(&self.active_branch)
            .cloned()
            .unwrap_or_else(DesignParams::candidate_v2_4h);
        self.active_params.model = ws.active_model;
        self.main_params = self
            .branches
            .get(&self.baseline_branch)
            .cloned()
            .unwrap_or_else(DesignParams::baseline_v1_6h);
        self.main_sol = solve_tier0_full(&self.main_params, &self.calibration);
        self.active_sol = solve_tier0_full(&self.active_params, &self.calibration);
        self.pareto = run_custom_pareto_sweep(&self.active_params, &self.calibration, &self.sweep_config);
        self.undo.clear();
    }

    pub fn push_undo(&mut self, label: &str) {
        self.undo.push(UndoSnapshot {
            label: label.to_string(),
            active_profile: self.active_branch.clone(),
            params: self.active_params.clone(),
        });
    }

    pub fn recompute_active(&mut self) {
        self.active_sol = solve_tier0_full(&self.active_params, &self.calibration);
        self.branches
            .insert(self.active_branch.clone(), self.active_params.clone());
    }

    pub fn emit(&self, ev: HostBridgeEvent) {
        if let Some(tx) = &self.ui_tx {
            let _ = tx.send(ev);
        }
    }
}

/// Build the canonical 18-tool V4 Host `ToolRegistry` exposed over MCP & shown in Setup.
pub fn build_rom_tool_registry() -> ToolRegistry {
    let mut reg = ToolRegistry::default();
    reg.register(ToolSpec {
        name: "rom_get_design_state".into(),
        description: "Read active workspace, AI model spec, branch/profile params, Tier-0 multi-physics metrics (KCL PDN, PVT thermal, bitline, ECC, Suhir bow, BOM), undo depth, and all 8 atomic *.req.splash gates.".into(),
        input_schema: json!({ "type": "object", "properties": {} }),
        safety_tier: SafetyTier::ReadOnly,
    });
    reg.register(ToolSpec {
        name: "rom_sweep_pareto".into(),
        description: "Run automated Pareto DSE sweep (default 37-pt or custom stacks/quants/macs and custom x_axis/y_axis metrics) and return the strictly non-dominated Pareto frontier.".into(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "stacks": { "type": "array", "items": { "type": "string" } },
                "quants": { "type": "array", "items": { "type": "string" } },
                "macs": { "type": "array", "items": { "type": "string" } },
                "x_axis": { "type": "string", "description": "bom|5fps|decode|ttft|dt|ir|bow|power|cap" },
                "y_axis": { "type": "string", "description": "bom|5fps|decode|ttft|dt|ir|bow|power|cap" }
            }
        }),
        safety_tier: SafetyTier::ReadOnly,
    });
    reg.register(ToolSpec {
        name: "rom_probe_point".into(),
        description: "Query exact solved 3D CTM temperature (°C), KCL PDN IR-drop (mV), bitline dV_sense (mV), and spatial raw BER at die coordinates (x_mm, y_mm, die_z).".into(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "x_mm": { "type": "number" },
                "y_mm": { "type": "number" },
                "die_z": { "type": "integer" }
            }
        }),
        safety_tier: SafetyTier::ReadOnly,
    });
    reg.register(ToolSpec {
        name: "rom_set_viewport".into(),
        description: "Steer the live CAD workbench viewport (perspective, view_mode, overlay, die_z, z_spread, zoom, fit_view, focus_hotspot, maximize_pane: none|twin|pareto|diff|drawer|spice|pdn_bow|ber_ecc|manifest|codex).".into(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "perspective": { "type": "string" },
                "view_mode": { "type": "string" },
                "overlay": { "type": "string" },
                "die_z": { "type": "integer" },
                "z_spread": { "type": "number" },
                "zoom": { "type": "number" },
                "fit_view": { "type": "boolean" },
                "focus_hotspot": { "type": "boolean" },
                "maximize_pane": { "type": "string" }
            }
        }),
        safety_tier: SafetyTier::ReadOnly,
    });
    reg.register(ToolSpec {
        name: "rom_scrub_timecursor".into(),
        description: "Scrub the N-layer model TimeCursor to t_ms and highlight the active Tile/Die/Bank on the live floorplan.".into(),
        input_schema: json!({
            "type": "object",
            "properties": { "t_ms": { "type": "number" } },
            "required": ["t_ms"]
        }),
        safety_tier: SafetyTier::ReadOnly,
    });
    let set_params_props: serde_json::Map<String, Value> = [
        ("quant", "string"), ("stack", "string"), ("stack_layers", "integer"), ("rom_quadrants", "integer"),
        ("beol", "string"), ("logic_node", "string"), ("base_area_mm2", "integer"), ("mac", "string"),
        ("mac_count", "integer"), ("clock_mhz", "number"),
        ("sram_mb", "integer"), ("sdram_gb", "integer"), ("sdram_bw_gbs", "number"),
        ("ssd_gb", "integer"), ("ssd_bw_gbs", "number"),
        ("rom_weight_pct", "number"), ("sdram_weight_pct", "number"), ("ssd_weight_pct", "number"),
        ("fx_rmb_per_usd", "number"), ("logic_wafer_usd", "number"), ("rom_wafer_usd", "number"),
        ("sdram_usd_per_gb", "number"), ("ssd_usd_per_gb", "number"),
        ("pkg_substrate_usd", "number"), ("board_bom_usd", "number"),
        ("bond_step_usd", "number"), ("bond_yield_per_step", "number"),
        ("skydive", "string"), ("context", "string"), ("ecc", "string"), ("tsv", "string"), ("uep", "string"),
        ("volume", "string"), ("volume_units", "integer"), ("bonding", "string"),
        ("corner", "string"), ("t_sink_c", "number"), ("vdd_v", "number"),
        ("mtp_enabled", "boolean"), ("via_only_rom", "boolean"),
    ]
    .into_iter()
    .map(|(k, ty)| (k.to_string(), json!({ "type": ty })))
    .collect();
    reg.register(ToolSpec {
        name: "rom_set_params".into(),
        description: "Mutate any silicon/memory/pricing parameter (quant, stack 1H..12H, stack_layers, rom_quadrants 1..4, beol 7A|14B|14B2|14C|14D|20D|28E, logic_node 7nm|14nm|20nm|28nm, base_area_mm2 200..800, mac, mac_count 2048..65536, clock_mhz 400..2200, sram_mb, sdram_gb, sdram_bw_gbs, ssd_gb, ssd_bw_gbs, rom_weight_pct, sdram_weight_pct, ssd_weight_pct, fx_rmb_per_usd, logic_wafer_usd, rom_wafer_usd, sdram_usd_per_gb, ssd_usd_per_gb, pkg_substrate_usd, board_bom_usd, bond_step_usd, bond_yield_per_step, skydive, context, ecc, tsv, uep, volume, volume_units, bonding, corner, t_sink_c, vdd_v, mtp_enabled, via_only_rom), record undo point, and re-solve Tier-0 (<2ms).".into(),
        input_schema: json!({
            "type": "object",
            "properties": Value::Object(set_params_props.clone())
        }),
        safety_tier: SafetyTier::DraftMutation,
    });
    reg.register(ToolSpec {
        name: "rom_set_constraints".into(),
        description: "Update editable *.req.splash gate thresholds (min_skydive_tps, max_ttft_ms, min_ecc_yield_pct, max_dt_c, max_ir_mv, max_bow_um, max_bom_rmb).".into(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "min_skydive_tps": { "type": "number" },
                "max_ttft_ms": { "type": "number" },
                "min_ecc_yield_pct": { "type": "number" },
                "max_dt_c": { "type": "number" },
                "max_ir_mv": { "type": "number" },
                "max_bow_um": { "type": "number" },
                "max_bom_rmb": { "type": "number" }
            }
        }),
        safety_tier: SafetyTier::DraftMutation,
    });
    reg.register(ToolSpec {
        name: "rom_load_model".into(),
        description: "Switch active AI model to a built-in architecture (qwen4_35b_a3b | qwen3_8b_edge | deepseek_v3_lite | llama31_70b) OR load a custom JSON / HuggingFace config.json file from disk.".into(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "model_id": { "type": "string" },
                "config_path": { "type": "string" }
            }
        }),
        safety_tier: SafetyTier::DraftMutation,
    });
    reg.register(ToolSpec {
        name: "rom_profile_manage".into(),
        description: "Manage named parameter profiles/snapshots (action: list | save | load | duplicate | delete | diff) without overwriting other snapshots.".into(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "action": { "type": "string" },
                "name": { "type": "string" },
                "compare_with": { "type": "string" }
            },
            "required": ["action"]
        }),
        safety_tier: SafetyTier::DraftMutation,
    });
    reg.register(ToolSpec {
        name: "rom_undo_redo".into(),
        description: "Undo or Redo the last parameter/model mutation (action: undo | redo).".into(),
        input_schema: json!({
            "type": "object",
            "properties": { "action": { "type": "string" } },
            "required": ["action"]
        }),
        safety_tier: SafetyTier::DraftMutation,
    });
    let mut stage_props = set_params_props.clone();
    stage_props.insert("branch_name".into(), json!({ "type": "string" }));
    reg.register(ToolSpec {
        name: "rom_stage_branch_diff".into(),
        description: "Stage a named candidate profile with arbitrary V4 parameter overrides (process nodes, 1H..12H stack, memory hierarchy, live pricing) and return exact signed deltas vs baseline.".into(),
        input_schema: json!({
            "type": "object",
            "properties": Value::Object(stage_props),
            "required": ["branch_name"]
        }),
        safety_tier: SafetyTier::DraftMutation,
    });
    reg.register(ToolSpec {
        name: "rom_project_new".into(),
        description: "Create a fresh named .romproj workspace.".into(),
        input_schema: json!({
            "type": "object",
            "properties": { "project_name": { "type": "string" } }
        }),
        safety_tier: SafetyTier::DraftMutation,
    });
    reg.register(ToolSpec {
        name: "rom_project_open".into(),
        description: "Open an existing .romproj workspace file from disk (by filename in projects/ or full path).".into(),
        input_schema: json!({
            "type": "object",
            "properties": { "path": { "type": "string" } },
            "required": ["path"]
        }),
        safety_tier: SafetyTier::DraftMutation,
    });
    reg.register(ToolSpec {
        name: "rom_project_save".into(),
        description: "Save or Save-As the active workspace (model, profiles, constraints, layout) to a .romproj file inside projects/.".into(),
        input_schema: json!({
            "type": "object",
            "properties": { "name": { "type": "string", "description": "Optional Save-As project name (without .romproj)" } }
        }),
        safety_tier: SafetyTier::DraftMutation,
    });
    reg.register(ToolSpec {
        name: "rom_run_tier1_verify".into(),
        description: "Run non-blocking Tier-1 local verification (48x48xN Fine FEM + 200-node SPICE3 .cir MNA + 10K BCH Monte-Carlo) and calibrate Tier-0.".into(),
        input_schema: json!({
            "type": "object",
            "properties": { "corner": { "type": "string" } }
        }),
        safety_tier: SafetyTier::ComputeJob,
    });
    reg.register(ToolSpec {
        name: "rom_run_scope_sim".into(),
        description: "Run mixed-signal 48-cycle RTL + Analog Oscilloscope simulation (or load an external Verilator .vcd/.fst via optional `vcd_path` using wellen v0.25) and open the dockable Scope instrument tool.".into(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "vcd_path": { "type": "string", "description": "Optional path to an external Verilator .vcd or .fst file to load via wellen v0.25" }
            }
        }),
        safety_tier: SafetyTier::ComputeJob,
    });
    reg.register(ToolSpec {
        name: "rom_commit_branch".into(),
        description: "Promote active candidate profile to baseline `main`. Requires explicit human operator approval in Host ApprovalModal.".into(),
        input_schema: json!({
            "type": "object",
            "properties": { "branch_name": { "type": "string" } }
        }),
        safety_tier: SafetyTier::RequiresApproval,
    });
    reg.register(ToolSpec {
        name: "rom_export_tier2_signoff".into(),
        description: "Export Tier-2 Foundry Signoff Pack (RedHawk, Power CSV, self-contained HSPICE PVT, Calibre SVRF) + all 6 Deliverables + manifest.sha256. Requires explicit human operator approval.".into(),
        input_schema: json!({
            "type": "object",
            "properties": { "branch_name": { "type": "string" } }
        }),
        safety_tier: SafetyTier::RequiresApproval,
    });
    reg
}

fn parse_axis(s: &str) -> Option<ParetoAxisMetric> {
    match s.trim().to_lowercase().as_str() {
        "bom" | "bom_rmb" => Some(ParetoAxisMetric::BomRmb),
        "5fps" | "skydive" | "tps_5fps" => Some(ParetoAxisMetric::SkydiveTps),
        "decode" | "decode_tps" => Some(ParetoAxisMetric::DecodeTps),
        "ttft" | "ttft_ms" => Some(ParetoAxisMetric::TtftMs),
        "dt" | "thermal" | "dt_c" => Some(ParetoAxisMetric::HotspotDtC),
        "ir" | "pdn" | "ir_mv" => Some(ParetoAxisMetric::PdnIrMv),
        "bow" | "warpage" | "bow_um" => Some(ParetoAxisMetric::BowUm),
        "power" | "power_w" => Some(ParetoAxisMetric::PowerBurstW),
        "cap" | "capacity" | "cap_gb" => Some(ParetoAxisMetric::RomCapGb),
        _ => None,
    }
}

pub fn apply_param_overrides(p: &mut DesignParams, args: &Value) {
    if let Some(s) = args.get("quant").and_then(Value::as_str) {
        p.quant = match s.to_uppercase().as_str() {
            "Q1" => QuantProfile::Q1PureW4,
            "Q2" => QuantProfile::Q2Qat45,
            "Q3" => QuantProfile::Q3Qat50,
            "Q4" => QuantProfile::Q4W8,
            "Q5" => QuantProfile::Q5W8Slim,
            _ => p.quant,
        };
    }
    if let Some(s) = args.get("stack").and_then(Value::as_str) {
        let up = s.trim().to_uppercase();
        match up.as_str() {
            "3H" => {
                p.stack = StackHeight::H3;
                p.stack_layers_override = None;
            }
            "4H" => {
                p.stack = StackHeight::H4;
                p.stack_layers_override = None;
            }
            "6H" => {
                p.stack = StackHeight::H6;
                p.stack_layers_override = None;
            }
            other => {
                if let Ok(h) = other.trim_end_matches('H').parse::<u32>() {
                    p.stack_layers_override = Some(h.clamp(1, 12));
                }
            }
        }
    }
    if let Some(h) = args.get("stack_layers").and_then(Value::as_u64) {
        p.stack_layers_override = Some((h as u32).clamp(1, 12));
    }
    if let Some(q) = args.get("rom_quadrants").and_then(Value::as_u64) {
        p.rom_quadrants = (q as u32).clamp(1, 4);
    }
    if let Some(s) = args.get("beol").and_then(Value::as_str) {
        p.beol = match s.trim().to_uppercase().as_str() {
            "7A" | "7NM" | "N7" => BeolProfile::B7A,
            "14B" | "B" => BeolProfile::B14Custom,
            "14B2" | "B2" => BeolProfile::B14B2,
            "14C" | "C" => BeolProfile::B14C,
            "14D" | "D" => BeolProfile::B14D,
            "20D" | "20NM" | "N20" => BeolProfile::B20D,
            "28E" | "E" | "28NM" => BeolProfile::B28E,
            _ => p.beol,
        };
    }
    if let Some(s) = args.get("logic_node").and_then(Value::as_str) {
        if let Some(n) = LogicNode::from_code(s) {
            p.logic_node = n;
        }
    }
    if let Some(a) = args.get("base_area_mm2").and_then(Value::as_u64) {
        p.base_area_mm2 = (a as u32).clamp(200, 800);
    }
    if let Some(s) = args.get("mac").and_then(Value::as_str) {
        p.mac = match s.to_uppercase().as_str() {
            "4K" => MacArray::Mac4K,
            "8K" => MacArray::Mac8K,
            "12K" => MacArray::Mac12K,
            "16K" => MacArray::Mac16K,
            _ => p.mac,
        };
        p.mac_count_override = None;
    }
    if let Some(mc) = args.get("mac_count").and_then(Value::as_u64) {
        p.mac_count_override = Some((mc as u32).clamp(2048, 65536));
    }
    if let Some(clk) = args.get("clock_mhz").and_then(Value::as_f64) {
        p.clock_mhz = clk.clamp(400.0, 2200.0);
    }
    if let Some(v) = args.get("sram_mb").and_then(Value::as_u64) {
        p.memory.sram_mb = (v as u32).clamp(32, 1024);
    }
    if let Some(v) = args.get("sdram_gb").and_then(Value::as_u64) {
        p.memory.sdram_gb = (v as u32).clamp(0, 512);
    }
    if let Some(v) = args.get("sdram_bw_gbs").and_then(Value::as_f64) {
        p.memory.sdram_bw_gbs = v.clamp(10.0, 2048.0);
    }
    if let Some(v) = args.get("ssd_gb").and_then(Value::as_u64) {
        p.memory.ssd_gb = (v as u32).clamp(0, 8192);
    }
    if let Some(v) = args.get("ssd_bw_gbs").and_then(Value::as_f64) {
        p.memory.ssd_bw_gbs = v.clamp(0.5, 64.0);
    }
    if let Some(v) = args.get("rom_weight_pct").and_then(Value::as_f64) {
        p.memory.rom_weight_pct = v.clamp(0.0, 100.0);
    }
    if let Some(v) = args.get("sdram_weight_pct").and_then(Value::as_f64) {
        p.memory.sdram_weight_pct = v.clamp(0.0, 100.0);
    }
    if let Some(v) = args.get("ssd_weight_pct").and_then(Value::as_f64) {
        p.memory.ssd_weight_pct = v.clamp(0.0, 100.0);
    }
    if let Some(v) = args.get("fx_rmb_per_usd").and_then(Value::as_f64) {
        p.cost.fx_rmb_per_usd = v.clamp(1.0, 20.0);
    }
    if let Some(v) = args.get("logic_wafer_usd").and_then(Value::as_f64) {
        p.cost.logic_wafer_usd_override = Some(v.clamp(500.0, 50_000.0));
    }
    if let Some(v) = args.get("rom_wafer_usd").and_then(Value::as_f64) {
        p.cost.rom_wafer_usd_override = Some(v.clamp(500.0, 50_000.0));
    }
    if let Some(v) = args.get("sdram_usd_per_gb").and_then(Value::as_f64) {
        p.cost.sdram_usd_per_gb = v.clamp(0.5, 50.0);
    }
    if let Some(v) = args.get("ssd_usd_per_gb").and_then(Value::as_f64) {
        p.cost.ssd_usd_per_gb = v.clamp(0.01, 5.0);
    }
    if let Some(v) = args.get("pkg_substrate_usd").and_then(Value::as_f64) {
        p.cost.pkg_substrate_usd = v.clamp(5.0, 500.0);
    }
    if let Some(v) = args.get("board_bom_usd").and_then(Value::as_f64) {
        p.cost.board_bom_usd = v.clamp(20.0, 2000.0);
    }
    if let Some(v) = args.get("bond_step_usd").and_then(Value::as_f64) {
        p.cost.bond_step_usd_override = Some(v.clamp(0.5, 50.0));
    }
    if let Some(v) = args.get("bond_yield_per_step").and_then(Value::as_f64) {
        p.cost.bond_yield_per_step = v.clamp(0.85, 0.9999);
    }
    if let Some(s) = args.get("skydive").and_then(Value::as_str) {
        p.skydive = match s.to_lowercase().as_str() {
            "1fps" | "1" => SkydiveFps::Fps1,
            "2fps" | "2" => SkydiveFps::Fps2,
            "5fps" | "5" => SkydiveFps::Fps5,
            _ => p.skydive,
        };
    }
    if let Some(s) = args.get("context").and_then(Value::as_str) {
        p.context = match s.to_uppercase().as_str() {
            "32K" => ContextLen::Ctx32K,
            "128K" => ContextLen::Ctx128K,
            _ => p.context,
        };
    }
    if let Some(s) = args.get("ecc").and_then(Value::as_str) {
        p.ecc = match s.to_uppercase().as_str() {
            "SEC" | "SECDED" => EccScheme::SecdedG32,
            "BCH-4" | "BCH4" | "BCH-512" => EccScheme::Bch512T4,
            "BCH-6" | "BCH6" => EccScheme::Bch512T6,
            _ => p.ecc,
        };
    }
    if let Some(s) = args.get("tsv").and_then(Value::as_str) {
        p.tsv = match s.to_lowercase().as_str() {
            "cent" | "central" => TsvTopology::Central,
            "semi" | "semidist" => TsvTopology::SemiDist,
            "dist16" | "dist" => TsvTopology::Dist16,
            _ => p.tsv,
        };
    }
    if let Some(s) = args.get("uep").and_then(Value::as_str) {
        p.uep = match s.to_lowercase().as_str() {
            "core" => UepPlacement::OverMacCore,
            "uep" | "sram" | "coolsram" => UepPlacement::CoolSramPerimeter,
            _ => p.uep,
        };
    }
    if let Some(s) = args.get("volume").and_then(Value::as_str) {
        p.volume = match s.to_uppercase().as_str() {
            "1K" => VolumeTier::V1K,
            "5K" => VolumeTier::V5K,
            "10K" => VolumeTier::V10K,
            "50K" => VolumeTier::V50K,
            "100K" => VolumeTier::V100K,
            _ => p.volume,
        };
        p.volume_override = None;
    }
    if let Some(vu) = args.get("volume_units").and_then(Value::as_u64) {
        p.volume_override = Some((vu as u32).clamp(500, 500_000));
    }
    if let Some(s) = args.get("bonding").and_then(Value::as_str) {
        p.bonding = if s.contains('2') {
            BondingTier::HighVol2
        } else if s.contains("10") {
            BondingTier::LowVol10
        } else {
            BondingTier::MidVol6
        };
    }
    if let Some(s) = args.get("corner").and_then(Value::as_str) {
        let up = s.to_uppercase();
        if up.contains("SS") {
            p.corner = PvtCorner::Ss85;
            p.t_sink_override_c = None;
            p.vdd_override_v = None;
        } else if up.contains("FF") {
            p.corner = PvtCorner::Ff25;
            p.t_sink_override_c = None;
            p.vdd_override_v = None;
        } else if up.contains("TT") {
            p.corner = PvtCorner::Tt55;
            p.t_sink_override_c = None;
            p.vdd_override_v = None;
        }
    }
    if let Some(ts) = args.get("t_sink_c").and_then(Value::as_f64) {
        p.t_sink_override_c = Some(ts.clamp(10.0, 115.0));
    }
    if let Some(vd) = args.get("vdd_v").and_then(Value::as_f64) {
        p.vdd_override_v = Some(vd.clamp(0.60, 1.05));
    }
    if let Some(b) = args.get("mtp_enabled").and_then(Value::as_bool) {
        p.mtp_enabled = b;
    }
    if let Some(b) = args.get("via_only_rom").and_then(Value::as_bool) {
        p.via_only_rom = b;
    }
}

/// Authoritative Host tool dispatcher executing all 17 V3 tools over `SharedHostState`.
pub struct HostRomDispatcher {
    pub registry: ToolRegistry,
    pub state: Arc<Mutex<SharedHostState>>,
}

impl HostRomDispatcher {
    pub fn new(state: Arc<Mutex<SharedHostState>>) -> Self {
        Self {
            registry: build_rom_tool_registry(),
            state,
        }
    }

    pub fn list_tools_json(&self) -> Value {
        let tools: Vec<Value> = self
            .registry
            .list()
            .into_iter()
            .map(|spec| {
                json!({
                    "name": spec.name,
                    "description": spec.description,
                    "inputSchema": spec.input_schema,
                    "annotations": {
                        "readOnlyHint": spec.safety_tier == SafetyTier::ReadOnly,
                        "destructiveHint": false,
                        "idempotentHint": spec.safety_tier == SafetyTier::ReadOnly,
                        "openWorldHint": false
                    }
                })
            })
            .collect();
        json!({ "tools": tools })
    }

    pub fn dispatch(
        &self,
        tool: &str,
        arguments: &Value,
        approval_id: Option<&str>,
    ) -> Result<Value, String> {
        self.dispatch_internal(tool, arguments, approval_id, false)
    }

    /// Dispatch a tool call from a background MCP control-socket worker thread.
    /// For `RequiresApproval` tools, registers a per-request Condvar waiter, emits
    /// `ApprovalRequested` to the GUI, drops the `SharedHostState` lock, and parks
    /// up to 120s until the human clicks Approve or Deny — resuming Codex's `tools/call`
    /// directly with the real JSON execution payload or explicit denial!
    pub fn dispatch_await_approval(
        &self,
        tool: &str,
        arguments: &Value,
        approval_id: Option<&str>,
    ) -> Result<Value, String> {
        self.dispatch_internal(tool, arguments, approval_id, true)
    }

    fn dispatch_internal(
        &self,
        tool: &str,
        arguments: &Value,
        approval_id: Option<&str>,
        await_human_approval: bool,
    ) -> Result<Value, String> {
        let t0 = std::time::Instant::now();
        let spec = self.registry.authorize_call(tool, arguments)?;

        // Non-blocking mutex handling for Tier-1 compute jobs!
        if spec.name == "rom_run_tier1_verify" {
            let (params_copy, out_root, audit_path, session_id) = {
                let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
                apply_param_overrides(&mut st.active_params, arguments);
                (
                    st.active_params.clone(),
                    st.signoff_root.clone(),
                    st.audit_path.clone(),
                    st.session_id.clone(),
                )
            };
            // Mutex is RELEASED while 48x48 FEM + 200-node SPICE3 + 10K BCH runs!
            let report = run_tier1_verification(&params_copy, &out_root);
            let lat_ms = t0.elapsed().as_millis() as u64;
            let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
            st.calibration = report.updated_calibration.clone();
            st.recompute_active();
            st.last_tier1 = Some(report.clone());
            let sol = st.active_sol.clone();
            let branch = st.active_branch.clone();
            let dirty = st.dirty;
            st.emit(HostBridgeEvent::Tier1Completed(Box::new(report.clone())));
            st.emit(HostBridgeEvent::ParamsUpdated {
                branch,
                params: params_copy,
                sol: Box::new(sol),
                dirty,
            });
            append_audit_log(&audit_path, &session_id, &spec.name, spec.safety_tier, "ok");
            st.emit(HostBridgeEvent::ToolAuditNote {
                tool: spec.name.clone(),
                detail: format!("{} ({lat_ms}ms)", spec.safety_tier.label()),
                latency_ms: lat_ms,
            });
            return Ok(json!({
                "calibrated": true,
                "corner": report.corner_label,
                "model": report.model_name,
                "fine_fem_t_peak_c": (report.fine_fem_t_peak_c * 100.0).round() / 100.0,
                "thermal_err_c": (report.thermal_err_c * 100.0).round() / 100.0,
                "spice_engine": report.spice_engine_label,
                "spice_200node_dv_mv": (report.spice_dv_sense_mv * 10.0).round() / 10.0,
                "spice_cir_path": report.spice_cir_path,
                "ecc_engine": report.ecc_engine_label,
                "rtl_codewords_tested": report.rtl_codewords_tested,
                "rtl_uncorrectable_cws": report.rtl_uncorrectable_cws,
                "total_ms": report.total_ms,
            }));
        }

        let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());

        // Host-enforced default-deny boundary for RequiresApproval tools!
        if spec.safety_tier == SafetyTier::RequiresApproval {
            let redeemed = approval_id
                .map(|id| st.approval_gate.redeem(id, &spec.name, arguments))
                .unwrap_or(false);
            if !redeemed {
                let branch_name = arguments
                    .get("branch_name")
                    .and_then(Value::as_str)
                    .unwrap_or(&st.active_branch)
                    .to_string();
                let target_path = if spec.name == "rom_export_tier2_signoff" {
                    st.signoff_root.join(&branch_name).display().to_string()
                } else {
                    format!("branch:main <- {branch_name}")
                };
                let summary = if spec.name == "rom_export_tier2_signoff" {
                    format!(
                        "Write 4 Foundry Signoff Decks + 6 Compiler Deliverables + manifest.sha256 for `{branch_name}` ({})",
                        st.active_params.model.name
                    )
                } else {
                    format!("Promote staged profile `{branch_name}` to baseline `main`")
                };
                let pending = st.approval_gate.request(
                    spec.name.clone(),
                    arguments.clone(),
                    summary,
                    target_path,
                    branch_name,
                );
                let waiter = if await_human_approval {
                    Some(st.approval_gate.register_waiter(&pending.id))
                } else {
                    None
                };
                append_audit_log(
                    &st.audit_path,
                    &st.session_id,
                    &spec.name,
                    spec.safety_tier,
                    &format!("approval_required:{}", pending.id),
                );
                st.emit(HostBridgeEvent::ApprovalRequested(pending.clone()));
                if let Some(pair) = waiter {
                    let pending_id = pending.id.clone();
                    let pending_summary = pending.summary.clone();
                    // CRITICAL: Drop SharedHostState mutex before blocking on human click!
                    drop(st);
                    let (lock, cv) = &*pair;
                    let guard = lock.lock().unwrap_or_else(|e| e.into_inner());
                    let (guard, timeout_res) = cv
                        .wait_timeout_while(guard, Duration::from_secs(120), |dec| dec.is_none())
                        .unwrap_or_else(|e| e.into_inner());
                    let decision = *guard;
                    drop(guard);
                    match decision {
                        Some(ApprovalDecision::Approved) => {
                            return self.dispatch_internal(tool, arguments, Some(&pending_id), false);
                        }
                        Some(ApprovalDecision::Denied) => {
                            let st_aud = self.state.lock().unwrap_or_else(|e| e.into_inner());
                            append_audit_log(
                                &st_aud.audit_path,
                                &st_aud.session_id,
                                &spec.name,
                                spec.safety_tier,
                                &format!("approval_denied:{pending_id}"),
                            );
                            return Err(format!(
                                "APPROVAL_DENIED ({pending_id}): human operator rejected `{}` ({pending_summary}).",
                                spec.name
                            ));
                        }
                        None => {
                            let mut st_to = self.state.lock().unwrap_or_else(|e| e.into_inner());
                            st_to.approval_gate.clear_waiter(&pending_id);
                            let _ = st_to.approval_gate.reject(&pending_id);
                            let timed_out = timeout_res.timed_out();
                            return Err(format!(
                                "APPROVAL_TIMEOUT ({pending_id}): timed_out={timed_out} waiting for human operator click on `{}`.",
                                spec.name
                            ));
                        }
                    }
                }
                return Err(format!(
                    "APPROVAL_REQUIRED ({}): {} — awaiting human operator click in ROM-3D Studio Host ApprovalModal.",
                    pending.id, pending.summary
                ));
            }
        }

        let res = match spec.name.as_str() {
            "rom_get_design_state" => {
                let s = &st.active_sol;
                let gates: Vec<Value> = s
                    .gates
                    .iter()
                    .map(|g| {
                        json!({
                            "id": g.id, "name": g.name, "value": g.value_str,
                            "limit": g.limit_str, "slack": g.slack_str, "pass": g.pass
                        })
                    })
                    .collect();
                let profile_names: Vec<String> = st.branches.keys().cloned().collect();
                Ok(json!({
                    "project_name": st.project_name,
                    "dirty": st.dirty,
                    "active_branch": st.active_branch,
                    "baseline_branch": st.baseline_branch,
                    "profiles": profile_names,
                    "model_name": s.params.model.name,
                    "model_layers": s.params.model.num_layers,
                    "summary": s.params.summary_tag(),
                    "logic_node": s.params.logic_node.code(),
                    "beol": s.params.beol.code(),
                    "beol_node_nm": s.params.beol.node_nm(),
                    "effective_stack_layers": s.params.effective_stack_layers(),
                    "rom_quadrants": s.params.effective_rom_quadrants(),
                    "memory": s.params.memory,
                    "cost": s.params.cost,
                    "effective_logic_wafer_usd": s.params.effective_logic_wafer_usd(),
                    "effective_rom_wafer_usd": s.params.effective_rom_wafer_usd(),
                    "corner": s.params.corner.full_label(),
                    "clock_mhz": s.params.clock_mhz,
                    "base_area_mm2": s.params.base_area_mm2,
                    "via_only_rom": s.params.via_only_rom,
                    "rom_cap_gb": (s.tile.rom_cap_gb * 100.0).round() / 100.0,
                    "model_req_gb": (s.tile.model_req_gb * 100.0).round() / 100.0,
                    "bond_pitch_um": s.tile.bond_pitch_um,
                    "decode_tps": (s.timing.decode_tps * 10.0).round() / 10.0,
                    "skydive_5fps_tps": s.timing.skydive_concurrent_tps,
                    "ttft_1k_ms": s.timing.ttft_1k_ms.round(),
                    "power_dec_w": (s.timing.p_chip_dec_w * 10.0).round() / 10.0,
                    "power_leak_w": (s.timing.p_leak_w * 10.0).round() / 10.0,
                    "power_burst_w": (s.timing.p_chip_burst_w * 10.0).round() / 10.0,
                    "t_peak_c": (s.thermal.t_peak_c * 100.0).round() / 100.0,
                    "dt_hotspot_c": (s.thermal.dt_hotspot_c * 100.0).round() / 100.0,
                    "t_uep_avg_c": (s.thermal.t_uep_avg_c * 100.0).round() / 100.0,
                    "dv_sense_mv": (s.circuit.bitline.dv_sense_strobe_mv * 10.0).round() / 10.0,
                    "pdn_peak_ir_mv": (s.circuit.pdn.peak_ir_mv * 10.0).round() / 10.0,
                    "pdn_per_tier_mv": s.circuit.pdn.per_tier_peak_mv.iter().map(|v| (v * 10.0).round() / 10.0).collect::<Vec<_>>(),
                    "raw_ber": s.circuit.active_raw_ber,
                    "ecc_die_yield_pct": (s.ecc.die_yield_pct * 100.0).round() / 100.0,
                    "suhir_bow_um": (s.warpage.bow_um * 100.0).round() / 100.0,
                    "som_all_in_rmb": s.econ.som_all_in_rmb,
                    "pass_count": s.pass_count,
                    "gates": gates,
                    "can_undo": st.undo.can_undo(),
                    "can_redo": st.undo.can_redo(),
                    "tier1_calibrated": st.calibration.calibrated,
                }))
            }
            "rom_sweep_pareto" => {
                let mut cfg = st.sweep_config.clone();
                if let Some(arr) = arguments.get("stacks").and_then(Value::as_array) {
                    let v: Vec<StackHeight> = arr
                        .iter()
                        .filter_map(Value::as_str)
                        .filter_map(|s| match s.to_uppercase().as_str() {
                            "3H" => Some(StackHeight::H3),
                            "4H" => Some(StackHeight::H4),
                            "6H" => Some(StackHeight::H6),
                            _ => None,
                        })
                        .collect();
                    if !v.is_empty() {
                        cfg.stacks = v;
                    }
                }
                if let Some(arr) = arguments.get("quants").and_then(Value::as_array) {
                    let v: Vec<QuantProfile> = arr
                        .iter()
                        .filter_map(Value::as_str)
                        .filter_map(|s| match s.to_uppercase().as_str() {
                            "Q1" => Some(QuantProfile::Q1PureW4),
                            "Q2" => Some(QuantProfile::Q2Qat45),
                            "Q3" => Some(QuantProfile::Q3Qat50),
                            "Q4" => Some(QuantProfile::Q4W8),
                            "Q5" => Some(QuantProfile::Q5W8Slim),
                            _ => None,
                        })
                        .collect();
                    if !v.is_empty() {
                        cfg.quants = v;
                    }
                }
                if let Some(arr) = arguments.get("macs").and_then(Value::as_array) {
                    let v: Vec<MacArray> = arr
                        .iter()
                        .filter_map(Value::as_str)
                        .filter_map(|s| match s.to_uppercase().as_str() {
                            "4K" => Some(MacArray::Mac4K),
                            "8K" => Some(MacArray::Mac8K),
                            "12K" => Some(MacArray::Mac12K),
                            "16K" => Some(MacArray::Mac16K),
                            _ => None,
                        })
                        .collect();
                    if !v.is_empty() {
                        cfg.macs = v;
                    }
                }
                if let Some(xa) = arguments.get("x_axis").and_then(Value::as_str).and_then(parse_axis) {
                    cfg.x_axis = xa;
                }
                if let Some(ya) = arguments.get("y_axis").and_then(Value::as_str).and_then(parse_axis) {
                    cfg.y_axis = ya;
                }
                st.sweep_config = cfg.clone();
                let sweep = run_custom_pareto_sweep(&st.active_params, &st.calibration, &cfg);
                let frontier: Vec<Value> = sweep
                    .frontier_indices
                    .iter()
                    .map(|&i| {
                        let pt = &sweep.points[i];
                        json!({
                            "id": pt.id,
                            "bom_rmb": pt.bom_rmb,
                            "tps_5fps": pt.tps_5fps,
                            "decode_tps": (pt.decode_tps * 10.0).round() / 10.0,
                            "dt_hotspot_c": (pt.dt_hotspot_c * 10.0).round() / 10.0,
                            "bow_um": (pt.bow_um * 10.0).round() / 10.0,
                        })
                    })
                    .collect();
                let out = json!({
                    "model": st.active_params.model.name,
                    "x_axis": cfg.x_axis.label(),
                    "y_axis": cfg.y_axis.label(),
                    "total_evaluated": sweep.points.len(),
                    "feasible_count": sweep.feasible_count,
                    "elapsed_ms": (sweep.elapsed_ms * 10.0).round() / 10.0,
                    "pareto_frontier": frontier,
                });
                st.pareto = sweep.clone();
                st.emit(HostBridgeEvent::ParetoUpdated(Box::new(sweep)));
                Ok(out)
            }
            "rom_probe_point" => {
                let side_mm = (st.active_params.base_area_mm2 as f64).sqrt();
                let x_mm = arguments.get("x_mm").and_then(Value::as_f64).unwrap_or(side_mm * 0.5);
                let y_mm = arguments.get("y_mm").and_then(Value::as_f64).unwrap_or(side_mm * 0.5);
                let die_z = arguments.get("die_z").and_then(Value::as_u64).unwrap_or(1) as usize;
                let n = st.active_sol.thermal.grid_n;
                let cx = ((x_mm / side_mm).clamp(0.0, 0.999) * n as f64) as usize;
                let cy = ((y_mm / side_mm).clamp(0.0, 0.999) * n as f64) as usize;
                let zc = die_z.min(st.active_sol.thermal.num_z - 1);
                let temp_c = st.active_sol.thermal.sample_c(cx, cy, zc);
                let ir_mv = st.active_sol.circuit.pdn.ir_drop_mv[zc][cy * n + cx];
                let ber = if zc == 0 { 0.0 } else { st.active_sol.circuit.raw_ber_grid[cy * n + cx] };
                let dvs = st.active_sol.circuit.bitline.dv_sense_strobe_mv;
                st.emit(HostBridgeEvent::PointProbed {
                    x_mm,
                    y_mm,
                    die_z: zc,
                    temp_c,
                    ir_mv,
                    ber,
                });
                Ok(json!({
                    "x_mm": (x_mm * 10.0).round() / 10.0,
                    "y_mm": (y_mm * 10.0).round() / 10.0,
                    "die_z": zc,
                    "temp_c": (temp_c * 100.0).round() / 100.0,
                    "pdn_ir_mv": (ir_mv * 100.0).round() / 100.0,
                    "dv_sense_mv": if zc == 0 { Value::Null } else { json!((dvs * 10.0).round() / 10.0) },
                    "raw_ber": if zc == 0 { Value::Null } else { json!(ber) },
                    "corner": st.active_params.corner.full_label(),
                }))
            }
            "rom_set_viewport" => {
                let cmd = ViewportCommand {
                    perspective: arguments.get("perspective").and_then(Value::as_str).map(str::to_owned),
                    view_mode: arguments.get("view_mode").and_then(Value::as_str).map(str::to_owned),
                    overlay: arguments.get("overlay").and_then(Value::as_str).map(str::to_owned),
                    die_z: arguments.get("die_z").and_then(Value::as_u64).map(|v| v as usize),
                    z_spread: arguments.get("z_spread").and_then(Value::as_f64),
                    zoom: arguments.get("zoom").and_then(Value::as_f64),
                    fit_view: arguments.get("fit_view").and_then(Value::as_bool),
                    focus_hotspot: arguments.get("focus_hotspot").and_then(Value::as_bool),
                    maximize_pane: arguments.get("maximize_pane").and_then(Value::as_str).map(str::to_owned),
                };
                st.emit(HostBridgeEvent::ViewportSteered(cmd.clone()));
                Ok(json!({ "viewport_updated": true, "command": cmd }))
            }
            "rom_scrub_timecursor" => {
                let t_ms = arguments.get("t_ms").and_then(Value::as_f64).unwrap_or(0.84);
                let tot_ms = (st.active_sol.timing.t_total_us * 1e-3).max(0.1);
                let t_norm = (t_ms / tot_ms).clamp(0.0, 1.0);
                let sample = sample_timecursor(&st.active_sol, t_norm);
                st.emit(HostBridgeEvent::TimeCursorScrubbed { t_norm, t_ms });
                Ok(json!({
                    "t_ms": (sample.t_ms * 100.0).round() / 100.0,
                    "layer": sample.layer_idx + 1,
                    "num_layers": sample.num_layers,
                    "is_qsa": sample.is_qsa,
                    "active_tile": sample.active_tile,
                    "active_die": sample.active_die,
                    "active_bank": sample.active_bank,
                    "inst_power_w": (sample.inst_power_w * 10.0).round() / 10.0,
                    "label": sample.label,
                }))
            }
            "rom_set_params" => {
                st.push_undo("Codex rom_set_params");
                apply_param_overrides(&mut st.active_params, arguments);
                st.dirty = true;
                st.recompute_active();
                let sol = st.active_sol.clone();
                let params = st.active_params.clone();
                let branch = st.active_branch.clone();
                st.emit(HostBridgeEvent::ParamsUpdated {
                    branch: branch.clone(),
                    params,
                    sol: Box::new(sol.clone()),
                    dirty: true,
                });
                Ok(json!({
                    "branch": branch,
                    "summary": sol.params.summary_tag(),
                    "pass_count": sol.pass_count,
                    "som_all_in_rmb": sol.econ.som_all_in_rmb,
                    "skydive_5fps_tps": sol.timing.skydive_concurrent_tps,
                    "dt_hotspot_c": (sol.thermal.dt_hotspot_c * 100.0).round() / 100.0,
                    "pdn_peak_ir_mv": (sol.circuit.pdn.peak_ir_mv * 10.0).round() / 10.0,
                    "suhir_bow_um": (sol.warpage.bow_um * 100.0).round() / 100.0,
                }))
            }
            "rom_set_constraints" => {
                st.push_undo("Codex rom_set_constraints");
                let lim = &mut st.active_params.constraints;
                if let Some(v) = arguments.get("min_skydive_tps").and_then(Value::as_f64) { lim.min_skydive_tps = v.clamp(50.0, 2000.0); }
                if let Some(v) = arguments.get("max_ttft_ms").and_then(Value::as_f64) { lim.max_ttft_ms = v.clamp(50.0, 5000.0); }
                if let Some(v) = arguments.get("min_ecc_yield_pct").and_then(Value::as_f64) { lim.min_ecc_yield_pct = v.clamp(90.0, 99.99); }
                if let Some(v) = arguments.get("max_dt_c").and_then(Value::as_f64) { lim.max_dt_c = v.clamp(2.0, 30.0); }
                if let Some(v) = arguments.get("max_ir_mv").and_then(Value::as_f64) { lim.max_ir_mv = v.clamp(10.0, 80.0); }
                if let Some(v) = arguments.get("max_bow_um").and_then(Value::as_f64) { lim.max_bow_um = v.clamp(3.0, 25.0); }
                if let Some(v) = arguments.get("max_bom_rmb").and_then(Value::as_f64) { lim.max_bom_rmb = v.clamp(2000.0, 20000.0); }
                st.dirty = true;
                st.recompute_active();
                let sol = st.active_sol.clone();
                let params = st.active_params.clone();
                let branch = st.active_branch.clone();
                st.emit(HostBridgeEvent::ParamsUpdated {
                    branch,
                    params,
                    sol: Box::new(sol.clone()),
                    dirty: true,
                });
                Ok(json!({ "updated_constraints": sol.params.constraints, "pass_count": sol.pass_count }))
            }
            "rom_load_model" => {
                let loaded = if let Some(cp) = arguments.get("config_path").and_then(Value::as_str) {
                    let candidate = if Path::new(cp).is_absolute() {
                        PathBuf::from(cp)
                    } else {
                        st.projects_dir.join("models").join(cp)
                    };
                    ModelArchitectureSpec::from_file(&candidate)
                } else if let Some(mid) = arguments.get("model_id").and_then(Value::as_str) {
                    ModelArchitectureSpec::by_id(mid)
                        .or_else(|| st.custom_models.iter().find(|m| m.id == mid || m.name == mid).cloned())
                        .ok_or_else(|| format!("Unknown model_id `{mid}`"))
                } else {
                    Err("Provide either `model_id` or `config_path`".into())
                };
                match loaded {
                    Ok(spec) => {
                        st.push_undo(&format!("Load model {}", spec.name));
                        if !ModelArchitectureSpec::builtins().iter().any(|b| b.id == spec.id)
                            && !st.custom_models.iter().any(|c| c.id == spec.id)
                        {
                            st.custom_models.push(spec.clone());
                        }
                        st.active_params.model = spec.clone();
                        st.main_params.model = spec.clone();
                        for p in st.branches.values_mut() {
                            p.model = spec.clone();
                        }
                        st.dirty = true;
                        st.main_sol = solve_tier0_full(&st.main_params, &st.calibration);
                        st.recompute_active();
                        st.pareto = run_custom_pareto_sweep(&st.active_params, &st.calibration, &st.sweep_config);
                        let p = st.active_params.clone();
                        let s = st.active_sol.clone();
                        let ms = st.main_sol.clone();
                        let par = st.pareto.clone();
                        st.emit(HostBridgeEvent::ProfilesChanged {
                            active_branch: st.active_branch.clone(),
                            baseline_branch: st.baseline_branch.clone(),
                            branches: st.branches.clone(),
                            active_sol: Box::new(s.clone()),
                            main_sol: Box::new(ms),
                            dirty: true,
                        });
                        st.emit(HostBridgeEvent::ParetoUpdated(Box::new(par)));
                        Ok(json!({
                            "loaded_model": spec.name,
                            "family": spec.family,
                            "num_layers": spec.num_layers,
                            "total_params_b": (spec.total_params_b * 100.0).round() / 100.0,
                            "model_req_gb": (s.tile.model_req_gb * 100.0).round() / 100.0,
                            "rom_cap_gb": (s.tile.rom_cap_gb * 100.0).round() / 100.0,
                            "decode_tps": (s.timing.decode_tps * 10.0).round() / 10.0,
                            "pass_count": s.pass_count,
                            "summary": p.summary_tag(),
                        }))
                    }
                    Err(e) => Err(e),
                }
            }
            "rom_profile_manage" => {
                let act = arguments.get("action").and_then(Value::as_str).unwrap_or("list").to_lowercase();
                let name = arguments.get("name").and_then(Value::as_str).unwrap_or("").trim().to_string();
                match act.as_str() {
                    "list" => {
                        let list: Vec<Value> = st
                            .branches
                            .iter()
                            .map(|(k, p)| {
                                let s = solve_tier0_full(p, &st.calibration);
                                json!({
                                    "name": k,
                                    "active": *k == st.active_branch,
                                    "baseline": *k == st.baseline_branch,
                                    "summary": p.summary_tag(),
                                    "bom_rmb": s.econ.som_all_in_rmb,
                                    "tps_5fps": s.timing.skydive_concurrent_tps,
                                    "pass_count": s.pass_count,
                                })
                            })
                            .collect();
                        Ok(json!({ "profiles": list }))
                    }
                    "save" | "duplicate" => {
                        let target = if name.is_empty() {
                            format!("snap-{}", st.branches.len() + 1)
                        } else {
                            sanitize_filename(&name)
                        };
                        st.push_undo(&format!("Save profile {target}"));
                        st.active_branch = target.clone();
                        let cloned_params = st.active_params.clone();
                        st.branches.insert(target.clone(), cloned_params);
                        st.dirty = true;
                        st.recompute_active();
                        let s = st.active_sol.clone();
                        let ms = st.main_sol.clone();
                        st.emit(HostBridgeEvent::ProfilesChanged {
                            active_branch: target.clone(),
                            baseline_branch: st.baseline_branch.clone(),
                            branches: st.branches.clone(),
                            active_sol: Box::new(s),
                            main_sol: Box::new(ms),
                            dirty: true,
                        });
                        Ok(json!({ "saved_profile": target, "total_profiles": st.branches.len() }))
                    }
                    "load" => {
                        if let Some(loaded) = st.branches.get(&name).cloned() {
                            st.push_undo(&format!("Load profile {name}"));
                            st.active_branch = name.clone();
                            st.active_params = loaded;
                            st.recompute_active();
                            let s = st.active_sol.clone();
                            let ms = st.main_sol.clone();
                            st.emit(HostBridgeEvent::ProfilesChanged {
                                active_branch: name.clone(),
                                baseline_branch: st.baseline_branch.clone(),
                                branches: st.branches.clone(),
                                active_sol: Box::new(s.clone()),
                                main_sol: Box::new(ms),
                                dirty: st.dirty,
                            });
                            Ok(json!({ "loaded_profile": name, "summary": s.params.summary_tag(), "pass_count": s.pass_count }))
                        } else {
                            Err(format!("Profile `{name}` not found"))
                        }
                    }
                    "delete" => {
                        if name == st.baseline_branch || st.branches.len() <= 1 {
                            Err("Cannot delete active baseline or last remaining profile".into())
                        } else if st.branches.remove(&name).is_some() {
                            if st.active_branch == name {
                                st.active_branch = st.baseline_branch.clone();
                                st.active_params = st.branches[&st.active_branch].clone();
                                st.recompute_active();
                            }
                            st.dirty = true;
                            let s = st.active_sol.clone();
                            let ms = st.main_sol.clone();
                            st.emit(HostBridgeEvent::ProfilesChanged {
                                active_branch: st.active_branch.clone(),
                                baseline_branch: st.baseline_branch.clone(),
                                branches: st.branches.clone(),
                                active_sol: Box::new(s),
                                main_sol: Box::new(ms),
                                dirty: true,
                            });
                            Ok(json!({ "deleted_profile": name }))
                        } else {
                            Err(format!("Profile `{name}` not found"))
                        }
                    }
                    "diff" => {
                        let other_name = arguments
                            .get("compare_with")
                            .and_then(Value::as_str)
                            .unwrap_or(&st.baseline_branch);
                        let other_p = st
                            .branches
                            .get(other_name)
                            .cloned()
                            .unwrap_or_else(|| st.main_params.clone());
                        let os = solve_tier0_full(&other_p, &st.calibration);
                        let s = &st.active_sol;
                        Ok(json!({
                            "active": st.active_branch,
                            "compare_with": other_name,
                            "delta_bom_rmb": s.econ.som_all_in_rmb - os.econ.som_all_in_rmb,
                            "delta_5fps_tps": s.timing.skydive_concurrent_tps - os.timing.skydive_concurrent_tps,
                            "delta_dt_c": ((s.thermal.dt_hotspot_c - os.thermal.dt_hotspot_c) * 100.0).round() / 100.0,
                            "delta_ir_mv": ((s.circuit.pdn.peak_ir_mv - os.circuit.pdn.peak_ir_mv) * 10.0).round() / 10.0,
                            "delta_bow_um": ((s.warpage.bow_um - os.warpage.bow_um) * 100.0).round() / 100.0,
                        }))
                    }
                    other => Err(format!("Unknown rom_profile_manage action: {other}")),
                }
            }
            "rom_undo_redo" => {
                let act = arguments.get("action").and_then(Value::as_str).unwrap_or("undo").to_lowercase();
                let cur = UndoSnapshot {
                    label: "current".into(),
                    active_profile: st.active_branch.clone(),
                    params: st.active_params.clone(),
                };
                let restored = if act == "redo" { st.undo.redo(cur) } else { st.undo.undo(cur) };
                if let Some(snap) = restored {
                    st.active_branch = snap.active_profile;
                    st.active_params = snap.params;
                    st.dirty = true;
                    st.recompute_active();
                    let s = st.active_sol.clone();
                    let p = st.active_params.clone();
                    let b = st.active_branch.clone();
                    st.emit(HostBridgeEvent::ParamsUpdated {
                        branch: b.clone(),
                        params: p,
                        sol: Box::new(s.clone()),
                        dirty: true,
                    });
                    Ok(json!({ "action": act, "restored_label": snap.label, "branch": b, "summary": s.params.summary_tag() }))
                } else {
                    Err(format!("Nothing to {act}"))
                }
            }
            "rom_stage_branch_diff" => {
                let branch = arguments
                    .get("branch_name")
                    .and_then(Value::as_str)
                    .unwrap_or("cand-codex")
                    .to_string();
                st.push_undo(&format!("Stage {branch}"));
                apply_param_overrides(&mut st.active_params, arguments);
                st.active_branch = branch.clone();
                st.dirty = true;
                st.recompute_active();
                let s = st.active_sol.clone();
                let m = &st.main_sol;
                let diff = json!({
                    "branch": branch,
                    "baseline": st.baseline_branch,
                    "delta_bom_rmb": s.econ.som_all_in_rmb - m.econ.som_all_in_rmb,
                    "delta_5fps_tps": s.timing.skydive_concurrent_tps - m.timing.skydive_concurrent_tps,
                    "delta_decode_tps": ((s.timing.decode_tps - m.timing.decode_tps) * 10.0).round() / 10.0,
                    "delta_dt_c": ((s.thermal.dt_hotspot_c - m.thermal.dt_hotspot_c) * 100.0).round() / 100.0,
                    "delta_ir_mv": ((s.circuit.pdn.peak_ir_mv - m.circuit.pdn.peak_ir_mv) * 10.0).round() / 10.0,
                    "delta_bow_um": ((s.warpage.bow_um - m.warpage.bow_um) * 100.0).round() / 100.0,
                    "pass_count": s.pass_count,
                });
                let ms = st.main_sol.clone();
                st.emit(HostBridgeEvent::ProfilesChanged {
                    active_branch: branch,
                    baseline_branch: st.baseline_branch.clone(),
                    branches: st.branches.clone(),
                    active_sol: Box::new(s),
                    main_sol: Box::new(ms),
                    dirty: true,
                });
                Ok(diff)
            }
            "rom_project_new" => {
                let name = arguments
                    .get("project_name")
                    .and_then(Value::as_str)
                    .map(sanitize_filename)
                    .unwrap_or_else(|| "untitled_study".into());
                let ws = WorkspaceFile::default_new(&name);
                let path = st.projects_dir.join(format!("{name}.romproj"));
                st.apply_workspace(ws, Some(path.clone()));
                st.emit(HostBridgeEvent::WorkspaceLoaded {
                    project_name: st.project_name.clone(),
                    project_path: st.project_path.clone(),
                    active_branch: st.active_branch.clone(),
                    baseline_branch: st.baseline_branch.clone(),
                    branches: st.branches.clone(),
                    custom_models: st.custom_models.clone(),
                    sweep_config: st.sweep_config.clone(),
                    calibration: st.calibration.clone(),
                    active_sol: Box::new(st.active_sol.clone()),
                    main_sol: Box::new(st.main_sol.clone()),
                    pareto: Box::new(st.pareto.clone()),
                    dirty: false,
                });
                Ok(json!({ "created": true, "project_name": name, "path": path.display().to_string() }))
            }
            "rom_project_open" => {
                let raw = arguments.get("path").and_then(Value::as_str).unwrap_or("");
                let p = if Path::new(raw).is_absolute() {
                    PathBuf::from(raw)
                } else {
                    let f = if raw.ends_with(".romproj") { raw.to_string() } else { format!("{raw}.romproj") };
                    st.projects_dir.join(f)
                };
                match load_workspace(&p) {
                    Ok(ws) => {
                        write_last_workspace_path(&st.projects_dir, &p);
                        st.apply_workspace(ws, Some(p.clone()));
                        st.emit(HostBridgeEvent::WorkspaceLoaded {
                            project_name: st.project_name.clone(),
                            project_path: st.project_path.clone(),
                            active_branch: st.active_branch.clone(),
                            baseline_branch: st.baseline_branch.clone(),
                            branches: st.branches.clone(),
                            custom_models: st.custom_models.clone(),
                            sweep_config: st.sweep_config.clone(),
                            calibration: st.calibration.clone(),
                            active_sol: Box::new(st.active_sol.clone()),
                            main_sol: Box::new(st.main_sol.clone()),
                            pareto: Box::new(st.pareto.clone()),
                            dirty: false,
                        });
                        Ok(json!({
                            "opened": true,
                            "project_name": st.project_name,
                            "model": st.active_params.model.name,
                            "active_branch": st.active_branch,
                            "profiles": st.branches.keys().cloned().collect::<Vec<_>>(),
                        }))
                    }
                    Err(e) => Err(e),
                }
            }
            "rom_project_save" => {
                let save_name = arguments
                    .get("name")
                    .and_then(Value::as_str)
                    .filter(|s| !s.trim().is_empty())
                    .map(sanitize_filename)
                    .unwrap_or_else(|| sanitize_filename(&st.project_name));
                st.project_name = save_name.clone();
                let save_path = st.projects_dir.join(format!("{save_name}.romproj"));
                let ws = st.snapshot_workspace(st.layout_prefs.clone());
                match save_workspace(&save_path, &ws) {
                    Ok(p) => {
                        write_last_workspace_path(&st.projects_dir, &p);
                        st.project_path = Some(p.clone());
                        st.dirty = false;
                        st.emit(HostBridgeEvent::WorkspaceSaved {
                            project_name: save_name.clone(),
                            path: p.display().to_string(),
                        });
                        Ok(json!({ "saved": true, "project_name": save_name, "path": p.display().to_string() }))
                    }
                    Err(e) => Err(e),
                }
            }
            "rom_run_scope_sim" => {
                let sess = if let Some(vp) = arguments.get("vcd_path").and_then(Value::as_str).filter(|s| !s.trim().is_empty()) {
                    crate::physics::load_scope_from_waveform_file(std::path::Path::new(vp.trim()), Some(&st.active_sol))?
                } else {
                    let scope_dir = st.signoff_root.join("scope_runs");
                    run_mixed_signal_scope_sim(&st.active_sol, &st.active_branch, &scope_dir)?
                };
                let ch_names: Vec<String> = sess.channels.iter().map(|c| c.id.clone()).collect();
                let res_json = json!({
                    "simulated": true,
                    "engine": sess.engine_label,
                    "vcd_path": sess.vcd_path,
                    "cycles": sess.total_cycles,
                    "clock_mhz": (sess.clock_mhz * 10.0).round() / 10.0,
                    "channels": ch_names,
                    "ecc_flips_corrected": sess.ecc_flips_corrected,
                    "ecc_uncorrectable": sess.ecc_uncorrectable,
                    "peak_ir_mv": (sess.peak_ir_mv * 10.0).round() / 10.0,
                    "peak_power_w": (sess.peak_power_w * 10.0).round() / 10.0,
                });
                st.emit(HostBridgeEvent::ScopeSimCompleted(Box::new(sess)));
                Ok(res_json)
            }
            "rom_commit_branch" => {
                let branch = arguments
                    .get("branch_name")
                    .and_then(Value::as_str)
                    .unwrap_or(&st.active_branch)
                    .to_string();
                let mp = st.active_params.clone();
                st.main_params = mp.clone();
                st.main_sol = st.active_sol.clone();
                st.branches.insert("main".into(), mp);
                st.dirty = true;
                st.emit(HostBridgeEvent::BranchCommitted {
                    branch: branch.clone(),
                });
                Ok(json!({ "committed": true, "main_now": branch }))
            }
            "rom_export_tier2_signoff" => {
                let branch = arguments
                    .get("branch_name")
                    .and_then(Value::as_str)
                    .unwrap_or(&st.active_branch)
                    .to_string();
                let manifest = export_tier2_signoff_pack(&branch, &st.active_sol, &st.signoff_root)
                    .map_err(|e| format!("tier2 export failed: {e}"))?;
                st.last_tier2 = Some(manifest.clone());
                st.emit(HostBridgeEvent::Tier2Exported(Box::new(manifest.clone())));
                Ok(json!({
                    "exported": true,
                    "branch": manifest.branch_name,
                    "output_dir": manifest.output_dir,
                    "artifact_count": manifest.artifacts.len(),
                    "manifest_sha256": manifest.manifest_sha256_path,
                }))
            }
            other => Err(format!("unimplemented tool: {other}")),
        };

        let lat_ms = t0.elapsed().as_millis() as u64;
        let outcome = if res.is_ok() { "ok" } else { "error" };
        append_audit_log(&st.audit_path, &st.session_id, &spec.name, spec.safety_tier, outcome);
        if res.is_ok() {
            st.emit(HostBridgeEvent::ToolAuditNote {
                tool: spec.name.clone(),
                detail: format!("{} ({lat_ms}ms)", spec.safety_tier.label()),
                latency_ms: lat_ms,
            });
        }
        res
    }
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SocketRequestKind {
    ListTools,
    CallTool {
        tool: String,
        arguments: Value,
        approval_id: Option<String>,
    },
}

#[derive(Serialize, Deserialize)]
pub struct SocketRequest {
    pub capability_token: String,
    pub session_id: String,
    pub fence_generation: u64,
    pub kind: SocketRequestKind,
}

#[derive(Serialize, Deserialize)]
pub struct SocketResponse {
    pub ok: bool,
    pub result: Option<Value>,
    pub error: Option<String>,
}

/// Owner-only (`0600`) local Unix domain socket server inside ROM-3D Studio Host.
pub struct ControlSocketServer {
    socket_path: PathBuf,
    stop: Arc<AtomicBool>,
    handle: Option<std::thread::JoinHandle<()>>,
}

impl ControlSocketServer {
    pub fn start(
        creds: BridgeCredentials,
        dispatcher: Arc<HostRomDispatcher>,
    ) -> std::io::Result<Self> {
        if let Some(parent) = creds.socket_path.parent() {
            std::fs::create_dir_all(parent)?;
            let _ = set_owner_only_dir(parent);
        }
        let _ = std::fs::remove_file(&creds.socket_path);
        let listener = UnixListener::bind(&creds.socket_path)?;
        let _ = set_owner_only_file(&creds.socket_path);
        listener.set_nonblocking(true)?;

        let stop = Arc::new(AtomicBool::new(false));
        let stop_bg = Arc::clone(&stop);
        let socket_path = creds.socket_path.clone();

        let handle = std::thread::Builder::new()
            .name("rom-control-sock".into())
            .spawn(move || {
                while !stop_bg.load(Ordering::Relaxed) {
                    match listener.accept() {
                        Ok((stream, _)) => {
                            let _ = stream.set_nonblocking(false);
                            let c = creds.clone();
                            let d = Arc::clone(&dispatcher);
                            let _ = std::thread::Builder::new()
                                .name("rom-sock-client".into())
                                .spawn(move || {
                                    let _ = handle_socket_client(stream, &c, &d);
                                });
                        }
                        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                            std::thread::sleep(Duration::from_millis(8));
                        }
                        Err(_) => break,
                    }
                }
            })?;

        Ok(Self {
            socket_path,
            stop,
            handle: Some(handle),
        })
    }

    pub fn socket_path(&self) -> &Path {
        &self.socket_path
    }
}

impl Drop for ControlSocketServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
        let _ = std::fs::remove_file(&self.socket_path);
    }
}

fn handle_socket_client(
    stream: UnixStream,
    expected: &BridgeCredentials,
    dispatcher: &HostRomDispatcher,
) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut writer = stream;
    let mut line = String::new();
    while reader.read_line(&mut line)? > 0 {
        let resp = match serde_json::from_str::<SocketRequest>(&line) {
            Err(e) => SocketResponse {
                ok: false,
                result: None,
                error: Some(format!("invalid frame: {e}")),
            },
            Ok(req) => {
                if !constant_time_eq(&req.capability_token, &expected.capability_token)
                    || req.session_id != expected.session_id
                    || req.fence_generation != expected.fence_generation
                {
                    SocketResponse {
                        ok: false,
                        result: None,
                        error: Some("unauthorized or stale fence generation".into()),
                    }
                } else {
                    match req.kind {
                        SocketRequestKind::ListTools => SocketResponse {
                            ok: true,
                            result: Some(dispatcher.list_tools_json()),
                            error: None,
                        },
                        SocketRequestKind::CallTool {
                            tool,
                            arguments,
                            approval_id,
                        } => match dispatcher.dispatch_await_approval(&tool, &arguments, approval_id.as_deref()) {
                            Ok(val) => SocketResponse {
                                ok: true,
                                result: Some(val),
                                error: None,
                            },
                            Err(err) => SocketResponse {
                                ok: false,
                                result: None,
                                error: Some(err),
                            },
                        },
                    }
                }
            }
        };
        let enc = serde_json::to_string(&resp).map_err(std::io::Error::other)?;
        writeln!(writer, "{enc}")?;
        writer.flush()?;
        line.clear();
    }
    Ok(())
}

pub fn call_host_socket(
    creds: &BridgeCredentials,
    kind: SocketRequestKind,
) -> Result<SocketResponse, String> {
    let mut stream = UnixStream::connect(&creds.socket_path)
        .map_err(|e| format!("connect control socket failed: {e}"))?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(130)));
    let req = SocketRequest {
        capability_token: creds.capability_token.clone(),
        session_id: creds.session_id.clone(),
        fence_generation: creds.fence_generation,
        kind,
    };
    let line = serde_json::to_string(&req).map_err(|e| e.to_string())?;
    writeln!(stream, "{line}").map_err(|e| e.to_string())?;
    stream.flush().map_err(|e| e.to_string())?;
    let mut reader = BufReader::new(stream);
    let mut reply = String::new();
    reader
        .read_line(&mut reply)
        .map_err(|e| format!("read socket reply failed: {e}"))?;
    serde_json::from_str(&reply).map_err(|e| format!("malformed socket reply: {e}"))
}

pub fn serve_mcp_stdio<R: BufRead, W: Write, F>(
    reader: R,
    mut writer: W,
    mut dispatch: F,
) -> std::io::Result<()>
where
    F: FnMut(SocketRequestKind) -> SocketResponse,
{
    for line in reader.lines() {
        let line = line?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let msg: Value = match serde_json::from_str(trimmed) {
            Ok(v) => v,
            Err(e) => {
                writeln!(
                    writer,
                    "{}",
                    json!({"jsonrpc":"2.0","id":Value::Null,"error":{"code":-32700,"message":format!("parse error: {e}")}})
                )?;
                writer.flush()?;
                continue;
            }
        };
        let Some(req_id) = msg.get("id").cloned() else {
            continue;
        };
        let method = msg.get("method").and_then(Value::as_str).unwrap_or("");
        let params = msg.get("params").cloned().unwrap_or_else(|| json!({}));

        let resp = match method {
            "initialize" => json!({
                "jsonrpc": "2.0",
                "id": req_id,
                "result": {
                    "protocolVersion": MCP_PROTOCOL_VERSION,
                    "capabilities": { "tools": { "listChanged": false } },
                    "serverInfo": { "name": "rom_studio", "version": env!("CARGO_PKG_VERSION") }
                }
            }),
            "ping" => json!({ "jsonrpc": "2.0", "id": req_id, "result": {} }),
            "tools/list" => {
                let res = dispatch(SocketRequestKind::ListTools);
                if res.ok {
                    json!({ "jsonrpc": "2.0", "id": req_id, "result": res.result.unwrap_or_else(|| json!({"tools": []})) })
                } else {
                    json!({ "jsonrpc": "2.0", "id": req_id, "error": { "code": -32001, "message": res.error.unwrap_or_default() } })
                }
            }
            "tools/call" => {
                let tool = params.get("name").and_then(Value::as_str).unwrap_or("").to_string();
                let arguments = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
                let approval_id = params
                    .get("_meta")
                    .and_then(|m| m.get("approval_id"))
                    .and_then(Value::as_str)
                    .map(str::to_owned);
                let res = dispatch(SocketRequestKind::CallTool {
                    tool,
                    arguments,
                    approval_id,
                });
                if res.ok {
                    let text = serde_json::to_string(&res.result.unwrap_or_else(|| json!({})))
                        .unwrap_or_else(|_| "{}".into());
                    json!({
                        "jsonrpc": "2.0",
                        "id": req_id,
                        "result": { "content": [{ "type": "text", "text": text }], "isError": false }
                    })
                } else {
                    json!({
                        "jsonrpc": "2.0",
                        "id": req_id,
                        "result": { "content": [{ "type": "text", "text": res.error.unwrap_or_else(|| "rejected".into()) }], "isError": true }
                    })
                }
            }
            other => json!({
                "jsonrpc": "2.0",
                "id": req_id,
                "error": { "code": -32601, "message": format!("method not found: {other}") }
            }),
        };
        writeln!(writer, "{resp}")?;
        writer.flush()?;
    }
    Ok(())
}

pub fn serve_env_mcp_stdio() -> std::io::Result<()> {
    let sock = std::env::var(ENV_CONTROL_SOCK).map_err(|_| {
        std::io::Error::new(std::io::ErrorKind::InvalidInput, format!("missing {ENV_CONTROL_SOCK}"))
    })?;
    let token = std::env::var(ENV_AGENT_CAPABILITY).map_err(|_| {
        std::io::Error::new(std::io::ErrorKind::InvalidInput, format!("missing {ENV_AGENT_CAPABILITY}"))
    })?;
    let session_id = std::env::var(ENV_SESSION_ID).unwrap_or_else(|_| "default".into());
    let fence_generation = std::env::var(ENV_FENCE_GEN)
        .ok()
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(1);
    let creds = BridgeCredentials {
        socket_path: PathBuf::from(sock),
        capability_token: token,
        session_id,
        fence_generation,
    };
    let stdin = BufReader::new(std::io::stdin());
    let stdout = std::io::stdout();
    serve_mcp_stdio(stdin, stdout.lock(), |kind| match call_host_socket(&creds, kind) {
        Ok(resp) => resp,
        Err(e) => SocketResponse {
            ok: false,
            result: None,
            error: Some(e),
        },
    })
}
