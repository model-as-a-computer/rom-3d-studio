# ROM-3D Studio — UI/UX Design System & Normal-Usage Walkthrough Specification

> **Product**: **ROM-3D Studio** (*Model-as-a-Computer · 3D-ROM Physical Co-Design & Agentic DSE Workbench*)
> **Design DNA**: Traditional Tier-1 3D-IC EDA precision (**Synopsys 3DIC Compiler / Cadence Integrity 3D-IC**) × **Makepad Fab Lab** (`fab-elec-proofbar`, `TimeCursor`, integer-nm CAD grid) × **Aisle Studio** (push-layout dockable `Studio Agent`, zero-credential `Local Agent Onboarding` for **Codex** & **Octos**, host-owned default-deny `ApprovalModal`).
> **Engineering Ground Truth**: All displayed telemetry, geometries, physics, and TCO figures match [`model_v2_results.json`](file:///Users/ychen/home/model-as-a-computer/model_v2_results.json) (Qwen4-35B-A3B on SMIC 14nm BEOL-B2, V1 `6H W8A16` vs V2 `4×4H QAT-4.5b Via-Only`).

---

## 1. Visual Language & EDA Design Tokens

### 1.1 Obsidian EDA Dark Palette (Precision Engineering, Zero Consumer/Gaming Glow)
| Token | Hex | Role |
|---|---|---|
| `EDA_VOID` | `#0B0E14` | CAD viewport canvas background |
| `EDA_GRID_MINOR` | `#121722` | Fine nanometer/micron CAD grid lines |
| `EDA_GRID_MAJOR` | `#1C2433` | Major reticle / tile coordinate lines + ruler ticks |
| `SURFACE_BAR` | `#141821` | Top header, Proofbar strip, left tool rail, bottom status bar |
| `SURFACE_CARD` | `#1A1F2B` | Outliner cards, Inspector panels, Agent feed cards |
| `SURFACE_INSET` | `#10141C` | Monospace numeric fields, JSON payloads, waveform track background |
| `BORDER_HAIRLINE` | `#252C3B` | 1 px panel dividers and crisp CAD borders |
| `BORDER_ACTIVE` | `#3A455C` | Hovered / focused control outline |
| `INK_PRIMARY` | `#EDF1F7` | Primary titles, labels, active telemetry |
| `INK_SECONDARY` | `#9CA6BA` | Secondary metadata, axis labels, column headers |
| `INK_MUTED` | `#667085` | Rulers, grid coordinates, inactive layer tags |
| `ACCENT_BLUE` | `#0A84FF` | Active stage underline, selected 2D/2.5D/3D mode, Agent 2 px dock edge |
| `EDA_COPPER` | `#D9822B` | Cu TSV pillars, M6–M7 global power/bus routing |
| `EDA_SIGNAL` | `#38BDF8` | RDL high-speed channels, QSA prefetch overlap bars |
| `EDA_VIA_MASK` | `#A78BFA` | Via-4/Via-5 programming mask (model-upgradeable layers) |
| `STATUS_PASS` | `#30D158` | `*.req.splash` PASS pills, connected local agent, signoff OK |
| `STATUS_WARN` | `#FF9F0A` | Host Approval Modal amber chrome, thermal warning, UEP caution |
| `STATUS_FAIL` | `#FF453A` | DRC/BER/Capacity/TCO FAIL pills, hotspot critical alert |

### 1.2 Thermal FEM Color Ramp (Calibrated Perceptual Scale)
- `ΔT = 0.0 °C` (`#1D4ED8` deep sapphire) → `2.1 °C` (`#06B6D4` cool cyan, UEP Scale/Router safe zone) → `3.8 °C` (`#10B981` emerald) → `5.0 °C` (`#F59E0B` amber) → `6.2 °C peak` (`#EF4444` crimson, 16K MAC core peak).

### 1.3 Typography
- **UI Chrome**: `Inter` / `SF Pro Display` — 13 px bold section headers, 12 px medium controls, 11 px secondary metadata.
- **Engineering Telemetry & CAD Rulers**: `Roboto Mono` / `JetBrains Mono` (strict tabular numerals) — 11 px Proofbar metrics, 10 px rulers/coordinates (`X: 11,420 µm`), 10.5 px JSON/RTL/ECC tables.

---

## 2. Shell Layout & Persistent EDA Chrome

```
┌─────────────────────────────────────────────────────────────────────────────────────────────────┐
│ Row 1 (40px): ROM-3D Studio │ Qwen4-35B · SMIC-B2 │ ①Model ②Physical ③ECC ④Sim ⑤Signoff │ ✦Agent│
├─────────────────────────────────────────────────────────────────────────────────────────────────┤
│ Row 2 (32px) *.req.splash Proofbar: [CAP] [BER] [DEC 5fps] [TTFT] [ΔT] [PWR] [BOM 10K] [DRC]   │
├────┬──────────────┬─────────────────────────────────────────────────────────┬───────────────────┤
│Tool│ Left Outliner│ Main EDA Canvas / Stage Workspace                       │ ║ Studio Agent    │
│Rail│ & Layer Stack│  • Top HUD: [2D | 2.5D | 3D]  [- 140% + Fit]  [Overlay] │ ║ ● Codex·gpt-5.4 │
│40px│ (236px)      │  • Center: High-precision CAD / DAG / TimeCursor        │ ║ Context Strip   │
│    │              │  • Cross-probing + XYZ gizmo + µm scale bar             │ ║ Typed Feed      │
│    │              │                                                         │ ║ Starter Chips   │
│    │              │                                                         │ ║ Composer        │
├────┴──────────────┴─────────────────────────────────────────────────────────┴───────────────────┤
│ Row 4 (26px) Status Bar: Selected Tile/Bank/Layer · Cursor (X,Y,Z µm) · PDK · Zoom Scale Bar    │
└─────────────────────────────────────────────────────────────────────────────────────────────────┘
   (║ = 2px #0A84FF blue push-layout edge; toggleable Right 390px ↔ Bottom 248px via Dock button)
```

### 2.1 Aisle Studio Agent Integration Rules (Strict Fidelity to ADR 0003)
1. **Push-Layout Sibling Only**: Opening `Studio Agent` (`⌘J`) resizes the workspace cleanly; it NEVER floats over or occludes the 2D/2.5D/3D viewport. Supports Right dock (`~390 px`) and Bottom dock (`~248 px`).
2. **Clean Chat Header (No Runtime Dropdown in Chat)**: Header contains ONLY `✦ Studio Agent`, read-only active runtime status pill (`● Codex · gpt-5.4` or `● Octos · coding-full`), `⚙` button (opens dedicated **Local Agent Onboarding** view), `Dock ↓/→`, and `✕`.
3. **Live Host Context Strip**: Directly below chat header, displays `Context: <Stage> · <Selected Object> · <PDK/Branch>` + active safety policy chip (`Safe preview`).
4. **Typed Ledger Feed (`AgentFeedItem`)**: Distinct visual cards for `User`, collapsible `Tool` (`rom.pdk_check_beol`, `rom.ecc_sweep`, `rom.solve_pareto_3d`, `rom.thermal_fem_3d`, `rom.skydive_sim`), `Assistant`, `Preview` (inline diff + `[ Apply ]` `[ Discard ]` `[ Undo ]`), and `Approval`.
5. **Dedicated Local Agent Onboarding (`agent_onboarding`)**: Zero credential storage; selects between `Codex (OpenAI Codex CLI)` via `codex app-server --stdio` (JSON-RPC 2.0), `Octos (Local Octos Profiles)` via `octos serve --stdio` (OUP `octos-ui/v1alpha1` / ACP fallback), and `Claude Code`; verifies local account; configures model/Octos profile, reasoning effort, mutation safety policy, and collapsible `Advanced settings` transport diagnostics.
6. **Host-Owned Default-Deny `ApprovalModal`**: Gates `RequiresHumanApproval` actions (base-die resize, stack count change 6H→4H, Via-Only mask freeze, MPW tape-out export) with amber header, `Default deny` countdown, structured Impact table (`Action / Target / Risk & Scope / Reversible`), expandable `Technical details (JSON)`, `[ Deny (Esc) ]`, and `[ Approve Once ]`.

---

## 3. Seven-Screen Normal-Usage Walkthrough Storyboard

All metrics are pinned directly to [`model_v2_results.json`](file:///Users/ychen/home/model-as-a-computer/model_v2_results.json):

| # | Mockup File | Stage & View | Key Engineering Story & UI Elements |
|---|---|---|---|
| **01** | `01_stage1_model_dag_alert.png` | **Stage 1: Model & Quant** (Alert State · V1 `6H W8A16`) | Real SMIC 14nm BEOL-B2 + Skydive `5fps×256` loaded onto V1 `6H W8A16` (400 mm², 4K MAC, SECDED). Proofbar flashes **5 RED gates**: `CAP 34.67/39.75 GB`, `BER 0.00%`, `DEC 0 t/s`, `BOM ¥7,968`, `DRC 153 µm`. Center displays Qwen4-35B-A3B 40-layer DAG (30 GDN + 10 QSA + Layer-0 Engram + MoE sensitivity heatmap) & Q1–Q5 budget table. Right-docked `Studio Agent` (`● Codex · gpt-5.4`) executes 3 diagnostic MCP tools and explains the root causes. |
| **02** | `02_stage2_2d_floorplan_zoom.png` | **Stage 2: Physical — 2D Floorplan (Zoomed In 240%)** | Precision 2D nanometer CAD view of `450 mm²` base die (`21.21 × 21.21 mm`), `760 µm` edge margin, `4 × 95 mm²` ROM tiles, 16 distributed TSV islands, `16K MAC` + `128 MiB SRAM` floorplan, top/left `µm` coordinate rulers, zoom controls `[- 240% + Fit 1:1]`, plus high-magnification inset showing `10 µm` hybrid bond pad pitch, `2.5 µm` Cu TSV pillars, and `Via-4/5` programming grid. Left panel has Outliner + Layer Visibility stack (`M1–M3`, `Via-4/5`, `M6–M7`, `Cu TSV`, `Bond Pads`, `UEP Zone`). Agent shows staged `Preview` card for **Branch A (`4×4H QAT-4.5b`)** with `[ Apply ]` `[ Discard ]`. |
| **03** | `03_stage2_2p5d_exploded_stack.png` | **Stage 2: Physical — 2.5D Exploded Stack + Approval Modal** | Smooth view switch to **2.5D Exploded Isometric** (`Z-Spread: 72%`). Renders 16 ROM dies (`4 tiles × 4H`) hovering cleanly over the `450 mm²` base compute die with glowing vertical `38,400`-wire Cu TSV bundles and violet `Via-4/5` model-upgrade mask callouts. Clicking `[ Apply ]` on Branch A brings up the Aisle-Studio-style centered **Host Operator Approval Modal** (`⚠ Operator Approval Required · Default deny · 09:58`, Base die `400→450 mm²`, `6H→4H`, `4K→16K MAC`, `BCH-512`, `Deny (Esc)` / `Approve Once`). |
| **04** | `04_stage2_3d_thermal_ber_twin.png` | **Stage 2: Physical — 3D Thermal & BER Digital Twin (All-Green)** | Post-approval state! **All 8 Proofbar gates turn GREEN** (`CAP 22.49 GB`, `BER 100.0%`, `DEC 728 t/s`, `TTFT 375 ms`, `ΔT 6.2°C`, `PWR 17.0W`, `BOM ¥5,859`, `DRC 760 µm`). Viewport is in **3D Digital Twin** perspective cutaway with **`Thermal ΔT`** overlay active: calibrated FEM heatmap shows warm `16K MAC` core (`ΔT 6.2°C` peak / `61.2°C`) vs cool cyan `128 MiB SRAM` + **UEP Scale/Router Protected Zone** (`ΔT 2.1°C` avg), copper TSV thermal pillars, and XYZ camera gizmo. Agent feed shows `✓ Applied · 8/8 Gates PASS` with `[ Undo ]`. |
| **05** | `05_stage4_sim_skydive_timecursor.png` | **Stage 4: Sim & Skydive — Synchronized TimeCursor Cockpit** | Top-left: synchronized 3D mini-twin lighting active `Tile 2 / Die 1 / Bank 4`. Top-right: dual engineering charts — **BCH-512 (t=4) vs SECDED Yield vs BER** (`100.0%` vs `0.00%` @ `1e-5`) and **Skydive 5fps×256 Roofline (`728 t/s` / `+MTP 1,092 t/s`)**. Bottom: interactive Makepad Fab Lab **`TimeCursor`** 40-layer hardware execution waveform (`0.00–1.37 ms/tok`) showing GDN (30L), QSA (10L, `19.4%` overlap), Layer-0 Engram async prefetch, and Skydive 5fps ViT concurrency at `t = 0.74 ms`. Agent docked cleanly on right verifying zero throttling (`17.0 W` steady / `26.5 W` burst). |
| **06** | `06_agent_onboarding_codex_octos.png` | **Dedicated Local Agent Onboarding (Codex & Octos)** | Full-page Aisle Studio onboarding view reached via `⚙` (never cluttered inside chat!). Shows zero-credential banner, **Card 1: Local Agent Runtime & Account** (`Codex (OpenAI Codex CLI)` + `Octos (Local Octos Profiles)` + `Claude Code`, green verified status for local CLI), **Card 2: Model, Reasoning Effort & Safety Policy** (`gpt-5.4` / `Octos: coding-full`, effort `High`, `Preview draft edits first · Ask operator on mask/tape-out`), and expanded **`▾ Advanced settings`** showing `codex app-server --stdio (JSON-RPC 2.0)` / `octos serve --stdio (OUP octos-ui/v1alpha1)` and `rom-mcp-bridge (18 EDA tools)`. |
| **07** | `07_stage5_signoff_tapeout.png` | **Stage 5: Signoff, TCO Pareto & 6-Deliverable Tape-Out Bundle** | Executive engineering signoff & release view. Left: 2D **Volume × Bonding TCO Pareto Chart** comparing `4×4H QAT-4.5b (¥5,859 @ 10K · ¥3,742 @ 100K)` vs `32GB 3D-DRAM (¥5,818–¥6,993)` vs `Jetson Thor (¥24,990)` + `*.req.splash` formal proof table (`8/8 PASS`). Right-center: **6-Deliverable Compiler Output Manifest** (1. Via-Only OASIS/GDSII Masks, 2. Base Compute Microcode, 3. Layer→Tile/Die/Bank Physical Addr Map, 4. FPGA/RTL Verification Vectors, 5. Capacity/BW/Power/Thermal/Yield Report, 6. QAT-4.5b Training Constraints JSON) with checksums & `[ Export Tape-Out Bundle ]`. Right-docked Agent switched to `● Octos · coding-full` confirming full regression & signoff readiness. |

---

## 4. Target Makepad Fab Lab Widget Architecture (Phase 2 Blueprint)

Every element designed in Phase 1 maps 1-to-1 to a native Rust Makepad widget in `/Users/ychen/home/model-as-a-computer/rom-studio/`:
1. `src/model.rs` — Deterministic V2 engineering physics, BER/BCH, thermal, Skydive latency, and TCO solver (exact numerical parity with `engineering_model_v2.py`).
2. `src/widgets/proofbar.rs` — Interactive 8-gate `*.req.splash` requirements proofbar (`fab-elec-proofbar` pattern).
3. `src/widgets/eda_viewport.rs` — Custom GPU `Sdf2d` interactive canvas supporting smooth **2D Floorplan** (zoomable from full die down to `10 µm` bond-pad & TSV grid with `µm` rulers), **2.5D Exploded Stack** (interactive Z-spread slider & isometric die picking), and **3D Thermal/BER Digital Twin** (interactive yaw/pitch rotation, cutaway, calibrated FEM heatmap, UEP zone highlight, XYZ gizmo, cross-probing).
4. `src/widgets/model_dag.rs` — Interactive Stage 1 Qwen4-35B-A3B 40-layer DAG, sensitivity bars, and SMIC BEOL / Quantization controls.
5. `src/widgets/ecc_compiler.rs` — Interactive Stage 3 BCH-512 vs SECDED BER yield curve plot, UEP bit-plane allocator, and Via-Only mask diff viewer.
6. `src/widgets/time_cursor.rs` — Interactive Stage 4 `TimeCursor` 40-layer hardware waveform scrubber + Skydive 5fps roofline & live 3D mini-twin sync.
7. `src/widgets/signoff_view.rs` — Interactive Stage 5 TCO Pareto comparison chart + 6-deliverable tape-out bundle checklist.
8. `src/widgets/agent_pane.rs` — Push-layout dockable `Studio Agent` (Right ↔ Bottom dock, read-only `● Codex · gpt-5.4` / `● Octos · coding-full` pill, `⚙` setup button, live `Context:` strip, typed `User/Tool/Assistant/Preview/Approval` ledger, starter chips).
9. `src/widgets/agent_onboarding.rs` — Full Aisle-Studio-faithful `Local Agent Onboarding` page (`Codex` + `Octos` + `Claude Code`, account verification, effort/policy selectors, collapsible `Advanced settings`).
10. `src/widgets/approval_modal.rs` — Host-owned default-deny `Operator Approval Modal` (`Esc` denies, `Approve Once` commits atomic branch diff).
11. `src/ux_probe.rs` — Deterministic widget rect & state probe (`ROM_STUDIO_UX_REPORT`) enabling `makepad-remote` automated offscreen walkthrough video recording.
