//! Real Coupled Tier-0 / Tier-1 / Tier-2 Multi-Physics & Multi-Model Engine for ROM-3D Studio v3.

pub mod model_spec;
pub mod params;
pub mod scope_sim;
pub mod tier0_circuit;
pub mod tier0_system;
pub mod tier0_thermal;
pub mod tier1_bch_rtl;
pub mod tier1_calculix;
pub mod tier1_verify;
pub mod tier2_signoff;

pub use model_spec::*;
pub use params::*;
pub use scope_sim::*;
pub use tier0_circuit::*;
pub use tier0_system::*;
pub use tier0_thermal::*;
pub use tier1_bch_rtl::*;
pub use tier1_calculix::*;
pub use tier1_verify::*;
pub use tier2_signoff::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tier0_matches_model_v2_ground_truth() {
        let cal = Tier1Calibration::default();

        let cand = DesignParams::candidate_v2_4h();
        let sol = solve_tier0_full(&cand, &cal);

        assert!((sol.tile.rom_cap_gb - 22.49).abs() < 0.15, "4H B2 cap = {}", sol.tile.rom_cap_gb);
        assert!((sol.tile.model_req_gb - 20.77).abs() < 0.05, "Q2 req = {}", sol.tile.model_req_gb);
        assert!((sol.tile.bond_pitch_um - 10.0).abs() < 1e-6);
        assert!(sol.timing.decode_tps > 710.0 && sol.timing.decode_tps < 745.0, "decode_tps = {}", sol.timing.decode_tps);
        assert!(sol.timing.skydive_concurrent_tps >= 530.0, "5fps tps = {}", sol.timing.skydive_concurrent_tps);
        assert!((sol.timing.ttft_1k_ms - 375.0).abs() < 5.0, "ttft = {}", sol.timing.ttft_1k_ms);
        assert!(sol.ecc.die_yield_pct >= 99.9, "BCH-512 yield = {}", sol.ecc.die_yield_pct);
        assert!(sol.ecc.secded_yield_pct < 1.0, "SECDED must crash at coupled BER: {}", sol.ecc.secded_yield_pct);
        assert!(sol.thermal.t_uep_avg_c < sol.thermal.t_core_avg_c, "UEP perimeter must be cooler than MAC core");
        assert!(sol.warpage.bow_um < 6.0 && sol.warpage.bow_um > 3.5, "4H Suhir bow = {}", sol.warpage.bow_um);
        assert!((sol.econ.som_all_in_rmb - 5859.0).abs() < 50.0, "10K SoM BOM = {}", sol.econ.som_all_in_rmb);
        assert_eq!(sol.pass_count, 8, "cand-01 must pass all 8 atomic gates: {:?}", sol.gates);

        // KCL Check: C4-bottom-fed 3D PDN droop MUST be non-decreasing upward (upper ROM tiers >= Base)
        for z in 1..sol.circuit.pdn.per_tier_peak_mv.len() {
            assert!(
                sol.circuit.pdn.per_tier_peak_mv[z] >= sol.circuit.pdn.per_tier_peak_mv[z - 1] - 0.01,
                "KCL violation: tier {z} ({:.2} mV) < tier {} ({:.2} mV)",
                sol.circuit.pdn.per_tier_peak_mv[z],
                z - 1,
                sol.circuit.pdn.per_tier_peak_mv[z - 1]
            );
        }

        // Baseline V1-6H fails >= 6 gates
        let base = DesignParams::baseline_v1_6h();
        let bsol = solve_tier0_full(&base, &cal);
        assert!(bsol.tile.rom_cap_gb < bsol.tile.model_req_gb, "V1 6H B2 overflows W8A16");
        assert_eq!(bsol.timing.skydive_concurrent_tps, 0.0, "4K MAC collapses to 0 t/s at 5fps");
        assert!(bsol.warpage.bow_um > 10.0, "6H Suhir bow must exceed 10 um: {}", bsol.warpage.bow_um);
        assert!((bsol.econ.som_all_in_rmb - 7968.0).abs() < 60.0, "V1 10K SoM BOM = {}", bsol.econ.som_all_in_rmb);
        assert!(bsol.pass_count <= 2, "V1 baseline should fail >= 6 gates, got {}/8", bsol.pass_count);
    }

    #[test]
    fn test_true_pvt_corner_and_multimodel_coupling() {
        let cal = Tier1Calibration::default();
        let mut p_tt = DesignParams::candidate_v2_4h();
        p_tt.corner = PvtCorner::Tt55;
        let sol_tt = solve_tier0_full(&p_tt, &cal);

        let mut p_ss = p_tt.clone();
        p_ss.corner = PvtCorner::Ss85;
        let sol_ss = solve_tier0_full(&p_ss, &cal);

        // SS 85C 0.72V MUST visibly degrade bitline sense margin, raise PDN IR drop, raise static leakage + hotspot ΔT, and derate TTFT!
        assert!(sol_ss.circuit.bitline.dv_sense_strobe_mv < sol_tt.circuit.bitline.dv_sense_strobe_mv - 15.0);
        assert!(sol_ss.circuit.bitline.dv_sense_strobe_mv > 100.0);
        assert!(sol_ss.circuit.bitline.dv_sense_48nm_mv < 80.0);
        assert!(sol_ss.circuit.pdn.peak_ir_mv > sol_tt.circuit.pdn.peak_ir_mv + 2.0);
        assert!(sol_ss.timing.p_leak_w > sol_tt.timing.p_leak_w * 1.5, "SS 85C leakage must surge");
        assert!(sol_ss.thermal.dt_hotspot_c > sol_tt.thermal.dt_hotspot_c + 0.25, "SS 85C hotspot ΔT must increase via leakage: {} vs {}", sol_ss.thermal.dt_hotspot_c, sol_tt.thermal.dt_hotspot_c);
        assert!(sol_ss.timing.ttft_1k_ms > sol_tt.timing.ttft_1k_ms + 20.0, "SS 85C Fmax derating must raise TTFT");
        assert!(sol_ss.circuit.uep_raw_ber > sol_tt.circuit.uep_raw_ber * 1.5);
        assert!(sol_ss.thermal.k_si_w_mk < sol_tt.thermal.k_si_w_mk - 10.0, "k_Si(T) must decrease at SS 85C: {} vs {}", sol_ss.thermal.k_si_w_mk, sol_tt.thermal.k_si_w_mk);
        assert_eq!(sol_ss.circuit.raw_ber_grid_layers.len(), sol_ss.thermal.num_z, "per-tier raw BER grid must cover all layers");
        assert!(sol_ss.ecc.die_yield_pct >= 99.5);

        // Multi-model test: Qwen3-8B Edge vs Llama-3.1-70B Dense vs HuggingFace config.json import!
        let mut p_8b = p_tt.clone();
        p_8b.model = ModelArchitectureSpec::qwen3_8b_edge();
        let sol_8b = solve_tier0_full(&p_8b, &cal);
        assert!(sol_8b.tile.model_req_gb < 8.0, "8B model must need < 8GB, got {}", sol_8b.tile.model_req_gb);

        let mut p_70b = p_tt.clone();
        p_70b.model = ModelArchitectureSpec::llama31_70b();
        let sol_70b = solve_tier0_full(&p_70b, &cal);
        assert!(sol_70b.tile.model_req_gb > 35.0, "70B model must need > 35GB, got {}", sol_70b.tile.model_req_gb);

        let hf_json = r#"{
            "model_type": "mistral",
            "_name_or_path": "Mistral-Small-24B-Custom",
            "num_hidden_layers": 40,
            "hidden_size": 5120,
            "intermediate_size": 14336,
            "num_attention_heads": 32,
            "num_key_value_heads": 8,
            "vocab_size": 131072
        }"#;
        let custom = ModelArchitectureSpec::from_json_str(hf_json, None).expect("HF config parse failed");
        assert_eq!(custom.num_layers, 40);
        assert!(custom.total_params_b > 10.0 && custom.total_params_b < 20.0);
    }

    #[test]
    fn test_live_pareto_sweep_strictly_monotonic() {
        let cal = Tier1Calibration::default();
        let cur = DesignParams::candidate_v2_4h();
        let sweep = run_live_pareto_sweep(&cur, &cal);
        assert!(sweep.points.len() >= 36);
        assert!(sweep.frontier_indices.len() >= 2);
        for w in sweep.frontier_indices.windows(2) {
            let a = &sweep.points[w[0]];
            let b = &sweep.points[w[1]];
            assert!(b.bom_rmb > a.bom_rmb && b.tps_5fps > a.tps_5fps);
        }
    }

    #[test]
    fn test_tier1_calibration_and_tier2_disk_export() {
        let mut p = DesignParams::candidate_v2_4h();
        p.corner = PvtCorner::Ss85;
        let tmp = std::env::temp_dir().join("rom_studio_physics_v3_test_out");
        let _ = std::fs::remove_dir_all(&tmp);

        let report = run_tier1_verification(&p, &tmp);
        assert!(report.updated_calibration.calibrated);
        assert!(report.thermal_err_c.abs() < 3.0);
        assert!(report.spice_dv_sense_mv > 100.0);
        assert_eq!(report.rtl_codewords_tested, 10_000);
        assert_eq!(report.rtl_uncorrectable_cws, 0);

        let sol = solve_tier0_full(&p, &report.updated_calibration);
        let manifest = export_tier2_signoff_pack("cand-01", &sol, &tmp).expect("Tier-2 export failed");
        assert_eq!(manifest.artifacts.len(), 10);
        assert!(std::path::Path::new(&manifest.manifest_sha256_path).exists());
        // Verify self-contained HSPICE deck has .SUBCKT rom_bitline_512 AND runnable RedHawk-SC Seascape Python script!
        let hspice_txt = std::fs::read_to_string(tmp.join("cand-01/tier2_hspice_bitline_tt_ss_ff.sp")).unwrap();
        assert!(hspice_txt.contains(".SUBCKT rom_bitline_512"));
        let rhsc_txt = std::fs::read_to_string(tmp.join("cand-01/tier2_redhawk_seascape.py")).unwrap();
        assert!(rhsc_txt.contains("create_thermal_view") && rhsc_txt.contains("create_analysis_view"));
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_mixed_signal_scope_vcd_wellen_roundtrip() {
        let cal = Tier1Calibration::default();
        let tmp = std::env::temp_dir().join("rom_studio_scope_wellen_test");
        let _ = std::fs::remove_dir_all(&tmp);

        let p_tt = DesignParams::candidate_v2_4h();
        let sol_tt = solve_tier0_full(&p_tt, &cal);
        let sess_tt = run_mixed_signal_scope_sim(&sol_tt, "cand-01", &tmp).expect("Scope VCD sim failed");
        assert!(std::path::Path::new(&sess_tt.vcd_path).exists(), "VCD file must exist on disk");
        assert_eq!(sess_tt.channels.len(), 11, "expected 4 ctrl + 4 rtl buses + 3 analog scope traces");
        assert!(sess_tt.t_end_ns > 40.0);
        assert!(sess_tt.peak_ir_mv > 10.0);
        // Verify edge jumping and value decoding at cursor
        let clk_ch = &sess_tt.channels[0];
        assert!(clk_ch.find_next_edge(0.0).is_some(), "clk must have transitions");
        let bl_ch = sess_tt.channels.iter().find(|c| c.id.contains("bl_dv_sense")).unwrap();
        assert!(bl_ch.analog_at_ns(sess_tt.t_end_ns * 0.5).unwrap() > 0.0);

        // Verify SS 85C corner degrades peak IR & bitline sense margin inside Scope VCD too
        let mut p_ss = p_tt.clone();
        p_ss.corner = PvtCorner::Ss85;
        let sol_ss = solve_tier0_full(&p_ss, &cal);
        let sess_ss = run_mixed_signal_scope_sim(&sol_ss, "cand-ss85", &tmp).expect("Scope SS85 sim failed");
        assert!(sess_ss.peak_ir_mv > sess_tt.peak_ir_mv + 2.0, "SS85 Scope IR must exceed TT55");

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_v4_heterogeneous_nodes_memory_ratios_cost_and_qwen38_27b() {
        let cal = Tier1Calibration::default();

        // 1. Qwen3.8-27B HuggingFace nested text_config + full_attention_interval: 4
        let qwen38_path = std::path::Path::new("projects/models/qwen3_8_27b_hf_config.json");
        let qwen38 = ModelArchitectureSpec::from_file(qwen38_path)
            .expect("Qwen3.8-27B HF config.json must parse");
        assert_eq!(qwen38.num_layers, 64);
        assert_eq!(qwen38.qsa_cadence, 4);
        assert!(
            qwen38.total_params_b > 24.0 && qwen38.total_params_b < 31.0,
            "Qwen3.8-27B estimated params = {:.2}B",
            qwen38.total_params_b
        );

        // 2. Heterogeneous Process Nodes: 7nm Base + 20D ROM vs 14nm + 14B2 vs 28nm + 28E
        let p_14 = DesignParams::candidate_v2_4h();
        let sol_14 = solve_tier0_full(&p_14, &cal);

        let mut p_7_20 = p_14.clone();
        p_7_20.logic_node = LogicNode::N7;
        p_7_20.beol = BeolProfile::B20D;
        let sol_7_20 = solve_tier0_full(&p_7_20, &cal);

        let mut p_28 = p_14.clone();
        p_28.logic_node = LogicNode::N28;
        p_28.beol = BeolProfile::B28E;
        let sol_28 = solve_tier0_full(&p_28, &cal);

        assert!(p_7_20.effective_mac_area_mm2() < p_14.effective_mac_area_mm2() * 0.55);
        assert!(p_28.effective_mac_area_mm2() > p_14.effective_mac_area_mm2() * 1.9);
        assert!(sol_7_20.timing.ttft_1k_ms < sol_14.timing.ttft_1k_ms, "7nm Fmax boost must reduce TTFT");
        assert!(sol_28.timing.ttft_1k_ms > sol_14.timing.ttft_1k_ms, "28nm Fmax drop must increase TTFT");
        assert!(sol_7_20.tile.rom_cap_gb < sol_14.tile.rom_cap_gb && sol_7_20.tile.rom_cap_gb > sol_28.tile.rom_cap_gb,
            "20nm BEOL density must sit strictly between 14nm and 28nm");

        // 3. Arbitrary 2H & 8H ROM Stacks (plus Scope VCD + Thermal + PDN + Warpage)
        let mut p_2h = p_14.clone();
        p_2h.stack_layers_override = Some(2);
        let sol_2h = solve_tier0_full(&p_2h, &cal);
        assert_eq!(sol_2h.tile.h_layers, 2);
        assert_eq!(sol_2h.thermal.num_z, 3);
        assert!(sol_2h.warpage.bow_um < sol_14.warpage.bow_um);

        let mut p_8h = p_14.clone();
        p_8h.model = qwen38;
        p_8h.stack_layers_override = Some(8);
        let sol_8h = solve_tier0_full(&p_8h, &cal);
        assert_eq!(sol_8h.tile.h_layers, 8);
        assert_eq!(sol_8h.tile.n_dies, 32);
        assert_eq!(sol_8h.thermal.num_z, 9);
        assert!(sol_8h.warpage.bow_um > sol_14.warpage.bow_um);
        let tmp = std::env::temp_dir().join("rom_studio_v4_8h_scope");
        let _ = std::fs::remove_dir_all(&tmp);
        let sess_8h = run_mixed_signal_scope_sim(&sol_8h, "qwen38-8h", &tmp).expect("8H scope sim failed");
        assert!(sess_8h.channels.len() == 11);
        let _ = std::fs::remove_dir_all(&tmp);

        // 4. Configurable ROM / SRAM / SDRAM / SSD Weight Placement Ratios
        let mut p_split = p_14.clone();
        p_split.memory.rom_weight_pct = 70.0;
        p_split.memory.sdram_weight_pct = 20.0;
        p_split.memory.ssd_weight_pct = 10.0;
        p_split.memory.sdram_gb = 32;
        p_split.memory.ssd_gb = 512;
        p_split.memory.sram_mb = 256;
        let sol_split = solve_tier0_full(&p_split, &cal);
        assert!(
            sol_split.tile.model_req_gb < sol_14.tile.model_req_gb * 0.72,
            "70% ROM split must reduce required ROM capacity (~70%): {:.2} vs {:.2}",
            sol_split.tile.model_req_gb,
            sol_14.tile.model_req_gb
        );
        assert!(
            sol_split.timing.decode_tps < sol_14.timing.decode_tps * 0.5,
            "10% SSD streaming must bottleneck decode speed realistically: {:.1} vs {:.1}",
            sol_split.timing.decode_tps,
            sol_14.timing.decode_tps
        );
        assert!(
            sol_split.econ.som_all_in_rmb > sol_14.econ.som_all_in_rmb + 600.0,
            "32GB SDRAM + 512GB SSD must increase SoM BOM: {} vs {}",
            sol_split.econ.som_all_in_rmb,
            sol_14.econ.som_all_in_rmb
        );

        // 5. Live Editable Foundry & Supply-Chain Cost Sheet
        let mut p_cost = p_14.clone();
        p_cost.cost.fx_rmb_per_usd = 7.30;
        p_cost.cost.logic_wafer_usd_override = Some(8_000.0);
        p_cost.cost.sdram_usd_per_gb = 12.0;
        let sol_cost = solve_tier0_full(&p_cost, &cal);
        assert!(
            sol_cost.econ.som_all_in_rmb > sol_14.econ.som_all_in_rmb + 1_000.0,
            "Live price overrides must shift SoM BOM upward: {} vs {}",
            sol_cost.econ.som_all_in_rmb,
            sol_14.econ.som_all_in_rmb
        );
        assert!(
            sol_cost.econ.dram3d_low_rmb > sol_14.econ.dram3d_low_rmb + 300.0,
            "3D-DRAM reference band must scale with live FX"
        );

        // 6. V4.1 Judge-Verified Physics Invariants:
        // (a) BeolProfile::B7A (7nm 40nm pitch segmented 256-cell subarray) has viable sense margin & highest density
        let mut p_7a = p_14.clone();
        p_7a.beol = BeolProfile::B7A;
        let sol_7a = solve_tier0_full(&p_7a, &cal);
        assert!(sol_7a.tile.rom_cap_gb > sol_14.tile.rom_cap_gb * 1.8, "7A density must far exceed 14B2");
        assert!(
            sol_7a.circuit.bitline.dv_sense_strobe_mv > 110.0,
            "7nm B7A segmented 256-cell bitline must stay viable: {:.1} mV",
            sol_7a.circuit.bitline.dv_sense_strobe_mv
        );

        // (b) Explicit vdd_override_v MUST directly couple into bitline MNA ΔV_sense!
        let mut p_vlo = p_14.clone();
        p_vlo.vdd_override_v = Some(0.68);
        let mut p_vhi = p_14.clone();
        p_vhi.vdd_override_v = Some(0.92);
        let dv_lo = solve_tier0_full(&p_vlo, &cal).circuit.bitline.dv_sense_strobe_mv;
        let dv_hi = solve_tier0_full(&p_vhi, &cal).circuit.bitline.dv_sense_strobe_mv;
        assert!(
            dv_hi > sol_14.circuit.bitline.dv_sense_strobe_mv + 15.0
                && dv_lo < sol_14.circuit.bitline.dv_sense_strobe_mv - 15.0,
            "vdd_override_v must scale bitline ΔV_sense: lo={dv_lo:.1}, nom={:.1}, hi={dv_hi:.1}",
            sol_14.circuit.bitline.dv_sense_strobe_mv
        );

        // (c) Gate threshold `constraints.min_skydive_tps` must NEVER mutate chip power, ΔT, or IR!
        let mut p_lim = p_14.clone();
        p_lim.constraints.min_skydive_tps = 200.0;
        let sol_lim = solve_tier0_full(&p_lim, &cal);
        assert!((sol_lim.timing.p_chip_burst_w - sol_14.timing.p_chip_burst_w).abs() < 1e-9);
        assert!((sol_lim.thermal.dt_hotspot_c - sol_14.thermal.dt_hotspot_c).abs() < 1e-9);
        assert!((sol_lim.circuit.pdn.peak_ir_mv - sol_14.circuit.pdn.peak_ir_mv).abs() < 1e-9);

        // (d) 12H Scope VCD `active_die` 4-bit wire must reach die indices 8..11 without 3-bit modulo wrap!
        let mut p_12h = p_14.clone();
        p_12h.stack_layers_override = Some(12);
        let sol_12h = solve_tier0_full(&p_12h, &cal);
        let tmp12 = std::env::temp_dir().join("rom_studio_v41_12h_scope");
        let _ = std::fs::remove_dir_all(&tmp12);
        let sess_12h = run_mixed_signal_scope_sim(&sol_12h, "cand-12h", &tmp12).expect("12H scope failed");
        let die_ch = sess_12h.channels.iter().find(|c| c.id.contains("active_die")).unwrap();
        let max_die = die_ch.digital.iter().filter_map(|v| v.u64_val).max().unwrap_or(0);
        assert_eq!(max_die, 11, "12H VCD active_die must reach D11 without 3-bit wrap, got {max_die}");
        let _ = std::fs::remove_dir_all(&tmp12);

        // (e) Custom 8H active design MUST appear in Pareto sweep with `is_selected == true`!
        let sweep_8h = run_custom_pareto_sweep(&p_8h, &cal, &SweepConfig::default());
        assert!(
            sweep_8h.points.iter().any(|pt| pt.is_selected && pt.params.effective_stack_layers() == 8),
            "8H active design must be present & selected in Pareto sweep"
        );
    }

    #[test]
    fn test_real_native_ngspice_and_verilator_closed_loop() {
        let eng = detect_native_eda_engines();
        assert!(
            eng.ngspice_path.is_some() && eng.verilator_path.is_some() && eng.ccx_path.is_some(),
            "Expected all 3 native engines (ngspice, verilator, ccx) installed, got: {eng:?}"
        );

        let out_root = std::env::temp_dir().join("rom_studio_v44_three_engine_test");
        let _ = std::fs::remove_dir_all(&out_root);

        // 1. Run all 3 parallel heavy native engines at TT 55C (14B2 64nm, 4H stack)
        let mut p_tt = DesignParams::candidate_v2_4h();
        p_tt.corner = PvtCorner::Tt55;
        let rep_tt = run_tier1_verification(&p_tt, &out_root);

        // Engine 1: Real CalculiX 2.24 3D C3D8 Solid Thermomechanical FEA
        assert!(rep_tt.used_external_calculix, "CalculiX 3D FEA must execute natively");
        assert!(rep_tt.fea_elements >= 700, "CalculiX must solve >=700 3D C3D8 elements, got {}", rep_tt.fea_elements);
        assert!(rep_tt.fea_t_peak_c > 56.0 && rep_tt.fea_t_peak_c < 95.0, "CalculiX T_peak out of physical range: {:.2}", rep_tt.fea_t_peak_c);
        assert!(rep_tt.fea_bow_um > 1.0 && rep_tt.fea_bow_um < 25.0, "CalculiX 3D CTE bow out of physical range: {:.2} um", rep_tt.fea_bow_um);

        // Engine 2: Real ngspice-47 200N RC + 13T Nonlinear BSIM4 StrongARM 100-Run Monte-Carlo
        assert!(rep_tt.used_external_ngspice, "ngspice must execute natively: {}", rep_tt.spice_engine_label);
        assert!(rep_tt.spice_waveform_mv.len() >= 100, "ngspice wrdata must return full transient curve");
        assert!(rep_tt.spice_waveform_48nm_mv.len() >= 100, "ngspice 48nm wrdata must return full curve");
        assert!(
            rep_tt.spice_err_mv.abs() < 3.5,
            "ngspice ({:.2} mV) vs Tier-0 MNA ({:.2} mV) err = {:+.2} mV",
            rep_tt.spice_dv_sense_mv,
            rep_tt.tier0_dv_sense_mv,
            rep_tt.spice_err_mv
        );
        assert!(rep_tt.spice_dv_sense_mv > 140.0);
        assert!(rep_tt.spice_48nm_dv_mv > 30.0 && rep_tt.spice_48nm_dv_mv < 80.0);
        assert_eq!(rep_tt.spice_mc_runs, 100, "BSIM4 StrongARM MC must run all 100 trials");
        assert!(rep_tt.spice_sa_latch_v > 0.70, "StrongARM BSIM4 Sense-Amp must latch rail-to-rail (>0.70V), got {:.3}V", rep_tt.spice_sa_latch_v);
        assert!(rep_tt.spice_mc_pass >= 90, "64nm TT BSIM4 StrongARM MC yield too low: {}/100", rep_tt.spice_mc_pass);

        // Engine 3: Real Synthesizable GF(2^10) BCH(512,472,t=4) Hardware RTL in Verilator 5.054 + VCD -> wellen
        assert!(rep_tt.used_external_verilator, "verilator must compile & execute natively: {}", rep_tt.ecc_engine_label);
        assert!(rep_tt.rtl_hw_selftest_pass, "Synthesizable GF(2^10) BCH(512,472,t=4) hardware self-test (1..4b bit-exact fix + 5b uncorr) MUST PASS!");
        assert_eq!(rep_tt.rtl_cycles_simulated, 64);
        assert_eq!(rep_tt.rtl_codewords_tested, 10_000);
        assert!(rep_tt.rtl_toggles > 200, "RTL toggle activity must be non-trivial: {}", rep_tt.rtl_toggles);
        let vcd_path = std::path::PathBuf::from(&rep_tt.rtl_vcd_path);
        assert!(vcd_path.exists());
        let vcd_head: String = std::fs::read_to_string(&vcd_path)
            .expect("read verilator vcd")
            .chars()
            .take(300)
            .collect();
        assert!(vcd_head.contains("VerilatedVcd"));

        let sol_tt = solve_tier0_full(&p_tt, &rep_tt.updated_calibration);
        let sess = load_scope_from_waveform_file(&vcd_path, Some(&sol_tt)).expect("wellen failed to parse Verilator VCD");
        assert_eq!(sess.channels.len(), 11, "Verilator mixed-signal VCD must expose exact 11 Scope channels");
        assert!(sess.engine_label.contains("Verilator"));
        let die_ch = sess.channels.iter().find(|c| c.id.contains("active_die")).expect("active_die channel");
        assert_eq!(die_ch.digital.iter().filter_map(|d| d.u64_val).max().unwrap_or(0), 3);
        let bl_ch = sess.channels.iter().find(|c| c.id.contains("bl_dv_sense_mv")).expect("bl_dv_sense_mv");
        assert!(bl_ch.analog.iter().map(|a| a.value).fold(0.0_f64, f64::max) > 120.0);
        assert!(sess.ecc_flips_corrected >= 1);

        // 2. Verify physical PVT corner monotonicity across ALL 3 engines (SS 85C 0.72V vs TT 55C 0.80V)
        let mut p_ss = p_tt.clone();
        p_ss.corner = PvtCorner::Ss85;
        let rep_ss = run_tier1_verification(&p_ss, &out_root);
        assert!(rep_ss.used_external_calculix && rep_ss.used_external_ngspice && rep_ss.used_external_verilator);
        assert!(rep_ss.rtl_hw_selftest_pass);
        assert!(rep_ss.fea_t_peak_c > rep_tt.fea_t_peak_c + 20.0, "CalculiX SS 85C T_peak ({:.1}) must jump >20C above TT ({:.1})", rep_ss.fea_t_peak_c, rep_tt.fea_t_peak_c);
        assert!(rep_ss.spice_dv_sense_mv < rep_tt.spice_dv_sense_mv - 15.0);

        println!(
            "[3-ENGINE HARDCORE PROOF] {} ({} C3D8: T={:.2}°C, Bow={:.2}µm, {}ms) | {} TT={:.2}mV (BSIM4 {}/{}MC, latch={:.2}V, 48nm={:.2}mV, SS85={:.2}mV) | {} Synth-BCH512 (1..4b ✓, {}c .vcd, {} tog, total={}ms)",
            rep_tt.ccx_version,
            rep_tt.fea_elements,
            rep_tt.fea_t_peak_c,
            rep_tt.fea_bow_um,
            rep_tt.fea_ms,
            rep_tt.spice_version,
            rep_tt.spice_dv_sense_mv,
            rep_tt.spice_mc_pass,
            rep_tt.spice_mc_runs,
            rep_tt.spice_sa_latch_v,
            rep_tt.spice_48nm_dv_mv,
            rep_ss.spice_dv_sense_mv,
            rep_tt.verilator_version,
            rep_tt.rtl_cycles_simulated,
            rep_tt.rtl_toggles,
            rep_tt.total_ms,
        );

        let _ = std::fs::remove_dir_all(&out_root);
    }
}
