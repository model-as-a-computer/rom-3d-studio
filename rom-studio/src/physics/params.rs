//! Live parametric silicon architecture definitions for ROM-3D Studio v3.
//! Supports arbitrary loaded `ModelArchitectureSpec`s, continuous numeric overrides,
//! editable `*.req.splash` constraint limits, custom Pareto sweep configurations,
//! and true PVT corner physics coupling (`Vdd`, `T_sink`, `Fmax`, subthreshold leakage).

use super::model_spec::ModelArchitectureSpec;
use serde::{Deserialize, Serialize};

pub const FX_RMB_PER_USD: f64 = 6.7060;
pub const HYBRID_BOND_PITCH_UM: f64 = 10.0; // sqrt(1.44e6 um^2 / 14,400 pads)

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum QuantProfile {
    Q1PureW4,
    Q2Qat45,
    Q3Qat50,
    Q4W8,
    Q5W8Slim,
}

impl QuantProfile {
    pub const ALL: [QuantProfile; 5] = [
        Self::Q1PureW4,
        Self::Q2Qat45,
        Self::Q3Qat50,
        Self::Q4W8,
        Self::Q5W8Slim,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Self::Q1PureW4 => "Q1",
            Self::Q2Qat45 => "Q2",
            Self::Q3Qat50 => "Q3",
            Self::Q4W8 => "Q4",
            Self::Q5W8Slim => "Q5",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Q1PureW4 => "Q1: Pure W4A16 (G128)",
            Self::Q2Qat45 => "Q2: QAT-4.5b Mixed",
            Self::Q3Qat50 => "Q3: QAT-5.0b High-Fid",
            Self::Q4W8 => "Q4: W8A16 Baseline",
            Self::Q5W8Slim => "Q5: W8A16 G64 Slim",
        }
    }

    /// (b_bulk_ffn_or_moe, b_sensitive_layers, b_dense_attn, b_ultra_sens_router)
    pub fn bitwidths(self) -> (f64, f64, f64, f64) {
        match self {
            Self::Q1PureW4 => (4.125, 4.125, 4.125, 16.0),
            Self::Q2Qat45 => (4.25, 8.50, 6.50, 16.0),
            Self::Q3Qat50 => (4.50, 16.0, 8.50, 16.0),
            Self::Q4W8 => (8.50, 16.0, 8.50, 16.0),
            Self::Q5W8Slim => (8.25, 16.0, 8.50, 16.0),
        }
    }

    pub fn ppl_pass(self) -> bool {
        !matches!(self, Self::Q1PureW4)
    }

    pub fn delta_ppl(self) -> f64 {
        match self {
            Self::Q1PureW4 => 0.42, // > 0.35 FAIL
            Self::Q2Qat45 => 0.08,
            Self::Q3Qat50 => 0.03,
            Self::Q4W8 => 0.01,
            Self::Q5W8Slim => 0.01,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StackHeight {
    H3,
    H4,
    H6,
}

impl StackHeight {
    pub const ALL: [StackHeight; 3] = [Self::H3, Self::H4, Self::H6];
    pub fn layers(self) -> usize {
        match self {
            Self::H3 => 3,
            Self::H4 => 4,
            Self::H6 => 6,
        }
    }
    pub fn code(self) -> &'static str {
        match self {
            Self::H3 => "3H",
            Self::H4 => "4H",
            Self::H6 => "6H",
        }
    }
    pub fn n_dies(self) -> usize {
        4 * self.layers()
    }
}

/// Compute Base Logic Die Foundry Process Node (`7nm / 14nm / 20nm / 28nm`) — decoupled from ROM stack BEOL!
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LogicNode {
    N7,
    #[default]
    N14,
    N20,
    N28,
}

impl LogicNode {
    pub const ALL: [Self; 4] = [Self::N7, Self::N14, Self::N20, Self::N28];

    pub fn code(self) -> &'static str {
        match self {
            Self::N7 => "7nm",
            Self::N14 => "14nm",
            Self::N20 => "20nm",
            Self::N28 => "28nm",
        }
    }

    pub fn from_code(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "7" | "7nm" | "n7" => Some(Self::N7),
            "14" | "14nm" | "n14" => Some(Self::N14),
            "20" | "20nm" | "n20" | "22" | "22nm" => Some(Self::N20),
            "28" | "28nm" | "n28" => Some(Self::N28),
            _ => None,
        }
    }

    pub fn wafer_cost_usd(self) -> f64 {
        match self {
            Self::N7 => 11_500.0,
            Self::N14 => 5_000.0,
            Self::N20 => 3_400.0,
            Self::N28 => 2_000.0,
        }
    }

    pub fn ref_yield_400mm2(self) -> f64 {
        match self {
            Self::N7 => 0.64,
            Self::N14 => 0.70,
            Self::N20 => 0.76,
            Self::N28 => 0.83,
        }
    }

    /// Relative MAC area scaling vs 14nm baseline (`16K MAC = 110 mm² @ 14nm`).
    pub fn mac_area_scale(self) -> f64 {
        match self {
            Self::N7 => 0.458,
            Self::N14 => 1.000,
            Self::N20 => 1.425,
            Self::N28 => 2.110,
        }
    }

    /// On-die SRAM macro footprint (mm² per 128 MiB).
    pub fn sram_area_128mb_mm2(self) -> f64 {
        match self {
            Self::N7 => 52.0,
            Self::N14 => 108.0,
            Self::N20 => 148.0,
            Self::N28 => 205.0,
        }
    }

    /// Dynamic MAC energy scaling vs 14nm (`2.0 pJ/MAC @ Q2`).
    pub fn e_mac_scale(self) -> f64 {
        match self {
            Self::N7 => 0.60,
            Self::N14 => 1.00,
            Self::N20 => 1.28,
            Self::N28 => 1.65,
        }
    }

    /// Relative Fmax scaling vs 14nm (`800 MHz` nominal).
    pub fn fmax_scale(self) -> f64 {
        match self {
            Self::N7 => 1.38,
            Self::N14 => 1.00,
            Self::N20 => 0.84,
            Self::N28 => 0.68,
        }
    }

    pub fn vdd_nom_v(self) -> f64 {
        match self {
            Self::N7 => 0.75,
            Self::N14 => 0.80,
            Self::N20 => 0.85,
            Self::N28 => 0.90,
        }
    }

    pub fn leak_scale(self) -> f64 {
        match self {
            Self::N7 => 1.32,
            Self::N14 => 1.00,
            Self::N20 => 0.82,
            Self::N28 => 0.65,
        }
    }

    pub fn base_nre_delta_usd(self) -> f64 {
        match self {
            Self::N7 => 2_200_000.0,
            Self::N14 => 0.0,
            Self::N20 => -250_000.0,
            Self::N28 => -450_000.0,
        }
    }
}

/// Configurable Memory Hierarchy & Weight Placement Ratios (3D-ROM / On-Die SRAM / Off-Chip SDRAM / NVMe SSD).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MemoryHierarchySpec {
    /// On-die Compute Base SRAM capacity in MiB (`32..=1024`, default `128 MiB`).
    pub sram_mb: u32,
    /// Off-chip SDRAM / LPDDR5X capacity in GB (`0..=256`, default `16 GB`).
    pub sdram_gb: u32,
    /// Off-chip SDRAM sustained effective bandwidth in GB/s (`20..=1024`, default `80 GB/s`).
    pub sdram_bw_gbs: f64,
    /// NVMe SSD / Flash capacity in GB (`0..=4096`, default `0 GB`).
    pub ssd_gb: u32,
    /// NVMe SSD sustained read bandwidth in GB/s (`1..=32`, default `7.0 GB/s`).
    pub ssd_bw_gbs: f64,
    /// Fraction of model weights stored in 3D-ROM (`0..=100%`, default `100%`).
    pub rom_weight_pct: f64,
    /// Fraction of hot/LoRA weights stored in SDRAM (`0..=100%`, default `0%`).
    pub sdram_weight_pct: f64,
    /// Fraction of cold weights/experts streamed from SSD (`0..=100%`, default `0%`).
    pub ssd_weight_pct: f64,
}

impl Default for MemoryHierarchySpec {
    fn default() -> Self {
        Self {
            sram_mb: 128,
            sdram_gb: 16,
            sdram_bw_gbs: 80.0,
            ssd_gb: 0,
            ssd_bw_gbs: 7.0,
            rom_weight_pct: 100.0,
            sdram_weight_pct: 0.0,
            ssd_weight_pct: 0.0,
        }
    }
}

impl MemoryHierarchySpec {
    /// Returns normalized `(f_rom, f_sdram, f_ssd)` summing strictly to `1.0`.
    pub fn normalized_weight_fractions(&self) -> (f64, f64, f64) {
        let r = self.rom_weight_pct.clamp(0.0, 100.0);
        let d = self.sdram_weight_pct.clamp(0.0, 100.0);
        let s = self.ssd_weight_pct.clamp(0.0, 100.0);
        let sum = r + d + s;
        if sum <= 1e-6 {
            (1.0, 0.0, 0.0)
        } else {
            (r / sum, d / sum, s / sum)
        }
    }
}

/// Live Editable Supply-Chain & Foundry Cost Sheet (eliminates hardcoded wafer/SDRAM/SSD/board prices!).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CostModelSpec {
    pub fx_rmb_per_usd: f64,
    /// Optional explicit override for Base Logic wafer price ($); None -> auto from `logic_node` PDK.
    pub logic_wafer_usd_override: Option<f64>,
    /// Optional explicit override for ROM wafer price ($); None -> auto from `beol` PDK.
    pub rom_wafer_usd_override: Option<f64>,
    /// Off-chip SDRAM (LPDDR5X) price in USD per GB (default `7.8125` -> 16GB = `$125.00`).
    pub sdram_usd_per_gb: f64,
    /// NVMe SSD price in USD per GB (default `0.075` -> 512GB = `$38.40`, 1TB = `$76.80`).
    pub ssd_usd_per_gb: f64,
    /// Package substrate + OSAT + FT per chip in USD (default `$36.0`).
    pub pkg_substrate_usd: f64,
    /// Board + PMIC + thermal module + connectors BOM in USD (default `$178.0`).
    pub board_bom_usd: f64,
    /// Optional explicit override for D2W hybrid bonding step price ($); None -> uses `bonding` tier.
    pub bond_step_usd_override: Option<f64>,
    /// Hybrid bonding yield per vertical step (default `0.9826`).
    pub bond_yield_per_step: f64,
}

impl Default for CostModelSpec {
    fn default() -> Self {
        Self {
            fx_rmb_per_usd: FX_RMB_PER_USD,
            logic_wafer_usd_override: None,
            rom_wafer_usd_override: None,
            sdram_usd_per_gb: 7.8125, // 16 GB * $7.8125 = $125.00 exact V2/V3 parity!
            ssd_usd_per_gb: 0.075,
            pkg_substrate_usd: 36.0,
            board_bom_usd: 178.0, // $38 PCB + $50 PMIC/IO + $90 thermal/mech
            bond_step_usd_override: None,
            bond_yield_per_step: 0.9826,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BeolProfile {
    B7A,       // 7A:  7nm ultra-dense ROM BEOL (4x40 + 2x64 + 1x96)
    B14Custom, // B:   14nm 4x64 + 2x112
    B14B2,     // B2:  14nm 3x64 + 2x96 + 1x144 (default SMIC 14nm)
    B14C,      // C:   14nm 2x64 + 2x96 + 2x144
    B14D,      // D:   14nm 2x72 + 2x112 + 2x160
    B20D,      // 20D: 20nm cost-optimized ROM BEOL (3x76 + 2x112)
    B28E,      // E:   28nm mature ROM BEOL (2x90 + 2x135)
}

impl BeolProfile {
    pub const ALL: [BeolProfile; 7] = [
        Self::B7A,
        Self::B14Custom,
        Self::B14B2,
        Self::B14C,
        Self::B14D,
        Self::B20D,
        Self::B28E,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Self::B7A => "7A",
            Self::B14Custom => "14B",
            Self::B14B2 => "14B2",
            Self::B14C => "14C",
            Self::B14D => "14D",
            Self::B20D => "20D",
            Self::B28E => "28E",
        }
    }

    pub fn node_nm(self) -> u32 {
        match self {
            Self::B7A => 7,
            Self::B14Custom | Self::B14B2 | Self::B14C | Self::B14D => 14,
            Self::B20D => 20,
            Self::B28E => 28,
        }
    }

    pub fn pitches_nm(self) -> &'static [f64] {
        match self {
            Self::B7A => &[40.0, 40.0, 40.0, 40.0, 64.0, 64.0, 96.0],
            Self::B14Custom => &[64.0, 64.0, 64.0, 64.0, 112.0, 112.0],
            Self::B14B2 => &[64.0, 64.0, 64.0, 96.0, 96.0, 144.0],
            Self::B14C => &[64.0, 64.0, 96.0, 96.0, 144.0, 144.0],
            Self::B14D => &[72.0, 72.0, 112.0, 112.0, 160.0, 160.0],
            Self::B20D => &[76.0, 76.0, 76.0, 112.0, 112.0],
            Self::B28E => &[90.0, 90.0, 135.0, 135.0],
        }
    }

    pub fn min_pitch_nm(self) -> f64 {
        self.pitches_nm().iter().copied().fold(f64::INFINITY, f64::min)
    }

    /// Raw array density Mbit/mm^2 anchored to 3D-METRO 28nm @ 90nm = 27.6 Mb/mm^2
    pub fn array_density_mb_mm2(self) -> f64 {
        self.pitches_nm()
            .iter()
            .map(|&p| 27.6 * (90.0 / p).powi(2))
            .sum()
    }

    /// Cu metal fill fraction in BEOL stack (influences laminate CTE & warpage)
    pub fn cu_beol_frac(self) -> f64 {
        match self {
            Self::B7A => 0.295,
            Self::B14Custom => 0.275,
            Self::B14B2 => 0.240,
            Self::B14C => 0.228,
            Self::B14D => 0.215,
            Self::B20D => 0.205,
            Self::B28E => 0.190,
        }
    }

    pub fn is_28nm(self) -> bool {
        matches!(self, Self::B28E)
    }

    pub fn wafer_cost_usd(self) -> f64 {
        match self {
            Self::B7A => 10_500.0,
            Self::B14Custom | Self::B14B2 | Self::B14C | Self::B14D => 5_000.0,
            Self::B20D => 3_200.0,
            Self::B28E => 2_000.0,
        }
    }

    pub fn tsv_wafer_add_usd(self) -> f64 {
        match self {
            Self::B7A => 1_350.0,
            Self::B14Custom | Self::B14B2 | Self::B14C | Self::B14D => 1_047.0,
            Self::B20D => 960.0,
            Self::B28E => 900.0,
        }
    }

    pub fn tsv_yield(self) -> f64 {
        match self {
            Self::B7A => 0.9720,
            Self::B14Custom | Self::B14B2 | Self::B14C | Self::B14D => 0.9768,
            Self::B20D => 0.9785,
            Self::B28E => 0.9800,
        }
    }

    pub fn ref_yield_80mm2(self) -> f64 {
        match self {
            Self::B7A => 0.80,
            Self::B14Custom | Self::B14B2 | Self::B14C | Self::B14D => 0.85,
            Self::B20D => 0.88,
            Self::B28E => 0.90,
        }
    }

    pub fn extra_mask_nre_usd(self) -> f64 {
        match self {
            Self::B7A => 1_800_000.0,
            Self::B14Custom => 350_000.0,
            _ => 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MacArray {
    Mac4K,
    Mac8K,
    Mac12K,
    Mac16K,
}

impl MacArray {
    pub const ALL: [MacArray; 4] = [Self::Mac4K, Self::Mac8K, Self::Mac12K, Self::Mac16K];
    pub fn code(self) -> &'static str {
        match self {
            Self::Mac4K => "4K",
            Self::Mac8K => "8K",
            Self::Mac12K => "12K",
            Self::Mac16K => "16K",
        }
    }
    pub fn count(self) -> f64 {
        match self {
            Self::Mac4K => 4096.0,
            Self::Mac8K => 8192.0,
            Self::Mac12K => 12288.0,
            Self::Mac16K => 16384.0,
        }
    }
    pub fn area_mm2(self) -> f64 {
        match self {
            Self::Mac4K => 32.0,
            Self::Mac8K => 58.0,
            Self::Mac12K => 84.0,
            Self::Mac16K => 110.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SkydiveFps {
    Fps1,
    Fps2,
    Fps5,
}

impl SkydiveFps {
    pub const ALL: [SkydiveFps; 3] = [Self::Fps1, Self::Fps2, Self::Fps5];
    pub fn code(self) -> &'static str {
        match self {
            Self::Fps1 => "1fps",
            Self::Fps2 => "2fps",
            Self::Fps5 => "5fps",
        }
    }
    pub fn vis_tps(self) -> f64 {
        match self {
            Self::Fps1 => 256.0,
            Self::Fps2 => 512.0,
            Self::Fps5 => 1280.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ContextLen {
    Ctx32K,
    Ctx128K,
}

impl ContextLen {
    pub fn code(self) -> &'static str {
        match self {
            Self::Ctx32K => "32K",
            Self::Ctx128K => "128K",
        }
    }
    pub fn tokens_k(self) -> usize {
        match self {
            Self::Ctx32K => 32,
            Self::Ctx128K => 128,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EccScheme {
    SecdedG32,
    Bch512T4,
    Bch512T6,
}

impl EccScheme {
    pub const ALL: [EccScheme; 3] = [Self::SecdedG32, Self::Bch512T4, Self::Bch512T6];
    pub fn code(self) -> &'static str {
        match self {
            Self::SecdedG32 => "SEC",
            Self::Bch512T4 => "BCH-4",
            Self::Bch512T6 => "BCH-6",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::SecdedG32 => "SECDED-G32 (t=1)",
            Self::Bch512T4 => "BCH-512 (t=4)",
            Self::Bch512T6 => "BCH-512 (t=6)",
        }
    }
    pub fn params(self) -> (usize, usize, usize) {
        match self {
            Self::SecdedG32 => (272, 10, 1),
            Self::Bch512T4 => (512, 40, 4),
            Self::Bch512T6 => (512, 60, 6),
        }
    }
    pub fn overhead_frac(self) -> f64 {
        let (k, p, _) = self.params();
        p as f64 / k as f64
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TsvTopology {
    Central,  // 3.0 mm wire
    SemiDist, // 1.5 mm wire
    Dist16,   // 0.6 mm wire (16 distributed islands)
}

impl TsvTopology {
    pub const ALL: [TsvTopology; 3] = [Self::Central, Self::SemiDist, Self::Dist16];
    pub fn code(self) -> &'static str {
        match self {
            Self::Central => "Cent",
            Self::SemiDist => "Semi",
            Self::Dist16 => "Dist16",
        }
    }
    pub fn wire_mm(self) -> f64 {
        match self {
            Self::Central => 3.0,
            Self::SemiDist => 1.5,
            Self::Dist16 => 0.6,
        }
    }
    pub fn cu_tsv_fill_frac(self) -> f64 {
        match self {
            Self::Central => 0.018,
            Self::SemiDist => 0.024,
            Self::Dist16 => 0.032,
        }
    }
    pub fn wire_energy_pj_bit(self, vdd_v: f64) -> f64 {
        0.5 * (self.wire_mm() * 0.20) * (vdd_v * vdd_v)
    }
    pub fn rom_energy_pj_bit(self, h: StackHeight, vdd_v: f64) -> f64 {
        self.rom_energy_pj_bit_layers(h.layers(), vdd_v)
    }

    pub fn rom_energy_pj_bit_layers(self, h_layers: usize, vdd_v: f64) -> f64 {
        let tsv_hop = match h_layers {
            3 => 0.025,
            4 => 0.035,
            6 => 0.065,
            n => 0.008 + 0.0017 * (n.max(1) as f64).powi(2),
        };
        let v_scale = (vdd_v / 0.80).powi(2);
        (0.312 + tsv_hop) * v_scale + self.wire_energy_pj_bit(vdd_v)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum UepPlacement {
    OverMacCore,
    CoolSramPerimeter,
}

impl UepPlacement {
    pub fn code(self) -> &'static str {
        match self {
            Self::OverMacCore => "Core",
            Self::CoolSramPerimeter => "UEP",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BondingTier {
    HighVol2, // $2/step, $32 attach
    MidVol6,  // $6/step, $48 attach
    LowVol10, // $10/step, $80 attach
}

impl BondingTier {
    pub const ALL: [BondingTier; 3] = [Self::HighVol2, Self::MidVol6, Self::LowVol10];
    pub fn code(self) -> &'static str {
        match self {
            Self::HighVol2 => "$2 HV",
            Self::MidVol6 => "$6 MV",
            Self::LowVol10 => "$10 LV",
        }
    }
    pub fn step_and_attach_usd(self) -> (f64, f64) {
        match self {
            Self::HighVol2 => (2.0, 32.0),
            Self::MidVol6 => (6.0, 48.0),
            Self::LowVol10 => (10.0, 80.0),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VolumeTier {
    V1K,
    V5K,
    V10K,
    V50K,
    V100K,
}

impl VolumeTier {
    pub const ALL: [VolumeTier; 5] = [Self::V1K, Self::V5K, Self::V10K, Self::V50K, Self::V100K];
    pub fn code(self) -> &'static str {
        match self {
            Self::V1K => "1K",
            Self::V5K => "5K",
            Self::V10K => "10K",
            Self::V50K => "50K",
            Self::V100K => "100K",
        }
    }
    pub fn units(self) -> f64 {
        match self {
            Self::V1K => 1_000.0,
            Self::V5K => 5_000.0,
            Self::V10K => 10_000.0,
            Self::V50K => 50_000.0,
            Self::V100K => 100_000.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PvtCorner {
    Tt55, // Typical 55°C, 0.80V
    Ss85, // Worst-case Slow-Slow 85°C, 0.72V (-10%)
    Ff25, // Fast-Fast 25°C, 0.88V (+10%)
}

impl PvtCorner {
    pub const ALL: [PvtCorner; 3] = [Self::Tt55, Self::Ss85, Self::Ff25];
    pub fn code(self) -> &'static str {
        match self {
            Self::Tt55 => "TT 55°",
            Self::Ss85 => "SS 85°",
            Self::Ff25 => "FF 25°",
        }
    }
    pub fn full_label(self) -> &'static str {
        match self {
            Self::Tt55 => "TT 55°C · 0.80V",
            Self::Ss85 => "SS 85°C · 0.72V",
            Self::Ff25 => "FF 25°C · 0.88V",
        }
    }
    pub fn t_sink_c(self) -> f64 {
        match self {
            Self::Tt55 => 55.0,
            Self::Ss85 => 85.0,
            Self::Ff25 => 25.0,
        }
    }
    pub fn vdd_v(self) -> f64 {
        match self {
            Self::Tt55 => 0.80,
            Self::Ss85 => 0.72,
            Self::Ff25 => 0.88,
        }
    }
    /// Resistance scaling factor (process + Cu tempco +0.39%/°C)
    pub fn r_scale(self) -> f64 {
        match self {
            Self::Tt55 => 1.00,
            Self::Ss85 => 1.174,
            Self::Ff25 => 0.88,
        }
    }
    /// Bitcell drive current scale factor
    pub fn i_cell_scale(self) -> f64 {
        match self {
            Self::Tt55 => 1.00,
            Self::Ss85 => 0.845,
            Self::Ff25 => 1.15,
        }
    }
    /// Sustained Fmax derating factor across PVT corners
    pub fn fmax_scale(self) -> f64 {
        match self {
            Self::Tt55 => 1.00,
            Self::Ss85 => 0.90, // -10% voltage/slow-silicon Fmax derating
            Self::Ff25 => 1.08, // +8% fast silicon headroom
        }
    }
    /// Subthreshold leakage multiplier vs TT 55°C (doubles roughly every 24°C)
    pub fn leakage_scale(self) -> f64 {
        match self {
            Self::Tt55 => 1.00,
            Self::Ss85 => 2.38, // 85°C subthreshold leakage surge (raises static power & ΔT!)
            Self::Ff25 => 0.62, // 25°C cold fast silicon (lower static leakage, higher Vdd² dyn)
        }
    }
}

/// Editable 8-gate `*.req.splash` engineering specification limits!
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ConstraintLimits {
    pub min_skydive_tps: f64,
    pub max_ttft_ms: f64,
    pub min_ecc_yield_pct: f64,
    pub max_dt_c: f64,
    pub max_ir_mv: f64,
    pub max_bow_um: f64,
    pub max_bom_rmb: f64,
}

impl Default for ConstraintLimits {
    fn default() -> Self {
        Self {
            min_skydive_tps: 500.0,
            max_ttft_ms: 500.0,
            min_ecc_yield_pct: 99.5,
            max_dt_c: 8.0,
            max_ir_mv: 35.0,
            max_bow_um: 10.0,
            max_bom_rmb: 6500.0,
        }
    }
}

/// Selectable Pareto Trade-Space axes (no longer locked to BOM vs 5fps!).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ParetoAxisMetric {
    BomRmb,
    SkydiveTps,
    DecodeTps,
    TtftMs,
    HotspotDtC,
    PdnIrMv,
    BowUm,
    PowerBurstW,
    RomCapGb,
}

impl ParetoAxisMetric {
    pub const ALL: [Self; 9] = [
        Self::BomRmb,
        Self::SkydiveTps,
        Self::DecodeTps,
        Self::TtftMs,
        Self::HotspotDtC,
        Self::PdnIrMv,
        Self::BowUm,
        Self::PowerBurstW,
        Self::RomCapGb,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::BomRmb => "All-In SoM BOM (¥)",
            Self::SkydiveTps => "Skydive 5fps (t/s)",
            Self::DecodeTps => "Decode Speed (t/s)",
            Self::TtftMs => "1K TTFT (ms)",
            Self::HotspotDtC => "Hotspot ΔT (°C)",
            Self::PdnIrMv => "PDN IR-Drop (mV)",
            Self::BowUm => "Suhir Bow (µm)",
            Self::PowerBurstW => "Burst Power (W)",
            Self::RomCapGb => "ROM Capacity (GB)",
        }
    }
    pub fn short(self) -> &'static str {
        match self {
            Self::BomRmb => "BOM ¥",
            Self::SkydiveTps => "5fps t/s",
            Self::DecodeTps => "Dec t/s",
            Self::TtftMs => "TTFT ms",
            Self::HotspotDtC => "ΔT °C",
            Self::PdnIrMv => "IR mV",
            Self::BowUm => "Bow µm",
            Self::PowerBurstW => "Pwr W",
            Self::RomCapGb => "Cap GB",
        }
    }
    /// True if larger is better (maximize), false if smaller is better (minimize).
    pub fn maximize(self) -> bool {
        matches!(self, Self::SkydiveTps | Self::DecodeTps | Self::RomCapGb)
    }
}

/// User-configurable Pareto DSE sweep configuration.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SweepConfig {
    pub stacks: Vec<StackHeight>,
    pub quants: Vec<QuantProfile>,
    pub macs: Vec<MacArray>,
    pub include_mtp_knee: bool,
    pub x_axis: ParetoAxisMetric,
    pub y_axis: ParetoAxisMetric,
}

impl Default for SweepConfig {
    fn default() -> Self {
        Self {
            stacks: vec![StackHeight::H3, StackHeight::H4, StackHeight::H6],
            quants: vec![
                QuantProfile::Q1PureW4,
                QuantProfile::Q2Qat45,
                QuantProfile::Q3Qat50,
                QuantProfile::Q4W8,
            ],
            macs: vec![MacArray::Mac4K, MacArray::Mac12K, MacArray::Mac16K],
            include_mtp_knee: true,
            x_axis: ParetoAxisMetric::BomRmb,
            y_axis: ParetoAxisMetric::SkydiveTps,
        }
    }
}

/// Complete live editable silicon + AI model architecture parameters.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DesignParams {
    #[serde(default = "ModelArchitectureSpec::qwen4_35b_a3b")]
    pub model: ModelArchitectureSpec,
    pub quant: QuantProfile,
    pub stack: StackHeight,
    /// Optional arbitrary vertical ROM stack height (`1..=12`, e.g. 1H, 2H, 8H, 12H); None uses `stack.layers()`.
    #[serde(default)]
    pub stack_layers_override: Option<u32>,
    /// Number of planar ROM quadrant stacks on Base Die (`1`, `2`, or `4`; default `4`).
    #[serde(default = "default_rom_quadrants")]
    pub rom_quadrants: u32,
    pub beol: BeolProfile,
    /// Compute Base Logic Die foundry process node (`7nm / 14nm / 20nm / 28nm`; default `14nm`).
    #[serde(default)]
    pub logic_node: LogicNode,
    /// Arbitrary base logic die area in mm² (`200..=800`, presets 400/450/500)
    pub base_area_mm2: u32,
    pub mac: MacArray,
    /// Optional custom MAC array count (`2048..=65536`); None uses `mac.count()`
    #[serde(default)]
    pub mac_count_override: Option<u32>,
    /// Base compute clock frequency in MHz (`400..=2200`, default 800 MHz)
    #[serde(default = "default_clock_mhz")]
    pub clock_mhz: f64,
    /// Configurable Memory Hierarchy (On-Die SRAM / Off-Chip SDRAM / NVMe SSD & Weight Placement Ratios)
    #[serde(default)]
    pub memory: MemoryHierarchySpec,
    /// Live Editable Foundry & Supply-Chain BOM Price Sheet
    #[serde(default)]
    pub cost: CostModelSpec,
    pub skydive: SkydiveFps,
    pub context: ContextLen,
    pub ecc: EccScheme,
    pub tsv: TsvTopology,
    pub uep: UepPlacement,
    pub volume: VolumeTier,
    /// Optional arbitrary production volume (`500..=500_000`); None uses `volume.units()`
    #[serde(default)]
    pub volume_override: Option<u32>,
    pub bonding: BondingTier,
    pub corner: PvtCorner,
    #[serde(default)]
    pub t_sink_override_c: Option<f64>,
    #[serde(default)]
    pub vdd_override_v: Option<f64>,
    pub mtp_enabled: bool,
    pub via_only_rom: bool,
    #[serde(default)]
    pub constraints: ConstraintLimits,
}

fn default_clock_mhz() -> f64 {
    800.0
}

fn default_rom_quadrants() -> u32 {
    4
}

impl DesignParams {
    /// Baseline `main: V1-6H` (original W8A16 6H + 4K MAC + SECDED + Central TSV).
    pub fn baseline_v1_6h() -> Self {
        Self {
            model: ModelArchitectureSpec::qwen4_35b_a3b(),
            quant: QuantProfile::Q4W8,
            stack: StackHeight::H6,
            stack_layers_override: None,
            rom_quadrants: 4,
            beol: BeolProfile::B14B2,
            logic_node: LogicNode::N14,
            base_area_mm2: 450,
            mac: MacArray::Mac4K,
            mac_count_override: None,
            clock_mhz: 800.0,
            memory: MemoryHierarchySpec::default(),
            cost: CostModelSpec::default(),
            skydive: SkydiveFps::Fps5,
            context: ContextLen::Ctx32K,
            ecc: EccScheme::SecdedG32,
            tsv: TsvTopology::Central,
            uep: UepPlacement::OverMacCore,
            volume: VolumeTier::V10K,
            volume_override: None,
            bonding: BondingTier::MidVol6,
            corner: PvtCorner::Tt55,
            t_sink_override_c: None,
            vdd_override_v: None,
            mtp_enabled: false,
            via_only_rom: false,
            constraints: ConstraintLimits::default(),
        }
    }

    /// Optimal Pareto knee `cand-01: 4x4H QAT-4.5b` (Gen-1 V2/V3 target).
    pub fn candidate_v2_4h() -> Self {
        Self {
            model: ModelArchitectureSpec::qwen4_35b_a3b(),
            quant: QuantProfile::Q2Qat45,
            stack: StackHeight::H4,
            stack_layers_override: None,
            rom_quadrants: 4,
            beol: BeolProfile::B14B2,
            logic_node: LogicNode::N14,
            base_area_mm2: 450,
            mac: MacArray::Mac16K,
            mac_count_override: None,
            clock_mhz: 800.0,
            memory: MemoryHierarchySpec::default(),
            cost: CostModelSpec::default(),
            skydive: SkydiveFps::Fps5,
            context: ContextLen::Ctx32K,
            ecc: EccScheme::Bch512T4,
            tsv: TsvTopology::Dist16,
            uep: UepPlacement::CoolSramPerimeter,
            volume: VolumeTier::V10K,
            volume_override: None,
            bonding: BondingTier::MidVol6,
            corner: PvtCorner::Tt55,
            t_sink_override_c: None,
            vdd_override_v: None,
            mtp_enabled: false,
            via_only_rom: true,
            constraints: ConstraintLimits::default(),
        }
    }

    pub fn effective_stack_layers(&self) -> usize {
        self.stack_layers_override
            .map(|v| v.clamp(1, 12) as usize)
            .unwrap_or_else(|| self.stack.layers())
    }

    pub fn effective_rom_quadrants(&self) -> usize {
        self.rom_quadrants.clamp(1, 4) as usize
    }

    pub fn effective_stack_code(&self) -> String {
        format!("{}H", self.effective_stack_layers())
    }

    pub fn effective_n_dies(&self) -> usize {
        self.effective_rom_quadrants() * self.effective_stack_layers()
    }

    pub fn effective_mac_count(&self) -> f64 {
        self.mac_count_override
            .map(|c| c.clamp(2048, 65536) as f64)
            .unwrap_or_else(|| self.mac.count())
    }

    pub fn effective_mac_area_mm2(&self) -> f64 {
        let base_14nm = if let Some(c) = self.mac_count_override {
            (c.clamp(2048, 65536) as f64 / 16384.0) * 110.0
        } else {
            self.mac.area_mm2()
        };
        base_14nm * self.logic_node.mac_area_scale()
    }

    pub fn effective_sram_area_mm2(&self) -> f64 {
        (self.memory.sram_mb.clamp(32, 1024) as f64 / 128.0) * self.logic_node.sram_area_128mb_mm2()
    }

    pub fn effective_mac_label(&self) -> String {
        if let Some(c) = self.mac_count_override {
            format!("{:.1}K", c as f64 / 1024.0)
        } else {
            self.mac.code().to_string()
        }
    }

    pub fn effective_sustained_macs(&self) -> f64 {
        let f_hz = self.clock_mhz.clamp(400.0, 2200.0)
            * 1e6
            * self.logic_node.fmax_scale()
            * self.corner.fmax_scale();
        self.effective_mac_count() * f_hz * 0.75
    }

    pub fn effective_volume_units(&self) -> f64 {
        self.volume_override
            .map(|v| v.clamp(100, 1_000_000) as f64)
            .unwrap_or_else(|| self.volume.units())
    }

    pub fn effective_volume_label(&self) -> String {
        if let Some(v) = self.volume_override {
            if v >= 1000 {
                format!("{:.1}K", v as f64 / 1000.0)
            } else {
                format!("{v}")
            }
        } else {
            self.volume.code().to_string()
        }
    }

    pub fn effective_t_sink_c(&self) -> f64 {
        self.t_sink_override_c
            .map(|t| t.clamp(10.0, 115.0))
            .unwrap_or_else(|| self.corner.t_sink_c())
    }

    pub fn effective_vdd_v(&self) -> f64 {
        self.vdd_override_v
            .map(|v| v.clamp(0.55, 1.15))
            .unwrap_or_else(|| self.corner.vdd_v() * (self.logic_node.vdd_nom_v() / 0.80))
    }

    pub fn effective_logic_wafer_usd(&self) -> f64 {
        self.cost
            .logic_wafer_usd_override
            .filter(|&v| v > 100.0)
            .unwrap_or_else(|| self.logic_node.wafer_cost_usd())
    }

    pub fn effective_rom_wafer_usd(&self) -> f64 {
        self.cost
            .rom_wafer_usd_override
            .filter(|&v| v > 100.0)
            .unwrap_or_else(|| self.beol.wafer_cost_usd())
    }

    pub fn mask_nre_usd(&self) -> f64 {
        let h = self.effective_stack_layers();
        let base_nre = match (h, self.via_only_rom, self.beol.node_nm()) {
            (_, _, 28) => 800_000.0,
            (3, true, 14) => 500_000.0,
            (4, true, 14) => 750_000.0,
            (4, false, 14) => 1_500_000.0,
            (6, true, 14) => 1_100_000.0,
            (6, false, 14) => 2_000_000.0,
            (3, false, 14) => 1_000_000.0,
            (n, true, node) => {
                let node_mult = match node { 7 => 2.1, 20 => 0.78, _ => 1.0 };
                (180_000.0 * n as f64) * node_mult
            }
            (n, false, node) => {
                let node_mult = match node { 7 => 2.1, 20 => 0.78, _ => 1.0 };
                (350_000.0 * n as f64) * node_mult
            }
        };
        (base_nre + self.beol.extra_mask_nre_usd() + self.logic_node.base_nre_delta_usd()).max(250_000.0)
    }

    pub fn summary_tag(&self) -> String {
        format!(
            "{} · {}×{} {} · {}({}) · {} · {}",
            self.model.name,
            self.effective_rom_quadrants(),
            self.effective_stack_code(),
            self.quant.code(),
            self.effective_mac_label(),
            self.logic_node.code(),
            self.ecc.code(),
            self.beol.code()
        )
    }
}

/// Calibration multipliers applied to Tier-0 fast physics after running Tier-1 high-fidelity solvers.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tier1Calibration {
    pub calibrated: bool,
    pub thermal_scale: f64,
    pub thermal_err_c: f64,
    pub spice_dv_scale: f64,
    pub spice_dv_err_mv: f64,
    pub rtl_checked_codewords: usize,
    pub rtl_uncorrectable_errors: usize,
    pub last_corner: PvtCorner,
    pub last_elapsed_ms: u64,
    pub external_ngspice_used: bool,
    pub external_verilator_used: bool,
}

impl Default for Tier1Calibration {
    fn default() -> Self {
        Self {
            calibrated: false,
            thermal_scale: 1.0,
            thermal_err_c: 0.0,
            spice_dv_scale: 1.0,
            spice_dv_err_mv: 0.0,
            rtl_checked_codewords: 0,
            rtl_uncorrectable_errors: 0,
            last_corner: PvtCorner::Tt55,
            last_elapsed_ms: 0,
            external_ngspice_used: false,
            external_verilator_used: false,
        }
    }
}
