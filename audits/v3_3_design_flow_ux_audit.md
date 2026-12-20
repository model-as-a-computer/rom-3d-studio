# End-to-End Design Flow & UX Architecture Audit — `ROM-3D Studio v3.3` (Option-A Refactor)

**Auditor:** Independent 20-Year Principal EDA/CAD Tool Architect & Staff IC Design Methodology Lead  
**Target:** `/Users/ychen/home/model-as-a-computer/rom-studio`  
**Audit Date:** 2026-12-20  
**Audit Scope:** Cold forensic review of the freshly recorded live MP4 (`media/rom_studio_v3_walkthrough.mp4`, 38.7s), all updated keyframes (`v3_kf01`, `v3_kf03`, `v3_kf09`, `v3_kf10`, `v3_kf14`, and new `v3_kf16_scope_mixed_signal.png` + `v3_kf17_scope_ss85_max.png`), and all refactored Option-A source files (`src/model.rs`, `src/main.rs`, `src/widgets/{bottom_drawer,eda_canvas,command_palette,agent_pane,agent_onboarding}.rs`, `src/codex_bridge/codex_client.rs`).

---

## 1. Workflow vs. Instrument Taxonomy Verdict

**Verdict: Architecturally Sound — Authentic Principal EDA Mental Model.**

Separating the top bar into:
- **Center 3-Stage Design Lifecycle (`Explore 1 -> Physical 2 -> Verify 3`, `1`/`2`/`3`):** Mutually exclusive tapeout workflow progression (`src/main.rs:137-153`, `src/model.rs:15-20`).
- **Right Global Orthogonal Instruments (`Commands ⌘K`, `● T0/T1`, `〜 Scope ⌘4`, `● Codex ⌘J`, `⚙`):** Persistent instruments toggled independently across ANY stage (`src/main.rs:158-165`, `v3_kf01`, `v3_kf16`, `v3_kf17`).

This directly mirrors **Cadence Virtuoso + ViVA** and **Synopsys 3DIC Compiler + Verdi Waveform**. Most importantly, it fixed V3.2's biggest usability limitation: an architect can now view **`Physical 2` 2D CAD** and **`〜 Scope (VCD)`** simultaneously in split-screen co-debug (`v3_kf16`), watch Scope **auto-resimulate live** on parameter/PVT changes (`src/main.rs:686-697` — preserving zoom window & A/B cursors!), and expand Scope full-canvas with 1 click (`v3_kf17`) without losing their active design stage (`Physical 2` stays highlighted in the top bar while `〜 Scope ⌘4` glows cyan alongside it).

---

## 2. Story-to-UI Fidelity Audit (Code & Live Pixels vs. Advertised Flow)

| Layer | Advertised Story | Fidelity | Verified Reality & Exact Mismatches Caught Cold |
|---|---|---|---|
| **`Explore 1`** | Model load, DSE ParamTree, 3D Mini-Twin, Pareto frontier, Profile Diff, 8 atomic gates | **98% Match** | Fully faithful (`v3_kf01`–`v3_kf08`). 5-tab Engineering Dock cleanly integrates `〜 Scope (VCD)` without crowding `Constraints (8/8)` or `Solvers` (`v3_kf01`, `v3_kf03`). |
| **`Physical 2`** | 2D (`0.5x..20x`, mm ruler, Base/D0..D5) / 2.5D Z-Spread / 3D orbit + overlays + TimeCursor/Scope co-debug | **91% Match** | Core CAD & Scope->Physical die cross-probe (`v3_kf16` jumps `Physical 2` onto `ROM Die D1`) genuinely work, **BUT 2 real visual/state mismatches broke in split-screen `v3_kf16`**:<br>1. **State Desync (`src/main.rs:765-777`, `v3_kf16`):** `sync_scope_cross_probe` sets `st.die_z = D1` from Scope's `active_die` channel, AND sets `st.time_cursor = ca / t_end = 0.154` (which `sample_timecursor` maps to `layer 6 -> D2`!). Consequently, `v3_kf16`'s 2D canvas simultaneously displays **`TimeCursor active on D2 T0 B13`** (top-left) AND **`Cross-Probe · ROM Die D1`** (right card) + **`Cross-Probe -> D1`** (Scope bar) — contradictory active dies!<br>2. **Split-Screen 2D Label Collision (`src/widgets/eda_canvas.rs:1289-1294, 1340-1347`, `v3_kf16`):** When Scope docks at `370px`, the 2D floorplan shrinks to ~`235px` square, causing bottom tile badges `T2 · D1` and `T3 · D1` to smash directly on top of `UEP Cool Perimeter · 56.0°C · Pitch 10.0µm`! |
| **`Verify 3`** | Worst-case PVT (`SS 85°C`), Tier-1 calibration, SPICE A/B cursors, PDN/Bow, ECC cliff, inline Tier-2 deck & Host ApprovalModal | **95% Match** | All 4 signoff views, inline `.SUBCKT` viewer, Condvar approval, and 10/10 export work seamlessly (`v3_kf10`, `v3_kf11`, `v3_kf13`, `v3_kf14`).<br>**Handoff Quirk (`src/main.rs:1547`):** Because `show_drawer = ((!is_verify || scope_dock_active) && ...)`, if Scope is docked under `Verify 3` and the user clicks `Constraints` or `Solvers` in the drawer tab bar, `scope_dock_active` flips false and the **entire bottom drawer abruptly vanishes** under their cursor! |
| **`〜 Scope ⌘4`** | Persistent dockable oscilloscope + live Scope->Physical die cross-probe + 1-click `[⤢]` maximize | **90% Match** | Pill-backed analog labels (`eda_canvas.rs:2510-2538`, crisp in `v3_kf17`), 4-state `X`/`Z` (`2344-2372`), `←`/`→` auto-pan (`main.rs:3334-3367`), vertical lane scroll (`eda_canvas.rs:2228-2232, 3009-3012`), and live PVT auto-resim (`main.rs:686-697`) are all **real & working**.<br>**4 Real Option-A Regressions Caught:**<br>1. **Triple Stacked Headers + Duplicate `[⤢]` / `[⤡ Esc]` Buttons (`v3_kf16`, `v3_kf17`):** `BottomDrawer` (28px) + `scope_bar` (28px) + `scope_canvas` header (24–28px) eat **`80–84px`** of stacked header chrome, and BOTH `bottom_drawer.rs:653-670` AND `eda_canvas.rs:2059` draw an identical `[⤢]` / `[⤡ Esc]` button vertically stacked on the right!<br>2. **Unrestored `370px` Drawer Height (`src/main.rs:730-732, 2562-2564`):** Opening Scope bumps `st.layout.drawer_h` to `370px`, but switching back to `Constraints (8/8)` or closing/reopening `⌘B` NEVER restores the user's prior `~222px` height — leaving `Constraints` bloated at `370px`!<br>3. **Tight Docked Lane Squeezing (`v3_kf16`, `eda_canvas.rs:2220-2226, 2437, 2517`):** After 80px of triple headers, docked `370px` leaves only `15.4px` digital lanes (bus text `GDN_MAC`/`0x0000` sits low on hexagon bottoms) and `26.9px` analog lanes (`< 30px`, hiding `0mV`/`0W` scale pills and crowding `p_chip_inst`).<br>4. **`⌘I` Silently Dead While Scope Maximized (`src/main.rs:1451, 1459, 1470, 3177`):** `show_insp` hard-blocks `ParamTree` whenever `scope_max == true` AND hides `ctx_bar` (`Tree ⌘I`), so pressing `⌘I` in `v3_kf17` mutates state with zero visual feedback. *(Carryover: still no GUI `"Open .vcd/.fst"` button for external Verilator dumps.)* |
| **`● Codex ⌘J`** | 18-tool local MCP co-design agent across all 3 stages | **98% Match** | **All V3.2 stale `17`-tool bugs fixed!** `codex_client.rs:410`, `agent_onboarding.rs:303,328,341`, `command_palette.rs:126,137,158`, and `agent_pane.rs` all consistently expose `18` tools including `rom_run_scope_sim`.<br>**2 Tiny Nits:** `src/main.rs:398` pre-connect initial string still says `"MCP 17 tools"` (overwritten on connect); `src/widgets/agent_pane.rs:459` `Live Diff` prints `ECC {:.1}%` (`100.0%` at `SS 85°C` in `v3_kf10`/`v3_kf17`), contradicting the top proof strip's `ECC 99.98%` (`:.2f`). |

---

## 3. End-to-End Design Flow Fluency Assessment

Tracing a real 3D-IC architect through **`Explore 1 -> Physical 2 + Scope Co-Debug -> Verify 3 + Signoff Export`**:
- **Where flow is genuinely seamless:**
  - `Explore 1` multi-model DSE + Pareto knee click + A/B/C profile snapshot + atomic `.romproj` save (`⌘S`).
  - GateChip cross-probe from `Explore 1` -> `Physical 2` directly onto the failing thermal/IR die (`main.rs:897-945`).
  - Pressing `⌘4` inside `Physical 2` to open Scope underneath WITHOUT losing 2D CAD context, stepping `←`/`→` with auto-pan, pressing `⌥S` (`SS 85°C`) and watching BOTH `Physical 2` AND Scope `.vcd` waveforms update live in lockstep, then pressing `[⤢]` / `Esc` to zoom waveforms full-canvas.
  - Switching `Physical 2 -> Verify 3` (`3`) for Tier-1 calibration, boundary-clipped SPICE3 X-zoom, inline Tier-2 `.SUBCKT` deck inspection, and Condvar-resumed Host `ApprovalModal` signoff export.
- **Where flow still snags (the exact 5 friction points above):**
  1. Contradictory `TimeCursor active on D2` pill appearing on 2D CAD right while Scope is cross-probing `D1` (`v3_kf16`).
  2. `T2 · D1` / `T3 · D1` colliding with the `UEP Cool Perimeter` banner whenever Scope docks under `Physical 2` (`v3_kf16`).
  3. Triple header chrome (`80px`) + duplicate `[⤢]`/`[⤡ Esc]` buttons squeezing docked Scope lanes (`v3_kf16`, `v3_kf17`).
  4. `drawer_h` remaining stuck at `370px` after leaving Scope, and `Verify 3` vanishing the bottom drawer if a user clicks another drawer tab.
  5. `⌘I` silently ignored while Scope is maximized, plus `ECC 100.0%` vs `99.98%` precision mismatch in `Live Diff`.

---

## 4. Quantitative Verdict (V3.3)

| Audit Metric | Score | Status | Notes |
|---|---:|---|---|
| **Design Flow Alignment & UX Fluency** | **94.0 / 100** | **STRONG PASS** | Option-A 3-stage + 2-instrument taxonomy is Principal-EDA grade; `-6.0` for the exact 5 split-screen/handoff friction points above. |
| **Refactored Dockable `〜 Scope` Instrument** | **94.5 / 100** | **STRONG PASS** | Huge upgrades (docked co-debug, live PVT auto-resim, pill-backed labels, 4-state `X`/`Z`, `←`/`→` auto-pan, vertical scroll); `-5.5` for triple headers/duplicate `[⤢]`, tight docked lane squeeze, `TimeCursor` die-banner clash, and unexposed `Open .vcd/.fst`. |
| **Overall `ROM-3D Studio v3.3` Workbench** | **96.0 / 100** | **PASS (`>= 95/100`)** | **0 Hard Caps Tripped · 11 / 11 Gates PASS** (`D1 19.0/20`, `D2 19.0/20`, `D3 14.5/15`, `D4 14.5/15`, `D5 14.5/15`, `D6 14.5/15`). |

---

## 5. Concrete Prioritized Polish List (Fixes All Flow Snags -> `98.5+/100`)

1. **[P1-A | `src/main.rs:765-777`, `src/widgets/eda_canvas.rs:1355-1358`] Unify Scope vs. TimeCursor Cross-Probe Banner:** Do NOT overwrite `st.time_cursor` with `ca / t_end` inside `sync_scope_cross_probe` (ms token-layer cadence != ns RTL cycle cadence). When `st.is_scope_visible()`, replace `"TimeCursor active on D2 T0 B13"` on 2D CAD with `"Scope Cross-Probe · D1 @ 9.22ns (GDN_MAC)"` matching `st.die_z` 1:1.
2. **[P1-B | `src/widgets/eda_canvas.rs:2053-2120`, `src/main.rs:326-355`] Eliminate Triple Scope Headers & Duplicate `[⤢]`/`[⤡ Esc]` Buttons:** Move the compact `A/B Δt / Δbl / ECC` readout pill into the right side of `scope_bar` (`src/main.rs:348`) and remove `eda_canvas.rs`'s redundant 24–28px internal Scope header + duplicate `[⤢]`/`[⤡ Esc]` button (letting `BottomDrawer`'s single `[⤢]`/`[⤡ Esc]` own maximize/restore). This instantly reclaims **`+24–28px`** of vertical waveform height in docked co-debug mode (fixing tight bus centering AND restoring `0mV`/`0W` scale pills in `v3_kf16`!).
3. **[P1-C | `src/widgets/eda_canvas.rs:1289-1294, 1340-1347`] Fix 2D `T2`/`T3` vs. `UEP` Banner Collision in Split-Screen (`v3_kf16`):** Offset bottom tile tags `T2 · D1` / `T3 · D1` upward by `22px` whenever `st.params.uep == UepPlacement::CoolSramPerimeter` (or hide/compact the UEP bar when `sz < 260px`).
4. **[P1-D | `src/main.rs:717-735, 1547, 2561-2571`] Remember Separate Dock Heights & Fix `Verify 3` Tab Click:** Store `scope_dock_h` (default `370px`) separately from `drawer_h` (default `222px`) so leaving Scope snaps `Constraints (8/8)` cleanly back to `222px`. In `Verify 3`, either allow clicking any drawer tab to stay open (`show_drawer = (!is_verify || st.drawer_open)`) or disable non-Scope tabs while docked in `Verify 3`.
5. **[P1-E | `src/main.rs:1451, 3177`, `src/widgets/agent_pane.rs:459`, `src/main.rs:398`] Micro-Consistency Fixes:**
   - Allow `⌘I` to toggle `ParamTree` even while Scope is maximized (or restore `ParamTree` on `⌘I` when `scope_max` is active).
   - Change `agent_pane.rs:459` `ECC {:.1}%` -> `ECC {:.2}%` so `Live Diff` matches the top proof strip (`99.98%` at SS 85°C).
   - Fix `main.rs:398` initial string `"MCP 17 tools"` -> `"MCP 18 tools"`.
   - Wire `"Open .vcd/.fst"` button in `scope_bar` + optional `vcd_path` in `rom_run_scope_sim` to expose the already-built generic `wellen` loader.
