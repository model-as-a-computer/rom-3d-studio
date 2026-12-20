# Model–ROM 物理协同编译与 3D-IC Design Exploration 系统架构设计

> **文档定位**: 面向 `model-as-a-computer` 创业团队的核心软件与 IP 架构蓝图  
> **上游芯片规格依赖**: [ROM_3D_Embodied_AI_V2_Engineering_Whitepaper.md](file:///Users/ychen/home/model-as-a-computer/ROM_3D_Embodied_AI_V2_Engineering_Whitepaper.md) | [engineering_model_v2.py](file:///Users/ychen/home/model-as-a-computer/engineering_model_v2.py)  
> **开源底座调研对象**: `https://github.com/makepad/apps`（重点基于 `fab/` 下的精确 B-rep 内核、SDF 引擎、电子 EDA/布线/JIT-SPICE/声明式约束、有限元场求解器与 MCP AI Agent 会话框架，所有 Crate 名称与模块接口均已对照源码核实）

---

## 一、战略定位：为什么这套编译与 DSE 系统是公司的核心护城河？

在 3D-ROM 推理芯片路线中，**单颗硬件本身并不是最深壁垒，持续将新一代前沿模型自动“编译”为下一代 ROM 物理硅片的能力才是核心 IP**——其角色类似 NVIDIA 的 CUDA/TensorRT 与 Google 的 XLA，但向下穿透到了 **3D 互连布局、逐层 BEOL 金属密度、电容感放误码率、热阻耦合与光罩成本**。

系统必须实现一项根本解耦：
- **计算底片（`14nm 450 mm²` Compute Base Die）**：定义稳定的**硬件执行 ABI**（混合精度 GEMV/GEMM、`H128` 旋转、BCH-512 译码、GDN/QSA、Layer-0 异步 Engram 预取、分布式 3D I/O 协议），生命周期 **3–5 年**，跨代不重流片；
- **模型—ROM 协同编译器（ROM-CoDesign Compiler & DSE）**：每年/每代大模型升级时（如 Qwen4 → Qwen5 → Looped Student），在**不改计算底片**的前提下，以训练完成的模型和 Foundry/OSAT 工艺包（PDK/ADK）为输入，自动求解最优协同方案，一键产出 **6 大可签核交付物**：
  1. **ROM 权重物理版图数据**（流式层次化 OASIS/GDSII + Via-Only 编程层掩模数据 + 3D TSV/Bonding 坐标表）；
  2. **计算底片控制程序**（静态/半静态微码、DMA 描述符、QSA/Engram 异步预取调度表）；
  3. **每层物理地址映射**（连续紧凑无填充偏移表、首尾字节掩码、跨 16/24 Tile 专家分片表、UEP 分区映射）；
  4. **FPGA 与 RTL 验证向量**（周期级逻辑 Tick 激励、BCH/MAC 黄金数值对照包、真实路由 Trace 回放流）；
  5. **多物理场与商业预测账本**（逐层 BEOL 容量、2.4 TB/s 实际带宽、Skydive 连续视频流并发吞吐、功耗、局部热点温升、BER-ECC 整片良率与 NRE 全摊销成本）；
  6. **反向量化感知训练（QAT）约束规范**（逐层/逐通道位宽、Group 粒度、异常值保护清单、硬件友好的 `H128`/路由蒸馏损失权重与容错噪声注入分布）。

---

## 二、系统总体架构：双闭环协同优化 + 六层标准 IR

传统的“先训练模型 → 再量化 → 最后丢给后端画版图”是开环串行流程，在 3D-ROM 这种强物理约束系统（如 14nm BEOL Pitch、热-BER 耦合、TSV 分布、682 MB 对齐浪费）上必然失败。

本系统设计为 **“外环模型协同训练闭环 × 内环多物理场编译探索闭环”**，通过 **6 个版本化中间表示（IR）** 将 Python/GPU 模型世界与 Rust/Makepad 3D 物理世界解耦：

```mermaid
flowchart TB
    subgraph INPUTS["输入资产层"]
        M_IN["预训练/微调模型权重<br/>(Safetensors / Config / 校准集 / 真实路由 Trace)"]
        PDK["工艺与封装规则包<br/>(SMIC 14nm/28nm BEOL PDK + XMC/JCET ADK)"]
        REQ["声明式产品约束 (*.req.splash)<br/>(Skydive 5fps + 500t/s + ≤45W + ≤¥6K SoM)"]
    end

    subgraph OUTER["外环：模型—硬件协同搜索 (Python / PyTorch / GPU)"]
        S1["Stage 1: 敏感度与混合精度求解器<br/>Hessian / 激活异常值 / H128 旋转 / 路由蒸馏"]
        QAT_OUT["产物 6: QAT & 容错训练约束<br/>(逐层位宽 / UEP 敏感清单 / BER 噪声模型)"]
        S1 -.->|"反向指导 QAT / Looped 蒸馏"| QAT_OUT
        QAT_OUT -.->|"更新后权重回灌"| S1
    end

    subgraph IR_BUS["标准中间表示总线 (Versioned IR: Protobuf / JSON / Binary)"]
        IR1["ModelQuantIR<br/>(张量精度/分组/敏感度分级)"]
        IR2["ShardPlaceIR<br/>(跨Stack分片/紧凑偏移/热-UEP映射)"]
        IR3["EccLayoutIR<br/>(BCH-512/交织/分布式TSV岛/Via编程矩阵)"]
        IR4["ScheduleIR<br/>(底片微码/QSA重叠/L0 Engram预取)"]
    end

    subgraph INNER["内环：Rust 协同编译与 Makepad Fab 3D-IC DSE 引擎"]
        S2["Stage 2: 热—可靠度感知分片与紧凑排布<br/>消除 MoE 偏斜 & 682MB 对齐浪费"]
        S3["Stage 3: ECC / 交织 / 坏块补丁引擎<br/>BCH-512(t=4/6) + UEP + ECID Patch CAM"]
        S4["Stage 4: 3D-IC 物理布局与封装引擎<br/>(Makepad fab-elec-core/board/route/brep)"]
        S5["Stage 5: 多物理场快速代理求解器<br/>• fab-elec-simjit (JIT-SPICE 感放/BER)<br/>• fab-force (3D 堆叠热场/翘曲 FEM)<br/>• 周期级 Skydive+QSA 模拟器"]
        S6["Stage 6: 静态微码调度与验证向量生成器"]
        AGENT["AI Co-Design Agent (fab-ai MCP / RL)<br/>原子事务编辑 + fab-elec-req 自动裁判"]
    end

    subgraph OUTPUTS["六大核心签核交付物"]
        O1["1. ROM 版图数据<br/>(流式 OASIS/GDSII + Via Mask + TSV CSV)"]
        O2["2. 底片控制微码<br/>(DMA/调度二进制 + Prefetch 描述符)"]
        O3["3. 物理地址映射<br/>(偏移/字节掩码/ECID 补丁表模板)"]
        O4["4. FPGA & RTL 向量<br/>(Verilator/Vivado 激励 + 黄金数值)"]
        O5["5. 容量/带宽/功耗/热/良率/成本预测账本"]
        O6["3D 封装/散热器 STEP + 交互式 3D 工作台"]
    end

    M_IN --> S1
    S1 --> IR1 --> S2 --> IR2 --> S3 --> IR3 --> S4
    PDK --> S4 & S5
    REQ --> AGENT
    S4 --> S5 -->|"热点 ΔT / BER / 容量 / 时延反馈"| AGENT
    AGENT -->|"原子回滚/参数微调 (fab-model)"| S2 & S3 & S4
    IR2 & IR3 --> S6 --> IR4
    S4 --> O1 & O6
    IR4 --> O2 & O4
    IR2 & IR3 --> O3
    S5 --> O5
```

---

## 三、编译器六大核心阶段工程细化

### Stage 1：模型敏感度分析与混合精度前端（Python / GPU）
- **核心算法**：
  1. **三维敏感度画像**：基于真实具身/Skydive 校准集计算每个张量（以及单个专家、通道）的 **(a) Hessian 权重二阶敏感度**、**(b) 激活异常值峰值**（如 Qwen4 L0/L6/L7/L22 峰值 `9,920`）、**(c) 路由稳定性敏感度**（量化前后 Top-8 Expert ID 翻转率 $\text{KL}(p_{\text{router}} \| \hat{p}_{\text{router}})$）。
  2. **带物理约束的整数规划（ILP）位宽分配**：直接读取内环反馈的 **真实逐层 BEOL 可用容量 $C_{\text{avail}}$** 与 **目标吞吐上限 $B_{\text{tok,max}}$**，在满足 $\sum \text{Bytes}(w_i) \le C_{\text{avail}}$ 和 $\text{ActiveBytes} \le B_{\text{tok,max}}$ 下最小化加权任务损失（如自动求得 V2 的 `Q2: 36L W4 G64 + 4L W8 G32 + Dense W6 G32 + 50M BF16 = 20.77 GB`）。
  3. **反向生成 QAT 约束文件（交付物 6）**：输出 `qat_constraints.json`，显式指定：各层量化格式与 Group 大小、需插入 `H128` Hadamard 旋转的矩阵、路由蒸馏损失权重 $\lambda_{\text{router}}$，以及**从内环物理仿真反传的 Bit-Flip 噪声注入概率 $p_{\text{BER}}(\text{plane})$**（使模型在训练期就对最高密度平面的极低残余 LSB 误码具备天然鲁棒性！）。

### Stage 2：热—可靠度感知的权重分片与紧凑排布（Rust）
该阶段直接解决我们在 V1 复核中发现的三大物理瓶颈：
1. **消除 MoE 路由负载偏斜**：强制将每个 Routed Expert 的 `Gate/Up/Down` 矩阵按输出维度/归约维度均匀切分到全部 **4 Stack × 4/6 High（16 或 24 颗 ROM Tile）**，确保任意 Top-8 路由组合都能吃满 `2.4 TB/s` 总带宽（避免按 Stack 放整专家导致 $E[\max]=3.512$、带宽暴跌 19.3%）。
2. **消除 `682 MB` 矩阵末尾对齐浪费**：在每颗 Tile 内采用**连续紧凑位流地址空间（Continuous Packed Address Space）**，允许相邻专家矩阵共享同一个 8 ns / 9,600-bit 物理读取窗口，并为每个矩阵生成精确的 `{tile_id, bank_id, start_bit, len_bit, head_mask, tail_mask}` 描述符表（交付物 3）。
3. **热—UEP 物理错位投影（Thermal-Aware & UEP Placement）**：
   - 从内环 3D 热求解器（`fab-force`）读取底片投影热图 $\Delta T(x, y, z)$；
   - **硬约束**：所有 **Tier-0 极高敏感比特**（`FP16 Group Scale`、`BF16` 敏感层、Router/Indexer、权重的 Sign/MSB）**必须分配到**：(i) 低温投影区（底片 `128 MiB SRAM` 上方而非 `110 mm² MAC 阵列`正上方），且 (ii) 位于最宽间距/最大 $\Delta C$ 裕量的金属平面；
   - 普通专家权重的 LSB 分配至高温区和高密度细间距平面。

### Stage 3：ECC 编码、物理列交织与坏块补丁引擎（Rust）
- **分组与码字封装**：支持 `SECDED-G32 (272+10)`、`BCH-512 (512+40, t=4)`（V2 主推，仅 `7.81%` 开销即把 BER 容忍度放宽 1,000× 至 `1e-5`）与 `BCH-512 (512+60, t=6)`（扛住 `1e-4`）可插拔切换。
- **物理位交织（Bit Interleaving）**：在同一物理字线内，将同一个 BCH 码字的相邻比特打散映射到间隔 $\ge 4$ 列的金属位线上，把邻列电容串扰引发的连续 2–4 bit 突发误码打散成不同码字中的 1-bit 单错，使 `BCH(t=4)` 的抗突发能力放大 4 倍。
- **晶圆产测与坏块补丁协同**：
  - 编译期为每颗 ROM Tile 的每个 Bank 预先计算 **黄金 BIST CRC32/SHA256 签名**，供 KGD 晶圆产测比对；
  - 输出标准化 **ECID → Patch CAM** 补丁表格式：量产测试机筛出单颗 Die 的永久物理坏地址后，工具链自动从编译产物提取正确权重写入该模组外部 Flash；芯片开机时自动加载进底片 `2 MiB` Patch CAM，实现零周期硬件旁路修复，**免除每颗 ROM Die 的昂贵片内 eFuse/OTP**。

### Stage 4：层次化 ROM 物理版图与 3D 互连编译器（Rust + Makepad `fab-elec` / 流式 OASIS）
- **统一基底光罩约束（Shared Base Mask Enforcement）**：强制全 16/24 颗 ROM Tile 使用完全相同的 **FEOL + 分布式 TSV 岛 + 10 µm Bonding Pad + 金属网格基底版图**，仅在编程层（优先 **Via-Only 单通孔编程层**）生成差异化图案，并自动校验正反面镜像（`mirror_x`）与跨层 TSV 对准。
- **两级几何分离策略（避免 CAD 内存爆炸！）**：
  - **宏观与中观级（Die / Stack / Bank / 分布式 TSV 岛 / 38,400 焊盘 / RDL / 封装与散热器，数量级 $10^4\text{–}10^6$ 图元）**：完整交由 **Makepad `fab/*`** 负责参数化建模、交互式 3D 探索、布线、预检 DRC 与 STEP 导出；
  - **微观 Bit-Cell 级（`184–318 Gbit` 权重阵列的 $10^{11}$ 个金属/通孔几何体）**：绝不加载进 3D B-rep 内存，而是由专用 **Rust 流式层次化 OASIS/GDSII 后端**（利用 Cell 模板 + 稀疏 Via 编程位图分块流式写出 `.oas` 文件），再对接 Foundry 黄金签核工具（Calibre 3DSTACK / StarRC）完成最终 Tape-out DRC/LVS。

### Stage 5：多物理场快速代理求解器（毫秒级内环反馈）
使 DSE 和 AI Agent 能在 **秒级** 完成一次“改量化/改堆叠/改 TSV 分布 → 全物理指标重评”：
1. **电路/BER 代理引擎**（基于 `fab-elec-sim` + `fab-elec-simjit`）：对代表性 `16×16 / 32×32` 3D-METRO 位线+感放+邻列耦合电容子电路跑 JIT-SPICE 蒙特卡洛瞬态仿真，拟合出当前 BEOL Pitch、$V_{DD}$、温度 $T$ 下的 $\Delta V_{\text{sense}}$、原始 BER 与读出能耗 `pJ/bit`。
2. **3D 热场与翘曲代理引擎**（基于 `fab-force` 体素多重网格 CG 求解器）：输入底片功率分布图与 4H/6H 各层 BEOL 有效热导率，求解三维稳态/瞬态温度场 $T(x,y,z)$ 与减薄硅片热应力翘曲，将热点 $\Delta T$ 直接回喂 Stage 2 和电路代理引擎（实现**真正的电—热—BER 耦合闭环**！）。
3. **周期级系统吞吐与成本引擎**（Rust 移植并扩展 [engineering_model_v2.py](file:///Users/ychen/home/model-as-a-computer/engineering_model_v2.py)）：输入真实 Qwen4 MoE 路由 Trace + Skydive `2–5 fps` 连续视频流 + QSA `19.4%` 真实重叠 + Layer-0 Engram 预取模型，输出端到端 `t/s`、`P99` 延迟、整板功耗、良率与二维全生命周期成本。

### Stage 6：静态调度微码与 FPGA/RTL 验证向量发射器（Rust）
- **计算底片控制程序（交付物 2）**：将 40 层执行图静态编译为硬件指令流与 DMA 链，自动插入：
  - 10 层 QSA 期间的确定性权重预取（`O_proj + Shared Expert + Router`）；
  - **Layer 0 起始处的 Layer-2 Engram 16 路异步预取指令**；
  - Skydive 连续视频帧 Prefill 与 `Batch=1~4` 并行安全探针的细粒度抢占/交错时间片。
- **验证向量发射器（交付物 4）**：自动导出 (a) FPGA 控制器逻辑 Tick 地址描述符（如单 Token 精确 1,002 条访存记录）、(b) 注入指定物理 BER 位图的 BCH-512 硬件纠错激励、(c) 抽样层真实权重/激活/FP32 累加黄金张量，供 Verilator/Vivado 回归测试做到 **Bit-Exact 对齐**。

---

## 四、如何深度 Leverage `github.com/makepad/apps` 中的 3D CAD 与电子设计库

通过对 `https://github.com/makepad/apps` 源码树的逐一核查，我们发现其核心应用 **`fab/`** 远不只是普通 3D 建模软件——它是一套纯 Rust、GPU 加速、内置**精确 B-rep 内核 + 纳米级电子 EDA/布线/DRC + JIT-SPICE 仿真 + 体素有限元求解器 + 声明式自检约束 + 原生 MCP AI Agent 会话**的工程底座，与我们的 3D-ROM DSE 平台具有极高契合度。

### 4.1 `makepad/apps` 核心 Crate 复用映射总表（全部核实自源码）

| `makepad/apps` 真实 Crate（路径） | 源码已验证的核心能力 | 在 3D-ROM 编译与 DSE 系统中的精确复用方式 | 复用模式 |
| :--- | :--- | :--- | :--- |
| **`fab-model`** (`fab/model`) + **`makepad-model-script`** (`engine/model_script`) | 参数化 Splash 脚本文档；乐观并发原子事务 `FabModel::apply`；仅在构建通过时提交，自带 Undo 日志 | **DSE 单一事实来源（SSOT）**：将 450 mm² 底片 + 4×4H ROM 堆叠 + 散热器 + 参数表存为一份参数化 Splash 项目；人类与 AI Agent 通过原子事务修改参数，失败自动回滚 | **直接复用** |
| **`fab-elec-req`** (`fab/elec/req`) + **`fab-elec-proofbar`** | 声明式自检需求文档 `*.req.splash`（`require / waive`），对照测量 `Facts` 实时判定 `pass / fail / unknown / waived`（`unknown` 永不判过） | **Gate 0 & Tape-out 自动签核裁判机**：把容量、BER、500 t/s、Skydive 5fps、热温升、10K 全摊销成本全部写成 `*.req.splash`，UI 顶部实时红绿灯 + CI 硬门控 | **直接复用 + 扩展 `Facts`** |
| **`fab-elec-core`** (`fab/elec/core`) | **整数纳米 (`nm`) 坐标几何 `geom`**；基于 `i_overlay` 的带孔规范多边形布尔/偏置 `PolySet`；静态+动态混合 R-tree `Index<T>`；共享精确间距引擎 `clearance`；跨单元标识 `Sel / FeatureRef` | **3D-IC 物理几何内核**：直接以整数 `nm` 精确表达 95 mm² Tile、TSV Keep-Out Zone、10 µm Bonding Pad、芯片边界 `760 µm` 裕量、分布式 TSV 岛与金属层 Keep-Out 布尔运算和高速 R-tree 碰撞检索 | **直接复用** |
| **`fab-elec-design`** (`fab/elec/design`) + **`fab-elec-board`** (`fab/elec/board`) | 多 Unit `Design` 模型（每单元独立网表/板层/DRC，单元间通过 `links` 和 `sysnets` 联通）；`mirror_x` 背面镜像；基于 `generation` 的增量变更检测 | **多裸片 3D 堆叠拓扑模型**：把计算底片 + 16/24 颗 ROM Tile 建模为多个 linked `Unit`；自动校验跨 4H/6H 层的 `38,400` 根垂直数据通孔连通性（`sysnets`）、背面镜像对准（`mirror_x`）和芯片级 3D-ERC/DRC 预检 | **直接复用 + 定制 3D-IC 规则集** |
| **`fab-elec-route`** (`fab/elec/route`) | 增量式 `RBase + World` 事务层；Placer、Legaliser、Grid Autorouter、实时交互手势 `RouteProposal` 与后台 Worker 通道 | **分布式 TSV 岛合法化与底片 RDL/电源布线探索**：复用 `legaliser` 和 `World` 增量验证引擎自动排布 16–32 个分布式 TSV 岛并避让 Bank/感放区；探索计算底片顶层 RDL 与封装基板扇出布线 | **核心复用 + 替换局部布线权重** |
| **`fab-elec-sim`** (`fab/elec/sim`) + **`fab-elec-simjit`** (`fab/elec/simjit`) | 电荷形式改进节点分析（MNA）；SPICE 网表解析；**Schur 补求解器**（少量有源晶体管叠加在已分解的线性稀疏网络上）；`relax_backend` 将固定稀疏 LU 序列 **JIT 编译为原生 `aarch64/x86_64` 机器码** | **3D-METRO 阵列的毫秒级代理电路仿真器**：Metal ROM 正是“99% 线性寄生 RC 电容网络 + 少量 StrongARM 感放晶体管”，与 Schur 补 + JIT LU 架构天作之合！支持在 DSE 内环毫秒级扫参 $\Delta V_{\text{sense}}$、串扰、BER 与 `pJ/bit` | **直接复用（核心杀手锏！）** |
| **`fab-force`** (`fab/force`) + **`fab-optimise`** (`fab/optimise`) | 基于距离场的 3D 体素网格 `grid`；三线性六面体有限元 `element`；**`f64` 多重网格预处理共轭梯度（Multigrid-CG）求解器**；线性弹性应力/屈曲；表面云图渲染与射线拾取 `display` | **3D 堆叠热—力学联合场求解器**：(1) 复用 `grid + Multigrid-CG` 架构增加标量热传导刚度矩阵，求解 4H/6H 异构 BEOL 垂直热阻与 MAC 局部热点 $\Delta T(x,y,z)$；(2) 直接复用弹性求解器评估 `450 mm²` 底片 + 减薄 `40 µm` 硅片堆叠的热机械翘曲（Warpage）与 TSV 应力 | **复用求解器骨架 + 新增热传导模块** |
| **`makepad-csg-brep`** (`fab/brep/upstream/kernel` = `solidcore`) + **`makepad-csg-brep-model`** + **`makepad-csg-brep-step`** | Apache-2.0 精确 B-rep 实体建模内核（NURBS、扫掠、倒角、布尔）；防 Panic 守护 `guard`；水密三角化 `tess`；**工业标准 STEP/IGES 读写** | **3D 封装与具身 SoM 机电协同 CAD**：精确构建 `450 mm²` FCBGA 封装体、4×4H ROM 叠层实体、均热板/微通道冷板、机器人本体安装结构件，一键导出 **STEP 文件** 交付 XMC/JCET 封装厂和机器人 OEM 做结构干涉检查 | **直接复用** |
| **`fab-elec-mech`** (`fab/elec/mech`) | 电子—机械协同契约（`BoardMech`, `case_checks`, `assembly_plan`, `board_mass`） | **具身 SoM 整板机电检查**：自动校验散热器净空、3×MIPI/PCIe 连接器干涉、整机重量重心（对人形机器人头部/躯干配重至关重要）与装配工艺顺序 | **直接复用** |
| **`fab-sdf-engine`** + **`fab-sdf-tiles`** + **`makepad-stage-motion3d`** | CPU/GPU 位精确 SDF 场求值；由粗到细的 GPU 分块光线追踪 + G-buffer 渲染与拾取 `pick`；Three.js 级 3D 场景图 | **实时 60 FPS 3D-IC 物理透视与多场叠加视口**：支持对 4×4H 叠层做任意 Z 轴剖切，实时在 3D 实体上叠加 **热力云图、专家激活流量热图、BER 风险场、分布式 TSV 走廊**，点击任意 Bank 直接反查对应 Qwen4 层/专家 ID！ | **直接复用** |
| **`fab-elec-view`** (`fab/elec/view`) + **`libs/explore_kit`** + **`libs/graph_layout`** | 不可变 `DesignSnapshot`、全局 `Focus` 联动、时间游标 **`TimeCursor`**；平滑 `hop/pan_fling/wheel_zoom` 大画布飞行导航；确定性分层 DAG 布局 | **四视图同步联动 DSE 工作台**：(1) 模型 DAG 视图（`graph_layout` 画 40 层 GDN/QSA/MoE）；(2) 2D 纳米级 Floorplan/TSV 视图（`explore_kit` 丝滑缩放）；(3) 3D 堆叠热/封装视图；(4) 周期级 **`TimeCursor` 时序波形视图**（拖动时间游标同步高亮当前激活的专家所在 ROM Bank 与功耗峰值！） | **直接复用** |
| **`fab-ai`** (`fab/ai`) + **`libs/product_tools`** | 统一的工具清单驱动应用内对话、外部 Agent（**内置 `makepad-remote mcp <pid>` MCP 接口**）与无头 `Session`；全部编辑为结构化源码拼接 | **自动化三轴 Co-Design Agent 底座**：让外部大语言模型（Codex/Antigravity）或强化学习优化器直接通过 **Headless Session / MCP** 驱动整个 DSE 闭环，自动执行“调参数 → 跑仿真 → 看 `fab-elec-req` 裁判 → 失败回滚 → 收敛帕累托最优” | **直接复用** |

---

### 4.2 五个高价值集成落地示例（具体到代码与数据流级别）

#### 集成 1：用 `fab-elec-req` 编写可执行的芯片签核契约（`qwen4_4h_v2.req.splash`）

复用 `fab/elec/req` 的零分配声明式评判机制，将 V2 白皮书全部核心红线固化为机器可自动裁判的活契约（一旦修改任何 BEOL Pitch、键合费、位宽或 MAC 规模，工作台顶部 `proofbar` 与 CI 毫秒级刷新所有条目状态）：

```splash
// qwen4_4h_v2.req.splash —— 3D-ROM 芯片协同设计实时签核契约
require("4H 净容量装下 QAT-4.5b + 视觉/词表", rom.net_capacity_gb,        {min: 22.20})
require("单颗 ROM Tile 边界裕量 >= 200um",    pkg.base_edge_margin_um,    {min: 200})
require("BCH-512(t=4) 整片零误码良率 >= 99%",  ecc.whole_chip_yield_pct,   {min: 99.0})
require("32K 单路解码吞吐 >= 500 t/s",        sim.decode_32k_tps,         {min: 500})
require("Skydive 5fps×256 并发解码 >= 500",   sim.skydive_5fps_dec_tps,   {min: 500})
require("1K 视觉 Prefill TTFT <= 400ms",      sim.prefill_1k_ttft_ms,     {max: 400})
require("高敏感 Scale 平面热点温升 <= 6°C",    thermal.scale_plane_dt_c,   {max: 6.0})
require("Skydive 满载芯片功耗 <= 30W",        power.skydive_5fps_chip_w,  {max: 30.0})
require("10K 销量全摊销具身 SoM <= ¥6,000",   econ.som_10k_allin_rmb,     {max: 6000})
require("3D 跨层网表 ERC/DRC 零报错",          checks(@erc3d).errors,    {max: 0})
```

#### 集成 2：用 `fab-elec-sim` + `fab-elec-simjit` 加速 3D-METRO 电容感放蒙特卡洛扫参

- **痛点**：传统 Spectre 跑一次带 1,000 次工艺失配蒙特卡洛（PVT + Dummy Fill 寄生扰动）的 3D-METRO 子阵列需数十分钟，无法嵌入秒级 DSE 内环。
- **解法**：利用 `fab-elec-sim` 的 `spice` 解析器导入提取好的 `16×16` Metal ROM 寄生 RC 网表，利用 `schur` 模块将 99% 无源金属电容电阻阵一次分解，再通过 `fab-elec-simjit`（`CompiledLu`）将求解循环 JIT 编译为原生 ARM64/x86 机器码。
- **收益**：在 Mac/Linux 开发机上可在 **百毫秒级** 完成一组 `(Pitch, Vdd, T, 邻列 Pattern)` 下的感放 $\Delta V_{\text{sense}}$ 分布与原始 BER 估计，实时指导 Stage 3 的 `BCH-512` 与 UEP 参数选择（最终流片前仍由 Foundry Spectre 黄金校验）。

#### 集成 3：扩展 `fab-force` 体素多重网格求解器实现“电—热—权重布局”联动

`fab-force` 已自带 `grid`（体素网格）+ `element`（六面体单元）+ `solve`（`f64` 多重网格预处理 CG）+ `display`（GPU 表面云图与射线拾取）。
- **轻量改造**：新增一个 `thermal` 模块（仅需将 3-DOF 弹性单元刚度矩阵 $K_e \in \mathbb{R}^{24\times 24}$ 替换为 1-DOF 标量热传导单元矩阵 $K_e^{\text{th}} \in \mathbb{R}^{8\times 8}$，直接复用现有 `Multigrid-CG` 求解器与边界条件框架！），按各层真实各向异性热导率填充体素：
  - 减薄硅片层（$40\,\mu\text{m}$）：$k_{\text{Si}} \approx 130\,\text{W/m}\cdot\text{K}$
  - 14nm BEOL 介质层（$8\,\mu\text{m}$）：$k_{\text{BEOL}} \approx 1.2\,\text{W/m}\cdot\text{K}$
  - 分布式铜 TSV 岛区域：$k_{\text{TSV,z}} \approx 40\text{–}80\,\text{W/m}\cdot\text{K}$（形成垂直导热柱！）
- **闭环价值**：求解出每一层 ROM Tile 的温度分布 $T(x,y,z)$ 后，不仅可在 Makepad 3D 视口中实时着色检查，还直接把热图传回 Stage 2，**自动把高敏感 Scale/BF16 权重迁出 MAC 热点上方**，同时把温度场导入 `fab-force` 原生线性弹性模块直接算出堆叠硅片的热失配翘曲量！

#### 集成 4：用 `fab-elec-view` 的 `TimeCursor` 打造“跨层时间同步”调试器

传统 EDA 只有静态版图视图，传统 AI 性能工具（如 Nsight）只有软件 Timeline。借助 `fab-elec-view` 的全局 `Focus` 和 `TimeCursor` 广播机制，我们可以做成极具震撼力的**四视图实时联动调试台**：
- 当用户在底部 **Token 时间轴（`TimeCursor`）** 拖动到某一个 QSA 层或 Layer-2 Engram 预取时刻时：
  1. **左侧 DAG 视图（`libs/graph_layout`）** 自动高亮当前执行的 Transformer 子图与选中的 8 个 Expert ID；
  2. **中间 3D 叠层视口（`fab-sdf-tiles` / `motion3d`）** 实时点亮 16 颗 ROM Tile 中正在并发读出的物理 Bank 与对应垂直 TSV 通道，并显示瞬时热/功耗脉动；
  3. **右侧 2D 纳米级 Floorplan（`fab-elec-core` + `explore_kit`）** 自动 `hop` 飞到该 Bank 的分布式 TSV 岛与紧凑地址偏移区间；
  4. **顶部 `proofbar`（`fab-elec-req`）** 实时显示该时刻是否满足 `P99 ≤ 50 ms` 和 `≤ 30 W` 约束。

#### 集成 5：通过 `fab-ai` 的 `makepad-remote mcp` 接入自动化三轴 Co-Design Agent

`fab-ai` 的设计天然面向 AI Agent 协同工作：所有操作均暴露为结构化工具（而非脆弱的 GUI 点击），支持无头模式（`Session`）和原生 MCP 协议，且每次修改都是结构化源码拼接并经原子事务验证。
- 我们可以直接挂载一个 **Co-Design 优化 Agent**：
  - **外层探索**：调用 `dse.set_quant`、`dse.set_stack(3H/4H/6H)`、`dse.set_tsv_islands`、`dse.set_mac_count`；
  - **自动评估**：调用 `dse.run_all_solvers()` → 返回 `fab-elec-req` 的逐项 `pass/fail` 报告与帕累托目标函数（`Cost × Power / Effective_TPS`）；
  - **结果固化**：只有全部 `require(...)` 通过的方案才被提交到版本库并一键生成全套 6 大下游交付物。

---

### 4.3 必须守住的工程边界：什么该用 Makepad Fab，什么绝不硬塞进去？

为了保证系统既能快速落地又能通过芯片流片签核，必须清晰划定技术边界：

| 层次 | 负责引擎 | 原因与边界说明 |
| :--- | :--- | :--- |
| **模型敏感度 / QAT / 蒸馏训练** | **Python + PyTorch + Triton + vLLM** | GPU 算子生态不可替代，通过版本化 `ModelQuantIR` 与 Rust DSE 解耦 |
| **3D-IC 参数化探索、多物理场代理仿真、热/翘曲 FEM、Floorplan/TSV/RDL 布局、3D 机电 STEP、四视图交互 UI、MCP Agent 闭环** | **Rust + `makepad/apps` (`fab/*`)** | **最高杠杆区！** 直接复用 70% 现成高精度 Rust 工程底座，获得 60 FPS GPU 交互与毫秒级内存零拷贝迭代体验 |
| **亿级 Bit-Cell 权重流式版图输出** | **专用 Rust 流式 OASIS/GDSII 后端（或 KLayout C++ `db`）** | `184–318 Gbit` 权重对应 $10^{11}$ 级微观几何体，**绝不能放进 B-rep 或 PCB 对象树**；必须采用模板 Cell 实例化 + 位图流式生成 `.oas` 编程掩模层 |
| **最终流片黄金签核（Golden Signoff）** | **Foundry 授权 EDA（Calibre 3DSTACK / StarRC / Spectre / Ansys Q3D）** | `fab-elec-simjit` 和 `fab-force` 用于 DSE 阶段百倍加速收敛；最终 14nm Tape-out 必须通过 SMIC/XMC/JCET 官方 Signoff Deck 验收 |
| **RTL 综合与 FPGA 实现** | **SystemVerilog / Chisel + Verilator + Vivado** | 由编译器 Stage 6 导出微码二进制、地址映射 ROM 表与黄金激励向量自动驱动回归测试 |

---

## 五、软件仓库蓝图与 6 个月分阶段落地路线

### 5.1 推荐混合仓库目录结构（可直接落地于 `/Users/ychen/home/model-as-a-computer/`）

```text
model-as-a-computer/
├── ir/                                  # 跨语言标准 IR 定义 (Protobuf / JSON Schema)
│   ├── model_quant.proto                # ModelQuantIR + QAT 约束规范
│   ├── shard_place.proto                # ShardPlaceIR + 紧凑地址映射 + UEP 分区
│   ├── rom_physical.proto               # EccLayoutIR + BEOL PDK + TSV 坐标 + ECID 补丁
│   └── schedule.proto                   # ScheduleIR + 底片微码 + FPGA Tick 向量
├── python/                              # 外环：模型分析、QAT 与路由采集 (PyTorch / vLLM)
│   ├── sensitivity_scan.py              # Hessian / 异常值 / 路由翻转率扫描
│   ├── mixed_prec_ilp.py                # 带物理容量/带宽约束的 ILP 位宽求解器
│   ├── qat_trainer/                     # QAT + H128 + 路由蒸馏 + BER 噪声注入训练
│   └── trace_capture/                   # vLLM 真实 MoE 路由 + Skydive 视频流 Trace 采集
├── rust/                                # 内环：核心编译器 + Makepad Fab 3D-IC DSE 工作台
│   ├── crates/
│   │   ├── rom_ir/                      # Rust 强类型 IR 与序列化
│   │   ├── rom_compiler/                # Stage 2/3/6: 跨Tile分片、紧凑打包、BCH-512、交织、微码生成
│   │   ├── rom_oasis_emitter/           # Stage 4 微观后端: 流式 OASIS/GDSII Via-Only 掩模生成器
│   │   ├── rom_sim_cycle/               # 周期级模拟器 (QSA 19%重叠 + L0 Engram预取 + Skydive 视频流)
│   │   ├── rom_thermal_fem/             # 复用 fab-force 体素 Multigrid-CG 的 3D-IC 热—翘曲求解器
│   │   ├── rom_cell_spice/              # 复用 fab-elec-sim/simjit 的 3D-METRO 感放蒙特卡洛代理
│   │   ├── rom_floorplan_3d/            # 复用 fab-elec-core/board/design/route 的 3D TSV/Bonding 引擎
│   │   ├── rom_pkg_cad/                 # 复用 makepad-csg-brep-model/step + fab-elec-mech 的封装/冷板 CAD
│   │   └── rom_dse_agent/               # 复用 fab-ai (MCP) + fab-elec-req 的自动协同探索 Agent
│   └── app/
│       └── rom_studio/                  # 基于 Makepad + fab-elec-view/sdf-tiles/explore-kit 的四视图 GPU 工作台
├── rules/                               # 工艺包、封装规则与声明式签核契约
│   ├── smic_14nm_beol.toml              # 逐层 M1..M13 Pitch / 厚度 / Dummy Fill 参数
│   ├── xmc_jcet_d2w.toml                # 10µm Bonding / 20µm TSV KOZ / 阶梯报价参数
│   └── qwen4_4h_v2.req.splash           # fab-elec-req 声明式签核红线文件
└── verification/                        # 自动生成的验证交付物与黄金回归测试
    ├── fpga_vectors/
    ├── rtl_testbench/
    └── signoff_reports/
```

### 5.2 六个月三阶段落地路线（紧贴 V2 白皮书 Gate 0 → Phase-1B）

| 阶段 | 周期 | 投入人力 | 核心工程交付 | 关键验收指标 |
| :--- | :---: | :---: | :--- | :--- |
| **M1：无头编译内核 + 声明式 DSE（对齐 Gate 0）** | 第 1–6 周 | 4–5 人（2 Rust + 2 算法/编译器 + 1 封装） | 1. 跑通 `python/sensitivity_scan` → `rom_compiler`（紧凑排布 + BCH-512 + UEP）→ `rom_sim_cycle`（Skydive 视频流 + 真实 Qwen4 Trace）全链路；<br>2. 接入 `fab-elec-core` + `fab-elec-req` 跑通 `qwen4_4h_v2.req.splash` 自动裁判；<br>3. 导出第一批真实 FPGA 访存描述符与 `4H vs 6H` 帕累托报告。 | 与 [engineering_model_v2.py](file:///Users/ychen/home/model-as-a-computer/engineering_model_v2.py) 数值 `100%` 回归一致；可在 10 秒内重评任意 SMIC PDK 与键合报价。 |
| **M2：Makepad 3D 多物理场工作台 + JIT-SPICE/热闭环** | 第 7–14 周 | 6–8 人（增加 2 图形/CAD + 1 模拟电路） | 1. 集成 `fab-force` 3D 热传导/翘曲求解器与 `fab-elec-simjit` 3D-METRO 感放蒙特卡洛代理；<br>2. 上线 `rom_studio` 四视图联动工作台（3D 叠层热/流量透视 + 2D 纳米级 TSV 布局 + 模型 DAG + `TimeCursor`）；<br>3. 用 `makepad-csg-brep-step` 导出完整 4×4H 封装与散热器 STEP 交 XMC/JCET 评审；<br>4. 接入 `fab-ai` MCP 接口，跑通自动化 Co-Design Agent 闭环。 | 3D-METRO 代理仿真误差与 Spectre 偏差 `<15%`；热-UEP 自动排布将高敏感平面温升降至 `≤6 °C`；对外投资人/OEM 可现场 60 FPS 交互演示。 |
| **M3：流式 OASIS 版图后端 + 产测补丁闭环（对齐 MPW & FPGA 冻结）** | 第 15–24 周 | 8–10 人（增加 2 物理设计/EDA） | 1. 完成 `rom_oasis_emitter` 流式层次化 OASIS/Via-Only 掩模生成器，通过 KLayout/Calibre 对接 SMIC 14nm 4–9 mm² MPW 测试片；<br>2. 完善 `ECID → Flash Patch CAM` 产测软件工具链与 BIST 黄金签名比对；<br>3. 完整输出 RTL/FPGA 黄金向量，打通“输入 Qwen4-QAT 权重 → 自动生成测试片版图 + FPGA 比特流运行程序”的端到端一键流水线。 | MPW 测试片版图 100% 通过 Foundry DRC/LVS；FPGA 控制器 + MAC 切片与 PyTorch 参考输出逐位对齐（Bit-Exact）。 |

---

## 六、总结：为什么“Model–ROM 编译器 + Makepad Fab 底座”是一次降维打击？

1. **避免从零造轮子**：传统芯片创业公司想自研 3D-IC 协同探索工具，光是写整数 `nm` 几何内核、多单元跨层网表、增量布线/合法化、JIT-SPICE 稀疏矩阵求解器、体素多重网格 FEM、精确 B-rep STEP 导出和跨平台 GPU 60 FPS UI，就需要 30+ 资深 EDA 工程师干 3 年。`github.com/makepad/apps`（MIT / Apache-2.0）已把这些最硬的底层 Rust 轮子做成开源模块化 Crate，使小而精的创业团队能在 **3–6 个月内** 跑出兼具**硬核物理仿真精度**与**极强交互可视化冲击力**的专属 3D-IC Co-Design Studio。
2. **形成可复利的飞轮 IP**：芯片的物理计算底片 3–5 年稳定不变，而这套编译与 DSE 系统会在每一代模型迭代（Qwen4 → Qwen5 → Looped Student）、每一次 MPW 硅片实测校准（不断把真实 BER、热阻、寄生电容回灌进代理模型）中持续进化——最终沉淀为**竞争对手即便抄走封装形态也无法在短期内复制的软硬协同核心壁垒**。
