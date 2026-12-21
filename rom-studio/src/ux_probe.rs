//! Live UX geometry snapshot for deterministic offscreen walkthrough recording via `makepad-remote`.

use makepad_widgets::Rect;
use rom_studio::workspace::LayoutPrefs;
use serde::Serialize;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

#[derive(Clone, Debug, Serialize)]
pub struct ControlSnapshot {
    pub rect: [f64; 4],
    pub visible: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct StudioUxSnapshot {
    pub project_name: String,
    pub model_id: String,
    pub dirty: bool,
    pub perspective: String,
    pub view_mode: String,
    pub overlay: String,
    pub branch: String,
    pub corner: String,
    pub die_z: usize,
    pub zoom: f64,
    pub pan_2d: [f64; 2],
    pub cad_tool: String,
    pub maximized_pane: Option<String>,
    pub layout: LayoutPrefs,
    pub can_undo: bool,
    pub can_redo: bool,
    pub pass_count: usize,
    pub bom_rmb: f64,
    pub tps_5fps: f64,
    pub pdn_peak_mv: f64,
    pub delta_t_c: f64,
    pub tier1_calibrated: bool,
    pub tier2_exported: bool,
    pub scope_open: bool,
    pub scope_channels: usize,
    pub scope_vcd_path: String,
    pub scope_ecc_fixed: usize,
    pub scope_cursor_a_ns: f64,
    pub scope_cursor_b_ns: f64,
    pub codex_connected: bool,
    pub codex_busy: bool,
    pub cmdk_open: bool,
    pub onboarding_open: bool,
    pub workspace_modal_open: bool,
    pub help_modal_open: bool,
    pub artifact_viewer_open: bool,
    pub approval_open: bool,
    pub dock_mode: String,
    // V5.0 Canvas-First Ribbon + Tabbed MDI telemetry
    pub ribbon_tab: String,
    pub ribbon_collapsed: bool,
    pub doc_tab: String,
    pub secondary_doc_tab: String,
    pub viewport_layout: String,
    pub inspector_open: bool,
    pub agent_open: bool,
    pub drawer_open: bool,
    pub controls: BTreeMap<String, ControlSnapshot>,
}

pub fn rect_arr(r: Rect) -> [f64; 4] {
    [r.pos.x, r.pos.y, r.size.x, r.size.y]
}

pub fn write_snapshot(path: &Path, snap: &StudioUxSnapshot) {
    if let Ok(json) = serde_json::to_string_pretty(snap) {
        let tmp = path.with_extension("json.tmp");
        if fs::write(&tmp, json).is_ok() {
            let _ = fs::rename(tmp, path);
        }
    }
}
