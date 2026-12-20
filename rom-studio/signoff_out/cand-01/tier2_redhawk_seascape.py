#!/usr/bin/env python3
"""ROM-3D Studio v3 — Tier-2 Runnable Ansys RedHawk-SC Electrothermal Seascape Script
Model: Qwen4-35B-A3B (40L) | Branch: cand-01 | Config: Qwen4-35B-A3B · 4×4H Q2 · 16K(14nm) · BCH-4 · 14B2 | Corner: TT 55°C · 0.80V
Tier-0 Coupled Reference: T_peak=60.00C, dT=+5.00C, PDN_IR=24.82mV (KCL res 9.45e-5mV)
"""
import gp  # Ansys RedHawk-SC Seascape Python API

DESIGN_NAME = "qwen4_35b_a3b_rom3d_4H"
AMBIENT_TEMP_C = 55.0
VDD_V = 0.800
STACK_TIERS = 4  # 16 total ROM dies across 4 quadrant stack(s)
BASE_DIE_MM = (21.213, 21.213)
ROM_TILE_MM = (9.747, 9.747)
TSV_TOPOLOGY = "Dist16"
TSV_COUNT_BOTTOM = 10800
HBOND_PITCH_UM = 10.0

def run_redhawk_sc_signoff():
db = gp.open_db(f"./{DESIGN_NAME}_rhsc.db", mode="w")
tech_files = ["tech/base_logic_14nm.tech", "tech/rom_via_beol_14b2.tech"]
dv = db.create_design_view(
def_files=["layout/base_die.def", "layout/rom_stack_4H.def"],
lef_files=["layout/rom_via_macros.lef", "layout/tsv_hbond_Dist16.lef"],
tech_files=tech_files,
tag="dv_3dic",
)
ev = db.create_extract_view(dv, tag="ev_3dic", settings={"tsv_count": TSV_COUNT_BOTTOM, "hbond_pitch_um": HBOND_PITCH_UM})
pv = db.create_power_view(
dv,
power_map_csv="power_map_3d.csv",
settings={"p_steady_w": 17.31, "p_burst_w": 26.51, "vdd": VDD_V},
tag="pv_skydive",
)
tv = db.create_thermal_view(
dv, ev, pv,
ambient_temp_c=AMBIENT_TEMP_C,
materials={"k_si_w_mk": 131.71, "k_beol_w_mk": 1.20, "r_tim_k_cm2_w": 0.180},
tag="tv_electrothermal",
)
av = db.create_analysis_view(
dv, ev, pv, tv,
analysis_type="static_ir_thermal_coupled",
supply_nets={"VDD": VDD_V, "VSS": 0.0},
tag="av_signoff",
)
peak_t = tv.get_peak_temperature()
worst_ir_mv = av.get_worst_ir_drop("VDD") * 1e3
print(f"[RedHawk-SC] {DESIGN_NAME} Signoff: T_peak={peak_t:.2f}C (T0 ref 60.00C), Worst IR={worst_ir_mv:.2f}mV (T0 ref 24.82mV)")
av.export_reports(output_dir="./rhsc_reports")

if __name__ == "__main__":
run_redhawk_sc_signoff()
