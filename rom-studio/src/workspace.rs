//! Workspace Project Persistence (`.romproj`), Parameter Profile CRUD (`.romparam.json`),
//! Custom Model Importer (`config.json`), Cold-Restart Reload & Undo/Redo Stack for ROM-3D Studio v3.

use crate::physics::{
    DesignParams, ModelArchitectureSpec, SweepConfig, Tier1Calibration,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub const WORKSPACE_SCHEMA_VERSION: u32 = 3;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum UiLang {
    #[default]
    En,
    Zh,
}

impl UiLang {
    pub fn toggle(self) -> Self {
        match self {
            Self::En => Self::Zh,
            Self::Zh => Self::En,
        }
    }
    pub fn is_zh(self) -> bool {
        matches!(self, Self::Zh)
    }
    pub fn pill_text(self) -> &'static str {
        match self {
            Self::En => "中",
            Self::Zh => "EN",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum UiTheme {
    #[default]
    Dark,
    Light,
}

impl UiTheme {
    pub fn toggle(self) -> Self {
        match self {
            Self::Dark => Self::Light,
            Self::Light => Self::Dark,
        }
    }
    pub fn is_light(self) -> bool {
        matches!(self, Self::Light)
    }
    pub fn light_f(self) -> f64 {
        if self.is_light() { 1.0 } else { 0.0 }
    }
    pub fn pill_text(self) -> &'static str {
        match self {
            Self::Dark => "☀",
            Self::Light => "☾",
        }
    }
}

fn default_true() -> bool {
    true
}
fn default_split_2up() -> f64 {
    0.56
}
fn default_layout_mode() -> String {
    "Focus1Up".into()
}
fn default_doc_tab() -> String {
    "PhysicalTwin".into()
}
fn default_secondary_doc_tab() -> String {
    "ParetoDse".into()
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LayoutPrefs {
    pub inspector_w: f64,
    pub codex_right_w: f64,
    pub codex_bottom_h: f64,
    pub drawer_h: f64,
    pub explore_split_x: f64,
    pub explore_split_y: f64,
    pub verify_split_x: f64,
    pub verify_split_y: f64,
    pub dock_bottom: bool,
    #[serde(default)]
    pub lang: UiLang,
    #[serde(default)]
    pub theme: UiTheme,
    // V5.0 Canvas-First Ribbon + Tabbed MDI + Collapsible Tool Rails persistence
    #[serde(default)]
    pub ribbon_collapsed: bool,
    #[serde(default = "default_true")]
    pub proof_strip_visible: bool,
    #[serde(default = "default_layout_mode")]
    pub viewport_layout: String,
    #[serde(default = "default_doc_tab")]
    pub active_doc_tab: String,
    #[serde(default = "default_secondary_doc_tab")]
    pub secondary_doc_tab: String,
    #[serde(default)]
    pub split_2up_vertical: bool,
    #[serde(default = "default_split_2up")]
    pub split_2up_ratio: f64,
    #[serde(default)]
    pub left_rail_open: bool,
    #[serde(default)]
    pub right_rail_open: bool,
    #[serde(default)]
    pub bottom_dock_open: bool,
}

impl Default for LayoutPrefs {
    fn default() -> Self {
        Self {
            inspector_w: 274.0,
            codex_right_w: 360.0,
            codex_bottom_h: 214.0,
            drawer_h: 218.0,
            explore_split_x: 0.45,
            explore_split_y: 0.57,
            verify_split_x: 0.50,
            verify_split_y: 0.50,
            dock_bottom: false,
            lang: UiLang::En,
            theme: UiTheme::Dark,
            ribbon_collapsed: false,
            proof_strip_visible: true,
            viewport_layout: default_layout_mode(),
            active_doc_tab: default_doc_tab(),
            secondary_doc_tab: default_secondary_doc_tab(),
            split_2up_vertical: false,
            split_2up_ratio: default_split_2up(),
            left_rail_open: false,
            right_rail_open: false,
            bottom_dock_open: false,
        }
    }
}

/// Complete versioned `.romproj` workspace file on disk.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorkspaceFile {
    pub schema_version: u32,
    pub project_name: String,
    pub active_model: ModelArchitectureSpec,
    #[serde(default)]
    pub custom_models: Vec<ModelArchitectureSpec>,
    pub active_profile: String,
    pub baseline_profile: String,
    pub profiles: BTreeMap<String, DesignParams>,
    #[serde(default)]
    pub sweep_config: SweepConfig,
    #[serde(default)]
    pub calibration: Tier1Calibration,
    #[serde(default)]
    pub layout_prefs: LayoutPrefs,
    pub saved_at_unix_s: u64,
}

impl WorkspaceFile {
    pub fn default_new(project_name: &str) -> Self {
        let mut profiles = BTreeMap::new();
        profiles.insert("main".into(), DesignParams::baseline_v1_6h());
        profiles.insert("cand-01".into(), DesignParams::candidate_v2_4h());
        Self {
            schema_version: WORKSPACE_SCHEMA_VERSION,
            project_name: project_name.to_string(),
            active_model: ModelArchitectureSpec::qwen4_35b_a3b(),
            custom_models: Vec::new(),
            active_profile: "cand-01".into(),
            baseline_profile: "main".into(),
            profiles,
            sweep_config: SweepConfig::default(),
            calibration: Tier1Calibration::default(),
            layout_prefs: LayoutPrefs::default(),
            saved_at_unix_s: now_unix_s(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProfileFile {
    pub schema_version: u32,
    pub profile_name: String,
    pub params: DesignParams,
    pub saved_at_unix_s: u64,
}

pub fn now_unix_s() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn sanitize_filename(name: &str) -> String {
    let s: String = name
        .trim()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if s.is_empty() {
        "untitled".into()
    } else {
        s
    }
}

/// Atomic save of `.romproj` workspace file (writes temp file then renames).
pub fn save_workspace(path: &Path, ws: &WorkspaceFile) -> Result<PathBuf, String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Failed creating workspace dir {}: {e}", parent.display()))?;
    }
    let mut copy = ws.clone();
    copy.schema_version = WORKSPACE_SCHEMA_VERSION;
    copy.saved_at_unix_s = now_unix_s();
    let json = serde_json::to_string_pretty(&copy)
        .map_err(|e| format!("Failed serializing workspace: {e}"))?;
    let tmp = path.with_extension("romproj.tmp");
    std::fs::write(&tmp, json.as_bytes())
        .map_err(|e| format!("Failed writing temp workspace {}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, path)
        .map_err(|e| format!("Failed committing workspace {}: {e}", path.display()))?;
    Ok(path.to_path_buf())
}

pub fn load_workspace(path: &Path) -> Result<WorkspaceFile, String> {
    let raw = std::fs::read_to_string(path)
        .map_err(|e| format!("Failed reading workspace {}: {e}", path.display()))?;
    let mut ws: WorkspaceFile = serde_json::from_str(&raw)
        .map_err(|e| format!("Invalid .romproj JSON in {}: {e}", path.display()))?;
    if ws.profiles.is_empty() {
        ws.profiles.insert("main".into(), DesignParams::baseline_v1_6h());
        ws.profiles.insert("cand-01".into(), DesignParams::candidate_v2_4h());
    }
    if !ws.profiles.contains_key(&ws.active_profile) {
        if let Some(first) = ws.profiles.keys().next().cloned() {
            ws.active_profile = first;
        }
    }
    if !ws.profiles.contains_key(&ws.baseline_profile) {
        ws.baseline_profile = ws
            .profiles
            .keys()
            .next()
            .cloned()
            .unwrap_or_else(|| "main".into());
    }
    Ok(ws)
}

pub fn save_profile_file(path: &Path, name: &str, params: &DesignParams) -> Result<PathBuf, String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Failed creating profile dir: {e}"))?;
    }
    let pf = ProfileFile {
        schema_version: WORKSPACE_SCHEMA_VERSION,
        profile_name: name.to_string(),
        params: params.clone(),
        saved_at_unix_s: now_unix_s(),
    };
    let json = serde_json::to_string_pretty(&pf)
        .map_err(|e| format!("Failed serializing profile: {e}"))?;
    std::fs::write(path, json.as_bytes())
        .map_err(|e| format!("Failed writing profile {}: {e}", path.display()))?;
    Ok(path.to_path_buf())
}

pub fn load_profile_file(path: &Path) -> Result<ProfileFile, String> {
    let raw = std::fs::read_to_string(path)
        .map_err(|e| format!("Failed reading profile {}: {e}", path.display()))?;
    if let Ok(pf) = serde_json::from_str::<ProfileFile>(&raw) {
        return Ok(pf);
    }
    let params: DesignParams = serde_json::from_str(&raw)
        .map_err(|e| format!("Invalid .romparam.json in {}: {e}", path.display()))?;
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("imported")
        .to_string();
    Ok(ProfileFile {
        schema_version: WORKSPACE_SCHEMA_VERSION,
        profile_name: stem,
        params,
        saved_at_unix_s: now_unix_s(),
    })
}

pub fn list_workspace_files(projects_dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(rd) = std::fs::read_dir(projects_dir) {
        for ent in rd.flatten() {
            let p = ent.path();
            if p.extension().and_then(|e| e.to_str()) == Some("romproj") {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}

pub fn list_model_files(projects_dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let models_dir = projects_dir.join("models");
    if let Ok(rd) = std::fs::read_dir(&models_dir) {
        for ent in rd.flatten() {
            let p = ent.path();
            if p.extension().and_then(|e| e.to_str()) == Some("json") {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}

pub fn list_config_files(projects_dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let cfg_dir = projects_dir.join("configs");
    if let Ok(rd) = std::fs::read_dir(&cfg_dir) {
        for ent in rd.flatten() {
            let p = ent.path();
            if p.extension().and_then(|e| e.to_str()) == Some("json") {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}

/// Save complete project parameters (`DesignParams`) as a pretty JSON config file.
pub fn save_config_json(path: &Path, params: &DesignParams) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Failed creating {}: {e}", parent.display()))?;
    }
    let body = serde_json::to_string_pretty(params)
        .map_err(|e| format!("Failed serializing config JSON: {e}"))?;
    std::fs::write(path, body)
        .map_err(|e| format!("Failed writing config {}: {e}", path.display()))
}

/// Load a project parameter JSON file into `DesignParams`.
/// Accepts:
/// 1. Full `DesignParams` JSON (exact round-trip of `save_config_json`)
/// 2. `.romparam.json` (`ProfileFile` wrapper)
/// 3. Partial flat OR nested JSON overrides (e.g. `logic_node`, `beol`, `stack`, `memory`, `cost`, `constraints`, `model_id`).
pub fn load_config_json(
    path: &Path,
    fallback_base: &DesignParams,
    projects_dir: Option<&Path>,
) -> Result<DesignParams, String> {
    let raw = std::fs::read_to_string(path)
        .map_err(|e| format!("Failed reading config {}: {e}", path.display()))?;
    if let Ok(full) = serde_json::from_str::<DesignParams>(&raw) {
        return Ok(full);
    }
    if let Ok(pf) = serde_json::from_str::<ProfileFile>(&raw) {
        return Ok(pf.params);
    }
    let val: serde_json::Value = serde_json::from_str(&raw)
        .map_err(|e| format!("Invalid JSON in {}: {e}", path.display()))?;
    if !val.is_object() {
        return Err(format!("Config JSON root must be an object in {}", path.display()));
    }
    let mut p = fallback_base.clone();
    // Optional model switch via model_id, model_config_path, or inline model object (fail loudly on bad refs!)
    if let Some(mid) = val.get("model_id").and_then(|v| v.as_str()) {
        p.model = ModelArchitectureSpec::by_id(mid)
            .ok_or_else(|| format!("Unknown model_id `{mid}` in {}", path.display()))?;
    }
    if let Some(mpath) = val.get("model_config_path").and_then(|v| v.as_str()) {
        let cand = if Path::new(mpath).is_absolute() {
            PathBuf::from(mpath)
        } else if let Some(pd) = projects_dir {
            let p1 = pd.join("models").join(mpath);
            if p1.exists() { p1 } else { pd.join(mpath) }
        } else {
            PathBuf::from(mpath)
        };
        p.model = ModelArchitectureSpec::from_file(&cand)
            .map_err(|e| format!("Failed loading model_config_path `{mpath}`: {e}"))?;
    }
    if let Some(mobj) = val.get("model").filter(|v| v.is_object()) {
        let s = serde_json::to_string(mobj)
            .map_err(|e| format!("Invalid inline model object: {e}"))?;
        p.model = ModelArchitectureSpec::from_json_str(&s, None)
            .map_err(|e| format!("Failed parsing inline `model` spec: {e}"))?;
    }
    // Flat key overrides (covers logic_node, beol, stack, quadrants, memory, cost, pvt, volume, etc.)
    crate::codex_bridge::apply_param_overrides(&mut p, &val);
    // Optional nested `memory`, `cost`, `constraints` objects
    if let Some(mem_v) = val.get("memory").filter(|v| v.is_object()) {
        crate::codex_bridge::apply_param_overrides(&mut p, mem_v);
    }
    if let Some(cost_v) = val.get("cost").filter(|v| v.is_object()) {
        crate::codex_bridge::apply_param_overrides(&mut p, cost_v);
        if let Some(v) = cost_v.get("logic_wafer_usd_override").and_then(|v| v.as_f64()) {
            p.cost.logic_wafer_usd_override = Some(v.clamp(500.0, 50_000.0));
        }
        if let Some(v) = cost_v.get("rom_wafer_usd_override").and_then(|v| v.as_f64()) {
            p.cost.rom_wafer_usd_override = Some(v.clamp(500.0, 50_000.0));
        }
        if let Some(v) = cost_v.get("bond_step_usd_override").and_then(|v| v.as_f64()) {
            p.cost.bond_step_usd_override = Some(v.clamp(0.5, 50.0));
        }
    }
    let lim_src = val.get("constraints").filter(|v| v.is_object()).unwrap_or(&val);
    if let Some(v) = lim_src.get("max_bom_rmb").and_then(|v| v.as_f64()) { p.constraints.max_bom_rmb = v.clamp(1000.0, 50_000.0); }
    if let Some(v) = lim_src.get("min_skydive_tps").and_then(|v| v.as_f64()) { p.constraints.min_skydive_tps = v.clamp(50.0, 5000.0); }
    if let Some(v) = lim_src.get("max_ttft_ms").and_then(|v| v.as_f64()) { p.constraints.max_ttft_ms = v.clamp(50.0, 5000.0); }
    if let Some(v) = lim_src.get("min_ecc_yield_pct").and_then(|v| v.as_f64()) { p.constraints.min_ecc_yield_pct = v.clamp(90.0, 99.99); }
    if let Some(v) = lim_src.get("max_dt_c").and_then(|v| v.as_f64()) { p.constraints.max_dt_c = v.clamp(2.0, 30.0); }
    if let Some(v) = lim_src.get("max_ir_mv").and_then(|v| v.as_f64()) { p.constraints.max_ir_mv = v.clamp(10.0, 80.0); }
    if let Some(v) = lim_src.get("max_bow_um").and_then(|v| v.as_f64()) { p.constraints.max_bow_um = v.clamp(1.0, 50.0); }
    Ok(p)
}

pub fn write_last_workspace_path(projects_dir: &Path, ws_path: &Path) {
    let _ = std::fs::create_dir_all(projects_dir);
    let _ = std::fs::write(
        projects_dir.join(".last_workspace"),
        ws_path.display().to_string(),
    );
}

pub fn read_last_workspace_path(projects_dir: &Path) -> Option<PathBuf> {
    let raw = std::fs::read_to_string(projects_dir.join(".last_workspace")).ok()?;
    let p = PathBuf::from(raw.trim());
    if p.exists() {
        Some(p)
    } else {
        None
    }
}

/// Ensure `projects/` and sample HuggingFace `config.json` custom model exist for out-of-the-box demos.
pub fn ensure_default_project_assets(projects_dir: &Path) {
    let models_dir = projects_dir.join("models");
    let _ = std::fs::create_dir_all(&models_dir);
    let hf_sample = models_dir.join("mistral_small_24b_hf_config.json");
    if !hf_sample.exists() {
        let sample = r#"{
  "model_type": "mistral",
  "_name_or_path": "Mistral-Small-24B",
  "num_hidden_layers": 40,
  "hidden_size": 5120,
  "intermediate_size": 32768,
  "num_attention_heads": 32,
  "num_key_value_heads": 8,
  "head_dim": 128,
  "vocab_size": 131072
}
"#;
        let _ = std::fs::write(&hf_sample, sample);
    }
    let mixtral_sample = models_dir.join("mixtral_8x7b_moe_hf_config.json");
    if !mixtral_sample.exists() {
        let sample = r#"{
  "model_type": "mixtral",
  "_name_or_path": "Mixtral-8x7B-MoE",
  "num_hidden_layers": 32,
  "hidden_size": 4096,
  "intermediate_size": 14336,
  "num_attention_heads": 32,
  "num_key_value_heads": 8,
  "num_local_experts": 8,
  "num_experts_per_tok": 2,
  "vocab_size": 32768
}
"#;
        let _ = std::fs::write(&mixtral_sample, sample);
    }
    let qwen38_sample = models_dir.join("qwen3_8_27b_hf_config.json");
    if !qwen38_sample.exists() {
        let sample = r#"{
  "model_type": "qwen3_8_hybrid",
  "_name_or_path": "Qwen3.8-27B",
  "text_config": {
    "num_hidden_layers": 64,
    "hidden_size": 5120,
    "intermediate_size": 22528,
    "num_attention_heads": 24,
    "num_key_value_heads": 4,
    "head_dim": 256,
    "vocab_size": 248320,
    "full_attention_interval": 4
  }
}
"#;
        let _ = std::fs::write(&qwen38_sample, sample);
    }
    let cfg_dir = projects_dir.join("configs");
    let _ = std::fs::create_dir_all(&cfg_dir);
    let cfg_default = cfg_dir.join("default_14nm_4h_qwen4.json");
    if !cfg_default.exists() {
        let _ = save_config_json(&cfg_default, &DesignParams::candidate_v2_4h());
    }
    let cfg_qwen38 = cfg_dir.join("qwen38_27b_7nm_20nm_hybrid.json");
    if !cfg_qwen38.exists() {
        let mut p = DesignParams::candidate_v2_4h();
        if let Ok(spec) = ModelArchitectureSpec::from_file(&qwen38_sample) {
            p.model = spec;
        }
        p.logic_node = crate::physics::LogicNode::N7;
        p.beol = crate::physics::BeolProfile::B20D;
        p.stack = crate::physics::StackHeight::H6;
        p.stack_layers_override = None;
        p.clock_mhz = 1000.0;
        p.memory.sram_mb = 256;
        p.memory.sdram_gb = 32;
        p.memory.sdram_bw_gbs = 128.0;
        p.memory.rom_weight_pct = 80.0;
        p.memory.sdram_weight_pct = 20.0;
        p.memory.ssd_weight_pct = 0.0;
        let _ = save_config_json(&cfg_qwen38, &p);
    }
    let cfg_edge_ssd = cfg_dir.join("edge_28nm_ssd_lowcost.json");
    if !cfg_edge_ssd.exists() {
        let mut p = DesignParams::candidate_v2_4h();
        p.logic_node = crate::physics::LogicNode::N28;
        p.beol = crate::physics::BeolProfile::B28E;
        p.stack = crate::physics::StackHeight::H4;
        p.stack_layers_override = None;
        p.base_area_mm2 = 520;
        p.memory.sram_mb = 64;
        p.memory.sdram_gb = 16;
        p.memory.sdram_bw_gbs = 64.0;
        p.memory.ssd_gb = 256;
        p.memory.ssd_bw_gbs = 7.0;
        p.memory.rom_weight_pct = 70.0;
        p.memory.sdram_weight_pct = 20.0;
        p.memory.ssd_weight_pct = 10.0;
        p.cost.board_bom_usd = 125.0;
        let _ = save_config_json(&cfg_edge_ssd, &p);
    }
    let default_proj = projects_dir.join("qwen4_skydive_v3.romproj");
    if !default_proj.exists() {
        let ws = WorkspaceFile::default_new("qwen4_skydive_v3");
        let _ = save_workspace(&default_proj, &ws);
    }
}

/// Complete reversible snapshot for Undo/Redo (`⌘Z` / `⇧⌘Z`) across manual & Codex mutations.
#[derive(Clone, Debug, PartialEq)]
pub struct UndoSnapshot {
    pub label: String,
    pub active_profile: String,
    pub params: DesignParams,
}

#[derive(Clone, Debug, Default)]
pub struct UndoHistory {
    undo_stack: Vec<UndoSnapshot>,
    redo_stack: Vec<UndoSnapshot>,
    max_depth: usize,
}

impl UndoHistory {
    pub fn new(max_depth: usize) -> Self {
        Self {
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            max_depth: max_depth.max(8),
        }
    }

    pub fn push(&mut self, prev: UndoSnapshot) {
        self.undo_stack.push(prev);
        if self.undo_stack.len() > self.max_depth {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
    }

    pub fn undo(&mut self, current: UndoSnapshot) -> Option<UndoSnapshot> {
        let prev = self.undo_stack.pop()?;
        self.redo_stack.push(current);
        Some(prev)
    }

    pub fn redo(&mut self, current: UndoSnapshot) -> Option<UndoSnapshot> {
        let next = self.redo_stack.pop()?;
        self.undo_stack.push(current);
        Some(next)
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    pub fn undo_len(&self) -> usize {
        self.undo_stack.len()
    }

    pub fn redo_len(&self) -> usize {
        self.redo_stack.len()
    }

    pub fn clear(&mut self) {
        self.undo_stack.clear();
        self.redo_stack.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::physics::{BeolProfile, PvtCorner, StackHeight};

    #[test]
    fn test_workspace_save_load_cold_restart_and_undo_redo() {
        let tmp = std::env::temp_dir().join("rom_studio_ws_v3_test");
        let _ = std::fs::remove_dir_all(&tmp);
        ensure_default_project_assets(&tmp);

        // 1. Load custom HF config from disk
        let hf_path = tmp.join("models/mistral_small_24b_hf_config.json");
        let custom_model = ModelArchitectureSpec::from_file(&hf_path).expect("custom HF load failed");
        assert_eq!(custom_model.name, "Mistral-Small-24B");
        assert_eq!(custom_model.num_layers, 40);

        // 2. Save As a custom workspace with modified model, profiles, constraints, and layout
        let mut ws = WorkspaceFile::default_new("study_alpha");
        let mut p2 = DesignParams::candidate_v2_4h();
        p2.model = custom_model.clone();
        p2.base_area_mm2 = 425;
        p2.volume_override = Some(25_000);
        p2.beol = BeolProfile::B14Custom;
        p2.corner = PvtCorner::Ss85;
        p2.constraints.max_bom_rmb = 6200.0;
        ws.active_model = custom_model.clone();
        ws.custom_models.push(custom_model.clone());
        ws.active_profile = "alpha-425".into();
        ws.profiles.insert("alpha-425".into(), p2.clone());
        ws.layout_prefs.inspector_w = 310.0;
        ws.layout_prefs.explore_split_x = 0.52;
        ws.layout_prefs.lang = UiLang::Zh;
        ws.layout_prefs.theme = UiTheme::Light;

        let save_path = tmp.join("study_alpha.romproj");
        save_workspace(&save_path, &ws).expect("save_workspace failed");
        write_last_workspace_path(&tmp, &save_path);

        // 3. Cold-restart reload from disk
        let last = read_last_workspace_path(&tmp).expect("missing .last_workspace");
        assert_eq!(last, save_path);
        let reloaded = load_workspace(&last).expect("load_workspace failed");
        assert_eq!(reloaded.project_name, "study_alpha");
        assert_eq!(reloaded.active_profile, "alpha-425");
        assert_eq!(reloaded.active_model.name, "Mistral-Small-24B");
        let rp = reloaded.profiles.get("alpha-425").unwrap();
        assert_eq!(rp.base_area_mm2, 425);
        assert_eq!(rp.volume_override, Some(25_000));
        assert_eq!(rp.constraints.max_bom_rmb, 6200.0);
        assert!((reloaded.layout_prefs.inspector_w - 310.0).abs() < 1e-6);
        assert_eq!(reloaded.layout_prefs.lang, UiLang::Zh);
        assert_eq!(reloaded.layout_prefs.theme, UiTheme::Light);

        // 4. Profile .romparam.json save/load
        let prof_path = tmp.join("alpha.romparam.json");
        save_profile_file(&prof_path, "alpha-425", &p2).expect("save_profile failed");
        let lp = load_profile_file(&prof_path).expect("load_profile failed");
        assert_eq!(lp.profile_name, "alpha-425");
        assert_eq!(lp.params.base_area_mm2, 425);

        // 5. Undo/Redo stack
        let mut hist = UndoHistory::new(32);
        let s0 = UndoSnapshot {
            label: "initial".into(),
            active_profile: "cand-01".into(),
            params: DesignParams::candidate_v2_4h(),
        };
        let mut p1 = s0.params.clone();
        p1.stack = StackHeight::H3;
        let s1 = UndoSnapshot {
            label: "stack 3H".into(),
            active_profile: "cand-01".into(),
            params: p1,
        };
        hist.push(s0.clone());
        let undone = hist.undo(s1.clone()).expect("undo failed");
        assert_eq!(undone.params.stack, StackHeight::H4);
        assert!(hist.can_redo());
        let redone = hist.redo(undone).expect("redo failed");
        assert_eq!(redone.params.stack, StackHeight::H3);

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_project_config_json_load_edit_save_roundtrip() {
        let tmp = std::env::temp_dir().join("rom_studio_cfg_json_v4_test");
        let _ = std::fs::remove_dir_all(&tmp);
        ensure_default_project_assets(&tmp);

        let cfgs = list_config_files(&tmp);
        assert!(cfgs.len() >= 3, "expected 3 seeded config JSON templates, got {}", cfgs.len());

        // 1. Load seeded Qwen3.8-27B 7nm+20nm hybrid config
        let hybrid_path = tmp.join("configs/qwen38_27b_7nm_20nm_hybrid.json");
        let p_hyb = load_config_json(&hybrid_path, &DesignParams::candidate_v2_4h(), Some(&tmp))
            .expect("hybrid config JSON load failed");
        assert_eq!(p_hyb.logic_node, crate::physics::LogicNode::N7);
        assert_eq!(p_hyb.beol, BeolProfile::B20D);
        assert_eq!(p_hyb.effective_stack_layers(), 6);
        assert_eq!(p_hyb.memory.sram_mb, 256);
        assert_eq!(p_hyb.memory.sdram_gb, 32);
        assert!((p_hyb.memory.rom_weight_pct - 80.0).abs() < 1e-6);

        // 2. Partial hand-written JSON override (only a subset of fields!)
        let partial_path = tmp.join("configs/custom_partial.json");
        std::fs::write(
            &partial_path,
            r#"{
              "logic_node": "20nm",
              "beol": "7A",
              "stack": "8H",
              "rom_quadrants": 2,
              "memory": { "sram_mb": 512, "sdram_gb": 64, "ssd_gb": 512, "rom_weight_pct": 75, "sdram_weight_pct": 15, "ssd_weight_pct": 10 },
              "cost": { "fx_rmb_per_usd": 7.25, "sdram_usd_per_gb": 9.5 },
              "constraints": { "max_bom_rmb": 8500 }
            }"#,
        )
        .unwrap();
        let p_part = load_config_json(&partial_path, &DesignParams::candidate_v2_4h(), Some(&tmp))
            .expect("partial config JSON load failed");
        assert_eq!(p_part.logic_node, crate::physics::LogicNode::N20);
        assert_eq!(p_part.beol, BeolProfile::B7A);
        assert_eq!(p_part.effective_stack_layers(), 8);
        assert_eq!(p_part.effective_rom_quadrants(), 2);
        assert_eq!(p_part.memory.sram_mb, 512);
        assert_eq!(p_part.memory.ssd_gb, 512);
        assert!((p_part.cost.fx_rmb_per_usd - 7.25).abs() < 1e-6);
        assert!((p_part.constraints.max_bom_rmb - 8500.0).abs() < 1e-6);

        // 3. Round-trip save & reload
        let out_path = tmp.join("configs/saved_roundtrip.json");
        save_config_json(&out_path, &p_part).expect("save_config_json failed");
        let p_rt = load_config_json(&out_path, &DesignParams::candidate_v2_4h(), Some(&tmp))
            .expect("roundtrip load failed");
        assert_eq!(p_rt, p_part);

        // 4. Invalid model_id / missing model_config_path must fail loudly (not silently ignore!)
        let bad_path = tmp.join("configs/bad_model.json");
        std::fs::write(&bad_path, r#"{"model_id": "nonexistent_model_999b"}"#).unwrap();
        assert!(
            load_config_json(&bad_path, &DesignParams::candidate_v2_4h(), Some(&tmp)).is_err(),
            "unknown model_id must return Err"
        );

        let _ = std::fs::remove_dir_all(&tmp);
    }
}
