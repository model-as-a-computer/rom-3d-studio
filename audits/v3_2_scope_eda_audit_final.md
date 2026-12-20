# Principal EDA/CAD Workbench & `Scope 4` Mixed-Signal Re-Audit — `ROM-3D Studio v3.2`

**Auditor:** Independent 20-Year Principal EDA/CAD Tool Architect & Staff IC Design Methodology Lead (Cadence ViVA / Synopsys Verdi / Surfer / RedHawk-SC / PrimeTime background)  
**Target:** `/Users/ychen/home/model-as-a-computer/rom-studio`  
**Audit Date:** 2026-12-20  
**Audit Scope:** Cold forensic inspection of the freshly recorded live MP4 (`media/rom_studio_v3_walkthrough.mp4`, 38.7s), all new & updated keyframes (`v3_kf03`, `v3_kf10`, `v3_kf15`, `v3_kf16_scope_mixed_signal.png`, `v3_kf17_scope_ss85_max.png`), generated IEEE-1364 `.vcd` artifact on disk (`signoff_out/scope_runs/scope_cand-01_ss85.vcd`, 1,784 lines), and all modified Rust/Makepad source files (`Cargo.toml`, `src/physics/scope_sim.rs`, `src/widgets/{eda_canvas,bottom_drawer,agent_pane,agent_onboarding}.rs`, `src/codex_bridge/{mcp_server,codex_client,mod}.rs`, `src/physics/mod.rs`, `src/main.rs`).

---

## 1. Blunt Verdict

- **`Scope 4` Mixed-Signal Waveform Interface Score:** **`95.0 / 100` — PASS** *(Clears Professional EDA Designer `>= 95/100` standard)*
- **Full `ROM-3D Studio v3.2` Workbench Score:** **`96.5 / 100` — PASS** *(Up from `43/100 HARD FAIL` in v2 -> `90.0/100` in v3 -> `95.0/100` in v3.1 -> **`96.5/100`** in v3.2)*
- **Hard Caps Tripped:** **0 / 3**
- **11-Gate Acceptance Matrix (`G1.1`–`G6.1`):** **11 / 11 PASS (`0 PARTIAL`, `0 FAIL`)** — `G2.3` promoted from `PARTIAL` -> **`PASS`** across all `1600x960` frames!

**Executive Takeaway:** `Scope 4` is **genuinely authentic EDA engineering**, not a painted mock chart. It writes a real 1,784-line IEEE-1364 `.vcd` file (hierarchical `$scope`, 1-bit `$var wire`, 3/16/32-bit buses, and 64-bit IEEE `$var real` analog AMS streams) coupled directly to the live `Tier0Solution` physics, and round-trips it back from disk via production **`wellen v0.25`** (`wellen::simple::read` + multi-threaded signal loading). Both `Scope 4` (`95.0/100`) and the full workbench (`96.5/100`) legitimately clear the `>= 95/100` Professional EDA Designer bar — while still leaving **6 concrete, exact `file:line` findings** below to polish toward `99/100`.

---

## 2. Dedicated `Scope 4` Mixed-Signal Waveform Interface Audit (`95.0 / 100`)

Evaluated against Cadence ViVA / Synopsys Verdi / Surfer daily-driver standards across 5 criteria (20 pts each):

| Scope Dimension | Wt | Score | Forensic Code, VCD & Live Keyframe Evidence |
|---|---:|---:|---|
| **S1. Real Waveform Engine & Mixed-Signal Physics Fidelity** | 20 | **19.0** | **Verified Real:** `Cargo.toml:11` (`wellen = "0.25"`). `src/physics/scope_sim.rs:310-555` emits a genuine 1,784-line IEEE-1364 `.vcd` (`signoff_out/scope_runs/scope_cand-01_ss85.vcd` verified directly: `$timescale 10ps`, `$scope module rom3d_soc/{ctrl,rtl_bus,ams_probe}`, `$var wire` + `$var real 64`) and **parses it back from disk** via `wellen::simple::read` + `load_signals_multi_threaded` (`scope_sim.rs:543, 562-661`). Physically coupled TT 55°C (`v3_kf16`: `800 MHz`, `3 ECC fix`, PDN ~18mV < 35mV, `bl_dv_sense` ~160mV) vs SS 85°C (`v3_kf17`: `720 MHz`, `12 ECC fix / 0 err`, `bch_synd` `0x4B87`/`0x0BB1`/`0x01F9`, `mac_state` `ECC_FIX`, PDN exceeding `<=35mV` ceiling during `VIT_5FPS` bursts in lockstep with `p_chip_inst`).<br>**Deduction (-1.0):** `load_scope_from_waveform_file` (`scope_sim.rs:558-780`) already supports arbitrary external Verilator `.vcd`/`.fst` files, but no `"Open .vcd/.fst"` UI button or MCP `vcd_path` arg exposes it yet; `.take(24)` caps imported signals (`588`). |
| **S2. Signal Hierarchy, Value Columns & Filtering** | 20 | **18.5** | **Verified Real:** Live draggable `InternalSplitKind::ScopeX` splitter (`eda_canvas.rs:2105-2106, 2814-2816`) with `ColResize` cursor & dbl-click reset; 3 collapsible groups (`DIGITAL CONTROL (1-BIT)`, `RTL BUSES & ECC SYNDROME`, `ANALOG OSCILLOSCOPE (AMS)` at `2214-2225, 2641-2646`); `All / Dig / Ana / ECC` filter buttons; `HEX / DEC / BIN` radix toggle; symbolic FSM names (`GDN_MAC`, `VIT_5FPS`, `ECC_FIX`); synchronized `VAL@A` (cyan) & `VAL@B` (amber) columns matching cursor positions verbatim (`v3_kf17`: `clk=0/0`, `active_die=D1/D0`, `bl_dv_sense=123.4mV/113.8mV`, `Δbl=-9.6mV`).<br>**Deduction (-1.5):** No signal search/reorder/hide-single-trace, and channels beyond viewport height silently clip (`eda_canvas.rs:2229-2231`) instead of vertically scrolling lanes. |
| **S3. Mixed-Signal GPU Rendering & Oscilloscope Craft** | 20 | **19.0** | **Verified Real:** Razor-sharp Verdi/ViVA aesthetic (`v3_kf16`, `v3_kf17`): shaded 1-bit waves with crimson alert fill, hexagonal multi-bit buses with amber `VIT_5FPS` / crimson `ECC_FIX` fills and smart width-gated text elision (zero garbage overlap in narrow `rom_addr` diamonds), graticule-backed AMS oscilloscope tracks with violation bands (`>=80mV`, `<=35mV`), **true segment-interpolated boundary clipping at `[t_lo, t_hi]`** (`eda_canvas.rs:2423-2449`), glowing cursor dots, and overflow-safe measurement ribbon (`2065-2093`).<br>**Deduction (-1.0):** Left `0mV` & right `>=80mV`/`<=35mV` text labels (`eda_canvas.rs:2410, 2416, 2457`) render bare directly over active green/amber traces (`v3_kf16`, `v3_kf17`) without a dark translucent pill backing; 4-state `X`/`Z` bits render as `y_lo` (`2298-2320`) rather than red `X` / mid-blue `Z` for external RTL VCDs. |
| **S4. Cursors, Edge Snapping, Zoom/Pan & Minimap** | 20 | **19.5** | **Verified Real:** Dual draggable cursors `A`/`B` with top ruler flags + live `Δt`, cycle count (`+10.9c`), frequency (`66MHz`), analog `ΔV`, and `ECC:12fix/0err`; working `◄ Edge` / `Edge ►` transition snapping across BOTH digital edges and analog threshold crossings (`scope_sim.rs:224-279`, `main.rs:2219-2250`, proven live `"Snapped Cursor A to next edge on bl_dv_sense_mv @ 9.22ns"` in `v3_kf16`); cursor-anchored wheel zoom (`1x..32x`, `eda_canvas.rs:2917-2930`); `Shift`/`Space`/`Alt`/Middle pan (`2672-2681`); dbl-click & `F` Fit (`2668, 3161`); interactive bottom overview minimap with crimson ECC markers & draggable viewport thumb (`2491-2514, 2659-2666`); full-width maximize auto-collapsing `ParamTree` (`v3_kf17`).<br>**Deduction (-0.5):** Keyboard `ArrowLeft`/`ArrowRight` (`src/main.rs:3181-3210`) snap Cursor A WITHOUT auto-panning when off-screen (unlike toolbar buttons `sc_prev_edge`/`sc_next_edge` at `2224-2244` which DO auto-pan!). |
| **S5. Workbench Integration & Agentic MCP Control** | 20 | **19.0** | **Verified Real:** Seamless `Scope 4` tab & `4` hotkey, reactive PVT corner re-simulation, and 18th Codex MCP tool **`rom_run_scope_sim`** (`src/codex_bridge/mcp_server.rs:463-471, 1440-1458`, unit-tested `18/18` in `codex_bridge/mod.rs:28-37`) emitting `ScopeSimCompleted` directly to the GUI.<br>**Deduction (-1.0):** Stale `"17"` MCP tool strings left in `agent_onboarding.rs:303,340` (missing `rom_run_scope_sim` row), `agent_pane.rs:118,307,354` (`"mcp:17"` visible in `v3_kf16`/`v3_kf17`!), and `codex_client.rs:410` (`baseInstructions` omits `rom_run_scope_sim`). No 1-click cross-probe from a Scope ECC hit to `Physical 2` on that `active_die`. |
| **SCOPE 4 TOTAL** | **100** | **95.0** | **PASS (`>= 95/100` Professional EDA Designer Standard)** |

---

## 3. Updated Full Workbench Scorecard (`D1–D6 = 100 pts`)

| Dimension | Wt | V2 | V3 | V3.1 | **V3.2** | Delta vs V3.1 & Key Evidence |
|---|---:|---:|---:|---:|---:|---|
| **D1. Project, Model & Parameter Lifecycle** | 20 | 4 | 18.0 | 19.0 | **19.0** | Immutable `main`, atomic `.romproj`, cold restart, 4 built-ins + 24B Mistral HF import, 64-step Undo/Redo, 2-click dirty guard, 16/10/16 lists. *(Carryover: static modal row cap & expose `Open .vcd/.fst` in UI.)* |
| **D2. Workspace Windowing, Splitters & Maximize** | 20 | 6 | 18.0 | 18.0 | **19.5** | **+1.5 (`G2.3` -> PASS!)**: `v3_kf10` maximized Verify `ctx_bar` (`⤡ Restore (Esc)  ▶ Tier-1 Verify  Export Tier-2`) 100% clean; `v3_kf03` dragged splitters 100% collision-free (`bottom_drawer.rs:168-225` compact table + `Solvers` + `▾ ⌘B`, 3D HUD clear of colorbar); added `InternalSplitKind::ScopeX` & full-width `PaneId::ScopeWaveform` maximize (`v3_kf17`). *(Minor `-0.5`: at narrow `1280x800` `v3_kf15` with BOTH sidebars open, `ctx_bar` still clips `Bow - +` to `Bo` and Pareto `cand-01` touches `>= 500 t/s`.)* |
| **D3. Design Hierarchy & Parameter Ergonomics** | 15 | 5 | 13.0 | 14.5 | **14.5** | 8-node collapsible `ParamTree`, live search, custom numeric inputs, all 7 editable gate limits + `↺`, non-degenerate custom Pareto axes, baseline diff dots. |
| **D4. Interactive EDA/CAD Canvas & Waveforms** | 15 | 7 | 14.0 | 14.5 | **14.5** | Fixed SPICE3 exact `[t_lo, t_hi]` boundary-clipped polylines (`eda_canvas.rs:1695-1715`) AND added full `wellen`-powered mixed-signal `Scope 4` oscilloscope (`2017-2514`). *(Disciplined `-0.5` for `←`/`→` auto-pan omission, `0mV`/`>=80mV` pill backing, and Scope vertical lane scroll.)* |
| **D5. Agentic Co-Design Without Menu Bloat** | 15 | 11 | 13.0 | 14.5 | **14.5** | **Fixed `P1-03`:** `diff_card` permanently pinned above `composer` (`agent_pane.rs:219-270`, verified in `v3_kf03`, `v3_kf10`, `v3_kf15`–`v3_kf17`) + 18th MCP tool `rom_run_scope_sim` (`mcp_server.rs:463-471`) + Condvar async approval resume (`mod.rs:109-142`). *(Disciplined `-0.5` for stale `"17"` tool strings / missing `rom_run_scope_sim` in `codex_client.rs:410` & `agent_onboarding.rs:303-340` + macOS-only `pbcopy`.)* |
| **D6. Multi-Physics & Numerical Credibility** | 15 | 10 | 14.0 | 14.5 | **14.5** | Now also drives cycle-accurate mixed-signal RTL+AMS `.vcd` simulations coupled to PVT `clock_mhz`, KCL PDN tiers, `ΔV_sense`, BER -> BCH syndromes, and Skydive bursts (`scope_sim.rs`, `physics/mod.rs:157-183`). *(Carryover `-0.5`: empirical Suhir factor & uniform-ambient `k_Si(T)`.)* |
| **TOTAL** | **100** | **43** | **90.0** | **95.0** | **96.5** | **PASS (`>= 95/100`, 0 Hard Caps Tripped, 11/11 Gates PASS)** |

---

## 4. 11-Gate Acceptance Matrix (`G1.1`–`G6.1`) — Final Status

| Gate | V3 | V3.1 | **V3.2** | Summary Evidence |
|---|---|---|---|---|
| **G1.1** (`.romproj` Save/Load + Cold Restart) | PASS | PASS | **PASS** | Atomic save, cold restart (`v3_kf08`), 2-click dirty guard, MCP layout parity. |
| **G1.2** (`>= 4` Models + HF `config.json`) | PASS | PASS | **PASS** | Qwen3-8B (`5.3GB`) + fixed 24B Mistral HF JSON (`13.5GB @ Q2`, `v3_kf07`–`v3_kf08`). |
| **G1.3** (A/B/C Profiles + Undo/Redo) | PASS | PASS | **PASS** | Immutable `main` (`v3_kf09`, `v3_kf12`), 16 profile rows, 64-step Undo/Redo. |
| **G2.1** (Live Draggable Splitters) | PASS | PASS | **PASS** | All 4 outer + 5 inner splits (`ExploreX/Y`, `VerifyX/Y`, `ScopeX`) live-dragged (`v3_kf03`, `v3_kf16`). |
| **G2.2** (Per-Pane Maximize & Restore) | PASS | PASS | **PASS** | All 10 `PaneId`s (including full-width `ScopeWaveform` in `v3_kf17`), 5 distinct views proven live. |
| **G2.3** (Zero Clipping at `1600x960`) | PARTIAL | PARTIAL | **PASS** | **Promoted to PASS!** `v3_kf03`, `v3_kf10`, `v3_kf16`, `v3_kf17` all 100% free of toolbar, table, or HUD collisions at `1600x960`. |
| **G3.1** (Collapsible Param Tree + 7 Limits + Sweep) | PARTIAL | PASS | **PASS** | 8-node tree, `"via"` search, all 7 gate limits + `↺`, non-degenerate `5fps vs Dec` (`v3_kf02`). |
| **G4.1** (2D Optical Zoom `20x` + Ruler + Fit) | PASS | PASS | **PASS** | `3.3x` zoom, calibrated mm rulers, auto-offset `M` ruler (`v3_kf09`), `Space`/Alt/Middle temp Pan. |
| **G4.2** (A/B Cursors + Cross-Probing + Scope 4) | PASS | PASS | **PASS** | SPICE3 boundary-clipped X-zoom + A/B cursors (`v3_kf10`), TimeCursor A/B (`v3_kf05`), AND full `Scope 4` `wellen` oscilloscope (`v3_kf16`, `v3_kf17`). |
| **G5.1** (Codex MCP + Condvar Approval + `⌘K`) | PARTIAL | PASS | **PASS** | 18 MCP tools (incl. `rom_run_scope_sim`), Condvar async approval resume (`mod.rs:109-142`), pinned `diff_card`, 48 slots + Stop + Copy, all shortcuts wired. |
| **G6.1** (KCL PDN + PVT + `k_Si(T)` + Tier-2 + VCD) | PASS | PASS | **PASS** | KCL monotonic PDN, `k_Si(T)`, per-tier BER, runnable `tier2_redhawk_seascape.py`, `.SUBCKT` HSPICE, real `wellen` `.vcd` round-trip. |

---

## 5. Remaining Polish Findings (Honest Backlog for v3.3 -> `99/100`)

1. **[P1 | D5] Update Stale `"17"` MCP Tool Strings & Codex Prompt for Tool #18 (`rom_run_scope_sim`):**
   - `src/codex_bridge/codex_client.rs:410`: Add `rom_run_scope_sim` to `baseInstructions` so local Codex proactively invokes Scope 4 mixed-signal runs.
   - `src/widgets/agent_onboarding.rs:303, 330, 340`: Update `"17 Tools"` / `"17/17"` -> `"18 Tools"` / `"18/18"` and add the `ToolRow` for `rom_run_scope_sim` (`ComputeJob`).
   - `src/widgets/agent_pane.rs:118, 307, 354` & `src/main.rs` status bar: Update `"mcp:17"` / `"17 MCP tools"` -> `"mcp:18"` / `"18 MCP tools"`.
2. **[P1 | D4/Scope] Add Auto-Pan on `ArrowLeft`/`ArrowRight` Edge-Snap (`src/main.rs:3181-3210`):** Mirror the off-screen viewport centering already implemented in `sc_prev_edge`/`sc_next_edge` (`main.rs:2224-2228, 2240-2244`) so keyboard edge-stepping never snaps Cursor A out of view.
3. **[P1 | D1/Scope] Expose External `.vcd`/`.fst` Loader in Scope Toolbar & MCP:** Wire an `"Open VCD/FST"` button (and optional `vcd_path` param in `rom_run_scope_sim`) directly to the already-implemented `load_scope_from_waveform_file` (`src/physics/scope_sim.rs:558`), lift the `.take(24)` cap via a searchable signal picker, and add vertical scrolling when open Scope lanes exceed viewport height (`eda_canvas.rs:2229`).
4. **[P2 | Scope Visual Craft]** Add translucent dark pill backing (`hud_rbox`) behind `0mV`/`190mV` and `>=80mV`/`<=35mV` analog labels (`eda_canvas.rs:2410, 2416, 2456-2457`) so traces never strike through text, render 4-state `X`/`Z` bits in red/blue (`2298-2320`), and add 1-click cross-probing from a Scope ECC event (`active_die`) to `Physical 2`.
5. **[P2 | Narrow `1280x800` Layout (`v3_kf15`)]** Compact `ctx_bar` buttons below `1320px` (or auto-hide `ParamTree` below `1300px`) so `Bow - +` never clips when both sidebars remain open at `1280x800`, and offset Pareto `cand-01` callout away from `>= 500 t/s gate` when pane width `< 340px`.
6. **[P2 | Cross-Platform & Physics]** Replace macOS-only `pbcopy` (`src/main.rs:2439`) with cross-platform clipboard, and refine Suhir warpage (`tier0_system.rs:357`) & nonlinear per-cell `k_Si(T(x,y,z))`.
