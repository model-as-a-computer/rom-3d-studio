# Cold Verification Re-Audit — `ROM-3D Studio v3.4`

**Auditor:** Independent 20-Year Principal EDA/CAD Tool Architect & Staff IC Design Methodology Lead  
**Target:** `/Users/ychen/home/model-as-a-computer/rom-studio`  
**Audit Date:** 2026-12-20  
**Audit Scope:** Cold verification of all 5 V3.3 flow findings (`P1-A`–`P1-E`) across freshly rendered keyframes (`v3_kf01`, `v3_kf10`, `v3_kf16_scope_mixed_signal.png`, `v3_kf17_scope_ss85_max.png`) and modified source (`src/main.rs`, `src/widgets/eda_canvas.rs`, `src/physics/scope_sim.rs`, `src/codex_bridge/mcp_server.rs`).

---

## 1. Item-by-Item Verification (`P1-A` through `P1-E`)

| Item | Requirement | Verdict | Forensic Code & Pixel Evidence |
|---|---|---|---|
| **`P1-A`** | Unified Scope vs. TimeCursor Cross-Probe Coherence | **VERIFIED PASS** | `src/main.rs:780-808` no longer clobbers `st.time_cursor`. In `v3_kf16`, the conflicting `TimeCursor active on D2` banner is completely gone — replaced by **`〜 Scope Cross-Probe · D1 @ 9.22ns (GDN_MAC)`** (`eda_canvas.rs:1331-1371`), 100% coherent with `Cross-Probe · ROM Die D1`, Scope bar `D1`, and live cyan sub-bank highlight **`B0`** decoded directly from `rom_addr` (`0x4101C0`)! |
| **`P1-B`** | Eliminate Triple Headers & Duplicate `[⤢]`/`[⤡ Esc]` | **VERIFIED PASS** | Redundant internal Scope header & duplicate maximize button cleanly removed (`v3_kf16`, `v3_kf17`). Live measurement pill (`Δt=+15.1ns Δbl=+24mV ECC:3f D1` docked; `SS 85° A:9.2 B:24.4 Δt=+15.1ns(+10.9c) Δbl=-10mV ECC:12/0 D1` maximized) renders crisply inside `scope_bar` (`src/main.rs:1518-1548`) with a single unified `[⤢]`/`[⤡ Esc]` owned by `BottomDrawer`. Reclaimed `+28px` restores ALL `190mV/0mV`, `43mV/0mV`, `33W/0W` pill-backed scale labels in docked `v3_kf16`! |
| **`P1-C`** | Fix 2D `T2`/`T3` vs. `UEP Cool` Split-Screen Collision | **VERIFIED PASS** | `src/widgets/eda_canvas.rs:1376-1382` shifts `T2 · D1` / `T3 · D1` cleanly above `UEP Cool · 56.0°C · 10.0µm` (`v3_kf16`: zero text overlap, crisp margins). |
| **`P1-D`** | Independent `scope_dock_h` vs. `drawer_h` & Smooth `Verify 3` Tabs | **VERIFIED PASS** | `src/main.rs:745-747, 1591-1610` cleanly separates `scope_dock_h` (`380px`) from `layout.drawer_h` (`222px`), and `show_drawer = ((!is_verify || st.drawer_open) && ...)` prevents clicking non-Scope drawer tabs under `Verify 3` from collapsing the dock. |
| **`P1-E`** | `⌘I` in Max Scope, `ECC 99.98%`, `MCP 18`, External `.vcd`/`.fst` | **VERIFIED PASS** | `⌘I` toggles `scope_max_show_insp` live while Scope is maximized (`src/main.rs:1463-1467, 3293-3308`); `Live Diff` now prints `ECC 99.98%` matching the top proof strip verbatim (`v3_kf10`, `v3_kf17`); `src/main.rs:413` updated to `"MCP 18 tools"`; `Open .vcd` button (`src/main.rs:2380-2414`, visible in `v3_kf16`/`v3_kf17`) + optional `vcd_path` in MCP `rom_run_scope_sim` (`mcp_server.rs:1443-1445`) + lifted `take(64)` cap (`scope_sim.rs:588`). |

---

## 2. Final Quantitative Verdict (`v3.4`)

| Audit Metric | V3.3 | **V3.4** | Status |
|---|---:|---:|---|
| **Design Flow Alignment & UX Fluency** | 94.0 / 100 | **98.0 / 100** | **FLAGSHIP PASS** |
| **Refactored Dockable `〜 Scope` Instrument** | 94.5 / 100 | **97.5 / 100** | **FLAGSHIP PASS** |
| **Overall `ROM-3D Studio v3.4` Workbench** | 96.0 / 100 | **97.5 / 100** | **FLAGSHIP PASS (`>= 95/100`, 0 Hard Caps, 11/11 Gates PASS)** |

**Dimension Breakdown (`97.5 / 100`):**
- **D1. Project, Model & Parameter Lifecycle:** `19.5 / 20`
- **D2. Workspace Windowing, Splitters & Maximize:** `19.5 / 20`
- **D3. Design Hierarchy & Parameter Ergonomics:** `14.5 / 15`
- **D4. Real Interactive EDA/CAD Canvas & Waveform Tooling:** `15.0 / 15`
- **D5. Agentic Co-Design Without Menu Bloat:** `14.5 / 15`
- **D6. Multi-Physics & Numerical Credibility:** `14.5 / 15`

---

## 3. Only Remaining Optional Micro-Nits (Pure P2 Perfectionism)
1. **`src/main.rs:2381-2393` (`Open .vcd` File Picker Precedence):** When `signoff_out/scope_runs` already has `.vcd` files, `Open .vcd` cycles local runs and only falls back to the OS file picker when `vcds.is_empty()`. Adding `Shift+Click` (or an explicit `Browse…` option) to always trigger the native `.vcd`/`.fst` file chooser makes opening external Verilator dumps from arbitrary directories 1-click even after local runs exist.
2. **Long-Term Nice-to-Haves:** Signal search/reorder inside Scope, cross-platform clipboard fallback for `pbcopy` (`src/main.rs:2439`), compact `1280x800` `ctx_bar` when both sidebars remain open, and nonlinear per-cell `k_Si(T(x,y,z))` / composite-laminate Suhir refinement.

**Sign-Off:** From `43/100 HARD FAIL` (v2) to **`97.5/100 FLAGSHIP PASS`** (v3.4), `ROM-3D Studio` now meets Principal EDA/CAD workbench standards in both engineering depth and daily-driver flow coherence. Ship it.
