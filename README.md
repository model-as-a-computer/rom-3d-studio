# Model-as-a-Computer · ROM-3D Studio V4.5

**Hardware–Kernel–Model Architecture Co-Optimization & Multi-Physics 3D-ROM EDA Workbench**

> Built with **Rust + Makepad** (native GPU 2D/2.5D/3D CAD & Waveform Scope), **CalculiX 2.24** (3D C3D8 Thermal + Warpage FEA), **ngspice-47** (200-Node RC + 13T Nonlinear BSIM4 StrongARM 100-Run Monte-Carlo), **Verilator 5.054** (Synthesizable GF($2^{10}$) BCH-512 Hardware RTL → `wellen v0.25.7`), and **Local OpenAI Codex** (18-tool `0600` Unix MCP Socket + Host Default-Deny Approval Guardrail).

---

## Repository Structure

| Folder | Description |
|---|---|
| [`rom-studio/`](rom-studio/) | Native Rust + Makepad V4.5 desktop EDA workbench (`src/`, `tests/`, `docs/`, `projects/`, `resources/`, `tools/`, `media/`, `signoff_out/`). |
| [`scripts/`](scripts/) | Zero-`sudo` one-command installer ([`install_eda_engines.sh`](scripts/install_eda_engines.sh)) for native `CalculiX` + `Verilator` + `ngspice-47` + `codex` check. |
| [`docs/`](docs/) | V2 Engineering Whitepaper, Co-Design Compiler & Makepad DSE Architecture Spec, and complete design session transcript. |
| [`model-v2/`](model-v2/) | Python analytical ground-truth physics & economics reference model (`engineering_model_v2.py`, `model_v2_results.json`). |
| [`ui-design/`](ui-design/) | Phase-1 & V2 Pro-EDA HD static UI mockups, 3D CAD assets, render scripts, and UX specs. |
| [`audits/`](audits/) | Full multi-round judge audit archive — Principal Veteran EDA Critic (`98.5/100`) & 1st-Year EE Graduate Student UX Judge (`97.0/100`). |

---

## Walkthrough Video (中文完整 11 分钟实战教程)

- **HD Video (11:21 · 1440×960 H.264 + 44.1kHz 中文配音 + 字幕)**：[`rom-studio/media/rom_studio_v4_5_zh_walkthrough.mp4`](rom-studio/media/rom_studio_v4_5_zh_walkthrough.mp4)
- **40 步完整时间戳目录**：[`rom-studio/media/rom_studio_v4_5_zh_walkthrough_chapters.md`](rom-studio/media/rom_studio_v4_5_zh_walkthrough_chapters.md)

---

## Key Capabilities (V4.5)

1. **Explore 1 (探索 1)** — ~1 ms Tier-0 coupled multi-physics solver (`16×16×N` 3D CTM Thermal, 3D KCL PDN IR-Drop, Suhir CTE Warpage, Bitline RC, Exact Binomial ECC Yield, Skydive 5fps / 1K TTFT / 32K Decode, 10K SoM BOM), 37-point Pareto frontier, collapsible 8-node parameter tree, 64-step Undo/Redo, zero-hardcode JSON `Config` window, and multi-model HuggingFace `config.json` import.
2. **Physical 2 (物理 2)** — Native GPU 3D Cutaway (360° orbit), 2.5D Exploded Stack (`Z+/Z-`), 2D Floorplan (`0.5×–20×` optical zoom, pan, box-zoom, `F` Fit, `M` spatial ruler), bidirectional cross-probing, 40-layer `TimeCursor`, and dockable **Mixed-Signal Scope (`⌘4`)** parsing real Verilator `.vcd` waveforms via `wellen v0.25`.
3. **Verify 3 (验证 3)** — Zero-jitter parallel native Tier-1 verification (`CalculiX 2.24` + `ngspice-47` + `Verilator 5.054`), `SS 85°C · 0.72V` worst-case PVT signoff, crimson Failure Diagnosis & `✦ Diagnose & Fix` guardrail, and Host-Gated Tier-2 Foundry Signoff Pack (10 SHA-256 verified deliverables + inline code previewer).
4. **Beginner-Friendly & Bilingual (中文 / EN + 亮/暗主题)** — Built-in `?` (`F1`) 3-Step Quick-Start Guide, 14-term Plain-EE Physics Glossary, live hover explanations on all 8 Design Spec chips, and `1280×800` zero-clipping laptop layout.

---

## Quick Start (macOS Apple Silicon & Linux)

### 1. Install Native 3-Engine Physics Stack (Optional, Zero `sudo`)

> ROM-3D Studio runs **out of the box** using its built-in Rust Tier-0 + Tier-1 solvers (`48×48` FDM, `200N` MNA, `10K` BCH MC). To enable full **native 3-engine parallel Tier-1 calibration** (`CalculiX 2.24` 3D C3D8 FEA + `ngspice-47` 13T BSIM4 100-MC + `Verilator 5.054` Synthesizable BCH-512 RTL), run our zero-`sudo` installer into `~/.local/eda` & `~/.local/bin`:

```bash
# One-command zero-sudo install (macOS arm64/x86_64 & Linux x86_64/aarch64)
./scripts/install_eda_engines.sh

# Or inspect detected engine versions & Codex CLI status at any time
./scripts/install_eda_engines.sh --check
```

*(Optional)* For the local AI Mentor pane, install & authenticate [OpenAI Codex CLI](https://github.com/openai/codex) (`npm install -g @openai/codex && codex login`); otherwise click **Offline EDA Mode** inside `⚙ Setup`.

### 2. Build, Test & Launch ROM-3D Studio V4.5

```bash
cd rom-studio

# Build & run all 11 unit tests (including native CalculiX + ngspice + Verilator closed-loop)
cargo build --bins
cargo test --lib

# Launch ROM-3D Studio V4.5 Desktop App
ROM_STUDIO_FRESH=1 ./target/debug/rom-studio

# Run full 9-stage live desktop E2E verification suite
python3 tools/run_full_sim_e2e.py
```
