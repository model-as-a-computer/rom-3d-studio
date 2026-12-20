# ROM-3D Studio v2 — Principal EDA/DSE & Agentic Workbench Pre-Code UX Audit Report

- **Judge**: `pro-eda-dse-ux-judge` (Independent Principal 3D-IC EDA Architect + AI Hardware DSE Researcher)
- **Round 1 Verdict**: `FAIL` (`87.3 / 100`) — Flagged non-monotonic Pareto frontier, mashed 6-row constraints & mixed slack signs, 1.0 µm hybrid bond pitch error, and frozen PVT corner physics.
- **Round 2 Verdict**: **`PASS` (`97.0 / 100` — Cleared for V2 Implementation)**

## Round 2 Rubric Scorecard (Pass Gate: >= 92/100 overall AND >= 88% per dimension)

| Dimension | Round 1 | Round 2 | % | Gate | Status |
|---|---:|---:|---:|---:|:---:|
| 1. Pro EDA/DSE Fluency & Workflow Rigor | 25.0 / 30 | **29.1 / 30** | 97.0% | >= 88% | **PASS** |
| 2. Zero-Menu-Bloat Agentic UX & Codex-Only Discipline | 23.1 / 25 | **24.4 / 25** | 97.6% | >= 88% | **PASS** |
| 3. Visual Restraint, Hierarchy & Information Craft | 22.6 / 25 | **24.2 / 25** | 96.8% | >= 88% | **PASS** |
| 4. Real Tier-0/1/2 Multi-Physics & Numerical Fidelity | 16.6 / 20 | **19.3 / 20** | 96.5% | >= 88% | **PASS** |
| **TOTAL** | **87.3 / 100** | **97.0 / 100** | **97.0%** | **>= 92.0** | **PASS** |

## Approved Reference Artifacts
- Spec: `ui-design/ROM_Studio_Pro_UX_v2_Spec.md`
- Explore (`Pareto + 3D Twin + 8 Atomic Positive-Slack Constraints`): `ui-design/v2_mockups/v2_01_explore_pareto_split.png`
- Physical (`2D Floorplan + Die Z-Tier + 10.0 µm Bond + TimeCursor 40L`): `ui-design/v2_mockups/v2_02_physical_2d_2p5d_probe.png`
- Verify (`Corner-Coupled SS 85°C Tier-0/1/2 + SPICE3 + IR/Suhir + BER`): `ui-design/v2_mockups/v2_03_verify_tier012_spice.png`
- Verify Approval Gate (`Centered Scrimmed Host Default-Deny Modal`): `ui-design/v2_mockups/v2_03b_verify_approval_modal.png`
- Command Palette & 2.5D (`⌘K + Z-Spread 3.2× + Wide Bottom-Docked Codex`): `ui-design/v2_mockups/v2_04_command_palette_agentic.png`
- Codex-Only Local Setup (`codex app-server + MCP 10-Tool Registry + Offline Fallback`): `ui-design/v2_mockups/v2_05_codex_only_onboarding.png`

## Implementation Guardrails Carried Into V2 Rust Build
1. Live 36-point Pareto sweep driven strictly by real Rust Tier-0 solves (with explicit `MTP 1.5×` toggle if plotted on frontier).
2. True 8-block `450 mm²` Base Logic floorplan when `Base` is selected in the `Base | D0 | D1 | D2 | D3` Z-tier bar.
3. Live `Vision Stream (1/2/5 fps)` (`17.0 W` vs `26.5 W`) coupled directly into the 3D CTM Thermal & PDN IR-Drop solvers.
4. Full degraded/unauthenticated Codex onboarding branch (`codex login` instructions + custom binary path + `Continue Offline (No Agent)`).
