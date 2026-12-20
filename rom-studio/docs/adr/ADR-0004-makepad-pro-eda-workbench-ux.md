# ADR-0004: Makepad Quiet-Chrome Pro-EDA Workbench, Resizable Splitters, Per-Pane Maximize & Hierarchical Parameter Tree

- **Status:** Accepted *(Implemented in v3; Gates `G2.1`, `G2.2`: PASS; `G2.3`, `G3.1`: PARTIAL)*
- **Date:** 2026-12-19
- **Primary Code:**
  - `src/main.rs`
  - `src/theme.rs`
  - `src/widgets/splitter.rs`
  - `src/widgets/param_tree.rs`
  - `src/widgets/bottom_drawer.rs`
  - `src/widgets/command_palette.rs`

---

## 1. Context

Traditional commercial EDA suites (**Virtuoso, 3DIC Compiler, Innovus**) bury workflows under 1,000+ nested menus and modal sub-dialogs, while naive AI demo UIs suffer from the opposite failure mode (exposed in our v2 critic baseline `43/100 HARD FAIL`):
- Fixed-pixel non-resizable panes that waste monitor space and clip toolbars.
- Inability to maximize a busy Pareto plot, SPICE waveform, 2D floorplan, or TimeCursor drawer to full viewport.
- A flat, uncollapsible vertical wall of parameters with no hierarchy, search, custom numeric entry, or baseline diff indicators.
- Dynamic layout `f64::clamp` panics on narrow laptop viewports (`< 1600×960`).

We needed a **Quiet-Chrome Pro-EDA Workbench** combining native GPU-accelerated rendering, genuine EDA windowing ergonomics, and agentic command simplicity without menu bloat.

---

## 2. Decision

### 2.1 Native Rust + Makepad GPU Shell & 4 Perspectives
- Built on **Makepad** (`makepad-widgets`) for native 60 FPS GPU vector/canvas drawing, sub-millisecond physics-to-pixel redraws, zero Electron memory overhead, and `--remote` deterministic GUI automation.
- Organized into **4 clean Perspectives** (`1`–`4` hotkeys) plus a **`⌘K` Command Palette** (15 categorized keyboard-navigable actions) instead of deep menu bars:
  1. **Explore:** Multi-objective Pareto frontier + Active vs. Baseline Diff Matrix + 3D Stack Mini-Twin.
  2. **Physical:** Full 2D Floorplan / 2.5D Exploded / 3D Thermal-IR-BER-Warpage CAD canvas.
  3. **Verify:** 4-quadrant Tier-1 verification suite (SPICE3 bitline transient, 3D PDN IR-drop bar, Suhir Warpage bar, BCH-MC ECC yield curve).
  4. **Signoff:** Tier-2 artifact manifest (all 10 outputs + SHA-256) + inline `ArtifactViewer` + approval workflow.
- All 18 advertised shortcuts are strictly guarded by `is_text_input_focused(&self, cx)` (`src/main.rs:402-428`) so typing in search/numeric/chat inputs never triggers single-key CAD tools (`M`, `F`, `P`, `1`–`4`).

### 2.2 Full Outer & Inner Draggable Splitters (`splitter.rs`, `eda_canvas.rs`)
- Every outer workbench pane wraps in `ResizableSlot` separated by interactive `DragSplitterV` / `DragSplitterH` handles:
  - Left `ParamTree` inspector (`210..420px`)
  - Bottom `Constraints / TimeCursor / Solvers` drawer (`110..460px`)
  - Right docked `Codex AgentPane` (`260..560px`) & Bottom docked `Codex` (`140..420px`)
- Inner Explore (`explore_split_x`, `explore_split_y`) and Verify (`verify_split_x`, `verify_split_y`) 2×2 quadrants also support live mouse-dragged splitting directly on canvas.
- All split ratios & pixel dimensions persist in `LayoutPrefs` inside `.romproj`.

### 2.3 Per-Viewport Maximize & Restore (`PaneId`)
- Every major viewport and sub-pane (9 `PaneId` targets: Pareto, Diff Matrix, 3D Mini-Twin, Physical CAD, SPICE3 Waveform, PDN/Warpage, ECC Curve, Bottom Drawer, Codex AgentPane) supports one-click **Maximize / Restore** via `⤢` header button, header double-click, floating `Restore` pill, or `Esc`.

### 2.4 Hierarchical Collapsible `ParamTree` (`param_tree.rs`)
- Replaces v2's flat parameter wall with an **8-node collapsible engineering hierarchy**:
  1. `Model & Workload`
  2. `3D Stack & Architecture` (including `Via-Only` ROM toggle & custom `base_area` / `MACs` / `MHz` inputs)
  3. `ROM Array & Bitline`
  4. `BEOL & TSV Interconnect`
  5. `ECC & Redundancy`
  6. `PVT & Thermal Corner` (custom `T_sink °C` & `Vdd V` inputs)
  7. `Economics & Volume` (custom wafer/unit volume)
  8. `Gates & Pareto Sweep` (editable limits, custom X/Y metrics, stack sweep toggles)
- Supports `+All` / `-All`, live substring search filter (e.g., `"via"`), and **cyan baseline-diff indicator dots** showing modified parameters vs. `"main"`.

### 2.5 Responsive Laptop Windowing & Panic-Proof Clamping
- Default launch window set to `1440×880` (`src/main.rs:65`) to fit 14" MacBook Pro logical displays natively without OS squishing.
- All dynamic viewport/HUD bounds use panic-proof `safe_clamp(v, lo, hi)` (`src/widgets/eda_canvas.rs:145-151`, `bottom_drawer.rs:339-340`), verified with 0 panics down to `820×560` across all 4 perspectives.

---

## 3. Consequences

### Positive
- Cleared Hard Caps #2 (splitters), #3 (maximize), and D3 flat-wall penalty (`D2: 6→18/20`, `D3: 5→13/15`).
- Zero desktop resize crashes across laptop and narrow split-screen sizes.

### Remaining v3.1 Gaps (`G2.3: PARTIAL`, `G3.1: PARTIAL`)
Two gates remain `PARTIAL` per [v3_veteran_eda_audit_final.md](../../v3_veteran_eda_audit_final.md):
1. **`G2.3` (`P1-05`) — Residual HUD / Table Text Collisions & Edge Clips:**
   - Diff Matrix row 4 (`v3_kf08`): widen `BASE` / `ACTIVE` value columns so `102.1mV` and `+7.0°C` always have clear horizontal gutter.
   - TimeCursor (`v3_kf05`): move `Δt(A→B)` readout to a dedicated top-right header pill above the timeline bar so it never overlaps `L0` or cursor `A`.
   - 2D Measurement Ruler (`v3_kf09`): dynamically offset the ruler distance pill away from die center (`Base 16K MAC` badge) and widen `Cross-Probe` card slightly for `3.3×`.
   - Minor right-edge grazes in Solvers card 1 (`v3_kf12`), Verify strip (`v3_kf11`), Signoff Card 4 `ROLE` column (`v3_kf14`), and 10-char model-badge truncation (`agent_pane.rs:307`).
2. **`G3.1` (`P1-02`, `P1-06`) — Parameter Tree Completeness:**
   - *Already fixed post-audit (`P1-02`):* `CycleSweepXAxis` / `CycleSweepYAxis` (`src/main.rs:1948-1968`) now skip the active opposite axis so Pareto never collapses into a degenerate `5fps vs 5fps` 45° diagonal.
   - *Remaining for v3.1:* Expose all 7 `ConstraintLimits` (`TTFT`, `ECC`, `ΔT`, `IR` in addition to `BOM`, `5fps`, `Bow`) inside `ParamTree` (`param_tree.rs:312-318`), replace `↻` axis cyclers with direct dropdown selectors, and add per-parameter reset-to-baseline buttons.
