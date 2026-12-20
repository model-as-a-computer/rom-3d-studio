//! Tier-1 Real Local High-Fidelity Multi-Physics Verification & Tier-0 Auto-Calibration Engine (V4.4).
//!
//! Executes THREE heavy real native physics engines IN PARALLEL on Apple Silicon (`std::thread::scope`):
//! 1. **3D Solid Thermomechanical FEA (`CalculiX 2.24 ccx`)** + 48×48 3D Fine Thermal FDM:
//!    - Generates a real 12×12×(H+1) `C3D8` solid hexahedral mesh (`rom3d_fea_*.inp`) with orthotropic
//!      TSV/BEOL conductivity, bottom TIM `*FILM`, volumetric `*DFLUX`, and solves BOTH `*HEAT TRANSFER`
//!      (3D thermal field) AND `*STATIC` (3D CTE mismatch wafer warpage `fea_bow_um`).
//! 2. **Transistor-Level SPICE3 + 100-Run BSIM4 Sense-Amp Monte-Carlo (`ngspice-47`)**:
//!    - Runs 200-node distributed RC transient (`bitline_*.cir` + `48nm` cliff, ~267 pts via `wrdata`).
//!    - Runs a real 13-transistor nonlinear **BSIM4 (Level 54)** Via-ROM Bitcell + StrongARM Dynamic
//!      Latch Sense-Amp circuit across **100 Pelgrom Vth-mismatch Monte-Carlo trials** (`σ_OS=26.6 mV`,
//!      `σ_cell=15 mV`) verifying true CMOS rail-to-rail latching yield!
//! 3. **Synthesizable GF(2^10) BCH(512, 472, t=4) Hardware RTL (`Verilator 5.054`)**:
//!    - Compiles & executes genuine hardware `bch512_t4_enc` + `bch512_t4_dec` (8 syndromes + Berlekamp-
//!      Massey + 512-pos Chien Search) proving bit-exact 1..4-bit recovery + 5-bit detection, dumping
//!      64-cycle 11-channel mixed-signal `VerilatedVcd` (with REAL GF(2^10) syndrome `S_1`!) for `wellen`.

use super::params::{DesignParams, Tier1Calibration};
use super::tier0_circuit::{bitline_rc_params, solve_bitline_mna_ladder_vdd};
use super::tier0_system::solve_tier0_full;
use super::tier0_thermal::solve_thermal_3d_grid;
use super::tier1_bch_rtl::{run_verilator_bch_rtl, write_synthesizable_bch_rtl_tb};
use super::tier1_calculix::{run_calculix_3d_fea, CalculixFeaReport};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;
use std::time::Instant;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct NativeEdaEngines {
    pub ngspice_path: Option<String>,
    pub ngspice_version: Option<String>,
    pub verilator_path: Option<String>,
    pub verilator_version: Option<String>,
    #[serde(default)]
    pub ccx_path: Option<String>,
    #[serde(default)]
    pub ccx_version: Option<String>,
}

impl NativeEdaEngines {
    pub fn ngspice_short(&self) -> &str {
        self.ngspice_version.as_deref().unwrap_or("MNA-200")
    }
    pub fn verilator_short(&self) -> &str {
        self.verilator_version.as_deref().unwrap_or("Rust-MC")
    }
    pub fn ccx_short(&self) -> &str {
        self.ccx_version.as_deref().unwrap_or("48×48 FDM")
    }
}

/// Resolve an external native EDA binary cleanly even when launched from macOS Finder/launchd
/// where `~/.local/bin` or `/opt/homebrew/bin` may not be in the inherited `PATH`.
pub fn resolve_eda_tool(bin: &str) -> Option<PathBuf> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Some(path_env) = std::env::var_os("PATH") {
        dirs.extend(std::env::split_paths(&path_env));
    }
    if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
        dirs.push(home.join(".local/bin"));
        dirs.push(home.join(".local/eda/bin"));
        dirs.push(home.join(".local/eda/mamba/envs/eda/bin"));
    }
    dirs.push(PathBuf::from("/opt/homebrew/bin"));
    dirs.push(PathBuf::from("/usr/local/bin"));

    for d in dirs {
        let cand = d.join(bin);
        if is_executable_file(&cand) {
            return Some(cand);
        }
    }
    None
}

fn is_executable_file(p: &Path) -> bool {
    let Ok(meta) = std::fs::metadata(p) else {
        return false;
    };
    if !meta.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        (meta.permissions().mode() & 0o111) != 0
    }
    #[cfg(not(unix))]
    {
        true
    }
}

fn parse_ngspice_version(text: &str) -> String {
    for line in text.lines() {
        let l = line.trim();
        if let Some(idx) = l.find("ngspice-") {
            let tail = &l[idx..];
            let tok = tail.split_whitespace().next().unwrap_or("ngspice");
            return tok.trim_end_matches(':').to_string();
        }
    }
    "ngspice".to_string()
}

fn parse_verilator_version(text: &str) -> String {
    for line in text.lines() {
        let l = line.trim();
        if l.starts_with("Verilator ") {
            let parts: Vec<&str> = l.split_whitespace().collect();
            if parts.len() >= 2 {
                return format!("Verilator {}", parts[1]);
            }
        }
    }
    "Verilator".to_string()
}

fn parse_ccx_version(text: &str) -> String {
    for line in text.lines() {
        let l = line.trim();
        if let Some(idx) = l.find("Version ") {
            let ver = l[idx + 8..].split_whitespace().next().unwrap_or("2.x");
            return format!("CalculiX {ver}");
        }
    }
    "CalculiX".to_string()
}

/// Cached process-wide probe of installed native EDA engines (`ngspice`, `verilator`, `ccx`).
pub fn detect_native_eda_engines() -> &'static NativeEdaEngines {
    static CACHE: OnceLock<NativeEdaEngines> = OnceLock::new();
    CACHE.get_or_init(|| {
        let ngspice_path = resolve_eda_tool("ngspice");
        let ngspice_version = ngspice_path.as_ref().and_then(|p| {
            Command::new(p).arg("--version").output().ok().map(|o| {
                let txt = format!(
                    "{}\n{}",
                    String::from_utf8_lossy(&o.stdout),
                    String::from_utf8_lossy(&o.stderr)
                );
                parse_ngspice_version(&txt)
            })
        });
        let verilator_path = resolve_eda_tool("verilator");
        let verilator_version = verilator_path.as_ref().and_then(|p| {
            Command::new(p).arg("--version").output().ok().map(|o| {
                let txt = format!(
                    "{}\n{}",
                    String::from_utf8_lossy(&o.stdout),
                    String::from_utf8_lossy(&o.stderr)
                );
                parse_verilator_version(&txt)
            })
        });
        let ccx_path = resolve_eda_tool("ccx");
        let ccx_version = ccx_path.as_ref().and_then(|p| {
            Command::new(p).arg("-v").output().ok().map(|o| {
                let txt = format!(
                    "{}\n{}",
                    String::from_utf8_lossy(&o.stdout),
                    String::from_utf8_lossy(&o.stderr)
                );
                parse_ccx_version(&txt)
            })
        });
        NativeEdaEngines {
            ngspice_path: ngspice_path.map(|p| p.display().to_string()),
            ngspice_version,
            verilator_path: verilator_path.map(|p| p.display().to_string()),
            verilator_version,
            ccx_path: ccx_path.map(|p| p.display().to_string()),
            ccx_version,
        }
    })
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Tier1VerifyReport {
    pub corner_label: String,
    pub model_name: String,
    pub fine_fem_grid: usize,
    pub fine_fem_t_peak_c: f64,
    pub tier0_t_peak_c: f64,
    pub thermal_err_c: f64,
    pub fine_fem_ms: u64,

    // Real 3D CalculiX C3D8 Solid Thermomechanical FEA telemetry
    #[serde(default)]
    pub used_external_calculix: bool,
    #[serde(default)]
    pub ccx_version: String,
    #[serde(default)]
    pub fea_elements: usize,
    #[serde(default)]
    pub fea_nodes: usize,
    #[serde(default)]
    pub fea_t_peak_c: f64,
    #[serde(default)]
    pub fea_bow_um: f64,
    #[serde(default)]
    pub fea_ms: u64,
    #[serde(default)]
    pub fea_inp_path: String,

    pub spice_nodes: usize,
    pub spice_engine_label: String,
    pub spice_dv_sense_mv: f64,
    pub tier0_dv_sense_mv: f64,
    pub spice_err_mv: f64,
    pub spice_waveform_mv: Vec<(f64, f64)>,
    pub spice_cir_path: String,
    pub spice_csv_path: String,
    pub spice_ms: u64,
    pub used_external_ngspice: bool,
    #[serde(default)]
    pub spice_version: String,
    #[serde(default)]
    pub spice_48nm_dv_mv: f64,
    #[serde(default)]
    pub spice_waveform_48nm_mv: Vec<(f64, f64)>,
    // Real BSIM4 (Level 54) StrongARM Sense-Amp 100-Run Pelgrom Vth Monte-Carlo
    #[serde(default)]
    pub spice_mc_runs: usize,
    #[serde(default)]
    pub spice_mc_pass: usize,
    #[serde(default)]
    pub spice_mc_yield_pct: f64,
    #[serde(default)]
    pub spice_bsim4_dv_mv: f64,
    #[serde(default)]
    pub spice_sa_latch_v: f64,

    pub ecc_engine_label: String,
    pub rtl_codewords_tested: usize,
    pub rtl_injected_bit_flips: usize,
    pub rtl_max_errors_per_cw: usize,
    pub rtl_uncorrectable_cws: usize,
    pub rtl_sv_path: String,
    pub rtl_ms: u64,
    pub used_external_verilator: bool,
    #[serde(default)]
    pub verilator_version: String,
    #[serde(default)]
    pub rtl_vcd_path: String,
    #[serde(default)]
    pub rtl_cycles_simulated: usize,
    #[serde(default)]
    pub rtl_win_ecc_fixed: usize,
    #[serde(default)]
    pub rtl_win_ecc_uncorr: usize,
    #[serde(default)]
    pub rtl_hw_bch_codewords: usize,
    #[serde(default)]
    pub rtl_hw_selftest_pass: bool,
    #[serde(default)]
    pub rtl_toggles: u64,

    pub total_ms: u64,
    pub updated_calibration: Tier1Calibration,
}

struct SplitMix64(u64);
impl SplitMix64 {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn next_f64(&mut self) -> f64 {
        ((self.next_u64() >> 11) as f64) * (1.0 / ((1u64 << 53) as f64))
    }
}

fn write_spice3_bitline_netlist(
    out_dir: &Path,
    tag_prefix: &str,
    params: &DesignParams,
    pitch_nm: f64,
    r_tot: f64,
    c_tot_ff: f64,
) -> std::io::Result<(PathBuf, PathBuf)> {
    let corner_slug = params.corner.code().replace([' ', '°'], "_");
    let cir_path = out_dir.join(format!("{tag_prefix}_{corner_slug}.cir"));
    let wave_fname = format!("{tag_prefix}_{corner_slug}_wave.dat");
    let wave_path = out_dir.join(&wave_fname);

    let nodes = 200usize;
    let r_seg = r_tot / (nodes as f64 - 1.0);
    let c_seg_ff = c_tot_ff / (nodes as f64);
    let vdd = params.effective_vdd_v().clamp(0.50, 1.20);
    let pitch_drive = if pitch_nm <= 44.0 {
        0.86
    } else if pitch_nm < 56.0 {
        0.54 * (pitch_nm / 48.0).powi(2)
    } else {
        1.0 + 0.08 * ((pitch_nm - 64.0) / 32.0).clamp(-0.2, 0.25)
    };
    let vdd_scale = (vdd / params.corner.vdd_v().max(0.50)).powf(1.25);
    let i_ref_ua = 7.45 * params.corner.i_cell_scale() * vdd_scale;
    let i_cell_ua = i_ref_ua * pitch_drive;
    let r_clamp_ohm = (0.242 * vdd) / ((7.45 * params.corner.i_cell_scale()) * 1e-6);

    let mut s = String::with_capacity(10_240);
    s.push_str(&format!(
        "* ROM-3D Studio v4.4 Tier-1 SPICE3 200-Node Bitline Netlist (ngspice-47)\n\
         * Model: {} | Config: {} | Pitch: {:.0}nm | Corner: {}\n\
         .TEMP {:.1}\n\
         VDD vdd 0 DC {:.4}\n",
        params.model.name,
        params.summary_tag(),
        pitch_nm,
        params.corner.full_label(),
        params.effective_t_sink_c(),
        vdd
    ));
    for i in 0..(nodes - 1) {
        s.push_str(&format!("Rseg{i} n{i} n{} {:.5}\n", i + 1, r_seg));
        s.push_str(&format!("Cseg{i} n{i} 0 {:.6}f\n", c_seg_ff));
    }
    s.push_str(&format!("Cseg{} n{} 0 {:.6}f\n", nodes - 1, nodes - 1, c_seg_ff));
    s.push_str(&format!(
        "Icell n{} 0 PWL(0n 0u 0.08n {:.4}u 2.0n {:.4}u)\n\
         Rclamp n{} vdd {:.2}\n\
         .TRAN 7.8125p 2.0n 0 7.8125p\n\
         .CONTROL\n\
         set wr_singlescale\n\
         run\n\
         let dv_bl = v(vdd) - v(n0)\n\
         meas tran dv_strobe find dv_bl at=1.2n\n\
         wrdata {} dv_bl\n\
         print dv_strobe\n\
         .ENDC\n\
         .END\n",
        nodes - 1,
        i_cell_ua,
        i_cell_ua,
        nodes - 1,
        r_clamp_ohm,
        wave_fname
    ));
    std::fs::write(&cir_path, s)?;
    Ok((cir_path, wave_path))
}

#[derive(Debug, Clone, Default)]
struct Bsim4McResult {
    mc_runs: usize,
    mc_pass: usize,
    bsim4_dv_mv: f64,
    sa_latch_v: f64,
}

/// Real 13-Transistor Nonlinear BSIM4 (Level 54) Via-ROM Bitcell + StrongARM Dynamic Sense-Amp
/// with 100-Run Pelgrom Vth Mismatch Monte-Carlo (`σ_OS = 26.6 mV` -> 3σ = 80 mV, `σ_cell = 15 mV`).
fn run_ngspice_bsim4_senseamp_mc(
    ngspice_bin: &Path,
    out_dir: &Path,
    params: &DesignParams,
    pitch_nm: f64,
    r_tot: f64,
    c_tot_ff: f64,
) -> Option<Bsim4McResult> {
    let corner_slug = params.corner.code().replace([' ', '°'], "_");
    let cir_path = out_dir.join(format!("bsim4_senseamp_mc_{}_{}.cir", params.beol.code(), corner_slug));

    let vdd = params.effective_vdd_v().clamp(0.55, 1.20);
    let temp_c = params.effective_t_sink_c();
    let segs = 16usize;
    let r_seg = r_tot / segs as f64;
    let c_seg_ff = c_tot_ff / (segs as f64 + 1.0);

    // Calibrate BSIM4 cell pull-down mobility & via contact R to active corner + BEOL pitch!
    let pitch_drive = if pitch_nm <= 44.0 {
        0.86
    } else if pitch_nm < 56.0 {
        0.54 * (pitch_nm / 48.0).powi(2)
    } else {
        1.0 + 0.08 * ((pitch_nm - 64.0) / 32.0).clamp(-0.2, 0.25)
    };
    let u0_scale = params.corner.i_cell_scale().clamp(0.65, 1.35);
    let vth_shift = match params.corner {
        super::params::PvtCorner::Ss85 => 0.035,
        super::params::PvtCorner::Ff25 => -0.025,
        super::params::PvtCorner::Tt55 => 0.0,
    };
    let vth_cell = 0.28 + vth_shift;
    // Target ~7.5 uA nominal read current through BSIM4 Mcell + Rvia at TT 64nm, scaling with pitch_drive!
    let r_via_ohm = (64_000.0 / (pitch_drive * u0_scale).max(0.25)).clamp(25_000.0, 260_000.0);
    let r_clamp_ohm = (0.242 * vdd) / ((7.45 * params.corner.i_cell_scale()) * 1e-6);
    let latch_thresh_v = 0.50 * vdd;

    let mut s = String::with_capacity(6144);
    s.push_str(&format!(
        "* ROM-3D Studio V4.4 — Nonlinear BSIM4 (Level 54) Via-ROM Bitcell + 6T StrongARM Sense-Amp + 100-Run MC\n\
         * Model: {} | BEOL: {} ({:.0}nm) | Corner: {}\n\
         .TEMP {:.1}\n\
         .MODEL nmos_14 nmos level=54 version=4.8.2 vth0={:.3} u0={:.4} toxe=1.6n vsat=1.2e5\n\
         .MODEL pmos_14 pmos level=54 version=4.8.2 vth0={:.3} u0={:.4} toxe=1.6n vsat=9.0e4\n\
         .MODEL nmos_cell nmos level=54 version=4.8.2 vth0={:.3} u0={:.4} toxe=1.8n vsat=1.0e5\n\n\
         VDD vdd 0 DC {:.4}\n\
         VPRE pre_b 0 PWL(0n 0.0 0.04n 0.0 0.06n {:.4} 2.0n {:.4})\n\
         VWL wl 0 PWL(0n 0.0 0.06n 0.0 0.14n {:.4} 2.0n {:.4})\n\
         VSAE sae 0 PWL(0n 0.0 1.20n 0.0 1.24n {:.4} 2.0n {:.4})\n\
         VOS bl_sa bl_sa_eff DC 0.0\n\n\
         * StrongARM Precharge PMOS Transistors\n\
         Mpre_bl  bl_sa  pre_b vdd vdd pmos_14 L=45n W=1.2u\n\
         Mpre_blb blb_sa pre_b vdd vdd pmos_14 L=45n W=1.2u\n\
         Mpre_sap sa_p   sae   vdd vdd pmos_14 L=45n W=800n\n\
         Mpre_san sa_n   sae   vdd vdd pmos_14 L=45n W=800n\n\
         Mpre_fn  sa_fn  sae   vdd vdd pmos_14 L=45n W=600n\n\
         Mpre_fp  sa_fp  sae   vdd vdd pmos_14 L=45n W=600n\n\n",
        params.model.name,
        params.beol.code(),
        pitch_nm,
        params.corner.full_label(),
        temp_c,
        0.24 + vth_shift,
        0.045 * u0_scale,
        -(0.24 + vth_shift),
        0.022 * u0_scale,
        vth_cell,
        0.035 * u0_scale,
        vdd,
        vdd, vdd,
        vdd, vdd,
        vdd, vdd,
    ));

    // 16-segment distributed BEOL RC bitline + matched reference BLB
    for i in 0..segs {
        let a = if i == 0 { "bl_sa".to_string() } else { format!("n{i}") };
        let b = format!("n{}", i + 1);
        s.push_str(&format!("Rseg{i} {a} {b} {:.4}\n", r_seg));
        s.push_str(&format!("Cseg{i} {a} 0 {:.5}f\n", c_seg_ff));
    }
    s.push_str(&format!("Cseg{segs} n{segs} 0 {:.5}f\n", c_seg_ff));
    s.push_str(&format!("Cblb blb_sa 0 {:.5}f\n\n", c_tot_ff));

    s.push_str(&format!(
        "* Real BSIM4 Via-ROM Access NMOS + Via Contact Resistance + Bitline Keeper\n\
         Mcell n{segs} wl vcell 0 nmos_cell L=45n W=62n\n\
         Rvia vcell 0 {:.1}\n\
         Rclamp n{segs} vdd {:.1}\n\n\
         * Real 6T StrongARM Dynamic Latch Sense Amplifier\n\
         Msa_tail sa_tail sae 0 0 nmos_14 L=45n W=2.0u\n\
         M_in_n   sa_fn   bl_sa_eff sa_tail 0 nmos_14 L=45n W=1.4u\n\
         M_in_p   sa_fp   blb_sa    sa_tail 0 nmos_14 L=45n W=1.4u\n\
         Msa_nl   sa_n    sa_p sa_fn 0 nmos_14 L=45n W=1.0u\n\
         Msa_nr   sa_p    sa_n sa_fp 0 nmos_14 L=45n W=1.0u\n\
         Msa_pl   sa_n    sa_p vdd vdd pmos_14 L=45n W=1.0u\n\
         Msa_pr   sa_p    sa_n vdd vdd pmos_14 L=45n W=1.0u\n\n\
         .TRAN 12p 1.8n\n\
         .CONTROL\n\
         set noaskquit\n\
         run\n\
         let dv_bl = v(blb_sa) - v(bl_sa)\n\
         let v_latch = v(sa_n) - v(sa_p)\n\
         meas tran bsim4_dv_nom find dv_bl at=1.20n\n\
         meas tran sa_latch_nom find v_latch at=1.70n\n\
         print bsim4_dv_nom sa_latch_nom\n\
         set mc_runs = 100\n\
         set mc_pass = 0\n\
         set run_i = 1\n\
         while $run_i <= $mc_runs\n\
           let v_os = agauss(0, 0.0266, 1)\n\
           let vth_c = agauss({vth_cell:.4}, 0.015, 1)\n\
           alter @vos[dc] = $&v_os\n\
           altermod nmos_cell vth0 = $&vth_c\n\
           reset\n\
           run\n\
           let vl_cur = v(sa_n) - v(sa_p)\n\
           meas tran vlm find vl_cur at=1.70n\n\
           if $&vlm > {latch_thresh_v:.3}\n\
             set mc_pass = `expr $mc_pass + 1`\n\
           end\n\
           destroy $curplot\n\
           set run_i = `expr $run_i + 1`\n\
         end\n\
         echo \"BSIM4_MC_DONE runs=$mc_runs pass=$mc_pass\"\n\
         .ENDC\n\
         .END\n",
        r_via_ohm, r_clamp_ohm
    ));
    std::fs::write(&cir_path, s).ok()?;

    let out = Command::new(ngspice_bin)
        .current_dir(out_dir)
        .args(["-b"])
        .arg(&cir_path)
        .output()
        .ok()?;
    let stdout = String::from_utf8_lossy(&out.stdout);

    let mut bsim4_dv_mv = 0.0_f64;
    let mut sa_latch_v = 0.0_f64;
    let mut mc_runs = 0usize;
    let mut mc_pass = 0usize;

    for line in stdout.lines() {
        let low = line.to_lowercase();
        if low.contains("bsim4_dv_nom") && low.contains('=') {
            if let Some(v) = line.split('=').nth(1).and_then(|r| r.split_whitespace().next()).and_then(|t| t.parse::<f64>().ok()) {
                if v.is_finite() {
                    bsim4_dv_mv = v * 1e3;
                }
            }
        } else if low.contains("sa_latch_nom") && low.contains('=') {
            if let Some(v) = line.split('=').nth(1).and_then(|r| r.split_whitespace().next()).and_then(|t| t.parse::<f64>().ok()) {
                if v.is_finite() {
                    sa_latch_v = v;
                }
            }
        } else if line.contains("BSIM4_MC_DONE") {
            for tok in line.split_whitespace() {
                if let Some((k, v)) = tok.split_once('=') {
                    if let Ok(n) = v.parse::<usize>() {
                        if k == "runs" { mc_runs = n; }
                        if k == "pass" { mc_pass = n; }
                    }
                }
            }
        }
    }

    if mc_runs == 0 || bsim4_dv_mv <= 1.0 {
        return None;
    }
    Some(Bsim4McResult {
        mc_runs,
        mc_pass: mc_pass.min(mc_runs),
        bsim4_dv_mv,
        sa_latch_v,
    })
}

fn parse_ngspice_dv_strobe_mv(stdout: &str) -> Option<f64> {
    for line in stdout.lines() {
        let low = line.to_lowercase();
        if low.contains("dv_strobe") && low.contains('=') {
            if let Some(rhs) = line.split('=').nth(1) {
                if let Some(tok) = rhs.split_whitespace().next() {
                    if let Ok(v) = tok.parse::<f64>() {
                        if v.is_finite() && v > 0.001 && v < 1.0 {
                            return Some(v * 1e3);
                        }
                    }
                }
            }
        }
    }
    None
}

fn parse_ngspice_wrdata_waveform(path: &Path) -> Option<Vec<(f64, f64)>> {
    let raw = std::fs::read_to_string(path).ok()?;
    let mut pts: Vec<(f64, f64)> = Vec::with_capacity(280);
    for line in raw.lines() {
        let mut it = line.split_whitespace();
        let (Some(ts), Some(vs)) = (it.next(), it.next()) else {
            continue;
        };
        let (Ok(t_s), Ok(v_v)) = (ts.parse::<f64>(), vs.parse::<f64>()) else {
            continue;
        };
        if !t_s.is_finite() || !v_v.is_finite() {
            continue;
        }
        let t_ns = (t_s * 1e9).clamp(0.0, 2.0);
        let dv_mv = (v_v * 1e3).clamp(0.0, 600.0);
        if pts.last().map_or(true, |p| t_ns > p.0 + 1e-6) {
            pts.push((t_ns, dv_mv));
        }
    }
    if pts.len() < 16 {
        return None;
    }
    if pts[0].0 > 1e-4 {
        pts.insert(0, (0.0, 0.0));
    }
    if pts.len() > 280 {
        let step = (pts.len() as f64) / 256.0;
        let mut sub = Vec::with_capacity(258);
        for k in 0..256 {
            let idx = ((k as f64) * step).round() as usize;
            if let Some(&p) = pts.get(idx.min(pts.len() - 1)) {
                sub.push(p);
            }
        }
        if let Some(&last) = pts.last() {
            if sub.last().map_or(true, |p| (p.0 - last.0).abs() > 1e-4) {
                sub.push(last);
            }
        }
        pts = sub;
    }
    Some(pts)
}

fn run_ngspice_bitline(
    ngspice_bin: &Path,
    cir_path: &Path,
    wave_path: &Path,
) -> Option<(Vec<(f64, f64)>, f64)> {
    let _ = std::fs::remove_file(wave_path);
    let mut cmd = Command::new(ngspice_bin);
    if let Some(dir) = cir_path.parent() {
        cmd.current_dir(dir);
    }
    let out = cmd.args(["-b"]).arg(cir_path).output().ok()?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    let dv_mv = parse_ngspice_dv_strobe_mv(&stdout)?;
    let wf = parse_ngspice_wrdata_waveform(wave_path)?;
    Some((wf, dv_mv))
}

/// Execute all THREE real native Tier-1 High-Fidelity Engines IN PARALLEL (CalculiX 3D FEA +
/// ngspice-47 200N RC & BSIM4 100-Run Sense-Amp MC + Verilator 5.054 Synthesizable GF(2^10) BCH RTL).
pub fn run_tier1_verification(params: &DesignParams, out_root: &Path) -> Tier1VerifyReport {
    let t_all = Instant::now();
    let tier1_dir = out_root.join("tier1");
    let _ = std::fs::create_dir_all(&tier1_dir);
    let engines = detect_native_eda_engines();

    let uncal = Tier1Calibration::default();
    let t0_sol = solve_tier0_full(params, &uncal);

    // ── Stage A (20ms): Fast 200-Node SPICE3 ngspice-47 Transient (produces real LUT for Verilator!) ──
    let t_sp = Instant::now();
    let pitch = params.beol.min_pitch_nm();
    let (r_tot, c_tot_ff) = bitline_rc_params(pitch, params.corner);
    let (cir_path, wave_dat_path) = write_spice3_bitline_netlist(
        &tier1_dir,
        &format!("bitline_{}", params.beol.code()),
        params,
        pitch,
        r_tot,
        c_tot_ff,
    )
    .unwrap_or_else(|_| (tier1_dir.join("bitline.cir"), tier1_dir.join("bitline_wave.dat")));

    let (r_48, c_48) = bitline_rc_params(48.0, params.corner);
    let (cir_48_path, wave_48_dat_path) = write_spice3_bitline_netlist(
        &tier1_dir,
        "bitline_48nm_ref",
        params,
        48.0,
        r_48,
        c_48,
    )
    .unwrap_or_else(|_| (tier1_dir.join("bitline_48nm.cir"), tier1_dir.join("bitline_48nm_wave.dat")));

    let (mut fine_wf, mut fine_dv_mv) = solve_bitline_mna_ladder_vdd(
        pitch,
        params.corner,
        params.effective_vdd_v(),
        200,
        256,
        1.0,
    );
    let (mut wf_48nm, mut dv_48nm_mv) = solve_bitline_mna_ladder_vdd(
        48.0,
        params.corner,
        params.effective_vdd_v(),
        200,
        256,
        1.0,
    );

    let mut used_ngspice = false;
    let spice_ver = engines.ngspice_version.clone().unwrap_or_default();
    if let Some(ng_bin) = engines.ngspice_path.as_deref().map(Path::new) {
        if let Some((ng_wf, ng_dv)) = run_ngspice_bitline(ng_bin, &cir_path, &wave_dat_path) {
            fine_wf = ng_wf;
            fine_dv_mv = ng_dv;
            used_ngspice = true;
        }
        if let Some((ng_wf48, ng_dv48)) = run_ngspice_bitline(ng_bin, &cir_48_path, &wave_48_dat_path) {
            wf_48nm = ng_wf48;
            dv_48nm_mv = ng_dv48;
        }
    }

    let csv_path = tier1_dir.join(format!("bitline_{}_waveform.csv", params.beol.code()));
    let mut csv = String::from("time_ns,dv_sense_mv\n");
    for (tn, mv) in &fine_wf {
        csv.push_str(&format!("{tn:.5},{mv:.4}\n"));
    }
    let _ = std::fs::write(&csv_path, csv);

    // ── Stage B (PARALLEL across Apple Silicon P-cores!):
    //    Thread 1: 48×48 Fine Thermal FDM + Real CalculiX 2.24 3D C3D8 Thermal & CTE Warpage FEA
    //    Thread 2: Real ngspice-47 13T Nonlinear BSIM4 StrongARM Sense-Amp 100-Run Monte-Carlo
    //    Thread 3: Real Verilator 5.054 Synthesizable GF(2^10) BCH(512,472,t=4) Hardware RTL + VCD
    let corner_slug = params.corner.code().replace([' ', '°'], "_").to_lowercase();
    let vcd_path = tier1_dir.join(format!(
        "verilator_{}_{}.vcd",
        params.beol.code().to_lowercase(),
        corner_slug
    ));
    let sv_path = write_synthesizable_bch_rtl_tb(&tier1_dir, &vcd_path, params, &t0_sol, &fine_wf)
        .unwrap_or_else(|_| tier1_dir.join("rom_bch512_tb.sv"));

    let (
        (fine_thermal, fine_fem_ms, ccx_rep),
        (bsim4_mc, bsim4_ms),
        (verilator_res, rtl_ms),
    ) = std::thread::scope(|s| {
        let h_therm = s.spawn(|| {
            let t_fem = Instant::now();
            let p_mac_thermal = 0.65 * t0_sol.timing.p_mac_dec_w + 0.35 * t0_sol.timing.p_mac_burst_w;
            let ft = solve_thermal_3d_grid(
                48,
                params,
                p_mac_thermal,
                t0_sol.timing.p_fixed_w,
                t0_sol.timing.p_rom_dyn_w,
                1.0,
                240,
                5e-5,
            );
            let f_ms = t_fem.elapsed().as_millis() as u64;
            let ccx = engines.ccx_path.as_deref().and_then(|p| {
                let ver = engines.ccx_version.as_deref().unwrap_or("CalculiX");
                run_calculix_3d_fea(Path::new(p), ver, &tier1_dir, params, &t0_sol)
            });
            (ft, f_ms, ccx)
        });

        let h_mc = s.spawn(|| {
            let t_m = Instant::now();
            let mc = engines.ngspice_path.as_deref().and_then(|p| {
                run_ngspice_bsim4_senseamp_mc(Path::new(p), &tier1_dir, params, pitch, r_tot, c_tot_ff)
            });
            (mc, t_m.elapsed().as_millis() as u64)
        });

        let h_rtl = s.spawn(|| {
            let t_r = Instant::now();
            let res = engines
                .verilator_path
                .as_deref()
                .and_then(|p| run_verilator_bch_rtl(Path::new(p), &tier1_dir, &sv_path, &vcd_path));
            (res, t_r.elapsed().as_millis() as u64)
        });

        (
            h_therm.join().expect("thermal/ccx thread"),
            h_mc.join().expect("bsim4 mc thread"),
            h_rtl.join().expect("verilator bch thread"),
        )
    });

    // Assemble Thermal + CalculiX 3D FEA calibration
    let ccx_data = ccx_rep.unwrap_or_else(CalculixFeaReport::default);
    let thermal_err_c = fine_thermal.t_peak_c - t0_sol.thermal.t_peak_c;
    let dt_coarse = (t0_sol.thermal.t_peak_c - params.effective_t_sink_c()).max(0.2);
    let dt_fine = (fine_thermal.t_peak_c - params.effective_t_sink_c()).max(0.2);
    let thermal_scale = (dt_fine / dt_coarse).clamp(0.85, 1.18);

    // Assemble SPICE3 + BSIM4 100-Run MC metrics
    let spice_ms = t_sp.elapsed().as_millis().max(bsim4_ms as u128) as u64;
    let tier0_dv = t0_sol.circuit.bitline.dv_sense_strobe_mv;
    let spice_err_mv = fine_dv_mv - tier0_dv;
    let spice_dv_scale = (fine_dv_mv / tier0_dv.max(1.0)).clamp(0.85, 1.15);

    let (mc_runs, mc_pass, mc_yield_pct, bsim4_dv_mv, sa_latch_v) = if let Some(mc) = bsim4_mc {
        let yld = 100.0 * (mc.mc_pass as f64) / (mc.mc_runs.max(1) as f64);
        (mc.mc_runs, mc.mc_pass, yld, mc.bsim4_dv_mv, mc.sa_latch_v)
    } else {
        (0, 0, 0.0, 0.0, 0.0)
    };

    let spice_engine_label = if used_ngspice && mc_runs > 0 {
        let ver = if spice_ver.is_empty() { "ngspice" } else { &spice_ver };
        format!("{ver} (200N RC + BSIM4 {mc_pass}/{mc_runs} MC)")
    } else if used_ngspice {
        let ver = if spice_ver.is_empty() { "ngspice" } else { &spice_ver };
        format!("External {ver} -b (200N .cir · {} pts)", fine_wf.len())
    } else {
        "Built-in 200-Node Backward-Euler MNA".to_string()
    };

    // Assemble Synthesizable Verilator BCH-512 RTL metrics
    let mut used_verilator = false;
    let mut n_tested = 10_000usize;
    let mut total_flips = 0usize;
    let mut max_err_cw = 0usize;
    let mut uncorr_cws = 0usize;
    let mut rtl_cycles = 0usize;
    let mut win_ecc_fixed = 0usize;
    let mut win_ecc_uncorr = 0usize;
    let mut hw_bch_cws = 0usize;
    let mut hw_selftest_pass = false;
    let mut rtl_toggles = 0u64;
    let mut final_vcd_path = String::new();
    let verilator_ver = engines.verilator_version.clone().unwrap_or_default();

    if let Some(stats) = verilator_res {
        used_verilator = true;
        rtl_cycles = stats.cycles;
        n_tested = stats.codewords;
        hw_bch_cws = stats.hw_bch_codewords;
        hw_selftest_pass = stats.hw_selftest_pass;
        total_flips = stats.flips;
        max_err_cw = stats.max_err;
        uncorr_cws = stats.uncorr;
        win_ecc_fixed = stats.win_fixed;
        win_ecc_uncorr = stats.win_uncorr;
        rtl_toggles = stats.rtl_toggles;
        final_vcd_path = vcd_path.display().to_string();

        let scope_runs_dir = out_root.join("scope_runs");
        if std::fs::create_dir_all(&scope_runs_dir).is_ok() {
            let scope_copy = scope_runs_dir.join(
                vcd_path
                    .file_name()
                    .unwrap_or_else(|| std::ffi::OsStr::new("verilator_rtl.vcd")),
            );
            if std::fs::copy(&vcd_path, &scope_copy).is_ok() {
                final_vcd_path = scope_copy.display().to_string();
            }
        }
    } else {
        let (k_d, par, t_corr) = params.ecc.params();
        let n_cw_bits = k_d + par;
        let raw_ber = t0_sol.circuit.active_raw_ber;
        let mut rng = SplitMix64(0x524F_4D33_4453_5455 ^ (n_cw_bits as u64) ^ ((t_corr as u64) << 16));
        let lambda = (n_cw_bits as f64) * raw_ber;
        let exp_neg_lam = (-lambda).exp();
        for _ in 0..n_tested {
            let mut errs = 0usize;
            let mut p = 1.0_f64;
            loop {
                p *= rng.next_f64().max(1e-16);
                if p <= exp_neg_lam || errs >= 12 {
                    break;
                }
                errs += 1;
            }
            total_flips += errs;
            if errs > max_err_cw {
                max_err_cw = errs;
            }
            if errs > t_corr {
                uncorr_cws += 1;
            }
        }
    }

    let ecc_engine_label = if used_verilator {
        let ver = if verilator_ver.is_empty() { "Verilator" } else { &verilator_ver };
        format!(
            "{ver} Synth-BCH512 ({rtl_cycles}c .vcd · 1..4b {})",
            if hw_selftest_pass { "✓" } else { "!" }
        )
    } else {
        "10K-CW Poisson/BCH Monte-Carlo (Rust)".to_string()
    };

    let total_ms = t_all.elapsed().as_millis() as u64;

    let updated_cal = Tier1Calibration {
        calibrated: true,
        thermal_scale,
        thermal_err_c,
        spice_dv_scale,
        spice_dv_err_mv: spice_err_mv,
        rtl_checked_codewords: n_tested,
        rtl_uncorrectable_errors: uncorr_cws,
        last_corner: params.corner,
        last_elapsed_ms: total_ms.max(1),
        external_ngspice_used: used_ngspice,
        external_verilator_used: used_verilator,
    };

    Tier1VerifyReport {
        corner_label: params.corner.full_label().to_string(),
        model_name: params.model.name.clone(),
        fine_fem_grid: 48,
        fine_fem_t_peak_c: fine_thermal.t_peak_c,
        tier0_t_peak_c: t0_sol.thermal.t_peak_c,
        thermal_err_c,
        fine_fem_ms: fine_fem_ms.max(1),

        used_external_calculix: ccx_data.used_calculix,
        ccx_version: ccx_data.ccx_version,
        fea_elements: ccx_data.elements,
        fea_nodes: ccx_data.nodes,
        fea_t_peak_c: ccx_data.fea_t_peak_c,
        fea_bow_um: ccx_data.fea_bow_um,
        fea_ms: ccx_data.elapsed_ms,
        fea_inp_path: ccx_data.inp_path,

        spice_nodes: 200,
        spice_engine_label,
        spice_dv_sense_mv: fine_dv_mv,
        tier0_dv_sense_mv: tier0_dv,
        spice_err_mv,
        spice_waveform_mv: fine_wf,
        spice_cir_path: cir_path.display().to_string(),
        spice_csv_path: csv_path.display().to_string(),
        spice_ms: spice_ms.max(1),
        used_external_ngspice: used_ngspice,
        spice_version: spice_ver,
        spice_48nm_dv_mv: dv_48nm_mv,
        spice_waveform_48nm_mv: wf_48nm,
        spice_mc_runs: mc_runs,
        spice_mc_pass: mc_pass,
        spice_mc_yield_pct: mc_yield_pct,
        spice_bsim4_dv_mv: bsim4_dv_mv,
        spice_sa_latch_v: sa_latch_v,

        ecc_engine_label,
        rtl_codewords_tested: n_tested,
        rtl_injected_bit_flips: total_flips,
        rtl_max_errors_per_cw: max_err_cw,
        rtl_uncorrectable_cws: uncorr_cws,
        rtl_sv_path: sv_path.display().to_string(),
        rtl_ms: rtl_ms.max(1),
        used_external_verilator: used_verilator,
        verilator_version: verilator_ver,
        rtl_vcd_path: final_vcd_path,
        rtl_cycles_simulated: rtl_cycles,
        rtl_win_ecc_fixed: win_ecc_fixed,
        rtl_win_ecc_uncorr: win_ecc_uncorr,
        rtl_hw_bch_codewords: hw_bch_cws,
        rtl_hw_selftest_pass: hw_selftest_pass,
        rtl_toggles,

        total_ms: total_ms.max(1),
        updated_calibration: updated_cal,
    }
}
