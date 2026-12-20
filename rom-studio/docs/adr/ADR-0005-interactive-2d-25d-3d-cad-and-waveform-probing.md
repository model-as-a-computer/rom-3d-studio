# ADR-0005: Interactive 2D/2.5D/3D CAD Canvas, Waveform Cursors & Bidirectional Cross-Probing

- **Status:** Accepted (Implemented in v3; Verified by `veteran-eda-tool-critic` Gates `G4.1: PASS`, `G4.2: PASS`)
- **Date:** 2026-12-19
- **Primary Code:**
  - `src/widgets/eda_canvas.rs`
  - `src/widgets/bottom_drawer.rs`
  - `src/widgets/artifact_viewer.rs`
  - `src/main.rs`

---

## 1. Context

IC architects and layout engineers judge an EDA canvas within 10 seconds by whether it behaves like a real physical CAD/waveform instrument or a static chart:
- Does 2D zoom actually scale physical geometry up to micro-bank detail (`20×`) around the mouse cursor, with calibrated millimeter rulers and a spatial measurement tool?
- Does clicking a Base Logic Die vs. a stacked ROM die (`D0..D5`) show honest, die-specific floorplans and probes (no fake ROM BER on the Base compute die, no off-die active-bank highlight bugs)?
- Can you drag `A/B` measurement cursors across SPICE transient waveforms and `TimeCursor` decode timelines to read real `Δt`, `ΔV`, and slew rate (`mV/ns`)?
- Does clicking a failing KPI chip jump directly to the offending physical layer, heatmap field, and die?

---

## 2. Decision

Build a unified GPU-rendered vector CAD and waveform canvas (`EdaCanvas` + `BottomDrawer`) with true optical coordinate transforms, physics-coupled overlays, and bidirectional cross-probing:

### 2.1 True Optical 2D Floorplan & Physical CAD (`eda_canvas.rs:1130-1420`)
- **Optical Zoom (`0.5×..20×`) & Pan:** Cursor-centered scroll-wheel zoom (`eda_canvas.rs:2097-2114`), drag pan, marquee box-zoom, and instant `Fit` (`F`), with strict `v_rect_clipped` viewport clipping so zoomed geometry never bleeds over rulers or HUDs.
- **Calibrated Dynamic mm Rulers:** Top and left rulers adapt tick density continuously to zoom level and active `base_area_mm2.sqrt()`.
- **2D Spatial Measurement Ruler (`M`):** Click-drag between any two coordinates on the die to measure real physical Euclidean distance `d = X.XX mm (XXXX µm)` plus `Δx` / `Δy` directly in die millimeters.
- **Die-Specific Physical Geometry (`Base` + `D0..D5`):**
  - `Base` renders a dynamic 8-block Compute Base Die floorplan (MAC array sized from `effective_mac_area_mm2`, SRAM banks, KV-cache buffer, router/control, NoC, I/O) and displays an **honest Base probe** (power density, `T_j`, IR drop — explicitly omitting ROM bitline BER).
  - `D0..D(H-1)` (including `D4`/`D5` on `6H` stacks) render 4 quadrant tiles × 16 sub-banks with dynamic TSV keep-out islands and dynamic uncorrectable error probability (UEP) markers.
  - Strict `die_idx == sample.active_die` check prevents highlighting an active ROM bank on the wrong die, displaying a clear off-die indicator banner instead.

### 2.2 Solved 2.5D Exploded & 3D Thermal/IR/BER/Warpage Twin (`eda_canvas.rs:458-675`)
- 360° painter-sorted orbit (azimuth/pitch mouse drag) + adjustable `Z-Spread` (`1.0×..4.0×`) for 2.5D exploded inspection.
- Each stacked ROM tier subdivides into `4×4` cells per quadrant (**8×8 solved heatmap cells per tier**) mapped through a perceptual scientific colormap (`Inferno/Thermal`) across selectable physical fields (`Thermal ΔT`, `PDN IR`, `Raw BER`, `Warpage Bow`).

### 2.3 Interactive Waveform & Timeline `A/B` Cursors
- **SPICE3 Bitline Transient (`eda_canvas.rs:1570-1635`):** Live draggable amber `A` and cyan `B` cursors computing real `Δt (ns)`, `ΔV (mV)`, and slew rate (`mV/ns`) on the active Tier-1 bitline curve.
- **Model-Agnostic `TimeCursor` (`bottom_drawer.rs:225-343`):** Scrubbable `0..100%` decode step playhead + draggable `A/B` interval cursors (`Δt ms`) synchronized with active ROM die/bank highlight on the 2D/3D canvas.

### 2.4 Global Dockable `〜 Scope` Mixed-Signal Oscilloscope & RTL Logic Analyzer Tool (`⌘4`)
- **Proper EDA Taxonomy (Instrument Tool, NOT a Workflow Step):** Top workflow switcher stays purely 3 stages (`Explore 1 | Physical 2 | Verify 3`); **`〜 Scope ⌘4`** sits in the top-right Global Tools bar alongside `Codex ⌘J` and docks cleanly inside the resizable bottom instrument bay (`Constraints | TimeCursor | 〜 Scope (VCD) | Physics Curves | Solvers`) for live split-screen Co-Debug underneath any active stage, with 1-click **`[⤢]`** full-canvas maximize (`Esc` restores to split Co-Debug).
- **Real IEEE-1364 `.vcd` + `wellen v0.25.7` Engine (`src/physics/scope_sim.rs`):** Runs a cycle-accurate 48-cycle mixed-signal simulation (8× analog oversampling = 384 time steps) coupled to the active `Tier0Solution` (effective PVT `clock_mhz`, `ΔV_sense`, KCL PDN droop, power, and raw BER → BCH-16 syndromes), writes a genuine `.vcd` (`$var wire` digital + `$var real 64` AMS analog) to `signoff_out/scope_runs/`, and parses it back from disk via `wellen::simple::read` (the same parser supports external Verilator `.vcd`/`.fst` traces).
- **Verdi / ViVA-Grade Waveform UI + Live Physical Cross-Probing (`eda_canvas.rs`):** Draggable `ScopeX` signal-tree splitter, vertical lane scroll when docked short, collapsible `DIGITAL CONTROL`, `RTL BUSES & ECC SYNDROME`, and `ANALOG OSCILLOSCOPE (AMS)` groups, live `VAL@A` / `VAL@B` columns, `All/Dig/Ana/ECC` filters, `HEX/DEC/BIN` + symbolic FSM decode (`GDN_MAC`, `VIT_5FPS`, `ECC_FIX`), exact `[t_lo, t_hi]` boundary-clipped analog traces with pill-backed axis/limit labels (`≥80mV`, `≤35mV`), 4-state `X`/`Z` rendering, dual draggable `A/B` cursors (`Δt`, cycles, frequency, `ΔV`), `◄ Edge / Edge ►` + `←`/`→` auto-panning transition snapping, live **`Scope → Physical` Die cross-probing** (moving Cursor A syncs `active_die` onto the 2D/3D CAD viewport above!), cursor-centered wheel zoom (`1×..32×`), interactive minimap with ECC error ticks, and Codex MCP tool #18 (`rom_run_scope_sim`).

### 2.5 Bidirectional Cross-Probing & Inline Artifact Viewer
- Clicking any of the **8 top `GateChip`s** or **8 `Constraints` drawer rows** routes directly to the responsible Perspective, Physical Field, and Die (e.g., `ΔT` → Physical 2D Base Thermal; `IR` → Verify PDN; `Bow` → Physical 3D Warpage; `BOM` → Explore Pareto).
- Clicking any of the **10 Signoff manifest rows** opens the read-only inline **`ArtifactViewer`** modal displaying live generated HSPICE/Calibre/RedHawk/JSON deck text and verified SHA-256 digest.

---

## 3. Consequences

### Positive
- Passed `G4.1` and `G4.2` cleanly (`D4: 14.5/15`, dedicated **`Scope 4: 95.0/100 PASS`**, full workbench **`96.5/100 PASS`** in the V3.2 veteran audit).
- Architects can measure real die distances, inspect bitline transient & mixed-signal RTL/AMS `.vcd` waveforms with `A/B` cursors and edge-snapping, and trace a failing KPI straight to a physical die hotspot in one click.

### Implemented in v3.1–v3.2 & Future v3.3 Backlog
- **Completed in v3.1–v3.2:** Middle-mouse/`Space`/Alt temporary Pan, Pareto hover tooltips, SPICE3 X-zoom & exact boundary-clipped polylines, and full `wellen`-backed `Scope 4` mixed-signal oscilloscope.
- **v3.3 Polish Backlog:** Expose `"Open .vcd/.fst"` in the Scope toolbar, auto-pan on `←`/`→` keyboard edge-snap, add translucent pill backing behind `0mV`/`≥80mV` analog annotations, and add 1-click Scope-to-`Physical 2` ECC die cross-probing.
