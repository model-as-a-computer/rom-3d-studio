# Deliverable 5: ROM-3D Studio v3 Signoff Report (cand-01)

- **Model**: `Qwen4-35B-A3B` (MoE Hybrid (3:1 GDN/QSA), `40` layers, `34.53B` total / `3.32B` active)
- **Architecture**: `Qwen4-35B-A3B · 4×4H Q2 · 16K(14nm) · BCH-4 · 14B2` | **Corner**: `TT 55°C · 0.80V` (`800 MHz`)
- **Capacity**: `22.48 GB` (Req `20.77 GB`, Tile fit: `true`)
- **Performance**: `728.0 t/s` Decode (`1092.1 t/s` +MTP), `540 t/s` Skydive `5fps`, `375 ms` 1K TTFT
- **Thermal / PDN / Bow**: `T_peak 60.00°C` (`ΔT +5.00°C`), `PDN IR 24.82 mV` (KCL valid), `Suhir Bow 4.80 µm`
- **Power**: Steady `17.3 W` (Leakage `4.0 W`) · Burst `26.5 W`
- **Reliability**: `BCH-512 (t=4)` → `100.00%` die yield at `5.25e-6` coupled BER
- **Economics (10K)**: Chip `¥3271`, All-In SoM `¥5859` (MSRP `¥12038`)

## Atomic `*.req.splash` Constraint Table (8/8 PASS)

| # | Gate | Engine | Value | Limit | EDA Slack | Status |
|---:|---|---|---:|---:|---:|:---:|
| 1 | ROM Capacity (BEOL-14B2) | Tile 95mm² | 22.48 GB | ≥ 20.77 GB | +1.72 GB | PASS |
| 2 | Skydive 5fps Concurrent | 40L Event Sched | 540 t/s | ≥ 500 t/s | +40 t/s | PASS |
| 3 | 1K Prefill TTFT Latency | Base 16K MAC | 375 ms | ≤ 500 ms | +125 ms | PASS |
| 4 | Thermal-Coupled ECC Yield | CTM→MNA→BCH-4 | 100.00% | ≥ 99.5% | +0.50% | PASS |
| 5 | 3D Stack Hotspot ΔT | 16×16×N 3D CTM | +5.0°C | ≤ 8.0°C | +3.0°C | PASS |
| 6 | 3D PDN Peak IR-Drop | KCL 3D MNA PDN | 24.8 mV | ≤ 35.0 mV | +10.2 mV | PASS |
| 7 | Suhir Wafer CTE Warpage | Suhir BEOL/TSV | 4.8 µm | ≤ 10.0 µm | +5.2 µm | PASS |
| 8 | 10K All-In SoM BOM | Neg-Binom + NRE | ¥5859 | ≤ ¥6500 | +641¥ | PASS |
