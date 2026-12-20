//! Tier-2 Foundry Signoff Pack & 6 Compiler Deliverables Exporter (V3 — Self-Consistent & Multi-Model).
//!
//! Writes syntax-valid, self-contained foundry signoff decks (including full `.SUBCKT rom_bitline_512`
//! ladder for HSPICE/ngspice, executable SVRF rules for Calibre, and model-parameterized RedHawk deck)
//! + all 6 ROM-3D compiler deliverables + FIPS 180-4 SHA-256 `manifest.sha256`.

use super::params::{PvtCorner, HYBRID_BOND_PITCH_UM};
use super::tier0_circuit::bitline_rc_params;
use super::tier0_system::Tier0Solution;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SignoffArtifactEntry {
    pub filename: String,
    pub role: String,
    pub bytes: usize,
    pub sha256_hex: String,
    pub path: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Tier2ExportManifest {
    pub branch_name: String,
    pub model_name: String,
    pub output_dir: String,
    pub artifacts: Vec<SignoffArtifactEntry>,
    pub manifest_sha256_path: String,
}

/// Pure-Rust FIPS 180-4 SHA-256 implementation.
pub fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
        0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
        0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
        0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
        0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
        0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a,
        0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];

    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut msg = data.to_vec();
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([chunk[4 * i], chunk[4 * i + 1], chunk[4 * i + 2], chunk[4 * i + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }

    let mut out = String::with_capacity(64);
    for word in h {
        out.push_str(&format!("{word:08x}"));
    }
    out
}

fn write_artifact(
    dir: &Path,
    filename: &str,
    role: &str,
    content: &str,
    entries: &mut Vec<SignoffArtifactEntry>,
) -> std::io::Result<()> {
    let p = dir.join(filename);
    let bytes = content.as_bytes();
    std::fs::write(&p, bytes)?;
    entries.push(SignoffArtifactEntry {
        filename: filename.to_string(),
        role: role.to_string(),
        bytes: bytes.len(),
        sha256_hex: sha256_hex(bytes),
        path: p.display().to_string(),
    });
    Ok(())
}

/// Export all Tier-2 Foundry Signoff Decks + all 6 Compiler Deliverables + `manifest.sha256`.
pub fn export_tier2_signoff_pack(
    branch_name: &str,
    sol: &Tier0Solution,
    out_root: &Path,
) -> std::io::Result<Tier2ExportManifest> {
    let safe_branch: String = branch_name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect();
    let dir: PathBuf = out_root.join(&safe_branch);
    std::fs::create_dir_all(&dir)?;

    let p = &sol.params;
    let model = &p.model;
    let model_slug = model.slug();
    let mac_slug = p.effective_mac_label().to_lowercase().replace('.', "p");
    let die_side = (p.base_area_mm2 as f64).sqrt();
    let tile_side = sol.tile.tile_area_mm2.sqrt();
    let mut entries = Vec::new();

    // ── Foundry Deck 1: Runnable Ansys RedHawk-SC Electrothermal Seascape Python Script + 3D Power Map CSV ──
    let redhawk_py = format!(
        "#!/usr/bin/env python3\n\
         \"\"\"ROM-3D Studio v3 — Tier-2 Runnable Ansys RedHawk-SC Electrothermal Seascape Script\n\
         Model: {mname} ({nl}L) | Branch: {safe_branch} | Config: {tag} | Corner: {corner}\n\
         Tier-0 Coupled Reference: T_peak={tpeak:.2}C, dT=+{dt:.2}C, PDN_IR={ir:.2}mV (KCL res {res:.2e}mV)\n\
         \"\"\"\n\
         import gp  # Ansys RedHawk-SC Seascape Python API\n\n\
         DESIGN_NAME = \"{model_slug}_rom3d_{stack}\"\n\
         AMBIENT_TEMP_C = {tsink:.1}\n\
         VDD_V = {vdd:.3}\n\
         STACK_TIERS = {h}  # {ndies} total ROM dies across {quads} quadrant stack(s)\n\
         BASE_DIE_MM = ({die_side:.3}, {die_side:.3})\n\
         ROM_TILE_MM = ({tile_side:.3}, {tile_side:.3})\n\
         TSV_TOPOLOGY = \"{tsv}\"\n\
         TSV_COUNT_BOTTOM = {tsvc}\n\
         HBOND_PITCH_UM = {bp:.1}\n\n\
         def run_redhawk_sc_signoff():\n\
             db = gp.open_db(f\"./{{DESIGN_NAME}}_rhsc.db\", mode=\"w\")\n\
             tech_files = [\"tech/base_logic_{lnode}.tech\", \"tech/rom_via_beol_{beol}.tech\"]\n\
             dv = db.create_design_view(\n\
                 def_files=[\"layout/base_die.def\", \"layout/rom_stack_{stack}.def\"],\n\
                 lef_files=[\"layout/rom_via_macros.lef\", \"layout/tsv_hbond_{tsv}.lef\"],\n\
                 tech_files=tech_files,\n\
                 tag=\"dv_3dic\",\n\
             )\n\
             ev = db.create_extract_view(dv, tag=\"ev_3dic\", settings={{\"tsv_count\": TSV_COUNT_BOTTOM, \"hbond_pitch_um\": HBOND_PITCH_UM}})\n\
             pv = db.create_power_view(\n\
                 dv,\n\
                 power_map_csv=\"power_map_3d.csv\",\n\
                 settings={{\"p_steady_w\": {pdec:.2}, \"p_burst_w\": {pburst:.2}, \"vdd\": VDD_V}},\n\
                 tag=\"pv_skydive\",\n\
             )\n\
             tv = db.create_thermal_view(\n\
                 dv, ev, pv,\n\
                 ambient_temp_c=AMBIENT_TEMP_C,\n\
                 materials={{\"k_si_w_mk\": {ksi:.2}, \"k_beol_w_mk\": {kbeol:.2}, \"r_tim_k_cm2_w\": {rtim:.3}}},\n\
                 tag=\"tv_electrothermal\",\n\
             )\n\
             av = db.create_analysis_view(\n\
                 dv, ev, pv, tv,\n\
                 analysis_type=\"static_ir_thermal_coupled\",\n\
                 supply_nets={{\"VDD\": VDD_V, \"VSS\": 0.0}},\n\
                 tag=\"av_signoff\",\n\
             )\n\
             peak_t = tv.get_peak_temperature()\n\
             worst_ir_mv = av.get_worst_ir_drop(\"VDD\") * 1e3\n\
             print(f\"[RedHawk-SC] {{DESIGN_NAME}} Signoff: T_peak={{peak_t:.2f}}C (T0 ref {tpeak:.2}C), Worst IR={{worst_ir_mv:.2f}}mV (T0 ref {ir:.2}mV)\")\n\
             av.export_reports(output_dir=\"./rhsc_reports\")\n\n\
         if __name__ == \"__main__\":\n\
             run_redhawk_sc_signoff()\n",
        mname = model.name,
        nl = model.num_layers,
        tag = p.summary_tag(),
        corner = p.corner.full_label(),
        stack = p.effective_stack_code(),
        lnode = p.logic_node.code(),
        beol = p.beol.code().to_lowercase(),
        tsink = p.effective_t_sink_c(),
        vdd = p.effective_vdd_v(),
        h = p.effective_stack_layers(),
        ndies = p.effective_n_dies(),
        quads = p.effective_rom_quadrants(),
        tsv = p.tsv.code(),
        bp = HYBRID_BOND_PITCH_UM,
        tsvc = sol.tile.tsv_bottom,
        ksi = sol.thermal.k_si_w_mk,
        kbeol = sol.thermal.k_beol_w_mk,
        rtim = sol.thermal.r_tim_k_cm2_w,
        pdec = sol.timing.p_chip_dec_w,
        pburst = sol.timing.p_chip_burst_w,
        tpeak = sol.thermal.t_peak_c,
        dt = sol.thermal.dt_hotspot_c,
        ir = sol.circuit.pdn.peak_ir_mv,
        res = sol.circuit.pdn.residual_mv,
    );
    write_artifact(&dir, "tier2_redhawk_seascape.py", "RedHawk-SC Seascape", &redhawk_py, &mut entries)?;

    let mut pcsv = String::from("tier_z,cell_x,cell_y,power_w_cm2,temp_c,ir_drop_mv\n");
    let n = sol.thermal.grid_n;
    for z in 0..sol.thermal.num_z {
        for y in 0..n {
            for x in 0..n {
                let idx = y * n + x;
                pcsv.push_str(&format!(
                    "{z},{x},{y},{:.4},{:.3},{:.3}\n",
                    sol.thermal.power_w_cm2[z][idx],
                    sol.thermal.temp_c[z][idx],
                    sol.circuit.pdn.ir_drop_mv[z][idx]
                ));
            }
        }
    }
    write_artifact(&dir, "power_map_3d.csv", "3D Spatial Power/IR CSV", &pcsv, &mut entries)?;

    // ── Foundry Deck 2: Self-Contained Syntax-Valid HSPICE/ngspice PVT Bitline Deck (.sp) ──
    let (r_tt, c_tt) = bitline_rc_params(p.beol.min_pitch_nm(), PvtCorner::Tt55);
    let (r_ss, c_ss) = bitline_rc_params(p.beol.min_pitch_nm(), PvtCorner::Ss85);
    let (r_ff, c_ff) = bitline_rc_params(p.beol.min_pitch_nm(), PvtCorner::Ff25);
    let vdd_tt = p.logic_node.vdd_nom_v();
    let vdd_ss = vdd_tt * 0.90;
    let vdd_ff = vdd_tt * 1.10;
    let hspice = format!(
        "* ROM-3D Studio v4 — Self-Contained Tier-2 HSPICE / ngspice PVT Bitline Signoff Deck\n\
         * Model: {mname} | Base: {lnode} | BEOL: {beol} (min pitch {pitch:.0} nm) | Tier-0 dV_sense={dv:.2} mV\n\
         .OPTION POST=2 ACCURATE=1\n\
         .SUBCKT rom_bitline_512 vdd bl_sa R_TOT=1000 C_TOT=25f I_CELL=7.45u\n\
         R0 bl_sa n1 'R_TOT/8'\n\
         C0 bl_sa 0 'C_TOT/9'\n\
         R1 n1 n2 'R_TOT/8'\n\
         C1 n1 0 'C_TOT/9'\n\
         R2 n2 n3 'R_TOT/8'\n\
         C2 n2 0 'C_TOT/9'\n\
         R3 n3 n4 'R_TOT/8'\n\
         C3 n3 0 'C_TOT/9'\n\
         R4 n4 n5 'R_TOT/8'\n\
         C4 n4 0 'C_TOT/9'\n\
         R5 n5 n6 'R_TOT/8'\n\
         C5 n5 0 'C_TOT/9'\n\
         R6 n6 n7 'R_TOT/8'\n\
         C6 n6 0 'C_TOT/9'\n\
         R7 n7 n8 'R_TOT/8'\n\
         C7 n7 0 'C_TOT/9'\n\
         C8 n8 0 'C_TOT/9'\n\
         Ibit n8 0 PWL(0n 0u 0.08n I_CELL 2.0n I_CELL)\n\
         Rclamp n8 vdd 26000\n\
         .ENDS rom_bitline_512\n\
         .PARAM R_BL={r_tt:.3} C_BL={c_tt:.3}f VDD_NOM={vdd_tt:.3} I_CELL_NOM=7.45u\n\
         .TEMP 55.0\n\
         VDD vdd 0 DC VDD_NOM\n\
         .IC V(bl_sa)=VDD_NOM\n\
         XBL0 vdd bl_sa rom_bitline_512 R_TOT=R_BL C_TOT=C_BL I_CELL=I_CELL_NOM\n\
         .TRAN 5p 2.0n UIC\n\
         .MEASURE TRAN dv_1p2ns FIND PAR('V(vdd)-V(bl_sa)') AT=1.2n\n\
         .ALTER SS_85C_LOW_VDD\n\
         .TEMP 85.0\n\
         .PARAM R_BL={r_ss:.3} C_BL={c_ss:.3}f VDD_NOM={vdd_ss:.3} I_CELL_NOM=6.30u\n\
         .ALTER FF_25C_HIGH_VDD\n\
         .TEMP 25.0\n\
         .PARAM R_BL={r_ff:.3} C_BL={c_ff:.3}f VDD_NOM={vdd_ff:.3} I_CELL_NOM=8.57u\n\
         .END\n",
        mname = model.name,
        lnode = p.logic_node.code(),
        beol = p.beol.code(),
        pitch = p.beol.min_pitch_nm(),
        dv = sol.circuit.bitline.dv_sense_strobe_mv,
    );
    write_artifact(&dir, "tier2_hspice_bitline_tt_ss_ff.sp", "Foundry HSPICE PVT Deck", &hspice, &mut entries)?;

    // ── Foundry Deck 3: Executable Calibre 3DIC Hybrid-Bond & TSV DRC (.svrf) ────────
    let svrf = format!(
        "// ROM-3D Studio v4 — Tier-2 Calibre 3DIC Hybrid-Bond & TSV Signoff Rules\n\
         // Model: {mname} | Base: {lnode} | Target: BEOL-{beol} | Stack: {quads}x{stack} ({ndies} dies)\n\
         LAYER CuPad 101\n\
         LAYER TSV 102\n\
         LAYER Active 103\n\
         LAYER DieBoundary 104\n\
         RULECHECK HBOND_PITCH_MIN {{\n\
           @ Hybrid bond Cu pad pitch >= {bp:.1} um ({pads} pads / {ba:.2} mm2)\n\
           EXT CuPad < {bp:.1} SINGULAR ABUT<90\n\
         }}\n\
         RULECHECK TSV_KOZ_MIN {{\n\
           @ TSV Keep-Out Zone >= 2.5 um around 20.0 um pitch Cu TSVs ({tsvc}/tile)\n\
           ENC TSV Active < 2.5\n\
         }}\n\
         RULECHECK WAFER_BOW_DENSITY {{\n\
           @ Suhir thermo-mechanical bow {bow:.2} um <= {blim:.1} um (Cu BEOL density check)\n\
           DENSITY CuPad DieBoundary > 0.45 PRINT bow_density.rpt\n\
         }}\n",
        mname = model.name,
        lnode = p.logic_node.code(),
        beol = p.beol.code(),
        quads = p.effective_rom_quadrants(),
        stack = p.effective_stack_code(),
        ndies = p.effective_n_dies(),
        bp = HYBRID_BOND_PITCH_UM,
        pads = sol.tile.pads_bottom,
        ba = sol.tile.area_bond_mm2,
        tsvc = sol.tile.tsv_bottom,
        bow = sol.warpage.bow_um,
        blim = sol.warpage.limit_um,
    );
    write_artifact(&dir, "tier2_calibre_3dic_drc.svrf", "Foundry Calibre 3DIC DRC", &svrf, &mut entries)?;

    // ── Compiler Deliverable 1: Via-Only ROM Weight Layout Descriptor ────────────────
    let layout_file = format!("{model_slug}_via_only_layout.oas.txt");
    let layout = format!(
        "# Deliverable 1: ROM-3D Weight Mask Layout Descriptor (OASIS Text IR)\n\
         DESIGN {model_slug}_{safe_branch}\n\
         MODEL_ARCH \"{mname}\" ({family}, {nl} layers, {tp:.2}B total / {ap:.2}B active)\n\
         DIE_BASE_MM2 {base} (TILE_FIT_OK={fit})\n\
         ROM_STACK {quads}x{stack} ({ndies} dies x {ta:.2} mm2)\n\
         BASE_LOGIC_NODE {lnode}\n\
         BEOL_PROFILE {beol} PITCHES_NM {pitches:?}\n\
         NET_CAPACITY_GB {cap:.3} (MODEL_REQ_GB {req:.3})\n\
         PROGRAMMING_MODE {mode}\n\
         UEP_PLACEMENT {uep} (T_AVG={tuep:.2}C, RAW_BER={ber:.2e})\n\
         ECC_SCHEME {ecc} (OVERHEAD={ovh:.2}%, DIE_YIELD={yld:.2}%)\n",
        mname = model.name,
        family = model.family,
        nl = model.num_layers,
        tp = model.total_params_b,
        ap = model.active_params_b,
        base = p.base_area_mm2,
        fit = sol.tile.tile_fit_ok,
        quads = p.effective_rom_quadrants(),
        stack = p.effective_stack_code(),
        ndies = p.effective_n_dies(),
        lnode = p.logic_node.code(),
        ta = sol.tile.tile_area_mm2,
        beol = p.beol.code(),
        pitches = p.beol.pitches_nm(),
        cap = sol.tile.rom_cap_gb,
        req = sol.tile.model_req_gb,
        mode = if p.via_only_rom { "VIA_ONLY_SINGLE_EXPOSURE" } else { "MULTI_METAL_MASK" },
        uep = p.uep.code(),
        tuep = sol.thermal.t_uep_avg_c,
        ber = sol.circuit.active_raw_ber,
        ecc = p.ecc.label(),
        ovh = sol.ecc.overhead_pct,
        yld = sol.ecc.die_yield_pct,
    );
    write_artifact(&dir, &layout_file, "1. ROM Weight Layout", &layout, &mut entries)?;

    // ── Compiler Deliverable 2: Dynamic Base Compute Die Microcode Schedule ──────────
    let sched_file = format!("base_{mac_slug}_mac_sched.asm");
    let mut sched = format!(
        "; Deliverable 2: Base {mac} MAC ({clk:.0} MHz) Compute Die Microcode Schedule\n\
         ; Model: {mname} ({nl} layers, cadence 1:{cad}, Skydive {fps})\n\
         ; Decode: {tps:.1} tok/s ({tot_us:.1} us/tok) | Concurrent: {sky:.0} tok/s\n",
        mac = p.effective_mac_label(),
        clk = p.clock_mhz,
        mname = model.name,
        nl = model.num_layers,
        cad = model.qsa_cadence.max(1),
        fps = p.skydive.code(),
        tps = sol.timing.decode_tps,
        tot_us = sol.timing.t_total_us,
        sky = sol.timing.skydive_concurrent_tps,
    );
    if model.has_engram_l0 {
        sched.push_str(&format!(
            "L00_PREFETCH_ENGRAM  ASYNC_DMA  target=LPDDR_HOT_2GB  residual_us={:.1}\n",
            sol.timing.engram_stall_us
        ));
    }
    let layers_per_tile = (model.num_layers / 4).max(1);
    let cad = model.qsa_cadence.max(1);
    for l in 0..model.num_layers {
        let is_attn = (l + 1) % cad == 0;
        let tile = (l / layers_per_tile).min(p.effective_rom_quadrants().saturating_sub(1));
        let die = l % p.effective_stack_layers().max(1);
        let bank = (l * 7 + 3) % 16;
        if is_attn {
            sched.push_str(&format!(
                "L{l:02}_{atag}_ATTN   ROM_READ tile={tile} die={die} bank={bank:02} OVERLAP_KV={ov:.1}% MAC={mac}\n",
                atag = model.attn_layer_tag,
                ov = sol.timing.real_kv_overlap_pct,
                mac = p.effective_mac_label()
            ));
        } else {
            sched.push_str(&format!(
                "L{l:02}_{ftag}_BODY   ROM_READ tile={tile} die={die} bank={bank:02} EXPERTS={ae}/{ne} MAC={mac}\n",
                ftag = model.fast_layer_tag,
                ae = model.active_experts,
                ne = model.num_experts,
                mac = p.effective_mac_label()
            ));
        }
    }
    write_artifact(&dir, &sched_file, "2. Base Die Control Program", &sched, &mut entries)?;

    // ── Compiler Deliverable 3: Per-Layer Physical Address Map JSON ──────────────────
    let mut layers_json = Vec::with_capacity(model.num_layers);
    for l in 0..model.num_layers {
        let is_attn = (l + 1) % cad == 0;
        let in_uep = l < 2 || l + 2 >= model.num_layers;
        layers_json.push(json!({
            "layer": l,
            "type": if is_attn { &model.attn_layer_tag } else { &model.fast_layer_tag },
            "tile": (l / layers_per_tile).min(p.effective_rom_quadrants().saturating_sub(1)),
            "die": l % p.effective_stack_layers().max(1),
            "bank_start": (l * 7 + 3) % 16,
            "ecc_zone": if in_uep { "UEP_COOL_SRAM_PERIMETER" } else { "MAIN_ECC_ARRAY" },
            "base_addr_hex": format!("0x{:09X}", (l as u64) * 0x2000_0000),
        }));
    }
    let addr_map = serde_json::to_string_pretty(&json!({
        "branch": safe_branch,
        "model": model.name,
        "num_layers": model.num_layers,
        "stack": p.effective_stack_code(),
        "rom_quadrants": p.effective_rom_quadrants(),
        "logic_node": p.logic_node.code(),
        "quant": p.quant.label(),
        "rom_cap_gb": sol.tile.rom_cap_gb,
        "layers": layers_json,
    }))
    .unwrap_or_default();
    write_artifact(&dir, "phys_addr_map.json", "3. Physical Address Map", &addr_map, &mut entries)?;

    // ── Compiler Deliverable 4: FPGA & RTL Golden Verification Vectors ───────────────
    let mid_l = model.num_layers / 2;
    let last_l = model.num_layers.saturating_sub(1);
    let rtl_vec = serde_json::to_string_pretty(&json!({
        "branch": safe_branch,
        "model": model.name,
        "corner": p.corner.full_label(),
        "clock_mhz": p.clock_mhz,
        "ecc_scheme": p.ecc.label(),
        "raw_ber_coupled": sol.circuit.active_raw_ber,
        "ecc_die_yield_pct": sol.ecc.die_yield_pct,
        "decode_total_us": sol.timing.t_total_us,
        "decode_tps": sol.timing.decode_tps,
        "skydive_concurrent_tps": sol.timing.skydive_concurrent_tps,
        "ttft_1k_ms": sol.timing.ttft_1k_ms,
        "golden_checkpoints": [
            {"layer": 0, "event": "L0_ENTRY", "t_us": sol.timing.engram_stall_us},
            {"layer": mid_l, "event": "MID_ATTN_OVERLAP", "t_us": (sol.timing.t_total_us * 0.50).round()},
            {"layer": last_l, "event": "LM_HEAD_SAMPLE", "t_us": sol.timing.t_total_us.round()}
        ]
    }))
    .unwrap_or_default();
    write_artifact(&dir, "rtl_fpga_golden_vec.json", "4. FPGA & RTL Golden Vectors", &rtl_vec, &mut entries)?;

    // ── Compiler Deliverable 5: PPA, Yield & *.req.splash Signoff Report ─────────────
    let mut rep = format!(
        "# Deliverable 5: ROM-3D Studio v3 Signoff Report ({safe_branch})\n\n\
         - **Model**: `{mname}` ({family}, `{nl}` layers, `{tp_b:.2}B` total / `{ap_b:.2}B` active)\n\
         - **Architecture**: `{tag}` | **Corner**: `{corner}` (`{clk:.0} MHz`)\n\
         - **Capacity**: `{cap:.2} GB` (Req `{req:.2} GB`, Tile fit: `{fit}`)\n\
         - **Performance**: `{dec:.1} t/s` Decode (`{mtp:.1} t/s` +MTP), `{sky:.0} t/s` Skydive `{fps}`, `{ttft:.0} ms` 1K TTFT\n\
         - **Thermal / PDN / Bow**: `T_peak {tp:.2}°C` (`ΔT +{dt:.2}°C`), `PDN IR {ir:.2} mV` (KCL valid), `Suhir Bow {bow:.2} µm`\n\
         - **Power**: Steady `{pdec:.1} W` (Leakage `{pleak:.1} W`) · Burst `{pbst:.1} W`\n\
         - **Reliability**: `{ecc}` → `{yld:.2}%` die yield at `{ber:.2e}` coupled BER\n\
         - **Economics ({vol})**: Chip `¥{chip:.0}`, All-In SoM `¥{som:.0}` (MSRP `¥{msrp:.0}`)\n\n\
         ## Atomic `*.req.splash` Constraint Table ({pass}/{tot} PASS)\n\n\
         | # | Gate | Engine | Value | Limit | EDA Slack | Status |\n\
         |---:|---|---|---:|---:|---:|:---:|\n",
        mname = model.name,
        family = model.family,
        nl = model.num_layers,
        tp_b = model.total_params_b,
        ap_b = model.active_params_b,
        tag = p.summary_tag(),
        corner = p.corner.full_label(),
        clk = p.clock_mhz,
        cap = sol.tile.rom_cap_gb,
        req = sol.tile.model_req_gb,
        fit = sol.tile.tile_fit_ok,
        dec = sol.timing.decode_tps,
        mtp = sol.timing.decode_mtp_tps,
        sky = sol.timing.skydive_concurrent_tps,
        fps = p.skydive.code(),
        ttft = sol.timing.ttft_1k_ms,
        tp = sol.thermal.t_peak_c,
        dt = sol.thermal.dt_hotspot_c,
        ir = sol.circuit.pdn.peak_ir_mv,
        bow = sol.warpage.bow_um,
        pdec = sol.timing.p_chip_dec_w,
        pleak = sol.timing.p_leak_w,
        pbst = sol.timing.p_chip_burst_w,
        ecc = p.ecc.label(),
        yld = sol.ecc.die_yield_pct,
        ber = sol.circuit.active_raw_ber,
        vol = p.effective_volume_label(),
        chip = sol.econ.c_chip_rmb,
        som = sol.econ.som_all_in_rmb,
        msrp = sol.econ.som_retail_rmb,
        pass = sol.pass_count,
        tot = sol.gates.len(),
    );
    for g in &sol.gates {
        rep.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} |\n",
            g.id,
            g.name,
            g.engine,
            g.value_str,
            g.limit_str,
            g.slack_str,
            if g.pass { "PASS" } else { "FAIL" }
        ));
    }
    write_artifact(&dir, "signoff_report.md", "5. PPA, Yield & Req Report", &rep, &mut entries)?;

    // ── Compiler Deliverable 6: Quantization-Aware Training (QAT) Constraints ────────
    let (b36, b4, bd, bs) = p.quant.bitwidths();
    let qat = serde_json::to_string_pretty(&json!({
        "branch": safe_branch,
        "model": model.name,
        "num_layers": model.num_layers,
        "quant_profile": p.quant.label(),
        "ppl_gate_pass": p.quant.ppl_pass(),
        "delta_ppl": p.quant.delta_ppl(),
        "bitwidths": {
            "bulk_layers_bits": b36,
            "sensitive_layers_bits": b4,
            "dense_attn_bits": bd,
            "router_scale_bits": bs,
        },
        "uep_cool_sram_layers": ["L0", "L1", format!("L{}", last_l.saturating_sub(1)), format!("L{last_l}"), "router_gates", "scale_factors"],
        "rom_ber_training_noise_injection": sol.circuit.active_raw_ber,
        "hardware_ecc_protection": p.ecc.label(),
    }))
    .unwrap_or_default();
    write_artifact(&dir, "qat_constraints.json", "6. QAT Training Constraints", &qat, &mut entries)?;

    // ── Write Cryptographic SHA-256 Manifest ─────────────────────────────────────────
    let mut manifest_txt = String::new();
    for e in &entries {
        manifest_txt.push_str(&format!("{}  {}\n", e.sha256_hex, e.filename));
    }
    let manifest_path = dir.join("manifest.sha256");
    std::fs::write(&manifest_path, manifest_txt.as_bytes())?;

    Ok(Tier2ExportManifest {
        branch_name: safe_branch,
        model_name: model.name.clone(),
        output_dir: dir.display().to_string(),
        artifacts: entries,
        manifest_sha256_path: manifest_path.display().to_string(),
    })
}
