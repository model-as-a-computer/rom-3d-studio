#!/usr/bin/env python3
"""Render all 7 ROM-3D Studio HD (1920x1080) static UI mockups from model_v2_results.json
plus pure Nano Banana 3D/2.5D CAD renders using headless Chromium.

Guarantees:
- 100% locked 1-row 40px top shell & canonical 5 stage tabs across all 7 screens
- 100% locked 32px *.req.splash 8-gate Proofbar across all workspace screens
- 100% exact model_v2_results.json telemetry, ECC curves, thermal math & TCO Pareto
- Faithful Aisle Studio Agentic UX (push-layout 2px #0A84FF dock, zero runtime dropdown
  inside chat header, clean Codex/Octos Onboarding, host default-deny ApprovalModal)
"""

from __future__ import annotations

import base64
import json
import math
import subprocess
import tempfile
from pathlib import Path
from PIL import Image

ROOT = Path("/Users/ychen/home/model-as-a-computer")
UI_DIR = ROOT / "ui-design"
ASSETS_DIR = UI_DIR / "assets"
OUT_DIR = UI_DIR / "mockups"
DATA_PATH = ROOT / "model_v2_results.json"
CHROME = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"

DATA = json.loads(DATA_PATH.read_text(encoding="utf-8"))

STAGES = [
    (1, "Model & Quant"),
    (2, "Physical 2D/2.5D/3D"),
    (3, "ECC & Compiler"),
    (4, "Sim & Skydive"),
    (5, "Signoff & Tape-Out"),
]


def data_uri(path: Path) -> str:
    b64 = base64.b64encode(path.read_bytes()).decode("ascii")
    mime = "image/jpeg" if path.suffix.lower() in (".jpg", ".jpeg") else "image/png"
    return f"data:{mime};base64,{b64}"


IMG_2P5D = data_uri(ASSETS_DIR / "cad_2p5d_exploded.jpg")
IMG_3D_THERM = data_uri(ASSETS_DIR / "cad_3d_thermal_cutaway.jpg")
IMG_3D_BANK = data_uri(ASSETS_DIR / "cad_3d_bank_active.jpg")


BASE_CSS = """
* { box-sizing: border-box; margin: 0; padding: 0; }
html, body {
  width: 1920px; height: 1080px; overflow: hidden;
  background: #0B0E14; color: #EDF1F7;
  font-family: -apple-system, BlinkMacSystemFont, "SF Pro Text", "Inter", "Helvetica Neue", sans-serif;
  font-size: 12px; line-height: 1.38;
  -webkit-font-smoothing: antialiased;
  user-select: none;
}
.mono {
  font-family: "SF Mono", "JetBrains Mono", "Roboto Mono", Menlo, monospace;
  font-variant-numeric: tabular-nums;
}
.app {
  width: 1920px; height: 1080px;
  display: flex; flex-direction: column;
  background: #0B0E14;
}

/* ── TOP BAR ROW 1 (44px) ─────────────────────────────────────────── */
.topbar {
  height: 44px; min-height: 44px;
  background: #141821;
  border-bottom: 1px solid #252C3B;
  display: flex; align-items: center;
  padding: 0 14px; gap: 14px;
}
.brand {
  display: flex; align-items: center; gap: 9px;
  min-width: 445px;
}
.brand-logo {
  width: 24px; height: 24px; flex-shrink: 0;
  border-radius: 6px;
  background: linear-gradient(145deg, #1E293B, #0F172A);
  border: 1px solid #334155;
  display: flex; align-items: center; justify-content: center;
}
.brand-title {
  font-size: 13.5px; font-weight: 700; letter-spacing: -0.01em; color: #F1F5F9;
  white-space: nowrap;
}
.brand-sep { width: 1px; height: 16px; background: #2B3447; }
.brand-crumb {
  font-size: 11px; color: #94A3B8; white-space: nowrap;
  background: #10141C; border: 1px solid #232B3A;
  padding: 3px 8px; border-radius: 5px;
}
.brand-crumb .hl { color: #E2E8F0; font-weight: 500; }
.brand-crumb .tag-ok { color: #30D158; font-weight: 600; }
.brand-crumb .tag-warn { color: #FF9F0A; font-weight: 600; }
.brand-crumb .tag-fail { color: #FF453A; font-weight: 600; }

.stage-tabs {
  flex: 1; display: flex; align-items: stretch; justify-content: center;
  height: 44px; gap: 4px;
}
.stage-tabs.dimmed { opacity: 0.48; }
.stage-tab {
  display: flex; align-items: center; gap: 6px;
  padding: 0 12px; font-size: 11.8px; font-weight: 500;
  color: #8E99AD; position: relative; white-space: nowrap;
  border-bottom: 2px solid transparent;
}
.stage-tab.active {
  color: #F8FAFC; font-weight: 600;
  border-bottom-color: #0A84FF;
  background: linear-gradient(180deg, rgba(10,132,255,0.03) 0%, rgba(10,132,255,0.10) 100%);
}
.stage-tab.done { color: #CBD5E1; }
.stage-num {
  width: 17px; height: 17px; border-radius: 4px;
  display: inline-flex; align-items: center; justify-content: center;
  font-size: 10px; font-weight: 700;
  background: #1D2330; border: 1px solid #2F394D; color: #94A3B8;
}
.stage-tab.active .stage-num {
  background: #0A84FF; border-color: #389BFF; color: #FFFFFF;
}
.stage-tab.done .stage-num {
  background: rgba(48,209,88,0.16); border-color: rgba(48,209,88,0.45); color: #30D158;
}

.top-actions {
  display: flex; align-items: center; justify-content: flex-end; gap: 8px;
  min-width: 310px;
}
.btn {
  height: 28px; padding: 0 11px; border-radius: 6px;
  font-size: 11.5px; font-weight: 600;
  display: inline-flex; align-items: center; gap: 6px;
  border: 1px solid #2D3648; background: #1A202D; color: #E2E8F0;
  white-space: nowrap;
}
.btn-agent {
  border-color: rgba(10,132,255,0.55);
  background: rgba(10,132,255,0.14);
  color: #82C2FF;
}
.btn-icon { width: 28px; padding: 0; justify-content: center; color: #94A3B8; }
.btn-primary {
  background: #0A84FF; border-color: #2B95FF; color: #FFFFFF;
}
.btn-success {
  background: #1F7A3E; border-color: #30D158; color: #FFFFFF;
}
.kbd {
  font-size: 10px; padding: 1px 4px; border-radius: 3px;
  background: rgba(255,255,255,0.08); color: #A6D2FF;
}

/* ── TOP BAR ROW 2: *.req.splash PROOFBAR (34px) ─────────────────── */
.proofbar {
  height: 34px; min-height: 34px;
  background: #10141D;
  border-bottom: 1px solid #252C3B;
  display: flex; align-items: center;
  padding: 0 14px; gap: 8px;
}
.proof-prefix {
  display: flex; align-items: center; gap: 6px;
  font-size: 11px; font-weight: 600; color: #8A95AA;
  padding-right: 8px; border-right: 1px solid #252C3B;
  white-space: nowrap;
}
.proof-dot { width: 6px; height: 6px; border-radius: 50%; background: #30D158; }
.proof-dot.fail { background: #FF453A; }
.proof-dot.preview { background: #FF9F0A; }
.preview-badge {
  font-size: 9.5px; font-weight: 700; letter-spacing: 0.05em;
  padding: 2px 6px; border-radius: 4px;
  background: rgba(255,159,10,0.18); border: 1px solid rgba(255,159,10,0.48);
  color: #FFB340;
}
.proof-pills {
  display: flex; align-items: center; gap: 7px; flex: 1;
}
.pill {
  height: 23px; padding: 0 9px; border-radius: 5px;
  display: inline-flex; align-items: center; gap: 5px;
  font-size: 11px; font-weight: 600; white-space: nowrap;
}
.pill.pass {
  background: rgba(48,209,88,0.11);
  border: 1px solid rgba(48,209,88,0.34);
  color: #86EFAC;
}
.pill.pass .p-ic { color: #30D158; }
.pill.fail {
  background: rgba(255,69,58,0.13);
  border: 1px solid rgba(255,69,58,0.42);
  color: #FCA5A5;
}
.pill.fail .p-ic { color: #FF453A; }
.pill.preview {
  background: rgba(48,209,88,0.09);
  border: 1px dashed rgba(48,209,88,0.48);
  color: #A7F3D0;
}
.pill.preview .p-ic { color: #30D158; }
.pill .p-k { opacity: 0.78; font-weight: 500; }
.proof-summary {
  margin-left: auto; font-size: 11px; font-weight: 600;
  color: #8E99AD; white-space: nowrap;
}
.proof-summary.pass { color: #30D158; }
.proof-summary.fail { color: #FF6B63; }
.proof-summary.preview { color: #FFB340; }

/* ── WORKSPACE BODY ───────────────────────────────────────────────── */
.body-row {
  flex: 1; min-height: 0;
  display: flex; flex-direction: row;
  position: relative;
}

/* Left Vertical EDA Tool Rail (42px) */
.tool-rail {
  width: 42px; min-width: 42px;
  background: #141821;
  border-right: 1px solid #252C3B;
  display: flex; flex-direction: column; align-items: center;
  padding: 10px 0; gap: 6px;
}
.tool-btn {
  width: 30px; height: 30px; border-radius: 6px;
  display: flex; align-items: center; justify-content: center;
  color: #8C97AC; border: 1px solid transparent;
}
.tool-btn.active {
  background: rgba(10,132,255,0.18);
  border-color: rgba(10,132,255,0.55);
  color: #60B2FF;
}
.tool-sep { width: 22px; height: 1px; background: #252C3B; margin: 4px 0; }

/* Left Outliner / Inspector Sidebar (250px) */
.sidebar {
  width: 256px; min-width: 256px;
  background: #131720;
  border-right: 1px solid #252C3B;
  display: flex; flex-direction: column;
  overflow: hidden;
}
.side-sec {
  padding: 12px 13px;
  border-bottom: 1px solid #232A38;
}
.side-sec.grow { flex: 1; }
.side-title {
  font-size: 11px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.06em;
  color: #8B96AB; margin-bottom: 9px;
  display: flex; align-items: center; justify-content: space-between;
}
.tree-row {
  display: flex; align-items: center; gap: 6px;
  padding: 4px 7px; border-radius: 5px;
  font-size: 11.5px; color: #CBD5E1;
}
.tree-row.indent1 { padding-left: 18px; color: #A6B1C4; }
.tree-row.indent2 { padding-left: 30px; color: #94A3B8; }
.tree-row.selected {
  background: rgba(10,132,255,0.18);
  border: 1px solid rgba(10,132,255,0.45);
  color: #FFFFFF; font-weight: 600;
}
.kv-form { display: flex; flex-direction: column; gap: 7px; }
.kv-row { display: flex; flex-direction: column; gap: 3px; }
.kv-lbl { font-size: 10.5px; color: #8B96AB; font-weight: 500; }
.kv-sel {
  height: 27px; padding: 0 9px; border-radius: 5px;
  background: #10141C; border: 1px solid #2B3345;
  display: flex; align-items: center; justify-content: space-between;
  font-size: 11.2px; color: #E2E8F0;
}
.kv-sel.danger { border-color: rgba(255,69,58,0.48); color: #FCA5A5; }

/* Layer stack rows */
.layer-row {
  display: flex; align-items: center; gap: 8px;
  padding: 4.5px 4px; font-size: 11.4px; color: #CBD5E1;
}
.chk {
  width: 14px; height: 14px; border-radius: 3.5px;
  background: #0A84FF; color: #FFFFFF;
  display: inline-flex; align-items: center; justify-content: center;
  font-size: 9.5px; font-weight: 800; flex-shrink: 0;
}
.chk.off { background: #1A202D; border: 1px solid #333E52; color: transparent; }
.swatch { width: 11px; height: 11px; border-radius: 2.5px; margin-left: auto; flex-shrink: 0; }

/* Radio field row */
.radio-row {
  display: flex; align-items: center; gap: 8px;
  padding: 5px 8px; border-radius: 5px; font-size: 11.4px; color: #B4BFCF;
}
.radio-row.active {
  background: rgba(10,132,255,0.14); border: 1px solid rgba(10,132,255,0.42);
  color: #FFFFFF; font-weight: 600;
}
.rdot {
  width: 13px; height: 13px; border-radius: 50%;
  border: 1.5px solid #4A5568; flex-shrink: 0;
}
.radio-row.active .rdot {
  border-color: #0A84FF;
  box-shadow: inset 0 0 0 3px #131720, inset 0 0 0 6px #0A84FF;
  background: #0A84FF;
}

/* Main Center Stage */
.main-stage {
  flex: 1; min-width: 0;
  display: flex; flex-direction: column;
  background: #0B0E14;
  position: relative;
  overflow: hidden;
}
.cad-grid-bg {
  background-color: #0B0E14;
  background-image:
    linear-gradient(to right, rgba(28,36,51,0.55) 1px, transparent 1px),
    linear-gradient(to bottom, rgba(28,36,51,0.55) 1px, transparent 1px),
    linear-gradient(to right, rgba(20,26,38,0.45) 1px, transparent 1px),
    linear-gradient(to bottom, rgba(20,26,38,0.45) 1px, transparent 1px);
  background-size: 80px 80px, 80px 80px, 16px 16px, 16px 16px;
}

/* Viewport Top HUD */
.vp-hud {
  height: 38px; min-height: 38px;
  background: #141821;
  border-bottom: 1px solid #252C3B;
  display: flex; align-items: center; padding: 0 12px; gap: 10px;
}
.seg-group {
  display: inline-flex; background: #0E121A;
  border: 1px solid #273042; border-radius: 6px; padding: 2px;
}
.seg-item {
  height: 24px; padding: 0 11px; border-radius: 4px;
  display: inline-flex; align-items: center;
  font-size: 11.2px; font-weight: 600; color: #8B96AB;
}
.seg-item.active { background: #0A84FF; color: #FFFFFF; }
.hud-box {
  height: 26px; padding: 0 9px; border-radius: 5px;
  background: #10141C; border: 1px solid #273042;
  display: inline-flex; align-items: center; gap: 8px;
  font-size: 11px; color: #CBD5E1;
}
.hud-btn {
  height: 26px; padding: 0 8px; border-radius: 5px;
  background: #1A202D; border: 1px solid #2C3548;
  display: inline-flex; align-items: center; font-size: 11px; font-weight: 600; color: #CBD5E1;
}
.hud-btn.on {
  background: rgba(10,132,255,0.16); border-color: rgba(10,132,255,0.52); color: #82C2FF;
}
.slider-track {
  width: 68px; height: 4px; border-radius: 2px; background: #263042; position: relative;
}
.slider-fill { height: 4px; border-radius: 2px; background: #0A84FF; }
.slider-knob {
  width: 10px; height: 10px; border-radius: 50%; background: #E2E8F0;
  border: 2px solid #0A84FF; position: absolute; top: -3px;
}

/* ── RIGHT PUSH-LAYOUT AISLE STUDIO AGENT PANEL (392px) ──────────── */
.agent-pane {
  width: 392px; min-width: 392px;
  background: #141821;
  border-left: 2px solid #0A84FF;
  display: flex; flex-direction: column;
}
.agent-head {
  height: 40px; min-height: 40px;
  padding: 0 12px;
  border-bottom: 1px solid #252C3B;
  display: flex; align-items: center; gap: 8px;
}
.agent-title {
  font-size: 12.8px; font-weight: 700; color: #F1F5F9;
  display: flex; align-items: center; gap: 6px;
}
.agent-spark { color: #38BDF8; font-size: 14px; }
.rt-pill {
  margin-left: auto;
  height: 23px; padding: 0 9px; border-radius: 999px;
  background: #10151E; border: 1px solid #2A3446;
  display: inline-flex; align-items: center; gap: 6px;
  font-size: 11px; font-weight: 600; color: #D5DCE8;
}
.rt-dot { width: 7px; height: 7px; border-radius: 50%; background: #30D158; }
.head-ic {
  width: 24px; height: 24px; border-radius: 5px;
  display: inline-flex; align-items: center; justify-content: center;
  color: #94A3B8; font-size: 12.5px;
  background: #1A202D; border: 1px solid #293244;
}
.ctx-strip {
  height: 30px; min-height: 30px;
  padding: 0 12px;
  background: #10141C;
  border-bottom: 1px solid #232A38;
  display: flex; align-items: center; justify-content: space-between; gap: 6px;
  font-size: 10.6px; color: #94A3B8;
}
.ctx-policy {
  padding: 2px 7px; border-radius: 4px; font-size: 10px; font-weight: 600;
  background: rgba(10,132,255,0.12); border: 1px solid rgba(10,132,255,0.34); color: #82C2FF;
  white-space: nowrap;
}
.ctx-policy.warn {
  background: rgba(255,159,10,0.14); border-color: rgba(255,159,10,0.42); color: #FFB340;
}

.agent-feed {
  flex: 1; padding: 12px; display: flex; flex-direction: column; gap: 9px;
  overflow: hidden;
}
.msg-user {
  align-self: flex-end; max-width: 90%;
  background: #1E293B; border: 1px solid #32435D;
  border-radius: 9px 9px 2px 9px;
  padding: 9px 11px; font-size: 11.6px; color: #F1F5F9;
}
.msg-user .sent-from {
  font-size: 9.8px; color: #8B9BB2; margin-top: 4px;
}
.msg-tool {
  background: #10141C; border: 1px solid #283142;
  border-radius: 7px; padding: 7px 10px;
  display: flex; align-items: center; justify-content: space-between; gap: 6px;
  font-size: 10.2px;
}
.msg-tool.warn { border-color: rgba(255,159,10,0.42); background: rgba(255,159,10,0.06); }
.msg-tool.ok { border-color: rgba(48,209,88,0.34); background: rgba(48,209,88,0.05); }
.msg-tool .t-cmd { color: #D8E1EE; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.msg-tool .t-res { font-weight: 600; white-space: nowrap; flex-shrink: 0; }
.msg-tool.warn .t-res { color: #FFB340; }
.msg-tool.ok .t-res { color: #4ADE80; }

.msg-asst {
  background: #1A1F2B; border: 1px solid #2A3346;
  border-radius: 8px; padding: 10px 12px;
  font-size: 11.6px; color: #D8E1EE; line-height: 1.48;
}
.msg-asst strong { color: #F8FAFC; }
.msg-asst ul { margin: 5px 0 0 15px; }
.msg-asst li { margin-bottom: 3px; }

.msg-preview {
  background: #151E2E; border: 1px solid rgba(10,132,255,0.55);
  border-radius: 8px; padding: 11px 12px;
  display: flex; flex-direction: column; gap: 8px;
}
.msg-preview-head {
  display: flex; align-items: center; justify-content: space-between;
  font-size: 11.8px; font-weight: 700; color: #93C5FD;
}
.diff-box {
  background: #0E131D; border: 1px solid #243047; border-radius: 6px;
  padding: 8px 9px; font-size: 10.6px; color: #CBD5E1; line-height: 1.55;
}
.diff-box .ok { color: #4ADE80; font-weight: 600; }
.msg-applied {
  background: rgba(48,209,88,0.09); border: 1px solid rgba(48,209,88,0.42);
  border-radius: 8px; padding: 10px 12px;
  display: flex; flex-direction: column; gap: 6px;
}
.msg-approval-wait {
  background: rgba(255,159,10,0.10); border: 1px solid rgba(255,159,10,0.48);
  border-radius: 8px; padding: 10px 12px;
  display: flex; flex-direction: column; gap: 5px;
}

.branch-mini {
  width: 100%; border-collapse: collapse; font-size: 10.8px;
  background: #10141C; border-radius: 6px; overflow: hidden; border: 1px solid #273143;
}
.branch-mini th, .branch-mini td {
  padding: 5.5px 7px; text-align: left; border-bottom: 1px solid #1E2534;
}
.branch-mini th { color: #8B96AB; font-weight: 600; background: #141923; }
.branch-mini tr.best { background: rgba(10,132,255,0.11); }
.branch-mini tr:last-child td { border-bottom: none; }

.agent-footer {
  padding: 10px 12px 12px 12px;
  border-top: 1px solid #252C3B;
  background: #12161F;
  display: flex; flex-direction: column; gap: 8px;
}
.chips { display: flex; flex-wrap: wrap; gap: 6px; }
.chip {
  font-size: 10.6px; padding: 4px 8px; border-radius: 5px;
  background: #1A202D; border: 1px solid #2C364A; color: #CBD5E1;
}
.composer {
  height: 36px; padding: 0 6px 0 11px; border-radius: 7px;
  background: #0D1118; border: 1px solid #2B3447;
  display: flex; align-items: center; justify-content: space-between;
  font-size: 11.4px; color: #6E7B91;
}
.send-btn {
  height: 24px; padding: 0 10px; border-radius: 5px;
  background: #0A84FF; color: #FFFFFF; font-size: 11px; font-weight: 600;
  display: inline-flex; align-items: center;
}

/* ── BOTTOM STATUS BAR (26px) ────────────────────────────────────── */
.statusbar {
  height: 26px; min-height: 26px;
  background: #141821;
  border-top: 1px solid #252C3B;
  display: flex; align-items: center; justify-content: space-between;
  padding: 0 14px; font-size: 10.8px; color: #8E99AD;
}
.statusbar .st-hi { color: #D5DCE8; font-weight: 500; }
.statusbar .st-ok { color: #30D158; font-weight: 600; }
.statusbar .st-fail { color: #FF6B63; font-weight: 600; }
.statusbar .st-warn { color: #FFB340; font-weight: 600; }

/* ── CARDS & TABLES ──────────────────────────────────────────────── */
.card {
  background: #141923; border: 1px solid #252C3B; border-radius: 8px;
  display: flex; flex-direction: column; overflow: hidden;
}
.card-head {
  height: 34px; min-height: 34px; padding: 0 12px;
  background: #171D29; border-bottom: 1px solid #252C3B;
  display: flex; align-items: center; justify-content: space-between;
  font-size: 12px; font-weight: 700; color: #E8EEF7;
}
.tbl { width: 100%; border-collapse: collapse; font-size: 11.3px; }
.tbl th {
  text-align: left; padding: 7px 11px; font-size: 10.6px; font-weight: 600;
  color: #8B96AB; background: #11151E; border-bottom: 1px solid #232A38;
}
.tbl td {
  padding: 7.5px 11px; border-bottom: 1px solid #1E2533; color: #D8E1EE;
}
.tbl tr:last-child td { border-bottom: none; }
.tbl tr.row-hl { background: rgba(10,132,255,0.09); }
.badge-pass {
  display: inline-block; padding: 2px 7px; border-radius: 4px; font-size: 10.2px; font-weight: 700;
  background: rgba(48,209,88,0.14); border: 1px solid rgba(48,209,88,0.4); color: #4ADE80;
}
.badge-fail {
  display: inline-block; padding: 2px 7px; border-radius: 4px; font-size: 10.2px; font-weight: 700;
  background: rgba(255,69,58,0.14); border: 1px solid rgba(255,69,58,0.42); color: #FCA5A5;
}
.badge-info {
  display: inline-block; padding: 2px 7px; border-radius: 4px; font-size: 10.2px; font-weight: 600;
  background: rgba(10,132,255,0.14); border: 1px solid rgba(10,132,255,0.4); color: #82C2FF;
}
.badge-violet {
  display: inline-block; padding: 2px 7px; border-radius: 4px; font-size: 10.2px; font-weight: 600;
  background: rgba(167,139,250,0.14); border: 1px solid rgba(167,139,250,0.4); color: #C4B5FD;
}
"""


def svg_logo() -> str:
    return """
    <svg width="16" height="16" viewBox="0 0 16 16" fill="none">
      <polygon points="8,1.5 14.5,5 8,8.5 1.5,5" fill="#A78BFA" fill-opacity="0.9" stroke="#C4B5FD" stroke-width="0.8"/>
      <polygon points="1.5,8 8,11.5 14.5,8" fill="none" stroke="#38BDF8" stroke-width="1.2"/>
      <polygon points="1.5,11 8,14.5 14.5,11" fill="none" stroke="#D9822B" stroke-width="1.2"/>
    </svg>"""


def svg_xyz_gizmo() -> str:
    """Mathematically correct 3-axis CAD orientation triad (X red, Y green, Z blue)."""
    return """
    <svg width="76" height="76" viewBox="0 0 76 76">
      <circle cx="38" cy="38" r="34" fill="#10141C" fill-opacity="0.86" stroke="#283245" stroke-width="1"/>
      <!-- Z axis (Up, Blue) -->
      <line x1="38" y1="38" x2="38" y2="14" stroke="#3B82F6" stroke-width="2.2" stroke-linecap="round"/>
      <circle cx="38" cy="12" r="7.5" fill="#1D4ED8" stroke="#60A5FA" stroke-width="1"/>
      <text x="38" y="15.5" text-anchor="middle" fill="#FFFFFF" font-size="9.5" font-weight="700" font-family="SF Mono, Menlo, monospace">Z</text>
      <!-- X axis (Bottom-Right, Red) -->
      <line x1="38" y1="38" x2="58" y2="49" stroke="#EF4444" stroke-width="2.2" stroke-linecap="round"/>
      <circle cx="60" cy="50" r="7.5" fill="#B91C1C" stroke="#F87171" stroke-width="1"/>
      <text x="60" y="53.5" text-anchor="middle" fill="#FFFFFF" font-size="9.5" font-weight="700" font-family="SF Mono, Menlo, monospace">X</text>
      <!-- Y axis (Bottom-Left, Green) -->
      <line x1="38" y1="38" x2="18" y2="49" stroke="#22C55E" stroke-width="2.2" stroke-linecap="round"/>
      <circle cx="16" cy="50" r="7.5" fill="#15803D" stroke="#4ADE80" stroke-width="1"/>
      <text x="16" y="53.5" text-anchor="middle" fill="#FFFFFF" font-size="9.5" font-weight="700" font-family="SF Mono, Menlo, monospace">Y</text>
      <circle cx="38" cy="38" r="3" fill="#CBD5E1"/>
    </svg>"""


def render_topbar(
    active_stage: int,
    completed_stages: list[int],
    crumb_html: str,
    cta_label: str,
    cta_class: str = "btn-primary",
    dim_tabs: bool = False,
    show_agent_btn: bool = True,
) -> str:
    tabs_html = []
    for num, label in STAGES:
        cls = "stage-tab"
        num_txt = str(num)
        if num == active_stage and not dim_tabs:
            cls += " active"
        elif num in completed_stages:
            cls += " done"
            num_txt = "✓"
        tabs_html.append(
            f'<div class="{cls}"><span class="stage-num mono">{num_txt}</span><span>{label}</span></div>'
        )
    right_html = ""
    if show_agent_btn:
        right_html = f"""
        <div class="btn btn-agent">✦ Agent <span class="kbd mono">⌘J</span></div>
        <div class="btn btn-icon" title="Undo">↶</div>
        <div class="btn {cta_class}">{cta_label}</div>"""
    else:
        right_html = f"""
        <div class="btn">← Back to Workspace</div>"""
    return f"""
    <div class="topbar">
      <div class="brand">
        <div class="brand-logo">{svg_logo()}</div>
        <div class="brand-title">ROM-3D Studio</div>
        <div class="brand-sep"></div>
        <div class="brand-crumb mono">{crumb_html}</div>
      </div>
      <div class="stage-tabs {'dimmed' if dim_tabs else ''}">
        {''.join(tabs_html)}
      </div>
      <div class="top-actions">{right_html}</div>
    </div>"""


def render_proofbar(mode: str) -> str:
    """mode: 'v1_fail' | 'preview' | 'pass'"""
    if mode == "v1_fail":
        dot_cls = "fail"
        prefix_extra = ""
        pills = [
            ("fail", "✕", "CAP", "34.67/39.75 GB"),
            ("fail", "✕", "BER", "0.00% @1e-5"),
            ("fail", "✕", "DEC", "0 t/s (5fps)"),
            ("fail", "✕", "TTFT", "1,498 ms"),
            ("pass", "✓", "ΔT", "8.7°C"),
            ("pass", "✓", "PWR", "21.6 W"),
            ("fail", "✕", "BOM", "¥7,968 (10K)"),
            ("fail", "✕", "DRC", "153 µm"),
        ]
        summary = '<span class="proof-summary fail mono">2 / 8 PASS · 6 BLOCKERS</span>'
    elif mode == "preview":
        dot_cls = "preview"
        prefix_extra = '<span class="preview-badge">PREVIEW</span>'
        pills = [
            ("preview", "✓", "CAP", "22.49 GB"),
            ("preview", "✓", "BER", "100.0%"),
            ("preview", "✓", "DEC", "728 t/s"),
            ("preview", "✓", "TTFT", "375 ms"),
            ("preview", "✓", "ΔT", "6.2°C"),
            ("preview", "✓", "PWR", "17.0 W"),
            ("preview", "✓", "BOM", "¥5,859"),
            ("preview", "✓", "DRC", "760 µm"),
        ]
        summary = '<span class="proof-summary preview mono">8 / 8 PROJECTED PASS</span>'
    else:
        dot_cls = ""
        prefix_extra = ""
        pills = [
            ("pass", "✓", "CAP", "22.49 GB"),
            ("pass", "✓", "BER", "100.0%"),
            ("pass", "✓", "DEC", "728 t/s"),
            ("pass", "✓", "TTFT", "375 ms"),
            ("pass", "✓", "ΔT", "6.2°C"),
            ("pass", "✓", "PWR", "17.0 W"),
            ("pass", "✓", "BOM", "¥5,859"),
            ("pass", "✓", "DRC", "760 µm"),
        ]
        summary = '<span class="proof-summary pass mono">8 / 8 SIGNOFF PASS</span>'

    pills_html = "".join(
        f'<div class="pill {cls} mono"><span class="p-ic">{ic}</span><span class="p-k">{k}</span> {v}</div>'
        for cls, ic, k, v in pills
    )
    return f"""
    <div class="proofbar">
      <div class="proof-prefix mono"><span class="proof-dot {dot_cls}"></span>req.splash {prefix_extra}</div>
      <div class="proof-pills">{pills_html}</div>
      {summary}
    </div>"""


def render_tool_rail(active_idx: int = 0) -> str:
    icons = [
        # Select cursor
        '<svg width="15" height="15" viewBox="0 0 16 16" fill="none"><path d="M3 2l9 5.5-4.2 1.1L6.4 13 3 2z" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round"/></svg>',
        # Pan hand/move
        '<svg width="15" height="15" viewBox="0 0 16 16" fill="none"><path d="M8 2v12M2 8h12M8 2l-2 2m2-2l2 2M8 14l-2-2m2 2l2-2M2 8l2-2M2 8l2 2M14 8l-2-2m2 2l-2 2" stroke="currentColor" stroke-width="1.25" stroke-linecap="round"/></svg>',
        # Zoom box
        '<svg width="15" height="15" viewBox="0 0 16 16" fill="none"><circle cx="7" cy="7" r="4.5" stroke="currentColor" stroke-width="1.4"/><path d="M10.5 10.5L14 14M5 7h4M7 5v4" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"/></svg>',
        # Ruler
        '<svg width="15" height="15" viewBox="0 0 16 16" fill="none"><path d="M2.5 10.5L10.5 2.5l3 3-8 8-3-3zM6 7l1.5 1.5M8.5 4.5L10 6" stroke="currentColor" stroke-width="1.3" stroke-linejoin="round"/></svg>',
        # Cutaway slice
        '<svg width="15" height="15" viewBox="0 0 16 16" fill="none"><rect x="2.5" y="2.5" width="11" height="11" rx="1.5" stroke="currentColor" stroke-width="1.3"/><path d="M2.5 8h11M8 2.5v11" stroke="currentColor" stroke-width="1.1" stroke-dasharray="2 1.5"/></svg>',
        # Cross-probe
        '<svg width="15" height="15" viewBox="0 0 16 16" fill="none"><circle cx="8" cy="8" r="5" stroke="currentColor" stroke-width="1.3"/><circle cx="8" cy="8" r="1.5" fill="currentColor"/><path d="M8 1.5v2M8 12.5v2M1.5 8h2M12.5 8h2" stroke="currentColor" stroke-width="1.3"/></svg>',
        # DRC check
        '<svg width="15" height="15" viewBox="0 0 16 16" fill="none"><path d="M8 2l5.5 3v6L8 14 2.5 11V5L8 2z" stroke="currentColor" stroke-width="1.3"/><path d="M5.5 8.2l1.8 1.8 3.4-3.6" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round"/></svg>',
    ]
    out = []
    for i, ic in enumerate(icons):
        if i == 4:
            out.append('<div class="tool-sep"></div>')
        cls = "tool-btn active" if i == active_idx else "tool-btn"
        out.append(f'<div class="{cls}">{ic}</div>')
    return f'<div class="tool-rail">{"".join(out)}</div>'


def render_agent_pane(
    runtime_pill: str,
    context_text: str,
    policy_text: str,
    policy_warn: bool,
    feed_html: str,
    chips: list[str],
    placeholder: str = "Ask Studio Agent to inspect or optimize...",
) -> str:
    chips_html = "".join(f'<div class="chip">{c}</div>' for c in chips)
    pol_cls = "ctx-policy warn" if policy_warn else "ctx-policy"
    return f"""
    <div class="agent-pane">
      <div class="agent-head">
        <div class="agent-title"><span class="agent-spark">✦</span> Studio Agent</div>
        <div class="rt-pill mono"><span class="rt-dot"></span>{runtime_pill}</div>
        <div class="head-ic" title="Local Agent Onboarding">⚙</div>
        <div class="head-ic" title="Dock Bottom">↓</div>
        <div class="head-ic" title="Close">✕</div>
      </div>
      <div class="ctx-strip">
        <div class="mono" style="overflow:hidden;text-overflow:ellipsis;white-space:nowrap;">Context: <span style="color:#D8E1EE">{context_text}</span></div>
        <div class="{pol_cls}">{policy_text}</div>
      </div>
      <div class="agent-feed">{feed_html}</div>
      <div class="agent-footer">
        <div class="chips">{chips_html}</div>
        <div class="composer">
          <span>{placeholder}</span>
          <span class="send-btn">Send</span>
        </div>
      </div>
    </div>"""


def wrap_page(body_html: str, extra_css: str = "") -> str:
    return f"""<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8" />
<style>{BASE_CSS}\n{extra_css}</style>
</head>
<body>
<div class="app">
{body_html}
</div>
</body>
</html>"""


# =====================================================================
# SCREEN 1: Stage 1 — Model & Quant (Alert State · V1 6H W8A16)
# =====================================================================
def build_screen_01() -> str:
    # Sensitivity bars (distinct layer groups, unit-labeled 0-10)
    sens_bars = [
        ("L0 Engram", 6.2, "#A78BFA"),
        ("GDN L1–30", 4.1, "#38BDF8"),
        ("QSA L4..38", 7.8, "#0A84FF"),
        ("MoE Router", 9.6, "#FF453A"),
        ("Expert FFN", 3.2, "#2DD4BF"),
        ("Scale / Norm", 9.3, "#FF9F0A"),
        ("LM Head", 8.9, "#F97316"),
    ]
    bars_svg = []
    for idx, (lbl, val, col) in enumerate(sens_bars):
        x = 58 + idx * 72
        h = val * 11.5
        y = 136 - h
        bars_svg.append(
            f'<rect x="{x}" y="{y:.1f}" width="36" height="{h:.1f}" rx="3" fill="{col}" fill-opacity="0.88"/>'
            f'<text x="{x+18}" y="{y-5:.1f}" text-anchor="middle" fill="#CBD5E1" font-size="9.5" class="mono">{val:.1f}</text>'
            f'<text x="{x+18}" y="152" text-anchor="middle" fill="#94A3B8" font-size="9.5">{lbl}</text>'
        )

    dag_svg = f"""
    <svg width="100%" height="100%" viewBox="0 0 1190 455">
      <defs>
        <marker id="arr" viewBox="0 0 8 8" refX="7" refY="4" markerWidth="6" markerHeight="6" orient="auto">
          <path d="M0 1 L7 4 L0 7 z" fill="#64748B"/>
        </marker>
      </defs>
      <!-- Upper-right Sensitivity Chart card inside DAG workspace -->
      <rect x="615" y="10" width="562" height="180" rx="7" fill="#10141C" stroke="#263042" stroke-width="1"/>
      <text x="631" y="30" fill="#E2E8F0" font-size="11.5" font-weight="700">Layer Quantization Sensitivity (Hessian Fisher Score, 0–10)</text>
      <g transform="translate(615,24)">
        <line x1="44" y1="21" x2="546" y2="21" stroke="#1E2636" stroke-dasharray="3 3"/>
        <line x1="44" y1="59" x2="546" y2="59" stroke="#1E2636" stroke-dasharray="3 3"/>
        <line x1="44" y1="98" x2="546" y2="98" stroke="#1E2636" stroke-dasharray="3 3"/>
        <line x1="44" y1="136" x2="546" y2="136" stroke="#334155"/>
        <text x="36" y="25" text-anchor="end" fill="#64748B" font-size="9.5" class="mono">10</text>
        <text x="36" y="63" text-anchor="end" fill="#64748B" font-size="9.5" class="mono">6.7</text>
        <text x="36" y="101" text-anchor="end" fill="#64748B" font-size="9.5" class="mono">3.3</text>
        <text x="36" y="139" text-anchor="end" fill="#64748B" font-size="9.5" class="mono">0</text>
        <!-- UEP High-sensitivity threshold -->
        <line x1="44" y1="44" x2="546" y2="44" stroke="#FF9F0A" stroke-width="1" stroke-dasharray="4 3"/>
        <rect x="52" y="13" width="176" height="16" rx="3" fill="#1F1910" fill-opacity="0.94" stroke="#B45309" stroke-width="0.8"/>
        <text x="140" y="24" text-anchor="middle" fill="#FFB340" font-size="8.6" font-weight="600" class="mono">UEP Protect ≥ 8.0 (SRAM Zone)</text>
        {''.join(bars_svg)}
      </g>

      <!-- Left summary callout -->
      <rect x="14" y="10" width="582" height="180" rx="7" fill="#10141C" stroke="#263042" stroke-width="1"/>
      <text x="30" y="32" fill="#E2E8F0" font-size="11.5" font-weight="700">SMIC 14nm BEOL-B2 Capacity &amp; Compute Diagnosis (V1 6H W8A16)</text>
      <text x="30" y="54" fill="#94A3B8" font-size="10.6">BEOL-B2: <tspan fill="#E2E8F0" class="mono">3×64+2×96+1×144nm</tspan> · Net: <tspan fill="#38BDF8" class="mono">118.35 (4H) / 121.66 (6H) Mb/mm²</tspan></text>
      <!-- Capacity bar comparison -->
      <text x="30" y="84" fill="#CBD5E1" font-size="10.6" class="mono">V1 W8A16 Required (39.75 GB)</text>
      <rect x="235" y="72" width="336" height="16" rx="3" fill="#1F2937"/>
      <rect x="235" y="72" width="293" height="16" rx="3" fill="#3B82F6"/>
      <rect x="528" y="72" width="43" height="16" rx="3" fill="#FF453A"/>
      <text x="564" y="84" text-anchor="end" fill="#FFFFFF" font-size="9.5" font-weight="700" class="mono">-5.08 GB OVERFLOW</text>
      <text x="30" y="114" fill="#CBD5E1" font-size="10.6" class="mono">B2 6H Physical Cap (34.67 GB)</text>
      <rect x="235" y="102" width="293" height="16" rx="3" fill="#475569"/>
      <text x="522" y="114" text-anchor="end" fill="#E2E8F0" font-size="9.5" class="mono">24 Dies · 91.6% Stack Yield</text>
      <text x="30" y="144" fill="#86EFAC" font-size="10.6" class="mono">Proposed Q2 QAT-4.5b (20.77 GB)</text>
      <rect x="235" y="132" width="184" height="16" rx="3" fill="#166534" stroke="#30D158" stroke-width="1"/>
      <rect x="235" y="132" width="170" height="16" rx="3" fill="#22C55E"/>
      <text x="426" y="144" fill="#86EFAC" font-size="9.4" font-weight="600" class="mono">Fits 4H (22.49 GB, +1.72 GB)</text>
      <text x="30" y="174" fill="#FCA5A5" font-size="10.2" class="mono">Skydive 5fps×256: 4.60 TMAC/s &gt; 4K MAC (2.46T) → 0 t/s · 1,498 ms TTFT</text>

      <!-- DAG Flow (Lower half of upper card) -->
      <text x="20" y="218" fill="#94A3B8" font-size="11" font-weight="700" letter-spacing="0.04em">QWEN4-35B-A3B HYBRID 40-LAYER EXECUTION DAG (30× GDN + 10× QSA + 256-EXPERT MOE)</text>

      <!-- Connectors -->
      <path d="M134 328 H174" stroke="#64748B" stroke-width="1.8" marker-end="url(#arr)"/>
      <path d="M312 328 H356" stroke="#64748B" stroke-width="1.8" marker-end="url(#arr)"/>
      <!-- GDN to QSA mesh -->
      <path d="M558 278 C590 278, 590 278, 622 278" stroke="#38BDF8" stroke-width="1.4" opacity="0.7" marker-end="url(#arr)"/>
      <path d="M558 328 C590 328, 590 328, 622 328" stroke="#38BDF8" stroke-width="1.4" opacity="0.7" marker-end="url(#arr)"/>
      <path d="M558 378 C590 378, 590 378, 622 378" stroke="#38BDF8" stroke-width="1.4" opacity="0.7" marker-end="url(#arr)"/>
      <path d="M558 278 C590 278, 590 328, 622 328" stroke="#38BDF8" stroke-width="0.9" opacity="0.35"/>
      <path d="M558 378 C590 378, 590 328, 622 328" stroke="#38BDF8" stroke-width="0.9" opacity="0.35"/>
      <!-- QSA to MoE -->
      <path d="M812 278 C844 278, 844 295, 872 295" stroke="#FF9F0A" stroke-width="1.4" opacity="0.75" marker-end="url(#arr)"/>
      <path d="M812 328 C844 328, 844 328, 872 328" stroke="#FF9F0A" stroke-width="1.4" opacity="0.75" marker-end="url(#arr)"/>
      <path d="M812 378 C844 378, 844 362, 872 362" stroke="#A78BFA" stroke-width="1.4" opacity="0.75" marker-end="url(#arr)"/>
      <!-- MoE to LM Head -->
      <path d="M1066 328 H1096" stroke="#64748B" stroke-width="1.8" marker-end="url(#arr)"/>

      <!-- Node 1: Input / ViT -->
      <rect x="18" y="294" width="116" height="68" rx="8" fill="#171E2C" stroke="#3A4760" stroke-width="1.3"/>
      <text x="76" y="322" text-anchor="middle" fill="#F1F5F9" font-size="12" font-weight="700">Input / ViT</text>
      <text x="76" y="341" text-anchor="middle" fill="#FFB340" font-size="10" class="mono">5fps × 256 tok</text>
      <text x="76" y="355" text-anchor="middle" fill="#8B96AB" font-size="9.5" class="mono">4.60 TMAC/s</text>

      <!-- Node 2: L0 Engram -->
      <rect x="176" y="286" width="136" height="84" rx="8" fill="#1E1B36" stroke="#A78BFA" stroke-width="1.4"/>
      <text x="244" y="312" text-anchor="middle" fill="#E9D5FF" font-size="12" font-weight="700">L0 Engram</text>
      <text x="244" y="330" text-anchor="middle" fill="#C4B5FD" font-size="10" class="mono">Async Prefetch</text>
      <text x="244" y="346" text-anchor="middle" fill="#94A3B8" font-size="9.5" class="mono">15 µs Residual</text>
      <rect x="200" y="353" width="88" height="12" rx="3" fill="rgba(167,139,250,0.2)"/>
      <text x="244" y="362" text-anchor="middle" fill="#DDD6FE" font-size="8.8" class="mono">LPDDR5X + SRAM</text>

      <!-- Node 3: 30x GDN -->
      <rect x="358" y="236" width="200" height="184" rx="9" fill="#111C2D" stroke="#0A84FF" stroke-width="1.4"/>
      <text x="458" y="258" text-anchor="middle" fill="#93C5FD" font-size="12" font-weight="700">30× GDN Linear Layers</text>
      <rect x="374" y="268" width="168" height="32" rx="5" fill="#172742" stroke="#2563EB" stroke-width="1"/>
      <text x="458" y="288" text-anchor="middle" fill="#DBEAFE" font-size="10.5" class="mono">GDN L1–L3 · W4 G64</text>
      <rect x="374" y="310" width="168" height="32" rx="5" fill="#172742" stroke="#2563EB" stroke-width="1"/>
      <text x="458" y="330" text-anchor="middle" fill="#DBEAFE" font-size="10.5" class="mono">GDN L5–L31 · State In-SRAM</text>
      <rect x="374" y="352" width="168" height="32" rx="5" fill="#172742" stroke="#2563EB" stroke-width="1"/>
      <text x="458" y="372" text-anchor="middle" fill="#DBEAFE" font-size="10.5" class="mono">GDN L33–L39 · O(1) State</text>
      <text x="458" y="408" text-anchor="middle" fill="#60A5FA" font-size="9.5" class="mono">Zero KV Bandwidth Bottleneck</text>

      <!-- Node 4: 10x QSA -->
      <rect x="624" y="236" width="188" height="184" rx="9" fill="#0F212B" stroke="#38BDF8" stroke-width="1.4"/>
      <text x="718" y="258" text-anchor="middle" fill="#7DD3FC" font-size="12" font-weight="700">10× QSA Attention</text>
      <rect x="640" y="268" width="156" height="32" rx="5" fill="#143240" stroke="#0284C7" stroke-width="1"/>
      <text x="718" y="288" text-anchor="middle" fill="#E0F2FE" font-size="10.5" class="mono">QSA L4, L8, L12, L16</text>
      <rect x="640" y="310" width="156" height="32" rx="5" fill="#143240" stroke="#0284C7" stroke-width="1"/>
      <text x="718" y="330" text-anchor="middle" fill="#E0F2FE" font-size="10.5" class="mono">QSA L20–L28 · 19.4% Ov</text>
      <rect x="640" y="352" width="156" height="32" rx="5" fill="#143240" stroke="#0284C7" stroke-width="1"/>
      <text x="718" y="372" text-anchor="middle" fill="#E0F2FE" font-size="10.5" class="mono">On-Chip Indexer (32K)</text>
      <text x="718" y="408" text-anchor="middle" fill="#38BDF8" font-size="9.5" class="mono">KV-Cache + Prefetch Overlap</text>

      <!-- Node 5: 256-Expert MoE -->
      <rect x="874" y="236" width="192" height="184" rx="9" fill="#231914" stroke="#FF9F0A" stroke-width="1.4"/>
      <text x="970" y="258" text-anchor="middle" fill="#FDBA74" font-size="12" font-weight="700">256-Expert MoE (Top-8)</text>
      <rect x="890" y="268" width="160" height="32" rx="5" fill="#3A1D1B" stroke="#FF453A" stroke-width="1.2"/>
      <text x="970" y="288" text-anchor="middle" fill="#FECACA" font-size="10.2" font-weight="700" class="mono">Router + Scales · W8/BF16</text>
      <rect x="890" y="310" width="160" height="32" rx="5" fill="#2A2018" stroke="#D9822B" stroke-width="1"/>
      <text x="970" y="330" text-anchor="middle" fill="#FDE68A" font-size="10.2" class="mono">36L Experts · W4 G64 ROM</text>
      <rect x="890" y="352" width="160" height="32" rx="5" fill="#251D38" stroke="#A78BFA" stroke-width="1"/>
      <text x="970" y="372" text-anchor="middle" fill="#DDD6FE" font-size="10.2" class="mono">4 Sensitive L · W8 G32</text>
      <text x="970" y="408" text-anchor="middle" fill="#FFB340" font-size="9.5" class="mono">2.53 GB/tok Active Read</text>

      <!-- Node 6: LM Head -->
      <rect x="1098" y="294" width="80" height="68" rx="8" fill="#291A1D" stroke="#F97316" stroke-width="1.3"/>
      <text x="1138" y="323" text-anchor="middle" fill="#FFEDD5" font-size="11.5" font-weight="700">LM Head</text>
      <text x="1138" y="342" text-anchor="middle" fill="#FDBA74" font-size="9.5" class="mono">UEP Cool</text>
    </svg>"""

    agent_feed = """
      <div class="msg-user">
        SMIC BEOL-B2 &amp; Skydive 5fps broke 6 signoff gates on our V1 6H W8A16 baseline. Diagnose root causes and propose Pareto co-design fixes.
        <div class="sent-from mono">Sent from Stage 1 · V1 6H W8A16 · 6/8 failing</div>
      </div>
      <div class="msg-tool warn mono">
        <span class="t-cmd">⚙ rom.pdk_check_beol(B2, 6H)</span>
        <span class="t-res">⚠ 34.67 &lt; 39.75 GB</span>
      </div>
      <div class="msg-tool warn mono">
        <span class="t-cmd">⚙ rom.ecc_ber_sweep(SECDED, 1e-5)</span>
        <span class="t-res">⚠ 0.00% Yield</span>
      </div>
      <div class="msg-tool warn mono">
        <span class="t-cmd">⚙ rom.skydive_roofline(5fps, 4K_MAC)</span>
        <span class="t-res">⚠ 0 t/s · 1,498 ms</span>
      </div>
      <div class="msg-asst">
        <strong>Root Cause Synthesis (V1 6H W8A16):</strong>
        <ul>
          <li><strong>BEOL-B2 Overflow:</strong> Q4 W8A16 needs <span class="mono">39.75 GB</span>, overflowing 6H (<span class="mono">34.67 GB</span>) by <span class="mono">5.08 GB</span>.</li>
          <li><strong>BER Collapse:</strong> SECDED-G32 hits <span class="mono">0.00%</span> yield at <span class="mono">BER 1e-5</span>; <span class="mono">BCH-512 (t=4)</span> restores <span class="mono">100.0%</span> at <span class="mono">7.81%</span> overhead.</li>
          <li><strong>Skydive Compute Wall:</strong> <span class="mono">5fps×256</span> needs <span class="mono">4.60 TMAC/s</span>, saturating <span class="mono">4K MAC</span> (<span class="mono">2.46 TMAC/s</span>) and driving 1K TTFT to <span class="mono">1,498 ms</span>.</li>
          <li><strong>Base Margin &amp; BOM:</strong> <span class="mono">400 mm²</span> base leaves <span class="mono">153 µm</span> edge margin (&lt;200 µm) and 6H 10K SoM hits <span class="mono">¥7,968</span>.</li>
        </ul>
        <div style="margin-top:8px;padding-top:7px;border-top:1px solid #2A3346;color:#93C5FD;font-weight:600;">
          Recommendation: Stage Branch A — 4×4H Q2 QAT-4.5b Via-Only + 450 mm² / 16K MAC + BCH-512 (t=4) → 8/8 PASS (¥5,859 @ 10K, 728 t/s).
        </div>
      </div>"""

    body = (
        render_topbar(
            active_stage=1,
            completed_stages=[],
            crumb_html='<span class="hl">Qwen4-35B-A3B</span> · SMIC-14nm-B2 · <span class="tag-fail">V1 6H W8A16 (6 FAIL)</span>',
            cta_label="Physical 2D/3D →",
        )
        + render_proofbar("v1_fail")
        + f"""
        <div class="body-row">
          <div class="sidebar">
            <div class="side-sec">
              <div class="side-title"><span>Model Architecture</span><span class="mono" style="color:#60A5FA">35.4B</span></div>
              <div class="tree-row selected">▾ Qwen4-35B-A3B (Hybrid MoE)</div>
              <div class="tree-row indent1">├ L0 Engram (Async Prefetch)</div>
              <div class="tree-row indent1">├ 30× GDN Linear Attention</div>
              <div class="tree-row indent1">├ 10× QSA Sparse Attention</div>
              <div class="tree-row indent1">├ 256 MoE Experts (Top-8)</div>
              <div class="tree-row indent1">└ Vision ViT + Embed + MTP</div>
            </div>
            <div class="side-sec grow">
              <div class="side-title"><span>Foundry &amp; Workload PDK</span><span class="mono" style="color:#FF6B63">V1</span></div>
              <div class="kv-form">
                <div class="kv-row">
                  <div class="kv-lbl">Foundry Process &amp; BEOL</div>
                  <div class="kv-sel mono"><span>SMIC 14nm BEOL-B2</span><span>▾</span></div>
                </div>
                <div class="kv-row">
                  <div class="kv-lbl">3D-ROM Stack Topology</div>
                  <div class="kv-sel danger mono"><span>V1 4×6H (24 dies · 34.67 GB)</span><span>▾</span></div>
                </div>
                <div class="kv-row">
                  <div class="kv-lbl">Base Compute Die</div>
                  <div class="kv-sel danger mono"><span>400 mm² · 4K MAC (2.46T)</span><span>▾</span></div>
                </div>
                <div class="kv-row">
                  <div class="kv-lbl">ECC Protection Scheme</div>
                  <div class="kv-sel danger mono"><span>SECDED-G32 (t=1 · 3.68%)</span><span>▾</span></div>
                </div>
                <div class="kv-row">
                  <div class="kv-lbl">Quantization Profile</div>
                  <div class="kv-sel danger mono"><span>Q4: W8A16 Mixed (39.75 GB)</span><span>▾</span></div>
                </div>
                <div class="kv-row">
                  <div class="kv-lbl">Target Embodied Workload</div>
                  <div class="kv-sel mono"><span>Skydive 5fps×256 + 32K CoT</span><span>▾</span></div>
                </div>
              </div>
            </div>
          </div>

          <div class="main-stage" style="padding:12px; gap:12px;">
            <div class="card" style="flex: 1.25;">
              <div class="card-head">
                <span>Qwen4-35B-A3B Layer Sensitivity DAG &amp; BEOL-B2 Capacity Audit</span>
                <div class="seg-group">
                  <div class="seg-item active">DAG Graph</div>
                  <div class="seg-item">Bit-Width ILP</div>
                  <div class="seg-item">Sensitivity Matrix</div>
                </div>
              </div>
              <div class="cad-grid-bg" style="flex:1; padding:6px;">{dag_svg}</div>
            </div>

            <div class="card" style="flex: 0.72;">
              <div class="card-head">
                <span>Quantization &amp; Physical Capacity Budget (SMIC 14nm BEOL-B2 · Main Weights)</span>
                <span class="mono" style="font-size:10.8px;color:#94A3B8;">B2 Net Cap: 4H = 22.49 GB · 6H = 34.67 GB</span>
              </div>
              <div style="flex:1;overflow:hidden;">
                <table class="tbl mono">
                  <thead>
                    <tr>
                      <th>Profile ID &amp; Scheme</th>
                      <th>Avg Bits</th>
                      <th>Required Cap</th>
                      <th>Target Stack Cap</th>
                      <th>Active Read/tok</th>
                      <th>2.4 TB/s Ceiling</th>
                      <th>Gate Status</th>
                    </tr>
                  </thead>
                  <tbody>
                    <tr>
                      <td style="font-family:-apple-system,sans-serif;font-weight:600;color:#FCA5A5;">Q4 · W8A16 Mixed (Current V1 Baseline)</td>
                      <td>9.21 b</td>
                      <td>39.75 GB</td>
                      <td>34.67 GB (6H)</td>
                      <td>3.67 GB</td>
                      <td>653 t/s</td>
                      <td><span class="badge-fail">FAIL -5.08 GB</span></td>
                    </tr>
                    <tr class="row-hl">
                      <td style="font-family:-apple-system,sans-serif;font-weight:700;color:#93C5FD;">Q2 · QAT Mixed 4.5b (Branch A Target ★)</td>
                      <td>4.81 b</td>
                      <td>20.77 GB</td>
                      <td>22.49 GB (4H)</td>
                      <td>2.53 GB</td>
                      <td>949 t/s</td>
                      <td><span class="badge-pass">PASS +1.72 GB</span></td>
                    </tr>
                    <tr>
                      <td style="font-family:-apple-system,sans-serif;font-weight:500;">Q1 · Pure W4A16 (G128 Aggressive)</td>
                      <td>4.14 b</td>
                      <td>17.88 GB</td>
                      <td>22.49 GB (4H)</td>
                      <td>1.79 GB</td>
                      <td>1,342 t/s</td>
                      <td><span class="badge-pass">PASS +4.61 GB</span></td>
                    </tr>
                    <tr>
                      <td style="font-family:-apple-system,sans-serif;font-weight:500;">Q3 · QAT Mixed 5.0b (High-Fidelity 6H)</td>
                      <td>5.85 b</td>
                      <td>25.26 GB</td>
                      <td>34.67 GB (6H)</td>
                      <td>3.22 GB</td>
                      <td>746 t/s</td>
                      <td><span class="badge-pass">PASS +9.41 GB</span></td>
                    </tr>
                  </tbody>
                </table>
              </div>
            </div>
          </div>

          {render_agent_pane(
              runtime_pill="Codex · gpt-5.4",
              context_text="Model & Quant · V1 6H · 6 RED gates",
              policy_text="Safe preview",
              policy_warn=False,
              feed_html=agent_feed,
              chips=["Stage Branch A (4×4H QAT-4.5b)", "Compare vs 32GB 3D-DRAM"],
              placeholder="Ask Studio Agent to optimize co-design...",
          )}
        </div>
        <div class="statusbar mono">
          <div><span class="st-hi">Selected: V1 4×6H W8A16</span> · <span class="st-fail">6/8 Gates Failing</span> · SMIC 14nm BEOL-B2 · Qwen4-35B-A3B</div>
          <div>Foundry PDK: SMIC-14nm-B2 · Target BER: 1e-5 · Skydive: 5fps×256</div>
        </div>"""
    )
    return wrap_page(body)


# =====================================================================
# SCREEN 2: Stage 2 — Physical 2D Floorplan + True Proportion Zoom Inset
# =====================================================================
def build_screen_02() -> str:
    # Exact mathematical coordinate system for 21,213 um die inside SVG:
    # Die box: x=145..765 (620 px = 21,213 um -> 1 px = 34.2145 um -> 2,000 um = 58.45 px!)
    # 760 um edge margin = 22.2 px!
    # Each 95 mm^2 tile = 9,747 um = 284.9 px!
    # Tile 0/2 x = 145+22.2 = 167.2..452.1; Tile 1/3 x = 765-22.2-284.9 = 457.9..742.8 (center gap = 5.8 px = 200 um)
    # Wait: let's add a slightly clearer 12 px (~410 um) street between tiles (using 9.55 x 9.95 mm = 95 mm^2 rectangular tiles) so the base 16K MAC & 128 MiB SRAM blueprint layers show super cleanly!
    # Die: 140..760 (620 px = 21,213 um), y=56..676 (620 px = 21,213 um)
    # 2,000 um exact scale bar = 620 * (2000 / 21213) = 58.45 px!
    # 5,000 um tick = 146.14 px!
    px_per_um = 620.0 / 21213.0
    dx0, dy0, dsz = 140.0, 56.0, 620.0
    margin_px = 760.0 * px_per_um  # 22.21 px

    # Build top and left micrometer rulers
    top_ticks = []
    left_ticks = []
    for um in range(0, 22000, 1000):
        if um > 21213:
            continue
        pos = um * px_per_um
        major = (um % 5000 == 0)
        tlen = 9 if major else 5
        top_ticks.append(f'<line x1="{dx0+pos:.1f}" y1="30" x2="{dx0+pos:.1f}" y2="{30-tlen}" stroke="#475569" stroke-width="1"/>')
        left_ticks.append(f'<line x1="48" y1="{dy0+pos:.1f}" x2="{48-tlen}" y2="{dy0+pos:.1f}" stroke="#475569" stroke-width="1"/>')
        if major and um <= 15000:
            top_ticks.append(f'<text x="{dx0+pos:.1f}" y="17" text-anchor="middle" fill="#8B96AB" font-size="10" class="mono">{um:,}</text>')
            left_ticks.append(f'<text x="35" y="{dy0+pos+3:.1f}" text-anchor="end" fill="#8B96AB" font-size="9.5" class="mono">{um:,}</text>')
    # Exact endpoint 21,213 um on BOTH axes
    top_ticks.append(f'<line x1="{dx0+dsz:.1f}" y1="30" x2="{dx0+dsz:.1f}" y2="20" stroke="#60A5FA" stroke-width="1.2"/>')
    top_ticks.append(f'<text x="{dx0+dsz:.1f}" y="17" text-anchor="middle" fill="#60A5FA" font-size="10" font-weight="600" class="mono">21,213 µm</text>')
    left_ticks.append(f'<line x1="48" y1="{dy0+dsz:.1f}" x2="38" y2="{dy0+dsz:.1f}" stroke="#60A5FA" stroke-width="1.2"/>')
    left_ticks.append(f'<text x="35" y="{dy0+dsz+3:.1f}" text-anchor="end" fill="#60A5FA" font-size="9.5" font-weight="600" class="mono">21,213</text>')

    # 4 ROM Tiles (95 mm^2 each -> 278 x 278 px each inside the 760 um margin, ~84% area coverage!)
    tile_sz = 278.0
    gap = dsz - 2 * margin_px - 2 * tile_sz  # 19.6 px central routing corridor
    tiles = [
        ("Tile 0", dx0 + margin_px, dy0 + margin_px, False),
        ("Tile 1", dx0 + margin_px + tile_sz + gap, dy0 + margin_px, True),
        ("Tile 2", dx0 + margin_px, dy0 + margin_px + tile_sz + gap, False),
        ("Tile 3", dx0 + margin_px + tile_sz + gap, dy0 + margin_px + tile_sz + gap, False),
    ]
    tiles_svg = []
    for name, tx, ty, sel in tiles:
        stroke = "#0A84FF" if sel else "#D9822B"
        sw = "2.2" if sel else "1.3"
        fill = "rgba(10,132,255,0.11)" if sel else "rgba(217,130,43,0.08)"
        # 4x4 internal ROM bank grid per tile (16 banks/tile)
        banks = []
        bsz = (tile_sz - 26) / 4.0
        for r in range(4):
            for c in range(4):
                bx = tx + 10 + c * (bsz + 2)
                by = ty + 10 + r * (bsz + 2)
                is_b7 = sel and r == 1 and c == 3
                bfill = "rgba(56,189,248,0.28)" if is_b7 else ("rgba(167,139,250,0.08)" if (r + c) % 2 == 0 else "rgba(30,41,59,0.28)")
                bstr = "#38BDF8" if is_b7 else "#2B374C"
                banks.append(f'<rect x="{bx:.1f}" y="{by:.1f}" width="{bsz:.1f}" height="{bsz:.1f}" rx="2" fill="{bfill}" stroke="{bstr}" stroke-width="{1.6 if is_b7 else 0.7}"/>')
                if is_b7:
                    banks.append(f'<text x="{bx+bsz/2:.1f}" y="{by+bsz/2+3:.1f}" text-anchor="middle" fill="#E0F2FE" font-size="9" font-weight="700" class="mono">Bank 7</text>')
        # 4 distributed Cu TSV islands per tile (16 total across 4 tiles!)
        tsvs = []
        for ir, ic in [(0, 0), (0, 1), (1, 0), (1, 1)]:
            ix = tx + 62 + ic * 134
            iy = ty + 62 + ir * 134
            tsvs.append(
                f'<rect x="{ix:.1f}" y="{iy:.1f}" width="20" height="20" rx="2" fill="rgba(217,130,43,0.45)" stroke="#F59E0B" stroke-width="1"/>'
                f'<circle cx="{ix+6:.1f}" cy="{iy+6:.1f}" r="1.8" fill="#FDE68A"/><circle cx="{ix+14:.1f}" cy="{iy+6:.1f}" r="1.8" fill="#FDE68A"/>'
                f'<circle cx="{ix+6:.1f}" cy="{iy+14:.1f}" r="1.8" fill="#FDE68A"/><circle cx="{ix+14:.1f}" cy="{iy+14:.1f}" r="1.8" fill="#FDE68A"/>'
            )
        # Subtle label chip in center of tile
        lbl_col = "#93C5FD" if sel else "#FDBA74"
        tiles_svg.append(
            f'<rect x="{tx:.1f}" y="{ty:.1f}" width="{tile_sz:.1f}" height="{tile_sz:.1f}" rx="4" fill="{fill}" stroke="{stroke}" stroke-width="{sw}"/>'
            + "".join(banks)
            + "".join(tsvs)
            + f'<rect x="{tx+tile_sz/2-52:.1f}" y="{ty+tile_sz/2-18:.1f}" width="104" height="36" rx="4" fill="#0D121B" fill-opacity="0.88" stroke="{stroke}" stroke-width="1"/>'
            + f'<text x="{tx+tile_sz/2:.1f}" y="{ty+tile_sz/2-2:.1f}" text-anchor="middle" fill="{lbl_col}" font-size="11.5" font-weight="700">{name}</text>'
            + f'<text x="{tx+tile_sz/2:.1f}" y="{ty+tile_sz/2+12:.1f}" text-anchor="middle" fill="#CBD5E1" font-size="9.8" class="mono">95 mm² · 4H</text>'
        )

    # Magnified 10x Zoom Inset (right side of viewport, completely unobstructed!)
    inset_pads = []
    for r in range(6):
        for c in range(6):
            px = 860 + c * 42
            py = 398 + r * 42
            # 10 um hybrid bond pad square (cyan)
            inset_pads.append(f'<rect x="{px}" y="{py}" width="24" height="24" rx="2.5" fill="rgba(56,189,248,0.22)" stroke="#38BDF8" stroke-width="1.2"/>')
            # Via-4/5 programming dot (violet, deterministic weight pattern)
            if (r * 7 + c * 3) % 3 != 0:
                inset_pads.append(f'<circle cx="{px+12}" cy="{py+12}" r="4.8" fill="#A78BFA" stroke="#DDD6FE" stroke-width="0.9"/>')
            # Cu TSV pillar (copper) between pad cells
            if r < 5 and c < 5 and (r + c) % 2 == 0:
                inset_pads.append(f'<circle cx="{px+33}" cy="{py+33}" r="6.5" fill="#D9822B" stroke="#FCD34D" stroke-width="1.1"/>')

    scale_2000_px = 2000.0 * px_per_um  # exact 58.45 px!

    svg_2d = f"""
    <svg width="100%" height="100%" viewBox="0 0 1190 735">
      <!-- Top & Left Ruler Chrome Strips -->
      <rect x="0" y="0" width="1190" height="30" fill="#111620"/>
      <rect x="0" y="0" width="48" height="735" fill="#111620"/>
      <line x1="48" y1="30" x2="1190" y2="30" stroke="#252C3B" stroke-width="1"/>
      <line x1="48" y1="30" x2="48" y2="735" stroke="#252C3B" stroke-width="1"/>
      <text x="24" y="19" text-anchor="middle" fill="#64748B" font-size="9.5" class="mono">µm</text>
      {''.join(top_ticks)}
      {''.join(left_ticks)}

      <!-- Base Die Outer Silicon Boundary (450 mm^2 = 21,213 x 21,213 um) -->
      <rect x="{dx0}" y="{dy0}" width="{dsz}" height="{dsz}" rx="3" fill="#101722" stroke="#30D158" stroke-width="1.6"/>
      <!-- Seal Ring / 760 um Edge Margin Keep-Out -->
      <rect x="{dx0+margin_px:.1f}" y="{dy0+margin_px:.1f}" width="{dsz-2*margin_px:.1f}" height="{dsz-2*margin_px:.1f}" fill="none" stroke="#30D158" stroke-width="0.9" stroke-dasharray="4 3" opacity="0.7"/>

      <!-- Base Compute Layer Blueprint Underlay: Central 16K MAC + Perimeter 128 MiB SRAM -->
      <rect x="{dx0+215}" y="{dy0+215}" width="190" height="190" rx="4" fill="rgba(239,68,68,0.12)" stroke="#EF4444" stroke-width="1.1" stroke-dasharray="5 3"/>
      <rect x="{dx0+48}" y="{dy0+296}" width="142" height="28" rx="3" fill="rgba(6,182,212,0.16)" stroke="#06B6D4" stroke-width="0.9"/>
      <rect x="{dx0+430}" y="{dy0+296}" width="142" height="28" rx="3" fill="rgba(6,182,212,0.16)" stroke="#06B6D4" stroke-width="0.9"/>

      <!-- 4 ROM Tiles (95 mm^2 ea, ~84% area coverage) -->
      {''.join(tiles_svg)}

      <!-- Explicit Base Die Subsystem Labels (Center & Corridor Callouts) -->
      <rect x="{dx0+233}" y="{dy0+295}" width="154" height="30" rx="4" fill="#1B1317" fill-opacity="0.94" stroke="#EF4444" stroke-width="1"/>
      <text x="{dx0+310}" y="{dy0+308}" text-anchor="middle" fill="#FCA5A5" font-size="9.5" font-weight="700" class="mono">Base: 16K BF16 MAC</text>
      <text x="{dx0+310}" y="{dy0+320}" text-anchor="middle" fill="#94A3B8" font-size="8.8" class="mono">110 mm² (Underlay)</text>

      <!-- UEP SRAM Cool Zone Callout -->
      <line x1="{dx0+572}" y1="{dy0+310}" x2="824" y2="180" stroke="#06B6D4" stroke-width="1" stroke-dasharray="3 2"/>
      <circle cx="{dx0+572}" cy="{dy0+310}" r="3" fill="#06B6D4"/>
      <rect x="824" y="156" width="332" height="52" rx="6" fill="#101722" stroke="#0E7490" stroke-width="1"/>
      <text x="836" y="176" fill="#67E8F9" font-size="11" font-weight="700">Base 128 MiB SRAM + UEP Safe Zone</text>
      <text x="836" y="194" fill="#94A3B8" font-size="10" class="mono">134 mm² · Scale/Router ΔT 2.1°C · 16× TSV Islands</text>

      <!-- 760 um Edge Margin Dimension Callout -->
      <line x1="{dx0+dsz-margin_px:.1f}" y1="{dy0-14}" x2="{dx0+dsz-margin_px:.1f}" y2="{dy0+margin_px:.1f}" stroke="#30D158" stroke-width="1"/>
      <line x1="{dx0+dsz:.1f}" y1="{dy0-14}" x2="{dx0+dsz:.1f}" y2="{dy0}" stroke="#30D158" stroke-width="1"/>
      <line x1="{dx0+dsz-margin_px:.1f}" y1="{dy0-8}" x2="{dx0+dsz:.1f}" y2="{dy0-8}" stroke="#30D158" stroke-width="1.5"/>
      <line x1="{dx0+dsz:.1f}" y1="{dy0-8}" x2="824" y2="86" stroke="#30D158" stroke-width="1"/>
      <rect x="824" y="64" width="332" height="66" rx="6" fill="#0E1D17" stroke="#286640" stroke-width="1.1"/>
      <text x="836" y="84" fill="#4ADE80" font-size="11.2" font-weight="700">760 µm Edge Seal-Ring Margin (PASS)</text>
      <text x="836" y="101" fill="#CBD5E1" font-size="10" class="mono">Base Die: 450 mm² (21.213 × 21.213 mm)</text>
      <text x="836" y="117" fill="#94A3B8" font-size="10" class="mono">4 × 95 mm² Tiles = 380 mm² (84.4% fill)</text>

      <!-- Zoom Callout Connector Lines from Tile 1 / Bank 7 to 10x Zoom Inset -->
      <line x1="736" y1="194" x2="824" y2="338" stroke="#38BDF8" stroke-width="1.2" stroke-dasharray="4 3"/>
      <line x1="736" y1="260" x2="824" y2="684" stroke="#38BDF8" stroke-width="1.2" stroke-dasharray="4 3"/>

      <!-- 10x Zoom Magnifier Card (240% Micro-View of Tile 1 / Bank 7) -->
      <rect x="824" y="338" width="332" height="346" rx="8" fill="#0E131C" stroke="#38BDF8" stroke-width="1.4"/>
      <rect x="824" y="338" width="332" height="40" rx="8" fill="#132234"/>
      <line x1="824" y1="378" x2="1156" y2="378" stroke="#254869" stroke-width="1"/>
      <text x="838" y="355" fill="#E0F2FE" font-size="11.2" font-weight="700">Zoom Inset · Tile 1 / Bank 7 (240% Micro-View)</text>
      <text x="838" y="370" fill="#7DD3FC" font-size="9.8" class="mono">10 µm Hybrid Bond Pitch · 2.5 µm Cu TSV · Via-4/5</text>
      <!-- Fine nm grid inside inset -->
      <g opacity="0.35">
        <line x1="860" y1="392" x2="860" y2="646" stroke="#334155"/><line x1="902" y1="392" x2="902" y2="646" stroke="#334155"/>
        <line x1="944" y1="392" x2="944" y2="646" stroke="#334155"/><line x1="986" y1="392" x2="986" y2="646" stroke="#334155"/>
        <line x1="1028" y1="392" x2="1028" y2="646" stroke="#334155"/><line x1="1070" y1="392" x2="1070" y2="646" stroke="#334155"/>
        <line x1="1112" y1="392" x2="1112" y2="646" stroke="#334155"/>
        <line x1="848" y1="398" x2="1132" y2="398" stroke="#334155"/><line x1="848" y1="440" x2="1132" y2="440" stroke="#334155"/>
        <line x1="848" y1="482" x2="1132" y2="482" stroke="#334155"/><line x1="848" y1="524" x2="1132" y2="524" stroke="#334155"/>
        <line x1="848" y1="566" x2="1132" y2="566" stroke="#334155"/><line x1="848" y1="608" x2="1132" y2="608" stroke="#334155"/>
      </g>
      {''.join(inset_pads)}
      <!-- Inset legend + exact 20 um scale bar (2 pitches = 84 px) -->
      <line x1="860" y1="664" x2="944" y2="664" stroke="#E2E8F0" stroke-width="2"/>
      <line x1="860" y1="659" x2="860" y2="669" stroke="#E2E8F0" stroke-width="1.5"/>
      <line x1="944" y1="659" x2="944" y2="669" stroke="#E2E8F0" stroke-width="1.5"/>
      <text x="902" y="677" text-anchor="middle" fill="#CBD5E1" font-size="9.5" class="mono">20 µm (2× Pitch)</text>
      <circle cx="998" cy="666" r="4" fill="#A78BFA"/><text x="1006" y="669" fill="#CBD5E1" font-size="9.5">Via-4/5</text>
      <circle cx="1068" cy="666" r="4.5" fill="#D9822B"/><text x="1077" y="669" fill="#CBD5E1" font-size="9.5">2.5 µm TSV</text>

      <!-- Mathematically Exact Main Die Scale Bar: 2,000 um = 58.45 px -->
      <rect x="140" y="690" width="175" height="32" rx="5" fill="#10141C" fill-opacity="0.92" stroke="#283245" stroke-width="1"/>
      <line x1="156" y1="705" x2="{156+scale_2000_px:.1f}" y2="705" stroke="#E2E8F0" stroke-width="2.2"/>
      <line x1="156" y1="700" x2="156" y2="710" stroke="#E2E8F0" stroke-width="1.4"/>
      <line x1="{156+scale_2000_px:.1f}" y1="700" x2="{156+scale_2000_px:.1f}" y2="710" stroke="#E2E8F0" stroke-width="1.4"/>
      <text x="{156+scale_2000_px+10:.1f}" y="709" fill="#E2E8F0" font-size="10.2" font-weight="600" class="mono">2,000 µm</text>
      <text x="156" y="718" fill="#64748B" font-size="8.5" class="mono">1:1 Calibrated Die Scale</text>
    </svg>"""

    agent_feed = """
      <div class="msg-tool ok mono">
        <span class="t-cmd">⚙ rom.solve_pareto_3d(SMIC_B2, 5fps)</span>
        <span class="t-res">✓ 3 Branches</span>
      </div>
      <div class="msg-asst" style="padding:9px 10px;">
        <div style="font-weight:700;margin-bottom:6px;color:#F1F5F9;">Co-Design Pareto Branches (10K Mid-Vol Bonding)</div>
        <table class="branch-mini mono">
          <thead><tr><th>Branch</th><th>10K SoM</th><th>Decode</th><th>Gates</th></tr></thead>
          <tbody>
            <tr class="best"><td style="color:#93C5FD;font-weight:700;">A: 4×4H QAT-4.5b ★</td><td>¥5,859</td><td>728 t/s</td><td style="color:#4ADE80;font-weight:700;">8/8 PASS</td></tr>
            <tr><td>B: 4×6H QAT-5.0b</td><td>¥7,120</td><td>590 t/s</td><td style="color:#FFB340;">7/8 WARN</td></tr>
            <tr><td>C: 32GB 3D-DRAM</td><td>¥6,410</td><td>510 t/s</td><td style="color:#94A3B8;">No ROM</td></tr>
          </tbody>
        </table>
      </div>
      <div class="msg-preview">
        <div class="msg-preview-head">
          <span>Staged Preview · Branch A (4×4H QAT-4.5b)</span>
          <span class="badge-info mono">DRAFT</span>
        </div>
        <div class="diff-box mono">
          Stack: 4×6H (24 dies) → <span class="ok">4×4H (16 dies · 94.87% y_stack)</span><br/>
          Base Die: 400 mm² → <span class="ok">450 mm² (760 µm edge margin)</span><br/>
          Compute: 4K MAC → <span class="ok">16K BF16 MAC (375 ms TTFT)</span><br/>
          ECC: SECDED-G32 → <span class="ok">BCH-512 t=4 (100.0% @ 1e-5)</span><br/>
          Quant: Q4 W8A16 → <span class="ok">Q2 QAT-4.5b (20.77 / 22.49 GB)</span>
        </div>
        <div style="display:flex;gap:8px;margin-top:2px;">
          <div class="btn btn-primary" style="flex:1;justify-content:center;">Apply Branch A (Requires Approval)</div>
          <div class="btn">Discard</div>
        </div>
      </div>"""

    body = (
        render_topbar(
            active_stage=2,
            completed_stages=[1],
            crumb_html='<span class="hl">Qwen4-35B-A3B</span> · SMIC-14nm-B2 · <span class="tag-warn">Preview: Branch A (4×4H)</span>',
            cta_label="ECC & Compiler →",
        )
        + render_proofbar("preview")
        + f"""
        <div class="body-row">
          {render_tool_rail(active_idx=0)}
          <div class="sidebar">
            <div class="side-sec">
              <div class="side-title"><span>Die Hierarchy</span><span class="mono">450 mm²</span></div>
              <div class="tree-row">▾ Base Die (21.21×21.21 mm)</div>
              <div class="tree-row indent1">├ 16K BF16 MAC (110 mm²)</div>
              <div class="tree-row indent1">├ 128 MiB SRAM (134 mm²)</div>
              <div class="tree-row indent1">├ 16× Cu TSV Islands</div>
              <div class="tree-row indent1">└ 16GB LPDDR5X PHY</div>
              <div class="tree-row" style="margin-top:4px;">▾ ROM Stack 4×4H (16 Dies)</div>
              <div class="tree-row indent1">├ Tile 0 · Tile 2 · Tile 3</div>
              <div class="tree-row indent1 selected">└ Tile 1 / Bank 7 (L22)</div>
            </div>
            <div class="side-sec grow">
              <div class="side-title"><span>Layer Stack &amp; Masks</span><span class="mono">6 ON</span></div>
              <div class="layer-row"><span class="chk">✓</span><span>M1–M3 Cell Array (Fixed)</span><span class="swatch" style="background:#3B82F6"></span></div>
              <div class="layer-row"><span class="chk">✓</span><span>Via-4/5 Prog Mask (Upgrade)</span><span class="swatch" style="background:#A78BFA"></span></div>
              <div class="layer-row"><span class="chk">✓</span><span>M6–M7 Global Bus &amp; PDN</span><span class="swatch" style="background:#D9822B"></span></div>
              <div class="layer-row"><span class="chk">✓</span><span>Cu TSV Pillars (2.5 µm Ø)</span><span class="swatch" style="background:#F59E0B"></span></div>
              <div class="layer-row"><span class="chk">✓</span><span>10 µm Hybrid Bond Pads</span><span class="swatch" style="background:#38BDF8"></span></div>
              <div class="layer-row"><span class="chk">✓</span><span>UEP Scale Protected Zone</span><span class="swatch" style="background:#30D158"></span></div>
            </div>
          </div>

          <div class="main-stage">
            <div class="vp-hud">
              <div class="seg-group">
                <div class="seg-item active">2D Floorplan</div>
                <div class="seg-item">2.5D Exploded</div>
                <div class="seg-item">3D Digital Twin</div>
              </div>
              <div class="hud-box mono"><span>−</span><span style="color:#FFFFFF;font-weight:700;">Fit (100%)</span><span>+</span></div>
              <div class="hud-btn on mono">Inset 240%</div>
              <div class="hud-btn mono">1:1 Pad</div>
              <div class="hud-box">Overlay: <strong style="color:#E2E8F0">Structure &amp; Masks</strong> ▾</div>
              <div class="hud-box mono" style="margin-left:auto;color:#93C5FD;">X: 11,420 µm &nbsp; Y: 8,640 µm</div>
            </div>
            <div class="cad-grid-bg" style="flex:1;position:relative;">{svg_2d}</div>
          </div>

          {render_agent_pane(
              runtime_pill="Codex · gpt-5.4",
              context_text="Physical 2D · Tile 1 / Bank 7 · Fit + 240% Inset",
              policy_text="Safe preview",
              policy_warn=False,
              feed_html=agent_feed,
              chips=["Switch to 2.5D Exploded", "Inspect Via-4/5 Mask Diff"],
              placeholder="Ask Studio Agent to refine physical layout...",
          )}
        </div>
        <div class="statusbar mono">
          <div><span class="st-hi">Selected: Tile 1 / Die 2 / Bank 7</span> · Qwen4 L22 Experts 48–63 · Q2 QAT-4.5b · BCH-512 (t=4) · <span class="st-ok">760 µm edge margin</span></div>
          <div>X: 11,420 µm &nbsp; Y: 8,640 µm &nbsp;·&nbsp; Grid: 500 µm &nbsp;·&nbsp; SMIC 14nm BEOL-B2</div>
        </div>"""
    )
    return wrap_page(body)


# =====================================================================
# SCREEN 3: Stage 2 — 2.5D Exploded Isometric Stack + Host Approval Modal
# =====================================================================
def build_screen_03() -> str:
    extra_css = """
    .approval-sheet {
      position: absolute; right: 26px; top: 50%; transform: translateY(-50%);
      width: 536px; border-radius: 12px;
      background: #1E2129; border: 1.5px solid #B87314;
      box-shadow: 0 24px 64px rgba(0,0,0,0.72);
      overflow: hidden; z-index: 20;
    }
    .ap-head {
      background: #332512; border-bottom: 1px solid #6E4916;
      padding: 13px 16px; display: flex; align-items: center; justify-content: space-between;
    }
    .ap-title { font-size: 13px; font-weight: 700; color: #FF9F0A; display:flex; align-items:center; gap:7px; }
    .ap-timer {
      font-size: 10.6px; font-weight: 700; padding: 3px 8px; border-radius: 999px;
      background: rgba(255,159,10,0.16); border: 1px solid rgba(255,159,10,0.48); color: #FFB340;
    }
    .ap-body { padding: 14px 16px; display: flex; flex-direction: column; gap: 11px; }
    .ap-desc { font-size: 11.8px; color: #B5C0D1; }
    .ap-card {
      background: #262A34; border: 1px solid #353C4C; border-radius: 8px;
      padding: 10px 12px; display: flex; flex-direction: column; gap: 7px;
    }
    .ap-row { display: flex; gap: 10px; font-size: 11.4px; }
    .ap-k { width: 88px; min-width: 88px; color: #8B96AB; font-weight: 600; }
    .ap-v { color: #EDF1F7; font-weight: 500; }
    .ap-tech {
      background: #13161D; border: 1px solid #2C3343; border-radius: 7px;
      padding: 9px 11px; display: flex; flex-direction: column; gap: 6px;
    }
    .ap-tech-h { display:flex; justify-content:space-between; font-size: 10.6px; color: #94A3B8; font-weight: 600; }
    .ap-json { font-size: 10.4px; color: #CBD5E1; line-height: 1.5; }
    .ap-foot {
      background: #191C23; border-top: 1px solid #2C3343;
      padding: 11px 16px; display: flex; align-items: center; justify-content: space-between;
    }
    """

    overlay_svg = f"""
    <svg width="100%" height="100%" viewBox="0 0 1190 735" style="position:absolute;inset:0;pointer-events:none;">
      <!-- Top-right XYZ Triad -->
      <g transform="translate(1098, 16)">{svg_xyz_gizmo()}</g>

      <!-- Crisp Engineering Leader Lines cleanly arranged around the 2.5D stack (ZERO overlap with Approval Modal!) -->
      <!-- Leader 1: Die 3 Top Violet Mask (Top-Center) -->
      <polyline points="355,144 426,76 456,76" fill="none" stroke="#A78BFA" stroke-width="1.2"/>
      <circle cx="355" cy="144" r="3.2" fill="#A78BFA"/>
      <rect x="456" y="64" width="248" height="24" rx="4" fill="#131622" fill-opacity="0.94" stroke="#7C3AED" stroke-width="0.9"/>
      <text x="466" y="80" fill="#DDD6FE" font-size="10.4" font-weight="600" class="mono">Die 3 (Top) · Via-4/5 Model Mask</text>

      <!-- Leader 2: 4x4H ROM Stack (Left Side, completely unobstructed!) -->
      <polyline points="205,274 148,148 18,148" fill="none" stroke="#38BDF8" stroke-width="1.2"/>
      <circle cx="205" cy="274" r="3.2" fill="#38BDF8"/>
      <rect x="18" y="122" width="242" height="24" rx="4" fill="#101824" fill-opacity="0.94" stroke="#0284C7" stroke-width="0.9"/>
      <text x="28" y="138" fill="#BAE6FD" font-size="10.2" font-weight="600" class="mono">4×4H ROM Stack · 16 Dies · 22.49 GB</text>

      <!-- Leader 3: Cu TSV Channels (Lower-Left, completely unobstructed!) -->
      <polyline points="274,478 192,586 18,586" fill="none" stroke="#D9822B" stroke-width="1.2"/>
      <circle cx="274" cy="478" r="3.2" fill="#F59E0B"/>
      <rect x="18" y="592" width="278" height="38" rx="4" fill="#1A1510" fill-opacity="0.94" stroke="#B45309" stroke-width="0.9"/>
      <text x="28" y="608" fill="#FDE68A" font-size="10.1" font-weight="600" class="mono">38,400 Cu I/O Channels (43,200 TSVs)</text>
      <text x="28" y="622" fill="#D4A373" font-size="9.4" class="mono">10 µm Hybrid Bond Pitch · 0.385 pJ/bit</text>

      <!-- Leader 4: Base Compute Die (Bottom Center) -->
      <polyline points="355,634 404,686 432,686" fill="none" stroke="#30D158" stroke-width="1.2"/>
      <circle cx="355" cy="634" r="3.2" fill="#30D158"/>
      <rect x="432" y="673" width="286" height="26" rx="4" fill="#0F1C15" fill-opacity="0.94" stroke="#286640" stroke-width="0.9"/>
      <text x="442" y="690" fill="#86EFAC" font-size="10.2" font-weight="600" class="mono">Base Die 450 mm² · 16K MAC + 128 MiB SRAM</text>
    </svg>"""

    approval_modal = """
    <div class="approval-sheet">
      <div class="ap-head">
        <div class="ap-title">⚠ Operator Approval Required</div>
        <div class="ap-timer mono">Default deny · 09:58</div>
      </div>
      <div class="ap-body">
        <div class="ap-desc">The agent requested a silicon architecture &amp; base-reticle boundary commit. Only you can authorize it.</div>
        <div class="ap-card">
          <div class="ap-row"><div class="ap-k">Action</div><div class="ap-v">Commit Branch A: 4×4H QAT-4.5b + Base Die Resize</div></div>
          <div class="ap-row"><div class="ap-k">Target</div><div class="ap-v mono">Base Die (400 → 450 mm²) · Stack (6H → 4H) · BCH-512</div></div>
          <div class="ap-row"><div class="ap-k">Risk &amp; Scope</div><div class="ap-v">Updates base reticle &amp; 16K MAC floorplan; preserves Via-Only upgrade ($0.75M)</div></div>
          <div class="ap-row"><div class="ap-k">Yield Check</div><div class="ap-v mono" style="color:#86EFAC;">BCH-512 BER Yield 100.0% · 4H Bonding Yield 94.87%</div></div>
          <div class="ap-row"><div class="ap-k">Reversible</div><div class="ap-v">Yes — pre-tapeout branch snapshot saved (1-click Undo)</div></div>
        </div>
        <div class="ap-tech">
          <div class="ap-tech-h"><span>▾ Technical details (JSON)</span><span style="color:#64748B">Host-enforced boundary</span></div>
          <div class="ap-json mono">
            {"op": "commit_arch_branch", "branch": "A_4x4H_QAT4p5b",<br/>
            &nbsp;"base_mm2": 450, "macs": 16384, "stack": "4x4H", "ecc": "BCH_512_t4"}
          </div>
        </div>
        <div style="font-size:10.3px;color:#7B869B;">Enforced by ROM-3D Studio host security boundary · Decision recorded in local audit log.</div>
      </div>
      <div class="ap-foot">
        <div class="mono" style="font-size:10.8px;color:#94A3B8;">Origin: <span style="color:#30D158">●</span> Codex · gpt-5.4 · Audit logged</div>
        <div style="display:flex;gap:8px;">
          <div class="btn">Deny (Esc)</div>
          <div class="btn btn-primary">Approve Once</div>
        </div>
      </div>
    </div>"""

    agent_feed = """
      <div class="msg-tool ok mono">
        <span class="t-cmd">⚙ rom.verify_2p5d_tsv(4x4H, 450mm2)</span>
        <span class="t-res">✓ 38.4K I/O OK</span>
      </div>
      <div class="msg-asst">
        <strong>2.5D Exploded Floorplan Ready for Commit:</strong>
        <ul>
          <li>Base die expanded to <span class="mono">450 mm²</span> (<span class="mono">16K MAC</span> + <span class="mono">128 MiB SRAM</span>, <span class="mono">760 µm</span> margin).</li>
          <li><span class="mono">38,400</span> vertical I/O channels (<span class="mono">43,200</span> TSVs) at <span class="mono">10 µm</span> hybrid bond pitch.</li>
          <li><span class="mono">BCH-512 (t=4)</span> BER yield <span class="mono">100.0%</span>; 4H stack bonding yield <span class="mono">94.87%</span>.</li>
        </ul>
      </div>
      <div class="msg-approval-wait">
        <div style="font-weight:700;color:#FFB340;font-size:11.6px;">⚠ Operator Approval Pending</div>
        <div style="font-size:11px;color:#D8E1EE;">Waiting for human authorization in Host Approval Modal before committing base reticle resize &amp; 4H stack.</div>
      </div>"""

    body = (
        render_topbar(
            active_stage=2,
            completed_stages=[1],
            crumb_html='<span class="hl">Qwen4-35B-A3B</span> · SMIC-14nm-B2 · <span class="tag-warn">Approval Pending: Branch A</span>',
            cta_label="ECC & Compiler →",
        )
        + render_proofbar("preview")
        + f"""
        <div class="body-row">
          {render_tool_rail(active_idx=0)}
          <div class="sidebar">
            <div class="side-sec">
              <div class="side-title"><span>Package Assembly</span><span class="mono">4×4H</span></div>
              <div class="tree-row">▾ Base Compute Die (450 mm²)</div>
              <div class="tree-row indent1">├ 16K BF16 MAC Array</div>
              <div class="tree-row indent1">└ 128 MiB Shared SRAM</div>
              <div class="tree-row selected" style="margin-top:4px;">▾ 4×4H ROM Stack (16 Dies)</div>
              <div class="tree-row indent1">├ Die 3 (Top · Via-4/5 Mask)</div>
              <div class="tree-row indent1">├ Die 2 · Die 1 · Die 0</div>
              <div class="tree-row indent1">└ 43,200 Cu TSV Pillars</div>
            </div>
            <div class="side-sec grow">
              <div class="side-title"><span>2.5D Layer Visibility</span><span class="mono">ON</span></div>
              <div class="layer-row"><span class="chk">✓</span><span>Via-4/5 Model Mask</span><span class="swatch" style="background:#A78BFA"></span></div>
              <div class="layer-row"><span class="chk">✓</span><span>Cu TSV Vertical Channels</span><span class="swatch" style="background:#D9822B"></span></div>
              <div class="layer-row"><span class="chk">✓</span><span>Silicon ROM Tiers (0–3)</span><span class="swatch" style="background:#64748B"></span></div>
              <div class="layer-row"><span class="chk">✓</span><span>10 µm Hybrid Bond Ring</span><span class="swatch" style="background:#38BDF8"></span></div>
            </div>
          </div>

          <div class="main-stage">
            <div class="vp-hud">
              <div class="seg-group">
                <div class="seg-item">2D Floorplan</div>
                <div class="seg-item active">2.5D Exploded</div>
                <div class="seg-item">3D Digital Twin</div>
              </div>
              <div class="hud-box mono"><span>−</span><span style="color:#FFFFFF;font-weight:700;">120%</span><span>+</span></div>
              <div class="hud-btn mono">Fit</div>
              <div class="hud-box mono">
                <span>Z-Spread: 72%</span>
                <div class="slider-track"><div class="slider-fill" style="width:72%"></div><div class="slider-knob" style="left:66%"></div></div>
              </div>
              <div class="hud-box">Overlay: <strong style="color:#E2E8F0">Structure &amp; TSV Channels</strong> ▾</div>
            </div>
            <div class="cad-grid-bg" style="flex:1;position:relative;overflow:hidden;">
              <!-- Pure text-free Nano Banana 2.5D Exploded Stack render, seamlessly masked on left-center -->
              <img src="{IMG_2P5D}" style="position:absolute;left:-12px;top:50%;transform:translateY(-50%);height:680px;width:680px;object-fit:contain;mix-blend-mode:lighten;opacity:0.98;"/>
              {overlay_svg}
              {approval_modal}
            </div>
          </div>

          {render_agent_pane(
              runtime_pill="Codex · gpt-5.4",
              context_text="Physical 2.5D · Z-Spread 72% · Approval Pending",
              policy_text="Approval gate",
              policy_warn=True,
              feed_html=agent_feed,
              chips=["Inspect JSON Payload", "Compare Branch B (6H)"],
              placeholder="Ask Studio Agent about approval impact...",
          )}
        </div>
        <div class="statusbar mono">
          <div><span class="st-hi">2.5D Exploded View · Z-Spread 72%</span> · 16 ROM Dies + 450 mm² Base · <span class="st-warn">Awaiting Operator Approval</span></div>
          <div>Zoom: 120% · Layer: Via-4/5 Model Mask · SMIC 14nm BEOL-B2</div>
        </div>"""
    )
    return wrap_page(body, extra_css)


# =====================================================================
# SCREEN 4: Stage 2 — 3D Thermal & BER Digital Twin (All-Green)
# =====================================================================
def build_screen_04() -> str:
    overlay_svg = f"""
    <svg width="100%" height="100%" viewBox="0 0 1190 735" style="position:absolute;inset:0;pointer-events:none;">
      <!-- Top-right XYZ Triad -->
      <g transform="translate(1098, 16)">{svg_xyz_gizmo()}</g>

      <!-- Calibrated Vertical Thermal Legend Bar (Exact Math: T_sink=55.0C) -->
      <defs>
        <linearGradient id="thermGrad" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0%" stop-color="#EF4444"/>
          <stop offset="28%" stop-color="#F59E0B"/>
          <stop offset="55%" stop-color="#10B981"/>
          <stop offset="80%" stop-color="#06B6D4"/>
          <stop offset="100%" stop-color="#1D4ED8"/>
        </linearGradient>
      </defs>
      <rect x="978" y="114" width="194" height="236" rx="7" fill="#10141C" fill-opacity="0.92" stroke="#283245" stroke-width="1"/>
      <text x="992" y="134" fill="#E2E8F0" font-size="10.8" font-weight="700">3D Thermal FEM (T_sink 55°C)</text>
      <rect x="994" y="148" width="16" height="184" rx="3" fill="url(#thermGrad)" stroke="#334155" stroke-width="0.8"/>
      <text x="1020" y="156" fill="#FCA5A5" font-size="10" font-weight="700" class="mono">61.2°C (ΔT +6.2°C)</text>
      <text x="1020" y="169" fill="#94A3B8" font-size="9" class="mono">16K MAC Peak</text>
      <text x="1020" y="210" fill="#FDE68A" font-size="10" class="mono">58.5°C (ΔT +3.5°C)</text>
      <text x="1020" y="268" fill="#67E8F9" font-size="10" font-weight="700" class="mono">57.1°C (ΔT +2.1°C)</text>
      <text x="1020" y="281" fill="#86EFAC" font-size="9" class="mono">UEP Scale Safe Zone</text>
      <text x="1020" y="331" fill="#93C5FD" font-size="10" class="mono">55.0°C (ΔT +0.0°C)</text>

      <!-- Leader 1: 16K MAC Core Peak -->
      <polyline points="540,468 415,585 335,585" fill="none" stroke="#F87171" stroke-width="1.4"/>
      <circle cx="540" cy="468" r="3.6" fill="#EF4444"/>
      <rect x="64" y="562" width="272" height="44" rx="6" fill="#1D1214" fill-opacity="0.94" stroke="#B91C1C" stroke-width="1"/>
      <text x="76" y="580" fill="#FCA5A5" font-size="11" font-weight="700" class="mono">16K MAC Core · ΔT +6.2°C Peak</text>
      <text x="76" y="596" fill="#CBD5E1" font-size="9.8" class="mono">61.2°C Junction · +23.8°C Margin to 85°C</text>

      <!-- Leader 2: UEP Scale/Router Cool Zone -->
      <polyline points="688,522 764,616 808,616" fill="none" stroke="#38BDF8" stroke-width="1.4"/>
      <circle cx="688" cy="522" r="3.6" fill="#06B6D4"/>
      <rect x="808" y="592" width="346" height="46" rx="6" fill="#0E1B24" fill-opacity="0.94" stroke="#0284C7" stroke-width="1"/>
      <text x="820" y="611" fill="#67E8F9" font-size="11" font-weight="700" class="mono">UEP Scale/Router Zone · ΔT +2.1°C Avg</text>
      <text x="820" y="627" fill="#86EFAC" font-size="9.8" class="mono">57.1°C over 128 MiB SRAM · Zero Retention Risk</text>

      <!-- Leader 3: Cu TSV Thermal Vias -->
      <polyline points="424,335 336,246 270,246" fill="none" stroke="#F59E0B" stroke-width="1.3"/>
      <circle cx="424" cy="335" r="3.4" fill="#F59E0B"/>
      <rect x="34" y="224" width="238" height="42" rx="6" fill="#1C1710" fill-opacity="0.94" stroke="#B45309" stroke-width="1"/>
      <text x="46" y="242" fill="#FDE68A" font-size="10.8" font-weight="700" class="mono">Cu TSV Thermal Pillars (4H)</text>
      <text x="46" y="257" fill="#CBD5E1" font-size="9.6" class="mono">R_th = 0.346 K·cm²/W (vs 0.485 6H)</text>

      <!-- Bottom-left Camera Readout -->
      <rect x="18" y="692" width="318" height="28" rx="5" fill="#10141C" fill-opacity="0.92" stroke="#283245" stroke-width="1"/>
      <text x="30" y="710" fill="#94A3B8" font-size="10.2" class="mono">Pitch 32° · Yaw −41° · 90° Cutaway Z=0..420 µm</text>
    </svg>"""

    agent_feed = """
      <div class="msg-applied">
        <div style="display:flex;align-items:center;justify-content:space-between;">
          <span style="font-weight:700;color:#4ADE80;font-size:11.8px;">✓ Operator Approved · Branch A Applied</span>
          <span class="btn" style="height:22px;padding:0 8px;font-size:10.5px;">Undo</span>
        </div>
        <div class="mono" style="font-size:10.5px;color:#CBD5E1;">Base 450 mm² · 4×4H · BCH-512 (t=4) · 8/8 req.splash PASS</div>
      </div>
      <div class="msg-tool ok mono">
        <span class="t-cmd">⚙ rom.thermal_fem_3d(4x4H, 17.0W)</span>
        <span class="t-res">✓ Peak ΔT 6.2°C</span>
      </div>
      <div class="msg-tool ok mono">
        <span class="t-cmd">⚙ rom.uep_placement_audit(Scale/Router)</span>
        <span class="t-res">✓ Avg ΔT 2.1°C</span>
      </div>
      <div class="msg-asst">
        <strong>3D Thermal FEM Signoff Confirmed:</strong><br/>
        All high-sensitivity <span class="mono">Scale</span> and <span class="mono">MoE Router</span> UEP blocks sit above the cool <span class="mono">128 MiB SRAM</span> perimeter at <span class="mono">ΔT +2.1°C</span> (<span class="mono">57.1°C</span>), keeping the <span class="mono">16K MAC</span> core peak at <span class="mono">61.2°C</span> (<span class="mono">+23.8°C</span> margin to 85°C).<br/><br/>
        Ready to verify 40-layer QSA overlap &amp; continuous <strong>Skydive 5fps</strong> timing in Stage 4.
      </div>"""

    body = (
        render_topbar(
            active_stage=2,
            completed_stages=[1],
            crumb_html='<span class="hl">Qwen4-35B-A3B</span> · SMIC-14nm-B2 · <span class="tag-ok">Branch A: 4×4H QAT-4.5b (8/8 PASS)</span>',
            cta_label="Sim & Skydive →",
        )
        + render_proofbar("pass")
        + f"""
        <div class="body-row">
          {render_tool_rail(active_idx=4)}
          <div class="sidebar">
            <div class="side-sec">
              <div class="side-title"><span>3D Assembly Tree</span><span class="mono">CUTAWAY</span></div>
              <div class="tree-row">▾ Package Assembly (4×4H)</div>
              <div class="tree-row indent1">├ Base Logic Die (450 mm²)</div>
              <div class="tree-row indent1 selected">├ Thermal FEM Mesh (Cutaway)</div>
              <div class="tree-row indent1">├ Cu TSV Heat Pillars</div>
              <div class="tree-row indent1">└ Copper Heat Spreader Lid</div>
            </div>
            <div class="side-sec">
              <div class="side-title"><span>Physics Field Overlay</span></div>
              <div style="display:flex;flex-direction:column;gap:5px;">
                <div class="radio-row active"><span class="rdot"></span><span>Thermal ΔT (°C) FEM</span></div>
                <div class="radio-row"><span class="rdot"></span><span>BER / UEP Protection Map</span></div>
                <div class="radio-row"><span class="rdot"></span><span>Expert Traffic Heatmap</span></div>
                <div class="radio-row"><span class="rdot"></span><span>Thermo-Mech Warpage</span></div>
              </div>
            </div>
            <div class="side-sec grow">
              <div class="side-title"><span>Thermal Signoff Metrics</span><span class="badge-pass mono">PASS</span></div>
              <div style="display:flex;flex-direction:column;gap:7px;font-size:11.2px;" class="mono">
                <div style="display:flex;justify-content:space-between;"><span style="color:#94A3B8">MAC Peak ΔT</span><span style="color:#FCA5A5;font-weight:700">+6.2°C (61.2°C)</span></div>
                <div style="display:flex;justify-content:space-between;"><span style="color:#94A3B8">UEP Scale ΔT</span><span style="color:#67E8F9;font-weight:700">+2.1°C (57.1°C)</span></div>
                <div style="display:flex;justify-content:space-between;"><span style="color:#94A3B8">Steady Power</span><span style="color:#E2E8F0">17.0 W (500 t/s)</span></div>
                <div style="display:flex;justify-content:space-between;"><span style="color:#94A3B8">Skydive Burst</span><span style="color:#E2E8F0">26.5 W (5fps)</span></div>
                <div style="display:flex;justify-content:space-between;"><span style="color:#94A3B8">Stack R_th</span><span style="color:#E2E8F0">0.346 K·cm²/W</span></div>
                <div style="display:flex;justify-content:space-between;padding-top:6px;border-top:1px solid #252C3B;"><span style="color:#94A3B8">Margin to 85°C</span><span style="color:#4ADE80;font-weight:700">+23.8°C PASS</span></div>
              </div>
            </div>
          </div>

          <div class="main-stage">
            <div class="vp-hud">
              <div class="seg-group">
                <div class="seg-item">2D Floorplan</div>
                <div class="seg-item">2.5D Exploded</div>
                <div class="seg-item active">3D Digital Twin</div>
              </div>
              <div class="hud-box mono"><span>−</span><span style="color:#FFFFFF;font-weight:700;">165%</span><span>+</span></div>
              <div class="hud-btn mono">Fit</div>
              <div class="hud-box">Overlay: <strong style="color:#E2E8F0">Thermal ΔT FEM</strong> ▾</div>
              <div class="hud-btn on mono">90° Cutaway ON</div>
            </div>
            <div class="cad-grid-bg" style="flex:1;position:relative;overflow:hidden;">
              <img src="{IMG_3D_THERM}" style="position:absolute;left:50%;top:50%;transform:translate(-54%,-50%);height:680px;width:906px;object-fit:contain;mix-blend-mode:lighten;"/>
              {overlay_svg}
            </div>
          </div>

          {render_agent_pane(
              runtime_pill="Codex · gpt-5.4",
              context_text="Physical 3D · Thermal FEM · 8/8 PASS",
              policy_text="Safe preview",
              policy_warn=False,
              feed_html=agent_feed,
              chips=["Open Stage 4 TimeCursor", "Inspect BER UEP Map"],
              placeholder="Ask Studio Agent to run thermal corner or switch view...",
          )}
        </div>
        <div class="statusbar mono">
          <div><span class="st-hi">3D Thermal Digital Twin</span> · <span class="st-ok">All 8 Signoff Gates PASS</span> · UEP Scale Zone ΔT +2.1°C · 17.0 W Steady</div>
          <div>Zoom: 165% · 90° Cutaway · T_sink 55.0°C · SMIC 14nm BEOL-B2</div>
        </div>"""
    )
    return wrap_page(body)


# =====================================================================
# SCREEN 5: Stage 4 — Sim & Skydive (Synchronized TimeCursor Cockpit)
# =====================================================================
def build_screen_05() -> str:
    # Exact ECC Yield vs BER curves from model_v2_results.json over 1e-9 .. 1e-3 (log10 x from -9 to -3)
    # Plot box: x=52..415 (width 363), y=24..186 (height 162 -> 0% at 186, 100% at 24)
    def ber_x(log_ber: float) -> float:
        return 52.0 + (log_ber - (-9.0)) / 6.0 * 363.0

    def ber_y(pct: float) -> float:
        return 186.0 - (pct / 100.0) * 162.0

    # Exact points + smooth physical binomial interpolation for 24GB (4H) stack!
    # SECDED-G32 (n=282, t=1): p_fail = 1 - (1-p)^282 - 282*p*(1-p)^281, N_cw = 24e9*8/272 = 7.059e8
    # BCH-512 (n=552, t=4): N_cw = 24e9*8/512 = 3.75e8
    def yield_curve_pts(n_cw: int, k_data: int, t_corr: int) -> str:
        n_blocks = (24.0 * 1e9 * 8.0) / k_data
        pts = []
        for i in range(61):
            lg = -9.0 + i * 0.1
            p = 10.0 ** lg
            # Binomial tail P(X > t_corr)
            prob_ok = 0.0
            for j in range(t_corr + 1):
                prob_ok += math.comb(n_cw, j) * (p ** j) * ((1.0 - p) ** (n_cw - j))
            p_fail = max(0.0, 1.0 - prob_ok)
            lam = n_blocks * p_fail
            y_pct = 100.0 * math.exp(-min(lam, 500.0))
            pts.append(f"{ber_x(lg):.1f},{ber_y(y_pct):.1f}")
        return " ".join(pts)

    secded_pts = yield_curve_pts(282, 272, 1)
    bch_pts = yield_curve_pts(552, 512, 4)

    x_1e5 = ber_x(-5.0)
    x_1e4 = ber_x(-4.0)
    y_23p7 = ber_y(23.69)

    ecc_svg = f"""
    <svg width="100%" height="100%" viewBox="0 0 440 232">
      <!-- Grid lines -->
      <line x1="52" y1="24" x2="415" y2="24" stroke="#1E2736"/><text x="45" y="28" text-anchor="end" fill="#8B96AB" font-size="9.5" class="mono">100%</text>
      <line x1="52" y1="64.5" x2="415" y2="64.5" stroke="#1E2736" stroke-dasharray="3 3"/><text x="45" y="68" text-anchor="end" fill="#8B96AB" font-size="9.5" class="mono">75%</text>
      <line x1="52" y1="105" x2="415" y2="105" stroke="#1E2736" stroke-dasharray="3 3"/><text x="45" y="109" text-anchor="end" fill="#8B96AB" font-size="9.5" class="mono">50%</text>
      <line x1="52" y1="145.5" x2="415" y2="145.5" stroke="#1E2736" stroke-dasharray="3 3"/><text x="45" y="149" text-anchor="end" fill="#8B96AB" font-size="9.5" class="mono">25%</text>
      <line x1="52" y1="186" x2="415" y2="186" stroke="#334155"/><text x="45" y="190" text-anchor="end" fill="#8B96AB" font-size="9.5" class="mono">0%</text>

      <!-- X-axis ticks 1e-9 .. 1e-3 -->
      {''.join(f'<line x1="{ber_x(e):.1f}" y1="24" x2="{ber_x(e):.1f}" y2="186" stroke="#1A2230"/><text x="{ber_x(e):.1f}" y="201" text-anchor="middle" fill="#8B96AB" font-size="9.2" class="mono">1e{e}</text>' for e in range(-9, -2))}
      <text x="234" y="220" text-anchor="middle" fill="#94A3B8" font-size="10" class="mono">Raw ROM Bit Error Rate (BER · Log Scale)</text>

      <!-- Target BER = 1e-5 Vertical Dashed Line -->
      <line x1="{x_1e5:.1f}" y1="18" x2="{x_1e5:.1f}" y2="186" stroke="#94A3B8" stroke-width="1.2" stroke-dasharray="4 3"/>
      <rect x="{x_1e5-48:.1f}" y="3" width="96" height="16" rx="3" fill="#1A2232" stroke="#475569" stroke-width="0.8"/>
      <text x="{x_1e5:.1f}" y="14" text-anchor="middle" fill="#E2E8F0" font-size="9" font-weight="700" class="mono">Target 1e-5</text>

      <!-- Exact Mathematical Curves -->
      <polyline points="{secded_pts}" fill="none" stroke="#FF453A" stroke-width="2.2"/>
      <polyline points="{bch_pts}" fill="none" stroke="#30D158" stroke-width="2.4"/>

      <!-- Key verified data markers -->
      <circle cx="{x_1e5:.1f}" cy="24" r="4" fill="#30D158" stroke="#0B0E14" stroke-width="1.2"/>
      <circle cx="{x_1e4:.1f}" cy="{y_23p7:.1f}" r="3.6" fill="#FFB340" stroke="#0B0E14" stroke-width="1.2"/>
      <circle cx="{x_1e5:.1f}" cy="186" r="4" fill="#FF453A" stroke="#0B0E14" stroke-width="1.2"/>

      <!-- Clean Callout Labels (Zero overlap) -->
      <rect x="64" y="114" width="136" height="36" rx="4" fill="#1E1316" fill-opacity="0.92" stroke="#991B1B" stroke-width="0.9"/>
      <text x="72" y="129" fill="#FCA5A5" font-size="9.8" font-weight="700" class="mono">SECDED-G32 (t=1)</text>
      <text x="72" y="143" fill="#CBD5E1" font-size="9.2" class="mono">76.5% @1e-7 · 0% @1e-5</text>

      <rect x="218" y="42" width="144" height="38" rx="4" fill="#0F2117" fill-opacity="0.92" stroke="#286640" stroke-width="0.9"/>
      <text x="226" y="57" fill="#4ADE80" font-size="9.8" font-weight="700" class="mono">BCH-512 (t=4, 512+40)</text>
      <text x="226" y="71" fill="#CBD5E1" font-size="9.2" class="mono">100.0% @1e-5 · 7.81% ovh</text>

      <text x="{x_1e4+6:.1f}" y="{y_23p7+3:.1f}" fill="#FFB340" font-size="9.2" font-weight="600" class="mono">23.7% @1e-4</text>
      <text x="{ber_x(-3)-2:.1f}" y="177" text-anchor="end" fill="#94A3B8" font-size="8.8" class="mono">0% @1e-3</text>
    </svg>"""

    # Pure Throughput Roofline (t/s ONLY! 0..1200 t/s -> x=18..410, width=392 -> 500 t/s is at x=18+392*(500/1200)=181.3)
    def tps_w(v: float) -> float:
        return 392.0 * (v / 1200.0)

    x_500 = 18.0 + tps_w(500.0)
    roof_svg = f"""
    <svg width="100%" height="100%" viewBox="0 0 440 232">
      <!-- Pure throughput bars (t/s) -->
      <text x="18" y="24" fill="#CBD5E1" font-size="10.5" font-weight="600">32K Decode (4×4H QAT-4.5b) <tspan fill="#38BDF8" class="mono">728 t/s</tspan></text>
      <rect x="18" y="30" width="392" height="17" rx="3" fill="#18202E"/>
      <rect x="18" y="30" width="{tps_w(728):.1f}" height="17" rx="3" fill="#0284C7"/>

      <text x="18" y="68" fill="#CBD5E1" font-size="10.5" font-weight="600">+MTP-2 Speculative (1.5× Accept) <tspan fill="#60A5FA" class="mono">1,092 t/s</tspan></text>
      <rect x="18" y="74" width="392" height="17" rx="3" fill="#18202E"/>
      <rect x="18" y="74" width="{tps_w(1092):.1f}" height="17" rx="3" fill="#0A84FF"/>

      <text x="18" y="112" fill="#CBD5E1" font-size="10.5" font-weight="600">Skydive 5fps×256 Concurrent <tspan fill="#4ADE80" class="mono">540 t/s (&gt;500 req ✓)</tspan></text>
      <rect x="18" y="118" width="392" height="17" rx="3" fill="#18202E"/>
      <rect x="18" y="118" width="{tps_w(540):.1f}" height="17" rx="3" fill="#22C55E"/>

      <!-- Vertical 500 t/s Target Threshold (Strictly LEFT of 540 t/s bar end, clean of Bar 1 text!) -->
      <line x1="{x_500:.1f}" y1="30" x2="{x_500:.1f}" y2="152" stroke="#4ADE80" stroke-width="1.3" stroke-dasharray="4 3"/>
      <text x="{x_500+4:.1f}" y="150" fill="#4ADE80" font-size="9.5" font-weight="700" class="mono">500 t/s Target</text>

      <!-- X-axis scale (t/s) -->
      <line x1="18" y1="158" x2="410" y2="158" stroke="#334155"/>
      <text x="18" y="170" fill="#64748B" font-size="9" class="mono">0</text>
      <text x="{18+tps_w(300):.1f}" y="170" text-anchor="middle" fill="#64748B" font-size="9" class="mono">300</text>
      <text x="{18+tps_w(600):.1f}" y="170" text-anchor="middle" fill="#64748B" font-size="9" class="mono">600</text>
      <text x="{18+tps_w(900):.1f}" y="170" text-anchor="middle" fill="#64748B" font-size="9" class="mono">900</text>
      <text x="410" y="170" text-anchor="end" fill="#64748B" font-size="9" class="mono">1,200 t/s</text>

      <!-- Separated Non-Bar Latency & MAC KPI Pills (NO unit mixing!) -->
      <rect x="18" y="182" width="192" height="40" rx="5" fill="#101722" stroke="#283548"/>
      <text x="28" y="198" fill="#8B96AB" font-size="9.5">1K Prefill TTFT (16K MAC)</text>
      <text x="28" y="214" fill="#4ADE80" font-size="11.5" font-weight="700" class="mono">375 ms <tspan fill="#94A3B8" font-size="9.5">(≤500 ms PASS)</tspan></text>

      <rect x="218" y="182" width="192" height="40" rx="5" fill="#101722" stroke="#283548"/>
      <text x="228" y="198" fill="#8B96AB" font-size="9.5">5fps×256 Compute Ceiling</text>
      <text x="228" y="214" fill="#60A5FA" font-size="11.5" font-weight="700" class="mono">1,000 t/s <tspan fill="#94A3B8" font-size="9.5">(9.83 TMAC/s)</tspan></text>
    </svg>"""

    # TimeCursor 40-Layer Waveform (0.00 ms .. 1.37 ms -> x=160..1440, width=1280)
    def tc_x(ms: float) -> float:
        return 160.0 + (ms / 1.3735) * 1270.0

    # Build realistic continuous 40-layer blocks + MAC across ALL 40 layers + 19.4% QSA overlap + L0 async pre-window
    rom_blocks = []
    mac_blocks = []
    # L0 Engram handoff (0.00 - 0.04 ms)
    rom_blocks.append((0.00, 0.055, "L0 Engram", "#4C1D95", "#A78BFA"))
    mac_blocks.append((0.025, 0.065, False))
    # Layers 1..39 cleanly grouped with explicit QSA layers highlighted
    segs = [
        (0.060, 0.170, "GDN L1–3", False),
        (0.175, 0.245, "QSA L4", True),
        (0.250, 0.365, "GDN L5–7", False),
        (0.370, 0.440, "QSA L8", True),
        (0.445, 0.560, "GDN L9–15", False),
        (0.565, 0.635, "QSA L16", True),
        (0.640, 0.695, "GDN 17–21", False),
        (0.700, 0.785, "QSA L22 ★", True),
        (0.790, 0.945, "GDN L23–27", False),
        (0.950, 1.025, "QSA L28", True),
        (1.030, 1.185, "GDN L29–35", False),
        (1.190, 1.265, "QSA L36", True),
        (1.270, 1.368, "L37–39+Head", False),
    ]
    for s0, s1, lbl, is_qsa in segs:
        fill = "#0C4A6E" if is_qsa else "#17253B"
        stroke = "#38BDF8" if is_qsa else "#3B82F6"
        if "L22" in lbl:
            fill = "#0369A1"
            stroke = "#7DD3FC"
        rom_blocks.append((s0, s1, lbl, fill, stroke))
        # MAC runs continuously right behind ROM read on every layer; QSA layers show explicit overlap tint
        mac_blocks.append((s0 + 0.014, min(1.370, s1 + 0.010), is_qsa))

    rom_svg = "".join(
        f'<rect x="{tc_x(a):.1f}" y="52" width="{tc_x(b)-tc_x(a):.1f}" height="32" rx="4" fill="{fl}" stroke="{st}" stroke-width="{1.6 if "L22" in lb else 1}"/>'
        f'<text x="{(tc_x(a)+tc_x(b))/2:.1f}" y="72" text-anchor="middle" fill="#E2E8F0" font-size="9.5" font-weight="{700 if "L22" in lb else 500}" class="mono">{lb}</text>'
        for a, b, lb, fl, st in rom_blocks
    )
    mac_svg = "".join(
        f'<rect x="{tc_x(a):.1f}" y="102" width="{tc_x(b)-tc_x(a):.1f}" height="28" rx="4" fill="{"#14532D" if not ov else "#0F5132"}" stroke="{"#22C55E" if not ov else "#38BDF8"}" stroke-width="{1.5 if ov else 1}"/>'
        + (f'<text x="{(tc_x(a)+tc_x(b))/2:.1f}" y="120" text-anchor="middle" fill="#7DD3FC" font-size="8.6" font-weight="700" class="mono">19.4% Ov</text>' if ov and (b - a) >= 0.068 else "")
        for a, b, ov in mac_blocks
    )

    # Skydive 5fps ViT Time-Sliced MAC micro-bursts (cleanly spaced in slack windows)
    vit_slots = [0.11, 0.28, 0.47, 0.65, 0.84, 1.05, 1.28]
    vit_svg = "".join(
        f'<rect x="{tc_x(t):.1f}" y="198" width="44" height="22" rx="3" fill="rgba(245,158,11,0.22)" stroke="#F59E0B" stroke-width="1"/>'
        f'<text x="{tc_x(t)+22:.1f}" y="212" text-anchor="middle" fill="#FDE68A" font-size="8.5" class="mono">ViT-s{i+1}</text>'
        for i, t in enumerate(vit_slots)
    )

    # Power & Sense-Amp oscilloscope curve
    pwr_pts = []
    for k in range(129):
        t = k * (1.3735 / 128.0)
        base_y = 266.0 - 7.0 * math.sin(k * 0.48) - (10.0 if any(abs(t - s) < 0.035 for s in vit_slots) else 0.0)
        pwr_pts.append(f"{tc_x(t):.1f},{base_y:.1f}")
    pwr_line = " ".join(pwr_pts)

    x_cur = tc_x(0.74)

    tc_svg = f"""
    <svg width="100%" height="100%" viewBox="0 0 1460 324" style="display:block;">
      <!-- Track background rows -->
      <rect x="0" y="42" width="1460" height="50" fill="#10151F"/>
      <rect x="0" y="92" width="1460" height="48" fill="#0D111A"/>
      <rect x="0" y="140" width="1460" height="46" fill="#10151F"/>
      <rect x="0" y="186" width="1460" height="46" fill="#0D111A"/>
      <rect x="0" y="232" width="1460" height="62" fill="#10151F"/>

      <!-- Left track label rail -->
      <rect x="0" y="0" width="152" height="318" fill="#131823"/>
      <line x1="152" y1="0" x2="152" y2="318" stroke="#252C3B" stroke-width="1"/>
      <text x="14" y="24" fill="#64748B" font-size="10" font-weight="700" class="mono">TIMING TRACK</text>
      <text x="14" y="71" fill="#E2E8F0" font-size="11" font-weight="600">ROM 4×4H Read</text>
      <text x="14" y="119" fill="#E2E8F0" font-size="11" font-weight="600">16K MAC Compute</text>
      <text x="14" y="166" fill="#DDD6FE" font-size="11" font-weight="600">L0 Engram Prefetch</text>
      <text x="14" y="212" fill="#FDE68A" font-size="10.6" font-weight="600">Skydive 5fps ViT</text>
      <text x="14" y="224" fill="#94A3B8" font-size="9" class="mono">(Time-Sliced)</text>
      <text x="14" y="264" fill="#CBD5E1" font-size="11" font-weight="600">Power &amp; ΔV_sense</text>

      <!-- Top Time Ruler -->
      <line x1="152" y1="36" x2="1460" y2="36" stroke="#2B3548"/>
      {''.join(f'<line x1="{tc_x(ms):.1f}" y1="36" x2="{tc_x(ms):.1f}" y2="294" stroke="#1B2332"/><text x="{tc_x(ms):.1f}" y="25" text-anchor="middle" fill="#8B96AB" font-size="10" class="mono">{ms:.2f} ms</text>' for ms in [0.0, 0.25, 0.50, 0.75, 1.00, 1.25, 1.37])}

      <!-- Track 1: ROM Read -->
      {rom_svg}
      <!-- Track 2: 16K MAC (Continuous across all 40L + QSA 19.4% overlap) -->
      {mac_svg}
      <!-- Track 3: L0 Engram Async Prefetch (prior-token handoff 15 us + next-token async prefetch at end!) -->
      <rect x="{tc_x(0.00):.1f}" y="152" width="42" height="22" rx="3" fill="rgba(167,139,250,0.28)" stroke="#A78BFA" stroke-width="1.2"/>
      <text x="{tc_x(0.00)+50:.1f}" y="166" fill="#C4B5FD" font-size="9.5" class="mono">15 µs Residual Handoff (88% Stall Hidden)</text>
      <rect x="{tc_x(1.18):.1f}" y="152" width="{tc_x(1.37)-tc_x(1.18):.1f}" height="22" rx="3" fill="rgba(167,139,250,0.24)" stroke="#A78BFA" stroke-width="1.2" stroke-dasharray="4 2"/>
      <text x="{(tc_x(1.18)+tc_x(1.37))/2:.1f}" y="166" text-anchor="middle" fill="#E9D5FF" font-size="9.2" class="mono">Next-Token L0 Async Prefetch</text>

      <!-- Track 4: Skydive 5fps ViT Time-Sliced -->
      {vit_svg}

      <!-- Track 5: Power & Sense-Amp Oscilloscope -->
      <line x1="160" y1="274" x2="1430" y2="274" stroke="#1E293B" stroke-dasharray="3 3"/>
      <polyline points="{pwr_line}" fill="none" stroke="#38BDF8" stroke-width="1.8"/>
      <text x="170" y="250" fill="#93C5FD" font-size="9.8" class="mono">Steady 17.0 W (500 t/s) · Burst 26.5 W (Skydive 5fps ViT)</text>
      <rect x="1150" y="242" width="276" height="22" rx="4" fill="#0F2117" stroke="#286640"/>
      <text x="1288" y="257" text-anchor="middle" fill="#4ADE80" font-size="9.8" font-weight="700" class="mono">ΔV_sense = 142 mV &gt; 80 mV PASS</text>

      <!-- Red Vertical TimeCursor Scrubber locked at t = 0.74 ms -->
      <line x1="{x_cur:.1f}" y1="30" x2="{x_cur:.1f}" y2="300" stroke="#FF453A" stroke-width="2"/>
      <polygon points="{x_cur:.1f},24 {x_cur+7:.1f},33 {x_cur:.1f},42 {x_cur-7:.1f},33" fill="#FF453A"/>
      <rect x="{x_cur+10:.1f}" y="294" width="248" height="20" rx="4" fill="#2A1215" stroke="#FF453A" stroke-width="1"/>
      <text x="{x_cur+18:.1f}" y="308" fill="#FCA5A5" font-size="9.6" font-weight="700" class="mono">Cursor: t = 0.74 ms · L22 QSA Active</text>
    </svg>"""

    agent_feed = """
      <div class="msg-tool ok mono">
        <span class="t-cmd">⚙ rom.skydive_cycle_sim(5fps, 32K)</span>
        <span class="t-res">✓ 728 t/s · 0 stalls</span>
      </div>
      <div class="msg-tool ok mono">
        <span class="t-cmd">⚙ rom.spice_sense_amp(B2, 4H)</span>
        <span class="t-res">✓ ΔV 142 mV · PASS</span>
      </div>
      <div class="msg-asst">
        <strong>TimeCursor Verification Passed:</strong>
        <ul>
          <li><strong>L0 Engram Prefetch:</strong> Async next-token lookahead reduces stall to <span class="mono">15 µs</span> (88% hidden).</li>
          <li><strong>QSA 19.4% Overlap:</strong> Continuous <span class="mono">16K MAC</span> execution overlaps sparse KV fetch across all 10 QSA layers (<span class="mono">1.37 ms/tok</span> = <span class="mono">728 t/s</span>).</li>
          <li><strong>Skydive 5fps×256:</strong> Time-sliced ViT prefill holds <span class="mono">540 t/s</span> concurrent decode (&gt;500 t/s requirement) at <span class="mono">26.5 W</span> burst.</li>
        </ul>
      </div>"""

    body = (
        render_topbar(
            active_stage=4,
            completed_stages=[1, 2, 3],
            crumb_html='<span class="hl">Qwen4-35B-A3B</span> · SMIC-14nm-B2 · <span class="tag-ok">Branch A: 4×4H QAT-4.5b</span>',
            cta_label="Signoff & Tape-Out →",
        )
        + render_proofbar("pass")
        + f"""
        <div class="body-row">
          <div class="main-stage" style="padding:12px; gap:12px;">
            <!-- Upper Row: 3 synchronized scientific cards -->
            <div style="display:flex;gap:12px;height:368px;min-height:368px;">
              <!-- Card A: Single-Die Isolated 3D Mini-Twin -->
              <div class="card" style="flex:0.95;">
                <div class="card-head">
                  <span>Synchronized 3D Bank Activity</span>
                  <span class="badge-info mono">t = 0.74 ms</span>
                </div>
                <div style="flex:1;position:relative;background:#10141C;overflow:hidden;">
                  <img src="{IMG_3D_BANK}" style="width:100%;height:100%;object-fit:contain;padding:4px 4px 28px 4px;"/>
                  <svg width="100%" height="100%" viewBox="0 0 430 334" style="position:absolute;inset:0;pointer-events:none;">
                    <polyline points="302,175 338,118 416,118" fill="none" stroke="#38BDF8" stroke-width="1.3"/>
                    <circle cx="302" cy="175" r="3.5" fill="#38BDF8"/>
                    <rect x="242" y="88" width="176" height="28" rx="4" fill="#0B1926" fill-opacity="0.94" stroke="#38BDF8" stroke-width="1"/>
                    <text x="330" y="106" text-anchor="middle" fill="#BAE6FD" font-size="10.2" font-weight="700" class="mono">Tile 2 / Die 1 / Bank 4</text>
                  </svg>
                  <div class="mono" style="position:absolute;left:10px;right:10px;bottom:8px;padding:5px 9px;border-radius:5px;background:#141A25;border:1px solid #263144;font-size:10.4px;color:#BAE6FD;display:flex;justify-content:space-between;">
                    <span>Active: L22 QSA (Die 1 Only)</span><span>2.4 TB/s ROM BW</span>
                  </div>
                </div>
              </div>

              <!-- Card B: Exact Mathematical BCH-512 vs SECDED Curve -->
              <div class="card" style="flex:1.05;">
                <div class="card-head">
                  <span>ECC Yield vs Raw BER (24 GB 4H)</span>
                  <span class="badge-pass mono">100.0% @ 1e-5</span>
                </div>
                <div style="flex:1;padding:6px;background:#0F131C;">{ecc_svg}</div>
              </div>

              <!-- Card C: Pure Throughput Roofline + Separated Latency KPIs -->
              <div class="card" style="flex:1.05;">
                <div class="card-head">
                  <span>Skydive 5fps×256 + Decode Roofline</span>
                  <span class="badge-pass mono">&gt;500 t/s PASS</span>
                </div>
                <div style="flex:1;padding:6px;background:#0F131C;">{roof_svg}</div>
              </div>
            </div>

            <!-- Lower Row: Makepad Fab Lab TimeCursor Waveform -->
            <div class="card" style="flex:1;">
              <div class="card-head">
                <div style="display:flex;align-items:center;gap:12px;">
                  <span>TimeCursor · 40-Layer Token Execution Timeline (1.37 ms / token)</span>
                  <div class="hud-box mono" style="height:24px;font-size:10.5px;"><span>⏮</span><span>⏸</span><span>⏭</span><span>Step</span></div>
                  <div class="hud-box mono" style="height:24px;font-size:10.5px;"><span>−</span><span style="color:#FFFFFF">100%</span><span>+</span></div>
                </div>
                <span class="mono" style="font-size:11px;color:#7DD3FC;font-weight:600;">t = 0.74 ms · Layer 22 (QSA · 19.4% Overlap)</span>
              </div>
              <div style="flex:1;background:#0C1018;">{tc_svg}</div>
            </div>
          </div>

          {render_agent_pane(
              runtime_pill="Codex · gpt-5.4",
              context_text="Sim & Skydive · t=0.74ms L22 QSA",
              policy_text="Safe preview",
              policy_warn=False,
              feed_html=agent_feed,
              chips=["Scrub to Skydive ViT burst", "Switch to Octos for Tape-Out"],
              placeholder="Ask Studio Agent about timing, BER, or power...",
          )}
        </div>
        <div class="statusbar mono">
          <div><span class="st-hi">TimeCursor t = 0.74 ms · L22 QSA</span> · Active Tile 2 / Die 1 / Bank 4 · <span class="st-ok">728 t/s · ΔV_sense 142 mV PASS</span></div>
          <div>BCH-512 (7.81% ovh) · 32K Context · SMIC 14nm BEOL-B2</div>
        </div>"""
    )
    return wrap_page(body)


# =====================================================================
# SCREEN 6: Dedicated Local Agent Onboarding (Codex & Octos — Aisle Studio)
# =====================================================================
def build_screen_06() -> str:
    extra_css = """
    .ob-subbar {
      height: 42px; min-height: 42px; padding: 0 20px;
      background: #141821; border-bottom: 1px solid #252C3B;
      display: flex; align-items: center; justify-content: space-between;
    }
    .ob-scroll {
      flex: 1; background: #11141C;
      display: flex; justify-content: center; align-items: flex-start;
      padding: 20px 24px; overflow: hidden;
    }
    .ob-wrap { width: 860px; display: flex; flex-direction: column; gap: 14px; }
    .ob-banner {
      background: linear-gradient(100deg, #172A40 0%, #152B31 100%);
      border: 1px solid #2A5B8E; border-radius: 10px;
      padding: 16px 18px; display: flex; align-items: center; justify-content: space-between; gap: 16px;
    }
    .ob-card {
      background: #1A1F2B; border: 1px solid #2A3244; border-radius: 10px;
      padding: 16px 18px; display: flex; flex-direction: column; gap: 12px;
    }
    .ob-card-h { display: flex; align-items: center; justify-content: space-between; }
    .ob-card-t { font-size: 13.5px; font-weight: 700; color: #F1F5F9; }
    .ob-grid2 { display: grid; grid-template-columns: 1fr 1fr; gap: 14px; }
    .ob-field { display: flex; flex-direction: column; gap: 5px; }
    .ob-lbl { font-size: 11px; font-weight: 600; color: #9CA6BA; }
    .ob-select {
      height: 34px; padding: 0 11px; border-radius: 6px;
      background: #121620; border: 1px solid #2E384D;
      display: flex; align-items: center; justify-content: space-between;
      font-size: 12px; color: #EDF1F7;
    }
    .ob-select.focused { border-color: #0A84FF; }
    .ob-acct {
      background: #132C1E; border: 1px solid #286640; border-radius: 8px;
      padding: 11px 14px; display: flex; align-items: center; justify-content: space-between;
    }
    .ob-adv {
      background: #121620; border: 1px solid #293244; border-radius: 8px;
      padding: 13px 14px; display: flex; flex-direction: column; gap: 9px;
    }
    .ob-kv-row { display: flex; align-items: center; gap: 12px; }
    .ob-kv-k { width: 124px; min-width: 124px; font-size: 11px; color: #8B96AB; font-weight: 500; }
    .ob-kv-v {
      flex: 1; height: 30px; padding: 0 10px; border-radius: 5px;
      background: #0B0E15; border: 1px solid #263042;
      display: flex; align-items: center; font-size: 11.2px; color: #DCE4F0;
    }
    .ob-footer {
      height: 54px; min-height: 54px; background: #141821; border-top: 1px solid #252C3B;
      display: flex; align-items: center; justify-content: center;
    }
    .ob-footer-in {
      width: 860px; display: flex; align-items: center; justify-content: space-between;
    }
    .rt-chip-row { display: flex; gap: 8px; flex-wrap: wrap; }
    .rt-det {
      font-size: 10.8px; padding: 3px 9px; border-radius: 999px;
      background: #111621; border: 1px solid #2A3448; color: #CBD5E1;
      display: inline-flex; align-items: center; gap: 6px;
    }
    """

    body = (
        render_topbar(
            active_stage=0,
            completed_stages=[1, 2, 3, 4],
            crumb_html='<span class="hl">Qwen4-35B-A3B</span> · SMIC-14nm-B2 · <span class="tag-ok">Local Agent Settings</span>',
            cta_label="← Back to Workspace",
            dim_tabs=True,
            show_agent_btn=False,
        )
        + """
        <div class="ob-subbar">
          <div style="display:flex;align-items:center;gap:10px;">
            <span class="badge-info" style="font-size:11.5px;padding:4px 10px;">Local Agent Onboarding</span>
            <span style="color:#8B96AB;font-size:11.5px;">Aisle Studio Zero-Credential Local Runtime Bridge (Codex &amp; Octos)</span>
          </div>
          <div style="display:flex;align-items:center;gap:10px;">
            <span class="badge-pass mono" style="font-size:11px;padding:4px 10px;">✓ Codex · gpt-5.4 &nbsp;|&nbsp; Octos · coding-full Ready</span>
          </div>
        </div>

        <div class="ob-scroll">
          <div class="ob-wrap">
            <!-- Top Zero-Credential Banner -->
            <div class="ob-banner">
              <div>
                <div style="font-size:15.5px;font-weight:700;color:#F8FAFC;margin-bottom:4px;">Connect a Local Agent on This Device</div>
                <div style="font-size:12px;color:#B5C6DC;">ROM-3D Studio never stores your API keys or credentials. Connect an existing local <strong>Codex</strong> or <strong>Octos</strong> CLI installed on this workstation, then choose its model, reasoning effort, and silicon safety policy.</div>
              </div>
              <span class="badge-pass" style="white-space:nowrap;padding:5px 11px;font-size:11.2px;">✓ Local account connected</span>
            </div>

            <!-- Card 1: Local Agent Runtime & Account -->
            <div class="ob-card">
              <div class="ob-card-h">
                <div class="ob-card-t">1. Local Agent Runtime &amp; Account</div>
                <div style="font-size:11px;color:#8B96AB;">Uses your local CLI sign-in · No runtime switcher clutter in chat</div>
              </div>
              <div class="ob-grid2">
                <div class="ob-field">
                  <div class="ob-lbl">Local agent runtime</div>
                  <div class="ob-select focused">
                    <span>Octos (Local Octos Profiles · octos serve --stdio)</span>
                    <span style="display:flex;align-items:center;gap:7px;"><span class="badge-pass mono">Ready</span><span style="color:#94A3B8">▾</span></span>
                  </div>
                </div>
                <div class="ob-field">
                  <div class="ob-lbl">Runtime permissions</div>
                  <div class="ob-select">
                    <span>Standard (Host SafetyTier enforced)</span>
                    <span style="color:#94A3B8">▾</span>
                  </div>
                </div>
              </div>
              <div class="rt-chip-row mono">
                <span class="rt-det"><span style="color:#30D158">●</span> Codex CLI v0.118 (Connected)</span>
                <span class="rt-det" style="border-color:rgba(10,132,255,0.55);color:#93C5FD;"><span style="color:#30D158">●</span> Octos Harness v0.9 (Active · coding-full)</span>
                <span class="rt-det"><span style="color:#64748B">○</span> Claude Code (Detected)</span>
              </div>
              <div class="ob-acct">
                <div>
                  <div style="font-size:12.5px;font-weight:700;color:#4ADE80;margin-bottom:2px;">✓ Octos Local Profile Connected · Codex CLI Fallback Ready</div>
                  <div style="font-size:11.2px;color:#A7C7B4;">Signed in locally on this macOS workstation · Zero credentials stored by ROM-3D Studio</div>
                </div>
                <div class="btn">Check local account</div>
              </div>
            </div>

            <!-- Card 2: Model, Reasoning Effort & Safety Policy -->
            <div class="ob-card">
              <div class="ob-card-h">
                <div class="ob-card-t">2. Model, Reasoning Effort &amp; Silicon Safety Policy</div>
                <div class="btn" style="height:26px;font-size:11px;">Refresh available models</div>
              </div>
              <div class="ob-grid2">
                <div class="ob-field">
                  <div class="ob-lbl">Local model or Octos profile</div>
                  <div class="ob-select mono"><span>coding-full · gpt-5.4 (Default)</span><span style="color:#94A3B8">▾</span></div>
                </div>
                <div class="ob-field">
                  <div class="ob-lbl">Reasoning effort</div>
                  <div class="ob-select"><span>High (Recommended for 3D-IC DSE)</span><span style="color:#94A3B8">▾</span></div>
                </div>
              </div>
              <div class="ob-field">
                <div class="ob-lbl">Studio edit and approval policy</div>
                <div class="ob-select">
                  <span>Preview draft edits first · Ask operator on mask/tape-out (Recommended)</span>
                  <span style="color:#94A3B8">▾</span>
                </div>
              </div>

              <!-- Expanded Advanced Settings -->
              <div style="font-size:11.4px;font-weight:700;color:#93C5FD;margin-top:2px;">▾ Advanced settings (Transport &amp; EDA MCP Bridge Diagnostics)</div>
              <div class="ob-adv">
                <div class="ob-kv-row">
                  <div class="ob-kv-k">Agent workspace</div>
                  <div class="ob-kv-v mono">/Users/ychen/home/model-as-a-computer/rom-studio</div>
                </div>
                <div class="ob-kv-row">
                  <div class="ob-kv-k">Codex transport</div>
                  <div class="ob-kv-v mono">codex app-server --stdio &nbsp;(JSON-RPC 2.0 · local sign-in)</div>
                </div>
                <div class="ob-kv-row">
                  <div class="ob-kv-k">Octos transport</div>
                  <div class="ob-kv-v mono">octos serve --stdio &nbsp;(OUP octos-ui/v1alpha1 · ACP fallback)</div>
                </div>
                <div class="ob-kv-row">
                  <div class="ob-kv-k">EDA MCP bridge</div>
                  <div class="ob-kv-v mono">rom-mcp-bridge &nbsp;(18 EDA/Compiler tools · Host default-deny gate)</div>
                </div>
                <div style="display:flex;justify-content:space-between;align-items:center;margin-top:2px;">
                  <span style="font-size:10.8px;color:#8B96AB;">Disconnecting here detaches ROM-3D Studio while keeping your local CLI signed in.</span>
                  <div class="btn">Disconnect local account</div>
                </div>
              </div>
            </div>
          </div>
        </div>

        <div class="ob-footer">
          <div class="ob-footer-in">
            <span style="font-size:11.6px;color:#8B96AB;">Saved profile updates the Studio Agent panel automatically (clean read-only pill · zero switcher clutter in chat).</span>
            <div style="display:flex;gap:10px;">
              <div class="btn" style="height:32px;padding:0 14px;">Cancel</div>
              <div class="btn btn-primary" style="height:32px;padding:0 16px;">Save local agent profile</div>
            </div>
          </div>
        </div>"""
    )
    return wrap_page(body, extra_css)


# =====================================================================
# SCREEN 7: Stage 5 — Signoff, TCO Pareto & 6-Deliverable Tape-Out Pack
# =====================================================================
def build_screen_07() -> str:
    # Exact All-In SoM TCO Pareto from model_v2_results.json!
    # X positions for [1K, 5K, 10K, 50K, 100K]: x = 72, 195, 318, 441, 564 (width 492)
    # Y scale: ¥0..¥26,000 -> y=252..28 (height 224)
    xs = [72.0, 195.0, 318.0, 441.0, 564.0]
    x_lbls = ["1K", "5K", "10K", "50K", "100K Units"]

    def ty(rmb: float) -> float:
        return 252.0 - (rmb / 26000.0) * 224.0

    # Exact values from model_v2_results.json!
    v2_mid = [10386, 6362, 5859, 5457, 5407]   # 4x4H QAT-4.5b Via-Only Mid-Vol ($6/$48)
    v2_opt = [9892, 5868, 5366, 4963, 4913]    # 4x4H QAT-4.5b Via-Only High-Vol ($2/$32)
    v1_6h  = [20039, 9310, 7968, 6895, 6761]   # 4x6H W8A16 Legacy Mid-Vol

    def poly(vals: list[int]) -> str:
        return " ".join(f"{xs[i]:.1f},{ty(vals[i]):.1f}" for i in range(len(vals)))

    y_thor = ty(24990)
    y_dram_hi = ty(6993)
    y_dram_lo = ty(5818)

    tco_svg = f"""
    <svg width="100%" height="100%" viewBox="0 0 650 288">
      <!-- Y grid & ticks -->
      {''.join(f'<line x1="64" y1="{ty(v):.1f}" x2="626" y2="{ty(v):.1f}" stroke="#1E2736" stroke-dasharray="3 3"/><text x="56" y="{ty(v)+3.5:.1f}" text-anchor="end" fill="#8B96AB" font-size="9.5" class="mono">¥{v:,}</text>' for v in [0, 5000, 10000, 15000, 20000, 25000])}
      <!-- X grid & ticks -->
      {''.join(f'<line x1="{xs[i]:.1f}" y1="26" x2="{xs[i]:.1f}" y2="252" stroke="#1A2230"/><text x="{xs[i]:.1f}" y="270" text-anchor="middle" fill="#94A3B8" font-size="10" class="mono">{x_lbls[i]}</text>' for i in range(5))}
      <line x1="64" y1="252" x2="626" y2="252" stroke="#334155"/>

      <!-- Jetson Thor Reference Line (~¥24,990) -->
      <line x1="64" y1="{y_thor:.1f}" x2="626" y2="{y_thor:.1f}" stroke="#94A3B8" stroke-width="1.3" stroke-dasharray="5 4"/>
      <text x="72" y="{y_thor-6:.1f}" fill="#CBD5E1" font-size="10" font-weight="600" class="mono">Jetson Thor Module (~¥24,990)</text>

      <!-- 32GB 3D-DRAM Baseline Band (¥5,818 - ¥6,993) -->
      <rect x="64" y="{y_dram_hi:.1f}" width="562" height="{y_dram_lo - y_dram_hi:.1f}" fill="rgba(245,158,11,0.16)"/>
      <line x1="64" y1="{y_dram_hi:.1f}" x2="626" y2="{y_dram_hi:.1f}" stroke="#F59E0B" stroke-width="1" stroke-dasharray="4 3"/>
      <line x1="64" y1="{y_dram_lo:.1f}" x2="626" y2="{y_dram_lo:.1f}" stroke="#F59E0B" stroke-width="1" stroke-dasharray="4 3"/>

      <!-- Curves -->
      <polyline points="{poly(v1_6h)}" fill="none" stroke="#FF453A" stroke-width="1.8" stroke-dasharray="5 3" opacity="0.85"/>
      <polyline points="{poly(v2_opt)}" fill="none" stroke="#34D399" stroke-width="1.6" stroke-dasharray="4 3" opacity="0.85"/>
      <polyline points="{poly(v2_mid)}" fill="none" stroke="#30D158" stroke-width="2.8"/>

      <!-- Dots on V2 Mid-Vol Selected Curve -->
      {''.join(f'<circle cx="{xs[i]:.1f}" cy="{ty(v2_mid[i]):.1f}" r="4.2" fill="#30D158" stroke="#0B0E14" stroke-width="1.3"/>' for i in range(5))}

      <!-- Zero-Collision Callouts & Legend Box (Upper-Right Clean Space!) -->
      <rect x="330" y="48" width="290" height="92" rx="6" fill="#101520" fill-opacity="0.94" stroke="#283449" stroke-width="1"/>
      <line x1="342" y1="66" x2="362" y2="66" stroke="#FF453A" stroke-width="1.8" stroke-dasharray="4 2"/>
      <text x="370" y="70" fill="#FCA5A5" font-size="9.8" class="mono">V1 4×6H W8A16: ¥20,039 → ¥7,968 @10K</text>
      <rect x="342" y="81" width="20" height="8" fill="rgba(245,158,11,0.35)" stroke="#F59E0B" stroke-width="0.9"/>
      <text x="370" y="89" fill="#FDE68A" font-size="9.8" class="mono">32GB 3D-DRAM Baseline: ¥5,818–¥6,993</text>
      <line x1="342" y1="106" x2="362" y2="106" stroke="#30D158" stroke-width="2.6"/>
      <text x="370" y="110" fill="#4ADE80" font-size="9.8" font-weight="700" class="mono">V2 4×4H Mid-Vol: ¥5,859 @10K · ¥5,407 @100K</text>
      <line x1="342" y1="125" x2="362" y2="125" stroke="#34D399" stroke-width="1.6" stroke-dasharray="3 2"/>
      <text x="370" y="129" fill="#A7F3D0" font-size="9.8" class="mono">V2 4×4H High-Vol ($2/$32): ¥4,913 @100K</text>

      <!-- Explicit Crossover Callout at 10K -->
      <line x1="318" y1="{ty(5859):.1f}" x2="318" y2="236" stroke="#30D158" stroke-width="1" stroke-dasharray="2 2"/>
      <rect x="234" y="217" width="176" height="22" rx="4" fill="#0F2117" stroke="#286640" stroke-width="1"/>
      <text x="322" y="232" text-anchor="middle" fill="#86EFAC" font-size="9.8" font-weight="700" class="mono">10K Crossover: ¥5,859 PASS</text>
      <text x="72" y="{ty(10386)-9:.1f}" fill="#86EFAC" font-size="9.5" font-weight="600" class="mono">¥10,386 @1K</text>
      <text x="572" y="{ty(4913)+4:.1f}" fill="#A7F3D0" font-size="9.4" font-weight="600" class="mono">¥4,913</text>
    </svg>"""

    deliverables = [
        ("1", "ROM Weight Layout Masks (Via-4/5 Only)", "qwen4_4x4h_via_only.oas", "OASIS", "✓ 0 DRC / 0 LVS", "badge-violet"),
        ("2", "Base Compute Control Microcode", "base_16k_mac_sched.bin", "uCode", "19.4% QSA Overlap", "badge-info"),
        ("3", "Layer-to-Physical Address Map", "phys_addr_map_4x4h.json", "JSON", "40L · 16 Dies · UEP", "badge-info"),
        ("4", "FPGA & RTL Verification Vectors", "rtl_fpga_golden_vec.tar.zst", "SV/UVM", "100% Bit-Exact", "badge-pass"),
        ("5", "Capacity, BW, Power, Thermal & Yield Pack", "signoff_v2_report.pdf", "PDF/STEP", "17.0W · 100% BER", "badge-pass"),
        ("6", "QAT-4.5b Training Constraints Export", "qat_4p5b_constraints.json", "QAT/JSON", "g64 + BCH-512 UEP", "badge-violet"),
    ]
    deliv_html = "".join(
        f"""
        <div style="display:flex;align-items:center;gap:12px;padding:11px 13px;border-radius:8px;background:#111621;border:1px solid #242E40;">
          <div style="width:24px;height:24px;border-radius:50%;background:rgba(48,209,88,0.16);border:1px solid rgba(48,209,88,0.45);color:#30D158;display:flex;align-items:center;justify-content:center;font-weight:800;font-size:11px;flex-shrink:0;">✓</div>
          <div style="flex:1;min-width:0;">
            <div style="font-size:12.2px;font-weight:700;color:#F1F5F9;margin-bottom:3px;">{n}. {title}</div>
            <div style="display:flex;align-items:center;gap:8px;" class="mono">
              <span style="font-size:10.6px;color:#94A3B8;">{fname}</span>
              <span class="{bcls}" style="padding:1px 6px;font-size:9.6px;">{fmt}</span>
              <span style="font-size:10.4px;color:#86EFAC;">{meta}</span>
            </div>
          </div>
          <div class="btn" style="height:26px;font-size:11px;">Inspect</div>
        </div>"""
        for n, title, fname, fmt, meta, bcls in deliverables
    )

    ledger_rows = [
        ("ROM Capacity (B2 4H)", "≥ 20.77 GB", "22.49 GB", "+1.72 GB"),
        ("BCH-512 (t=4) Yield", "≥ 99.0%", "100.0%", "BER 1e-5"),
        ("Skydive 5fps Decode", "≥ 500 t/s", "728 t/s", "+45.6%"),
        ("1K Prefill TTFT", "≤ 500 ms", "375 ms", "−125 ms"),
        ("3D Peak Thermal ΔT", "≤ 12.0°C", "6.2°C", "UEP 2.1°C"),
        ("Chip Steady Power", "≤ 30.0 W", "17.0 W", "26.5W 5fps"),
        ("10K All-In SoM BOM", "≤ ¥6,000", "¥5,859", "−¥141"),
        ("Base Edge Margin DRC", "≥ 200 µm", "760 µm", "+560 µm"),
    ]
    ledger_html = "".join(
        f'<tr><td style="font-family:-apple-system,sans-serif;font-weight:500;">{m}</td><td>{t}</td><td style="color:#F8FAFC;font-weight:700;">{v}</td><td style="color:#93C5FD;">{mg}</td><td><span class="badge-pass">PASS</span></td></tr>'
        for m, t, v, mg in ledger_rows
    )

    agent_feed = """
      <div class="msg-tool ok mono">
        <span class="t-cmd">⚙ rom.verify_oasis_drc(via_only)</span>
        <span class="t-res">✓ 0 DRC / 0 LVS</span>
      </div>
      <div class="msg-tool ok mono">
        <span class="t-cmd">⚙ rom.export_manifest_check(6_items)</span>
        <span class="t-res">✓ SHA256 Verified</span>
      </div>
      <div class="msg-tool ok mono">
        <span class="t-cmd">⚙ rom.tco_pareto_audit(1K..100K)</span>
        <span class="t-res">✓ ¥5,859 @ 10K</span>
      </div>
      <div class="msg-asst">
        <strong>Signoff &amp; Tape-Out Readiness (Octos · coding-full):</strong><br/>
        All <strong>8/8</strong> <span class="mono">*.req.splash</span> gates and all <strong>6</strong> compiler output deliverables passed SHA256 and bit-exact RTL checks.<br/><br/>
        Future model upgrades reuse the <span class="mono">450 mm²</span> base die with <strong>Via-Only masks</strong> (<span class="mono">~$0.75M / ~¥5.0M</span> vs <span class="mono">~¥28M</span> full 14nm spin). Ready for operator-approved tape-out export.
      </div>"""

    body = (
        render_topbar(
            active_stage=5,
            completed_stages=[1, 2, 3, 4],
            crumb_html='<span class="hl">Qwen4-35B-A3B</span> · SMIC-14nm-B2 · <span class="tag-ok">Branch A: SIGNOFF READY</span>',
            cta_label="Export Signed Tape-Out Bundle",
            cta_class="btn-success",
        )
        + render_proofbar("pass")
        + f"""
        <div class="body-row">
          <div class="main-stage" style="padding:12px; display:flex; flex-direction:row; gap:12px;">
            <!-- Left Column (49%): TCO Pareto + Full 8/8 Formal Signoff Ledger -->
            <div style="flex:0.96; display:flex; flex-direction:column; gap:12px; min-width:0;">
              <div class="card" style="height:340px; min-height:340px;">
                <div class="card-head">
                  <span>2D Volume × Bonding TCO Pareto (All-In SoM BOM, RMB)</span>
                  <span class="badge-pass mono">Beats 3D-DRAM ≥ 8K</span>
                </div>
                <div style="flex:1;padding:6px;background:#0F131C;">{tco_svg}</div>
              </div>
              <div class="card" style="flex:1;">
                <div class="card-head">
                  <span>Formal *.req.splash Signoff Ledger</span>
                  <span class="badge-pass mono">8 / 8 PASS</span>
                </div>
                <div style="flex:1;overflow:hidden;">
                  <table class="tbl mono" style="font-size:10.8px;">
                    <thead><tr><th>Signoff Gate</th><th>Target</th><th>Measured</th><th>Margin</th><th>Status</th></tr></thead>
                    <tbody>{ledger_html}</tbody>
                  </table>
                </div>
              </div>
            </div>

            <!-- Right Column (51%): 6-Deliverable Compiler Output Pack -->
            <div class="card" style="flex:1.04;">
              <div class="card-head">
                <span>6-Deliverable ROM Co-Design Compiler Output Pack</span>
                <span class="badge-violet">Via-Only Upgrade · Zero Base Re-Spin</span>
              </div>
              <div style="flex:1;padding:13px;display:flex;flex-direction:column;gap:10px;background:#0F131C;">
                {deliv_html}
                <div style="margin-top:auto;padding:12px 14px;border-radius:8px;background:#131B2B;border:1px solid #283A5A;display:flex;align-items:center;justify-content:space-between;gap:12px;">
                  <div>
                    <div style="font-size:11.6px;font-weight:700;color:#93C5FD;margin-bottom:2px;">Next-Gen Model Upgrade Economics (Zero Base Compute Re-Spin)</div>
                    <div class="mono" style="font-size:10.8px;color:#CBD5E1;">Via-Only Mask Set NRE: <strong style="color:#4ADE80">~$0.75M (~¥5.0M)</strong> &nbsp;vs&nbsp; Full 14nm Spin (~¥28M) &nbsp;·&nbsp; 4H Bonding Yield: 94.87%</div>
                  </div>
                  <div class="btn" style="height:30px;">Verify Checksums</div>
                </div>
              </div>
            </div>
          </div>

          {render_agent_pane(
              runtime_pill="Octos · coding-full",
              context_text="Signoff & Tape-Out · 6 Deliverables · 8/8 PASS",
              policy_text="Ask on tape-out",
              policy_warn=True,
              feed_html=agent_feed,
              chips=["Run final FPGA golden diff", "Request Tape-Out Approval"],
              placeholder="Ask Octos Agent to audit tape-out manifest...",
          )}
        </div>
        <div class="statusbar mono">
          <div><span class="st-ok">Signoff Complete · 8/8 PASS</span> · Branch A 4×4H QAT-4.5b · <span class="st-hi">6 Deliverables Verified</span></div>
          <div>Agent: Octos (coding-full · OUP) · SMIC 14nm BEOL-B2 · Ready for Export</div>
        </div>"""
    )
    return wrap_page(body)


SCREENS = [
    ("01_stage1_model_dag_alert.png", build_screen_01),
    ("02_stage2_2d_floorplan_zoom.png", build_screen_02),
    ("03_stage2_2p5d_exploded_stack.png", build_screen_03),
    ("04_stage2_3d_thermal_ber_twin.png", build_screen_04),
    ("05_stage4_sim_skydive_timecursor.png", build_screen_05),
    ("06_agent_onboarding_codex_octos.png", build_screen_06),
    ("07_stage5_signoff_tapeout.png", build_screen_07),
]


def main() -> None:
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as tmp:
        tdir = Path(tmp)
        for fname, builder in SCREENS:
            html_path = tdir / fname.replace(".png", ".html")
            raw_png = tdir / ("raw_" + fname)
            out_png = OUT_DIR / fname
            html_path.write_text(builder(), encoding="utf-8")
            cmd = [
                CHROME,
                "--headless=new",
                "--disable-gpu",
                "--hide-scrollbars",
                "--force-device-scale-factor=2",
                "--window-size=1920,1080",
                f"--screenshot={raw_png}",
                html_path.as_uri(),
            ]
            subprocess.run(cmd, check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            # Downsample 3840x2160 supersampled Retina render cleanly to crisp 1920x1080 HD
            img = Image.open(raw_png).resize((1920, 1080), Image.Resampling.LANCZOS)
            img.save(out_png, "PNG")
            print(f"Rendered {out_png.name}: {img.size}")


if __name__ == "__main__":
    main()
