* ROM-3D Studio v4 — Self-Contained Tier-2 HSPICE / ngspice PVT Bitline Signoff Deck
* Model: Qwen4-35B-A3B | Base: 14nm | BEOL: 14B2 (min pitch 64 nm) | Tier-0 dV_sense=162.23 mV
.OPTION POST=2 ACCURATE=1
.SUBCKT rom_bitline_512 vdd bl_sa R_TOT=1000 C_TOT=25f I_CELL=7.45u
R0 bl_sa n1 'R_TOT/8'
C0 bl_sa 0 'C_TOT/9'
R1 n1 n2 'R_TOT/8'
C1 n1 0 'C_TOT/9'
R2 n2 n3 'R_TOT/8'
C2 n2 0 'C_TOT/9'
R3 n3 n4 'R_TOT/8'
C3 n3 0 'C_TOT/9'
R4 n4 n5 'R_TOT/8'
C4 n4 0 'C_TOT/9'
R5 n5 n6 'R_TOT/8'
C5 n5 0 'C_TOT/9'
R6 n6 n7 'R_TOT/8'
C6 n6 0 'C_TOT/9'
R7 n7 n8 'R_TOT/8'
C7 n7 0 'C_TOT/9'
C8 n8 0 'C_TOT/9'
Ibit n8 0 PWL(0n 0u 0.08n I_CELL 2.0n I_CELL)
Rclamp n8 vdd 26000
.ENDS rom_bitline_512
.PARAM R_BL=102.948 C_BL=24.480f VDD_NOM=0.800 I_CELL_NOM=7.45u
.TEMP 55.0
VDD vdd 0 DC VDD_NOM
.IC V(bl_sa)=VDD_NOM
XBL0 vdd bl_sa rom_bitline_512 R_TOT=R_BL C_TOT=C_BL I_CELL=I_CELL_NOM
.TRAN 5p 2.0n UIC
.MEASURE TRAN dv_1p2ns FIND PAR('V(vdd)-V(bl_sa)') AT=1.2n
.ALTER SS_85C_LOW_VDD
.TEMP 85.0
.PARAM R_BL=120.861 C_BL=24.480f VDD_NOM=0.720 I_CELL_NOM=6.30u
.ALTER FF_25C_HIGH_VDD
.TEMP 25.0
.PARAM R_BL=90.595 C_BL=24.480f VDD_NOM=0.880 I_CELL_NOM=8.57u
.END
