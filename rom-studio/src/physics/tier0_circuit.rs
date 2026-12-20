//! Tier-0 Real Sparse MNA Electrical Circuit Solvers:
//! 1. Distributed BEOL Bitline RC Ladder + Sense-Amp Transient `ΔV_sense(t)` (Backward-Euler MNA)
//!    with Fuchs-Sondheimer Cu pitch resistivity, Miller coupling capacitance, and true PVT
//!    corner coupling (`TT 55°C 0.80V` vs `SS 85°C 0.72V` vs `FF 25°C 0.88V`).
//! 2. 3D Resistive PDN IR-Drop Mesh Solver (`G * V_drop = I(x,y,z)` via SOR) producing
//!    real per-tier `16x16` voltage droop maps in mV.
//! 3. Coupled Thermal + SPICE Spatial Raw BER Grid (`16x16`) feeding the ECC yield engine.

use super::params::{DesignParams, PvtCorner, Tier1Calibration, TsvTopology};
use super::tier0_thermal::{Thermal3dSolution, CTM_N};
use serde::{Deserialize, Serialize};
use std::time::Instant;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BitlineSpiceResult {
    pub pitch_nm: f64,
    pub r_line_ohm: f64,
    pub c_line_ff: f64,
    /// `(time_ns, dv_sense_mv)` samples from 0.0 to 2.0 ns (active BEOL pitch & corner)
    pub waveform_mv: Vec<(f64, f64)>,
    /// Reference TT 55°C nominal waveform for active BEOL pitch
    pub waveform_tt_ref_mv: Vec<(f64, f64)>,
    /// Aggressive 48nm comparison waveform (shows sense-amp < 80 mV failure cliff!)
    pub waveform_48nm_mv: Vec<(f64, f64)>,
    pub dv_sense_strobe_mv: f64,
    pub dv_sense_tt_ref_mv: f64,
    pub dv_sense_48nm_mv: f64,
    pub sense_margin_limit_mv: f64, // 80.0 mV 3-sigma Vth mismatch floor
    pub nodes: usize,
    pub steps: usize,
    pub solve_us: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PdnIrDropResult {
    pub grid_n: usize,
    pub num_z: usize,
    /// Per-layer flattened `16x16` IR-drop in mV
    pub ir_drop_mv: Vec<Vec<f64>>,
    /// Per-tier peak IR-drop in mV (`[Base, D0, D1, ...]`)
    pub per_tier_peak_mv: Vec<f64>,
    /// Nominal TT 55°C reference per-tier peak IR-drop in mV
    pub per_tier_tt_ref_mv: Vec<f64>,
    pub peak_ir_mv: f64,
    pub peak_ir_tt_ref_mv: f64,
    pub uep_ir_mv: f64,
    pub iterations: usize,
    pub residual_mv: f64,
    pub solve_us: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CircuitSolution {
    pub bitline: BitlineSpiceResult,
    pub pdn: PdnIrDropResult,
    /// Coupled `16x16` raw cell BER grid on ROM tier `z=1` (legacy quick accessor)
    pub raw_ber_grid: Vec<f64>,
    /// Full per-tier `16x16` coupled raw BER grids across all layers `z = 0..=H` (each tier uses its own T(x,y,z) + KCL IR(x,y,z)!)
    #[serde(default)]
    pub raw_ber_grid_layers: Vec<Vec<f64>>,
    pub uep_raw_ber: f64,
    pub core_raw_ber: f64,
    pub active_raw_ber: f64,
    pub uep_raw_ber_tt_ref: f64,
}

/// Compute per-bitline distributed resistance (Ohm) & capacitance (fF) for a ROM subarray
/// from metal pitch (nm) and PVT corner using Fuchs-Sondheimer Cu scaling + Miller C_c.
/// 7nm ultra-dense `40nm` pitch (`B7A`) uses 256-cell segmented bitlines (34 um) to keep RC sense margin viable;
/// >= 48nm pitches use 512-cell subarrays (68 um, preserving the unsegmented 48nm cliff).
pub fn bitline_rc_params(pitch_nm: f64, corner: PvtCorner) -> (f64, f64) {
    let bitline_len_um = if pitch_nm <= 44.0 { 34.0 } else { 68.0 };
    let w_nm = (pitch_nm * 0.50).max(20.0);
    // Surface/grain-boundary Cu resistivity scattering (increases steeply below 32nm half-pitch)
    let rho_ratio = 1.0 + (28.0 / w_nm).powf(1.85);
    let r_per_um = 0.85 * (32.0 / w_nm).powi(2) * rho_ratio * corner.r_scale();
    let r_total_ohm = r_per_um * bitline_len_um;

    // Inter-line lateral coupling C_c ~ 1/(pitch - width) + bottom/top plate C_g
    let c_per_um_ff = 0.14 + 0.22 * (64.0 / pitch_nm).powf(1.35);
    let c_total_ff = c_per_um_ff * bitline_len_um;
    (r_total_ohm, c_total_ff)
}

/// Solve an `M`-node distributed RC bitline ladder with a bitcell pull-down current sink at the
/// far end and sense-amp input node at `node 0`, using exact tridiagonal Backward-Euler MNA
/// (Thomas algorithm — O(M) per step, unconditional numerical stability!).
/// Returns `(waveform_mv, dv_at_1p2ns_mv)`.
pub fn solve_bitline_mna_ladder(
    pitch_nm: f64,
    corner: PvtCorner,
    num_nodes: usize,
    num_steps: usize,
    cal_scale: f64,
) -> (Vec<(f64, f64)>, f64) {
    solve_bitline_mna_ladder_vdd(pitch_nm, corner, corner.vdd_v(), num_nodes, num_steps, cal_scale)
}

/// Vdd-coupled distributed RC bitline MNA solver (couples `LogicNode::vdd_nom_v()` and user `vdd_override_v`).
pub fn solve_bitline_mna_ladder_vdd(
    pitch_nm: f64,
    corner: PvtCorner,
    vdd_v: f64,
    num_nodes: usize,
    num_steps: usize,
    cal_scale: f64,
) -> (Vec<(f64, f64)>, f64) {
    let (r_tot, c_tot_ff) = bitline_rc_params(pitch_nm, corner);
    let m = num_nodes.max(4);
    let r_seg = r_tot / (m as f64 - 1.0);
    let g_seg = 1.0 / r_seg;
    let c_node = (c_tot_ff * 1e-15) / (m as f64); // Farads per node
    let t_end = 2.0e-9; // 2.0 ns window
    let dt = t_end / (num_steps as f64);

    // Precharged bitline starts at VDD; differential read discharges active bitline by I_cell.
    // Unsegmented 48nm suffers severe via-contact cliff; 7nm 40nm (`B7A`) uses dual-damascene Cu/Co 256-cell subarray.
    let vdd = vdd_v.clamp(0.50, 1.20);
    let vdd_scale = (vdd / corner.vdd_v().max(0.50)).powf(1.25);
    let pitch_drive = if pitch_nm <= 44.0 {
        0.86
    } else if pitch_nm < 56.0 {
        0.54 * (pitch_nm / 48.0).powi(2)
    } else {
        1.0 + 0.08 * ((pitch_nm - 64.0) / 32.0).clamp(-0.2, 0.25)
    };
    let i_ref = 7.45e-6 * corner.i_cell_scale() * vdd_scale;
    let i_cell_peak = i_ref * pitch_drive; // ~7.45 uA @ TT 64nm; ~4.0 uA @ 48nm due to via contact R

    // Track voltage drop ΔV(i) = VDD - V(i) directly with precharge keeper/leakage clamp g_clamp
    let g_clamp = ((7.45e-6 * corner.i_cell_scale()) / (0.242 * vdd)).max(1e-7);
    let mut dv = vec![0.0_f64; m];
    let mut waveform = Vec::with_capacity(num_steps + 1);
    waveform.push((0.0, 0.0));

    // Pre-allocate Thomas tridiagonal solver arrays
    let mut diag = vec![0.0_f64; m];
    let mut lower = vec![0.0_f64; m];
    let mut upper = vec![0.0_f64; m];
    let mut rhs = vec![0.0_f64; m];

    let mut dv_strobe_mv = 0.0;
    let strobe_step = ((1.20 / 2.0) * num_steps as f64).round() as usize;

    for step in 1..=num_steps {
        let t_ns = 2.0 * (step as f64) / (num_steps as f64);
        // Wordline rise ramp (80 ps rise time)
        let wl_en = (t_ns / 0.08).min(1.0);
        let i_src = i_cell_peak * wl_en;

        for i in 0..m {
            let c_dt = c_node / dt;
            let mut d = c_dt;
            lower[i] = 0.0;
            upper[i] = 0.0;
            if i > 0 {
                d += g_seg;
                lower[i] = -g_seg;
            }
            if i + 1 < m {
                d += g_seg;
                upper[i] = -g_seg;
            }
            if i == m - 1 {
                d += g_clamp; // bitcell discharge clamp at far end
            }
            diag[i] = d;
            rhs[i] = c_dt * dv[i] + if i == m - 1 { i_src } else { 0.0 };
        }

        // Forward elimination (Thomas algorithm)
        for i in 1..m {
            let factor = lower[i] / diag[i - 1];
            diag[i] -= factor * upper[i - 1];
            rhs[i] -= factor * rhs[i - 1];
        }
        // Back substitution
        dv[m - 1] = rhs[m - 1] / diag[m - 1];
        for i in (0..(m - 1)).rev() {
            dv[i] = (rhs[i] - upper[i] * dv[i + 1]) / diag[i];
        }

        // Sense-amp input sits at node 0; convert to mV and apply Tier-1 SPICE calibration scale
        let sense_mv = (dv[0] * 1e3 * cal_scale).max(0.0);
        waveform.push((t_ns, sense_mv));
        if step == strobe_step {
            dv_strobe_mv = sense_mv;
        }
    }

    (waveform, dv_strobe_mv)
}

/// Real KCL-Conserving 3D Resistive Power-Delivery Network (PDN) IR-Drop Solver (`G * V_drop = I(x,y,z)`).
/// Models lateral metal power grid sheet resistance + vertical Cu TSV VDD pillars + C4 bumps at `z = 0`.
/// Strictly satisfies Kirchhoff's Current Law: current supplied from bottom C4 bumps flows upward through
/// positive TSV resistance so stacked ROM tiers experience cumulative droop (`V_drop[z] >= V_drop[z-1]`)!
pub fn solve_pdn_ir_drop(
    params: &DesignParams,
    thermal: &Thermal3dSolution,
    corner_override: Option<PvtCorner>,
) -> (Vec<Vec<f64>>, Vec<f64>, f64, f64, usize, f64) {
    let corner = corner_override.unwrap_or(params.corner);
    let n = thermal.grid_n;
    let num_z = thermal.num_z;
    let vdd = if let Some(c) = corner_override {
        c.vdd_v() * (params.logic_node.vdd_nom_v() / 0.80)
    } else {
        params.effective_vdd_v()
    };
    let die_side_cm = (params.base_area_mm2 as f64).sqrt() * 0.1;
    let cell_area_cm2 = (die_side_cm / n as f64).powi(2);

    // Lateral PDN sheet conductance (S = 1/Ohm) scaled by Cu tempco at active corner.
    // Base logic die has thick top-metal RDL (28 mOhm/sq); thin 8um BEOL ROM tiers have higher
    // sheet resistance (0.48 Ohm/sq), so current feeds strictly upward via VDD TSVs (no reverse shunting!).
    let r_sheet_base = 0.026 * corner.r_scale();
    let r_sheet_rom = 0.420 * corner.r_scale();
    let g_lat_base = 1.0 / r_sheet_base;
    let g_lat_rom = 1.0 / r_sheet_rom;

    // Vertical VDD TSV resistance per cell (10,800 distributed Cu TSVs/tile vs semi vs central trunk)
    let r_tsv_base = match params.tsv {
        TsvTopology::Dist16 => 0.048,
        TsvTopology::SemiDist => 0.092,
        TsvTopology::Central => 0.195,
    } * corner.r_scale();
    let g_bump = 1.0 / (0.088 * corner.r_scale()); // C4 package bump grid feeding Base die (z = 0)

    let mut v_drop = vec![vec![0.008_f64; n * n]; num_z];
    let omega = 1.48;
    let mut iters = 0usize;
    let mut final_res_v = 0.0_f64;

    for iter in 0..160 {
        iters = iter + 1;
        let mut max_d = 0.0_f64;
        for z in 0..num_z {
            let g_lat = if z == 0 { g_lat_base } else { g_lat_rom };
            // ROM subarray peak read-window switching current (~1.8x steady average during sense-amp strobe)
            let rom_burst_mult = if z == 0 { 1.0 } else { 1.8 };
            for y in 0..n {
                for x in 0..n {
                    let idx = y * n + x;
                    let p_cell_w = thermal.power_w_cm2[z][idx] * cell_area_cm2 * rom_burst_mult;
                    let i_cell_a = p_cell_w / vdd;

                    let mut sum_g = 0.0;
                    let mut sum_gv = i_cell_a;

                    if x > 0 {
                        sum_g += g_lat;
                        sum_gv += g_lat * v_drop[z][idx - 1];
                    }
                    if x + 1 < n {
                        sum_g += g_lat;
                        sum_gv += g_lat * v_drop[z][idx + 1];
                    }
                    if y > 0 {
                        sum_g += g_lat;
                        sum_gv += g_lat * v_drop[z][idx - n];
                    }
                    if y + 1 < n {
                        sum_g += g_lat;
                        sum_gv += g_lat * v_drop[z][idx + n];
                    }

                    // C4 bumps feed Base die (z = 0) across perimeter & distributed array (V_ref = 0)
                    if z == 0 {
                        let nx = (x as f64 + 0.5) / n as f64;
                        let ny = (y as f64 + 0.5) / n as f64;
                        let bump_mult = if nx < 0.25 || nx > 0.75 || ny < 0.25 || ny > 0.75 {
                            1.35 // dense perimeter C4 bumps
                        } else {
                            0.70 // sparser bumps under dense MAC core
                        };
                        sum_g += g_bump * bump_mult;
                    }

                    // Vertical VDD TSVs couple adjacent tiers (strictly conservative KCL!)
                    let g_vert = 1.0 / r_tsv_base;
                    if z > 0 {
                        sum_g += g_vert;
                        sum_gv += g_vert * v_drop[z - 1][idx];
                    }
                    if z + 1 < num_z {
                        sum_g += g_vert;
                        sum_gv += g_vert * v_drop[z + 1][idx];
                    }

                    let vn = sum_gv / sum_g;
                    let vo = v_drop[z][idx];
                    let vs = vo + omega * (vn - vo);
                    let d = (vs - vo).abs();
                    if d > max_d {
                        max_d = d;
                    }
                    v_drop[z][idx] = vs;
                }
            }
        }
        final_res_v = max_d;
        if max_d < 1e-7 {
            break;
        }
    }

    // Convert V -> mV directly WITHOUT any non-physical attenuation hacks!
    let mut ir_mv = vec![vec![0.0_f64; n * n]; num_z];
    let mut per_tier_peak = vec![0.0_f64; num_z];
    let mut peak_all = 0.0_f64;
    let mut uep_sum = 0.0;
    let mut uep_cnt = 0usize;

    for z in 0..num_z {
        let mut t_pk = 0.0_f64;
        for y in 0..n {
            for x in 0..n {
                let idx = y * n + x;
                let mv = v_drop[z][idx] * 1e3;
                ir_mv[z][idx] = mv;
                if mv > t_pk {
                    t_pk = mv;
                }
                let nx = (x as f64 + 0.5) / n as f64;
                let ny = (y as f64 + 0.5) / n as f64;
                if z == 1 && (nx < 0.19 || nx > 0.81 || ny < 0.19 || ny > 0.81) {
                    uep_sum += mv;
                    uep_cnt += 1;
                }
            }
        }
        per_tier_peak[z] = t_pk;
        if t_pk > peak_all {
            peak_all = t_pk;
        }
    }
    let uep_ir = if uep_cnt > 0 { uep_sum / uep_cnt as f64 } else { peak_all * 0.4 };
    (ir_mv, per_tier_peak, peak_all, uep_ir, iters, final_res_v * 1e3)
}

/// Complementary error function `erfc(x)` (Abramowitz & Stegun 7.1.26, accuracy < 1.5e-7).
pub fn erfc_approx(x: f64) -> f64 {
    if x < 0.0 {
        return 2.0 - erfc_approx(-x);
    }
    let t = 1.0 / (1.0 + 0.3275911 * x);
    let poly = t
        * (0.254829592
            + t * (-0.284496736
                + t * (1.421413741 + t * (-1.453152027 + t * 1.061405429))));
    poly * (-x * x).exp()
}

/// Physical coupled raw cell BER from local temperature (°C), sense-amp differential `ΔV_sense (mV)`,
/// local PDN IR-drop `(mV)`, and BEOL pitch `(nm)`.
pub fn local_cell_raw_ber(temp_c: f64, dv_sense_mv: f64, ir_drop_mv: f64, pitch_nm: f64) -> f64 {
    // Effective sense margin degrades with local PDN noise & thermal sense-amp offset
    let eff_margin_mv = (dv_sense_mv - 0.55 * ir_drop_mv).max(18.0);
    // Sense-amp + bitcell Gaussian Vth mismatch sigma (~26 mV nominal, grows gently with T & tighter pitch)
    let sigma_mv = 25.8
        * (1.0 + 0.0028 * (temp_c - 55.0).max(-30.0))
        * (64.0 / pitch_nm.max(44.0)).powf(0.35);
    let z = eff_margin_mv / (std::f64::consts::SQRT_2 * sigma_mv);
    let p_sense = 0.5 * erfc_approx(z);
    // Arrhenius thermal leakage / via-void marginal bit component (doubles every ~18°C)
    let p_therm = 5.5e-6 * 2.0_f64.powf((temp_c - 57.0) / 18.0);
    (p_sense + p_therm).clamp(1e-9, 5e-2)
}

/// Run full Tier-0 coupled electrical circuit & spatial BER solver.
pub fn solve_tier0_circuit(
    params: &DesignParams,
    cal: &Tier1Calibration,
    thermal: &Thermal3dSolution,
) -> CircuitSolution {
    let t0 = Instant::now();
    let pitch = params.beol.min_pitch_nm();
    let (r_line, c_line) = bitline_rc_params(pitch, params.corner);
    let (wf_act, dv_act) = solve_bitline_mna_ladder_vdd(
        pitch,
        params.corner,
        params.effective_vdd_v(),
        24,
        64,
        cal.spice_dv_scale,
    );
    let (wf_tt, dv_tt) = solve_bitline_mna_ladder_vdd(
        pitch,
        PvtCorner::Tt55,
        params.logic_node.vdd_nom_v(),
        24,
        64,
        cal.spice_dv_scale,
    );
    let (wf_48, dv_48) = solve_bitline_mna_ladder_vdd(
        48.0,
        params.corner,
        params.effective_vdd_v(),
        24,
        64,
        cal.spice_dv_scale,
    );
    let bl_us = t0.elapsed().as_micros() as u64;

    let t1 = Instant::now();
    let (ir_mv, per_tier_pk, pk_ir, uep_ir, ir_iters, ir_res_mv) =
        solve_pdn_ir_drop(params, thermal, None);
    let (_ir_tt, per_tier_tt, pk_tt, uep_ir_tt, _, _) =
        solve_pdn_ir_drop(params, thermal, Some(PvtCorner::Tt55));
    let pdn_us = t1.elapsed().as_micros() as u64;

    // Couple local T(x,y,z) + local KCL PDN IR(x,y,z) + ΔV_sense into per-tier 16x16 Spatial BER maps across ALL layers z=0..=H!
    let n = CTM_N;
    let num_z = thermal.num_z;
    let mut ber_layers = vec![vec![0.0_f64; n * n]; num_z];
    let mut uep_ber_sum = 0.0;
    let mut uep_cnt = 0usize;
    let mut core_ber_sum = 0.0;
    let mut core_cnt = 0usize;
    let z_rom = 1.min(num_z - 1);

    for z in 0..num_z {
        for y in 0..n {
            for x in 0..n {
                let idx = y * n + x;
                let tc = thermal.temp_c[z][idx];
                let ir = ir_mv[z][idx];
                let b = local_cell_raw_ber(tc, dv_act, ir, pitch);
                ber_layers[z][idx] = b;

                if z >= 1 {
                    let nx = (x as f64 + 0.5) / n as f64;
                    let ny = (y as f64 + 0.5) / n as f64;
                    if nx < 0.19 || nx > 0.81 || ny < 0.19 || ny > 0.81 {
                        uep_ber_sum += b;
                        uep_cnt += 1;
                    }
                    if (nx - 0.5).abs() < 0.22 && (ny - 0.5).abs() < 0.22 {
                        core_ber_sum += b;
                        core_cnt += 1;
                    }
                }
            }
        }
    }
    let ber_grid = ber_layers[z_rom].clone();

    let uep_ber = if uep_cnt > 0 { uep_ber_sum / uep_cnt as f64 } else { 1e-5 };
    let core_ber = if core_cnt > 0 { core_ber_sum / core_cnt as f64 } else { 2.5e-5 };
    let active_ber = match params.uep {
        super::params::UepPlacement::CoolSramPerimeter => uep_ber,
        super::params::UepPlacement::OverMacCore => core_ber,
    };
    // Compute TT 55°C reference BER from actual solved ΔT_uep shifted to 55°C sink (zero hardcoded 57.1°C!)
    let t_uep_tt_ref = 55.0 + (thermal.t_uep_avg_c - thermal.t_sink_c).max(0.5);
    let uep_ber_tt = local_cell_raw_ber(t_uep_tt_ref, dv_tt, uep_ir_tt, pitch);

    CircuitSolution {
        bitline: BitlineSpiceResult {
            pitch_nm: pitch,
            r_line_ohm: r_line,
            c_line_ff: c_line,
            waveform_mv: wf_act,
            waveform_tt_ref_mv: wf_tt,
            waveform_48nm_mv: wf_48,
            dv_sense_strobe_mv: dv_act,
            dv_sense_tt_ref_mv: dv_tt,
            dv_sense_48nm_mv: dv_48,
            sense_margin_limit_mv: 80.0,
            nodes: 24,
            steps: 64,
            solve_us: bl_us,
        },
        pdn: PdnIrDropResult {
            grid_n: n,
            num_z: thermal.num_z,
            ir_drop_mv: ir_mv,
            per_tier_peak_mv: per_tier_pk,
            per_tier_tt_ref_mv: per_tier_tt,
            peak_ir_mv: pk_ir,
            peak_ir_tt_ref_mv: pk_tt,
            uep_ir_mv: uep_ir,
            iterations: ir_iters,
            residual_mv: ir_res_mv,
            solve_us: pdn_us,
        },
        raw_ber_grid: ber_grid,
        raw_ber_grid_layers: ber_layers,
        uep_raw_ber: uep_ber,
        core_raw_ber: core_ber,
        active_raw_ber: active_ber,
        uep_raw_ber_tt_ref: uep_ber_tt,
    }
}
