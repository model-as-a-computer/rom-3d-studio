# ROM-3D Studio v3 — Tier-2 Electrothermal 3D-IC Signoff Input Deck (Ansys RedHawk-SC Flow)
# Model: Qwen4-35B-A3B (40L) | Branch: cand-01 | Config: Qwen4-35B-A3B · 4×4H Q2 · 16K · BCH-4 · 14B2 | Corner: TT 55°C · 0.80V
set DESIGN_NAME "qwen4_35b_a3b_rom3d_4H"
set AMBIENT_TEMP_C 55.0
set STACK_TIERS 4 ;# 16 total ROM dies across 4 quadrant stacks
set BASE_DIE_MM "21.213x21.213"
set ROM_TILE_MM "9.747x9.747"
set TSV_TOPOLOGY "Dist16"
set TSV_COUNT_BOTTOM 10800
set HBOND_PITCH_UM 10.0
set POWER_MAP_CSV "power_map_3d.csv"
set K_SI_W_MK 130.0
set K_BEOL_W_MK 1.20
set R_TIM_K_CM2_W 0.180
set P_STEADY_W 17.31
set P_BURST_W 26.51
# Tier-0 Coupled Reference: T_peak=60.01C, dT=+5.01C, PDN_IR=24.82mV (KCL res 9.45e-5mV)
