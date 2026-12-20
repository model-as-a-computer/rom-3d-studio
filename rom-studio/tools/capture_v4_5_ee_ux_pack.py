#!/usr/bin/env python3
"""ROM-3D Studio V4.5 — EE 1st-Year Graduate Student UX Verification & Screenshot Pack.

Captures 7 live desktop screenshots verifying ALL Round 1 CAPs & P0/P1/P2 fixes:
  1. ux01_explore_zh_welcome.png      — ZH Light Explore: localized Codex welcome + Pareto,
                                        `设计约束` (no `*.req.splash`), `?` topbar pill,
                                        explicit unit hints in ParamTree, live hover hint on `g_ir`.
  2. ux02_help_quickstart_zh.png      — Built-in `?` HelpModal Tab 1: 3-Step Quick Start + 4 guided buttons.
  3. ux03_help_glossary_zh.png        — Built-in `?` HelpModal Tab 2: 14-Term Plain-EE Physics Glossary.
  4. ux04_ss85_failure_diagnosis_zh.png — Guided SS 85°C Verify + Tier-1 3-Engine Calibrated:
                                        red Failure Diagnosis Box + `✦ 诊断并修复` primary CTA,
                                        accurate `CalculiX + ngspice + Verilator` button,
                                        `48nm 紧节距对比`, `4H ★`, clean `CCX 4.0µm · BSIM4 100MC · BCH ✓`,
                                        localized ZH Tier-1 Codex chat card.
  5. ux05_solvers_zh.png              — Bottom Drawer `求解器` fully localized in Simplified Chinese
                                        with live CalculiX + ngspice BSIM4 MC + Verilator BCH telemetry.
  6. ux06_physical_scope_zh.png       — Physical 2D Floorplan + Ruler pill + Docked Scope with
                                        non-colliding `≥80mV`/`≤35mV` limit pills & ZH status bar.
  7. ux07_1280x800_zh.png             — 1280×800 zero-clipping verification with `?` pill & ZH composer.
"""
from __future__ import annotations

import json
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools"))
from record_v3_walkthrough import RemoteApp  # noqa: E402

OUT_DIR = ROOT / "media" / "v4_5_ee_ux_pack"
OUT_DIR.mkdir(parents=True, exist_ok=True)


def main() -> None:
    snap_path = OUT_DIR / "_live_snap.json"
    log_path = OUT_DIR / "_live_app.log"
    app = RemoteApp(snap_path, log_path)
    metrics: dict = {}

    try:
        print("=== [1/7] Fresh Launch -> Simplified Chinese + Daylight Light + Hover Hint ===")
        app.launch(fresh=True)
        app.click_control("btn_lang")
        st = app.click_control("btn_theme")
        assert st["layout"]["lang"].lower() == "zh"
        assert st["layout"]["theme"].lower() == "light"
        assert st["controls"]["btn_help"]["visible"], "Topbar `?` button must be visible!"
        # Hover over `g_ir` GateChip to showcase live plain-EE explanation in bottom status bar!
        gx, gy = app.control_center("g_ir")
        app.act("move", "w=0", f"x={gx:.1f}", f"y={gy:.1f}", "wait=1")
        time.sleep(0.25)
        app.grab(OUT_DIR / "ux01_explore_zh_welcome.png")
        print("  ✓ Captured ux01_explore_zh_welcome.png")

        print("=== [2/7] Open `?` HelpModal Tab 1: 3-Step Quick Start ===")
        st = app.click_control("btn_help", settle=0.25)
        assert st.get("help_modal_open"), "HelpModal must open when clicking `?`!"
        assert st["controls"]["help_guide_0"]["visible"]
        assert st["controls"]["help_guide_1"]["visible"]
        app.grab(OUT_DIR / "ux02_help_quickstart_zh.png")
        print("  ✓ Captured ux02_help_quickstart_zh.png")

        print("=== [3/7] Switch HelpModal Tab 2: 14-Term Plain-EE Physics Glossary ===")
        st = app.click_control("help_tab_1", settle=0.25)
        assert st.get("help_modal_open")
        app.grab(OUT_DIR / "ux03_help_glossary_zh.png")
        print("  ✓ Captured ux03_help_glossary_zh.png")

        print("=== [4/7] Click Guided Action 2 (SS 85°C Diagnosis) + Run Tier-1 3-Engine Verify ===")
        app.click_control("help_tab_0", settle=0.20)
        st = app.click_control("help_guide_1", settle=0.30)
        assert not st.get("help_modal_open"), "Guided action should close HelpModal"
        assert st["perspective"] == "Verify", f"Expected Verify, got {st['perspective']}"
        assert st["pass_count"] < 8, f"SS 85C should fail >=1 gate, got {st['pass_count']}/8"
        assert st["controls"]["btn_diagnose"]["visible"], "Failing state must show `✦ 诊断并修复` primary CTA!"
        assert not st["controls"]["btn_commit"]["visible"], "Failing state must hide `提交分支 ✓`!"
        # Run real Tier-1 (CalculiX + ngspice BSIM4 MC + Verilator Synth-BCH) at SS 85C!
        app.click_control("btn_run_tier1", settle=0.15)
        st = app.wait(lambda s: s.get("tier1_calibrated"), "tier1_calibrated_ss85", timeout=35.0)
        time.sleep(0.35)
        app.grab(OUT_DIR / "ux04_ss85_failure_diagnosis_zh.png")
        metrics["ss85_pass_count"] = st["pass_count"]
        metrics["ss85_pdn_mv"] = round(st["pdn_peak_mv"], 1)
        metrics["ss85_tps_5fps"] = round(st["tps_5fps"], 1)
        print(f"  ✓ Captured ux04_ss85_failure_diagnosis_zh.png ({st['pass_count']}/8, IR={st['pdn_peak_mv']:.1f}mV, 5fps={st['tps_5fps']:.0f}t/s)")

        print("=== [5/7] Bottom Drawer `求解器` (100% Simplified Chinese Solvers Tab) ===")
        app.click_control("tab_explore", settle=0.25)
        st = app.click_control("drawer_tab_solvers", settle=0.25)
        app.grab(OUT_DIR / "ux05_solvers_zh.png")
        print("  ✓ Captured ux05_solvers_zh.png")

        print("=== [6/7] Physical 2D Floorplan + Ruler + Docked Mixed-Signal Scope ===")
        # Return to TT 55°C so both normal physical + Verilator waveform look crisp
        app.click_control("p_tt", settle=0.20)
        app.click_control("tab_physical", settle=0.22)
        app.click_control("vm_2d", settle=0.22)
        app.click_control("zm_in", settle=0.15)
        app.click_control("zm_in", settle=0.15)
        app.click_control("t_ruler", settle=0.15)
        st = app.read_state()
        cr = st["controls"]["eda_canvas"]["rect"]
        app.drag_xy(cr[0] + cr[2] * 0.34, cr[1] + cr[3] * 0.40, cr[0] + cr[2] * 0.60, cr[1] + cr[3] * 0.56)
        st = app.click_control("btn_scope", settle=0.35)
        assert st.get("scope_open"), "Scope dock must be open"
        app.click_control("sc_next_edge", settle=0.22)
        app.grab(OUT_DIR / "ux06_physical_scope_zh.png")
        print("  ✓ Captured ux06_physical_scope_zh.png")

        print("=== [7/7] 1280×800 Zero-Clipping Layout Check (ZH Light Explore) ===")
        app.click_control("btn_scope", settle=0.20)  # close scope
        app.click_control("tab_explore", settle=0.22)
        app.click_control("drawer_tab_constraints", settle=0.18)
        app.act("window", "k=resize", "width=1280", "height=800", "wait=1")
        time.sleep(0.45)
        st1280 = app.read_state()
        setup_r = st1280["controls"]["btn_setup"]["rect"]
        help_r = st1280["controls"]["btn_help"]["rect"]
        setup_right = setup_r[0] + setup_r[2]
        metrics["1280_btn_help_right"] = round(help_r[0] + help_r[2], 1)
        metrics["1280_btn_setup_right"] = round(setup_right, 1)
        assert setup_right <= 1280.0, f"Topbar clipped at 1280px! btn_setup right = {setup_right}"
        app.grab(OUT_DIR / "ux07_1280x800_zh.png")
        print(f"  ✓ Captured ux07_1280x800_zh.png (btn_setup right={setup_right:.1f}px <= 1280px)")

        (OUT_DIR / "v4_5_metrics.json").write_text(json.dumps(metrics, indent=2))
        print("\nALL 7 V4.5 EE-STUDENT UX SCREENSHOTS & ASSERTIONS PASSED!")
    finally:
        app.close()


if __name__ == "__main__":
    main()
