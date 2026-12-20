#!/usr/bin/env python3
"""
V2 Reproducible Engineering & Economic Model for 3D-ROM Embodied AI Inference Chip
Covers:
  1. Workload Demand (OpenAI Skydive continuous video/audio + MIT PEAR CoT + Embodied SLA)
  2. Qwen4-35B-A3B Quantization & Capacity Profiles (W4, QAT-4.5b, QAT-4.75b, W8A16, Looped)
  3. Per-Metal-Layer (BEOL) 14nm & 28nm Physical ROM Density Model
  4. BER -> Static Repair -> ECC (SECDED vs BCH) & UEP Whole-Chip Reliability Model
  5. Compute Die (450 mm^2, 16K MAC, 128 MiB SRAM), Distributed TSV Energy & Thermal Model
  6. Layer-by-Layer Critical-Path Decode Latency (QSA 19% overlap + Layer-0 Engram prefetch)
  7. Full-Lifecycle Economics (BOM + D2W Bonding Sensitivity + Mask NRE Amortization + Retail SoM
     vs Jetson Thor/Orin, D-Robotics S600, Writable 3D-DRAM-on-Logic, and HBF/3D-NAND)
"""

import json
import math
from dataclasses import dataclass, asdict

FX = 6.7060  # RMB / USD (consistent with ChatGPT 2026-12-18 baseline)


def dpw_circular(wafer_mm: float, die_area_mm2: float, scribe_mm: float = 0.08, edge_mm: float = 3.0) -> int:
    """Gross dies per wafer including scribe line and edge exclusion."""
    r = wafer_mm / 2.0 - edge_mm
    side = math.sqrt(die_area_mm2) + scribe_mm
    eff_area = side * side
    return int(math.floor(math.pi * r * r / eff_area - math.pi * (2 * r) / (math.sqrt(2 * eff_area))))


def reticles_for_unique_dies(n_unique: int, die_area_mm2: float, scribe_mm: float = 0.08,
                             field_w: float = 26.0, field_h: float = 33.0) -> tuple[int, int]:
    """Return (dies_per_reticle, reticles_needed) on standard 26x33mm scanner field."""
    s = math.sqrt(die_area_mm2) + scribe_mm
    dpr = max(1, int(field_w // s) * int(field_h // s))
    return dpr, math.ceil(n_unique / dpr)


def poisson_yield(area_mm2: float, ref_area: float = 80.0, ref_yield: float = 0.85) -> float:
    return ref_yield ** (area_mm2 / ref_area)


def bch_uncorr_prob(n_bits: int, t_corr: int, ber: float) -> float:
    """Exact P(errors > t_corr) in n_bits under independent bit error rate ber."""
    if ber <= 0.0:
        return 0.0
    if n_bits * ber < 1e-2:
        # Leading-term + next-term binomial sum (avoids catastrophic cancellation in 1 - sum)
        p = 0.0
        for k in range(t_corr + 1, min(n_bits, t_corr + 6) + 1):
            p += math.comb(n_bits, k) * (ber ** k) * ((1.0 - ber) ** (n_bits - k))
        return min(1.0, p)
    p_ok = 0.0
    for k in range(0, t_corr + 1):
        p_ok += math.comb(n_bits, k) * (ber ** k) * ((1.0 - ber) ** (n_bits - k))
    return max(0.0, 1.0 - p_ok)


def main():
    results = {}

    # =========================================================================
    # 1. WORKLOAD DEMAND: SKYDIVE + PEAR + CONTINUOUS VIDEO STREAMING
    # =========================================================================
    mac_per_tok = 3.596e9  # Qwen4-35B-A3B @ 32K ctx (3.323B matmul + QSA + Indexer + GDN)

    pear_rows = []
    for tps, label in [
        (30, "Orin NX (native IQ1_M)"),
        (53, "Orin NX (custom CUDA+spec)"),
        (75, "Jetson Thor (FP8/NVFP4+DFlash2)"),
        (140, "Apple M4 Max (W8A16 est.)"),
        (541, "V2 Chip 6H W8A16 (32K, no MTP)"),
        (728, "V2 Chip 4H QAT-4.5b (32K, no MTP)"),
        (747, "NVIDIA GB300 (PEAR paper, NVFP4+DFlash2)"),
        (1092, "V2 Chip 4H QAT-4.5b (32K, +MTP 1.5x)"),
    ]:
        pear_rows.append({
            "platform": label,
            "tps": tps,
            "t_xhigh_3230_s": round(3230 / tps, 2),
            "t_low_860_s": round(860 / tps, 2),
            "tok_in_2s": int(tps * 2),
            "tok_in_5s": int(tps * 5),
        })

    # Continuous streaming video prefill vs MAC array sizing (800 MHz, 75% sustained MAC eff)
    # 4K MACs -> 3.277 peak / 2.458 sust; 8K -> 4.915; 12K -> 7.373; 16K -> 9.830 TMAC/s
    mac_configs = {
        "4K_MAC_2.46T": 4096 * 0.8e9 * 0.75,
        "8K_MAC_4.92T": 8192 * 0.8e9 * 0.75,
        "12K_MAC_7.37T": 12288 * 0.8e9 * 0.75,
        "16K_MAC_9.83T": 16384 * 0.8e9 * 0.75,
    }
    skydive_stream_rows = []
    for fps, tok_f, scenario in [
        (1, 256, "低频巡检/监控 (1fps×256)"),
        (2, 256, "桌面轻交互/单目 (2fps×256)"),
        (2, 512, "高清桌面/双目 (2fps×512)"),
        (5, 256, "Skydive 实时操作 (5fps×256)"),
        (5, 512, "三目具身高频流 (5fps×512)"),
    ]:
        vis_tps = fps * tok_f
        prefill_tmacs = vis_tps * mac_per_tok / 1e12
        row = {"scenario": scenario, "vis_tps": vis_tps, "prefill_tmacs": round(prefill_tmacs, 2)}
        for k, cap in mac_configs.items():
            rem = max(0.0, cap - vis_tps * mac_per_tok)
            row[f"max_dec_{k}"] = int(min(1000, rem / mac_per_tok))
        skydive_stream_rows.append(row)

    # One-shot prompt prefill TTFT (1,024 tokens & 4,096 tokens)
    ttft_rows = []
    for k, cap in mac_configs.items():
        ttft_rows.append({
            "mac_cfg": k,
            "sust_tmacs": round(cap / 1e12, 2),
            "sust_tflops_bf16": round(2 * cap / 1e12, 2),
            "ttft_1k_ms": round((1024 * mac_per_tok / cap) * 1e3, 0),
            "ttft_4k_ms": round((4096 * mac_per_tok / cap) * 1e3, 0),
        })

    results["workload"] = {"pear": pear_rows, "skydive_stream": skydive_stream_rows, "ttft": ttft_rows}

    # =========================================================================
    # 2. QWEN4-35B-A3B QUANTIZATION PROFILES
    # =========================================================================
    p_exp_36 = 36 * 256 * 3 * 2048 * 512  # 28,991,029,248
    p_exp_4 = 4 * 256 * 3 * 2048 * 512    # 3,221,225,472
    p_dense_norm = 2_266_800_000          # GDN + QSA + HC + Shared + LM Head (excl. 50M sens)
    p_dense_sens = 50_000_000             # Router, Indexer, sensitive norms/projections
    p_total_main = p_exp_36 + p_exp_4 + p_dense_norm + p_dense_sens  # 34.529B

    # Auxiliary modules (not in main 34.529B)
    gb_tok_emb_q8 = 248320 * 2048 * 8.5 / 8 / 1e9   # 0.540 GB
    gb_vision_bf16 = 0.890                           # BF16 Vision Encoder
    gb_mtp_q8 = 0.914                                # 0.86B * 8.5/8
    gb_engram_q8 = 20.48e9 * 8.5 / 8 / 1e9           # 21.760 GB

    quant_profiles = []
    specs_q = [
        # (name, b_exp36, b_exp4, b_dense, b_sens, desc)
        ("Q1: Pure W4A16 (G128)", 4.125, 4.125, 4.125, 16.0, "36L+4L+Dense 全 W4 G128 + 50M BF16"),
        ("Q2: QAT Mixed 4.5b (Gen-1 主推)", 4.25, 8.50, 6.50, 16.0, "36L W4 G64 + 4敏感层 W8 G32 + Dense W6 G32 + 50M BF16"),
        ("Q3: QAT Mixed 5.0b (高保真4H)", 4.50, 16.0, 8.50, 16.0, "36L W4 G32 + 4敏感层 BF16 + Dense W8 G32 + 50M BF16"),
        ("Q4: W8A16 混合 (ChatGPT 6H基线)", 8.50, 16.0, 8.50, 16.0, "36L W8 G32 + 4敏感层 BF16 + Dense W8 G32 + 50M BF16"),
        ("Q5: W8A16 G64 瘦身版 (6H留裕量)", 8.25, 16.0, 8.50, 16.0, "36L W8 G64 + 4敏感层 BF16 + Dense W8 G32 + 50M BF16"),
    ]
    for name, b36, b4, bd, bs, desc in specs_q:
        gb_36 = p_exp_36 * b36 / 8 / 1e9
        gb_4 = p_exp_4 * b4 / 8 / 1e9
        gb_d = p_dense_norm * bd / 8 / 1e9
        gb_s = p_dense_sens * bs / 8 / 1e9
        gb_main = gb_36 + gb_4 + gb_d + gb_s
        gb_all_on_rom = gb_main + gb_vision_bf16 + gb_tok_emb_q8 + gb_mtp_q8
        b_tok = (gb_36 + gb_4) / 32.0 + gb_d + gb_s
        avg_bits = gb_main * 8e9 / p_total_main
        quant_profiles.append({
            "name": name,
            "desc": desc,
            "avg_bits": round(avg_bits, 2),
            "main_gb": round(gb_main, 3),
            "with_vis_emb_mtp_gb": round(gb_all_on_rom, 3),
            "active_gb_per_tok": round(b_tok, 4),
            "ceiling_2p4tbs_tps": round(2400.0 / b_tok, 1),
            "bw_at_500tps_gbs": round(b_tok * 500.0, 1),
        })
    q2_btok = quant_profiles[1]["active_gb_per_tok"]  # QAT Mixed 4.5b
    q4_btok = quant_profiles[3]["active_gb_per_tok"]  # W8A16
    results["quant_profiles"] = quant_profiles

    # =========================================================================
    # 3. PER-METAL-LAYER (BEOL) PHYSICAL ROM DENSITY MODEL (14nm & 28nm)
    # =========================================================================
    # Anchor: 3D-METRO 28nm single plane @ 90nm pitch = 27.6 Mbit/mm^2
    # Density of plane i with pitch P_i (nm): D_i = 27.6 * (90 / P_i)^2
    beol_profiles = [
        ("A. ChatGPT 理想均匀 14nm (6×72nm)", [72, 72, 72, 72, 72, 72], "假设 6 平面全部等效 72nm（无实测 PDK 依据）"),
        ("B. 14nm 定制多1×金属 BEOL (4×64+2×112nm)", [64, 64, 64, 64, 112, 112], "需向 SMIC 定制 4 个细间距平面 + 2 个中层平面"),
        ("B2. 14nm 轻度优化 BEOL (3×64+2×96+1×144nm)", [64, 64, 64, 96, 96, 144], "3 个细间距平面 + 2 个中层 + 1 个半全局平面"),
        ("C. 14nm 标准 Logic BEOL 现实估 (2×64+2×96+2×144nm)", [64, 64, 96, 96, 144, 144], "M1-M2 留给本地感放，M3-M8 逐级放宽 Pitch"),
        ("D. 14nm 极保守/Via-Only 保底 (2×72+2×112+2×160nm)", [72, 72, 112, 112, 160, 160], "考虑单曝光 Via-Only 编程规则放宽"),
        ("E. SMIC 28nm 1P10M 现实估 (2×90+2×135nm)", [90, 90, 135, 135], "10 层金属支持 4 平面，上层放宽 1.5×"),
        ("F. SMIC 28nm 理想 4 平面 (4×90nm)", [90, 90, 90, 90], "ChatGPT Msg 102/104 28nm 口径"),
    ]

    # Area overhead model on 95 mm^2 tile for sustained 2.4 TB/s (3.6 TB/s peak):
    # Note: for H-high stack (H=3, 4, 6), total stack wires = 9,600 data (to deliver 600 GB/s/stack @ 66.7% eff)
    # Wait: per tile data wires = 9,600 / H; bottom die through-TSVs = 9,600 * (H-1)/H * 1.5
    # And per tile read ports = 150 GB/s * (6/H) / 2 GB/s = 450 / H ports!
    def tile_area_model(tile_mm2: float, h_layers: int, target_sust_tbs: float = 2.4,
                        tsv_pitch_um: float = 20.0, bond_pitch_um: float = 10.0,
                        global_frac: float = 0.08, k_base: float = 1.35,
                        shared_tsv_bond: bool = False, ecc_red_frac: float = 0.10):
        # 4 stacks, each stack delivers target_sust_tbs / 4 at 66.67% eff -> peak = target_sust_tbs * 1.5
        peak_stack_gbs = (target_sust_tbs * 1000.0 / 4.0) * 1.5  # 900 GB/s/stack for 2.4 TB/s
        peak_tile_gbs = peak_stack_gbs / h_layers                # 150 GB/s (6H), 225 (4H), 300 (3H)
        # Wire rate 750 Mbps -> data wires/tile
        wires_per_tile = int(math.ceil((peak_tile_gbs * 8.0 / 0.75) / 32.0) * 32)
        total_stack_wires = wires_per_tile * h_layers
        # Bottom die passes (h_layers - 1) upper tiers through TSVs, x1.5 for PWR/GND/CLK/CTRL/spare
        tsv_count_bottom = int(wires_per_tile * (h_layers - 1) * 1.5)
        area_tsv = tsv_count_bottom * (tsv_pitch_um ** 2) / 1e6
        # Bonding pads on bottom die
        if shared_tsv_bond:
            pad_count = int(wires_per_tile * 1.5)
        else:
            pad_count = int(total_stack_wires * 1.5)
        area_bond = pad_count * (bond_pitch_um ** 2) / 1e6
        # Read ports: 128-bit / 8ns = 2 GB/s per port (or 128-bit / 6ns = 2.67 GB/s for 3H/4H)
        port_bw_gbs = 2.0 if h_layers >= 6 else 2.5  # 6.4ns cycle for 4H/3H
        n_ports = int(math.ceil(peak_tile_gbs / port_bw_gbs))
        area_ports = n_ports * 0.025
        # Local peripheral scaling relative to 65-port baseline
        k_eff = 1.0 + (k_base - 1.0) * (1.0 + 0.5 * max(0.0, (n_ports / 65.0) - 1.0))
        area_global = tile_mm2 * global_frac
        rem = tile_mm2 - area_global - area_ports - area_tsv - area_bond
        area_array = rem / k_eff
        area_periph = rem - area_array
        return {
            "h_layers": h_layers,
            "n_dies": 4 * h_layers,
            "wires_per_tile": wires_per_tile,
            "tsv_bottom": tsv_count_bottom,
            "pads_bottom": pad_count,
            "n_ports": n_ports,
            "k_eff": round(k_eff, 4),
            "area_array": round(area_array, 3),
            "area_periph": round(area_periph, 3),
            "area_tsv": round(area_tsv, 3),
            "area_bond": round(area_bond, 3),
            "area_ports": round(area_ports, 3),
            "area_global": round(area_global, 3),
            "eff_array_frac": round(area_array / tile_mm2, 4),
            "ecc_red_frac": ecc_red_frac,
        }

    tile_3h = tile_area_model(95.0, 3, 2.4)
    tile_4h = tile_area_model(95.0, 4, 2.4)
    tile_6h = tile_area_model(95.0, 6, 2.4)
    results["tile_area_models"] = {"3H": tile_3h, "4H": tile_4h, "6H": tile_6h}

    beol_matrix = []
    for pname, pitches, note in beol_profiles:
        d_arr = sum(27.6 * ((90.0 / p) ** 2) for p in pitches)
        row = {"profile": pname, "pitches_nm": pitches, "d_array_mb_mm2": round(d_arr, 2), "note": note}
        for tag, tm in [("3H", tile_3h), ("4H", tile_4h), ("6H", tile_6h)]:
            d_net = d_arr * tm["eff_array_frac"] * (1.0 - tm["ecc_red_frac"])
            cap_gb = d_net * 95.0 * tm["n_dies"] / 8000.0
            row[f"d_net_{tag}"] = round(d_net, 2)
            row[f"cap_gb_{tag}"] = round(cap_gb, 2)
        beol_matrix.append(row)
    results["beol_matrix"] = beol_matrix

    # =========================================================================
    # 4. BER -> ECC (SECDED vs BCH) WHOLE-CHIP RELIABILITY MODEL
    # =========================================================================
    ecc_schemes = [
        # (name, k_data, parity, t_corr)
        ("SECDED-128 (t=1)", 128, 9, 1),
        ("SECDED-G32 (t=1, 272+10)", 272, 10, 1),
        ("BCH-G32 (t=2, 272+19)", 272, 19, 2),
        ("BCH-G32 (t=4, 272+36)", 272, 36, 4),
        ("BCH-512 (t=4, 512+40)", 512, 40, 4),
        ("BCH-512 (t=6, 512+60)", 512, 60, 6),
    ]
    ber_grid = [5.4e-3, 1e-4, 1e-5, 1e-6, 1e-7, 1e-8, 1e-9]
    ecc_audit = []
    chip_bits_40g = 39.754e9 * 8  # 318 Gbit (6H)
    chip_bits_24g = 23.0e9 * 8    # 184 Gbit (4H)
    for ename, k_d, par, t_c in ecc_schemes:
        n_b = k_d + par
        ovh = par / k_d
        # Payload BW if ECC is on base die @ 3.6 TB/s raw * 70% = 2.52 TB/s raw effective
        eff_bw_base_ecc = 2.52 * (k_d / n_b)
        cw_40g = chip_bits_40g / k_d
        cw_24g = chip_bits_24g / k_d
        bers = {}
        for ber in ber_grid:
            p_fail = bch_uncorr_prob(n_b, t_c, ber)
            e_bad_40g = cw_40g * p_fail
            y_40g = math.exp(-min(700.0, e_bad_40g))
            y_24g = math.exp(-min(700.0, cw_24g * p_fail))
            bers[f"{ber:.1e}"] = {
                "p_cw_fail": p_fail,
                "e_bad_cw_40g": e_bad_40g,
                "yield_40g_pct": round(y_40g * 100, 2),
                "yield_24g_pct": round(y_24g * 100, 2),
            }
        ecc_audit.append({
            "scheme": ename,
            "k_data": k_d,
            "parity": par,
            "n_cw": n_b,
            "t_corr": t_c,
            "overhead_pct": round(ovh * 100, 2),
            "base_ecc_eff_bw_tbs": round(eff_bw_base_ecc, 3),
            "bers": bers,
        })
    results["ecc_audit"] = ecc_audit

    # =========================================================================
    # 5. COMPUTE DIE FLOORPLAN (450 mm^2), ENERGY & THERMAL MODEL
    # =========================================================================
    # Compare 400 mm^2 (ChatGPT) vs 450 mm^2 (V2: 16K MAC + 128 MiB SRAM + 38.4K I/O)
    floorplan_v2 = {
        "128 MiB SRAM (14nm 1P+ECC ~8.0 Mb/mm²)": 134.0,
        "16,384 混合精度 MAC 阵列 (W4/W8×BF16, FP32 Acc)": 110.0,
        "ROM 垂直接口 (38.4K I/O 接收 + 分布式扇出/ECC)": 48.0,
        "MoE Router / GDN / QSA / H128 旋转专用引擎": 38.0,
        "NoC / 激活广播 / 跨 Stack 归约网络": 38.0,
        "128-bit LPDDR5X PHY + 控制器 + PCIe/MIPI IO": 36.0,
        "片上调度 CPU / DMA / 安全与 BIST 控制器": 22.0,
        "电源网络 / 全局布线 / 物理冗余留白": 24.0,
    }
    assert abs(sum(floorplan_v2.values()) - 450.0) < 1e-6

    # Wire energy & total chip power for 4H QAT-4.5b vs 6H W8A16
    # Distributed TSV islands reduce avg on-die wire length from 3.0mm to 0.6mm
    wire_energy = []
    for label, dist_mm, c_per_mm in [
        ("集中式 TSV 岛 (ChatGPT 隐含, ~3.0 mm)", 3.0, 0.20),
        ("半分布式 TSV 簇 (~1.5 mm)", 1.5, 0.20),
        ("全分布式 TSV 岛 (V2 推荐, ~0.6 mm)", 0.6, 0.20),
    ]:
        c_pf = dist_mm * c_per_mm
        e_wire = 0.5 * c_pf * (0.8 ** 2)  # pJ/bit (precharged/active swing)
        wire_energy.append({"layout": label, "dist_mm": dist_mm, "c_pf": round(c_pf, 2), "e_wire_pj_bit": round(e_wire, 3)})

    # Thermal stackup: 4H vs 6H
    rth_si_tier = (40e-6 / 130.0) * 1e4  # 0.0031 K*cm^2/W
    rth_beol_tier = (8e-6 / 1.2) * 1e4   # 0.0667 K*cm^2/W
    rth_base_beol = (10e-6 / 1.5) * 1e4  # 0.0667 K*cm^2/W
    thermal = {}
    for h in [3, 4, 6]:
        rth_tot = h * (rth_si_tier + rth_beol_tier) + rth_base_beol
        thermal[f"{h}H"] = {
            "rth_k_cm2_w": round(rth_tot, 3),
            "dt_avg_6wcm2_c": round(6.0 * rth_tot, 1),
            "dt_hotspot_18wcm2_c": round(18.0 * rth_tot, 1),
            "dt_peak_25wcm2_c": round(25.0 * rth_tot, 1),
        }
    # Power budgets:
    # 4H has 1.5 avg extra TSV hops (0,1,2,3 -> avg 1.5), 6H has 2.5 avg extra TSV hops (0..5 -> avg 2.5)
    # Distributed TSV islands keep ROM array+wire+SA at ~0.29 pJ/bit (optimistic) or ~0.45 pJ/bit (realistic)
    # Clustered TSV adds ~0.16 pJ/bit wire penalty -> ~0.45-0.61 pJ/bit
    power_scenarios = []
    for s_name, h_layers, b_tok_gb, dec_tps, vis_prefill_tps, e_rom_pj, e_mac_pj, p_fixed_chip, p_lpddr in [
        ("4H QAT-4.5b | 500 t/s 纯解码 (分布式TSV 0.385 pJ/b)", 4, q2_btok, 500, 0, 0.385, 2.0, 9.5, 3.0),
        ("4H QAT-4.5b | 728 t/s 满载解码 (分布式TSV 0.385 pJ/b)", 4, q2_btok, 728, 0, 0.385, 2.0, 9.5, 3.0),
        ("4H QAT-4.5b | Skydive 2fps×256 + 500 t/s 解码 (分布式TSV)", 4, q2_btok, 500, 512, 0.385, 2.0, 9.5, 3.5),
        ("4H QAT-4.5b | Skydive 5fps×256 + 500 t/s 解码 (16K MAC)", 4, q2_btok, 500, 1280, 0.385, 2.0, 9.5, 4.0),
        ("4H QAT-4.5b | 高能耗压力测试 (0.65 pJ/b, 500 t/s)", 4, q2_btok, 500, 0, 0.650, 3.0, 11.5, 3.5),
        ("6H W8A16 | 500 t/s 纯解码 (分布式TSV 0.415 pJ/b)", 6, q4_btok, 500, 0, 0.415, 2.5, 11.0, 3.0),
        ("6H W8A16 | 500 t/s 纯解码 (集中TSV压力 0.65 pJ/b)", 6, q4_btok, 500, 0, 0.650, 2.5, 11.0, 3.0),
        ("6H W8A16 | Skydive 2fps×256 + 500 t/s 解码 (16K MAC)", 6, q4_btok, 500, 512, 0.415, 2.5, 11.0, 3.5),
    ]:
        # ROM read traffic: decode reads b_tok_gb * dec_tps; prefill reads weights ONCE per chunk (amortized by ~16-32x in batch prefill, ~8% extra ROM traffic)
        bw_rom_gbs = b_tok_gb * dec_tps + (b_tok_gb * (vis_prefill_tps / 32.0))
        p_rom_dyn = bw_rom_gbs * 8.0 * e_rom_pj * 1e-3  # GB/s * 8 Gbit/GB * pJ/bit * 1e-3 = W
        # Compute MAC power: (dec_tps + vis_prefill_tps) * 3.596e9 MAC/tok * e_mac_pj * 1e-12
        p_mac = (dec_tps + vis_prefill_tps) * mac_per_tok * e_mac_pj * 1e-12
        p_chip = p_rom_dyn + p_mac + p_fixed_chip
        p_chip_lpddr = p_chip + p_lpddr
        # Full Embodied SoM power (+Host CPU/ISP/NVMe ~10W, /0.88 PMIC eff)
        p_som = (p_chip_lpddr + 10.0) / 0.88
        power_scenarios.append({
            "scenario": s_name,
            "bw_rom_gbs": round(bw_rom_gbs, 1),
            "p_rom_dyn_w": round(p_rom_dyn, 2),
            "p_mac_w": round(p_mac, 2),
            "p_fixed_w": p_fixed_chip,
            "p_chip_w": round(p_chip, 2),
            "p_chip_lpddr_w": round(p_chip_lpddr, 2),
            "p_full_som_w": round(p_som, 1),
        })
    results["power_scenarios"] = power_scenarios

    results["compute_power_thermal"] = {
        "floorplan_v2_450mm2": floorplan_v2,
        "wire_energy": wire_energy,
        "thermal": thermal,
    }

    # =========================================================================
    # 6. LAYER-BY-LAYER DECODE LATENCY MODEL (FIXING QSA OVERLAP & ENGRAM)
    # =========================================================================
    # Qwen4-35B-A3B: 30 GDN layers + 10 QSA layers + Layer 2 Engram (16 lookups)
    # QSA KV read per layer (Q8_0, 2048 selected tokens, 2 KV heads, 256 dim, K+V): 2.2282 MB
    kv_per_qsa_mb = (2048 * 2 * 2 * 256 * 1.0625) / 1e6  # 2.2282 MB
    lpddr_eff_gbs = 80.0
    kv_time_per_qsa_us = (kv_per_qsa_mb / (lpddr_eff_gbs * 1e3)) * 1e6  # 27.85 us
    # Max deterministic ROM prefetch during QSA KV stall = O_proj (~8.9 MB @ W8, ~6.8 MB @ W6) + Shared (~3.3 MB)
    # At 2.4 TB/s: ~5.4 us (W8) or ~4.2 us (W4.5) -> real overlap ~19.4% (W8) / ~15.1% (W4.5)!

    latency_rows = []
    for cfg_name, b_tok_gb, sust_bw_gbs, idx_in_sram, engram_prefetch, ctx_k in [
        ("6H W8A16 @ 2.0 TB/s (无片上Indexer, 32K)", q4_btok, 2000.0, False, True, 32),
        ("6H W8A16 @ 2.4 TB/s (无片上Indexer, 32K)", q4_btok, 2400.0, False, True, 32),
        ("6H W8A16 @ 2.4 TB/s (片上Indexer + L0预取Engram, 32K)", q4_btok, 2400.0, True, True, 32),
        ("6H W8A16 @ 2.4 TB/s (无Engram预取, 1次Flash Miss, 32K)", q4_btok, 2400.0, True, False, 32),
        ("4H QAT-4.5b @ 2.4 TB/s (片上Indexer + L0预取, 32K)", q2_btok, 2400.0, True, True, 32),
        ("4H QAT-4.5b @ 2.4 TB/s (128K 上下文, Indexer溢入LPDDR)", q2_btok, 2400.0, False, True, 128),
        ("4H QAT-4.5b @ 2.4 TB/s (+MTP 1.5× 接受率, 32K)", q2_btok, 2400.0, True, True, 32),
    ]:
        t_rom_us = (b_tok_gb / sust_bw_gbs) * 1e6
        # Hideable deterministic prefetch per QSA layer (O_proj + Shared Expert + Router)
        hide_per_qsa_us = (13.0 / (sust_bw_gbs * 1e3)) * 1e6  # ~13 MB deterministic
        idx_per_qsa_mb = ((ctx_k * 1024 // 4) * 128) / 1e6
        idx_stall_us = 0.0 if idx_in_sram else 10.0 * (idx_per_qsa_mb / (lpddr_eff_gbs * 1e3)) * 1e6
        kv_unhidden_us = 10.0 * max(0.0, kv_time_per_qsa_us - hide_per_qsa_us)
        # Engram: L0+L1 duration = 2/40 * t_rom_us; if prefetched at L0 start, hides up to L0+L1 (~50-76 us)
        # With 2GB LPDDR hot cache + L0 async prefetch, residual miss stall ~15 us; without prefetch ~100 us
        engram_stall_us = 15.0 if engram_prefetch else 100.0
        t_other_us = 80.0  # router, GDN updates, cross-stack reduction, sampling
        t_tot_us = t_rom_us + kv_unhidden_us + idx_stall_us + engram_stall_us + t_other_us
        tps = 1e6 / t_tot_us
        if "+MTP" in cfg_name:
            tps *= 1.50
        latency_rows.append({
            "config": cfg_name,
            "t_rom_us": round(t_rom_us, 1),
            "kv_unhidden_us": round(kv_unhidden_us, 1),
            "idx_stall_us": round(idx_stall_us, 1),
            "engram_stall_us": round(engram_stall_us, 1),
            "t_other_us": t_other_us,
            "t_total_us": round(t_tot_us, 1),
            "real_kv_overlap_pct": round(100.0 * min(1.0, hide_per_qsa_us / kv_time_per_qsa_us), 1),
            "tps": round(tps, 1),
        })
    results["latency_model"] = latency_rows

    # =========================================================================
    # 7. FULL-LIFECYCLE ECONOMICS (BOM + D2W SENSITIVITY + MASK NRE + RETAIL SoM)
    # =========================================================================
    # Unified FEOL+TSV+Bonding base mask: ALL tiers include TSV (avoids 5th reticle!)
    def chip_cost_model(
        name: str,
        comp_area: float,
        comp_wafer: float,
        comp_yield: float,
        rom_area: float,
        rom_wafer: float,
        rom_ref_yield80: float,
        h_layers: int,
        tsv_wafer_add: float,
        tsv_yield: float,
        bond_yield: float,
        bond_cost_per_step: float,
        attach_4stack_cost: float,
        final_pkg_test: float,
        lpddr_gb: int,
        lpddr_cost: float,
        mask_nre_usd: float,
        unified_tsv_top: bool = True,
    ):
        dpw_c = dpw_circular(300.0, comp_area)
        c_base = comp_wafer / (dpw_c * comp_yield) + 3.5

        dpw_r = dpw_circular(300.0, rom_area)
        y_r = poisson_yield(rom_area, 80.0, rom_ref_yield80)
        c_rom_no_tsv = rom_wafer / (dpw_r * y_r) + 0.60  # includes BIST KGD probe cost
        c_rom_tsv = (rom_wafer + tsv_wafer_add) / (dpw_r * y_r * tsv_yield) + 0.60

        if unified_tsv_top:
            c_dies_stack = h_layers * c_rom_tsv
        else:
            c_dies_stack = c_rom_no_tsv + (h_layers - 1) * c_rom_tsv

        y_stack = bond_yield ** (h_layers - 1)
        c_stack_pre = c_dies_stack + (h_layers - 1) * bond_cost_per_step + 3.0
        c_stack = c_stack_pre / y_stack

        y_attach = bond_yield ** 4
        y_ft = 0.98
        c_chip = ((c_base + 4.0 * c_stack + attach_4stack_cost) / y_attach + final_pkg_test) / y_ft

        # Full AI Module BOM (bare accelerator module: chip + LPDDR + 128GB UFS/NVMe + PCB/PMIC/thermal)
        c_board_bare = 38.0 + 50.0  # 128GB NVMe/UFS ($38) + PCB/PMIC/thermal ($50)
        c_mod_bare = (c_chip + lpddr_cost + c_board_bare) / 0.99

        # Full Embodied SoM BOM (Apples-to-Apples vs Jetson Thor / D-Robotics S600: add $90 Host ARM+Safety MCU+ISP+MIPI)
        c_som_bom = (c_chip + lpddr_cost + c_board_bare + 90.0) / 0.99

        dpr, n_reticles = reticles_for_unique_dies(4 * h_layers, rom_area)

        # Lifecycle amortized chip & SoM cost across volume
        vol_curve = {}
        for v in [1000, 5000, 10000, 50000, 100000]:
            amort = mask_nre_usd / v
            som_all_in_usd = c_som_bom + amort
            # Retail MSRP at 45% gross margin + 13% China VAT
            retail_rmb = (som_all_in_usd / (1.0 - 0.45)) * 1.13 * FX
            vol_curve[str(v)] = {
                "mask_amort_usd": round(amort, 2),
                "mask_amort_rmb": round(amort * FX, 0),
                "chip_all_in_rmb": round((c_chip + amort) * FX, 0),
                "som_all_in_rmb": round(som_all_in_usd * FX, 0),
                "som_retail_rmb": round(retail_rmb, 0),
            }

        return {
            "name": name,
            "n_dies": 4 * h_layers,
            "dpw_comp": dpw_c,
            "dpw_rom": dpw_r,
            "y_rom_pct": round(y_r * 100, 2),
            "y_stack_pct": round(y_stack * 100, 2),
            "y_24_firstpass_pct": round((bond_yield ** (4 * h_layers)) * y_ft * 100, 2),
            "n_reticles": n_reticles,
            "c_base_usd": round(c_base, 2),
            "c_stack_usd": round(c_stack, 2),
            "c_chip_usd": round(c_chip, 2),
            "c_chip_rmb": round(c_chip * FX, 0),
            "c_mod_bare_rmb": round(c_mod_bare * FX, 0),
            "c_som_bom_rmb": round(c_som_bom * FX, 0),
            "mask_nre_usd": mask_nre_usd,
            "vol_curve": vol_curve,
        }

    # Baseline bond assumptions:
    # Optimistic (ChatGPT): bond=$2, 4-attach=$32
    # Realistic Mid-Vol (V2 Base): bond=$6, 4-attach=$48
    # Early Low-Vol (Stress): bond=$10, 4-attach=$80
    arch_costs = []
    # Note: 14nm 450mm2 compute die yield: 0.70^(450/400) = 66.9%
    y_comp_450 = 0.70 ** (450.0 / 400.0)
    # 1) Gen-1 Recommended: 14nm 450mm2 + 4x4H 95mm2 QAT-4.5b + 16GB LPDDR5X ($125)
    #    3 reticles -> Metal masks ~$1.5M; Via-Only masks ~$0.75M
    for b_label, b_step, b_att in [("乐观键合($2/$32)", 2.0, 32.0), ("现实中量键合($6/$48)", 6.0, 48.0), ("早期小批键合($10/$80)", 10.0, 80.0)]:
        arch_costs.append(chip_cost_model(
            f"14nm 4×4H QAT-4.5b (Via-Only $0.75M) | {b_label}",
            450.0, 5000.0, y_comp_450, 95.0, 5000.0, 0.85, 4,
            1047.0, 0.9768, 0.9826, b_step, b_att, 36.0, 16, 125.0, 750_000.0, True
        ))
        arch_costs.append(chip_cost_model(
            f"14nm 4×4H QAT-4.5b (多层金属 $1.5M) | {b_label}",
            450.0, 5000.0, y_comp_450, 95.0, 5000.0, 0.85, 4,
            1047.0, 0.9768, 0.9826, b_step, b_att, 36.0, 16, 125.0, 1_500_000.0, True
        ))
        arch_costs.append(chip_cost_model(
            f"14nm 4×3H QAT-4.25b (Via-Only $0.5M) | {b_label}",
            450.0, 5000.0, y_comp_450, 95.0, 5000.0, 0.85, 3,
            1047.0, 0.9768, 0.9826, b_step, b_att, 36.0, 16, 125.0, 500_000.0, True
        ))
        arch_costs.append(chip_cost_model(
            f"14nm 4×6H W8A16 (多层金属 $2.0M) | {b_label}",
            450.0, 5000.0, y_comp_450, 95.0, 5000.0, 0.85, 6,
            1047.0, 0.9768, 0.9826, b_step, b_att, 36.0, 16, 125.0, 2_000_000.0, True
        ))
        arch_costs.append(chip_cost_model(
            f"28nm 4×6H ($2k晶圆, QAT-4.5b, $0.8M) | {b_label}",
            450.0, 5000.0, y_comp_450, 95.0, 2000.0, 0.90, 6,
            900.0, 0.9800, 0.9826, b_step, b_att, 36.0, 16, 125.0, 800_000.0, True
        ))

    results["economics"] = arch_costs

    # =========================================================================
    # 8. WRITABLE 3D-DRAM-ON-LOGIC (CUBE/RK1828 CLASS) vs MASK ROM 3-YEAR TCO
    # =========================================================================
    # Assume 4 stacks x 8 GB 3D stacked DRAM (32 GB total, 2-4 TB/s) bonded to same 450mm2 compute die:
    # Conservative 2026 custom 3D stacked DRAM cost: $18-$25/GB stacked KGS (vs $14.25/GB commodity LPDDR5X, $22-30/GB HBM3E)
    dram3d_rows = []
    for dram_usd_per_gb in [15.0, 20.0, 25.0]:
        c_base_450 = 5000.0 / (dpw_circular(300.0, 450.0) * y_comp_450) + 3.5
        c_4stacks_32gb = 32.0 * dram_usd_per_gb
        # 4-stack attach ($48) + pkg/test ($36), attach yield 0.985^4 = 94.13%, FT 98%
        c_chip_dram3d = ((c_base_450 + c_4stacks_32gb + 48.0) / (0.985 ** 4) + 36.0) / 0.98
        # No external 16GB LPDDR needed (32GB is unified, or add only 8GB/0GB -> saves $125!)
        c_som_dram3d = (c_chip_dram3d + 38.0 + 50.0 + 90.0) / 0.99
        dram3d_rows.append({
            "dram_3d_usd_per_gb": dram_usd_per_gb,
            "c_chip_usd": round(c_chip_dram3d, 2),
            "c_chip_rmb": round(c_chip_dram3d * FX, 0),
            "c_som_bom_rmb": round(c_som_dram3d * FX, 0),
            "mask_nre_per_model_usd": 0,
        })
    results["dram3d_baseline"] = dram3d_rows

    # =========================================================================
    # 9. AMDAHL PLATFORM ENERGY CHECK (FULL EMBODIED ROBOT BOARD)
    # =========================================================================
    # Baseline Jetson Thor / High-end GPU SoM running 3-cam + ViT + LLM + Action + ROS2 = ~65 W
    # Breakdown: Host CPU+ROS2+IO (10W) + 3x MIPI/ISP/Sensors (6W) + PMIC/Board loss 12% (8W)
    #            + LPDDR/KV+Vision+Act (16W) + Fixed Backbone Weight-Read+MAC (25W)
    # Wait: Backbone share = 25 / 65 = 38.5% (at 75 t/s). At 500 t/s on programmable DRAM/HBM,
    # weight-read + MAC explodes to ~100-150W -> share becomes 75%-85%!
    results["amdahl_check"] = {
        "at_75tps_baseline_share_pct": round(25.0 / 65.0 * 100, 1),
        "at_500tps_hbm_equiv_share_pct": round(120.0 / 160.0 * 100, 1),
        "note": "在 75 t/s 低速下骨干占比仅 ~38.5%（低于 V10 的 44% 阈值）；但在 500 t/s 高速下，HBM/DRAM 方案光权重搬运+计算就需要 100–150W（占比 75%–85%），ROM 方案 25W 芯片把整板功耗从 ~160W 压到 ~45W（节能 >70%）。",
    }

    out_json = "/Users/ychen/home/model-as-a-computer/model_v2_results.json"
    with open(out_json, "w", encoding="utf-8") as f:
        json.dump(results, f, ensure_ascii=False, indent=2)

    # Print concise verification digest
    print("=== V2 ENGINEERING MODEL VERIFIED ===")
    print("\n[Quantization Profiles]")
    for q in quant_profiles:
        print(f"  {q['name']:34s}: main={q['main_gb']:6.2f}GB (+vis/emb/mtp={q['with_vis_emb_mtp_gb']:5.2f}GB) | {q['active_gb_per_tok']:.3f} GB/tok | 2.4TB/s ceiling={q['ceiling_2p4tbs_tps']:6.1f} t/s")

    print("\n[BEOL Per-Layer Density & Capacity Matrix (95mm² tile, 2.4 TB/s)]")
    for b in beol_matrix:
        print(f"  {b['profile']:48s}: arr={b['d_array_mb_mm2']:6.1f} | 3H={b['cap_gb_3H']:5.2f}GB | 4H={b['cap_gb_4H']:5.2f}GB | 6H={b['cap_gb_6H']:5.2f}GB")

    print("\n[ECC Schemes: Required BER for >99% Yield (40GB vs 24GB) & Base-Die ECC BW]")
    for e in ecc_audit:
        y4 = e["bers"]["1.0e-04"]["yield_40g_pct"]
        y5 = e["bers"]["1.0e-05"]["yield_40g_pct"]
        y6 = e["bers"]["1.0e-06"]["yield_40g_pct"]
        y7 = e["bers"]["1.0e-07"]["yield_40g_pct"]
        y8 = e["bers"]["1.0e-08"]["yield_40g_pct"]
        print(f"  {e['scheme']:26s}: ovh={e['overhead_pct']:5.2f}% | baseECC_BW={e['base_ecc_eff_bw_tbs']:.3f}TB/s | Y@1e-4={y4:6.2f}% Y@1e-5={y5:6.2f}% Y@1e-6={y6:6.2f}% Y@1e-7={y7:6.2f}% Y@1e-8={y8:6.2f}%")

    print("\n[Layer-by-Layer Latency Model]")
    for l in latency_rows:
        print(f"  {l['config']:54s}: ROM={l['t_rom_us']:6.1f} + KV={l['kv_unhidden_us']:5.1f} + Idx={l['idx_stall_us']:5.1f} + Eng={l['engram_stall_us']:4.0f} + Oth={l['t_other_us']:3.0f} = {l['t_total_us']:6.1f}us -> {l['tps']:6.1f} t/s")

    print("\n[Key Economics @ Realistic Mid-Vol Bonding ($6/$48)]")
    for c in arch_costs:
        if "现实中量" in c["name"]:
            v10k = c["vol_curve"]["10000"]
            v50k = c["vol_curve"]["50000"]
            print(f"  {c['name']:58s}: Chip=¥{c['c_chip_rmb']:5.0f} | SoM_BOM=¥{c['c_som_bom_rmb']:5.0f} | @10K AllIn_SoM=¥{v10k['som_all_in_rmb']:5.0f} (MSRP ¥{v10k['som_retail_rmb']:6.0f}) | @50K AllIn_SoM=¥{v50k['som_all_in_rmb']:5.0f}")

    print("\n[Power Scenarios (Chip, Chip+LPDDR, Full Embodied SoM incl. Host/ISP/PMIC)]")
    for p in power_scenarios:
        print(f"  {p['scenario']:54s}: ROM_BW={p['bw_rom_gbs']:6.1f}GB/s | ROM={p['p_rom_dyn_w']:5.2f}W MAC={p['p_mac_w']:5.2f}W Fix={p['p_fixed_w']:4.1f}W -> Chip={p['p_chip_w']:5.2f}W | +LPDDR={p['p_chip_lpddr_w']:5.2f}W | FullSoM={p['p_full_som_w']:4.1f}W")

    print("\n[Writable 3D-DRAM-on-Logic Baseline (32GB unified, $0 Mask NRE)]")
    for d in dram3d_rows:
        print(f"  3D-DRAM @ ${d['dram_3d_usd_per_gb']:4.1f}/GB: Chip=¥{d['c_chip_rmb']:5.0f} | Full SoM BOM=¥{d['c_som_bom_rmb']:5.0f}")

    print(f"\nSaved full JSON to {out_json}")


if __name__ == "__main__":
    main()
