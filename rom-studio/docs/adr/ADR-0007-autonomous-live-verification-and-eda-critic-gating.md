# ADR-0007: Autonomous Live GUI Verification (`--remote` Harness), Video Telemetry & Independent Principal EDA Critic Gating

- **Status:** Accepted (Operational in v3; Achieved `90 / 100 PASS` on independent cold re-audit)
- **Date:** 2026-12-19
- **Primary Code:**
  - `src/ux_probe.rs`
  - `tools/record_v3_walkthrough.py`
  - `tools/frames_to_mp4.swift`
  - `tests/codex_live_e2e.rs`
  - `v3_veteran_eda_audit_baseline.md`
  - `v3_veteran_eda_audit_final.md`

---

## 1. Context

Early static image mockups and superficial self-reviews can produce inflated UX scores while hiding real broken interactions (flat parameter walls, unresizable panes, clipped buttons, off-die highlights, broken persistence, or narrow-window panics). To hold ROM-3D Studio to genuine commercial-EDA engineering standards, verification must exercise the **real compiled binary**, inspect **unedited live video & keyframes**, and submit to an **independent, adversarial Principal EDA Critic**.

---

## 2. Decision

Establish a **3-Layer Automated Verification & Independent Audit Gate**:

### Layer 1: Rust Physics, Persistence & Live Codex E2E Tests
- `cargo test --lib` (`7/7` tests) verifies Tier-0 ground-truth calibration, KCL monotonic 3D PDN IR-drop, PVT + multi-model coupling, monotonic Pareto sweeps, atomic `.romproj` cold-restart & undo/redo, host security anti-spoofing + 17-tool MCP roundtrip, and local Codex qualification.
- `cargo test --test codex_live_e2e` runs a real end-to-end turn against the user's live `codex app-server`.

### Layer 2: Live `--remote` GUI Automation, Video Recording & Narrow-Window Stress Test
- Enabling `--remote` activates Makepad's deterministic remote inspection & input protocol (`makepad-remote`), supplemented by `src/ux_probe.rs` for headless layout telemetry.
- `tools/record_v3_walkthrough.py` drives the live compiled app through all 11 acceptance gates—including **real mouse-dragged splitters, real maximize/restore across 4 views, HF `config.json` import, real process kill + cold-restart recovery, optical 2D zoom + spatial ruler, `⌥S` PVT corner verification, live Codex turn + Approval Gate, and Tier-2 artifact inspection**—capturing 14 crisp keyframes (`media/v3_keyframes/v3_kf01`–`v3_kf14`) and encoding an unedited 15fps MP4 (`media/rom_studio_v3_walkthrough.mp4`) via native macOS AVFoundation (`tools/frames_to_mp4.swift`).
- Narrow-window resize stress tests step the live binary from `1440×880` down to `820×560` across all 4 perspectives and assert **0 panics** in stdout/stderr.

### Layer 3: Independent Adversarial Principal EDA Critic (`veteran-eda-tool-critic`)
- Every major release is audited cold (zero author self-grading) against a strict 100-point rubric (`D1–D6`) with **3 Hard Caps** (`<= 72` without persistence/multi-model; `<= 74` without draggable splitters; `<= 74` without per-pane maximize) and an **11-Gate Acceptance Matrix (`G1.1`–`G6.1`)**:
  - **V2 Baseline Audit:** `43 / 100 HARD FAIL` (3 Hard Caps tripped, 8 P0 blockers) → [v3_veteran_eda_audit_baseline.md](../../v3_veteran_eda_audit_baseline.md)
  - **V3 Re-Audit:** **`90 / 100 PASS`** (0 Hard Caps tripped, 0 P0 blockers, 8 PASS / 3 PARTIAL / 0 FAIL) → [v3_veteran_eda_audit_final.md](../../v3_veteran_eda_audit_final.md)

---

## 3. Consequences

### Positive
- Caught real high-impact engineering defects before user delivery (silent `main` mutation, `5fps vs 5fps` axis cycle, HUD text overlaps, and narrow-window `f64::clamp` panic).
- Produces reproducible video, keyframe, and forensic source-line evidence for every release gate.

### Trade-offs
- Maintaining automated GUI selectors in `record_v3_walkthrough.py` requires updating script steps whenever widget IDs or modal layouts evolve.
- v3.1 target: add narrow-viewport (`1280×800`) keyframe assertions directly into `record_v3_walkthrough.py` and close all 3 `PARTIAL` gates (`G2.3`, `G3.1`, `G5.1`) to reach `96+/100`.
