# ROM-3D Studio V4.5 — EE 1st-Year Graduate Student UX Audit Report

- **Target Application**: `ROM-3D Studio` V4.4 → V4.5 (`/Users/ychen/home/model-as-a-computer/rom-studio`)
- **Persona & Judge**: `ee-grad-student-ux-judge` (1st-Year Electrical Engineering Graduate Student, solid undergrad circuits/semiconductors/digital logic foundation, first time using a 3D-ROM AI-Chip Co-Design EDA Workbench)
- **Acceptance Gate**: `>= 95.0 / 100` with `0` Hard Caps triggered, zero compromise on real 3-engine physics (`CalculiX 2.24` 3D C3D8 FEA + `ngspice-47` 13T BSIM4 100-Run MC + `Verilator 5.054` Synthesizable GF($2^{10}$) BCH-512 RTL + `wellen v0.25.7` Scope + Local OpenAI Codex 18-tool MCP)
- **Final Verdict**: **`PASS (APPROVED) — 97.0 / 100`** (+44.0 pts uplift from Round 1 `53.0 / 100`)

---

## 1. Round-by-Round Scorecard

| Dimension | Round 1 (V4.4) | Round 2 (V4.5) | Key Improvements Verified |
|---|---:|---:|---|
| **1. First-5-Minute Learnability & Workflow Clarity** | 14.0 / 25 | **24.5 / 25** | Built-in `?` (`F1`) 3-tab `HelpModal` (`3-Step Quick Start`, V1-6H `0 t/s` FAQ, 4 pinned 1-click guided lab buttons); live `MouseMove` plain-EE hover hints on all 8 gate chips & 3 perspective tabs; explicit unit/bit-width/pitch hints in `ParamTree` (`Q2 (4.5b QAT)`, `14B2 (64nm节距)`, `层/块`, `°C/V`); scrubbed `*.req.splash` -> `设计约束`. |
| **2. Acronym, Jargon & Physics Transparency** | 12.0 / 25 | **24.0 / 25** | 14-term 2-column Plain-EE Physics Glossary inside `?` covering BEOL, Via-Only, Q1–Q5, 4H/6H, PVT, UEP, CTM/KCL, Suhir/CalculiX, 3σ 80mV, BCH-512, Skydive/TTFT/MTP, GDN/QSA/ViT, Tier 0/1/2, Pareto/TimeCursor/Scope; accurate Verify CTA (`CalculiX + ngspice + Verilator`); explicit `— 48nm 紧节距对比` legend and active `4H ★` Suhir marker. |
| **3. Error Diagnosis & "Why Failed / How to Fix" Affordance** | 8.5 / 20 | **19.5 / 20** | High-contrast crimson Failure Diagnosis Box inside Codex Live Diff Card explaining exact failing gates (`5FPS`, `IR`, etc.) with concrete tuning fixes; safe CTA swap hiding `提交分支 ✓` and promoting primary blue **`✦ 诊断并修复`** when `< 8/8`; localized plain-EE cross-probe status explanation on clicking/hovering any top Spec chip. |
| **4. AI Mentor (Codex) Onboarding & Student-Friendly Prompting** | 6.5 / 15 | **14.5 / 15** | 100% Simplified Chinese Codex welcome, Pareto startup, Tier-1 calibration cards, `"我"` / streaming / offline messages, Setup (`⚙`) pane; adaptive language-aware student quick-prompt chips (`帕累托寻优`, `解读当前方案` / `诊断失败原因`, `验证 SS 85°C` / `三引擎校验`); non-truncating Chinese composer placeholder. |
| **5. Visual Comfort, Readability & Zero Clutter** | 12.0 / 15 | **14.5 / 15** | Zero `BC…` truncation on Verify Tier-1 strip (`CCX 4.0µm · BSIM4 100MC · BCH ✓`); 100% Chinese `求解器` cards with CJK pixel-width clipping (zero border bleed); clean 2D ruler padding; Scope `≥80mV`/`≤35mV` limit pills placed cleanly in danger bands away from wave traces; `1280×800` verified (`btn_setup right = 1273.0px <= 1280px`). |
| **TOTAL** | **53.0 / 100** | **97.0 / 100** | **ALL 3 HARD CAPS CLEARED · APPROVED** |

---

## 2. Hard Cap Verification

- **CAP 1 (`<= 84` if zero onboarding/glossary)**: **CLEARED** — `?` (`F1` / `⌘K`) opens `HelpModal` ([src/widgets/help_modal.rs](file:///Users/ychen/home/model-as-a-computer/rom-studio/src/widgets/help_modal.rs)) with 3-step workflow, V1-6H `0 t/s` FAQ, 14-term 2-column EE glossary, shortcuts reference, and 4 pinned 1-click live lab demos.
- **CAP 2 (`<= 88` if Simplified Chinese leaks large English blocks)**: **CLEARED** — Startup Pareto/welcome cards (`refresh_welcome_language()`), Tier-1 chat cards, `"我"` / streaming / offline labels, adaptive student prompts, `求解器` drawer cards, operational status bar banners, and Setup (`⚙`) pane are all localized in Simplified Chinese.
- **CAP 3 (`<= 89` if red gates lack explanation/fix guidance)**: **CLEARED** — Crimson `门限未通过原因与修复建议` box + safe CTA swap (`✦ 诊断并修复` primary CTA replacing `提交分支 ✓` whenever `pass_count < 8`) + live hover/click plain-EE explanations on all 8 top Spec chips.

---

## 3. Verification Evidence & Live Screenshots

- **Build & Unit Tests**: `cargo build --bins` (**0 warnings**) · `cargo test --lib` (**11/11 passed**)
- **9-Stage Full Real-Physics E2E Suite**: `python3 tools/run_full_sim_e2e.py` (**9/9 passed**, `Header jitter = 0.0px`, `ngspice-47` 64nm=162.28mV / 48nm=78.98mV / SS85=142.72mV, `Verilator 5.054` 11-ch VCD via `wellen v0.25.7`, `CalculiX 2.24` 720-elem C3D8 FEA, 10/10 SHA-256 Tier-2 deliverables)
- **V4.5 EE Student UX Live Capture Pack** (`python3 tools/capture_v4_5_ee_ux_pack.py`):
  1. [ux01_explore_zh_welcome.png](file:///Users/ychen/home/model-as-a-computer/rom-studio/media/v4_5_ee_ux_pack/ux01_explore_zh_welcome.png) — ZH Light Explore + `?` pill + `设计约束` + ParamTree unit hints + live `IR` hover hint
  2. [ux02_help_quickstart_zh.png](file:///Users/ychen/home/model-as-a-computer/rom-studio/media/v4_5_ee_ux_pack/ux02_help_quickstart_zh.png) — `?` HelpModal Tab 1: 3-Step Quick Start + V1-6H `0 t/s` FAQ + 4 pinned guided actions
  3. [ux03_help_glossary_zh.png](file:///Users/ychen/home/model-as-a-computer/rom-studio/media/v4_5_ee_ux_pack/ux03_help_glossary_zh.png) — `?` HelpModal Tab 2: 14-term 2-column Plain-EE Physics Glossary
  4. [ux04_ss85_failure_diagnosis_zh.png](file:///Users/ychen/home/model-as-a-computer/rom-studio/media/v4_5_ee_ux_pack/ux04_ss85_failure_diagnosis_zh.png) — Guided SS 85°C Verify + Crimson Failure Diagnosis + `✦ 诊断并修复` + 3-Engine Tier-1
  5. [ux05_solvers_zh.png](file:///Users/ychen/home/model-as-a-computer/rom-studio/media/v4_5_ee_ux_pack/ux05_solvers_zh.png) — 100% Simplified Chinese `求解器` cards with zero border bleed
  6. [ux06_physical_scope_zh.png](file:///Users/ychen/home/model-as-a-computer/rom-studio/media/v4_5_ee_ux_pack/ux06_physical_scope_zh.png) — Physical 2D Floorplan + Ruler pill + Verilator/ngspice Scope with non-colliding limit pills
  7. [ux07_1280x800_zh.png](file:///Users/ychen/home/model-as-a-computer/rom-studio/media/v4_5_ee_ux_pack/ux07_1280x800_zh.png) — Narrow `1280×800` zero-clipping verification (`btn_setup right = 1273.0px <= 1280px`)

---

## 4. Post-Audit Micro-Polishes Applied (All 3 Optional P2 Nits Fixed)

1. Fixed `refresh_welcome_language()` prefix match in [src/model.rs](file:///Users/ychen/home/model-as-a-computer/rom-studio/src/model.rs) so ZH ↔ EN toggling symmetrically re-localizes both startup cards.
2. Localized `CommandPaletteAction::AskCodexOptimizeBom` prompt and single-key `F`/`M` status messages in [src/main.rs](file:///Users/ychen/home/model-as-a-computer/rom-studio/src/main.rs).
3. Added `> 3` failing gate overflow counter in [src/i18n.rs](file:///Users/ychen/home/model-as-a-computer/rom-studio/src/i18n.rs) and `+4px` right padding on `scope_meas_pill` in [src/main.rs](file:///Users/ychen/home/model-as-a-computer/rom-studio/src/main.rs).
