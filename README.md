# Model-as-a-Computer · ROM-3D Studio V5.0

**Hardware–Kernel–Model Architecture Co-Optimization & Multi-Physics 3D-ROM EDA Workbench**

> Built with **Rust + Makepad** (native GPU 2D/2.5D/3D CAD & Waveform Scope), **CalculiX 2.24** (3D C3D8 Thermal + Warpage FEA), **ngspice-47** (200-Node RC + 13T Nonlinear BSIM4 StrongARM 100-Run Monte-Carlo), **Verilator 5.054** (Synthesizable GF($2^{10}$) BCH-512 Hardware RTL → `wellen v0.25.7`), and **Local OpenAI Codex** (18-tool `0600` Unix MCP Socket + Host Default-Deny Approval Guardrail).

---

## Repository Structure

| Folder | Description |
|---|---|
| [`rom-studio/`](rom-studio/) | Native Rust + Makepad V5.0 desktop EDA workbench (`src/`, `tests/`, `docs/`, `projects/`, `resources/`, `tools/`, `media/`, `signoff_out/`). |
| [`scripts/`](scripts/) | Zero-`sudo` one-command installer ([`install_eda_engines.sh`](scripts/install_eda_engines.sh)) for native `CalculiX` + `Verilator` + `ngspice-47` + `codex` check. |
| [`docs/`](docs/) | V2 Engineering Whitepaper, Co-Design Compiler & Makepad DSE Architecture Spec, and complete design session transcript. |
| [`model-v2/`](model-v2/) | Python analytical ground-truth physics & economics reference model (`engineering_model_v2.py`, `model_v2_results.json`). |
| [`ui-design/`](ui-design/) | Phase-1 & V2 Pro-EDA HD static UI mockups, 3D CAD assets, render scripts, and UX specs. |
| [`audits/`](audits/) | Full multi-round judge audit archive — Principal Veteran EDA Critic V5.0 (`98.0/100` Flagship Pass), V3 (`98.5/100`) & 1st-Year EE Graduate Student UX Judge (`97.0/100`). |

---

## Walkthrough Video (中文完整 11 分钟实战教程)

- **HD Video (11:21 · 1440×960 H.264 + 44.1kHz 中文配音 + 字幕)**：[`rom-studio/media/rom_studio_v4_5_zh_walkthrough.mp4`](rom-studio/media/rom_studio_v4_5_zh_walkthrough.mp4)
- **40 步完整时间戳目录**：[`rom-studio/media/rom_studio_v4_5_zh_walkthrough_chapters.md`](rom-studio/media/rom_studio_v4_5_zh_walkthrough_chapters.md)

---

## Key Capabilities (V5.0 — Canvas-First Ribbon & Focus Workbench)

1. **Office / Ansys-AEDT Fluent Ribbon (`Home · Explore · Physical · Verify · View & AI`)** — Grouped command clusters with hairline dividers, tall primary CTAs + 2-row micro controls, 1-click collapse (`▴/▾` or `⌘\`, reclaiming `+68px` height), strictly decoupled from Document Tabs, and verified `<= 915px` width (zero clipping on `1280×800` in both EN & ZH).
2. **Canvas-First Tabbed MDI Hero Viewports (`1-Up · 2-Up · 4-Up · Zen`)** — Reclaims **`75.75%`** active canvas by default (`1440×880`), **`83.01%`** with Ribbon collapsed, and **`97.27%`** in Zen Mode (`⤢` / `Esc`) — **5.08×** larger than flat multi-pane layouts. Every 1-Up Document Tab (`3D/2D`, `Pareto`, `SPICE`, `PDN/Bow`, `BER/ECC`, `Scope`, `Signoff`) delivers rich deep-dive inspection, including a **Master-Detail Inline Foundry Deck Code Viewer** with wheel scroll on `Signoff`, RC + `ngspice-47` BSIM4 extraction on `SPICE`, 8-Gate Margin + TCO Cost Breakdown on `Pareto`, Direct Clickable `1H..12H` Die Z-Stack HUD on `3D/2D`, and 1-click **`2-Up` `2D + Scope`** cross-probe co-debug.
3. **Collapsible `44px` Left & Right Edge Tool Rails + `24px` 8-Gate Proof Strip** — On-demand `ParamTree` (`☰`), `8-Gate Spec`, `Profile Diff`, `Config` on the Left; `✦ Codex AI`, live crimson `⚠N Fix` alert badge on `SS 85°C` failure, and 1-click `〜 2D+W` on the Right.
4. **Real 3-Engine Multi-Physics + Bilingual Dual-Theme** — ~1 ms Tier-0 coupled solver + parallel native Tier-1 (`CalculiX 2.24` + `ngspice-47 100-MC` + `Verilator 5.054` → `wellen v0.25` Scope), 10 SHA-256 Tier-2 foundry deliverables, local Codex 18-tool MCP with Host Default-Deny ApprovalModal, full EN/ZH + Obsidian Dark / Daylight Light themes, and built-in `?` (`F1`) Quick-Start & 14-term Plain-EE Glossary.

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

### 2. Build, Test & Launch ROM-3D Studio V5.0

```bash
cd rom-studio

# Build & run all 11 unit tests (including native CalculiX + ngspice + Verilator closed-loop)
cargo build --bins
cargo test --lib

# Launch ROM-3D Studio V5.0 Desktop App
ROM_STUDIO_FRESH=1 ./target/debug/rom-studio

# Run V5.0 Canvas-First Ribbon & Focus Hard-Cap verification + 11-screenshot audit suite
python3 tools/capture_v5_pro_eda_pack.py
```
