# Architecture Decision Records (ADRs) — ROM-3D Studio v3

This directory documents the foundational architecture decisions behind **ROM-3D Studio v3** (`rom-studio`), an agentic **Model-to-3D-Silicon Co-Design & Multi-Physics EDA Workbench** written in Rust + Makepad and integrated with local OpenAI Codex via MCP.

> **End-to-End Engineering Workflow Guide:** See [END_TO_END_DESIGN_AND_VERIFICATION_WORKFLOW.md](../END_TO_END_DESIGN_AND_VERIFICATION_WORKFLOW.md) for the complete 7-phase silicon design, `4× M5 Ultra` TB5 cluster real-inference fault injection, Verilator/`ngspice`/`wellen` waveform, FPGA-in-the-Loop, Foundry signoff, and Post-Silicon IC-in-the-Loop engineering methodology.

---

## ADR Index

| ID | Title | Status | Scope / Primary Codebase | Related Audit Gates |
|---|---|---|---|---|
| [ADR-0001](./ADR-0001-three-tier-multiphysics-engine.md) | Three-Tier Coupled Multi-Physics Engine (Tier-0 / Tier-1 / Tier-2) | **Accepted** | `src/physics/tier0_*.rs`, `tier1_verify.rs`, `tier2_signoff.rs` | `G6.1` (PASS) |
| [ADR-0002](./ADR-0002-model-agnostic-ai-to-rom-compiler.md) | Model-Agnostic AI-to-3D-ROM Compiler & HuggingFace Ingestion | **Accepted** | `src/physics/model_spec.rs`, `params.rs`, `tier0_system.rs` | `G1.2` (PASS) |
| [ADR-0003](./ADR-0003-host-enforced-codex-security-boundary.md) | Local-Only OpenAI Codex, 18-Tool MCP Bridge & Host Security Boundary | **Accepted** | `src/codex_bridge/*`, `src/bin/rom_mcp_bridge.rs`, `approval_modal.rs` | `G5.1` (**PASS**) |
| [ADR-0004](./ADR-0004-makepad-pro-eda-workbench-ux.md) | Makepad Quiet-Chrome EDA Shell, Resizable Splitters, Maximize & ParamTree | **Accepted** | `src/main.rs`, `src/theme.rs`, `splitter.rs`, `param_tree.rs`, `bottom_drawer.rs` | `G2.1`, `G2.2`, `G2.3`, `G3.1` (**ALL PASS** in v3.2) |
| [ADR-0005](./ADR-0005-interactive-2d-25d-3d-cad-and-waveform-probing.md) | Interactive 2D/2.5D/3D CAD Canvas, Dockable `〜 Scope` Oscilloscope (`wellen`) & Cross-Probing | **Accepted** | `src/physics/scope_sim.rs`, `src/widgets/eda_canvas.rs`, `bottom_drawer.rs`, `artifact_viewer.rs` | `G4.1`, `G4.2` (**PASS**, `D4: 15/15`, `Scope: 97.5/100`) |
| [ADR-0006](./ADR-0006-atomic-project-persistence-and-profile-branching.md) | Atomic `.romproj` Persistence, Cold-Restart Recovery & Profile Branching | **Accepted** | `src/workspace.rs`, `src/model.rs`, `workspace_modal.rs` | `G1.1`, `G1.3` (PASS) |
| [ADR-0007](./ADR-0007-autonomous-live-verification-and-eda-critic-gating.md) | Autonomous `--remote` Verification Harness & Principal EDA Critic Gating | **Accepted** | `src/ux_probe.rs`, `tools/record_v3_walkthrough.py`, `tests/codex_live_e2e.rs` | **11/11 PASS (`97.5/100 FLAGSHIP PASS`)** |

---

## System Architecture Overview

```mermaid
flowchart LR
    HF["AI Models (Built-in + HF config.json)"] --> M["ADR-0002 ModelArchitectureSpec"]
    M --> P0["ADR-0001 Tier-0 Live Solvers (<5ms)"]
    P0 --> P1["ADR-0001 Tier-1 SPICE/MNA & BCH-MC (~1s)"]
    P0 --> VCD["ADR-0005 Dockable Scope Tool (VCD + wellen v0.25)"]
    P1 --> P2["ADR-0001 Tier-2 Signoff Decks (.sp / .svrf / .tcl / .json)"]

    P0 --> UI["ADR-0004 Makepad Shell + ParamTree + Splitters"]
    P1 --> CAD["ADR-0005 2D/2.5D/3D CAD + SPICE3 & Dockable Scope Instrument"]
    VCD --> CAD
    UI --> WS["ADR-0006 Atomic .romproj / .romparam / Undo"]

    CDX["Local codex app-server"] <-->|"18 MCP Tools + 0600 Unix Socket"| SEC["ADR-0003 Host Security & ApprovalGate"]
    SEC <--> UI
    SEC <--> P1
    SEC <--> P2

    TEST["ADR-0007 --remote Harness + EDA Critic"] --> UI
```

---

## Traceability to Independent V3.4 Critic Audit (`97.5 / 100 FLAGSHIP PASS`)

Per [v3_4_final_eda_audit.md](../../v3_4_final_eda_audit.md) (superseding [v3_3_design_flow_ux_audit.md](../../v3_3_design_flow_ux_audit.md) & [v3_2_scope_eda_audit_final.md](../../v3_2_scope_eda_audit_final.md)), **11 of 11 gates PASS** (`0 PARTIAL`, `0 FAIL`, `0 Hard Caps tripped`):

- **Design Flow Alignment & UX Fluency (`Explore 1 → Physical 2 → Verify 3` + Global Instruments):** **`98.0 / 100 — FLAGSHIP PASS`** (unified Scope→Physical Die & sub-bank cross-probe coherence, independent `scope_dock_h` vs `drawer_h` memory, smooth `Verify 3` drawer tabs, working `⌘I` in maximized Scope).
- **Dockable `〜 Scope` Mixed-Signal Oscilloscope & RTL Logic Analyzer (`⌘4`):** **`97.5 / 100 — FLAGSHIP PASS`** (`D4: 15.0 / 15` perfect score — real IEEE-1364 `.vcd` + `wellen v0.25.7`, `Open .vcd` external loader + MCP `vcd_path`, 64-signal support, dual-bar chrome with unified `[⤢]`/`[⤡ Esc]`, pill-backed analog labels, 4-state `X`/`Z`, vertical scroll, and `←`/`→` auto-pan).
- **Full `ROM-3D Studio v3.4` Workbench:** **`97.5 / 100 — FLAGSHIP PASS`** (`43/100` v2 → `90.0` v3 → `95.0` v3.1 → `96.5` v3.2 → `96.0` v3.3 → **`97.5`** v3.4).
