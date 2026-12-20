# ADR-0001: Three-Tier Coupled Multi-Physics Engine (Tier-0 / Tier-1 / Tier-2)

- **Status:** Accepted (Implemented in v3; Verified by `veteran-eda-tool-critic` Gate `G6.1: PASS`)
- **Date:** 2026-12-19
- **Primary Code:**
  - `src/physics/tier0_thermal.rs`
  - `src/physics/tier0_circuit.rs`
  - `src/physics/tier0_system.rs`
  - `src/physics/tier1_verify.rs`
  - `src/physics/tier2_signoff.rs`
  - `src/physics/params.rs`
  - `src/physics/mod.rs`

---

## 1. Context

Designing a 3D-stacked Via-ROM + Compute Base Die AI accelerator couples five normally siloed domains:
1. **3D Thermal:** Base logic MAC heat flux + active ROM tier power + vertical silicon/BEOL/TIM thermal resistance (`ΔT`, `T_j`).
2. **3D Power Delivery (PDN):** Vertical TSV/hybrid-bond current return paths from package C4 bumps through Base Die up to ROM tiers `D0..D(H-1)` (`IR drop` obeying Kirchhoff's Current Law).
3. **ROM Bitline & ECC Reliability:** Pitch-dependent bitline `R/C` parasitics, sense-amplifier differential swing (`ΔV`), thermal noise (`kT/C`), PVT corner scaling (`TT/FF/SS`, `Vdd`, `T_sink`), raw BER, and BCH/ECC post-correction yield.
4. **Thermo-Mechanical Warpage:** CTE mismatch across thinned silicon stack (`2H/4H/6H`), BEOL copper density, and TSV copper fill fraction (`bow µm`).
5. **AI System Performance & Economics:** Model weight capacity, tile fit on base die, TTFT, Skydive 5fps decode throughput (`token/s`), wafer yield, and 3D-ROM vs. 3D-DRAM BOM (`¥`).

Commercial golden solvers (**Ansys RedHawk-SC, Ansys Mechanical, Synopsys HSPICE, Siemens Calibre**) require hours to tens of hours per run and cannot drive interactive architectural pathfinding or real-time AI-agent parameter sweeps. Conversely, disconnected lookup tables or heuristic curves break physical conservation laws (e.g., non-monotonic IR drop or PVT-decoupled leakage) and mislead architects.

---

## 2. Decision

Adopt a **Three-Tier Coupled Multi-Physics Architecture** where every parameter edit propagates cleanly from interactive physics to local transient calibration to foundry-ready signoff decks:

### Tier-0: Sub-5ms Coupled Analytical / Reduced-Order Solvers (Interactive Loop)
- **3D RC Thermal Network (`tier0_thermal.rs`):** 16×16 spatial thermal grid across Base + `H` ROM tiers with MAC-area power concentration, temperature-coupled subthreshold leakage iteration, and exposed `k_Si`, `k_BEOL`, `R_TIM`, and residual telemetry.
- **KCL-Valid 3D PDN IR-Drop (`tier0_circuit.rs`):** Strict vertical cumulative current summation from package bumps upward so `IR(Base) <= IR(D0) <= ... <= IR(D(H-1))` (explicitly banning any ad-hoc per-tier attenuation factors such as v2's `0.82^z`).
- **PVT-Coupled Bitline RC & System Solver (`tier0_circuit.rs`, `tier0_system.rs`):**
  - PVT corner (`TT 25°C`, `FF 25°C`, `SS 85°C`, plus custom `Vdd`/`T_sink` overrides) drives `fmax_scale`, `p_leak_w`, sense margin `ΔV`, raw BER, TTFT, and 5fps decode `token/s`.
  - Coupled Suhir warpage incorporates BEOL metal-layer count/copper fraction and TSV copper fill fraction.
  - Base die floorplan tile-fit check enforces physical geometry compatibility for 4 quadrant ROM stacks on variable `base_area_mm2`.
  - Live multi-point Pareto sweep recomputes dynamically across configurable X/Y metrics (`BOM`, `5fps`, `TTFT`, `ΔT`, `IR`, `Bow`, `ECC`).

### Tier-1: ~1-Second Local Calibration & Transient Verification (`tier1_verify.rs`)
- Emits a real 1:1 `.cir` SPICE bitline netlist matching active `pitch_drive`, BEOL RC, and PVT parameters.
- Executes local `ngspice` when installed (parsing real transient stdout/waveform) OR falls back transparently to a native Rust Modified Nodal Analysis (MNA) transient integrator + 10,000-trial BCH Monte Carlo ECC yield engine.
- **Strict Attribution Invariant:** Solver provenance (`ngspice` vs. `Rust MNA`, fine-grid convergence residual, and delta vs. Tier-0) is always displayed honestly in the `Solvers & Residuals` drawer tab (`bottom_drawer.rs`).

### Tier-2: Foundry Signoff Deck & Validation Artifact Generator (`tier2_signoff.rs`)
- Generates 10 verifiable, SHA-256 checksummed artifacts on disk (`signoff_out/<run_id>/`) behind a host Approval Gate (`ADR-0003`):
  1. Self-contained HSPICE bitline subcircuit (`.sp` with `.SUBCKT rom_bitline_512`)
  2. Calibre DRC/CMP density ruleset (`.svrf` with `LAYER` & `DENSITY` checks)
  3. RedHawk-SC / Electrothermal parameter config (`.tcl`)
  4. 3D-IC Stackup & TSV/Hybrid-bond physical spec (`.json`)
  5. Layer-to-Physical-ROM address map (`.json`)
  6. Base compute control microcode schedule (`.json`)
  7. RTL / FPGA verification vectors (`.sv` / `.hex`)
  8. QAT quantization-aware training constraint spec (`.json`)
  9. Full PPA / Thermal / Yield / BOM signoff report (`.md`)
  10. SHA-256 artifact manifest (`manifest.json`)

---

## 3. Consequences

### Positive
- Architects and the Codex agent iterate at **60 FPS** during exploration while respecting KCL, thermal-leakage coupling, PVT corners, and physical tile geometry.
- Zero black-box magic: every solver residual, assumption, and Tier-0 vs. Tier-1 delta is inspectable inline via `Solvers & Residuals` and `ArtifactViewer`.
- Seamless handoff into commercial golden signoff tools (**HSPICE, Calibre, RedHawk-SC, 3DIC Compiler**) without pretending to replace foundry tapeout legal signoff.

### Trade-offs & Known v3.1 Refinements (`P2-02`, `P2-03`)
- Spatial `raw_ber_grid` currently evaluates at `z = 1` rather than per ROM tier `z = 1..=H` (`tier0_circuit.rs:379`); v3.1 will compute per-tier grids.
- Thermal conductivity `k_Si` is currently temperature-constant; v3.1 will add `k_Si(T) ∝ (300/T)^1.3`.
- Suhir warpage uses a calibrated empirical multiplier (`tier0_system.rs:357`); v3.1 will move to closed-form multi-layer composite laminate curvature.
- RedHawk-SC `.tcl` export (`tier2_signoff.rs:144-162`) currently emits `set VAR` parameter headers rather than full runnable RedHawk-SC Seascape Python commands; v3.1 will emit executable Seascape scripts.
