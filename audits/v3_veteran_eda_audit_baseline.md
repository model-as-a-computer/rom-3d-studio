# Principal EDA/CAD Workbench Audit — `ROM-3D Studio v2` (Baseline)

**Auditor:** `veteran-eda-tool-critic` (Independent 20-Year Principal EDA/CAD Tool Architect — Cadence Virtuoso / Synopsys PrimeTime & Fusion Compiler / Ansys RedHawk-SC / Keysight ADS / Siemens Calibre)  
**Target:** `/Users/ychen/home/model-as-a-computer/rom-studio`  
**Verdict:** **HARD FAIL — `43 / 100`**  
**Hard Caps Tripped:**
1. **HARD CAP #1 (`<= 72/100`, AUTOMATIC FAIL):** Zero `New` / `Open` / `Save` / `Save As` (`.romproj`), zero saved/loadable parameter snapshots, and 100% hardcoded to a single AI model (`Qwen4-35B-A3B`).
2. **HARD CAP #2 (`<= 74/100`, AUTOMATIC FAIL):** Zero draggable splitters anywhere — every panel, drawer, and chart split uses hardcoded pixel sizes or fixed ratios.
3. **HARD CAP #3 (`<= 74/100`, AUTOMATIC FAIL):** Zero per-viewport / plot / table / drawer maximize & restore (`⤢` / double-click / `Esc`).
4. **MANDATORY P0 DEDUCTION (`-8+ pts` in D3):** Exploration parameters are a flat, uncollapsible vertical wall instead of a collapsible hierarchy tree.

---

## Scorecard (D1–D6)

| Dimension | Weight | Score | Status | Primary Forensic Evidence |
|---|---:|---:|---|---|
| **D1. Project, Model & Parameter Lifecycle** | 20 | **4** | **FAIL (Cap #1)** | Zero `.romproj` Save/Save As/Load (`src/main.rs:528`); 100% Qwen4-35B hardcoded (`src/physics/params.rs:7,71-88`, `src/physics/tier0_system.rs:355-372,800`); no Undo/Redo (`src/model.rs:103-144`); destructive 2-state `btn_branch` toggle (`src/main.rs:1265-1277`). |
| **D2. Workspace Windowing, Splitters & Maximize** | 20 | **6** | **FAIL (Cap #2 & #3)** | Fixed `252px`/`376px`/`214px`/`222px` panes (`src/main.rs:172,415,423`, `src/widgets/bottom_drawer.rs:29,87,418`), fixed `0.46`/`0.59`/`0.5×0.5` splits (`src/widgets/eda_canvas.rs:419,432,872-873`), zero maximize/restore; `+` zoom button clipped off-screen (`v2_kf04`, `v2_kf05`), inspector pushed below fold (`v2_kf01`). |
| **D3. Design Hierarchy & Parameter Ergonomics** | 15 | **5** | **FAIL (P0 -8+)** | Flat uncollapsible 12-row enum wall (`src/main.rs:200-299`); no tree/search/custom numeric entry/sliders/sweep range picker/editable limits/baseline-diff markers; `via_only_rom` (`src/physics/params.rs:511`) unexposed in UI. |
| **D4. Interactive EDA/CAD Canvas & Waveforms** | 15 | **7** | **FAIL** | 2D zoom clamped dead (`src/widgets/eda_canvas.rs:649`); zero pan/box-zoom/fit/ruler/A-B waveform cursors; 8 `GateChip` buttons unwired (`src/main.rs:144-151`); Base 8-block floorplan & TSV/UEP visuals hardcoded (`src/widgets/eda_canvas.rs:672-681,741-751`); TimeCursor bank drawn on wrong die (`src/widgets/eda_canvas.rs:711`, `v2_kf04`); missing `D4`/`D5` for 6H (`src/main.rs:359-363`). |
| **D5. Agentic Co-Design Without Menu Bloat** | 15 | **11** | **PARTIAL** | Real local `codex app-server` + `0600` Unix MCP socket + ADR-0003 `ApprovalModal` verified live. Gaps: no project/model/maximize MCP tools (`src/codex_bridge/mcp_server.rs:136-267`); broken async approval resume (`mcp_server.rs:469-473`); 6-line/6-slot chat truncation (`agent_pane.rs:67,306`); 7 advertised `⌘K` shortcuts unwired (`main.rs:1703-1725`). |
| **D6. Multi-Physics & Numerical Credibility** | 15 | **10** | **PARTIAL** | Real 3D CTM SOR, Thomas MNA RC bitline & PDN SOR, exact Binomial BCH, SHA-256 export. Flaws: KCL-violating `0.82^z` PDN hack (`tier0_circuit.rs:291`), PVT-blind power/leakage/timing (`tier0_system.rs:344-442`), decoupled Suhir bow (`tier0_system.rs:305-342`), discarded `ngspice`/stub `verilator` (`tier1_verify.rs:141-165,207-231`), non-compiling HSPICE/RedHawk/Calibre templates (`tier2_signoff.rs:139-235`), `.take(8)` hiding 2 of 10 artifacts (`eda_canvas.rs:1121`). |
| **TOTAL** | **100** | **43** | **HARD FAIL** | Raw sum 43/100 (capped below 72/100 by Caps #1, #2, #3). |

---

## P0 Must-Fix Blockers
1. **[P0-01 | D1]** Project workspace persistence (`New` / `Open` / `Save` / `Save As` `.romproj` + dirty `*` + restart reload).
2. **[P0-02 | D1]** Decouple `ModelArchitectureSpec` from silicon physics (`>= 4` built-in models + custom JSON / HF `config.json` import driving capacity, TimeCursor layers, Pareto, BOM, and Tier-2 exports).
3. **[P0-03 | D1]** Multi-snapshot Profile Manager (Save / Load / Duplicate / Delete / `.romparam.json` / A-B-C diff) + Undo/Redo stack (`⌘Z` / `⇧⌘Z`).
4. **[P0-04 | D2]** Real draggable splitters across EVERY pane & sub-pane (`Inspector | Center`, `Center | Right Codex`, `Canvas / BottomDrawer`, `Work / Bottom Codex`, Explore `Twin | Right` & `Pareto / Diff`, Verify 2×2), eliminating fixed pixels and the `vec_y_offset` hack.
5. **[P0-05 | D2]** Per-viewport / plot / table / drawer Maximize & Restore (`⤢` button + double-click titlebar + `Esc`).
6. **[P0-06 | D3]** Collapsible hierarchical Exploration Parameter Tree (expand/collapse nodes, search/filter, baseline-diff dots, custom numeric entry/sliders, editable gate limits, `via_only_rom` control).
7. **[P0-07 | D4]** Fix dead 2D zoom clamp (`eda_canvas.rs:649`); add true cursor-centered zoom (`0.5×..20×`), pan, box-zoom, Fit (`F`), 2D spatial measurement ruler (`M`), and A/B waveform cursors (`Δt`/`ΔV`) on SPICE3 & TimeCursor.
8. **[P0-08 | D6]** Remove KCL-violating `0.82^z` PDN attenuation hack (`tier0_circuit.rs:291`) and couple PVT corner (`Vdd`, `T_sink`, process) into dynamic power, subthreshold leakage, Fmax, and thermal `ΔT`.

## P1 Daily-Driver EDA Gaps
9. **[P1-01 | D4]** Dynamic Base floorplan geometry/labels (reflecting `4K..16K` MAC & `base_area_mm2`), TSV/UEP layout matching active parameters, fix wrong-die TimeCursor bank lighting (`active_z - 1 == sample.active_die`), hide ROM BER on Base die, dynamic `D0..D(H-1)` Z-tier switcher (supporting `D4`/`D5` on 6H).
10. **[P1-02 | D4]** Bidirectional cross-probing: wire all 8 `GateChip` buttons & Constraints rows to jump to the failing plot/overlay; click Base/ROM blocks to inspect parameters/power; click Tier-2 manifest rows to open an inline deck/report viewer.
11. **[P1-03 | D3/D4]** Custom Pareto sweep axis/range picker + auto-ranging axes (no border clamping at `1K` volume or `+MTP`).
12. **[P1-04 | D5]** Full-lifecycle Codex MCP tools (`project_{new,load,save}`, `load_model`, `profile_{save,load,list,diff}`, `undo`/`redo`, `custom_sweep`, `set_constraints`, `viewport_maximize`), non-blocking Tier-1 mutex release, and clean approval resume back into Codex.
13. **[P1-05 | D5]** Scrollable full-history Codex transcript (replacing 6-slot `max_lines: 6` truncation) + Copy + Cancel Turn + New Thread.
14. **[P1-06 | D5]** Expand `⌘K` Command Palette (fuzzy search, ↑/↓ keyboard nav, full action coverage) and implement ALL advertised keyboard shortcuts (`1/2/3`, `⌘S`, `⇧⌘S`, `⌘O`, `⌘N`, `⌘Z`, `⇧⌘Z`, `⇧⌘V`, `⇧⌘P`, `⌥2`, `⌥5`, `⌘.`, `⌥S`, `⌘,`, `F`, `M`, `Esc`).
15. **[P1-07 | D6]** Honest Tier-1 external tool parsing/labeling, syntax-valid Tier-2 HSPICE/RedHawk/Calibre exports, dynamic `base_<mac>_mac_sched.asm`, and show all 10 artifacts in Verify Card 4.
16. **[P1-08 | D6]** Solver Assumptions, SOR convergence residuals, and Tier-1→Tier-0 calibration scale inspector.

## P2 Visual Craft & Polish
17. **[P2-01 | D2]** Responsive `ctx_bar` (zero clipping of `+`/`-`/`Warpage µm`), auto-sized Pareto/Verify callouts & badges, bar-label vertical clearance.
18. **[P2-02 | D4]** 8×8+ solved heatmap grid on 3D/2.5D ROM tiers + full 360° orbit with painter sort.
19. **[P2-03 | D4/D6]** Live dynamic TimeCursor strings (no hardcoded `19.4%` / `22.4µs` / `16K MAC`) and consistent `:.2f` ECC yield formatting.
20. **[P2-04 | D6]** Couple Suhir warpage to BEOL/TSV Cu fill and validate `4 × tile_mm2` vs `base_area_mm2`.

---

## Mandatory V3 Re-Audit Acceptance Gates (`>= 90 / 100` Required)
- **G1.1**: `.romproj` New / Open / Save / Save As + dirty `*` + cold-restart state restore.
- **G1.2**: `>= 4` built-in AI models + custom JSON / HF `config.json` importer dynamically driving all solvers & TimeCursor.
- **G1.3**: Named parameter profiles (Save / Load / Compare A/B/C) + Undo/Redo (`⌘Z` / `⇧⌘Z`).
- **G2.1**: Interactive draggable splitters on ALL panes & sub-panes (verified live via mouse drags in video).
- **G2.2**: Per-viewport / plot / drawer Maximize & Restore (`⤢` / double-click / `Esc`) verified on `>= 4` distinct views.
- **G2.3**: Zero toolbar, label, or below-fold clipping at `1600×960`.
- **G3.1**: Collapsible Parameter Hierarchy Tree + live search + custom numeric entry + editable gate limits + custom sweep ranges.
- **G4.1**: Working 2D zoom (`0.5×..20×`), pan, box-zoom, Fit (`F`), and 2D spatial measurement ruler (`M`).
- **G4.2**: Interactive A/B waveform cursors (`Δt`/`ΔV`) + bidirectional cross-probing (`GateChip` / die block / `D0..D5` / fixed die-Z check).
- **G5.1**: Full-lifecycle Codex MCP tools + scrollable full-history transcript + every `⌘K` shortcut wired.
- **G6.1**: KCL-valid 3D PDN IR-drop + true PVT-coupled power/leakage/ΔT + valid Tier-2 exports + inline artifact viewer + solver residual inspector.
