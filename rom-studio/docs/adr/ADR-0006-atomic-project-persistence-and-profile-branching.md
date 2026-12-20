# ADR-0006: Atomic `.romproj` Persistence, Cold-Restart Recovery, `.romparam.json` Profiles & Protected Baselines

- **Status:** Accepted (Implemented in v3; Verified by `veteran-eda-tool-critic` Gates `G1.1: PASS`, `G1.3: PASS`)
- **Date:** 2026-12-19
- **Primary Code:**
  - `src/workspace.rs`
  - `src/model.rs`
  - `src/widgets/workspace_modal.rs`
  - `src/main.rs`
  - `projects/qwen4_skydive_v3.romproj`

---

## 1. Context

In v2, ROM-3D Studio had **zero persistence**: closing the app lost all parameter sweeps, custom models, profiles, and layout adjustments, tripping **Hard Cap #1 (`<= 72/100`)**. A professional EDA workbench must survive crashes and restarts cleanly, let architects save/load named studies and reusable parameter profiles, compare candidates side-by-side (`A/B/C`), undo mistakes instantaneously, and prevent accidental corruption of the golden baseline (`main`).

---

## 2. Decision

### 2.1 Versioned Atomic `.romproj` Workspace Format (`src/workspace.rs`)
- Each study serializes to a self-contained JSON `.romproj` file (`schema_version: 3`) storing:
  - `project_name`, `created_at`, `updated_at`
  - Active `DesignParams` (including full embedded `ModelArchitectureSpec` and custom `ConstraintLimits`)
  - Named profile branches (`BTreeMap<String, DesignParams>`) + `baseline_profile` & `active_profile`
  - `SweepConfig` (custom Pareto X/Y axes & enabled stacks)
  - `LayoutPrefs` (outer splitter pixels, inner Explore/Verify ratios, Codex dock placement)
- **Crash-Safe Atomic Writes:** Every Save / Save As writes to `<file>.tmp.<pid>` first, flushes to disk, and performs an atomic `fs::rename` onto the target `.romproj` path so a mid-write crash can never corrupt an existing project.
- **Cold-Restart Recovery (`.last_workspace`):** Saving or opening a project updates `projects/.last_workspace`; on cold launch, `ROM-3D Studio` restores the exact last saved `.romproj` automatically (proven via real process kill & relaunch in `record_v3_walkthrough.py`).

### 2.2 Named Parameter Profiles (`.romparam.json`) & A/B/C Diff
- Architects can export any active design point as a portable `.romparam.json` profile, import profiles into other projects, switch branches, and compare up to 3 profiles side-by-side (`A/B/C` live KPI & parameter delta table in `WorkspaceModal` → `Profiles & A/B/C Diff`).

### 2.3 64-Step Undo / Redo & Dirty Indicator (`*`)
- `UndoHistory` (`src/workspace.rs:300-356`) maintains a 64-step bounded snapshot stack of `(label, DesignParams, active_branch)` wired to `⌘Z` / `⇧⌘Z` and top-bar buttons.
- Any unsaved mutation marks `st.dirty = true`, surfacing a visible `*` dirty indicator next to the project title until saved (`⌘S`).

### 2.4 Protected Immutable `"main"` Baseline (`P1-01` Fixed Post-Audit)
- The golden baseline branch (`"main"`) should only be promoted via explicit **Commit to Main** gated by the ADR-0003 `ApprovalModal`.
- *Post-audit fix applied:* `ParamTreeAction::LoadV1Baseline` (`src/main.rs:1987-1997`) now loads V1-6H parameters into `"v1-draft"` rather than switching `active_branch` onto `"main"`, eliminating the silent in-place baseline mutation caught during V3 walkthrough review (`P1-01`).

---

## 3. Consequences

### Positive
- Cleared Hard Cap #1 completely (`D1: 4→18/20`, `G1.1: PASS`, `G1.3: PASS`).
- Seeded default workspace (`projects/qwen4_skydive_v3.romproj`) + bundled HF configs provide an immediately runnable, reproducible first-run experience.

### Trade-offs & Known v3.1 Refinements (`P1-04`, `P1-06`)
- Add a dirty-unsaved confirmation dialog before `New Project` / `Open Project` discards unsaved changes (`src/main.rs:2243-2271`).
- Replace the fixed 6/4/6 static row caps in `WorkspaceModal` (`workspace_modal.rs:139-213`) with dynamically scrollable lists for large project directories.
- Sync `StudioState.layout` into `SharedHostState` so MCP `rom_project_save` preserves dragged splitter geometry identically to GUI `⌘S` (`P1-04`).
