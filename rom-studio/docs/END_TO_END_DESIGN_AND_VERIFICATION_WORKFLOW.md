# ROM-3D Studio 端到端模型-芯片协同设计与验证工程全流程

**版本：** v3.1（已通过独立 Principal EDA Critic `95.0 / 100 PASS` 实机审计）  
**适用范围：** 大模型权重 3D Via-ROM + 计算底片（Compute Base Die）协同编译、多物理场仿真、真实推理故障注入验证、RTL/FPGA-in-the-Loop、商业 Foundry 流片签核与回片 IC-in-the-Loop 校准。  
**关联架构文档：** [docs/adr/README.md](./adr/README.md) · [v3_1_veteran_eda_audit_final.md](../v3_1_veteran_eda_audit_final.md)

---

## 1. 端到端全链路架构与定位

传统的 AI 芯片开发存在严重的工具断层：商业 EDA 软件（Synopsys / Cadence / Siemens / Ansys）完全不懂大模型内部结构（HuggingFace `config.json`、MoE 活跃专家比例、敏感层量化、KV-Cache 重叠、5fps 并发 SLA）；而 AI 编译/推理框架（MLX / vLLM / TVM / Timeloop）又完全不懂 3D-IC 物理定律（混合键合间距、3D 热点耦合、KCL 供电压降、Suhir 晶圆翘曲、位线 RC 压摆）。

**ROM-3D Studio** 位于两者之间的核心空白地带，将全流程串联为 **Tier-0 → Tier-1 → Tier-1.5 → Tier-1.8 → Pre-Silicon HIL → Tier-2 Signoff → Post-Silicon IC-in-the-Loop** 七段式闭环：

```mermaid
flowchart TD
    M["AI 模型输入\nBuilt-in + HuggingFace config.json"] --> T0["Phase 1 · Tier-0 协同探索 (<5ms)\nROM-3D Studio + Codex 17-Tool MCP\n3D热/KCL-PDN/位线/Suhir翘曲/BOM帕累托"]
    T0 --> T1["Phase 2 · Tier-1 本机物理校准 (~1s)\n48x48 FEM + ngspice/MNA-200 位线\n+ 10K~100K BCH-512 蒙特卡洛"]
    T1 --> T15["Phase 3 · Tier-1.5 真实推理注错\n4x Mac Studio M5 Ultra (1.2TB/s x4)\nTB5 Full Mesh RDMA · MLX 量化+BER掉点评测"]
    T15 -->|"模型变傻/PPL超标 → 调整量化/ECC/布局"| T0
    T15 --> T18["Phase 4 · RTL 数字验证与波形\n原生 Verilator (单机调试 / 4机144核回归)\n+ wellen解析 + Makepad GPU 一体化波形"]
    T18 --> HIL["Phase 5 · 流片前 FPGA-in-the-Loop\n独立 x86_64 Linux + 单卡 HBM FPGA (缩比MAC)\nMac 实时算 ΔT/IR/BER → 动态注错回 FPGA"]
    HIL --> T2["Phase 6 · Tier-2 商业 Foundry 签核\n导出 10 项 SHA-256 产物 → x86 Linux 商业机\nRedHawk-SC / HSPICE (Foundry PDK) / Calibre"]
    T2 --> SIL["Phase 7 · 流片回片 IC-in-the-Loop\nMPW 测试片/样片 Shmoo + 实测温度/BER\n反标校准 Tier-0 / Tier-1 物理误差系数"]
    SIL -->|"硅片数据飞轮"| T0
```

### 1.1 与商业 EDA 工具的替代与衔接关系

| 角色定位 | 对应商业工具 | ROM-3D Studio 的工程职责 |
|---|---|---|
| **直接替代（早期协同路径探索）** | Synopsys 3DIC Compiler（早期规划）、Cadence Integrity 3D-IC、Synopsys Platform Architect + 零散 Python/Excel 脚本、DSO.ai（架构层概念） | 统一完成多模型接入、`2H/4H/6H` 堆叠、底片面积与 MAC 规模、Via-Only ROM 布局、BOM/良率与 Pareto 帕累托寻优，通过 Codex MCP 替代千层菜单。 |
| **高速交互替身（预签核循环，快 100×–1000×）** | Ansys RedHawk-SC / Cadence Celsius、Ansys Mechanical、Virtuoso ViVA / WaveView、KLayout | 毫秒~秒级完成 3D 热阻网、KCL 3D PDN IR-drop、Suhir 翘曲、位线 SPICE3 A/B 游标分析、`0.5×–20×` 2D 物理缩放与测距，将数周试错压缩至分钟级。 |
| **上游对接，不替代（Foundry 黄金签核）** | Siemens Calibre（DRC/LVS/CMP）、Synopsys HSPICE / Spectre（代工厂加密 PDK）、Ansys RedHawk-SC（最终 EM/IR）、Fusion Compiler / Innovus | 晶圆厂流片必须过黄金签核。本系统在主机审批门控下直接产出可直接对接的 Tier-2 签核脚本、子电路网表、地址映射与验证向量。 |

---

## 2. Phase 1：模型接入与 Tier-0 协同架构探索（Mac 本机 · 毫秒级）

**运行平台：** 单台 Apple Silicon Mac（`ROM-3D Studio v3.1` 原生 Rust + Makepad）  
**核心目标：** 在不写一行 RTL、不跑一次长时 FEM 的前提下，几分钟内锁定物理可行且 BOM 最优的架构候选点。

1. **模型无关输入（[ADR-0002](./adr/ADR-0002-model-agnostic-ai-to-rom-compiler.md)）：**
   - 直接选择内置模型（`Qwen4-35B-A3B`、`Qwen3-8B`、`Llama-3.1-70B`、`Mixtral-8x7B`）或导入任意 HuggingFace `config.json`。
   - 自动推导总参数、单 Token 活跃参数（区分 Dense 与 MoE）、KV-Cache 带宽占用、敏感层（Embeddings / Norms / Router 固定在 Base SRAM）与 ROM 权重容量需求。
2. **耦合多物理场实时求解（[ADR-0001](./adr/ADR-0001-three-tier-multiphysics-engine.md)）：**
   - **3D 温变热阻网（`tier0_thermal.rs`）：** 16×16×(H+1) 网格，含温变硅热导率 `k_Si(T) = 148 × (300/T)^1.3` 与热-漏电正反馈。
   - **严格满足 KCL 的 3D PDN IR-drop（`tier0_circuit.rs`）：** 自底向上累加 TSV/混合键合电流，确保上层压降单调非减，并计算全层逐层 `raw_ber_grid_layers[z]`。
   - **PVT 工艺角全耦合（`TT 55°C / FF 25°C / SS 85°C` + 自定义 `Vdd`/`T_sink`）：** 联动 `Fmax`、漏电功耗、TTFT、5fps 并发吞吐与位线 `ΔV_sense`。
   - **BEOL/TSV 耦合 Suhir 翘曲 & 经济性模型：** 实时评估 `<= 10 µm` 翘曲门限、混合键合良率与万片级 SoM BOM（对比 3D-DRAM）。
3. **Agentic 协同优化与安全护栏（[ADR-0003](./adr/ADR-0003-host-enforced-codex-security-boundary.md)）：**
   - 本地 OpenAI Codex 通过 `0600` Unix Socket + **17 个全生命周期 MCP 工具** 自动扫参、切换模型、拉取 Pareto 膝点与运行 Tier-1 校准。
   - 保护不可变 `main` 基准分支；所有 `commit` 与 `tier2_signoff` 受主机 Default-Deny `ApprovalModal` 强制人工审批，并采用 Condvar 异步挂起恢复机制将真实执行结果返回给 Codex。

---

## 3. Phase 2：Tier-1 本机电路与热电校准（Mac 本机 · 秒级）

**运行平台：** 单台 Mac / `4× M5 Ultra`（大规模 6σ 蒙特卡洛并发）  
**核心目标：** 对 Tier-0 选出的候选架构执行更高精度的本地物理校准，确认无明显建模偏差。

1. **精细 3D 热 FEM（`48×48×(H+1)`）**：校核 Tier-0 16×16 网格热点温差 `thermal_err_c` 并更新校准因子。
2. **位线 RC 压摆瞬态仿真（`ngspice` 原生 macOS ARM64 / 内置 Rust MNA-200）：**
   - **`ngspice` 完全原生支持 macOS Apple Silicon**（可通过 `brew install ngspice` 或源码编译部署），单次 200–512 节点位线 RC + 敏放瞬态仿真仅需几十毫秒。
   - `ROM-3D Studio`（`src/physics/tier1_verify.rs`）自动生成 1:1 `.cir` 网表：若本机 PATH 存在 `ngspice` 则自动调用并解析真实波形；否则透明降级至内置 200 节点向后欧拉 MNA 求解器，并在 `Solvers & Residuals` 面板如实标注求解器来源。
   - **精度边界：** Via-ROM 位线压摆由分布式金属 RC、Miller 耦合电容与单元电流主导，早期架构/BEOL 间距选型（如 64nm vs 48nm）用 `ngspice` 与商业 `HSPICE` 误差通常在 **1%–3%** 以内；需要 10 万次级 **6σ 蒙特卡洛统计**时，可在 4× M5 Ultra（144 核）上多进程零通信并发，数十秒跑完。
   - **流片签核不可替代项：** 商业 `HSPICE` / `Spectre` 仅运行于 `x86_64` Linux，用于流片阶段挂载代工厂加密 BSIM-CMG PDK 过最终签核。
3. **BCH-512 ECC 蒙特卡洛验证：** 基于当前角点与逐层空间 BER 执行 10,000+ 码字误码仿真，检验 `SECDED` vs `BCH-4` vs `BCH-6` 的不可纠正率与芯片良率悬崖。

---

## 4. Phase 3：Tier-1.5 真实 AI 负载与物理误码故障注入验证（`4× Mac Studio M5 Ultra`）

### 4.1 为什么必须区分「硬件指标仿真」与「模型智力验证」？

- **硬件 PPA / 物理仿真（热、压降、带宽、时序）：不需要跑完整真实推理。** 仅需采集少量真实推理的访存/专家路由/激活 Trace 即可精准驱动物理与周期级模型，速度快 10,000 倍。
- **模型智力与容错验证（Q1/Q2/Q3 量化 + Via-ROM 物理 BER + BCH 残余错 bit）：必须跑真实推理！** 必须把量化打包与物理错 bit 掩码注入真实权重，在标准评测集（GSM8K / HumanEval / MMLU / 32K–128K 长上下文 / Skydive 5fps 视觉帧任务）上实测 Perplexity 与任务准确率，确保烧进 ROM 后模型不“变傻”。

### 4.2 `4× Mac Studio M5 Ultra + TB5 Full Mesh` 集群规格与拓扑

| 硬件维度 | 单台 M5 Ultra | 4 节点 Full Mesh 集群 | 工程意义 |
|---|---|---|---|
| **统一内存带宽** | **1.2 TB/s**（LPDDR5X-9600, 1024-bit） | **4.8 TB/s**（数据并行聚合） | 解码速度较 M3 Ultra 提升 +50%，Qwen4-35B MoE 单台 250–400+ tok/s，4 台破 1,000+ tok/s |
| **统一内存容量** | **256 GB**（最高可配 **512 GB**） | **1 TB**（顶配 **2 TB**） | 单机即可装下几乎所有 ROM 目标模型（8B–70B 及量化 671B）；集群可常驻 FP16 巨型参照模型 |
| **AI 矩阵算力** | 80 核 GPU（每核内置 **Neural Accelerators**） | 320 核 GPU + 144 核 CPU | 彻底补齐长上下文 Prefill、Skydive 视觉帧与轻量级敏感层 QAT 校准算力短板 |
| **节点互联** | 4 个独立 TB5 控制器（3 口互联 + 1 口外设） | **6 根认证 TB5 短线（≤0.8m–1m）全互联**，单台聚合 **160–240 Gbps** | 任意两台 1 跳直达；必须启用 **MLX Distributed TB5 RDMA（`jaccl`）**，严禁使用传统 TCP-over-TB 桥接 |

### 4.3 调度原则与云端 GPU 分工边界

由于单台片内内存带宽（`1.2 TB/s = 9,600 Gbps`）仍比跨机 TB5 聚合带宽（`160–240 Gbps`）快 **~40–60 倍**，必须严格按模型规模选择并行模式：

1. **80% 日常验证（单机装得下）→ 数据并行 / 扫参并行（效率 `~3.9×–4.0×`）：**
   - 4 台独立跑 4 组不同量化配方/温度角 BER 注错，或将评测集拆成 4 份并行，零跨机通信损耗。
2. **超大参照模型（单机装不下，>220GB / >450GB）→ TB5 RDMA + Pipeline Parallel `PP=4`（效率 `~3.3×–3.7×`）：**
   - 大 Batch 评测优先 `PP=4`；仅在强需求单条低延迟时使用 `TP=4`（效率 `~2.2×–2.8×`）。
3. **云端 GPU 分工（按小时租 `8×H200/B200`）：**
   - **本地 4× M5 Ultra：** 全部编译器探索、Bit-Exact 故障注入真实推理评测、长上下文与 Skydive 实测、轻量敏感层校准（零数据外泄、随时开跑）。
   - **云端 H200/B200：** 仅在 ROM-3D Studio 导出 `qat_constraints.json` 后，用于跑大规模全参数 QAT 反向传播训练，训完权重拉回本地集群验证。

---

## 5. Phase 4：开源 RTL 数字验证与 Makepad 一体化波形（Verilator + `wellen`）

### 5.1 Verilator 定位与单机/集群加速法则

- **工具选型：** **Verilator**（LGPL-3.0 / Artistic 2.0 完全开源免费，原生支持 macOS ARM64），将 Base Die 控制器、ROM 地址映射器、BCH-512 硬件解码器的 Verilog/SystemVerilog 编译为极致优化的多线程 C++ 程序，并可通过 **Rust FFI 直接嵌入 `ROM-3D Studio`**。
- **单机 vs 集群的硬边界：**
  - **单个 RTL 仿真进程只能单机多线程跑：** 每个硬件时钟周期仅需几十~几百纳秒，而 TB5 RDMA 延迟为 20–50 微秒（慢数百倍），跨机同步会直接拖垮单进程。单台 M5 Ultra（配 `--threads 4..12`）本身即可跑出 **几十 kHz ~ 上百 kHz**。
  - **多用例回归验证用 4× M5 Ultra 集群可获 `4.0×` 线性加速：** 144 个 CPU 核心同时开 16–24 路独立 Verilator 进程，并行轰炸几百组微架构参数 + 随机故障注入种子，8 小时回归压至 2 小时内。

### 5.2 一体化波形架构（告别外部 GTKWave/Verdi 切换）

| 波形域 | 底层数据来源 | 渲染引擎 | 工程效果 |
|---|---|---|---|
| **模拟波形**（SPICE 位线压摆、电源功耗） | `ngspice` / Rust MNA-200 | **Makepad GPU Scope / `DrawVector`** | 120 FPS 丝滑缩放、A/B 游标测 `Δt`/`ΔV`/`mV/ns` |
| **数字 RTL 波形**（`.fst`/`.vcd` 多 bit 总线与状态机） | Verilator → **Rust `wellen` crate**（Surfer 底层高速多线程索引库） | **Makepad GPU 自定义信号视图** | 毫秒级打开百 MB 波形，像素级抽稀，直接绘制方波、十六进制总线包络与状态机枚举 |
| **系统级 AI 进度**（TimeCursor） | 模型层调度器 | **Makepad `BottomDrawer`** | 与 3D 热图、SPICE 波形、RTL 波形共享统一时间轴游标联动 |

---

## 6. Phase 5：流片前 FPGA-in-the-Loop（HIL）混合闭环验证

### 6.1 核心认知边界：FPGA 验什么 vs 不验什么

- **FPGA 绝对测不出的东西：** Via-ROM 64nm 位线 RC、3D 堆叠热阻 `ΔT`、TSV 供电压降 `IR`、晶圆翘曲 `Bow`（FPGA 是现成商用工艺数字芯片）。
- **FPGA 不可替代的价值（50–100 MHz，比 Verilator 快 1,000–10,000×）：**
  1. **长周期真实负载微架构压测：** 几十秒跑完 10 亿个真实时钟周期，抓出软仿极难覆盖的 NoC 拥塞、KV-Cache 与 ROM 预取抢总线、BCH 流水线背压死锁。
  2. **「Mac 物理引擎 + FPGA 数字底片」实时混合闭环：**
     - FPGA 跑真实 Base Die 控制/ECC/ROM 控制器 RTL（外挂 HBM/DDR 模拟 ROM 内容），每毫秒将真实 Bank 命中分布、活跃翻转率、专家热点传回 Mac；
     - Mac 上的 `ROM-3D Studio` 毫秒级算出动态 `ΔT(t)`、`IR(t)` 与逐层 `raw_ber(t)`，**实时生成物理错 bit 掩码注回 FPGA 的 ROM 读出通道**，闭环验证连续突发帧下是否触发 ECC 队列阻塞或模型掉帧。

### 6.2 FPGA 选型、互联铁律与宿主机架构

1. **容量评估与两步走策略：**
   - **20–40 GB ROM 存储体：** 放 FPGA 板载 HBM / DDR5（不占逻辑门）。
   - **完整控制 + NoC + BCH-512 ECC：** 约 30–80 万 LUT（单卡轻松容纳）。
   - **16K MAC 阵列：** INT4/INT8（160–250 万 LUT）单颗巨型 FPGA（VU19P / VP1902）勉强装下；BF16/FP16 全展开（600–800 万 LUT，按 55% 利用率计）必须 2–4 颗顶级 FPGA。
   - **最优创业路线：**
     - **Step A（性价比主力，单卡几万~十几万）：** **1 张高端 HBM FPGA 单卡**（如 AMD Alveo V80 / Versal VPK180 / VU37P）装入 **100% 完整控制/ECC/NoC + 缩比 MAC（2K–4K MAC 或 1–2 个完整 Tile）**，50–100 MHz 无跨片烦恼，抓出 95% 系统级 Bug。
     - **Step B（Tape-out 前全规模联调）：** 按月租赁或采购商用多片原型机（**Synopsys HAPS / Cadence Protium / 思尔芯 S2C**），直接用其自动跨片切割工具与板级高速直连背板。
2. **多片互联铁律：**
   - **严禁使用 PCIe Switch 连接多张普通 FPGA 卡来跑同一颗芯片的跨片内部电路！** PCIe 微秒级转发延迟会把跨片逐周期同步拖垮至几 kHz（比单机 Verilator 还慢）。多片芯片内部跨片信号必须走 **板级超高密度差分直连 + 硬件 TDM**；PCIe Switch 仅负责 Host 灌激励与收日志。
3. **宿主机架构（为什么不用 macOS / Linux VM）：**
   - 商业 FPGA 工具（AMD Vivado/Vitis、Intel Quartus Pro）**不支持 macOS，且官方仅支持 `x86_64` Linux/Windows**。
   - 在 Apple Silicon Mac 上通过 Linux VM + Rosetta 2 转译跑大型 FPGA 综合极易遇到 GUI 闪退、AVX 兼容问题，且 **macOS 虚拟化不支持 PCIe 物理卡直通（VFIO）与 XRT 驱动**，无法做高吞吐 PCIe HIL。
   - **标准接法：** 旁边独立配 **1 台普通 `x86_64` Ubuntu Linux 工作站**（高频 CPU + 128–256GB 内存 + 标准 PCIe 插槽）原生跑 Vivado/XRT 并插 FPGA 卡，通过 **10GbE 局域网** 由 Mac 上的 `ROM-3D Studio` 远程驱动。

---

## 7. Phase 6 & 7：Tier-2 商业 Foundry 签核与回片 IC-in-the-Loop 数据飞轮

### 7.1 Tier-2 流片签核产物交接（Host 审批门控 + SHA-256 校验）

通过 `ROM-3D Studio`（`src/physics/tier2_signoff.rs`）一键生成 10 项带 `manifest.sha256` 校验的交付物，直接送入 `x86_64` Linux 商业签核环境：

1. `tier2_redhawk_seascape.py` — 可直接运行的 **Ansys RedHawk-SC Seascape** 3D-IC 热-电联合签核 Python 脚本
2. `power_map_3d.csv` — 3D 逐层空间功耗与 IR-drop 分布表
3. `tier2_hspice_bitline_tt_ss_ff.sp` — 含 `.SUBCKT rom_bitline_512` 的完整 PVT 位线 **HSPICE** 网表（挂载 Foundry 加密 PDK）
4. `tier2_calibre_3dic_drc.svrf` — 含 `LAYER`/`DENSITY` 规则的 **Siemens Calibre** 3D-IC/CMP 规则文件
5. `<model>_via_only_layout.json` — ROM 权重版图与 Via-Only 掩膜映射数据
6. `base_<mac>_mac_sched.asm` — 计算底片控制调度微码
7. `layer_phys_addr_map.json` — 大模型逐层到物理 ROM Bank/Die 地址映射表
8. `fpga_rtl_verify_vectors.json` — RTL（Verilator）与 FPGA 硬件验证激励向量
9. `ppa_yield_signoff_report.md` — 容量、带宽、功耗、热、良率与 BOM 签核报告
10. `qat_constraints.json` — 量化感知训练约束（送云端 GPU 执行 QAT）

### 7.2 首片回片后：IC-in-the-Loop（硅片数据飞轮）

当第一颗 **Via-ROM MPW 测试芯片** 或 **Base Die 样片** 回片后，测试板直接替换 Phase 5 的 FPGA 接入同一台 `x86_64` Linux 测试宿主机，并由 Mac 上的 `ROM-3D Studio` 实时接管：
- 采集真实硅片上的**片上温度传感器阵列、实测 Shmoo（Vdd–Fmax–BER 边界）、实测动态/静态功耗与真实 LLM 解码吞吐**；
- 自动与 Tier-0 / Tier-1 仿真预测做残差比对，反标更新物理引擎的校准系数（热阻、工艺偏差 σ、Suhir 翘曲系数）；
- 下一代大模型发布时，复用同一套经过真实硅片校准的编译系统，在不改计算底片的前提下直接编译生成新一代高良率 ROM 权重掩膜版本。

---

## 8. 创业团队分阶段基础设施投入总览

| 阶段 | 时间节点 | 推荐硬件与软件栈 | 主要解决的问题 |
|---|---|---|---|
| **Stage 0（当前）** | 架构探索与编译器原型期 | 单台 Apple Silicon Mac + `ROM-3D Studio v3.1` + 本地 Codex + `ngspice` | 多模型-物理协同探索、Tier-0/1 闭环、Tier-2 规范对齐 |
| **Stage 1** | 模型掉点验证 & 早期 RTL 期 | **`4× Mac Studio M5 Ultra`（256GB/512GB, 1.2TB/s）+ 6 根 TB5 短线 Full Mesh** + MLX RDMA + Verilator + `wellen` + 按需租云端 H200/B200 | 真实推理物理误码注入评测（`4×` 数据并行）、Verilator 144 核并发回归、云端按小时 QAT |
| **Stage 2** | 流片前 3–6 个月（Pre-Silicon） | 新增 **1 台 `x86_64` Ubuntu 工作站 + 1 张高端 HBM FPGA 单卡**（Alveo V80 / VPK180）+ 10GbE 连 Mac（全规模联调期按月租 HAPS/Protium） | 50–100 MHz 真实负载微架构排错、Mac 物理引擎↔FPGA 动态热-误码混合闭环、原生 Vivado/HSPICE/Calibre 签核 |
| **Stage 3** | MPW / 样片回片后（Post-Silicon） | 测试板接入现有 Linux 宿主机 ↔ `ROM-3D Studio` | **IC-in-the-Loop** 实测 Shmoo/热/BER 反标校准，沉淀公司核心硅片校准 IP |
