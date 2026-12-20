# ROM-3D Studio v2 — Professional Agentic EDA & DSE Workbench UX Specification

> **Design Philosophy**: *Zero 1,000-menu 1990s EDA bloat. Zero naive 5-tab wizard slides. 100% fluent, cross-probed, corner-coupled multi-physics silicon DSE with local **Codex** (`codex app-server --stdio` + `rom-studio --mcp-bridge`) embedded natively like Aisle Studio.*

---

## 1. Core Architectural Shift (Why V2 Feels Like a Real Pro Tool)

| Legacy / V1 Anti-Pattern Removed | V2 Pro Agentic EDA/DSE Architecture |
|---|---|
| 5 linear slide-show tabs (`①→②→③→④→⑤`) that hide your chip whenever you look at waveforms or TCO | **Persistent 3-Perspective Workbench (`Explore` · `Physical` · `Verify`)** + **Collapsible Bottom Engineering Drawer (`⌘B`)** + **Persistent Collapsible Left Parametric Inspector (`⌘I`)** |
| Read-only static labels | **Live Interactive Parametric Design Inspector** editing Quant (`Q1..Q5`), Stack (`3H/4H/6H`), BEOL (`14B/14B2/14C/14D/28E` mapped directly to `model_v2_results.json`), Base (`400/450/500 mm²`), MAC (`4K/8K/12K/16K`), Skydive (`1/2/5 fps`), Context (`32K/128K`), ECC (`SECDED / BCH-4 / BCH-6`), TSV (`Cent / Semi / Dist16`), UEP Zone (`Core / Cool SRAM`), Bonding (`$2/$6/$10`), and **Production Volume (`1K/5K/10K/50K/100K`)** → **re-solves Tier-0 coupled multi-physics in `<5 ms`** |
| No real design-space exploration view | **Live Pareto Trade-Space Explorer** (`X: 10K SoM BOM ¥` vs `Y: Skydive 5fps Decode t/s`, strictly monotonic non-dominated Pareto frontier on fixed 10K Mid-Vol basis, PPL-violating `Q1` flagged distinctly, color = `Peak ΔT`, ring = `Feasible/Infeasible`) + **Side-by-Side Branch Diff Matrix** (`main: V1-6H` vs `cand-01: 4×4H QAT-4.5b` with right-aligned signed deltas) |
| Hidden legacy menus | **Zero Menu Bar** — replaced by **`⌘K` Searchable Command Palette** (instant access to any sweep, solver tier, unified overlay, corner, cross-probe, or Codex action) |
| Canned buttons + multi-provider clutter | **Codex-Only Live Integration** (`codex app-server --stdio` + `rom-studio --mcp-bridge` Unix socket): real `TextInput` composer, real MCP tool calls, live viewport steering, inline Branch Diff card, centered Host default-deny `ApprovalModal`, Codex-only Local Onboarding with unauthenticated recovery & `"Continue Offline (No Agent)"` escape path (zero Octos/Claude) |
| Single mystery "simulation" number | **Explicit Multi-Fidelity Solver Pyramid (`Tier-0 <5ms` · `Tier-1 Calibrated` · `Tier-2 Signoff Deck`)** with **true PVT corner coupling (`TT 55°C · 0.80V` vs `SS 85°C · 0.72V`)** |

---

## 2. Visual Restraint, EDA Slack & Physical Grounding Invariants
- **Quiet Chrome**: Void `#090C11`, Chrome `#0E121A`, Panel `#121721`, Inset `#0B0F17`, Hairlines `1px #1F2636`.
- **Restrained Signal Color**: Neutral slate grays (`#E6ECF5`, `#9BA6B8`, `#606C80`) carry 90% of the UI. Color is reserved strictly for engineering signal (`#0A84FF` active focus & `2px` Codex push-dock edge, `#2ECC71` pass/Pareto feasible, `#F5A623` staged preview/calibration/approval gate, `#F05252` violation/DRC blocker). Scientific colormaps ONLY inside physics viewports, with colorbar units dynamically locked to the active overlay (`°C`, `mV`, `log10(BER)`, `µm`).
- **Tabular Engineering Typography & Unified Positive-Slack Convention**:
  - Right-aligned fixed-width numbers (`SF Mono` / `Roboto Mono`) with explicit units and signed branch deltas (`-¥2,109`, `+540 t/s`, `-2.5°C`, `-6.8 µm` warpage).
  - Formal `*.req.splash` table always lists **8 atomic constraint rows** (`ROM Capacity`, `Skydive 5fps Decode`, `1K TTFT`, `ECC Die Yield`, `Hotspot ΔT`, `PDN Peak IR-Drop`, `Suhir CTE Warpage`, `10K All-In SoM BOM`) with **unified EDA Slack (`+` = passing headroom, `-` = violation)**.
- **Physical Ground-Truth Anchors (`model_v2_results.json`)**:
  - Hybrid bond pitch on SMIC 14nm `95 mm²` tile (`14,400` pads, `1.44 mm²` bond area): **`10.0 µm` pitch** (`sqrt(1.44e6 / 14400) = 10.0 µm`).
  - Power states explicitly distinguish **`17.0 W` pure decode** vs **`26.5 W` concurrent Skydive 5fps + Decode**.
  - True PVT Corner Coupling:
    - `TT 55°C · 0.80V` (nominal): `ΔV_sense = 164.2 mV`, `PDN Peak IR = 18.4 mV`, `UEP Raw BER = 8.2e-6` (`100.0%` BCH-512 yield).
    - `SS 85°C · 0.72V` (signoff worst-case): `ΔV_sense = 142.3 mV (>80 mV PASS)`, `PDN Peak IR = 21.6 mV (<35 mV PASS)`, `UEP Raw BER = 2.4e-5` (still `100.0%` BCH-512 `t=4` yield vs `0.0%` SECDED).

---

## 3. Five Reference Views for V2 Pro UX Audit (`ui-design/v2_mockups/`)

1. **`v2_01_explore_pareto_split.png` — `Explore` Perspective (Pareto DSE + Live 3D Twin + Live Parametric Inspector + 8-Row Atomic Constraints Drawer + Live Codex)**
   - Left (`256 px`): Live Parametric Inspector including honest BEOL (`14B/14B2/14C/14D/28E`) and interactive **Volume (`1K/5K/10K/50K/100K`)** & Bonding (`$2/$6/$10`).
   - Center Top Split: **Live 3D Physical Twin** (`26.5W 5fps+Dec / 17.0W Dec-only` probe matching 5fps workload) + **Strictly Monotonic 2D Pareto Trade-Space Plot** (`(¥5,682, 506 t/s)` → **`cand-01 (¥5,859, 540 t/s)`** → `(¥6,280, 642 t/s)` → `(¥6,690, 728 t/s)`, with `4H-Q1` distinctly marked amber hollow `PPL FAIL`) + **Branch Diff Matrix**.
   - Center Bottom Collapsible Drawer (`238 px`): **8 atomic `*.req.splash` rows** with unified `+` EDA Slack.
   - Right (`382 px`, `2px #0A84FF` push-dock): Live **Codex Agent** (`codex app-server`, `mcp:10`).

2. **`v2_02_physical_2d_2p5d_probe.png` — `Physical` Perspective (Full-Canvas 2D Floorplan + Die Z-Tier Selector + Unified Overlays + Bottom TimeCursor Drawer)**
   - Unified overlay bar (`Thermal °C | IR-Drop mV | BER/UEP | Warpage µm`) + interactive **Die Z-Tier Selector (`Base | D0 | D1 | D2 | D3`)** + `10.0 µm` hybrid bond pitch legend + nominal `TT 55°C` probe (`ΔV_sense = 164.2 mV`, `T = 57.1°C`, `IR = 6.2 mV`, `BER = 8.2e-6`).
   - Bottom **`TimeCursor (40L)`** showing `30× GDN`, `10× QSA` with explicit unhidden `22.4 µs` LPDDR KV-cache stall tails (`19.4%` overlap), `ViT 5fps Burst`, and `17.0 / 26.5 W` power trace cross-probed to glowing Bank `T1/D2/B7`.

3. **`v2_03_verify_tier012_spice.png` — `Verify` Perspective (Tier-0 / Tier-1 / Tier-2 Multi-Fidelity Solver Cockpit + Corner-Coupled `SS 85°C` Plots + Centered Approval Modal)**
   - Explicit 3-Tier Solver Strip + 2×2 Verification Plots driven by **`SS 85°C · 0.72V`** corner (`ΔV_sense 164.2 → 142.3 mV` with solid Tier-1 / dashed Tier-0 legend, `PDN IR 18.4 → 21.6 mV`, `Suhir Bow 2.9/4.8/11.6 µm`, `BER 8.2e-6 → 2.4e-5` still `100.0%` BCH-512 yield).
   - **Centered Host Default-Deny `Operator Approval Required` Modal** over a clean `62%` dimmed backdrop scrim with inline 9-file manifest summary.

4. **`v2_04_command_palette_agentic.png` — Instant `⌘K` Command Palette + 2.5D Exploded Stack with `Z-Spread` Slider + Wide Bottom-Docked Codex**
   - Unified overlay strip + interactive **`Z-Spread: 3.2×`** slider in 2.5D mode, centered `⌘K` Command Palette, and Bottom-Docked Push-Layout Codex with comfortable full-width composer beneath the transcript and explicit `[×]` collapse control.

5. **`v2_05_codex_only_onboarding.png` — Codex-Only Local Onboarding, Recovery & Offline EDA Fallback**
   - Strict Codex-only local setup (dynamic CLI version probe, zero Octos/Claude, zero API key form), `codex app-server --stdio` handshake checks, 10-tool `Host SafetyTier` registry, unauthenticated recovery hint (`codex login` / custom binary path), and **`Continue Offline (No Agent)`** escape path so the silicon workbench never hard-blocks on Codex.
