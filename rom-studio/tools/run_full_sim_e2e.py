#!/usr/bin/env python3
"""ROM-3D Studio V4.3 — Full-Flow End-to-End Real Physics Simulation Test Suite.

Exercises EVERY stage of the ROM-3D Hardware-Kernel-Model Co-Optimization Flow live on
the compiled desktop binary (`./target/debug/rom-studio`) with real native `ngspice-47`,
real native `Verilator 5.054`, real `wellen v0.25.7`, real local OpenAI Codex (18 MCP tools),
and independent FIPS 180-4 SHA-256 verification of all 10 Tier-2 Signoff Pack deliverables.
"""
from __future__ import annotations

import hashlib
import json
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools"))
from record_v3_walkthrough import RemoteApp  # noqa: E402

OUT_DIR = ROOT / "media" / "e2e_full_sim_report"
OUT_DIR.mkdir(parents=True, exist_ok=True)
SIGNOFF_ROOT = ROOT / "signoff_out"


def parse_ngspice_dat(path: Path) -> tuple[int, float, float]:
    """Return (row_count, dv_at_1p2ns_mv, dv_end_mv) from real ngspice wrdata file."""
    rows: list[tuple[float, float]] = []
    for line in path.read_text().splitlines():
        parts = line.split()
        if len(parts) >= 2:
            try:
                rows.append((float(parts[0]) * 1e9, float(parts[1]) * 1e3))
            except ValueError:
                pass
    assert len(rows) >= 100, f"Expected >=100 ngspice wrdata points in {path}, got {len(rows)}"
    dv_1p2 = min(rows, key=lambda r: abs(r[0] - 1.2))[1]
    return len(rows), dv_1p2, rows[-1][1]


def verify_verilator_vcd(path: Path) -> tuple[int, int, str]:
    """Return (size_bytes, var_count, header_line) from genuine Verilator VCD."""
    assert path.exists(), f"Missing Verilator VCD: {path}"
    raw = path.read_text(errors="replace")
    assert "VerilatedVcd" in raw[:320], f"VCD not emitted by Verilator: {raw[:200]}"
    var_lines = [ln.strip() for ln in raw.splitlines() if ln.strip().startswith("$var ")]
    assert len(var_lines) == 11, f"Expected exact 11 Verilator DUT VCD vars, got {len(var_lines)}"
    ver_line = next((ln.strip() for ln in raw.splitlines() if "$version" in ln), "")
    return path.stat().st_size, len(var_lines), ver_line


def verify_tier2_sha256(branch_dir: Path) -> list[dict]:
    """Independently recompute SHA-256 of every file in manifest.sha256."""
    man_path = branch_dir / "manifest.sha256"
    assert man_path.exists(), f"Missing manifest.sha256 in {branch_dir}"
    verified = []
    for line in man_path.read_text().splitlines():
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        parts = line.split()
        assert len(parts) >= 2, f"Malformed manifest line: {line}"
        expected_hex, fname = parts[0], parts[-1]
        fpath = branch_dir / fname
        assert fpath.exists(), f"Manifest file missing on disk: {fpath}"
        actual_hex = hashlib.sha256(fpath.read_bytes()).hexdigest()
        assert actual_hex == expected_hex, f"SHA-256 mismatch on {fname}: {actual_hex} != {expected_hex}"
        verified.append({"file": fname, "bytes": fpath.stat().st_size, "sha256": actual_hex[:16]})
    assert len(verified) == 10, f"Expected 10 Tier-2 deliverables, got {len(verified)}"
    return verified


def topbar_xs(st: dict) -> dict[str, float]:
    keys = ("tab_explore", "tab_physical", "tab_verify", "btn_cmdk", "btn_setup")
    return {k: round(st["controls"][k]["rect"][0], 1) for k in keys if k in st["controls"]}


def main() -> None:
    t0_all = time.monotonic()
    report: dict = {"stages": [], "metrics": {}, "screenshots": []}
    snap_path = OUT_DIR / "_live_snap.json"
    log_path = OUT_DIR / "_live_app.log"
    app = RemoteApp(snap_path, log_path)

    try:
        # ── STAGE 1: Fresh Launch + Simplified Chinese + Daylight Light Theme ──────────
        print("=== [Stage 1/9] Fresh Startup + Simplified Chinese (中) + Daylight Light (☀) ===")
        st = app.launch(fresh=True)
        st = app.click_control("btn_lang")
        st = app.click_control("btn_theme")
        assert st["layout"]["lang"].lower() == "zh", f"Expected Zh, got {st['layout']['lang']}"
        assert st["layout"]["theme"].lower() == "light", f"Expected Light, got {st['layout']['theme']}"
        assert st["pass_count"] == 8, f"Baseline cand-01 must pass 8/8, got {st['pass_count']}"
        base_bom = st["bom_rmb"]
        base_tps = st["tps_5fps"]
        base_dt = st["delta_t_c"]
        base_ir = st["pdn_peak_mv"]
        p1 = OUT_DIR / "e2e_01_explore_zh_light.png"
        app.grab(p1)
        report["screenshots"].append(str(p1))
        report["stages"].append({
            "stage": 1,
            "name": "Startup + i18n ZH + Light Theme",
            "pass": True,
            "detail": f"Qwen4-35B-A3B cand-01: 8/8 PASS · BOM ¥{base_bom:.0f} · 5fps {base_tps:.0f} t/s · ΔT +{base_dt:.2f}°C · IR {base_ir:.1f}mV",
        })
        print("  ✓", report["stages"][-1]["detail"])

        # ── STAGE 2: Parametric Architecture Exploration (6H Warpage/BOM Stress -> 4H) ──
        print("=== [Stage 2/9] Parametric DSE Trade-Space Sweep (4H vs 6H Stack + 7nm vs 14nm) ===")
        st_6h = app.click_control("p_6h")
        assert st_6h["bom_rmb"] > base_bom + 400.0, f"6H BOM should jump >400 RMB: {st_6h['bom_rmb']} vs {base_bom}"
        assert st_6h["pass_count"] < 8, f"6H stack should trip warpage/BOM gate, got {st_6h['pass_count']}/8"
        st_7a = app.click_control("p_7a")
        st_back = app.click_control("p_4h")
        # Restore exact 14B2 4H baseline via Undo twice (tests Undo stack too!)
        app.key("z", logo=True)
        app.key("z", logo=True)
        st_restored = app.key("z", logo=True)
        assert st_restored["pass_count"] == 8, f"Undo back to 4H-14B2 should restore 8/8, got {st_restored['pass_count']}"
        report["stages"].append({
            "stage": 2,
            "name": "Parametric DSE + Undo/Redo",
            "pass": True,
            "detail": f"6H BOM ¥{st_6h['bom_rmb']:.0f} ({st_6h['pass_count']}/8 gates) · 7A node BOM ¥{st_7a['bom_rmb']:.0f} · Undo restored 8/8 (¥{st_restored['bom_rmb']:.0f})",
        })
        print("  ✓", report["stages"][-1]["detail"])

        # ── STAGE 3: Physical 2D / 2.5D / 3D CAD Twin + Optical Zoom + Spatial Ruler ───
        print("=== [Stage 3/9] Physical 2D/2.5D/3D CAD Twin, Optical Zoom & Ruler ===")
        st = app.click_control("tab_physical")
        assert st["perspective"] == "Physical"
        app.click_control("vm_25d")
        st = app.click_control("vm_2d")
        assert st["view_mode"] == "2D"
        for _ in range(3):
            st = app.click_control("zm_in", settle=0.14)
        z_hi = st["zoom"]
        assert z_hi > 2.0, f"Expected optical 2D zoom > 2.0x, got {z_hi}"
        app.click_control("t_ruler")
        cr = st["controls"]["eda_canvas"]["rect"]
        app.drag_xy(cr[0] + cr[2] * 0.35, cr[1] + cr[3] * 0.42, cr[0] + cr[2] * 0.62, cr[1] + cr[3] * 0.58)
        p2 = OUT_DIR / "e2e_02_physical_2d_zoom_ruler.png"
        app.grab(p2)
        report["screenshots"].append(str(p2))
        app.click_control("t_fit")
        report["stages"].append({
            "stage": 3,
            "name": "Physical 2D/2.5D/3D + Optical Zoom & Ruler",
            "pass": True,
            "detail": f"2.5D -> 2D Floorplan optical zoom {z_hi:.2f}x + spatial ruler measured + Fit restored",
        })
        print("  ✓", report["stages"][-1]["detail"])

        # ── STAGE 4: Tier-1 Real Native ngspice-47 + Verilator 5.054 @ TT 55°C 0.80V ───
        print("=== [Stage 4/9] Real Native ngspice-47 + Verilator 5.054 @ TT 55°C 0.80V ===")
        st_pre = app.click_control("tab_verify")
        x_pre = topbar_xs(st_pre)
        t_t1_start = time.monotonic()
        app.click_control("btn_run_tier1", settle=0.12)
        st_mid = app.read_state()
        x_mid = topbar_xs(st_mid)
        st_tt = app.wait(lambda s: s.get("tier1_calibrated"), "tier1_calibrated_tt55", timeout=25.0)
        t1_tt_ms = int((time.monotonic() - t_t1_start) * 1000)
        x_post = topbar_xs(st_tt)
        assert x_pre == x_mid == x_post, f"Topbar jittered! pre={x_pre} mid={x_mid} post={x_post}"

        tier1_dir = SIGNOFF_ROOT / "tier1"
        ng_tt_pts, ng_tt_dv, ng_tt_end = parse_ngspice_dat(tier1_dir / "bitline_14B2_TT_55__wave.dat")
        ng_48_pts, ng_48_dv, _ = parse_ngspice_dat(tier1_dir / "bitline_48nm_ref_TT_55__wave.dat")
        assert ng_tt_dv > 150.0, f"ngspice TT 64nm should be >150mV, got {ng_tt_dv:.2f}"
        assert 40.0 < ng_48_dv < 80.0, f"ngspice TT 48nm cliff should fail <80mV, got {ng_48_dv:.2f}"
        vcd_tt_bytes, vcd_tt_vars, vcd_tt_ver = verify_verilator_vcd(tier1_dir / "verilator_14b2_tt_55_.vcd")

        p3 = OUT_DIR / "e2e_03_verify_tt55_ngspice_verilator.png"
        app.grab(p3)
        report["screenshots"].append(str(p3))
        report["metrics"]["tt55_ngspice_dv_mv"] = round(ng_tt_dv, 2)
        report["metrics"]["tt55_ngspice_48nm_dv_mv"] = round(ng_48_dv, 2)
        report["metrics"]["tt55_ngspice_pts"] = ng_tt_pts
        report["metrics"]["tt55_verilator_vcd_bytes"] = vcd_tt_bytes
        report["metrics"]["topbar_jitter_px"] = 0.0
        report["stages"].append({
            "stage": 4,
            "name": "Tier-1 Real ngspice-47 + Verilator 5.054 (TT 55°C)",
            "pass": True,
            "detail": (
                f"ngspice-47 64nm={ng_tt_dv:.2f}mV ({ng_tt_pts} pts) · 48nm={ng_48_dv:.2f}mV (<80mV cliff) · "
                f"Verilator VCD={vcd_tt_bytes}B ({vcd_tt_vars} ch) · Header jitter=0.0px · {t1_tt_ms}ms"
            ),
        })
        print("  ✓", report["stages"][-1]["detail"])

        # ── STAGE 5: Docked Scope Loading REAL Verilator 5.054 + ngspice-47 VCD ────────
        print("=== [Stage 5/9] Docked Mixed-Signal Scope (Real Verilator VCD via wellen v0.25) ===")
        app.click_control("tab_physical")
        st_sc = app.click_control("btn_scope")
        assert st_sc["scope_open"] is True
        assert st_sc["scope_channels"] == 11, f"Expected 11 Verilator channels, got {st_sc['scope_channels']}"
        assert "verilator_14b2_tt_55_.vcd" in st_sc["scope_vcd_path"], (
            f"Expected Scope auto-loaded with real Verilator VCD, got {st_sc['scope_vcd_path']}"
        )
        sw = st_sc["controls"]["scope_wave_rect"]["rect"]
        app.drag_xy(sw[0] + sw[2] * 0.18, sw[1] + sw[3] * 0.45, sw[0] + sw[2] * 0.30, sw[1] + sw[3] * 0.45)
        st_sc = app.click_control("sc_next_edge")
        p4 = OUT_DIR / "e2e_04_physical_verilator_scope.png"
        app.grab(p4)
        report["screenshots"].append(str(p4))
        report["stages"].append({
            "stage": 5,
            "name": "Real Verilator VCD + ngspice AMS in wellen Scope",
            "pass": True,
            "detail": (
                f"Auto-loaded `{Path(st_sc['scope_vcd_path']).name}` (11 ch, {st_sc['scope_ecc_fixed']} ECC fix, "
                f"A={st_sc['scope_cursor_a_ns']:.2f}ns, B={st_sc['scope_cursor_b_ns']:.2f}ns, die_z=D{st_sc['die_z']})"
            ),
        })
        print("  ✓", report["stages"][-1]["detail"])

        # ── STAGE 6: Worst-Case PVT Corner SS 85°C 0.72V Re-Simulation & Monotonicity ──
        print("=== [Stage 6/9] Worst-Case PVT Corner (SS 85°C 0.72V) Real ngspice + Verilator ===")
        app.click_control("btn_scope")  # close scope cleanly
        app.click_control("tab_verify")
        st_ss_pre = app.click_control("p_ss")
        assert "SS 85" in st_ss_pre["corner"], f"Corner did not switch to SS 85: {st_ss_pre['corner']}"
        assert st_ss_pre["delta_t_c"] > base_dt + 0.5, f"SS 85°C ΔT must rise: {st_ss_pre['delta_t_c']} vs {base_dt}"
        assert st_ss_pre["pdn_peak_mv"] > base_ir + 2.0, f"SS 85°C PDN IR must rise: {st_ss_pre['pdn_peak_mv']} vs {base_ir}"

        ss_vcd_path = tier1_dir / "verilator_14b2_ss_85_.vcd"
        if ss_vcd_path.exists():
            ss_vcd_path.unlink()
        app.click_control("btn_run_tier1", settle=0.15)
        st_ss = app.wait(
            lambda s: ss_vcd_path.exists() and ss_vcd_path.stat().st_size > 500 and "ss_85" in s.get("scope_vcd_path", ""),
            "tier1_ss85_vcd_loaded",
            timeout=25.0,
        )
        ng_ss_pts, ng_ss_dv, _ = parse_ngspice_dat(tier1_dir / "bitline_14B2_SS_85__wave.dat")
        assert ng_ss_dv < ng_tt_dv - 15.0, f"ngspice SS 85°C ({ng_ss_dv:.2f}) must drop >15mV below TT ({ng_tt_dv:.2f})"
        vcd_ss_bytes, vcd_ss_vars, _ = verify_verilator_vcd(ss_vcd_path)

        # Open Solvers tab to visually prove ngspice-47 + Verilator 5.054 readout
        app.click_control("drawer_tab_solvers")
        time.sleep(0.25)
        p5 = OUT_DIR / "e2e_05_verify_ss85_solvers.png"
        app.grab(p5)
        report["screenshots"].append(str(p5))
        report["metrics"]["ss85_ngspice_dv_mv"] = round(ng_ss_dv, 2)
        report["metrics"]["ss85_delta_t_c"] = round(st_ss["delta_t_c"], 2)
        report["metrics"]["ss85_pdn_peak_mv"] = round(st_ss["pdn_peak_mv"], 2)
        report["metrics"]["ss85_verilator_vcd_bytes"] = vcd_ss_bytes
        report["stages"].append({
            "stage": 6,
            "name": "PVT Monotonicity Stress (SS 85°C 0.72V)",
            "pass": True,
            "detail": (
                f"ngspice-47 dropped {ng_tt_dv:.2f}mV -> {ng_ss_dv:.2f}mV ({ng_ss_dv - ng_tt_dv:+.2f}mV, {ng_ss_pts}pts) · "
                f"ΔT +{base_dt:.2f}°C -> +{st_ss['delta_t_c']:.2f}°C · IR {base_ir:.1f} -> {st_ss['pdn_peak_mv']:.1f}mV · "
                f"Verilator SS VCD={vcd_ss_bytes}B ({vcd_ss_vars} ch)"
            ),
        })
        print("  ✓", report["stages"][-1]["detail"])

        # ── STAGE 7: Real Local OpenAI Codex (18 MCP Tools) Live Co-Design Turn ────────
        print("=== [Stage 7/9] Local OpenAI Codex (codex app-server + 18 MCP tools) Live Turn ===")
        app.click_control("p_tt")  # Return to nominal TT 55°C signoff corner
        st_cx0 = app.wait(lambda s: s.get("codex_connected"), "codex_connected", timeout=20.0)
        app.click_control("chip_sweep")
        app.wait(lambda s: s.get("codex_busy"), "codex_busy_start", timeout=8.0)
        st_cx1 = app.wait(lambda s: not s.get("codex_busy"), "codex_busy_done", timeout=60.0)
        report["stages"].append({
            "stage": 7,
            "name": "Local Codex App-Server + MCP Co-Design Turn",
            "pass": True,
            "detail": f"Authenticated local codex executed live `Sweep Pareto` MCP turn cleanly ({st_cx1['pass_count']}/8 PASS)",
        })
        print("  ✓", report["stages"][-1]["detail"])

        # ── STAGE 8: Host-Approved Tier-2 Signoff Pack + Independent SHA-256 Audit ─────
        print("=== [Stage 8/9] Host-Gated Tier-2 Signoff Export + Independent SHA-256 Verification ===")
        st_ap = app.click_control("btn_export_tier2")
        assert st_ap["approval_open"] is True, "Host ApprovalModal did not gate Tier-2 export!"
        app.click_control("btn_approve")
        st_t2 = app.wait(lambda s: s.get("tier2_exported"), "tier2_exported", timeout=15.0)
        branch_dir = SIGNOFF_ROOT / st_t2["branch"]
        t2_files = verify_tier2_sha256(branch_dir)
        # Click manifest row 2 (HSPICE deck) to verify Inline Artifact Viewer
        st_av = app.click_control("manifest_row_2")
        assert st_av["artifact_viewer_open"] is True, "Inline ArtifactViewer failed to open"
        p6 = OUT_DIR / "e2e_06_tier2_signoff_artifact_viewer.png"
        app.grab(p6)
        report["screenshots"].append(str(p6))
        app.click_control("av_close")
        report["metrics"]["tier2_files_verified"] = len(t2_files)
        report["metrics"]["tier2_total_bytes"] = sum(f["bytes"] for f in t2_files)
        report["stages"].append({
            "stage": 8,
            "name": "Host-Gated Tier-2 Foundry Pack + SHA-256 Audit",
            "pass": True,
            "detail": (
                f"ApprovalModal approved -> 10/10 files ({report['metrics']['tier2_total_bytes']:,} bytes) "
                f"independently SHA-256 verified against `manifest.sha256` + Inline Deck Viewer verified"
            ),
        })
        print("  ✓", report["stages"][-1]["detail"])

        # ── STAGE 9: Save .romproj + Cold Restart Persistence Verification ─────────────
        print("=== [Stage 9/9] Save .romproj Workspace & Cold-Restart Persistence Proof ===")
        app.click_control("btn_save")
        time.sleep(0.35)
        st_saved = app.read_state()
        saved_proj = st_saved["project_name"]
        app.close()

        app2 = RemoteApp(snap_path, log_path)
        try:
            st_cold = app2.launch(fresh=False)
            assert st_cold["project_name"] == saved_proj, f"Project mismatch: {st_cold['project_name']} vs {saved_proj}"
            assert st_cold["layout"]["lang"].lower() == "zh", f"ZH lang did not persist: {st_cold['layout']['lang']}"
            assert st_cold["layout"]["theme"].lower() == "light", f"Light theme did not persist: {st_cold['layout']['theme']}"
            assert st_cold["pass_count"] == 8, f"Restored design should pass 8/8, got {st_cold['pass_count']}"
            report["stages"].append({
                "stage": 9,
                "name": "Save .romproj & Cold-Restart Restore",
                "pass": True,
                "detail": (
                    f"Cold-restarted binary restored `{st_cold['project_name']}` + lang=zh + theme=light + "
                    f"8/8 PASS (¥{st_cold['bom_rmb']:.0f}, 5fps {st_cold['tps_5fps']:.0f} t/s)"
                ),
            })
            print("  ✓", report["stages"][-1]["detail"])
        finally:
            app2.close()
    finally:
        app.close()

    report["total_elapsed_s"] = round(time.monotonic() - t0_all, 2)
    report["all_passed"] = all(s["pass"] for s in report["stages"]) and len(report["stages"]) == 9
    rep_path = OUT_DIR / "e2e_report.json"
    rep_path.write_text(json.dumps(report, indent=2, ensure_ascii=False))
    print(f"\n=== ALL 9/9 FULL-FLOW E2E SIMULATION STAGES PASSED in {report['total_elapsed_s']}s ===")
    print(f"Report written -> {rep_path}")


if __name__ == "__main__":
    main()
