# 完整 ChatGPT 会话原文存档：查询RK1822工艺流片地（14nm 3D-ROM 具身智能推理芯片推演全记录）

- **来源链接**: https://chatgpt.com/share/6b261dc6-96f0-83e8-81dc-fe6c160673cd
- **抓取时间**: 2026-12-19
- **消息总数**: 123 条（61 轮完整问答，总字符数约 390,759）
- **说明**: 已按真实对话时间顺序完整还原（含虚拟滚动区域全部历史消息），保留原文全部内容与数据表格。

## 目录（全部对话轮次索引）

- [Turn 01](#turn-01): 查一下rockchip 的1822是什么工艺，在哪里流片的 *(回复 729 字)*
- [Turn 02](#turn-02): 中国大陆厂家可以使用台湾founder的22nm工艺吗 *(回复 799 字)*
- [Turn 03](#turn-03): 继续 *(回复 2,030 字)*
- [Turn 04](#turn-04): 查一下，尤其是这种memory stacking package *(回复 4,493 字)*
- [Turn 05](#turn-05): 好 *(回复 4,468 字)*
- [Turn 06](#turn-06): 现在调研一下我的理解是，愿意接受 mask ROM，就是比较极致的愿意用通用性换速度、能效和成本，但 ROM 其实面积成本挺高的 关于自动化 *(回复 13,024 字)*
- [Turn 07](#turn-07): 这思想如何在FPGA验证，ROM也可以stacking 吗 *(回复 7,441 字)*
- [Turn 08](#turn-08): ROM可以通过容量换redudancy啊 *(回复 4,342 字)*
- [Turn 09](#turn-09): ROM需要什么工艺，stacking 的复杂度是不是长电可以handle *(回复 5,939 字)*
- [Turn 10](#turn-10): ROM也可以换 *(回复 1,060 字)*
- [Turn 11](#turn-11): 我是说ROM本身就有mask流程，在这个产品生命周期内我可以换ROM也就是更新权重 *(回复 3,871 字)*
- [Turn 12](#turn-12): 例如模型规模也就是权重规模基本是固定的，比如qwen 3.5 3.8 都有27B，27B上每年模型性能都在提升，或者每年我都可以蒸馏fron *(回复 4,504 字)*
- [Turn 13](#turn-13): 写一个详细的报告给我 *(回复 542 字)*
- [Turn 14](#turn-14): 报告完全没有capture 我们所有的讨论，太简单了，国内有哪些可以做这种高密度ROM的厂家？ *(回复 6,216 字)*
- [Turn 15](#turn-15): 继续 *(回复 7,022 字)*
- [Turn 16](#turn-16): ROM tile 分别bonding不行吗，ROM之间又不需要connection *(回复 6,102 字)*
- [Turn 17](#turn-17): 按照这个思路重写报告 *(回复 623 字)*
- [Turn 18](#turn-18): 你这个更像是简报，忽略了讨论的过程，要像写论文一样包括详细的论证过程，数据支持 *(回复 1,146 字)*
- [Turn 19](#turn-19): LORA RAM需要stacking吗 *(回复 4,710 字)*
- [Turn 20](#turn-20): 重新梳理一下本文的逻辑论证和思路 / 改成html *(回复 639 字)*
- [Turn 21](#turn-21): print as pdf *(回复 235 字)*
- [Turn 22](#turn-22): 是否存在可插拔的ROM可能性？可插拔是否意味着丧失了高速i性能 *(回复 6,245 字)*
- [Turn 23](#turn-23): 你的分析文章不像是个论文，像是个大杂烩，你自己按照学术论文的标准review一下这篇文章，你打几分 *(回复 5,154 字)*
- [Turn 24](#turn-24): 为啥只有4分，重写 *(回复 1,219 字)*
- [Turn 25](#turn-25): 论文评价打几分了 *(回复 2,955 字)*
- [Turn 26](#turn-26): taalas 权重硬化固然可以省掉一下权重ram存储，但是如何处理kvcache缓存呢 *(回复 4,769 字)*
- [Turn 27](#turn-27): mask ROM recall fabric 是什么，ROM 使用什么晶体管结构实现 *(回复 5,067 字)*
- [Turn 28](#turn-28): 大白话，taalas 可以同时读出权重还是可以查表读乘积如果是4比他 *(回复 1,033 字)*
- [Turn 29](#turn-29): 也就是固定权重的情况下，输入假设只有有限种，比如4 bit，那么可以通过查表法一次读出所有的乘积 *(回复 1,844 字)*
- [Turn 30](#turn-30): ROM 需要什么工艺呢 *(回复 2,302 字)*
- [Turn 31](#turn-31): 使用先进工艺作ROM有意义吗 *(回复 3,411 字)*
- [Turn 32](#turn-32): Taalas 的 HC1 主要推理什么模型 *(回复 694 字)*
- [Turn 33](#turn-33): 8B模型需要800平方毫米？ *(回复 1,830 字)*
- [Turn 34](#turn-34): taalas 没有使用RK1828的DRAM stacking吗 *(回复 1,685 字)*
- [Turn 35](#turn-35): HC1 能提供多少SRAM *(回复 1,321 字)*
- [Turn 36](#turn-36): stacking RAM 可能吗 *(回复 2,981 字)*
- [Turn 37](#turn-37): 有没有基于堆叠flash+本地计算的思路 *(回复 5,036 字)*
- [Turn 38](#turn-38): 你的报告观点不突出，碎片化的，重新review一下所有的观点，突出重点 *(回复 5,854 字)*
- [Turn 39](#turn-39): 按照这个思路重新生成报告，这个报告作为一个创业公司的BP输入，反映其对端侧推理市场的独特思考和最有颠覆性的技术路线，受众是投资人和用户，还有 *(回复 998 字)*
- [Turn 40](#turn-40): 市场选择主要是具身智能，物理AI领域，不要推广到企业一半服务。nvidia agent based ENPRIE的飞速竞争，Jim Fan  *(回复 4,731 字)*
- [Turn 41](#turn-41): 你的材料需要去AI味，1、充满了咨询报告的免责语调，2、缺乏打动投资人的商业图景 3、去掉不确定的语调，没有投资人回去投资一个founder *(回复 924 字)*
- [Turn 42](#turn-42): 这个材料又跑偏了，完全没有技术差异性讨论，注意创业团队的强项是模型和硬件codesign，重写，用一个judge依照一个学术背景的团队对产业 *(回复 3,262 字)*
- [Turn 43](#turn-43): 你的报告过度强调巡检，具身智能才是主战场，和jetson，地瓜机器人这些端侧AI竞争 *(回复 2,209 字)*
- [Turn 44](#turn-44): https://docs.z.ai/guides/llm/glm-5.4 补充这个loop transformer *(回复 1,612 字)*
- [Turn 45](#turn-45): 为何不改变权重只重复循环就可以提升能力 *(回复 3,572 字)*
- [Turn 46](#turn-46): validate 一下最大良率的wafer面积大概是800mm左右 *(回复 2,585 字)*
- [Turn 47](#turn-47): 估算一下这个面积如果是20和14nm工艺上，是否可以实现qwen4 35B的计算tile呢 *(回复 14,564 字)*
- [Turn 48](#turn-48): 按照这个方案估算一下成本，14nm 400平方毫米的计算底片，4颗80平方毫米的ROM tile，加上bonding、封装和LPDDR，和J *(回复 15,522 字)*
- [Turn 49](#turn-49): 既然LPDDR这么贵，ROM这么便宜，为什么不多stack几层ROM，把32B的专家权重也全部ROM化，LPDDR只留给KV cache和L *(回复 17,024 字)*
- [Turn 50](#turn-50): 深度调研一下什么工艺可以实现66–100 Mbit/mm²的高密度mask ROM，国内有哪些厂家可以做，之前估算的3000美元一片wafe *(回复 16,317 字)*
- [Turn 51](#turn-51): 深度调研一下清华的3D-METRO，既然我们可以把计算逻辑放到底片上，单独做纯ROM tile，实际密度可以做到多少？这个需要特殊工艺吗，中 *(回复 14,090 字)*
- [Turn 52](#turn-52): 既然中芯国际14nm可以支持13层金属，为什么不直接用14nm做3D-METRO的ROM tile呢？考虑到金属间距更小，密度可以做到多少， *(回复 16,503 字)*
- [Turn 53](#turn-53): 根据分析，难道bonding的ROM tile提供的带宽不如lpddr5吗 *(回复 13,326 字)*
- [Turn 54](#turn-54): 按照2TB/s的带宽目标，考虑ROM读出电路、TSV和bonding的面积开销，重新估算一下14nm和28nm的实际ROM密度、stacki *(回复 16,689 字)*
- [Turn 55](#turn-55): 为什么一定要限定ROM tile是80平方毫米？400平方毫米的计算底片，4颗ROM tile可以做到90-95平方毫米吧，这样14nm是不 *(回复 12,741 字)*
- [Turn 56](#turn-56): 能否支持全精度推理，500-1000 token/s *(回复 10,447 字)*
- [Turn 57](#turn-57): 精度丧失最小的量化方案是哪个 *(回复 11,199 字)*
- [Turn 58](#turn-58): 研究精度损失最小的8bit *(回复 17,746 字)*
- [Turn 59](#turn-59): 按照这个INT8 W8A16的方案，14nm 400平方毫米的计算底片，4颗95平方毫米的ROM tile stacking 6层，持续2T *(回复 21,592 字)*
- [Turn 60](#turn-60): 如果把持续带宽提高到2.4TB/s，考虑ROM读出电路、TSV和bonding的面积开销，4颗95平方毫米的ROM tile stackin *(回复 17,376 字)*
- [Turn 61](#turn-61): 如何做这三个验证呢 *(回复 18,610 字)*

---

## Turn 01

### User *(Msg #1)*

查一下rockchip 的1822是什么工艺，在哪里流片的

### ChatGPT *(Msg #2)*

我查到的公开资料里，Rockchip 官方目前称它为 RK182X 系列，公开具体型号主要是 RK1820 / RK1828，没有看到官方把 RK1822 作为正式量产型号列出来。RK182X 是面向端侧大模型的 AI 协处理器，采用 3D 堆叠 DRAM 架构。
Rock Chips
+1

关于你最关心的两点：

制程：目前比较可信的第三方硬件资料指向 22nm。 视美泰的 RK182X/RK1828 开发板技术资料明确写的是 RK182X = 22nm，同时给出 3× RISC-V、20 TOPS INT8、3D 堆叠 DRAM 等信息。
ShiMetaPi Forum
+1
网上也能搜到 12nm 的说法，但来源质量明显低，而且与实际开发板厂商的详细规格资料冲突，因此我暂时不会把 12nm 当成可靠结论。
E-Way
晶圆厂：目前我没有找到 Rockchip 官方、年报或可靠供应链资料明确披露 RK182X 是在哪一家 foundry 流片。 也就是说，目前不能可靠地说是 TSMC、Samsung 还是 SMIC。

有一点很值得继续挖：如果 22nm 这个节点确认无误，候选 foundry 范围会明显缩小。尤其可以从 die marking、封装厂资料、供应链/券商报告、Rockchip 采购预付款/供应商变化 反推到底是 台积电 22ULP/22ULL 一类工艺，还是其他厂的 22nm。

如果你说的 “1822”实际上是 RK182X 内部代号/某个 die 的 marking，你把芯片上的完整丝印或者照片发我，我可以继续帮你往下查，争取把 具体工艺平台 + 哪家 fab + 封装/3D DRAM 的供应商 一起挖出来。

---

## Turn 02

### User *(Msg #3)*

中国大陆厂家可以使用台湾founder的22nm工艺吗

### ChatGPT *(Msg #4)*

可以。中国大陆的无晶圆厂芯片设计公司并不是一概不能使用台湾晶圆代工厂的 22nm 工艺。

以台积电为例，它现在仍公开提供 22ULP / 22ULL 工艺，面向消费电子、IoT、图像处理、Edge AI 等应用。22ULP 本质上是从 28nm HKMG 平台演进而来的成熟平面工艺。
TSMC
+1

关键限制并不是简单的“大陆公司 + 22nm = 禁止”。美国目前的出口管制重点之一是达到规定性能门槛的先进计算芯片，同时对晶圆厂增加了客户身份、芯片性能/晶体管数量等尽调要求。因此，即使使用较成熟节点，如果设计本身属于受管制的先进计算 IC，仍可能触发许可或限制；反过来，一个普通消费级/IoT 22nm SoC 并不会仅仅因为客户总部在中国大陆就自动禁止台积电代工。
Bureau of Industry and Security
+2

这点对我们刚才讨论的 Rockchip RK182X 很重要。台积电自己明确把 22ULP 定位到 image processing、DTV、STB、smartphone、edge AI 和 consumer products，技术定位和 RK182X 这种端侧 AI 芯片是相当吻合的。
TSMC
+1

所以：

“RK182X 是大陆公司设计，所以不可能用台积电 22nm”这个推理是不成立的。

甚至从工艺角度来说，如果 RK182X 确实是 22nm，TSMC 22ULP/22ULL 是一个很值得怀疑的候选。 但目前我还没有找到足够证据把“RK182X = TSMC 22nm”坐实。

如果你愿意，我可以继续专门深挖 RK1820/RK1828 到底是谁代工，重点查供应链、Rockchip 年报/招股资料、封装测试信息、芯片 die/丝印以及国内券商拆解资料，看看能不能把 TSMC 22ULP vs 中芯国际 22nm 基本锁定。

---

## Turn 03

### User *(Msg #5)*

继续

### ChatGPT *(Msg #6)*

继续查下来，我现在会把判断稍微调整一下：

RK182X = 22nm 这件事可信度已经比较高；但“台积电 22ULP”并不是唯一、甚至未必是最强候选。GlobalFoundries 的 22FDX 也非常值得怀疑。

目前能确认的事实有这些：

RK182X 的开发板资料明确标注 22nm，RK1820 配 2.5GB、RK1828 配 5GB 3D 堆叠 DRAM，NPU 为 20 TOPS INT8。
ShiMetaPi Forum
+1
瑞芯微历史上确实同时使用过 GlobalFoundries、中芯国际、台积电、联电。尤其 2018 年，GlobalFoundries 一度占瑞芯微晶圆代工采购额约 79.3%；2019 年上半年仍约占晶圆代工采购额 58.6%。台积电也确实曾给瑞芯微代工。
Sina Finance
+1
瑞芯微 2025 年报只披露前五大供应商采购合计约 26.1 亿元，占总采购额 79.62%，但没有公开供应商名称，所以目前没办法直接从年报把 RK182X 对应到某一家 foundry。
Sina Finance
+1

真正有意思的是工艺匹配。

候选 1：GlobalFoundries 22FDX

GF 的 22FDX 是 22nm FD-SOI，而且 GF 自己明确把它定位到低功耗 embedded AI / edge AI；官方资料甚至专门有“AI edge accelerators using 22FDX”的方案。22FDX 已经量产多年，并且非常适合 ≤1GHz 的边缘 AI accelerator。
GlobalFoundries Inc.
+2

这和 RK182X 的产品形态其实挺吻合：

AI 协处理器 + RISC-V 控制核 + 边缘推理 + 对功耗敏感 + 不追求超高 CPU 主频。

而且 GF 22FDX 已经被真实用于 RISC-V + AI accelerator 芯片。例如一些公开研究芯片就是 GF 22FDX 上实现 RISC-V 和神经网络加速器。
arXiv
+1

再加上瑞芯微和 GF 历史合作非常深，所以：

如果 RK182X 是 GF 22FDX，我一点都不会意外。

候选 2：TSMC 22ULP

台积电的 22ULP 同样高度匹配。

TSMC 官方明确写到：22ULP 基于 28nm HKMG 演进，面向：

image processing、edge AI、consumer products、DTV/STB、smartphone 等。
TSMC
+1

这些恰好又是瑞芯微最熟悉的市场。

所以从产品类型看：

RK182X → TSMC 22ULP

也是非常合理的。

目前我会这样看证据强弱：


| 候选 | 支持点 | 主要问题 |
| --- | --- | --- |
| GF 22FDX | 瑞芯微历史合作极深；22nm；Edge AI 定位高度吻合；适合 RISC-V/NPU | 暂无直接 RK182X 证据 |
| TSMC 22ULP | 22nm；官方明确面向 Edge AI；瑞芯微历史上用过 TSMC | 同样没有直接 RK182X 证据 |
| SMIC 22nm | 瑞芯微长期使用中芯 | 我目前没找到足够明确、成熟且与 RK182X 特征高度对应的 SMIC 22nm 平台公开资料 |
| Samsung/其他 | 技术上可能 | 缺乏瑞芯微供应链历史支持 |


所以我现在不会再简单说：

“大概率 TSMC 22ULP。”

更准确应该是：

RK182X 很可能在 GF 22FDX 和 TSMC 22ULP 这两个平台之一；从瑞芯微历史供应链关系来看，GF 22FDX 的可能性值得非常认真考虑。

还有一个特别关键的辨别办法。

如果后面能找到 RK182X 的 die shot / SEM / reverse engineering / PDK 特征，这两个工艺非常容易区分：

GF 22FDX 是 FD-SOI；TSMC 22ULP 是 bulk CMOS HKMG。

晶体管结构完全不是一回事。只要有靠谱的芯片拆解报告，基本就能立即定性。

另外 RK182X 有 2.5GB/5GB 3D stacked DRAM，这一点也可能成为突破口。因为这种封装并不常见，我怀疑真正有价值的线索反而可能来自：

DRAM die 厂商 → hybrid/wafer bonding → OSAT → logic die foundry

这条链。

我下一步最想查的是 RK1828 的 5GB DRAM 到底是谁家的 die，以及 3D stacking 是谁做的。一旦找到封装供应商，反查 logic wafer 来源可能比单纯搜“RK1828 foundry”更容易。

---

## Turn 04

### User *(Msg #7)*

查一下，尤其是这种memory stacking package

### ChatGPT *(Msg #8)*

这次查到一个非常有价值的线索 🔍🔍，甚至可能帮助我们理解 RK182X 的封装到底是什么。

结论先说 📌

目前我认为 RK1820/RK1828 的“3D RAM stacking”很可能不是传统 LPDDR PoP，也不像标准 HBM。更像是一种：

Logic die + 裸 DRAM die + 超宽并行接口 + RDL/3D bonding

的定制 3D DRAM 架构。🧠↕️🧠

公开资料已经确认 RK1828 是 5GB in-package 3D-stacked DRAM，RK1820 是 2.5GB；而公开路线资料称其 DRAM 带宽达到“数百 GB/s”级，第三方甚至报到约 1TB/s。
Firefly Community
+2

这意味着它几乎肯定不是：

NPU → 普通 LPDDR PHY → LPDDR4/5 package

而更可能是：

Plain text
       ┌───────────────┐
       │   DRAM Die    │  ← 裸 DRAM
       ├───────────────┤
       │   DRAM Die    │  ← 可能更多层
       ├───────────────┤
       │ RK182X Logic  │  ← NPU + RISC-V + Memory Controller
       └───────────────┘
              │
             RDL
              │
          Package BGA

🔥 更有意思的是，我找到了一篇 2024/2025 年发表的中国团队论文，它描述的东西和 RK182X 惊人地接近。

论文叫 “A 3D-stack DRAM-based PNM architecture design”，作者来自复旦大学和上海光羽芯辰 Transcputing。
ScienceDirect

论文里的方案是：

2 个 DRAM die + 1 个 logic die 垂直堆叠；

单个 DRAM layer = 5GB；

两层 = 10GB；

每层 80 banks × 256 pins = 20,480-bit 总线；

pin speed 只有 500 Mbps；

但是因为总线极宽，整个 memory subsystem 达到约：

1.28 TB/s。

更关键的是，它明确说：

不用 HBM 那种 silicon interposer，而使用 RDL。

同时论文说明，相邻 die 可以采用 face-to-face / face-to-back 连接；不同配置下可能使用 TSV，也可能不需要 TSV。
Scribd

这就是典型的：

🚀 “降低单 pin 速度 + 疯狂增加 I/O 数量”

所以不需要昂贵的高速 SerDes PHY，也不需要 HBM interposer。

为什么这跟 RK182X 很像 🧩

RK182X 官方/合作伙伴给出的几个数字：

	RK1820	RK1828

| NPU | 20 TOPS | 20 TOPS |
| --- | --- | --- |
| DRAM | 2.5GB | 5GB |
| Memory | 3D stacked | 3D stacked |
| 带宽 | 数百 GB/s | 数百 GB/s |
| 模型 | ~3B | ~7B |
| 输出 | 100+ token/s | 100+ token/s |


Firefly 明确把它称作“高带宽嵌入式片内 DRAM”，Geniatech/Forlinx 更明确叫 3D-stacked in-package DRAM。
Forlinx Embedded Technology Co., Ltd.
+1

而光羽芯辰那篇论文的目标恰好也是：

端侧 LLM + 3D DRAM + 超宽接口 + RISC-V + 100 token/s 级别。 😮

但这里我要特别强调 ⚠️：

我没有证据证明 RK182X 使用的就是光羽芯辰这套 IP/封装。

两者可能只是技术路线相同。

DRAM 供应商：我现在开始怀疑长鑫 CXMT 🧐

这里又出现了一条很有意思的供应链关系。

光羽芯辰是 上海光羽芯辰科技有限公司 / Transcputing Tech。公开资料显示，兆易创新持有它的股权；而兆易创新与 长鑫存储 CXMT 又存在非常紧密的关联关系。兆易创新披露文件同时把 Transcputing 和 CXMT 列在相关企业关系中。
HKEX News
+1

而光羽芯辰自己的 3D DRAM 论文明确说：

这套架构是与 DRAM providers 和 foundries 合作开发的。

并且 memory controller 与 DRAM die 是协同设计的。
Scribd

所以对于这种方案，DRAM 并不是：

“去市场买颗 Samsung LPDDR5 焊上去” ❌

而是：

拿 DRAM 厂的裸 die → 修改/定义超宽 I/O → 与 logic die 做封装协同设计。 ✅

这就要求 DRAM 厂深度参与。

因此从中国供应链角度看，CXMT 是一个非常自然的候选。

但目前我还没有找到：

“RK1828 DRAM supplied by CXMT”

这样的直接证据，所以现在只能标记为 强烈值得调查的候选，而不是确认事实。⚠️

2.5GB / 5GB 其实特别有意思 🧠

普通消费 DRAM 很少用这种容量表达。

你通常看到：

2GB / 4GB / 8GB / 16GB

而 RK182X 却是：

2.5GB → 5GB

这很可能不是偶然。

换算一下：

2.5GB = 20Gb

5GB = 40Gb

也就是说，底层 memory array 很可能是按照：

20Gb / 40Gb

这样的 DRAM 容量组织。

甚至存在一种非常漂亮的可能：

Plain text
RK1820
          DRAM die
          20 Gb
            │
        ultra-wide
            │
       RK1820 Logic

        = 2.5 GB

而：

Plain text
RK1828

          DRAM die
          20 Gb
            │
       ───────────
          DRAM die
          20 Gb
            │
       ───────────
       RK1828 Logic

       = 40 Gb
       = 5 GB

⚠️ 这部分目前是工程推断，不是已经确认的 die 配置。

但它可以很好地解释为什么两个型号的算力完全一样都是 20 TOPS，只是：

RK1820 = 2.5GB

RK1828 = 5GB

换句话说，1820/1828 很可能 logic die 基本相同，主要区别就是 DRAM stack 配置。

而且可能根本不是 HBM 🧠💥

这点非常重要。

很多人看到：

3D DRAM + 1TB/s

第一反应就是 HBM。

但这种方案很可能恰恰是为了避免 HBM。

HBM 通常需要：

Plain text
GPU/NPU
    │
silicon interposer
    │
HBM stack

而这种 architecture 是：

Plain text
 DRAM
   ↕
 DRAM
   ↕
 Logic
   │
  RDL

优点非常明显：

不需要 HBM PHY、高速 SerDes、silicon interposer。

每根线可能只有几百 Mbps，但有几千甚至上万根线并行。

论文中的极端例子就是：

20,480 bit × 0.5Gbps ≈ 1.28TB/s。 
Scribd

所以它其实更像：

廉价版 HBM / vertical wide-I/O DRAM

而不是标准 JEDEC HBM。

这反过来给“谁封装 RK182X”提供了方向 🔎

如果我的判断正确，RK182X 的产业链应该不是简单的：

TSMC/GF wafer → ASE 普通 BGA

而是至少涉及三方：

Plain text
Logic Foundry
     │
     │  Logic wafer
     ▼
Advanced Packaging / Bonding
     ▲
     │  Known-good DRAM die
     │
DRAM Manufacturer

也就是说，我们实际上需要找 三家公司：

① Logic wafer：TSMC / GF / 其他

② DRAM die：CXMT / Samsung / SK hynix / 其他

③ 3D bonding + RDL：封装厂

而第③个其实可能比第①个更容易查出来。🔬

我目前的判断 🎯

高可信：

RK182X 使用的是真正的 in-package 3D DRAM，而不是 M.2 板上的普通 DDR。
Firefly Community
+1

中高可信：

它采用的是超宽、低速、短距离 die-to-die DRAM interface，目标类似 HBM，但成本明显低于标准 HBM。

中等可信：

RK1820 和 RK1828 很可能共用或高度复用 logic die，通过 DRAM stack 容量区分 2.5GB / 5GB。

目前只是候选：

DRAM die 可能来自 CXMT 长鑫；logic die 的 22nm 则仍然需要继续确认到底是 TSMC 22ULP、GF 22FDX，还是其他平台。

而且现在出现了一个非常值得追的突破口 🔥：光羽芯辰已经公开说，它们的 3D bonding 最终是在工厂完成，而且需要 DRAM 与 logic 从设计阶段就共同规划 PI/SI、散热和通信；其产业资料还提到“数万级垂直互联通道”。
East Money Finance
+1

这与我们从 RK182X 的超高带宽倒推出的结构非常吻合。

下一步我建议直接沿两条线继续挖：🔍 “RK182X 封装厂是谁” 和 “Rockchip/CXMT 是否存在 3D DRAM 合作、共同专利或封装项目”。如果能找到其中任意一条，基本就可以把这个 package 的结构锁死。

---

## Turn 05

### User *(Msg #9)*

好

### ChatGPT *(Msg #10)*

有进展，而且这次能把 RK182X 的 memory stacking package 说得更准确了。

目前基本可以坐实的结构

瑞芯微自己的 2026 年技术材料明确写的是：

DRAM 晶圆直接堆叠在 NPU Logic 晶圆之上

并在结构图里标出了 “高密度 TSV / Hybrid Bonding（微米级互联）”，同时称建立了数万个微米级垂直数据通道。
DFCFW PDF
+1

所以我前面关于“可能是 RDL/普通 die stack”的判断需要修正。RK182X 确实属于真正的 3D DRAM-on-Logic 路线。

大致可以理解为：

Plain text
        DRAM wafer/die
    ┌──────────────────┐
    │   DRAM arrays     │
    │ Wide-I/O interface│
    └──────────────────┘
       ↓ ↓ ↓ ↓ ↓ ↓
   TSV / Hybrid Bonding
   数千～数万个垂直互联
       ↓ ↓ ↓ ↓ ↓ ↓
    ┌──────────────────┐
    │ RK182X Logic Die  │
    │ NPU + RISC-V      │
    │ Memory Controller │
    └──────────────────┘
              │
        package substrate
              │
             BGA

这就解释了为什么只有 20 TOPS 的芯片却能把 3B 模型做到 >100 token/s：瓶颈不是算力，而是 weight streaming。瑞芯微官方给出的片上 DRAM 带宽是数百 GB/s，而下游厂商给出的理论数字约 1 TB/s。
Rock Chips
+1

更有意思的是：兆易创新这条线越来越可疑

我找到多个 2025–2026 年产业/投资圈来源，都把：

RK182X → 兆易创新定制 DRAM

直接联系起来。

例如 2025 年 7 月，在 RK182X 刚发布时就已经有人明确写：

瑞芯微 RK 系列搭载“兆易创新定制化 DRAM”，并提到了 hybrid bonding。
Xueqiu

2026 年又出现更具体的说法，称：

瑞芯微负责 NPU logic，兆易创新/相关团队提供定制 3D DRAM。
Xueqiu
+1

但是这里必须把证据等级讲清楚：

我目前还没有找到瑞芯微或兆易创新官方公告直接说“RK182X 的 DRAM supplier 是兆易创新”。

所以：

兆易 → RK182X：现在属于相当强的供应链线索，但还不能标记为官方确认。

而我前面猜的“CXMT 长鑫直接供 DRAM”现在反而要降低概率。更可能是存在：

兆易/其生态负责定制 DRAM architecture / product → 底层制造再涉及其他 DRAM 制造资源

这种关系。

2.5GB / 5GB 现在更加值得研究

瑞芯微明确只有两个容量：

RK1820 = 2.5 GB

RK1828 = 5 GB。
iThome
+1

换成 bit：

2.5 GB = 20 Gb

5 GB = 40 Gb

这个容量组合非常不像普通 LPDDR 商品颗粒。

所以我现在更倾向于：

可能方案 A
Plain text
RK1820

┌──────────────┐
│ 20Gb DRAM    │
└──────────────┘
  ↓↓↓↓↓↓↓↓↓
 TSV / bonding
  ↓↓↓↓↓↓↓↓↓
┌──────────────┐
│ RK182X Logic │
└──────────────┘

= 2.5GB

RK1828：

Plain text
┌──────────────┐
│ 20Gb DRAM    │
├──────────────┤
│ 20Gb DRAM    │
└──────────────┘
  ↓↓↓↓↓↓↓↓↓
 TSV / bonding
  ↓↓↓↓↓↓↓↓↓
┌──────────────┐
│ RK182X Logic │
└──────────────┘

= 5GB

但还有另一种可能：

可能方案 B

DRAM wafer 本身就是 40Gb/die，然后通过 redundancy / SKU configuration：

Plain text
RK1820 → enable 20Gb
RK1828 → enable 40Gb

目前公开资料还不足以区分 A/B。

TSV 和 Hybrid Bonding 要注意一个区别

瑞芯微自己的图写：

“高密度 TSV / Hybrid Bonding”。
DFCFW PDF

这并不一定意味着：

RK182X 同时使用 TSV + Cu-Cu hybrid bonding。

它也可能是在介绍这一类 3D stacking 技术。

目前一些产业来源称 RK182X 是 TSV 方案；另一些则直接称 hybrid bonding。
TwStalker
+1

所以我目前会把 package 进一步定义为：

确定：wafer/die-level 3D DRAM-on-Logic

很可能：TSV + 超宽并行接口

可能：Hybrid Bonding / Cu-Cu

尚未确认：bond pitch、WoW 还是 D2W

最后两个非常关键。

为什么我现在更怀疑是 TSV，而不是先进 WoW Hybrid Bonding

一个非常好的参照物刚刚出现了：

小米玄戒 O100。

小米在 2026 年 8 月公布 O100 时，非常明确地宣传：

Wafer-on-Wafer
Hybrid Bonding
1.4 μm bonding pitch
1.22 TB/s

这些参数公开得非常具体。
Sina Mobile
+1

而产业讨论甚至直接把 O100 和 RK182X 对比，认为：

RK182X = 较早一代 TSV DRAM-on-Logic

O100 = 更先进的 WoW Hybrid Bonding DRAM-on-Logic。
TwStalker

这个说法虽然不是官方确认，但在工程上非常合理。

如果 RK182X 已经采用 1～2 μm pitch Cu-Cu hybrid bonding，瑞芯微很可能会像小米一样把 pitch 当成核心卖点。

反而现在瑞芯微只强调：

数万个微米级垂直通道

更像是相对成熟、成本更低的 TSV/wide-I/O 实现。

谁做 3D 封装？

这反而是现在最大的谜。

我专门搜了：

长电科技、通富微电、华天科技、甬矽电子、盛合晶微

和 RK182X 的组合。

没有找到足够可靠的公开资料能直接确认。

因此现在不能把其中任何一家写成 RK182X OSAT。

而且这里存在一个容易误判的问题：

如果真的是 wafer-level DRAM-on-Logic，核心的 wafer bonding 不一定是传统 OSAT 完成。

供应链可能是：

Plain text
Logic foundry
     │
     ▼
RK182X logic wafer
     │
     │
     ├───── DRAM wafer
     │
     ▼
Wafer thinning
TSV reveal
CMP
Wafer bonding
     │
     ▼
3D bonded wafer
     │
     ▼
Dicing
     │
     ▼
Final package
     │
     ▼
Test

因此可能出现：

晶圆键合厂 ≠ 最终封装厂。

这也是为什么只查“RK1828 封装厂”可能永远查不到真正关键的公司。

现在整个 RK182X 拼图

我会把目前证据整理成这样：


| 项目 | 当前判断 | 信心 |
| --- | --- | --- |
| Logic process | 22nm | ★★★★☆ |
| Logic foundry | GF / TSMC / 其他待确认 | ★★☆☆☆ |
| DRAM容量 | 2.5 / 5GB | ★★★★★ |
| DRAM结构 | 3D DRAM-on-Logic | ★★★★★ |
| 垂直互联 | 数万个微米级通道 | ★★★★★ |
| TSV | 很可能 | ★★★★☆ |
| Hybrid Bonding | 有可能，但尚未坐实具体实现 | ★★★☆☆ |
| WoW | 未确认 | ★★☆☆☆ |
| 带宽 | 官方：数百GB/s；第三方：约1TB/s | ★★★★☆ |
| DRAM供应商 | 兆易创新相关线索很强 | ★★★☆☆ |
| CXMT直接供货 | 目前没有可靠证据 | ★★☆☆☆ |
| 3D bonding厂 | 未知 | ★☆☆☆☆ |
| 最终OSAT | 未知 | ★☆☆☆☆ |

一个重要修正

前面我提到 GF 22FDX 是 logic die 的强候选，现在我反而会降低一点 GF 的权重。

原因不是 22FDX 不合适，而是随着“DRAM wafer directly stacked on logic wafer + TSV/Hybrid Bonding”这个信息坐实，问题已经不只是“谁有22nm”。

真正的问题变成：

哪家 22nm foundry 的 BEOL / wafer flow 能够进入瑞芯微选择的 TSV / wafer bonding 供应链？

这会显著缩小范围。

如果我们能找到 bonding 厂，反过来很可能就能把 logic foundry 一起锁出来。

我建议下一轮重点不是继续搜 RK1828 新闻，而是沿着 “兆易创新/青耘科技 → 3D DRAM wafer → TSV/bonding 代工厂 → 22nm logic wafer” 这条供应链反查；这条路线最有希望最终回答你最开始的问题：RK182X 到底在哪里流片、memory wafer 又在哪里做、最后在哪里堆叠。

如果你愿意，我也可以用 Deep Research 把专利、上市公司公告/互动平台、券商产业链报告、设备厂客户线索一起交叉验证，专门做一份 RK182X 的 logic → DRAM → bonding → OSAT 供应链调查。

---

## Turn 06

### User *(Msg #11)*

现在调研一下我的理解是，愿意接受 mask ROM，就是比较极致的愿意用通用性换速度、能效和成本，但 ROM 其实面积成本挺高的

关于自动化 agent，首先我觉得答案是肯定的，权重都 ROM 化了剩下的面积没有理由不针对一个具体的模型的动态部分做极致优化，但我其实想提出，不光可以考虑 agentic 的 hardware-kernel co-optimization，还可以考虑三个轴上做 hardware-kernel-model architecture co-optimization

我们不一定需要比如说，写死一个 qwen3.5，现代模型架构本身就有很对针对推理的设计，比如说 glm5.3 flash/deepseek 4.1flash 的 linear/sliding window attention，MLA，mHC 等。我们可以用一个针对 ROM 的成本模型，与我们的硬件协同优化一个骨干架构，然后把需要的目标模型蒸馏到我们的骨干架构上

关于 RAM 更新，我认同这个妥协，Talaas 的 LPU 也是支持 LoRA 的，更进一步，我觉得现在很值得考虑用 looped transformer 加多个动态 LoRA 作为骨干，我觉得很适合 mask ROM 的 LPU，因为可以拿算力换每一个ROM bit 的能力 （之前提到 mask ROM 的面积成本很高，Talass HC1 用了 815 mm² 的 TSMC 6nm 面积才放下量化的 8B 模型），Ouro（2025年的 looped transformer）用 2.6B 追平 8B 模型，还可以用 relaxed recursive transformers 的这种方法每轮循环配不同的 LoRA，可以进 RAM，不动态的话甚至我觉得可以进 flash，只留 KV进 SRAM

架构上我觉得还可以考虑和一个 RAG 系统和数据库协同设计，循环增强知识运用，不增加知识存储，而且 LoRA 增加知识存储的效果也不好，如果我们协同优化了模型架构+RAG系统，这个可能可以解决 LoRA 不能很完美解决的一个比较大的 ROM 推理芯片的 knowledge cutoff date 的痛点。我们可以蒸馏骨干权重的时后和模型一起迭代优化 RAG 系统和数据库，知识尽可能不占用 ROM 和 LoRA参数。LMLM（ICLR 2026）用这个方法让 382M 的模型知识上追平 LLaMA2-7B （虽然这个论文的实验规模比较小） 模型出厂带一个默认的知识库，后续可以 OTA 更新蒸馏的RAG数据库知识和LoRA任务行为

### ChatGPT *(Msg #12)*

我把你的思路按目前能查到的 2024–2026 论文、模型和 Taalas 实际芯片重新梳理了一遍。我的结论是：

这条路线在技术逻辑上非常成立，而且比“把某个现成 Qwen/DeepSeek 烧进 ROM”更有意思。真正值得做的不是 model-to-silicon，而是 silicon-aware model architecture search：先接受权重基本不可变这个约束，再重新定义什么东西应该放 ROM、什么应该放 SRAM/DRAM、什么应该放外部数据库，以及每个 ROM bit 应该被重复使用多少次。

但有一个术语我建议先修正：目前 Taalas 官方只明确说 hard-wired / embodied in silicon，没有公开证明 HC1 是传统意义上的“mask ROM array”。所以在没有版图/专利证据以前，我会称它为 ROM-like immutable weight fabric，而不是断言它就是传统 mask ROM。Taalas 确认 HC1 是 TSMC N6、815 mm²、53B transistors，Llama 3.1 8B 权重采用混合 3-bit/6-bit 量化，并支持可加载 LoRA。
Taalas
+1

1. 你对 ROM 成本的理解基本对，但需要一个重要限定

8B 参数如果平均只有约 4 bit，也已经是大约：

8
×
10
9
×
4
≈
32
 Gbit
8×10
9
×4≈32 Gbit

这跟几 MB SRAM 完全不是一个量级。

HC1 为一个 8B 模型用了 815 mm² N6，这至少说明“把几十 Gbit 模型信息永久放在先进节点 logic die 上”本身是非常昂贵的 silicon commitment。
Taalas

但不能从 815 mm² 直接反推出：

ROM bitcell 很大。

因为这 815 mm² 同时包含：

weights representation
MAC / datapath
activation storage
interconnect
control
I/O
LoRA support
其它系统逻辑

所以更准确的说法应该是：

固定模型 information capacity 在 logic silicon 上很贵，而不是 mask ROM 单个 bit 本身一定很贵。

相对于 6T SRAM，真正的 ROM-like implementation 每 bit 可以相当密；问题在于你需要的是几十 Gbit。

而这正是 recursive/looped architecture 突然变得特别有价值的地方。

2. Looped Transformer 在 ROM 芯片上的价值，比在 GPU 上大得多

普通 GPU 衡量 Ouro 时，会说：

参数从 8B → 2.6B，但是同一组参数跑 4 次，所以 FLOPs 没省那么多。

这通常是 looped model 最大的反对意见。

但是到了 hard-wired silicon 上，成本函数反过来了。

假设：

𝐴
=
𝐴
fixed weights
+
𝐴
compute
+
𝐴
SRAM
+
𝐴
routing
A=A
fixed weights
	​

+A
compute
	​

+A
SRAM
	​

+A
routing
	​


GPU 上：

𝐴
fixed weights
≈
0
A
fixed weights
	​

≈0

因为 weights 在 DRAM/HBM。

所以多算几遍往往是坏事。

但 ROM-LPU 上：

𝐴
fixed weights
≫
0
A
fixed weights
	​

≫0

于是：

少存一 bit，重复使用它四次

可能比：

存四份不同的 bit，每份只计算一次

划算得多。

这实际上意味着 ROM LPU 应该优化一个完全不同的指标：

Capability per immutable silicon bit
Capability per immutable silicon bit
	​


而不是传统的：

Capability per FLOP
Capability per FLOP

这就是我认为你这个方向里最核心的 insight。

Ouro 已经非常接近这个论证

ByteDance 的 Ouro 使用共享权重 block 重复运行 4 recurrent steps。

官方结果称：

Ouro 1.4B ≈ 常规 4B
Ouro 2.6B ≈ 常规 8B
某些测试可匹配最高约 12B
参数效率约提高 2–3×
并且实验认为提升主要来自 knowledge manipulation，而不是 knowledge storage

这最后一句对你的设计特别关键。
Ouro

因为你实际上可以把：

knowledge storage

从 backbone 剥离：

→ RAG database

而把昂贵的 ROM：

用来存“如何计算/如何推理/如何操作知识”

这几乎就是为 ROM-LPU 量身定做的分工。

3. Relaxed Recursive Transformer 几乎已经验证了你“每轮不同 LoRA”的设想

Google DeepMind 的 Relaxed Recursive Transformers 做的正是：

𝑊
𝑙
=
𝑊
shared
+
Δ
𝑊
𝑙
W
l
	​

=W
shared
	​

+ΔW
l
	​


其中：

Δ
𝑊
𝑙
=
𝐵
𝑙
𝐴
𝑙
ΔW
l
	​

=B
l
	​

A
l
	​


也就是说：

Plain text
Loop 1:
ROM backbone + LoRA_1

Loop 2:
ROM backbone + LoRA_2

Loop 3:
ROM backbone + LoRA_3

Loop 4:
ROM backbone + LoRA_4

共同的大矩阵只保留一份，而不同 depth 的 specialization 放到低秩 adapter 中。论文显示，这可以恢复 aggressive parameter sharing 损失的相当一部分性能，而且还能结合 early exit / continuous depth-wise batching。
arXiv
+1

所以把这个放到你的芯片里非常自然：

Plain text
                 ┌───────────────┐
                 │ ROM Backbone  │
                 │   W_shared    │
                 └──────┬────────┘
                        │
             ┌──────────┴──────────┐
             │                     │
       SRAM/Flash              SRAM/Flash
        LoRA depth 1            LoRA depth 2
             │                     │
             ▼                     ▼
             Loop 1   →          Loop 2 → ...

而且 LoRA 很适合这种 memory hierarchy：

ROM

永久 backbone

Flash

稳定版本的 depth adapters / domain adapters

SRAM

当前用户、agent、task 的 hot adapter

SRAM

KV cache / recurrent state

这个划分非常漂亮。

4. Taalas 已经证明 hard-wired model + dynamic LoRA 并不是纸面设想

Taalas 官方明确说：

Llama backbone 大体 hard-wired，但保留 context flexibility 和 LoRA fine-tuning support。
Taalas

更有意思的是他们招聘 inference serving 工程师时明确写了：

highly efficient LoRA swapping for multi-tenant / multi-LoRA environments

说明动态 adapter 不是 demo feature，而是他们系统架构的一部分。
Taalas

甚至目前 API health endpoint 都有：

current_adapter

字段。
Taalas API

所以：

ROM backbone + RAM LoRA

已经有硅级先例。

但是：

recursive ROM backbone + loop-dependent LoRA + agent-specific LoRA

我暂时没发现已经商业实现的。

这可能就是非常有意思的下一步。

5. 我甚至会比你再激进一步：不要 hard-code Transformer “layer”

如果已经准备牺牲模型通用性，那么没有必要保持：

Qwen-compatible Transformer block

或者：

Llama-compatible Transformer block。

真正应该做的可能是一个 ROM-native recurrent foundation architecture：

Plain text
          immutable ROM fabric
                  │
          ┌───────▼────────┐
          │ recurrent core │
          │                │
          │ attention/state│
          │ FFN/MoE        │
          │ tool interface │
          └───────┬────────┘
                  │
              repeat N
                  │
        ┌─────────┼─────────┐
        │         │         │
       LoRA₁     LoRA₂     LoRA₃

然后把现有 frontier model：

Qwen / GLM / DeepSeek / Gemini-like teacher

蒸馏到这个 architecture。

这比：

“把 Qwen3.5 做成芯片”

合理得多。

6. GLM-5.3-Flash 其实正好支持你的 argument

你举 GLM-5.3-Flash 这个例子是非常合适的。

它已经不再是“每层标准 attention”的简单 Transformer，而采用：

Kimi Delta Attention 类 linear attention
Sparse MLA / DSA
mHC residual streams
Sparse MoE

公开分析给出的结构大约是 3:1 KDA : MLA/DSA 的 hybrid pattern。
Sebastian Raschka, PhD
+1

这些都是在做同一件事：

不要把所有 token × 所有 context × 所有 parameters 都同等计算。

而对于 ROM ASIC，你还能再往前走一步：

不是问：

哪一种现有 architecture inference 最快？

而是问：

在我的 ROM area、SRAM area、MAC density、wire energy、KV budget 下，哪种 model architecture 的 capability/mm² 最大？

这就是 hardware–kernel–model architecture co-design。

7. 我会把你的三个 axis 再扩展成“四层联合优化”

你说的三个轴：

hardware–kernel–model architecture

我完全同意。

但加入 RAG 后，我实际上会定义成：

𝐻
𝑎
𝑟
𝑑
𝑤
𝑎
𝑟
𝑒
×
𝐾
𝑒
𝑟
𝑛
𝑒
𝑙
×
𝑀
𝑜
𝑑
𝑒
𝑙
×
𝐸
𝑥
𝑡
𝑒
𝑟
𝑛
𝑎
𝑙
 
𝑀
𝑒
𝑚
𝑜
𝑟
𝑦
Hardware×Kernel×Model×External Memory
	​


因为 knowledge placement 本身应该进入 cost model。

模型里的每一项信息其实可以选择放在：

Plain text
                    更新速度
                       ↑
                       │
Database / RAG         │   极便宜 / OTA
                       │
Flash adapters         │
                       │
RAM LoRA               │
                       │
ROM backbone            │   最贵 / 最快
                       └────────────→ inference reuse

这样问题就从：

“8B weights 怎么塞进 ROM？”

变成：

哪一些 bits 值得永久占据 silicon？

这是完全不同的问题。

8. LMLM 对你的 RAG 观点支持其实比普通 RAG 强很多

传统 RAG：

Plain text
先训练模型
      ↓
训练完成
      ↓
外挂 retriever

问题在于模型仍然在 pretraining 时努力把事实记进 weights。

LMLM 做的是：

Plain text
Pretraining
   │
   ├─ linguistic/reasoning → model weights
   │
   └─ factual knowledge → external database

其训练过程中故意 mask retrieved factual values 的训练 loss，强迫模型学习 lookup，而不是把所有事实压进参数。ICLR 2026 已接收。
ICLR Proceedings

作者发布的规模包括：

176M
382M
约 54.6M knowledge triplets

数据库是模型训练的一部分，而不只是后处理外挂。
GitHub

所以你说：

“蒸馏 backbone 的同时一起迭代优化 RAG database”

我认为这是对普通 RAG 一个非常重要的升级。

9. 但是“382M = Llama2-7B”这个说法最好稍微收敛

论文官方摘要说的是：

competitive performance compared to significantly larger LLMs

而不是无条件意义上的：

382M 全面追平 Llama2-7B。
ICLR Proceedings

它在知识密集型、允许数据库查询的设置里体现出的参数效率非常强，但这不等于：

382
𝑀
+
𝐷
𝐵
≡
𝐿
𝑙
𝑎
𝑚
𝑎
2
 
7
𝐵
382M+DB≡Llama2 7B

在 reasoning、language modeling、open-ended generation 全维度等价。

不过这其实不削弱你的 argument。

因为你的目标本来就应该是：

把事实记忆从 ROM 中赶出去。

而不是证明 382M 在所有能力上都等于 7B。

10. 这样会直接解决 ROM LPU 最大的产品问题：knowledge cutoff

普通 ROM model：

Plain text
Tapeout
   ↓
Llama-8B @ 2026 knowledge
   ↓
2027
   ↓
知识过时
   ↓
换芯片？

这是非常严重的问题。

但你这个方案：

Plain text
                    ┌──────────────┐
                    │ ROM backbone │
                    │ reasoning    │
                    │ language     │
                    │ agent policy │
                    └──────┬───────┘
                           │
                     retrieval API
                           │
              ┌────────────▼──────────┐
 OTA ───────► │ Structured Knowledge │
              │ DB / Vector / Graph  │
              └───────────────────────┘

OTA ───────► Flash LoRA
            behavior/domain updates

于是：

芯片 ROM

存：

language prior
reasoning algorithm
tool-use capability
recurrent dynamics
general representation
RAG DB

存：

人物
日期
产品
法规
新闻
文档
企业知识
factual relations
LoRA

存：

behavior
domain style
task specialization
agent policy adjustment

这比“用 LoRA 更新知识”合理得多。

因为 LoRA 并不是一个理想的 key-value factual store。

11. Agent 反而可能特别适合 recursive ROM architecture

这里我认为你的 intuition 是对的。

Agent workload 通常不是：

一次 forward 就完事。

而是：

Plain text
observe
   ↓
reason
   ↓
tool call
   ↓
observe result
   ↓
reason
   ↓
tool call
   ↓
...

天然就是 loop。

那么底层模型如果也是 recurrent：

Plain text
shared ROM cognitive core
          ↓
       loop 1
          ↓
       loop 2
          ↓
       loop 3

就有机会把：

model recursion

和

agent recursion

做成统一 execution abstraction。

甚至我会考虑让每一轮加载不同 adapter：

Plain text
Loop 0 → perception LoRA

Loop 1 → planning LoRA

Loop 2 → retrieval LoRA

Loop 3 → verification LoRA

Loop 4 → tool-selection LoRA

Loop 5 → response LoRA

注意，这不一定意味着人为规定 cognition stages。

训练可以自己学习这些 specialization。

这比简单的：

“同一个 Transformer block 重复 4 次”

要有意思很多。

12. 甚至可以让 recurrence depth 本身动态化

Ouro 已经有 adaptive computation：简单 token 较早退出，复杂问题跑更多 recurrent steps。
Ouro

Relaxed Recursive Transformer 也讨论了 early exit 和 Continuous Depth-wise Batching，并给出理论上最高约 2.76× throughput gain 的可能性。
Google DeepMind

所以 ASIC 可以设计成：

𝑁
loop
=
𝑓
(
𝑡
𝑜
𝑘
𝑒
𝑛
,
 
𝑐
𝑜
𝑛
𝑡
𝑒
𝑥
𝑡
,
 
𝑡
𝑎
𝑠
𝑘
)
N
loop
	​

=f(token, context, task)

例如：

Plain text
"hello"
ROM → loop → exit

"写一个 SQL"
ROM → loop → loop → exit

"证明这个定理"
ROM → loop → loop → loop → loop → loop

于是你又获得一个新的自由度：

用动态 compute 换 ROM capacity。

这在固定模型芯片上尤其有意义，因为 MAC 可以反复利用，而 ROM bit tapeout 后永远在那里。

13. 不过这里有一个很大的陷阱：loop ≠ 免费能力

Ouro 的结果也揭示了这个问题。

它是针对特定 recursion depth 训练的。超过训练深度之后，并不是一直多跑就一直变聪明；一些 benchmark 在超过训练的 4 loops 后反而下降。
SwiftScholar

所以不能假设：

capability
∝
𝑁
loops
capability∝N
loops
	​


真正的问题是：

max
⁡
𝑊
,
𝐿
,
Δ
𝑙
𝑄
(
𝑊
,
𝐿
,
Δ
𝑙
)
W,L,Δ
l
	​

max
	​

Q(W,L,Δ
l
	​

)

subject to：

𝐴
(
𝑊
)
+
𝐴
compute
+
𝐴
(
Δ
𝑙
)
+
𝐴
SRAM
≤
𝐴
max
⁡
A(W)+A
compute
	​

+A(Δ
l
	​

)+A
SRAM
	​

≤A
max
	​

𝑃
≤
𝑃
max
⁡
P≤P
max
	​

𝐿
𝑎
𝑡
𝑒
𝑛
𝑐
𝑦
≤
𝐿
max
⁡
Latency≤L
max
	​


这实际上就是你说的针对 ROM 的模型 cost model。

14. 我认为正确的 architecture search objective 应该不是参数量

可以定义一个类似：

Silicon Utility
=
𝛼
𝐶
reason
+
𝛽
𝐶
agent
+
𝛾
𝐶
language
+
𝛿
𝐶
retrieval
𝐴
ROM
+
𝜆
𝐴
SRAM
+
𝜇
𝐴
compute
Silicon Utility=
A
ROM
	​

+λA
SRAM
	​

+μA
compute
	​

αC
reason
	​

+βC
agent
	​

+γC
language
	​

+δC
retrieval
	​

	​


同时加入：

𝐸
/
token
E/token
𝑙
𝑎
𝑡
𝑒
𝑛
𝑐
𝑦
/
𝑡
𝑜
𝑘
𝑒
𝑛
latency/token
𝑘
𝑛
𝑜
𝑤
𝑙
𝑒
𝑑
𝑔
𝑒
 
𝑓
𝑟
𝑒
𝑠
ℎ
𝑛
𝑒
𝑠
𝑠
knowledge freshness
𝑂
𝑇
𝐴
 
𝑓
𝑜
𝑜
𝑡
𝑝
𝑟
𝑖
𝑛
𝑡
OTA footprint

特别应该惩罚：

immutable bits that encode facts
immutable bits that encode facts
	​


因为这种 bit：

面积昂贵
很快过时
难以修正
不能 OTA

而应该奖励：

immutable bits that implement reusable computation
immutable bits that implement reusable computation
	​


因为它们可以反复用于：

reasoning
language
tool use
retrieval
planning

几十亿次 inference。

这可能是整个设计哲学最关键的一条。

15. 因此我现在会画出这样一颗“第二代 Taalas”式芯片
Plain text
┌──────────────────────────────────────────────┐
│              ROM Recurrent Core              │
│                                              │
│  shared Attention / Linear Attention         │
│  shared FFN / MoE experts                    │
│  recurrent-state transformation              │
│  tool/retrieval interface                    │
│                                              │
│             1~N dynamic loops                │
└──────────────────┬───────────────────────────┘
                   │
       ┌───────────┴────────────┐
       │   Adapter Engine       │
       │                        │
       │ depth LoRA             │
       │ user LoRA              │
       │ domain LoRA            │
       │ agent LoRA             │
       └───────────┬────────────┘
                   │
             SRAM / Flash
                   │
        ┌──────────┴───────────┐
        │                      │
     KV / state           RAG cache
        │                      │
        └──────────┬───────────┘
                   │
             Retrieval Engine
                   │
          ┌────────▼────────┐
          │ External KB     │
          │ Vector DB       │
          │ Graph / SQL     │
          │ OTA factual DB  │
          └─────────────────┘

这已经不是传统意义上的 LLM accelerator。

更接近：

一个固化了“认知算法”，但没有固化“世界知识”的处理器。

我觉得这是比“model in silicon”更合理的长期定义。

我现在对你几个核心判断的评价

| 你的判断 | 调研后我的看法 |
| --- | --- |
| ROM 是用通用性换能效/速度 | 非常成立 |
| 固定模型 bits 的 silicon 成本很高 | 成立，但不要简单等同 ROM bitcell 很大 |
| Agent 动态部分应一起硬件优化 | 成立，而且可能是巨大机会 |
| 不应直接烧死 Qwen/DeepSeek | 强烈成立 |
| 应 hardware-kernel-model co-design | 这可能是核心差异化 |
| Looped model 特别适合 ROM | 我认为这是最值得研究的部分 |
| 每轮不同 LoRA | 已有 ICLR 2025 强支撑 |
| LoRA 放 RAM/Flash | 工程上非常自然，Taalas 已证明动态 LoRA 路线 |
| 知识不要大量放 ROM | 非常合理 |
| RAG 应参与 pretraining/distillation | LMLM 强力支持这个方向 |
| OTA DB 解决 cutoff | 比 OTA LoRA 更新事实更干净 |
| Ouro 2.6B≈8B | 官方实验确实支持这一量级，但不能理解成所有维度等价 |

最后一个我认为很重要的新推论

如果真的按照这个方向做，最佳 ROM backbone 很可能会比 Ouro 还要“小”，但循环更多。

因为 Ouro 的 cost function 仍然是为 GPU/常规 accelerator 训练的，它必须在 FLOPs 和参数之间找传统平衡。

而你的 ASIC cost curve可能是：

ROM bit
≫
reusing existing MAC
ROM bit≫reusing existing MAC

于是 optimum 可能从：

2.6B × 4 loops

进一步移动到类似：

1B × 8 loops + depth LoRA

或者：

0.5B–1.5B shared core + sparse experts + 4–12 adaptive loops

再把 factual memory 大量移到外部 DB。

这件事情不能靠今天的模型 benchmark 猜出来，必须建立真实的 mm² / pJ / latency cost model，然后让 architecture search 和 distillation 一起跑。这反而是我觉得最值得做的一项研究：找到 “每 mm² immutable silicon 的最优 intelligence architecture”，而不是简单验证哪一个现成小模型最适合烧进去。

---

## Turn 07

### User *(Msg #13)*

这思想如何在FPGA验证，ROM也可以stacking 吗

### ChatGPT *(Msg #14)*

可以，而且我认为 FPGA 是这套思想最合适的第一阶段验证平台。但要把“验证算法思想”和“验证最终 ROM 物理实现”分开。FPGA 能很好地验证前者，后者需要 ASIC/3D test chip 才能真正回答。

FPGA 上怎么验证

我会先搭一个“假 ROM LPU”，把整个 memory hierarchy 人为限制成你未来芯片的样子：

Plain text
              ┌──────────────────────────┐
              │ Fixed backbone weights   │
              │ BRAM / URAM / HBM        │
              │ 写入后逻辑上只读          │
              └─────────────┬────────────┘
                            │
                   recurrent compute core
                            │
          ┌─────────────────┼─────────────────┐
          │                 │                 │
      depth-LoRA        task-LoRA          KV/state
       BRAM/RAM          BRAM/RAM           SRAM
          │
          └─────────────────┬─────────────────┘
                            │
                      RAG interface
                            │
                     SSD / host memory

重点不是 FPGA 的 BRAM 真的是 ROM，而是编译之后不允许 backbone weights 改变。这样就可以逼着模型/编译器面对与你未来 mask-ROM ASIC 类似的约束。

我会验证四个变量：

固定 backbone 大小：例如 0.5B / 1B / 2B equivalent。
recurrence depth：1 / 2 / 4 / 8 / 12 loops。
每轮 LoRA rank：0 / 4 / 8 / 16 / 32。
外部知识比例：多少事实进入 RAG，而不是 backbone。

最终不是只测 perplexity，而测：

task capability
fixed-weight bits
fixed-weight bits
task capability
	​


以及：

capability
DSP
+
BRAM
+
bandwidth
+
latency
DSP+BRAM+bandwidth+latency
capability
	​


这才真正对应你的 ASIC objective。

FPGA 第一版甚至不需要 HBM

可以先用一个大型 FPGA，把一部分权重放 DDR，人为限制接口带宽。

例如：

Plain text
DDR/HBM
  │
  │ bandwidth throttle
  ▼
weight-cache
  │
  ▼
FPGA compute fabric

然后测：

传统 2B model 跑一次

vs.

500M shared model 跑四次 + depth LoRA

在相同“固定权重 footprint”下谁更强。

这已经能验证最重要的 architecture hypothesis。

如果结果成立，再上 HBM FPGA。

HBM FPGA 会非常有用

AMD Versal HBM 目前可以提供最高约 819 GB/s HBM 带宽、最高 32GB 容量；HBM DRAM 与 FPGA die 通过 silicon interposer 集成。
AMD Documentation
+1

Intel Agilex 7 M-Series 也有封装内 HBM2E，官方称单 stack 最高约 410GB/s，整机 memory hierarchy 理论可超过 1TB/s。
Intel
+1

所以你完全可以拿 HBM FPGA 做一个非常接近这种：

fixed high-bandwidth model store + recurrent compute fabric

的原型。

不过我要强调一个区别：

FPGA HBM

还是：

Plain text
FPGA die
   │
interposer
   │
HBM stack

AMD 官方也是这样描述的。
AMD Documentation

而你最终的 ROM-LPU 如果做到极致，可能是：

Plain text
ROM weight die
↓↓↓↓↓↓↓↓↓↓↓↓
Hybrid Bond
↓↓↓↓↓↓↓↓↓↓↓↓
Compute die

后者的 wire length、energy/bit 和可用总线宽度都会完全不同。

所以 FPGA 测的是architecture behavior，不是最终能效。

ROM 能不能 stacking？
可以。

而且我认为这可能是你这个想法最终非常重要的一步。

没有任何物理原因规定：

只有 DRAM 才能 3D stack。

Hybrid bonding/TSV 本质上连接的是两个 silicon die。

上面的 die 可以是：

DRAM
SRAM
NAND
NOR
analog
logic
ROM / hard-wired weight array

所以完全可以想象：

Plain text
┌─────────────────────┐
│ Weight ROM die #2   │
├─────────────────────┤
│ Weight ROM die #1   │
├─────────────────────┤
│ Compute / SRAM die  │
└─────────────────────┘

然后数万甚至几十万个垂直连接。

而且 ROM stacking 可能比“ROM 和 compute 同一个 die”更合理

这是我觉得特别值得研究的地方。

你前面提到 Taalas HC1：

815 mm² N6。

假设很大一部分面积来自固定模型信息，那么把所有权重和 compute 都放在昂贵的 N6 logic wafer 上，其实不一定经济。

真正合理的架构可能是：

Plain text
          Cheap process
       ┌────────────────┐
       │ ROM weight die │
       │ 28nm / 40nm?   │
       │ gigantic area  │
       └───────┬────────┘
               │
          hybrid bond
        millions of wires
               │
       ┌───────▼────────┐
       │ compute die    │
       │ 3nm / 5nm      │
       │ MAC + SRAM     │
       │ control        │
       └────────────────┘

这样：

Weight die

不需要：

高速晶体管
FinFET
超高逻辑密度

它主要需要：

极高 bit density
足够的 read current
巨量 vertical I/O

所以完全可以用便宜很多的 mature node。

Compute die

才用昂贵先进节点。

这就是 classic heterogeneous integration。

这甚至可能比 HBM 更适合模型权重

HBM 的成本是为了：

可读 + 可写 + refresh + arbitrary addressing

但如果 weights 永远不改：

你根本不需要：

sense/write circuitry 的一部分功能
refresh
retention refresh controller
write drivers
DRAM timing machinery
复杂 memory protocol

你只需要：

给我地址 → 返回固定 bits。

理论上固定 weight layer 可以非常简单。

因此：

𝐸
ROM read
<
𝐸
DRAM read
E
ROM read
	​

<E
DRAM read
	​


很可能是成立的，而且如果垂直连接非常宽：

𝐵
𝑊
=
𝑁
vertical wires
×
𝑓
BW=N
vertical wires
	​

×f

不需要每根线跑很高频。

这和 RK182X 3D DRAM 的哲学其实很像：

用巨大接口宽度代替超高速 I/O。

一个很激进但很有吸引力的结构

我反而会考虑做：

Plain text
                Weight ROM Die
        ┌─────────────────────────┐
        │ block 0 │ block 1 │ ...│
        │ billions of fixed bits │
        └─────────────────────────┘
          ↓ ↓ ↓ ↓ ↓ ↓ ↓ ↓ ↓
             Hybrid bonding
          ↓ ↓ ↓ ↓ ↓ ↓ ↓ ↓ ↓
        ┌─────────────────────────┐
        │       Compute Die       │
        │                         │
        │ MAC arrays              │
        │ KV SRAM                 │
        │ LoRA SRAM               │
        │ recurrent state         │
        │ routing                 │
        └─────────────────────────┘

甚至不是传统“memory bus”。

可以把 weight ROM 物理上按 MAC tile 对齐：

Plain text
ROM tile
   ↓
MAC tile

ROM tile
   ↓
MAC tile

ROM tile
   ↓
MAC tile

每个 compute tile 正上方就是自己的权重。

那么：

weight movement distance
→
tens of 
𝜇
𝑚
weight movement distance→tens of μm

而不是毫米甚至 PCB 级距离。

这可能会非常恐怖地省能耗。

甚至可以 stacking 多层 ROM

如果 bonding / thermal / yield 能接受：

Plain text
ROM layer 3
────────────
ROM layer 2
────────────
ROM layer 1
────────────
Compute

这就非常像：

3D NAND，但每个 bit 是 neural weight

当然工艺完全不同，但系统思想类似。

而且这里 looped transformer 的意义更大：

假设：

普通模型

需要 8B parameters：

Plain text
ROM
ROM
ROM
ROM
Compute

而 recursive model：

2B parameters × 4 loops：

Plain text
ROM
Compute

得到类似能力。

你直接少掉很多 3D layers。

这就是：

recurrence reduces physical silicon volume
recurrence reduces physical silicon volume
	​


不仅是 die area。

这个 metric 很有意思：

Capability
/
𝑚
𝑚
3
Capability/mm
3

而不是 Capability/mm²。

不过 ROM stacking 有三个真正的大问题
1. Yield

如果：

compute die 良率 80%
ROM die 良率 90%
bonding yield 95%

整体：

0.8
×
0.9
×
0.95
=
68.4
%
0.8×0.9×0.95=68.4%

如果 stack 三层 ROM：

0.8
×
0.9
3
×
0.95
3
0.8×0.9
3
×0.95
3

会继续恶化。

所以必须采用 known-good-die 或 wafer repair/redundancy。

2. ROM 错一个 bit 怎么办？

DRAM 有 redundancy。

ROM weight 也必须设计：

spare rows
spare columns
ECC
remap tables

否则几十 Gbit：

只要一个 defect 就报废整颗 800mm² 芯片

不现实。

所以实际上会是：

Plain text
physical ROM
    +
ECC
    +
spare blocks
    +
logical weight mapping

并不是完全“裸 ROM”。

3. Mask economics

这个问题可能比技术更严重。

如果每个模型都需要：

一个新的 ROM mask set

那么：

Plain text
Model v1 → mask A
Model v1.1 → mask B
Model v2 → mask C

先进节点 mask 极贵。

这也是为什么你的：

small recursive universal backbone + RAM/Flash LoRA + RAG DB

特别重要。

它减少的并不只是 silicon area。

还减少：

模型更新导致的 retapeout frequency
模型更新导致的 retapeout frequency
	​


也就是说，芯片最好固化的是：

长期稳定的 computation primitive / cognitive prior

而不是：

2026 年某个 Qwen checkpoint。

所以 FPGA prototype 我会分三代
Phase 1 — 算法验证

普通大 FPGA：

Plain text
BRAM/DDR fixed weights
+
DSP recurrent engine
+
dynamic LoRA
+
CPU RAG

验证：

固定 bits ↓ 是否可以通过 loops + LoRA + RAG 恢复能力。

Phase 2 — Memory architecture

HBM FPGA：

Plain text
HBM = pretend ROM
+
large compute fabric

对比：

streaming transformer
recurrent transformer
LoRA bandwidth
KV bandwidth
RAG latency

AMD/Intel 的 HBM FPGA 已经足够做到几百 GB/s～约 1TB/s 的实验级 memory bandwidth。
AMD
+1

Phase 3 — 真正硅验证

做一个很小的 test chip：

Plain text
28nm ROM die
      ↓
hybrid bond
      ↓
12/16/22nm compute die

不需要直接做 1B 参数。

哪怕：

32–128MB ROM + 小 transformer

就已经可以测：

pJ/weight
bonding pitch
ROM density
yield
bandwidth/mm²
thermal
ECC overhead

这个数据才可以真正建立你前面说的 ROM-aware architecture cost model。

我甚至觉得，一个很合理的研发路线不是先做“大模型 FPGA demo”，而是先做一个 200M–500M recurrent model + 4～8 loops + per-depth LoRA + RAG，在 FPGA 上系统扫描“固定 bit 数 / LoRA bit 数 / loop 次数 / KV 大小 / RAG bandwidth”五个变量。这样几个月内就可能回答最重要的问题：

在固定 silicon information budget 下，是 2B×1，还是 500M×4，还是 250M×8 更划算？

这个答案会直接决定后面的 ROM stack 应该做多大。

---

## Turn 08

### User *(Msg #15)*

ROM可以通过容量换redudancy啊

### ChatGPT *(Msg #16)*

对，而且我觉得这是 3D weight-ROM 很关键的优势之一。我上一条把 yield 问题说得偏悲观了。

固定权重 ROM 和普通 logic 最大的不同是：它有极强的可替代性，而且你根本不需要要求 physical bit = logical weight bit 一一对应。

最简单就是做成：

Physical ROM capacity
>
Model weight capacity
Physical ROM capacity>Model weight capacity

例如需要 32 Gbit 权重，就做：

32
 Gbit logical
+
2
 Gbit spare
32 Gbit logical+2 Gbit spare

然后切成很多独立 bank：

Plain text
ROM die

Bank 0   ✓
Bank 1   ✓
Bank 2   ✗  ──┐
Bank 3   ✓     │ remap
...            ↓
Bank 8191 ✓   Spare 0
             Spare 1
             Spare 2

这样一个 bank 出问题不需要报废 die。

而且 mask ROM 比 RAM 更容易玩这个游戏

因为权重出厂之后永远不变。

所以你甚至不一定需要复杂的 runtime remapping hardware。

wafer test 后知道：

Plain text
bad block = 173, 922, 4105

最终 package 可以永久保存一个极小的：

Plain text
173  → spare A
922  → spare B
4105 → spare C

映射表。

甚至这个 mapping 本身都可以 OTP/eFuse 固化。

因此 datapath 看到的永远还是连续的 logical weight address。

更激进：模型本身就可以参与 redundancy

这个我觉得反而特别有意思。

传统 memory 的要求是：

bit 1234 坏了 → 必须恢复 bit 1234。

但 neural network 没那么严格。

假设一个 ROM tile 坏了，你未必一定要把原始 weight 完全恢复。

可以在 wafer test 得到 defect map 后：

𝐷
=
{
bad cells / bad rows / bad tiles
}
D={bad cells / bad rows / bad tiles}

然后做一次 defect-aware post-training optimization：

𝑊
∗
=
arg
⁡
min
⁡
𝑊
𝐿
(
𝑊
)
s.t. 
𝑊
𝐷
=
available physical states
W
∗
=arg
W
min
	​

L(W)s.t. W
D
	​

=available physical states

也就是说：

让模型适应芯片缺陷，而不完全让芯片适应模型。

这非常符合我们前面讲的 hardware-model co-optimization。

甚至可以把“坏 ROM”当 pruning mask

比如一个 256×256 weight tile：

Plain text
████████████████
██████X█████████
████████████████
██X█████████████
████████X███████

传统 memory：

三个 X 必须 ECC/redundancy 修复。

神经网络：

我直接把这些 weight constraint 成 0，再 fine-tune。

如果只是非常低的 defect density，模型可能几乎感觉不到。

于是可以形成三级 repair：

Level 1：模型吸收 defect

少量坏 bit / cell → defect-aware fine-tune。

Level 2：ECC

随机少量错误 → ECC。

Level 3：physical redundancy

坏 row / bank / tile → spare block remap。

这样 physical redundancy overhead 可能非常低。

Looped Transformer 在这里又出现一个额外优势

假设普通模型需要：

8
𝐵
×
4
𝑏
𝑖
𝑡
=
32
𝐺
𝑏
𝑖
𝑡
8B×4bit=32Gbit

而 recursive backbone：

2
𝐵
×
4
𝑏
𝑖
𝑡
=
8
𝐺
𝑏
𝑖
𝑡
2B×4bit=8Gbit

如果能力接近，那么在同一个 ROM die area 里，你不是必须把剩下的 24Gbit 都删掉。

完全可以做：

Plain text
8 Gbit     useful weights
2 Gbit     redundancy
1 Gbit     ECC / metadata
────────
11 Gbit physical ROM

即使给 25% redundancy overhead，仍远小于原来 32Gbit。

所以 recursive architecture 给你的不仅是：

smaller die
smaller die

还可以换成：

same die → dramatically higher yield
same die → dramatically higher yield
	​


这对 3D stacking 特别重要。

3D stack 甚至可以做 die-level redundancy

假设需要两个 weight layers：

Plain text
ROM A
ROM B
Compute

可以封装：

Plain text
ROM A
ROM B
ROM C (spare capacity)
Compute

逻辑地址并不关心某个 weight 来自哪个 physical layer。

于是：

Plain text
logical block 0 → A:37
logical block 1 → A:38
logical block 2 → B:12
logical block 3 → C:91

这实际上已经不像传统 ROM。

更像：

3D immutable neural-weight storage fabric

只不过 programming 发生在制造阶段。

还有一个更有意思的可能：Known-good-capacity，而不是 Known-good-die

传统 3D packaging 想：

我要一颗完美的 KGD。

你的 weight ROM 可以改成：

我不要求这颗 die 完美，只要求它有 ≥ X Gbit 可用容量。

例如一颗物理 12Gbit ROM die：

Plain text
Die #1 → 11.7Gbit good → PASS
Die #2 → 11.1Gbit good → PASS
Die #3 → 10.5Gbit good → PASS
Die #4 →  8.2Gbit good → FAIL

如果模型只需要 10Gbit：

前三颗全是合格品。

然后 packaging/test 阶段产生每颗芯片自己的 physical mapping。

这会显著改变大面积 ROM die 的 yield economics。

甚至模型 checkpoint 都不需要 bit-identical

这个才是最“AI-native”的玩法。

Chip A：

𝑊
𝐴
W
A
	​


Chip B：

𝑊
𝐵
W
B
	​


不要求：

𝑊
𝐴
=
𝑊
𝐵
W
A
	​

=W
B
	​


只要求：

𝑄
𝑢
𝑎
𝑙
𝑖
𝑡
𝑦
(
𝑊
𝐴
)
≈
𝑄
𝑢
𝑎
𝑙
𝑖
𝑡
𝑦
(
𝑊
𝐵
)
Quality(W
A
	​

)≈Quality(W
B
	​

)

所以 wafer sort 后：

Plain text
Chip A defect map
        ↓
final tuning
        ↓
Checkpoint A

Chip B defect map
        ↓
final tuning
        ↓
Checkpoint B

当然，如果是传统 mask-programmed ROM，每颗 die 无法在流片之后写入不同 checkpoint，所以不能直接这么干；但如果采用部分 mask-fixed backbone + OTP/eFuse/Flash correction layer，就非常有意思：

𝑊
effective
=
𝑊
ROM
+
Δ
𝑊
repair
W
effective
	​

=W
ROM
	​

+ΔW
repair
	​


而这个：

Δ
𝑊
repair
ΔW
repair
	​


甚至可以和我们前面讨论的 LoRA hardware 共用。

于是动态 LoRA engine 一下承担三个任务：

Δ
𝑊
=
Δ
𝑊
depth
+
Δ
𝑊
defect
+
Δ
𝑊
task
ΔW=ΔW
depth
	​

+ΔW
defect
	​

+ΔW
task
	​

	​


也就是：

depth specialization + silicon repair + task adaptation。

这个组合我觉得比单纯“ROM 多做几个 spare row”更有研究价值，因为它真正把 yield engineering 和 model training 合并成一个问题。

而且如果最终要做 FPGA 验证，这个非常容易先实验：人为随机制造 bit/row/tile defect map，然后比较 传统 ECC/remap、defect-aware fine-tuning、repair-LoRA，以及三者混合需要多少 redundancy 才能维持模型质量。这个实验甚至不需要等 FPGA，在训练模型上就能先得到第一条 yield-vs-quality 曲线。

---

## Turn 09

### User *(Msg #17)*

ROM需要什么工艺，stacking 的复杂度是不是长电可以handle

### ChatGPT *(Msg #18)*

可以把这件事拆成两个独立问题：ROM wafer 怎么做，以及 ROM wafer 怎么和 compute die 堆起来。这两个环节甚至完全可以由不同厂商完成。

1. Weight ROM 并不需要先进制程

如果这里说的是真正意义上的 mask ROM / contact-programmed ROM，基本单元可以非常简单。它不像 SRAM 需要 6T，也不像 DRAM 需要 capacitor + access transistor。

概念上就是：

Plain text
Word line ───────────────

            │    │       │
            T    T       T
            │            │
Bit line ───────────────────

有/无 connection
        ↓
       0 / 1

具体实现可以通过 contact/via/implant 等层编码数据。

所以一个纯粹的 weight-ROM die 最需要的不是：

3nm transistor performance

而是：

bit density + wafer 成本 + read bandwidth + 足够多的 bonding pads。

因此我反而会优先研究：

28nm / 40nm / 55nm

甚至更成熟的节点。

2. 但这里有一个反直觉问题：节点不能太老

原因不是 transistor，而是 3D I/O pitch。

如果做：

Plain text
ROM die
↓↓↓↓↓↓↓↓↓↓↓↓↓↓
hybrid bond
↓↓↓↓↓↓↓↓↓↓↓↓↓↓
Compute die

真正限制系统性能的可能变成：

vertical interconnect density
vertical interconnect density

假设每个 ROM tile 都希望直接喂一个 MAC array，你可能需要：

几十万～几百万个 die-to-die connections。

所以选择 ROM process 时实际上需要同时优化：

𝐶
t
o
t
a
l
=
𝐶
w
a
f
e
r
+
𝐶
R
O
M
/
m
m
2
+
𝐶
b
o
n
d
i
n
g
+
𝐶
r
o
u
t
i
n
g
C
total
	​

=C
wafer
	​

+C
ROM/mm
2
	​

+C
bonding
	​

+C
routing
	​


而不是简单：

越老的工艺越便宜。

例如 55nm ROM die 便宜，但 die 变得巨大，hybrid-bond interface 又很难做得足够密，最后可能反而不划算。

因此我第一轮 architecture study 会扫：

22 / 28 / 40 / 55nm

找 sweet spot。

3. 甚至不一定要用“标准 foundry ROM IP”

这一点很重要。

你需要的是：

几十 Gbit、只读、超宽读取、为 AI weight streaming 定制的 array。

它和 MCU 里面那种：

256KB boot ROM

完全不是一个产品。

我甚至会把它设计成：

Plain text
         ROM Die
┌───────────────────────────┐
│ ROM bank │ ROM bank │ ROM │
├──────────┼──────────┼─────┤
│ ROM bank │ ROM bank │ ROM │
├──────────┼──────────┼─────┤
│ ROM bank │ ROM bank │ ROM │
└─────↓────────↓────────↓────┘
      ↓        ↓        ↓
   vertical hybrid-bond I/O
      ↓        ↓        ↓
┌───────────────────────────┐
│ MAC tile │ MAC tile │ MAC │
│          Compute Die      │
└───────────────────────────┘

也就是说 ROM floorplan 本身就跟下面 compute die floorplan co-design。

这会比传统 memory interface 有意思得多。

4. 长电科技：从公开能力看，复杂度是能 handle 的

这一点我查下来比我原先预期更乐观。

长电科技 JCET 公开的 XDFOI 技术平台本身就是面向 2.5D/3D heterogeneous integration 的。

他们公开列出的能力包括：

TSV
RDL
wafer-level processing
chiplet integration
2.5D/3D packaging
high-density interconnect

长电自己的技术资料还明确讨论 Wafer-to-Wafer / Chip-to-Wafer hybrid bonding，以及 Cu-Cu direct bonding 在 3D integration 中的应用。

所以如果问题只是：

长电有没有技术能力把 ROM die 和 logic die 做 3D integration？

我的答案是：

从公开技术能力看，有。

5. 但要区分两种完全不同的 stacking

如果你的设计只需要：

Plain text
ROM die
    │
 microbumps
    │
interposer/RDL
    │
compute die

这个难度已经属于今天成熟先进封装的范围。

长电肯定是值得谈的供应商之一。

但如果你的目标是：

Plain text
ROM wafer
████████████████
↓↓↓↓↓↓↓↓↓↓↓↓↓↓↓↓  1~5 µm pitch
████████████████
Compute wafer

也就是：

超细 pitch Cu-Cu hybrid bonding + W2W/D2W + 数百万连接

要求就高很多。

这已经进入类似：

SoIC
Foveros Direct
DBI
advanced hybrid bonding

这一类工艺领域。

公开资料能证明长电在开发/布局 hybrid bonding，但我没有找到足够证据证明长电目前已经公开量产“微米级 pitch、几十 Gbit ROM-on-logic、百万级垂直 I/O”这种产品。

所以不能简单说：

“交给长电就行。”

更准确是：

长电非常值得作为工程合作方讨论，但具体 pitch / yield / W2W vs D2W / wafer compatibility 必须跟他们的工艺团队确认。

6. 其实第一代产品完全没必要追求 1 μm hybrid bonding

我反而觉得这是一个非常重要的工程选择。

假设 ROM bandwidth 需要：

1
 
𝑇
𝐵
/
𝑠
1 TB/s

并不意味着必须有百万根 wire。

例如：

8192
 
𝑏
𝑖
𝑡
𝑠
×
1
 
𝐺
𝑏
𝑝
𝑠
8192 bits×1 Gbps

已经是：

8192
 
𝐺
𝑏
𝑝
𝑠
=
1.024
 
𝑇
𝐵
/
𝑠
8192 Gbps=1.024 TB/s

所以只需要大约 8k data connections。

哪怕算：

address
clock
ECC
redundancy
power/ground
control

做到 2–5 万个 vertical connections 都已经非常宽裕。

这和“百万级 1μm hybrid bonds”完全是两个难度等级。

7. 第一代甚至可以不用 hybrid bonding

例如：

Plain text
           ROM die
    ┌──────────────────┐
    │  16–32 Gbit ROM  │
    └─●─●─●─●─●─●─●─●─┘
       microbumps
          ↓↓↓
    ┌──────────────────┐
    │   Compute die    │
    │ MAC + SRAM + KV  │
    └──────────────────┘

使用：

TSV + micro-bump + face-to-face / interposer/RDL

如果做到例如：

20
,
000
 
𝑤
𝑖
𝑟
𝑒
𝑠
20,000 wires

每根只跑：

500
 
𝑀
𝑏
𝑝
𝑠
500 Mbps

理论 aggregate：

20
,
000
×
500
𝑀
𝑏
𝑝
𝑠
=
10
𝑇
𝑏
𝑝
𝑠
=
1.25
𝑇
𝐵
/
𝑠
20,000×500Mbps=10Tbps=1.25TB/s

已经足够夸张。

而且单 wire 不需要高速 PHY。

这正好类似我们前面研究 RK182X 时看到的设计哲学：

用宽度换频率。

8. 这样的话长电就非常现实了

第一代产品可以是：

Plain text
28nm/40nm ROM wafer
          │
          ▼
       ROM die
          │
    TSV / microbump
          │
          ▼
   6/12/16nm Logic
          │
          ▼
     package substrate

这类 heterogeneous integration 明显更接近长电现有 XDFOI / TSV / 3D packaging 能力范围，风险远小于第一代就挑战 1μm Cu-Cu bonding。

而且对你的 architecture 来说可能根本不需要后者。

9. 真正让我担心的反而不是 stacking，而是 ROM wafer

这是目前我认为最需要验证的一环。

长电解决的是：

package / 3D integration。

但是你还需要一家 foundry 愿意给你做：

16–40 Gbit 级 custom mask ROM wafer。

普通 foundry ROM compiler 未必是为这种容量设计的。

你需要和 foundry 讨论：

① ROM bitcell density

例如：

𝐹
2
/
𝑏
𝑖
𝑡
F
2
/bit

到底多少。

② mask programmable layer

最好最后一两层才决定模型。

否则每换模型需要重跑大量 wafer process，经济性很差。

理想状态类似：

Plain text
Common wafer process
       │
       │  transistor / FEOL
       │
       │  common BEOL
       ▼
───────────────
Model A mask
Model B mask
Model C mask
───────────────
       │
       ▼
final ROM wafer

越晚 programming，库存经济性越好。

10. 这甚至可能形成一个非常漂亮的供应链

比如：

Plain text
Foundry A
28/40nm
Custom ROM wafer
       │
       ▼
ROM wafer sort
       │
       ▼
Known-good ROM die
       │
       │
       ├──────────────┐
       │              │
       ▼              ▼
                    Foundry B
                    5/6/12nm
                    Compute die
                       │
       ┌───────────────┘
       ▼
      JCET
3D integration
TSV/microbump
RDL/package/test
       │
       ▼
   ROM-LPU

这就完全不要求 ROM foundry 和 compute foundry 是同一家。

甚至：

ROM = 中国成熟节点

Compute = TSMC / Samsung / 中国先进节点

3D package = 长电

技术上完全可以成为 heterogeneous supply chain。

我现在最想先拿到的其实是一个数字

不是 bandwidth，也不是 TOPS。

而是：

Gbit of mask ROM / mm
2
Gbit of mask ROM / mm
2
	​


在 28nm / 40nm / 55nm 上到底能做到多少。

因为有了这个数字，我们马上就能算：

例如 2B parameters × 3bit = 6Gbit：

究竟需要

20 mm²？50 mm²？100 mm²？300 mm²？

然后才能真正比较：

2B ROM
×
4
 
𝑙
𝑜
𝑜
𝑝
𝑠
2B ROM×4 loops

和

8B ROM
×
1
 
𝑙
𝑜
𝑜
𝑝
8B ROM×1 loop

哪个在 $/chip、mm²、yield、pJ/token 上占优势。

这一步我认为比继续讨论 hybrid bonding pitch 更优先——ROM bit density 一旦知道，整个商业模型基本就能开始算了。

---

## Turn 10

### User *(Msg #19)*

ROM也可以换

### ChatGPT *(Msg #20)*

可以，ROM 也可以“换”，只是要看你说的是哪一层意义上的换。

如果是传统 mask ROM，单颗芯片出厂后内容本身不能改；但系统完全可以通过别的方式实现“可更换 ROM”。最直接的做法是把 weight ROM 做成独立 die/package，不和 compute die 永久一体化：

Plain text
Compute die
   │
high-bandwidth interface
   │
replaceable ROM die/package

这样升级模型时不是改 ROM 内容，而是换一颗新的 ROM die/package。这有点像“模型 cartridge”。

更进一步，如果是 2.5D interposer 或可拆分封装，甚至可以让：

compute die 长寿命
ROM die 每代模型更新
LoRA / KV / RAG 保持动态

这样比每次模型更新都重新 tape-out 整颗大芯片合理很多。

真正有意思的是可以做成几级可变性：

永久固定层：最稳定的 recursive backbone，mask ROM。
可替换 ROM 层：模型大版本升级时换 die / package。
Flash 层：深度 LoRA、domain adapter、agent policy。
SRAM 层：运行时 LoRA、KV、state。
外部数据库：事实知识 OTA 更新。

所以不是“ROM=永远不能升级”，而是：

ROM 内部不可写，但 ROM 模块本身可以替换。

这反而可能带来一种很特殊的产品架构：compute baseboard 不变，模型以“ROM module”形式升级。对服务器、机器人、工业设备尤其合理，因为这些设备本来就允许维护期更换模块。

甚至还可以设计双 ROM：

Plain text
ROM-A
ROM-B
  │
selector
  │
compute

运行时切不同 backbone，而不需要 SRAM 装完整模型。或者一颗封装里堆多个 ROM layer，通过选择器启用不同 layer。

所以“可换 ROM”会进一步削弱 mask-ROM 最大的商业劣势。真正要比较的是：

更换 ROM 模块成本
𝑣
𝑠
HBM/DRAM + 通用 accelerator 成本
更换 ROM 模块成本vsHBM/DRAM + 通用 accelerator 成本

如果 ROM 模块足够便宜，而且几年才升级一次，整个经济模型会非常不同。

---

## Turn 11

### User *(Msg #21)*

我是说ROM本身就有mask流程，在这个产品生命周期内我可以换ROM也就是更新权重

### ChatGPT *(Msg #22)*

对，你这个理解是对的。你说的“换 ROM”不是现场 OTA，而是产品生命周期内通过重新出 ROM mask / ROM wafer 来发布新的权重版本。这其实让整个方案比“模型一旦固化就永远不能更新”灵活得多。

关键在于：权重由哪一层 mask 编程。

如果 ROM cell 设计成 contact/via-programmed ROM，理想情况是基础 wafer 的大部分流程完全相同，模型权重只由较后的一个或少数 mask layer 决定：

Plain text
共同的 ROM base wafer
FEOL
│
├── transistor array
├── common interconnect
│
└── Model-specific mask
       │
       ├── Weights v1
       ├── Weights v2
       ├── Weights v3
       └── Weights v4

于是产品生命周期可以变成：

Plain text
2028 Q1
Backbone v1
↓
ROM Mask v1
↓
production

2028 Q3
重新训练 / 蒸馏
↓
Backbone v1.1
↓
ROM Mask v1.1
↓
新的 ROM wafer

2029
Architecture 不变
↓
Backbone v2 weights
↓
ROM Mask v2

compute die 根本不用重新 tape-out。

这点非常重要。

甚至 compute die 可以库存，ROM die 后决定模型

如果采用 chiplet/3D heterogeneous integration：

Plain text
        Model-specific
        ┌──────────────┐
        │ Weight ROM   │ ← cheap mature node
        │ mask v1/v2/v3│
        └──────┬───────┘
               │
         3D / 2.5D
               │
        ┌──────▼───────┐
        │ Compute Die  │ ← expensive advanced node
        │ 固定设计      │
        └──────────────┘

昂贵的 compute die 一次 tape-out。

以后模型更新只重新生产便宜的 ROM die。

因此整个商业模型从：

Model = ASIC

变成：

Architecture = ASIC，Checkpoint = ROM mask。

我觉得这是更准确的定义。

这也改变了我们前面对 knowledge cutoff 的讨论

我之前把 ROM 的 knowledge cutoff 看得稍微严重了一点。

实际上可以有三个更新周期：

小时/天级：

RAG database OTA。

周/月级：

Flash/RAM LoRA、agent policy、domain adapters。

半年/年级：

重新训练整个 backbone → 新 ROM mask → 新硬件 revision。

所以 ROM 并不意味着：

“2027 年 tapeout 后模型永远停在 2027。”

而是：

“已经卖出去的芯片 backbone 不变，但新生产的同型号/新 revision 可以不断使用新的 checkpoint。”

这跟汽车 ECU、游戏机 silicon revision、手机 SoC stepping 的思路很接近，只不过你的 revision 内容主要是 AI weights。

甚至可以把 ROM mask update 做成软件 release 一样

假设 compute architecture 定义一个固定：

Weight ISA / Weight Layout ABI

例如：

Plain text
ROM Header

Architecture ID
Quantization format
Block count
LoRA interface version
RAG interface version
ECC map
Weight layout
Model revision

那么训练团队输出：

Plain text
model.ckpt
    ↓
quantize
    ↓
ROM compiler
    ↓
physical weight map
    ↓
ECC / redundancy mapping
    ↓
mask data

最后变成：

𝐶
ℎ
𝑒
𝑐
𝑘
𝑝
𝑜
𝑖
𝑛
𝑡
→
𝑅
𝑂
𝑀
𝐶
𝑜
𝑚
𝑝
𝑖
𝑙
𝑒
𝑟
→
𝐺
𝐷
𝑆
/
𝑀
𝑎
𝑠
𝑘
Checkpoint→ROMCompiler→GDS/Mask
	​


这其实很漂亮。

模型团队不需要懂整个 chip physical design；ROM compiler 就相当于模型 checkpoint 和 semiconductor manufacturing 之间的编译器。

真正关键的是把 model-specific mask 放多晚

这里才是我要认真研究的地方。

如果你的 ROM 权重需要在 FEOL implant 就决定：

Plain text
model update
→ 几乎重新跑整个 wafer

lead time 和 WIP 风险就比较大。

如果可以做到 contact-programmed / via-programmed ROM：

Plain text
generic base wafer
████████████████

       ↓

model-specific via/contact mask
       ↓

Weight v37

那么你甚至可以提前制造 generic ROM base wafers。

等模型冻结以后再完成 model-specific BEOL。

这会极大改善供应链。

理想情况是：

𝑇
model freeze
→
packaged silicon
T
model freeze→packaged silicon
	​


从完整 wafer cycle 的数月，缩短到后段工艺 + packaging/test。

这也让 mature-node ROM + advanced compute 更有吸引力

假设：

Compute die：N4/N6，三年不变

ROM die：28nm，半年换一次 mask

那你不会为了更新权重重新支付昂贵的 N4/N6 full mask set。

真正频繁变化的 mask 在便宜的 28nm ROM wafer 上。

所以我会把产品设计原则改成：

Expensive silicon = architecture
Expensive silicon = architecture
	​

Cheap mask-programmed silicon = weights
Cheap mask-programmed silicon = weights
	​

Flash/RAM = adapters
Flash/RAM = adapters
	​

SSD/database = knowledge
SSD/database = knowledge
	​


这个 hierarchy 比单纯的“model-in-silicon”合理得多。

而且这反过来说明，3D stacking 的价值可能不仅仅是 bandwidth。它其实把“容易变化的大量权重”和“昂贵但稳定的计算架构”物理上解耦了：

Plain text
          每 6~12 月可更新
        ┌─────────────────┐
        │ Weight ROM Die  │
        │  cheap process  │
        └────────┬────────┘
                 │ 3D
        ┌────────▼────────┐
        │ Compute Die     │
        │ expensive node  │
        │ 3~5 year life   │
        └─────────────────┘

所以我们下一步真正应该查的已经不是“ROM 能不能做”，而是一个非常具体的半导体制造问题：

28/40nm 上，哪种 ROM cell 能做到最高 bit/mm²，同时只需要最后 1–2 张 contact/via masks 来决定数据？这些 mask 的 NRE 和从 weight freeze → wafer out 的周期是多少？

这个数字一出来，你这个方案的 模型更新经济性基本就能定量算了。

---

## Turn 12

### User *(Msg #23)*

例如模型规模也就是权重规模基本是固定的，比如qwen 3.5 3.8 都有27B，27B上每年模型性能都在提升，或者每年我都可以蒸馏frontier model

### ChatGPT *(Msg #24)*

对。这样定义以后，我觉得这个产品逻辑反而清楚很多：你不是把某个模型永久固化，而是把“27B 这个固定 silicon budget”产品化。

比如硬件从第一天就定义：

𝑁
ROM
=
27
𝐵
×
𝑏
avg
N
ROM
	​

=27B×b
avg
	​


假设最终找到 3–4 bit 的合适量化点，那么 ROM physical capacity、读取宽度、MAC 数量、NoC、SRAM/KV、LoRA engine 全部围绕这个 envelope 固定。

以后变的是 checkpoint，而不是 hardware architecture。

可以把它理解成“27B hardware class”

产品生命周期可能变成：

Plain text
2028
Frontier teacher
      ↓ distill
27B Student v1
      ↓
ROM mask v1
      ↓
┌───────────────────┐
│ 27B ROM            │
│ Compute Die Gen 1  │
└───────────────────┘

2029
更强 Frontier teacher
      ↓ distill
27B Student v2
      ↓
ROM mask v2
      ↓
┌───────────────────┐
│ 27B ROM v2         │  ← 换
│ Compute Die Gen 1  │  ← 不变
└───────────────────┘

2030
更强模型架构/训练方法
      ↓ distill
27B Student v3
      ↓
ROM mask v3

这和传统 ASIC 最大的区别就是：

silicon architecture 固定 ≠ model capability 固定。

只要模型 architecture ABI 不变，你每年都可以重新训练/蒸馏一次。

而且历史上“同参数量能力持续上涨”恰恰对这种产品有利

你举 27B 很合适。

真正应该押注的不是：

“2026 年这个 27B 模型足够好了。”

而是：

未来几年，在固定 27B active/fixed parameter budget 下，训练算法、teacher、数据、蒸馏、post-training、architecture 都会继续改善。

因此同一颗 compute die 的实际产品能力可以随着 ROM revision 增长。

这有点像：

Hardware Gen1
+
Model Gen1
Hardware Gen1+Model Gen1

一年后：

Hardware Gen1
+
Model Gen2
Hardware Gen1+Model Gen2

而不是传统 accelerator：

Hardware Gen1
+
任意模型
Hardware Gen1+任意模型

你牺牲的是即时可编程性，换来极高 inference efficiency；但是保留了制造周期尺度的可编程性。

这个 distinction 非常重要。

Frontier → 固定 backbone 的蒸馏可能才是公司的核心资产

我甚至觉得真正的 moat 未必是 ROM 本身。

可能是一个不断运行的：

Frontier Model
→
ROM-native Student
→
Mask
Frontier Model→ROM-native Student→Mask
	​


pipeline。

比如你的硬件定义一种自己的 27B architecture：

Plain text
ROM-27 Architecture

• recurrent/looped backbone
• hybrid linear + sparse attention
• MLA-like KV compression
• hardware-native quantization
• fixed MoE routing structure
• per-depth LoRA
• RAG-native interfaces
• agent state

每年最好的 teacher 在变：

Plain text
Teacher 2028
     ↓
distillation

Teacher 2029
     ↓
distillation

Teacher 2030
     ↓
distillation

但最终全部被压进：

Plain text
ROM-27 ABI

那么你其实不需要追随 Qwen/DeepSeek/GLM 每一代具体 architecture。

这也是你前面提出 hardware-kernel-model architecture co-optimization 真正重要的地方。

甚至我不会叫它“27B model”

因为如果用了 looped architecture，“27B”会变得有点误导。

假设 physical ROM 实际只有：

7
𝐵
×
4
𝑏
𝑖
𝑡
7B×4bit

但 recurrent core 跑 4 次，配合不同 depth LoRA。

传统意义可能有人说它是“7B”。

但从你的产品角度，更重要的是：

X Gbit immutable model budget
X Gbit immutable model budget
	​


比如直接定义：

ROM-128G

128 Gbit 固定权重 silicon budget。

然后 architecture search 自己决定这 128Gbit 怎么用：

方案 A

27B × ~4bit

方案 B

14B shared backbone + adapters

方案 C

7B recurrent × 4 loops

方案 D

10B shared + 4B sparse experts

最终哪个在：

𝑄
𝑢
𝑎
𝑙
𝑖
𝑡
𝑦
/
𝑚
𝑚
2
Quality/mm
2

最好，就用哪个。

这样不会人为被“27B”绑住。

每年甚至可以同时改变模型 architecture 的一部分

只要 compute substrate 足够通用。

这是设计 compute die 时一个很关键的 tradeoff。

不要 hardwire 到：

“Qwen3.5 27B 有 64 layers、hidden size X，所以做 64 个这样的 engine。”

而应该 hardwire 到更底层：

Plain text
MatMul primitives
Linear attention primitive
Sparse attention
Normalization
Activation
MoE routing
Low-rank update
Recurrent state
KV compression
Retrieval

然后保留一个非常轻量的 instruction/control layer。

于是：

ROM v1

可能实现 architecture A。

ROM v2

改变：

routing
depth adapters
attention coefficients
recurrence behavior
experts
weights

形成 architecture A.5。

只要没有超出 compute die primitive set。

所以应该把：

model ABI
model ABI

定义在比 Transformer architecture 更低一级。

这会形成一种很有意思的“年度 silicon model release”

消费者手里的旧芯片当然不会自动变。

但是新生产批次可以持续升级：


| Hardware | ROM | 能力 |
| --- | --- | --- |
| Gen1 compute | Model 2028 | 第一代 |
| Gen1 compute | Model 2029 | ↑ |
| Gen1 compute | Model 2030 | ↑ |
| Gen2 compute | Model 2031 | 大幅 ↑ |


甚至产品 SKU 可以直接是：

LPU Gen1 / Model R3

而不是今天 GPU 的：

GPU + 用户自己下载模型。

这很像游戏主机：hardware platform 几年不变，但软件能力持续进步——区别只是你的“软件 release”最终经过 compiler 变成了一张 ROM mask。

而 RAG 又进一步延长 compute generation 生命周期

这样我们前面讨论的几层更新速度刚好形成完整体系：

秒级
	
:
	
𝐾
𝑉
/
𝑟
𝑒
𝑐
𝑢
𝑟
𝑟
𝑒
𝑛
𝑡
𝑠
𝑡
𝑎
𝑡
𝑒


天级
	
:
	
𝑅
𝐴
𝐺
/
𝑘
𝑛
𝑜
𝑤
𝑙
𝑒
𝑑
𝑔
𝑒
𝐷
𝐵


月级
	
:
	
𝐿
𝑜
𝑅
𝐴
/
𝑏
𝑒
ℎ
𝑎
𝑣
𝑖
𝑜
𝑟
/
𝑎
𝑔
𝑒
𝑛
𝑡


年级
	
:
	
𝑅
𝑂
𝑀
𝑐
ℎ
𝑒
𝑐
𝑘
𝑝
𝑜
𝑖
𝑛
𝑡


3-5年
	
:
	
𝐶
𝑜
𝑚
𝑝
𝑢
𝑡
𝑒
𝐴
𝑆
𝐼
𝐶
秒级
天级
月级
年级
3-5年
	​

:
:
:
:
:
	​

KV/recurrentstate
RAG/knowledgeDB
LoRA/behavior/agent
ROMcheckpoint
ComputeASIC
	​

	​


我觉得这是目前这套想法最完整的版本。

它实际上解决了“ROM AI 芯片一定会很快过时”这个最直观的反驳：

知识 freshness 靠 RAG；行为变化靠 LoRA；基础模型能力进步靠年度 ROM respin；只有真正需要新的计算 primitive 时才换 compute ASIC。

而且如果未来 frontier teacher 从几万亿美元训练成本产生了更强能力，你不需要自己重新做 frontier pretraining。你的核心任务变成：如何把 frontier capability 最大程度蒸馏进固定的 silicon information/compute envelope。

这可能最终是一个非常不同于 GPU 公司的商业模式：卖的不是“可运行任何模型的算力”，而是持续把最强模型压缩进一个固定功耗、固定成本、固定物理容量的 inference appliance。

---

## Turn 13

### User *(Msg #25)*

写一个详细的报告给我

### ChatGPT *(Msg #26)*

报告已经整理完成，内容覆盖了我们讨论的完整体系：ROM-first 产品定义、年度权重 respin、recursive/looped backbone、depth-wise LoRA、RAG/知识外置、3D ROM stacking、长电封装能力、FPGA 验证路线、关键实验矩阵和主要风险。

我也重新核对了 Taalas、Ouro、Relaxed Recursive Transformer、LMLM、mask ROM 编程方式、长电 3D/TSV 能力等资料，并把“已有证据”和“研究假设”分开写了。

另外已经做过逐页渲染检查，目前是 6 页，表格、中文字体和结构都正常。

如果你接下来准备把这个方向进一步做成项目，我建议下一版报告直接升级成 Feasibility Study / 项目立项版：重点定量计算一个例如 ROM-128G + 7B recurrent ×4 + LoRA + 3D ROM die 的面积、带宽、功耗、wafer 成本、封装成本和 FPGA prototype BOM，把这个想法从 architecture thesis 推到第一版 silicon business case。 

ROM_First_LPU_Report_CN.docx

---

## Turn 14

### User *(Msg #27)*

报告完全没有capture 我们所有的讨论，太简单了，国内有哪些可以做这种高密度ROM的厂家？

### ChatGPT *(Msg #28)*

你这个问题要把“能做普通 ROM IP”和“能和你一起开发几十 Gbit 的高密度 weight-ROM wafer”严格分开。后者国内公开现成产品非常少，但我查到了一条很关键的国产技术线。

第一候选：中芯国际——最现实的量产合作对象

中芯国际 SMIC 历史公开资料明确把 Mask ROM 列在其 memory technology 中，而且其标准逻辑平台有 memory compiler。更直接的是，目前 IP 数据库里仍能找到 SMIC 55LL General VIA ROM Compiler，也就是 55nm、VIA-programmed ROM。
SEC
+1

这和我们的需求非常接近，因为 VIA programmable 意味着：

Plain text
共同 FEOL / 大部分 BEOL
          ↓
   model-specific VIA
          ↓
   Weight checkpoint A

换 VIA mask
          ↓
   Weight checkpoint B

也就是说，年度更新权重只改变后段 mask 这个商业模式在工艺概念上完全成立。

不过标准 SMIC ROM compiler 多半是为 SoC 内 KB/MB 级 ROM 设计的，而我们需要的是：

8–100+ Gbit custom ROM array

所以真正要找 SMIC 谈的不是“买一个 ROM compiler”，而是：

基于 40/55/28nm logic platform 做 custom ultra-high-density mask ROM process/macro。

我目前会把 SMIC 40/55nm 放在第一轮 feasibility 的最高优先级。

第二条线非常有意思：中国已经做过 40nm 超高密度 Mask ROM

这个我认为是今天查到最重要的东西。

中科院上海微系统所 + 上海新储集成电路曾经做过：

40nm diode-cell high-density Mask ROM

而且不是 simulation，论文明确报告了 fabricated silicon。

它不是传统 transistor ROM，而是：

diode cell + contact programming + dual-trench isolation + borderless contact。 
JEIT
+1

实验芯片：

2 Mb ROM
8 × 256 kb subarray
40nm design rule
peripheral logic：2.5V CMOS
diode cell：约 0.017 μm²
array density：0.0268 mm²/Mb
2Mb ROM bit yield：99.8% 
JEIT
+1

这个数字值得马上算一下。

如果单纯按照论文里的 array density：

0.0268
 
𝑚
𝑚
2
/
𝑀
𝑏
𝑖
𝑡
0.0268 mm
2
/Mbit

那么：

1
𝐺
𝑏
𝑖
𝑡
≈
27.44
𝑚
𝑚
2
1Gbit≈27.44mm
2

于是：

32
𝐺
𝑏
𝑖
𝑡
≈
878
𝑚
𝑚
2
32Gbit≈878mm
2

也就是说，如果直接拿 2017 年这个 40nm prototype density：

8B × 4bit = 32Gbit

光 memory array 就接近 880mm²。

这反过来说明我们前面一个判断非常重要：

ROM 并不是“bit 很便宜所以随便放 30B 参数”。

即使 ROM cell 非常简单，几十 Gbit 仍然是巨大的 silicon。

所以 looped / recursive architecture 的价值非常大。

比如：

2
𝐵
×
4
𝑏
𝑖
𝑡
=
8
𝐺
𝑏
𝑖
𝑡
2B×4bit=8Gbit

同样密度下：

8
𝐺
𝑏
𝑖
𝑡
≈
220
𝑚
𝑚
2
8Gbit≈220mm
2

突然就从“巨大 reticle-class die”变成了非常现实的 memory die。

这正是：

Capability per immutable bit
Capability per immutable bit
	​


为什么应该成为我们的核心指标。

而且这个国产 ROM 技术特别符合我们的产品

它不是普通 transistor ROM。

结构大致类似：

Plain text
           Metal
─────────────┬────────────
             │
         Contact   ← 这一层决定 0/1
             │
          Diode
             │
─────────────┴────────────

论文明确说：

contact-programming process 
JEIT

这意味着非常适合：

checkpoint → contact mask

也就是：

Plain text
ROM-LPU Gen1

Common ROM base wafer
       │
       ├── Teacher 2028
       │      ↓
       │   Mask Rev A
       │
       ├── Teacher 2029
       │      ↓
       │   Mask Rev B
       │
       └── Teacher 2030
              ↓
           Mask Rev C

这比 implant-programmed ROM 更符合我们讨论的“年度 checkpoint refresh”。

谁掌握这项技术？

论文作者来自：

中国科学院上海微系统与信息技术研究所

以及：

上海新储集成电路有限公司。 
JEIT
+1

其中宋志棠团队长期做高密度存储、PCRAM、二极管器件和相关集成技术。中科院上海微系统所目前的官方介绍仍把宋志棠的研究方向列为相变存储、高密度存储等。
SIM

这条线对我们而言可能比直接问 foundry：

“你有没有 40nm ROM compiler？”

价值更大。

因为我们真正需要的是：

重新设计一个 AI weight-ROM macro。

而不是传统 MCU boot ROM。

第二个现实 foundry 候选：华力微电子 / 华虹集团

上海华力 HLMC 现在公开提供：

65/55nm → 40nm → 28/22nm

logic platform，而且拥有：

55nm
40nm
28nm
22nm

逻辑/特色工艺能力，以及 eNVM/NOR 等 memory process experience。
HLMC
+1

尤其重要的是它有：

55nm / 40nm / 28nm logic

以及完整的：

mask service + IP solution + MPW + foundry service。 
HLMC

所以如果目标是：

“在 40nm logic platform 上开发 custom diode/contact-programmed ROM”

华力其实非常值得谈。

而且上海微系统所就在上海。

从产业协作角度：

Plain text
上海微系统所
    │
high-density ROM architecture
    │
    ▼
华力 / SMIC
    │
40nm custom process
    │
    ▼
长电
    │
3D stack
    ▼
Compute die

是一条非常自然的国产 prototype 路线。

注意：我没有找到公开证据证明华力已经提供现成的这种高密度 diode Mask ROM。

所以这里是“具备合作开发基础”，不是“现成可以买”。

晶合集成：第三个非常值得谈的对象

晶合集成 Nexchip 目前已经提供：

55 / 40 / 28nm MPW/Shuttle

而且 55nm 已经量产、40nm 已经有产品量产、28nm logic 已经通过验证。
Nexchip
+2

它的优势不是我找到了现成 Mask ROM IP——目前没有。

优势是：

12-inch mature-node capacity + 28/40/55nm + 愿意做 custom process/platform。

而且他们已经做：

logic
MCU
CIS
embedded Flash
stacked CIS

2025 半年报还明确说 55nm 全流程堆栈式 CIS 已批量生产。
Nexchip

这个最后一点很有意思。

因为 stacked CIS 本身就是：

Plain text
sensor wafer
    ↓
stacking
    ↓
logic wafer

虽然它和我们的 ROM-on-logic 不是同一结构，但说明晶合已经进入 wafer stacking ecosystem。

因此如果我们最终做：

Plain text
40nm ROM wafer
       ↓
bond
       ↓
12/22/28nm compute

晶合是值得进入 RFI 名单的。

华润微：不一定是 ROM wafer 首选，但可能解决一个关键环节

华润微电子 旗下迪思微目前官方称：

具备 40nm 及以上制程 photomask 量产能力，28nm 正在研发。

无锡的新高端 mask 基地投资约 20 亿元，规划产能约 6 万片/年。
CR Micro

这对我们的模式很有意义。

因为如果最终：

Checkpoint
→
ROM compiler
→
contact/via GDS
→
mask
Checkpoint→ROM compiler→contact/via GDS→mask

那么每年更新 model checkpoint 最频繁变化的东西就是：

ROM programming mask。

因此甚至可以形成国产链：

Plain text
Frontier model
      ↓
Distillation
      ↓
ROM compiler
      ↓
Weight GDS
      ↓
华润微 / 迪思微
      ↓
40nm contact/via mask
      ↓
SMIC / HLMC / Nexchip
      ↓
ROM wafer

这比每次重新做 full mask set 便宜得多。

有一个厂家反而不合适：兆易创新

兆易创新 GigaDevice 是非常强的 NOR Flash 公司，但它是 fabless。官方公司介绍也明确如此。
GigaDevice

所以它可能适合：

Flash adapter
boot/update storage
非易失性 LoRA
controller / memory architecture

但不是：

“帮我们 fab 一个 40nm 32Gbit Mask ROM wafer”

的直接 foundry。

如果允许台湾厂，那还有一个真正的传统 Mask ROM 专家

新唐科技 Nuvoton Foundry 明确提供 Mask ROM Flat Cell foundry service。

但节点非常老：

0.35 μm
0.5 μm

例如 0.35μm logic + 0.32μm Flat Cell。
Nuvoton
+1

这适合研究传统 Mask ROM manufacturing economics，但完全不适合几十 Gbit AI weight storage。

所以我们真正要做的是把这种产业成熟度：

Mask programmable memory

迁移到：

28–55nm ultra-dense AI weight ROM

我现在会把国内候选排序成这样

| 对象 | 我们需要它做什么 | 当前证据 |
| --- | --- | --- |
| SMIC | 40/55nm custom VIA/contact ROM fab | ★★★★★ |
| 中科院上海微系统所相关团队 | ultra-dense diode ROM architecture/process | ★★★★★ |
| HLMC / 华力 | 40/55/28nm custom ROM process | ★★★★☆ |
| Nexchip 晶合 | 40/55/28nm 12" custom wafer platform | ★★★★☆ |
| JCET 长电 | ROM + compute 3D integration | ★★★★☆ |
| 华润微迪思微 | 40nm model-specific photomask | ★★★★☆ |
| 兆易创新 | Flash/adapters/NVM ecosystem | ★★☆☆☆ |


这里面我认为最值得立即深挖的是：

上海微系统所这个 40nm diode/contact ROM。

因为它给出了我们一直缺的第一个真实 density 数字：

0.0268
 
𝑚
𝑚
2
/
𝑀
𝑏
𝑖
𝑡
0.0268 mm
2
/Mbit
	​


而且已经做过 silicon，bit yield 报告为 99.8%。
JEIT

但这个结果也暴露了一个非常重要的问题：按照论文的 array density，32Gbit 仍接近 878mm²，还没算外围。因此，如果目标真是 27B 级模型，单纯“找一家 foundry 做传统 ROM”还不够。我们必须进一步研究 更高密度 cell、2-bit/multi-level encoding、3D 多层 ROM，以及 recursive backbone 把 unique weights 压到 2–8B 级。这实际上把我们前面的 model-architecture co-design 论点变得更强了，而不是更弱。

下一步最值得做的是把 国内 28/40/55nm 可实现的 ROM cell topology 和真实 bit/mm² 全部挖出来——transistor ROM、NOR/AND ROM、diode ROM、contact/via ROM、multi-level/3D ROM——然后才能知道 27B×3bit、7B×3bit、2B×3bit 分别需要几片 ROM die、多少钱、是否能堆叠。

---

## Turn 15

### User *(Msg #29)*

继续

### ChatGPT *(Msg #30)*

继续查下来，我觉得路线已经更清楚了：国内不是没有 ROM 技术，而是缺一个“为 AI 权重重新定义的超大容量 ROM 产品形态”。现有 foundry ROM compiler、上海微系统所的高密度 diode ROM、国内成熟节点产能、长电 3D 封装，这几块其实能拼起来。

先说最关键的结论：如果目标是 27B×3–4bit 这种 80–110 Gbit 级固定权重，普通二维 mask ROM 即便做得很密，单片 die 仍然太大。 2015/2017 那套国产 40nm diode ROM 的 16Mb silicon 已经做到约 0.0225 mm²/Mb 的 array density。
IEEE Xplore
+1
 按这个真实 silicon 数据，8 Gbit 纯阵列约 184 mm²，32 Gbit 约 737 mm²；而 27B×4bit 是 108 Gbit，更不可能靠一层传统 40nm 2D array 解决。所以后续必须同时利用 更小节点、更多层/更多 die、低 bit 量化、recursive sharing 中的至少两三项。

更重要的是，这个 40nm 结果不是普通 transistor ROM。它采用 diode bitcell + contact programming + dual-trench isolation + borderless contact，cell 有效面积约 0.017 μm²；论文作者来自中科院上海微系统所和上海新储，而且做过真实 silicon，不只是专利。
JEIT
+1
 这其实是目前我找到最贴近你需求的国内技术基础。

国内应该优先找谁

第一优先级我仍然放 SMIC，但理由现在更具体了。市场 IP 数据库能查到 SMIC 55LL 的 General VIA ROM Compiler，明确是在产 55nm 平台。
Semi IP Hub
 这证明 SMIC 至少存在成熟的 late-mask VIA programmed ROM flow。对你而言最重要的不是直接用这个 compiler，而是问：

能否基于 55/40/28nm logic flow，定制极大 bank 化的 VIA/contact-programmed ROM，允许模型版本只改一层或少数几层 mask？

这个问题非常值得直接发 RFI。

第二优先级其实不是另一家 foundry，而是 中科院上海微系统所 + 上海新储这条技术线。因为他们已经证明了一种比普通 transistor ROM 更高密度的 diode-cell architecture，而且上海新储截至 2026 年仍然存续，经营范围也已经扩大到集成电路设计和芯片服务。
水滴点评网
+1
 如果要把 2015 年的 40nm 16Mb demo 扩展成今天的 28/22/40nm multi-Gbit AI weight-ROM，这种团队可能比“标准 ROM compiler vendor”更有价值。

第三优先级是 华力 HLMC。它的公开 IP 页主要列 SRAM、OTP、eFuse 和 eFlash，没有直接列 ROM compiler，但它有自研/custom IP 能力。
HLMC
 如果走 custom diode/contact ROM，这未必是坏事，因为你本来就不是要一个普通 SoC boot ROM，而是要新 macro。

第四是 晶合集成 Nexchip。它目前公开提供 28/40/55nm PDK 和 shuttle，并且有 Foundation IP、NVM、SRAM compiler 等生态，但没有公开列出 Mask ROM compiler。
Nexchip
 它适合作为“愿不愿意承接 custom 40/28nm ROM process + 大规模 MPW/量产”的备选 foundry。

一个很重要的新发现：不一定非得自己从零开发 ROM compiler

Silvaco 现在公开的 ROM compiler 支持一路到 22nm，采用的是 Via 1 programmable ROM，单一 programming layer，而且强调 ultra-high-density VIA architecture。
Silvaco
+1

这意味着一条更现实的路线可能是：

Plain text
Foundry 28/22/40nm logic PDK
        +
第三方 ROM compiler IP
        +
我们的 ultra-large banking / weight layout / ECC / redundancy
        +
模型专用 VIA mask

而不是从 device physics 开始重新发明 ROM。

甚至 Synopsys 现在有公开的：

TSMC 28HPC+ high-density Via ROM
TSMC 22ULL high-density Via12 ROM 1M compiler

说明 22/28nm VIA ROM 完全属于产业成熟 IP 类别，并不是科研概念。
Synopsys
+1

对我们而言真正的问题变成：

国内 28/22/40nm foundry 能不能让 Silvaco / Synopsys / 国内 memory-IP 团队 port 一个类似的 ROM compiler？

这个比“有没有现成国产 28nm 32Gbit ROM 产品”更现实。

各种 ROM topology 怎么选

我现在会分成五类。

1. 标准 transistor VIA ROM

优点是最成熟、最容易 port、late-mask 更新最方便。

典型：

Plain text
MOS cell array
   +
VIA present/absent = 0/1

最适合第一版 test chip。

缺点是 bitcell density 未必够极致。

产业支持最成熟，Silvaco 明确支持 22–180nm，而且只需要一个 programming layer。
Silvaco

2. Diode contact ROM

这就是上海微系统所那条线。

Plain text
PN diode
   +
contact present/absent

优势是 cell 极小。

40nm 实测：

0.017 μm² cell
0.0225 mm²/Mb array
16Mb silicon 
IEEE Xplore
+1

这个特别值得继续 port 到 28nm，甚至 22nm。

如果理想按几何缩放，40→28nm 的纯 cell/array area 可能再下降接近一半；但这只是理想几何 scaling，不能当真实 foundry 密度，因为 contact、metal pitch、decoder 和高压外围不会同比缩小。

3. Multi-level ROM

这个方向也存在。

公开资料里有 90nm 的 4-level / 2-bit MLC ROM 设计，也就是说通过多个电流或阈值 level，让一个 cell 存多 bit。
Semi IP Hub

理论上：

2
 bit/cell
2 bit/cell

意味着容量密度接近翻倍。

但我反而不会把它作为第一版首选，因为你会立刻引入：

sense margin
PVT variation
aging
reference generation
ECC complexity
test complexity

对于 3D stacked AI ROM，“1 bit/cell + 很宽接口”可能比 MLC 更稳。

尤其模型已经可以 ternary / 2–4 bit quantization，没有必要存储器 cell 自己再做 analog MLC。

4. 真正 monolithic 3D Mask ROM

这个比我们前面说的“多片 ROM die stacking”更激进。

实际上早就有人提出 3D mask-programmed ROM：在同一个 substrate/peripheral circuitry 上方堆多层 wordline/bitline memory planes。专利文献明确说，N 层 memory plane 理论上可以把平面面积降到约 1/N。
Google Patents

中国也有 multi-bit 3D mask-programmable memory 的专利体系，直接描述多层 mask-programmed storage layer stack，而且提出 multi-bit cell。
Google Patents
+1

这个方向从系统上对我们非常诱人：

Plain text
ROM plane 4
ROM plane 3
ROM plane 2
ROM plane 1
Peripheral + decoder

它就开始有一点像“只读版 3D NAND”。

如果真能做到这种 BEOL/monolithic stacked ROM，bit/mm² 会发生数量级变化。

但产业成熟度远低于普通 2D ROM compiler，所以我把它放第二代/第三代研究，而不是第一颗芯片。

5. 多颗 2D ROM die 做 3D package

这是最现实的中间路线：

Plain text
ROM die #3
────────────
ROM die #2
────────────
ROM die #1
────────────
Compute die

每颗 ROM die 都是成熟 28/40nm 2D process，然后靠 TSV / microbump / hybrid bonding 堆起来。

这样你可以同时获得：

容量线性增加；
bandwidth 线性增加；
ROM wafer 和 compute wafer 独立优化；
ROM revision 独立于 compute ASIC；
每层 die 都可以先 wafer sort，再 stack KGD。

对第一代商业化架构，我现在最偏向这个。

这又把 recursive transformer 的价值重新定量化了

假设用 40nm diode ROM 的实测密度作为保守 reference。

大约：


| 固定权重 bit 数 | 纯 array 面积 |
| --- | --- |
| 4 Gbit | ~92 mm² |
| 8 Gbit | ~184 mm² |
| 16 Gbit | ~369 mm² |
| 32 Gbit | ~737 mm² |


这还没算 decoder、sense、ECC、spare、I/O。

所以如果模型是：

27B × 4bit ≈108 Gbit

传统单层 40nm 根本不现实。

但如果 architecture search 得到：

2B × 3bit = 6 Gbit

那 suddenly 就非常合理。

即便加非常大的 redundancy/periphery overhead，仍可以做成一个中等面积 ROM die。

然后：

Plain text
2B shared backbone
× 6–8 recurrent loops
+ depth LoRA
+ external factual DB

如果真的能接近传统 8–20B class 模型的能力，那么你不是只省“参数”。

你同时省：

ROM wafer area；
stack 层数；
bonding次数；
defect exposure；
mask area；
package height；
测试时间。

这就是为什么我越来越认为这个项目的核心不是 ROM accelerator，而是：

ROM-cost-driven model architecture search。

我现在不会优先追求 27B physical weights

你前面举 27B 的意思是“同规模模型每年会更强”，这个观点完全成立。

但经过 ROM density 这一轮调查，我会把第一代 architecture hypothesis 改成：

产品能力目标可以是 27B-class，但 physical immutable parameter count 未必应该是 27B。

换句话说：

Plain text
Capability target: 27B / 70B class
Physical ROM: 2–8B unique weights
Dynamic LoRA: 0.1–1B equivalent
External KB: effectively unlimited
Compute: recurrent 4–12×

如果能做到这一点，经济模型才真正漂亮。

国内最现实的一条完整供应链现在看起来是
Plain text
模型训练 / 蒸馏
       │
       ▼
ROM compiler / Weight mapper
       │
       ▼
VIA/contact programming GDS
       │
       ▼
SMIC / 华力 / 晶合
28–40nm ROM wafer
       │
       ▼
wafer sort / redundancy map
       │
       ├────────────┐
       │            │
       ▼            ▼
ROM die          Compute die
                 先进节点
       │            │
       └──────┬─────┘
              ▼
         长电科技
TSV / microbump / 3D stack
              │
              ▼
           ROM-LPU

如果需要自己做更激进的 diode ROM：

Plain text
上海微系统所 / 上海新储
        ↓
custom high-density ROM cell/process
        ↓
SMIC / 华力 / 晶合

这是我现在认为最值得打电话/发 RFI 的组合。

如果真要启动项目，我会按这个顺序联系

第一轮只问四组数字，不谈大模型故事：

SMIC / 华力 / 晶合

28/40/55nm available ROM options；
VIA/contact programmed ROM；
bitcell size；
最大 macro size；
model-specific mask layers；
mask-to-wafer-out cycle；
custom compiler/process 是否可谈。

Silvaco / Synopsys memory IP

是否已有 SMIC/HLMC/Nexchip port；
28/40nm Via ROM 实际 cell/macro density；
最大 compiler instance；
能否 build multi-Gbit banked architecture。

上海微系统所 / 上海新储

40nm diode ROM 后续有没有 28nm 版本；
16Mb silicon 用的是哪条 foundry/process；
是否还有 DTI diode ROM PDK/process；
能否做 1–10Gbit scale study。

长电

2–4 层 ROM die-on-logic；
5k / 10k / 50k vertical signals；
microbump pitch；
die thinning；
thermal；
KGD；
stacked yield；
ROM die size limits。

我认为只要拿到这四组真实数字，这个项目就会从“架构讨论”变成可以直接算经济性的工程项目。

另外一个很重要的结论：不要一开始追 hybrid bonding。 如果 10k 根垂直线、每根 0.5–1Gb/s 已经能提供数百 GB/s 到 TB/s，第一代用成熟 TSV/microbump 就足够验证整个 thesis。真正要先突破的是 ROM bit density 和 recursive-model capability/bit，不是 bonding pitch。

---

## Turn 16

### User *(Msg #31)*

ROM tile 分别bonding不行吗，ROM之间又不需要connection

### ChatGPT *(Msg #32)*

对，而且我认为你这个修正非常关键。完全没必要把 ROM 做成垂直串联的 memory stack。 如果每个 ROM tile 只是给下面对应的 compute tile 提供权重，那么 ROM↔ROM 根本不需要通信；更合理的是把多个独立 ROM die/tile 并排直接 bonding 到 compute die 上。

也就是从我前面画的：

Plain text
ROM #3
  ↓
ROM #2
  ↓
ROM #1
  ↓
Compute

改成：

Plain text
      ROM tile     ROM tile     ROM tile     ROM tile
         A            B            C            D
         ↓↓↓          ↓↓↓          ↓↓↓          ↓↓↓
══════════════════════════════════════════════════════
                    Compute Die
══════════════════════════════════════════════════════
      MAC A        MAC B        MAC C        MAC D

这其实可能是明显更好的第一代架构。

为什么更合理

首先完全消除了 ROM-to-ROM TSV。

每个 ROM tile 只有：

𝑅
𝑂
𝑀
𝑖
↔
𝐶
𝑜
𝑚
𝑝
𝑢
𝑡
𝑒
𝑇
𝑖
𝑙
𝑒
𝑖
ROM
i
	​

↔ComputeTile
i
	​


所以不存在：

𝑅
𝑂
𝑀
3
→
𝑅
𝑂
𝑀
2
→
𝑅
𝑂
𝑀
1
→
𝐶
𝑜
𝑚
𝑝
𝑢
𝑡
𝑒
ROM
3
	​

→ROM
2
	​

→ROM
1
	​

→Compute

这种穿透式 vertical routing。

这意味着 ROM die 本身甚至可能不需要 TSV。如果采用 face-to-face bonding，ROM 的 active surface 直接面对 compute die：

Plain text
ROM active side
● ● ● ● ● ● ●
↓ ↓ ↓ ↓ ↓ ↓ ↓
● ● ● ● ● ● ●
Compute active side

这会极大简化 ROM process。

更重要的是 yield 会漂亮很多

假设你需要 400 mm² ROM。

不要做一颗：

400
𝑚
𝑚
2
400mm
2

的大 ROM die。

做：

8
×
50
𝑚
𝑚
2
8×50mm
2

的小 ROM chiplet。

然后 wafer sort：

Plain text
ROM wafer

✓ ✓ ✗ ✓ ✓ ✓
✓ ✗ ✓ ✓ ✓ ✓
✓ ✓ ✓ ✓ ✗ ✓

只拿 KGD：

Plain text
ROM0 ✓
ROM1 ✓
ROM2 ✓
...
ROM7 ✓

bond 到 compute die。

于是大容量 ROM 的 yield problem 从：

整颗巨大 memory die 必须合格

变成：

大量小 ROM tile 中挑合格的。

这对几十 Gbit ROM 极其重要。

而且 redundancy 可以直接提升到 tile level

甚至不一定要求每个 tile 100% 完美。

假设一个 ROM tile：

1
𝐺
𝑏
𝑖
𝑡
 
𝑝
ℎ
𝑦
𝑠
𝑖
𝑐
𝑎
𝑙
1Gbit physical

但模型只使用：

800
𝑀
𝑏
𝑖
𝑡
800Mbit

剩余：

200
𝑀
𝑏
𝑖
𝑡
200Mbit

做：

spare bank
bad row replacement
bad column replacement
ECC

那么只要求：

𝐶
g
o
o
d
≥
𝐶
r
e
q
u
i
r
e
d
C
good
	​

≥C
required
	​


即可。

所以一个 27B-class package 可以是：

Plain text
 ┌───────┐ ┌───────┐ ┌───────┐ ┌───────┐
 │ ROM 0 │ │ ROM 1 │ │ ROM 2 │ │ ROM 3 │
 │  KGD  │ │  KGD  │ │  KGD  │ │  KGD  │
 └───┬───┘ └───┬───┘ └───┬───┘ └───┬───┘
     ↓↓↓       ↓↓↓       ↓↓↓       ↓↓↓

═══════════════════════════════════════════
               COMPUTE DIE
═══════════════════════════════════════════

     ↑↑↑       ↑↑↑       ↑↑↑       ↑↑↑
 ┌───┴───┐ ┌───┴───┐ ┌───┴───┐ ┌───┴───┐
 │MAC  0 │ │MAC  1 │ │MAC  2 │ │MAC  3 │
 └───────┘ └───────┘ └───────┘ └───────┘

这里每个 ROM tile 都是独立 endpoint。

这会让 D2W 比 W2W 特别有吸引力

如果 ROM wafer 和 compute wafer：

die size 不一样
process node 不一样
yield 不一样

那么 Wafer-to-Wafer bonding 反而很不方便。

Die-to-Wafer (D2W) 非常适合：

Plain text
测试 ROM wafer
      ↓
切割
      ↓
挑 KGD ROM dies
      ↓
      ↓ D2W
      ↓
Compute wafer

甚至：

Plain text
Compute wafer

┌─────────────────────┐
│ R0 R1 R2 R3 R4 R5   │
│                     │
│   one compute die   │
│                     │
│ R6 R7 R8 R9 R10 R11 │
└─────────────────────┘

然后整片做 bonding。

这正是 hybrid bonding D2W 很适合的 use case。

更妙的是 ROM tile 可以成为“权重 chiplet”

这样你甚至不必每次模型更新重新设计完整 ROM die。

可以标准化一个：

ROM Weight Tile

比如：

2
𝐺
𝑏
𝑖
𝑡
/
𝑡
𝑖
𝑙
𝑒
2Gbit/tile

每颗都是相同：

die dimensions
bond pad map
power
read interface
ECC
address interface

不同的只是：

VIA/contact mask 内容。

于是：

Plain text
ROM Tile Physical Design v1
            │
            ├─ Mask Qwen-derived 2028
            ├─ Mask Student 2029
            ├─ Mask Student 2030
            └─ Mask Agent Model 2030

这实际上形成一个非常漂亮的制造 abstraction：

ROM Tile = physical model cartridge
ROM Tile = physical model cartridge
	​

而且不同 ROM tile 甚至可以使用同一个基础版图

假设模型需要：

24
𝐺
𝑏
𝑖
𝑡
24Gbit

采用：

12
×
2
𝐺
𝑏
𝑖
𝑡
12×2Gbit

ROM tile。

Physical GDS：

Plain text
ROM_TILE.gds

完全一样。

只是每颗对应：

Plain text
Tile0_weight.via
Tile1_weight.via
Tile2_weight.via
...
Tile11_weight.via

这里甚至出现一个很有意思的 mask economics 问题：

如果 programming layer 是 late VIA/contact layer，那么基础 wafer layout 可以统一。

最终 model-specific data 只是：

𝑀
𝑖
(
𝑥
,
𝑦
)
M
i
	​

(x,y)
甚至 tile 本身不一定需要 address bus

这个才是更激进的 hardware-model co-design。

如果 ROM tile 永远对应 compute tile：

Plain text
ROM tile 7
   ↓
Compute tile 7

那么为什么需要传统：

address → memory → data

接口？

完全可以：

Plain text
Compute sequencer
      ↓
row counter
      ↓
ROM
      ↓↓↓↓↓↓↓↓↓↓↓
fixed weight vector
      ↓
MAC array

也就是说：

𝐴
𝑑
𝑑
𝑟
𝑒
𝑠
𝑠
Address

本身都可以大幅简化。

例如执行：

Plain text
row 0
row 1
row 2
...

ROM 就像一个：

weight streaming machine

而不是 general-purpose memory。

这会减少：

decoder
address routing
random-access circuitry
PHY
protocol
SRAM buffer

这才真正进入 AI-specific ROM，而不是“拿 boot ROM 放模型”。

再进一步：ROM tile 与 MAC tile 1:1 floorplan co-design

比如：

Plain text
TOP DIE

┌────┬────┬────┬────┐
│ R0 │ R1 │ R2 │ R3 │
├────┼────┼────┼────┤
│ R4 │ R5 │ R6 │ R7 │
└────┴────┴────┴────┘

      ↓ hybrid bond

BOTTOM DIE

┌────┬────┬────┬────┐
│ M0 │ M1 │ M2 │ M3 │
├────┼────┼────┼────┤
│ M4 │ M5 │ M6 │ M7 │
└────┴────┴────┴────┘

于是：

𝑅
𝑖
→
𝑀
𝑖
R
i
	​

→M
i
	​


线路可能只有几十微米。

这种架构下甚至不需要：

1TB/s global memory bus。

因为 bandwidth 是分布式的。

假设：

16
 
𝑅
𝑂
𝑀
 
𝑡
𝑖
𝑙
𝑒
𝑠
16 ROM tiles

每个：

128
𝐺
𝐵
/
𝑠
128GB/s

aggregate：

2
𝑇
𝐵
/
𝑠
2TB/s

但芯片上根本不存在一条“2TB/s bus”。

而是：

16
×
128
𝐺
𝐵
/
𝑠
16×128GB/s

local links。

这对能效非常重要。

甚至 compute die 也可以 chiplet 化

再往后推一步：

Plain text
 ROM  ROM       ROM  ROM
 ↓↓↓  ↓↓↓       ↓↓↓  ↓↓↓
┌─────────┐    ┌─────────┐
│Compute 0│    │Compute 1│
└────┬────┘    └────┬────┘
     │               │
     └──────NoC──────┘

每个：

Compute chiplet
+
ROM tiles
Compute chiplet+ROM tiles

变成一个 neural compute brick。

然后：

Plain text
Brick × 1  → small model
Brick × 4  → medium model
Brick × 16 → large model

这甚至解决 reticle limit。

对 recursive model 又更友好了

如果 backbone 是 recursive：

Plain text
ROM tile
   ↓
MAC tile
   ↓
state
   ↺
ROM tile
   ↓
MAC tile

同一颗 ROM tile 的 weights：

𝑊
W

反复被：

𝐿
𝑜
𝑜
𝑝
1
,
𝐿
𝑜
𝑜
𝑝
2
,
…
,
𝐿
𝑜
𝑜
𝑝
𝑁
Loop
1
	​

,Loop
2
	​

,…,Loop
N
	​


使用。

而不同 loop 的：

Δ
𝑊
𝑖
ΔW
i
	​


从下面 compute die 的 SRAM/Flash adapter engine 加进去。

于是物理结构几乎就是我们前面讨论的数学结构：

𝑊
𝑖
=
𝑊
R
O
M
+
Δ
𝑊
𝑖
W
i
	​

=W
ROM
	​

+ΔW
i
	​


所以你说得对：“ROM stacking”这个词甚至可能把我们带偏了。

真正值得研究的不是：

多层 ROM 垂直 stack。

而是：

distributed ROM tiles directly bonded onto compute
distributed ROM tiles directly bonded onto compute
	​


也就是一个 3D tiled weight fabric。

这同时改善 yield、KGD、热、带宽局部性、模块化、年度 mask 更新、不同节点混合、redundancy 和模型 architecture co-design。从第一代产品角度，我现在认为它比“ROM #1/#2/#3 垂直堆起来”明显更合理。

---

## Turn 17

### User *(Msg #33)*

按照这个思路重写报告

### ChatGPT *(Msg #34)*

已按我们最新的思路彻底重写，核心架构现在改成：

分布式 ROM Weight Tiles → 分别 D2W bonding 到对应 Compute Tiles → ROM 之间完全不需要连接。

新版也把之前漏掉的关键思想纳入了，包括年度 checkpoint-to-mask 更新、immutable-bit budget、recurrent backbone、depth/task/repair LoRA、ROM redundancy/KGD、AI-native defect repair、RAG knowledge offload、国内高密度 ROM 技术基础、SMIC/华力/晶合/长电供应链，以及 FPGA→3D test chip 的验证路线。

我也按 DOCX 流程实际渲染检查过，共 6 页，中文、表格和架构示意目前显示正常。

这一版已经比上一版更接近“architecture thesis”。下一步如果继续深化，我认为最有价值的是把它扩展成一份真正的 30–50 页技术白皮书/立项报告，尤其补上定量部分：例如 27B×4bit vs 7B×4loop vs 2B×8loop 对应多少 ROM tiles、多少 mm²、多少 bonding points、理论 bandwidth、yield、wafer 数量和单芯片成本。 

ROM_First_LPU_Distributed_ROM_Tiles_v2.docx

---

## Turn 18

### User *(Msg #35)*

你这个更像是简报，忽略了讨论的过程，要像写论文一样包括详细的论证过程，数据支持

### ChatGPT *(Msg #36)*

这次我按论文/技术白皮书的方式重写了，不再是“结论简报”。新版是 11 页正文，重点保留了我们的推理过程：为什么从“把 27B 烧进 ROM”走到“固定 immutable-bit budget”、为什么 ROM 面积成本会把最优模型推向 recurrent/looped architecture、为什么 LoRA 与 RAG 分别承担行为和知识、以及为什么最终物理结构应从多层 ROM stack 转向 独立 ROM tiles + KGD + D2W 到 compute tiles。

文中加入了定量论证。例如国产 40nm diode mask-ROM 的 16Mb silicon 报告约 0.0225 mm²/Mb 的 physical array density；按这个真实数据做纯阵列数量级外推，8Gbit 约 184mm²、32Gbit 约 737mm²，而 27B×4bit 的 108Gbit 会达到约 2488mm²——明确标注为“线性外推下界，不是产品面积预测”。
ResearchGate
+1
 同时加入了 tile 化的 Poisson yield 敏感性分析和不同 vertical-wire 数量下的局部带宽推导，用来说明为什么 KGD/D2W 和 very-wide local links 值得研究。

模型侧也把证据链展开了：Taalas 的 HC1 证明 fixed/hard-wired model silicon 与动态 LoRA 可以共存；Ouro 证明 4-loop shared architecture 能显著提高参数效率；DeepMind 的 Relaxed Recursive Transformer 明确使用 loop-specific LoRA；LMLM 则提供“训练阶段就把事实外置”的直接证据。
Taalas
+3

制造侧则具体写了国内路线：华力的 55/40/28/22nm 平台、晶合的 55/40/28nm 设计/PDK 能力，以及 Silvaco/Synopsys 的 Via-programmable ROM 产业 IP，说明“checkpoint → via/contact mask”并非纯概念。
Silvaco
+3
 JCET/Stats ChipPAC 的公开 3D TSV demo 也被用来支持第一代可以先走较成熟的 microbump/TSV/D2W，而不是先押注最激进 hybrid bonding。
IEEE Xplore
+1

我已经逐页渲染检查过，11 页都没有明显的表格截断、字体缺失或布局问题。 

ROM_First_LPU_Technical_Paper_CN_v3.docx

---

## Turn 19

### User *(Msg #37)*

LORA RAM需要stacking吗

### ChatGPT *(Msg #38)*

我认为大多数情况下不需要。在我们现在这套架构里，反而应该优先把 LoRA RAM 放在 compute die 本地 SRAM + 普通外部 DRAM/LPDDR，而把珍贵的 3D bonding 面积留给 ROM weight tiles。

关键原因是：LoRA 的容量和带宽需求通常比 backbone 小很多。

假设 backbone 某个线性层：

𝑊
∈
𝑅
𝑑
×
𝑑
W∈R
d×d

LoRA：

Δ
𝑊
=
𝐵
𝐴
,
𝐴
∈
𝑅
𝑟
×
𝑑
,
  
𝐵
∈
𝑅
𝑑
×
𝑟
ΔW=BA,A∈R
r×d
,B∈R
d×r

参数比例大约：

2
𝑑
𝑟
𝑑
2
=
2
𝑟
𝑑
d
2
2dr
	​

=
d
2r
	​


如果：

𝑑
=
4096
,
𝑟
=
16
d=4096,r=16

那么只有：

32
4096
=
0.78
%
4096
32
	​

=0.78%

即使不是所有矩阵尺寸完全一样，数量级仍然很小。

所以一个 7B ROM backbone，假设 LoRA 最终相当于 backbone 参数量的 1–3%，也不过几十到几百 MB，而不是几个 GB。

更重要的是 bandwidth 也未必需要 stacking

我们的 recurrent architecture 假设：

𝑊
𝑖
=
𝑊
𝑅
𝑂
𝑀
+
Δ
𝑊
𝑖
W
i
	​

=W
ROM
	​

+ΔW
i
	​


ROM 的问题是每一轮都需要读取巨大的：

𝑊
𝑅
𝑂
𝑀
W
ROM
	​


所以 ROM 特别值得：

Plain text
ROM tile
↓↓↓↓↓↓↓↓
Compute tile

直接 bonding。

但是 LoRA 是低秩运算：

𝑥
𝑊
+
𝑥
𝐵
𝐴
xW+xBA

不是先生成完整：

𝑊
+
𝐵
𝐴
W+BA

因此实际数据流可以是：

Plain text
                 ROM
                  │
                  ▼
x ─────────────→ xW ─────┐
                          ├──→ y
x → A → intermediate → B ┘
    ↑                  ↑
    └──── LoRA RAM ────┘

LoRA engine 只需要读小得多的 A/B matrices。

所以没有必要给 LoRA 提供和 ROM 一样的 TB/s bandwidth。

我反而会设计三级 LoRA hierarchy
L0：Compute die SRAM

存当前正在执行的 LoRA。

例如：

Plain text
Compute tile

┌─────────────────────┐
│ MAC                 │
│                     │
│ LoRA SRAM  16–64MB  │
│ KV SRAM             │
│ recurrent state     │
└─────────────────────┘

这是最理想的位置。

优势是：

极低 latency
极高 bandwidth
不需要 package I/O
不需要 3D bonding
可以动态写

而且 LoRA 本来就小。

L1：普通 LPDDR / DDR

存：

depth LoRA
agent LoRA
domain LoRA
user LoRA

比如：

Plain text
LPDDR
│
├── depth adapter 0
├── depth adapter 1
├── depth adapter 2
├── coding adapter
├── agent adapter
├── medical adapter
└── ...
       │
       ▼
    DMA load
       │
       ▼
LoRA SRAM

需要哪个就 DMA 进 SRAM。

这其实和 CPU cache hierarchy 很像。

L2：Flash / SSD

保存大量不常用 LoRA：

Plain text
SSD / NAND
     ↓
LPDDR
     ↓
SRAM
     ↓
LoRA engine

这样甚至可以有成千上万个 adapter，而完全不增加 silicon area。

Depth LoRA 是一个特殊情况

我们前面讨论：

𝑊
𝑖
=
𝑊
𝑅
𝑂
𝑀
+
Δ
𝑊
𝑖
W
i
	​

=W
ROM
	​

+ΔW
i
	​


假设 recurrent backbone 跑 8 loops：

Δ
𝑊
1
,
Δ
𝑊
2
,
.
.
.
,
Δ
𝑊
8
ΔW
1
	​

,ΔW
2
	​

,...,ΔW
8
	​


这些 depth LoRA 是模型本身的一部分，每次 inference 都要用。

那么它们不像 user LoRA 那样冷。

我会优先考虑：

Plain text
Compute die SRAM
│
├── depth LoRA 0
├── depth LoRA 1
├── depth LoRA 2
...
└── depth LoRA 7

如果装得下，全部常驻 SRAM。

这样：

Plain text
Loop 0 → ROM W + SRAM ΔW0
Loop 1 → ROM W + SRAM ΔW1
Loop 2 → ROM W + SRAM ΔW2
...

非常干净。

什么时候 LoRA RAM 才值得 stacking？

只有当 LoRA 开始变得很大。

例如 architecture search 最后发现：

shared backbone 只有 2B，但为了恢复能力，需要 2–4GB adapters。

那 SRAM 显然放不下。

这时可以考虑：

Plain text
      ROM tiles
↓↓↓↓↓↓↓↓↓↓↓↓↓↓↓↓
      Compute
↑↑↑↑↑↑↑↑↑↑↑↑↑↑↑↑
   DRAM / SRAM die

也就是：

ROM 从上面提供 immutable weights

RAM 从另一侧/相邻 chiplet 提供 adapters/KV

但注意，这仍然不一定需要把 RAM 直接 stack 在 compute 上。

可以做 2.5D：

Plain text
┌───────┐
│ ROM   │
└───┬───┘
    │ D2W
┌───▼────────────┐
│ Compute        │─────────┐
└────────────────┘         │
                           │ wide link
                     ┌─────▼─────┐
                     │ LPDDR/HBM │
                     └───────────┘
真正可能值得 stacking 的其实是 KV，不是 LoRA

这点我觉得很重要。

随着 context 变长，KV/state 很可能远大于 LoRA。

即使我们采用：

MLA
linear attention
recurrent state
KV compression

agentic workload 仍然可能需要大量动态 state。

所以如果未来要给 compute die 配一个 writable stacked memory，我的优先级会是：

𝐾
𝑉
/
𝑠
𝑡
𝑎
𝑡
𝑒
>
ℎ
𝑜
𝑡
𝑅
𝐴
𝐺
𝑐
𝑎
𝑐
ℎ
𝑒
>
𝐿
𝑜
𝑅
𝐴
KV/state>hotRAGcache>LoRA
	​


而不是专门为了 LoRA 做 stacked RAM。

这也进一步影响 model architecture：

既然 ROM 已经占用了非常宝贵的 3D integration 面积，那么模型 architecture 应该主动压缩 KV/state，使 writable memory hierarchy 尽可能简单。

所以 MLA、linear attention、recurrent state 在我们的架构里不只是“推理优化”，而是封装优化。

一个更合理的最终 package 可能是
Plain text
       ROM      ROM      ROM      ROM
        ↓        ↓        ↓        ↓
    ┌───────────────────────────────┐
    │         COMPUTE DIE           │
    │                               │
    │ MAC                           │
    │ LoRA SRAM                     │
    │ KV/state SRAM                 │
    │ recurrent engine              │
    │ retrieval engine              │
    └──────────────┬────────────────┘
                   │
             wide memory I/O
                   │
              LPDDR / DRAM
             KV + adapters
                   │
                   │
               SSD / NAND
            LoRA library + RAG DB

我目前会把这个作为 Gen-1 更合理的 memory hierarchy。

只有后面 cost model 证明 writable-memory bandwidth/energy 已经成为主要瓶颈，才把 RAM 也拉进 3D package。否则为了占模型参数几个百分点的 LoRA 去增加一个 stacked RAM die，很可能得不偿失。

更进一步说，这给我们的 architecture search 又增加了一个很有价值的约束：

ROM bits昂贵但高复用；SRAM bits更昂贵但动态；DRAM bits便宜但远；SSD/DB最远但容量巨大
ROM bits昂贵但高复用；SRAM bits更昂贵但动态；DRAM bits便宜但远；SSD/DB最远但容量巨大
	​


所以模型搜索不应该只决定“多少参数、多少 loops”，还应该决定每一类模型信息应该落在哪一级物理存储中。这才是完整的 hardware–kernel–model–memory co-design。

---

## Turn 20

### User *(Msg #39)*

重新梳理一下本文的逻辑论证和思路

### User *(Msg #40)*

改成html

### ChatGPT *(Msg #41)*

正文已按以下逻辑重新组织，而不是按器件或技术名词逐项罗列：

更新需求 → 固定与可变信息的分工 → 系统成本函数 → 递归模型与蒸馏 → LoRA／KV／RAG 预算 → ROM tile 的物理约束 → 制造与版本管理 → 实验验证 → 生命周期经济性。

其中把几处关键论证展开了：

模型侧：区分“减少独立权重容量”和“减少每 token 计算、读取量”；补充自动化 co-design agent 如何联合搜索硬件、内核与模型，而不是只讨论运行时的 agent 工作负载。
物理侧：保留“独立 ROM tiles 分别 bonding”的核心思路，同时加入覆盖面积、局部带宽、键合间距、供电引出、激活通信和热约束。冗余部分改为内容感知的复制、编码或可写补丁，不再假设空白 ROM 能任意替换坏块。
可写存储侧：完整推导 LoRA 参数量、精度、循环深度、容量和读取带宽，再与 KV 联合判断是否需要 RAM stacking；不再简单以“LoRA 占比小”得出结论。

文件包含 18 节正文、3 个附录、20 项来源记录、3 幅定量图，以及 ROM 面积和 LoRA 带宽两个交互计算器。外部证据、本文推导、假设和未完整核实的资料均作了区分。

HTML 为单文件，正文、图表和计算器可以离线使用；带章节目录、引用跳转和打印样式。已检查桌面与手机布局，并测试计算器的默认值和参数变更结果。

ROM_First_LPU_Technical_Paper_v4.html

---

## Turn 21

### User *(Msg #42)*

print as pdf

### ChatGPT *(Msg #43)*

A4 print layout with the full report, equations, tables, figures, references, and clickable section bookmarks. The interactive calculators are included as static examples with their default values.

ROM_First_LPU_Technical_Paper_v4.pdf

---

## Turn 22

### User *(Msg #44)*

是否存在可插拔的ROM可能性？可插拔是否意味着丧失了高速i性能

### ChatGPT *(Msg #45)*

存在，而且“可插拔”不必然意味着失去高吞吐量。真正难以同时保留的是：裸芯片直接键合的带宽密度、低能耗和紧凑尺寸。

对我们讨论的 ROM-LPU，更关键的问题是：

可拆卸接口位于“ROM → MAC 的权重通路”上，还是位于“ROM＋本地计算模块 → 系统”的通路上？

这两个选择的性能与更新成本差别很大。下面分别论证。

一、先区分：独立 ROM tile、可更换 ROM 模块、可更换计算模块

我们之前提出的“ROM tiles 分别 bonding 到 compute tiles”，实现的是制造过程中的模块化，不自动意味着客户可以把 ROM 拔下来。

尤其是 hybrid bonding，它是介质与金属形成的永久键合，不是可以反复接合的插座。制造时分别放置芯粒，与使用时可拆卸，是两件事。此前把 2.5D／3D 封装本身与“可更换芯粒”联系起来，说得不够准确。
Brewer Science

真正的可更换方案，需要额外定义机械和电气接口，例如压接式连接器、插座或板对板连接器。可以有三种边界：


| 可更换的对象 | 留在原系统中的东西 | 每次推理需要跨连接器传什么 |
| --- | --- | --- |
| 纯 ROM 模块 | 全部计算单元 | 权重，或者启动时加载的权重 |
| ROM＋本地 MAC 模块 | 主控、部分计算、部分状态存储 | 激活、计算结果、控制命令 |
| 完整 ROM-LPU 模块 | 主机、数据库、系统基础设施 | 请求、输入数据、输出结果 |


三种都值得考虑，但不能用“可插拔 ROM”这个名称掩盖它们的差别。

现有产业已经证明了“高速存储不一定必须焊死”：Micron 的 LPCAMM2 把 LPDDR5X 做成可升级、可维护的压接式模块，官方公布的设计速度最高达到 9600 Mbps。但这是 DRAM 模块的例子，证明的是可更换接口的可行性，不是已经存在符合我们需求的多 Gbit、TB/s 级 Mask-ROM 产品。
Micron Technology

二、只换 ROM：可以做，但要保留的是哪些“高速性能”？

需要把三项指标分开：

总带宽
;
带宽密度
;
每 bit 传输能耗
总带宽;带宽密度;每 bit 传输能耗

它们不是同一个指标。

1. 总带宽未必做不上去

可插拔连接器本身并不只能跑几 GB/s。

例如 Samtec 的 NovaRay 官方资料给出每差分通道 128 Gbps PAM4，其中 32 对差分通道的配置对应 4096 Gbps 聚合速率，换算为 512 GB/s 原始通道带宽。这是连接器的通道能力，不是包含存储阵列、收发器和协议开销后的 ROM 读取性能。
Samtec

因此，做如下定制结构，在接口原理上没有矛盾：

Plain text
ROM 阵列
   │
本地读出、缓冲、接口逻辑
   │
可拆卸连接器
   │
计算芯片

也没有规定所有 ROM tiles 必须共用一条接口。仍然可以保持：

𝑅
𝑂
𝑀
𝑖
→
𝐶
𝑜
𝑛
𝑛
𝑒
𝑐
𝑡
𝑜
𝑟
𝑖
→
𝐶
𝑜
𝑚
𝑝
𝑢
𝑡
𝑒
𝑇
𝑖
𝑙
𝑒
𝑖
ROM
i
	​

→Connector
i
	​

→ComputeTile
i
	​


也就是说，分布式 ROM tiles 的拓扑与可插拔并不冲突。

但如果采用高速串行接口，ROM 一侧就不再只是一个简单的存储阵列，还需要承担串行发送、时钟、缓冲等功能。若采用很宽的并行接口，则需要付出更多触点、走线和封装引出的成本。这是两种不同的工程交换。

2. 带宽密度通常更难保留

直接键合的优势，是可以在芯片表面用很密的互联把 ROM bank 与 MAC tile 对齐。

作为尺度参照，UCIe-3D 针对 hybrid bonding 的公开规格说明覆盖约 10–25 μm 到 1 μm 或更小的互联间距；而上述 NovaRay 板对板连接器采用的是 0.80 mm 级机械连接器结构。两者不是同一种物理尺度，也不能直接把通道数量和面积互换。
UCIe Consortium
+1

所以，可以通过增加连接器和高速通道追上总带宽，但很难据此说：

同样的面积、同样的功耗，也可以获得相同带宽。

对我们的架构而言，可插拔最先挑战的往往不是“能不能传这么快”，而是“为了传这么快，需要多大的接口与多少额外功耗”。

还有一个边界需要说明：UCIe 是封装内芯粒互联标准，不能因为它支持芯粒互操作，就把 UCIe 接口直接理解成现场可插拔插槽。
UCIe Consortium

三、到底会不会拖慢模型，必须先算权重流量

这里恰好与我们的 recurrent backbone 思路有关。

假设：

独立权重数为 
𝑃
P；
每个权重平均 
𝑏
b bit；
每个 token 执行 
𝑅
R 轮；
每轮都使用这组权重；
没有足以避免重复读取的计算侧缓存；
batch size 为 1。

那么权重容量为：

𝐶
𝑊
=
𝑃
𝑏
8
C
W
	​

=
8
Pb
	​


每 token 需要经过 ROM 接口的权重数据量为：

𝐷
𝑊
=
𝐶
𝑊
𝑅
D
W
	​

=C
W
	​

R

目标生成速度为 
𝑇
T token/s 时：

𝐵
𝑊
r
e
q
u
i
r
e
d
=
𝐶
𝑊
𝑅
𝑇
BW
required
	​

=C
W
	​

RT
	​


以下都是示例架构的算术推导，不代表几种模型能力相等。GB、TB 使用十进制：


| 示例架构 | 独立权重容量 | 每 token 权重读取量 | 100 token/s 所需权重带宽 |
| --- | --- | --- | --- |
| 2B、3 bit、8 loops | 0.75 GB | 6 GB | 600 GB/s |
| 7B、4 bit、4 loops | 3.5 GB | 14 GB | 1.4 TB/s |
| 27B、4 bit、1 pass | 13.5 GB | 13.5 GB | 1.35 TB/s |


这个计算揭示一个重要限制：

循环共享减少的是独立权重容量，不会自动减少每 token 的权重读取量。

7B×4 loops 虽然只需要存一份 3.5 GB 权重，但在上述数据流下，每个 token 仍然要通过接口读 14 GB。

因此，假设可插拔 ROM 接口的有效读取带宽只有 128 GB/s，则这个 7B×4 示例的权重带宽上限约为：

𝑇
max
⁡
≤
128
14
≈
9.1
 token/s
T
max
	​

≤
14
128
	​

≈9.1 token/s

这还没有计入计算时间、LoRA、KV 和其他瓶颈。

这里的 128 GB/s 只是用于分析的假设值，不是某款插槽的测量结果。它说明：插拔本身不决定快慢，跨接口的数据量与有效带宽之比才决定。

批处理复用、足够大的本地缓存、稀疏激活或改变执行顺序，都可能降低每个输出 token 分摊的接口流量，但必须用实际模型与调度验证，不能默认这些收益存在。

四、即使带宽够，能效也可能付出明显代价

假设接口可以做到 1 TB/s，但与直接键合相比，每传输一个 bit 增加了 
Δ
𝑒
Δe 的能耗。

增量功耗就是：

Δ
𝑃
=
8
𝐵
𝑊
Δ
𝑒
ΔP=8BWΔe

当：

𝐵
𝑊
=
1
 TB/s
BW=1 TB/s

则：

每增加 
1
 pJ/bit，持续传输就增加约 
8
 W
每增加 1 pJ/bit，持续传输就增加约 8 W
	​


例如，假设端到端链路比原方案多消耗 5 pJ/bit，就增加约 40 W。这不是对某款连接器或 PHY 的功耗预测，而是敏感性分析。

连接器本身是被动器件；真正需要计入的是整个链路，包括发送端、接收端、走线损耗补偿、缓冲，以及设计中可能需要的其他电路。

所以：

“可插拔后仍达到 1 TB/s”与“可插拔后仍保留 ROM-first 的能效优势”，是两个必须分别验证的问题。

如果我们原本选择 ROM 的重要目的就是降低权重搬运能耗，那么不能只看到连接器的速率数字就认定这个代价可以忽略。

五、最有价值的折中：把本地计算一起放进可更换模块

这可能比单独插拔 ROM 更符合我们已经建立的架构。

不是：

Plain text
可插拔 ROM
     │
     │ 每 token 反复传输大量权重
     ▼
固定计算芯片

而是：

Plain text
┌──────────── 可更换模块 ────────────┐
│                                  │
│       ROM tiles                  │
│          ↓ 永久、本地、超宽互联    │
│       MAC / 计算 tile             │
│          ↕                       │
│       必要的 SRAM / adapter 缓冲   │
│                                  │
└─────────────┬────────────────────┘
              │ 可拆卸接口
              │ 激活、结果、控制
              ▼
       主控 / 其他计算 / 状态存储

ROM 与本地 MAC 仍然直接 bonding；可插拔发生在这个组合模块之外。

这没有要求每个模块都成为完整 LPU。可以只把对权重带宽最敏感的矩阵计算放进去，把其他功能留在主系统中。

为什么跨接口流量可能大幅下降？

用一个矩阵向量乘法做数量级说明：

𝑦
=
𝑊
𝑥
,
𝑊
∈
𝑅
4096
×
4096
y=Wx,W∈R
4096×4096

假设权重为 4 bit，输入、输出均为 16 bit。

如果计算在模块外，读取一次完整矩阵需要：

4096
2
×
4
/
8
=
8
 MiB
4096
2
×4/8=8 MiB

如果矩阵乘法在 ROM 模块内完成，接口只需要传入 
𝑥
x、传出 
𝑦
y：

4096
×
2
+
4096
×
2
=
16
 KiB
4096×2+4096×2=16 KiB

两者相差：

8
 MiB
16
 KiB
=
512
16 KiB
8 MiB
	​

=512

在这个简化例子中，跨可拆卸接口的数据量下降 512 倍。

这不是整个模型的 512 倍加速结论。它忽略了多模块广播、部分和归约、KV、LoRA、协议和调度开销。但它说明了架构边界为什么重要：

让接口传“算完后的结果”，通常比让接口传“计算需要的全部权重”更容易。

对于 recurrent backbone，还可以进一步研究让连续几个计算阶段在模块内执行，减少逐矩阵或逐循环往返。不过不能因此默认整个 agent 状态或全部 KV 都能留在模块内，具体划分仍然要受 SRAM 容量与模型依赖关系约束。

产业上有没有类似的物理原则？

有。

AMD MI300X 官方规格同时列出：OAM 模块形态、192 GB HBM3、5.3 TB/s 内部显存带宽，以及 PCIe 5.0 x16 主机接口。OAM 的模块连接器与基础板结构也有现成产业实现。
AMD
+1

这个例子证明的是：

模块可以可维护、可更换，同时内部存储—计算通路仍然保持 TB/s 级带宽。

它并不意味着把 HBM 单独拆成外部可插拔内存后，还能保持同样性能。同理，我们可以保留 ROM＋MAC 的局部优势，而把可拆卸边界向外移动。

六、另一条路线：可插拔 ROM 只负责加载，运行时不经过它

还有一种方式，性能问题最容易处理：

Plain text
可更换 ROM 模块
       │
       │ 启动时加载
       ▼
计算侧 DRAM / HBM / SRAM
       │
       ▼
运行时计算

在本地可写存储足够容纳权重、且运行期间不再依赖 ROM 的条件下，插槽主要影响模型加载时间，而不是稳态推理速度。

但是，对我们的项目来说，这改变了 ROM 的作用。

它不再是：

高带宽、低搬运能耗的直接权重来源。

而变成：

可更换的模型分发与保存介质。

这时系统仍然需要支付完整的工作权重存储成本，也需要重新比较 Mask ROM 与其他非易失性存储的经济性。不能把“加载到 HBM 后很快”算作“可插拔 ROM 直接推理很快”。

七、对我们这篇论文，应该怎样选择？

我会把“可拆卸边界”作为一个新的联合优化变量，而不是预先认定纯 ROM 必须可拔，或所有东西必须永久键合。


| 优先目标 | 更值得研究的架构 | 必须承担的代价 |
| --- | --- | --- |
| 客户升级时，只更换权重硬件，保留全部计算芯片 | 纯 ROM 模块＋定制宽接口 | 权重流跨连接器，接口带宽、面积和能耗压力最大 |
| 尽量保留直接 ROM→MAC 的局部性能，同时允许现场升级 | ROM＋本地计算模块 | 更新时需要连同这部分计算硬件一起更换 |
| 优先简化整机维护与升级 | 完整 ROM-LPU 模块 | 每次更换的硬件价值更高 |
| 只要求后续生产批次更新模型 | 永久 bonding 的 ROM tiles＋年度 mask revision | 已售设备不能据此更换 backbone，但不必承担插槽成本 |


这里有一个不能混淆的经济问题：

沿用 compute 的设计，不等于保留客户手中那颗 compute 的实体。

ROM＋MAC 模块可以每年沿用同一套 MAC 版图，只更新 ROM mask；但现场升级时，旧模块中的 MAC 仍然会一起被换掉。它保留了设计复用和 NRE 优势，却没有完全保留“只买新 ROM”的硬件更新优势。

工程起点也不必是带电热插拔。对年度模型升级，更合理的初始目标是停机、断电、维护更换，把连接可靠性、版本兼容、散热恢复和重新初始化先做好。

最终判断

可插拔 ROM 有技术可行性，但我目前没有查到一款可以直接拿来用、同时满足我们“大容量 Mask ROM＋近 TB/s 读取＋低 pJ/bit”要求的商品化模块。公开资料能确认的是高速可拆连接器、可维护存储模块和高带宽计算模块各自已经存在，完整组合仍需要设计与验证。

对我们的 ROM-LPU，最值得坚持的原则是：

尽量让高重复、巨大流量的权重传输留在永久连接内部
尽量让高重复、巨大流量的权重传输留在永久连接内部
	​

把可拆卸接口放在流量更小的激活、结果或任务边界上
把可拆卸接口放在流量更小的激活、结果或任务边界上
	​


因此，可插拔不一定丧失“高速”；但要保留我们最看重的高速与能效，可能需要插拔的不是纯 ROM，而是 ROM 与本地计算组成的模块。

---

## Turn 23

### User *(Msg #46)*

你的分析文章不像是个论文，像是个大杂烩，你自己按照学术论文的标准review一下这篇文章，你打几分

### ChatGPT *(Msg #47)*

按一篇可投稿的体系结构研究论文来评，我给这份 v4：4/10，也就是 40/100。审稿结论是：拒稿，需要补充研究，而不只是修改表达。

这个分数评的是我交付的文章，不是你的研究方向。文章尚未证明这个方向成立，也没有证明它不成立。

你说它像“大杂烩”，对应到学术审稿中的具体问题是：**研究范围过宽，贡献边界不清，局部分析没有汇合成一个完整结果。**我之前把“把讨论都写进去”“增加公式和引用”“扩展篇幅”当成了论文质量的提升，这是不够的。

我重读了 v4 的正文、算例和来源说明。下面按审稿意见展开，而不是再写一篇泛泛的技术介绍。

一、评分及总评

我采用技术正确性、原创性、证据、清晰度等维度。研究论文并不一定需要实硅；理论分析也可以支持贡献。关键是主张是否有充分支持、工作是否完成、读者能否复现，以及相对已有工作增加了什么认识。这也符合公开审稿指南对质量、清晰度、意义和原创性的要求。下面的百分制权重是我的自评尺度，不是某个会议的官方评分表。
NeurIPS


| 维度 | 得分 | 主要判断 |
| --- | --- | --- |
| 研究问题与范围 | 7/15 | 有重要的中心问题，但正文没有围绕它收束 |
| 贡献与原创性论证 | 4/15 | 提出了组合方向，没有充分界定新的方法、机制或发现 |
| 方法与技术一致性 | 10/20 | 部分推导有价值，但缺乏统一模型和具体实现 |
| 证据与验证 | 4/25 | 主要是外部文献、算术场景和未来实验计划 |
| 相关工作与引用 | 7/10 | v4 对来源边界较诚实，但缺少系统性的最近工作比较 |
| 论证组织与表达 | 8/15 | 局部章节清楚，整体仍像多个专题的汇编 |
| 总分 | 40/100 | 研究设想与分析材料，尚不是完成的研究论文 |


最简洁的审稿总评是：

文章识别了一个值得研究的问题：当模型权重只能在制造阶段更新时，模型架构与存储系统是否应该重新协同设计？但文章目前主要枚举可能的设计选择及其约束，没有给出一个明确的方法实例，也没有通过统一分析或实验回答这一问题。

二、首要问题：文章提出了研究方向，没有形成研究贡献

v4 的中心命题大意是：

如果递归骨干在同等质量下节省的固定存储和数据移动成本，大于新增的计算、adapter、状态和封装成本，那么这个系统就有价值。

这句话逻辑上没错，但它几乎是一个成本判断的定义，不是研究发现。

真正需要回答的是：

哪些情况下，节省确实大于新增成本？哪些情况下相反？什么因素决定两者的分界？

文章没有给出这个分界。它把决定分界的变量列出来了，却没有建立足以求解的模型，也没有得到经过验证的结果。

这里有一个很重要的区别：

“这个问题值得研究”不是“本文已经研究出了什么”。

同样，“hardware–kernel–model–memory co-design”是一个研究范围，不能直接作为贡献。它必须进一步变成一种具体方法：输入是什么、搜索变量是什么、约束怎样表达、如何评估质量、如何选择候选、最后相比什么方法有何收益。

v4 描述了“提出候选→成本筛选→训练→生成内核→仿真→修正模型”的流程，但还没有具体搜索算法、经过校准的成本模型或实际执行结果。因此，准确的定位是提出了工作流程草案，而不是完成了联合优化方法。

这里我扣的是“没有证明贡献”，不是断言“这个组合没有原创性”。本次复审也没有做穷尽的先行工作检索，不能据此下后一个结论。

三、“大杂烩”的根源：不同层次的问题被当成了同一条推导链

我们讨论过的内容，其实分属不同层次：


| 内容 | 它实际回答的问题 |
| --- | --- |
| 年度 checkpoint→mask | 固定权重产品如何跨生产批次更新 |
| Recurrent backbone | 如何交换独立参数容量与执行成本 |
| Depth/task LoRA | 如何保留结构特化和现场可变行为 |
| RAG 联合训练 | 如何降低对参数内事实记忆的依赖 |
| 独立 ROM tiles | 如何组织权重供给、制造和集成 |
| 可插拔模块 | 在役硬件如何维护和升级 |
| FPGA 原型 | 如何验证数据流与调度 |
| 国内供应商 | 如何寻找实现和采购路径 |


这些问题有关联，但不存在“前一项成立，所以后一项必然是正确答案”的关系。

比如，年度换 mask 的产品逻辑即使成立，也不要求必须采用递归模型。递归模型即使提高参数效率，也不要求必须采用 ROM。独立 ROM tiles 即使改善局部性，也不要求必须搭配 RAG。

v4 其实已经意识到这个问题，第 16 节明确把“固定平台更新 checkpoint”和“是否需要那么多独立权重”分成了两个问题。但是，这个区分没有真正主导全篇的组织。

我应该把它们写成“主问题—设计选择—必要条件—对照方案—验证结果”的层级，而不是每个话题各自扩成一章。

你要求保留详细的讨论过程，不等于要求照着聊天的扩展顺序写。论文应该保留的是：为什么最初的假设不充分，什么证据迫使我们修改它，修改后得到什么更严格的结论。

篇幅本身不是问题。长论文也可以严密；问题是增加的内容没有持续缩小一个问题的答案范围，而是在持续扩大问题范围。

四、最严重的方法问题：“联立算例”实际上没有联立

这是我重读后认为最需要直面的地方。

第 16 节叫“把模型、ROM、LoRA、KV 和封装放进同一张账”，但随后又明确说明：

LoRA 与 KV 的算例来自各自定义的假设，并不与上表的三种模型严格对应。

这意味着：

即使每个局部公式都算对了，仍然没有算出任何一套完整系统。

一个“7B×4”的权重预算、一组“8 个独立 block”的 adapter 预算、另一个 attention 配置的 KV 预算，不能靠放进同一章就组成参考架构。

真正的联立分析，至少要从同一个模型定义导出以下内容：

模型结构
→
完整张量清单
→
执行与存储访问
→
tile 映射
→
面积、延迟、能耗和成本
模型结构→完整张量清单→执行与存储访问→tile 映射→面积、延迟、能耗和成本

改变循环数以后，adapter 数目、有效深度、KV、调度和读取量应一起更新。改变 attention 结构以后，权重矩阵和状态预算也要一起更新，而不是分别引用方便的数字。

文章现在更像几本分别正确的账，而不是同一家系统的总账。

在学术审稿中，这比“没有实硅”更基础。因为即使不流片，也可以先建立内部一致的模型；而内部不一致的配置，无法支撑端到端可行性结论。

五、数据不少，但主要支持“动机”，没有支持“结论”

文章中三类主要定量分析，价值与局限应当分开。

1. ROM 面积外推：说明问题值得重视，不证明产品经济性

历史 ROM 阵列密度可以说明：固定权重的物理容量不是免费的。

但从一个小容量研究阵列的密度，不能直接得到高并行读出、带纠错与键合接口的多 Gbit tile 面积。v4 已经对这一点加了限定，也明确把额外 25% 面积标成假设。这个修正是对的。

剩下的问题是：文章并没有用符合目标读宽的宏数据，替换这个粗略假设。

因此，这组图可以放在“问题动机”里，却不能承担“我们的 ROM 系统更便宜”的证明责任。

2. 连线数乘速率：给出接口上限，不证明实际供给能力
𝐵
𝑊
=
𝑁
d
a
t
a
×
𝑣
p
i
n
/
8
BW=N
data
	​

×v
pin
	​

/8

这个式子可以计算线路原始带宽，但不能证明 ROM 阵列能持续产生该带宽，也不能证明 MAC 能消费、供电能支撑、调度不会停顿。

v4 对此也有明确提醒：链路带宽与 ROM bank 的内部供给能力不同，提高并行读宽还可能改变阵列外围面积。

所以它是接口预算的必要检查，不是系统性能评估。

3. Poisson 良率图：说明面积敏感性，不证明最佳 tile 尺寸

这张图使用假设缺陷率，展示小 die 的原始良率可能更高。它没有同时求解外围重复面积、内容分片库存、测试成本、装配损失和返修策略。

v4 后来补充了这些成本项，但没有得到一个最优 tile 尺寸或适用区域。

因此，三张图都能辅助理解，却没有一张直接回答中心问题。

这不是说这些算术不该出现，而是它们在文章中的地位应当是“建立模型的部件”，不是研究结果的替代品。

六、引用了各个部件，仍没有证明组合的净收益

v4 很认真地区分了 Taalas、Ouro、Relaxed Recursive Transformers、LMLM 分别能支持什么，并明确承认不能拼接不同工作的结果，得出本系统的性能。这一点比早稿好。

但它仍然缺少最重要的对照：

同一个模型、同一套量化和知识系统，在 ROM 与可写存储上分别实现，到底差在哪里？

否则，即使未来得到较好的结果，也不知道收益来自哪里：

是更好的蒸馏？更多推理计算？RAG？低位宽？更强的局部性？还是“权重不可写”这件事本身？

文章第 17 节已经写出“可编程基线也应获得相同算法优化机会”，但目前它只是实验原则，还没有成为实际比较。

审稿人需要看到收益归因，而不仅是完整方案比一个弱基线好。

而且，“没有实验”不是唯一的问题。理论论文也可以成立，但那就要提供新的、有效的分析结果，例如可求解的边界条件、经过校准的成本区间或可证明的结构性质。当前文章既没有完成实验路线，也没有完成理论路线；它在附录中也承认没有新增训练、RTL、实硅或 PPA 结果。

七、刚才“可插拔 ROM”那一节，也有同样的问题

那一节最有价值的区分是：

把可拆卸边界放在权重通路，还是放在 ROM＋本地计算模块之外。

这可以成为一个明确的架构变量。

但我随后又扩展到连接器、可更换存储、完整计算模块、启动加载和生命周期成本，仍然没有选定一个工作负载，把它们放进统一模型比较。

例如“4096×4096 矩阵在本地完成，接口数据量下降 512 倍”，只是一个理想单次矩阵向量乘的通信算例。它没有计入分片广播、部分和归约、层间往返、KV 和 adapter，因此不能承担完整模块设计的性能结论。

这一节更接近设计空间说明，而不是设计空间探索的结果。

这正是整篇文章的问题缩影：边界讨论有价值，但没有沿着边界继续算到一个可检验的答案。

八、哪些东西值得保留，怎样才算真正提升到论文

我不会把全文一概否定。v4 已经有三处扎实的分析基础：

**容量与执行成本的区分。**例如 27B×1 和 7B×4 的对比，清楚显示后者可以大幅减少独立权重容量，却不一定减少权重读取量或矩阵计算量。这是有用的分析，而不是宣传性结论。

**单层 tile 的覆盖约束。**它纠正了“切成小块就解决总容量”的误解，把拓扑讨论变成了可以否决方案的几何条件。

**内容感知的 ROM 冗余。**它区分了空白容量、预先编码的冗余和可写修复，避免把 RAM 的修复逻辑直接套到 mask ROM。 
ROM_First_LPU_Technical_Paper_
v4.html

问题在于：这些局部认识还没有被整合成一个新的、经过支持的主结论。

我认为全文应集中到下面这个研究问题：

当权重从运行时可编程对象变成制造期版本对象时，在相同任务质量和服务等级下，最优的模型共享深度、可写参数规模与存储—计算边界如何变化？

然后，ROM 工艺、recurrence、LoRA、RAG、tiles 和可插拔都成为回答这个问题的变量或约束，而不是六七个并列的研究主题。

能改变我评分的，不是再增加十页，而是完成三件事：**建立一个内部一致的参考架构；给出对公平基线的分析或实验；得到至少一项有适用边界的新结果。**国内厂商与 RFI 可以完整保留在可实施性附录，不必与核心学术贡献争夺正文主线。

最终审稿意见

本文的问题意识具有研究价值，部分容量、带宽和可制造性分析能够帮助识别设计约束。但目前贡献主要停留在设计空间的整理与研究计划的提出。文章缺少统一参考系统、可执行的方法和足以支持主要主张的比较结果。现有定量图表主要是动机分析或假设敏感性，尚未形成新的系统级结论。因此，我不建议将当前版本作为完成的研究论文投稿。

最终评分：4/10。最根本的问题不是写得不够长，而是我把“把所有问题讲到”误当成了“把一个问题研究清楚”。

---

## Turn 24

### User *(Msg #48)*

为啥只有4分，重写

### ChatGPT *(Msg #49)*

**4 分评的是我上一版的交付，不是你的研究设想。**上一版虽然覆盖了很多内容，但没有把一个问题研究到底：不同模型的 ROM、LoRA、KV 算例没有统一，引用主要支撑动机，没有支撑系统结论。这是我写作和分析上的问题，不能靠增加篇幅解决。

这次已经从头重写，并实际运行了配套计算。

新版文件
这次围绕一个问题组织全文

当权重从“运行时可加载的数据”变成“制造期可更新的版本”时，递归共享、可写状态和存储—计算边界，应如何共同选择？

文章按 问题定义 → 最近相关工作 → 完整参考模型 → 解析推导 → 计算方法 → 结果 → 制造与模型扩展 → 局限与结论 展开。年度换 mask、RAG、国内厂家、可插拔等讨论都保留，但分别承担前提、设计变量或实施条件的角色，不再各自成为一篇小文章。

补上了上一版真正缺少的三件事

第一，所有数字来自同一个模型。
从完整矩阵清单出发，同时计算分组量化及 scale、逐深度 LoRA、任务 LoRA、KV、权重读取、运算量和跨模块通信。聚合公式与逐事件记录独立求和，并通过了 8 组一致性检查。

第二，不只给算例，而是推导适用边界。
例如，固定有效深度下，共享会减少独立权重容量，却不会自动减少每 token 的权重读取量。因此，ROM 必要面积受到两项共同限制：

𝐴
R
O
M
≥
max
⁡
 ⁣
(
𝐴
c
a
p
a
c
i
t
y
,
所需读取带宽
宏的单位面积读带宽
)
A
ROM
	​

≥max(A
capacity
	​

,
宏的单位面积读带宽
所需读取带宽
	​

)

这解释了为什么循环共享有价值，也解释了为什么其面积收益会停止增长。LoRA／KV 的联合带宽、可插拔接口的串行延迟，也按同样方式推导，而不是凭参数占比或峰值速率判断。

第三，完成了参数筛选，而不是只写实验计划。
实际计算了 3,840 个资源组合。其中 399 个通过 ROM 覆盖与可写带宽的必要筛选；正文进一步解释哪些组合被哪项约束排除。这些不是 399 个已经可部署的设计，质量、时序和制造条件仍需验证。

可插拔部分也改成同一完整模型的比较：在明确的八区域行切分下，将接口从纯 ROM 移到 ROM＋本地矩阵计算模块之外，切面数据量从约 3.668 GB/token 降到 22.815 MB/token；同时计算命令延迟何时会抵消这一优势，不再用单个矩阵的例子代表整个模型。

本版的新增成果是已经执行的解析计算、资源边界和可复算数据。没有把未完成的模型训练、FPGA 实现或实硅 PPA 写成实验结果，也没有再用排版、页数或引用数量替代论证。

ROM_First_LPU_Analytical_Paper_v5.pdf
ROM_First_LPU_Analytical_Paper_v5.html
ROM_First_LPU_v5_Reproducibility.zip

---

## Turn 25

### User *(Msg #50)*

论文评价打几分了

### ChatGPT *(Msg #51)*

按上一轮相同的标准，我给 v5：6.5/10，也就是 65/100。上一版是 4/10。

这次确实不再只是“大杂烩”：已经形成了一个统一参考模型、一组明确的资源边界和能够复现的分析结果。但还不能因为加了命题、代码和参数扫描，就给到 8—9 分。

我刚才实际重新运行了复现包：**8 组一致性检查通过，重新生成的 9 个结果文件与原包逐字节一致，3,840 个组合、399 个通过必要筛选的结果也得到复现。**因此，“计算确实执行过、结果可以复算”这一点是成立的。

一、同一评分尺度下，具体提高在哪里

这是我的审稿判断，不是某个会议的官方评分表。


| 维度 | v4 | v5 | 判断 |
| --- | --- | --- | --- |
| 研究问题与范围 | 7/15 | 12/15 | 主问题收束，不再把所有技术都当成并列贡献 |
| 贡献与原创性论证 | 4/15 | 7/15 | 有具体的联合边界，但新的学术认识仍不够突出 |
| 方法与技术一致性 | 10/20 | 15/20 | ROM、LoRA、KV、运算、通信终于来自同一结构 |
| 证据与验证 | 4/25 | 10/25 | 有可复现计算，但缺少外部校准和系统比较 |
| 相关工作与引用 | 7/10 | 8/10 | 补上直接相关工作，也更准确限定自身贡献 |
| 论证组织与表达 | 8/15 | 13/15 | 已经有论文主线，部分内容仍偏说明性 |
| 总分 | 40/100 | 65/100 | 从方向汇编，提升为有分析结果的研究初稿 |

二、这次真正值得加分的，不是篇幅，而是三个变化
1. 终于算的是“同一个系统”

v5 从同一套 GQA、FFN、量化格式、逐深度 LoRA 和 KV 定义出发，生成完整资源账。四轮共享的 ROM 从约 3.668 GB 降到 0.969 GB，但每 token 权重读量仍约 3.668 GB，adapter 仍是 120 MiB，KV 仍是 1 GiB。这些不再是从不同模型拼出来的数字。
ROM_First_LPU_Analytical_Paper_
v5.html

这解决了上一版最基础的方法问题：局部公式分别正确，不代表能组成一套真实一致的架构。

2. 开始得到可以排除方案的结论

例如 ROM 面积同时受容量和持续读带宽约束：

𝐴
R
O
M
≥
max
⁡
 ⁣
(
𝐴
c
a
p
a
c
i
t
y
,
𝜏
𝐷
𝑊
𝛽
)
A
ROM
	​

≥max(A
capacity
	​

,
β
τD
W
	​

	​

)

v5 不只列公式，还算出了一个条件性结果：在其假设的宏带宽密度下，增加共享因子的容量收益会被带宽需求截断；某些配置即使容量放得下，仍然无法满足服务速率。

这比“循环减少参数，所以适合 ROM”前进了一步：它解释了适合到什么程度、为什么收益会停止。

3. 可插拔分析不再依赖单矩阵故事

现在比较的是同一个完整模型、同样的八区域行切分。移动可拆卸边界后，所定义接口的数据量从约 3.668 GB/token 降到 22.815 MB/token；同时把串行命令延迟纳入分析，而不是只引用连接器峰值速率。

这已经是一个明确的架构分析，而不是单纯介绍“有哪些可能方案”。

三、为什么仍然只有 6.5，而不是 8 分
第一，命题正确，但理论增量还不够强

目前几个核心命题主要来自计数和瓶颈不等式：固定有效深度则访问次数不变；面积必须满足容量与带宽；串行延迟不能被无限带宽消除。

它们有用，但给一个直接推论加上“命题—证明”的形式，并不会自动增加学术贡献。既有 Roofline 类研究已经将计算、带宽和运行时间结合起来分析深度学习性能，v5 还需要更清楚地说明：相较这些方法，新增的制造期权重、共享与状态约束究竟带来了什么不可替代的认识。
arXiv

我希望看到的不是更复杂的数学，而是一个更有区分力的结果，例如：

哪些条件下，ROM 系统的最佳共享因子会与可写权重系统不同？这种差异有多大，对假设是否稳健？

当前版本还没有真正回答它。

第二，最关键的物理参数仍没有外部校准

面积参照来自历史小阵列；外围乘子、宏读带宽密度和底层覆盖面积仍是设定值。文中已经诚实说明，尤其尚未取得同一个 ROM 宏可以同时实现的面积—带宽点。

因此，目前证明的是：

“这些假设成立时，边界在这里。”

而不是：

“可获得的工艺落在这里，因此某个实际架构更优。”

可重复运行程序，不能替代对模型参数的验证。这是证据项仍然得分不高的主要原因。

第三，质量与资源尚未结合起来验证

把模型质量作为外部准入条件，是合理的范围限定，不是错误。但这样也意味着：

v5 还不知道资源表中的优秀点，是否对应一个可用模型。

例如增加共享、降低 rank、降低位宽，都可能让资源条件更容易通过；如果质量同时下降，就不能据此选择架构。v5 明确承认尚未测得质量集合，也没有验证其共享骨干与非共享模型的任务质量关系。

所以它目前完成的是资源可行性筛选器，还不是已经取得结果的 hardware–kernel–model 联合优化。

第四，3,840 个点不等于 3,840 份验证证据

这些点是在同一组公式上改变参数。它们有助于展示边界，但不是独立的训练实验、硬件测量或模型预测检验。

同样，399 个通过点只意味着没有被两项必要条件排除；不包含质量、计算时序、功耗、热和制造验证。论文对此表述正确，但不能把枚举规模本身当成研究强度。

八组一致性测试也主要确认不同求和路径一致，不代表参考模型的神经网络输出、FPGA 实现或宏性能经过验证。

四、还有一个更根本的贡献问题

文章现在对“一般递归推理的资源瓶颈”解释得比对“为什么值得采用制造期固定权重”更充分。

其中相当一部分结论，同样适用于可写权重加速器。真正属于 ROM 的独特收益——放弃运行期权重可编程性，到底换来了多少面积、能耗或成本——仍没有被公平对照隔离出来。

这尤其重要，因为 ROM、低位宽 LLM、LoRA 和 KV 管理的结合已有直接先行工作，例如 BitROM。组合本身不能再作为充分的新颖性依据。
arXiv

v5 已经承认这点，并提出同模型、同优化机会的对照，但比较结果尚未完成。
ROM_First_LPU_Analytical_Paper_
v5.html

最终评价

v4 的问题是“没有把一个问题研究清楚”；v5 已经把一个受限问题算清楚了，但这个受限问题与最重要的产品主张之间，还缺少证据。

因此，我会把当前版本评价为：

有明确问题、自洽计数和可复现结果的分析型论文初稿；值得继续研究，但尚不足以让我推荐作为完成的体系结构研究论文接收。

不是必须先流片才能提高评分，也不是必须把所有研究计划做完。真正能让它进入 8 分区间的，是一个经过外部校准、能改变设计选择的核心结果，而不是再增加章节。

我的最终评分仍是 6.5/10。进步主要来自方法的一致性和可复现性；剩下的差距主要在研究贡献和证据强度，而不是文笔。

---

## Turn 26

### User *(Msg #52)*

taalas 权重硬化固然可以省掉一下权重ram存储，但是如何处理kvcache缓存呢

### ChatGPT *(Msg #53)*

**对，你指出的正是这类芯片的关键边界：权重可以硬化，KV cache 不能随之消失。Taalas 的 HC1 实际上保留了可写的片上 SRAM，用于 KV cache 和 LoRA 等动态数据。它不是“全芯片只有 ROM”。**Taalas 产品负责人在一手采访中明确把这两部分称为 mask ROM recall fabric 和 SRAM recall fabric。
nextplatform

更准确地说，Taalas 的路线是：

把固定权重的存储与运算高度专用化，把仍然必须变化的状态交给 SRAM。它解决了固定权重这一侧的问题，但长上下文与多用户并发仍然要支付 KV 的容量、带宽和计算成本。

下面把“它实际怎么做”和“这个办法能扩展到哪里”分开。

一、HC1 实际怎么处理 KV cache？

目前能够从公开一手资料确认的是：


| 部分 | HC1 的公开处理方式 |
| --- | --- |
| 模型基础权重 | 固定在专用的只读权重结构中 |
| KV cache | 放在可编程 SRAM 中 |
| LoRA／微调差异参数 | 同样由可编程 SRAM 承载 |
| 上下文长度 | 官方说明可以配置，但不能理解为容量无限 |


前两项来自 Taalas 高管的采访，最后一项来自公司自己的技术介绍。
nextplatform
+1

**但我没有在这轮查到的官方资料和一手采访中找到：HC1 的 SRAM 总容量、实际分给 KV 的容量、KV 精度，以及不同上下文长度下的并发和速度曲线。**所以不能进一步断言“它有多少 MB SRAM”“KV 是 3 bit”，或者“最大支持多少 token”。

尤其要注意：官方披露的混合 3-bit／6-bit 是模型参数格式，不能据此推断 KV cache 也使用相同精度。
Taalas

二、为什么硬化了 
𝑊
𝐾
、
𝑊
𝑉
W
K
	​

、W
V
	​

，仍然需要可写 KV？

因为权重是固定函数的参数，KV 是这个函数在特定输入上的结果。

简化写成：

𝑘
𝑡
=
𝑊
𝐾
ℎ
𝑡
,
𝑣
𝑡
=
𝑊
𝑉
ℎ
𝑡
k
t
	​

=W
K
	​

h
t
	​

,v
t
	​

=W
V
	​

h
t
	​


虽然 
𝑊
𝐾
、
𝑊
𝑉
W
K
	​

、W
V
	​

 可以固化，但每个用户、每段上下文、每个 token 的隐藏状态 
ℎ
𝑡
h
t
	​

 都不同，因此 
𝑘
𝑡
、
𝑣
𝑡
k
t
	​

、v
t
	​

 必须在运行时生成并保存。Llama 的官方实现也正是先执行 Q/K/V 投影，再把新 K/V 写入 cache。
GitHub

还有一个更容易被忽略的地方：Attention 本身包含“两边操作数都动态”的计算。

𝑎
𝑡
=
softmax
⁡
(
𝑞
𝑡
𝐾
≤
𝑡
𝑇
𝑑
ℎ
)
,
𝑜
𝑡
=
𝑎
𝑡
𝑉
≤
𝑡
a
t
	​

=softmax(
d
h
	​

	​

q
t
	​

K
≤t
T
	​

	​

),o
t
	​

=a
t
	​

V
≤t
	​


这里的 
𝑞
𝑡
、
𝐾
≤
𝑡
、
𝑉
≤
𝑡
q
t
	​

、K
≤t
	​

、V
≤t
	​

 都与当前请求有关。固定投影权重，并不能把这些乘法的结果提前写入 ROM。
GitHub

因此，从功能上看，一颗硬化 Transformer 的芯片仍然必须包含两条路径：

**固定权重路径：**投影、FFN 等固定矩阵与动态激活的运算。
**动态 Attention 路径：**KV 写入、历史 KV 访问、动态矩阵运算、softmax 与归约。

Taalas 的公开描述支持这种固定／可写分工，但还没有公开足够的电路细节，不能据此画出它确切的 SRAM bank、端口和 attention 数据通路。
nextplatform

三、KV 到底有多大？以它运行的 Llama 3.1 8B 来算

Meta 的模型报告给出：8B 模型有 32 层、8 个 KV heads、32 个 query heads、4096 隐藏宽度，对应每个 head 为 128 维。这里已经使用 GQA，KV 不是按 32 个 query heads 各存一份。
arXiv

对普通的完整 KV 保存方式：

𝐶
K
V
=
2
×
𝐿
×
𝐻
K
V
×
𝑑
ℎ
×
𝑆
×
𝑈
×
𝑠
C
KV
	​

=2×L×H
KV
	​

×d
h
	​

×S×U×s

其中 
𝑆
S 是缓存 token 数，
𝑈
U 是同时驻留的独立会话数，
𝑠
s 是每个 K/V 元素的字节数；前面的 2 分别代表 K 和 V。

代入该模型，单会话采用 FP16／BF16 时，每增加一个历史 token，需要：

2
×
32
×
8
×
128
×
2
=
131,072
 bytes
=
128
 KiB
2×32×8×128×2=131,072 bytes=128 KiB

因此，得到下面的容量推导：


| 单会话缓存长度 | 16-bit KV | 8-bit KV | 4-bit KV |
| --- | --- | --- | --- |
| 2,048 token | 256 MiB | 128 MiB | 64 MiB |
| 8,192 token | 1 GiB | 512 MiB | 256 MiB |
| 32,768 token | 4 GiB | 2 GiB | 1 GiB |
| 131,072 token | 16 GiB | 8 GiB | 4 GiB |


**这不是 HC1 的内存规格表。**8-bit、4-bit 两列只是按位宽计算的数据量，未计量化尺度、对齐、纠错和保留高精度部分，也没有保证相应精度下的模型质量。KV 量化本身需要专门设计，不能简单把权重的量化方式照搬过来。
arXiv

这张表揭示了你的疑问为什么重要：

固定权重可以被所有会话共用，而不同会话的 KV 通常必须分别保存。

例如上述 16-bit、8K 上下文，如果有 32 条独立会话同时驻留，仅 KV 数据就是 32 GiB。这来自公式中的会话数乘子，不会因为基础权重被硬化而消失。

所以，“硬化后省下了权重 RAM”与“整个系统只需要很少 RAM”，是完全不同的判断。

四、比容量更棘手的，是高速生成时的 KV 访问量

KV cache 并不是“写进去后偶尔查一下”的普通缓存。在标准完整 attention 的单 token decode 中，新 query 需要与历史 K 计算分数，再对历史 V 加权。具体实现可以分块、并行和在本地计算，但历史数据仍参与了这一步。
GitHub
+1

在每个历史 K/V 元素每步被访问一次的简化模型下，单会话所需的 KV 数据访问率约为：

𝐵
𝑊
K
V
≈
𝐶
K
V
×
𝑇
BW
KV
	​

≈C
KV
	​

×T

其中 
𝑇
T 是该会话的生成速度。

Taalas 官方公布的约 17,000 token/s/user，对应的是 约 1K 输入、1K 输出的测试条件，不是 128K 上下文下的速度承诺。
Taalas

借用这个速度做一个假设性的 16-bit KV 数量级计算：

接近 2K 历史 token 时，256 MiB × 17,000，约为 4.56 TB/s。
8K 历史 token 时，1 GiB × 17,000，约为 18.25 TB/s。
128K 历史 token 时，16 GiB × 17,000，约为 292 TB/s。

这些数字不是 HC1 的实测带宽，也不是必须经过一条外部总线的流量。若数据分布在许多本地 SRAM bank 中，或者在存储附近直接参与运算，访问可以分散完成。

但它们说明了一个不会被权重硬化消除的关系：

完整 attention 下，KV 访问工作量随上下文长度增加
完整 attention 下，KV 访问工作量随上下文长度增加
	​


因此，不能从短上下文的 17K token/s 推出长上下文也能保持同样速度。还必须知道实际 KV 精度、SRAM 服务能力、attention 并行度，以及上下文长度变化时的性能曲线。

Taalas 的高速度并不与 KV 的存在矛盾；它意味着在公布的工作负载下，动态 KV 路径也被做得足够快。问题是这种速度能在多大的状态规模下维持。

五、上下文再增长，Taalas 是否也得扩展 RAM？

是的，而且公开采访已经谈到这个方向。

2026 年 2 月 19 日，EE Times 对 Taalas 的直接采访说明：HC1 的 SRAM 与固定权重部分在同一芯片上，未来可能将 SRAM 部分拆到独立芯片。这属于当时描述的扩展方向，不是已经确认量产的具体内存产品；报道也没有说明它一定采用 3D stacking。
EE Times

这条信息很重要，因为它说明 Taalas 也没有把“KV 永远装在一颗芯片里的小 SRAM”当成无条件前提。

从工程上，可以沿两个方向扩展，但代价不同：

**扩大动态存储。**增加片上 SRAM、使用独立 SRAM 芯片或引入其他可写存储层级，可以增加容量。不过，数据一旦需要跨芯片传输，就必须重新核算接口带宽、能耗和延迟；仅仅“存得下”不等于“维持原来的生成速度”。

**减少每个会话必须保存、访问的状态。**KV 量化、MLA、滑动窗口或线性／混合注意力分别改变精度、缓存表示、历史访问范围或状态更新方式。这些都有对应研究，但不能假定它们是现有 HC1 已采用的技术，更不能把修改模型架构当成对已硬化芯片的无成本升级。
arXiv
+3

另外，把旧 KV 放到较慢存储，并不自动解决活动会话的带宽问题。如果模型下一步仍要完整访问那些旧 K/V，就仍须把它们取回来或在那里完成计算。慢速层更容易用于保存暂时不运行的会话；要减少正在运行会话的访问量，则需要改变访问策略或状态表示。

六、这对我们的 ROM-LPU 思路意味着什么？

它把我们的核心问题进一步明确了：

ROM-first 系统不能只优化“固定参数有多少”，还要优化“每个活动会话需要多少可写状态，以及每生成一个 token 要访问多少状态”。

尤其是我们讨论的 looped transformer：

共享权重
  
⇏
  
共享 KV
共享权重

⇒共享 KV

即使四轮使用同一组 
𝑊
𝐾
、
𝑊
𝑉
W
K
	​

、W
V
	​

，每轮输入隐藏状态不同，通常仍产生不同的 K/V。若维持常规逐有效深度的 attention 语义，KV 应按有效深度计数，而不是按独立权重 block 数计数。这是从 KV 的生成方式直接得到的推论；不能仅靠减少 ROM 参数量把它省掉。
GitHub

所以，我现在会把判断表述为：

Taalas 的 HC1 用“硬化权重＋片上可写 SRAM”处理固定与动态两类数据。它没有消除 KV cache，而是在给定的上下文和服务条件下，把 KV 路径也做进了专用系统。随着上下文和驻留会话增加，KV 仍可能重新成为容量、带宽乃至芯片面积的主导项。

对我们的设计，是否需要堆叠 RAM，真正应该由 KV＋LoRA＋运行状态的联合预算决定；仅仅证明 ROM tiles 能高效供给权重，还没有证明整颗推理芯片成立。

---

## Turn 27

### User *(Msg #54)*

mask ROM recall fabric  是什么，ROM 使用什么晶体管结构实现

### ChatGPT *(Msg #55)*

“mask ROM recall fabric”不是一种新型晶体管的名称，而是 Taalas 对其固定权重存储—计算结构的称呼。真正值得研究的是：它怎样用晶体管、掩模固定的连接，以及共享计算电路，把权重编码成硬件。

这次查到了 Taalas 自己的电路专利，比此前的采访提供了更具体的结构。不过必须分清：专利披露了可实现方案，不代表 HC1 一定原样采用其中某一张电路图。

一、“recall fabric”到底指什么？

Taalas 在采访中把芯片分为 mask ROM recall fabric 和 SRAM recall fabric：前者承担固定模型，后者保留 KV、适配器等动态能力。公司官方文章则强调，目标是将存储与计算结合，而不是简单地用 ROM 替换显存。
nextplatform
+1

因此，这里的 fabric 更适合理解为：

由大量存储／可读单元、连接网络、读出和运算电路组成的阵列体系。

它不应直接理解成：

普通 ROM 宏
+
旁边放一组普通 MAC
普通 ROM 宏+旁边放一组普通 MAC

Taalas 的公开专利提供了另一种思路：**固定连接不仅能表示“权重是多少”，还可以决定“该参数应该取得哪一个计算结果”。**这使存储与运算的边界发生了变化。
Google Patents
+1

底层晶体管是什么？

HC1 官方规格是 TSMC 6nm；TSMC 将 N6 明确归类为 FinFET 工艺。因此，能确认它的制造平台是 FinFET，而不是凭“ROM”这个名称推断它使用浮栅、DRAM 电容或某种特殊存储器件。具体 ROM 单元的鳍数、尺寸、阈值型号和版图，公开产品资料没有给出。
Taalas
+1

这里有三个不同层次，不能混为一谈：


| 层次 | 需要回答的问题 |
| --- | --- |
| 器件结构 | 用平面 MOSFET、FinFET，还是其他器件？ |
| 存储编码 | 用连接有无、连接目标、阈值或其他方式表示数据？ |
| 计算架构 | 读出权重后再乘，还是由固定连接直接选取乘积？ |


FinFET 回答第一层，mask ROM 回答第二层，recall fabric 涉及第二、第三层的组合。

二、普通 mask ROM：数据可以存在线路里，而不是存成电荷

先看最容易理解的一种实现：MOS 晶体管＋掩模决定的接触孔／通孔连接。商业 ROM IP 确实存在这种路线，例如 Silvaco 的 ROM compiler 明确使用 Via-1 作为内容编程层。
Silvaco

下面是一个简化的二进制读出例子，不是 HC1 电路图：

Plain text
预充电后的读线 ── 掩模决定是否接通 ── MOS晶体管 ── GND
                                      │
                                    字线控制

读取时，让选中的晶体管导通：

存在完整导电路径，读线发生放电；
缺少连接，读线保留原来的电平；
感测电路将两种结果解释为 0／1，具体极性由电路定义。

Taalas 的专利也说明了通过连接有无、读线电压变化来读取内容的实现方式。
Google Patents

关键是：

永久保存的数据，是制造后留下的物理连接关系；读出时产生的电压或电流，只是检测这个关系的手段。

所以它不要求每个 bit 都有一个保持可写状态的电路。但“一个存储位置用一只晶体管”，也不意味着整个 ROM 每 bit 的成本只有那只晶体管——外围选择、驱动、读出与布线仍然存在。

三、Taalas 专利中的一个具体结构：一只访问晶体管服务多个固定连接

这里最直接的来源是：

WO2025217724A1，Mask Programmable ROM Using Shared Connections。

该专利描述：一个晶体管的栅极连接字线；源／漏中的一端作为读出端，另一端作为“bit terminal”；多条金属 bit line 从这个端子上方经过，掩模决定哪些线与它连接。
Google Patents

可以把它理解为下面的概念结构：

Plain text
Bit line 0 ── 无连接 ──┐
Bit line 1 ── 有连接 ──┤
Bit line 2 ── 有连接 ──┼── 公共 bit terminal
Bit line 3 ── 有连接 ──┘          │
                              访问晶体管
                                  │
                              读线／感测
                         字线控制晶体管栅极

专利图示给出了多条线中部分有 via、部分没有 via 的结构，并讨论逐条选择 bit line 的读取方式。为了避免多条线之间产生不希望的电流路径，某些实施例还加入二极管隔离。
Google Patents
+1

这说明：

“一只晶体管对应多个 bit”不一定意味着晶体管内部保存了多个精密电荷等级。也可以是多个物理连接位置共用一个访问器件。

不过，共享访问器件不等于多个 bit 可以同时、零开销读出。读出周期、金属线数量、感测电路和寄生参数都要计算；该专利就包含多周期读取的例子。
Google Patents

四、更重要的一项专利：固定的不是四个数值 bit，而是“选择哪一种乘积”

这更接近理解 Taalas 所说的“存储和计算融合”。

在 US20250123802A1，Large Parameter Set Computation Accelerator Using Configurable Connectivity Mesh 中，Taalas 描述了：

一组共享乘法器 → 可配置／掩模固定的连接网络 → 可读单元。

专利的 Figure 4 画出了一个访问晶体管：栅极接字线，一端接读出 bit line，另一端通过连接网络接到某个乘法结果路径。Figure 10 则明确画出了共享乘法器和结果分发。
Patent Images
+1

用一个四位权重的例子解释

下面只是数学说明，不是 HC1 的实际量化格式。

假设权重只取码本中的 16 个值：

𝐶
=
{
𝑐
0
,
𝑐
1
,
…
,
𝑐
15
}
C={c
0
	​

,c
1
	​

,…,c
15
	​

}

对于同一个输入 
𝑥
x，先由共享电路计算：

𝑝
𝑘
=
𝑥
 
𝑐
𝑘
,
𝑘
=
0
,
…
,
15
p
k
	​

=xc
k
	​

,k=0,…,15

某个权重位置需要的是 
𝑤
𝑖
=
𝑐
7
w
i
	​

=c
7
	​

，那么它不一定要先读出二进制权重，再执行一次独立乘法；它可以通过固定连接取得：

𝑦
𝑖
=
𝑝
7
=
𝑥
 
𝑐
7
y
i
	​

=p
7
	​

=xc
7
	​


也就是：

Plain text
                         p0 = x × c0 ──────────
                         p1 = x × c1 ──────────
输入 x → 共享乘积生成       ...
                         p7 = x × c7 ── 固定连接 ── 访问晶体管 → 读出
                         ...
                         p15= x × c15───────────

这种“先生成有限种乘积，再按权重选择”的结构，在 Taalas 另一项 WO2025147771A1 中也有明确描述：存储单元保存参数对应的地址／编码，选择电路根据编码挑选乘法器输出，后续再累加。
Google Patents
+1

四位信息可以体现在“16 条候选路径中选哪一条”，而不必表现为四个独立的可读二进制存储单元。

那“一个晶体管完成四位存储和乘法”应该怎样理解？

Taalas 创始人在采访中确实声称，可以用一个晶体管承载四位权重及相关乘法，并强调计算是数字式的，但没有公开具体实现细节。
nextplatform

结合上述专利，存在一种与该说法相容的解释：

每个参数位置主要通过一个访问晶体管和固定连接，选出已经由共享电路生成的乘积；不是一只孤立晶体管实现了一个完整、多位、任意输入的乘法器。

这里仍需要共享乘积生成、驱动、读出、时序和累加电路。专利还允许数字结果以串行位流传输，所以一条导线通过一个晶体管，并不意味着整个多位乘积在一个时刻以并行形式穿过它。
patents.google.com

因此，不能把那句宣传口径直接换算成：

整个系统晶体管数
=
参数数
整个系统晶体管数=参数数

也不能据此推断所有矩阵运算都是“单晶体管、单周期”。

五、Taalas 还公开过另一条路线：多参考偏置的多位 ROM

需要特别说明，Taalas 的专利并不只有上述数字连接方案。

US20250029669A1，Multibit High Density Read Only Memory Using Multiple Reference Biases 描述了另一种结构：将 FET 的端子固定连接到不同参考偏置，利用所形成的导电状态表示多位值，并通过电压、电流或充电时间等方式读取。该专利也明确讨论模拟读出及噪声处理。
Google Patents

这与“多条数字连接共用访问晶体管”不是同一个机制。

所以目前能负责任地说的是：

Taalas 公开研究过连接编码、参数编码选乘积，以及多偏置多位 ROM 等不同实施方式。不能因为其中一项专利使用模拟感测，就说 HC1 一定是模拟存算；也不能因为采访说计算是数字式，就把其他专利误读成全部只有二值电平。

我目前没有找到把 HC1 的量产 bitcell、具体专利实施例与完整版图一一对应起来的公开资料。

六、这对我们的 ROM-LPU 论文有一个实质影响

此前我们的主模型是：

ROM 保存权重
→
读出权重 bit
→
MAC 计算
ROM 保存权重→读出权重 bit→MAC 计算

这适用于我们定义的权重流式 ROM tile。

但 Taalas 的上述专利提示另一类候选：

固定连接／参数编码
+
共享乘积生成
→
直接读出所需乘积
固定连接／参数编码+共享乘积生成→直接读出所需乘积

这意味着，**我们不能把“每 token 读取多少 GB 权重”的接口模型，原样当成所有 ROM 推理结构的普遍下界。**在后一类结构中，跨越某个接口的可能是输入、乘积位流、选择编码或累加结果，而不是显式的权重数值；当然，内部访问、驱动和读出成本仍然要支付。这个区别直接来自专利所描述的数据流。
Google Patents
+1

对我们的设计而言，应当分别比较：


| 候选结构 | 固定信息主要体现在哪里 | 核心评价对象 |
| --- | --- | --- |
| 存储型 ROM tile | 权重数据及其编码 | 容量、读带宽、权重到 MAC 的传输 |
| 连接／选择型 fabric | 连接关系或参数选择码 | 共享乘积成本、布线、扇出、串行读出与累加 |
| 多偏置多位 ROM | 固定偏置连接及导电状态 | 有效密度、感测精度、噪声、校准与吞吐 |


这是三个不同的电路—架构选择，不能只用同一个“Gbit/mm²”数字决定优劣。

最终回答你的问题：HC1 的制造平台是 N6 FinFET；“mask ROM recall fabric”不是另一种神秘晶体管，而是一种把固定信息编码进电路连接、并与运算结合的专用结构。Taalas 的公开专利已经给出了具体的 FET 和连接方案，但尚不足以确认 HC1 究竟采用哪一种组合。最关键的创新线索，不只是“用什么晶体管存 bit”，而是“是否还需要把权重作为一个数读出来，再交给独立乘法器”。

---

## Turn 28

### User *(Msg #56)*

大白话，taalas 可以同时读出权重还是可以查表读乘积如果是4比他

### ChatGPT *(Msg #57)*

**大白话：按 Taalas 公开专利里的这种方案，更接近你说的“查表拿乘积”，而不只是“同时读出很多个 4-bit 权重，再分别做乘法”。**不过这描述的是其专利方案，不能直接认定 HC1 的全部电路就是这样。
Google Patents

用 4-bit 举个例子

4-bit 最多表示 16 种值。先用最简单的 0～15 举例，暂时不考虑负数和量化缩放。

假设当前输入是 10，先由一组共享电路生成：

Plain text
权重可能值：  0    1    2    3  ……   7  ……  12  ……  15
对应乘积：    0   10   20   30  ……  70  …… 120  …… 150

然后，多个权重位置各自选结果：


| 某个位置的固定权重 | 直接选择的乘积 |
| --- | --- |
| 3 | 30 |
| 7 | 70 |
| 3 | 30，再利用同一个结果 |
| 12 | 120 |


**重点就是：同一个输入要乘很多权重，但权重只有16种可能，不必每个位置都重新乘一遍。先生成16种结果，再按各位置的权重选择。**Taalas 的专利明确描述了这个办法。
Google Patents

ROM 在这里到底“存”的是什么？

可以理解为存“我应该选第几个结果”，而不是存最终乘积。

公开专利里有两种表达方式：

**一种是存编号。**例如 ROM 里存 0111，也就是编号7；读出这个编号，让选择电路取第7路乘积。
Google Patents

**另一种更直接：连线固定。**这个权重位置就是7，就在制造时把它接到“输入×7”那条结果线上，运行时直接从那里取结果。
Google Patents

**不是把所有未来乘积都提前烧进 ROM。**输入从10变成20，16种乘积也随之重新生成；不变的是每个权重位置选哪一路。
Google Patents

能不能“同时读”？

**可以让多个权重位置并行取得各自的乘积。**但“多个位置并行”，不代表“每个乘积的所有 bit 都在一个时钟里出来”；专利也允许每个乘积按 bit 串行输出。4-bit 指的是权重精度，不是乘积只能有4-bit。
Google Patents
+1

一句话：普通做法是“读出权重，再乘”；这种做法是“先共享生成几种乘积，权重负责选”。选完以后，该累加的结果仍然要累加。
Google Patents

---

## Turn 29

### User *(Msg #58)*

也就是固定权重的情况下，输入假设只有有限种，比如4 bit，那么可以通过查表法一次读出所有的乘积

### ChatGPT *(Msg #59)*

对，你这个理解成立。更进一步：如果输入和权重都是 4-bit，连前面“先算出16种乘积”的步骤，也可以用一张预先做好的小表代替。

但要准确说成：用一个输入值作为地址，一次选出“这个输入对应的一整组乘积”，不等于一次完成整个矩阵乘法。

1. 这张表其实可以很小

下面用输入、权重都是 0～15 的无符号整数举例，不计量化缩放。这是我们自己的简化推导，不是 HC1 的实际格式。

把所有可能的乘法结果提前放进去：


| 输入值，也就是查表地址 | ×0 | ×1 | ×2 | ×3 | …… | ×7 | …… | ×15 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 0 | 0 | 0 | 0 | …… | 0 | …… | 0 |
| 1 | 0 | 1 | 2 | 3 | …… | 7 | …… | 15 |
| 2 | 0 | 2 | 4 | 6 | …… | 14 | …… | 30 |
| …… |  |  |  |  |  |  |  |  |
| 10 | 0 | 10 | 20 | 30 | …… | 70 | …… | 150 |
| 15 | 0 | 15 | 30 | 45 | …… | 105 | …… | 225 |


输入是10，就选中第10行，得到 [0, 10, 20, 30, …, 150]。

总共只有：

16
种输入
×
16
种权重
×
8
bit乘积
=
2048
bit
=
256
字节
16种输入×16种权重×8bit乘积=2048bit=256字节

也就是一张 16行、每行128 bit 的表。若读出接口足够宽，一次读操作就能取得这一行的16种乘积。

2. 固定权重负责“把正确结果接到正确位置”

假设这一组固定权重是：

Plain text
[3, 7, 3, 12]

输入10查表后，各个位置按固定权重选择：

Plain text
权重位置0：固定接第3路  → 30
权重位置1：固定接第7路  → 70
权重位置2：固定接第3路  → 30
权重位置3：固定接第12路 → 120

最后得到：

Plain text
[30, 70, 30, 120]

**同样的权重值可以复用同一个候选乘积，不必给每个权重位置都保存一份完整乘法表。**Taalas 的连接网络专利描述的核心，正是把有限种候选乘积，通过与权重对应的连接分发到不同位置。
Google Patents

因此，你提出的实现可以概括为：

输入查小表 → 得到16种候选乘积 → 固定权重连线选结果 → 后面累加。

那256字节只是乘积表的数据量，并不包含整组权重的选择连接、驱动、输出通路和累加器。

3. “所有乘积”有一个范围：必须是同一个输入对应的那一组

例如一个输出需要：

𝑦
=
3
𝑥
1
+
7
𝑥
2
+
12
𝑥
3
y=3x
1
	​

+7x
2
	​

+12x
3
	​


如果 
𝑥
1
、
𝑥
2
、
𝑥
3
x
1
	​

、x
2
	​

、x
3
	​

 不同，就需要分别查它们对应的行，再把选出的结果相加。可以复制查表单元来并行做，也可以分几次做。

所以，**查表可以替代乘法，但不会自动消除不同输入的处理和加法。**Taalas 专利也明确描述了：不同输入依次进入，读出的向量结果再累加，用来完成矩阵／向量计算。
Google Patents

另外，一次读操作不保证一个时钟就输出全部 bit；这取决于读口宽度和实现方式。Taalas 的另一项专利同时描述了全并行和按 bit 串行输出的方案。
Google Patents

4. 你说的，比刚才的解释又进一步

刚才描述的是：

**权重只有16种 → 运行时生成16种候选乘积 → 按固定权重选择。**这是相关专利明确披露的路线。
Google Patents

你现在加了一个条件：

输入也只有16种 → 连候选乘积都可以事先穷举 → 运行时只查表和选通。

**这个推理是对的。**但它是我们基于“输入、权重均为4-bit”的实现推导，不能据此认定 HC1 的输入就是4-bit，或者它实际采用了这张预存表。

核心区别已经很清楚了：不是“从 ROM 读出权重，再乘”；而是“输入选择一行结果，固定权重决定拿哪一路结果”。

---

## Turn 30

### User *(Msg #60)*

ROM 需要什么工艺呢

### ChatGPT *(Msg #61)*

**做我们刚才讨论的“4-bit 输入查表＋固定权重选结果”，普通 CMOS 逻辑工艺就可以，不必使用专门的 DRAM 或 Flash 存储工艺，也不要求必须上 6nm。**商业化的 via-programmed ROM 已经覆盖 55nm、40nm、28nm、22nm 等节点；但是否能用于某家晶圆厂的具体工艺，需要确认对应的 ROM IP。
Silvaco

关键要分清：小乘法表怎么做，以及几十亿个权重如何固定下来，是两个不同的问题。

1. 那张 4-bit 乘法表，甚至不一定需要真正的 ROM 阵列

沿用我们刚才的无符号整数例子：

16
种输入
×
16
种权重
×
8
bit乘积
=
256
字节
16种输入×16种权重×8bit乘积=256字节

它本质上只是一个固定函数：

输入4个 bit，输出这一行的16种乘积。

这个函数可以做成小 ROM，也可以直接综合成普通逻辑门和选择器电路。逻辑综合工具本来就支持将 ROM 映射为逻辑实现，因此不必为这张小表开发特殊存储器件。
YosysHQ Docs

**但“查表”不自动比普通乘法器更小、更快。**这是两种实现方式，需要在同一工艺、相同输出并行度下比较综合和布局结果，而不是因为叫 ROM 就认定有优势。

2. 大量固定权重，可以用“金属线接哪里”来保存

对于我们正在讨论的连接选择型方案，底下仍然是普通晶体管，上面是金属互连；模型权重决定某个位置连接到哪一路候选乘积。

例如：


| 固定权重 | 制造时留下的连接 |
| --- | --- |
| 3 | 接到“输入×3”的结果路径 |
| 7 | 接到“输入×7”的结果路径 |
| 12 | 接到“输入×12”的结果路径 |


Taalas 的公开专利明确提出，可以通过为模型定制的金属布线掩模来配置这种连接网络。这是专利披露的实现路线，不等于已经确认 HC1 的完整量产电路。
Google Patents

普通存储型 ROM 也有类似的制造思想，只是它编码的是 bit，而不是乘积路径。例如 Via ROM：

两层金属之间，某个位置做不做连接孔，决定那里存储的内容。

Silvaco 明确采用 Via-1 作为内容编程层，也就是第一、第二金属层之间的连接层。不是给晶体管灌入电荷，而是把连接关系做死。
Silvaco

所以，对这条路线：

特殊之处主要在电路、阵列和布线设计，不一定在晶体管制造工艺。

3. 那么 28nm、40nm 和 Taalas 的 6nm，差别在哪里？

“能实现功能”与“能把整个模型做得足够小、快、省电”，是两回事。

Taalas 官方确认 HC1 使用 TSMC 6nm；TSMC 将 N6 归类为 FinFET 工艺。这个事实说明其整颗芯片选用了先进逻辑平台，但不能推出“做 mask ROM 必须采用 FinFET”。
Taalas
+1

对我们的方案，我会按下面的顺序选择，而不是先定死节点：


| 要做的东西 | 工艺选择重点 |
| --- | --- |
| 验证小型4-bit查表单元 | 可取得的普通逻辑工艺、标准单元库和流片条件 |
| 实现大规模固定权重选择阵列 | 每个权重位置的实际面积、金属布线、读出与驱动能力 |
| 实现完整推理芯片 | 再加上累加器、KV／LoRA SRAM、控制和互连的面积与功耗 |
| 独立 ROM tile，再与计算芯片键合 | 除上述指标，还需要封装接口和工艺兼容性 |


**作为工程评估起点，28nm／40nm值得比较；但现在不能认定它们一定比6nm便宜。**如果较老节点导致阵列过大、连线过长或需要更多芯粒，最终整机成本可能反而不利。选择依据应是同一个设计的面积、速度、能耗和良品成本，而不只是晶圆单价。

尤其是查表型架构，不能只算那张256字节的表。**几亿、几十亿个权重位置的选择连接，以及把结果送出去、累加起来的电路，才可能是大头。**这是我们建立成本模型时必须分别计入的部分。

4. 什么时候才需要特殊 ROM 工艺？

如果追求的是另一条路线——专用高密度存储单元——就可能需要额外工艺整合。

例如我们前面讨论的国产40nm二极管 ROM，采用了双沟槽隔离和特殊接触孔结构。它不是简单拿普通逻辑标准单元拼出来的阵列。
Jeit

因此，不能把两条路线混在一起：

**普通 CMOS＋定制连接／读出电路：**先利用已有逻辑工艺，创新主要在电路和架构。

**专用高密度二极管／其他存储单元：**可能获得不同的容量密度，但要承担器件、工艺和可靠性开发。

按现在的查表／固定选择思路，没有必要一开始就押注第二条。

5. 对年度换权重，你的想法也能保留

在刚才那个整数乘法例子里，0～15的乘法表不会因为模型升级而变化；变的是每个权重位置选择哪一路。

因此可以把设计目标定成：

**基础晶体管、电路结构和乘法表不变；新 checkpoint 主要改变权重对应的连接掩模。**Taalas 的相关专利也明确描述了通过改变连接网络来承载不同训练模型的思路。
Google Patents

但这必须从一开始就按“内容掩模可变”设计。若把每个 checkpoint 随意综合成完全不同的逻辑网络，就不能再保证只换一层掩模。

结论：我们首先需要的是“普通 CMOS 上的定制 ROM／固定连接计算宏”，不一定需要一种新的存储工艺。真正要向工艺和电路团队索取的，是一块实际小阵列的面积、速度、能耗，以及换权重究竟要改哪些掩模。

---

## Turn 31

### User *(Msg #62)*

使用先进工艺作ROM有意义吗

### ChatGPT *(Msg #63)*

有意义，而且对我们正在讨论的“固定权重＋查表／选通＋累加”结构，先进工艺的价值可能比普通存储型 ROM 更大。

我前面说“ROM 不需要先进工艺”，准确含义应该是：成熟工艺也能实现功能，不等于成熟工艺一定是成本、面积和能效的最优选择。

真正要问的是：

先进工艺多花的钱，能否通过更小的阵列、更少的芯片、更短的互连和更高的计算效率赚回来？

一、先进工艺做 ROM，已经有商业 IP，不是反常做法

Synopsys 官方目录中明确列有 TSMC N6 高密度 Via ROM、N5 高密度 Via ROM，以及 N3E 高速 Via ROM。因此，“ROM 单元简单，所以先进工艺没有价值”这个判断不成立。
Synopsys
+2

但这些目录只能证明先进节点上有 ROM 实现和编译器，不能证明它们已经适合我们的几十 Gbit、超宽读取、固定权重计算阵列。那个规模的有效密度和成本，仍须单独评估。

Taalas 的 HC1 本身使用 TSMC 6nm、815 mm²，也说明固定模型芯片完全可能选择先进逻辑工艺。不过它是完整推理芯片，不能把全部面积当成 ROM，更不能据此认定 N6 对任何纯存储 ROM 都最划算。
Taalas

二、对查表型架构，真正昂贵的不是那张256字节的小表

沿用我们刚才的简化例子，输入与权重都是无符号4-bit：

16
×
16
×
8
 bit
=
256
 byte
16×16×8 bit=256 byte

这张乘法表本身很小。

难的是：如何让几亿、几十亿个固定权重位置，各自取得正确的结果，并以足够高的速度送去累加。

Taalas 的连接网络专利里，不只是存储位置，还包括共享乘积生成、固定连接网络、访问单元和结果读出。因此，它更像一种把固定信息嵌入数据通路的计算阵列，而不是单纯放大的一颗 ROM。
Google Patents

对于这种架构，我们应该把面积拆成：

𝐴
总
=
𝐴
权重编码/选择
+
𝐴
乘积生成
+
𝐴
读出与驱动
+
𝐴
累加
+
𝐴
状态与控制
A
总
	​

=A
权重编码/选择
	​

+A
乘积生成
	​

+A
读出与驱动
	​

+A
累加
	​

+A
状态与控制
	​


**先进工艺只要能同时压缩其中几项，就可能有很大价值。**即使固定连接本身缩小不多，计算和控制部分缩小也可能使整个阵列更划算。这是架构上的推论，具体改善幅度需要真实布局验证。

换句话说：

如果 ROM 只负责“保存数据”，主要比较每个有效 bit 的成本；如果 ROM 还承担“选出计算结果”，就必须比较整个计算单元的成本。

三、晶圆更贵，做出来的每个权重反而可能更便宜

这里最容易产生的误解是：

先进工艺晶圆贵 → 用它存固定权重一定浪费。

我们可以用一个简化成本模型看清楚。假设晶圆尺寸相同，忽略边缘损失，制造成本大致满足：

𝐶
先进
𝐶
成熟
≈
先进晶圆价格
成熟晶圆价格
×
先进设计面积
成熟设计面积
×
成熟良率
先进良率
C
成熟
	​

C
先进
	​

	​

≈
成熟晶圆价格
先进晶圆价格
	​

×
成熟设计面积
先进设计面积
	​

×
先进良率
成熟良率
	​


这是用于判断方向的算式，不包含掩模、设计、封装和测试费用。

举一个完全假设的例子，不代表当前报价：先进晶圆贵3倍，两边良率相同。


| 相同功能在先进工艺上的面积 | 简化制造成本 | 结果 |
| --- | --- | --- |
| 缩小到原来的 1/4 |  |  |

3
×
1
/
4
=
0.75

| 3×1/4=0.75 | 反而便宜25% |
| --- | --- |
| 只缩小到原来的 1/2 |  |

3
×
1
/
2
=
1.5
3×1/2=1.5	贵50%

所以决定因素不是“先进还是成熟”，而是：

在相同容量、相同吞吐和可靠性要求下，实际面积缩小了多少。

特别要注意，这里应使用整个宏或计算 tile 的有效面积，而不是挑一个最小晶体管或 bitcell 的面积来计算。

四、对我们的独立 ROM tiles，先进工艺还可能决定“能不能放得下”

我们之前确定的结构是：多个 ROM tiles 并排键合在计算芯片上。

这个结构有一个硬约束：

∑
𝐴
ROM tiles
+
排布保留区
≤
底层可覆盖面积
∑A
ROM tiles
	​

+排布保留区≤底层可覆盖面积

假设底层计算芯片为 400 mm²，允许覆盖80%，那么上面只有 320 mm² 可用。

如果某个成熟工艺方案需要600 mm²，而另一个工艺方案在满足相同服务能力后只需要250 mm²，那么后者的价值不只是“ROM 小了一些”：

它可能让单层直接键合成为可行方案，避免改成多个计算模块、侧向存储或额外堆叠层。

这里的600和250都是示例，不是实际工艺预测。但几何结论是确定的。

因此，成熟节点省下的晶圆加工费，有可能被更大的底层载体、更多芯粒和更复杂的互连吃掉。

还有一个反方向的提醒：如果只把下面的 compute die 缩小，而上面的 ROM 不缩小，ROM 的覆盖问题反而会更严重。ROM 节点与 compute 节点必须一起选择，不能各自追求最便宜或最先进。

五、但“节点越先进，ROM 越好”也不成立
1. 节点名字不是面积缩放比例

不能用：

(
28
/
6
)
2
(28/6)
2

直接推导28nm迁到6nm能缩小多少。

台积电公开的 N6 对 N7 改善，是约 18%的逻辑密度提升；这本身也只是逻辑密度指标，不是某个 ROM 宏的面积承诺。
TSMC

对于固定连接阵列，必须分别检查晶体管、接触孔、金属线、读出电路和外围，不能把它们视为同比缩小。

2. 靠连线编码权重，不等于连线没有成本

我们刚才讨论“权重7就接第7路乘积”，很直观。但把这种连接复制到大量参数位置，仍然需要布线、驱动和读出。

先进节点的金属线可以排得更密，却也可能受到更高电阻、布线拥塞和 RC 延迟限制。imec 的互连研究明确把这些列为持续缩小尺寸时的瓶颈。
imec
+1

所以，更多连接挤进同一面积，不保证同样容易驱动，也不保证功耗按面积同比下降。

3. 更快的 ROM，不一定让整个模型更快

按我们前面的系统模型，最终速度还受 KV、LoRA、attention 和累加路径限制。

如果真正的瓶颈已经是 KV 外存访问，把 ROM 再做快一倍，也不一定改善端到端生成速度。此时先进工艺可能仍有面积或能耗价值，但不能只用 ROM 峰值读速率证明它值得。

六、对我们的方案，我会改变此前的优先假设

**不再预设“ROM 一定用28／40nm，compute 一定用先进节点”。**这应该是待比较的方案，而不是设计原则。

我会保留三个候选：


| 候选 | 主要希望获得的收益 | 必须证明的事情 |
| --- | --- | --- |
| 成熟工艺纯 ROM＋先进计算 die | 存储与计算分别选工艺 | ROM 面积、供给带宽和键合成本是否合适 |
| 较先进工艺 ROM／选择阵列＋计算 die | 提高权重密度，减少 tile 数和覆盖负担 | 密度收益能否抵消晶圆、掩模与开发成本 |
| 先进工艺存储—计算一体阵列 | 减少存储与计算之间的接口，整体优化 | 固定连接、计算、动态状态和更新机制的完整成本 |


Taalas 官方强调的是把存储与计算放在同一芯片中，并避免依赖 HBM、3D stacking 和复杂高速 I/O。这代表另一种系统取舍，并不等于“用昂贵工艺单纯制造一大块只读内存”。
Taalas

我的结论

先进工艺做 ROM 有意义；对于权重非常多、要求极高并行度、又把选择和计算融合起来的架构，甚至可能是更合理的选择。

我们真正要比较的不是：

28nm ROM 和6nm ROM，哪个晶圆便宜？

而是：

让同一组固定权重，以同样速度、同样精度完成计算，哪一种工艺与架构组合的良品成本和能耗更低？

“成熟工艺能做”只是可行性起点；“先进工艺是否值得”必须由完整 tile 的面积、吞吐、能耗和制造成本决定。

---

## Turn 32

### User *(Msg #64)*

Taalas 的 HC1 主要推理什么模型

### ChatGPT *(Msg #65)*

**HC1 目前官方公开展示、用于测速的主要模型是 Meta 的 Llama 3.1 8B，也就是约 80 亿参数的模型。**Taalas 将它定位为 HC1 Technology Demonstrator（技术验证产品）。
Taalas

更准确地说，它运行的是 Taalas 专门量化并硬化的 Llama 3.1 8B 版本，不是原始高精度权重：


| 项目 | 官方披露 |
| --- | --- |
| 权重精度 | 自定义 3-bit／6-bit 混合量化；官方承认相对 GPU 评测存在一定质量下降。 |

Taalas

动态适配	支持 LoRA，上下文窗口可配置；并非整颗芯片所有内容都不可变。
Taalas

公布速度	约 17,000 token/s／用户，测试条件为约 1K 输入、1K 输出，由 Taalas 自测，不能直接外推到长上下文。
Taalas
为什么选这个模型？

Taalas 官方解释得很直接：**模型较小、权重可获得，适合以较低的实施复杂度验证第一次模型硬化。**公司也明确承认，这个首发模型并不代表最前沿的模型能力。
Taalas

所以理解 HC1 时，应当把两件事分开：

它展示的是“把一个确定的模型跑得极快”，不是“这个模型本身特别强”。

另外，对应我们刚才的查表讨论：**HC1 实际披露的是 3／6-bit 混合权重，不是我们举例的“输入4-bit、权重4-bit”。**那个256字节乘法表是用于解释原理的算例，不能当成 HC1 的实际电路规格。Taalas 提到的标准4-bit浮点格式，属于其第二代硅平台。
Taalas

---

## Turn 33

### User *(Msg #66)*

8B模型需要800平方毫米？

### ChatGPT *(Msg #67)*

**是的，HC1 的官方规格确实是：用一颗 815 mm²、TSMC 6nm、530 亿晶体管的芯片，运行 Llama 3.1 8B。不是面积写错了。**如果把它想象成正方形，边长约为28.5毫米。
Taalas

但要分清两句话：

“HC1 这套8B推理系统用了815 mm²”——是事实。
“存下8B权重，必然需要815 mm²”——不能这样推断。

这里面有几个关键问题。

1. 那张256字节的乘法表，并没有把8B权重变没

这正好接上我们刚才的查表讨论。

小表只保存“怎么算乘法”，模型还要保存“每个位置选哪一种乘法结果”。

假设有80亿个独立权重，每个权重从16种值里选一个，那么未压缩的选择信息就是：

8
×
10
9
×
4
 bit
=
32
 Gbit
=
4
 GB
8×10
9
×4 bit=32 Gbit=4 GB

所以：


| 内容 | 在这个简化例子中的信息量 |
| --- | --- |
| 所有4-bit输入与4-bit权重的乘积表 | 256字节 |
| 80亿个权重位置各自选择哪一路 | 约4 GB |


共享乘法结果，可以减少重复计算；但不能自动消除80亿个位置各自的选择信息。

这些信息可以存在掩模连接里，不一定体现为32 Gbit传统 ROM bitcell，但它们仍然需要物理实现。只有进一步利用参数共享、压缩或结构规律，才可能减少这部分独立信息。

这里的4-bit是算例；HC1官方披露的是 3-bit／6-bit混合权重，没有给出足以计算完整编码容量的详细比例。
Taalas

2. 815 mm²还包含可写 SRAM，不全是权重

Taalas在直接采访中说明，HC1将固定权重结构与可编程 SRAM 放在同一颗芯片上，SRAM用于 KV cache和微调适配。因此不能把整个815 mm²都算成固定权重阵列。
EE Times

而且，存储和计算在它的架构中高度融合，不能简单划出“纯ROM”和“纯计算”后就按普通存储器计算密度。公司官方强调的正是将两者结合。
Taalas

这轮查到的官方资料没有公开可信的面积拆分，所以目前不能说：

固定权重占了多少平方毫米；
KV／LoRA SRAM占了多少；
读出、计算和互连各占多少。

尤其不能拿：

815
 mm
2
÷
8
𝐵
815 mm
2
÷8B

当作它的“ROM每参数面积”，然后直接外推27B或者70B。

3. 它的设计目标不是“用最小芯片把8B跑起来”

HC1官方公布的是约 17,000 token/s／用户，对应约1K输入、1K输出的测试条件，而且是公司自测。
Taalas

因此，评价它应该问：

用815 mm²实现这种低延迟推理能力，系统成本是否划算？

而不是只问：

8B为什么需要这么大？

但反过来也不能用速度来替面积辩护：**17K token/s并没有证明815 mm²就是必要面积，也没有证明这是最佳经济点。**若目标只是较低生成速度，更小、复用程度更高的实现是否更划算，需要重新设计和比较，不能把面积直接按速度比例缩小。

4. 一个重要线索：Taalas自己也考虑把 SRAM拆出去

在 2026年2月19日的EE Times直接采访中，Taalas谈到未来把SRAM放到独立芯片，并提出每颗Taalas芯片容纳约 20B参数、采用MXFP4格式的方向。这是当时的规划／推演，不是HC1已经实现的规格。
EE Times

这至少说明，它自己也在权衡：

一颗芯片里，多少面积用于固定模型，多少用于动态状态。

但不能因此倒算“HC1有60%面积都是SRAM”——代际、格式及其他设计变化并没有被控制住。

对我们方案的直接启示

**815 mm²确实是一个不能轻视的面积代价。**它提醒我们：即使权重很低位宽、乘法高度共享，把整个模型及高速动态路径集成到逻辑芯片上，也并不自动得到“小芯片”。

不过，它同时也说明，**我们最初用HC1面积证明“mask ROM本身面积很贵”，证据不够准确。**现在能确定的是整套实现很大，不能确定面积主要被哪一部分消耗。

结论：8B不必然需要800 mm²；HC1选择了815 mm²来实现它这一代完整的超低延迟推理系统。对我们的设计，关键不是照着这个面积缩放模型，而是查清“固定信息、动态SRAM和计算供给”三者到底谁占了大头。

---

## Turn 34

### User *(Msg #68)*

taalas 没有使用RK1828的DRAM stacking吗

### ChatGPT *(Msg #69)*

**没有。就公开的 HC1 而言，Taalas 明确没有采用 RK1828 那样的 3D 堆叠 DRAM。**这不是根据资料缺失做出的猜测：Taalas 自己把“不依赖 HBM、先进封装和 3D stacking”列为其设计特点。
Taalas

1. 两者采用了不同的存储路线
	Taalas HC1	Rockchip RK1828

| 固定模型部分 | 权重硬化到专用结构中 | 可加载模型，配合内置 DRAM 执行 |
| --- | --- | --- |
| 可写存储 | 与计算集成在同一裸片上的 SRAM，用于 KV、适配参数等 | 5 GB 3D 堆叠 DRAM |
| 集成方式 | 固定权重结构、计算和 SRAM 集成在同一逻辑芯片 | DRAM 堆叠封装在计算芯片上方 |
| 公开架构重点 | 避免依赖堆叠存储和复杂外部接口 | 用堆叠 DRAM 提高存储带宽、缩短连接距离 |


HC1 的 SRAM 分工来自 Taalas 高管的直接采访；RK1828 的 5 GB 容量由模块厂商明确列出，瑞芯微官方也明确说明 DRAM 直接堆叠在计算芯片上方，提供数百 GB/s 带宽。
EE Times
+2

所以，RK1828 资料中的“内置／片上 DRAM”，不能理解为 DRAM 与 NPU 都是在同一块逻辑硅片上制造的；这里包含了封装内的垂直集成。
Rockchip

2. 这确实关系到“为什么 HC1 要815 mm²”

HC1 的815 mm²是一颗完整芯片的面积，不只是硬化权重；可写 SRAM 也在里面。**因此，把动态存储拆出去，确实是释放逻辑裸片面积的一条方向。**但目前没有公开面积分项，不能计算究竟能省多少。
Taalas
+1

而且，Taalas 已经公开讨论过这个方向：在2026年2月19日的直接采访中，公司提到未来可能把 SRAM 拆到独立芯片上，以提高固定模型部分的容纳能力。
EE Times

这里要严格区分：

“把 SRAM 拆出去”不等于“已经改用堆叠 DRAM”。

那次采访没有确认采用 DRAM，也没有确认具体的堆叠封装方案。
EE Times

3. 为什么不直接照搬 RK1828 的办法？

不是原理上不能结合，而是“更多可写容量”和“保住同样的极低延迟”不是一回事。

Taalas 公开表达的选择，是尽量把存储和计算放在同一芯片内，避免堆叠与复杂 I/O；RK1828 则明确采用 DRAM-on-logic，以提高带宽、降低相对外置 DRAM 的传输开销。两者的优化重点不同。
Taalas
+1

如果把 HC1 的 KV 从本地 SRAM 移到堆叠 DRAM，必须重新回答：

动态存储所需带宽
=
每 token 实际访问的 KV 字节数
×
目标 token/s
动态存储所需带宽=每 token 实际访问的 KV 字节数×目标 token/s

例如，纯粹假设每生成一个 token 需要从 DRAM 读取1 GB KV，而有效带宽为500 GB/s，那么这条数据供给路径的上限就是500 token/s——即使固定权重路径还能更快，也会在这里等待。缓存、压缩、注意力结构或计算位置改变后，需要重新计算。

这不是对两款芯片的性能预测，只说明：堆叠解决了“靠近”和“增容”，不自动保证它能替代某个本地 SRAM 路径的全部服务能力。

对我们的方案意味着什么？

**“硬化权重＋计算＋少量本地 SRAM，再用堆叠 DRAM 承担较大的 KV／LoRA”完全可以作为候选架构。**它不必照搬 HC1，也不必把全部权重重新放回 DRAM。

但这是我们的设计选择，不能借用 HC1 的速度，再借用 RK1828 的存储容量，就当成组合后的性能。仍需验证动态存储路径、热、供电、面积和封装成本。

归结起来：HC1 没有用 RK1828 这条堆叠 DRAM 路线。它把可写状态也留在逻辑裸片内；我们可以探索把这部分移到堆叠存储，但换来多少面积、会损失多少速度，必须单独算。

---

## Turn 35

### User *(Msg #70)*

HC1 能提供多少SRAM

### ChatGPT *(Msg #71)*

**目前查不到 HC1 的 SRAM 精确容量的公开一手披露。不能可靠地说它是256 MB、512 MB还是其他容量。**Taalas 官方产品页公布了 815 mm²、530亿晶体管、TSMC 6nm，但没有列出 SRAM 字节数。
Taalas

不过，可以做一个有明确假设的容量上限检查，帮助判断它大概不可能有多大。

1. 已确认的是用途，不是容量

Taalas 高管的直接采访确认：HC1 内有可编程 SRAM，用来承载 KV cache、LoRA／微调参数等动态部分；采访没有给出总容量，也没有给出其中多少可用于 KV。
nextplatform

官方说上下文窗口“可配置”，但没有在该说明中给出对应的 SRAM 容量、最大上下文与并发配置。“可配置”不能理解成完整支持模型理论上的所有上下文长度。
Taalas

2. 用530亿晶体管，可以算出一个条件性上限

先进逻辑工艺中，常见的高密度 SRAM 采用 6T 单元，即每个 bit 使用6只晶体管。但这里必须强调：我没有查到 HC1 实际 SRAM bitcell 的公开确认，下面仅按6T作预算检查。
IEEE CASS

假设把 HC1 官方公布的全部530亿晶体管都拿去做6T存储单元，完全不留给其他电路，那么：

𝐶
max
⁡
=
53
×
10
9
6
×
8
≈
1.104
 GB
≈
1.03
 GiB
C
max
	​

=
6×8
53×10
9
	​

≈1.104 GB≈1.03 GiB

530亿这个总数来自官方规格；除法是本文计算。
Taalas

换一个角度看：


| 假设的 SRAM 容量 | 仅6T存储单元所需晶体管 | 占530亿总数 |
| --- | --- | --- |
| 256 MiB | 约129亿 | 24.3% |
| 512 MiB | 约258亿 | 48.6% |
| 1 GiB | 约515亿 | 97.2% |


这还没有计算 SRAM 的译码、读写外围，更没有计算固定权重结构、运算、互连和控制。HC1 实际还包含固定模型部分，因此上面的1.03 GiB只是“把整颗芯片全做成6T bitcell”的极端预算，不是可用容量。
nextplatform

所以，在常规6T假设下，HC1不可能拥有数GB片上 SRAM；但也不能据此认定它就是256或512 MiB。

3. 这也解释了为什么不能从815 mm²反推 ROM 成本

如果 SRAM 是256 MiB，仅存储单元就要约129亿晶体管；如果是512 MiB，就要约258亿。两种情况对剩余的固定权重与计算预算，影响非常大。

Taalas 也在直接采访中讨论过未来将 SRAM 拆到独立芯片的方向，但没有披露 HC1 的容量分项，因此不能借这个规划反算当前 SRAM 的面积或容量。
EE Times

准确结论：HC1 的 SRAM 容量目前仍是公开资料中的关键缺口。能确认它在片上承载 KV 和适配参数；按6T晶体管预算，容量受约1 GiB的极端总预算约束，实际还必须为其余电路留出大量资源。具体是多少，现有证据不足以给出。

---

## Turn 36

### User *(Msg #72)*

stacking RAM 可能吗

### ChatGPT *(Msg #73)*

**完全可能，而且不必只考虑堆叠 DRAM——SRAM 堆叠已经商业化。**对 HC1 这类“固定权重＋大量动态状态”的架构，把部分 SRAM 拆成独立裸片，再与计算芯片进行3D连接，是有现实技术基础的方案。AMD 的 3D V-Cache 就采用了独立缓存裸片、直接铜—铜键合和 TSV；台积电也公开过 SRAM 堆叠到逻辑芯片上的量产应用。
AMD
+1

这也意味着：上一条用530亿晶体管算出的 SRAM 极限，只针对 HC1 那一颗裸片，不限制增加存储裸片之后的整个封装。

1. SRAM stacking 不是猜想，已经有现成产品证明

AMD 3D V-Cache 的一个具体实现，就是增加一颗 64 MB 缓存裸片，通过高密度垂直连接与计算芯片通信。它不是把普通板级内存焊在旁边，而是真正的3D芯片集成。
amd.com

而且，**“stacking”不意味着存储必须盖在计算芯片上面。**AMD 第二代3D V-Cache把缓存移到计算芯片下方，让高发热的计算核心更靠近散热器。这说明堆叠顺序本身就是热设计的一部分。
AMD

所以，问题已经不是：

SRAM 能不能堆？

而是：

堆多少、如何分区、每个分区提供多大带宽，以及额外成本是否值得。

AMD 的实例证明了技术路线，但不能直接拿它的缓存裸片接到 HC1 上；接口和数据组织仍需针对目标芯片设计。

2. 对 HC1 类架构，可以怎样做？

下面是一个我们可以研究的候选结构，不是 HC1 的实际设计：

Plain text
      SRAM tile 0    SRAM tile 1    SRAM tile 2
           ↕             ↕             ↕
      ┌───────────────────────────────────┐
      │ 固定权重结构＋计算电路             │
      │                                   │
      │ 少量本地 SRAM：缓冲、累加器、控制   │
      └───────────────────────────────────┘

大容量 KV、活动 LoRA 参数可以分布在独立 SRAM tiles 中，计算裸片保留需要最紧密访问的工作集。多个 SRAM tile 也可以分别连接对应计算区域，不必默认全部垂直叠成一根“存储塔”。

台积电 SoIC 支持 Chip-on-Wafer 和 Wafer-on-Wafer，并支持组合不同功能、尺寸和节点的芯片，因此这种“将原本同一芯片内的功能拆开，再紧密连接”的思路有产业平台支持；但具体组合仍需共同设计。
3D Fabric

从面积预算看：

单片方案：固定权重＋计算＋大容量 SRAM
单片方案：固定权重＋计算＋大容量 SRAM

可以改成：

计算裸片：固定权重＋计算＋小容量 SRAM
计算裸片：固定权重＋计算＋小容量 SRAM
存储裸片：大容量 SRAM
存储裸片：大容量 SRAM

**这样可以释放计算裸片的面积，而不是让 SRAM 本身不再占硅面积。**释放多少、是否足以让计算裸片缩小，或者容纳更大模型，还取决于接口、控制和供电新增了多少面积。

按我们之前的6T假设，512 MiB SRAM仅存储单元仍需要约258亿晶体管。堆叠只是把它们放到了另一颗裸片，不会把这笔成本消除。

3. 堆 SRAM 和堆 DRAM，应该分别评估

两种方案都有实际先例：AMD证明了堆叠 SRAM；瑞芯微官方则明确说明 RK182X 将 DRAM 直接堆叠在计算芯片上方，公开带宽为数百 GB/s。它们不是同一种存储实现。
AMD
+1

对我们的架构，我会按目标区分：


| 主要目标 | 首先值得评估的路线 | 核心问题 |
| --- | --- | --- |
| 尽量保留本地 SRAM 式的低延迟、高并行访问 | 堆叠 SRAM | 足够容量需要多少存储面积、端口和键合连接？ |
| 为长上下文、多会话提供更大容量 | 堆叠 DRAM | 持续读取能力是否跟得上目标生成速度？ |
| 同时兼顾容量与速度 | 本地 SRAM＋堆叠存储 | 数据如何分配，哪些访问真正留在本地？ |


这是一种设计评估顺序，不是“SRAM一定更快、DRAM一定更划算”的产品结论。最终要比较完整容量、可持续带宽、访问延迟和功耗。

4. 最大的问题是：KV 装得下，不代表读得够快

堆叠可以扩容，但不能自动保证保住 HC1 那种生成速度。

标准完整 attention 中，每一步的新 query 都会使用历史 K/V；Meta 的参考实现就是对已缓存的历史 K/V执行 attention。因此，历史 KV 不能仅仅因为“比较旧”，就默认成为很少访问的冷数据。
GitHub

举一个纯假设的访问预算：每生成一个 token，需要从存储层取回1 GiB KV，没有额外压缩或本地复用。

𝐵
𝑊
K
V
=
1
 GiB/token
×
生成速度
BW
KV
	​

=1 GiB/token×生成速度

| 目标生成速度 | 所需有效 KV 读取带宽 |
| --- | --- |
| 100 token/s | 约107 GB/s |
| 1,000 token/s | 约1.07 TB/s |
| 17,000 token/s | 约18.25 TB/s |


**这不是 HC1 的 SRAM 容量或实际 KV 流量，而是说明带宽如何随目标速度增长。**HC1公布的约17K token/s来自约1K输入、1K输出的测试条件，不能据此假设增加长上下文后仍保持相同速度。
Taalas

所以，同样是增加1 GiB存储：

**“能保存1 GiB”**可能已经做到；
**“每秒能把这1 GiB有效访问一万多次”**则是另一项要求。

它需要存储 bank、垂直连接、计算端口和调度共同满足，而不只是封装里多放一颗 RAM。

5. HC1 没这样做，是产品选择，不是物理上不可能

Taalas官方明确把“不依赖 HBM、先进封装和3D stacking”作为其首代设计的简化原则。因此，不能把“堆叠技术可行”说成“HC1已经预留了接口，可以直接加一层”。
Taalas

要采用这条路线，应当从芯片设计阶段共同确定存储接口、分区和供电散热；现有公开资料不足以证明已经制造的 HC1 可以直接改装。也不能把目前未知的 SRAM 面积直接从815 mm²中扣掉，当成新版本面积。

对我们的项目，我会把“固定权重与计算保持紧密结合，KV／LoRA用独立堆叠 SRAM扩展”列为一个重要候选，而不是默认模仿 HC1 的全部单片集成。

它真正可能带来的价值是：

不用为了增加可写状态，就把承载固定模型的计算裸片继续做大。

结论：RAM stacking不仅可能，SRAM stacking也已经量产。它可以突破单颗计算裸片的 SRAM 容量预算；但能否同时保留极高推理速度，取决于堆叠后的持续访问能力，而不是“堆上去”本身。

---

## Turn 37

### User *(Msg #74)*

有没有基于堆叠flash+本地计算的思路

### ChatGPT *(Msg #75)*

有，而且已经有非常接近你设想的研究：把高密度3D NAND Flash与计算逻辑键合，让权重在 Flash 附近直接参与矩阵计算，而不是先搬到外部 DRAM 再计算。最值得关注的是 Lincoln（HPCA 2025）和 NVLLM。
ieeexplore.ieee.org
+1

这条路线值得与我们的 mask-ROM 方案并列比较，因为它试图保留两项收益：

权重靠近计算，减少远距离搬运；权重仍可重新编程，不必为每次模型更新重新制作内容掩模。

但它不能简单理解为“把 Taalas 的 ROM 换成 Flash”：NAND 的读取组织、延迟和纠错方式不同，计算与存储必须重新协同设计。Lincoln 的工作就同时改变了阵列组织、接口和本地计算，而不是仅仅多做一次堆叠封装。
IEEE Xplore

一、最接近你的方案：Flash存权重，下面的逻辑就地算

可以把目标结构理解为：

Plain text
         高密度 3D NAND 阵列
              保存模型权重
                   ↕
             高密度键合连接
                   ↕
       读出／纠错／缓冲／本地矩阵计算
                   ↕
         对外主要传输入和计算结果

重点不是“Flash堆在计算芯片上面”，而是“权重被读出来以后，不必再离开这个局部模块才参与计算”。

这对应我们此前讨论的“ROM＋本地 MAC 模块”，只是把不可改写的权重来源换成了可重新编程的 NAND。NVLLM 就明确采用类似分工：FFN 权重与计算下沉到 Flash 一侧，attention 权重和 KV 则保留在 DRAM 一侧。
arXiv

制造上，这个方向并不是从零开始

长江存储 Xtacking 已经把 NAND 存储阵列与外围逻辑分别制造在两片晶圆上，再通过高密度连接结合。铠侠 CBA——CMOS directly Bonded to Array 也采用分别制造阵列与 CMOS、再直接铜键合的方式。
Ymtc
+1

这给“在靠近阵列的位置加入计算”提供了结构基础。

不过，必须分清：

已经存在“NAND阵列＋外围逻辑键合”，不等于已经存在可以直接采购的“NAND阵列＋任意AI计算逻辑”。

商品 NAND 的外围逻辑主要服务于存储操作。要增加本地矩阵计算，还需要重新设计数据通路、缓冲、纠错和调度；不能假定把普通 Flash 交给封装厂，就能直接接上我们的 MAC。

另外，3D NAND 内部堆叠的很多层存储单元，不等于每一层都有独立读口、可以同时把全部权重读出来。容量堆得很高，与并行读取能力，是两个不同指标。Lincoln 正是通过调整阵列大小和并行 plane 数量来改善后者。
IEEE Xplore

二、已经有哪些具体工作？
1. Lincoln：与你的“堆叠Flash＋本地计算”最直接对应

Lincoln: Real-Time 50–100B LLM Inference on Consumer Devices with LPDDR-Interfaced, Compute-Enabled Flash Memory，发表于 HPCA 2025。

它的设计不是单纯让 SSD 读得更快，而是分两种执行阶段：

**Prefill阶段：**采用更高带宽的 LPDDR 接口，把数据供给 NPU。

**Decode阶段：**利用混合键合，把计算放到 Flash 附近，利用内部带宽，并结合推测解码。

同时，它还调整 Flash 阵列组织，以降低读延迟、增加并行 plane。这是论文提出并评估的架构，不能据此称为已经量产的产品。
IEEE Xplore

它对我们最重要的启示是：

Flash的局部计算、内部读取能力和外部接口，要一起设计。只换封装，不改内部结构，收益可能有限。

2. NVLLM：把FFN留在Flash，把动态attention留给RAM

2026年的 NVLLM 更明确地按模型组件划分：


| 部分 | 论文中的主要放置方式 |
| --- | --- |
| FFN权重及相应点积计算 | NAND侧 |
| Q/K/V/O权重与KV cache | DRAM侧为主 |
| 本地执行支持 | 键合逻辑中的计算流水线、纠错与缓冲 |
| 调度 | 根据KV增长调整部分计算分工 |


这与我们最近讨论的难点高度一致：不要因为权重适合Flash，就把KV也不加区分地塞进去。
arXiv

但其证据等级必须讲清楚：论文使用 NAND／DRAM 模型和 cycle-accurate C++模拟器进行系统评估，不是一颗已经测得完整性能的量产Flash推理芯片。
arXiv

3. HBF：产业界在做“高带宽Flash”，但它不等于Flash内部计算

HBF，High Bandwidth Flash，是另一条相关路线：将 NAND 做成靠近处理器的高容量、高带宽存储层。

Sandisk与SK hynix在 2026年8月公布的首份规范，覆盖8层／16层NAND裸片堆叠，容量规格最高512GB，带宽等级约0.4–3.0TB/s，并采用UCIe互联。这些是规范覆盖的设计等级，不是某款现货产品的实测保证。
SK hynix Newsroom

区别在于：

HBF主要解决“Flash怎样高速供数据”；Lincoln／NVLLM进一步研究“能不能就在Flash旁边算，少把数据送出去”。

HBF公开封装示意仍将存储堆栈与GPU／CPU／其他处理器作为不同部分。因此，不能看到“HBF下面有logic die”，就认定那颗logic die已经提供我们需要的矩阵计算。
SanDisk Documents

另外，还有更激进的直接利用Flash阵列进行模拟／混合信号计算的路线，例如 MICRO 2022 的3D-FPIM。它与“读出后在邻近数字逻辑计算”不是同一方案；作者公开了电路级仿真、编译和重训练工具。
GitHub
+1

三、为什么它对我们的方案特别有吸引力？
第一，权重容量不必全部挤在逻辑工艺里

长江存储公开的X3-9070就具有单裸片1 Tb容量。这说明NAND本来就是面向非常大的存储容量设计的。
Ymtc

用我们自己的算术举例：

27
𝐵
×
4
 bit
=
108
 Gbit
=
13.5
 GB
27B×4 bit=108 Gbit=13.5 GB

这只是权重数据，未计scale、纠错和布局开销。

从纯容量看，NAND容纳这种模型并不离谱。难点转移到了：能否足够快地把这些权重提供给本地计算。

因此，不能直接把NAND容量优势换算成推理优势，但它确实提供了一个不同于“在大面积逻辑硅中编码全部权重”的起点。

第二，年度模型更新可以从“新mask”变成“重新编程”

在我们的产品设想里，可以保持计算结构、分片方式和数值格式兼容，只重新写入权重。

这意味着一种新的折中：

硬件仍然高度专用，但checkpoint不必制造时永久固定。

它保留了你所强调的“固定模型架构＋持续蒸馏更强teacher”的产品逻辑，却不要求每个权重版本都进入新的掩模流程。

代价是必须承担Flash的编程、验证、纠错和可靠性管理。即使权重很少更新，持续推理造成的读取扰动也不能忽略；相关Flash推理研究会考虑数据迁移或刷新回收，而不是把只读工作负载视为完全没有可靠性成本。
arXiv

第三，可以沿用我们刚才的低位宽查表思想

作为我们的候选设计，底部逻辑不一定必须放通用乘法器，也可以比较：

低位宽查表／乘积选择、数字MAC、bit-serial点积等不同实现。

但这里有一个区别：Taalas式掩模连接可以直接决定“某位置选哪一路”；NAND保存的是可编程权重数据。数字近Flash计算通常仍需要经过：

NAND读取
→
必要的纠错与缓冲
→
权重控制查表或乘加
NAND读取→必要的纠错与缓冲→权重控制查表或乘加

所以，**查表可以改变计算成本，却不能自动消除NAND读出成本。**这也是为什么应该把它作为新的候选架构，而不是称为“Taalas加一层Flash”。

四、真正的瓶颈：不是“装不装得下”，而是“内部读得够不够快”

对于数字近Flash计算，可以先用一个简化关系判断：

𝐵
𝑊
内部有效读取
≈
可并行读取的plane数
×
每次有效读出字节
一次读取服务时间
BW
内部有效读取
	​

≈
一次读取服务时间
可并行读取的plane数×每次有效读出字节
	​


它不是商品规格公式，但能指出要改什么：**提高内部并行度、减少单次读延迟、改善数据布局，并让本地计算及时消费读出的数据。**Lincoln和NVLLM都在这些层面做设计，而不只是增加外部连线。
IEEE Xplore
+1

仍用一个简单的假设：

8B权重、4-bit，每个生成token读取全部权重一次，没有跨token复用。

那么：

𝐶
𝑊
=
4
 GB
C
W
	​

=4 GB

目标100 token/s，需要：

4
 GB/token
×
100
 token/s
=
400
 GB/s
4 GB/token×100 token/s=400 GB/s

把MAC放到Flash旁边，可以避免这400GB/s都经过外部接口；但Flash内部仍然要把相应数据提供给计算单元。

同样，换成2B共享骨干、4-bit、跑4轮：

1
 GB
×
4
=
4
 GB/token
1 GB×4=4 GB/token

在这个访问假设下，容量降了，内部读取量没降。

所以我们的looped architecture在Flash上仍然要比较：容量节省是否值得更多重复读取；哪些权重可以驻留缓冲；是否能通过调度获得更多复用。不能直接把ROM上的结论照搬过来。

五、KV和LoRA怎么放？我不会第一版就追求“全部Flash化”

基于这些证据，我更倾向于把第一版候选定义成：


| 信息或计算 | 建议首先评估的位置 |
| --- | --- |
| 大容量骨干权重 | 3D NAND |
| 消耗这些权重的矩阵计算 | 键合逻辑中的本地点积／查表引擎 |
| 当前页、激活、累加结果 | 本地SRAM／页缓冲 |
| 活动LoRA | SRAM／DRAM |
| 活跃会话KV | SRAM／DRAM，按容量和带宽分层 |
| 非活动adapter、知识库、模型版本 | Flash或其他持久存储 |


这是我们的设计起点，不是所有工作都必须如此。

已经有 KVNAND 专门研究把权重和KV都放到具备计算能力的Flash中。但它必须增加页级KV布局、缓冲、并行执行和可靠性管理；论文明确指出，直接用普通NAND替掉DRAM，会遭遇访问延迟与碎片化读写问题。因此，“KV进Flash”是一项需要验证的独立设计，而不是顺手就能得到的收益。
arXiv
+1

这也回应了我们此前对HC1的讨论：Flash可以缓解固定权重容量的问题，但不会自动解决KV的低延迟、高频访问问题。

我的判断

“堆叠3D NAND＋本地数字计算＋RAM保存动态状态”，是我们这套方案必须认真比较的路线，不应继续只把mask ROM作为默认答案。

它与ROM方案交换的是不同的东西：

**Mask ROM／固定连接：**更彻底地专用化，但骨干更新受制造版本约束。
**Flash＋本地计算：**保留权重可更新性和高容量，但要承担NAND读出、纠错、缓冲与管理成本。

最终最有价值的比较不是“ROM和Flash谁先进”，而是：

同一个模型、同一精度、同一KV和LoRA预算、同一任务质量下，哪一种方案能以更低的总成本提供所需速度。

最贴近你当前思路的直接参考是Lincoln；最贴近“权重Flash化、动态状态仍用RAM”这一分工的是NVLLM。两者已经把这个方向从概念推进到了具体架构与评估，但还不能把论文结果当成可直接采购的量产方案。
IEEE Xplore
+1

---

## Turn 38

### User *(Msg #76)*

你的报告观点不突出，碎片化的，重新review一下所有的观点，突出重点

### ChatGPT *(Msg #77)*

问题不是报告缺少内容，而是没有明确区分：我们究竟要主张什么，哪些技术只是实现这个主张的手段。我此前把每次讨论的新问题都扩成一个章节，后来又为了提高严谨性，把主线缩成了资源计数和条件筛选。结果是：前几版像资料汇编，v5更严谨了，却把你最初提出的模型—硬件共同设计、持续蒸馏与产品生命周期更新放到了后面，成为尚待开展的扩展。
ROM_First_LPU_Analytical_Paper_
v5.html

重新审视全部讨论后，我认为报告应该明确坚持下面这个立场：

我们要研究的不是“怎样做一颗更大的ROM”，而是“能否把一个持续演进的模型家族，做成低成本、低能耗的专用推理平台”。

ROM是实现极致专用化的一种选择，不是必须维护的结论。真正应坚持的是：模型架构参与硬件优化，长期复用的权重靠近计算，不同更新速度的信息由不同存储层承担。

下面按照这个中心，重新评价各项观点。

一、最重要的观点：固定硬件预算，不等于固定模型能力

这是整个产品逻辑的起点，应当成为引言的中心，而不是放在制造流程附录里。

你提出“同一个参数规模，每年的模型仍会进步；也可以不断蒸馏更强的frontier model”，真正的含义不是“下一代模型名字也有27B，所以可以直接替换”，而是：

我们主动定义一个可长期承载的学生模型架构，再持续把更强模型的能力迁移进来。

这改变了项目的定义：

不是选择一个现成模型，然后为它做一次性芯片；而是共同设计一套学生模型架构和计算平台，让它承载多个训练版本。

年度改进的对象可以是权重、量化方法、训练数据、任务策略和检索能力；计算平台则在兼容范围内复用。具体使用ROM时，新骨干通过新的内容掩模进入后续生产批次；使用Flash时，可能通过重新编程进入同一硬件。两者的现场升级能力不同，但都可以服务于“固定架构、持续改进模型”的产品设想。

Taalas的公开专利本身也描述了通过改变连接网络，使相同底层设计对应不同模型的思路。这支持制造期内容更新的可行方向，但不证明任意未来模型都兼容。
Google Patents

这里必须突出一个判断

“模型更新太快，所以专用芯片必然很快过时”不是充分的反对理由。

但反过来，“每年有更强teacher，所以这个平台必然每年变强”也不是保证。

项目真正需要检验的是：

在一个稳定的计算与存储预算内，持续训练和蒸馏能够保留多少能力进步？这种进步是否足以支撑平台的产品生命周期？

这是一个值得研究的核心问题。相比之下，“每年换几张mask”“ROM模块能否现场插拔”，都是它下面的实现问题。

二、真正的技术重点：不要先固定模型，再讨论怎么存权重
1. 模型架构必须是设计变量，而不是硬件的外部输入

你最初提出的 hardware–kernel–model architecture co-optimization，是整个方案最应该保留的技术主张。

如果先拿一个已经训练好的模型，保持所有层、独立权重、注意力结构都不变，只把DRAM换成ROM，那么研究空间被大幅限制了。我们只能讨论“怎样更便宜地装下它”。

而你提出的是：

当固定权重具有真实的硅面积和更新成本时，模型本身是否应该减少独立权重，把更多能力建立在参数复用、动态特化和外部知识之上？

于是，looped transformer、depth LoRA和RAG不再是三个外挂功能，而是一个分工：

共享骨干承担可重复使用的计算；低秩分支承担深度和任务差异；外部数据库承担一部分可明确更新的事实。

RRT已经研究了共享层组与逐深度LoRA；Ouro则研究了循环骨干的预训练与参数效率。这些工作支持该结构值得研究，但并没有证明任意小骨干增加循环，就能获得任意大模型的能力。
arXiv
+1

2. 重点不是“循环越多越好”，而是改变最优模型结构

报告之前反复强调“循环不免费”，这个提醒正确，但不应让它取代主张。

真正的主张是：当永久权重的物理成本改变以后，模型的最优共享程度也可能改变。

例如，在某种硬件上，增加独立层比增加循环更划算；在另一种固定权重实现上，重复使用现有权重可能更划算。我们要寻找的是这个结构性差异，而不是事先选定“2B×8”或“7B×4”。

因此，主结果不应该是：

我们枚举了多少配置，有多少个没有被排除。

而应该是：

在同等任务质量下，哪一种模型结构更适合哪一种权重实现？为什么？

v5的资源计数可以继续使用，但应成为回答这个问题的工具，不能反过来把质量和训练永远放在研究范围之外。

3. RAG的价值，是改变训练目标，不只是弥补知识过时

这一点也是你最初的思路中容易被报告弱化的部分。

普通“训练完成后再接一个数据库”，主要增加获取知识的渠道；你的提议更进一步：在蒸馏骨干时，就共同训练查询、证据使用和知识组合，减少把可检索事实压进固定参数的必要性。

LMLM在预训练中区分外部事实返回值与模型预测目标，提供了这一方向的直接研究依据。但它仍然承认参数知识与语言能力存在耦合，不能据此宣称“ROM只存推理，数据库保存全部知识”。
arXiv

因此，这部分应当形成一个明确论点：

知识外置不仅是一种更新机制，也可能是一种减少固定权重需求的训练策略。

是否真的减少、减少多少，要通过同质量对照回答。这比单纯写“数据库可以OTA，所以解决knowledge cutoff”更有力度。

三、最近讨论带来的关键修正：必须把“计算局部性”与“权重不可变性”分开

这是整个报告目前最需要吸收的新认识。

此前很多收益被混在一起归功于ROM，实际上至少有两件不同的事：

第一，权重靠近计算，减少跨接口搬运。

第二，权重不可变，因此允许简化存储、选择、控制或运算结构。

一个使用Flash的局部计算模块，可能得到第一类收益，但没有完全放弃权重更新能力。一个掩模固定连接的阵列，可能进一步得到第二类收益。

所以，报告不能再把“近存储计算的全部好处”都记在“采用ROM”的账上。

1. “ROM存数据”和“ROM编码运算”不是同一条路线

我们后来查到的Taalas专利，描述了共享生成有限种乘积、再通过与参数对应的连接分发结果的结构。这里读出的不一定是权重数值，也可能直接是相应乘积。专利说明了一种实现，不等于确认HC1完整电路。
Google Patents

这一点意味着，v5使用的：

每token读出多少GB权重 → 需要多少权重接口带宽

只适用于它定义的权重流式架构，不能当作所有ROM计算结构的普遍下界。

这不是说计算和数据移动消失了。它们可能变成了输入广播、乘积选择、串行读出和累加。正确的分析应该先确定哪个数据跨越哪个边界，再计数。

你提出的4-bit输入查表，正是这个区别的直观例子：小表可以保存有限乘法的结果，但整个模型的权重选择信息、结果分发和累加仍然需要实现。它应成为计算结构的候选，而不是“ROM容量计算”后面的附加故事。

2. Flash不是临时插进来的新话题，而是检验ROM必要性的关键对照

Lincoln研究了具备计算能力的Flash；NVLLM则把FFN计算下沉到NAND侧，同时将attention与动态状态放在另一侧。它们提供了“权重本地化但仍可重新编程”的具体研究路线，而不是已经可直接采购的完整产品。
IEEE Xplore
+1

因此，Flash的意义不只是“又找到一种存储器”，而是迫使我们问：

如果Flash＋本地计算已经保留了大部分局部性收益，那么进一步牺牲权重可编程性，究竟多换来了多少优势？

这是ROM方案必须回答的核心问题。

我会把主要对照固定为：


| 对照路线 | 用来回答什么 |
| --- | --- |
| 可写权重＋优化后的计算平台 | 给出有同等量化、调度和模型优化机会的基线 |
| ROM存储＋本地数字计算 | 隔离固定存储与近距离供给的收益 |
| 固定连接／乘积选择型计算 | 检验不可变性是否进一步简化运算与数据通路 |
| Flash＋本地计算 | 检验保留权重更新能力的代价，以及ROM是否仍值得 |


我的立场是：保留ROM作为极致专用化候选，但不预设它一定胜过Flash。

如果最后Flash在目标任务上更划算，这不是整个研究思路失败；它说明“模型与局部权重计算协同设计”成立，而“必须采用mask ROM”没有成立。两者不能绑在一起。

四、动态状态不是补充章节，而是决定系统能否成立的另一半

我们从HC1讨论到SRAM、KV和堆叠RAM，形成了另一个必须提升到正文主线的观点：

固定权重路径变快后，系统优势能否保留下来，取决于动态状态路径是否跟得上。

这比“LoRA需要多少RAM”更根本。

在通常的逐有效深度attention语义下，共享投影权重不意味着不同深度生成相同的K/V。RRT自身也把退出后的KV补算、缓存共享和多LoRA服务列为部署问题。
arXiv

因此，不能先决定“骨干循环八次”，最后再问KV能否放下；也不能先决定“全部SRAM”，再通过减少上下文来迁就硬件。

注意力结构、循环深度、状态容量和RAM实现必须一起选。

由此得到一个更明确的架构原则：

长期复用的权重，可以与计算紧密结合；高频变化的KV和状态，应拥有与目标上下文、并发和速度相匹配的可写路径。

“独立可写路径”不必然意味着独立裸片，也不必然意味着堆叠。它是一项功能和带宽预算。采用片上SRAM、堆叠SRAM、堆叠DRAM还是外部内存，应由完整访问需求决定。

对于agent工作负载，还应把目标从峰值token/s改成：

满足质量和延迟要求的成功任务，其总成本是多少？
满足质量和延迟要求的成功任务，其总成本是多少？
	​


这是我建议采用的评价目标。极快的短文本输出，不一定等于工具调用、长上下文、检索和错误恢复组成的任务更快。反过来，也不能因为外部工具耗时，就忽视本地推理成本。需要计量的是整个任务关键路径。

五、其余讨论应该保留，但要明确“谁是主线，谁是实现条件”

下面是对全部主要观点的重新归位。


| 讨论中的观点 | 重新review后的判断 | 在报告中的位置 |
| --- | --- | --- |
| 固定架构，持续蒸馏，按版本更新权重 | 保留为产品核心；需要稳定兼容边界，不只是固定参数量 | 主线起点 |
| Looped backbone＋逐深度LoRA＋共同训练的知识系统 | 保留为主要模型假设；目标是改变同质量下的物理资源需求 | 主要研究方法 |
| 固定权重查表／连接选择 | 提升重要性；它改变运算和通信的计量对象 | 主要架构候选 |
| KV、LoRA与动态状态 | 提升为系统成立条件，不能放在权重讨论之后补算 | 核心约束 |
| 独立ROM tiles分别bonding | 保留为局部化和制造颗粒度方案；不要求所有设计都采用它 | 物理实现候选 |
| 先进工艺与成熟工艺 | 不预设成熟节点更便宜；比较完整功能、服务率和良品成本 | 工艺选择 |
| 容量换冗余、KGD、repair-LoRA | 保留；冗余必须能恢复正确内容，修复LoRA不是通用纠错替代品 | 可靠性设计 |
| 可插拔 | 只有要求在役硬件更换时才成为重点；不能与年度生产换mask混同 | 产品维护选择 |
| 国内ROM厂商、长电等供应链 | 必须给出角色和待确认规格，但厂商名单不构成架构论据 | 实施附录 |
| FPGA与测试芯片 | 用于验证前述明确假设，不以“跑起来一个模型”代替收益归因 | 验证方法 |


这不是删掉讨论，而是避免让每个追问都获得同等篇幅和地位。

尤其是三个应当停止反复展开的旁支：

**Taalas用了多大die，不应继续承担ROM密度论证。**它的整体专用化方向是参照，但其官方文章强调的是存储与计算融合，不能把它简化成“一块普通ROM替代显存”。
Taalas

**具体采用多少纳米，不应先于计算结构决定。**存储型宏、固定选择网络、近Flash逻辑需要优化的对象不同。

**某家厂商能否承接，不应先于完整接口与性能需求决定。**供应链调研的作用，是给成本模型填入可实现参数，而不是为尚未定义的系统背书。

六、重组后的论文，应当沿着一条因果链写

我会把正文收束成以下逻辑，而不是继续新增专题：

应用愿意放弃一部分通用性
→ 明确哪些内容仍必须更新，以及何时更新
→ 定义可持续蒸馏的学生模型与硬件兼容边界
→ 用共享、低秩特化和知识外置降低独立固定信息需求
→ 将权重相关计算局部化，并比较ROM、固定连接和Flash的实际代价
→ 用KV、LoRA、状态和完整任务验证专用化收益是否保留
→ 最后决定工艺、tile、堆叠、冗余和版本发布方式。

其中需要集中检验的，不是十几个平行命题，而是三个：

**模型问题：**在相同任务质量下，联合设计是否减少了完整系统资源，而不只是减少独立参数？

**硬件问题：**相同模型在不同权重实现上，局部性与不可变性分别带来多少净收益？

**产品问题：**经过模型更新、制造、动态存储和运维成本之后，这种专用平台是否仍比可编程基线更划算？

v5的计数器、带宽边界和通信分析都可以继续服务于这些问题。它们是有用的工具，但不能成为整篇文章的中心思想。

报告应当用这样的核心段落开篇

本文主张，专用推理硬件不应以永久冻结某个公开模型为目标，而应围绕可持续训练与蒸馏的模型家族建立稳定平台。其关键是联合优化独立权重、重复计算、可写适配、动态状态与外部知识的分工，使长期复用的信息尽可能靠近其计算，而让需要频繁变化的信息保持可更新。Mask ROM、固定连接计算和近Flash计算是实现这一原则的不同选择；独立tiles、RAM堆叠与可更换模块则是服务于容量、带宽和产品生命周期的物理手段。本文要检验的，是这种分层专用化在同等任务质量下能否降低完整系统成本，以及其优势在哪些条件下成立。

最终应该突出的是：做一个可以持续进化的专用模型平台，而不是做一颗永远不能变的模型芯片；让ROM、Flash、循环模型和封装技术服从这个目标，而不是让文章围着这些技术名词转。

---

## Turn 39

### User *(Msg #78)*

按照这个思路重新生成报告，这个报告作为一个创业公司的BP输入，反映其对端侧推理市场的独特思考和最有颠覆性的技术路线，受众是投资人和用户，还有foundry和封装厂这样的供应链伙伴

### ChatGPT *(Msg #79)*

已生成新版 《可持续进化的端侧智能平台：市场判断、核心技术路线与产业协作论纲》，共 28页。

报告突出一个公司级主张

不是把某个模型永久固化成芯片，而是建立一个模型与硬件共同设计、能力可以持续升级的端侧推理平台。卖给客户的不是ROM，而是可拥有、可升级、可验收的本地任务处理能力。

围绕这个主张，报告明确了三个选择。

**市场上，从企业本地 Agent 的高频、可验收任务切入，而不是笼统地争夺全部端侧AI市场。**文档与演示文稿、表格分析、企业知识与业务流程被转化为客户验收场景；评价单位是合格任务的成本、完成时间和数据控制，而非单独的token/s。

**技术上，把“模型架构与权重相关计算共同设计”放在中心。**共享骨干、逐深度LoRA、检索参与训练，决定需要永久保存什么；固定连接／乘积选择，则探索让权重直接参与定义计算结构。Flash＋本地计算作为保留权重可更新性的关键对照，KV与动态状态单独预算，不把省下权重RAM等同于解决整个存储问题。

**实施上，先取得客户、模型和工艺三方面证据，再冻结一条首发硅路线。**前期共用任务评测、训练、编译和数据流工具；用小规模宏与封装验证比较方案，而不是同时投入两套完整芯片开发。

三类读者，各自有明确内容

| 受众 | 报告重点 |
| --- | --- |
| 投资人 | 市场选择、差异化、单位经济性、商业模式、可积累壁垒，以及分阶段投入和退出条件 |
| 客户与OEM | 完整产品形态、任务验收、上下文与并发条件、知识和模型更新承诺、数据边界与运维责任 |
| Foundry、存储与封装伙伴 | 联合开发工作包、双方输入输出、宏规格、键合与测试条件、版本掩模、可靠性，以及进入下一阶段的依据 |


原v5的资源计算被放回其应有的位置：**作为识别瓶颈的内部证据，而不是公司的核心故事或产品性能承诺。**报告也区分了公开研究、自有解析计算和拟议目标，没有补写不存在的客户订单、融资额、实硅指标或供应商承诺。

附录保留了国内供应链评估方向，并给出 12页正式BP的内容映射，便于后续填入真实团队、客户、报价和融资数据。PDF已完成逐页渲染检查；HTML支持章节导航、引用跳转和移动端阅读。

Evolvable_Edge_AI_BP_v6_CN.pdf
Evolvable_Edge_AI_BP_v6_CN.html

---

## Turn 40

### User *(Msg #80)*

市场选择主要是具身智能，物理AI领域，不要推广到企业一半服务。nvidia agent based ENPRIE的飞速竞争，Jim Fan 被codex astra在机器人任务上表现的深受震撼，深度搜索LLM模型比如codex astra 在具身智能任务上的飞速进展，MIT韩松等团队在qwen 3.8 27B模型上的进展，LLM coding agent+世界模型，还有，基于qwen 3.8 27B这种多模态模型在传统CNN AI业务市场的取代（yolo等），比如：监控，巡检，质检等。

### ChatGPT *(Msg #81)*

市场主线应当是具身智能与物理AI：把不断进步的多模态推理能力，变成机器人和工业现场能够可靠、及时、低成本使用的能力。此前把首发市场转向文档、表格和一般企业Agent，是我把方向带偏了。

我已完成这一轮深度检索，并据此重写了报告，而不是只更换几个应用场景名称：

新版共 28页，包含研究证据、市场进入路径、核心技术选择、产品验收，以及给晶圆厂、存储与封装伙伴的联合开发工作包。资料查验截至 2026年11月17日。

下面是这次调研中，真正改变公司叙事的几个结论。

一、你指向的是一个能力生产方式的变化，不只是机器人用了更大的模型

你写的“ENPRIE”，结合机器人、coding agent和Jim Fan的语境，最匹配的是 ASPIRE。NVIDIA官方项目描述的过程是：模型编写机器人控制程序，检查执行痕迹，定位失败，修改程序，再把验证过的修正保存成可复用技能。它不是仅仅用LLM把一句话翻译成一个动作，而是让机器人经验能够通过代码和技能持续积累。
NVIDIA

这与你前面提出的“稳定骨干＋可写扩展”有直接关系：

机器人能力增长，不必全部依赖把新知识写进模型权重；一部分能力可以体现为经过验证的技能、程序、环境描述和失败恢复经验。

这是我们的架构推论，不意味着一个小模型已经能够替代ASPIRE使用的前沿模型。ASPIRE官方仍明确指出，它受预定义机器人API约束，搜索过程计算昂贵，真实部署还需要成功检测、安全复位、监控和标定。
NVIDIA

Jim Fan那条社媒评价的直接页面本轮访问受限，我没有把转载中的“震撼”当成证据。对BP更有价值的是官方方法、任务协议和可复用代码，而不是研究者的一句感叹。

二、MIT韩松团队的PEAR，是“开放模型进入具身智能”的关键证据

这项工作确实与你说的模型对应：**PEAR基于Qwen3.8-27B，论文于2026年11月13日提交，韩松是作者之一。**它在仿真中通过任务成败进行强化学习，不使用动作示范；模型观察图像与机器人状态，推理并输出末端动作。
arXiv

作者报告了三项值得进入BP的结果，但必须保留各自的范围：


| 实验 | 作者报告的结果 | 对公司的含义 |
| --- | --- | --- |
| LIBERO：基座模型到后训练模型 | 1.6% → 74.4% | 通用开放模型的robot-use能力可以通过仿真后训练显著增强 |
| 熟悉场景中执行新的任务指令 | 57.4%；该协议下π0.5为 0.75% | 语言与推理能力可能改善任务变化时的适应性 |
| 真实双臂机器人，两类任务共30次试验 | 0/30 → 18/30 | 提供小规模sim-to-real证据，但远不是工业可靠性认证 |


前两项来自论文，实机试验数量和任务划分见作者项目页。
arXiv
+1

**不过，不能据此写成“LLM已经全面淘汰VLA”。**在同一研究的LIBERO训练内评测中，π0.5达到96.9%，高于PEAR的74.4%。更合理的判断是：熟练任务执行、任务泛化和新任务适配成本之间，出现了值得重新选择的平衡点。
MIT Han Lab

对创业公司的意义是：

我们不必从零训练一个封闭机器人基础模型，也不必只能转售前沿API；可以在开放多模态模型上构建自己的物理任务后训练、技能积累和端侧执行体系。

这应成为公司的核心路线，而不是一般企业Agent的附属能力。

三、最重要的投资机会：能力开始出现，但推理成本和响应时间尚不适合大规模现场部署

NVIDIA的 Astranomy 研究把Astra作为机器人直接策略、Codex中的agent策略，以及监督动作模型的编排策略进行比较。在RoboLab-120上，Codex agent策略达到 74.8%，直接策略为 66.3%；但agent策略平均每次推理调用约 13.37秒，作者估算每个成功episode的API成本约 36.40美元。费用只统计成功episode，也不包括机器人、人工和失败代价，不能直接当商业单位成本。
NVIDIA

这不是说这些模型没有价值，恰恰相反：

它们证明了能力上限正在提高，同时暴露出“模型会做”和“设备能以可接受节拍做”之间的缺口。

PEAR把这个缺口展示得更具体：xhigh推理平均约3.23k token／轮，低推理强度约0.86k；缩短推理的同时，LIBERO成功率从74.4%降到21.9%。作者的NVFP4＋DFlash2速度实验，在单GB300上达到747 token/s，但一轮较长推理仍约4.3秒。作者明确说明低位宽会降低准确率并拉长思考链，因此质量评测使用BF16；不能把最高速度与BF16成功率拼成同一个产品指标。
MIT Han Lab

这直接改变我们的技术目标：

不是单纯追求更多token/s，而是降低“一次安全成功的物理决策”所需的推理量、访问量、等待时间和能量。

因此，之前讨论的技术应重新服务于这个目标：

技能复用减少每次从头规划。
蒸馏和后训练学习何时深思、何时调用已验证技能。
低位宽、循环结构和局部计算，必须以机器人任务质量验收。
KV、视觉输入、动作生成与控制延迟，必须进入同一个系统预算。

这里的颠覆性不是“把聊天模型跑得很快”，而是让原本只能昂贵、缓慢执行的物理推理，进入可部署设备的成本区间。

四、Coding agent＋世界模型，应成为“能力获取与验证系统”，不只是一个演示组合

这条路线应该分清三个角色：

Coding agent负责提出程序、技能和修正；世界模型负责预测或生成动作相关的变化；物理仿真和真实测试负责检查可执行性与结果。

NVIDIA的Cosmos交互仿真已经区分动作条件动态生成、视觉迁移和多视角生成。其中一个双臂模型公布了48.1 FPS、166ms延迟，但条件是指定模型运行在单GB300上，不能写成机器人端侧已有的性能。
NVIDIA

另一方面，GR00T 2把未来视频和动作联合预测，并研究由推理模型通过WAM API调度动作模型。作者报告三个玩具装配任务各自100次连续试验中至少完成97次，展示了分层推理与动作模型配合的潜力；截至本轮查验，代码仍标注为12月开放。
NVIDIA

我建议公司的训练闭环是：

现场失败 → 可复现仿真场景 → 候选技能或策略 → 仿真回归 → 受控实机验证 → 技能／模型版本发布。

大型世界模型首先用于离线训练、环境扩展和验证，不必强行装进每台边缘设备。端侧保留适合其任务的推理骨干、技能、动作策略与必要的预测能力。

这里真正有商业价值的指标是：增加一个新物理任务，要多少采集、标注、编程、训练和现场调试工时。

五、多模态模型对监控、巡检、质检的替代，应该作为核心市场，而不是泛化到办公服务

你的判断有一个很强的商业内核：

传统视觉AI按任务定制模型和规则；多模态推理有机会把现场需求变成可描述、可验证、可持续更新的能力。

但报告需要把“替代什么”讲准确。

Ultralytics官方智能标注文档已经纳入 Qwen3.8-27B，允许根据类别提示产生可编辑检测框。这是VLM进入传统视觉生产流程的直接证据。不过，同一文档也提示工业、零售和交通等域仍可能漏检；这不构成“27B在同一硬件上全面超过YOLO”的证明。
GitHub

我把替代机会分成三个层次：


| 层次 | 我们应争取的价值 | 对传统模型的态度 |
| --- | --- | --- |
| 直接替代部分任务 | 低频、语义复杂、类别经常变化的判断，减少专门训练 | 某些场景直接用VLM |
| 接管理解与决策层 | 解释事件、理解工序、验证告警、处理例外 | 检测、跟踪、计量仍可作为快路径 |
| 重构开发和交付流程 | 自动辅助标注、生成规则、选择困难样本、蒸馏小模型 | VLM也可以成为专用模型的生产工具 |


**保留YOLO不意味着没有颠覆。**可能被替代的是“一种需求就重新标注、训练一套模型、维护一套规则”的商业交付方式，而不一定是每一个卷积算子。

具体到你关心的场景，我建议产品主张这样写：


| 场景 | 拟议产品重点 | 应验收的结果 |
| --- | --- | --- |
| 工业监控 | 理解设备、对象和工序关系，验证告警是否真实 | 每摄像头小时误报、关键事件漏报、证据完整性 |
| 巡检 | 结合历史和工况判断；不确定时主动换角度、复查 | 异常召回、人工接管次数、路线完成时间 |
| 质检 | 参考样本＋工艺描述＋局部证据，支持新品和异常解释 | 严重缺陷漏检、误剔率、定位精度、新品导入工时 |


这是建议的产品设计，不是已验证的能力承诺。尤其微小缺陷检测，不能用“看懂图像、能解释原因”替代高召回和计量精度。

六、对创业公司BP，主张现在应当更鲜明
公司不是一般企业Agent服务商，也不只是ROM芯片公司

我建议采用这个定位：

面向机器人与工业现场的端侧物理推理平台：将前沿模型、仿真学习和技能积累，转化为可更新、可验证、可负担的设备能力。

机器人操作、移动巡检与固定视觉工位，可以共享模型、技能管理、状态系统和硬件执行能力；不同的是传感器、动作权限、实时性和验收条件。

首发应选择一个有界、可获得真值的场景，例如工业巡检或工作站操作复核，再验证向固定视觉和其他机器人任务的迁移。不是同时做全能机器人、通用安防和全部工业质检。

最有颠覆性的路线，应同时减少“能力获取成本”和“能力执行成本”

**能力获取侧：**开放多模态骨干＋仿真RL＋coding agent技能积累＋世界模型辅助验证。

**能力执行侧：**模型—内核—计算结构共同设计，减少重复推理、权重远距离搬运和动态状态开销；ROM／固定连接与Flash局部计算作为不同后端候选。

**现场更新侧：**技能、规则、参考数据和LoRA可更新；骨干按兼容契约更新；高风险动作受独立执行层约束。

因此，27B应作为能力基线、教师或高配设备候选，而不是先规定每个摄像头都装一个27B。

差异化不能再是“我们能在端侧运行Qwen”

NVIDIA已在2026年9月公开Qwen3.8-27B等模型的Jetson部署与优化方案，并强调量化和推测解码需要按实际工作负载验证。“能运行27B”已经不是足够的公司壁垒。
NVIDIA Developer

我们的差异化必须落在同任务、同质量条件下的：

响应时间、功耗、人工干预率、新任务导入成本，以及从模型到设备的版本交付效率。

这也是新版给foundry和封装厂的要求发生变化的原因：他们需要看到的不是“多大的ROM”，而是多相机视觉输入、低batch推理、KV／循环状态、动作接口、持续运行功耗与具体宏服务率组成的真实负载。

新版报告的中心结论是：前沿模型与仿真正在降低物理能力的获得门槛，但把这些能力放进真实设备，仍受响应时间、功耗、状态存储和可靠性约束。创业公司的机会，是在这两者之间建立可持续交付的平台。

这条主线把具身智能、世界模型、工业视觉与我们此前的模型—硬件协同设计连接起来了；不是扩大到所有企业服务，而是让同一个物理智能底座，既能帮助设备理解现场，也能帮助机器人可靠行动。

Physical_AI_Edge_Platform_BP_v7_CN.pdf
Physical_AI_Edge_Platform_BP_v7_CN.html

---

## Turn 41

### User *(Msg #82)*

你的材料需要去AI味，1、充满了咨询报告的免责语调，2、缺乏打动投资人的商业图景 3、去掉不确定的语调，没有投资人回去投资一个founder都不确定可行性的项目

### ChatGPT *(Msg #83)*

已重写为 《把会思考的AI，装进会工作的机器》。

正文从公司的选择出发：

我们要成为机器人和工业设备的标准智能模块供应商。客户接入的不只是一个模型，而是一套能够理解现场、执行技能、持续升级的设备能力。

我们的第一个产品围绕一项具体工作设计：一台巡检机器人进入设备间，发现表计读数异常。它先检查设备身份和工况，再换一个角度观察，排除反光与遮挡，比较历史记录，最后把异常位置、图像和判断依据交给值班人员。客户购买的，是这一项工作被可靠完成，而不是一段关于照片的回答。

接下来，客户换了一种仪表、增加了一条巡检规则，或者把同样的任务放到另一款机器人上。我们要改变的正是这里：新能力通过模型、技能和配置版本交付，不再让每一次变化都变成一个从头开始的算法项目。

商业图景明确为一家公司，而不是一组研究方向

**先拿下工业巡检机器人OEM。**将取景、读数、判断、复查和证据生成做成标准产品，再把同一套能力扩展到固定视觉工位和机械臂工作站。不做泛企业服务，也不从制造机器人本体开始。

**收入由设备出货和持续装机共同驱动。**新设备购买模块与运行许可，在役设备购买技能、升级与支持。首个项目建立机型接口和任务版本，后续项目复用产品；现场集成由伙伴完成，公司不靠无限扩大驻场团队增长。

**技术路线是模型与芯片共同设计。**共享骨干、低秩特化和技能复用减少重复计算；低位宽查表、本地权重计算和独立状态通路降低执行成本。专用芯片承接同一套客户任务和产品接口，不成为脱离业务的第二家公司。

报告最后落在这个公司目标上：

让机器获得新能力像升级产品一样，而不是每次重新启动一个工程项目。

前沿模型持续进步，为我们提供更强的教师；现场经验持续积累，变成客户下一次升级的内容。硬件提供安装入口，软件和技能形成长期收入。

全文 17页，商业正文之后附有两页晶圆、存储与封装合作要求，以及两页研究出处。投资人首先看到公司要做什么、客户为什么付钱、收入如何复制；产业伙伴则能直接找到各自的联合开发内容。

Physical_AI_Founder_Thesis_v8_CN.pdf
Physical_AI_Founder_Thesis_v8_CN.html

---

## Turn 42

### User *(Msg #84)*

这个材料又跑偏了，完全没有技术差异性讨论，注意创业团队的强项是模型和硬件codesign，重写，用一个judge依照一个学术背景的团队对产业的洞察白皮书角度来写，技术变革50%。商业洞察30%，产品规划20%，需要打分90/100以上

### ChatGPT *(Msg #85)*

已按**“学术背景创业团队的产业洞察白皮书”重写完成。全文 29 页，中心是模型—硬件—内核协同设计如何创造物理 AI 的成本优势**，并由此推导市场选择、产品形态和制造路线。

独立模型 judge 两轮评审结果为 86 → 92/100。逐项评分、修订依据和剩余扣分均已附上。

完整文件
白皮书 PDF：Physical_AI_Codesign_Whitepaper_v9_CN.pdf
HTML 阅读版：Physical_AI_Codesign_Whitepaper_v9_CN.html
独立评审报告，4 页：Physical_AI_Codesign_v9_Judge_Review_CN.pdf
计算脚本、数据和两轮评审记录：Physical_AI_Codesign_v9_Reproducibility.zip

正文按 20 页组织，其余为封面、摘要、技术附录与 24 项原始资料索引。


| 维度 | 正文分配 | 独立 judge 得分 |
| --- | --- | --- |
| 技术变革 | 10 页，50% | 46 / 50 |
| 商业洞察 | 6 页，30% | 27.5 / 30 |
| 产品规划 | 4 页，20% | 18.5 / 20 |
| 合计 | 20 页正文 | 92 / 100 |

这一版的中心论点

把持续进步的模型能力，训练并制造成设备负担得起的推理结构。

创业团队的核心资产，是一套共同决定模型骨干、动态状态、执行内核与物理实现的设计方法：提高每个固定权重比特承载的能力，降低每个成功物理任务的成本，并让下一代模型能力持续进入产品。

这个命题贯穿了全文。模型架构决定需要存储什么、反复读取什么、交换什么；硬件成本又反过来约束学生模型该如何训练、哪些计算值得重复、哪些状态必须保留。商业与产品规划都从这些技术选择展开。

一、技术差异性：把 codesign 写成可以计算、比较和验证的方法
1. 共同设计骨干架构与执行结构

白皮书把团队的研究对象明确为一个面向物理任务的学生模型家族。共享层数、循环次数、深度相关 LoRA、注意力状态、量化格式、视觉 token 和输出方式，都进入联合设计空间。

对应的训练目标也具体化了：在任务质量和响应时限约束下，优化固定权重容量、动态内存服务需求、模块通信及能耗。每年的新教师模型通过蒸馏进入这个家族，形成新的模型内容版本；底层执行契约则承担跨版本复用。

这使“模型与硬件协同设计”有了明确的工作对象，也解释了为什么模型能力是创业团队的核心竞争力。

2. 将共享、状态压缩与本地计算的收益分别算清，再组合成候选方案

正文给出统一资源预算。下面是其中的参考算例；它用于分析架构关系，并非某个现成 Qwen 模型的实测结果。


| 设计步骤 | 编码权重容量 | KV 容量 | 跨模块通信 |
| --- | --- | --- | --- |
| 不共享、全局注意力、外部读权重 | 3.668 GB | 1,024 MiB | 约 3,668 MB/token |
| 四次共享、全局注意力、外部读权重 | 0.969 GB | 1,024 MiB | 约 3,668 MB/token |
| 四次共享、混合状态、外部读权重 | 0.969 GB | 352 MiB | 约 3,668 MB/token |
| 四次共享、混合状态、本地计算 | 0.969 GB | 352 MiB | 约 22.8 MB/token |


这张表承担一个关键论证：共享减少独立权重，状态设计减少动态存储，本地计算改变通信边界。三者需要共同设计。

例如，权重容量下降约 73.6%，并不会自动让有效计算深度、KV 或每 token 的权重服务需求同比下降。同样，模块边界通信量的下降，也必须经过本地计算、动态 RAM、时钟与热设计，才能转化为整机能效收益。报告为每一步都安排了对应的质量验证和硬件测量。

3. 将你提出的独立 ROM tile 路线落实到物理架构

正文明确采用这一结构：

多个 ROM tile 分别键合到本地计算区域；计算侧网络承担激活分发、输出拼接和部分和归约。

ROM tile 之间不需要直接传输数据。报告进一步推导了它对分片、测试、冗余、内容匹配、供电和散热的要求，并把容量面积与带宽面积同时纳入预算。

可写状态也有独立的设计依据：LoRA、KV 和运行状态按容量、带宽与成本分配到 SRAM、LPDDR 或可选 RAM 芯粒。是否堆叠 RAM，由动态状态路径的预算决定。

模型迭代则采用两种节奏：知识库、适配器和技能持续更新；新的骨干权重通过后续制造批次的 ROM 内容版本进入设备。这样，你提出的“产品生命周期内更新 ROM 权重”成为产品架构的一部分。

4. 明确首代技术投入与竞争对照

首代自研硅聚焦 ROM 本地计算。

可写开发与导入产品先采用 Flash 保存、LPDDR 执行，承接模型训练、软件交付与客户验证。真正的近 Flash 计算作为强竞争路线单独建模，比较其内部带宽、局部计算、更新能力及制造成本。

这项取舍让团队能够把训练、编译、验证和首代硅资源集中到同一条主线，同时保留对替代技术的严肃比较。

二、商业洞察：从技术优势推导客户为什么买、公司如何形成规模

市场保持聚焦在具身智能与工业现场。首批任务选择主动巡检、仪表与设备状态核查、参考对比、异常复查和证据生成。

采购价值被落实到三件事：降低人工介入，缩短新任务导入工时，提高设备在功耗与散热约束下能够完成的任务量。因此，报告采用“独立业务事件”作为核算单位；一次任务里的重拍、循环和多次模型调用，都计入完成该任务的成本。

公司的规模化逻辑与这一任务选择相连：

共同任务族支撑共同骨干。 跨设备、跨客户复用架构与运行时，减少每个项目重新训练和集成的工作。
共同骨干聚合制造内容版本。 将多个 OEM 和机型的需求汇集到可摊销掩膜及验证投入的出货窗口。
持续更新能力延长产品价值。 知识库、任务行为和技能随部署迭代，制造版本承接骨干能力的年度提升。

制造经济性因此落到可替换参数的账本上：内容投入、单台净节省、同版本销量、良品成本和支持收入相互关联。投资人和供应链伙伴可以直接代入自己的成本与交付数据，判断这条路线在哪个规模上形成优势。

三、产品规划：把技术命题变成投片前必须完成的实验

首款产品被定义为围绕共享骨干的物理推理模组，交付任务模型、编译运行时和主动巡检任务包。

规划中冻结了具体的候选负载：每轮最多两张 768×768 图像、合计不超过 1,024 个视觉 token、8K 总上下文、最多四次共享循环和 64 个结构化输出 token，并给出 2 秒运行态决策预算。冷启动、缓存命中、多轮复查和机械动作分别核算，最终按完整业务事件验收。

验证顺序也与研发风险对应：

学生训练与消融 → FPGA 数据流验证 → 小规模 ROM 宏与互连测量 → 完整模组功耗和热验证 → OEM 现场验收。

投片门槛同时覆盖任务质量、成功任务能耗、尾时延、含内容摊销的良品成本以及同版本销量。模型团队、芯片团队和封装伙伴因此围绕同一套验收条件工作。

92 分意味着什么

独立 judge 认为，这版已经形成了完整论证：物理任务提出约束，联合设计形成技术差异，技术差异决定经济结构，产品实验决定资本投入。

剩余 8 分主要对应下一阶段要交付的数据：多模态学生的质量—能耗曲线、ROM 宏与封装测量、近 Flash 的可比实现，以及 OEM 跨机型复用结果。评审全文保留了这些扣分。92 分评价的是白皮书的技术论证、产业判断和产品决策质量。

PDF 已逐页检查；复现包中的资源模型重新运行后，9 个输出文件与冻结数据逐字节一致，量化审计脚本也已独立运行通过。

---

## Turn 43

### User *(Msg #86)*

你的报告过度强调巡检，具身智能才是主战场，和jetson，地瓜机器人这些端侧AI竞争

### ChatGPT *(Msg #87)*

上一版让巡检决定了买方、产品规格和商业账，确实偏离了你要做的具身智能计算平台。我已据此重写为 《具身智能的端侧计算平台》V10，全文 33 页。

新版的公司定位是：

以模型—硬件协同设计建立具身智能端侧计算平台，与 Jetson、地瓜机器人竞争机器人 OEM 的主计算平台选型。

巡检保留为验证任务。市场、架构和产品路线围绕移动操作、双臂操作和人形机器人展开。

新版文件
完整白皮书 PDF：Embodied_AI_Codesign_Whitepaper_v10_CN.pdf
HTML 阅读版：Embodied_AI_Codesign_Whitepaper_v10_CN.html
独立评审报告：Embodied_AI_Codesign_v10_Judge_Review_CN.pdf
计算、来源及复现包：Embodied_AI_Codesign_v10_Reproducibility.zip
这次重写的五个核心变化
1. 竞争对象落实到 Jetson 和地瓜的完整平台

对标包含 Jetson Thor、AGX Orin，以及地瓜 S600、S100/S100P，比较范围覆盖计算、内存、传感器、实时控制接口、模型部署、机器人软件和量产支持。

地瓜 S600 已有 π0、π0.5 等 VLA 的量化、部署与集成流程；Jetson 也已提供针对 π0.5 的 TensorRT 混合精度优化。因此，新平台必须面对这些优化后的实现。
RDK S100/S600 User Manual
+1

正文现在直接讨论：OEM 采用我们之后，能够获得什么任务能力、节省多少完整平台成本、付出多少迁移工程，以及下一代模型如何继续进入设备。

2. 技术差异性进入机器人完整执行链

模型—硬件协同设计现在围绕三条路径组织：


| 路径 | 主要职责 | 联合设计重点 |
| --- | --- | --- |
| 共享固定骨干 | 空间语义、任务表示、可跨本体复用的线性计算 | 循环共享、量化码本、ROM 本地计算、内容版本 |
| 可编程动作与状态路径 | 视觉、attention、动作专家、本体投影、短视野预测 | 动作块、去噪步数、状态缓存、动态精度与并发带宽 |
| 平台与执行接口 | 同步观测、ROS2、任务调度、动作队列、控制桥 | 数据年龄、截止时间、资源隔离、开发与维护成本 |


这里增加了一个技术选择：动作专家也参与固定与可写部分的划分。 跨本体稳定的线性子图可以进入固定内容层，动作头、条件化分支和适配留在可写层。训练、编译和能量测量共同决定这个边界。

报告还把 ROM 的整体节能目标写成了可复核条件。例如，在局部能量改善四倍、额外开销为基线总能量 3% 的情景下，要让整个平台节能 30%，被优化部分必须占基线能量至少 44%。这使“哪些计算值得固定”成为一个真正的 codesign 问题。

3. 产品指标改为具身并发能力

产品验收覆盖持续感知、动作策略、慢认知和局部预测同时运行。候选负载明确规定：

三路相机持续接入，联合感知更新至少 15 Hz。
VLA 策略重规划目标 20 Hz，观测包就绪至动作块入队 P99≤50 ms。
慢认知至少每两秒完成一次更新。
短视野预测至少每秒完成两次，并规定候选动作数和预测步数。
各路径同时接受内存、功率、排队和数据年龄约束。

策略重规划频率、动作轨迹采样频率和底层伺服频率分别定义。产品交付包括 SoM、参考载板、学生模型、编译运行时和 SDK；配套 CPU、动态 RAM、传感接口与控制桥全部进入平台成本。

4. 商业主表改成 OEM 的平台切换账

商业章节现在首先核算：

完整平台采购差额＋迁移与认证投入÷出货量＋后续支持、维护和升级差额。

报告给出可替换参数的采购情景，展示同样的单位成本优势在一千台和一万台导入量下，为什么会产生完全不同的决策结果。终端机器人减少人工接管的收益移至辅助论证。

制造规模也由兼容机器人机型的共同 ROM 内容池支撑。多个本体使用同一固定骨干、不同动作头和适配器，才能汇入同一内容版本的摊销规模。这把模型泛化能力直接连接到了制造经济性。

5. 跨本体验证成为平台成立的核心证据

验证矩阵加入共同任务：指定物体取放、目标状态改变、遮挡后恢复，在移动操作、双臂和人形上肢等本体上使用相同对象与成功判据。

同时保留未见的“本体×任务”组合，分别检查零样本迁移和限定适配；固定 ROM 哈希保持一致。这样才能验证共同骨干究竟复用了什么，并进一步核算第二个本体的导入工时。

按新的具身平台标准重新评审

独立模型 judge 首轮给 89/100。补齐并发最低服务量、ROM 能量占比、OEM 完整采购账和跨本体共同任务后，复评为 92/100。


| 维度 | 正文分配 | 复评得分 |
| --- | --- | --- |
| 技术变革 | 50% | 45.5 / 50 |
| 商业洞察 | 30% | 28 / 30 |
| 产品规划 | 20% | 18.5 / 20 |
| 合计 | 100% | 92 / 100 |


新版收录 39 项原始资料；独立算术审计通过 48 项核查。复现包已在独立目录重建，33 页 PDF 的逐页文本与交付稿一致。

---

## Turn 44

### User *(Msg #88)*

https://docs.z.ai/guides/llm/glm-5.4 补充这个loop transformer

### ChatGPT *(Msg #89)*

已补入白皮书，并重写了“循环骨干”和“动态状态”两个核心章节。 文件内版本更新为 V10.1 · GLM-5.4 增补版，共 34 页。

GLM-5.4 对这份白皮书最有价值的地方，是它把循环权重、跨轮 KV 共享、稀疏索引复用和内核融合放进了同一套设计。这强化了团队的核心定位：模型架构与硬件执行方式必须一起设计。 
Z.AI DEVELOPER DOCUMENT

更新后的文件

Embodied_AI_Codesign_Whitepaper_v10_CN.pdf

Embodied_AI_Codesign_Whitepaper_v10_CN.html

这次增补强化了三条论证
1. 每一个固定权重比特，可以通过更多有效计算获得更强能力

报告现在明确区分两种设计方向：


| 设计方向 | 固定什么 | 优化什么 |
| --- | --- | --- |
| 固定参数，增加有效深度 | 独立权重容量 | 同一份权重能完成多复杂的推理 |
| 固定有效深度，减少独立参数 | 网络执行深度 | 为这份能力支付多少 ROM 面积 |


GLM-5.4 为第一条路线提供了旗舰模型的工程证据；原报告的 GQA 资源算例研究第二条路线。二者共同构成我们的设计空间。
Z.AI DEVELOPER DOCUMENT

这让公司的技术目标更加具体：在机器人允许的功率、内存和动作时限内，训练出固定权重利用率最高的具身骨干。 循环多少次、哪些层共享、哪些差异交给 LoRA，都成为模型与芯片共同优化的变量。

2. 循环骨干必须同时解决动态状态成本

新的 T4 专门讨论跨轮 KV、局部窗口和索引。GLM 的双缓存机制，启发我们把“共享哪些状态、保留哪些新表示”纳入训练和硬件设计。
Z.AI DEVELOPER DOCUMENT

新增附录 A7 给出了可复算的容量推导。例如，在相同缓存表示宽度的教学假设下，两轮循环采用 8K 共享历史与 128-token 局部窗口：

循环层组的缓存容量减少约 49.22%。
将未循环层计入，整模型示意值减少约 26.00%。

这两个数的分母不同，报告分别列出。它们用于解释设计空间，实际产品再用学生模型的缓存格式和访问轨迹替换参数。

对应的硬件研究也更清楚：局部窗口缓冲、稀疏读取、索引复用、双缓存注意力融合，以及设备侧循环调度。

3. 与 Jetson、地瓜的竞争，要证明联合设计带来的额外收益

循环和缓存优化同样能够改善可编程平台。因此，报告现在要求：同一个循环学生，先在优化后的 Jetson／RDK 上建立基线，再测 ROM 本地执行的增量。

这样，团队的差异性落实为一组具体成果：

模型团队决定共享结构、状态表达和循环预算。
内核团队把门控、注意力、LoRA 与循环调度融合起来。
硬件团队围绕这些真实数据流设计 ROM、本地计算和动态存储。
最终以机器人闭环质量、动作尾时延和每次成功任务能耗验收。

产品计划也补进了 FPGA 对双缓存统一 softmax、窗口回卷、LoRA／本体切换时的缓存失效，以及跨轮状态串用的验证。

修改位置与评审

主要更新位于 第 5–6 页的循环与状态设计、第 12 页的消融实验、第 20–21 页的产品验证，以及 第 29 页的新增推导附录。具身智能主战场、Jetson／地瓜竞争对象，以及技术／商业／产品 50%／30%／20% 的正文结构保持一致。

独立模型 judge 本轮评分为 92.5/100：技术 46/50、商业 28/30、产品 18.5/20。新增的 12 项算术检查通过，原有 48 项也已复核。

Embodied_AI_Codesign_v10_Judge_Review_CN.pdf

Embodied_AI_Codesign_v10_Reproducibility.zip

---

## Turn 45

### User *(Msg #90)*

为何不改变权重只重复循环就可以提升能力

### ChatGPT *(Msg #91)*

因为权重决定“怎么计算”，而中间状态记录“已经算到哪里”。循环时权重相同，但每一轮处理的中间状态不同，所以计算能够继续向前推进。

还有一个关键区别：“每轮使用同一组权重”，不等于“拿现成模型完全不训练，直接多跑几遍”。 GLM-5.4 是通过继续训练，让模型适应循环结构；训练完成后，各轮才共享同一组权重。
Z.AI DEVELOPER DOCUMENT

1. 同一个程序不变，为什么运行更久可以完成更复杂的工作？

想想排序、解方程、搜索路径：程序本身没有变化，但它不断修改工作内存里的中间结果。

例如求 
2
2
	​

，可以反复执行同一个更新公式：

𝑥
𝑟
+
1
=
1
2
(
𝑥
𝑟
+
2
𝑥
𝑟
)
x
r+1
	​

=
2
1
	​

(x
r
	​

+
x
r
	​

2
	​

)

从 
𝑥
0
=
1
x
0
	​

=1 开始：


| 计算轮次 | 当前结果 |
| --- | --- |
| 初始值 | 1 |
| 第一次 | 1.5 |
| 第二次 | 1.416667 |
| 第三次 | 1.414216 |
| 第四次 | 1.414214 |


公式没有变，但每次输入的估计值变了，因此结果越来越准确。

循环 Transformer 的基本思想与此相通：训练出一个能够更新中间表示的计算模块，再让它在自己的输出上继续计算。当然，神经网络的更新规则来自训练，不能自动获得这个数学迭代的收敛保证。

这也说明：模型的能力既取决于存了多少参数，也取决于能用这些参数完成多少步相互依赖的计算。

2. 循环 Transformer 每次拿到的输入，实际上已经不同了

设共享的 Transformer 层组为 
𝐹
𝜃
F
θ
	​

，其中 
𝜃
θ 是固定权重；
ℎ
𝑟
h
r
	​

 是第 
𝑟
r 轮的隐藏状态：

ℎ
1
=
𝐹
𝜃
(
ℎ
0
)
h
1
	​

=F
θ
	​

(h
0
	​

)
ℎ
2
=
𝐹
𝜃
(
ℎ
1
)
h
2
	​

=F
θ
	​

(h
1
	​

)
ℎ
3
=
𝐹
𝜃
(
ℎ
2
)
h
3
	​

=F
θ
	​

(h
2
	​

)

最终计算的是：

ℎ
3
=
𝐹
𝜃
 ⁣
(
𝐹
𝜃
 ⁣
(
𝐹
𝜃
(
ℎ
0
)
)
)
h
3
	​

=F
θ
	​

(F
θ
	​

(F
θ
	​

(h
0
	​

)))

这里最重要的是：第二轮吃进去的是 
ℎ
1
h
1
	​

，而不是重新吃一遍 
ℎ
0
h
0
	​

。 这正是循环模型的函数组合方式。
arxiv.org

如果你把同一个确定性模型，以完全相同的输入、相同的内部状态运行三次，当然只会得到三次相同结果。循环架构之所以有意义，是因为它保留并继续加工上一轮的状态。

权重固定，也不意味着注意力行为固定

以查询向量为例：

𝑄
𝑟
=
𝐻
𝑟
𝑊
𝑄
Q
r
	​

=H
r
	​

W
Q
	​


其中 
𝑊
𝑄
W
Q
	​

 不变，但 
𝐻
𝑟
H
r
	​

 在变，所以 
𝑄
𝑟
Q
r
	​

 也在变。

因此，模型可以在不同轮次重新组织信息、调整关系的重要性、更新候选判断。即使部分历史 KV 被共享，新的查询仍然能够对已有信息给出不同的注意力分配。

固定的是学习到的变换规则，变化的是规则作用的对象和产生的结果。

3. 多一轮计算，究竟增加了什么？

增加的是串联推理步骤的机会。

可以用一个具身任务作示意：

机器人要取出柜子里的杯子，但杯子被挡板遮住，直接伸手会碰撞。

一次更新可能形成物体与空间关系的表示；下一次更新可以把这些关系与动作约束结合；再一次更新可以进一步修正动作候选。

这里的“观察、结合约束、修正候选”是帮助理解的示意，并不表示真实网络一定按这几个语义阶段分工。实际中间结果通常是高维向量。

关键在于：后续步骤需要前面步骤已经算出的结果。

如果某个问题需要依次建立几层关系，那么更多参数可以提供更多知识和变换能力，更多计算深度则允许这些能力被连续组合。循环给出了后一条扩展路径。

这与你已经熟悉的长思考模型也有联系：


| 路径 | 如何增加计算 |
| --- | --- |
| 生成更多思考 token | 生成新文本，再把新文本纳入后续上下文 |
| 增加内部循环 | 更新隐藏向量，再把新向量送入共享层组 |
| 增加不共享的网络层 | 用更多独立参数执行后续变换 |


前两种路径都能够在推理时保持模型权重不变。它们使用的中间状态形式、串行步骤和存储成本不同。

4. 为什么必须专门训练？因为要学会“怎样继续算”

普通模型中的某组层，原本是接收前面一组层的输出，并把结果交给后面一组层。把它的输出直接接回自身，输入分布就改变了。

循环训练要让同一个模块同时适应早期状态和后期状态，并使连续更新后的最终结果更好。

训练时，可以把几轮循环展开成一张更深的计算图：

各轮使用同一份参数。
最终预测的误差通过这些轮次反向传播。
同一份参数接收来自多个执行位置的梯度。
参数逐渐学会产生适合下一轮继续处理的状态。

因此：

训练时，权重被更新，以学会迭代；推理时，权重被冻结，迭代更新的是状态。

GLM-5.4 的公开说明也指出，直接把中间层改成多轮执行会造成激活尺度问题，因此加入逐 token 门控，控制每轮向残差流写入多少更新。这里的门控改变更新幅度，并不是在推理时重新训练权重。
Z.AI DEVELOPER DOCUMENT

这也是模型团队真正能做出差异的地方：共享结构、状态表示、稳定化方法和训练目标，需要一起设计。

5. 为什么不能一直循环，最后变成无限强？

因为增加计算机会，不保证每一步都有效。

一个学得不好的更新规则，可能反复强化错误判断；一个只在有限轮次内训练的模型，超出训练范围后也可能出现状态漂移。

Ouro 提供了一个很直观的例子。对于同一个最多按四轮训练的 1.4B 循环模型，论文报告的 MMLU 分数如下：


| 推理循环次数 | MMLU |
| --- | --- |
| 1 | 41.21 |
| 2 | 60.43 |
| 3 | 66.71 |
| 4 | 67.45 |
| 8 | 64.49 |


四轮以内明显改善，继续增加到八轮反而下降。这里比较的是同一个已训练循环模型的不同执行深度，不是分别训练的一轮模型与四轮模型。
arxiv.org

另一个边界是知识来源。

如果信息已经在权重、输入或外部检索结果里，多轮计算可以更好地提取、组合和运用它。
如果关键事实根本没有提供，单纯循环不会凭空得到那个事实。

Ouro 的受控实验也区分了这两件事：在其合成任务中，循环没有提高原子事实的存储容量，却提高了知识组合和多步运用能力。这个结论支持“计算增强知识运用”的方向，其适用范围仍应对应实验条件。
arxiv.org

6. 这为什么特别契合你提出的 ROM 路线？

你的思路抓住的是一个重要分离：

存储规模由独立参数决定；计算深度可以通过重复使用这些参数增加。

对于一个共享层组：

固定权重容量
≈
𝑃
shared
×
𝑏
weight
固定权重容量≈P
shared
	​

×b
weight
	​


而执行工作大致随循环次数增加：

执行工作
≈
𝑅
×
𝐶
shared
执行工作≈R×C
shared
	​


由此可以形成这样的分工：


| 对象 | 在你的架构中承担什么 |
| --- | --- |
| ROM 中的共享权重 | 保存可反复调用的基础变换与能力 |
| SRAM／RAM 中的隐藏状态、KV | 保存当前任务已经计算出的中间结果 |
| 逐轮或逐任务 LoRA | 用少量可写参数提供阶段和任务差异 |
| 外部知识库 | 提供能够持续更新的事实与经验 |


你提出的逐轮 LoRA 还有一层价值：让共享骨干在保留大部分参数复用的同时，获得少量“这一轮该怎样处理”的专用差异。 Relaxed Recursive Transformers 就研究了用逐深度低秩适配放松完全权重共享。
arxiv.org

所以，这条技术路线的核心可以准确表述为：

把可重复使用的计算能力固化进 ROM，让动态状态承载推理进展，再用受控的循环深度提高每个固定权重比特所能完成的任务复杂度。

能否成为更好的机器人平台，接下来取决于：这些额外循环带来的任务收益，能否覆盖它们增加的计算、状态访问和动作延迟。模型与硬件协同设计，正是在优化这笔交换。

---

## Turn 46

### User *(Msg #92)*

validate 一下最大良率的wafer面积大概是800mm左右

### ChatGPT *(Msg #93)*

核实后，你记住的“约 800 mm²”这个量级基本正确，但它对应的是接近常规单颗芯片的光刻尺寸上限，并不是良率最高的面积。 这里应该说 die（裸片）面积，单位是 mm²；wafer 是制造这些裸片的整张晶圆。

这一区别直接影响我们对 Taalas 和 ROM tile 路线的判断。

1. “约 800 mm²”从哪里来？

ASML 官方规格给出的常规全场曝光尺寸为：

26
 mm
×
33
 mm
=
858
 
mm
2
26 mm×33 mm=858 mm
2

其 DUV 浸没式设备和 0.33 NA EUV 设备都有这一规格。因此，在不采用跨曝光场拼接的常规单片设计中，800 多 mm² 已经非常接近曝光场边界。具体芯片还要满足长宽、划片和工艺版图规则。
ASML
+1

几个数字可以放在一起理解：


| 对象 | 尺寸／面积 | 含义 |
| --- | --- | --- |
| 300 mm 晶圆 | 直径 300 mm，几何面积约 70,686 mm² | 一张晶圆上制造多颗裸片 |
| 常规全场曝光 | 26 × 33 mm = 858 mm² | 单个曝光场的几何边界 |
| NVIDIA GH100 | 814 mm² | 接近曝光场上限的大单片 |
| Taalas HC1 | 815 mm² | 同样属于接近上限的大单片 |


晶圆尺寸来自 Intel 官方说明；GH100 和 HC1 面积分别来自 NVIDIA、Taalas 官方资料。晶圆面积为按直径计算的几何值，实际排版要扣除边缘等损失。
intel.com
+2

因此，HC1 的 815 mm² 说明它已经用了接近整块曝光场的单片面积，不能据此推断这一面积的良率或制造成本最优。

2. 良率通常随单颗 die 面积增大而下降

在缺陷密度相同、其他条件相当时，裸片越大，包含致命缺陷的机会通常越高。Intel 的官方解释也明确指出：相同缺陷密度下，小裸片的良率高于大裸片。
intel.com

用一个简单的随机缺陷模型说明。假设致命缺陷独立、均匀分布，每颗芯片必须没有这类缺陷才能合格：

𝑌
=
𝑒
−
𝐴
𝐷
0
Y=e
−AD
0
	​


其中：

𝑌
Y：单颗裸片的良率。
𝐴
A：裸片面积，单位 cm²。
𝐷
0
D
0
	​

：每 cm² 的平均致命缺陷数。

下面是按该模型计算的情景值，缺陷密度是假设，并非台积电或 Taalas 的实测数据：

单颗 die 面积	
𝐷
0
=
0.05
D
0
	​

=0.05	
𝐷
0
=
0.10
D
0
	​

=0.10	
𝐷
0
=
0.20
D
0
	​

=0.20

| 100 mm² | 95.1% | 90.5% | 81.9% |
| --- | --- | --- | --- |
| 200 mm² | 90.5% | 81.9% | 67.0% |
| 400 mm² | 81.9% | 67.0% | 44.9% |
| 800 mm² | 67.0% | 44.9% | 20.2% |


这个算例说明两件事：

第一，不存在“到 800 mm² 时良率最高”的一般规律。第二，同样是 800 mm²，缺陷密度不同，良率可以相差很大。

真实设计还会受到缺陷聚集、时序与功耗指标、冗余和修复能力的影响，不能把表中的某一列当成实际工艺良率。

3. 那为什么还要做 800 mm² 的大芯片？

因为架构设计追求的是完整产品的性能和成本，并不只追求单颗裸片的良率。

大单片可以把更多计算、存储和互连留在同一块硅上，减少跨芯粒接口、通信和封装的负担。它付出的代价，则包括较大的报废面积和更高的制造成本压力。

所以，面积选择存在三种不同目标：


| 目标 | 对面积的影响 |
| --- | --- |
| 提高单颗裸片的完整良率 | 通常倾向较小裸片 |
| 尽量扩大单片集成规模 | 可以推到曝光场边界附近 |
| 降低完整合格产品的成本 | 需要共同计算裸片、测试、互连、封装与修复 |


800 多 mm² 是第二种目标常遇到的边界，不是第三种目标的通用最优解。

4. 这反而支持我们研究“独立 ROM tile 分别 bonding”

对于你的方案，应当研究的是：

在满足容量、带宽和热约束的前提下，多大的 ROM tile 能带来最低的合格产品成本？

但这里有一个关键细节：小 tile 的制造优势，要通过先测试、筛选良品再组装来兑现。

仍用上面的 
𝐷
0
=
0.1
D
0
	​

=0.1 情景，假设总有效面积为 800 mm²，暂时忽略拆分带来的额外外围：

一颗 800 mm² 裸片，良率约 44.9%。
一颗 200 mm² tile，良率约 81.9%。
如果把四颗未经筛选的 tile 直接组装，四颗都好的概率仍是：
(
81.87
%
)
4
≈
44.93
%
(81.87%)
4
≈44.93%

也就是说，单纯切小并没有凭空消除缺陷。

收益来自先选出 known-good dies，再把良品 tile 组成产品。 一个局部缺陷只损失对应小块硅，其余合格 tile 可以继续使用。

在同一简化模型下：


| 实现 | 每套良品所消耗的期望制造硅面积 |
| --- | --- |
| 单颗 800 mm² |  |

800
/
0.4493
≈
1
,
780
800/0.4493≈1,780 mm²
四颗经过筛选的 200 mm² tile	
4
×
200
/
0.8187
≈
977
4×200/0.8187≈977 mm²

这是忽略外围增量、晶圆排版、测试及键合成本的推导，用于说明减少报废硅面积的机制。最终还要把这些成本，以及各内容分片的配套供应和封装良率加回来。

用于我们白皮书的准确表述应该是：

常规单颗裸片的曝光场边界约为 26 × 33 mm，即 858 mm²；800 多 mm² 已属于接近这一边界的大单片设计。ROM 架构的面积选择应以合格产品成本为目标，通过独立 tile、良品筛选与冗余修复共同优化，而不是把 800 mm² 作为良率最佳点。

---

## Turn 47

### User *(Msg #94)*

估算一下这个面积如果是20和14nm工艺上，是否可以实现qwen4 35B的计算tile呢

### ChatGPT *(Msg #95)*

我的判断是，800 mm² 的面积，在 20nm 和 14nm 工艺上，都足以实现 Qwen4-35B-A3B 的计算底片（Compute Die）。如果采用我们之前讨论的独立 Mask ROM Tile + Hybrid Bonding 架构，甚至没有必要把计算底片做到 800 mm²。

更值得关注的是，我查完 Qwen4 的实际模型结构后发现，它的架构比之前讨论的 Qwen3.5-27B Dense 模型更适合我们的技术路线。

我们甚至可以只硬化约 2.3B 参数，就消除接近 70% 的片外权重读取带宽，同时保留大部分模型参数的可更新能力。

这会显著改变整个芯片的面积和成本模型。

一、首先拆解 Qwen4-35B-A3B 的真实模型结构

根据 Qwen 官方发布的模型配置，Qwen4-35B-A3B 采用了混合注意力、MoE、N-gram Embedding 和多分支残差架构。


| 架构参数 | Qwen4-35B-A3B |
| --- | --- |
| 主干模型参数 | 35B |
| 官方标称激活参数 | 3B |
| 额外 N-gram Embedding | 20B |
| 额外 MTP 模块 | 2B |
| Transformer 层数 | 40 |
| Hidden Dimension | 2,048 |
| Gated DeltaNet 层数 | 30 |
| Sparse Attention 层数 | 10 |
| 每层路由专家数量 | 256 |
| 每次激活专家数量 | 8 + 1 Shared |
| Expert Intermediate Dimension | 512 |
| 原生上下文长度 | 1M |


官方模型卡和配置文件均已公开。Hugging Face 的架构分析采用了约 3.8B 激活参数的统计口径，差异涉及 Embedding 等参数的计算方式。后续我们直接根据矩阵尺寸估算实际计算量和权重读取量。
Hugging Face
+2

这里最重要的事情是，Qwen4 已经在模型架构层面主动分离了知识存储容量和推理计算量。

这与我们提出的模型和硬件协同设计思路高度一致。

1.1 35B 参数到底分布在哪里

每个 MoE Expert 包含 Gate、Up、Down 三个主要权重矩阵。

单个 Expert 的参数量为：

𝑃
𝑒
𝑥
𝑝
𝑒
𝑟
𝑡
=
3
×
2048
×
512
P
expert
	​

=3×2048×512
=
3
,
145
,
728
=3,145,728

整个模型的路由专家参数量为：

𝑃
𝑀
𝑜
𝐸
=
40
×
256
×
3
,
145
,
728
P
MoE
	​

=40×256×3,145,728
=
32.21
𝐵
=
32.21B
	​


每次生成一个 Token，实际激活的路由专家参数量只有：

𝑃
𝑎
𝑐
𝑡
𝑖
𝑣
𝑒
=
40
×
8
×
3
,
145
,
728
P
active
	​

=40×8×3,145,728
=
1.007
𝐵
=
1.007B
	​


剔除路由专家和约 0.51B 的输入 Token Embedding 后，剩余主干参数约为 2.28B，包括 Attention、DeltaNet、Shared Expert、Router、输出头等。

这一分解也与公开的权重量化分析基本一致。
LLM Anatomy
+1

按照 W4 量化，每 128 个参数共享一个 FP16 Scale，即平均每个参数占用 4.125 bit。


| 权重类别 | 总参数量 | 每 Token 主要访问量 | W4 存储容量 | 访问特征 |
| --- | --- | --- | --- | --- |
| Attention、DeltaNet、Shared Expert 等高频权重 | 约 2.28B | 约 2.28B | 1.18 GB | 每次使用 |
| Routed Experts | 32.21B | 1.007B | 16.61 GB | 每层选择 8/256 |
| 输入 Embedding | 0.51B | 极少 | 0.26 GB | 索引查表 |
| N-gram Embedding | 约 20.48B | 极少 | 10.56 GB | 索引查表 |
| MTP | 约 2B | 按需 | 1.03 GB | 可选加速 |


表中统一按 W4 估算容量，实际产品可对不同模块使用混合精度，暂不计视觉编码器。

这意味着，我们面对的并不是一个每次都要读取 35B 参数的模型。

它具有三种完全不同的存储需求：

高频、确定性访问的约 2.3B 权重。
低激活率、动态路由的约 32.2B 专家权重。
容量巨大、带宽需求极低的约 20.5B 知识查找表。

这三部分完全应该采用不同的物理存储结构。

二、800 mm² 能否在 20nm、14nm 上实现计算 Tile？
2.1 先看实际需要多少算力

假设我们面向具身智能，设计单用户、Batch Size = 1 的实时推理系统。

取每 Token 约 3.29B 主要矩阵权重参与运算，每 MAC 计两次操作。

𝑂
𝑃
𝑆
𝑡
𝑜
𝑘
𝑒
𝑛
≈
2
×
3.29
𝐵
OPS
token
	​

≈2×3.29B
=
6.58
 
𝐺
𝑂
𝑃
/
𝑡
𝑜
𝑘
𝑒
𝑛
=6.58 GOP/token

由此得到：


| 推理速度 | 理论矩阵计算需求 | W4 权重有效带宽 |
| --- | --- | --- |
| 20 Token/s | 0.132 TOPS | 33.9 GB/s |
| 30 Token/s | 0.197 TOPS | 50.8 GB/s |
| 50 Token/s | 0.329 TOPS | 84.7 GB/s |
| 100 Token/s | 0.658 TOPS | 169.4 GB/s |
| 200 Token/s | 1.316 TOPS | 338.9 GB/s |
| 500 Token/s | 3.290 TOPS | 847.1 GB/s |
| 1,000 Token/s | 6.580 TOPS | 1.69 TB/s |


这里计算的是单路自回归 Decode 阶段的主要权重矩阵运算，尚未加入视觉编码、Prefill、Attention 状态访问、非线性运算和实际硬件利用率损失。

但已经可以得到一个非常明确的结论。

即使要求 Qwen4-35B 达到 100 Token/s，核心矩阵计算需求也只有约 0.66 TOPS。

对于这个工作负载，计算阵列本身的面积压力远低于存储和数据搬运。

2.2 用真实芯片验证计算面积是否充足

我们可以参考 Google 第一代 TPU。

Google 在 ISCA 2017 发表的论文披露了以下参数。


| 指标 | Google TPU v1 |
| --- | --- |
| 制程 | 28nm |
| 芯片面积 | ≤331 mm² |
| MAC 数量 | 65,536 |
| 精度 | INT8 |
| 频率 | 700 MHz |
| 峰值算力 | 92 TOPS |
| 片上存储 | 28 MiB |
| 典型工作功耗 | 40 W |


论文注明 TPU 面积不超过当时 662 mm² Haswell 处理器的一半。
mit.edu
+1

这颗芯片提供了很强的工程参照。

28nm 工艺已经能够在约 331 mm² 以内集成 65,536 个 INT8 MAC 和 28 MiB 片上存储。

我们在 20nm、14nm 上，完全有条件设计一个规模更小、针对 Qwen4 矩阵形状和 Decode 数据流优化的计算阵列，同时配置更大的 SRAM。

例如第一代计算底片可以采用：


| 设计指标 | 建议配置 |
| --- | --- |
| MAC 数量 | 16,384 |
| 工作频率 | 500 MHz |
| 峰值矩阵算力 | 16.38 TOPS |
| 权重精度 | INT4 / INT8 |
| 激活精度 | INT8 / FP16 混合 |
| 累加精度 | INT32 / FP32 |
| SRAM | 128 MiB |
| Attention | 专用计算单元 |
| Gated DeltaNet | 专用状态更新单元 |
| MoE | 硬件 Router + Expert 调度 |
| LoRA | 可编程低秩矩阵单元 |


以这个配置计算，即使矩阵阵列在 Decode 阶段只达到 10% 的有效利用率，也具备超过 200 Token/s 所需的主干矩阵算力。

实际速度仍然由存储、互连、状态更新和整体调度共同决定。

三、真正占用计算底片面积的是 SRAM

Qwen4 的架构在这里带来了一个非常有价值的变化。

它的 40 层里面，只有 10 层需要传统意义上的 KV Cache，其余 30 层采用 Gated DeltaNet。

3.1 Gated DeltaNet 的状态可以全部常驻片上

按照官方配置，每层具有 32 个 Value Head，状态矩阵尺寸为 128 × 128。

使用 FP32 存储递归状态：

𝑆
𝐺
𝐷
𝑁
=
30
×
32
×
128
×
128
×
4
S
GDN
	​

=30×32×128×128×4
=
60
 
𝑀
𝑖
𝐵
=
60 MiB
	​


这个状态容量基本不随上下文长度增长。

公开的 Qwen4 部署研究也给出了相同的 60 MiB FP32 状态估算。
Qwen/Qwen4-35B-A3B at main
+1

这对具身智能非常重要，因为机器人需要长时间维护连续状态。


| 存储精度 | Gated DeltaNet 状态容量 |
| --- | --- |
| FP32 | 60 MiB |
| FP16 | 30 MiB |
| INT8 | 15 MiB |


后两种属于需要验证数值稳定性和模型质量的优化方向。

3.2 Sparse Attention 的 KV Cache

剩余 10 层 Sparse Attention，每层有 2 个 KV Head，Head Dimension 为 256。

按照 BF16 存储：

𝐾
𝑉
𝑡
𝑜
𝑘
𝑒
𝑛
=
10
×
2
×
2
×
256
×
2
KV
token
	​

=10×2×2×256×2
=
20
 
𝐾
𝑖
𝐵
/
𝑡
𝑜
𝑘
𝑒
𝑛
=20 KiB/token

| 上下文长度 | BF16 KV | INT8 KV | INT4 KV |
| --- | --- | --- | --- |
| 2K | 40 MiB | 20 MiB | 10 MiB |
| 4K | 80 MiB | 40 MiB | 20 MiB |
| 8K | 160 MiB | 80 MiB | 40 MiB |
| 16K | 320 MiB | 160 MiB | 80 MiB |
| 32K | 640 MiB | 320 MiB | 160 MiB |
| 128K | 2.5 GiB | 1.25 GiB | 640 MiB |


未计入量化元数据和 Sparse Attention Indexer。

Qwen4 的 Sparse Attention 每次查询最多选择 512 个 Block，即 2,048 个 Token。这降低了每次 Attention 的主要读取量，但历史 KV 仍然需要存储。
Hugging Face
+1

因此可以采用如下存储分配：

Gated DeltaNet 状态常驻 SRAM。
高频 KV 和当前工作集驻留 SRAM。
长历史 KV 放在 LPDDR。
Indexer 先筛选，再将相关 KV Block 调入计算单元。
3.3 20nm 和 14nm 的 SRAM 面积

这里可以使用 ISSCC 披露的真实 SRAM Bitcell 数据进行估算。

TSMC 在 ISSCC 2013 发布的 20nm SRAM，最小 6T Bitcell 为 0.081 μm²。
Samsung 在 ISSCC 2014 发布的 14nm FinFET SRAM，最小 6T Bitcell 为 0.064 μm²。
static1.squarespace.com
+1

假设 SRAM 宏的有效阵列面积占比为 55%～70%，其余用于译码、Sense Amplifier、冗余、外围电路及布线。


| SRAM 容量 | 20nm 面积估算 | 14nm 面积估算 |
| --- | --- | --- |
| 32 MiB | 31–40 mm² | 25–31 mm² |
| 64 MiB | 62–79 mm² | 49–62 mm² |
| 128 MiB | 124–158 mm² | 98–125 mm² |
| 256 MiB | 248–316 mm² | 196–250 mm² |
| 512 MiB | 497–633 mm² | 393–500 mm² |


这组数据非常关键。

即使采用 20nm 工艺，128 MiB SRAM 也只需要约 140 mm²，占 800 mm² 的 17.5%。

这意味着我们没有必要在第一代产品中强制引入 SRAM Stacking。

四、给出一个完整的 Compute Die 面积预算

下面按照具身智能产品需求，进行一次初步的芯片 Floorplan 预算。

考虑到除了 LLM Decode，我们还要支持多模态视觉输入、Prefill、VLA、LoRA 和动态算子，不能只设计一个极小的矩阵乘法器。

以下为架构设计预算。其中 SRAM 面积有公开 Bitcell 数据支持，其他模块是参考已有芯片规模给出的工程分配目标，尚未经过目标 Foundry 的标准单元综合和布局布线。


| 功能模块 | 20nm 面积预算 | 14nm 面积预算 |
| --- | --- | --- |
| 16K MAC 矩阵计算阵列 | 65 mm² | 45 mm² |
| 128 MiB SRAM | 140 mm² | 110 mm² |
| DeltaNet + Sparse Attention | 35 mm² | 25 mm² |
| MoE Router、调度与数据分发 | 15 mm² | 10 mm² |
| 可编程向量计算、LoRA | 30 mm² | 20 mm² |
| 视觉及多模态计算支持 | 45 mm² | 32 mm² |
| NoC、DMA、互连 | 45 mm² | 35 mm² |
| LPDDR PHY、控制器及其他 I/O | 55 mm² | 50 mm² |
| ROM Tile Bonding 接口 | 35 mm² | 30 mm² |
| 时钟、电源、测试及布线余量 | 65 mm² | 53 mm² |
| 合计 | 530 mm² | 410 mm² |
| 800 mm² 剩余面积 | 270 mm² | 390 mm² |


据此，我会把计算底片的设计目标设定为：


| 工艺 | 建议初始面积目标 | 800 mm² 是否足够 |
| --- | --- | --- |
| 20nm Planar | 450–600 mm² | 足够 |
| 14nm FinFET | 350–500 mm² | 足够 |
| 14nm，扩大至 256 MiB SRAM | 450–650 mm² | 足够 |


这里的区间属于前期架构规划，不能直接视为最终流片面积。尤其是高速 PHY、SRAM Banking、FP16 数据通路和 Bonding 接口会显著影响 PPA。

但从已有硅片能力和存储面积两个维度交叉验证，800 mm² 作为计算底片，在面积上有相当大的设计余量。

五、如果要求 800 mm² 同时容纳全部 Mask ROM 权重呢？

这个结论就完全不同了。

5.1 先从存储密度反推

35B 参数，采用 W4 加 Scale，需要：

35
𝐵
×
4.125
=
144.375
 
𝐺
𝑏
𝑖
𝑡
35B×4.125=144.375 Gbit

即：

18.047
 
𝐺
𝐵
18.047 GB

如果全部放入一层 800 mm² 的 ROM：

𝐷
𝑅
𝑂
𝑀
=
144.375
𝐺
𝑏
𝑖
𝑡
800
𝑚
𝑚
2
D
ROM
	​

=
800mm
2
144.375Gbit
	​

=
180.47
 
𝑀
𝑏
𝑖
𝑡
/
𝑚
𝑚
2
=
180.47 Mbit/mm
2
	​


每个 bit 的有效面积必须小于：

𝐴
𝑏
𝑖
𝑡
=
0.00554
 
𝜇
𝑚
2
A
bit
	​

=0.00554 μm
2

如果还要留出 40% 面积给计算逻辑和 SRAM，只剩 480 mm² 存储权重，那么 ROM 密度必须达到：

300.78
 
𝑀
𝑏
𝑖
𝑡
/
𝑚
𝑚
2
300.78 Mbit/mm
2
	​


| ROM 可用面积 | 所需有效密度 | 每 bit 最大有效面积 |
| --- | --- | --- |
| 800 mm² | 180.5 Mbit/mm² | 0.00554 μm² |
| 600 mm² | 240.6 Mbit/mm² | 0.00416 μm² |
| 480 mm² | 300.8 Mbit/mm² | 0.00332 μm² |
| 400 mm² | 360.9 Mbit/mm² | 0.00277 μm² |


注意，这还没有包括额外的 N-gram Embedding 和 MTP，也没有给 ECC、备用行列和系统冗余单独增加容量。

5.2 用实际 Mask ROM 版图数据验证

我查到两组很有参考意义的数据。

常规 16nm FinFET 逻辑兼容 ROM

美国专利 US9966150B2 披露了一种 16nm FinFET ROM 编程结构，通过优化 VIA 编程和金属间距规则，获得如下单元尺寸：

0.240
 
𝜇
𝑚
×
0.090
 
𝜇
𝑚
0.240 μm×0.090 μm
=
0.0216
 
𝜇
𝑚
2
/
𝑏
𝑖
𝑡
=0.0216 μm
2
/bit

相当于约 46.3 Mbit/mm² 的纯 Bitcell 密度。
Google Patents

以 70% 有效阵列利用率计算，完整 ROM 宏的等效密度约为：

32.4
 
𝑀
𝑏
𝑖
𝑡
/
𝑚
𝑚
2
32.4 Mbit/mm
2

据此，35B W4 权重需要：

144375
32.4
≈
4456
 
𝑚
𝑚
2
32.4
144375
	​

≈4456 mm
2
专用高密度二极管 Mask ROM

IEEE 发表过一款基于双沟槽隔离二极管单元的 40nm、16Mb Mask ROM。

其实际 Bitcell 面积为 0.017 μm²，物理阵列面积约 0.0225 mm²/Mb。
IEEE Xplore

这款 40nm 专用 ROM 的单元密度甚至高于上述 16nm 逻辑兼容 ROM 的实例。

这说明之前我们讨论的一个重要判断是成立的：

ROM 的存储密度高度依赖器件结构、接触孔规则和阵列设计，制程节点本身无法决定最终密度。

不能简单按照 
(
40
/
14
)
2
(40/14)
2
 推算专用 ROM 在 14nm 上的面积。

5.3 对不同 ROM 密度进行敏感性分析

| ROM 有效密度 | 800 mm² 可存储的 W4 参数 | 35B 所需 ROM 面积 |
| --- | --- | --- |
| 20 Mbit/mm² | 3.88B | 7,219 mm² |
| 30 Mbit/mm² | 5.82B | 4,813 mm² |
| 40 Mbit/mm² | 7.76B | 3,609 mm² |
| 50 Mbit/mm² | 9.70B | 2,888 mm² |
| 80 Mbit/mm² | 15.52B | 1,805 mm² |
| 100 Mbit/mm² | 19.39B | 1,444 mm² |
| 150 Mbit/mm² | 29.09B | 963 mm² |
| 180.5 Mbit/mm² | 35.01B | 800 mm² |
| 200 Mbit/mm² | 38.79B | 722 mm² |
| 300 Mbit/mm² | 58.18B | 481 mm² |


因此，在目前能查到的常规逻辑兼容 ROM 技术基础上，我不会把 20nm 或 14nm 单层 800 mm² 容纳全部 35B W4 权重作为第一代产品的设计前提。

同样，Taalas HC1 采用 TSMC 6nm，815 mm² 才实现 Llama 3.1 8B，包含 530 亿个晶体管。虽然它采用的硬化方式与普通 Mask ROM 不同，但这个真实产品也说明了全权重硬化的面积代价。
Taalas

六、我认为最有商业价值的架构是只硬化 2.3B 高频权重

这是这次计算中最重要的发现。

我们此前一直在思考如何将一个 27B、35B 的大模型全部放进 Mask ROM。

Qwen4 的 MoE 架构给出了一个更经济的切入点。

6.1 按照每个 ROM bit 产生的带宽收益来分配面积

对于每次 Token 都要读取的固定权重，将其放入 ROM，价值非常高。

对于 256 个专家中每次只调用 8 个的路由专家，每个权重的平均访问概率只有：

8
256
=
3.125
%
256
8
	​

=3.125%

因而在专家负载均衡的假设下：

1
3.125
%
=
32
3.125%
1
	​

=32

同样大小的一块 ROM，用来存储每次必读的固定权重，平均带宽收益是存储普通路由专家权重的 32 倍。

这就是模型架构与硬件协同设计应该优化的目标。

以 50 Token/s 为例

| 权重类别 | 存储容量 | 每秒读取量 | 适合的物理介质 |
| --- | --- | --- | --- |
| 高频固定权重 | 1.18 GB | 58.8 GB/s | Mask ROM |
| 32.2B 路由专家 | 16.61 GB | 26.0 GB/s | LPDDR / 近存计算 |
| 输入 Embedding | 0.26 GB | 极低 | LPDDR / Flash |
| N-gram Embedding | 10.56 GB | 极低 | Flash / LPDDR |
| LoRA | 按配置 | 按任务 | SRAM / LPDDR |


如果全部从外部 DRAM 读取：

𝐵
𝑊
𝑒
𝑥
𝑡
𝑒
𝑟
𝑛
𝑎
𝑙
≈
84.7
 
𝐺
𝐵
/
𝑠
BW
external
	​

≈84.7 GB/s

将约 2.3B 固定权重硬化后：

𝐵
𝑊
𝑒
𝑥
𝑡
𝑒
𝑟
𝑛
𝑎
𝑙
≈
26.0
 
𝐺
𝐵
/
𝑠
BW
external
	​

≈26.0 GB/s

带宽下降：

1
−
26.0
84.7
=
69.3
%
1−
84.7
26.0
	​

=
69.3%
	​


结果非常有吸引力。

我们只硬化了约 6.5% 的主干模型参数，却消除了约 69% 的主干片外权重读取流量。

这还没有利用热点专家缓存、专家预测、跨 Token 权重复用等进一步优化。

当然，ROM 到计算阵列之间依然需要提供约 59 GB/s 的本地有效带宽，这部分能耗也必须纳入系统评估。

6.2 2.3B 权重需要多大的 ROM？

按照 2.3B 参数、4.125 bit/参数计算：

𝑆
𝑅
𝑂
𝑀
=
9.49
 
𝐺
𝑏
𝑖
𝑡
S
ROM
	​

=9.49 Gbit

| 有效 ROM 密度 | 所需 ROM 面积 |
| --- | --- |
| 20 Mbit/mm² | 474 mm² |
| 30 Mbit/mm² | 316 mm² |
| 40 Mbit/mm² | 237 mm² |
| 50 Mbit/mm² | 190 mm² |
| 80 Mbit/mm² | 119 mm² |
| 100 Mbit/mm² | 95 mm² |


即使采用刚才所述的 16nm 逻辑兼容 ROM 实例，假设有效密度达到 32.4 Mbit/mm²，也只需要约 293 mm²。

这已经进入我们可以实际考虑的芯片面积区间。

七、按照之前讨论的独立 ROM Tile Bonding 方案设计

我会建议第一代采用以下结构。

14nm / 20nm Compute Die
独立 Mask ROM 裸片层
Compute Cluster 0
Compute Cluster 1
Compute Cluster 2
Compute Cluster 3
片上互连与 MoE 调度
128–256 MiB SRAM
DeltaNet / Sparse Attention /LoRA
ROM Tile 0约 0.575B
ROM Tile 1约 0.575B
ROM Tile 2约 0.575B
ROM Tile 3约 0.575B
LPDDR32.2B 动态专家与 KV Cache
Flash / UFSN-gram、知识库与模型更新

四颗 ROM Tile 之间不需要任何直接连接。

每颗 ROM Tile 独立与下方 Compute Cluster Bonding，由底片负责所有激活数据传输、调度和计算结果汇聚。

按照有效 ROM 密度 30 Mbit/mm² 估算：


| 参数 | 设计值 |
| --- | --- |
| ROM Tile 数量 | 4 |
| 每颗 ROM 容量 | 约 296 MB |
| 每颗 ROM 参数量 | 575M |
| 每颗 ROM 面积 | 约 79 mm² |
| 单颗近似尺寸 | 8.9 × 8.9 mm |
| ROM 合计面积 | 约 316 mm² |
| 14nm Compute Die | 约 410 mm² |
| 20nm Compute Die | 约 530 mm² |


从投影面积来看，四颗 ROM Tile 有机会在一层内完成集成，实际布局还需要考虑 Bonding Keep-out、裸片间距、供电和散热。

每颗 ROM Tile 需要多大带宽？

假设四颗 Tile 访问负载均衡：


| 模型推理速度 | ROM 总有效带宽 | 单颗 ROM Tile 带宽 |
| --- | --- | --- |
| 30 Token/s | 35.3 GB/s | 8.8 GB/s |
| 50 Token/s | 58.8 GB/s | 14.7 GB/s |
| 100 Token/s | 117.5 GB/s | 29.4 GB/s |
| 200 Token/s | 235.0 GB/s | 58.8 GB/s |
| 500 Token/s | 587.6 GB/s | 146.9 GB/s |


例如每颗 ROM Tile 提供 1,024 bit 的并行数据接口，工作频率为 500 MHz，单边沿传输：

𝐵
𝑊
=
1024
×
500
𝑀
𝐻
𝑧
8
BW=
8
1024×500MHz
	​

=
64
 
𝐺
𝐵
/
𝑠
=64 GB/s

四颗合计 256 GB/s 理论带宽。

这意味着，针对 100 Token/s 的产品目标，接口本身有较充足的设计空间。真正需要验证的是 ROM 内部 Banking、Sense Amplifier 的吞吐、访问冲突和每 bit 能耗。

八、这一架构还可以大幅降低外部 DRAM 的要求

假设采用 128-bit LPDDR5-6400：

𝐵
𝑊
𝑝
𝑒
𝑎
𝑘
=
102.4
 
𝐺
𝐵
/
𝑠
BW
peak
	​

=102.4 GB/s

按照 70% 有效带宽估算：

𝐵
𝑊
𝑒
𝑓
𝑓
𝑒
𝑐
𝑡
𝑖
𝑣
𝑒
=
71.68
 
𝐺
𝐵
/
𝑠
BW
effective
	​

=71.68 GB/s

对于 Qwen4-35B-A3B 的单路 Decode：


| 方案 | 每 Token 片外权重读取量 | 权重带宽决定的理论速度上限 |
| --- | --- | --- |
| 全部权重放在 LPDDR | 1.694 GB | 42 Token/s |
| 固定 2.3B 权重使用 ROM | 0.519 GB | 138 Token/s |
| ROM + 25% 专家读取缓存命中 | 0.389 GB | 184 Token/s |
| ROM + 50% 专家读取缓存命中 | 0.260 GB | 276 Token/s |


这里的 25% 和 50% 是缓存命中率情景分析，需要真实机器人任务的路由轨迹验证。表中的速度也未扣除 KV、视觉输入、LoRA 等其他数据流量。

但可以看到，这种架构有机会在相同 DRAM 带宽条件下，将 Decode 阶段的权重带宽上限提高约 3.26 倍。

更重要的是，第一代产品不必依赖特别激进的 DRAM Stacking 技术。

九、20nm 和 14nm，究竟应该选择哪一个？

按照我们的创业方向，我会这样选择。


| 评价维度 | 20nm Planar | 14nm FinFET |
| --- | --- | --- |
| 实现 Qwen4 计算底片 | 可行 | 可行 |
| 计算底片面积目标 | 450–600 mm² | 350–500 mm² |
| 128 MiB SRAM | 124–158 mm² | 98–125 mm² |
| 256 MiB SRAM | 248–316 mm² | 196–250 mm² |
| 低电压和能效潜力 | 一般 | 更好 |
| 高密度 SRAM | 可满足 | 更有优势 |
| 先进封装适配 | 需确认 | 需确认 |
| 片外存储 PHY | 取决于可用 IP | 取决于可用 IP |
| 适合第一代量产产品 | 备选 | 优先 |


对于 ROM Die，则不需要强制采用与计算底片相同的工艺。

它应该独立根据以下指标选型：

每平方毫米有效 ROM 容量。
每次读取的能耗。
单位面积可持续读取带宽。
Mask 更新成本和周期。
晶圆测试和冗余修复能力。
与计算底片的 Bonding 兼容性。

甚至完全有可能采用 14nm FinFET 计算底片，配合专门优化的 28nm 或 40nm 高密度 ROM 工艺。

实际选择需要取得对应代工厂的 ROM Compiler、测试宏和报价，尤其不能用逻辑节点名称直接替代 ROM 密度数据。

十、我认为这将重新定义我们的产品路线

之前我们讨论的技术路线，核心是用 Mask ROM 替代大模型权重所需要的 RAM，并通过 Loop Transformer 提高每一个 ROM bit 所承载的模型能力。

Qwen4 给了我们进一步优化的机会。

第一代：部分权重硬化的具身智能处理器

| 指标 | 第一代产品建议目标 |
| --- | --- |
| 目标模型 | Qwen4-35B-A3B 及其蒸馏版本 |
| Compute Die | 14nm FinFET |
| Compute Die 面积 | 约 400–500 mm² |
| ROM | 4 × 80 mm² 级别独立 Tile |
| 硬化权重 | 约 2.3B |
| 可更新专家权重 | 约 32.2B |
| SRAM | 128–256 MiB |
| LPDDR | 24–32 GB，取决于量化与系统开销 |
| Flash | 64–256 GB |
| Decode 设计验证目标 | 50–100 Token/s |
| 系统功耗目标 | 25–45 W |
| 主要市场 | 人形机器人、移动机器人、具身智能终端 |


功耗和推理速度是产品设计目标，需要通过 RTL、存储宏功耗模型、封装互连和 FPGA 工作负载验证后才能确认。

第二代：Model–Kernel–Hardware Co-design

进一步针对 ROM 面积成本重新训练模型：

将通用推理能力集中在高频共享骨干。
将特定知识和技能迁移到可更新的 MoE Expert。
使用 Looped Transformer 提高共享骨干的计算深度。
使用不同循环对应的 LoRA 实现动态行为变化。
将大规模事实知识迁移到 N-gram Memory 和 RAG 数据库。
根据机器人实际任务的专家路由分布，重新设计 Expert 数量、大小和分组。
每年通过 ROM Mask 更新发布新一代骨干，保持计算底片和封装接口兼容。

这个方向可以同时解决全权重硬化的面积成本、模型快速迭代和知识截止日期三个问题。

最终判断

| 需要验证的问题 | 我的判断 |
| --- | --- |
| 20nm、800 mm² 能否实现 Qwen4-35B 计算 Tile？ | 可以，面积充足 |
| 14nm、800 mm² 能否实现？ | 可以，有进一步缩小面积的空间 |
| 800 mm² 能否同时放下全部 35B W4 Mask ROM？ | 常规平面 ROM 工艺下不具备足够密度 |
| 是否需要 SRAM Stacking？ | 第一代采用 128–256 MiB 可以不需要 |
| 是否需要 DRAM Stacking？ | 部分权重硬化方案下可以先采用 LPDDR |
| 是否可以独立 Bonding 多颗 ROM Tile？ | 可以，拓扑上非常适合 |
| 是否必须硬化全部 35B 参数？ | 没有必要 |
| 第一代最值得验证的硬化规模 | 约 2.3B 高频共享权重 |


我现在更看好一个约 400–500 mm² 的 14nm Compute Die，配合四颗约 80 mm² 的独立 Mask ROM Tile，再连接常规 LPDDR 的产品架构。

它保留了 Taalas 最重要的物理优势，即让高频使用的权重与计算单元紧密耦合。同时利用 MoE 的稀疏性，将超过 90% 的主干参数保留在可更新存储中。

对于一家强项是模型和硬件 Co-design 的创业公司，真正值得建立的技术壁垒，正是如何训练一个模型，使每平方毫米不可更新的硅面积，产生最大的持续推理能力和片外带宽节省。

---

## Turn 48

### User *(Msg #96)*

按照这个方案估算一下成本，14nm 400平方毫米的计算底片，4颗80平方毫米的ROM tile，加上bonding、封装和LPDDR，和Jetson、地瓜机器人比有竞争力吗

### ChatGPT *(Msg #97)*

我的测算结果是，14nm、400 mm² 计算底片，搭配四颗 80 mm² Mask ROM Tile，采用独立 Die-to-Wafer Hybrid Bonding，再配置 32GB LPDDR，这个方案在成本上具备与 Jetson AGX Orin、地瓜 RDK S600 竞争的基础。

而且有一个值得重新认识的地方。400 mm² 的计算底片和 320 mm² 的 ROM 看起来非常昂贵，实际测算下来，在当前存储器市场价格下，整个模组最大的成本来自 LPDDR。

按照 2026 年 12 月的存储器市场价格、成熟量产良率以及 10 万套累计出货规模进行测算：


| 核心指标 | 基准估算 |
| --- | --- |
| 14nm 计算底片 | $55 |
| 4 颗 Mask ROM Tile | $19 |
| Hybrid Bonding、封装、测试及良率损耗 | $78 |
| 完整封装芯片成本 | $152，约 1,019 元 |
| 32GB LPDDR5X | $456 |
| 128GB UFS | $34 |
| PCB、电源、组装、主控等 | $90 |
| 完整模组制造成本 | 约 4,958 元 |
| 建议含税销售价格 | 9,999 元 |
| 制造毛利率 | 44.0% |


我也做了一个可以修改参数、自动重新计算的 Excel 成本模型，后续可以直接用 Foundry、长电和内存供应商的实际报价替换。

下面展开整个论证过程。

一、竞争对手目前卖多少钱？

先看我们要进入的市场。

2026 年存储器价格的大幅上涨，已经显著改变了端侧 AI 计算平台的价格体系。

根据 NVIDIA 最新的官方 Jetson FAQ，千片以上的量产模组建议价格已经调整至以下水平。
NVIDIA Developer

按照 2026 年 12 月 18 日美元兑人民币中间价 6.7060 折算。
chinamoney.com.cn


| 产品 | 内存 | 官方千片以上建议价 | 折合人民币 |
| --- | --- | --- | --- |
| Jetson Orin NX | 8GB | $649 | 4,352 元 |
| Jetson Orin NX | 16GB | $999 | 6,699 元 |
| Jetson AGX Orin | 32GB | $1,799 | 12,064 元 |
| Jetson AGX Orin | 64GB | $2,999 | 20,111 元 |
| Jetson Thor T4000 | 64GB | $2,999 | 20,111 元 |
| Jetson Thor T5000 | 128GB | $4,999 | 33,523 元 |


国内中电港目前对 Jetson AGX Orin 32GB 模组的含税挂牌价为 14,199 元。
iceasy.com

地瓜机器人的产品也值得特别关注。S600 已经进入我们希望竞争的高端具身智能市场。


| 产品 | 内存 | AI 算力 | 国内公开渠道价格 |
| --- | --- | --- | --- |
| 地瓜 RDK S100P | 24GB | 128 TOPS | 6,299 元 |
| 地瓜 RDK S600 | 32GB | 560 TOPS | 13,999 元 |
| 地瓜 RDK S600 | 64GB | 560 TOPS | 19,999 元 |


地瓜的价格来自开发套件公开渠道。S600 配备 256-bit LPDDR5、204.8 GB/s 内存带宽、18 核 Cortex-A78AE CPU 和 6 核 Cortex-R52+ MCU，已经是完整的机器人计算平台。
waveshare.net
+3

因此，我们有三个不同的竞争价位。


| 市场 | 客户预算 | 典型竞争对手 |
| --- | --- | --- |
| 中端机器人 | 4,000–7,000 元 | Orin NX、S100P |
| 高端具身智能 | 10,000–15,000 元 | AGX Orin 32GB、S600 32GB |
| 高端人形机器人及世界模型 | 20,000–35,000 元 | AGX Orin 64GB、Thor |


我们的第一代产品应该直接进入第二个市场。

二、14nm 400 mm² 计算底片成本
2.1 晶圆价格

公开的半导体制造成本研究曾经给出以下 300mm 晶圆代工销售价格。


| 工艺 | 历史公开晶圆价格 |
| --- | --- |
| 65nm | $1,937 |
| 28nm | $2,891 |
| 16nm | $3,984 |
| 7nm | 约 $9,000 级别 |
| 5nm | $16,988 |


其中 28nm 和 16nm 的数据可以作为成熟工艺成本量级的参考。
mdpi.com

考虑国内 14nm FinFET 产能、初期采购规模、工艺选项以及议价能力，我在成本模型中采用如下预算：


| 情景 | 14nm 晶圆价格 |
| --- | --- |
| 优化后量产 | $4,200 |
| 基准预算 | $5,000 |
| 较高成本 | $6,000 |


这些是用于产品规划的采购假设，尚未取得中芯国际或其他 Foundry 针对本项目的正式报价。

2.2 一片晶圆可以切多少颗计算底片？

采用标准的晶圆毛粒数近似公式：

𝑁
≈
𝜋
(
𝐷
/
2
)
2
𝐴
−
𝜋
𝐷
2
𝐴
N≈
A
π(D/2)
2
	​

−
2A
	​

πD
	​


其中：

晶圆直径为 300 mm。
单边排除区域为 3 mm。
有效晶圆直径为 294 mm。
单颗 Die 面积为 400 mm²。

得到：

𝑁
≈
137
N≈137

即一片晶圆大约可以获得 137 颗未筛选的计算底片。

2.3 良率对成本的影响

按照每片晶圆 5,000 美元计算。


| 计算底片良率 | 每片晶圆合格 Die | 单颗制造成本 |
| --- | --- | --- |
| 40% | 54.8 | $91.2 |
| 50% | 68.5 | $73.0 |
| 60% | 82.2 | $60.8 |
| 70% | 95.9 | $52.1 |
| 80% | 109.6 | $45.6 |
| 90% | 123.3 | $40.6 |


再加入约 3 美元每颗的晶圆测试及筛选预算。

𝐶
𝐶
𝑜
𝑚
𝑝
𝑢
𝑡
𝑒
=
5000
137
×
0.7
+
3
C
Compute
	​

=
137×0.7
5000
	​

+3
=
$
55.14
=
$55.14
	​


折合人民币约 370 元。

70% 的良率是工程假设。按照简单 Poisson 模型，它对应的有效致命缺陷密度约为 0.089 defects/cm²，实际还要考虑 SRAM 修复、参数良率、频率分档等因素。

这里已经可以得出第一个结论。

对于一颗最终售价接近万元的机器人推理模组，400 mm² 的 14nm 计算底片本身并不会构成不可承受的成本。

甚至良率从 70% 下降至 50%，单颗裸片成本也只是增加约 140 元。

三、四颗 80 mm² Mask ROM Tile 的成本

延续我们前面讨论的结构，每颗 ROM Tile 独立制造、独立测试、分别 Bonding。

计算底片采用 14nm，ROM 可以独立选择具备高密度 Mask ROM 器件的成熟工艺。

这里暂按 300mm 晶圆、单片 3,000 美元预算。

3.1 ROM 的晶圆利用率

| 指标 | 计算底片 | 单颗 ROM Tile |
| --- | --- | --- |
| Die 面积 | 400 mm² | 80 mm² |
| 每片晶圆毛粒数 | 137 | 775 |
| 晶圆价格 | $5,000 | $3,000 |
| 假设良率 | 70% | 90% |
| 每片晶圆合格 Die | 95.9 | 697.5 |
| 单颗制造成本 | $52.14 | $4.30 |
| 测试筛选成本 | $3.00 | $0.50 |
| 合格裸片成本 | $55.14 | $4.80 |


四颗 ROM Tile 合计：

𝐶
𝑅
𝑂
𝑀
=
4
×
4.80
C
ROM
	​

=4×4.80
=
$
19.20
=
$19.20
	​


约人民币 129 元。

这也是独立 ROM Tile 方案的经济价值之一。

我们可以分别筛选合格的 ROM，再与合格计算底片组合。ROM 制造阶段的缺陷不会直接报废一颗昂贵的计算底片。

3.2 ROM 良率不一定需要非常高

在相同晶圆价格下：


| ROM 良率 | 四颗 ROM 总成本 |
| --- | --- |
| 60% | $27.81 |
| 70% | $24.12 |
| 80% | $21.35 |
| 90% | $19.20 |
| 95% | $18.30 |


因此，你之前提出的 用额外 ROM 容量换 Redundancy 的思路是有价值的。

可以考虑：

Spare Row / Spare Column。
冗余 ROM Bank。
ECC。
Block Remapping。
对模型质量影响较小的权重错误进行容错训练。
在模型蒸馏与量化阶段引入制造缺陷模拟。

其中前四项属于存储器容错技术，后两项才是模型和硬件 Co-design 团队能够进一步建立差异化的地方。

3.3 但需要首先确认 ROM 密度

这是整个成本模型成立的首要技术条件。

如果四颗 ROM 存储约 2.3B 高频参数，采用 W4 和分组 Scale：

2.3
𝐵
×
4.125
=
9.4875
 
𝐺
𝑏
𝑖
𝑡
2.3B×4.125=9.4875 Gbit

四颗 ROM 的总面积为 320 mm²。

所需净有效密度为：

9487.5
320
=
29.65
 
𝑀
𝑏
𝑖
𝑡
/
𝑚
𝑚
2
320
9487.5
	​

=
29.65 Mbit/mm
2
	​


如果预留 10% 容量供冗余、ECC 等使用：

𝐷
𝑅
𝑂
𝑀
=
29.65
0.9
=
32.94
 
𝑀
𝑏
𝑖
𝑡
/
𝑚
𝑚
2
D
ROM
	​

=
0.9
29.65
	​

=
32.94 Mbit/mm
2
	​


注意，这个密度必须按包含外围电路的整颗 ROM 面积计算。

我们向 ROM 工艺供应商提出的第一项指标，应该是每平方毫米至少实现 33 Mbit 的宏级存储密度，同时满足持续读取带宽。

如果只能做到 20 Mbit/mm²，就需要约 527 mm² 的 ROM 面积，单层贴合在 400 mm² 底片上的架构便需要调整。

这项验证比进一步压低几百美元的晶圆价格更重要。

四、Hybrid Bonding 和先进封装的成本

这部分是供应链询价中最需要重点验证的一项。

我们的架构与传统 HBM 存在明显区别。


| 特征 | HBM | 我们的 ROM Tile |
| --- | --- | --- |
| 垂直堆叠 | 多层 DRAM | 单层多个独立 ROM |
| Die 之间连接 | 需要垂直贯穿互连 | ROM 之间无需直接互连 |
| 数据方向 | 双向读写 | 以读取为主 |
| 刷新 | 需要 | 无需刷新 |
| 一致性管理 | 动态存储管理 | 固定权重 |
| 测试 | 多层堆叠测试 | 可分别筛选 |
| 工艺组合 | DRAM + Logic | Mask ROM + Logic |


采用 Die-to-Wafer，可以先筛选 Known Good Die，再进行键合，这是减少异构集成报废成本的重要方法。
Advanced Packaging Part 5

不过，底片的供电、外部 I/O 引出、减薄、键合面制备和散热设计仍需要完整解决。

4.1 基准封装预算

我采用如下成本假设。公开资料不足以获得长电针对这种定制结构的实际每颗加工报价，因此将其作为可修改的预算项。


| 工序 | 单套预算 |
| --- | --- |
| 晶圆减薄、表面处理、互连引出及退火 | $12 |
| ROM Tile 0 Bonding | $5 |
| ROM Tile 1 Bonding | $5 |
| ROM Tile 2 Bonding | $5 |
| ROM Tile 3 Bonding | $5 |
| 有机基板、FCBGA、封装组装、散热盖 | $28 |
| 最终测试 | $8 |
| 直接工序成本 | $68 |

4.2 四次 Bonding 的复合良率

假设每颗 ROM 的单次键合成功率为 
𝑌
𝑏
Y
b
	​

，四颗独立贴合的整组成功率为：

𝑌
𝑠
𝑡
𝑎
𝑐
𝑘
=
𝑌
𝑏
4
Y
stack
	​

=Y
b
4
	​


| 单次 Bonding 良率 | 四颗全部成功率 | 最终合格封装芯片成本 |
| --- | --- | --- |
| 90% | 65.61% | $202 |
| 95% | 81.45% | $170 |
| 97% | 88.53% | $159 |
| 98% | 92.24% | $154 |
| 98.5% | 94.13% | $152 |
| 99% | 96.06% | $150 |
| 99.5% | 98.01% | $147 |


假设键合失败的整组报废，随后终封及终测通过率为 98%。

最终成本公式：

𝐶
𝑐
ℎ
𝑖
𝑝
=
𝐶
𝑐
𝑜
𝑚
𝑝
𝑢
𝑡
𝑒
+
𝐶
𝑅
𝑂
𝑀
+
𝐶
𝑏
𝑜
𝑛
𝑑
𝑌
𝑏
4
+
𝐶
𝑝
𝑎
𝑐
𝑘
𝑎
𝑔
𝑒
+
𝐶
𝑡
𝑒
𝑠
𝑡
𝑌
𝑓
𝑖
𝑛
𝑎
𝑙
C
chip
	​

=
Y
final
	​

Y
b
4
	​

C
compute
	​

+C
ROM
	​

+C
bond
	​

	​

+C
package
	​

+C
test
	​

	​


代入基准参数：

𝐶
𝑐
ℎ
𝑖
𝑝
=
55.14
+
19.20
+
32
0.985
4
+
36
0.98
C
chip
	​

=
0.98
0.985
4
55.14+19.20+32
	​

+36
	​

=
$
152.01
=
$152.01
	​


约人民币 1,019 元。

从经济性看，这项结果很有意思。

即使四颗 ROM 的单次键合良率只有 95%，完整芯片成本也只是从约 1,019 元增加到 1,140 元。

这么大的计算底片并没有让封装良率成为绝对的成本障碍。

4.3 三种制造情景

为了避免一个单点假设主导整个结论，我同时改变晶圆价格、裸片良率、贴合费用及封装良率。


| 参数 | 优化量产 | 基准量产 | 高成本情景 |
| --- | --- | --- | --- |
| 计算晶圆 | $4,200 | $5,000 | $6,000 |
| 计算裸片良率 | 80% | 70% | 60% |
| ROM 晶圆 | $2,500 | $3,000 | $3,800 |
| ROM 良率 | 95% | 90% | 85% |
| 单颗 Bonding | $3 | $5 | $9 |
| 单次 Bonding 良率 | 99.5% | 98.5% | 97% |
| 终封及测试良率 | 99% | 98% | 96% |
| 封装芯片成本 | $106 | $152 | $232 |
| 人民币 | 708 元 | 1,019 元 | 1,559 元 |


所以，我会将第一代封装芯片的目标制造成本设为 1,000 元左右，将约 1,500 元作为供应链早期评估中需要检验的高成本情景。

五、最大的成本来自 LPDDR

这次调研中，最值得注意的是 2026 年内存价格。

根据 CFM 闪存市场 2026 年 12 月 15 日的公开报价：


| LPDDR5X 颗粒容量 | 对应字节容量 | 市场参考价格 |
| --- | --- | --- |
| 32Gb | 4GB | $61 |
| 48Gb | 6GB | $88 |
| 64Gb | 8GB | $114 |
| 96Gb | 12GB | $175 |
| 128Gb | 16GB | $235 |


来源为 CFM 最新一周 LPDDR5X 报价。
chinaflashmarket.com

按这些价格进行容量等价折算：


| LPDDR 容量 | 采购成本估算 | 人民币 |
| --- | --- | --- |
| 8GB | $114 | 764 元 |
| 16GB | $228 | 1,529 元 |
| 24GB | $350 | 2,347 元 |
| 32GB | $456 | 3,058 元 |
| 48GB | $700 | 4,694 元 |
| 64GB | $912 | 6,116 元 |


实际采购还要匹配颗粒位宽、封装、控制器、速率及工业温度要求。这里使用公开 LPDDR5X 价格作为采购基准，最终量产合约价可能不同。

另外，128GB UFS 3.1 的同期合约参考价格为 34 美元。
chinaflashmarket.com

这意味着：

一套 32GB LPDDR 的市场成本，已经相当于三颗包含 400 mm² 计算底片、320 mm² ROM 和先进封装的完整推理芯片。

这对我们的技术路线有非常深刻的影响。

过去我们主要关注用 Mask ROM 节省带宽和功耗。现在，减少 LPDDR 容量本身已经成为极具价值的商业目标。

六、完整模组 BOM

为了与 Jetson 和地瓜机器人进行相对公平的比较，需要将计算芯片补齐到可供机器人厂商使用的计算模组。

考虑到之前设计的 Compute Tile 尚未明确集成完整应用处理器、ISP 和实时 MCU，这里额外预留主控与接口成本。


| BOM 项目 | 美元 | 人民币 | 成本占比约 |
| --- | --- | --- | --- |
| 14nm 计算底片 | $55.14 | 370 元 | 7.5% |
| 四颗 ROM Tile | $19.20 | 129 元 | 2.6% |
| Hybrid Bonding | $32.00 | 215 元 | 4.3% |
| 基板、封装和终测 | $36.00 | 241 元 | 4.9% |
| 键合及终封损耗 | $9.67 | 65 元 | 1.3% |
| 32GB LPDDR5X | $456.00 | 3,058 元 | 61.7% |
| 128GB UFS | $34.00 | 228 元 | 4.6% |
| PCB、PMIC、连接器、组装测试 | $40.00 | 268 元 | 5.4% |
| 主控、相机接口及实时控制配套预留 | $50.00 | 335 元 | 6.8% |
| 板级成品良率损耗 | $7.39 | 50 元 | 1.0% |
| 合计 | $739.40 | 4,958 元 | 100% |


这里的 50 美元主控预留属于架构预算，尚未证明能够提供与 Jetson 或 S600 等价的 CPU、ISP 和实时控制功能。未包含客户专用载板、外壳、完整散热系统。

如果客户已经拥有自己的机器人主控，我们只提供推理加速模组，则制造成本可以降低至约 4,620 元。

不同内存配置的完整成本

| 配置 | 模组制造成本 | 实现 35% 毛利所需含税售价 |
| --- | --- | --- |
| 8GB | 约 2,642 元 | 约 4,593 元 |
| 16GB | 约 3,414 元 | 约 5,935 元 |
| 24GB | 约 4,240 元 | 约 7,372 元 |
| 32GB | 约 4,958 元 | 约 8,620 元 |
| 48GB | 约 6,611 元 | 约 11,494 元 |
| 64GB | 约 8,047 元 | 约 13,990 元 |


该表只比较物料成本。不同容量能够运行的模型、动态专家规模和上下文长度需要分别验证。

七、和 Jetson、地瓜机器人对比，是否具有价格竞争力？

假设我们把第一代 32GB 产品的含税销售价格定在 9,999 元。

按照一般货物 13% 增值税口径计算制造毛利。
shanghai.chinatax.gov.cn

𝑅
𝑒
𝑣
𝑒
𝑛
𝑢
𝑒
𝑛
𝑒
𝑡
=
9999
1.13
=
8849
Revenue
net
	​

=
1.13
9999
	​

=8849
𝐺
𝑟
𝑜
𝑠
𝑠
 
𝑀
𝑎
𝑟
𝑔
𝑖
𝑛
=
8849
−
4958
8849
Gross Margin=
8849
8849−4958
	​

=
44.0
%
=
44.0%
	​

7.1 产品售价与毛利率

| 含税售价 | 未税销售收入 | 单套制造毛利 | 制造毛利率 |
| --- | --- | --- | --- |
| 6,999 元 | 6,194 元 | 1,235 元 | 19.9% |
| 7,999 元 | 7,079 元 | 2,120 元 | 30.0% |
| 8,999 元 | 7,964 元 | 3,005 元 | 37.7% |
| 9,999 元 | 8,849 元 | 3,890 元 | 44.0% |
| 10,999 元 | 9,734 元 | 4,775 元 | 49.1% |
| 11,999 元 | 10,619 元 | 5,660 元 | 53.3% |


这是直接销售情况下的制造毛利，尚未扣除研发、软件维护、渠道、售后和运营费用。

7.2 竞争定位

| 指标 | 我们的 ROM LPU | Jetson AGX Orin 32GB | 地瓜 S600 32GB |
| --- | --- | --- | --- |
| LPDDR | 32GB | 32GB | 32GB |
| 额外固定权重存储 | 约 1.19GB ROM | — | — |
| 外部内存位宽 | 128-bit 设计目标 | 256-bit | 256-bit |
| 外部内存带宽 | 102.4 GB/s 设计目标 | 204.8 GB/s | 204.8 GB/s |
| 本地 ROM 带宽 | 256 GB/s 理论设计值 | — | — |
| 片上 SRAM | 128 MiB 设计目标 | 架构不同 | 架构不同 |
| 核心架构 | 模型专用推理 | GPU + DLA | BPU |
| 国内对比价格 | 9,999 元目标 | 14,199 元模组 | 13,999 元开发套件 |
| 价格差额 | — | 4,200 元 | 4,000 元 |


Jetson 和 S600 的内存带宽来自厂商公开规格。ROM 带宽只服务于固定权重，不能将它与 LPDDR 带宽简单相加作为通用内存带宽。
NVIDIA
+1

相对于 Jetson AGX Orin 32GB：

比国内渠道模组挂牌价低约 29.6%。
按未税收入与 NVIDIA 千片以上官方建议价对比，低约 26.7%。
在这个价格下仍可以维持约 44% 制造毛利率。

相对于地瓜 S600，我们有 4,000 元的公开价格空间，但这部分还要覆盖开发套件与模组的功能差异，以及地瓜向大型机器人客户提供的采购折扣。

实际与两家厂商竞争时，我会设置一个明确的商业判断门槛。

假设机器人厂商要求新平台至少便宜 20%，以补偿软件迁移和供应商切换的成本，那么：

𝑃
𝑐
𝑜
𝑚
𝑝
𝑒
𝑡
𝑖
𝑡
𝑜
𝑟
≥
9999
0.8
P
competitor
	​

≥
0.8
9999
	​

=
12
,
499
 元
=
12,499 元
	​


只要同等交付范围下，竞争对手的实际采购价格仍高于 12,499 元，我们的 9,999 元报价就具备至少 20% 的价格优势。

如果大型客户能以 9,000–10,000 元采购到 S600 量产模组，单纯依靠价格就很难打动客户。

八、必须进一步回答一个问题：花钱做 ROM，究竟值不值得？

这是我认为投资人最有可能提出的质疑。

假设同样采用 400 mm² 的计算底片，取消四颗 ROM 和 Hybrid Bonding，保留相同的封装和终测成本。

𝐶
𝑤
𝑖
𝑡
ℎ
𝑜
𝑢
𝑡
𝑅
𝑂
𝑀
=
55.14
+
28
+
8
0.98
C
withoutROM
	​

=
0.98
55.14+28+8
	​

=
$
93.00
=$93.00

而我们的 ROM 方案为：

𝐶
𝑤
𝑖
𝑡
ℎ
𝑅
𝑂
𝑀
=
$
152.01
C
withROM
	​

=$152.01

也就是说，增加四颗 Mask ROM 和 Hybrid Bonding，完整模组的额外制造成本约为：

400
 元
400 元
	​


这是一个非常重要的数字。

我们花额外的 400 元，可以获得什么？

按照前面的 Qwen4 模型分解，32.21B 路由专家每次只激活约 1.007B 参数，约 2.3B 高频共享权重能够使用本地 ROM。Qwen4 官方公布的 40 层、256 个专家、每次激活 8 个路由专家和 1 个共享专家的结构支持这一计算。
Hugging Face


| 指标 | 普通 LPDDR 权重方案 | 部分 ROM 硬化方案 |
| --- | --- | --- |
| 每 Token 片外权重读取量 | 1.694 GB | 0.519 GB |
| 50 Token/s 权重带宽 | 84.7 GB/s | 26.0 GB/s |
| 100 Token/s 权重带宽 | 169.4 GB/s | 51.9 GB/s |
| 200 Token/s 权重带宽 | 338.9 GB/s | 103.8 GB/s |
| 片外权重流量下降 | — | 69.3% |


假设外部 DRAM 有效带宽利用率为 70%，只计算权重流量：


| 架构 | 物理带宽 | 权重带宽限制下的 Decode 理论上限 |
| --- | --- | --- |
| 普通 128-bit LPDDR5 | 102.4 GB/s | 42 Token/s |
| 普通 256-bit LPDDR5 | 204.8 GB/s | 85 Token/s |
| ROM + 128-bit LPDDR5 | 102.4 GB/s | 138 Token/s |
| ROM + 256-bit LPDDR5 | 204.8 GB/s | 276 Token/s |


这是同一模型、同一量化方式下的理想权重带宽上限，不代表 Jetson、地瓜或者我们芯片的实测推理速度。

但它揭示了一个有商业意义的差异。

额外增加约 400 元的 ROM 成本，有机会使 128-bit 内存系统在特定模型 Decode 上超过传统 256-bit 内存系统。

同时还可以减少：

LPDDR PHY 的数量。
内存控制器复杂度。
封装基板的信号数量。
PCB 高速布线压力。
DRAM 数据搬运功耗。

这些潜在收益尚未计入前面的成本节省。

九、真正颠覆性的商业路线是进一步降低 LPDDR 容量

现在重新审视我们的第一代方案。

当前的部分权重硬化已经能够将权重读取带宽降低约 69%，但只减少了约 1.19GB 的动态权重存储需求。

这意味着，我们还有更重要的模型优化工作要做。

Qwen4 额外包含约 20.5B 的 N-gram Embedding，每个 Token 只需要访问其中 16 行。它极其适合将容量与访问带宽进行分离设计。
huggingface.co

可以将其放在 Flash 或 UFS，配备专用的 SRAM Cache 和确定性查表引擎，进一步优化随机读取延迟。

同时，对 32.2B 动态专家进行模型协同设计。

我认为创业团队应该重点研究以下四个方向。

1. Looped Transformer 共享骨干

在约 2.3B 的固定 ROM 骨干上增加循环深度，用更多计算换取更少的独立权重。

2. 压缩动态专家的数量和精度

通过蒸馏、专家合并、低秩分解、2-bit/3-bit 混合量化，减少动态权重存储。

3. 将知识存储迁移到 Flash

结合 Qwen4 的 N-gram Embedding、RAG 和可更新知识库，使大规模事实知识不必长期占用 LPDDR。

4. 利用机器人场景的专家局部性

机器人执行连续操作时，视觉环境、任务目标和行为模式具有时间连续性。

如果实测路由轨迹显示专家选择也具有较高的时间相关性，就可以针对任务预加载专家，进一步减少内存容量和带宽需求。

这些技术优化能产生多大的经济价值？

| 优化结果 | 单套制造成本下降 | 年出货 10 万套的成本节省 |
| --- | --- | --- |
| 计算底片从 400 mm² 缩至 300 mm² | 数百元以内 | 千万元级 |
| 取消全部 ROM 和 Bonding | 约 400 元 | 约 4,000 万元 |
| LPDDR 从 32GB 降到 24GB | 约 718 元 | 约 7,180 万元 |
| LPDDR 从 32GB 降到 16GB | 约 1,544 元 | 约 1.54 亿元 |
| LPDDR 从 32GB 降到 8GB | 约 2,317 元 | 约 2.32 亿元 |


这里按照当前公开内存价格计算。16GB 和 8GB 版本需要经过模型重新设计，原始 Qwen4 的 32.2B 路由专家仅 W4 权重就需要约 16.61GB，无法直接常驻 16GB LPDDR。

这也是我为什么越来越认为，这家公司的核心竞争力应该是 Model–Kernel–Hardware Co-design。

如果模型团队能够在保持原有机器人任务成功率的前提下，将动态内存需求从 32GB 降低至 16GB，它创造的单机商业价值，将超过进一步优化整颗先进封装芯片的制造成本。

十、创业公司还需要考虑一次性研发投入

单颗芯片制造成本不能完全反映创业公司的真实经济性。

14nm 的 ASIC、存储器 IP、Mask、先进封装开发、EDA、验证和软件工具链都需要前期投入。

我用 3 亿元人民币 作为第一代产品的项目投资情景，包含计算底片、ROM、首版掩模、封装开发和软件研发。这个数字是商业规划假设，具体预算需要结合团队现有 IP、人员投入以及流片次数重新核算。

以 9,999 元含税售价测算：


| 累计出货量 | 每套分摊一次性研发费用 | 每套制造及研发分摊成本 | 每套扣除研发分摊后余额 |
| --- | --- | --- | --- |
| 1 万套 | 30,000 元 | 34,958 元 | -26,110 元 |
| 3 万套 | 10,000 元 | 14,958 元 | -6,110 元 |
| 5 万套 | 6,000 元 | 10,958 元 | -2,110 元 |
| 10 万套 | 3,000 元 | 7,958 元 | 890 元 |
| 20 万套 | 1,500 元 | 6,458 元 | 2,390 元 |
| 30 万套 | 1,000 元 | 5,958 元 | 2,890 元 |
| 100 万套 | 300 元 | 5,258 元 | 3,590 元 |


按照单套制造毛利约 3,890 元：

𝑁
𝑟
𝑒
𝑐
𝑜
𝑣
𝑒
𝑟
𝑦
=
300
,
000
,
000
3890
N
recovery
	​

=
3890
300,000,000
	​

=
77
,
117
 套
=
77,117 套
	​


需要大约 7.7 万套累计销量覆盖首次研发投入，尚未计入持续运营费用。

如果首次研发投入发生变化：


| 一次性投入 | 覆盖投入所需累计出货量 |
| --- | --- |
| 1 亿元 | 2.57 万套 |
| 2 亿元 | 5.14 万套 |
| 3 亿元 | 7.71 万套 |
| 5 亿元 | 12.85 万套 |
| 7 亿元 | 17.99 万套 |


这就解释了为什么我们之前讨论的 计算底片多年复用、ROM 按年度更新 Mask 是一个非常重要的商业策略。

同一套计算底片可以支持：

第一代具身智能模型。
第二代蒸馏后的 Frontier Model。
面向不同机器人厂商的专用骨干。
面向不同任务的专家和 LoRA 软件包。

只要维持模型与计算底片之间的架构兼容性，多代产品就可以共同分摊计算芯片的开发成本。每次 ROM 更新仍需承担新的掩模、制造验证、库存管理及适配成本。

十一、我会怎样规划这家公司的第一代产品？

我不会尝试第一代就覆盖整个 Jetson 产品线。

我会选择两个明确的 SKU。


| 项目 | LPU Pro | LPU Max |
| --- | --- | --- |
| 目标市场 | 移动操作机器人、四足机器人 | 高端人形机器人 |
| 计算底片 | 14nm 400 mm² | 14nm 400 mm² |
| Mask ROM | 4 × 80 mm² | 4 × 80 mm² |
| 固定权重 | 约 2.3B | 约 2.3B |
| LPDDR | 24GB | 32GB |
| UFS | 128GB | 128GB |
| SRAM | 128 MiB | 128 MiB |
| 制造成本 | 4,240 元 | 4,958 元 |
| 建议含税售价 | 7,999 元 | 9,999 元 |
| 制造毛利率 | 40.1% | 44.0% |
| 目标功耗 | 25–35W | 35–45W |
| 目标 Decode 速度 | 50 Token/s | 100 Token/s |
| 对标产品 | S100P、Orin NX | AGX Orin、S600 |


两个产品共用计算底片和封装架构。24GB 版本需要验证 N-gram 外置、视觉模型、KV 和系统内存能否同时满足现场任务需求。性能与功耗是验证目标。

第二代再通过模型重新训练，将主流产品降低至 16GB LPDDR，进入 5,999–6,999 元市场。

十二、最终判断：我们到底有没有竞争力？

我的判断分成三个层次。

第一，芯片制造成本具有竞争力

即使采用 14nm 成熟 FinFET 工艺，400 mm² 的计算底片和 320 mm² 的独立 ROM，加上 Hybrid Bonding，基准制造成本仍然可以控制在约 1,000 元。

这一结果支持我们继续推进该技术路线。

第二，现阶段对 AGX Orin 的价格竞争力比对地瓜更明确

| 竞争产品 | 我的判断 |
| --- | --- |
| Jetson AGX Orin 32GB | 具有明显的公开价格优势 |
| Jetson AGX Orin 64GB | 有成本空间，需要对应模型容量验证 |
| Jetson Thor | 价格空间大，需要证明世界模型、VLA 等实际任务能力 |
| 地瓜 S600 | 有竞争潜力，核心取决于双方量产采购价和实际任务性能 |
| 地瓜 S100P | 当前 32GB 方案缺乏价格优势 |
| Jetson Orin NX | 需要发展 16GB 低成本版本 |

第三，最终决定胜负的是模型能力与内存成本之间的关系

Jetson 拥有 CUDA、TensorRT、Isaac 等成熟生态。地瓜拥有 BPU、具身智能工具链、实时控制和本地供应链优势。

一家创业公司单靠节省 20% 的硬件采购成本，很难让机器人厂商承担切换整个软件平台的风险。

真正有吸引力的产品目标应该是：

在万元以内、40W 以内的机器人计算模组上，让客户运行接近高端 35B 多模态模型的具身智能能力，同时具备持续学习、OTA 更新和本地实时响应能力。

并用相同机器人、相同模型任务、相同功耗预算，验证三个关键结果。

视觉输入到动作输出的 P99 延迟。
单位能耗能够完成的有效机器人任务数量。
达到相同任务成功率所需要的硬件采购成本。

这也是我认为整个项目目前最值得投入资源的地方。

每增加一颗 80 mm² ROM Tile，裸片成本只有约 32 元。每减少 8GB LPDDR，当前市场条件下却可以节省约 700–770 元。

如果我们的模型团队能够把这两者之间建立起稳定、可重复的替代关系，就有机会从根本上改变具身智能计算平台的成本结构。

ROM_Tile_Unit_Economics_CN.xlsx

---

## Turn 49

### User *(Msg #98)*

既然LPDDR这么贵，ROM这么便宜，为什么不多stack几层ROM，把32B的专家权重也全部ROM化，LPDDR只留给KV cache和LoRA，重新估算一下成本，而且jetson和地瓜能跑qwen4 35b吗

### ChatGPT *(Msg #99)*

可以，而且我认为这个方向值得认真研究。将 32B 的 MoE Expert 全部固化到多层 Mask ROM，将 LPDDR 缩减到 8GB 左右，专门服务 KV Cache、LoRA、视觉输入和动态计算，是一个架构上非常有吸引力的方案。

它能够进一步消除权重搬运，降低对高速 LPDDR 的依赖，同时让 GPU/NPU 通用计算平台面临更难追赶的能效差距。

不过，重新计算之后，我发现上一轮成本分析有一个容易产生误导的地方。

一颗 80 mm² ROM 虽然只需要约 4.8 美元，但它只能存储约 297MB 权重。按照单位存储容量计算，当前假设的平面 Mask ROM 已经比 LPDDR5X 贵，还没有计算多层堆叠费用。

这使得我们需要将研究重点进一步放在高密度 ROM 工艺、低成本堆叠和模型参数压缩三个方向上。

另外，关于竞争对手，我查到了最新的实际部署记录。Jetson 已经能够运行 Qwen4-35B-A3B，甚至 16GB 的 Orin NX 都出现了高度优化的实测结果。地瓜 S600 的官方工具链目前还没有列出这个模型。

我重新制作了一份包含多层 ROM、不同封装方式、量化精度、良率、成本临界点和竞争对手实测资料的 Excel 模型。

一、将 Qwen4 的全部 Expert ROM 化，需要堆叠多少层？

先沿用之前的设计：


| 参数 | 设计规格 |
| --- | --- |
| Compute Die | 14nm，400 mm² |
| ROM Tile | 80 mm² |
| 每层 ROM Tile 数量 | 4 |
| 每层 ROM 总面积 | 320 mm² |
| ROM 设计密度 | 33 Mbit/mm² |
| 冗余、ECC 预留 | 10% |
| 权重量化 | W4 |
| 含 Scale 的实际权重位宽 | 4.125 bit |
| 固定共享骨干 | 约 2.3B |
| Routed Experts | 32.21B |


其中 33 Mbit/mm² 是上一轮反推的 ROM 工艺目标，尚待具体存储器宏验证。

1.1 Expert 的实际容量

Qwen4 官方配置包含 40 层 Transformer，每层 256 个路由专家，Hidden Dimension 为 2,048，Expert Intermediate Dimension 为 512，每次激活 8 个路由专家和 1 个共享专家。
Hugging Face

所有路由专家的参数量为：

𝑃
𝑀
𝑜
𝐸
=
40
×
256
×
3
×
2048
×
512
P
MoE
	​

=40×256×3×2048×512
=
32
,
212
,
254
,
720
=32,212,254,720

采用 4.125 bit 量化后：

𝑆
𝑀
𝑜
𝐸
=
32.212
𝐵
×
4.125
S
MoE
	​

=32.212B×4.125
=
132.88
 
𝐺
𝑏
𝑖
𝑡
=
16.61
 
𝐺
𝐵
=
132.88 Gbit=16.61 GB
	​


加上原来准备固化的 2.3B 高频权重：


| 权重部分 | 存储容量 |
| --- | --- |
| 高频共享骨干 | 1.186 GB |
| 32.21B Routed Experts | 16.609 GB |
| 合计 | 17.795 GB |


这里依旧将输入 Embedding、额外的 N-gram Embedding、可选 MTP 和视觉编码器单独处理。

1.2 每颗 ROM 可以存多少权重？
𝑆
𝑡
𝑖
𝑙
𝑒
=
80
×
33
×
90
%
S
tile
	​

=80×33×90%
=
2376
 
𝑀
𝑏
𝑖
𝑡
=2376 Mbit

即：

297
 
𝑀
𝐵
297 MB
	​


每颗可以存储约 576M 个 W4 参数。


| 堆叠层数 | ROM 数量 | 有效容量 | 可存储参数量 |
| --- | --- | --- | --- |
| 1 | 4 | 1.188 GB | 2.30B |
| 2 | 8 | 2.376 GB | 4.61B |
| 4 | 16 | 4.752 GB | 9.22B |
| 6 | 24 | 7.128 GB | 13.82B |
| 8 | 32 | 9.504 GB | 18.43B |
| 10 | 40 | 11.880 GB | 23.04B |
| 12 | 48 | 14.256 GB | 27.65B |
| 14 | 56 | 16.632 GB | 32.26B |
| 15 | 60 | 17.820 GB | 34.56B |
| 16 | 64 | 19.008 GB | 36.86B |


所以，按照我们原来的 ROM 密度假设：

需要四组各 15 层的 ROM Stack，共计 60 颗 80 mm² 的 ROM 裸片。

其中：

第 1 层存储约 2.3B 高频共享骨干。
第 2–15 层存储全部 32.21B 路由专家。
计算底片保留原来的 400 mm² 面积。

15 层是数学上的最低值，新增专家层只有约 0.14% 的额外容量余量。如果 TSV 和额外互连占用 10% 阵列面积，总层数就会增加到 17 层。

二、15–16 层 ROM Stacking 在工程上是否可行？

从半导体封装行业现有能力来看，16 层堆叠是有明确产业先例的。

而且我查到长电科技已经披露过相关能力。

2.1 长电科技已经具备 16 层存储芯片堆叠经验

长电科技在其 ESG 报告中披露：

拥有超过 20 年的多芯片 3D 堆叠焊线封装研发和量产经验。
量产堆叠芯片最薄达到 35 μm。
已经实现 16 颗芯片堆叠及焊线键合的量产。
jcetglobal.com

Micron 也在 2026 年披露已经向客户交付 48GB、16 层 HBM4 样品。
investors.micron.com

Samsung 更早开发的 12 层 3D-TSV 技术已经涉及约 6 万个 TSV 通孔。
Samsung Global Newsroom

这些产业先例说明，15–16 层在机械厚度和封装层数上是可以实现的。长电已经量产的多层焊线技术与 HBM 式 TSV、高带宽 Hybrid Bonding 仍有明显差异，我们需要分别评估。

2.2 我们的 ROM Stack 可以比 HBM 简单很多

| 技术特征 | HBM | 我们的 ROM Stack |
| --- | --- | --- |
| 存储数据 | 动态数据 | 固定权重 |
| 读写模式 | 双向 | 只读 |
| Refresh | 需要 | 无需 |
| 写入电路 | 需要 | 无需 |
| 动态地址访问 | 通用随机访问 | 模型层及专家索引 |
| 数据一致性 | 动态维护 | 权重固定 |
| 跨层通信 | 共享垂直控制与数据通道 | 可以独立选通 |
| 访问模式 | 多应用通用 | 高度可预测、稀疏激活 |
| 带宽目标 | TB/s 级 | 专家部分约 26–104 GB/s |


我们可以利用 MoE 的特征进一步优化。

一个 Token 在每层只激活 256 个专家中的 8 个，平均激活比例为：

8
256
=
3.125
%
256
8
	​

=3.125%

因此，绝大多数 Expert ROM 在任一计算时刻都不需要工作。

这意味着可以通过以下设计降低功耗和封装难度：

每层独立电源控制。
专家 Bank 选择性激活。
共享读出总线。
不同层之间分时传输。
根据 Router 结果提前选通 ROM Bank。
将每个专家的矩阵分散到四个 Stack，保证访问并行度。

需要特别注意，你之前提出的 ROM 之间无需连接，在逻辑层面仍然成立。但多层堆叠之后，上层 ROM 的电源、地址和数据仍需要通过 TSV、侧面焊线、重布线或其他垂直通道到达计算底片。

三、我会将架构调整为四个独立的 ROM Stack

原来是四颗 ROM Tile 分别 Bonding。

现在可以进一步发展为四组独立制造、独立测试的 ROM Stack。

14nm Compute Die · 400 mm²
四组独立 ROM Stack
Stack 3
Stack 2
Stack 1
Stack 0
计算集群 0
计算集群 1
计算集群 2
计算集群 3
MoE Router 与片上互连
128 MiB SRAM
Attention / DeltaNet / LoRA
14 层 Expert ROM
1 层共享骨干 ROM
14 层 Expert ROM
1 层共享骨干 ROM
14 层 Expert ROM
1 层共享骨干 ROM
14 层 Expert ROM
1 层共享骨干 ROM
8GB LPDDR · 动态状态
128GB UFS · 知识与更新

这样设计有两个重要好处。

第一，每一组 ROM Stack 可以单独完成制造和筛选。某一组出现问题时，不需要同时报废其他三组 ROM 和计算底片。

第二，整个模型的年度更新可以集中在 ROM 产品上。计算底片继续复用，ROM Stack 更新掩模后形成下一代产品。

如果将来采用分离式封装，还可以探索整组权重模组的现场更换。

四、重新计算全部 Expert ROM 化的成本
4.1 首先计算 60 颗 ROM 的裸片成本

沿用上一版 Excel 中的制造参数。


| 项目 | 参数 |
| --- | --- |
| 计算晶圆价格 | $5,000 |
| ROM 晶圆价格 | $3,000 |
| 计算底片良率 | 70% |
| ROM 良率 | 90% |
| 计算底片合格成本 | $55.14 |
| 单颗 ROM 合格成本 | $4.80 |
| 原 ROM 数量 | 4 |
| 新 ROM 数量 | 60 |


全部 ROM 的裸片成本：

60
×
4.801
=
$
288.06
60×4.801=
$288.06
	​


其中新增的 56 颗专家 ROM 成本为：

56
×
4.801
=
$
268.86
56×4.801=
$268.86
	​


约人民币 1,803 元。

再看节省的 LPDDR 成本。

根据 2026 年 12 月 15 日 CFM 公开报价，LPDDR5X 8GB 约 114 美元，12GB 约 175 美元，4GB 约 61 美元。
chinaflashmarket.com


| 内存容量 | LPDDR 参考价格 |
| --- | --- |
| 32GB | $456 |
| 24GB | $350 |
| 16GB | $228 |
| 12GB | $175 |
| 8GB | $114 |
| 4GB | $61 |


如果将 LPDDR 从 32GB 降至 8GB：

𝑆
𝑎
𝑣
𝑖
𝑛
𝑔
𝑠
𝐷
𝑅
𝐴
𝑀
=
456
−
114
=
$
342
Savings
DRAM
	​

=456−114=$342

新增 56 颗裸片后，剩余的成本空间为：

342
−
268.86
=
$
73.14
342−268.86=
$73.14
	​


平摊到每一颗新增 ROM：

73.14
56
=
$
1.31
56
73.14
	​

=
$1.31
	​


也就是说，如果希望通过全 ROM 化降低整机制造成本，每颗新增 ROM 的堆叠、互连、筛选及额外良率损耗合计必须压到约 1.31 美元以内。

这是第一条非常有价值的供应链成本指标。

而且，稍后我们还会发现，采用 24GB 的部分 ROM 方案作为对照，成本要求会更加严格。

五、多层堆叠的三种封装方案
方案 A：60 颗 ROM 直接逐颗 Bonding

如果沿用上一版每颗 5 美元贴合费、98.5% 单次键合良率的假设，并在所有 ROM 完成贴装后才筛查整组。

则整体键合良率为：

𝑌
=
0.985
60
Y=0.985
60
=
40.38
%
=
40.38%
	​


| 单次贴合良率 | 60 次全部成功概率 |
| --- | --- |
| 95% | 4.61% |
| 97% | 16.08% |
| 98% | 29.76% |
| 98.5% | 40.38% |
| 99% | 54.72% |
| 99.5% | 74.03% |
| 99.9% | 94.17% |


按照这种整组末检、失败全部报废的工艺，封装合格芯片成本会达到约 1,692 美元。

配备 8GB LPDDR 之后：

完整模组成本约 13,076 元。

这种做法在经济上没有吸引力。它同时说明了为什么 Known Good Die 和分阶段测试如此重要。

方案 B：四组 ROM Stack 独立制造、筛选，再 Bonding

这是我更看好的垂直堆叠方案。

将每组 15 颗 ROM 提前组成一个可以独立测试的存储堆，然后再选取合格存储堆与计算底片连接，即 Known Good Stack。

采用以下工程预算：


| 成本参数 | 假设 |
| --- | --- |
| 每组 ROM 数量 | 15 |
| ROM 单颗裸片成本 | $4.80 |
| 每组内部接合次数 | 14 |
| 每次层间加工费用 | $2 |
| 每次层间接合良率 | 98.5% |
| 每组测试费用 | $3 |
| 合格存储堆与底片 Bonding | $5/组 |
| 最终封装测试良率 | 98% |


这里的 2 美元包括新增层的减薄、互连和接合的预算分摊，属于需要封装厂验证的成本目标，尚未获得正式报价。

单组 ROM Stack 良率：

𝑌
𝑡
𝑜
𝑤
𝑒
𝑟
=
0.985
14
=
80.93
%
Y
tower
	​

=0.985
14
=80.93%

单组合格成本：

𝐶
𝑡
𝑜
𝑤
𝑒
𝑟
=
15
×
4.801
+
14
×
2
+
3
0.985
14
C
tower
	​

=
0.985
14
15×4.801+14×2+3
	​

=
$
127.29
=
$127.29
	​


四组合格 Stack 合计约 509.16 美元。

再与计算底片进行最后四次键合。

𝐶
𝑐
ℎ
𝑖
𝑝
=
55.14
+
4
×
127.29
+
32
0.985
4
+
36
0.98
C
chip
	​

=
0.98
0.985
4
55.14+4×127.29+32
	​

+36
	​

=
$
683.13
=
$683.13
	​


完整模组 BOM 如下。


| BOM 项目 | 美元 | 人民币 |
| --- | --- | --- |
| 计算底片、四组 ROM Stack、封装及测试 | $683.13 | 4,581 元 |
| 8GB LPDDR5X | $114 | 764 元 |
| 128GB UFS | $34 | 228 元 |
| PCB、电源、连接器、组装 | $40 | 268 元 |
| 主控及接口预留 | $50 | 335 元 |
| 板级制造损耗 | $9.30 | 62 元 |
| 合计 | $930.43 | 6,239 元 |


相比直接连续堆叠，成本下降了一半以上。

方案 C：共享骨干直接键合，Expert ROM 采用独立存储封装

我认为这个方案尤其值得拿去与长电讨论。

我们之前把全部 ROM 都放在计算底片上方，实际上不同权重对带宽的需要差异非常大。

高频骨干继续采用 Hybrid Bonding。
32B Expert 制成独立多层 ROM 存储封装。
通过封装基板或者短距离宽总线连接计算底片。
可尝试较低成本的堆叠焊线、扇出或其他成熟存储封装方案。

假设四组各 14 层独立 Expert ROM，每组增加 12 美元封装及测试预算，系统增加 20 美元的板级连接及接口预算，层间加工和良率沿用方案 B。

得到完整模组成本约 6,247 元。

这一方案在当前参数下没有明显降低成本，但是它为使用更便宜的存储器封装工艺、独立筛选以及后续更换权重提供了空间。

三种方案汇总

| 架构 | ROM 数量 | LPDDR | 完整模组成本 |
| --- | --- | --- | --- |
| 原方案，共享骨干 ROM | 4 | 32GB | 4,958 元 |
| 原方案，共享骨干 ROM | 4 | 24GB | 4,240 元 |
| 全 ROM，整组直接堆叠 | 60 | 8GB | 13,076 元 |
| 全 ROM，四组独立预筛 | 60 | 8GB | 6,239 元 |
| 全 ROM，独立侧置专家封装 | 60 | 8GB | 6,247 元 |


以上都是制造成本模型，未包含新增多层 ROM 工艺开发、不同权重掩模、额外验证和库存成本。

六、为什么 24GB 才是更公平的成本对照？

这个问题需要修正我上一轮的产品规划。

之前我们将 32GB 作为 Qwen4-35B 的标准配置。但实际上，如果 N-gram Embedding 被移到 Flash，那么 Routed Experts 的 W4 权重只占：

16.609
 
𝐺
𝐵
=
15.47
 
𝐺
𝑖
𝐵
16.609 GB=15.47 GiB

对于 24 GiB 的物理内存，还剩：

24
−
15.47
=
8.53
 
𝐺
𝑖
𝐵
24−15.47=
8.53 GiB
	​


这与全 ROM 化后保留 8GB 动态内存的方案已经非常接近。


| 架构 | 专家权重占用 LPDDR | 剩余动态空间 | 模组成本 |
| --- | --- | --- | --- |
| 部分 ROM + 32GB | 15.47 GiB | 16.53 GiB | 4,958 元 |
| 部分 ROM + 24GB | 15.47 GiB | 8.53 GiB | 4,240 元 |
| 全 ROM + 8GB | 0 | 8 GiB | 6,239 元 |


两边还需要从剩余空间中分配视觉模型、操作系统、动态工作区、LoRA 和 KV Cache。

在相近的动态内存条件下，全 ROM 方案增加了约 1,999 元，或者 47.1% 的制造成本。

仅看内存采购差额：

350
−
114
=
$
236
350−114=$236

新增 Expert ROM 光是裸片就需要 268.86 美元。

因此，以目前假设的平面 ROM 密度，即使堆叠完全免费，全 ROM 化也无法通过节省动态存储容量获得成本优势。

全 ROM 的商业价值必须同时来自更高的吞吐、更低的功耗，或者更高的 ROM 存储密度。

七、如果把 ROM 密度提高一倍，结论会完全改变

这是我认为这次研究中最重要的结果。

我们对 ROM 密度做一次敏感性分析。

保持以下条件不变：

80 mm² ROM Tile。
相同的晶圆价格和裸片良率。
相同的层间加工价格。
8GB LPDDR。
32.21B 专家，W4 量化。
原有 2.3B 高频骨干维持第一层。

| ROM 设计密度 | 总堆叠层数 | ROM 颗数 | 完整模组制造成本 |
| --- | --- | --- | --- |
| 33 Mbit/mm² | 15 | 60 | 6,239 元 |
| 40 Mbit/mm² | 13 | 52 | 5,649 元 |
| 50 Mbit/mm² | 11 | 44 | 5,091 元 |
| 58 Mbit/mm² | 9 | 36 | 4,563 元 |
| 66 Mbit/mm² | 8 | 32 | 4,310 元 |
| 77 Mbit/mm² | 7 | 28 | 4,064 元 |
| 93 Mbit/mm² | 6 | 24 | 3,825 元 |


这里隔离了密度变量。实际如果获取更高密度需要更昂贵的掩模、晶圆或更低的良率，结果需要重新计算。

但这给出了非常明确的研发目标。

目标一：达到 66 Mbit/mm²

采用 8 层堆叠，即可实现接近 24GB 部分 ROM 方案的制造成本。

目标二：达到 77 Mbit/mm²

采用 7 层堆叠，即可开始取得成本优势。

目标三：接近 100 Mbit/mm²

可以在 6 层以内完成整个共享骨干和路由专家的固化，制造成本降至约 3,800 元。

因此，我会将下一阶段与 Foundry 联合研发的优先指标设为：


| 技术指标 | 首要目标 | 进阶目标 |
| --- | --- | --- |
| Mask ROM 密度 | 66 Mbit/mm² | 100 Mbit/mm² |
| 单颗面积 | 80 mm² | 80 mm² |
| 单层容量预留 | 10% | 10% |
| ROM 堆叠 | 8 层 | 6 层 |
| 合格裸片成本 | ≤$5 | ≤$5 |
| 层间接合良率 | ≥98.5% | ≥99.5% |


这也是专用二极管 ROM、NAND 型 Mask ROM、多层单片式 3D ROM 工艺值得进一步研究的原因。

八、模型 Co-design 能否直接解决 ROM 面积问题？

可以从另一条路径达到类似效果。

保持 ROM 工艺不变，单独降低动态专家的权重精度。

共享骨干仍然保持 W4，甚至部分关键矩阵可以保留更高精度，路由专家则探索 3-bit、2-bit 和三值权重。


| 专家平均位宽 | 专家容量 | 含首层总层数 | 制造成本 |
| --- | --- | --- | --- |
| 4.125 bit | 16.61 GB | 15 | 6,239 元 |
| 3.125 bit | 12.58 GB | 12 | 5,366 元 |
| 2.125 bit | 8.56 GB | 9 | 4,563 元 |
| 1.71 bit | 6.89 GB | 7 | 4,064 元 |


这里的 1.71 bit 属于三值编码与元数据的设计情景。能否保持原模型的具身任务能力，需要重新训练和评估。

不过，这里还需要坚持同等精度比较。

如果我们已经能够将 Expert 压缩到 2.125 bit，那么它们在普通 DRAM 中也只需要约 7.97 GiB。

此时：


| 方案 | 专家精度 | 剩余动态空间 | 制造成本 |
| --- | --- | --- | --- |
| 部分 ROM + 16GB LPDDR | 2.125 bit | 8.03 GiB | 3,414 元 |
| 全 ROM + 8GB LPDDR | 2.125 bit | 8 GiB | 4,563 元 |


因此，单独依靠权重量化，仍然无法证明 ROM 比 LPDDR 便宜。

真正能为 ROM 建立结构性优势的，是针对 ROM 的模型架构设计。

例如，你之前提出的 Looped Transformer。

如果共享权重循环执行四次，每一个 ROM bit 在一次推理中的使用次数就可以增加，同时避免新增独立层的全部权重存储。

相比之下，普通 MoE Expert 每次的平均激活概率只有 3.125%。


| 权重类型 | 每 Token 平均使用次数 |
| --- | --- |
| 普通 Routed Expert | 0.03125 |
| 普通共享骨干 | 1 |
| 四轮循环共享骨干 | 4 |
| 八轮循环共享骨干 | 8 |


从单位 ROM 容量所避免的重复权重读取量来看，四轮循环骨干相对于均匀路由的普通 Expert，理论上可以产生约 128 倍的权重复用率。实际收益还取决于 SRAM 缓存、循环调度和额外计算量。

这进一步支持了你的原始判断。ROM 面积昂贵，最应该固化的是那些在推理过程中被反复调用的计算能力。

九、全部权重 ROM 化后，LPDDR 到底还需要多少？

我认为可以把 8GB 作为第一代验证目标，4GB 作为下一阶段目标。

Qwen4 本身采用 30 层 Gated DeltaNet 和 10 层 Sparse Attention。

公开部署研究显示，其每个序列的 FP32 递归状态约为 60 MiB，BF16 KV Cache 约为每 Token 20 KiB。
arxiv.org


| Context 长度 | BF16 KV | INT8 KV | INT4 KV |
| --- | --- | --- | --- |
| 8K | 160 MiB | 80 MiB | 40 MiB |
| 32K | 640 MiB | 320 MiB | 160 MiB |
| 64K | 1.25 GiB | 640 MiB | 320 MiB |
| 128K | 2.5 GiB | 1.25 GiB | 640 MiB |
| 256K | 5 GiB | 2.5 GiB | 1.25 GiB |


未计 Indexer 和量化元数据。

可以考虑如下动态内存预算。


| 用途 | 分配预算 |
| --- | --- |
| KV Cache | 2GB |
| 多套 LoRA | 1GB |
| 视觉编码器及动态视觉特征 | 1.5GB |
| 中间激活与计算工作区 | 1GB |
| 操作系统、驱动及控制软件 | 1GB |
| N-gram Cache、RAG Cache | 0.5GB |
| 其他预留 | 1GB |
| 合计 | 8GB |


其中 Gated DeltaNet 的 60 MiB 递归状态优先放入片上 SRAM。

Qwen4 额外的约 20.5B N-gram Embedding 可以放到非易失存储中，因为每个 Token 只需要查询其中 16 行。Hugging Face 的模型架构分析已经明确描述了这种访问模式。
huggingface.co

更值得注意的是，NVIDIA 官方 Jetson AI Lab 的 Qwen4 部署方案已经采用了类似思路，将约 19 GiB 的 N-gram 表留在 SSD 中。
Jetson AI Lab

这对我们将知识存储与推理计算分离的技术判断是一个直接的产业验证。

十、Jetson 到底能不能跑 Qwen4-35B？

能。而且实际进展比我原来预期的快。

我查到了 NVIDIA 官方部署方案和多个社区实机测试。

10.1 NVIDIA 官方已经支持 Qwen4-35B-A3B

NVIDIA Jetson AI Lab 已经发布专门的 Qwen4-35B-A3B 部署页面。

其官方推荐环境包括：


| 配置 | 官方部署方案 |
| --- | --- |
| 支持硬件 | Jetson AGX Thor 128GB、AGX Orin 64GB |
| 软件 | JetPack 7.2.1 |
| 推理框架 | vLLM |
| 量化 | NVFP4 |
| 模型磁盘占用 | 42.5 GiB |
| 运行内存占用 | 约 24 GiB |
| N-gram Embedding | 约 19 GiB，留在 SSD |
| 默认上下文 | 256K |
| 推测解码 | 支持 MTP |
| 多模态 | 支持图像及视频输入 |


这说明 NVIDIA 已经开始针对现代 MoE、混合注意力和外置知识存储优化其端侧平台。

10.2 最新实机性能

| 平台 | 模型精度及方式 | 实测生成速度 | 证据 |
| --- | --- | --- | --- |
| Jetson Orin NX 16GB | IQ1_M，原生 llama.cpp | 15.7 Token/s | 社区测试 |
| Jetson Orin NX 16GB | IQ1_M，定制 CUDA、推测解码 | 52.6 Token/s | 社区测试 |
| Jetson AGX Orin 32GB | UD-IQ2_M | 约 20 Token/s | 社区测试 |
| Jetson AGX Orin 32GB | UD-IQ2_M + MTP | 约 35 Token/s | 社区测试 |
| Jetson AGX Orin 64GB | UD-Q6_K_XL | 约 38 Token/s | 独立复测 |
| Jetson AGX Orin 64GB | UD-Q6_K_XL + MTP | 46–47 Token/s | 独立复测 |
| Jetson AGX Thor | FP8/NVFP4，DFlash2 优化 | 约 75 Token/s，单并发 | 社区测试 |


以上测试来自 NVIDIA 开发者论坛、llama.cpp 社区及实机部署记录。各自精度、提示词、上下文长度和推测解码策略不同，不能直接进行同等精度的横向排名。
NVIDIA Developer Forums
+3

尤其值得关注的是 Jetson Orin NX 16GB

一位开发者使用定制 CUDA Kernel 和推测解码，将 Qwen4-35B-A3B IQ1_M 在 16GB Orin NX 上的生成速度从 15.71 Token/s 提高到 52.63 Token/s。

其公布的测试数据如下：


| 指标 | 原生 llama.cpp | 优化后 |
| --- | --- | --- |
| 生成速度 | 15.71 Token/s | 52.63 Token/s |
| 平均输入功耗 | 17.34 W | 20.21 W |
| 每 Token 能耗 | 1.103 J | 0.384 J |


该测试使用六个较长 Python 编程任务、32K Context、关闭 Thinking 模式，属于开发者报告的实验结果。IQ1_M 的质量不能直接等同于 W4，尚未证明在机器人任务中保持同等能力。
NVIDIA Developer Forums

这件事对我们非常重要。

如果一颗售价约 6,700 元的 Orin NX，已经能通过软件和极低比特量化运行 Qwen4-35B，并达到超过 50 Token/s 的特定工作负载速度，那么仅仅证明我们的专用芯片可以运行 35B，已经不够构成产品差异性。

而且这也说明，你之前提出的 Agent 驱动 Hardware–Kernel Co-optimization 必须成为团队的基础能力。通用平台的计算效率会持续被自动化优化工具挖掘。

十一、地瓜机器人 S600 能跑 Qwen4-35B 吗？

这里需要区分硬件容量与软件实际支持。

11.1 硬件容量具备条件

地瓜 S600 的官方配置为：


| 指标 | RDK S600 |
| --- | --- |
| BPU 算力 | 560 TOPS |
| CPU | 18 × Cortex-A78AE |
| MCU | 6 × Cortex-R52+ |
| 内存 | 32GB / 64GB |
| 内存位宽 | 256-bit |
| 内存带宽 | 204.8 GB/s |


从容量和外部带宽来看，S600 具有运行量化 Qwen4-35B 的硬件基础。

如果按照我们此前估算的约 1.694GB/Token 权重读取量，假设 70% 带宽利用率：

𝑇
ℎ
𝑟
𝑜
𝑢
𝑔
ℎ
𝑝
𝑢
𝑡
=
204.8
×
0.7
1.694
Throughput=
1.694
204.8×0.7
	​

≈
84.6
 
𝑇
𝑜
𝑘
𝑒
𝑛
/
𝑠
≈84.6 Token/s

这是仅考虑权重的理论带宽上限。不能视为 S600 的实际性能。

11.2 目前的限制来自 BPU 工具链

我专门核查了地瓜机器人 2026 年 12 月 17 日更新的大模型工具链 v2.0.0。

官方支持列表包含：


| 类型 | 已列出的模型 |
| --- | --- |
| LLM | MiniCPM5-2B、Phi-4-mini、Qwen2.5-3B |
| Qwen3 | 0.6B、1.7B、4B、8B |
| Qwen3-VL | 2B、4B、8B |
| Qwen3.5 | 2B、4B、9B |
| 其他多模态 | InternVL 等 |
| ASR | Qwen3-ASR、Whisper |


未列出 Qwen4-35B-A3B。 
RDK S100/S600 用户手册

目前没有找到可信的 S600 BPU 原生运行 Qwen4-35B 的公开实测记录。

真正需要适配的模块包括：

动态 MoE 专家路由。
Gated DeltaNet。
Qwen Sparse Attention。
Sparse Attention Indexer。
多分支 Gated Residual。
N-gram Embedding 外置读取。
MTP 推测解码。

S600 的 ARM CPU 还可以探索 llama.cpp 等 CPU 推理路径，但这无法直接利用其全部 BPU 算力。

所以，对竞争形势的判断是：


| 平台 | Qwen4-35B 运行情况 |
| --- | --- |
| Jetson Orin NX 16GB | 已有极低比特量化实测 |
| Jetson AGX Orin 32GB | 已有社区量化实测 |
| Jetson AGX Orin 64GB | 官方支持，存在实测 |
| Jetson Thor 128GB | 官方支持，存在实测 |
| 地瓜 S100P | 尚未找到 BPU 原生运行证据 |
| 地瓜 S600 | 硬件容量具备条件，官方支持列表尚未覆盖 |

十二、重新制定我们的产品性能目标

根据这次对竞争对手的重新调研，我会提高上一轮给出的目标。

上一轮我们把第一代产品目标定在 50–100 Token/s。现在 Jetson 软件生态的进展已经让这个目标显得偏低。

12.1 全 ROM 方案需要多大的读取带宽？

全部权重硬化后，外部 LPDDR 不再承担语言主干矩阵的权重读取。

但 ROM 仍然需要提供内部读取带宽。


| 生成速度 | 共享骨干 ROM | Expert ROM | 合计 |
| --- | --- | --- | --- |
| 50 Token/s | 59.3 GB/s | 26.0 GB/s | 85.2 GB/s |
| 100 Token/s | 118.6 GB/s | 51.9 GB/s | 170.5 GB/s |
| 200 Token/s | 237.2 GB/s | 103.8 GB/s | 341.0 GB/s |
| 300 Token/s | 355.8 GB/s | 155.7 GB/s | 511.5 GB/s |
| 500 Token/s | 593.0 GB/s | 259.5 GB/s | 852.5 GB/s |


假设四组 ROM Stack，每组提供 2,048 bit 数据接口，500 MHz 运行：

𝐵
𝑊
𝑡
𝑜
𝑡
𝑎
𝑙
=
4
×
2048
×
500
𝑀
𝐻
𝑧
/
8
BW
total
	​

=4×2048×500MHz/8
=
512
 
𝐺
𝐵
/
𝑠
=
512 GB/s
	​


如果有效带宽达到 70%：

𝐵
𝑊
𝑒
𝑓
𝑓
𝑒
𝑐
𝑡
𝑖
𝑣
𝑒
=
358.4
 
𝐺
𝐵
/
𝑠
BW
effective
	​

=358.4 GB/s

对应主要权重读取的性能上限为：

358.4
1.705
≈
210
 
𝑇
𝑜
𝑘
𝑒
𝑛
/
𝑠
1.705
358.4
	​

≈210 Token/s

这为 200 Token/s 的设计目标提供了一个可以继续验证的起点。

这里要求 ROM 内部阵列、专家分片和互连确实能够持续提供该带宽，不能仅凭接口位宽推断最终系统性能。

12.2 商业上可以接受的全 ROM 产品价格

以分组预筛的 15 层 ROM 方案为例，制造成本约 6,239 元。


| 含税销售价格 | 制造毛利率 |
| --- | --- |
| 8,999 元 | 21.7% |
| 9,999 元 | 29.5% |
| 10,999 元 | 35.9% |
| 11,999 元 | 41.2% |
| 12,999 元 | 45.8% |


Jetson AGX Orin 32GB 国内公开模组价格目前是 14,199 元，官方千片建议价为 1,799 美元。
NVIDIA Developer
+1

即使目前的全 ROM 方案没有降低制造成本，只要它能够在同等模型质量下达到两倍以上的生成速度，并拥有显著的功耗优势，仍然存在高端产品的商业空间。

十三、我现在更倾向于三条技术路线同时验证

| 指标 | 路线 A：部分 ROM | 路线 B：全部 Expert ROM | 路线 C：高密度 ROM + 模型协同 |
| --- | --- | --- | --- |
| 计算底片 | 14nm 400 mm² | 14nm 400 mm² | 14nm 400 mm² |
| ROM 密度 | 33 Mbit/mm² | 33 Mbit/mm² | 66 Mbit/mm² |
| ROM 层数 | 1 | 15 | 8 |
| ROM 数量 | 4 | 60 | 32 |
| 固定主干权重 | 2.3B | 34.5B | 34.5B |
| LPDDR | 24GB | 8GB | 8GB |
| 制造成本 | 4,240 元 | 6,239 元 | 4,310 元 |
| 建议含税售价 | 7,999 元 | 11,999 元 | 8,999 元 |
| 制造毛利率 | 40.1% | 41.2% | 45.9% |
| 产品定位 | 第一代量产 | 极致低延迟 | 第二代规模量产 |
| 权重可更新性 | 高 | 低 | 低 |


路线 C 的成本成立条件是 ROM 密度翻倍时仍维持原有晶圆价格、裸片良率和封装成本。这个条件需要专项验证。

十四、我的最终判断

我认为你提出的全部专家 ROM 化，应该保留为公司的长期核心技术路线。

不过，经过这轮成本推导，我会把研发问题进一步聚焦到以下三个方面。

第一，ROM 的真正突破口在于存储器工艺

当前假设下，一颗 80 mm² ROM 只能存储 297MB 数据。

如果同样面积可以做到 600MB，整个商业模型就会发生变化。堆叠层数从 15 层下降到 8 层，完整模组成本从约 6,239 元下降到 4,310 元。

这值得与国内具有高密度非易失存储器研发能力的团队联合开发专用 ROM 工艺。

第二，MoE 的稀疏性允许使用更便宜的专家存储封装

100 Token/s 下，全部 Expert 的理论读取带宽只有约 52 GB/s。

平均到四组 Expert Stack，每组约 13 GB/s。

这个指标远低于 HBM 所追求的带宽。可以充分研究长电现有多层存储堆叠能力，探索低成本独立封装，不必将所有权重都采用最昂贵的细间距 Hybrid Bonding。

真正需要极高接口密度的，是每个 Token 都反复读取的共享骨干。

第三，模型设计最终决定 ROM 的经济价值

我现在更认可你最早提出的几个方向的组合：

Looped Transformer 提升每个固定权重的计算复用率。
共享骨干采用高带宽 ROM。
大量稀疏专家采用高密度、相对低带宽的堆叠 ROM。
动态 LoRA 负责新任务和行为更新。
SRAM 维护循环状态及热点 KV。
LPDDR 维护长上下文和临时工作区。
Flash 保存 N-gram、RAG、外部知识及更新内容。
通过年度 Mask 更新，将最新 Frontier Model 蒸馏到固定的计算平台。

最有颠覆性的产品形态，是一颗拥有数百亿参数固化推理能力、只需要 8GB 动态内存、能够持续运行复杂具身智能任务，并且在下一代模型发布时复用相同计算底片的处理器。

从当前测算看，要实现这一商业图景，最值得优先突破的两个数字已经非常明确：

ROM 密度达到 66–100 Mbit/mm²，以及将多层 ROM 控制在 6–8 层以内。

这两个指标一旦成立，全权重硬化就有机会同时获得成本、带宽和能效三方面的竞争优势。

Qwen4_ROM_Stack_Cost_CN.xlsx

---

## Turn 50

### User *(Msg #100)*

深度调研一下什么工艺可以实现66–100 Mbit/mm²的高密度mask ROM，国内有哪些厂家可以做，之前估算的3000美元一片wafer的成本还成立吗

### ChatGPT *(Msg #101)*

我重新查了 Mask ROM 的器件结构、公开流片论文、国内晶圆厂的工艺平台、存储器 IP，以及 2026 年的晶圆价格数据，并且把这些数据代回了我们上一版 Qwen4-35B 的成本模型。

这次调研有一个非常重要的发现，国内在高密度 Mask ROM 上实际上有两条技术积累，一条是中科院上海微系统所与中芯国际做过的二极管 ROM，另一条是清华大学提出的基于多层金属互连的三维 ROM。后者尤其值得我们关注。

我整理成了一份 8 页的技术尽调报告，同时做了一个可修改晶圆价格、良率、权重量化位宽、堆叠层数和换版费用的成本计算器。

Mask_ROM_Process_Cost_CN.pdf
 — 完整技术调研报告，含论文、供应商和成本分析。
Mask_ROM_Process_Cost_CN.html
 — 第 7 页可以直接修改参数，离线计算成本。
一、先说结论

之前我们把 66–100 Mbit/mm² 的 ROM 密度和 3,000 美元一片晶圆放在一起讨论。经过这次调研，我认为这两个假设需要分别验证。


| 核心问题 | 调研结论 |
| --- | --- |
| 66–100 Mbit/mm² 在物理上能否实现？ | 可以。 台积电已经在 2nm 工艺上实现了 160.7 Mbit/mm² 的 ROM 测试宏 |
| 普通 28nm CMOS Mask ROM 能否实现？ | 现有公开数据差距较大，需要专用存储结构 |
| 28nm 特殊 ROM 工艺能否实现？ | 有值得投入研发的技术路线，清华的三维金属 ROM 阵列仿真达到 165.6 Mbit/mm² |
| 国内有没有做过高密度 Mask ROM 的团队？ | 有，中科院上海微系统所、上海新储、清华大学电子系 |
| 国内有没有可直接采购的 100 Mbit/mm² ROM？ | 尚未找到满足我们整颗 80 mm² 裸片规格的公开量产产品 |
| 3,000 美元一片晶圆是否合理？ | 对 300mm 的常规 22/28nm 逻辑工艺仍然合理，特殊高密度 ROM 需要单独报价 |
| 项目最多能接受多少钱的晶圆？ | 按原成本模型，77 Mbit/mm² 可以接受约 $3,638，93–100 Mbit/mm² 可以接受约 $4,829 |


我的建议是将研发目标从最初的 66–100 Mbit/mm²，进一步明确为两个工程指标。

第一阶段实现 77 Mbit/mm²，将专家 ROM 控制到 6 层。
第二阶段实现 93–100 Mbit/mm²，将专家 ROM 控制到 5 层。

这两个数字直接决定产品经济性，后面会详细论证。

二、到底需要什么工艺才能实现 100 Mbit/mm²？

首先需要回答一个基本问题，100 Mbit/mm² 意味着每个存储单元可以占多少面积。

假设每个存储单元存储 1 bit。


| 目标密度 | 单 bit 理论最大面积 | 等效正方形边长 | 按 70% 面积利用率的单元面积 |
| --- | --- | --- | --- |
| 33 Mbit/mm² | 0.03030 μm² | 174 nm | 0.02121 μm² |
| 50 Mbit/mm² | 0.02000 μm² | 141 nm | 0.01400 μm² |
| 66 Mbit/mm² | 0.01515 μm² | 123 nm | 0.01061 μm² |
| 77 Mbit/mm² | 0.01299 μm² | 114 nm | 0.00909 μm² |
| 93 Mbit/mm² | 0.01075 μm² | 104 nm | 0.00753 μm² |
| 100 Mbit/mm² | 0.01000 μm² | 100 nm | 0.00700 μm² |
| 150 Mbit/mm² | 0.00667 μm² | 82 nm | 0.00467 μm² |


这里的 70% 面积利用率是敏感性分析假设，剩余面积需要容纳译码器、感知放大器、驱动电路、电源网络、测试、互连和其他外围电路。

这意味着，如果我们希望在 28nm 上实现 100 Mbit/mm²，实际存储单元必须做到约 8.9F²，且保持较高的整片面积利用率。

这已经进入专用存储单元设计的范畴。

2.1 路线一：传统 CMOS 单晶体管 Mask ROM

传统 Mask ROM 最典型的实现，是利用晶体管是否连接到位线、接触孔是否存在、金属通孔是否导通来表达 0 和 1。

它的优势很明显。

可以复用成熟 CMOS 逻辑工艺。
可以通过特定的金属层或通孔层更新权重。
不需要 Flash 的浮栅或者电荷俘获结构。
可以集成高速数字接口及局部计算逻辑。

但密度并没有想象中那么高。

我查到 2026 年一篇专门研究 LLM ROM 加速器的论文：

TOM: A Ternary Read-only Memory Accelerator for LLM-powered Edge Intelligence

这篇论文的 Table II 给出了相同规格、由存储器编译器生成的 ROM 在不同工艺上的面积密度。


| 工艺 | 论文原始数据 | 换算后的密度 |
| --- | --- | --- |
| 65nm | 0.357 MB/mm² | 2.86 Mbit/mm² |
| 28nm | 1.308 MB/mm² | 10.46 Mbit/mm² |
| 7nm | 4.30 MB/mm² | 34.40 Mbit/mm² |


以上采用 2048 × 64 的 ROM 宏配置。宏的组织方式会影响面积效率，数据代表该配置下的结果。
arxiv.org

另一项 16nm FinFET 的 ROM 单元专利披露，优化后的 bitcell 面积为：

0.240
×
0.090
=
0.0216
 
𝜇
𝑚
2
0.240×0.090=0.0216 μm
2

对应理论单元密度为：

𝐷
=
1
0.0216
=
46.3
 
Mbit/mm
2
D=
0.0216
1
	​

=46.3 Mbit/mm
2

这个数字甚至还没有加入外围电路。
Google Patents

因此，直接向国内晶圆厂采购一个普通 28nm ROM Compiler，想获得 66–100 Mbit/mm²，缺乏足够的技术依据。

这也意味着，我们上一版成本模型中把 33 Mbit/mm² 视为成熟工艺下容易取得的基础密度，同样需要重新验证。

2.2 路线二：先进逻辑工艺上的 1T Mask ROM

2026 年 VLSI Symposium，台积电发表了一篇非常值得关注的论文。

A 25.3% Area-Efficient 1CPP Mask ROM with Robust Power Mesh on 2-nm NanoSheet Logic CMOS

这篇论文通过改进单晶体管 ROM 的物理布局、电源网络和晶体管排列，把 ROM 单元压缩到一个 Contacted Poly Pitch。

其公开结果包括：


| 指标 | 台积电 2nm Mask ROM |
| --- | --- |
| 工艺 | 2nm Nanosheet |
| 存储单元 | 1T、1CPP |
| 测试宏容量 | 约 1.8 Mbit |
| 宏密度 | 160.7 Mbit/mm² |
| 相对原布局面积下降 | 25.3% |
| 访问时间改善 | 14.8% |
| 最高工作频率改善 | 10.6% |
| 动态功耗改善 | 8.4% |


台积电在 2025 年也已经发表了 3nm Mask ROM 的硅验证结果。根据两代技术的公开比较，3nm 的宏密度可以反推到约 104 Mbit/mm²。
archive.vlsisymposium.org
+3

假设宏能够占据裸片 80% 的面积。


| 工艺 | ROM 宏密度 | 推算整片密度 |
| --- | --- | --- |
| 3nm | 约 104 Mbit/mm² | 约 83 Mbit/mm² |
| 2nm | 160.7 Mbit/mm² | 约 129 Mbit/mm² |


这说明，普通单晶体管 ROM 沿着先进 CMOS 工艺继续微缩，可以实现我们的目标密度。

商业问题随之出现。

3nm 晶圆的市场估价已经到了约 20,000 美元一片。即使能够获得所需密度，也会严重破坏此前基于成熟工艺建立的成本优势。
vlsi.kr

所以，我不建议把先进逻辑工艺作为我们独立 ROM Tile 的主路线。

三、最值得关注的国内路线之一：二极管 Mask ROM

这次调研找到了一个与我们需求高度相关的国内技术成果。

3.1 中科院上海微系统所、上海新储、中芯国际

2017 年，《电子与信息学报》发表了：

《基于二极管单元的高密度掩模 ROM 设计》

作者包括叶勇、亢勇、宋志棠、陈邦明。

研究单位为：

中国科学院上海微系统与信息技术研究所。
上海新储集成电路有限公司。

论文第 4 节明确写明采用了中芯国际 40nm CMOS 工艺。

其设计使用双沟槽隔离、埋层、二极管单元以及接触孔编程。
jeit.ac.cn

这是非常有价值的国内流片记录。

为什么二极管 ROM 可以提高密度？

普通 1T ROM 可以理解为每一个 bit 配一个开关，再通过这个开关的连接状态决定数据。

二极管 ROM 使用更简单的选择器件。

高密度 Mask ROM
传统 1T ROM
二极管 ROM
多层金属 ROM
MOS 晶体管
接触孔或通孔编码
PN 结选择器
接触孔编码
金属几何结构
差分电容编码

省去逐 bit 的 MOS 栅极后，有机会将存储阵列进一步压缩。

这篇论文及相关 IEEE 论文的结果如下。


| 指标 | 2 Mb 掩模 ROM | 16 Mb 掩模 ROM |
| --- | --- | --- |
| 工艺 | 40nm | 40nm |
| 单元面积 | 0.017 μm² | 0.017 μm² |
| 理论单元密度 | 58.8 Mbit/mm² | 58.8 Mbit/mm² |
| 物理阵列密度 | 37.3 Mbit/mm² | 44.4 Mbit/mm² |
| 完整宏密度 | 约 15.8 Mbit/mm² | 未从公开摘要核实 |


16 Mb 版本发表于 IEEE Transactions on VLSI Systems，采用同样值得关注的双沟槽隔离二极管结构。
jeit.ac.cn
+1

需要特别注意，2 Mb 论文给出的 99.8% 是特定测试条件下的比特良率，不能直接拿来作为 80 mm² 大容量 ROM 的出货良率。

这件事情对于我们接下来设计冗余、纠错和模型容错非常重要。

3.2 如果把这个结构迁移到 28nm 或 22nm 呢？

以 40nm 下已经公开的 44.44 Mbit/mm² 阵列密度为起点，做一个理想几何缩放的敏感性分析。

𝐷
𝑛
𝑒
𝑤
=
44.44
×
(
40
𝐹
𝑛
𝑒
𝑤
)
2
D
new
	​

=44.44×(
F
new
	​

40
	​

)
2

再假设阵列占整颗 ROM Tile 面积的 75%。


| 工艺 | 理想阵列密度 | 推算整片密度 | 是否达到目标 |
| --- | --- | --- | --- |
| 40nm | 44.4 | 33.3 | 未达到 |
| 32nm | 69.4 | 52.1 | 未达到 |
| 28nm | 90.7 | 68.0 | 达到低档目标 |
| 22nm | 146.9 | 110.2 | 达到高档目标 |
| 20nm | 177.8 | 133.3 | 超过目标 |


单位均为 Mbit/mm²。

这里是基于已有论文的几何外推。沟槽隔离、接触孔、漏电、位线长度及感知放大器未必能按逻辑节点名称同比例缩小，必须通过目标工艺的设计规则验证。

但它给了我们明确的研发方向。

如果能找到原来的二极管 Mask ROM 团队，在国内 22/28nm 平台上重新开发高密度单元，那么我们有机会在成熟工艺上实现原来设想的 ROM Tile。

这是我建议最先接触的一组国内技术团队。

四、我更看好的一条路线：清华的 3D Metal ROM

这可能是本次调研中最有价值的一项技术发现。

2025 年 ASP-DAC，清华大学电子系李学清团队发表了：

3D-METRO: Deploy Large-Scale Transformer Model on A Chip Using Transistor-Less 3D-Metal-ROM-Based Compute-in-Memory Macro

这篇论文和我们讨论的事情非常接近。

它直接研究如何利用高密度 ROM、Transformer 和动态的轻量模型参数，把大模型部署到芯片上。

4.1 其最核心的思想

传统 ROM 主要利用硅片表面的晶体管存储信息。

但现代 CMOS 芯片在晶体管之上，还有大量金属互连层。

这些金属层同样可以承载信息。

清华提出的方案，通过不同的金属几何结构形成不同的寄生电容，利用差分读出电路识别存储的 0 和 1。

上层金属编码结构
中层金属编码结构
底层金属编码结构
差分感知放大器
译码、纠错及输出接口
计算底片

其核心价值在于，存储容量可以沿着芯片内部的金属层方向扩展。

这与我们之前讨论的独立裸片堆叠可以结合。

前者在一颗 ROM Die 内提高密度，后者通过先进封装增加 ROM Die 的数量。

两种技术可以同时发挥作用。

4.2 论文的实际技术指标

| 指标 | 清华 3D-METRO |
| --- | --- |
| 工艺 | 28nm CMOS |
| 工艺金属层 | 13 层 |
| 存储方式 | 无单元晶体管的寄生电容编码 |
| ROM 阵列密度 | 165.6 Mbit/mm² |
| 最高密度点模拟误码率 | 约 0.54%–0.57% |
| 系统示例芯片面积 | 300 mm² |
| 系统示例片上权重 | 3,342 Mbit |
| 论文标注系统权重密度 | 约 11.6 Mbit/mm² |
| 验证方式 | 电路及系统仿真 |


这里一定要区分两个数字。

165.6 Mbit/mm² 是阵列仿真密度。

论文系统示例中，芯片还要承担存算逻辑、SRAM、计算和缓存等功能，最终系统级的片上权重密度低得多。

而我们现在讨论的产品采用独立的 ROM Tile，计算逻辑已经放在下方的计算底片中。

这给我们的设计留下了一个值得验证的机会。

如果我们将清华的方案重新设计成纯权重存储裸片

| ROM 阵列密度保留比例 | 整片毛密度 | 80 mm² 单颗毛容量 |
| --- | --- | --- |
| 30% | 49.7 Mbit/mm² | 497 MB |
| 40% | 66.2 Mbit/mm² | 662 MB |
| 50% | 82.8 Mbit/mm² | 828 MB |
| 60% | 99.4 Mbit/mm² | 994 MB |
| 70% | 115.9 Mbit/mm² | 1,159 MB |


假如能够把纯 ROM Tile 的阵列有效密度保留到 60%，我们就基本上实现了 28nm 下 100 Mbit/mm² 的原始设想。

这条路线值得专门立项验证。

当然，它需要解决三个具体的工程问题。

不同工艺、电压和温度下的电容读出裕量。
高密度阵列下的误码、纠错、冗余和模型容错。
模型更新时究竟需要更换多少层金属光罩。

第三点尤其重要，因为它将决定我们年度更新权重的商业模式。

五、另一个突破口：模型与硬件协同设计，可以进一步降低对 ROM 工艺的要求

我认为我们创业团队真正的技术优势应该在这里体现出来。

2026 年清华大学李学清团队又获得了 DATE 最佳论文奖。

他们将稀疏感知量化、查找表压缩以及 ROM/SRAM 混合存算结合，公开报告了以下密度：


| 工艺 | 论文报告密度 |
| --- | --- |
| 28nm | 40.2 Mbit/mm² |
| 16nm FinFET 扩展结果 | 94.4 Mbit/mm² |


另一篇前面提到的 TOM 论文，在三值权重和特定稀疏度条件下，7nm 数字 ROM 峰值密度达到 15 MB/mm²，相当于 120 Mbit/mm²。
arxiv.org

这类结果给我们一个非常明确的启发。

我们可以同时优化每平方毫米存多少 bit，以及每个 bit 能承载多少模型能力。

对于我们的 Qwen4-35B-A3B 专家权重，按照官方模型结构：

40 层 Transformer。
每层 256 个路由专家。
每步激活 8 个路由专家。
Hidden Dimension 为 2048。
Expert Intermediate Dimension 为 512。
Hugging Face

路由专家参数量为：

40
×
256
×
3
×
2048
×
512
=
32.212
𝐵
40×256×3×2048×512=32.212B

在原来的四组 80 mm² ROM 堆叠架构下，预留 10% 容量，改变专家权重平均位宽，会得到以下结果。


| 专家平均位宽（含量化元数据） | 5 层所需密度 | 6 层所需密度 | 66 Mbit/mm² 下所需层数 |
| --- | --- | --- | --- |
| 4.125 bit | 92.27 | 76.90 | 7 层 |
| 3.500 bit | 78.29 | 65.24 | 6 层 |
| 3.125 bit | 69.91 | 58.25 | 6 层 |
| 2.950 bit | 65.99 | 54.99 | 5 层 |


密度单位为 Mbit/mm²，表中层数只计算路由专家 ROM。

这里面有一个非常有意思的商业结论。

假设国内只能实现 70 Mbit/mm² 左右的 ROM 工艺，那么通过模型蒸馏、量化感知训练、混合精度和专家压缩，将专家权重平均位宽从 4.125 bit 降到 3.125 bit，我们就有机会实现原本需要 93 Mbit/mm² 才能做到的五层堆叠。

模型团队的工作成果，可以直接转换成少用四颗 ROM Die、少做四次键合，以及更高的封装良率。

这比单纯追逐更先进的制程节点更符合我们团队的能力结构。

六、国内到底有哪些厂家可以做？

我将国内供应链分成四组，分别承担存储器件、存储宏设计、晶圆代工和三维集成。

6.1 第一梯队，建议直接建立技术联系

| 厂商或团队 | 已经具备的公开技术基础 | 建议合作内容 | 优先级 |
| --- | --- | --- | --- |
| 中芯国际 SMIC | 40nm 二极管 ROM 历史流片记录，28nm 成熟工艺平台 | 专用二极管 ROM、金属 ROM、定制工艺 | S |
| 中科院上海微系统所 | 高密度二极管掩模 ROM 器件及电路研究 | 重新开发高密度 bitcell、器件与可靠性 | S |
| 上海新储集成电路 | 参与上述 ROM 论文及原型设计 | 原始技术团队、设计 IP 和工艺迁移 | S |
| 清华大学电子系李学清团队 | 3D-METRO、压缩 ROM、混合存算研究 | 多层金属 ROM、模型硬件协同设计 | S |
| 上海华力 HLMC | 公开提供 22nm、28nm 等逻辑工艺 | 多层金属工艺、特殊 ROM 联合开发 | A |
| 合肥晶合集成 | 28nm 逻辑芯片功能验证，技术人员有二极管 ROM 研究履历 | 第二代工来源、特殊工艺评估 | A |


上述判断分别依据国内流片论文、晶圆厂工艺平台、年报及上市材料。尚未确认这些机构目前提供满足我们容量和密度要求的现成 ROM 工艺。
jeit.ac.cn
+4

这里还有一个值得关注的细节。

晶合集成的招股材料中收录了其技术人员詹奕鹏参与的那篇 40nm、16Mb 二极管 Mask ROM 研究论文。

这说明国内存在可以追溯的相关存储器研发人才和技术积累，值得进一步对接。

6.2 第二梯队，提供 ROM IP 和设计基线

| 厂商 | 公开能力 | 对我们的价值 |
| --- | --- | --- |
| 苏州腾芯微 IPSoar | Via ROM、Memory Compiler | 获取成熟工艺 ROM 的实际面积及速度 |
| 芯原股份 VeriSilicon | ROM Compiler、VROM Compiler | 获取存储宏、接口及低功耗设计支持 |
| 合肥燔石半导体 | 公开提出 SMIC 28nm MaskROM 存算方案 | 跟踪同行的技术路线和工程化进展 |


腾芯微和芯原的公开资料都列出了 ROM 相关基础 IP，燔石也已经提出针对端侧大模型的 Mask ROM 设计目标。
ipsoar-tech.com
+2

我会优先要求 IP 公司给出真实的 ROM 宏生成结果，例如：

4096 × 256。
8192 × 512。
16384 × 1024。
多 Bank 并行读取。
不同金属层编码方式。

拿到实际的宽高、端口、读出功耗和访问延迟，我们就能建立国内常规 ROM 的准确成本基线。

6.3 第三梯队，负责先进封装和三维集成

这里我认为有一家之前值得进一步重视的公司。

武汉新芯 XMC

武汉新芯的官方三维集成平台披露了：

双晶圆堆叠。
多晶圆堆叠。
芯片与晶圆异构集成。
TSV。
Cu-Cu Hybrid Bonding。
2018 年完成三片晶圆级堆叠工艺验证。
2020 年成功开发五片晶圆级堆叠工艺。

其 M-stacking 平台还公开了 99.5% 的键合良率指标。
xmcwh.com

这家公司的技术方向与我们现在讨论的多层 ROM 很接近。

长电科技 JCET

长电科技有先进封装、芯粒异构集成、TSV 及多芯片堆叠能力。

公开材料中也有 16 粒芯片堆叠和焊线量产记录。不过焊线堆叠与我们需要的高带宽垂直混合键合属于不同工艺，仍需独立询价验证。
jcetglobal.com
+1

我建议我们的供应链按以下方式组织。

创业团队模型、架构、编译器与权重编码
上海微系统所 / 上海新储二极管 ROM
清华电子系三维金属 ROM
腾芯微 / 芯原标准 ROM IP
中芯国际 / 华力 / 晶合ROM 晶圆制造
武汉新芯 / 长电科技筛选、堆叠与封装
14nm 计算底片
具身智能推理模组

这是建议建立的合作关系，具体工艺授权及商业合作尚待接洽。

七、3,000 美元一片 wafer 的假设还成立吗？

对于普通 28nm 晶圆，我认为这个假设仍然成立。

但是对于我们想要的高密度专用 ROM 晶圆，我建议把 3,000 美元作为争取的目标价，同时增加 4,000 和 5,000 美元的压力测试。

7.1 最新公开晶圆价格参考

2026 年 12 月发布的一份晶圆价格行业研究汇总了 2026 年初的主流代工报价估值。


| Foundry | 工艺 | 300mm 晶圆估算中值 | 估算范围 |
| --- | --- | --- | --- |
| 中芯国际 | 22/28nm | $2,000 | $1,500–2,500 |
| 联电 | 22/28nm | $2,800 | $2,200–3,400 |
| 台积电 | 28nm | $3,000 | $2,550–3,450 |
| 台积电 | 16/12nm | $5,500 | $5,000–6,000 |
| 台积电 | 7nm | $9,500 | $8,100–10,900 |
| 台积电 | 3nm | 约 $20,000 | — |


另外，2022 年一份公开研究中，28nm 晶圆的历史价格估值是 2,891 美元。

两份独立资料都支持此前 3,000 美元的价格量级。它们属于公开行业估算，厂商并未公开本项目的合同价格。
vlsi.kr
+1

这对我们其实是一个好消息。

如果我们能够获得接近国内 28nm 逻辑晶圆估价中值的基础成本，那么在 3,000 美元的目标之内，理论上还有约 1,000 美元的特殊工艺预算。

7.2 为什么 ROM 晶圆有可能更便宜？

独立 ROM Tile 具有一些潜在的制造优势。

不需要高性能 CPU 的复杂标准单元。
可以减少部分逻辑布线需求。
存储阵列高度规则。
可以通过冗余行列、Bank 屏蔽、模型容错恢复可用容量。
不必具备 Flash 的擦除和写入功能。
权重版本稳定时，可以进行大批量重复制造。

但多层金属 ROM 和二极管 ROM 也会引入新的成本。


| 成本项目 | 常规 28nm | 二极管 ROM | 多层金属 ROM |
| --- | --- | --- | --- |
| 基础 CMOS | 有 | 有 | 有 |
| 专用埋层及沟槽 | 通常无 | 可能增加 | 通常无 |
| 高层数金属 | 按工艺配置 | 按设计 | 关键成本 |
| 特殊感知电路 | 较简单 | 需要 | 需要 |
| 权重光罩 | 有 | 有 | 可能多层 |
| 冗余与测试 | 有 | 有 | 有 |
| 三维封装准备 | 单独计价 | 单独计价 | 单独计价 |


因此，我建议在 BP 的成本模型中采用以下三档工程预算。


| 成本情景 | ROM 晶圆价格 | 用途 |
| --- | --- | --- |
| 乐观 | $2,500 | 成熟工艺、大批量、定制步骤少 |
| 目标 | $3,000 | 核心商业目标 |
| 审慎预算 | $4,000 | 专用工艺及扩展金属层 |
| 压力测试 | $5,000 | 高复杂度工艺或初期量产 |


这些属于建议采用的预算情景。

八、重新计算 Qwen4-35B 全专家 ROM 化的经济性

继续沿用之前我们的架构。

14nm 计算底片，400 mm²。
4 组独立 ROM 堆栈。
每颗 ROM Die 面积 80 mm²。
每组底层保留一颗热权重 ROM。
32.212B 路由专家权重全部 ROM 化。
平均每参数 4.125 bit。
10% 容量预留。
剩余 8 GB LPDDR 用于动态计算、KV Cache、LoRA 等。
N-gram 表沿用原方案放在 Flash 中。
8.1 单颗 ROM Die 到底多少钱？

按 300mm 晶圆，80 mm² 裸片，上一版模型估计每片可切割 775 颗。

采用 90% 可用良率，每片约有 698 颗合格裸片。

另计每颗 0.5 美元测试筛选成本。


| 晶圆价格 | 单颗合格 ROM Die 成本 |
| --- | --- |
| $1,500 | $2.65 |
| $2,000 | $3.37 |
| $2,500 | $4.08 |
| $3,000 | $4.80 |
| $3,500 | $5.52 |
| $4,000 | $6.23 |
| $4,500 | $6.95 |
| $5,000 | $7.67 |


如果我们的 ROM 能够做到 100 Mbit/mm²，那么单颗 80 mm² 在扣除 10% 预留后可以提供 900 MB。

对应 3,000 美元晶圆下的存储裸片成本为：

4.80
0.9
=
$
5.33
/
𝐺
𝐵
0.9
4.80
	​

=$5.33/GB

作为比较，CFM 在 2026 年 12 月 15 日公布的 LPDDR5X 价格为：

8 GB 为 $114。
12 GB 为 $175。
16 GB 为 $235。

约合每 GB 14–15 美元。
chinaflashmarket.com

所以，ROM 本身的容量成本确实具有吸引力。

接下来要看多次键合和良率损失会吃掉多少优势。

8.2 不同密度需要多少层？

| ROM 密度 | 单颗净容量 | 专家层数 | 每组含首层总层数 | 总 ROM Die 数 |
| --- | --- | --- | --- | --- |
| 33 Mbit/mm² | 297 MB | 14 | 15 | 60 |
| 44 Mbit/mm² | 396 MB | 11 | 12 | 48 |
| 50 Mbit/mm² | 450 MB | 10 | 11 | 44 |
| 66 Mbit/mm² | 594 MB | 7 | 8 | 32 |
| 77 Mbit/mm² | 693 MB | 6 | 7 | 28 |
| 85 Mbit/mm² | 765 MB | 6 | 7 | 28 |
| 93 Mbit/mm² | 837 MB | 5 | 6 | 24 |
| 100 Mbit/mm² | 900 MB | 5 | 6 | 24 |
| 120 Mbit/mm² | 1,080 MB | 4 | 5 | 20 |


这也是为什么密度提升所带来的经济价值具有明显的阶梯效应。

从 77 提升到 85 Mbit/mm²，虽然存储容量增加了，但仍然需要 6 层专家 ROM。

从 85 提升到 93 Mbit/mm²，就可以直接少掉一整层。

8.3 成本重新测算

继续使用上一版的工程假设。


| 成本参数 | 假设 |
| --- | --- |
| 计算底片晶圆 | $5,000 |
| 计算底片良率 | 70% |
| 专家 ROM 良率 | 90% |
| ROM 层间接合成本 | $2/次 |
| ROM 层间接合良率 | 98.5%/次 |
| 每组堆栈筛选 | $3 |
| 底片与堆栈接合 | $5/组 |
| 基板、封装、终测 | 沿用原表 |
| LPDDR5X 8 GB | $114 |
| LPDDR5X 24 GB | $350 |
| 汇率 | 6.706 |


其中 ROM 特殊工艺、层间加工价格和良率均为尚待供应商确认的工程假设。

完整模组制造成本如下，单位为人民币。


| ROM 密度 | $2,500/片 | $3,000/片 | $3,500/片 | $4,000/片 | $5,000/片 |
| --- | --- | --- | --- | --- | --- |
| 66 Mbit/mm² | 4,146 | 4,310 | 4,474 | 4,637 | 4,965 |
| 77 Mbit/mm² | 3,926 | 4,064 | 4,202 | 4,341 | 4,617 |
| 93–100 Mbit/mm² | 3,712 | 3,825 | 3,939 | 4,052 | 4,279 |
| 原 24 GB LPDDR 方案 | 4,240 | 4,240 | 4,240 | 4,240 | 4,240 |


这个结果改变了我对项目的一个判断。

我们其实没有必要把 3,000 美元一片晶圆当作不可突破的限制。

只要能够达到足够的密度，4,000 美元一片晶圆依然有竞争力。

反推晶圆价格上限

| ROM 密度 | 每组专家层数 | 与 24 GB 方案持平的晶圆价格 |
| --- | --- | --- |
| 66 Mbit/mm² | 7 | $2,788 |
| 77 Mbit/mm² | 6 | $3,638 |
| 93–100 Mbit/mm² | 5 | $4,829 |


所以在同样的模型规模和量化精度下，我们完全可以接受一片价格更贵、但密度更高的 ROM 晶圆。

例如：

方案 A，28nm，66 Mbit/mm²，$3,000/片，模组成本 ¥4,310。
方案 B，特殊 22/28nm，100 Mbit/mm²，$4,000/片，模组成本 ¥4,052。

后者每片晶圆贵了 33%，最终模组反而便宜了 258 元。

九、还有一个之前我们低估的问题，年度更新权重的光罩成本

你之前提出的观点非常重要。

模型参数规模可以相对固定，每年通过蒸馏新的 frontier model，更换 ROM 的 mask，延续同一代计算底片的产品生命周期。

这个商业模式成立的关键之一，就是每次更换模型究竟需要多少张新光罩。

假设我们使用五层专家 ROM。

4 组 ROM。
每组 5 层专家。
总计 20 颗内容不同的专家 ROM。
每颗 80 mm²。
总编码图形面积 1,600 mm²。

以 ASML 常见的 26 × 33 mm 最大曝光视场为例，单个曝光场面积约为 858 mm²。
DUV lithography systems

因此，即便能够理想拼版，也有以下光罩数量下限。


| 专家层数 | 不同内容的 ROM 数量 | 数据图形总面积 | 每个变化编码层至少需要的光罩 |
| --- | --- | --- | --- |
| 5 层 | 20 | 1,600 mm² | 2 张 |
| 6 层 | 24 | 1,920 mm² | 3 张 |
| 7 层 | 28 | 2,240 mm² | 3 张 |


如果采用接触孔或单层 Via 编码，我们有机会将模型更换控制在很少的工艺层上。

如果采用多层金属电容编码，则必须确认权重变化是否涉及多个金属物理层。若多个编码层都需要重新制作光罩，年度更新成本可能显著增加。

这会形成一个非常有意思的技术权衡。


| 技术路线 | 密度潜力 | 年度模型换版难度 |
| --- | --- | --- |
| 单层 Via ROM | 较低 | 低 |
| 二极管接触孔 ROM | 中高 | 有机会保持较低 |
| 多层金属电容 ROM | 很高 | 取决于参与编码的金属层数 |
| 稀疏逻辑综合 ROM | 取决于权重分布 | 可能涉及更大范围重新布局 |


按刚才 100 Mbit/mm²、4,000 美元晶圆的情景，每套模组可以节约约 188 元。


| 单一版本出货量 | 可以承受的新增换版、验证及研发预算上限 |
| --- | --- |
| 1 万套 | 188 万元 |
| 5 万套 | 941 万元 |
| 10 万套 | 1,883 万元 |
| 50 万套 | 9,413 万元 |
| 100 万套 | 1.88 亿元 |


以上预算是将全部制造成本差额用于年度更新时的持平上限，尚未给其他利润要求留下空间。

这也说明，ROM 架构与规模化销售之间有非常强的正反馈关系。

十、我建议公司接下来如何推进

经过这次调研，我会把整个技术路线调整为三条并行研发任务。

路线 A：22/28nm 专用二极管 Mask ROM

优先级最高的工程验证路线。

目标指标：


| 参数 | 目标 |
| --- | --- |
| 工艺 | 22/28nm |
| ROM Tile | 80 mm² |
| 毛密度 | 77–100 Mbit/mm² |
| 单颗净容量 | 693–900 MB |
| 晶圆价格 | $2,500–4,000 |
| 编码层 | 优先单层接触孔或 Via |
| 核心合作对象 | 上海微系统所、上海新储、中芯国际 |


首先确认原有工艺模块、二极管单元以及相关技术团队是否可以复用。

路线 B：28nm 多层金属 ROM

最有颠覆潜力的长期技术路线。

重点合作对象为清华大学电子系及国内能够提供高层数金属互连的晶圆厂。

我们的研究重点应该放在：

将存算一体 ROM 改造成独立高密度权重存储裸片。
将译码、局部计算和部分控制电路移到计算底片。
利用真实模型权重分布设计编码。
通过模型训练容忍部分存储误差。
研究如何减少年度更新时需要变化的金属层。
路线 C：ROM-aware Model Architecture

这是我们团队最应该掌握在自己手中的核心技术。

包括此前讨论的：

Looped Transformer。
每轮循环不同的 LoRA。
ROM 固化共享权重。
专家混合精度量化。
权重稀疏性与电路共同优化。
基于比特重要性的可靠性设计。
将知识更新放在可更新的外部存储和 RAG 系统。
根据实际 ROM Tile 容量反向设计模型骨干。

我甚至建议直接把以下目标写进模型训练和架构搜索的优化函数中。

min
⁡
𝜃
,
𝐴
,
𝐻
[
𝐿
t
a
s
k
+
𝜆
1
𝐶
R
O
M
+
𝜆
2
𝐸
i
n
f
e
r
e
n
c
e
+
𝜆
3
𝑇
l
a
t
e
n
c
y
+
𝜆
4
𝐶
u
p
d
a
t
e
]
θ,A,H
min
	​

[L
task
	​

+λ
1
	​

C
ROM
	​

+λ
2
	​

E
inference
	​

+λ
3
	​

T
latency
	​

+λ
4
	​

C
update
	​

]

其中 ROM 成本函数明确包含裸片数量和整数堆叠层数。

这意味着，模型团队每完成一次权重压缩，硬件成本模型就可以判断这次改进有没有机会消掉一整层 ROM。

最终判断

做完这次调研，我对这个项目的技术方向比之前更感兴趣，但会修正原来的成本论证。

国内成熟工艺上实现 66–100 Mbit/mm² 的高密度 Mask ROM，值得作为公司的核心研发项目立项。现有公开资料尚不能证明国内已经存在同时满足这一密度和 3,000 美元晶圆价格的现成量产平台。

我们目前已经找到三项有价值的技术基础：

国内 40nm 二极管 ROM 已经有公开的硅验证记录。
国内 28nm 多层金属 ROM 研究展示了超过 160 Mbit/mm² 的阵列密度潜力。
国内已有多晶圆堆叠、Cu-Cu 混合键合和芯片对晶圆集成技术基础。

我认为最值得投资的创业方向，是掌握高密度权重存储器件、模型架构和推理计算底片三者的协同设计能力。

如果最终实现的是：

28nm 专用 ROM 工艺。
75–100 Mbit/mm² 单颗毛密度。
平均 3.125–4.125 bit 的专家权重。
5 层专家 ROM 加 1 层热权重 ROM。
14nm 通用计算底片。
8 GB 动态 LPDDR。
每年一次模型权重换版。

那么即使 ROM 晶圆成本达到 4,000 美元一片，整个具身智能推理模组仍有机会把制造成本控制在 4,000 元人民币左右。

真正决定公司竞争力的指标，是每平方毫米硅片可以承载多少经过验证的机器人智能，以及交付这些智能所需要的制造成本。 这恰好也是拥有模型和芯片协同设计能力的创业团队最有机会建立技术壁垒的地方。

Mask_ROM_Process_Cost_CN.pdf
Mask_ROM_Process_Cost_CN.html

---

## Turn 51

### User *(Msg #102)*

深度调研一下清华的3D-METRO，既然我们可以把计算逻辑放到底片上，单独做纯ROM tile，实际密度可以做到多少？这个需要特殊工艺吗，中芯国际标准的28nm CMOS工艺可以做吗？

### ChatGPT *(Msg #103)*

深入研究清华大学的 3D-METRO 之后，我认为这条路线值得我们投入一支专门的存储电路设计团队。它与我们之前提出的 14nm 计算底片 + 28nm 独立 ROM Tile + 多层堆叠 + 模型架构协同优化 的思路高度契合。

这次调研还发现了两个上一版报告没有充分考虑的细节。

清华已经将部分外围选择电路放在金属存储阵列的正下方，这为我们进一步提高纯 ROM 裸片的面积利用率提供了基础。
清华采用的是 13 层金属的 28nm CMOS 工艺环境。中芯国际公开的 28nm 历史工艺资料展示过 10 层金属配置。金属层数、间距及可用的存储平面将直接决定我们的实际密度。

我重新做了一份专项技术报告，并建立了单独的密度估算模型。

3D_METRO_ROM_Tile_SMIC28_CN.pdf
 — 6 页专项技术调研，包含器件结构、工艺兼容性、面积预算、读出可靠性和流片验证方案。
3D_METRO_ROM_Tile_SMIC28_CN.html
 — 第 6 页可以修改金属存储平面、外围面积、冗余、权重位宽等参数，实时计算 ROM 密度和堆叠层数。
一、先给出我的判断

| 核心问题 | 调研后的判断 |
| --- | --- |
| 是否需要特殊存储晶体管？ | 不需要 |
| 是否需要 Flash 工艺？ | 不需要 |
| 是否需要 DRAM 深沟槽电容？ | 不需要 |
| 是否需要特殊沉积的存储材料？ | 按现有设计原理不需要 |
| 是否需要专用 MIM 电容工艺？ | 按作者公开的寄生电容方案不需要 |
| 是否可以利用普通 CMOS 金属互连实现？ | 可以，清华团队的研究明确支持这一点 |
| 中芯国际普通 28nm 能否实现这种架构？ | 原理上兼容，值得直接进入 PDK 版图验证 |
| 能否在中芯国际原样实现清华的 165.6 Mbit/mm²？ | 尚无充分依据，首先要确认金属层配置 |
| 计算逻辑移走后的独立 ROM Tile 密度 | 建议首轮工程预算按 50–70 Mbit/mm² |
| 重点优化后的研发目标 | 77–100 Mbit/mm² |
| 更高的密度潜力 | 若能复现六个有效存储平面，模型估算可超过 100 Mbit/mm² |


后面三个密度区间来自本次重新建立的参数化面积模型。清华尚未公开我们这种独立 ROM 裸片的实际硅测结果。

最重要的结论是，我们有机会利用成熟逻辑工艺，通过电路设计和金属层布局创新，获得接近先进制程单晶体管 ROM 的存储密度。

这对一家中国大陆的推理芯片创业公司非常有意义。

二、清华的 3D-METRO 到底是怎么实现的？

原论文为 2025 年 ASP-DAC 的：

3D-METRO: Deploy Large-Scale Transformer Model on A Chip Using Transistor-Less 3D-Metal-ROM-Based Compute-in-Memory Macro

作者包括清华大学陈一鸣、杜禧瑞、尹国栋、唐文俊、刘永攀、杨华中和李学清等。

我还核对了以下两份对我们更有工程参考价值的资料。

ASP-DAC 2025 作者现场演讲完整幻灯片
清华团队《ROM-SRAM 混合存内计算架构综述》

其中，作者的技术报告第 14–17、19–23、25 页尤其值得仔细研究。
tsys.jp
+2

2.1 传统芯片的面积是怎么被浪费的？

一颗现代 CMOS 芯片大体上可以分成两个部分。

FEOL，前道工艺，用于制造晶体管。
BEOL，后道互连工艺，用于制造多层金属布线及其间的绝缘介质。

传统 SRAM、普通 Mask ROM、逻辑电路，主要争夺的是底部晶体管层的面积。

但即便在 28nm 芯片上，晶体管的上方也可以有很多层金属。

3D-METRO 的核心创新是，直接利用这些金属层的三维空间承载固定权重。

独立 28nm ROM Tile
上部金属存储阵列
中部金属存储阵列
下部金属存储阵列
晶体管层选通、译码、感放、校准
数字权重接口Hybrid Bonding
14nm 计算底片MAC、Attention、MoE、SRAM

金属层上存储数据，晶体管层负责读出数据，两者可以在平面投影面积上重叠。

这一点正是提高密度的关键。

传统单晶体管 ROM 的密度主要取决于晶体管能够做到多小。

这种 ROM 的密度还取决于金属互连的精细程度，以及能够利用多少层金属。

2.2 大白话解释一下，金属怎么存储 0 和 1？

假设在芯片里面有三根导线。

一根字线 WL。
一根位线 BL。
一根互补位线 BLB。

金属线之间即使没有直接连接，也会因为距离较近而产生寄生电容。

如果两根导线之间的距离不同、重叠面积不同，产生的电容就不同。

清华的方案在一个存储单元里设计一大一小两个电容。


| 存储的数据 | WL 与 BL 之间 | WL 与 BLB 之间 |
| --- | --- | --- |
| 0 | 小电容 | 大电容 |
| 1 | 大电容 | 小电容 |


当字线电压发生变化时，两根位线上感应出的电压也会不同。

感知放大器只要判断哪边的电压更高，就能读出存储的数据。

存储 1
存储 0
字线
大电容
小电容
BL
BLB
字线
小电容
大电容
BL
BLB

数据永久保存在金属的几何结构之中。

断电以后，金属的形状不会改变，所以数据也不会丢失。读取时才需要产生电压变化。

整个存储单元可以不使用晶体管。

这也是论文标题中 Transistor-Less 的含义。译码、选通和读出电路仍然需要晶体管。

清华团队在后续综述中进一步明确指出，ROM 块可以完全通过金属层实现，能够放置在外围电路上方，并利用原生 CMOS 工艺进行三维堆叠。

2.3 清华提出了两种具体的物理结构

| 结构 | Shower Type | Pillar Type |
| --- | --- | --- |
| 中文理解 | 淋浴头式结构 | 柱状结构 |
| 原理 | 改变金属之间的距离形成电容差 | 利用金属侧壁的耦合电容 |
| 核心设计参数 | 间距、重叠面积、局部金属形状 | 柱状金属高度、侧壁间距和耦合面积 |
| 需要重点检查 | 通孔、金属包围和最小间距规则 | 连续通孔、相邻导线干扰及电容偏差 |
| 工艺基础 | CMOS 金属互连 | CMOS 金属互连 |


两种结构的原始设计图见作者报告第 15 页。

我认为我们完全可以在同一次 MPW 流片中同时验证这两种结构。

三、清华的 165.6 Mbit/mm² 到底是什么密度？

这是整个项目最需要搞清楚的问题。

我这次重新分析了作者的实验配置和面积分解，也找到了作者团队后续英文综述中的对照表。

其表格明确将 3D-METRO 标注为 Simulation Data。因此这个结果目前应当作为电路和架构仿真的技术参考。
researchgate.net

3.1 原论文的三个不同密度

| 指标 | 清华公开数据 |
| --- | --- |
| CMOS 工艺 | 28nm |
| 金属层数 | 13 |
| 存储阵列最高密度 | 165.6 Mbit/mm² |
| 整个系统面积 | 300 mm² |
| ROM-CiM 面积 | 155 mm² |
| SRAM-CiM 面积 | 53 mm² |
| SRAM Buffer 面积 | 80 mm² |
| 片上权重 | 3,342 Mbit |
| 系统标注权重密度 | 1,160 Mbit/cm² |


我们可以据此重新计算。

第一层，纯金属存储阵列密度
𝐷
a
r
r
a
y
=
165.6
 
M
b
i
t
/
m
m
2
D
array
	​

=165.6 Mbit/mm
2
第二层，包含计算和读出电路的 ROM 存算区域

即使把全部 3,342 Mbit 权重都归入 ROM 区域，也只能得到：

𝐷
R
O
M
−
C
i
M
≤
3342
155
=
21.56
 
M
b
i
t
/
m
m
2
D
ROM−CiM
	​

≤
155
3342
	​

=21.56 Mbit/mm
2
第三层，整个推理系统的权重密度
𝐷
s
y
s
t
e
m
=
3342
300
=
11.14
 
M
b
i
t
/
m
m
2
D
system
	​

=
300
3342
	​

=11.14 Mbit/mm
2

顺便发现一个细节，原报告三个主要模块的面积相加为：

155
+
53
+
80
=
288
 
m
m
2
155+53+80=288 mm
2

如果按这个面积计算：

3342
/
288
=
11.60
 
M
b
i
t
/
m
m
2
3342/288=11.60 Mbit/mm
2

恰好与作者给出的 1,160 Mbit/cm² 一致。

因此，几个密度可以放在一起理解。


| 密度口径 | Mbit/mm² |
| --- | --- |
| 纯金属存储阵列 | 165.6 |
| 包括局部计算的 ROM-CiM 区域 | ≤21.56 |
| 包括 SRAM 等模块的整个系统 | 11.14–11.60 |
| 我们设想的独立 ROM Tile | 待通过独立存储宏设计验证 |


你的想法正好切入了这三个数字之间的巨大空间。

清华团队的研究目标是高密度存算一体。我们的目标是利用独立的成熟工艺裸片，最大化单位成本可以提供的固定权重容量和读取带宽。

因此我们有理由重新设计整个 ROM 的外围结构。

四、把计算逻辑移走以后，到底能节省多少面积？

这里需要进一步拆分清华的电路。


| 功能模块 | 是否需要留在 ROM Tile | 原因 |
| --- | --- | --- |
| 金属存储阵列 | 必须保留 | 承载权重 |
| 局部字线驱动 | 保留 | 驱动阵列 |
| 局部选择器 MUX | 保留 | 选择目标存储单元 |
| 位线预充电 | 保留 | 建立读取初始条件 |
| Sense Amplifier | 建议保留 | 放大微弱的电压差 |
| Local Recovering Unit | 建议保留 | 校准感放失调及读取误差 |
| 行列地址生成逻辑 | 部分下移 | 可由计算底片统一调度 |
| ECC | 两者均可 | 取决于接口和容错策略 |
| 乘法器 | 下移 | 计算底片统一设计 |
| 加法树 | 下移 | 计算底片统一设计 |
| 激活函数 | 下移 | 与模型内核共同优化 |
| Attention | 下移 | 属于动态计算 |
| KV Cache | 下移 | SRAM/LPDDR |
| LoRA | 下移 | 动态参数 |
| 专家路由 | 下移 | 动态计算 |
| 中间结果缓存 | 下移 | 计算底片 SRAM |


这样一来，上层 ROM Tile 内部只需要完成从物理编码到数字权重的转换。

一个重要发现，部分外围电路已经能够藏在金属阵列下面

清华作者在演讲第 25 页专门讨论了外围电路面积。

作者说明，在六个堆叠的 16 × 16 存储阵列下面，可以完整部署对应的外围 MUX。

这个发现非常重要。

它意味着部分外围电路的面积可以与金属阵列重叠。

因此，独立 ROM Tile 更合理的面积模型是：

𝐴
t
i
l
e
=
max
⁡
(
𝐴
m
e
t
a
l
,
𝐴
u
n
d
e
r
l
y
i
n
g
)
+
𝐴
e
x
t
r
a
A
tile
	​

=max(A
metal
	​

,A
underlying
	​

)+A
extra
	​


其中：

𝐴
m
e
t
a
l
A
metal
	​

 为金属存储阵列的投影面积。
𝐴
u
n
d
e
r
l
y
i
n
g
A
underlying
	​

 为放在存储阵列下面的晶体管电路面积。
𝐴
e
x
t
r
a
A
extra
	​

 为无法重叠的外围、全局布线、供电及键合等面积。

只要底部的选通和读出电路足够紧凑，它们就可以利用存储阵列下面的空间。

这会比简单地将阵列面积与所有外围电路面积相加更有效率。

五、重新建立一个独立纯 ROM Tile 密度模型

这是这次调研最核心的计算部分。

5.1 先估算一个等效存储平面的密度

清华资料讨论了六个垂直堆叠的 16 × 16 阵列。

我们先假设论文的峰值密度对应六个这样的等效存储平面，用于建立第一轮工程模型。

𝐷
p
l
a
n
e
=
165.6
6
=
27.6
 
M
b
i
t
/
m
m
2
D
plane
	​

=
6
165.6
	​

=27.6 Mbit/mm
2

那么一个 16 × 16 的参考存储块所对应的平面面积为：

𝐴
0
=
16
×
16
27.6
=
9.275
 
𝜇
m
2
A
0
	​

=
27.6
16×16
	​

=9.275 μm
2

大约相当于 3.05 μm × 3.05 μm。

这里的六平面归一化是我的建模假设。作者没有公开足够详细的逐层版图，无法确认每个存储平面的实际密度完全相同。

5.2 加入实际工程开销

定义三个关键参数。


| 参数 | 含义 | 本次基准假设 |
| --- | --- | --- |
| N | 有效存储平面数 | 3–6 |
| k | 包含局部感放、译码和布线后的面积倍数 | 1.35 |
| g | 整颗裸片可用于排布存储宏的面积比例 | 85% |


85% 意味着在 80 mm² 的 ROM Tile 上，预留 12 mm² 用于全局控制、供电、测试、键合区域、TSV 禁布区和边缘结构。

由此得到：

𝐷
t
i
l
e
=
27.6
×
𝑁
×
𝑔
𝑘
D
tile
	​

=27.6×N×
k
g
	​

	​


其中局部面积增加 20%、35%、50% 分别作为三个设计敏感性情景。

5.3 不同设计下，可以达到的单颗 ROM 密度

单位为 Mbit/mm²。


| 有效存储平面 | 局部面积增加 20% | 增加 35% | 增加 50% |
| --- | --- | --- | --- |
| 2 层 | 39.10 | 34.76 | 31.28 |
| 3 层 | 58.65 | 52.13 | 46.92 |
| 4 层 | 78.20 | 69.51 | 62.56 |
| 5 层 | 97.75 | 86.89 | 78.20 |
| 6 层 | 117.30 | 104.27 | 93.84 |


这张表给了我们比上一版直接取 60% 阵列利用率更有用的判断依据。

如果中芯国际能够支持四个等效存储平面

我们可以先争取：

62–78 Mbit/mm²。

如果能够支持五个等效存储平面

研发目标可以提高到：

78–98 Mbit/mm²。

如果能够完整复现清华方案的六平面结构

研发目标可以达到：

94–117 Mbit/mm²。

这些都是有明确前提的面积敏感性结果。现在最大的未知量就是中芯国际 28nm 工艺实际上能提供多少有效存储平面，以及读出电路能否控制在上述面积开销内。

六、中芯国际的标准 28nm CMOS 工艺到底能不能做？

我认为应该直接选择中芯国际标准 28nm 逻辑工艺开展第一轮验证。

支持这个判断的理由，是 3D-METRO 的主要创新发生在 CMOS 金属互连的几何结构与读出电路层面。

6.1 中芯国际现有的工艺基础

中芯国际已经公开的 28nm 技术包括：

28nm PolySiON。
28nm HKMG。
28HKC+。
28nm ULL/ULP 等低功耗工艺平台。

中芯国际的相关报告也显示，28nm 超低漏电平台已经发布 PDK 1.0，并且有先导客户进入量产。
smics.com
+2

这些工艺所具备的基础条件包括 CMOS 晶体管、低介电常数材料、铜互连、通孔和常规模拟数字电路。

从 3D-METRO 的存储机理出发，这些基础器件已经具备研究所需的核心条件。

6.2 真正的问题是中芯国际提供多少层金属

我特意查阅了中芯国际的招股材料和历史工艺介绍。


| 工艺平台 | 公开信息 |
| --- | --- |
| 清华 3D-METRO | 28nm CMOS，13 层金属 |
| 中芯国际 28nm 历史技术资料 | 1P10M，即一层多晶硅、10 层金属 |
| 中芯国际 14nm 招股材料 | 最多支持 13 层金属互连 |
| 中芯国际当前 28nm 全部可选 BEOL 配置 | 需要向晶圆厂确认 |


中芯国际 2020 年的招股意向书明确把最多 13 层金属互连列在 14nm 工艺条目下。另一份引用中芯技术资料的行业报告，在 28nm 技术介绍中展示了 1P10M 配置。
hkexnews.hk

这里不能直接得出中芯国际 28nm 只能做 10 层的结论。当前能够对客户开放哪些组合，需要查具体版本的 PDK 和 MPW 选项。

更重要的是，10 层金属不等于可以做五层相同密度的存储阵列。

因为金属层的物理特性存在明显区别。


| 金属层类型 | 通常承担的功能 | 作为 ROM 的价值 |
| --- | --- | --- |
| 底层精细金属 | 晶体管本地连接 | 密度高，但需要给下方电路让出空间 |
| 中间精细金属 | 局部及中距离互连 | 最值得优先利用 |
| 中高层金属 | 长距离互连 | 需要看实际间距和电容 |
| 厚顶层金属 | 电源网络、全局信号 | 一般存储密度较低 |
| RDL | 封装重布线 | 主要服务封装互连 |


假设某个上层金属的水平和垂直间距均变成参考层的两倍，那么相同面积能够容纳的存储单元就只剩四分之一。

所以真正需要向中芯国际提出的问题是：

28nm 平台上有多少层能够以足够小的金属节距，形成可靠、可重复的差分耦合电容？

这比单纯问多少层 Metal 更关键。

七、这种方案到底需要哪些特殊工艺？

我会把涉及的工艺分成三个等级。


| 工艺内容 | 是否需要额外工艺开发 | 判断 |
| --- | --- | --- |
| 普通 CMOS 晶体管 | 无须 | 标准工艺 |
| 普通金属线 | 无须 | 标准 BEOL |
| 普通通孔 | 无须 | 标准 BEOL |
| 利用寄生电容编码 | 主要需要定制版图 | 核心设计创新 |
| StrongARM 感放 | 主要需要定制模拟电路 | 标准晶体管实现 |
| 电容失配补偿 | 主要需要电路设计 | 可集成 |
| 局部特殊金属图形 | 视 DRC 而定 | 需要验证 |
| 连续多层通孔 | 视工艺规则而定 | 需要验证 |
| 增加额外精细金属层 | 可能需要 | 晶圆厂评估 |
| Hybrid Bonding | 需要额外加工 | 先进封装 |
| TSV、减薄、背面互连 | 多层堆叠需要评估 | 先进封装 |


我们的理想情况是：

使用标准 CMOS 制造流程、高度定制的全定制存储宏，以及独立的先进封装流程。

这样可以避免开发一种全新的存储器材料或晶体管工艺。

但即使所有设计规则都能通过，还存在一个容易忽略的问题。

金属填充（Dummy Metal Fill）

晶圆厂为了控制化学机械抛光 CMP 的均匀性，需要保证局部金属密度满足要求。

通常会自动或按规则在空白位置增加金属填充。

在普通数字逻辑中，这主要影响寄生电容和时序。

在 3D-METRO 中，寄生电容本身就是存储数据的物理载体。

如果自动填充改变了某一侧的耦合电容，就可能缩小甚至破坏存储的读出窗口。金属填充对耦合电容的影响在已有集成电路研究中也有明确讨论。
cecs.uci.edu

因此，我们需要把以下问题作为存储单元设计的一部分。

局部金属密度。
对称填充。
三维寄生电容提取。
通孔寄生。
层间耦合。
工艺变化下的读出误差。

这可能成为我们自己的电路设计壁垒。

八、为什么不把感放也移到计算底片，让 ROM 成为真正的纯金属裸片？

我也考虑了这个更激进的方案。

假设我们希望 ROM Tile 上连译码器和感放都没有，完全是金属线形成的电容阵列。

那么问题就变成上下芯片之间到底需要多少个连接点。

以 69.51 Mbit/mm² 的 80 mm² ROM 为例：

69.51
×
80
=
5
,
560.8
 
M
b
i
t
69.51×80=5,560.8 Mbit

每个局部块有四个 16 × 16 等效存储平面。

𝑁
b
l
o
c
k
=
5.56
×
10
9
4
×
16
×
16
≈
543
万个
N
block
	​

=
4×16×16
5.56×10
9
	​

≈543万个

即使每个局部块只引出 16 对差分位线，并且已经在片上完成平面选择，也需要：

543
万
×
16
×
2
≈
1.74
亿
543万×16×2≈1.74亿

个垂直信号连接点。

如果整颗 80 mm² 裸片都拿来放这些连接点，那么间距必须小到：

𝑃
𝑖
𝑡
𝑐
ℎ
≈
0.68
 
𝜇
𝑚
Pitch≈0.68 μm

尚未计算电源、地址信号和测试连接点。

作为参照：

imec 在 2024 年展示了 2 μm Pitch 的 Die-to-Wafer Hybrid Bonding。
imec 与 EVG 在 2026 年展示了 200 nm Pitch 的 Wafer-to-Wafer Hybrid Bonding。

两者的装配方式和适用场景存在明显差异。
imec
+1

另外，微弱电容信号跨越芯片连接点还会引入附加负载。

一阶近似下：

Δ
𝑉
B
L
≈
Δ
𝑉
W
L
𝐶
1
−
𝐶
0
𝐶
t
o
t
a
l
ΔV
BL
	​

≈ΔV
WL
	​

C
total
	​

C
1
	​

−C
0
	​

	​


如果额外的跨片连接使总负载电容增加一倍，那么读出信号幅度就会下降到原来的一半。

所以我会把架构划分为：

14nm 计算底片
28nm ROM Tile
权重分发网络
矩阵计算阵列
Attention 与 MoE 路由
SRAM / KV / LoRA
三维金属 ROM 阵列
局部选通与感放
读出校准、冗余和数字接口
数字权重

将模拟读出局部化，将大规模数字计算集中到底片。

这能够大幅降低我们对于 Hybrid Bonding 间距的要求。

而且金属存储阵列下方本来就存在可利用的晶体管区域，让这部分晶体管负责感放和读出非常合适。

九、清华方案还有一个真正的技术挑战，误码率

我认为这是比裸片面积更加优先的验证项目。

清华作者报告第 20 页给出了存储密度、感知裕量及误码率的关系。

在约 165.6 Mbit/mm² 的最高密度附近，模拟误码率约为 0.54%–0.57%。

这一结果需要进一步研究其校准条件、误码分布以及模型实际容错能力。

假设以 0.55% 的独立随机误码率做压力测试。

对于一个 256 bit 的数据块，平均错误数为：

256
×
0.0055
=
1.408
256×0.0055=1.408

出现两个及以上错误的概率约为：

𝑃
(
𝑋
≥
2
)
≈
41.1
%
P(X≥2)≈41.1%

仅仅使用普通的单比特纠错显然承受不了这种误码水平。

但这恰好给模型与硬件协同设计留下了空间。

9.1 不同权重 bit 的重要性完全不同

以 4bit 量化权重为例。


| Bit | 对模型权重的影响 | 可以采用的保护策略 |
| --- | --- | --- |
| 符号位 | 极高 | 更大的电容差、额外保护 |
| MSB | 高 | 高可靠性单元 |
| 中间位 | 中等 | 常规差分单元 |
| LSB | 较低 | 优先追求密度 |
| 量化 Scale | 极高 | 强纠错或独立可靠存储 |
| 专家路由参数 | 极高 | 单独设计存储区域 |


我们不需要强制所有的模型参数使用同样的电路结构和可靠性规格。

完全可以结合：

Bit-aware Quantization。
误码感知训练。
混合精度。
重要权重冗余。
感放失调校准。
坏块映射。
量化分组重排。

将物理层的非理想性纳入模型训练。

在这一点上，清华团队也已经提出低位权重可以使用不同的、更节能的设计，并研究了模型任务精度与电路可靠性的权衡。

我们的研究可以顺着这条路线进一步推进到具身智能模型。

十、代回我们的 Qwen4-35B，实际需要多少 ROM 层？

继续采用之前的设计。

400 mm² 计算底片。
四组独立 ROM Stack。
每颗 80 mm²。
32.212B 路由专家参数。
每参数平均 4.125 bit。
预留 10% 容量。
每组额外一层热权重 ROM。

根据上述模型计算：


| 有效金属存储平面 | 单颗毛密度 | 单颗净容量 | 专家 ROM 层数 | 加热权重后总层数 |
| --- | --- | --- | --- | --- |
| 3，基准开销 | 52.13 | 469 MB | 9 | 10 |
| 4，较大开销 | 62.56 | 563 MB | 8 | 9 |
| 4，基准开销 | 69.51 | 626 MB | 7 | 8 |
| 4，低开销 | 78.20 | 704 MB | 6 | 7 |
| 5，基准开销 | 86.89 | 782 MB | 6 | 7 |
| 5，低开销 | 97.75 | 880 MB | 5 | 6 |
| 6，基准开销 | 104.27 | 938 MB | 5 | 6 |


密度单位为 Mbit/mm²。

这里我发现一个更值得我们投入的方向。

如果不追求 100 Mbit/mm²，转而优化模型位宽呢？

| ROM 密度 | 4.125 bit | 3.5 bit | 3.125 bit |
| --- | --- | --- | --- |
| 52.13 Mbit/mm² | 9 层 | 8 层 | 7 层 |
| 69.51 Mbit/mm² | 7 层 | 6 层 | 6 层 |
| 78.20 Mbit/mm² | 6 层 | 6 层 | 5 层 |
| 86.89 Mbit/mm² | 6 层 | 5 层 | 5 层 |
| 97.75 Mbit/mm² | 5 层 | 5 层 | 4 层 |
| 104.27 Mbit/mm² | 5 层 | 4 层 | 4 层 |


表中只计算专家层数，平均位宽包含量化元数据。

这就形成了一个非常有价值的协同设计目标。

如果中芯国际标准 28nm 工艺能够实现 78 Mbit/mm² 左右的 ROM 密度，同时我们能够通过蒸馏和量化把路由专家平均压缩到 3.125 bit，就可以实现原本需要 93–100 Mbit/mm² 才能达到的五层专家 ROM。

而 3.125 bit 对模型能力的影响，可以通过我们自己的模型训练、蒸馏和机器人任务评测来验证。

这条路线降低了对晶圆厂特殊工艺的依赖。

十一、下一步应该如何向清华和中芯国际验证？

我会直接围绕一个 8 Mibit 的独立高密度 ROM Macro 开展第一阶段设计。

无需一开始就做 80 mm² 的大型 ROM 芯片。

只要先拿到一个包含完整读出功能的存储宏，就能相当有效地判断整个项目的面积经济性。

11.1 给清华团队的技术问题
165.6 Mbit/mm² 对应几个实际存储平面？
原始 13 层金属中，哪些层用于 WL、BL、BLB，哪些用于外围逻辑？
每个 16 × 16 Block 的实际物理尺寸是多少？
六层堆叠结构下面，除了 MUX，还能否容纳 Sense Amplifier 和 Local Recovering Unit？
去掉 Local Computing Unit 后，独立读出 ROM Macro 的面积是多少？
0.54%–0.57% 的误码率对应校准前还是校准后？
有没有进行过完整的版图寄生提取，以及实际 test chip 流片？
权重发生变化后，具体需要重新制造多少张金属或 Via 光罩？

其中我最关注第 5、第 6 和第 8 个问题。

11.2 给中芯国际的技术需求

| 技术项目 | 需要确认的内容 |
| --- | --- |
| 28nm 平台 | 28HKC+、28PS、28ULL 等可选版本 |
| BEOL | 允许的最大金属层数和具体组合 |
| Metal Pitch | 每层的最小线宽、线距和方向 |
| Via | 连续堆叠规则、包围尺寸 |
| 介质 | 金属层间介电常数及厚度 |
| 寄生提取 | 是否支持精细的互耦电容及三维电场复核 |
| Dummy Fill | 能否在阵列中采用经过验证的定制填充结构 |
| MPW | 可选择的金属层组合与量产差异 |
| 量产价格 | 基础晶圆、增加金属层、编码光罩分别报价 |
| 先进封装 | 背磨、TSV、Hybrid Bonding 兼容性 |

11.3 一个可以直接验收的面积指标

假设我们要求设计一个容量为 8,388,608 bit 的物理存储宏，完整包含译码、MUX、感放、失调校准等电路。

仍然按照整颗裸片 85% 面积用于 ROM 宏计算。


| 目标整片密度 | 要求完整 ROM 宏密度 | 8 Mibit 宏最大面积 |
| --- | --- | --- |
| 50 Mbit/mm² | 58.82 Mbit/mm² | 0.14261 mm² |
| 66 Mbit/mm² | 77.65 Mbit/mm² | 0.10803 mm² |
| 77 Mbit/mm² | 90.59 Mbit/mm² | 0.09260 mm² |
| 93 Mbit/mm² | 109.41 Mbit/mm² | 0.07667 mm² |
| 100 Mbit/mm² | 117.65 Mbit/mm² | 0.07130 mm² |


只要清华团队或者我们自己的存储器设计团队能够在中芯国际 28nm PDK 下，做出一个面积小于 0.0926 mm²、包含完整读出功能的 8 Mibit ROM Macro，并通过读出可靠性验证，77 Mbit/mm² 的整片设计目标就有了直接的工程依据。

这个验收方法也摆脱了我们目前对论文究竟使用几个等效存储平面的推测。

十二、这项调研对创业公司技术路线的影响

我现在会把我们的产品架构进一步明确成三层技术体系。


| 技术层次 | 核心研发内容 | 竞争壁垒 |
| --- | --- | --- |
| 模型层 | Looped Transformer、MoE、蒸馏、混合精度、误码感知训练 | 每一个 ROM bit 所承载的智能 |
| 存储层 | 三维金属 ROM、差分电容编码、感放、冗余和权重编译 | 每平方毫米存储的有效权重 |
| 计算层 | 专用矩阵计算、动态 Attention、KV、LoRA、专家调度及内核优化 | 每瓦能够执行的有效推理 |


这三层之间可以直接建立联合优化目标。

单位硅面积模型能力
=
物理存储密度
×
每 bit 模型能力
×
权重复用效率
单位硅面积模型能力=物理存储密度×每 bit 模型能力×权重复用效率
	​


这个表达式是指导研发的概念模型，最终必须通过相同功耗和相同任务集下的机器人任务成功率来衡量。

比如：

清华的三维金属 ROM 提升第一项。
模型量化、蒸馏、结构化稀疏提升第二项。
Looped Transformer 和多轮动态 LoRA 提升第三项。

这三项可以共同作用。

最后，我对中芯国际 28nm 路线的具体建议

我会按照下面的规格启动第一阶段。


| 设计项目 | 第一代目标 |
| --- | --- |
| ROM 工艺 | 中芯国际标准 28nm CMOS |
| 存储结构 | 参考 3D-METRO 的差分金属电容 ROM |
| 有效金属存储平面 | 争取 4–5 个 |
| ROM Tile 面积 | 80 mm² |
| 目标整片毛密度 | 77–90 Mbit/mm² |
| 单颗净容量 | 693–810 MB |
| 专家平均位宽 | 3.125–3.5 bit |
| 专家 ROM 堆叠 | 5–6 层 |
| 热权重 ROM | 1 层 |
| 计算底片 | 14nm，400 mm² |
| ROM 晶圆目标成本 | $3,000/片 |
| ROM 晶圆压力测试 | $4,000/片 |
| 动态内存 | 8 GB LPDDR，按模型工作集复核 |
| 技术验证起点 | 8 Mibit 独立 ROM Macro |


我尤其看重这条路线的一点，如果我们把创新集中在普通 CMOS 的金属互连层、读出电路和模型编码上，就有机会绕开开发全新存储工艺所需的巨大资本投入和漫长的工艺研发周期。

一家 Fabless 创业公司可以掌握自己的高密度存储器 IP、权重到金属版图的编译器、模型蒸馏体系和计算芯片架构，同时利用国内已经存在的 28nm 制造能力。

这比单独开发一颗推理 ASIC 更有技术纵深，也更能发挥你们团队在模型和硬件 codesign 上的优势。

3D_METRO_ROM_Tile_SMIC28_CN.pdf
3D_METRO_ROM_Tile_SMIC28_CN.html

---

## Turn 52

### User *(Msg #104)*

既然中芯国际14nm可以支持13层金属，为什么不直接用14nm做3D-METRO的ROM tile呢？考虑到金属间距更小，密度可以做到多少，算上wafer成本和减少的stacking层数，和28nm比哪个更划算？另外看看清华metro-3d团队的人员或实验室是否已经在商业化这个技术了

### ChatGPT *(Msg #105)*

我重新测算之后，认为中芯国际 14nm 应该从此前的备选方案提升为 ROM Tile 的优先验证方案。

之前倾向于使用 28nm 制造 ROM，主要考虑的是成熟工艺的晶圆成本。但随着我们引入清华 3D-METRO 的技术路线，整个经济模型发生了变化。

14nm 同时具备三个潜在优势。

更多的金属互连层，可以增加垂直方向的存储容量。
更小的金属间距，可以增加水平方向的存储密度。
更小的 FinFET 外围电路，可以减少译码、感放和校准电路所占用的面积。

这三个优势共同作用，有机会把原来需要 6–8 层 ROM 的设计压缩到 3–5 层。

另外，我也调查了清华李学清团队的科研经费、专利、产业合作及相关创业公司的情况，发现了一些值得进一步跟进的线索。

完整报告和交互式计算器已经生成。

3D_METRO_SMIC_14nm_vs_28nm_CN.html
 — 第 6 页可以实时修改两种工艺的密度、晶圆价格、良率、量化位宽、键合成本和新增研发摊销。
一、核心结论

在维持我们之前的产品架构和模型规模的情况下，我得到以下结果。


| 核心指标 | 中芯 28nm | 中芯 14nm |
| --- | --- | --- |
| 公开金属层配置 | 10 层历史配置 | 最多 13 层 |
| 参考金属间距 | 90 nm | 64–80 nm |
| 基准设计密度 | 69.5 Mbit/mm² | 135.8 Mbit/mm² |
| 高密度设计目标 | 86–98 Mbit/mm² | 153–165 Mbit/mm² |
| 单颗 ROM 面积 | 80 mm² | 80 mm² |
| 单颗净容量，基准情景 | 626 MB | 1,222 MB |
| 专家 ROM 堆叠层数 | 7 | 4 |
| 每组含热权重总层数 | 8 | 5 |
| 每套 ROM 裸片总数 | 32 | 20 |
| 晶圆预算 | $3,000 | $5,000 |
| ROM 裸片良率假设 | 90% | 85% |
| 整套模组制造成本 | ¥4,310 | ¥4,004 |


其中，金属间距是参考行业论文建立的设计参数，密度是基于清华阵列仿真结果的工程估算，晶圆价格和良率属于本次测算假设，均没有取得中芯国际对这一特定设计的正式确认。

14nm 晶圆即使比 28nm 贵 67%，依然有机会让最终模组便宜约 306 元。

如果 14nm 能够把专家 ROM 进一步降低到三层，模组制造成本可以下降到约 3,671 元。

但是，如果 28nm 同样得到充分优化，双方的成本差距会缩小。这个问题后面会单独比较。

二、中芯国际 14nm 确实支持 13 层金属

这次我重新查阅了中芯国际在香港交易所披露的招股意向书。

其第 181 页附近的核心技术介绍明确列出了 14nm 工艺的几个特点。

FinFET 器件。
多重曝光图形技术。
高介电常数金属栅极。
多种阈值电压器件。
低介电常数介质铜互连。
最多支持 13 层金属互连。

28nm 则采用另一套工艺平台。历史公开资料中可以看到 1P10M 的配置。
hkexnews.hk

原始材料：

中芯国际招股意向书，第 181 页
3D-METRO 原作者技术报告，第 19 页

清华 3D-METRO 的实验配置明确采用了 13 层金属、28nm CMOS 的技术环境。
aspdac.com

这意味着，从金属层总数这一项来看，中芯国际 14nm 反而比其公开的 28nm 历史配置更接近清华原始实验条件。

不过，还有一个需要拿到工艺设计包以后才能确定的问题。

这 13 层金属当中，到底有多少层适合用作高密度 ROM？

因为不同金属层的线宽、间距、厚度和介质结构存在差别。用于供电的厚顶层金属，通常无法获得与底部精细金属相同的存储密度。

三、14nm 到底可以将金属存储密度提高多少？
3.1 金属间距是比制程名称更有用的指标

如果直接按照工艺节点的数字计算：

(
28
14
)
2
=
4
(
14
28
	​

)
2
=4

那么应该获得四倍密度。

实际的金属间距缩放并没有这么大。

我查到 Georgia Tech 发表在 ICCAD 的一篇三维集成设计论文 Cascade2D，其中 Table 2 比较了 28nm 和 14/16nm 工艺的典型参数。


| 参数 | 28nm | 14/16nm |
| --- | --- | --- |
| 晶体管 | Planar | FinFET |
| 核心供电 | 0.9 V | 0.8 V |
| Contacted Poly Pitch | 110–120 nm | 78–90 nm |
| Metal 1 Pitch | 90 nm | 64 nm |


原论文 PDF，第 5 页

这组数据可以用作技术节点间的工程参考。中芯国际 14nm 的详细逐层金属节距，并没有在我找到的公开资料中完整披露。

如果按 90nm 和 64nm 计算，纯粹由金属间距带来的几何密度提升为：

(
90
64
)
2
=
1.98
(
64
90
	​

)
2
=1.98

接近两倍。

3.2 假设 14nm 可以利用更多的金属层

按照我们上一次对清华 3D-METRO 的分析，作者给出的参考数据是：

13 层金属。
165.6 Mbit/mm² 峰值阵列密度。
研究中讨论了六个垂直堆叠的 16 × 16 阵列。
部分选择电路可以完全放在阵列下面。

清华团队后来的综述也明确将该项工作列为仿真数据。
aspdac.com
+2

继续沿用上一版的六平面归一化假设：

𝐷
p
l
a
n
e
=
165.6
6
=
27.6
 
M
b
i
t
/
m
m
2
D
plane
	​

=
6
165.6
	​

=27.6 Mbit/mm
2

如果一个 28nm 独立 ROM Tile 可以使用四个等效数据平面，而 14nm 可以使用六个，那么垂直方向的密度提升为：

6
4
=
1.5
4
6
	​

=1.5

叠加金属间距的理想几何缩放：

1.5
×
1.98
=
2.97
1.5×1.98=2.97

这就是为什么我现在认为，14nm 很有可能成为更值得投入的技术路线。

它有机会同时获得平面与垂直两个方向的密度收益。

但要强调，13 层金属实际能够产生多少等效存储平面，仍取决于具体的金属选层、寄生电容、局部互连和感放布局。

四、14nm 纯 ROM Tile 密度重新估算
4.1 密度模型

我在上一版模型中增加了金属间距的缩放因子：

𝐷
R
O
M
=
27.6
×
𝑁
×
(
90
𝑃
)
2
×
𝑔
𝑘
D
ROM
	​

=27.6×N×(
P
90
	​

)
2
×
k
g
	​

	​


各参数定义如下。

参数	含义	基准值

𝑁
N	等效存储平面数量	4–6

𝑃
P	水平和垂直等效金属间距	64–90 nm

𝑔
g	全局可排布面积比例	85%

𝑘

| k | 局部外围电路面积倍数 | 1.35 |
| --- | --- | --- |
| 容量预留 | 冗余、ECC 等 | 10% |


这里的 1.35 表示存储块由于感放、译码和无法与存储阵列重叠的局部布线，增加了 35% 的面积。

为了避免对 14nm 的评估过于乐观，我暂时没有额外计入 FinFET 晶体管缩小所带来的外围电路收益。

4.2 不同金属间距下的整片密度

单位为 Mbit/mm²。


| 等效存储平面 | 90 nm Pitch | 80 nm Pitch | 72 nm Pitch | 64 nm Pitch |
| --- | --- | --- | --- | --- |
| 3 层 | 52.13 | 65.98 | 81.46 | 103.10 |
| 4 层 | 69.51 | 87.98 | 108.61 | 137.46 |
| 5 层 | 86.89 | 109.97 | 135.76 | 171.83 |
| 6 层 | 104.27 | 131.96 | 162.92 | 206.19 |


因此，我会将 14nm 的设计分为四档。


| 14nm 工程情景 | 有效平面 | 等效 Pitch | 整片毛密度 |
| --- | --- | --- | --- |
| 工艺受限 | 4 | 80 nm | 87.98 |
| 保守设计 | 5 | 80 nm | 109.97 |
| 主力设计 | 5 | 72 nm | 135.76 |
| 高密度设计 | 6 | 72 nm | 162.92 |
| 理想几何缩放 | 6 | 64 nm | 206.19 |


最后一项 206 Mbit/mm² 仅用于探索几何潜力。它要求多个有效存储平面都能实现非常精细的节距，并维持当前假定的读取可靠性和局部面积效率。

我会把 125–165 Mbit/mm² 作为 14nm ROM Tile 的研发目标区间。

其中 125 Mbit/mm² 是第一代产品的四层设计目标，165 Mbit/mm² 是三层设计目标。

五、为什么金属间距缩小并不能保证密度同比例提高？

这里有一个非常重要的器件物理问题。

3D-METRO 利用金属之间的寄生电容表达权重数据。

它的读出信号可以近似理解为：

Δ
𝑉
B
L
≈
Δ
𝑉
W
L
𝐶
1
−
𝐶
0
𝐶
t
o
t
a
l
ΔV
BL
	​

≈ΔV
WL
	​

C
total
	​

C
1
	​

−C
0
	​

	​


当金属间距缩小时，可能发生以下变化：


| 变化 | 对设计的影响 |
| --- | --- |
| 金属间距缩小 | 可以提高几何密度 |
| 金属线宽缩小 | 电阻增加 |
| 耦合面积缩小 | 有效电容可能下降 |
| 相邻导线距离缩小 | 串扰可能增加 |
| 低介电常数材料变化 | 有效寄生电容发生变化 |
| 工作电压降低 | 读出电压裕量可能下降 |
| FinFET 尺寸缩小 | 外围电路面积有机会减少 |


所以，14nm 需要重新设计清华提出的 Shower 和 Pillar 两种电容结构比例。

尤其是原论文在最高密度点给出的仿真误码率已经达到约 0.54%–0.57%。

我们追求的是通过可靠性验证后的有效位数。

例如，假设 14nm 的六平面设计原本能够达到 162.92 Mbit/mm²，但由于感放、校准和额外走线，局部面积倍数从 1.35 增加到 1.50，那么密度会下降至：

162.92
×
1.35
1.50
=
146.63
 
M
b
i
t
/
m
m
2
162.92×
1.50
1.35
	​

=146.63 Mbit/mm
2

这不到 10% 的密度损失，就可能让我们的产品从三层专家 ROM 重新增加到四层。

因此，14nm 的关键研发指标是保持可靠读取条件下的完整 ROM Macro 密度。

六、14nm 晶圆到底多少钱？

我对之前采用的 5,000 美元价格进行了重新核查。

2026 年 Silicon Analysts 的公开晶圆价格估算包括：


| 厂商 | 工艺 | 每片晶圆估价 | 价格范围 |
| --- | --- | --- | --- |
| 中芯国际 | 22/28nm | $2,000 | $1,500–2,500 |
| 联电 | 22/28nm | $2,800 | $2,200–3,400 |
| 台积电 | 28nm | $3,000 | $2,550–3,450 |
| 三星 | 14nm | $4,400 | $4,000–4,800 |
| 台积电 | 16/12nm | $5,500 | $5,000–6,000 |


这里仍然缺少中芯国际 14nm、13 层金属配置的具体合同价格。

因此，我认为目前以下预算组合比较合适。


| 工艺 | 乐观 | 基准 | 压力测试 |
| --- | --- | --- | --- |
| 中芯国际 28nm | $2,000 | $3,000 | $4,000 |
| 中芯国际 14nm | $4,000 | $5,000 | $6,000–7,000 |


这比简单引用某一家的常规逻辑晶圆价格更适合我们现在的项目。

七、计算单颗 ROM Die 成本与每 GB 容量成本

继续采用：

300mm 晶圆。
80 mm² ROM Die。
每片估计可以切割 775 颗。
28nm 合格裸片率 90%。
14nm 合格裸片率 85%。
每颗良片额外计入 $0.50 筛选费用。

则单颗 ROM 良品成本为：

𝐶
d
i
e
=
𝐶
w
a
f
e
r
775
×
𝑌
+
0.5
C
die
	​

=
775×Y
C
wafer
	​

	​

+0.5

| 晶圆价格 | 90% 良率 | 85% 良率 |
| --- | --- | --- |
| $2,000 | $3.37 | $3.54 |
| $2,500 | $4.08 | $4.30 |
| $3,000 | $4.80 | $5.05 |
| $4,000 | $6.23 | $6.57 |
| $5,000 | $7.67 | $8.09 |
| $6,000 | $9.10 | $9.61 |
| $7,000 | $10.54 | $11.13 |


现在加入存储容量。


| 工艺 | 整片毛密度 | 单颗净容量 | 单颗成本 | 每 GB 裸片成本 |
| --- | --- | --- | --- | --- |
| 28nm | 69.51 | 626 MB | $4.80 | $7.67 |
| 28nm | 86.89 | 782 MB | $4.80 | $6.14 |
| 28nm | 97.75 | 880 MB | $4.80 | $5.46 |
| 14nm | 109.97 | 990 MB | $8.09 | $8.17 |
| 14nm | 135.76 | 1,222 MB | $8.09 | $6.62 |
| 14nm | 162.92 | 1,466 MB | $8.09 | $5.52 |
| 14nm | 206.19 | 1,856 MB | $8.09 | $4.36 |


密度单位为 Mbit/mm²，净容量已经扣除 10% 预留。

从这里可以发现，单纯看存储裸片的容量成本，两代工艺各有优势。

高密度 28nm 和高密度 14nm 的每 GB 成本已经很接近。

14nm 最重要的经济收益来自进一步减少封装层数，以及由此带来的键合、测试、良率和热设计收益。

八、重新计算 Qwen4-35B 的堆叠层数

继续采用上次的 32.212B 路由专家参数。

平均每个参数 4.125 bit，包含量化元数据。

32.212
𝐵
×
4.125
=
132.876
 
G
b
i
t
32.212B×4.125=132.876 Gbit

即约 16.61 GB 的专家权重。

每组四颗 ROM Tile，每颗面积 80 mm²。

14nm 高密度设计
14nm 主力设计
28nm 基准设计
3 层专家 ROM每层 4 颗
1 层热权重 ROM
400 mm² 计算底片
4 层专家 ROM每层 4 颗
1 层热权重 ROM
400 mm² 计算底片
7 层专家 ROM每层 4 颗
1 层热权重 ROM
400 mm² 计算底片

计算结果如下。


| 工艺 | ROM 密度 | 单颗净容量 | 专家层数 | 含热层总层数 | 每套 ROM 裸片 |
| --- | --- | --- | --- | --- | --- |
| 28nm | 69.51 | 626 MB | 7 | 8 | 32 |
| 28nm | 86.89 | 782 MB | 6 | 7 | 28 |
| 28nm | 97.75 | 880 MB | 5 | 6 | 24 |
| 14nm | 87.98 | 792 MB | 6 | 7 | 28 |
| 14nm | 109.97 | 990 MB | 5 | 6 | 24 |
| 14nm | 135.76 | 1,222 MB | 4 | 5 | 20 |
| 14nm | 162.92 | 1,466 MB | 3 | 4 | 16 |
| 14nm | 206.19 | 1,856 MB | 3 | 4 | 16 |


可以看到，对于这一款产品，继续从 163 提高到 206 Mbit/mm²，已经没有减少堆叠层数的收益。

除非我们进一步减小 ROM Tile 面积，或者把更多参数装进去。

九、算上 bonding、封装、良率和 LPDDR，14nm 是否真的更便宜？

为保证可比较性，沿用原来的成本模型，只改变专家 ROM 部分。

9.1 统一假设

| 成本项目 | 28nm 方案 | 14nm 方案 |
| --- | --- | --- |
| 计算底片 | 14nm，400 mm² | 相同 |
| 计算晶圆价格 | $5,000 | 相同 |
| 计算底片良率 | 70% | 相同 |
| ROM 晶圆价格 | $3,000 | $5,000 |
| 专家 ROM 裸片良率 | 90% | 85% |
| 单颗热权重 ROM | $4.80 | $4.80 |
| ROM 层间加工 | $2/次 | $2/次 |
| 层间接合良率 | 98.5% | 98.5% |
| 每组完整堆栈筛选 | $3 | $3 |
| LPDDR5X 8 GB | $114 | $114 |
| 基板及封测 | 沿用原表 | 相同 |
| 汇率 | 6.706 | 6.706 |


这里采用先筛选合格裸片，再组装独立堆栈的方式。

每组堆栈成本为：

𝐶
s
t
a
c
k
=
𝐶
h
o
t
+
𝑛
(
𝐶
d
i
e
+
𝐶
b
o
n
d
)
+
𝐶
t
e
s
t
𝑌
b
o
n
d
𝑛
C
stack
	​

=
Y
bond
n
	​

C
hot
	​

+n(C
die
	​

+C
bond
	​

)+C
test
	​

	​

9.2 完整模组制造成本

| 工艺 | 专家层数 | 含热层总层数 | 单组合格堆栈成本 | 模组制造成本 |
| --- | --- | --- | --- | --- |
| 28nm | 7 | 8 | $61.59 | ¥4,310 |
| 28nm | 6 | 7 | $53.22 | ¥4,064 |
| 28nm | 5 | 6 | $45.09 | ¥3,825 |
| 14nm | 6 | 7 | 约 $74.8 | ¥4,699 |
| 14nm | 5 | 6 | $62.82 | ¥4,346 |
| 14nm | 4 | 5 | $51.16 | ¥4,004 |
| 14nm | 3 | 4 | $39.84 | ¥3,671 |
| 原 24 GB LPDDR 方案 | — | — | — | ¥4,240 |


以上是尚未计入新增研发和光罩摊销的制造成本。

不同设计之间的实际差额

| 28nm | 14nm | 14nm 每套成本变化 |
| --- | --- | --- |
| 7 层专家 | 5 层专家 | 贵 ¥36 |
| 7 层专家 | 4 层专家 | 节省 ¥306 |
| 7 层专家 | 3 层专家 | 节省 ¥639 |
| 6 层专家 | 4 层专家 | 节省 ¥60 |
| 6 层专家 | 3 层专家 | 节省 ¥393 |
| 5 层专家 | 4 层专家 | 贵 ¥178 |
| 5 层专家 | 3 层专家 | 节省 ¥154 |


从这里可以得出一个更加精确的决策。

如果 28nm 只能做到 70 Mbit/mm²，优先选择四层及以下的 14nm 方案。
如果 28nm 可以做到 85 Mbit/mm²，14nm 四层的经济收益已经变得很有限，需要综合考虑功耗和工程难度。
如果 28nm 可以做到 95 Mbit/mm² 以上，14nm 必须力争三层专家 ROM。
十、反过来计算，中芯国际 14nm 晶圆最多可以卖给我们多少钱？

这是我认为对于后续和 Foundry 商务谈判最有用的一张表。

假设 14nm 裸片良率 85%，以对应 28nm 方案的完整模组成本为持平目标。


| 28nm 对照方案 | 14nm 五层专家 | 14nm 四层专家 | 14nm 三层专家 |
| --- | --- | --- | --- |
| $3,000，7 层 | $4,849 | $6,617 | $9,565 |
| $3,000，6 层 | $3,827 | $5,319 | $7,809 |
| $3,000，5 层 | $2,833 | $4,058 | $6,102 |
| $2,000，7 层 | $3,487 | $4,887 | $7,224 |
| $2,000，6 层 | $2,676 | $3,859 | $5,832 |
| $2,000，5 层 | $1,889 | $2,860 | $4,479 |


表内金额为 14nm 专家 ROM 晶圆的价格上限。

这个结果揭示了两个重要问题。

第一，14nm 晶圆价格可以有一定的上浮空间

假如 28nm 实际需要七层专家 ROM，14nm 可以做到四层，那么即使 14nm 晶圆达到 $6,000 左右，仍然有一定的成本竞争力。

第二，28nm 在国内的实际采购价非常重要

如果能够以 $2,000 的晶圆价格制造合格的 28nm 多层金属 ROM，那么七层方案的模组成本会下降到约 ¥3,982。

这时候 $5,000 的 14nm 四层方案，反而贵了约 21 元。

所以，最值得同时向中芯国际询价的就是这两套具体配置：

28nm，尽量使用现成的高金属层数 BEOL。
14nm，采用 13 层金属的完整配置。

拿到两份匹配实际裸片设计的报价后，选择会非常清晰。

十一、我认为还有一个更值得做的架构调整
既然 ROM 密度已经提高，为什么还要单独保留一层热权重 ROM？

我们之前的设计刻意将每次推理都需要访问的 2.3B 热权重，与 32.212B 路由专家权重分开。

这个设计便于带宽分配和计算调度。

但从容量利用率看，高密度 ROM 可能让独立热层产生大量闲置空间。

如果我们把热权重和专家权重共同布局在 ROM Tile 内部，再通过 Bank 划分保证独立访问，就可以进一步减少裸片数量。

总参数规模按此前的容量预算为：

32.212
𝐵
+
2.3
𝐵
=
34.512
𝐵
32.212B+2.3B=34.512B

对应：

34.512
𝐵
×
4.125
=
142.363
 
G
b
i
t
34.512B×4.125=142.363 Gbit
11.1 重新计算全部权重共同布局

| 设计 | 原来总层数 | 合并后总层数 | 原成本 | 合并后成本 |
| --- | --- | --- | --- | --- |
| 28nm，69.51 | 8 | 8 | ¥4,310 | ¥4,310 |
| 28nm，86.89 | 7 | 6 | ¥4,064 | ¥3,825 |
| 14nm，109.97 | 6 | 5 | ¥4,346 | ¥4,106 |
| 14nm，135.76 | 5 | 4 | ¥4,004 | ¥3,772 |
| 14nm，162.92 | 4 | 4 | ¥3,671 | ¥3,772 |


合并后所有 ROM 均按对应节点的良片价格计算。因此，最后一种情景中，保留一颗较低成本的独立 28nm 热层反而更经济。

特别值得注意的是，双方都进行优化后，14nm 的 ¥3,772 与 28nm 的 ¥3,825 只相差约 53 元。

如果每个模型版本销售 10 万套，这笔差额对应约 531 万元的增量光罩、验证和研发预算。

这就是 14nm 方案还需要考虑的一次性成本边界。

11.2 一个非常有吸引力的设计临界点

如果我们想把全部这些权重放入三层 ROM，每层四颗 80 mm² 裸片，需要的整片毛密度为：

𝐷
=
142363
3
×
4
×
80
×
0.9
D=
3×4×80×0.9
142363
	​

𝐷
=
164.77
 
M
b
i
t
/
m
m
2
D=164.77 Mbit/mm
2
	​


这个数字与前面计算出的 14nm 六个有效金属存储平面、72nm 等效 Pitch 的 162.92 Mbit/mm² 非常接近。

只差约 1.14%。

我们可以通过三个办法解决。


| 方法 | 需要达到的目标 |
| --- | --- |
| 优化物理版图 | 密度从 162.92 提高到 164.77 |
| 稍微增大 ROM Die | 从 80 mm² 增至约 80.92 mm² |
| 模型量化协同优化 | 保持热权重精度，将专家平均位宽从 4.125 降到约 4.075 bit 以下 |


如果达到这一目标，我们就可以构建：

1 颗 400 mm² 计算底片。
12 颗约 80 mm² 的 ROM Tile。
每组只堆叠 3 层。
8 GB LPDDR 用于动态工作集。
模组制造成本约 ¥3,447。

这是本次测算里最值得研究的产品形态。

这个成本仍然以原有接口、良率和封装加工预算能够维持为条件。

另外，合并热权重以后需要重新验证带宽。按照单流 100 token/s、热权重每步完整读取一次的预算，热权重约需 118.6 GB/s，路由专家约需 51.9 GB/s，四组平均合计约 42.6 GB/s/组。

这就是下一阶段模型、Bank 调度和垂直互连需要共同解决的问题。

十二、清华 3D-METRO 团队是否已经在商业化？

这部分我分别调查了原论文作者、实验室主页、企业资助项目、相关专利、技术转化活动及关联企业。

截至 2026 年 12 月 18 日，我能确认这支团队具有相当扎实的产业合作基础，但还没有找到公开证据表明 3D-METRO 的三维金属电容 ROM 已经被某一家企业独家承接，或已经形成商用 IP 和量产芯片。

有以下几条比较重要的线索。

12.1 团队的核心人员

按照清华实验室公开资料和他们发表的 ROM-SRAM 混合存算综述：


| 人员 | 公开身份或研究方向 | 对我们项目的价值 |
| --- | --- | --- |
| 杨华中 | 清华大学电子工程系教授，纳米集成电路与系统方向 | 实验室资源、产业合作与技术转化 |
| 李学清 | 清华电子系副教授，博士生导师 | 高密度存储与计算电路、模拟电路设计 |
| 陈一鸣 | 综述发表时为博士研究生 | 存内计算架构与人工智能协同优化 |
| 杜禧瑞 | 综述发表时为博士研究生 | 存内计算电路与架构设计 |
| 尹国栋 | 综述发表时为博士研究生 | 存储器与存内计算电路设计 |
| 于天熠 | 清华电子系 2026 届毕业生 | ROM 压缩与混合存算架构 FSDB |


其中陈一鸣和杜禧瑞是 3D-METRO 论文列出的前两位作者。
web.ee.tsinghua.edu.cn
+3

我特别关注陈一鸣和杜禧瑞的研究分工。

陈一鸣的研究方向本身就包含存内计算架构与人工智能协同优化，这与你此前强调的 Hardware–Kernel–Model Co-Design 非常契合。

12.2 李学清团队已经在接受企业资助的端侧大模型项目

这是我认为非常值得关注的一条线索。

我查阅了李学清老师个人主页的 Research Grants 部分，发现了以下项目。


| 时间 | 经费来源 | 公开金额 | 研究内容 |
| --- | --- | --- | --- |
| 2025.07–2026.06 | 企业 | 1.0M | IGZO-based CiM for edge LLM acceleration |
| 2025.07–2026.06 | 企业 | 1.0M | Compute-in-NAND for edge LLM acceleration |
| 2025.01–2028.12 | 国家自然科学基金 | 2.0M | 面向端侧应用的新型铜基原子开关存内计算 |
| 2023.01–2026.12 | 国家自然科学基金 | 1.0M | 面向 3D-DRAM 的氧化物半导体 2T0C 单元 |
| 2022.08–2023.08 | Mercedes-Benz | 1.0M | 高可靠汽车智能存储器 |
| 2022.10–2025.10 | 企业 | 1.0M | 超低漏电、免刷新嵌入式动态存储器 |


金额按教师主页所列原始单位记录。
we're hiring PostDocs!
+1

李学清教授个人主页及科研项目

这里的两个端侧 LLM 项目非常有意思。

一个是 IGZO 存算一体，另一个是 NAND 存算一体。

这说明实验室已经在围绕端侧大模型的存储问题与企业开展实际合作，而且覆盖了我们此前讨论过的 Flash 本地计算路线。

但公开项目名称没有明确涉及 3D-METRO 的金属电容 ROM，资助企业身份和具体的知识产权安排尚未披露。

这意味着值得尽早与他们建立直接联系。

12.3 他们已经向投资人展示过超高密度存算芯片方向

2024 年 4 月 25 日，清华大学电子工程系相关的投融资路演活动中，李学清老师曾经面向企业和投资机构进行主题分享。

分享内容包括：

高性能 DAC 芯片。
超高密度存算一体芯片。

参与活动的机构包括 SEE Fund、广济创投、联想创投、荷塘创投等。
预见未来投融资路演〖校庆特别版〗@创业邦-企业创投联盟活动成功举办_技术_项目_芯片

这表明团队已经有向产业界介绍高密度存算技术的活动。

不过，主题分享与单独成立商业公司之间还有距离。该活动公开列出的七个路演项目中，我没有看到明确以 3D-METRO 技术为主营业务的公司。

12.4 李学清和杨华中已经有芯片公司的产业化经历

我查到了一家值得关注的清华系公司。

智毅聚芯

2022 年 10 月的融资报道显示：

创始人兼 CEO 为杨培。
杨华中教授担任首席科学家。
李学清博士担任企业高级顾问及监事。
已获得包括中芯聚源、启迪之星、清华大学天津电子信息研究院等机构的投资。
投中网

智毅聚芯 Pre-A2 轮融资报道

这家公司公开披露的主营方向是国产高端 ADC/DAC 芯片。

该记录说明李学清和杨华中团队具有参与芯片技术产业化的经历和产业资源。

我没有查到智毅聚芯获得 3D-METRO 授权的公开证据，其当前人员任职情况也需要进一步确认。

12.5 相关存算专利已经陆续取得授权

我还发现一项近期授权的专利。

CN116434803B

《存内计算装置、神经网络加速器及电子设备》


| 项目 | 内容 |
| --- | --- |
| 申请日期 | 2022 年 12 月 12 日 |
| 授权公告日期 | 2026 年 11 月 3 日 |
| 公开所列专利权人 | 清华大学 |
| 发明人 | 李学清、尹国栋、陈仲豪、杜禧瑞、王宸、曾令安、刘勇攀、杨华中 |


专利原文

该专利包含 ROM 存内计算相关结构，描述中涉及 MOSFET 或具有类似开关特性的器件。
Google Patents
+1

因此，目前可以将它认定为团队相关技术领域的一项专利积累。它是否覆盖 3D-METRO 无晶体管金属电容结构，还需要结合其他专利族及权利要求进一步核查。

我没有找到足够证据确认 3D-METRO 核心结构是否另有专利申请、是否已被排他许可，或是否受到之前企业资助合同的限制。

12.6 他们在 2026 年仍然持续推进高密度 ROM 技术

清华电子系在 2026 年发布了该团队获得 DATE 最佳论文奖的新闻。

相关工作是：

FSDB: A Folded-Store Dynamic-Broaden Hybrid Compute-in-ROM/SRAM Architecture for Deploying Large-Scale DNNs On-Chip

其技术方向包括：

ROM-SRAM 混合架构。
稀疏感知量化。
LUT 压缩 ROM。
动态扩展。
卷积核级重构。
任务迁移。

清华官方披露的结果包括：


| 工艺 | 报告密度 |
| --- | --- |
| 28nm | 40.2 Mbit/mm² |
| 16nm FinFET 扩展结果 | 94.4 Mbit/mm² |


清华电子系官方报道

我觉得这里有一个很有意思的技术现象。

他们在另一项 ROM 架构研究中，已经报告了从 28nm 到 16nm 密度提升约 2.35 倍的工艺扩展结果。

94.4
/
40.2
=
2.35
94.4/40.2=2.35

虽然 FSDB 和 3D-METRO 的存储原理不同，不能用一个结果直接证明另一个结果，但它说明这个团队具备研究先进逻辑工艺下 ROM 架构扩展的能力。

12.7 国内另一家商业公司，合肥燔石半导体

之前我们已经讨论过这家公司。

我重新核对了其官方网站，逐火 Forge 产品介绍公开了以下内容：

中芯国际 28nm 工艺。
Mask ROM 存算一体。
权重通过通孔阵列固化。
面向离线终端及边缘推理。
提供推理内核 IP 授权方向。
合肥端侧大模型推理芯片公司
+1

燔石半导体 Forge 产品页面

他们的产品方向与我们高度相关，但公开描述采用通孔阵列固化权重。我没有找到其与清华 3D-METRO 团队之间的技术授权或人员关系。

值得作为直接技术竞争方向持续跟踪。

十三、如何与清华团队开展合作？

我认为可以直接找李学清老师交流。

公开联系方式

李学清，清华大学电子工程系。
邮箱：xueqingli@tsinghua.edu.cn
个人主页
NICS-AIM 研究成果

上述邮箱和研究方向均来自其公开学术资料。
we're hiring PostDocs!
+1

第一次接触，我会直接提出一个有明确产品方向和工业价值的联合研究课题。

基于 14nm 原生 CMOS 的三维金属高密度权重存储 Chiplet

双方可以分工如下。


| 工作内容 | 清华团队 | 我们的创业团队 |
| --- | --- | --- |
| 三维金属电容存储单元 | 主导 | 参与 |
| 感放及读出校准电路 | 主导 | 参与 |
| 高密度 ROM Macro | 联合 | 联合 |
| 14nm PDK 工艺迁移 | 联合 | 联合 |
| ROM 权重编码编译器 | 参与 | 主导 |
| 模型蒸馏与量化训练 | 参与 | 主导 |
| Looped Transformer、MoE | 参与 | 主导 |
| 400 mm² 计算底片 | 参与 | 主导 |
| ROM Tile 垂直互连与封装 | 联合 | 主导 |
| 具身智能模型与机器人验证 | 参与 | 主导 |
| 产品定义、客户、量产 | — | 主导 |


同时，需要通过清华大学技术转移部门明确现有专利族、成果权属、企业资助约束、排他授权及后续联合开发成果的使用范围。

第一期验证项目

我会要求双方在 28nm 和 14nm 上分别完成同一规格的 8 Mibit ROM Macro 设计。

完整包含：

金属存储阵列。
字线驱动。
局部选择器。
感知放大器。
失调校准。
寄生提取。
真实金属填充。
测试接口。

以全局 85% 的宏排布面积计算，验收面积如下。


| 项目 | 28nm 目标 | 14nm 第一阶段 | 14nm 第二阶段 |
| --- | --- | --- | --- |
| 整片毛密度 | 77 Mbit/mm² | 125 Mbit/mm² | 165 Mbit/mm² |
| 完整 Macro 密度 | 90.59 | 147.06 | 194.12 |
| 8 Mibit Macro 最大面积 | 0.09260 mm² | 0.05704 mm² | 0.04321 mm² |
| 专家 ROM 层数 | 6 | 4 | 3 |


这实际上就是一个可以在大芯片投入之前，优先验证技术经济性的项目。

十四、最终建议的产品技术路线

经过此次调研，我会将我们之前的架构再推进一步。

14nm 计算底片
14nm 3D-METRO ROM Chiplet
高带宽权重分发
MoE / Tensor 计算阵列
动态 Attention
SRAM 与片上缓存
多层金属电容权重阵列
感放与校准
冗余、纠错及 Bank 调度
8 GB LPDDRKV Cache / LoRA
Flash / UFS知识库与模型更新数据
垂直数字互连

| 产品指标 | 第一代目标 | 第二代目标 |
| --- | --- | --- |
| ROM 工艺 | 14nm | 14nm |
| 计算底片工艺 | 14nm | 14nm |
| 单颗 ROM Tile | 80 mm² | 80 mm² |
| ROM 密度 | 125–140 Mbit/mm² | 165–180 Mbit/mm² |
| 全部权重合并后 ROM 堆叠 | 4 层 | 3 层 |
| ROM 裸片总数 | 16 颗 | 12 颗 |
| LPDDR | 8 GB | 8 GB |
| 模组制造成本目标 | 约 ¥3,772 | 约 ¥3,447 |
| 权重更新 | 新批次更换 Mask | 新批次更换 Mask |
| 动态能力更新 | LoRA、知识库、软件 | LoRA、知识库、软件 |


上述成本目标以容量、带宽、良率及接口成本均通过验证为前提，尚未包含新增研发与光罩摊销。模型预算也继续沿用上版的专家和热权重范围，额外的 N-gram 表、MTP、视觉模型及完整动态工作集需要单独验证。

我现在最看重的，是清华 3D-METRO 给我们提供了一条可以在国内成熟制造体系上开展存储架构创新的路径。

对于 14nm ROM 来说，继续追求先进制程的价值来自更细的金属互连、更多有效存储平面、更紧凑的读出电路，以及随之减少的裸片与封装层数。

而团队自身可以通过模型结构、蒸馏、量化和误码感知训练，进一步放大每一个物理 ROM bit 的价值。

如果能够与清华团队建立联合研发关系，并在中芯国际的 14nm 平台上完成高密度独立 ROM Macro 的硅验证，那么我们将同时具备三个很有价值的自主技术资产：

高密度三维金属 ROM 存储器 IP。
面向固定权重的模型架构、训练和物理编码编译器。
面向具身智能的专用计算底片及运行时系统。

这三项能力结合起来，才是我认为这个创业项目最有机会建立长期竞争壁垒的地方。

3D_METRO_SMIC_14nm_vs_28nm_CN.pdf
3D_METRO_SMIC_14nm_vs_28nm_CN.html

---

## Turn 53

### User *(Msg #106)*

根据分析，难道bonding的ROM tile提供的带宽不如lpddr5吗

### ChatGPT *(Msg #107)*

Bonding ROM Tile 完全有能力提供远高于 LPDDR5 的带宽，而且我认为这应该成为我们这套架构最核心的竞争优势之一。

我重新检查了前两份报告，之前的带宽设计确实过于保守，低估了 3D bonding 的价值。

之前的计算主要围绕两个问题展开：

如何用最低成本存下 Qwen4-35B 的全部主干权重。
如何满足单用户 100 tokens/s 的最低权重读取需求。

因此，之前算出来的 170.5 GB/s 是模型的带宽需求，22.4 GB/s 是人为选定的单组窄接口带宽。这两个数字都没有反映 3D bonding ROM 的物理带宽潜力。

如果我们已经付出了 3D stacking、Hybrid Bonding、定制 ROM 和定制计算底片的成本，就应该充分利用垂直互连，追求 1–4 TB/s 级别的本地权重带宽。

一、为什么 Bonding ROM 可以比 LPDDR5 快这么多？

DRAM 和 ROM 的存储器件差异只是一方面。这里更大的优势来自物理互连方式的改变。

传统 LPDDR5 必须经过 DRAM 芯片的外围电路、封装、PCB 走线、SoC 封装和内存控制器。它只能利用芯片边缘及封装提供的有限引脚，通过提高每根信号线的速率获得带宽。

Hybrid Bonding 可以利用芯片的整个表面积进行互连。


| 技术指标 | LPDDR5 | HBM3E | 我们的 3D ROM Tile 设计方向 |
| --- | --- | --- | --- |
| 互连方式 | PCB、封装 | TSV、微凸点、Interposer | 直接垂直键合 |
| 典型或设计数据位宽 | 64–256 bit | 1,024 bit/stack | 4,096–65,536 bit/stack |
| 单线速率 | 6.4 Gbit/s | >9.2 Gbit/s | 0.25–1 Gbit/s |
| 互连距离 | 毫米至厘米级 | 微米至毫米级 | 微米级及垂直通路 |
| 数据传输方式 | 少量高速通道 | 大量并行通道 | 超宽、低频、局部并行 |
| 存储内容 | 可读写 | 可读写 | 固定权重 |
| 刷新 | 需要 | 需要 | 无需 DRAM 刷新 |
| 数据接口定制能力 | 受标准限制 | 受标准限制 | 与计算阵列联合设计 |


Micron 的 HBM3E 已经通过 1,024 根数据线和超过 9.2 Gbit/s 的单线速率实现超过 1.2 TB/s 的带宽。我们的 ROM Tile 可以走另一条路线，通过大幅增加并行数据线数量，降低每根数据线的工作频率。
micron.com

这对于采用国内成熟工艺的产品尤其有价值。

我们可以用空间并行度换取频率、功耗和高速接口设计难度的下降。

二、80 mm² 的 ROM Tile 到底可以提供多少互连？

先算一个纯粹的物理问题。

假设每颗 ROM Tile 面积为 80 mm²，大约是 8.94 mm × 8.94 mm。

如果采用方形排列的键合焊盘，理论互连数量为：

𝑁
b
o
n
d
=
𝐴
t
i
l
e
𝑃
b
o
n
d
2
N
bond
	​

=
P
bond
2
	​

A
tile
	​

	​


其中 
𝑃
b
o
n
d
P
bond
	​

 是键合间距。


| Bonding pitch | 80 mm² 理论焊盘数量 | 假设仅 5% 用于数据 | 单线 500 Mbit/s 时的理论带宽 |
| --- | --- | --- | --- |
| 50 μm | 32,000 | 1,600 | 100 GB/s |
| 40 μm | 50,000 | 2,500 | 156 GB/s |
| 25 μm | 128,000 | 6,400 | 400 GB/s |
| 20 μm | 200,000 | 10,000 | 625 GB/s |
| 10 μm | 800,000 | 40,000 | 2.5 TB/s |
| 5 μm | 3,200,000 | 160,000 | 10 TB/s |
| 2 μm | 20,000,000 | 1,000,000 | 62.5 TB/s |


这里计算的是键合面的几何互连预算，尚未扣除实际布线、供电、时钟、测试、冗余、TSV 禁布区域以及多层穿透通路的限制。尤其对于多层堆叠，不能直接将最底层键合面的互连数量套用到所有上层芯片。

但这个计算已经说明一个非常重要的问题。

即便采用相对宽松的 20 μm 键合间距，80 mm² ROM Tile 也有足够的几何空间容纳数千到上万根数据线。

目前 imec 已经公开展示了 2 μm 间距的 Die-to-Wafer Hybrid Bonding。UCIe-3D 的规范也覆盖了从 10–25 μm 到 1 μm 及以下的混合键合间距。
imec
+1

因此，我们并不需要等待世界最先进的 1 μm 级 Hybrid Bonding 工艺，才有机会实现 TB/s 级权重带宽。

三、这个判断已经有产业验证

这里有三个非常值得我们关注的案例。

3.1 瑞芯微 RK182X

瑞芯微官方明确披露，RK182X 将高性能 DRAM 直接堆叠在计算芯片上，实现了数百 GB/s 的片上内存带宽，相较传统外置 DRAM 方案提升接近一个数量级。
rock-chips.com
+1

这也是我们最初研究 RK1828 的意义。

它说明在国内端侧 AI 产品中，已经有人通过改变存储器和计算芯片之间的物理连接关系，突破传统外部 DRAM 的带宽限制。

我们的思路还可以更进一步，利用权重固定这一特性，针对推理的数据流设计 ROM 的读取组织方式。

3.2 AMD 3D V-Cache

AMD 使用 Hybrid Bonding 将 SRAM Cache 堆叠在 CPU 计算芯片上。

其第一代产品公开技术资料给出了超过 2 TB/s 的 L3 带宽，额外访问延迟约为四个时钟周期。
imapsource.org

SRAM 和 3D-METRO 的读取机制不同，但这个案例说明了直接键合存储器与计算芯片能够达到的互连量级。

3.3 华邦电子 Winbond CUBE

这个案例可能比 HBM 更值得我们研究，因为其目标市场同样是端侧 AI。

华邦电子在 2026 年公开的 CUBE 技术资料中提出了两种设计目标：


| CUBE 设计 | 容量 | 带宽 |
| --- | --- | --- |
| 小于 100 mm² Die，4 层 DRAM，Micro-bump | >8 GB | >1 TB/s |
| 单光罩面积级 SoC，4 层 DRAM，Hybrid Bonding | >70 GB | >30 TB/s |


这些是华邦公开的设计能力描述，实际产品仍要结合具体配置判断。
Revolutionizing Edge AI Computing

请注意第一行。

小于 100 mm²、四层堆叠、超过 1 TB/s，而且使用的是 Micro-bump。

它和我们之前规划的 80 mm²、三至五层 ROM Stack 在物理规模上非常接近。

当然，华邦有自己的 DRAM 技术和外围电路，我们不能直接继承其性能。但这个案例给出了非常有价值的工程参照。

四、重新设计我们的 ROM Tile 带宽

沿用之前的架构：

400 mm²、14 nm 计算底片。
四组独立 ROM Stack。
每组 ROM Tile 面积为 80 mm²。
每组堆叠三至五层 ROM Die。
每层 ROM 保留本地感放、译码、校准及数字输出电路。
MAC、Attention、激活、累加和动态调度主要放在底片。
LPDDR 负责 KV Cache、LoRA、动态状态及其他可更新数据。

现在重新定义每个 ROM Stack 和计算底片之间的接口。

假设单线速率为 500 Mbit/s，整个数据路径的有效利用率为 70%。

𝐵
𝑊
e
f
f
e
c
t
i
v
e
=
4
×
𝑊
×
0.5
8
×
70
%
BW
effective
	​

=
8
4×W×0.5
	​

×70%

其中 
𝑊
W 是每组 ROM Stack 的数据位宽，计算结果为 GB/s。


| 每组 ROM 数据位宽 | 单组峰值带宽 | 四组合计峰值 | 四组有效带宽估算 | 相对 AGX Orin 标称带宽 |
| --- | --- | --- | --- | --- |
| 512 bit | 32 GB/s | 128 GB/s | 89.6 GB/s | 0.44× |
| 1,024 bit | 64 GB/s | 256 GB/s | 179.2 GB/s | 0.88× |
| 2,048 bit | 128 GB/s | 512 GB/s | 358.4 GB/s | 1.75× |
| 4,096 bit | 256 GB/s | 1.024 TB/s | 716.8 GB/s | 3.5× |
| 8,192 bit | 512 GB/s | 2.048 TB/s | 1.434 TB/s | 7× |
| 16,384 bit | 1.024 TB/s | 4.096 TB/s | 2.867 TB/s | 14× |
| 32,768 bit | 2.048 TB/s | 8.192 TB/s | 5.734 TB/s | 28× |


NVIDIA 官方公布的 Jetson AGX Orin 256-bit LPDDR5 带宽为 204.8 GB/s，Orin NX 128-bit LPDDR5 为 102.4 GB/s。
NVIDIA

上表甚至使用我们打了七折的设计带宽，去和 NVIDIA 的理论峰值比较。

但是，表中的有效带宽仍然需要 ROM 阵列能够持续提供对应的数据量。

我的建议

第一代产品应该针对以下三个档位进行架构探索。


| 档位 | 单组位宽 | 单线速率 | 总峰值带宽 | 定位 |
| --- | --- | --- | --- | --- |
| 最低验证规格 | 2,048 bit | 500 Mbit/s | 512 GB/s | 首轮测试芯片 |
| 第一代产品目标 | 8,192 bit | 500 Mbit/s | 2 TB/s | 具身智能端侧主力产品 |
| 高性能版本 | 16,384 bit | 500 Mbit/s | 4 TB/s | 高速推理、循环模型、多模态 |


在 20 μm pitch 下，8,192 个数据焊盘只占 80 mm² 理论焊盘位置的约 4.1%。

单纯从键合面的空间预算来看，这个设计目标值得认真推进。

五、真正需要攻克的是 ROM Array Readout

整个项目的带宽瓶颈很可能出现在 ROM 内部读出电路，以及多层堆叠后的数据汇聚路径。

这也是我们必须重新审视清华 3D-METRO 的地方。

5.1 3D-METRO 的原始设计

清华团队的 3D-METRO 通过不同金属结构形成的差分寄生电容编码权重，再通过局部恢复电路读取数据。

其公开设计包括：

Transistor-less Metal ROM Cell。
差分 BL/BLB 读取。
Local Recovering Unit。
StrongARM Latch。
Offset Compensation。
Local Processing Cell。
Adder Tree。

论文采用 28 nm、13 层金属 CMOS 工艺进行仿真，给出了 165.6 Mbit/mm² 的阵列密度和 1,283 GOPS/mm² 的宏面积效率。公开实验使用 BERT 和 ViT 等模型。
aspdac.com

原始架构通过局部计算消化读取出来的权重。

而我们现在希望将 MAC 移到底片，将 ROM Tile 变成一种高密度、超宽接口的专用只读存储器。

这个变化有两方面影响。

一方面，去掉乘法器、加法树等逻辑，有机会提高整颗 ROM Die 的存储密度。

另一方面，必须将大量权重通过 Tile 内部的数据路径送到底片。

所以我们需要共同优化三个指标：

ROM Density
Read Bandwidth
Energy per Bit
ROM DensityRead BandwidthEnergy per Bit
	​


之前对 14 nm 和 28 nm 的分析主要集中在第一个指标。这也是此前分析需要补充的部分。

5.2 ROM 的读取速度需要有多快？

我们不必要求每一个 ROM Bank 都运行在 1 GHz。

通过增加 Bank 数量，可以让每个 Bank 在相对低的频率下工作。

假设每个 Bank 每次读取 128 bit，每 8 ns 完成一次读取，相当于 125 MHz。


| 每组同时工作的 Bank 数量 | 每个 Bank 的读出宽度 | 读取周期 | 单组峰值带宽 | 四组合计 |
| --- | --- | --- | --- | --- |
| 32 | 128 bit | 8 ns | 64 GB/s | 256 GB/s |
| 64 | 128 bit | 8 ns | 128 GB/s | 512 GB/s |
| 128 | 128 bit | 8 ns | 256 GB/s | 1.024 TB/s |
| 256 | 128 bit | 8 ns | 512 GB/s | 2.048 TB/s |
| 512 | 128 bit | 8 ns | 1.024 TB/s | 4.096 TB/s |


如果我们有四层 ROM，并且各层具备独立读出和相应的数据通路，那么每组 256 个同时工作的 Bank，可以分散到每层 64 个 Bank。

每层每次并行产生：

64
×
128
=
8192
 
b
i
t
64×128=8192 bit

也就是每层在 125 MHz 下提供 128 GB/s。

四层合计 512 GB/s，四组总计约 2 TB/s。

这里的 Bank 是逻辑上的并行读出分区，每个分区内部还可以进一步划分为大量局部子阵列，避免超长字线和位线。

这个方案将高速串行传输问题，转变成大规模低频并行读取问题。

这对 14 nm 和 28 nm 成熟工艺非常有吸引力。

需要实测的关键数据是 3D-METRO 类 ROM 的局部感放、恢复、校准、复位和数据输出能否在 8 ns 内持续完成，以及这些外围电路究竟占用多少面积。清华目前公开的资料还不足以确认这一点。

六、多层 ROM 如何避免带宽被共享接口吃掉？

这是我们之前讨论独立 ROM Tile Bonding 时需要进一步明确的架构问题。

假设每组有四层 ROM。

方案 A：四层共享一个窄数据接口

每层独立寻址，但通过同一组 2,048 bit 数据线向底片传输。


| 指标 | 结果 |
| --- | --- |
| 堆叠层数 | 4 |
| 每层容量 | 约 1.25 GB，按示例密度计算 |
| 总容量 | 约 5 GB |
| 底部接口 | 2,048 bit |
| 单线速率 | 500 Mbit/s |
| 单组总带宽 | 128 GB/s |


这种方式堆叠四层主要增加容量，带宽不会跟随层数线性增加。

方案 B：每层提供独立垂直数据通路

每层分配独立的 2,048 bit 数据通道，各自连接计算底片的不同区域。


| 指标 | 结果 |
| --- | --- |
| 堆叠层数 | 4 |
| 每层接口 | 2,048 bit |
| 底部汇总接口 | 8,192 bit |
| 单线速率 | 500 Mbit/s |
| 单组总带宽 | 512 GB/s |
| 四组总带宽 | 2.048 TB/s |


我更倾向于这个方案。

14 nm 计算底片的局部计算区
单组 ROM Stack · 80 mm²
计算阵列 D
计算阵列 C
计算阵列 B
计算阵列 A
局部累加与激活 SRAM
ROM 第四层 · 128 GB/s
ROM 第三层 · 128 GB/s
ROM 第二层 · 128 GB/s
ROM 第一层 · 128 GB/s
独立 2048 bit
独立 2048 bit
独立 2048 bit
独立 2048 bit

这里展示的是逻辑连接关系。物理上，上层 ROM 的信号仍然需要通过下层芯片中的 TSV、背面布线或其他垂直通路抵达底片。

这与你之前提出的观点是一致的。

ROM 之间不需要交换权重，也无需进行复杂的片间协议通信。每一层只需要接受地址和控制信号，并将数据传给对应的计算区域。

由此可以省掉很多通用存储系统的复杂性。

当然，独立通路会消耗更多 TSV 面积、背面布线和测试资源，这部分需要重新纳入此前的密度与成本模型。也可以采用各层分时共享更宽总线的方案，在相同总带宽下比较面积和功耗。

七、如果拥有 2 TB/s 带宽，Qwen4-35B 能跑多快？

这是最有商业价值的问题。

Qwen 官方公布的 Qwen4-35B-A3B 模型包含：

35B 主模型参数。
每个 token 约激活 3B 参数。
40 层 Transformer。
每层 256 个路由专家。
每次激活 8 个路由专家和 1 个共享专家。
额外 20B N-gram Embedding 和 2B MTP 参数。
Hugging Face

继续沿用之前的主干权重预算，每个参数按 4.125 bit 计算，包含简化的量化元数据。


| 权重类型 | 每 token 读取量 |
| --- | --- |
| 约 2.3B 常用权重，按全部扫描预算 | 1.186 GB |
| 激活的路由专家权重，约 1.007B | 0.519 GB |
| 合计 | 1.705 GB/token |


这是用于比较架构的保守简化预算，实际读取量会随 Embedding 访问、缓存、MTP 和执行方式而变化。

于是单用户 Decode 的权重带宽上限为：

𝑇
𝑃
𝑆
w
e
i
g
h
t
=
𝐵
𝑊
e
f
f
e
c
t
i
v
e
1.705
TPS
weight
	​

=
1.705
BW
effective
	​

	​


| 平台或架构 | 峰值带宽 | 统一按 70% 有效率 | 仅考虑权重带宽时的理论上限 |
| --- | --- | --- | --- |
| Jetson Orin NX | 102.4 GB/s | 71.7 GB/s | 42 tokens/s |
| Jetson AGX Orin | 204.8 GB/s | 143.4 GB/s | 84 tokens/s |
| ROM LPU 最低规格 | 512 GB/s | 358.4 GB/s | 210 tokens/s |
| ROM LPU 1 TB/s | 1,024 GB/s | 716.8 GB/s | 420 tokens/s |
| ROM LPU 2 TB/s | 2,048 GB/s | 1,433.6 GB/s | 841 tokens/s |
| ROM LPU 4 TB/s | 4,096 GB/s | 2,867.2 GB/s | 1,682 tokens/s |


以上是统一利用率假设下的带宽屋顶模型，不是各平台实际推理测试结果。也没有假定 Orin NX 的内存容量能够完整容纳该模型。

但这个结果揭示了我们应该追求的方向。

如果采用 2 TB/s ROM 权重系统，即使最后由于模型流水线、路由、KV Cache、计算利用率和动态部分的限制，实际只能达到上述权重带宽上限的三至五成，仍然对应约 250–420 tokens/s 的设计目标。

这对于具身智能是一个非常有价值的性能区间。

八、为什么这对于具身智能尤其重要？

我们不应该只把 TB/s 带宽理解成更快的聊天速度。

对于机器人，真正有价值的是在有限的决策时间内完成更多推理。

假设一个机器人每 100 ms 需要完成一轮高层视觉理解和动作规划，也就是 10 Hz 的高层决策频率。


| 实际生成速度 | 100 ms 内最多生成的 token 数 |
| --- | --- |
| 30 tokens/s | 3 |
| 60 tokens/s | 6 |
| 100 tokens/s | 10 |
| 300 tokens/s | 30 |
| 500 tokens/s | 50 |
| 1,000 tokens/s | 100 |


表中尚未减去图像编码、Prefill、传感器同步和执行时间。

高带宽给我们的真正机会在于，可以将这部分性能用于：

更深的隐空间循环推理。
多个候选动作的并行评估。
世界模型的多步预测。
对上一次机器人动作的视觉反馈进行修正。
多任务模型之间的快速切换。
更高频率的视觉语言动作模型推理。

机器人底层电机控制仍应由专门的实时控制系统完成。

这也让我们之前讨论的 Looped Transformer + ROM + Dynamic LoRA 架构重新获得了一层重要意义。

九、高带宽 ROM 与 Looped Transformer 是天然适配的

之前我们提出 Looped Transformer，主要是为了降低 ROM 的面积成本。

现在还可以从带宽和计算资源的角度重新理解它。

假设一个循环骨干包含 3B 权重，采用 4.125 bit 量化。

3
𝐵
×
4.125
/
8
=
1.547
 
𝐺
𝐵
3B×4.125/8=1.547 GB

如果每次循环都重新读取全部骨干权重，在 2.048 TB/s 峰值带宽、70% 有效率下：


| 循环次数 | 每 token 权重读取量 | 权重带宽理论上限 |
| --- | --- | --- |
| 1 | 1.55 GB | 927 tokens/s |
| 2 | 3.09 GB | 463 tokens/s |
| 4 | 6.19 GB | 232 tokens/s |
| 6 | 9.28 GB | 154 tokens/s |
| 8 | 12.38 GB | 116 tokens/s |


这说明即使每轮都完整读取权重，2 TB/s 的带宽预算依然允许我们探索相当深的循环结构。

如果进一步通过局部 SRAM 驻留、模型分块以及循环执行顺序优化，部分权重还可以在计算阵列附近复用，减少重复搬运，但需要结合层间依赖验证。

于是我们有了三种可以共同优化的资源：


| 资源 | 可以换取的能力 |
| --- | --- |
| ROM 容量 | 更多独立参数、更多专家、更多固定知识 |
| ROM 带宽 | 更高生成速度、更多循环、更多候选路径 |
| MAC 算力 | 更高精度、更深推理、更多并行任务 |


这正是我们团队做 Hardware-Kernel-Model Architecture Co-design 应该发挥优势的地方。

模型训练阶段就应该把 ROM 容量、权重读取带宽、每次循环代价和动态 RAM 成本放进模型架构搜索的目标函数。

我们甚至可以针对不同难度的机器人任务，动态决定循环次数，把高带宽带来的性能余量转变为推理能力。

十、还有一个比带宽更重要的指标，功耗

对于具身智能，2 TB/s 的带宽只有在合理功耗下才有意义。

传输功耗可以简化为：

𝑃
=
𝐵
𝑊
×
8
×
𝐸
b
i
t
P=BW×8×E
bit
	​


假设持续传输 2 TB/s 的有效数据。


| 每 bit 的完整读取和传输能耗 | 2 TB/s 对应动态功耗 |
| --- | --- |
| 0.05 pJ/bit | 0.8 W |
| 0.1 pJ/bit | 1.6 W |
| 0.2 pJ/bit | 3.2 W |
| 0.5 pJ/bit | 8 W |
| 1 pJ/bit | 16 W |
| 2 pJ/bit | 32 W |
| 5 pJ/bit | 80 W |


这张表对我们的芯片定义非常重要。

如果希望整颗芯片在 20–30 W 的具身智能功耗预算内运行，同时还要保留足够的计算、SRAM 和 LPDDR 功耗空间，那么 ROM 整个读取路径的能耗目标应该争取做到：

0.2
−
0.5
 
p
J
/
b
i
t
0.2−0.5 pJ/bit
	​


这里包括 ROM 字线驱动、感放、校准、局部数据汇聚、垂直互连以及底片接收。

仅仅做到 Hybrid Bonding 本身的低传输能耗还不够。

也正因为如此，计算底片应该按照 ROM 的物理分布安排 MAC 阵列，尽量让权重从上方进入正下方的计算单元，避免读出以后再通过长距离的全芯片 NoC 搬运。

物理上最理想的数据流，是权重垂直移动，激活和部分和水平移动。

十一、这也改变了之前 14 nm 和 28 nm 的工艺选择结论

之前我们比较 14 nm 与 28 nm，主要看三个因素：

单位面积存储密度。
单片 Wafer 成本。
所需堆叠层数。

现在必须再加入三个因素：

单位面积持续读取带宽。
每 bit 读取能耗。
在目标带宽下的外围电路面积。

14 nm 可能带来的额外收益是，即使 ROM Cell 主要由金属构成，下面的感放、译码器、MUX、数字校准和驱动电路仍然使用晶体管。

先进工艺有机会允许我们在相同面积内布置更多读出通道。


| 指标 | 28 nm ROM Tile | 14 nm ROM Tile |
| --- | --- | --- |
| 晶圆成本 | 优势明显 | 较高 |
| 金属布线密度 | 较低 | 有望更高 |
| 外围数字逻辑密度 | 较低 | 更高 |
| 并行 Bank 数量 | 受外围面积限制 | 有更大设计空间 |
| 工作电压 | 通常较高 | 有机会降低 |
| 差分电容信号裕量 | 需要验证 | 同样需要验证，可能更难 |
| 所需硅片堆叠层数 | 较多 | 有望减少 |
| 独立垂直通道实现难度 | 层数多时更复杂 | 层数减少有利 |
| 单位有效带宽成本 | 尚需重新计算 | 有可能更有优势 |


此前估算的约 135–165 Mbit/mm² 的 14 nm ROM Tile 密度，应该增加一个约束条件，即必须同时满足目标读出带宽。

如果为了获得 2 TB/s 总带宽，额外的外围电路使实际密度从 165 Mbit/mm² 降低到 130 Mbit/mm²，那么之前三层堆叠的设计就可能重新变成四层，成本也会发生变化。

反过来，如果 14 nm 能够同时提供更高密度、更大的带宽和更低的读取能耗，它能够接受的 Wafer 价格也应当高于上一版单纯基于容量计算的结论。

十二、我现在建议重新定义第一代芯片规格

结合我们过去所有的讨论，我会将第一代芯片的架构目标调整为下面这样。


| 指标 | 第一代产品建议目标 |
| --- | --- |
| 目标市场 | 具身智能、机器人、物理 AI |
| 竞争平台 | Jetson AGX Orin、地瓜机器人高端平台、RK182X 类堆叠架构 |
| 计算底片 | 14 nm CMOS |
| 计算底片面积 | 约 400 mm² |
| ROM 工艺 | 14 nm / 28 nm 并行验证 |
| ROM 技术 | 基于 3D-METRO 思路的定制高密度 Metal ROM |
| ROM Tile | 4 × 80 mm²，每层 |
| ROM 堆叠 | 3–5 层目标，取决于实测密度 |
| ROM 可用容量 | 18–22 GB |
| 主模型 | 35B 级 MoE 或等效能力的循环蒸馏骨干 |
| 每组 ROM 数据接口 | 8,192 bit |
| 垂直接口单线速率 | 500 Mbit/s |
| ROM 峰值带宽 | 2 TB/s |
| ROM 持续带宽目标 | 1.2–1.5 TB/s |
| ROM 读出路径能效目标 | 0.2–0.5 pJ/bit |
| LPDDR | 8–16 GB，视上下文及视觉任务决定 |
| LPDDR 用途 | KV Cache、LoRA、动态状态、视觉特征 |
| 单用户主模型 Decode 目标 | 250–500 tokens/s |
| 芯片功耗目标 | 20–30 W |
| 模型更新方式 | LoRA、RAG、软件更新以及新生产批次的 ROM Mask 更新 |


这些是我建议立项验证的工程指标，尤其是带宽、密度、功耗和成本四者能否同时成立，需要由同一套 ROM Macro 的版图和测试芯片回答。

十三、下一步最应该做的技术验证

我认为现在非常值得和清华 3D-METRO 团队讨论一种面向我们产品的新结构。

具体而言，设计一颗 高密度、多 Bank、超宽输出、与计算分离的 Metal ROM Macro。

第一轮可以先验证一个 8 Mibit 的宏，目标如下。


| 验证项目 | 建议目标 |
| --- | --- |
| 单宏容量 | 8 Mibit |
| 完整宏密度 | ≥125 Mbit/mm²，挑战 165 Mbit/mm² |
| 局部读出周期 | ≤8 ns |
| 逻辑读出宽度 | 128 bit 或 256 bit |
| 动态读取能耗 | ≤0.5 pJ/bit，单独列出各环节 |
| 感放 | 局部差分感放及偏移校准 |
| 容错 | 冗余、纠错及模型感知容错联合验证 |
| 数据接口 | 面向垂直互连的数字宽接口 |
| 工艺 | 28 nm 与 14 nm 对照 |
| 测试内容 | PVT、温漂、相邻金属串扰、制造偏差、持续读出功耗 |


这里还有四个决定项目价值的问题需要用实验回答：

去掉原始 3D-METRO 的计算逻辑以后，存储密度到底能提高多少？
增加并行感放和读出通道后，还能保留多少密度收益？
给定功耗预算，实际能够同时激活多少 Bank？
在真实 MoE 路由和 Looped Transformer 执行轨迹下，能够获得多少持续有效带宽？

国内供应链方面，武汉新芯已经公开披露其具备多晶圆 Cu-Cu 堆叠、TSV、混合键合及芯片与晶圆异构集成能力，可以作为重点技术交流对象。具体的宽接口设计规则、堆叠层数和报价仍需要针对我们的产品确认。
xmcwh.com

最后的判断

我认为这次关于带宽的讨论，实际上进一步强化了整个创业项目的技术逻辑。

如果只是为了省掉十几 GB 的 LPDDR 而引入 Mask ROM，客户很容易质疑模型固化、更新成本和先进封装带来的复杂性。

如果我们能够同时实现以下几个目标，产品价值就会发生根本变化：

用高密度 ROM 存储 35B 级模型的固定参数。
用直接键合获得 1–4 TB/s 级别的权重读取带宽。
用低频超宽并行接口控制数据搬运功耗。
用 Looped Transformer 将带宽和计算资源转化为更强的推理能力。
用动态 LoRA、RAG 和年度 ROM Mask 迭代保持模型的长期演进。
用模型、算子和硬件的联合设计，充分利用固定权重提供的自由度。

我们真正值得追求的产品，是一颗在机器人能够接受的成本和功耗下，拥有数据中心级权重带宽的端侧推理芯片。

它放弃了一部分通用计算平台的模型自由度，换取数量级更高的本地权重带宽，并将这一带宽优势转化为机器人实时理解、推理和行动的能力。

这个方向比单纯强调 ROM 的每 GB 成本，更有技术壁垒，也更能够解释为什么客户应该从 Jetson 迁移到我们的平台。

---

## Turn 54

### User *(Msg #108)*

按照2TB/s的带宽目标，考虑ROM读出电路、TSV和bonding的面积开销，重新估算一下14nm和28nm的实际ROM密度、stacking层数、功耗和整颗芯片的成本

### ChatGPT *(Msg #109)*

我重新建立了一套包含 ROM 阵列、局部读出电路、并行 Bank、高速输出电路、TSV、Hybrid Bonding、堆叠良率和整机功耗 的成本模型。

这次计算有一个重要发现。2 TB/s 带宽本身并不会吃掉太多 ROM 面积。真正决定这条技术路线经济性的，是 3D-METRO 的局部读出电路能否高效地隐藏在金属存储阵列下方，以及由此决定的硅片堆叠层数。

在目前的基准假设下，我会优先推进 14 nm 计算底片 + 14 nm Metal ROM + 四组四层独立堆叠，同时保留 28 nm ROM 作为低成本备选。

我将完整计算整理成了七页技术报告，并做了一个可以修改 45 项参数、自动重新计算密度、层数、功耗和成本 的 HTML 模型。

ROM_Tile_2TBs_14nm_28nm_CN.html
 — 交互式成本模型，可直接替换 Foundry 和封装厂的报价。
一、核心估算结果

沿用我们之前讨论的产品架构，将计算逻辑放在底片，将主模型的常用权重和 MoE 专家权重全部 ROM 化。


| 技术指标 | 14 nm ROM 方案 | 28 nm ROM 方案 |
| --- | --- | --- |
| 计算底片工艺 | 14 nm | 14 nm |
| 计算底片面积 | 400 mm² | 400 mm² |
| 单颗 ROM Tile 面积 | 80 mm² | 80 mm² |
| 独立 ROM Stack 数量 | 4 | 4 |
| ROM 原始阵列密度估算 | 215.6 Mbit/mm² | 138.0 Mbit/mm² |
| 考虑外围电路后的整片毛密度 | 135.8 Mbit/mm² | 85.8 Mbit/mm² |
| 扣除 10% 冗余后的净密度 | 122.2 Mbit/mm² | 77.2 Mbit/mm² |
| 每颗 ROM 可用容量 | 1.222 GB | 0.772 GB |
| 每组 ROM 堆叠层数 | 4 层 | 6 层 |
| ROM 裸片总数 | 16 颗 | 24 颗 |
| ROM 硅片总面积 | 1,280 mm² | 1,920 mm² |
| ROM 可用总容量 | 19.55 GB | 18.52 GB |
| 峰值权重带宽 | 2.048 TB/s | 2.064 TB/s |
| 按 70% 利用率的有效带宽 | 1.434 TB/s | 1.445 TB/s |
| ROM 系统功耗估算 | 5.38 W | 7.51 W |
| 整颗封装芯片功耗估算 | 15.6 W | 17.7 W |
| 加上外部 LPDDR 后 | 18.6 W | 20.7 W |
| 整颗封装芯片制造成本 | ¥2,280 | ¥2,411 |
| 加上 8 GB LPDDR | ¥3,044 | ¥3,176 |
| 完整计算模组制造成本 | ¥3,915 | ¥4,048 |


这里的 2 TB/s 延续上一轮讨论中的峰值带宽定义。后面我还会计算真正持续交付 2 TB/s 的方案。

以上是基于公开论文、工艺参数和明确工程假设建立的设计估算。目前尚无中芯国际该结构的完整 ROM Macro 版图和实测功耗，尤其是整片净密度，需要通过测试芯片确认。

二、重新估算 3D-METRO 的实际 ROM 密度
2.1 首先纠正一个容易高估密度的问题

清华 3D-METRO 公开论文中最重要的几个数据是：


| 原论文指标 | 数值 |
| --- | --- |
| 工艺 | 28 nm CMOS |
| 金属层数 | 13 |
| ROM Array Density | 165.6 Mbit/mm² |
| ROM-CiM 区域面积 | 155 mm² |
| SRAM-CiM 区域面积 | 53 mm² |
| SRAM Buffer 面积 | 80 mm² |
| 整体芯片面积 | 约 300 mm² |
| On-chip Weights | 3,342 Mbit |


清华团队采用差分寄生电容编码、StrongARM Latch 和局部恢复电路，在仿真中实现上述阵列密度，并提出将部分外围电路布置在多层金属 ROM 下方。
aspdac.com
+1

但如果直接用 3,342 Mbit 除以 155 mm²，即使将所有片上权重都归入 ROM-CiM 区域，也只能得到：

𝐷
R
O
M
−
C
i
M
≤
3342
155
=
21.56
 
M
b
i
t
/
m
m
2
D
ROM−CiM
	​

≤
155
3342
	​

=21.56 Mbit/mm
2

这和 165.6 Mbit/mm² 存在非常大的差距。

我们的方案之所以值得研究，正是因为可以把其中大量计算逻辑移到独立的计算底片。

需要保留在 ROM Tile 上的主要是：

金属 ROM 阵列。
Word Line 驱动电路。
Bit Line 与差分读取电路。
Sense Amplifier。
Offset Compensation 与局部恢复电路。
地址译码和 MUX。
ECC、冗余和测试电路。
宽接口数字输出。
TSV 和 Bonding 互连。

因此，我们可以争取比原始 ROM-CiM 系统高得多的存储利用率。不过，从公开的 21.56 Mbit/mm² 计算区域密度，提高到纯 ROM Tile 的 85–135 Mbit/mm²，依然是一项需要独立验证的核心技术创新。

2.2 14 nm 与 28 nm 的原始阵列密度

中芯国际公开招股文件明确记载，其 14 nm FinFET 工艺支持最多 13 层铜金属互连。ICCAD 公开论文给出的行业工艺参数中，28 nm 的 M1 Pitch 约为 90 nm，14/16 nm 约为 64 nm。
hkexnews.hk
+1

考虑到高层金属间距、供电、金属填充、寄生电容以及工艺差异，我继续使用上一版较温和的几何外推模型。

𝐷
a
r
r
a
y
=
27.6
×
𝑁
×
(
90
𝑃
)
2
D
array
	​

=27.6×N×(
P
90
	​

)
2

其中，27.6 来自将清华论文的 165.6 Mbit/mm² 按六个等效存储平面归一化。这个归一方法属于我们的建模假设，论文没有公开足以确定等效平面数的完整 GDS。


| 参数 | 14 nm | 28 nm |
| --- | --- | --- |
| 等效存储平面 | 5 | 5 |
| 等效金属节距 | 72 nm | 90 nm |
| 单平面等效密度 | 43.125 Mbit/mm² | 27.6 Mbit/mm² |
| 原始阵列密度 | 215.625 Mbit/mm² | 138 Mbit/mm² |


接下来要计算的是，80 mm² 的 ROM Tile 中，真正能够放置这些阵列的面积还剩多少。

三、2 TB/s 带宽究竟需要多少读出电路？

我们将 2.048 TB/s 分配给四个独立的 ROM Stack。

每组承担：

𝐵
𝑊
s
t
a
c
k
=
512
 
𝐺
𝐵
/
𝑠
BW
stack
	​

=512 GB/s

假定每条垂直数据线工作在 500 Mbit/s。

每组需要：

𝑊
s
t
a
c
k
=
512
×
8
0.5
=
8192
 
𝑏
𝑖
𝑡
W
stack
	​

=
0.5
512×8
	​

=8192 bit
3.1 14 nm 四层方案

每层提供独立的数据通路：

8192
/
4
=
2048
 
𝑏
𝑖
𝑡
8192/4=2048 bit

单层峰值带宽为 128 GB/s。

假设每个逻辑 Bank 可以每 8 ns 输出 128 bit，每个 Bank 提供 2 GB/s，则每层需要 64 个同时工作的逻辑读口。

3.2 28 nm 六层方案

每层平均需要 1,365 根数据线，按 32 bit 边界向上取整为 1,376 根。

每层需要 43 个同时工作的 128 bit 读口。


| 参数 | 14 nm ROM | 28 nm ROM |
| --- | --- | --- |
| 单组 ROM 层数 | 4 | 6 |
| 每层垂直数据线 | 2,048 | 1,376 |
| 单线速率 | 500 Mbit/s | 500 Mbit/s |
| 每层读取带宽 | 128 GB/s | 86 GB/s |
| 逻辑 Bank 读出宽度 | 128 bit | 128 bit |
| 读取周期 | 8 ns | 8 ns |
| 每层并行读口 | 64 | 43 |
| 全芯片并行读口 | 1,024 | 1,032 |
| 整体峰值带宽 | 2,048 GB/s | 2,064 GB/s |


这里有一个值得注意的现象。

堆叠层数越多，每一层需要承担的并行读取压力反而越小。

28 nm 虽然需要更多硅片，但可以将读出并行度分散在更多层上。这是 28 nm 方案的一部分补偿优势。

四、TSV 和 Hybrid Bonding 到底占多少面积？

这是本轮重新计算的重点。

我采用以下封装设计预算。


| 参数 | 基准假设 |
| --- | --- |
| Hybrid Bonding Pitch | 10 μm |
| TSV 有效 Pitch，含禁布区 | 20 μm |
| 每层独立数据通路 | 支持 |
| 控制、电源、地线、备用通路附加比例 | 50% |
| ROM Die 面积 | 80 mm² |
| 最大穿透通路 | 按最底层 ROM 计算 |


imec 已经公开展示 2 μm 间距的 Die-to-Wafer Hybrid Bonding。业界也曾公开 5 μm 直径、10 μm 间距的 TSV 工艺。武汉新芯公开平台具备多晶圆堆叠、混合键合和 TSV 集成能力。这里采用的 10 μm 与 20 μm 是设计预算，国内供应商的具体规则有待确认。
imec
+2

4.1 14 nm 四层 ROM

最底层 ROM 需要让上面三层的数据穿过。

𝑁
T
S
V
=
2048
×
3
×
1.5
=
9216
N
TSV
	​

=2048×3×1.5=9216

计入禁布区后的面积约为：

𝐴
T
S
V
=
9216
×
20
2
/
10
6
=
3.6864
 
𝑚
𝑚
2
A
TSV
	​

=9216×20
2
/10
6
=3.6864 mm
2

本层自行输出所需的额外 Bonding 面积：

𝐴
b
o
n
d
=
2048
×
1.5
×
10
2
/
10
6
=
0.3072
 
𝑚
𝑚
2
A
bond
	​

=2048×1.5×10
2
/10
6
=0.3072 mm
2

因此：

𝐴
v
e
r
t
i
c
a
l
=
3.994
 
𝑚
𝑚
2
A
vertical
	​

=3.994 mm
2
	​


约占整个 ROM Tile 的 5.0%。

4.2 28 nm 六层 ROM

同样计算：

𝑁
T
S
V
=
1376
×
5
×
1.5
=
10320
N
TSV
	​

=1376×5×1.5=10320
𝐴
T
S
V
=
4.128
 
𝑚
𝑚
2
A
TSV
	​

=4.128 mm
2

再加本层 Bonding 面积：

𝐴
b
o
n
d
=
0.2064
 
𝑚
𝑚
2
A
bond
	​

=0.2064 mm
2

因此：

𝐴
v
e
r
t
i
c
a
l
=
4.334
 
𝑚
𝑚
2
A
vertical
	​

=4.334 mm
2
	​


约占整个 ROM Tile 的 5.42%。


| 垂直互连面积开销 | 14 nm 四层 | 28 nm 六层 |
| --- | --- | --- |
| 穿透 TSV 及禁布区 | 3.69 mm² | 4.13 mm² |
| 本层额外 Bonding | 0.31 mm² | 0.21 mm² |
| 合计 | 3.99 mm² | 4.33 mm² |
| 占 ROM Tile 面积 | 4.99% | 5.42% |


为了便于各层统一布局和等容量分片，我让上层 ROM 也保留与最底层相同的垂直互连面积预算。实际设计可以针对不同层重新利用部分面积。

同时，已经重叠在 TSV 区域内的键合焊盘只计算一次。

这个计算支持了我们之前的判断。每组 512 GB/s 的垂直互连，在面积上完全值得推进。

五、加入 ROM 读出电路后，最终密度是多少？

读出电路要分为两部分。

第一部分是与容量相关的局部读取电路

包括局部感放、译码、补偿、预充电、电容感测和选择器等。

由于 3D-METRO 的数据存储主要发生在金属层，底部晶体管层可以用于布置这些电路。

本轮继续采用局部面积倍数 
𝑘
=
1.35
k=1.35。

即每 1 mm² 金属存储阵列，需要另外保留 0.35 mm² 无法隐藏在阵列下方的局部电路及布线空间。

第二部分是与带宽相关的并行输出电路

针对前面计算出的并行读口，我为每个 128 bit 逻辑读口预留以下增量面积。


| 工艺 | 每个高速输出读口预算 | 读口数量 | 总面积 |
| --- | --- | --- | --- |
| 14 nm | 0.025 mm² | 64 | 1.60 mm² |
| 28 nm | 0.050 mm² | 43 | 2.15 mm² |


这里包括数字锁存、数据汇聚、并串转换和输出驱动。局部感放已经在第一部分计算。这两个读口面积数值是版图设计预算，需要通过综合、布局布线和寄生提取替换。

5.1 完整的面积分配

| 面积用途 | 14 nm ROM | 28 nm ROM |
| --- | --- | --- |
| ROM Tile 总面积 | 80.00 mm² | 80.00 mm² |
| 全局供电、时钟、测试及边缘 | 6.40 mm² | 6.40 mm² |
| TSV 及禁布区 | 3.69 mm² | 4.13 mm² |
| 额外 Bonding | 0.31 mm² | 0.21 mm² |
| 高速读出及输出接口 | 1.60 mm² | 2.15 mm² |
| 局部读出电路及布线净开销 | 17.63 mm² | 17.40 mm² |
| 实际存储阵列等效面积 | 50.38 mm² | 49.72 mm² |
| 阵列面积利用率 | 62.97% | 62.14% |

5.2 最终存储密度
𝐷
g
r
o
s
s
=
𝐷
a
r
r
a
y
×
𝐴
a
r
r
a
y
80
D
gross
	​

=D
array
	​

×
80
A
array
	​

	​


再扣除 10% 的容量，用于修复、冗余及纠错。


| 密度指标 | 14 nm | 28 nm |
| --- | --- | --- |
| 原始阵列密度 | 215.63 | 138.00 |
| 整片毛密度 | 135.78 | 85.76 |
| 整片有效净密度 | 122.20 | 77.18 |
| 单颗毛容量 | 1,358 MB | 858 MB |
| 单颗可用容量 | 1,222 MB | 772 MB |


密度单位均为 Mbit/mm²，容量采用十进制 MB。

有意思的是，14 nm 重新逐项计算后得到的 135.78 Mbit/mm²，恰好与我们上一次粗略估计的 135.76 Mbit/mm² 非常接近。

这是因为本轮显式计算的固定区、TSV 和高速输出区合计接近 12 mm²，相当于上一版预留的 15% 全局面积。两次估算的接近也有共同假设带来的影响，不能视为独立验证。

六、Qwen4-35B 全部主干权重需要堆叠多少层？

根据 Qwen 官方模型卡，Qwen4-35B-A3B 有 40 层、256 个路由专家，每次激活 8 个路由专家和一个共享专家，专家中间维度为 512，隐藏维度为 2,048。
Hugging Face

按照此前的主干预算：

𝑁
e
x
p
e
r
t
=
40
×
256
×
3
×
2048
×
512
N
expert
	​

=40×256×3×2048×512
=
32.2123
𝐵
=32.2123B

| 权重类型 | 参数规模 | 按 4.125 bit 计算 |
| --- | --- | --- |
| 全部路由专家 | 32.212 B | 16.609 GB |
| Attention、共享专家等常用权重预算 | 2.300 B | 1.186 GB |
| 总计 | 34.512 B | 17.795 GB |


每个参数 4.125 bit 包含简化的量化元数据预算。

本轮采用合并存储方案，将常用权重分散到各层独立 Bank 中，从而取消单独的 Hot Weight ROM 层。

6.1 两种工艺需要的堆叠层数

| 堆叠层数 | 14 nm 约可用容量 | 28 nm 约可用容量 |
| --- | --- | --- |
| 3 层 | 14.6 GB | 9.1 GB |
| 4 层 | 19.55 GB | 12.2 GB |
| 5 层 | 24.46 GB | 15.4 GB |
| 6 层 | 29.4 GB | 18.52 GB |
| 7 层 | 34.3 GB | 21.67 GB |
| 8 层 | 39.2 GB | 24.86 GB |


表中不同层数重新分配读出通道，容量为近似值。

因此最终拓扑为：

14 nm · 400 mm² 计算底片
14 nm ROM · 每组四层
计算阵列 A
计算阵列 B
计算阵列 C
计算阵列 D
SRAM · Attention · MoE 调度激活与部分和归约
Stack A4.89 GB
Stack B4.89 GB
Stack C4.89 GB
Stack D4.89 GB
8 GB LPDDR5KV Cache · LoRA
512 GB/s
512 GB/s
512 GB/s
512 GB/s
动态状态

14 nm 四层将 19.55 GB 的存储容量分布在计算底片正上方，四个计算区域分别直接消费本地 ROM 权重。

另外需要注意，官方模型还包含额外的 20B N-gram Embedding 和 2B MTP。当前成本模型延续此前的主干权重范围，尚未把这些附加模块及视觉编码器的完整存储和计算成本计入。即便按完整的 35B 主模型参数取整，18.05 GB 的需求仍能放进上述两种基准方案。

七、如果要求持续 2 TB/s，情况会发生什么变化？

这里有一个重要的设计选择。

按照 70% 有效率，持续获得 2 TB/s 至少需要：

𝐵
𝑊
p
e
a
k
=
2
0.7
=
2.857
 
𝑇
𝐵
/
𝑠
BW
peak
	​

=
0.7
2
	​

=2.857 TB/s

我们可以通过两条路线实现。

路线 A：增加垂直数据通路数量

维持 500 Mbit/s，将每组接口从 8,192 bit 增加到 12,288 bit 左右。

路线 B：保持垂直数据通路数量，提高单线速率

将单线速率从 500 Mbit/s 提高到 750 Mbit/s，同时增加 ROM 内部并行读口。

重新计算结果如下。


| 方案 | 工艺 | 每层数据线 | 每层读口 | ROM 层数 | 可用容量 | 有效带宽 |
| --- | --- | --- | --- | --- | --- | --- |
| 原始基准 | 14 nm | 2,048 | 64 | 4 | 19.55 GB | 1.434 TB/s |
| 原始基准 | 28 nm | 1,376 | 43 | 6 | 18.52 GB | 1.445 TB/s |
| 最低持续 2 TB/s | 14 nm | 2,880 | 90 | 4 | 18.90 GB | 2.016 TB/s |
| 最低持续 2 TB/s | 28 nm | 1,920 | 60 | 6 | 17.82 GB | 2.016 TB/s |
| 增加位宽并留余量 | 14 nm | 3,072 | 96 | 4 | 18.75 GB | 2.150 TB/s |
| 增加位宽并留余量 | 28 nm | 1,760 | 55 | 7 | 20.69 GB | 2.156 TB/s |
| 提高至 750 Mbit/s | 14 nm | 2,048 | 96 | 4 | 19.32 GB | 2.150 TB/s |
| 提高至 750 Mbit/s | 28 nm | 1,376 | 65 | 6 | 18.22 GB | 2.167 TB/s |

这一轮计算中最有价值的发现

28 nm 六层方案的容量余量实际上非常小。

在最低持续带宽方案中，只剩约 21 MB 的额外空间。如果进一步增加接口位宽，提高带宽余量，六层可用容量会下降到约 17.65 GB，少了约 145 MB，就需要增加整整一层 ROM。

四组一起增加一层，相当于多用四颗 ROM Die，以及四次接合。

这也是为什么我现在更愿意优先验证 750 Mbit/s 的垂直接口。

将单线速率提高 50%，如果可以维持足够的信号裕量和较低的传输功耗，就能减少 TSV 数量，并降低整个系统的面积压力。

八、重新估算整颗芯片功耗
8.1 ROM 权重读取功耗

公开产业资料给出了几个可以用于建立功耗预算的参考点。

UCIe-3D 在 9 μm 间距下的目标互连能耗约为 0.05 pJ/bit。
ISSCC 公布的 SEDRAM 混合键合存储系统实现了 0.88 pJ/bit 的 Logic-to-Memory Interface。
华邦 CUBE 的公开资料提出小于 100 mm² 的四层 DRAM 设计实现超过 1 TB/s 的带宽目标。
Synopsys
+2

不同技术的测量边界有所区别。对于我们的 Metal ROM，需要分别计算阵列读出和垂直传输。

我采用以下工程能耗预算。


| 每 bit 能量组成 | 14 nm ROM | 28 nm ROM |
| --- | --- | --- |
| ROM 感测、译码、局部读取及汇聚 | 0.290 pJ | 0.400 pJ |
| 底部直接键合及接收 | 0.050 pJ | 0.050 pJ |
| 每增加一层 TSV 穿透 | 0.030 pJ | 0.030 pJ |
| 平均额外穿透层数 | 1.5 | 2.5 |
| 完整动态读出能耗 | 0.385 pJ/bit | 0.525 pJ/bit |


其中 0.29 和 0.40 pJ/bit 是对新 ROM 架构设定的电路设计预算，尚未有对应硅片数据。

计算公式为：

𝑃
R
O
M
,
d
y
n
a
m
i
c
=
8
×
𝐵
𝑊
T
B
/
s
×
𝐸
p
J
/
b
i
t
P
ROM,dynamic
	​

=8×BW
TB/s
	​

×E
pJ/bit
	​

8.2 持续 2 TB/s 时的总功耗

| 功耗组成 | 14 nm 四层 | 28 nm 六层 |
| --- | --- | --- |
| ROM 动态读取与传输 | 6.16 W | 8.40 W |
| ROM 常开及静态预算 | 0.96 W | 1.44 W |
| ROM 系统合计 | 7.12 W | 9.84 W |
| 权重矩阵乘加 | 3.10 W | 3.10 W |
| 底片其他逻辑、SRAM、NoC、时钟 | 8.00 W | 8.00 W |
| 整颗封装芯片 | 18.22 W | 20.94 W |
| LPDDR 及相关动态内存预算 | 3.00 W | 3.00 W |
| 芯片加外部内存 | 21.22 W | 23.94 W |


计算底片按 0.8 pJ/MAC、每 4.125 bit 权重对应一次 MAC 估算。

这些功耗对应持续单次权重消费的数据流。高 Batch Prefill、权重复用、多摄像头视觉处理和其他并发计算可能使底片进入不同的功耗区间。

8.3 功耗的敏感性分析

假设实际测出的完整读取能耗高于预期。


| 完整 ROM 路径能耗 | 2 TB/s 动态读取功耗 | 14 nm 方案含 LPDDR 总功耗 |
| --- | --- | --- |
| 0.20 pJ/bit | 3.20 W | 18.26 W |
| 0.30 pJ/bit | 4.80 W | 19.86 W |
| 0.385 pJ/bit | 6.16 W | 21.22 W |
| 0.50 pJ/bit | 8.00 W | 23.06 W |
| 0.70 pJ/bit | 11.20 W | 26.26 W |
| 0.88 pJ/bit | 14.08 W | 29.14 W |
| 1.00 pJ/bit | 16.00 W | 31.06 W |
| 1.20 pJ/bit | 19.20 W | 34.26 W |


所以对机器人产品而言，我们可以明确一个很有价值的芯片研发验收条件：

𝐸
R
O
M
,
t
o
t
a
l
<
0.9
 
p
J
/
b
i
t
E
ROM,total
	​

<0.9 pJ/bit
	​


在当前其他功耗预算下，做到这一点就可以争取在 30 W 内持续交付 2 TB/s。

如果做到 0.4 pJ/bit 左右，则可以进一步争取 20–22 W 的系统功耗。

九、重新计算晶圆、TSV、Bonding 和封装成本

这次我把上一版合并估算的部分费用拆开，尤其增加了 TSV、晶圆减薄、背面加工和对应的良率损失。

9.1 成本模型输入

| 成本参数 | 14 nm ROM | 28 nm ROM |
| --- | --- | --- |
| 300 mm Wafer | $5,000 | $3,000 |
| 每片可切 80 mm² Die | 775 | 775 |
| 原始 ROM Die 良率 | 85% | 90% |
| TSV、减薄、背面加工增量/晶圆 | $900 | $900 |
| TSV 加工通过率 | 98% | 98% |
| 单颗裸片测试 | $0.50 | $0.50 |
| 每次层间 Bonding | $2 | $2 |
| 单次 Bonding 良率 | 98.5% | 98.5% |
| 每组堆栈筛选测试 | $3 | $3 |
| 四组堆栈与底片接合 | $32 | $32 |
| 最终封装及测试 | $36 | $36 |
| 最终封测良率 | 98% | 98% |


公开的行业估价资料将中芯国际通用 22/28 nm 晶圆放在 $1,500–2,500 的区间。因此，当前 28 nm 的 $3,000 是为较多金属层和定制工艺保留的成本空间。14 nm 的 $5,000 同样沿用之前的规划价格。两者都需要实际 RFQ 验证。
siliconanalysts.com

此外，IMAPS 公开的 Face-to-Back 3D 封装成本研究也表明，TSV 制造、背面工艺和良率损失都是容易被忽略的重要成本组成。
IMAPS 3D InCites Content Platform

9.2 单颗 ROM Die 成本

最上面一层不需要让其他 ROM 的数据穿过，因此可以使用无穿透 TSV 的版本。


| 裸片类型 | 14 nm | 28 nm |
| --- | --- | --- |
| 顶层 ROM 良片 | $8.09 | $4.80 |
| 带 TSV 的中下层 ROM 良片 | $9.64 | $6.21 |


计算底片则继续沿用：

𝐶
b
a
s
e
=
5000
137
×
70
%
+
3
=
$
55.14
C
base
	​

=
137×70%
5000
	​

+3=$55.14
9.3 每组 Stack 成本

假设先完成独立 ROM Stack 的组装和测试，再将四组已经验证合格的堆栈分别接到底片。

𝐶
s
t
a
c
k
=
𝐶
t
o
p
+
(
𝐻
−
1
)
(
𝐶
T
S
V
+
𝐶
b
o
n
d
)
+
𝐶
t
e
s
t
𝑌
b
o
n
d
𝐻
−
1
C
stack
	​

=
Y
bond
H−1
	​

C
top
	​

+(H−1)(C
TSV
	​

+C
bond
	​

)+C
test
	​

	​


得到：


| 成本项目 | 14 nm 四层 | 28 nm 六层 |
| --- | --- | --- |
| 单组 ROM Stack 成本 | $48.14 | $52.66 |
| 四组 ROM Stack 成本 | $192.57 | $210.65 |
| 四组 ROM Stack 人民币成本 | ¥1,291 | ¥1,413 |


虽然 14 nm 单颗 ROM Die 贵了很多，但最终组成完整的存储系统后，反而更便宜。

9.4 整颗芯片成本

| 成本组成 | 14 nm 四层 | 28 nm 六层 |
| --- | --- | --- |
| 400 mm² 计算底片 | $55.14 | $55.14 |
| ROM 裸片及测试 | $129.44 | $115.23 |
| TSV 及背面加工、额外良损 | $18.59 | $28.09 |
| ROM 层间 Bonding 及组测 | $36.00 | $52.00 |
| ROM 组内报废损失 | $8.54 | $15.33 |
| 四组 Stack 与底片 Bonding | $32.00 | $32.00 |
| 最终封装、测试 | $36.00 | $36.00 |
| 最终接合及封装良率损失 | $24.23 | $25.75 |
| 合计美元成本 | $339.93 | $359.53 |
| 人民币制造成本 | ¥2,280 | ¥2,411 |


人民币折算沿用上一版的 6.706 汇率，以便直接进行不同版本的成本比较。

9.5 最终模组成本

| 项目 | 14 nm 方案 | 28 nm 方案 |
| --- | --- | --- |
| 封装完成的 LPU 芯片 | ¥2,280 | ¥2,411 |
| 8 GB LPDDR | ¥764 | ¥764 |
| PCB、PMIC、Flash、接口等板级物料 | ¥832 | ¥832 |
| 模组组装良率损失 | ¥39 | ¥40 |
| 最终模组制造成本 | ¥3,915 | ¥4,048 |


LPDDR 和板级物料采用上一版 $114 与 $124 的预算。以上不包含研发、Mask、IP 授权、税费、渠道和利润。

十、哪些因素会彻底改变 14 nm 和 28 nm 的选择？

我认为以下三个因素比单纯比较晶圆价格更加重要。

10.1 实际 ROM 密度不及预期

这是最大的技术风险。


| 工艺与面积情景 | 14 nm 毛密度 | 14 nm 层数 | 28 nm 毛密度 | 28 nm 层数 |
| --- | --- | --- | --- | --- |
| 基准五平面 | 135.8 | 4 | 85.8 | 6 |
| 有效平面仅四层 | 108.7 | 5 | 69.0 | 8 |
| TSV Pitch 增至 25 μm | 131.6 | 4 | 82.8 | 6 |
| TSV Pitch 增至 30 μm | 126.6 | 4 | 79.2 | 7 |
| 局部面积倍数增至 1.50 | 122.3 | 5 | 77.4 | 7 |
| 局部面积倍数增至 2.00 | 91.9 | 6 | 58.3 | 9 |


对应的整颗封装芯片成本为：


| 14 nm 层数 | 封装芯片成本 | 28 nm 层数 | 封装芯片成本 |
| --- | --- | --- | --- |
| 3 层 | ¥1,910 | 5 层 | ¥2,135 |
| 4 层 | ¥2,280 | 6 层 | ¥2,411 |
| 5 层 | ¥2,660 | 7 层 | ¥2,696 |
| 6 层 | ¥3,053 | 8 层 | ¥2,988 |
| 7 层 | ¥3,456 | 9 层 | ¥3,290 |


这说明我们的成本与 ROM 密度呈明显的阶梯关系。

14 nm 毛密度从 135.8 下降至 125 Mbit/mm²，整颗芯片的制造成本基本不变。

但一旦跌破约 123.58 Mbit/mm²，就要从四层变成五层，成本立即增加约 381 元。

研发团队应该围绕减少整整一层 ROM 进行优化。

10.2 28 nm 的真实 Wafer 价格

维持 14 nm 四层、28 nm 六层不变。


| 28 nm Wafer 价格 | 28 nm 封装芯片成本 | 相对 14 nm 四层 |
| --- | --- | --- |
| $2,000 | ¥2,137 | 便宜 ¥143 |
| $2,500 | ¥2,274 | 便宜约 ¥6 |
| $2,521 | ¥2,280 | 持平 |
| $3,000 | ¥2,411 | 贵 ¥131 |
| $3,500 | ¥2,548 | 贵 ¥269 |


两个关键的采购谈判数字是：

14 nm 晶圆价格为 $5,000 时，28 nm 的成本分界约为 $2,521/片。
28 nm 晶圆价格为 $3,000 时，14 nm 的成本分界约为 $5,701/片。

如果中芯能够提供 $2,000 左右、满足 ROM 所需金属层条件的 28 nm 晶圆，28 nm 在六层堆叠下仍然具有很强的经济性。

10.3 能否先将 ROM Stack 完整测试

这是之前你提出将四组 ROM 分别 Bonding 的另一个重要价值。


| 制造方式 | 14 nm 四层 | 28 nm 六层 |
| --- | --- | --- |
| 独立组装、筛选 ROM Stack 后接到底片 | ¥2,280 | ¥2,411 |
| 所有层直接组装后统一判废 | ¥2,610 | ¥3,024 |
| 前者节省 | ¥330 | ¥613 |


后者采用所有接合完成后才发现失效、整包报废的压力情景。

这意味着，对于封装厂，除了询问 Hybrid Bonding Pitch 和 TSV Pitch，我们还应该重点确认：

是否支持独立 ROM Stack 的预组装。
是否可以对完整堆栈执行 Known Good Stack 测试。
是否支持已测试堆栈向大面积计算底片的精确贴装。
是否可以设计冗余 TSV 和数据通路，允许部分通道失效后继续工作。

从成本角度看，成熟的堆栈测试能力可能比再缩小几微米的键合间距更有价值。

十一、我会如何确定第一代产品的技术路线

综合这次复算，我会把第一代芯片定义为以下三个版本中的主力版本。


| 规格 | 成本优先版 | 主力产品版 | 高性能探索版 |
| --- | --- | --- | --- |
| 计算工艺 | 14 nm | 14 nm | 14 nm |
| ROM 工艺 | 28 nm | 14 nm | 14 nm |
| 计算底片 | 400 mm² | 400 mm² | 400 mm² |
| ROM Tile | 4 × 80 mm² | 4 × 80 mm² | 4 × 80 mm² |
| ROM 层数 | 6 层 | 4 层 | 3 层目标 |
| 每线速率 | 500 Mbit/s | 750 Mbit/s | 待联合优化 |
| 峰值带宽 | 2.064 TB/s | 3.072 TB/s | ≥3 TB/s |
| 有效带宽目标 | 1.445 TB/s | 2.150 TB/s | ≥2 TB/s |
| 可用 ROM 容量 | 18.52 GB | 19.32 GB | ≥17.8 GB |
| LPDDR | 8 GB | 8 GB | 8–16 GB |
| 封装制造成本目标 | ¥2,411 | ¥2,280 | ¥1,910 左右 |
| 含 LPDDR 功耗预算 | 20.7 W | 约 22 W | 待验证 |


主力产品的成本估计假设提速后的接收电路仍能放在现有底片和 ROM 面积内，封装厂不因此额外收取加工费用。若需要增加专用 PHY 或重新扩大底片，成本需要相应修订。

十二、对创业项目最重要的技术结论

这次计算让我更加确信，第一轮研发的核心应该集中到三个可以量化验证的工程问题上。

第一，14 nm Metal ROM 能否实现超过 125 Mbit/mm² 的完整裸片密度？

这是四层 ROM 架构成立的关键。

根据本轮模型，如果选择一个 8 Mibit 的测试宏，包含局部感放和恢复电路，但不包含已经单独预留的全局接口和 TSV 区域，它的面积上限应控制在：


| 工艺 | 必须达到的宏面积 |
| --- | --- |
| 14 nm | ≤0.0577 mm² |
| 28 nm | ≤0.0854 mm² |


这个指标可以直接成为和清华实验室、Foundry 讨论联合开发的技术任务。

第二，能否在 8 ns 内完成可靠的并行读取？

如果 14 nm 每颗 ROM 能够配置 96 个同时工作的 128 bit 逻辑读取端口，就能够支持每组四层、750 Mbit/s 接口、总计 3.072 TB/s 的峰值带宽目标。

第三，完整读取路径能否低于 0.9 pJ/bit？

这决定了具身智能设备能否以 30 W 以内的功耗持续使用 2 TB/s 的权重带宽。

最终判断

我会把本轮结果压缩成以下四个数字，作为第一代芯片的立项依据。


| 核心目标 | 技术指标 |
| --- | --- |
| 完整 ROM 裸片毛密度 | ≥125 Mbit/mm² |
| 持续有效权重带宽 | ≥2 TB/s |
| 封装芯片加 LPDDR 功耗 | ≤25 W 设计目标 |
| 封装芯片制造成本 | 约 ¥2,300 |


如果这四项指标可以同时实现，我们就能够用国内 14 nm 工艺、定制 Metal ROM 和三维封装，构建一个具有约 19 GB 固定权重容量和 TB/s 级本地带宽的端侧推理平台。

更有意思的是，决定最终成本的那几百 MB 容量，恰恰是模型与硬件协同设计可以发挥巨大作用的地方。

例如，14 nm 六个等效金属存储平面、三层硅片堆叠，在 2.048 TB/s 峰值方案下重新扣除读出电路之后，毛密度约为 162.28 Mbit/mm²，距离三层所需的 164.77 Mbit/mm² 只差约 1.5%。

此时如果模型团队能将主干平均量化位数从 4.125 bit 降至约 4.06 bit，通过混合精度量化、共享参数或局部循环结构补偿精度，就有机会直接消除一层 ROM。

一次幅度不到 2% 的模型存储优化，可以让每颗芯片节约约 370 元，同时减少四颗 ROM Die 和四次层间 Bonding。

这才是我认为我们团队做 Hardware–Kernel–Model Architecture Co-design 最有商业价值的地方。模型研究的成果可以直接体现为芯片的制造成本、良率和功耗。

ROM_Tile_2TBs_14nm_28nm_CN.pdf
ROM_Tile_2TBs_14nm_28nm_CN.html

---

## Turn 55

### User *(Msg #110)*

为什么一定要限定ROM tile是80平方毫米？400平方毫米的计算底片，4颗ROM tile可以做到90-95平方毫米吧，这样14nm是不是可以只stack三层？按照持续2TB/s的带宽重新估算一下成本和功耗

### ChatGPT *(Msg #111)*

80 mm² 完全没有必要成为一个固定的设计约束。 我之前选用 80 mm²，主要是为了给 400 mm² 计算底片预留 20% 的表面空间，但没有具体论证这 20% 是否必要。现在应该把 ROM Tile 面积本身也纳入模型、芯片和封装的联合优化。

重新计算之后，我认为 90–95 mm² ROM Tile、四组独立堆叠、每组三层 ROM，是一个值得优先推进的架构。

尤其值得关注的是，即便中芯国际 14 nm 只能实现五个等效金属存储平面，通过适当优化 TSV 和局部读出电路，仍然有机会在 95 mm² 内实现三层方案。

本次所有功耗计算均以持续有效带宽 2 TB/s 为基准。

我更新了技术报告及交互式计算器，这次可以直接调整 ROM 面积、计算底片边缘留白、堆叠层数和金属存储平面数量。

ROM_Tile_90_95mm2_2TBs_CN.html
 — 包含可交互的封装布局图和成本计算器。
一、重新估算后的核心结果

| 技术指标 | 原方案 | 三层方案 A | 三层方案 B | 三层方案 C |
| --- | --- | --- | --- | --- |
| 计算底片工艺 | 14 nm | 14 nm | 14 nm | 14 nm |
| 计算底片面积 | 400 mm² | 400 mm² | 400 mm² | 400 mm² |
| ROM Tile 面积 | 80 mm² | 90 mm² | 95 mm² | 95 mm² |
| 等效金属存储平面 | 5 | 6 | 5，优化外围 | 6 |
| 每组 ROM 堆叠层数 | 4 | 3 | 3 | 3 |
| ROM Die 总数 | 16 | 12 | 12 | 12 |
| ROM 硅片总面积 | 1,280 mm² | 1,080 mm² | 1,140 mm² | 1,140 mm² |
| 整片毛密度 | 134.2 | 161.6 | 143.0 | 162.3 |
| 净密度，Mbit/mm² | 120.8 | 145.4 | 128.7 | 146.1 |
| 可用 ROM 容量 | 19.32 GB | 19.63 GB | 18.34 GB | 20.82 GB |
| 峰值带宽 | 3.072 TB/s | 3.096 TB/s | 3.096 TB/s | 3.096 TB/s |
| 有效带宽预算 | 2.150 TB/s | 2.167 TB/s | 2.167 TB/s | 2.167 TB/s |
| 持续 2 TB/s 时 ROM 功耗 | 7.12 W | 6.73 W | 6.78 W | 6.78 W |
| 封装芯片功耗 | 18.22 W | 17.83 W | 17.88 W | 17.88 W |
| 含 LPDDR 功耗 | 21.22 W | 20.83 W | 20.88 W | 20.88 W |
| 封装芯片制造成本 | ¥2,280 | ¥2,030 | ¥2,092 | ¥2,092 |
| 加上 8 GB LPDDR | ¥3,044 | ¥2,794 | ¥2,856 | ¥2,856 |
| 最终模组制造成本 | ¥3,915 | ¥3,662 | ¥3,725 | ¥3,725 |


这里采用相同的 ROM 晶圆价格和封装加工费，以便单独比较面积及堆叠层数的影响。六平面如果需要额外工艺费用，其成本会相应上升。

其中，90 mm²、六个等效存储平面、三层 ROM 是我现在最看好的组合。

它的可用容量超过原先四层方案，同时减少了 200 mm² 的 ROM 硅片消耗、四颗 ROM Die 和四次层间 Bonding。

二、400 mm² 底片上到底能够放下多大的 ROM Tile？

假设计算底片是一个 20 mm × 20 mm 的正方形。

四组 ROM Stack 按照 2 × 2 的方式排列，假设中间的两条横向及纵向拼缝均为 200 μm。

那么：

𝐴
t
i
l
e
,
m
a
x
=
(
20
−
𝐺
2
−
𝐸
)
2
A
tile,max
	​

=(
2
20−G
	​

−E)
2

其中：

𝐺
G 是相邻 ROM Tile 之间的间距。
𝐸
E 是最外侧 ROM Tile 与计算底片边缘之间的距离。

计算结果如下。


| 单颗 ROM 面积 | 单颗边长 | 四颗覆盖面积 | 底片覆盖率 | 底片四周每边留白 |
| --- | --- | --- | --- | --- |
| 80 mm² | 8.944 mm | 320 mm² | 80% | 956 μm |
| 85 mm² | 9.220 mm | 340 mm² | 85% | 680 μm |
| 90 mm² | 9.487 mm | 360 mm² | 90% | 413 μm |
| 92.16 mm² | 9.600 mm | 368.64 mm² | 92.16% | 300 μm |
| 94.09 mm² | 9.700 mm | 376.36 mm² | 94.09% | 200 μm |
| 95 mm² | 9.747 mm | 380 mm² | 95% | 153 μm |
| 97.25 mm² | 9.862 mm | 389 mm² | 97.25% | 38 μm |

90 mm² 在几何上非常合理

90 mm² 的方案仍然有超过 400 μm 的外围空间。

95 mm² 则要认真考虑封装厂的工艺约束，包括：

Die Edge Exclusion。
Seal Ring。
芯片切割误差。
Die-to-Wafer 贴装精度。
晶圆翘曲和热应力。
底片外围供电及封装引出方式。
多层堆叠的边缘可靠性。

我专门查了 Adeia 在 IMAPS 2023 上披露的 Hybrid Bonding 实验。他们使用 8 × 12 mm 的测试裸片，单层 D2W 在距离裸片边缘约 75 μm 处仍然展示了很高的电气良率，多层堆叠时边缘影响区域则扩大到约 200 μm。
imapsource.org

这里的裸片内部焊盘退让距离和底片外缘留白是两个不同的设计尺寸，需要分别处理。

因此，如果要给封装厂一个更加实际的初始规格，我会选择：


| 方案 | ROM Tile 尺寸 | 用途 |
| --- | --- | --- |
| 保守 | 9.5 × 9.5 mm | 90.25 mm² |
| 优先验证 | 9.7 × 9.7 mm | 94.09 mm² |
| 极限优化 | 约 9.75 × 9.75 mm | 约 95 mm² |


还有一个容易忽略的地方。上层 ROM 覆盖了底片 95% 的表面积，底片下面仍然可以布置计算晶体管、SRAM、NoC 等逻辑。需要为垂直互连、供电及布线保留资源，但没有必要将 ROM 覆盖区域整体视为计算逻辑禁布区。

三、95 mm² 能不能将 ROM 压缩到三层？

先不假设先进工艺一定能做到多少密度，直接反推三层架构需要达到的最低密度。

继续使用上一版的权重预算：

路由专家参数 32.2123B。
常用权重 2.3B。
每参数平均 4.125 bit。
总权重 17.795 GB。
额外预留 10% 空间用于冗余、纠错及修复。

三层、四组 ROM，总共 12 颗。

所需整片毛密度：

𝐷
min
⁡
=
17.7954
×
8000
12
×
𝐴
t
i
l
e
×
0.9
D
min
	​

=
12×A
tile
	​

×0.9
17.7954×8000
	​


| ROM Tile 面积 | 三层所需毛密度 | 三层所需净密度 |
| --- | --- | --- |
| 80 mm² | 164.77 Mbit/mm² | 148.29 Mbit/mm² |
| 85 mm² | 155.08 Mbit/mm² | 139.57 Mbit/mm² |
| 90 mm² | 146.46 Mbit/mm² | 131.82 Mbit/mm² |
| 92 mm² | 143.28 Mbit/mm² | 128.95 Mbit/mm² |
| 94.09 mm² | 140.10 Mbit/mm² | 126.09 Mbit/mm² |
| 95 mm² | 138.76 Mbit/mm² | 124.88 Mbit/mm² |
| 97.25 mm² | 135.55 Mbit/mm² | 122.00 Mbit/mm² |


这个变化很重要。

原先 80 mm² 三层方案要求整片毛密度达到 164.77 Mbit/mm²，接近清华论文公布的最高阵列密度。

扩展到 95 mm² 之后，只需要 138.76 Mbit/mm²。

芯片面积增加 18.75%，三层方案对 ROM 密度的要求降低了约 15.8%。

不过清华 3D-METRO 公开的 165.6 Mbit/mm² 是 28 nm、13 层金属的阵列仿真结果。中芯国际 14 nm 虽然支持最多 13 层金属，但能够实际利用多少层构造高密度差分电容 ROM，仍取决于具体 PDK。
aspdac.com
+1

四、按照持续 2 TB/s，重新计算三层 ROM 的读出设计

减少一层 ROM 会产生一个副作用。

原先由 16 颗 ROM Die 提供的带宽，现在需要由 12 颗提供。

每颗 ROM 的读取压力增加了 33.3%。

4.1 每层数据接口

为了持续获得 2 TB/s，按照 70% 有效利用率，峰值需要达到：

𝐵
𝑊
p
e
a
k
≥
2.857
 
𝑇
𝐵
/
𝑠
BW
peak
	​

≥2.857 TB/s

保留一定余量，设计约 3.1 TB/s。

采用 750 Mbit/s 的单线速率：


| 指标 | 四层 ROM | 三层 ROM |
| --- | --- | --- |
| ROM 总数 | 16 | 12 |
| 每颗持续读取带宽 | 125 GB/s | 166.67 GB/s |
| 每颗峰值读取带宽 | 192 GB/s | 258 GB/s |
| 每颗数据线 | 2,048 | 2,752 |
| 每组数据线 | 8,192 | 8,256 |
| 单线速率 | 750 Mbit/s | 750 Mbit/s |
| 读出周期 | 8 ns | 8 ns |
| 每个逻辑读口宽度 | 128 bit | 128 bit |
| 每颗并行读口数量 | 96 | 129 |
| 全芯片并行读口数量 | 1,536 | 1,548 |
| 合计峰值带宽 | 3.072 TB/s | 3.096 TB/s |


可以看到，整个系统的并行读口总量几乎没有增加。

三层方案只是将这些读口集中到了更少、更大的 ROM Die 上。

4.2 TSV 与 Bonding 面积

沿用前一版参数：

Hybrid Bonding Pitch 为 10 μm。
TSV 有效 Pitch 为 20 μm，包含禁布区。
额外预留 50% 的垂直通路用于供电、回流、控制和冗余。
每层拥有独立的垂直数据通路。

三层架构最底层 ROM 需要穿过上面两层的信号。

𝑁
T
S
V
=
2752
×
2
×
1.5
=
8256
N
TSV
	​

=2752×2×1.5=8256

相应的 TSV 面积：

𝐴
T
S
V
=
8256
×
20
2
/
10
6
=
3.3024
 
𝑚
𝑚
2
A
TSV
	​

=8256×20
2
/10
6
=3.3024 mm
2

本层独立 Bonding 面积：

𝐴
b
o
n
d
=
2752
×
1.5
×
10
2
/
10
6
=
0.4128
 
𝑚
𝑚
2
A
bond
	​

=2752×1.5×10
2
/10
6
=0.4128 mm
2

总计：

𝐴
v
e
r
t
i
c
a
l
=
3.7152
 
𝑚
𝑚
2
A
vertical
	​

=3.7152 mm
2
	​


这里又有一个有利于三层结构的结果。

虽然每层数据线增加了，但由于需要穿透的硅片数量减少，单颗 ROM 的垂直通路总面积反而从四层方案的 3.994 mm² 降至 3.715 mm²。

五、重新计算实际容量

根据上面的持续带宽方案，129 个并行逻辑读口，按照上一版每个高速输出读口 0.025 mm² 预算，总共需要：

129
×
0.025
=
3.225
 
𝑚
𝑚
2
129×0.025=3.225 mm
2

全局供电、测试、时钟和边缘面积继续按裸片的 8% 预留。这样处理比简单地把原来的 6.4 mm² 固定面积搬到大裸片上更加保守。

5.1 90 mm² 和 95 mm² 的面积分解

| 面积用途 | 90 mm² ROM | 95 mm² ROM |
| --- | --- | --- |
| 单颗总面积 | 90.00 mm² | 95.00 mm² |
| 全局供电、测试、时钟及边缘 | 7.20 mm² | 7.60 mm² |
| TSV 及禁布区 | 3.30 mm² | 3.30 mm² |
| 本层额外 Bonding | 0.41 mm² | 0.41 mm² |
| 高速读出和输出电路 | 3.23 mm² | 3.23 mm² |
| 无法隐藏的局部读出及布线 | 19.67 mm² | 20.86 mm² |
| 有效存储阵列等效面积 | 56.19 mm² | 59.60 mm² |


继续使用上一版的 Metal ROM 几何模型：

𝐷
a
r
r
a
y
=
27.6
×
𝑁
×
(
90
/
72
)
2
D
array
	​

=27.6×N×(90/72)
2

其中 
𝑁
N 为等效金属存储平面数量。这里需要区分单颗 ROM 内部的金属存储平面和通过 Bonding 堆叠的硅片层数。

5.2 全部采用三层硅片时的 ROM 容量

| 单颗 ROM 面积 | 五个等效金属平面 | 六个等效金属平面 |
| --- | --- | --- |
| 80 mm² | 14.37 GB | 17.25 GB |
| 82 mm² | 14.77 GB | 17.72 GB |
| 83 mm² | 14.97 GB | 17.96 GB |
| 85 mm² | 15.37 GB | 18.44 GB |
| 90 mm² | 16.36 GB | 19.63 GB |
| 92 mm² | 16.75 GB | 20.10 GB |
| 95 mm² | 17.35 GB | 20.82 GB |
| 97.25 mm² | 17.80 GB | 21.35 GB |


这张表实际上给出了两个关键的面积门槛。


| 工艺能力 | 三层架构所需的最小 ROM Tile 面积 |
| --- | --- |
| 五个等效金属存储平面 | 97.25 mm² |
| 六个等效金属存储平面 | 82.30 mm² |


因此，如果六个有效平面能够实现，甚至没有必要将面积扩展到 95 mm²。

85–90 mm² 已经足够。

六、五个金属存储平面，95 mm² 能不能想办法做到三层？

我认为这反而是最值得团队深入优化的地方。

五平面 95 mm² 的基准容量为 17.349 GB。

距离目标 17.795 GB 只差：

17.795
−
17.349
=
0.446
 
𝐺
𝐵
17.795−17.349=0.446 GB

相当于约 446 MB，每颗 ROM Die 平均只缺 37 MB。

换算为密度，实际上只需要提高：

17.795
17.349
−
1
=
2.57
%
17.349
17.795
	​

−1=2.57%

我们至少有以下四个优化方向。


| 优化方向 | 基准 | 三层可行的目标 |
| --- | --- | --- |
| 金属等效存储平面 | 5 | 5.129 |
| 等效金属节距 | 72 nm | ≤71.09 nm |
| 局部外围面积倍数 | 1.35 | ≤1.316 |
| 模型平均权重位数 | 4.125 bit | ≤4.022 bit |


每行均单独改变一个变量，其余保持不变。等效平面数量可以是小数，代表不同金属层实际提供的容量之和。

我更倾向于联合优化 TSV 和外围电路

| 参数 | 基准方案 | 优化方案 |
| --- | --- | --- |
| ROM Tile 面积 | 95 mm² | 95 mm² |
| 等效存储平面 | 5 | 5 |
| TSV 有效 Pitch | 20 μm | 15 μm |
| 局部电路面积倍数 | 1.35 | 1.30 |
| 垂直互连面积 | 3.715 mm² | 2.270 mm² |
| 存储阵列等效面积 | 59.60 mm² | 63.00 mm² |
| 整片毛密度 | 135.28 | 143.00 |
| 整片有效净密度 | 121.75 | 128.70 |
| 三层总容量 | 17.35 GB | 18.34 GB |


而即使考虑 200 μm 的外围留白，将 ROM Tile 缩到 94.09 mm²，优化后的容量仍然可以达到约 18.15 GB。

按完整的 35B 参数、每参数 4.125 bit 计算，需要 18.047 GB，也能够放下，只是余量已经很小。

这里还有一个具有实际意义的模型协同设计方向。如果无法进一步压缩 ROM 电路面积，可以通过量化分组、共享 Scale、混合精度或权重共享来压缩这 446 MB。模型团队只要解决约 2.5% 的存储缺口，就有机会消除一整层硅片。

七、重新估算三层方案的制造成本

这次必须考虑大面积 ROM Die 带来的两个成本变化。

单片晶圆能够切出的 Die 数量变少。
单颗裸片面积增加，预计裸片良率下降。

继续采用上一版 14 nm 每片 5,000 美元的晶圆预算，300 mm 晶圆按 294 mm 有效直径估算可切割数量。

裸片良率采用恒定有效缺陷密度下的泊松模型，从上一版 80 mm²、85% 良率外推。晶圆可切数和良率均采用常用的工程近似方法。
mis.alagappauniversity.ac.in
+1

𝑌
(
𝐴
)
=
0.85
𝐴
/
80
Y(A)=0.85
A/80
7.1 单颗 ROM 裸片成本

| 参数 | 80 mm² | 85 mm² | 90 mm² | 95 mm² |
| --- | --- | --- | --- | --- |
| 每片晶圆可切 Die 数 | 775 | 727 | 685 | 647 |
| 预计裸片良率 | 85.00% | 84.14% | 83.29% | 82.45% |
| 每片晶圆合格 Die 数约 | 659 | 612 | 571 | 533 |
| 无穿透 TSV 裸片成本 | $8.09 | $8.67 | $9.26 | $9.87 |
| 带 TSV 裸片成本 | $9.64 | $10.34 | $11.05 | $11.79 |


维持此前的以下成本预算：

TSV、减薄及背面工艺增量 $900/晶圆。
TSV 加工通过率 98%。
单颗裸片测试 $0.50。
层间 Bonding 每次 $2。
单次 Bonding 良率 98.5%。
独立 ROM Stack 测试 $3/组。
7.2 整颗封装芯片成本

| 成本项目 | 80 mm² 四层 | 90 mm² 三层 | 95 mm² 三层 |
| --- | --- | --- | --- |
| 400 mm² 计算底片 | $55.14 | $55.14 | $55.14 |
| ROM 裸片及测试 | $129.44 | $111.16 | $118.48 |
| TSV 加工及额外损失 | $18.59 | $14.31 | $15.30 |
| ROM 层间 Bonding 及组测 | $36.00 | $28.00 | $28.00 |
| ROM 堆栈报废损失 | $8.54 | $4.71 | $4.96 |
| 四组堆栈接到底片 | $32.00 | $32.00 | $32.00 |
| 最终封装及测试 | $36.00 | $36.00 | $36.00 |
| 底片贴装及封测良率损失 | $24.23 | $21.34 | $22.06 |
| 整颗芯片美元成本 | $339.93 | $302.66 | $311.94 |
| 整颗芯片人民币成本 | ¥2,280 | ¥2,030 | ¥2,092 |
| 相对原方案节省 | — | ¥250 | ¥188 |

7.3 整个计算模组成本

| 成本项目 | 80 mm² 四层 | 90 mm² 三层 | 95 mm² 三层 |
| --- | --- | --- | --- |
| LPU 封装芯片 | ¥2,280 | ¥2,030 | ¥2,092 |
| 8 GB LPDDR | ¥764 | ¥764 | ¥764 |
| PCB、Flash、PMIC 等 | ¥832 | ¥832 | ¥832 |
| 模组组装良率损失 | ¥39 | ¥37 | ¥37 |
| 模组最终成本 | ¥3,915 | ¥3,662 | ¥3,725 |


人民币继续采用 6.706 的汇率，LPDDR 沿用此前 $114 的采购预算，板级物料沿用 $124。成本未计研发、Mask、IP 授权、税费及利润。

如果年出货 10 万套，90 mm² 三层方案相对原始方案，对应的年度模组制造成本节省约为 2,525 万元人民币。

需要特别考虑六平面工艺加价

90 mm² 六平面方案的晶圆价格即使从 $5,000 增加到 $6,000，封装芯片成本也只会上升到约 ¥2,189。

我计算出的成本持平点是：

$
6
,
565
/
w
a
f
e
r
$6,565/wafer
	​


即在其他条件不变的情况下，只要实现六个有效平面的 14 nm ROM Wafer 报价低于约 $6,565，90 mm² 三层方案就仍然比 $5,000 晶圆的原四层方案便宜。

八、持续 2 TB/s 的真实功耗预算

减少一层 ROM 能降低 TSV 传输距离和常开功耗，但我们仍然需要每秒读取相同数量的权重。

因此，这次计算得到的功耗优势没有成本优势那么大。

8.1 权重读取能耗

| 每 bit 能耗 | 四层 ROM | 三层 ROM |
| --- | --- | --- |
| 局部 ROM 感测及汇聚 | 0.290 pJ | 0.290 pJ |
| 底部 Bonding 及接收 | 0.050 pJ | 0.050 pJ |
| 平均额外穿透层数 | 1.5 | 1.0 |
| 额外 TSV 传输能耗 | 0.045 pJ | 0.030 pJ |
| 完整动态读取能耗 | 0.385 pJ/bit | 0.370 pJ/bit |


作为参考，UCIe-3D 给出的 9 μm 间距短距互连目标约为 0.05 pJ/bit。ROM 阵列自身的读取、恢复及汇聚能耗仍需单独验证。
Synopsys

8.2 整机功耗分解

按持续有效读取 2 TB/s 计算：

𝑃
d
y
n
a
m
i
c
=
2
×
8
×
0.37
=
5.92
 
𝑊
P
dynamic
	​

=2×8×0.37=5.92 W

| 功耗组成 | 80 mm² 四层 | 90 mm² 三层 | 95 mm² 三层 |
| --- | --- | --- | --- |
| ROM 动态读出 | 6.16 W | 5.92 W | 5.92 W |
| ROM 常开及静态功耗 | 0.96 W | 0.81 W | 0.855 W |
| ROM 合计 | 7.12 W | 6.73 W | 6.78 W |
| 权重矩阵乘加 | 3.10 W | 3.10 W | 3.10 W |
| SRAM、NoC、控制和其他计算逻辑 | 8.00 W | 8.00 W | 8.00 W |
| 整颗封装芯片 | 18.22 W | 17.83 W | 17.88 W |
| 外部 LPDDR | 3.00 W | 3.00 W | 3.00 W |
| 芯片加内存 | 21.22 W | 20.83 W | 20.88 W |


这次将常开功耗按 ROM 总硅片面积缩放。计算底片仍采用上一版的 0.8 pJ/MAC 及其他逻辑 8 W 的工程预算。

有一个功耗风险需要考虑

ROM Tile 从 80 mm² 增大到 90–95 mm² 后，横向数据汇聚线路可能变长，局部电容及驱动负载也会增加。

在持续 2 TB/s 的情况下，每 bit 增加 0.025 pJ，动态功耗就会增加：

2
×
8
×
0.025
=
0.4
 
𝑊
2×8×0.025=0.4 W

这足以抵消三层结构节省的全部功耗。

因此，我会将 21–25 W 作为第一代产品的芯片及外部内存设计目标，并要求 ROM 和计算阵列之间尽量形成局部垂直数据通路。主板、供电转换损失及散热风扇需要另外计入整机功耗。

九、还有一个值得进一步优化的方向，为什么四层时一定要用 80 mm²？

既然我们已经把 ROM 面积当成可优化变量，就应该对三层和四层采用相同的优化标准。

重新计算后发现，如果维持五个有效存储平面和四层 ROM，满足 17.795 GB 权重容量的最小裸片面积其实只有 74.23 mm²。

因此，真正需要比较的产品方案如下。


| ROM 方案 | 层数 | 可用容量 | 封装芯片成本 | 最终模组成本 |
| --- | --- | --- | --- | --- |
| 76 mm²，五平面 | 4 | 18.26 GB | ¥2,215 | ¥3,850 |
| 80 mm²，五平面 | 4 | 19.32 GB | ¥2,280 | ¥3,915 |
| 85 mm²，六平面 | 3 | 18.44 GB | ¥1,969 | ¥3,601 |
| 90 mm²，六平面 | 3 | 19.63 GB | ¥2,030 | ¥3,662 |
| 94.09 mm²，五平面优化 | 3 | 18.15 GB | ¥2,080 | ¥3,713 |
| 95 mm²，五平面优化 | 3 | 18.34 GB | ¥2,092 | ¥3,725 |
| 95 mm²，六平面 | 3 | 20.82 GB | ¥2,092 | ¥3,725 |


单纯追求最低制造成本，85 mm² 六平面三层方案最有吸引力。

但从创业公司的产品生命周期来看，我更倾向于 90 mm²，甚至 95 mm² 的六平面版本。

原因在于，我们计划保持计算底片的长期复用，通过每年更换 ROM Mask，部署持续蒸馏和迭代的新模型。一定的容量余量可以给未来模型的结构变化、量化精度、专家数量和共享参数留下空间。

从 90 mm² 增大到 95 mm²，每颗芯片只增加约 62 元，却多获得约 1.19 GB 的可用 ROM 容量，相当于增加约 23 亿个 4.125 bit 参数的存储空间。

这笔交易对于一个计划持续迭代多代模型的芯片平台是值得考虑的。

十、最终建议的第一代产品规格

| 项目 | 建议立项规格 |
| --- | --- |
| 目标市场 | 具身智能、机器人、物理 AI |
| 计算底片 | 14 nm FinFET，400 mm² |
| 计算底片尺寸 | 20 × 20 mm |
| ROM 工艺 | 14 nm 定制 Metal ROM |
| ROM 内部存储结构 | 争取六个等效金属存储平面 |
| 单颗 ROM Tile 面积 | 90–95 mm² |
| ROM Stack 数量 | 4 组，独立测试、独立键合 |
| 每组 ROM 堆叠层数 | 3 层 |
| ROM Die 总数 | 12 颗 |
| ROM 净容量目标 | 19.5–20.8 GB |
| 单颗 ROM 数据接口 | 2,752 bit |
| 单线速率 | 750 Mbit/s |
| 峰值 ROM 带宽 | 3.096 TB/s |
| 持续有效 ROM 带宽 | ≥2 TB/s |
| ROM 完整读取能耗目标 | ≤0.5 pJ/bit |
| LPDDR | 8 GB 基础配置，16 GB 扩展配置 |
| 芯片加外部内存功耗 | 21–25 W |
| 封装芯片目标制造成本 | ¥2,000–2,200 |
| 8 GB 模组目标制造成本 | ¥3,600–3,900 |


上述容量对应此前定义的 Qwen4-35B 主干权重范围。官方模型另外包含 20B N-gram Embedding、2B MTP 等部分，这些附加模块及完整视觉编码器的存储和计算需求仍需单独规划。
Hugging Face

我的最终判断

这次重新计算进一步说明，我们应该把整个芯片的设计目标从单纯追求 ROM 的最高密度，转向在给定计算底片面积、持续带宽和模型能力的情况下，寻找整个系统的最低成本点。

对于当前这一代 35B 级模型，我认为最重要的三个设计目标是：

90 mm² ROM Tile 实现至少 150 Mbit/mm² 的整片毛密度。
每颗 ROM 在三层结构下持续提供约 167 GB/s 的权重数据。
12 颗 ROM 加一颗计算底片，将封装制造成本控制在约 2,000 元。

而且六个完整的金属存储平面并非唯一实现途径。95 mm² 时，模型压缩约 2.5%、局部读出电路优化、更多金属层利用或 TSV 面积缩减，都有机会让五平面方案跨过三层堆叠的容量门槛。

这正是模型与硬件协同设计团队相对于传统芯片设计公司的优势。我们可以同时调整模型的参数组织方式、量化格式、ROM 物理结构、Tile 面积和封装层数，让模型研究直接产生可量化的制造成本收益。

ROM_Tile_90_95mm2_2TBs_CN.pdf
ROM_Tile_90_95mm2_2TBs_CN.html

---

## Turn 56

### User *(Msg #112)*

能否支持全精度推理，500-1000 token/s

### ChatGPT *(Msg #113)*

如果要求 Qwen4-35B-A3B 原始 BF16 权重、单用户 500–1,000 tokens/s，目前设计的三层 ROM、持续 2 TB/s 带宽还不够。但如果采用 4 bit 权重存储、BF16 激活和 FP32 累加，500 tokens/s 是值得立项的目标，1,000 tokens/s 也存在实现路径。

更重要的是，如果我们允许重新设计模型架构，那么还有另外一个选择，在相同的芯片面积和功耗预算下，实现一个原生 BF16、8–9B 总参数、约 1.5B 激活参数的 MoE 模型，并通过蒸馏和循环推理提高能力。

我重新核对了 Qwen4 官方配置和最新的 vLLM 推理数据，发现除了 ROM 容量和带宽，还有一个我们此前低估的问题，就是 Gated DeltaNet 的动态状态存储。

一、首先明确，什么是全精度推理？

Qwen4-35B-A3B 官方配置使用 bfloat16 作为语言模型的默认数据类型，部分递归状态使用 FP32。因此这里将原生 BF16 权重推理作为主要的全精度目标，同时列出严格 FP32 的情况。
Qwen/Qwen4-35B-A3B at main
+1


| 推理方式 | ROM 权重 | 激活值 | 累加精度 | 是否保留原始 BF16 权重 |
| --- | --- | --- | --- | --- |
| FP32 | FP32 | FP32 | FP32 | 是，转换后 |
| BF16 原生推理 | BF16 | BF16 | FP32 | 是 |
| FP8 混合精度 | FP8 | BF16/FP8 | FP32 | 否 |
| W8A16 | INT8 | BF16 | FP32 | 否 |
| W4A16 | INT4/FP4 | BF16 | FP32 | 否 |
| W4A8 | INT4 | INT8/FP8 | INT32/FP32 | 否 |


我们完全可以在计算底片上设计支持 BF16 和 FP32 的运算单元，同时以 4 bit 的格式存储大部分权重。

但是需要注意，4 bit 权重读取后即使恢复为 BF16 进行计算，也无法恢复量化时丢失的信息。

二、持续 2 TB/s 能够支持多快的推理？

Qwen4-35B-A3B 的官方架构包括：

35B 主模型参数。
约 3B 每 token 激活参数。
40 层 Transformer。
256 个路由专家，每次选择 8 个。
1 个共享专家。
30 层 Gated DeltaNet。
10 层 Qwen Sparse Attention。
额外 20B N-gram Embedding 和 2B MTP 参数。
Hugging Face

先按官方约 3B 激活参数计算。

对于 Batch Size = 1 的普通自回归 Decode，假设每个激活权重每步从 ROM 读取一次：

𝐵
𝑊
r
e
q
u
i
r
e
d
=
𝑁
a
c
t
i
v
e
×
𝐵
𝑖
𝑡
𝑠
8
×
𝑇
𝑃
𝑆
BW
required
	​

=N
active
	​

×
8
Bits
	​

×TPS
不同精度的带宽需求

| 权重精度 | 每 token 权重读取量 | 500 tokens/s | 1,000 tokens/s | 2 TB/s 理论上限 |
| --- | --- | --- | --- | --- |
| FP32 | 12 GB | 6 TB/s | 12 TB/s | 167 tok/s |
| BF16 / FP16 | 6 GB | 3 TB/s | 6 TB/s | 333 tok/s |
| FP8 / INT8 | 3 GB | 1.5 TB/s | 3 TB/s | 667 tok/s |
| INT6 | 2.25 GB | 1.125 TB/s | 2.25 TB/s | 889 tok/s |
| INT4，含简化元数据 | 1.547 GB | 0.773 TB/s | 1.547 TB/s | 1,293 tok/s |


以上只计算主干权重读取，不包括动态状态、激活、采样、专家调度和其他执行时间。

如果继续使用我们此前更保守的 3.307B 每步权重读取预算，结果会变成：


| 权重精度 | 500 tokens/s 所需带宽 | 1,000 tokens/s 所需带宽 | 2 TB/s 权重带宽上限 |
| --- | --- | --- | --- |
| BF16 | 3.307 TB/s | 6.613 TB/s | 302 tok/s |
| FP8 | 1.653 TB/s | 3.307 TB/s | 605 tok/s |
| 4.125 bit | 0.852 TB/s | 1.705 TB/s | 1,173 tok/s |


所以，单从带宽判断：

BF16 原生 500 tokens/s，需要至少约 3–3.3 TB/s。
BF16 原生 1,000 tokens/s，需要至少约 6–6.6 TB/s。
4 bit 权重的 500 tokens/s，目前的 ROM 带宽余量较大。
4 bit 权重的 1,000 tokens/s，目前的带宽已经比较紧张。
三、更大的问题是 BF16 权重放不下

我们上一轮设计的 90–95 mm² 三层 ROM 架构，可用容量约为 19.63–20.82 GB。

不同权重精度对应的主模型存储需求如下。


| 权重精度 | 35B 主模型容量 | 90 mm² 三层 ROM 能否容纳 |
| --- | --- | --- |
| FP32 | 140 GB | ❌ |
| BF16 | 70 GB | ❌ |
| FP8 | 35 GB | ❌ |
| INT6 | 26.25 GB | ❌ |
| INT5 | 21.88 GB | ❌ |
| 4.125 bit | 18.05 GB | 可以 |
| INT4 | 17.50 GB | 可以 |


官方 Hugging Face 原始模型仓库的文件规模约为 114 GB，与额外 N-gram Embedding、MTP 等组成部分有关。70 GB 仅计算 35B 主模型。
huggingface.co

这意味着如果坚持将主模型的原始 BF16 权重全部放入 ROM，存储系统容量需要扩大约 3.4–3.6 倍。

如果继续增加 Stacking 层数呢？

我用上一版面积模型重新计算，维持以下条件：

14 nm ROM。
六个等效金属存储平面。
四组独立 Stack。
每颗 90–95 mm²。
每线 750 Mbit/s。
8 ns ROM 读出周期。
10% 冗余容量。
同时增加 ROM 输出接口，满足更高带宽。

| 目标 | ROM Tile | 每组预计层数 | ROM Die 总数 | 主模型可用容量估算 |
| --- | --- | --- | --- | --- |
| BF16，约 2 TB/s 有效带宽 | 90 mm² | 11 | 44 | 73.2 GB |
| BF16，约 2 TB/s 有效带宽 | 95 mm² | 10 | 40 | 70.6 GB |
| BF16，约 3 TB/s 有效带宽 | 90 mm² | 11 | 44 | 71.2 GB |
| BF16，约 3 TB/s 有效带宽 | 95 mm² | 11 | 44 | 75.6 GB |
| BF16，约 6 TB/s 有效带宽 | 90 mm² | 13 | 52 | 75.7 GB |
| BF16，约 6 TB/s 有效带宽 | 95 mm² | 12 | 48 | 74.7 GB |


这是容量和接口面积的数学外推。10–13 层的 TSV、供电、散热、超薄裸片搬运、堆栈测试和可靠性均超出了我们当前三层方案的验证范围。而且表中的 3 TB/s 和 6 TB/s 仍然只是接近权重读取下限。

我不会将这种配置作为第一代具身智能产品的主力设计。

四、500–1,000 tokens/s 到底需要多少计算能力？

这里有一个对我们有利的发现。

Qwen4-35B-A3B 在单用户 Decode 下，激活参数只有约 3B。每个权重对应一次乘法和一次加法，粗略计算：

𝐹
𝐿
𝑂
𝑃
𝑠
t
o
k
e
n
≈
2
×
3
𝐵
=
6
 
𝐺
𝐹
𝐿
𝑂
𝑃
𝑠
FLOPs
token
	​

≈2×3B=6 GFLOPs

| 单用户生成速度 | 主干矩阵有效算力需求 | 按 50% 算力利用率反推 | 按 30% 算力利用率反推 |
| --- | --- | --- | --- |
| 250 tok/s | 1.5 TFLOPS | 3 TFLOPS | 5 TFLOPS |
| 500 tok/s | 3 TFLOPS | 6 TFLOPS | 10 TFLOPS |
| 750 tok/s | 4.5 TFLOPS | 9 TFLOPS | 15 TFLOPS |
| 1,000 tok/s | 6 TFLOPS | 12 TFLOPS | 20 TFLOPS |


这个估算还需要增加 Attention、递归状态更新、归一化、激活函数等额外计算。

因此，如果计算底片能够提供：

16–32 TFLOPS 的 BF16 峰值矩阵算力。
高效的 INT4 × BF16 混合精度数据路径。
专用的 Gated DeltaNet State Update 单元。
专用的 Sparse Attention 和 Indexer 单元。
高效的分布式 SRAM。
硬件化 MoE 路由及采样。

从算术吞吐量看，500–1,000 tokens/s 是有探索价值的。

例如在 1 GHz 时钟频率下：


| BF16 MAC 数量 | 理论峰值 |
| --- | --- |
| 4,096 | 8.19 TFLOPS |
| 8,192 | 16.38 TFLOPS |
| 12,288 | 24.58 TFLOPS |
| 16,384 | 32.77 TFLOPS |


但这些算力能否和足够的 SRAM、NoC、控制逻辑一同放进 400 mm² 的 14 nm 计算底片，且满足 20–30 W 的功耗要求，需要进一步做 RTL 综合及物理设计。

在这个模型规模下，权重带宽、动态状态访问和串行执行延迟，很可能比峰值矩阵算力更早成为限制。

五、我们之前低估了一个问题，Gated DeltaNet 的状态存储

这是我重新检查 Qwen4 官方 config.json 后认为必须加入芯片设计的内容。

Qwen4-35B-A3B 有 30 层 Gated DeltaNet，官方配置中：


| 参数 | 数值 |
| --- | --- |
| Linear Attention 层数 | 30 |
| Value Heads | 32 |
| Key Head Dimension | 128 |
| Value Head Dimension | 128 |
| Mamba SSM State 精度 | FP32 |


vLLM 的实现也明确给出了这种递归状态张量的维度。
Qwen/Qwen4-35B-A3B at main
+1

因此，单个用户的递归矩阵状态大约需要：

30
×
32
×
128
×
128
×
4
30×32×128×128×4
=
60
 
𝑀
𝑖
𝐵
=
60 MiB
	​


这个状态每步都要读取和更新。

如果全部放在 LPDDR 中：


| 推理速度 | 每秒递归状态读写量 |
| --- | --- |
| 250 tok/s | 31.46 GB/s |
| 500 tok/s | 62.91 GB/s |
| 750 tok/s | 94.37 GB/s |
| 1,000 tok/s | 125.83 GB/s |


这还没有计算另外十层 Sparse Attention 使用的 KV Cache。

Sparse Attention 的 KV Cache 带宽

Qwen4 每层 QSA 使用 2 个 KV Head，每个 Head 维度为 256，每次最多选择约 2,048 个历史 token。模型原生针对 NVFP4 KV Cache 训练。
vLLM Blog

假设每个 token 读取被选中的全部 KV，暂时不计 Scale、Indexer 和当前未完整块：


| KV 精度 | 每 token 读取量 | 500 tok/s | 1,000 tok/s |
| --- | --- | --- | --- |
| BF16 | 41.94 MB | 20.97 GB/s | 41.94 GB/s |
| FP8 | 20.97 MB | 10.49 GB/s | 20.97 GB/s |
| FP4 | 10.49 MB | 5.24 GB/s | 10.49 GB/s |


如果 Gated DeltaNet 状态也放在 LPDDR：


| 状态存储方式 | 500 tok/s 动态带宽 | 1,000 tok/s 动态带宽 |
| --- | --- | --- |
| FP32 GDN + BF16 KV | 83.89 GB/s | 167.77 GB/s |
| FP32 GDN + FP4 KV | 68.16 GB/s | 136.32 GB/s |
| GDN 驻留 SRAM + FP4 KV | 约 5.24 GB/s | 约 10.49 GB/s |


最后一行是这两项中仍需由外部内存承担的主要读取量，不含其他动态访问。

这对我们的计算底片定义有非常大的影响。

我现在会将至少 64 MiB 的片上 SRAM 作为单用户 Gated DeltaNet 状态的专用预算，并进一步评估 96–128 MiB 的整体 SRAM 配置。

如果 14 nm 底片面积不足，就应该重新考虑之前讨论过的 SRAM Stacking，或者进一步研究针对递归状态的混合精度量化。

六、为什么 1,000 tokens/s 比 500 tokens/s 难得多？

对于具身智能，单用户推理最重要的指标之一是每个 token 的生成延迟。


| 指标 | 500 tok/s | 1,000 tok/s |
| --- | --- | --- |
| 每 token 总时间 | 2 ms | 1 ms |
| Transformer 层数 | 40 | 40 |
| 平均每层时间预算 | 50 μs | 25 μs |
| 1 GHz 下每层时钟预算 | 50,000 cycles | 25,000 cycles |


使用之前的 4.125 bit 权重方案，每 token 读取 1.705 GB：

𝑇
w
e
i
g
h
t
=
1.705
2000
=
0.8525
 
𝑚
𝑠
T
weight
	​

=
2000
1.705
	​

=0.8525 ms

于是：


| 时间预算 | 500 tok/s | 1,000 tok/s |
| --- | --- | --- |
| 总时间 | 2.000 ms | 1.000 ms |
| 权重读取时间 | 0.853 ms | 0.853 ms |
| 可容纳的未重叠额外时间 | 1.147 ms | 0.147 ms |
| 平均每层未重叠额外时间 | 28.7 μs | 3.7 μs |


1,000 tokens/s 要求绝大部分计算与数据读取充分重叠。

这意味着硬件和 Kernel 必须联合解决：

MoE 路由完成后的专家读取启动延迟。
各 ROM Stack 的负载均衡。
Gated DeltaNet 状态的本地更新。
Attention 与 KV Cache 预取。
层间激活和部分和归约。
RMSNorm、SiLU、Softmax 等非矩阵运算。
最终 LM Head 和采样。

这也是为什么我认为，如果第一代产品要稳定达到 1,000 tokens/s，应该考虑将 ROM 的持续有效带宽目标进一步提高至 2.5–3 TB/s，或者通过投机解码和模型结构优化降低每个输出 token 的平均权重读取量。

七、Qwen4 自带的 MTP 为我们提供了另一条路线

Qwen4 本身具备 Multi-Token Prediction 能力，这对于 ROM LPU 特别有价值。

我查到 vLLM 团队在 2026 年 12 月 4 日公布的 Qwen4-35B-A3B 推理结果：


| 测试条件 | 公开测得性能 |
| --- | --- |
| 单颗 NVIDIA B300，FP8，单请求，SPEED-Bench | 514 tokens/s |
| 单颗 B300，4 个并发请求 | 每请求 336 tokens/s |
| 单颗 GB200，BF16 权重，8K 输入、1K 输出、单请求，特定优化配置 | 701 tokens/s |


这些测试采用了不同输入条件，并启用了低精度 KV Cache、MTP 等推理优化，不能直接当成纯 BF16 普通解码的横向比较。B300 的单请求测试中，MTP 每轮提出三个候选 token，平均每步接受 2.25 个 token。
vLLM Blog

这个结果给我们的启发是，一次主干权重读取可以服务多个候选位置的计算。

对于 Dense 或共享权重部分，可以让多个 token 的激活同时消费同一批 ROM 权重。

但 MoE 有一个额外的问题，不同候选位置可能激活不同专家，因此不能简单地将 2.25 个接受 token 等同于 2.25 倍的加速。

这恰好给模型与硬件协同设计提供了一个新的研究方向：

在训练阶段引入相邻 token 的专家局部性。
让 MTP Draft 优先复用已经读取的专家或共享权重。
针对多位置验证设计 ROM Broadcast 数据路径。
在底片上保留热点专家的局部缓存。
将 MTP 的计算和主模型下一轮读取进行流水化。

如果能够把每个最终输出 token 的平均 ROM 读取量从 1.705 GB 降到 1.2 GB，即使维持 2 TB/s 带宽，1,000 tokens/s 也能获得更充足的时间余量。

这里的 1.2 GB 是优化目标，必须用真实路由轨迹和接受率验证。

八、如果坚持 BF16 全精度，我认为更合理的是重新设计模型

这就回到了我们最初提出的创业技术路线，Hardware–Kernel–Model Architecture Co-design。

既然模型可以通过持续蒸馏进行迭代，我们完全可以围绕约 20 GB ROM 和 2 TB/s 持续带宽反推一个原生 BF16 骨干。

8.1 从容量反推模型规模

以 90 mm² 三层 ROM 为例：

19.63
 
𝐺
𝐵
÷
2
=
9.815
𝐵
19.63 GB÷2=9.815B

理论上可以存放约 9.8B 个 BF16 参数。

8.2 从带宽反推激活参数规模

假设只使用 75% 的持续 ROM 带宽来读取主干权重，给其他调度与执行开销保留余量。

𝐵
𝑊
w
e
i
g
h
t
=
1.5
 
𝑇
𝐵
/
𝑠
BW
weight
	​

=1.5 TB/s

| 目标速度 | BF16 每 token 可激活参数预算 |
| --- | --- |
| 250 tok/s | 3.0B |
| 500 tok/s | 1.5B |
| 750 tok/s | 1.0B |
| 1,000 tok/s | 0.75B |


因此，可以定义以下三个模型方向。


| 模型方案 | 总参数 | 激活参数 | 权重精度 | 单用户研发目标 |
| --- | --- | --- | --- | --- |
| 现有 Qwen4-35B 适配 | 35B | 约 3B | W4A16 | 500–1,000 tok/s |
| 自研 BF16 MoE 骨干 | 8–9B | 1.3–1.5B | BF16 | 500 tok/s |
| 高速 BF16 MoE 骨干 | 8–9B | 0.7–0.8B | BF16 | 1,000 tok/s |


后两个方案需要重新设计 Attention、专家规模、词表输出层以及共享参数占比。能否通过蒸馏达到目标模型的任务质量，是独立于带宽的模型研究问题。

另外，Looped Transformer 可以降低独立参数的存储需求，但如果循环时每次都从 ROM 重新读取权重，就会消耗更多带宽。高频循环部分应该优先研究局部权重驻留和循环执行顺序优化。

九、有没有可能用四颗芯片实现 BF16 的 1,000 tokens/s？

还有一种适合高端机器人、边缘工作站的产品路线，可以保留相同的计算底片架构，制造多芯片版本。

假设采用四颗 90 mm² 三层 ROM LPU，针对 BF16 权重重新制作 ROM Mask，并采用 Tensor Parallel 分片。


| 指标 | 单颗 LPU | 四颗 LPU |
| --- | --- | --- |
| 可用 ROM 容量 | 19.63 GB | 78.52 GB |
| 持续 ROM 总带宽 | 2 TB/s | 8 TB/s |
| BF16 主干容量需求 | 70 GB | 70 GB |
| 1,000 tok/s 权重带宽需求 | 6–6.6 TB/s | 6–6.6 TB/s |
| 主干容量 | 不足 | 满足 |
| 权重带宽 | 不足 | 满足 |
| 封装芯片合计制造成本 | ¥2,030 | 约 ¥8,120 |


四颗芯片从静态容量和带宽加总来看能够满足要求。

但必须采用真正的算子级并行，每层尽可能同步读取四颗芯片的权重。还需要专门设计低延迟片间互连、激活广播和归约，简单串联四颗芯片无法获得四倍单用户生成速度。

因此，这是一条可以研究的高端产品路线，尚不能据此承诺 1,000 tokens/s 的端到端性能。

十、我对第一代芯片的最终建议

我会将计算精度和权重存储精度解耦，给第一代产品定义以下规格。


| 指标 | 建议研发目标 |
| --- | --- |
| 计算底片 | 14 nm，400 mm² |
| ROM | 14 nm，90–95 mm² × 4 组 × 3 层 |
| ROM 可用容量 | 19.5–20.8 GB |
| 持续 ROM 带宽 | 2 TB/s，探索 3 TB/s |
| 权重格式 | INT4、FP4、INT8、FP8、BF16 混合 |
| 激活格式 | BF16、FP16 |
| 累加精度 | FP32 |
| BF16 峰值算力探索目标 | 16–32 TFLOPS |
| SRAM | 96–128 MiB，需验证面积 |
| LPDDR | 8–16 GB |
| 原生 Qwen4-35B 主干 | W4A16 |
| 自研 BF16 模型 | 8–9B MoE，约 1.5B 激活 |
| 单用户基础性能目标 | 500 tokens/s |
| 高性能探索目标 | 1,000 tokens/s |
| 芯片与内存功耗目标 | 25–30 W，需要重新验证 BF16 单元及 SRAM 预算 |


需要特别说明，上一轮约 20.8 W 的估算使用了简化的乘加能耗和动态逻辑预算。加入大容量 SRAM、完整 BF16 数据路径、FP32 累加和 MTP 后，不能直接沿用这一功耗结果。

我的核心判断

对于我们的创业项目，我不会把所有 35B 参数必须采用 BF16 作为第一代产品的硬性约束。

我更希望将目标定义为三个可以独立验收的指标：

推理质量达到原始 BF16 教师模型在具身智能核心任务上的水平，包括机器人操作、空间理解、长时序规划和异常恢复。
单用户推理速度达到 500 tokens/s，并通过 MTP、专家局部性和模型结构联合优化冲击 1,000 tokens/s。
计算精度支持原生 BF16 和 FP32 累加，允许不同权重、不同层、不同专家按实际精度敏感性分配 ROM bit 数。

对于机器人而言，500–1,000 tokens/s 的意义在于，可以在 100 ms 的高层决策周期中获得约 50–100 个生成 token 的理论预算，或将这部分计算能力用于隐空间推理和多候选动作评估。

如果团队能够在约 20 GB ROM、2–3 TB/s 带宽、25–30 W 功耗的约束下，通过模型、Kernel 与硬件的联合优化，实现接近原始 BF16 模型的任务质量和 500–1,000 tokens/s 的单用户速度，这将是一个比单纯支持 BF16 数据格式更有竞争力的技术成果。

---

## Turn 57

### User *(Msg #114)*

精度丧失最小的量化方案是哪个

### ChatGPT *(Msg #115)*

针对我们正在设计的 14 nm、三层 ROM、约 20 GB 权重容量、持续 2 TB/s 带宽的 Qwen4-35B-A3B 推理芯片，我会选择：

以 W4A16 为基础的非均匀混合精度量化，结合逐层敏感度分析、Hessian 感知量化、量化感知训练（QAT）和教师模型蒸馏。

具体来说，大部分 MoE 专家使用 4 bit，敏感专家和部分 Attention 使用 6–8 bit，少量关键参数保留 BF16，激活采用 BF16，累加及递归状态采用 FP32。

我查到了几组直接针对 Qwen4-35B-A3B 的最新量化实验，其中一个结果尤其值得注意，Unsloth 的 4 bit 动态量化版本在一组综合任务上的准确率达到 95.2%，BF16 原版为 95.3%。

这意味着我们有充分理由继续推进三层 ROM 方案，同时将量化后的模型质量作为独立的研发目标。

一、Qwen4-35B 实际量化后精度损失多少？
1.1 Unsloth 的完整量化横向测试

Unsloth 对 Qwen4-35B-A3B 进行了从 1 bit 到 8 bit 的动态量化测试。

测试包括 GSM8K、MATH-500、CRUXEval-O、MMLU-Pro，共 300 道题，每道题采样四次，开启 Thinking。另外使用 11 类数据集测试量化模型与 BF16 模型输出概率分布的差异。
unsloth.ai


| 量化方案 | 常驻权重容量¹ | 综合准确率 | 相对 BF16 | Top-1 一致率 | 平均 KLD ↓ |
| --- | --- | --- | --- | --- | --- |
| BF16 | 约 73 GB | 95.3% | — | 100% | 0 |
| UD-Q8_K_XL | 40.5 GB | 94.8% | -0.5 | 95.49% | 0.0171 |
| UD-Q6_K | 29.2 GB | 95.3% | 0.0 | 94.35% | 0.0259 |
| UD-Q5_K_S | 25.9 GB | 95.3% | 0.0 | 93.78% | 0.0319 |
| UD-Q4_K_XL | 24.7 GB | 95.0% | -0.3 | 93.20% | 0.0375 |
| UD-Q4_K_M | 23.7 GB | 94.4% | -0.9 | 93.20% | 0.0387 |
| UD-Q4_K_S | 22.7 GB | 94.5% | -0.8 | 92.72% | 0.0429 |
| UD-IQ4_NL | 21.6 GB | 95.0% | -0.3 | 92.34% | 0.0474 |
| UD-IQ4_XS | 20.5 GB | 95.2% | -0.1 | 91.83% | 0.0532 |
| UD-Q3_K_XL | 19.4 GB | 94.0% | -1.3 | 91.39% | 0.0569 |
| UD-IQ3_S | 18.3 GB | 94.7% | -0.7 | 90.66% | 0.0664 |
| UD-IQ3_XXS | 17.2 GB | 94.8% | -0.5 | 89.96% | 0.0760 |
| UD-IQ2_M | 15.1 GB | 94.3% | -1.0 | 88.00% | 0.1084 |


¹ 常驻权重容量按 Unsloth 的 Engram 外置口径，视觉投影模型另计。不同版本的 Engram 也采用了不同精度。

这里有三个指标需要区分：

Accuracy 衡量最终任务是否答对。
Top-1 Agreement 衡量在相同上下文中，量化模型和 BF16 模型最倾向生成的下一个 token 是否相同。
KLD（KL Divergence） 衡量两个模型输出概率分布的偏离程度，越小意味着越接近原模型。

如果以输出分布最接近 BF16 为标准，上表中 UD-Q8_K_XL 表现最好。

如果将容量限制在 21 GB 以内，UD-IQ4_XS 是这组公开测试中最值得我们采用的现成方案。

0.1 个百分点的差距已经小到难以用这组有限样本判断实际任务能力是否有显著变化，但 91.83% 的 Top-1 一致率也说明，不能据此宣称模型已经完全无损。

二、NVIDIA 和 AMD 是如何量化 Qwen4 的？

这次查到的另外一个重要信息是，NVIDIA 和 AMD 都没有简单地将整个模型统一压到 4 bit。

它们采用的量化策略与我们正在讨论的模型硬件协同设计高度相关。

2.1 NVIDIA NVFP4

NVIDIA 官方发布的 Qwen4-35B-A3B-NVFP4 采用以下配置：


| 模型组成 | 量化精度 |
| --- | --- |
| Routed MoE Experts 权重 | NVFP4 |
| Routed MoE Experts 激活 | NVFP4 |
| 20.5B N-gram Embedding | FP8 |
| 其他浮点权重 | BF16 |
| 测试时 KV Cache | BF16 |


NVIDIA 公布的量化前后评测如下。
Hugging Face


| Benchmark | BF16 | NVIDIA NVFP4 | 差异 |
| --- | --- | --- | --- |
| GPQA Diamond | 86.53 | 86.70 | +0.17 |
| AA-LCR | 82.41 | 82.44 | +0.03 |
| IFBench | 51.90 | 52.58 | +0.68 |
| SciCode | 45.58 | 46.27 | +0.69 |
| Terminal-Bench 2.1 | 83.71 | 85.67 | +1.96 |
| MMMU-Pro 多模态 | 73.66 | 73.36 | -0.30 |


这个结果非常有价值，说明将大部分 MoE 专家甚至专家激活量化到 4 bit，可以在这些任务上维持接近原模型的表现。部分分数上升也可能来自采样和评测波动。

不过，这个版本的完整权重为 46.88 GB，即使将 FP8 N-gram 表外置，其余部分仍约为 26.4 GB，超出了我们三层 ROM 的容量预算。

2.2 AMD MXFP4

AMD 发布的 Qwen4-35B-A3B-Quark-MXFP4 同样只量化路由专家，明确保留以下模块的原始精度：

LM Head。
Vision Encoder。
MTP。
Router。
Shared Expert。
Linear Attention。
Sparse Attention。
Hyper Connection。
PLE。

AMD 的量化评测结果如下。
Hugging Face


| Benchmark | BF16 | MXFP4 | 差异 |
| --- | --- | --- | --- |
| GSM8K | 97.07 | 96.82 | -0.25 |
| GPQA Diamond | 86.55 | 86.05 | -0.50 |
| AIME 2026 | 94.79 | 93.33 | -1.46 |
| MMMU-Pro Standard | 76.73 | 75.35 | -1.38 |
| MMMU-Pro Vision | 74.83 | 74.02 | -0.81 |
| AA-LCR | 80.69 | 79.88 | -0.81 |
| IFBench | 53.07 | 53.87 | +0.80 |


两家厂商采用不同的测试设置，不能通过两张表直接判断 NVFP4 和 MXFP4 的优劣。

但它们共同验证了一个设计思路：

优先压缩占据绝大部分模型容量的 MoE 路由专家，再保护对模型行为影响较大的共享模块。

三、4 bit 量化方案中，哪个最适合我们的 ROM 芯片？

目前主流量化方法可以分成几个不同的维度。


| 方案 | 核心原理 | 精度潜力 | 定制 ASIC 实现复杂度 | 对我们项目的价值 |
| --- | --- | --- | --- | --- |
| RTN | 直接舍入 | 一般 | 很低 | 基础对照 |
| GPTQ | 利用二阶信息补偿量化误差 | 高 | 低 | 很高 |
| AWQ | 根据激活分布保护重要权重 | 高 | 低 | 很高 |
| AutoRound | 优化舍入和裁剪参数 | 高 | 低至中 | 很高 |
| HQQ | 优化量化重建误差 | 中高 | 低至中 | 值得比较 |
| MXFP4 | 共享指数的微缩浮点 | 高 | 中 | 很高 |
| NVFP4 | 小分组浮点 Scale | 高 | 中 | 很高 |
| IQ4_XS | 非线性码本及分组量化 | 高 | 中 | 尤其适合 ROM 探索 |
| EXL3 | 复杂码本和混合位宽 | 高 | 较高 | 研究价值高 |
| Mixed Precision QAT | 训练阶段适应目标量化误差 | 具备进一步恢复精度的潜力 | 取决于最终格式 | 优先研发 |


这里的 GPTQ、AWQ、AutoRound 和 QAT 是量化优化方法，NVFP4、MXFP4、INT4 等属于数值表示格式，两类技术可以组合使用。

对于一次性将权重写入 Mask ROM 的产品，我们拥有一个通用 GPU 推理平台没有充分利用的条件。

我们可以花相当多的离线算力优化一次量化结果，然后将优化收益复制到所有出货芯片上。

因此，量化过程运行几个小时、几天甚至几周，都可以接受。更重要的是最终模型质量、权重容量和硬件解码成本。

四、为什么我更倾向于 W4A16，而不是 W4A4？

我们已经在 ROM 中解决了静态权重的容量和带宽问题，激活值通常由计算底片上的 SRAM 保存，单用户 Decode 下不需要与权重同等规模的存储量。

因此，没有必要为了进一步降低权重容量而同时压缩激活精度。

我查到 Primitive AI 针对 Qwen4 的一组直接对照实验，在同一张 RTX PRO 6000 Blackwell 上，以 BF16 为参考，测试了 400 条推理轨迹、142,894 个输出 token。
Hugging Face


| 量化方式 | 权重及附加模块总容量 | 输出分布偏移¹ | Top-1 一致率 |
| --- | --- | --- | --- |
| BF16 | 113.65 GB | 0 | 100% |
| NVFP4 W4A4 | 37.92 GB | 34.01 | 93.5% |
| NVFP4 W4A16 | 37.91 GB | 21.00 | 94.5% |
| 中间层 FP8、其他层 W4A16 | 45.02 GB | 12.67 | 95.1% |


¹ 该实验采用相对 BF16 推理轨迹的额外负对数似然，单位为 
10
−
3
10
−3
 nats/token。

W4A16 相对于 W4A4，在几乎相同的模型存储容量下，输出分布偏移下降约：

34.01
−
21.00
34.01
=
38.2
%
34.01
34.01−21.00
	​

=38.2%

这个结果支持我们的设计方向。

ROM 权重可以积极量化，动态计算部分则应优先保护激活和累加精度。

当然，BF16 激活会增加 MAC、SRAM 和内部互连的面积与能耗，需要在底片 PPA 分析中单独评估。

五、20 GB ROM 的约束下，如何分配每一个 bit？

这才是我们真正应该研究的技术问题。

按照此前 Qwen4 的主干模型估算：


| 权重类型 | 参数数量 | 占比 |
| --- | --- | --- |
| Routed Experts | 32.212B | 93.3% |
| Attention、共享专家、LM Head 等常用参数预算 | 2.300B | 6.7% |
| 合计 | 34.512B | 100% |


官方结构采用 40 层、256 个路由专家、每次激活 8 个专家，每个专家中间维度为 512。上面的路由专家数量据此计算，其余 2.3B 延续此前的工程预算。
Hugging Face

因为超过 93% 的主干参数都属于路由专家，所以我们可以用很小的额外容量保护剩下的关键权重。

5.1 混合精度容量估算

假设专家平均采用 4.125 bit，例如每 128 个 INT4 权重共享一个 16 bit Scale，不使用额外 Zero Point。


| 路由专家平均精度 | 常用权重平均精度 | 主干总容量 | 90 mm² 三层 | 95 mm² 三层 |
| --- | --- | --- | --- | --- |
| 4.125 bit | 4.125 bit | 17.795 GB | 可以 | 可以 |
| 4.125 bit | 6.125 bit | 18.370 GB | 可以 | 可以 |
| 4.125 bit | 8.125 bit | 18.945 GB | 可以 | 可以 |
| 4.125 bit | 10 bit | 19.485 GB | 可以 | 可以 |
| 4.125 bit | 12 bit | 20.060 GB | 不足 | 可以 |
| 4.125 bit | BF16 | 21.209 GB | 不足 | 不足 |


这里可以看到，平均只消耗约 18.95 GB，就可以将绝大多数专家采用 INT4，其余常用权重平均提高到 INT8。

这比全模型统一 4 bit 更值得我们作为第一轮量化实验。

不过，上表中的 4.125 bit 不等于标准 NVFP4。标准 NVFP4 每 16 个权重共享一个 FP8 Scale，平均至少需要约 4.5 bit/参数，此外还有全局 Scale。
NVIDIA Developer

对于 32.212B 个专家参数，4.5 bit 和 4.125 bit 之间就相差约 1.51 GB。

这进一步说明，我们应该自己设计适合 ROM 容量的分组和码本格式。

六、但是混合精度还有一个隐藏的带宽问题

虽然常用权重只占约 6.7% 的存储容量，但它们几乎每个 token 都要参与计算。

路由专家权重则每次只激活约 8/256。

所以，如果将常用权重全部提高到 8 bit，增加的带宽要比增加的容量显著得多。

继续使用上一版每步扫描全部 2.3B 常用权重的保守预算。


| 专家平均精度 | 常用权重平均精度 | 模型容量 | 每 token 读取量 | 500 tok/s 带宽 | 1,000 tok/s 带宽 |
| --- | --- | --- | --- | --- | --- |
| 4.125 bit | 4.125 bit | 17.80 GB | 1.705 GB | 0.852 TB/s | 1.705 TB/s |
| 4.125 bit | 5.125 bit | 18.08 GB | 1.992 GB | 0.996 TB/s | 1.992 TB/s |
| 4.125 bit | 6.125 bit | 18.37 GB | 2.280 GB | 1.140 TB/s | 2.280 TB/s |
| 4.125 bit | 8.125 bit | 18.95 GB | 2.855 GB | 1.427 TB/s | 2.855 TB/s |
| 4.125 bit | BF16 | 21.21 GB | 5.119 GB | 2.560 TB/s | 5.119 TB/s |


这个结果对产品定义非常重要。

如果第一代产品目标为 500 tokens/s，那么我们完全值得优先探索：

专家 INT4。
常用权重 INT8。
激活 BF16。
累加 FP32。

如果目标为 1,000 tokens/s，则应该进一步提高权重带宽，或者使用更精细的逐层位宽分配、权重复用和 MTP。

这也是模型与硬件协同优化的核心。

同样一个额外的 bit，如果分配给很少激活的专家，主要增加 ROM 容量。如果分配给每一层的高频共享权重，则同时增加 ROM 容量和每一步推理的带宽消耗。

因此，量化算法必须同时考虑精度敏感度、存储成本和访问频率。

七、针对我们的 ROM LPU，我会具体采用什么量化结构？

我会将以下配置作为第一轮量化感知训练和硬件架构搜索的起点。


| 模型组成 | 建议权重精度 | 计算或状态精度 | 设计理由 |
| --- | --- | --- | --- |
| 普通 Routed Expert | INT4 / 非线性 4 bit | BF16 激活 | 占据绝大部分容量 |
| 高敏感度 Expert | INT6 / INT8 | BF16 激活 | 减少关键专家误差 |
| Shared Expert | INT8 | BF16 | 每个 token 高频参与 |
| MoE Router | BF16 | BF16 / FP32 | 避免专家选择发生变化 |
| Gated DeltaNet 投影 | INT8 起步 | BF16 | 控制递归误差 |
| Gated DeltaNet State | — | FP32 | 保护长期状态 |
| Q、K 投影 | INT8 起步 | BF16 | 保护 Attention 分布 |
| V、O 投影 | INT6–8 | BF16 | 按层评估敏感度 |
| Sparse Attention Indexer | INT8 / BF16 | BF16 | 保护关键历史信息选择 |
| Gated Residual | BF16 | BF16 | 保护跨层信息流 |
| RMSNorm | BF16 | FP32 归约 | 参数量很小 |
| LM Head | INT6–8 | BF16 | 影响最终 token 排序 |
| Vision Encoder | INT8 / BF16 | BF16 | 重点保护空间理解 |
| LoRA | BF16 | BF16 | 保持后续更新能力 |
| N-gram Embedding | INT4–8 | BF16 解码 | 适合外置 Flash |
| 累加器 | — | FP32 | 降低累积误差 |


这是一套待验证的候选精度分配，最终需要把每个张量的实际参数数目、Scale、对齐开销和访问次数放入优化器求解，才能确认完整配置是否满足 20 GB ROM。

八、Mask ROM 有一个独特优势，可以考虑非均匀码本量化

这是我认为我们还没有充分利用的技术方向。

一般 INT4 量化将连续权重映射到 16 个离散整数，例如：

−
8
,
−
7
,
−
6
,
…
,
0
,
…
,
6
,
7
−8,−7,−6,…,0,…,6,7

但神经网络权重的分布通常高度不均匀，大量权重集中在零附近，少量权重具有较大的绝对值。

我们可以设计一个非均匀的 16 项码本，例如以下示意值：


| 4 bit 编码 | 对应的权重值 |
| --- | --- |
| 0000 | -1.000 |
| 0001 | -0.696 |
| 0010 | -0.525 |
| 0011 | -0.395 |
| 0100 | -0.284 |
| 0101 | -0.185 |
| 0110 | -0.091 |
| 0111 | 0.000 |
| 1000 | 0.080 |
| 1001 | 0.161 |
| 1010 | 0.246 |
| 1011 | 0.338 |
| 1100 | 0.441 |
| 1101 | 0.563 |
| 1110 | 0.723 |
| 1111 | 1.000 |


ROM 里面只保存 4 bit 的索引。

计算 Tile 内部保存一个针对该层或该组权重优化的 BF16 码本。

𝑊
𝑖
=
𝑆
𝑔
×
𝐶
𝑔
[
I
n
d
e
x
𝑖
]
W
i
	​

=S
g
	​

×C
g
	​

[Index
i
	​

]

其中：

𝑆
𝑔
S
g
	​

 为分组 Scale。
𝐶
𝑔
C
g
	​

 为学习得到的非均匀码本。
Index 为 ROM 中存储的 4 bit 数据。

这与我们很早讨论过的 ROM 查表式乘法有关系。

更进一步，可以把乘法和权重解码结合起来

当同一个激活值 
𝑥
x 广播到许多权重时，可以预先生成：

𝐿
𝑈
𝑇
[
𝑗
]
=
𝑥
×
𝐶
[
𝑗
]
,
𝑗
=
0
,
…
,
15
LUT[j]=x×C[j],j=0,…,15

随后每个权重通过 4 bit 索引直接选择乘积，分组 Scale 可以结合后续累加处理。

BF16 激活值 x
生成 16 个候选乘积
学习得到的 16 项非均匀码本
局部乘积查找表
ROM Tile 14 bit 索引
并行选择
ROM Tile 24 bit 索引
ROM Tile 34 bit 索引
ROM Tile 44 bit 索引
局部累加及 Scale 恢复
FP32 累加与归约

这个方向的价值包括：

ROM 依然只存储 4 bit 索引。
激活可以保留 BF16 精度。
权重量化可以使用非均匀分布。
多个权重共享同一个激活值和码本时，可以复用乘积计算。
下一代模型可以通过更换 ROM 内容和码本继续适配底片。

它的实际收益取决于码本共享范围、广播扇出、Mux 面积、LUT 更新频率和分组 Scale 的处理成本，需要与直接 INT4 × BF16 MAC 做综合后的 PPA 对比。

我认为这条路线非常适合我们的定制 ASIC 团队开展研究。

九、N-gram 知识表可以采用更高精度

Qwen4 的 20B N-gram Embedding 之前我们计划放到 Flash 中。

这次 Unsloth 还专门测试了在保持主干量化格式不变时，改变 N-gram 表精度所产生的影响。
unsloth.ai


| N-gram 表精度 | 容量 | 相对 BF16 的 RMSE | 整体模型平均 KLD |
| --- | --- | --- | --- |
| BF16 | 40.96 GB | 0 | 0.0352 |
| Q8_0 | 21.76 GB | 0.0053 | 0.0352 |
| Q5_1 | 15.36 GB | 0.0377 | 0.0358 |
| IQ4_NL | 11.52 GB | 0.0758 | 0.0375 |


该项实验使用 UD-Q4_K_XL 主干。

有趣的是，将 N-gram 表从 BF16 压缩到 Q8_0，在其报告的精度范围内，模型整体 KLD 没有变化。

因此，我会考虑：

ROM 存放混合 4–8 bit 的主干权重。
Flash 存放 8 bit 的 N-gram Embedding。
LPDDR 保存动态 LoRA、KV Cache 和热数据。
SRAM 保存递归状态和计算中间结果。

这样可以让需要长期更新的知识部分保留较高精度，同时避免消耗宝贵的 ROM 容量。Flash 的随机访问延迟与并发查询仍需通过缓存和预取验证。

十、对于具身智能，我们应该怎样判断量化是否真正无损？

我认为只看 MMLU、数学、Coding、PPL 还不够。

一个模型的平均回答准确率只下降 0.1 个百分点，依然可能在机器人长时序任务中发生完全不同的行为。

尤其是量化误差可能改变：

MoE 路由专家的选择。
Sparse Attention 选中的历史位置。
对空间关系和目标对象的判断。
下一步工具调用的参数。
世界模型预测的动作后果。
循环 Transformer 多轮执行后的隐状态。

我会定义以下几组量化验收指标。


| 指标 | 建议研发验收目标 |
| --- | --- |
| 通用 Benchmark 平均下降 | ≤0.5 个百分点 |
| 多模态理解下降 | ≤1 个百分点 |
| 机器人任务成功率下降 | ≤1 个百分点 |
| MoE Top-8 专家集合平均重合率 | ≥95% |
| 关键动作类别一致率 | ≥99% |
| 长时序任务异常率 | 不显著高于 BF16 基线 |
| 单用户 Decode | ≥500 tokens/s |
| 主干 ROM 容量 | ≤20 GB |


这些属于建议的工程验收目标，需要用足够规模的真实任务和仿真任务验证。

我们此前讨论的机器人仿真平台、世界模型和自动化 Agent，恰好可以在这里发挥作用。每一种量化配置都可以在大量机器人任务中进行闭环评估，寻找最值得提高精度的层、专家和算子。

最终选择

如果现在让我给团队指定三条并行研究路线，我会这样安排。


| 优先级 | 量化方案 | 目的 |
| --- | --- | --- |
| 第一 | Unsloth UD-IQ4_XS | 获取约 20.5 GB 的现成高质量量化基线 |
| 第二 | GPTQ / AutoRound Mixed W4A16 + W8A16 | 验证定制 ROM 数据格式和真实任务精度 |
| 第三 | 非均匀 4 bit 码本 + Mixed Precision QAT + 蒸馏 | 开发真正适合自研 LPU 的量化体系 |


还有一个会直接影响我们上一轮芯片选型的结论。

Unsloth UD-IQ4_XS 的常驻权重为约 20.5 GB，其中对应的 MTP Head 约为 0.59 GB。这个现成版本已经超过了 90 mm² 六平面三层方案的 19.63 GB 容量，却能够初步落在 95 mm² 六平面三层的 20.82 GB 容量范围内。视觉模块和重新打包的硬件格式仍需另外核算。
unsloth.ai
+1

因此，结合这次量化研究，我现在更加倾向于：

95 mm² × 4 组 × 3 层 ROM，约 20.8 GB 有效容量，持续 2 TB/s 权重带宽，W4A16 与 W8A16 混合精度，FP32 累加，目标 500 tokens/s。

相比 90 mm² 版本，每颗封装芯片多花约 62 元，却可以增加约 1.19 GB 的高带宽 ROM 容量。这部分容量可以用于保护对模型能力最敏感的权重，尤其值得投入。

我们最终的技术壁垒应该是，能够准确判断模型中哪一个 bit 值得保留、哪一个 bit 可以压缩，以及每一个额外的 bit 最终会消耗多少硅片面积、带宽和功耗。

---

## Turn 58

### User *(Msg #116)*

研究精度损失最小的8bit

### ChatGPT *(Msg #117)*

Qwen4-35B-A3B 精度损失最小的 8bit 量化方案研究

我查了 Qwen 官方 FP8、Unsloth Dynamic、MXFP8、INT8 W8A8、INT8 W8A16，以及几组针对 Qwen4-35B-A3B 专门做的量化实验。结合我们此前讨论的 14nm Compute Die + 3D-METRO ROM Tile 架构，我认为有一个非常值得投入研发的方向。

如果精度是第一优先级，我推荐采用分组 INT8 权重、BF16 激活、FP32 累加、敏感层保留 BF16 的混合精度架构，即 W8A16 Mixed Precision。

尤其值得注意的是，针对 Qwen4-35B-A3B 已经有公开实验表明，经过优化的 INT8 方案，在相同评测条件下可以比官方 FP8 更接近 BF16 原模型。

而且，这种方案非常适合我们自己设计推理 ASIC。我们可以根据模型的数值特征设计 ROM 数据格式、乘法器和累加器，进一步降低量化损失。

一、目前哪一种 8bit 量化方案精度最高？

先给出我的技术选型排序。这里综合考虑数值保真度、Qwen4 的公开实验结果，以及我们自研芯片的适配性。


| 排名 | 量化方案 | 权重 | 激活 | 实际权重位宽 | 我的评价 |
| --- | --- | --- | --- | --- | --- |
| 1 | Mixed Precision INT8 W8A16 | INT8 + BF16 | BF16 | 8.5–10 bit | 最值得自研，精度优先 |
| 2 | Group-wise INT8 W8A16 | INT8 | BF16 | 8.125–8.5 bit | 精度、实现复杂度和容量平衡最好 |
| 3 | Unsloth UD-Q8_K_XL | INT8 + BF16 | 取决于推理引擎 | 混合位宽 | 现成 GGUF 中非常好的参考基准 |
| 4 | Rotation + INT8 W8A16 | INT8 | BF16 | 约 8–8.5 bit | 适合模型与硬件协同设计 |
| 5 | MXFP8 W8A16 | FP8 | BF16 | 8.25 bit | 适合浮点计算架构 |
| 6 | 官方 FP8 | FP8 + BF16 | 动态 FP8 等 | 约 8 bit 起 | 官方部署基准，生态成熟 |
| 7 | INT8 W8A8 | INT8 | INT8 | 约 8 bit 起 | 更适合追求极致计算能效 |


这个排序是面向我们芯片的研发优先级。不同方案尚未全部在同一套硬件、数据集和算子下完成统一评测，因此还不能把它视为严格的学术排行榜。

二、已经有直接针对 Qwen4-35B-A3B 的实验支持 INT8 W8A16
2.1 INT8 W8A16 和官方 FP8 的直接对比

我找到了一组很有价值的实验。

Beling86/Qwen4-35B-A3B-W8A8-INT8

虽然模型名称是 W8A8，但它同时支持 W8A16，并且发布者对两种运行方式都做了测试。

实验使用同一份 BF16 原始模型作为参考，对完整的 248,320 个词表输出计算 KL Divergence。

短上下文测试

48 组 × 512 tokens，共 24,528 个有效预测位置。


| 方案 | Mean KLD ↓ | P99 KLD ↓ | Top-1 一致率 ↑ |
| --- | --- | --- | --- |
| 官方 FP8 W8A8 | 0.044428 | 0.56223 | 92.93% |
| 官方 FP8 W8A16 | 0.041415 | 0.54025 | 93.30% |
| 普通 INT8 W8A8 | 0.038885 | 0.52425 | 93.33% |
| 普通 INT8 W8A16 | 0.034330 | 0.44396 | 93.93% |
| 敏感层保护 INT8 W8A8 | 0.034869 | 0.45528 | 93.77% |
| 敏感层保护 INT8 W8A16 | 0.034474 | 0.44800 | 93.83% |

长上下文测试

4 组 × 4096 tokens，共 16,380 个有效预测位置，已经激活 Qwen Sparse Attention 的稀疏选择机制。


| 方案 | Mean KLD ↓ | P99 KLD ↓ | Top-1 一致率 ↑ |
| --- | --- | --- | --- |
| 官方 FP8 W8A8 | 0.081440 | 1.13170 | 91.04% |
| 官方 FP8 W8A16 | 0.067772 | 1.05107 | 91.78% |
| 普通 INT8 W8A8 | 0.076239 | 1.09893 | 91.68% |
| 普通 INT8 W8A16 | 0.064004 | 0.93453 | 92.27% |
| 敏感层保护 INT8 W8A8 | 0.064989 | 0.86019 | 92.23% |
| 敏感层保护 INT8 W8A16 | 0.056686 | 0.76699 | 92.80% |


数据来自该模型发布者的直接对照实验。
Hugging Face

这组实验有三个重要发现。

INT8 W8A16 相比官方 FP8 W8A16，长上下文平均 KLD 降低 16.4%。
同一个 INT8 模型，激活从 INT8 提升至 BF16，长上下文 KLD 降低 12.8%。
对于长上下文，选择性保留少量高敏感度专家层，比全部专家统一量化更有效。

这里有一个实验条件需要注意。敏感层保护版本同时保留了 BF16 的 N-gram Embedding，官方版本使用 FP8 Embedding，因此不能把全部改善归因于 INT8 编码本身。

但即便如此，这组实验已经为我们的芯片设计提供了非常明确的方向。

权重可以积极量化，激活尽可能保留 BF16。

2.2 最值得关注的发现，Qwen4 只有少数专家层特别敏感

上面这个实验使用了 524,288 个 token，覆盖六类不同领域，对每一层的激活异常值进行了扫描。

结果发现，Qwen4-35B-A3B 的部分 MoE 层具有非常明显的异常值。


| Transformer Layer | 发现的数值特征 |
| --- | --- |
| L0 | 激活量化误差较大 |
| L6 | 激活量化误差较大 |
| L7 | 激活量化误差较大 |
| L22 | SwiGLU 中间激活峰值达到 9,920 |
| L33 | 峰值约 716 |
| L37 | 峰值约 576 |
| L39 | 峰值约 632 |


最终实验选择了四层进行 BF16 保护。

L0、L6、L7、L22。

其余 36 层的路由专家使用 INT8 量化。
Hugging Face

这个结果对我们非常有价值，因为它说明可以提前在模型编译阶段确定不同 Transformer Layer 的物理存储格式。

不需要在推理过程中动态判断哪些权重应该使用高精度。

Mask ROM 天然适合这种静态分配。

当然，如果未来采用自己蒸馏的骨干模型，或者进行 QAT，这四层需要重新测量。

三、另一组独立实验也支持 INT8 W8A16

我还找到了一个针对 AMD Strix Halo 平台优化的 Qwen4 量化版本。

asf0/Qwen4-35B-A3B-Strix-W8

这个方案采用了三项技术。

SmoothQuant
Per-expert calibrated scaling，每个专家独立校准
128 点 Walsh–Hadamard Transform，简称 H128

它将 Attention、Gated DeltaNet、Shared Expert 和全部 40 层 MoE 专家中的主要投影矩阵量化为 INT8。

实际模型测试结果

| Benchmark | BF16 | 官方 FP8 | INT8 W8A8 | INT8 W8A16 |
| --- | --- | --- | --- | --- |
| WikiText-2 8K KLD ↓ | 0 | 0.01939 | 0.01496 | 0.01583 |
| WikiText-2 32K KLD ↓ | 0 | 0.01555 | 0.01398 | 0.01283 |
| 多领域 8K KLD ↓ | 0 | 0.01088 | — | 0.01055 |
| GSM8K | 96.0% | 95.6% | 96.4% | 98.0% |
| HumanEval | 92.1% | 92.7% | — | 91.5% |
| IFEval Prompt | 78.7% | 80.4% | — | 80.0% |
| MATH-500 | 68.6% | 68.8% | — | 67.6% |
| 长上下文 NIAH | 100% | 100% | — | 100% |


在多领域测试中，INT8 W8A16 与 BF16 的 Top-1 一致率达到了 97.83%。各项任务正确率的变化没有表现出明确的统计显著性。
Hugging Face

这组结果进一步说明，经过针对性数值优化，8bit 权重完全值得作为高精度产品的主要技术路线。

尤其是 32K 上下文测试，INT8 W8A16 相比官方 FP8 的平均 KLD 降低了约 17.5%。

对于具身智能，这个能力很重要。机器人需要持续处理视觉输入、环境历史、任务规划和工具调用，长上下文下的数值稳定性具有直接的产品价值。

四、为什么 INT8 可能比 FP8 精度更高？

这是设计我们自己的芯片时最需要理解的问题之一。

很多人直觉上认为浮点数一定比整数精度高。实际上，两者的优势取决于实际数值分布。

4.1 FP8 E4M3 的数值结构

FP8 E4M3 使用了 8 个 bit。


| 字段 | 位数 |
| --- | --- |
| 符号位 | 1 |
| 指数位 | 4 |
| 尾数位 | 3 |


它拥有较好的动态范围，但只有 3 个显式尾数位。

例如在 1 到 2 之间，可以表达的正常数值包括：

1.000
,
 
1.125
,
 
1.250
,
 
1.375
,
 
1.500
,
…
1.000, 1.125, 1.250, 1.375, 1.500,…

相邻数值间隔是 0.125。

FP8 的优势是能够用有限位宽表示跨度很大的数值。

4.2 INT8 的数值结构

假设我们将一组权重的最大绝对值设置为 
𝑀
M。

采用对称量化。

𝑆
=
𝑀
127
S=
127
M
	​

𝑄
𝑖
=
round
⁡
(
𝑊
𝑖
𝑆
)
Q
i
	​

=round(
S
W
i
	​

	​

)

恢复权重时：

𝑊
^
𝑖
=
𝑄
𝑖
𝑆
W
^
i
	​

=Q
i
	​

S

假设一组神经网络权重的范围是：

[
−
0.1
,
 
0.1
]
[−0.1, 0.1]

那么 INT8 的量化间隔是：

Δ
=
0.1
127
=
0.0007874
Δ=
127
0.1
	​

=0.0007874

正常范围内的最大舍入误差约为：

𝜖
max
⁡
=
0.0003937
ϵ
max
	​

=0.0003937

如果一组权重的数值分布比较集中，INT8 可以充分利用它的有效编码空间。

4.3 Qwen4 实际权重上的误差

上述 Beling86 的实验还直接测量了部分专家权重的相对 L2 误差。


| 权重矩阵 | 官方 FP8 | Per-channel INT8 | 误差降低倍数 |
| --- | --- | --- | --- |
| L1 Expert 0 Gate | 2.66% | 1.06% | 2.51× |
| L1 Expert 0 Down | 2.66% | 0.77% | 3.45× |
| L39 Expert 0 Gate | 2.66% | 1.01% | 2.63× |
| L39 Expert 0 Down | 2.66% | 0.76% | 3.50× |


在这些实测矩阵上，INT8 的权重重构误差只有 FP8 的约三分之一到五分之二。
Hugging Face

权重重构误差和最终任务精度之间并非简单线性关系，但对我们这种可以离线编译每一个权重的专用芯片，值得充分利用这一特点。

五、分组量化应该选择 32、64 还是 128？

这是我认为值得重点投入的一个硬件设计参数。

INT8 权重除了自身的 8 bit，还需要 Scale。

假设每组权重共享一个 FP16 Scale。

𝑏
e
f
f
e
c
t
i
v
e
=
8
+
16
𝐺
b
effective
	​

=8+
G
16
	​


其中 
𝐺
G 为 Group Size。


| Group Size | 权重位宽 | Scale 开销 | 实际位宽 | 相对纯 INT8 容量增加 |
| --- | --- | --- | --- | --- |
| Per Tensor | 8 | 接近 0 | ≈8.000 bit | ≈0% |
| 256 | 8 | 0.0625 | 8.0625 bit | 0.78% |
| 128 | 8 | 0.125 | 8.125 bit | 1.56% |
| 64 | 8 | 0.25 | 8.25 bit | 3.13% |
| 32 | 8 | 0.5 | 8.5 bit | 6.25% |
| 16 | 8 | 1 | 9 bit | 12.5% |
| 8 | 8 | 2 | 10 bit | 25% |


llama.cpp 的 Q8_0 就采用每 32 个 INT8 权重共享一个 FP16 Scale 的结构。
GitHub

Group Size 越小，每组里面出现极端离群值对其他权重的影响就越有限。

已经有针对 Qwen4 的直接对比

Basalt 项目使用同一套评测体系，对多种 8bit 格式进行了比较。


| 方案 | Expert | Dense | Mean KLD ↓ | Top-1 ↑ |
| --- | --- | --- | --- | --- |
| Unsloth UD-Q8_K_XL | Q8_0 | BF16 | 0.0330 | 95.78% |
| Basalt Group INT8 | Q8_0 | Q8_0 | 0.0345 | 95.69% |
| Basalt Per-row INT8 | Q8_0 | INT8 Row | 0.0401 | 95.27% |
| Basalt MXFP8 | MXFP8 | Q8_0 | 0.0390 | 95.37% |


其中严格配对的消融实验发现：

将专家权重从 Q8_0 改为 MXFP8，KLD 增加约 0.0046。
将 Dense Projection 从分组 INT8 改为逐行 INT8，KLD 增加约 0.0035。
将 LM Head 从 Q8_0 改为逐行 INT8，KLD 仅增加约 0.0001。

这意味着不同矩阵值得使用不同的量化粒度。
GitHub

我建议我们的第一版 ASIC 原生支持 G32、G64、G128 三种分组模式，以 G32 作为高精度基准。

32 本身也是一个非常适合数字电路并行处理的数量。

六、如何针对 Mask ROM 做比通用 GPU 更好的量化？

我认为这里存在真正有价值的技术差异化。

传统量化方案需要同时满足 CUDA Tensor Core、GPU Memory Layout、通用推理框架和已有 Kernel 的限制。

我们可以从模型出发，直接决定 ROM 的物理编码和计算单元。

6.1 原生支持 INT8 × BF16 的乘法器

BF16 的表示结构为：


| 字段 | 位数 |
| --- | --- |
| Sign | 1 |
| Exponent | 8 |
| Mantissa | 7 |


对于一个正常 BF16 数值：

𝑋
=
(
−
1
)
𝑠
(
1
+
𝑚
)
2
𝑒
−
127
X=(−1)
s
(1+m)2
e−127

BF16 包含隐藏位后的有效尾数恰好是 8 位。

INT8 权重也是 8 位。

因此，可以针对混合精度乘法设计如下数据通路。

Mask ROM · INT8 权重
8×8 尾数乘法器
BF16 激活
拆分符号、指数和尾数
指数处理与对齐
分组部分积累加
ROM · FP16 Scale
分组缩放
FP32 累加
BF16 输出

这样做有几个特点。

ROM 中权重始终以 INT8 格式存储。
激活保持 BF16 的动态范围。
无需为了适配 W8A8 对每个 token 的激活重新量化。
每 32 次乘法共享一次权重 Scale 处理。
可以围绕固定的 Group Size 优化数据流。

数学上：

𝑌
=
∑
𝑔
=
1
𝑁
/
𝐺
𝑆
𝑔
(
∑
𝑖
=
1
𝐺
𝑄
𝑔
,
𝑖
𝑋
𝑔
,
𝑖
)
Y=
g=1
∑
N/G
	​

S
g
	​

(
i=1
∑
G
	​

Q
g,i
	​

X
g,i
	​

)

值得关注的是，Scale 可以放到组内点积之后处理。

如果 Group Size 为 32，那么每 32 个权重乘法，只需要进行一次分组缩放。

当然，完整 W8A16 单元还需要指数对齐、舍入、异常值处理和累加电路，面积及功耗会高于纯 INT8 MAC。其实际优势应通过 RTL 综合确定。

6.2 将量化参数直接编译进 ROM

ROM 里面可以同时存储：


| 内容 | 数据格式 |
| --- | --- |
| Weight | INT8 |
| Group Scale | FP16 |
| Outlier Weight | BF16 |
| Layer Precision | 固定配置 |
| Expert Precision | 固定配置 |
| Rotation Pattern | 固定配置或硬连线 |
| 数据布局和地址映射 | 编译期确定 |


这里存在一个有趣的研究方向。

可以把量化参数本身也作为物理设计优化对象。

例如，将 Scale 约束成：

𝑆
𝑔
=
𝑀
𝑔
2
𝐸
𝑔
S
g
	​

=M
g
	​

2
E
g
	​


其中：

𝐸
𝑔
E
g
	​

 使用较短的指数编码。
𝑀
𝑔
M
g
	​

 使用少量尾数位。
或者对接近 2 的整数次幂的 Scale 直接采用指数调整。

这样可以减少额外乘法操作。

是否采用这种编码，应该由量化误差和综合后的能效共同决定。

七、进一步提高精度的四种方法
7.1 混合精度敏感层保护

这是第一优先级。

对于 Qwen4-35B-A3B，我建议从下面的配置开始实验。


| 模型组件 | 推荐精度 | 理由 |
| --- | --- | --- |
| Routed Expert L0、L6、L7、L22 | BF16 | 已有实验发现显著异常值 |
| 其他 36 层 Routed Expert | INT8 G32 | 最大容量来源 |
| Shared Expert | INT8 G32 / BF16 | 每个 token 都使用 |
| MoE Router | BF16 | 避免专家选择发生不必要的变化 |
| QSA Indexer | BF16 | 避免注意力选择偏差 |
| Q/K/V/O Projection | INT8 G32 | 需要单独进行敏感度分析 |
| Gated DeltaNet 主投影 | INT8 G32 | 占用较大，适合分组量化 |
| Gated DeltaNet 状态 | FP32 | 控制持续递归中的误差积累 |
| Hyper Connection Mixer | BF16 优先 | 影响层间信息传播 |
| RMSNorm | BF16 / FP32 | 参数占用很小 |
| Embedding | INT8 / BF16 | 可独立存储 |
| LM Head | INT8 G32 | 每个 token 需要读取，带宽敏感 |
| Vision Encoder | BF16 优先 | 保护视觉理解能力 |
| KV Cache | BF16 基准，验证后考虑 INT8 | 独立评估量化损失 |
| LoRA | BF16 | 保持后续模型适配能力 |


这是我建议进行验证的架构配置，具体分配仍要由实验确定。

7.2 Rotation Quantization

包括：

QuaRot
SpinQuant
Walsh–Hadamard Transform
Learned Rotation

核心思想非常简单。

如果一组激活值为：

𝑋
=
[
0.1
,
 
0.2
,
 
0.3
,
 
100
]
X=[0.1, 0.2, 0.3, 100]

其中的 100 会使量化范围被一个极端值占据。

可以通过正交变换：

𝑋
′
=
𝑋
𝐻
X
′
=XH

同时对权重进行对应变换：

𝑊
′
=
𝐻
𝑇
𝑊
W
′
=H
T
W

由于：

𝐻
𝐻
𝑇
=
𝐼
HH
T
=I

因此：

𝑋
′
𝑊
′
=
𝑋
𝐻
𝐻
𝑇
𝑊
=
𝑋
𝑊
X
′
W
′
=XHH
T
W=XW

在未量化的数学表达下，结果保持不变，但新的数值分布往往更适合量化。

QuaRot 正是利用这类方法降低大模型量化时的异常值影响。
arxiv.org

对于我们的芯片，Hadamard Transform 有一个额外优势。

128 点快速 Hadamard Transform 只需 7 级蝶形加减运算，归一化因子还可以在适当位置合并到 Scale 中。权重侧的旋转可以在生成 ROM 之前完成。

我认为这值得单独做一个 FPGA 实验，比较增加的加减单元、数据重排成本以及获得的精度收益。

7.3 Outlier Preservation，异常权重保留

除了整层保留 BF16，还可以更细粒度地保留少数权重。

假设：

99% 权重以 INT8 存储。
1% 权重以 BF16 存储。

不考虑索引和 Scale 时，平均权重位宽为：

0.99
×
8
+
0.01
×
16
=
8.08
 
b
i
t
0.99×8+0.01×16=8.08 bit

| BF16 权重比例 | 平均权重位宽 | 相对 INT8 的容量增加 |
| --- | --- | --- |
| 0.1% | 8.008 bit | 0.1% |
| 0.5% | 8.04 bit | 0.5% |
| 1% | 8.08 bit | 1% |
| 2% | 8.16 bit | 2% |
| 5% | 8.40 bit | 5% |
| 10% | 8.80 bit | 10% |


实际实现需要额外的位置索引和数据路由。

但我们拥有一个独特优势，权重出厂后位置固定。

因此可以通过离线编译，优先按通道、矩阵块或者专家进行结构化异常值保护，降低逐权重索引带来的开销。

甚至可以设计独立的小型 BF16 计算阵列，专门处理异常通道。

7.4 QAT + Knowledge Distillation

这是我认为最适合我们创业团队的长期路线。

既然我们准备为一个模型制作专用 Mask ROM，那么在制作 Mask 前花费额外的训练资源进行量化感知训练具有很强的经济合理性。

训练目标可以同时考虑：

𝐿
=
𝐿
t
a
s
k
+
𝜆
1
𝐿
K
L
+
𝜆
2
𝐿
h
i
d
d
e
n
+
𝜆
3
𝐿
r
o
u
t
e
r
+
𝜆
4
𝐿
h
a
r
d
w
a
r
e
L=L
task
	​

+λ
1
	​

L
KL
	​

+λ
2
	​

L
hidden
	​

+λ
3
	​

L
router
	​

+λ
4
	​

L
hardware
	​


| 损失项 | 优化目标 |
| --- | --- |
| Task Loss | 实际任务能力 |
| KL Loss | 保持与 BF16 Teacher 的输出分布接近 |
| Hidden State Loss | 保持中间特征的表达能力 |
| Router Loss | 保持专家路由选择稳定 |
| Hardware Loss | 控制 ROM 容量、带宽、计算能耗 |


尤其对 MoE 模型，我会增加 Router Distillation。

即使权重重构误差很小，只要第 8 和第 9 个专家的路由分数非常接近，微小的数值扰动也可能导致整个专家选择发生变化。

针对 Qwen4 已经有实验观察到，即便保持完全相同的 BF16 权重，仅改变专家计算位置或 Batch Shape，也能产生 0.0136–0.0162 的 KLD，以及约 4.5% 的 Top-1 差异。
Datasets at Hugging Face

这说明我们需要把路由稳定性纳入芯片和模型协同设计的目标。

八、按照我们的 14nm ROM Tile 架构重新估算

现在回到此前讨论的芯片。

继续使用以下设计参数。


| 参数 | 规格 |
| --- | --- |
| Compute Die | 14nm，400 mm² |
| ROM Tile | 14nm，95 mm² |
| 每层 ROM Tile | 4 颗 |
| 每颗 ROM Tile 内部有效存储金属平面 | 6 |
| ROM 持续带宽 | 2 TB/s |
| ROM 容量冗余 | 10% |
| 模型 | Qwen4-35B-A3B |
| N-gram Table | 独立 Flash |
| KV Cache、LoRA | 独立 RAM |
| 目标 | Batch=1，500–1,000 token/s |


这里继续使用我们此前建立的 3D-METRO 密度和 TSV、Bonding、读出电路面积模型。六个有效金属存储平面属于工程设计假设，尚未获得中芯国际 PDK 的版图验证。

8.1 重新精确拆分 Qwen4 的参数

根据 Qwen 官方配置和公开的 Safetensors 参数统计，Qwen4 的主要参数结构如下。
Qwen/Qwen4-35B-A3B at main
+3


| 模型模块 | 总参数 | 每个 Token 使用 |
| --- | --- | --- |
| Routed Experts | 32.212B | 1.007B |
| Gated DeltaNet | 约 1.01B | 约 1.01B |
| QSA + Indexer | 约 0.29B | 约 0.29B |
| Hyper Connection | 约 0.34B | 约 0.34B |
| Shared Expert + Router | 约 0.15B | 约 0.15B |
| LM Head | 约 0.509B | 约 0.509B |
| 其他投影及参数 | 约 0.02B | 约 0.02B |
| Token Embedding | 约 0.509B | 查表 |
| N-gram Table | 20.48B | 少量查表 |
| Vision Encoder | 约 0.45B | 处理视觉输入时使用 |
| MTP | 约 0.86B | 推测解码时使用 |


因此，暂时将 Token Embedding、N-gram、Vision 和 MTP 独立计算。

需要放入高速 ROM 的主要权重为：

𝑁
R
O
M
=
34.529
𝐵
N
ROM
	​

=34.529B

每个 token 需要读取的主要权重为：

𝑁
a
c
t
i
v
e
=
3.323
𝐵
N
active
	​

=3.323B

这个数字比直接使用官方简称 A3B 来估算带宽更准确，因为输出 LM Head 的约 0.51B 权重也需要读取。

8.2 不同 8bit 方案需要多少 ROM？

沿用此前的 ROM 物理密度模型。


| ROM 堆叠层数 | 90 mm² × 4 | 95 mm² × 4 |
| --- | --- | --- |
| 3 层 | 19.63 GB | 20.82 GB |
| 5 层 | 33.04 GB | 35.02 GB |
| 6 层 | 39.77 GB | 42.15 GB |
| 7 层 | 46.46 GB | 49.24 GB |


根据各类量化方式重新计算。


| 量化方案 | 主要 ROM 容量 | 95 mm² 所需层数 |
| --- | --- | --- |
| BF16 | 69.06 GB | 约 10 层 |
| 理想纯 INT8，无 Scale | 34.53 GB | 5 层 |
| INT8 G128 | 35.07 GB | 6 层 |
| INT8 G64 | 35.61 GB | 6 层 |
| INT8 G32 | 36.69 GB | 6 层 |
| Expert INT8 G32，其余 BF16 | 38.86 GB | 6 层 |
| 36 层 Expert INT8 G32，4 层 BF16，其余 INT8 G32 | 39.71 GB | 6 层 |
| 36 层 Expert INT8 G32，4 层 BF16，其余 BF16 | 41.88 GB | 6 层 |


这里出现了一个非常有意思的结果。

按照此前的密度假设，6 层 × 4 颗 × 95 mm² 的 ROM Tile，恰好能够容纳相当激进的高精度混合量化方案。

包括：

36 层 INT8 G32 路由专家。
4 层 BF16 路由专家。
其余主要计算权重全部 BF16。

总容量约 41.88 GB。

但剩余空间只有约 0.27 GB，无法再随意增加其他权重。

而且，容量满足之后还需要解决带宽问题。

九、8bit 能否实现 500–1,000 token/s？

这是我们产品设计中最关键的约束。

假设 Batch Size = 1，每个 token 的主要权重读取一次，暂不考虑 MTP 带来的权重复用。

𝑇
𝑃
𝑆
max
⁡
=
𝐵
𝑊
R
O
M
B
y
t
e
s
 
p
e
r
 
T
o
k
e
n
TPS
max
	​

=
Bytes per Token
BW
ROM
	​

	​


按照持续 2 TB/s 重新计算。


| 权重方案 | ROM 容量 | 每 Token 读取 | 500 tokens/s 所需带宽 | 理论最高速度 |
| --- | --- | --- | --- | --- |
| BF16 | 69.06 GB | 6.647 GB | 3.323 TB/s | 301 t/s |
| 理想 INT8 | 34.53 GB | 3.323 GB | 1.662 TB/s | 602 t/s |
| INT8 G128 | 35.07 GB | 3.375 GB | 1.688 TB/s | 593 t/s |
| INT8 G64 | 35.61 GB | 3.427 GB | 1.714 TB/s | 584 t/s |
| INT8 G32 | 36.69 GB | 3.531 GB | 1.766 TB/s | 566 t/s |
| INT8 G32 + 4 层专家 BF16 | 39.71 GB | 3.626 GB | 1.813 TB/s | 552 t/s |
| INT8 G32 + 4 层专家 BF16 + 50M 敏感参数 BF16 | 39.75 GB | 3.672 GB | 1.836 TB/s | 545 t/s |
| Expert INT8 G32，其余 BF16 | 38.86 GB | 5.703 GB | 2.852 TB/s | 351 t/s |
| 36 层 Expert INT8 G32，其余全部 BF16 | 41.88 GB | 5.798 GB | 2.899 TB/s | 345 t/s |


表中的速度是权重带宽上限，未包含计算依赖、路由等待、Bank 冲突、KV Cache、LoRA 和其他系统开销。

这里产生了一个对我们整个架构都非常重要的洞察。

专家权重保留 BF16，比 Dense 权重保留 BF16 划算得多

Qwen4 每层有 256 个专家，每次只使用 8 个。

因此：

𝑃
e
x
p
e
r
t
=
8
256
=
1
32
P
expert
	​

=
256
8
	​

=
32
1
	​


假设增加 1 GB 高精度权重。


| 增加的权重类型 | ROM 容量增加 | 每 Token 平均读取增加 | 500 t/s 带宽增加 |
| --- | --- | --- | --- |
| Dense 权重 | 1 GB | 1 GB | 500 GB/s |
| 全专家组均匀增加精度 | 1 GB | 31.25 MB | 15.625 GB/s |


相同 ROM 容量的额外投入，带宽代价相差 32 倍。

这对我们的产品设计意义很大。

如果 ROM 容量足够，完全可以优先为高敏感度专家分配更多物理存储空间，同时保持 Dense 路径的紧凑编码。

例如将上述 4 层完整专家从 INT8 G32 升级为 BF16：


| 指标 | 增加量 |
| --- | --- |
| ROM 容量 | 3.02 GB |
| 每 Token 读取量 | 94.37 MB |
| 500 token/s 带宽 | 47.19 GB/s |
| 占 2 TB/s 总带宽 | 2.36% |


增加约 3 GB ROM，就可以将模型最敏感的四层专家恢复为 BF16，额外带宽代价只有约 2.4%。

这与我们讨论 Mask ROM 时提出的容量换能力、容量换冗余的思想完全一致。

十、N-gram 和 KV Cache 也应该使用 8bit 吗？
10.1 N-gram 使用 INT8 非常合适

Unsloth 已经针对 Qwen4 的 20.48B N-gram Embedding 做了独立精度实验。

在保持同一个 UD-Q4_K_XL 主模型的情况下，仅改变 N-gram Table 的存储格式。


| N-gram 格式 | 容量 | 相对 BF16 RMSE | 最终 Mean KLD |
| --- | --- | --- | --- |
| BF16 | 40.96 GB | 0 | 0.0352 |
| Q8_0 | 21.76 GB | 0.0053 | 0.0352 |
| Q5_1 | 15.36 GB | 0.0377 | 0.0358 |
| IQ4_NL | 11.52 GB | 0.0758 | 0.0375 |


在这一实验的报告精度下，Q8_0 和 BF16 的最终 KLD 完全相同。
unsloth.ai

所以我建议：

N-gram Table 使用 Q8_0。
放入独立的 NAND Flash / UFS 存储。
为常用词组设置 SRAM 或 DRAM Cache。
支持 OTA 更新。

Qwen4 的 N-gram 每个 token 只需要查找约 16 行、每行 128 个值。按 Q8_0 编码，原始有效数据只有约 2,176 Bytes/token。即使达到 1,000 token/s，有效数据量也只有约 2.18 MB/s。
ai.satyajit.si

实际工程难点是 Flash 的随机访问延迟、页放大和 IOPS，带宽压力相对很小。

10.2 KV Cache 可以优先验证 INT8

Basalt 的 Qwen4 实验对比了 INT8 KV Cache 和 FP16 KV Cache。


| 数据集 | INT8 相比 FP16 的 KLD 增量 |
| --- | --- |
| Chat | +0.0016 ± 0.0012 |
| Multilingual | +0.0006 ± 0.0015 |


在该实验中，Top-1 的变化也非常小。
GitHub

我建议将动态存储按照下表配置。


| 动态数据 | 精度 | 物理存储 |
| --- | --- | --- |
| KV Cache | INT8 / FP8 | LPDDR |
| QSA Indexer | BF16 或 INT8 | SRAM + LPDDR |
| Gated DeltaNet State | FP32 | SRAM 优先 |
| 当前层激活 | BF16 | SRAM |
| LoRA | BF16 | LPDDR + SRAM |
| N-gram Table | INT8 | Flash + Cache |
| RAG 知识库 | 独立编码 | Flash |


这样可以在保留模型主体高精度的同时，压缩动态存储需求。

十一、我建议最终确定的芯片规格

结合精度、ROM 容量和带宽，我建议同时验证两个产品方案。


| 参数 | 高精度版本 | 极致精度版本 |
| --- | --- | --- |
| Compute Die | 14nm 400 mm² | 14nm 400 mm² |
| ROM Tile | 95 mm² | 95 mm² |
| ROM 堆叠 | 4 × 6 | 4 × 6 |
| 可使用 ROM | 42.15 GB | 42.15 GB |
| 普通 Expert | INT8 G32 | INT8 G32 |
| 敏感 Expert | 4 层 BF16 | 4 层 BF16 |
| Dense | INT8 G32 + 敏感参数 BF16 | BF16 |
| Router | BF16 | BF16 |
| Activation | BF16 | BF16 |
| Accumulator | FP32 | FP32 |
| KV Cache | INT8 | BF16 |
| DeltaNet State | FP32 | FP32 |
| N-gram | INT8 Flash | INT8 Flash / BF16 Flash |
| 主要 ROM 占用 | 约 39.75 GB | 约 41.88 GB |
| 目标持续 ROM 带宽 | 2 TB/s | 3.2–4 TB/s |
| 500 token/s | 有条件实现 | 有条件实现 |
| 1,000 token/s | 需要 MTP 等权重复用技术 | 需要 MTP 等权重复用技术 |


如果目标确定为 500 token/s，我会优先推动第一个方案。

如果希望进一步挑战 1,000 token/s，则需要将 MTP 纳入模型与硬件的联合设计，让一次 ROM 权重读取服务多个候选 token 的验证，并专门优化专家路由的重叠率。

另一个需要同步调整的是功耗模型。此前针对 4bit 计算阵列建立的功耗估算，不能直接套用到 W8A16，需要重新综合混合精度 MAC 和 FP32 累加单元。

十二、我对我们技术路线的最终判断

通过这次调研，我认为我们可以将原来的 ROM First LPU 技术路线进一步升级。

将每一个权重需要多少个 bit、使用什么数据格式、存储在哪一个 ROM Bank、是否保留高精度，以及通过什么计算单元执行，全部纳入模型训练和硬件设计的联合优化过程。

最终可以把问题定义成一个约束优化问题：

min
⁡
𝜃
,
𝑄
,
𝐻
	
𝐷
K
L
(
𝑃
B
F
16
∥
𝑃
𝜃
,
𝑄
,
𝐻
)


s
.
t
.
	
𝐶
R
O
M
≤
42.15
 
G
B


	
𝐵
𝑊
R
O
M
≤
2
 
T
B
/
s


	
𝑇
d
e
c
o
d
e
≤
2
 
m
s
/
t
o
k
e
n


	
𝐴
c
o
m
p
u
t
e
≤
400
 
m
m
2
θ,Q,H
min
	​

s.t.
	​

D
KL
	​

(P
BF16
	​

∥P
θ,Q,H
	​

)
C
ROM
	​

≤42.15 GB
BW
ROM
	​

≤2 TB/s
T
decode
	​

≤2 ms/token
A
compute
	​

≤400 mm
2
	​


这里：

𝜃
θ 是蒸馏和量化感知训练后的模型参数。
𝑄
Q 是每层、每个专家、每个矩阵的量化方案。
𝐻
H 是计算硬件架构、数据布局和 ROM 物理设计。

这才是我认为我们真正应该建立的技术壁垒。

对于具身智能产品，我建议下一阶段设定以下研发验收目标。


| 验收指标 | 研发目标 |
| --- | --- |
| 相对 BF16 的多领域平均 KLD | ≤0.015 |
| Token Top-1 一致率 | ≥97% |
| 通用推理任务平均精度损失 | ≤0.5 个百分点 |
| 多模态任务平均精度损失 | ≤1 个百分点 |
| 机器人闭环任务成功率下降 | ≤1 个百分点 |
| 长任务连续执行稳定性 | 与 BF16 基准接近 |
| 单用户 Decode | ≥500 token/s |


这些是建议设定的研发目标，需要在统一推理引擎和具身智能任务上验证。公开实验已经证明其中部分数值具有可达性，但尚未证明它们可以在我们的芯片上同时实现。

我的最终推荐是以 INT8 G32 W8A16 为基础，叠加敏感专家 BF16 保护、结构化异常值保留、Rotation 和 QAT 蒸馏，建立一套面向 Mask ROM 的专用量化编译器。

对于一家同时具备模型训练能力和硬件设计能力的创业公司，这比简单支持 FP8、INT8、INT4 三种计算格式更有长期价值。每一代模型升级时，都可以在既定的硅面积、ROM 容量和带宽预算下，重新寻找精度最高的模型与硬件组合。

---

## Turn 59

### User *(Msg #118)*

按照这个INT8 W8A16的方案，14nm 400平方毫米的计算底片，4颗95平方毫米的ROM tile stacking 6层，持续2TB/s带宽，重新估算一下整颗芯片的成本、功耗和良率，能否实现500 token/s？

### ChatGPT *(Msg #119)*

Qwen4-35B-A3B W8A16 专用推理芯片工程估算

按照我们目前讨论的技术路线，我重新建立了一个包含 ROM 物理密度、24 颗裸片堆叠、TSV、混合键合、晶圆良率、W8A16 计算功耗、KV Cache 和逐 Token 解码延迟的成本与性能模型。

我的判断是，这颗芯片值得继续推进。14nm 工艺实现接近 BF16 精度的 35B MoE 模型、25W 左右的芯片加内存功耗、500 token/s 的单用户推理速度，已经进入一个具有工程合理性的设计区间。

但持续 2 TB/s 带宽几乎没有性能余量。我会将芯片的设计目标提高到持续 2.2–2.4 TB/s，500 token/s 作为产品验收指标。

我也做了一个交互式计算器，包含 36 个可调参数和 12 个预设情景，可以直接修改晶圆价格、键合良率、ROM 密度、功耗和上下文长度等参数。

一、核心结论
1.1 芯片规格及估算结果

| 指标 | 设计规格 / 估算结果 |
| --- | --- |
| 计算底片工艺 | 14nm FinFET |
| 计算底片面积 | 400 mm² |
| ROM Tile 工艺 | 14nm 3D-METRO 衍生设计 |
| 单颗 ROM Tile 面积 | 95 mm² |
| ROM 堆叠结构 | 4 Stack × 6 High |
| ROM 裸片数量 | 24 颗 |
| 芯片总裸片数量 | 25 颗 |
| 总硅面积 | 2,680 mm² |
| ROM 阵列密度假设 | 258.75 Mbit/mm² |
| ROM 实际净密度估算 | 147.88 Mbit/mm² |
| ROM 有效总容量 | 42.15 GB |
| 实际主权重容量 | 39.75 GB |
| ROM 剩余容量 | 2.39 GB |
| ROM 接口理论带宽 | 3.096 TB/s |
| ROM 设计持续带宽 | 2 TB/s |
| 权重精度 | INT8 G32 + 部分 BF16 |
| 激活精度 | BF16 |
| 累加精度 | FP32 |
| 外部内存 | 8 GB LPDDR5X |
| 芯片封装制造成本 | $514 / ¥3,445 |
| 芯片 + LPDDR 成本 | $628 / ¥4,210 |
| 完整推理模组成本 | 约 ¥5,092 |
| 500 t/s 等效芯片功耗 | 20.6 W |
| 500 t/s 芯片 + LPDDR 功耗 | 23.6 W |
| ROM 单栈组装良率 | 92.72% |
| 合格堆栈最终装配良率 | 92.25% |
| 24 次键合及终测一次通过率 | 68.19% |
| 纯权重带宽理论上限 | 544.6 token/s |
| 32K 上下文基准估算 | 480.8 token/s |
| 32K 优化调度估算 | 500.5 token/s |


这里的制造成本沿用此前讨论的晶圆和封装预算，人民币换算沿用 6.706 的汇率参数。所有芯片性能均为工程模型计算结果。

其中最重要的前提仍然是 14nm 纯 ROM Tile 能够达到约 148 Mbit/mm² 的净密度。清华公开的 3D-METRO 是 28nm、13 层金属工艺下的电路和系统仿真，165.6 Mbit/mm² 是阵列密度。我们提出的 14nm 独立 ROM Tile 需要进一步进行实际版图和测试芯片验证。
aspdac.com

二、芯片架构

这颗芯片与传统 GPU、NPU 有一个根本性的架构差异，即将固定权重和动态状态分别使用专门的存储体系。

14nm Compute Die · 400 mm²
24 颗 14nm Metal ROM Tile · 42.15 GB
四组本地 ROM 读出接口
W8A16 / BF16 计算阵列
SRAM · GDN State ·Activation
QSA / MoE Router / LoRAEngine
Stack 095 mm² × 610.54 GB
Stack 195 mm² × 610.54 GB
Stack 295 mm² × 610.54 GB
Stack 395 mm² × 610.54 GB
8 GB LPDDR5XKV Cache / LoRA
FlashN-gram / RAG / OTA

每个 ROM Stack 独立连接计算底片，不需要在四个 Stack 之间建立直接的数据互联。

每个 Stack 提供：

约 10.54 GB 有效权重容量。
774 GB/s 理论接口带宽。
500 GB/s 目标持续带宽。
6 颗 ROM Tile 的并行读出能力。

计算底片负责专家路由、激活广播、局部计算、跨区域归约和动态存储管理。

三、六层 ROM 能否装下 W8A16 的 Qwen4-35B-A3B？
3.1 模型权重重新拆分

根据 Qwen4 官方配置，模型共有 40 层 Transformer，每层包含 256 个路由专家，每个 Token 激活其中 8 个，同时包含一个共享专家。其注意力部分由 30 层 Gated DeltaNet 和 10 层 QSA 构成。
Qwen/Qwen4-35B-A3B at main
+1

按照我们上一轮确定的高精度方案：


| 模型组成 | 参数量 | 编码 | ROM 占用 |
| --- | --- | --- | --- |
| 36 层普通路由专家 | 28.991B | INT8 G32 | 30.80 GB |
| 4 层敏感路由专家 | 3.221B | BF16 | 6.44 GB |
| 普通常用权重 | 2.267B | INT8 G32 | 2.41 GB |
| Router、Indexer 等敏感参数预算 | 0.050B | BF16 | 0.10 GB |
| 总计 | 34.529B | 混合精度 | 39.75 GB |


INT8 G32 每 32 个 INT8 权重共享一个 FP16 Scale，因此实际平均位宽为：

8
+
16
32
=
8.5
 
b
i
t
8+
32
16
	​

=8.5 bit

这里将 L0、L6、L7、L22 四层专家保留为 BF16，依据是上一轮调查的 Qwen4 高精度量化实验。该实验在这些层发现了较大的激活异常值。我们采用 G32 分组和额外 50M 敏感参数预算的组合，还需要单独验证模型精度。
Hugging Face
+1

另外几个模块单独安排存储。


| 模块 | 容量估算 | 存储位置 |
| --- | --- | --- |
| Token Embedding | 约 0.54 GB，Q8_0 | ROM 余量或 Flash |
| N-gram Embedding | 21.76 GB，Q8_0 | Flash |
| Vision Encoder | 约 0.89 GB，BF16 | ROM 余量或独立存储 |
| MTP | 约 0.9–1.72 GB | 根据产品版本配置 |
| LoRA | 按任务配置 | LPDDR |
| RAG 知识库 | 按应用配置 | Flash |


剩余的 2.39 GB ROM 容量可以同时容纳 BF16 Vision Encoder 和 INT8 Token Embedding，再余下约 0.96 GB。

这对具身智能产品非常有意义，可以让主要视觉编码器也常驻 ROM。

3.2 每颗 ROM Tile 的实际面积分配

继续采用此前的六个有效金属存储平面假设。

这里要区分两个不同的“六层”。

每颗 ROM 裸片内部使用六个有效金属存储平面。
每个物理 Stack 由六颗 ROM 裸片垂直堆叠。

因此，整颗芯片拥有 24 颗 ROM 裸片，合计 144 个有效金属存储平面。


| 单颗 ROM Tile 面积构成 | 面积 | 占比 |
| --- | --- | --- |
| 纯 Metal ROM 阵列 | 60.33 mm² | 63.50% |
| 局部译码、感应放大、MUX | 21.11 mm² | 22.23% |
| 全局控制、时钟、电源布线 | 7.60 mm² | 8.00% |
| TSV 及避让区 | 4.13 mm² | 4.35% |
| 高速读出端口 | 1.63 mm² | 1.71% |
| Bonding Pad | 0.21 mm² | 0.22% |
| 总计 | 95 mm² | 100% |


由此计算实际密度：

𝐷
g
r
o
s
s
=
258.75
×
60.326
95
=
164.31
 
M
b
i
t
/
m
m
2
D
gross
	​

=258.75×
95
60.326
	​

=164.31 Mbit/mm
2

再预留 10% 容量用于纠错、冗余和坏区替换。

𝐷
n
e
t
=
147.88
 
M
b
i
t
/
m
m
2
D
net
	​

=147.88 Mbit/mm
2

最终容量：

𝐶
=
147.88
×
95
×
24
8000
C=
8000
147.88×95×24
	​

𝐶
=
42.15
 
G
B
C=42.15 GB
	​

3.3 这个设计到底有多少余量？

| 实际净 ROM 密度 | 24 颗容量 | 能否容纳 39.75 GB |
| --- | --- | --- |
| 100 Mbit/mm² | 28.50 GB | 否 |
| 120 Mbit/mm² | 34.20 GB | 否 |
| 130 Mbit/mm² | 37.05 GB | 否 |
| 139.49 Mbit/mm² | 39.75 GB | 临界 |
| 145 Mbit/mm² | 41.33 GB | 可以 |
| 147.88 Mbit/mm² | 42.15 GB | 可以 |
| 160 Mbit/mm² | 45.60 GB | 可以 |
| 180 Mbit/mm² | 51.30 GB | 可以 |


因此，我们应该给 ROM IP 团队明确提出 140 Mbit/mm² 的最低净密度要求，150 Mbit/mm² 作为设计目标。

如果有效金属存储平面只能做到五个，其他条件不变，容量会降至 35.12 GB。

这意味着，目前六层物理堆叠设计的容量裕量约为 6%，对实际工艺参数仍然比较敏感。

另一个需要注意的地方是 95 mm² 方形裸片的边长为 9.747 mm。四颗放在 20 × 20 mm 的底片上，中央预留 200 µm 后，每侧外边距只有约 153 µm。封装厂如果要求至少 200 µm 外边距，单颗需要缩小到 94.09 mm²，此时总容量仍有约 41.71 GB，可以满足主权重要求。

四、整颗芯片的制造成本
4.1 基础制造参数

为了与之前 4bit 方案保持可比性，这次不改变晶圆成本基准。


| 制造参数 | 基准假设 |
| --- | --- |
| 晶圆直径 | 300 mm |
| 14nm Compute Wafer | $5,000 |
| 14nm ROM Wafer | $5,000 |
| TSV 额外晶圆加工成本 | $900 |
| Compute Die 良率 | 70% |
| 95 mm² ROM Die 良率 | 82.45% |
| TSV 工序良率 | 98% |
| 单个栈内 Bonding 良率 | 98.5% |
| Stack 到底片 Bonding 良率 | 98.5% |
| 最终封装测试良率 | 98% |
| ROM 裸片测试费 | $0.50 |
| Compute Die 测试费 | $3 |
| 每次栈内 Bonding | $2 |
| 每个完整 Stack 测试费 | $3 |
| 四组 Stack 与底片贴合 | $32 |
| 最终封装及测试 | $36 |


这些价格是用于比较设计方案的预算输入，目前没有取得中芯国际或长电针对这套 24 颗定制 ROM 堆叠结构的正式报价。

4.2 计算底片成本

400 mm² 的计算底片，300 mm 晶圆理论可切割约 137 颗。

考虑 70% 良率：

𝑁
g
o
o
d
=
137
×
0.70
=
95.9
N
good
	​

=137×0.70=95.9

每颗合格计算底片成本：

𝐶
b
a
s
e
=
5000
95.9
+
3
C
base
	​

=
95.9
5000
	​

+3
𝐶
b
a
s
e
=
$
55.14
C
base
	​

=$55.14
	​


约人民币 370 元。

4.3 ROM Tile 成本

95 mm² 的 ROM Tile，每片晶圆可切割约 647 颗。

考虑 82.45% 的裸片良率：

𝑁
g
o
o
d
=
647
×
82.45
%
≈
533
N
good
	​

=647×82.45%≈533

不带贯穿 TSV 的顶部 ROM：

𝐶
t
o
p
=
5000
647
×
0.8245
+
0.5
=
$
9.87
C
top
	​

=
647×0.8245
5000
	​

+0.5=$9.87

需要 TSV 的其他五层 ROM：

𝐶
l
o
w
e
r
=
5900
647
×
0.8245
×
0.98
+
0.5
=
$
11.79
C
lower
	​

=
647×0.8245×0.98
5900
	​

+0.5=$11.79

每个 Stack 由一颗顶部 ROM 和五颗带 TSV 的 ROM 组成。


| 单个六层 Stack | 成本 |
| --- | --- |
| 顶层 ROM × 1 | $9.87 |
| 带 TSV 的 ROM × 5 | $58.93 |
| 五次内部 Bonding | $10.00 |
| Stack 测试 | $3.00 |
| 组装前总成本 | $81.80 |
| Bonding 良率损耗分摊 | $6.42 |
| 合格六层 Stack | $88.22 |


四个合格 Stack：

4
×
88.22
=
$
352.90
4×88.22=$352.90

即约人民币 2,367 元。

4.4 完整封装成本 BOM

| 成本项目 | 美元 | 人民币 | 占比 |
| --- | --- | --- | --- |
| 400 mm² 计算底片 | 55.14 | 370 | 10.7% |
| 24 颗 ROM 裸片及筛选 | 236.95 | 1,589 | 46.1% |
| TSV 加工及额外良率损耗 | 38.26 | 257 | 7.4% |
| 栈内 Bonding 及测试 | 52.00 | 349 | 10.1% |
| ROM 堆叠报废分摊 | 25.68 | 172 | 5.0% |
| 四组 Stack 贴合底片 | 32.00 | 215 | 6.2% |
| 最终封装及测试 | 36.00 | 241 | 7.0% |
| 最终装配报废分摊 | 37.70 | 253 | 7.3% |
| 合格成品芯片 | 513.73 | 3,445 | 100% |
| 外接 8 GB LPDDR5X | 114.00 | 764 | — |
| 芯片 + LPDDR5X | 627.73 | 4,210 | — |
| PCB、Flash、供电、散热、接口等预算 | 124.00 | 832 | — |
| 模组装配损耗 | 7.59 | 51 | — |
| 完整推理模组 | 759.32 | 5,092 | — |


以上未包含首次设计与流片 NRE、Mask Set、模型训练、软件研发、税费及销售利润。

一个非常重要的商业结论

在这个架构中，计算底片只占整颗芯片制造成本的 10.7%，四个合格的 ROM Stack 已经占据约 68.7%。

这与传统 AI 芯片的成本优化重点有很大区别。

我们后续最有价值的降本技术包括：

提高 Metal ROM 的净存储密度。
减少每颗 ROM 晶圆的加工成本。
提高 TSV 和 Bonding 良率。
减少物理堆叠层数。
通过模型架构优化减少需要存储的独立参数。

尤其是第五项，正好对应我们此前讨论的 Looped Transformer 和模型蒸馏路线。

五、24 颗 ROM 堆叠的良率到底如何？

这是整个封装设计最值得深入研究的问题。

5.1 裸片必须采用 Known Good Die

如果完全不进行裸片筛选，直接拿 24 颗 ROM 和一颗计算底片进行堆叠，那么在前述良率假设下：

𝑌
b
l
i
n
d
=
0.70
×
0.8245
24
×
0.98
20
×
0.985
24
×
0.98
Y
blind
	​

=0.70×0.8245
24
×0.98
20
×0.985
24
×0.98

结果只有约：

0.31
%
0.31%
	​


因此必须在堆叠之前完成 ROM 裸片测试和筛选。

SK hynix 对先进混合键合技术的介绍也明确指出，Die-to-Wafer 的优势之一，就是可以选择已经通过测试的 Known Good Die 进行组装，从而改善整体良率。
SK hynix Newsroom

我们的 ROM 还有一个特点，所有权重内容在测试前已经确定，可以使用固定测试向量、BIST、校验码和冗余映射进行筛选。

这为彻底测试权重存储提供了有利条件。

5.2 最合理的生产流程是 Known Good Stack

我认为应该采用以下分级制造过程。

ROM 晶圆制造
Wafer Probe 与冗余修复
合格 ROM Die
六颗 ROM 独立堆叠
六层 Stack 完整测试
Known Good Stack
400 mm² Compute Die 制造
计算底片测试
四个合格 Stack 分别贴合
最终封装
高速与温度测试

每个六层 Stack 有五个内部键合界面。

𝑌
s
t
a
c
k
=
0.985
5
=
92.72
%
Y
stack
	​

=0.985
5
=92.72%

四组已经通过测试的 Stack 再分别贴合计算底片。

𝑌
a
t
t
a
c
h
=
0.985
4
=
94.13
%
Y
attach
	​

=0.985
4
=94.13%

最终封装良率：

𝑌
f
i
n
a
l
=
0.985
4
×
0.98
Y
final
	​

=0.985
4
×0.98
𝑌
f
i
n
a
l
=
92.25
%
Y
final
	​

=92.25%
	​

不同阶段良率汇总

| 制造阶段 | 良率 |
| --- | --- |
| Compute Die 晶圆良率 | 70.00% |
| ROM Die 晶圆良率 | 82.45% |
| 带 TSV 的 ROM Die 综合良率 | 80.80% |
| 单个六层 Stack 组装良率 | 92.72% |
| 四个合格 Stack 贴合良率 | 94.13% |
| 合格 Stack + 底片最终装配及终测 | 92.25% |
| 已筛选裸片的全部 24 个界面及终测一次通过率 | 68.19% |
| 从未筛选 Compute Die 到交付成品折算率 | 64.58% |


这里的 92.25% 和 68.19% 使用不同的投入基准。前者允许先淘汰不合格 Stack，后者要求 24 个界面一次全部成功。

因此，分级测试能够显著减少昂贵计算底片及其他已合格 Stack 的连带报废。

5.3 键合良率的敏感性

保持其他成本参数不变，修改每一个 Bonding 界面的合格概率。


| 单次 Bonding 良率 | 单栈良率 | 全部 24 次键合及终测一次通过率 | 成品芯片成本 |
| --- | --- | --- | --- |
| 97.0% | 85.87% | 47.18% | ¥3,865 |
| 98.5% | 92.72% | 68.19% | ¥3,445 |
| 99.5% | 97.52% | 86.89% | ¥3,197 |


这里已经计入独立 Stack 筛选带来的成本优势。

从供应链谈判的角度看，我会将 98.5% 作为单个完整键合界面的目标良率，99.5% 作为成熟量产目标。

注意这里指的是整个裸片界面通过电气测试的概率。单个铜连接点的可靠性要求会高得多。

六、功耗重新估算

此前的 4bit 方案采用了较低的乘加能耗假设。这次 W8A16 需要重新计算。

尤其是激活使用 BF16，累加使用 FP32，计算单元需要指数处理、对齐、分组缩放和较高精度的累加器。

6.1 计算量

每个 Token 实际参与主矩阵乘法的权重约为：

𝑁
a
c
t
i
v
e
=
2.3168
𝐵
+
32.2123
𝐵
32
N
active
	​

=2.3168B+
32
32.2123B
	​

=
3.3234
𝐵
=3.3234B

500 token/s 对应主要矩阵乘法：

3.3234
𝐵
×
500
=
1.662
 
T
M
A
C
/
s
3.3234B×500=1.662 TMAC/s

加上 QSA、Indexer 和 Gated DeltaNet 更新，以 32K 上下文估算。


| 计算内容 | 每 Token 等效 MAC |
| --- | --- |
| INT8 × BF16 主矩阵 | 3.173B |
| BF16 高精度矩阵 | 0.151B |
| QSA 的 QK 与 AV | 0.168B |
| QSA Indexer | 0.042B |
| Gated DeltaNet 状态更新 | 0.063B |
| 合计 | 3.596B |


500 token/s 所需有效算力：

1.798
 
T
M
A
C
/
s
1.798 TMAC/s
	​


按照一次 MAC 两次运算计：

3.596
 
T
O
P
S
 
e
q
u
i
v
a
l
e
n
t
3.596 TOPS equivalent
	​


这个数字并不高。

假设使用 4,096 个支持混合精度的 MAC 单元：


| 主频 | 理论 MAC 吞吐量 |
| --- | --- |
| 600 MHz | 2.46 TMAC/s |
| 800 MHz | 3.28 TMAC/s |
| 1 GHz | 4.10 TMAC/s |


在 800 MHz 下，达到 500 token/s 所需的平均计算利用率约为 55%。

IBM 在 VLSI 2020 发表的 14nm AI 计算核心，已经实现了 3.0 TFLOPS 的 FP16 峰值算力，以及特定工作点下 1.4 TFLOPS/W 的能效。该芯片使用 DLFloat16，其结果可以作为我们估算数量级的参考。
IBM Research

我认为 400 mm² 的计算底片实现解码所需的算术吞吐量具有充分的设计空间。更需要认真验证的是 SRAM、数据分发、访存并行度和视觉 Prefill 的资源占用。

6.2 ROM 读出功耗

使用以下能耗预算。


| 数据路径 | 单位能耗假设 |
| --- | --- |
| Metal ROM 阵列及外围读出 | 0.290 pJ/bit |
| 最终连接到底片 | 0.050 pJ/bit |
| 每一级额外 TSV 传输 | 0.030 pJ/bit |
| 平均额外垂直传输级数 | 2.5 |
| 总计 | 0.415 pJ/bit |


UCIe-3D 的公开目标包括小于 0.05 pJ/bit 的互连能耗。这可以用作最终垂直互连的技术参照，ROM 阵列本身的读出能耗仍然需要独立验证。
Synopsys

持续 2 TB/s 满带宽：

𝑃
R
O
M
=
2
×
10
12
×
8
×
0.415
×
10
−
12
P
ROM
	​

=2×10
12
×8×0.415×10
−12
𝑃
R
O
M
=
6.64
𝑊
P
ROM
	​

=6.64W
	​


500 token/s 下实际平均权重流量约为 1.836 TB/s。

对应 ROM 动态读出功耗：

𝑃
R
O
M
,
500
=
6.10
𝑊
P
ROM,500
	​

=6.10W

再加 24 颗 ROM Tile 的静态功耗和外围待机：

𝑃
R
O
M
,
t
o
t
a
l
=
6.10
+
1.71
P
ROM,total
	​

=6.10+1.71
7.81
𝑊
7.81W
	​

6.3 W8A16 计算单元功耗

本次采用以下预算参数。


| 计算类型 | 基准能耗假设 |
| --- | --- |
| INT8 × BF16，含分组缩放及累加 | 2.5 pJ/MAC |
| BF16 及其他高精度等效计算 | 4.0 pJ/MAC |


因此：

𝑃
W
8
A
16
=
3.173
×
10
9
×
500
×
2.5
×
10
−
12
P
W8A16
	​

=3.173×10
9
×500×2.5×10
−12
=
3.97
𝑊
=3.97W

高精度及动态计算部分约为 0.85W。

合计：

𝑃
c
o
m
p
u
t
e
=
4.81
𝑊
P
compute
	​

=4.81W
	​

6.4 整颗芯片功耗分解

| 模块 | 500 token/s 等效功耗 |
| --- | --- |
| ROM 动态读出、TSV、Bonding | 6.10 W |
| 24 颗 ROM 静态功耗 | 1.71 W |
| INT8 × BF16 主计算阵列 | 3.97 W |
| BF16、Attention、状态更新 | 0.85 W |
| SRAM、NoC、时钟、控制及底片漏电预算 | 8.00 W |
| 芯片封装合计 | 20.62 W |
| 外接 LPDDR5X | 3.00 W |
| 芯片 + LPDDR | 23.62 W |


如果 ROM 持续跑满 2 TB/s，并将动态部分近似线性外推：

芯片约 21.6 W。
芯片与 LPDDR 约 24.6 W。

再计入 Flash、供电转换损耗以及板级辅助控制器，完整模组可以先按 27–32W 进行设计。

功耗敏感性

| 参数 | 低功耗情景 | 基准情景 | 高功耗情景 |
| --- | --- | --- | --- |
| ROM 全路径能耗 | 0.30 pJ/bit | 0.415 pJ/bit | 0.65 pJ/bit |
| W8A16 计算 | 1.5 pJ/MAC | 2.5 pJ/MAC | 4.5 pJ/MAC |
| 高精度计算 | 2.5 pJ/MAC | 4.0 pJ/MAC | 7.0 pJ/MAC |
| ROM 静态功耗 | 1.2 W | 1.71 W | 2.6 W |
| 底片其他电路 | 6 W | 8 W | 11 W |
| 芯片功耗 | 14.5 W | 20.6 W | 31.8 W |
| 加 LPDDR | 16.5 W | 23.6 W | 36.8 W |


我会将首版芯片的封装散热能力按 40W 级别规划。

因为计算底片上部约 95% 的面积都被六层 ROM 覆盖，平均功率密度虽然不高，局部热点、层间热阻和计算底片的散热路径仍然需要通过封装热仿真确认。

七、能否实现 500 token/s？

这是整个设计中最关键的部分。

7.1 每个 Token 到底需要读取多少权重？
Routed Expert

普通专家使用 INT8 G32，四层高敏感专家保留 BF16。

全部专家总容量是 37.245 GB。

每个 token 只使用其中的 8/256。

𝐵
e
x
p
e
r
t
=
37.245
32
=
1.164
 
G
B
/
t
o
k
e
n
B
expert
	​

=
32
37.245
	​

=1.164 GB/token
Dense、Shared Expert、LM Head 等常用权重
𝐵
c
o
m
m
o
n
=
2.508
 
G
B
/
t
o
k
e
n
B
common
	​

=2.508 GB/token

合计：

𝐵
t
o
k
e
n
=
1.164
+
2.508
B
token
	​

=1.164+2.508
𝐵
t
o
k
e
n
=
3.6724
 
G
B
B
token
	​

=3.6724 GB
	​


持续 2 TB/s 的理论最高速度：

𝑇
𝑃
𝑆
max
⁡
=
2000
3.6724
TPS
max
	​

=
3.6724
2000
	​

544.6
 
t
o
k
e
n
/
s
544.6 token/s
	​


500 token/s 需要的平均权重带宽：

3.6724
×
500
=
1836.2
 
G
B
/
s
3.6724×500=1836.2 GB/s

即：

1.836
 
T
B
/
s
1.836 TB/s
	​


占持续 2 TB/s 的 91.8%。

这里将 2 TB/s 定义成 ROM 忙时能够持续交付的有效载荷带宽，已经扣除了接口编码及常规传输开销。后续还需要计算实际推理过程中因数据依赖产生的等待时间。

7.2 按照 2 毫秒时间预算逐项分析

500 token/s 意味着：

𝑇
t
o
k
e
n
=
1
500
=
2
𝑚
𝑠
T
token
	​

=
500
1
	​

=2ms

ROM 读取时间：

𝑇
R
O
M
=
3.6724
2000
=
1.8362
𝑚
𝑠
T
ROM
	​

=
2000
3.6724
	​

=1.8362ms

剩余时间：

2
−
1.8362
=
0.1638
𝑚
𝑠
2−1.8362=0.1638ms

即只有：

163.8
 
𝜇
𝑠
163.8 μs
	​


这 163.8 微秒需要容纳所有无法与 ROM 读出和矩阵计算并行的操作，包括：

MoE Router 计算与 Top-8 选择。
Attention 数据相关性等待。
KV Cache 读取。
Gated DeltaNet 状态更新。
跨计算区域结果归约。
Softmax 与采样。
N-gram 未命中等待。

因此，500 token/s 的决定因素是全芯片流水调度。

7.3 KV Cache 对速度的真实影响

Qwen4 在这里有明显的架构优势。

vLLM 官方技术报告确认，只有 10 层 QSA 使用随上下文增长的 KV Cache。每层通过索引器选择 512 个四 Token Block，共 2,048 个 Token，再加上当前未完成的 Block。其余 30 层使用固定大小的 Gated DeltaNet 状态。
vLLM Blog

采用 Q8_0 KV Cache，每一步读取约：

10
×
2048
×
2
×
2
×
256
×
1.0625
10×2048×2×2×256×1.0625
=
22.28
 
M
B
/
t
o
k
e
n
=22.28 MB/token

再考虑 QSA Indexer，假设采用 FP8 压缩索引，每四个 token 存储一个 128 维向量。


| 上下文 | KV 读取 | Indexer 读取 | 合计 | 500 t/s 外存带宽 |
| --- | --- | --- | --- | --- |
| 8K | 22.28 MB | 2.62 MB | 24.90 MB | 12.45 GB/s |
| 32K | 22.28 MB | 10.49 MB | 32.77 MB | 16.38 GB/s |
| 64K | 22.28 MB | 20.97 MB | 43.25 MB | 21.63 GB/s |
| 128K | 22.28 MB | 41.94 MB | 64.23 MB | 32.11 GB/s |


采用 128-bit LPDDR5X-8533，理论带宽约为 136.5 GB/s。Micron 的 LPDDR5X 已公开支持 8.533 Gbit/s 数据速率。
micron.com

考虑到稀疏访问、内存控制器效率和读取粒度，基准模型暂时按照有效 80 GB/s 估算。

32K 上下文每步需要的外存访问时间：

𝑇
L
P
D
D
R
=
32.768
𝑀
𝐵
80
𝐺
𝐵
/
𝑠
=
409.6
 
𝜇
𝑠
T
LPDDR
	​

=
80GB/s
32.768MB
	​

=409.6 μs

这已经超过了剩余的 163.8 微秒。

因此需要让大部分 KV 和 Indexer 访问与其他计算及权重读取重叠。

7.4 真实解码速度敏感性

建立一个简化的时间模型：

𝑇
d
e
c
o
d
e
=
max
⁡
(
𝑇
R
O
M
,
𝑇
c
o
m
p
u
t
e
)
+
(
1
−
𝛼
)
𝑇
L
P
D
D
R
+
𝑇
o
t
h
e
r
T
decode
	​

=max(T
ROM
	​

,T
compute
	​

)+(1−α)T
LPDDR
	​

+T
other
	​


其中：

𝛼
α 为外存访问能够被计算和权重读取隐藏的比例。
有效计算能力设为 2.4 TMAC/s。
其他不可重叠的路由、采样、归约等时间预算为 80 µs。

以下结果没有使用 MTP 加速。


| 上下文 | 外存完全串行 | 60% 重叠 | 80% 重叠 |
| --- | --- | --- | --- |
| 8K | 449 t/s | 490 t/s | 505 t/s |
| 32K | 430 t/s | 481 t/s | 500 t/s |
| 128K | 368 t/s | 447 t/s | 482 t/s |


在 32K 上下文下，如果达到 80% 的外存重叠率：


| 时间构成 | 每 Token |
| --- | --- |
| ROM 读出与主计算流水 | 1,836.2 µs |
| 外存访问剩余等待 | 81.9 µs |
| 路由、归约、采样及其他停顿 | 80.0 µs |
| 合计 | 1,998.1 µs |
| 单用户解码速度 | 500.5 token/s |


这个结果非常接近临界值。80% 的重叠率是需要验证的架构目标，每层的访存和路由依赖都会影响最终结果。

因此，持续 2 TB/s 可以把 500 token/s 作为研发目标，但目前还不足以将 500 token/s 当作确定的量产性能。

八、比带宽数字本身更加重要的问题，四个 ROM Stack 如何分配权重？

这里是我重新计算后认为最值得重视的一个技术问题。

假设我们直接把 256 个专家分配到四个 ROM Stack。


| Stack | 存储的专家 |
| --- | --- |
| Stack 0 | Expert 0–63 |
| Stack 1 | Expert 64–127 |
| Stack 2 | Expert 128–191 |
| Stack 3 | Expert 192–255 |


每个 token 随机选择 8 个专家。

理想情况下，每个 Stack 正好提供两个专家。

但实际选择可能是：


| Stack | 被选中的专家数量 |
| --- | --- |
| Stack 0 | 4 |
| Stack 1 | 1 |
| Stack 2 | 2 |
| Stack 3 | 1 |


整个计算就需要等待 Stack 0 完成。

我按照 256 个专家中均匀无放回选择 8 个的组合概率进行了计算。


| 最忙的一个 Stack 需要提供的专家数量 | 概率 |
| --- | --- |
| 2 | 4.03% |
| 3 | 52.41% |
| 4 | 33.45% |
| 5 | 8.65% |
| 6 或更多 | 1.46% |


最忙 Stack 平均需要提供：

𝐸
[
max
⁡
(
𝑁
𝑖
)
]
=
3.512
E[max(N
i
	​

)]=3.512

相比理想情况下的两个专家：

3.512
2
=
1.756
2
3.512
	​

=1.756

这意味着路由专家读取部分的平均延迟将增加约 75.6%。

在这种简化的按层同步模型下，即使 Dense 权重分布完全均匀，也没有其他计算停顿，整体权重读取上限会从：

544.6
 
t
o
k
e
n
/
s
544.6 token/s

下降到：

439.3
 
t
o
k
e
n
/
s
439.3 token/s
	​


这项计算采用均匀随机路由，实际模型需要使用真实路由记录进一步验证。

正确的架构选择

每个专家都应该跨四个 Stack 进行矩阵分片。

例如一个 Expert 的 Gate Projection 权重矩阵为：

𝑊
∈
𝑅
512
×
2048
W∈R
512×2048

可以按照输出维度分为四块：

𝑊
=
[
𝑊
0


𝑊
1


𝑊
2


𝑊
3
]
W=
	​

W
0
	​

W
1
	​

W
2
	​

W
3
	​

	​

	​


每一块大小为：

128
×
2048
128×2048

分别放置在四个不同的 Stack 中。

Router 选中 Expert 137
广播激活 X
Stack 0 · W₀
Stack 1 · W₁
Stack 2 · W₂
Stack 3 · W₃
本地计算 Y₀
本地计算 Y₁
本地计算 Y₂
本地计算 Y₃
结果拼接或归约

这样，无论 Router 选择哪几个专家，都可以使用全部四个 Stack 的带宽。

六个垂直物理层内部也应该采取类似的数据交错策略。

这正是我们所讨论的 Hardware–Kernel–Model Co-design 能够发挥作用的地方。

ROM 的地址映射、矩阵布局、专家组织方式和计算底片的拓扑结构需要在模型编译阶段统一确定。

九、400 mm² 底片应该如何分配 SRAM？

我现在认为，计算底片的 SRAM 容量可能比乘法器峰值算力更加重要。

9.1 Gated DeltaNet 的状态应该常驻 SRAM

30 层 Gated DeltaNet 的 FP32 状态为：

30
×
32
×
128
×
128
×
4
30×32×128×128×4
=
62
,
914
,
560
 
B
y
t
e
s
=62,914,560 Bytes

即：

60
 
M
i
B
60 MiB
	​


这一计算与 Qwen4 配置中的 FP32 状态精度，以及独立的权重文件和运行时分析一致。
Qwen/Qwen4-35B-A3B at main
+1

如果每一步都需要从 LPDDR 读取并写回：

60
𝑀
𝑖
𝐵
×
2
×
500
≈
62.9
𝐺
𝐵
/
𝑠
60MiB×2×500≈62.9GB/s

仅这一项就会消耗大量外存有效带宽。

所以必须优先考虑片上驻留。

9.2 额外使用 10 MiB SRAM 可以改善 500 token/s 的实现条件

对于 32K 上下文，FP8 QSA Indexer 的压缩索引总量约为 10 MiB。

如果将这一部分常驻计算底片：

外部 LPDDR 每 Token 读取量从 32.77 MB 降到 22.28 MB。
访问时间从 409.6 µs 降到约 278.5 µs。
达到 500 token/s 所需的外存重叠率从 79.5% 降到约 69.9%。

在 75% 重叠率下：

𝑇
𝑃
𝑆
≈
503.6
TPS≈503.6

也就是说，增加约 10 MiB 的片上 SRAM，就可以让 2 TB/s 实现 500 token/s 的条件变得更加宽松。

9.3 建议计算底片的 SRAM 分配

| 片上存储用途 | 推荐容量 |
| --- | --- |
| Gated DeltaNet FP32 状态 | 60 MiB |
| 32K QSA Indexer | 10 MiB |
| 激活及中间结果 | 12 MiB |
| 权重预取与双缓冲 | 16 MiB |
| LoRA 工作区 | 8 MiB |
| N-gram Hot Cache | 8 MiB |
| Router、指令及其他缓冲 | 6 MiB |
| 合计 | 120 MiB |


我会按照 128 MiB SRAM 进行首版 Floorplan 探索。

公开的 14nm、16nm SRAM 设计存在约 6.05–14.5 Mbit/mm² 的不同阵列实现，具体取决于端口数、电压和单元结构。作为量级参考，128 MiB 在这一密度范围内对应约 74–177 mm²，实际还需考虑宏排布、ECC 和互联。
IEEE Xplore
+1

一种可供初步综合的面积预算如下。


| 计算底片功能 | 面积预算 |
| --- | --- |
| 128 MiB SRAM 及相关外围 | 150 mm² |
| W8A16 / BF16 MAC 阵列 | 55 mm² |
| ROM 接口、读出控制及数据分发 | 40 mm² |
| MoE、GDN、QSA 专用计算 | 35 mm² |
| NoC、广播及归约 | 35 mm² |
| LPDDR PHY、控制器及 IO | 30 mm² |
| CPU、调度、DMA、系统控制 | 20 mm² |
| 布线、电源、冗余及剩余空间 | 35 mm² |
| 总计 | 400 mm² |


这是一份待综合的面积分配目标。能否放下 128 MiB 及其所需的读写端口，是需要尽早向 Foundry 获取 SRAM Compiler 后确认的关键问题。

十、成本最敏感的因素是什么？
10.1 晶圆价格敏感性

保持计算和 ROM 晶圆采用相同价格，其他参数固定。


| 14nm 晶圆价格 | 成品芯片成本 | 芯片 + LPDDR | 完整模组 |
| --- | --- | --- | --- |
| $4,000 | ¥3,011 | ¥3,775 | ¥4,653 |
| $5,000 | ¥3,445 | ¥4,210 | ¥5,092 |
| $6,000 | ¥3,880 | ¥4,644 | ¥5,531 |
| $7,000 | ¥4,314 | ¥5,079 | ¥5,970 |


每增加 1,000 美元的晶圆成本，整颗芯片制造成本增加约 435 元人民币。

10.2 不同量产成熟度情景

| 参数 | 成熟量产 | 基准 | 初期高成本 |
| --- | --- | --- | --- |
| 晶圆价格 | $4,500 | $5,000 | $6,000 |
| Compute Die 良率 | 80% | 70% | 60% |
| ROM 参考良率，80 mm² | 90% | 85% | 80% |
| 单界面 Bonding 良率 | 99.5% | 98.5% | 97% |
| TSV 晶圆加工费 | $700 | $900 | $1,300 |
| 栈内单次 Bonding | $1.5 | $2 | $4 |
| 合格芯片 | ¥2,584 | ¥3,445 | ¥5,519 |
| 芯片 + LPDDR | ¥3,348 | ¥4,210 | ¥6,283 |
| 完整模组 | ¥4,222 | ¥5,092 | ¥7,187 |


这三个情景包含不同的制造成本和良率组合，计算器中可以直接切换。

如果作为创业公司的 BP 输入，我会使用以下成本目标。


| 产品阶段 | 模组制造成本目标 |
| --- | --- |
| 初期小批量 | ¥7,000–8,000 |
| 正常规模量产 | ¥5,000–5,500 |
| 成熟规模量产 | ¥4,000–4,500 |


还要另行计算每一代 Mask ROM 模型更新带来的掩模成本和出货量摊销。

十一、是否值得将持续带宽提高到 2.4 TB/s？

我认为非常值得。

目前我们设计的 ROM 接口理论带宽已经达到：

24
×
1376
×
0.75
/
8
=
3096
𝐺
𝐵
/
𝑠
24×1376×0.75/8=3096GB/s

即 3.096 TB/s。

这意味着持续 2 TB/s 仅需要实现约 64.6% 的接口有效利用率。


| ROM 持续带宽 | 理论接口利用率 | 权重读取理论上限 | 32K 基准速度估算 |
| --- | --- | --- | --- |
| 1.8 TB/s | 58.1% | 490 t/s | 438 t/s |
| 2.0 TB/s | 64.6% | 545 t/s | 481 t/s |
| 2.15 TB/s | 69.4% | 585 t/s | 512 t/s |
| 2.2 TB/s | 71.1% | 599 t/s | 523 t/s |
| 2.4 TB/s | 77.5% | 654 t/s | 564 t/s |


采用相同的 32K 上下文、60% 外存访问重叠率、80 µs 额外开销和 2.4 TMAC/s 有效计算能力。

这个结果说明，在现有的物理接口位宽下，如果可以通过 ROM Bank 编排、读出流水化和专家分片提高接口利用率，就不一定需要增加 ROM Die 面积或者增加 Stack 数量。

从 2 TB/s 提高到 2.4 TB/s，按照原来的单位读出能耗，满负载 ROM 动态功耗只增加：

0.4
×
10
12
×
8
×
0.415
×
10
−
12
=
1.33
𝑊
0.4×10
12
×8×0.415×10
−12
=1.33W

当然，提高接口利用率可能要求额外的缓冲、控制和内部读出能力，这些增量需要单独综合。

但从成本收益看，这非常值得做。

十二、最终建议的第一代产品规格

如果由我来确定这一代芯片的产品需求，我会将规格定义如下。


| 项目 | 产品目标 |
| --- | --- |
| 目标市场 | 具身智能机器人、物理 AI、自主设备 |
| 模型规模 | 35B MoE，约 3.3B 每 Token 活跃权重 |
| 计算工艺 | 14nm |
| Compute Die | 400 mm² |
| ROM Tile | 95 mm² × 24 |
| ROM Stack | 4 × 6 High |
| 实际 ROM 净密度 | ≥140 Mbit/mm²，目标 150 |
| ROM 可用容量 | 40–42 GB |
| 权重精度 | INT8 G32 + BF16 敏感层 |
| 激活精度 | BF16 |
| 累加精度 | FP32 |
| 片上 SRAM | 128 MiB 设计目标 |
| LPDDR | 8 GB，128-bit LPDDR5X |
| Flash | 64–128 GB |
| ROM 理论接口带宽 | 3.096 TB/s |
| 持续有效 ROM 带宽 | 2.2–2.4 TB/s |
| MAC Array | 4,096 个混合精度 MAC 起步 |
| 单用户 Decode | 500 token/s |
| MTP 优化目标 | 800–1,000 token/s |
| 芯片功耗目标 | 20–25 W |
| 模组功耗目标 | 30–35 W |
| 合格封装成本目标 | ¥3,000–3,500 |
| 完整模组制造成本目标 | ¥4,500–5,500 |


MTP 的 800–1,000 token/s 需要额外验证候选接受率、多个 Token 的专家重叠度和权重复用效率。此次 500 token/s 的计算没有依赖 MTP。

十三、我的总体评价

这次重新计算之后，我对这个项目的技术判断有三个变化。

第一，8bit 版本具有独立的产品价值

此前讨论的 4bit、三层 ROM 方案主要追求极致成本和带宽效率。

六层 ROM 的 W8A16 版本则可以面向对模型能力、长任务可靠性和多模态精度更敏感的机器人市场。


| 指标 | 此前 4bit 版本 | 本次 8bit 高精度版本 |
| --- | --- | --- |
| ROM 堆叠 | 4 × 3 | 4 × 6 |
| ROM 容量 | 20.82 GB | 42.15 GB |
| 封装芯片成本 | ¥2,092 | ¥3,445 |
| 模组成本 | ¥3,725 | ¥5,092 |
| 芯片及内存功耗估算 | 约 20.9 W | 约 23.6 W |
| 权重精度 | 4bit 为主 | 8bit + BF16 |
| 纯权重带宽上限 | 约 1,170 t/s | 约 545 t/s |


两版功耗使用的计算阵列和负载假设不同，这一比较主要反映设计预算。

从 4bit 升级到高精度 8bit，完整模组成本增加约 1,367 元，约 37%。对于高价值的具身智能机器人，如果能够显著提高长任务成功率，这个成本增量具有商业合理性。

第二，整个项目最重要的技术壁垒是权重布局和数据流

实现 3.096 TB/s 的理论接口带宽，只是物理设计的第一步。

真正决定性能的是：

每个专家如何跨 24 颗 ROM 裸片分布。
如何让四个 Stack 始终保持负载均衡。
如何通过 ROM 布局消除 Bank Conflict。
如何使 KV Cache 访问与权重读取重叠。
如何让 Gated DeltaNet 状态常驻 SRAM。
如何针对 ROM 成本重新训练和蒸馏模型。

这些工作恰好位于模型、编译器和芯片架构的交叉地带。

第三，现在最应该尽快验证的是三个数字

| 关键参数 | 需要验证的目标 | 验证方法 |
| --- | --- | --- |
| 14nm Metal ROM 净密度 | ≥140 Mbit/mm² | PDK、ROM Macro 版图与测试片 |
| ROM 读出及垂直传输能耗 | ≤0.5 pJ/bit | SPICE、寄生参数提取、封装仿真 |
| 真实 MoE 单路有效带宽 | ≥2.2 TB/s | FPGA、周期级模拟器、真实 Qwen4 路由回放 |


这三个数字一旦通过验证，整个产品的技术和商业论证就会扎实很多。

我的最终判断是，14nm、400 mm² 计算底片、4 × 6 层 ROM Stack 这个组合，可以作为第一代高精度具身智能推理芯片的架构基线。

目标是以约 3,500 元的封装芯片制造成本、25W 左右的芯片与内存功耗，在机器人本体上运行接近 BF16 精度的 35B 多模态 MoE 模型，实现单用户 500 token/s 的持续推理。

在这个基础上，我们甚至可以把 4bit 三层版本和 8bit 六层版本规划成共享计算底片、共享软件及模型编译体系的两个产品系列，从而提高计算底片的研发投入回报，并通过更新 ROM Mask 持续迭代后续出厂产品的模型能力。

Qwen4_W8A16_14nm_6H_2TBs_CN.html

---

## Turn 60

### User *(Msg #120)*

如果把持续带宽提高到2.4TB/s，考虑ROM读出电路、TSV和bonding的面积开销，4颗95平方毫米的ROM tile stacking 6层还能放下这个W8A16模型吗？重新估算一下成本和功耗

### ChatGPT *(Msg #121)*

Qwen4 W8A16 推理芯片重新估算：持续 2.4 TB/s、14nm、4 × 6 层 ROM

结论是可以放下，但 ROM 容量已经非常接近设计边界。

这次我对上一版模型做了两项重要修正。第一，重新计算提高带宽所需要的 ROM Bank、Sense Amplifier、读出端口和局部译码电路面积。第二，将六层垂直互连涉及的 TSV 避让区和 Bonding Pad 分开计算，采用较保守的面积分配。

按照每颗 ROM Tile 提供 1,600 bit 数据接口、0.75 Gbit/s 单线速率的设计，最终结果如下。


| 核心指标 | 上一版 2 TB/s | 新版 2.4 TB/s |
| --- | --- | --- |
| Compute Die | 400 mm² | 400 mm² |
| ROM Tile | 95 mm² × 24 | 95 mm² × 24 |
| 单颗 ROM Tile 数据位宽 | 1,376 bit | 1,600 bit |
| 单颗 ROM Tile 读出端口 | 65 | 75 |
| 理论接口带宽 | 3.096 TB/s | 3.600 TB/s |
| 持续有效带宽目标 | 2 TB/s | 2.4 TB/s |
| ROM 实际净密度估算 | 147.88 Mbit/mm² | 141.15 Mbit/mm² |
| ROM 有效容量 | 42.15 GB | 40.23 GB |
| W8A16 主权重容量 | 39.75 GB | 39.75 GB |
| ROM 剩余容量 | 2.39 GB | 0.47 GB |
| 合格芯片制造成本 | ¥3,445 | ¥3,560 |
| 芯片 + 8GB LPDDR5X | ¥4,210 | ¥4,324 |
| 完整推理模组成本 | ¥5,092 | ¥5,208 |
| 500 token/s 芯片功耗 | 20.62 W | 21.01 W |
| 500 token/s 芯片加内存 | 23.62 W | 24.01 W |
| 满带宽压力下芯片功耗 | 21.59 W | 24.36 W |
| 纯权重带宽理论上限 | 545 t/s | 654 t/s |
| 32K 上下文单路推理估算 | 481 t/s | 564 t/s |


提高 20% 的持续带宽，预计只增加约 115 元芯片制造成本，在相同 500 token/s 负载下只增加约 0.4W 功耗。这个设计调整非常值得。

容量变化包含了对上一版面积模型的修正，并非全部由带宽增加造成。

我重新制作了交互式计算器，包含 41 个可调整参数、12 个设计情景，可以直接修改 TSV Pitch、Bonding Pitch、单线速率、读出端口、ROM 密度和晶圆价格，观察容量是否足够。

一、2.4 TB/s 到底需要多大的物理接口？

首先将整颗芯片的带宽要求分解到每个 Stack 和每颗 ROM Tile。


| 单元 | 数量 | 持续带宽要求 |
| --- | --- | --- |
| 完整芯片 | 1 | 2,400 GB/s |
| 单个 ROM Stack | 4 | 600 GB/s |
| 单颗 ROM Tile | 24 | 100 GB/s |


这里有一个非常重要的架构选择。

六层 ROM 需要能够同时读出数据，每层拥有独立的垂直数据通道，计算底片能够并行接收六层的数据。

不能让六颗 ROM Tile 共用一套只有单层带宽的 TSV 总线。

1.1 每颗 ROM Tile 需要多少根数据线？

假设：

每根数据线速率 0.75 Gbit/s。
实际有效带宽利用率为 70%。
24 颗 ROM Tile 并行工作。

则每颗 ROM Tile 所需的数据线数量为：

𝑁
d
a
t
a
=
2400
×
8
24
×
0.75
×
0.7
N
data
	​

=
24×0.75×0.7
2400×8
	​

=
1523.8
=1523.8

按照 32 bit 对齐，最少需要 1,536 根数据线。

我倾向采用 1,600 bit 的设计，留出一定余量。


| 参数 | 设计值 |
| --- | --- |
| 单颗 ROM 数据线 | 1,600 |
| 单线速率 | 750 Mbit/s |
| 单颗理论带宽 | 150 GB/s |
| 单颗目标持续带宽 | 100 GB/s |
| 单 Stack 数据线 | 9,600 |
| 单 Stack 理论带宽 | 900 GB/s |
| 4 Stack 总数据线 | 38,400 |
| 整芯片理论带宽 | 3.6 TB/s |
| 70% 利用率下有效带宽 | 2.52 TB/s |
| 达到 2.4 TB/s 所需利用率 | 66.67% |


如果只增加原来 1,376 bit 接口的利用率，也有机会达到 2.4 TB/s，但是需要达到 77.52% 的持续利用率。

对于存在随机专家路由、Bank Conflict 和跨层访问调度的 MoE 模型，我更倾向于多配置一些物理数据线。

二、重新计算 TSV 和 Bonding 面积
2.1 六层 ROM 的 TSV 分布

每颗 ROM Tile 独立向下传输 1,600 bit 数据。

那么从最上层到最下层，穿过每一层的 TSV 数量逐渐增加。


| ROM 层 | 本层数据线 | 上层穿越数据线 | 向下一层输出的数据线 |
| --- | --- | --- | --- |
| 第六层，最顶部 | 1,600 | 0 | 1,600 |
| 第五层 | 1,600 | 1,600 | 3,200 |
| 第四层 | 1,600 | 3,200 | 4,800 |
| 第三层 | 1,600 | 4,800 | 6,400 |
| 第二层 | 1,600 | 6,400 | 8,000 |
| 第一层，最靠近底片 | 1,600 | 8,000 | 9,600 |


因此最底部的一颗 ROM Tile，需要容纳 8,000 根来自上层的贯穿数据 TSV。

再考虑时钟、电源、地线、控制、备用通道等，按照 1.5 倍估算：

𝑁
T
S
V
,
m
a
x
=
8000
×
1.5
=
12000
N
TSV,max
	​

=8000×1.5=12000

假设 TSV 包含 Keep-Out Zone 后的等效 Pitch 为 20 µm。

𝐴
T
S
V
=
12000
×
(
20
𝜇
𝑚
)
2
A
TSV
	​

=12000×(20μm)
2
𝐴
T
S
V
=
4.80
 
𝑚
𝑚
2
A
TSV
	​

=4.80 mm
2
	​


占单颗 95 mm² ROM Tile 的约 5.05%。

2.2 Bonding Pad 面积

采用 10 µm 的 Hybrid Bonding Pitch。

最底层需要向计算底片交付全部六层的数据。

𝑁
p
a
d
=
1600
×
6
×
1.5
=
14400
N
pad
	​

=1600×6×1.5=14400

对应面积：

𝐴
b
o
n
d
=
14400
×
(
10
𝜇
𝑚
)
2
A
bond
	​

=14400×(10μm)
2
𝐴
b
o
n
d
=
1.44
 
𝑚
𝑚
2
A
bond
	​

=1.44 mm
2
	​


四个 ROM Stack 在计算底片上总共需要：

4
×
1.44
=
5.76
 
𝑚
𝑚
2
4×1.44=5.76 mm
2

仅占计算底片面积的 1.44%，尚需另外考虑接收电路、扇出布线及电源网络。

公开的 UCIe-3D 设计目标已经涉及 9 µm Pitch、4 TB/s/mm² 的互连带宽密度，以及低于 0.05 pJ/bit 的互连能耗目标。因此从纯粹的键合连接密度看，我们的带宽需求具有较大的设计空间。
Synopsys

这里修正了上一版的一个假设

上一版将穿越上层的 Bonding Pad 视为可以与 TSV 避让区充分共用，只独立计入本层数据的焊盘面积。

这次我采用更保守的计算方法，将六组焊盘的面积全部单独扣除。

实际设计如果允许 TSV Landing Pad、键合焊盘和避让区域共享投影面积，则可以释放更多 ROM 容量。

三、真正影响 ROM 密度的是读出电路

相比 TSV 和 Bonding，我更关注提高带宽后 Sense Amplifier、译码器、Column MUX 和局部数据通路所需要的额外面积。

这是从清华 3D-METRO 衍生出独立纯 ROM Tile 时需要解决的核心技术问题。

3.1 ROM 读出端口数量

假设每一个局部 ROM 读出端口：

每次读取 128 bit。
读出周期为 8 ns。
独立端口的面积预算为 0.025 mm²。

那么单个端口的带宽为：

𝐵
p
o
r
t
=
128
8
×
10
−
9
=
16
 
𝐺
𝑏
𝑖
𝑡
/
𝑠
B
port
	​

=
8×10
−9
128
	​

=16 Gbit/s

即：

𝐵
p
o
r
t
=
2
 
𝐺
𝐵
/
𝑠
B
port
	​

=2 GB/s

为了支持单颗 ROM Tile 的 150 GB/s 峰值带宽：

𝑁
p
o
r
t
=
150
2
=
75
N
port
	​

=
2
150
	​

=75

对应面积：

𝐴
p
o
r
t
=
75
×
0.025
A
port
	​

=75×0.025
𝐴
p
o
r
t
=
1.875
 
𝑚
𝑚
2
A
port
	​

=1.875 mm
2
	​


与之前的 65 个端口相比，增加了 10 个读出端口。

直接增加的面积只有 0.25 mm²。

不过，增加并行读出端口还会要求更多的局部 Bank、局部译码器和感应放大器。

3.2 局部外围电路面积

此前我们采用的局部外围面积模型是：

𝐴
m
a
c
r
o
=
1.35
×
𝐴
a
r
r
a
y
A
macro
	​

=1.35×A
array
	​


即每 1 mm² 的纯 ROM 阵列需要额外 0.35 mm² 的局部外围电路。

现在增加读出并行度，假设局部外围电路中有 50% 需要随着端口数量同步扩张，另外 50% 主要与存储容量相关。

新的面积系数为：

𝑘
n
e
w
=
1
+
0.35
[
1
+
0.5
(
75
65
−
1
)
]
k
new
	​

=1+0.35[1+0.5(
65
75
	​

−1)]
𝑘
n
e
w
=
1.3769
k
new
	​

=1.3769
	​


这个 50% 是本次工程敏感性分析的基准假设。实际结果取决于 ROM Macro 的组织方式，尤其是 Sense Amplifier 复用程度和 Bank 的物理布局。

四、95 mm² ROM Tile 最终能放下多少权重？
4.1 完整面积预算

| 面积组成 | 原 2 TB/s 设计 | 新 2.4 TB/s 设计 | 新设计占比 |
| --- | --- | --- | --- |
| 纯 Metal ROM 存储阵列 | 60.326 mm² | 57.581 mm² | 60.61% |
| Sense Amp、Decoder、局部 MUX 等 | 21.114 mm² | 21.704 mm² | 22.85% |
| 全局控制、布线、电源网络 | 7.600 mm² | 7.600 mm² | 8.00% |
| 独立高速读出端口 | 1.625 mm² | 1.875 mm² | 1.97% |
| TSV 及 Keep-Out Zone | 4.128 mm² | 4.800 mm² | 5.05% |
| Bonding Pad 独占面积 | 0.206 mm² | 1.440 mm² | 1.52% |
| 合计 | 95 mm² | 95 mm² | 100% |


因此，纯 ROM 阵列面积为：

𝐴
a
r
r
a
y
=
95
−
7.6
−
1.875
−
4.8
−
1.44
1.3769
A
array
	​

=
1.3769
95−7.6−1.875−4.8−1.44
	​

𝐴
a
r
r
a
y
=
57.581
 
𝑚
𝑚
2
A
array
	​

=57.581 mm
2
	​

4.2 实际净密度

继续使用此前从清华 3D-METRO 外推的工艺假设。

清华 ASP-DAC 2025 论文报告了 28nm、13 层金属工艺下的仿真结果，阵列密度达到 165.6 Mbit/mm²。我们沿用此前 72 nm 等效金属间距和六个有效金属存储平面的假设，将 14nm 阵列密度外推为 258.75 Mbit/mm²。
aspdac.com

计入全部外围电路之后：

𝐷
g
r
o
s
s
=
258.75
×
57.581
95
D
gross
	​

=258.75×
95
57.581
	​

=
156.83
 
𝑀
𝑏
𝑖
𝑡
/
𝑚
𝑚
2
=156.83 Mbit/mm
2

保留 10% 的 ECC、坏区替换和容量冗余：

𝐷
n
e
t
=
156.83
×
0.9
D
net
	​

=156.83×0.9
𝐷
n
e
t
=
141.15
 
𝑀
𝑏
𝑖
𝑡
/
𝑚
𝑚
2
D
net
	​

=141.15 Mbit/mm
2
	​


最终得到：


| 存储层级 | 有效容量 |
| --- | --- |
| 单颗 95 mm² ROM Tile | 1.676 GB |
| 单个六层 Stack | 10.057 GB |
| 四个六层 Stack | 40.228 GB |

4.3 与 W8A16 模型的容量匹配

继续使用我们确定的混合精度架构。


| 模型组件 | 编码 | 需要容量 |
| --- | --- | --- |
| 36 层普通路由专家 | INT8 G32 | 30.804 GB |
| 4 层敏感路由专家 | BF16 | 6.442 GB |
| 普通常用权重 | INT8 G32 | 2.408 GB |
| 敏感常用权重 | BF16 | 0.100 GB |
| 主推理权重合计 |  | 39.754 GB |
| ROM 实际容量 |  | 40.228 GB |
| 剩余容量 |  | 0.474 GB |


已经包含 INT8 的 Scale 开销，并且在计算 ROM 有效容量前已经扣除了 10% 的存储冗余。

因此，在这组假设下，六层 ROM 可以放下完整的主推理权重，容量利用率为 98.82%。

但要注意，这里的主推理权重不包含 N-gram、输入 Token Embedding、Vision Encoder 和 MTP。


| 额外模型组件 | 所需容量 | 能否直接加入剩余 ROM |
| --- | --- | --- |
| INT8 Token Embedding | 约 0.54 GB | 否 |
| BF16 Vision Encoder | 约 0.89 GB | 否 |
| INT8 MTP | 约 0.9 GB | 否 |
| INT8 N-gram Table | 约 21.76 GB | 否 |


因此第一版产品需要继续将上述组件安排在 Flash、LPDDR 或独立存储区域。

五、还有没有比增加到 1,600 bit 更好的方案？

有。重新计算后，我认为值得同时验证以下四种实现方式。

5.1 提高接口利用率、加宽接口和提高单线速率

以下采用相同的保守 Bonding 面积模型，均按不同设计对应的读出端口数量调整局部外围面积。


| 方案 | 单颗位宽 | 单线速率 | 读出端口 | 峰值带宽 | 达到 2.4 TB/s 所需利用率 | ROM 净容量 |
| --- | --- | --- | --- | --- | --- | --- |
| A. 原接口优化调度 | 1,376 bit | 750 Mbps | 65 | 3.096 TB/s | 77.52% | 41.61 GB |
| B. 窄接口提高速率 | 1,376 bit | 875 Mbps | 76 | 3.612 TB/s | 66.45% | 40.58 GB |
| C. 中等位宽 | 1,536 bit | 750 Mbps | 72 | 3.456 TB/s | 69.44% | 40.63 GB |
| D. 推荐基准方案 | 1,600 bit | 750 Mbps | 75 | 3.600 TB/s | 66.67% | 40.23 GB |
| E. 更宽接口 | 1,664 bit | 750 Mbps | 78 | 3.744 TB/s | 64.10% | 39.83 GB |
| F. 超宽接口 | 1,792 bit | 750 Mbps | 84 | 4.032 TB/s | 59.52% | 39.05 GB |


从这个表可以看到，1,600 bit 已经比较接近容量和带宽的平衡点。

如果继续加宽到 1,792 bit，在保守布局假设下，就无法装下现有的 W8A16 模型了。

我会将以下两种方案同时交给物理设计团队验证。

1,536 bit × 750 Mbps，对 ROM 容量更友好。
1,600 bit × 750 Mbps，对实际持续带宽更有利。

同时保留 1,376 bit × 875 Mbps 的接口提速方案。如果六层垂直互连在该速率下能维持良好的信号完整性和低功耗，这个方案也有吸引力。

5.2 如果 TSV 和 Bonding Pad 可以共用面积

此前最保守的估算中，TSV 和 Bonding Pad 分别占用：

4.80
+
1.44
=
6.24
 
𝑚
𝑚
2
4.80+1.44=6.24 mm
2

如果实际封装设计中，穿越上层信号的 Bonding Pad 可以布置在 TSV 对应的投影区域，只需要额外计算本层自己的数据焊盘。

则独占 Bonding 面积下降至：

1600
×
1.5
×
10
2
/
10
6
=
0.24
 
𝑚
𝑚
2
1600×1.5×10
2
/10
6
=0.24 mm
2

可以节省 1.20 mm²。

在相同的局部外围扩张假设下，ROM 容量就可以提高到：

40.84
𝐺
𝐵
40.84GB
	​


不同布局假设的结果汇总如下。


| ROM 读出与垂直互连设计 | 有效容量 | 模型装载余量 |
| --- | --- | --- |
| TSV 与 Pad 共享，局部外围系数不变 | 41.65 GB | +1.90 GB |
| TSV 与 Pad 共享，50% 局部外围扩张 | 40.84 GB | +1.08 GB |
| TSV 与 Pad 独立，50% 局部外围扩张 | 40.23 GB | +0.47 GB |
| TSV 与 Pad 独立，全部局部外围同步扩张 | 39.46 GB | −0.30 GB |


这说明 ROM Macro 的局部读出电路设计具有决定性影响。尤其是提高 Bank 并行度时，能否继续复用部分 Sense Amplifier 和译码资源，直接关系到六层方案能否成立。

六、重新估算整颗芯片制造成本

带宽提高之后，有一个对成本非常有利的因素。

计算底片面积、ROM Tile 面积、ROM Tile 数量以及物理键合次数都没有发生变化。

因此晶圆采购成本基本保持不变，增加的成本主要来自：

更多 TSV 及垂直互连。
更复杂的读出和测试。
更高连接密度带来的潜在良率损失。
可能增加的封装加工费。

IMAPS 对 Face-to-Back 3D 封装的成本分析也将 TSV 制造、混合键合金属化及键合加工列为主要成本来源。
IMAPS 3D InCites Content Platform

6.1 制造成本假设

继续沿用上一次的晶圆价格和基本加工成本。


| 制造参数 | 2 TB/s | 2.4 TB/s 基准 |
| --- | --- | --- |
| 14nm Compute Wafer | $5,000 | $5,000 |
| 14nm ROM Wafer | $5,000 | $5,000 |
| 计算底片晶圆良率 | 70% | 70% |
| ROM 裸片晶圆良率 | 82.45% | 82.45% |
| TSV 额外晶圆加工费 | $900 | $1,047 |
| TSV 工序良率 | 98.00% | 97.68% |
| 单次 Bonding 良率 | 98.50% | 98.26% |
| 栈内单次 Bonding | $2 | $2 |
| 单栈测试 | $3 | $3 |
| 四栈贴合底片 | $32 | $32 |
| 最终封装测试 | $36 | $36 |


本次采用的互连数量增加比例为：

𝜆
=
1600
1376
=
1.1628
λ=
1376
1600
	​

=1.1628

在假设互连失效风险随连接数量增长的情况下：

𝑌
n
e
w
=
𝑌
o
l
d
𝜆
Y
new
	​

=Y
old
λ
	​


这一方法用于估计新增互连带来的良率敏感性。真实 TSV 加工费用和键合良率还会受到设备、工艺步骤、缺陷相关性和冗余设计的影响。

6.2 良率变化

| 良率指标 | 原 2 TB/s | 新 2.4 TB/s |
| --- | --- | --- |
| 单个键合界面 | 98.50% | 98.26% |
| 单个六层 ROM Stack | 92.72% | 91.59% |
| 四个合格 Stack 贴合底片及终测 | 92.25% | 91.35% |
| 24 次键合及终测一次通过率 | 68.19% | 64.28% |


仍然采用 Known Good Die 和 Known Good Stack 的分阶段测试方式。

由于每个六层 Stack 可以先独立完成测试，再安装到计算底片，所以互连数量增加对最终成品制造成本的影响仍然可控。

6.3 制造成本结果

我分别计算了四个场景。


| 成本假设 | 成品芯片 | 加 8 GB LPDDR | 完整推理模组 |
| --- | --- | --- | --- |
| 制造价格和良率完全不变 | ¥3,445 | ¥4,210 | ¥5,092 |
| 仅考虑连接数量增加导致的良率变化 | ¥3,515 | ¥4,279 | ¥5,162 |
| 同时增加 TSV 加工成本 | ¥3,560 | ¥4,324 | ¥5,208 |
| TSV、Bonding 和贴合加工费全部按位宽增加 | ¥3,650 | ¥4,415 | ¥5,299 |


因此，在相同晶圆、封装基础价格及汇率假设下，我认为可以采用以下产品成本预算。


| 产品层级 | 制造成本预算 |
| --- | --- |
| 单颗封装芯片 | ¥3,500–3,700 |
| 芯片 + 8 GB LPDDR5X | ¥4,300–4,500 |
| 完整推理模组 | ¥5,200–5,400 |


这里沿用 8GB LPDDR5X 为 $114、其余模组器件和板级加工预算为 $124、汇率为 6.706 的假设。不包括首次流片 NRE、ROM Mask 版本费用、模型训练和销售利润。

从制造成本角度，2.4 TB/s 明显值得选择。 在维持六层堆叠的前提下，20% 的持续带宽提升只带来约 3.3% 的基准芯片成本增量。

七、重新估算功耗

提高持续带宽之后，需要区分两个不同的工作状态。

芯片仍然以 500 token/s 运行。
芯片充分利用新增带宽，提高实际推理速度。

第一种状态每秒需要传输的权重数量基本不变。第二种状态计算单元和 ROM 的活动率都会提高。

7.1 ROM 动态读出功耗

继续使用此前的能耗模型。


| 数据路径 | 单位能耗预算 |
| --- | --- |
| ROM 阵列、Sense Amp 和外围读出 | 0.290 pJ/bit |
| 最终垂直互连到底片 | 0.050 pJ/bit |
| 平均 2.5 级额外 TSV 传输 | 0.075 pJ/bit |
| 全路径能耗 | 0.415 pJ/bit |


当 ROM 持续跑满 2.4 TB/s：

𝑃
R
O
M
=
2.4
×
10
12
×
8
×
0.415
×
10
−
12
P
ROM
	​

=2.4×10
12
×8×0.415×10
−12
𝑃
R
O
M
=
7.968
𝑊
P
ROM
	​

=7.968W
	​


与 2 TB/s 相比：

7.968
−
6.64
=
1.328
𝑊
7.968−6.64=1.328W

即使持续跑满，ROM 数据传输本身也只增加约 1.33W。

这一结论依赖于 0.415 pJ/bit 的设计预算，特别是尚未实测的 Metal ROM 读出电路能耗。

7.2 增加读出端口和数据线的固定功耗

此前 ROM 待机及底片其他电路功耗为：

1.71
+
8
=
9.71
𝑊
1.71+8=9.71W

其中包括：

ROM 静态漏电。
SRAM。
NoC。
Clock Tree。
ROM 接口控制器。
PHY。
调度及控制逻辑。

假设其中 25% 的功耗随着接口规模扩大而增加。

Δ
𝑃
f
i
x
e
d
=
9.71
×
25
%
×
(
1600
1376
−
1
)
ΔP
fixed
	​

=9.71×25%×(
1376
1600
	​

−1)
Δ
𝑃
f
i
x
e
d
=
0.395
𝑊
ΔP
fixed
	​

=0.395W
	​


因此新的固定功耗预算约为 10.11W。

7.3 不同推理速度对应的实际功耗

W8A16 混合精度模型每 Token 需要读取：

3.6724
𝐺
𝐵
3.6724GB

根据实际推理吞吐量计算平均 ROM 流量及功耗。


| 模块 | 500 t/s | 约 564 t/s | 满带宽压力外推 |
| --- | --- | --- | --- |
| 平均 ROM 数据流量 | 1.836 TB/s | 2.070 TB/s | 2.400 TB/s |
| ROM 动态读出 | 6.10 W | 6.87 W | 7.97 W |
| 混合精度计算阵列及动态计算 | 4.81 W | 5.43 W | 6.29 W |
| ROM 待机、底片 SRAM、NoC、控制等 | 10.11 W | 10.11 W | 10.11 W |
| 芯片总功耗 | 21.01 W | 22.40 W | 24.36 W |
| LPDDR5X 功耗预算 | 3.00 W | 3.00 W | 3.00 W |
| 芯片加外部内存 | 24.01 W | 25.40 W | 27.36 W |


满带宽压力行把计算活动率按带宽同比外推，用于功耗预算，不代表程序实际可以实现 654 token/s。

考虑板级辅助器件、Flash、供电转换损耗后，我会将完整模组功耗设定在：

30
−
35
𝑊
30−35W
	​


建议物理封装和散热系统按照 40W 以上的持续散热能力进行设计。

7.4 如果 ROM 实际读出能耗比预期更高呢？

这是功耗方面最重要的敏感性。


| 实际 ROM 全路径能耗 | 2.4 TB/s ROM 动态功耗 | 满带宽芯片功耗 | 加 LPDDR |
| --- | --- | --- | --- |
| 0.30 pJ/bit | 5.76 W | 22.16 W | 25.16 W |
| 0.415 pJ/bit | 7.97 W | 24.36 W | 27.36 W |
| 0.50 pJ/bit | 9.60 W | 26.00 W | 29.00 W |
| 0.65 pJ/bit | 12.48 W | 28.88 W | 31.88 W |
| 0.80 pJ/bit | 15.36 W | 31.76 W | 34.76 W |
| 1.00 pJ/bit | 19.20 W | 35.60 W | 38.60 W |


其他功耗参数保持不变。

因此我会向 ROM IP 设计团队提出一个清晰的技术指标。

从 ROM Bit Cell 读出，到数据送达计算底片，全路径能耗目标控制在 0.5 pJ/bit 以内。

八、2.4 TB/s 是否可以稳定实现 500 token/s？

与 2 TB/s 相比，性能预算已经宽松很多。

8.1 每 Token 的数据量

| 权重类型 | 每 Token 读取量 |
| --- | --- |
| 36 层 INT8 G32 Routed Expert 及四层 BF16 Expert | 1.164 GB |
| Dense、Shared Expert、LM Head 等 | 2.508 GB |
| 总计 | 3.672 GB |


Qwen4 每层 256 个路由专家只激活 8 个，同时包含 30 层固定状态的 Gated DeltaNet 和 10 层稀疏注意力。以上带宽估算使用实际参与矩阵计算的约 3.32B 参数，并计入混合精度和 Scale 开销。
vLLM Blog
+2

8.2 权重读取时间
𝑇
R
O
M
=
3.6724
2400
T
ROM
	​

=
2400
3.6724
	​

𝑇
R
O
M
=
1.530
𝑚
𝑠
T
ROM
	​

=1.530ms
	​


500 token/s 要求每个 Token 不超过 2ms。

因此剩余时间：

2
−
1.530
=
0.470
𝑚
𝑠
2−1.530=0.470ms

| 指标 | 2 TB/s | 2.4 TB/s |
| --- | --- | --- |
| 权重读取时间 | 1,836 µs | 1,530 µs |
| 500 t/s 剩余时间 | 164 µs | 470 µs |
| 所需平均有效带宽占比 | 91.8% | 76.5% |
| 非权重操作可用时间 | 1× | 2.87× |


持续带宽只提高了 20%，但给其他计算和数据依赖留下的时间增加到了原来的 2.87 倍。

这对于真实的 MoE 推理系统尤其重要。

8.3 32K 上下文下的逐 Token 时间预算

继续采用以下架构。

128 MiB 片上 SRAM 设计目标。
60 MiB FP32 Gated DeltaNet State 常驻 SRAM。
KV Cache 采用 INT8 G32。
QSA Indexer 采用 FP8。
LPDDR5X 有效读取带宽 80 GB/s。
计算阵列有效吞吐量 2.4 TMAC/s。
外存延迟可重叠比例 60%。
其他不可重叠的采样、路由和调度时间 80 µs。

| 操作 | 原始耗时 | 实际关键路径耗时 |
| --- | --- | --- |
| ROM 权重读出 | 1,530 µs | 1,530 µs |
| W8A16 及其他矩阵计算 | 1,498 µs | 与主权重读出重叠 |
| KV Cache 和 Indexer | 410 µs | 164 µs |
| Router、归约、采样及其他 | 80 µs | 80 µs |
| 合计 |  | 1,774 µs |


因此：

𝑇
𝑃
𝑆
=
10
6
1774
TPS=
1774
10
6
	​

𝑇
𝑃
𝑆
=
563.7
TPS=563.7
	​

8.4 不同上下文长度的性能

| 上下文 | 2 TB/s 基准 | 2.4 TB/s 基准 | 性能提升 |
| --- | --- | --- | --- |
| 8K | 490 t/s | 576 t/s | 17.6% |
| 32K | 481 t/s | 564 t/s | 17.3% |
| 128K | 447 t/s | 512 t/s | 14.6% |


以上均为 Batch Size = 1 的单路稳态解码，未启用 MTP，不包括连续视觉 Prefill 和额外 LoRA 流量。

即使在 32K 上下文下，外部 LPDDR 访问完全无法隐藏，模型估算仍有约 495 token/s。

不过还有一个关键约束。计算阵列必须能够达到所假设的有效吞吐量。若实际只有 2.0 TMAC/s，在相同 32K 参数下就会下降到约 490 token/s。

因此我会把计算底片的有效持续算力设计目标提高到至少 2.5–3.0 TMAC/s，并且继续要求每个专家跨四个 Stack 均匀分片。

九、六层 ROM 方案现在最危险的三个参数

重新计算后，我认为整个设计最大的风险已经从持续带宽转向实际 ROM 密度以及封装物理约束。

9.1 TSV Pitch

其他参数保持不变。


| TSV 等效 Pitch | 六层 ROM 容量 | 主权重能否装下 |
| --- | --- | --- |
| 15 µm | 41.29 GB | 可以 |
| 18 µm | 40.69 GB | 可以 |
| 20 µm | 40.23 GB | 可以 |
| 21 µm | 39.98 GB | 可以 |
| 22 µm | 39.72 GB | 差约 38 MB |
| 25 µm | 38.86 GB | 否 |


按照当前模型，TSV 等效节距的临界值为：

21.86
 
𝜇
𝑚
21.86 μm
	​


这一数值包含 Keep-Out Zone 的影响。

因此对于长电或者其他先进封装合作伙伴，我认为需要尽早确认的参数是 TSV 加实际避让区后的有效面积，还要明确电源和信号通孔的具体组织方式。

9.2 ROM 的实际金属间距

按照当前面积模型：


| 等效金属间距 | ROM 容量 |
| --- | --- |
| 68 nm | 45.10 GB |
| 70 nm | 42.56 GB |
| 72 nm | 40.23 GB |
| 73 nm | 39.13 GB |
| 74 nm | 38.08 GB |
| 76 nm | 36.10 GB |


临界等效金属间距约为：

72.43
𝑛
𝑚
72.43nm
	​


这也是为什么我认为现在应该优先与中芯国际讨论具体 PDK。

不能仅仅根据 14nm 工艺名称和支持 13 层金属，就认定所有可用金属层都能够采用 72 nm 的 Pitch。

不同 BEOL 金属层的 Pitch、厚度、介电层距离和布线设计规则，最终决定 Metal ROM 能获得的有效密度。

9.3 ROM Tile 实际可使用的面积

400 mm² 底片如果为 20 × 20 mm，四个 Stack 之间预留 200 µm 的中央间隔。


| 底片每侧外边距 | 单颗 ROM 最大面积 | 估算总容量 |
| --- | --- | --- |
| 约 153 µm | 95.00 mm² | 40.228 GB |
| 200 µm | 94.09 mm² | 39.803 GB |
| 250 µm | 93.12 mm² | 39.351 GB |


在当前方案下，单颗 ROM 所需的最小面积约为：

93.985
𝑚
𝑚
2
93.985mm
2
	​


如果封装厂要求 200 µm 的外边距，理论上仍然能放下，但只剩约 49 MB 容量。

这个余量对于量产设计太小了。

十、我认为可以进一步利用模型和硬件 Co-design 解决容量问题

现在可以看到，整个六层 ROM 设计只剩下 474 MB 的额外存储容量。

我们完全可以通过模型量化编译器释放 1–2 GB 的空间，保持六层堆叠和 2.4 TB/s 的物理架构。

方案一：普通专家由 G32 改成 G64

前面我们统一为每 32 个 INT8 权重配置一个 FP16 Scale。

G32：

8
+
16
32
=
8.5
𝑏
𝑖
𝑡
8+
32
16
	​

=8.5bit

G64：

8
+
16
64
=
8.25
𝑏
𝑖
𝑡
8+
64
16
	​

=8.25bit

仅对 36 层普通专家进行修改，四层敏感专家继续保留 BF16，其他常用权重继续采用 G32。

可以释放：

28.991
𝐵
×
0.25
8
=
0.906
𝐺
𝐵
28.991B×
8
0.25
	​

=0.906GB
方案二：根据敏感度选择性使用 G128

如果普通专家中数值分布比较稳定的矩阵使用 G128，则每个权重只需要 8.125 bit。

全部 36 层普通专家改用 G128 时，最多可释放约 1.36 GB。

方案三：减少整层 BF16 保护，改为异常通道保护

此前保留四个完整 BF16 Expert Layer。

实际上，每一层未必所有 256 个专家、每一个矩阵、每一个通道都需要 BF16。

可以利用校准数据，识别真正敏感的专家和矩阵块，将高精度预算集中分配给这些部分。


| 精度方案 | 主权重容量 | 40.23 GB ROM 剩余空间 |
| --- | --- | --- |
| 当前 INT8 G32 + 4 层 BF16 | 39.75 GB | 0.47 GB |
| 普通专家 G64 + 4 层 BF16 | 38.85 GB | 1.38 GB |
| 普通专家 G128 + 4 层 BF16 | 38.39 GB | 1.83 GB |
| INT8 G32 + 2 层 BF16 | 38.24 GB | 1.98 GB |
| INT8 G32 + 50M 敏感参数 BF16 | 36.73 GB | 3.49 GB |


这些是容量计算，具体精度损失需要通过同一套 BF16 Teacher 和具身智能任务进行校准验证。

这个表说明，我们距离一个具有合理制造余量的六层版本其实非常近。

只需要通过量化和蒸馏优化减少约 3%–5% 的存储需求，就能大幅降低对极限 ROM 密度、TSV Pitch 和封装边界的依赖。

十一、最终建议

如果现在准备与 Foundry、ROM IP 团队和封装厂进行第一轮正式技术讨论，我会将芯片规格收敛到以下版本。


| 项目 | 工程要求 |
| --- | --- |
| 工艺 | 14nm FinFET |
| Compute Die | 400 mm² |
| ROM Tile | 94–95 mm² |
| 物理堆叠 | 4 Stack × 6 High |
| 单颗 ROM 数据接口 | 1,536–1,600 bit |
| 单线速率 | 750–875 Mbps |
| TSV 等效 Pitch | ≤20 µm |
| Hybrid Bonding Pitch | ≤10 µm |
| 单颗 ROM 读出端口 | 72–76 个，128 bit |
| ROM 阵列密度设计目标 | ≥260 Mbit/mm² |
| ROM 实际净密度目标 | ≥145 Mbit/mm² |
| 主模型实际 ROM 使用目标 | ≤38.5 GB |
| ROM 峰值接口带宽 | ≥3.6 TB/s |
| ROM 持续带宽 | 2.4 TB/s |
| ROM 全路径读出能耗 | ≤0.5 pJ/bit |
| 权重精度 | INT8 G32/G64 + BF16 |
| 激活及累加精度 | BF16 / FP32 |
| 片上 SRAM | 128 MiB 设计目标 |
| 外接 RAM | 8 GB LPDDR5X |
| 外接 Flash | 64–128 GB |
| 持续单路推理目标 | 500–550 token/s |
| 芯片功耗目标 | 22–25 W |
| 完整模组功耗目标 | 30–35 W |
| 合格芯片制造成本 | 约 ¥3,560 |
| 完整模组制造成本 | 约 ¥5,200 |


我认为目前最值得坚持的是 2.4 TB/s 和六层 ROM 的组合。

增加到七层 ROM 会带来更多裸片、键合界面、制造成本以及热阻。保持六层，通过模型架构、量化粒度、异常值保护和 ROM 物理布局共同优化，将 39.75 GB 的模型进一步压缩到 38–38.5 GB，是更有价值的研发路线。

这也体现了我们创业团队最核心的竞争优势。传统芯片公司拿到一个已经确定的模型之后，围绕它设计推理硬件。我们的团队可以同时优化模型权重分布、专家结构、量化格式、ROM Bank 布局和计算数据流，让模型在既定的硅面积与封装预算下获得更高的能力。

下一阶段应优先完成三项验证，分别是 14nm Metal ROM Macro 的实际净密度、六层堆叠的 TSV 与键合联合版图，以及真实 Qwen4 专家路由轨迹下的持续有效带宽。其中第一项最关键，它决定了这颗约 3,560 元、25W 级、500 token/s 的芯片能否按六层结构实现。

Qwen4_W8A16_14nm_6H_2p4TBs_CN.html

---

## Turn 61

### User *(Msg #122)*

如何做这三个验证呢

### ChatGPT *(Msg #123)*

我认为这三个验证应该同时开展，而且完全可以在不流片完整的 400 mm² 计算底片、不制造全部 24 颗 ROM Tile 的情况下，先验证整个技术路线是否成立。

对于创业公司，第一阶段最合理的投入是做三种不同的原型：

一颗小面积的 14nm Metal ROM Test Chip，验证物理存储密度、误码率、读出速度和能耗。
一套六层 TSV + Hybrid Bonding 封装测试载体，验证垂直互连、良率、带宽和散热。
一套真实 Qwen4 权重映射、MoE 路由和 FPGA 控制器原型，验证 2.4 TB/s 的有效带宽能否转化为 500 token/s 的实际推理速度。

我已经把第三项的部分软件工作做出来了，同时建立了前两项的面积计算、互连坐标和测试数据模板。

验证资料下载
ROM_3D_W8A16_Validation_Kit.zip
，包含 Python 源码、ROM 容量验证、TSV 与 Bonding 坐标生成、ECC 分析、Qwen4 路由提取、带宽回放、FPGA 测试向量及测试结果。
Signoff_plan_CN.md
，可以直接用于与中芯国际、清华 ROM 研究团队、长电及其他封装合作伙伴讨论的联合验证任务书。

验证包已经通过六项自动化测试。我还用 1,024 个合成 MoE 解码步骤做了第一轮架构实验，发现了两个可能影响芯片设计的重要问题，下面详细分析。

一、总体研发验证路线

我会把整个项目划分为三个相互独立、最终汇合的技术方向。


| 验证项目 | 核心问题 | 最低验证成本的手段 | 最终验证手段 |
| --- | --- | --- | --- |
| Metal ROM | 能否做到足够高的可靠存储密度 | PDK、版图、PEX、SPICE | 小面积 MPW 流片 |
| 3D Stacking | 六层 95 mm² ROM 能否实现高良率互连 | 封装联合版图、信号完整性仿真 | 六层测试载体 |
| Inference Architecture | 2.4 TB/s 能否真正实现 500 t/s | 真实模型 Trace、周期模拟器 | FPGA + RTL |


整个研发过程如下。

冻结模型及物理接口规格
14nm Metal ROM
六层3D封装
Qwen4模型与FPGA
PDK与单元版图
PEX及Monte Carlo
ROM MPW测试芯片
TSV及Bonding联合布局
电源、信号及热仿真
六层封装测试载体
真实MoE路由采集
权重编译及周期模拟
FPGA控制器验证
单栈联合测试
完整计算底片及产品流片

第一阶段的目标是尽可能快地发现哪些技术假设不成立，并在完整产品流片之前解决。

二、验证一：14nm Metal ROM 的实际存储密度

这是整个项目当前技术风险最高的部分。

我重新查看了清华 3D-METRO 的原始论文报告，有一个之前没有充分重视的问题。

清华在 ASP-DAC 2025 的报告中，采用了 28nm、13 层金属工艺进行电路仿真，并使用 Monte Carlo 分析工艺变化导致的误码。在展示 165.6 Mbit/mm² 阵列密度的同一页，也给出了约 0.54%–0.57% 的仿真 Bit Error Rate。
aspdac.com

这个误码指标不能直接套用到我们的 14nm 设计，但它提醒我们，ROM 能够在版图上存下多少 bit，和 ROM 能够可靠读取多少 bit，是两个需要分别验证的问题。

清华原始工作面向存内计算，并且允许针对模型权重的重要性进行误差和能耗折中。我们要实现的是高带宽、数字化读出的独立权重 ROM。

这需要对原始结构进行实质性的电路设计调整。

2.1 首先确定验收标准

根据此前的 W8A16 模型：

𝐶
m
o
d
e
l
=
39.75388704
𝐺
𝐵
C
model
	​

=39.75388704GB

共 24 颗 ROM Tile。

每颗必须提供：

𝐶
t
i
l
e
=
39.75388704
24
=
1.6564
𝐺
𝐵
C
tile
	​

=
24
39.75388704
	​

=1.6564GB

由此反推出以下最低要求。


| 参数 | 最低技术要求 | 建议研发目标 |
| --- | --- | --- |
| 单颗 ROM Tile 面积 | ≤95 mm² | 94–95 mm² |
| 单颗有效容量 | 13.251 Gbit | ≥13.8 Gbit |
| Tile 净存储密度 | 139.49 Mbit/mm² | ≥145 Mbit/mm² |
| 含局部外围的 Macro 净密度 | 167.13 Mbit/mm² | ≥175 Mbit/mm² |
| 纯阵列原始密度 | 255.70 Mbit/mm² | ≥270 Mbit/mm² |
| 单颗持续有效读出 | 100 GB/s | 110 GB/s |
| Bank 连续读出发起周期 | ≤8 ns | 6–8 ns |
| 完整读出路径能耗 | ≤0.5 pJ/bit | 0.4 pJ/bit |
| ECC 与容量冗余 | 总预算 10% | 尽量低于 10% |


这里的三个密度指标必须分别向 ROM 设计团队提出。

之前的 258.75 Mbit/mm² 是纯阵列的假设。最终产品真正需要的是扣除全部外围、TSV、焊盘、坏区和纠错后的 139.49 Mbit/mm² 净密度。

2.2 第一步：获取中芯国际 14nm PDK

这一步应该由具备 Foundry 合作资质的芯片设计公司或者高校实验室完成。

需要取得的资料包括：


| PDK 资料 | 需要解决的问题 |
| --- | --- |
| Metal Stack Definition | 实际可以使用多少层金属 |
| Metal Width / Spacing | 每层金属的最小线宽及间距 |
| Metal Thickness | 金属厚度对电阻和耦合电容的影响 |
| Dielectric Thickness | 上下金属之间的可区分电容量 |
| Via Design Rules | 能否实现所需的垂直金属结构 |
| RC Extraction Deck | 提取实际寄生电阻和电容 |
| Monte Carlo Model | 工艺变化及 Sense Amplifier 失配 |
| Density / CMP Rules | 高密度金属结构能否通过制造规则 |
| Dummy Fill Rules | 自动金属填充是否会影响 ROM 数据读取 |
| Reliability Rules | 耐压、电迁移、天线效应及寿命 |


其中，我尤其关注 Dummy Metal Fill。

Metal ROM 依靠不同金属几何结构形成可识别的电容差异。Foundry 为了控制 CMP 和金属密度，在版图上自动插入的 Dummy Metal 可能改变这些电容。

如果只在未填充的理想版图上做仿真，最后正式流片时可能出现完全不同的读出结果。

所以必须在完成 Foundry 要求的实际金属填充后，重新做寄生参数提取和误码分析。

2.3 第二步：设计不同规模的 ROM Macro

我会要求 ROM 电路团队同时探索多种阵列组织。


| 测试阵列 | 验证目的 |
| --- | --- |
| 16 × 16 | 验证单元、参考电压及基本读出原理 |
| 32 × 32 | 验证邻列干扰、感放及局部译码 |
| 64 × 64 | 验证密度与读出裕量 |
| 128 × 128 | 验证长线 RC、Bank 扩展能力 |
| 128 bit 并行 Macro | 验证与产品接口匹配的读出能力 |
| 多 Bank 并行 Macro | 验证同时开关噪声和峰值电流 |


每种阵列再改变以下参数：

有效金属存储平面数量。
金属线宽及间距。
Sense Amplifier 复用比例。
Reference Column 结构。
Shielding 屏蔽方式。
Local Recovering Unit 结构。
Bank 的数量和大小。
预充电时间与读取时间。

清华研究中提出的 Shower Type、Pillar Type 两种金属结构都值得纳入验证。

更重要的是，同一个 Test Chip 必须具备不同的数据分布。

为什么 ROM 测试需要不同的数据分布？

因为 ROM 在制造完成后无法重新写入。

需要在设计阶段分别生成：


| 固定 ROM 内容 | 验证目的 |
| --- | --- |
| 全 0 | 最小或特定结构电容边界 |
| 全 1 | 最大负载边界 |
| 01010101 | 相邻列干扰 |
| 00110011 | 局部周期性耦合 |
| Checkerboard | 交替邻近结构 |
| 随机权重 | 一般读取可靠性 |
| Qwen4 INT8 实际权重 | 产品真实数据分布 |
| BF16 权重及 Scale | 高重要性数据的可靠读取 |


这些阵列都可以在同一颗测试芯片上实现。

2.4 第三步：SPICE 和版图后仿真

推荐采用以下工具链，最终以 Foundry 授权和支持的版本为准。


| 工作 | 工具 |
| --- | --- |
| 电路原理图 | Cadence Virtuoso |
| 电路仿真 | Spectre、HSPICE |
| 自动生成规则版图 | Python、SKILL、KLayout |
| DRC / LVS | Calibre |
| 寄生参数提取 | StarRC、Quantus、Calibre xACT |
| 三维电场与电容校准 | Ansys Q3D 等场求解器 |
| Monte Carlo | Spectre Monte Carlo 等 |


尤其要做以下四项测量。

① 写死 0 和 1 时的可区分性
Δ
𝐶
=
𝐶
1
−
𝐶
0
ΔC=C
1
	​

−C
0
	​


以及经过读出电路后的电压差：

Δ
𝑉
s
e
n
s
e
=
𝑉
1
−
𝑉
0
ΔV
sense
	​

=V
1
	​

−V
0
	​

② PVT Corner

覆盖：

Fast-Fast。
Slow-Slow。
Typical-Typical。
电源电压上下限。
低温、常温和高温。
邻近 TSV 与同时开关噪声。
Sense Amplifier 局部失配。
③ 实际读出能耗
𝐸
r
e
a
d
=
∫
𝑉
(
𝑡
)
𝐼
(
𝑡
)
 
𝑑
𝑡
−
𝐸
i
d
l
e
𝑁
c
o
r
r
e
c
t
 
p
a
y
l
o
a
d
 
b
i
t
s
E
read
	​

=
N
correct payload bits
	​

∫V(t)I(t)dt−E
idle
	​

	​


这里必须包括预充电、译码、感放、MUX、外围读出和传输。

最后，在完整封装样品上再计入 TSV 和接收端的功耗。

④ 连续读出能力

一个 128 bit 读出端口需要每 8ns 接受一次新的读取请求。

128
𝑏
𝑖
𝑡
/
8
𝑛
𝑠
=
2
𝐺
𝐵
/
𝑠
128bit/8ns=2GB/s

75 个并行端口：

75
×
2
𝐺
𝐵
/
𝑠
=
150
𝐺
𝐵
/
𝑠
75×2GB/s=150GB/s

注意，可以接受流水线总延迟超过 8ns，关键是连续请求的发起间隔不超过 8ns，并且将流水线填充、排空和数据依赖计入系统模拟。

三、ROM 误码率和冗余需要单独验证

这部分我认为应该成为一个独立的研究课题。

你之前提出 ROM 可以通过容量换 Redundancy，这个方向非常有价值。现在需要进一步明确，我们的 10% 容量预算到底能解决哪些错误。

3.1 假设原始误码率为 0.5%，意味着什么？

以约 40 GB ROM 为例：

40
𝐺
𝐵
×
8
=
320
𝐺
𝑏
𝑖
𝑡
40GB×8=320Gbit

如果假设其中 0.5% 的独立物理位存在错误：

320
𝐺
𝑏
𝑖
𝑡
×
0.5
%
=
1.6
𝐺
𝑏
𝑖
𝑡
320Gbit×0.5%=1.6Gbit

相当于约 200 MB 的错误位。

但纠错不能简单地按照 200 MB 的容量来估算。错误位的位置分布、是否固定、是否成簇，以及是否每次读取都发生，决定了最终需要的纠错资源。

尤其要区分三类问题。


| 错误类型 | 解决方案 |
| --- | --- |
| 制造造成的固定坏点 | 冗余行列、坏块映射、备用 Bank |
| 温度及电压变化导致的间歇性误读 | 感放校准、ECC、调整电压和读出时间 |
| 相邻列干扰及成簇错误 | 数据交织、增加屏蔽、分段纠错 |


例如，若把 0.54% 暂时当成彼此独立的物理位错误概率，那么一个 137 bit 码字中同时出现两个或更多错误的概率约为 17%。

普通单错纠正对此远远不够。

这只是用于说明设计风险的压力计算。清华论文中的模拟误码不能直接解释为我们的独立数字 ROM 的实际原始误码率。

3.2 我建议验证一种与 G32 量化直接匹配的 ECC 格式

上一版采用 INT8 G32：

32 个 INT8 权重，共 256 bit。
一个 FP16 Scale，16 bit。
总计 272 bit。

正好可以把它作为一个纠错数据块。

采用缩短的扩展 Hamming SECDED 编码，272 bit 数据需要 10 个校验位，即 282 bit 码字。SECDED 提供单错纠正和双错检测。
ww1.microchip.com


| 编码方案 | 有效数据 | 校验位 | 物理码字 | 校验相对数据开销 |
| --- | --- | --- | --- | --- |
| SECDED-128 | 128 bit | 9 | 137 bit | 7.03% |
| SECDED-256 | 256 bit | 10 | 266 bit | 3.91% |
| SECDED-G32 | 272 bit | 10 | 282 bit | 3.68% |


这里有一个非常有意思的硬件匹配关系。

单颗 ROM Tile 每 8ns 可以提供：

75
×
128
=
9600
𝑏
𝑖
𝑡
75×128=9600bit

而：

34
×
282
=
9588
𝑏
𝑖
𝑡
34×282=9588bit

仅剩下 12 bit 未使用。

也就是说，一个 8ns 的读取窗口可以容纳 34 个完整的 G32 量化纠错块。

由此，可以直接将以下模块联合设计。

ROM 读出9600 bit
34 个282 bit 码字
并行 ECC
34 组 INT8 权重
34 个 FP16 Scale
W8A16 计算阵列

这种组织方式还需要通过实际误码分布验证。如果存在严重的多位错误，应使用更强的 ECC、交织存储或提高读出裕量。

3.3 ECC 可能直接影响 2.4 TB/s 能否实现

这一点在之前的带宽模型中没有充分展开。

假设物理带宽为 3.6 TB/s，原始读出服务效率为 70%，ECC 在计算底片进行，校验数据也要通过垂直接口。

那么不同方案的有效载荷带宽如下。


| 方案 | 每 8ns 可容纳码字 | 有效权重带宽 |
| --- | --- | --- |
| ROM 内部完成纠错，输出纯有效数据 | — | 2.520 TB/s |
| SECDED-128 | 70 | 2.352 TB/s |
| SECDED-256 | 36 | 2.419 TB/s |
| SECDED-G32 | 34 | 2.428 TB/s |


采用 SECDED-128 时，即使不考虑权重地址对齐，也已经达不到 2.4 TB/s。

因此我优先研究两种实现。

方案 A，在 ROM Tile 内部完成 ECC，配置独立的校验位读出电路，让 1,600 根输出数据线全部传输有效权重。
方案 B，在计算底片完成 ECC，采用与量化 Group 对齐的码字组织方式。

方案 A 会增加 ROM 读出电路面积。方案 B 会增加垂直传输开销。

这是一个非常典型的模型、存储和硬件共同优化问题。

四、验证一的最终流片：ROM MPW Test Chip

在完成电路仿真之后，我建议流片一颗约 4–9 mm² 的 14nm ROM 测试芯片。

这个面积是首轮研发规划目标，需要根据实际 Macro 布局和测试 IO 调整。

不需要一开始就制造 95 mm² 的完整 ROM Tile。

测试芯片功能

| 模块 | 测试目的 |
| --- | --- |
| 多种 Metal ROM 单元阵列 | 比较密度及误码 |
| 多种局部 Bank 结构 | 比较感放复用及带宽 |
| 可调 Sense Amplifier | 测量实际读取裕量 |
| 可编程预充电时间 | 测量速度和功耗边界 |
| ECC Engine | 比较纠错能力 |
| ECC Bypass | 输出原始错误位图 |
| BIST | 自动遍历 ROM 数据 |
| 错误地址记录器 | 定位错误分布 |
| 温度传感器 | 温度相关性测试 |
| 独立电源域 | 准确测量能耗 |
| 高速测试接口 | 连续读取及压力测试 |


测试芯片需要放置真实的 INT8 G32、Scale 和 BF16 权重片段，同时实现多 Bank 并发读取。

第一个技术决策点

| 验证结果 | 后续决策 |
| --- | --- |
| 推算 Tile 净密度 ≥145 Mbit/mm² | 推进六层方案 |
| 140–145 Mbit/mm² | 六层方案继续，模型压缩至 38–38.5 GB |
| 120–140 Mbit/mm² | 重新优化 Macro、量化或增加一层 |
| 低于 120 Mbit/mm² | 重新评估 ROM 结构和工艺 |
| 全链路能耗超过 0.8 pJ/bit | 重点重构读出及传输电路 |
| ECC 无法在面积预算内满足可靠性 | 优先重构单元及感放 |


小面积测试芯片可以校准存储单元和 Macro 的模型，但完整 Tile 的大规模布线、良率和热行为仍然需要后续验证。

五、验证二：六层 TSV 和 Hybrid Bonding

这一部分完全可以与 ROM IP 研发并行。

而且封装验证的第一轮可以使用成熟工艺测试硅片。

因为优先需要验证的是：

TSV 能否加工。
六层能否对准。
每层的 RDL 是否能够布通。
键合是否存在开路和短路。
电阻、电容和信号延迟。
超薄硅片的机械强度。
六层结构的热阻。
四组 Stack 与计算底片的组装工艺。
5.1 国内可以寻找哪些合作伙伴？

我会优先同时接触两家。


| 企业 | 重点合作内容 |
| --- | --- |
| 武汉新芯 XMC | TSV、Hybrid Bonding、多晶圆堆叠、Die-to-Wafer |
| 长电科技 JCET | 四栈联合封装、底片集成、KGD/KGS 测试、可靠性及量产成本 |


武汉新芯官方明确披露了 TSV、Hybrid Bonding、多晶圆堆叠和芯片与晶圆异构集成平台。长电科技则公开披露了面向 2.5D 和 3D 封装的 XDFOI 技术平台。
xmcwh.com
+1

这两家的公开技术基础都值得推进技术交流，六层 95 mm²、10 µm Pitch、独立通道和已知合格栈的具体组合仍需正式确认。

5.2 第一步：完成联合物理布局

这一部分我已经做了一个可执行的初步几何检查。

我们的结构为：

每个 Stack 六颗裸片。
每颗 1,600 根数据线。
每层附加 800 个控制、电源、地线、DFT 及备用连接位置。
10 µm Bonding Pitch。
20 µm TSV 等效 Pitch。

生成的六层互连分布如下。


| ROM 层 | 向下数据线 | 含辅助连接的总焊盘数 | 穿层 TSV 数量 | 独占投影面积 |
| --- | --- | --- | --- | --- |
| 第一层，最靠近底片 | 9,600 | 14,400 | 12,000 | 6.24 mm² |
| 第二层 | 8,000 | 12,000 | 9,600 | 5.04 mm² |
| 第三层 | 6,400 | 9,600 | 7,200 | 3.84 mm² |
| 第四层 | 4,800 | 7,200 | 4,800 | 2.64 mm² |
| 第五层 | 3,200 | 4,800 | 2,400 | 1.44 mm² |
| 第六层，顶部 | 1,600 | 2,400 | 0 | 0.24 mm² |


每个六层栈包含：

50,400 个跨界面连接位置。
36,000 个穿层 TSV 位置。

四个 Stack 合计：

201,600 个跨界面连接位置。
144,000 个 TSV 位置。

验证包中的 floorplan.py 已经生成了单个 Stack 的 14,400 个候选站点坐标，并检查了理想网格下的边界和投影重叠。

其中：

reference/stack_sites.csv 是数据、辅助信号及 TSV 的位置表。
reference/base_origins.csv 是四个 Stack 的安装原点。
reference/tier_summary.csv 是每层通道数量及面积。

这一步证明了规则几何占位满足当前面积预算。尚未包含封装厂真实的 RDL、供电网络、Seal Ring、背面镜像和机械公差。

5.3 第二步：使用封装厂的 Assembly Design Kit

要向封装厂索取封装设计规则及工艺剖面，重点包括：


| 参数 | 我们的初始要求 |
| --- | --- |
| 单颗裸片 | 9.747 × 9.747 mm |
| TSV 等效 Pitch | 20 µm |
| Hybrid Bonding Pitch | 10 µm |
| 单个 Stack 高度 | 6 层 |
| Stack 数量 | 4 |
| 中央间隙 | 200 µm |
| 最小外边距 | 约 153 µm |
| 垂直数据通道 | 每栈 9,600 根 |
| 单线传输速率 | 750 Mbps |
| 单栈有效带宽 | 600 GB/s |
| 整颗芯片功率预算 | 25–40 W |


联合版图需要进行：

3D DRC。
Cross-die LVS。
正反面坐标检查。
TSV 和 RDL 寄生参数提取。
Power Integrity。
Signal Integrity。
IR Drop、EM。
封装热机械仿真。

例如 Siemens Calibre 3DSTACK 已经支持完整多裸片系统的 DRC 和 LVS 检查。
Siemens

这里有一个可以进一步释放 ROM 容量的机会

我们此前为了简化设计，将六层 ROM Tile 全部按照最底层 6.24 mm² 的垂直互连开销计算。

实际上六层平均开销为：

6.24
+
5.04
+
3.84
+
2.64
+
1.44
+
0.24
6
=
3.24
𝑚
𝑚
2
6
6.24+5.04+3.84+2.64+1.44+0.24
	​

=3.24mm
2

如果不同层允许采用不同的 TSV 和 ROM 阵列布局，并且能够充分利用所释放的面积：

Δ
𝐴
=
6.24
−
3.24
=
3
𝑚
𝑚
2
ΔA=6.24−3.24=3mm
2

24 颗裸片合计可释放约 72 mm² 的投影面积。

在相同局部外围比例、密度和冗余假设下，理论上额外增加约：

Δ
𝐶
=
72
×
258.75
×
0.9
1.3769
×
8000
≈
1.52
𝐺
𝐵
ΔC=
1.3769×8000
72×258.75×0.9
	​

≈1.52GB

从而将有效容量提高至约 41.75 GB。

这项优化需要解决不同层容量不一致、权重条带化和额外版图版本的成本，值得在封装联合设计阶段专门验证。

六、封装测试载体应该如何做？

我建议分三次验证，逐步增加复杂度。

6.1 第一轮：两层无源测试载体

采用成熟工艺或专门的测试晶圆。

测试内容包括：

10 µm Pitch Cu-Cu Hybrid Bonding。
TSV Chain。
Daisy Chain。
Kelvin Structure。
Open/Short 检测。
接触电阻。
对准误差。
机械可靠性。

Daisy Chain 可以验证大量连接点的连通性，Kelvin 结构可以测量单个接触点的实际电阻。公开的 10 µm Cu-Cu 键合研究也使用了这两类测试结构。
eurekamag.com

6.2 第二轮：六层单 Stack 测试载体

采用与最终产品一致的 95 mm² 平面尺寸。

每一层增加简单的有源测试电路：

伪随机数据发生器。
每层独立时钟。
测试 Pattern Generator。
数据接收器。
Error Counter。
PRBS 测试。
模拟功耗的加热电路。
温度和压降传感器。

此时不需要真正实现数十 GB 的 ROM。

只需要让每层持续生成与真实 ROM 接口一致的数据流量。

每层目标为：

100
𝐺
𝐵
/
𝑠
100GB/s

六层目标为：

600
𝐺
𝐵
/
𝑠
600GB/s

必须同时开启所有六层，测量最上层至底片的延迟、数据错误、供电压降及能耗。

6.3 第三轮：四个 Stack 和计算底片模拟载体

使用四个六层测试 Stack，加一颗面积接近 400 mm² 的测试底片。

在底片上配置加热区域，模拟实际 MAC、SRAM 和数据通路的功耗分布。

验证：

四个 Stack 同时达到 2.4 TB/s。
局部区域的同时开关噪声。
长时间热稳定性。
六层上下温差。
Silicon Warpage。
热循环后的连接可靠性。
高速持续传输后的误码。
封装良率如何证明？

此前我们假设单个键合界面良率约为 98.26%。

假设采用相互独立的样本，并且所有测试界面均通过，那么为了以单侧 95% 置信水平支持这一良率下限，需要：

𝑁
≥
ln
⁡
(
0.05
)
ln
⁡
(
0.9826
)
N≥
ln(0.9826)
ln(0.05)
	​


即至少：

171
 个独立键合界面
171 个独立键合界面
	​


实际样品还需要跨晶圆位置、制造批次和设备状态分布，不能将相同晶圆上高度相关的连接点当成独立样本。

因此，两三个六层样品可以证明功能和互连能力，却无法证明此前成本模型中的量产良率。

七、验证三：真实 Qwen4 模型如何通过 FPGA 验证？

这一部分是我们自己的团队最应该立即启动的工作。

这项工作几乎不依赖 Foundry 的进度。

而且我认为，它应该由模型团队和芯片架构团队共同负责。

7.1 首先采集真实模型的专家路由

Qwen4-35B-A3B 有 40 层，每层 256 个专家，每个 token 选择 8 个路由专家。
vllm-project.github.io
+1

对于每一个 Token，我们要记录类似这样的数据。


| Token | Layer | 被选中 Expert ID |
| --- | --- | --- |
| 1 | 0 | 5, 18, 42, 53, 102, 160, 211, 237 |
| 1 | 1 | 2, 15, 35, 72, 88, 117, 164, 231 |
| 1 | 2 | 7, 21, 49, 61, 113, 125, 192, 241 |
| … | … | … |
| 1 | 39 | 8, 31, 67, 87, 112, 155, 195, 252 |


表内 ID 是格式示例。

值得注意的是，vLLM 已经提供了直接返回 MoE 专家路由的功能。

可以在兼容版本中使用：

Bash
--enable-return-routed-experts

或使用离线 API：

Python
Run
llm = LLM(
    model="Qwen/Qwen4-35B-A3B",
    enable_return_routed_experts=True
)

vLLM 的官方文档明确说明，该功能能够返回每个 Token、每次模型层访问所选择的逻辑专家 ID，离线接口返回 NumPy 数组，非流式 API 可以返回 Base64 编码的 NPY 数据。
vLLM

我们的每个解码步骤只需要：

40
×
8
×
1
𝐵
𝑦
𝑡
𝑒
=
320
𝐵
𝑦
𝑡
𝑒
𝑠
40×8×1Byte=320Bytes

即使采集 100 万个生成 Token，也只需约 320 MB 的原始专家 ID 数据。

因此，如果使用现有的 RTX PRO 6000 或其他能够运行 Qwen4 的推理服务器，可以先大规模采集真实路由，再交给本地的软件模拟器和 FPGA 测试。

我已经在验证包中提供了 extract_routes.py，用于将上述格式转换成按 Token 排列的路由文件。当前测试验证了数据转换逻辑，尚未在实际 Qwen4 W8A16 模型上完成采集。

7.2 应该采集哪些工作负载？

考虑我们的产品目标是具身智能，我会专门建立以下数据集。


| 工作负载 | 目标 |
| --- | --- |
| 多摄像头场景理解 | 观察视觉输入对专家选择的影响 |
| 机器人抓取与操作规划 | 测试空间推理和动作相关路由 |
| 操作失败后的重新规划 | 测试长推理链和专家切换 |
| 世界模型辅助规划 | 测试多步预测数据流 |
| 机器人代码生成 | 测试 Coding Agent 的专家分布 |
| 长视频理解 | 测试长上下文的注意力和 KV 压力 |
| 连续工具调用 | 测试重复 Agent 步骤的专家复用率 |
| 数学及逻辑推理 | 测试复杂推理下的持续负载 |


每个场景分为 8K、32K、128K 上下文。

第一轮建议每个场景至少采集 20 个独立请求，每种上下文累计一万以上的解码步骤。

BF16、官方 FP8 和最终 W8A16 版本都需要采集一次，因为量化过程本身可能改变专家路由。

八、我已经完成的第一轮架构验证

在没有真实模型运行环境的情况下，我先按照 Qwen4 的公开张量结构，生成了合成专家路由和物理地址回放模型。

它包含：

40 个 Transformer Layer。
256 个专家。
Top-8 路由。
每层实际 Expert 投影矩阵大小。
36 层 INT8 G32 专家。
4 层 BF16 专家。
50M 高精度常用权重。
24 个 ROM Tile。
75 个 128 bit 读出端口。
8ns 读取窗口。
不同的 ECC 编码和地址对齐策略。

这次计算进一步揭示了两个重要的架构问题。

8.1 实验一：专家按 Stack 存储，还是跨 Stack 分片？

采用 1,024 个合成解码步骤，原始读出服务效率设为 70%，32K 上下文，采用 272+10 的 ECC 方案。


| 权重存储方式 | 有效权重带宽 | 单路推理估算 |
| --- | --- | --- |
| 每个 Stack 固定存放 64 个专家 | 1.952 TB/s | 471 t/s |
| 每个专家跨 24 颗 Tile 分片 | 2.409 TB/s | 566 t/s |


与此前的分析一致。

把完整专家分别放置在四个 Stack 上，会造成负载不均衡。

应该将每个专家的权重都均匀切分到 24 颗 ROM Tile，以保证任意一次 Top-8 选择都可以充分使用全部存储通道。

8.2 实验二：矩阵存储地址对齐的影响

这是这次验证一个比较意外的发现。

如果为了简化硬件地址控制器，将每一个 Expert Matrix 的结束位置都补齐到完整的 24 Tile 并行读出窗口，那么空白填充也会占据永久 ROM 容量。


| 存储方式 | 实际 ROM 占用 | 有效权重带宽 | 能否放下 |
| --- | --- | --- | --- |
| 对每个矩阵末端补齐 | 40.436 GB | 2.413 TB/s | 否 |
| 矩阵连续紧凑排列 | 39.754 GB | 2.409 TB/s | 可以 |


仅仅因为矩阵对齐方式不同，就产生约 682 MB 的额外存储开销。

已经超过我们此前计算的 474 MB 剩余容量。

因此，我会在 ROM Compiler 中设计：

连续权重地址空间。
每个矩阵独立的起始偏移。
读取首尾有效字节掩码。
允许相邻矩阵共享物理读取窗口。
每个通道独立的地址生成器。

这可以在几乎不影响理论带宽的情况下释放几百 MB 的 ROM。

8.3 实验三：不同 ECC 对实际带宽的影响

| ECC 方案 | 跨 Tile 紧凑存储有效带宽 | 单路推理估算 |
| --- | --- | --- |
| Tile 内完成 ECC，输出纯数据 | 2.500 TB/s | 574 t/s |
| 128+9 | 2.335 TB/s | 550 t/s |
| 256+10 | 2.402 TB/s | 564 t/s |
| 272+10 | 2.409 TB/s | 566 t/s |


如果在 272+10 的基础上，每个 Token 再增加 10 µs 未被隐藏的权重访问停顿，有效权重带宽就会从 2.409 TB/s 降至约 2.394 TB/s。

这说明 3.6 TB/s 的物理带宽要稳定实现 2.4 TB/s，读出效率需要精细优化。

这些结果是地址分配及传输窗口层面的初步筛查。尚未模拟实际 Bank 端口冲突、片上网络、FIFO 拥塞、真实 MoE 依赖及热降频，更没有代替 FPGA 和硅片实测。

九、FPGA 应该具体怎样搭建？
9.1 FPGA 原型架构
Qwen4真实路由 Trace
Trace Player
MoE Router Controller
ROM Address Generator
24路虚拟ROM控制器
Bank Scheduler
ECC与数据重排
W8A16 MAC切片
归约与输出
KV及GDN状态模拟
周期和带宽计数器

完整实现需要以下 RTL 模块。


| RTL 模块 | 验证内容 |
| --- | --- |
| Trace Player | 重放真实 Token 路由 |
| ROM Address Generator | 根据 Layer 和 Expert ID 生成物理地址 |
| Bank Scheduler | Bank 并发及冲突 |
| Virtual ROM Tile | 读出周期、流水延迟、带宽限制 |
| TSV Interface Model | 不同物理层的传输延迟 |
| ECC Engine | 校验、纠错和吞吐 |
| W8A16 MAC Array Slice | 数据消费能力与计算正确性 |
| Reduction Network | 跨 Tile 部分积归约 |
| KV Controller Model | 模拟动态存储访问 |
| Performance Counter | 统计每种停顿的原因 |

9.2 FPGA 不需要真的具有 2.4 TB/s 的内存带宽

例如 AMD Alveo U55C 的官方 HBM2 带宽为 460 GB/s。
DS978

它不足以直接以目标物理带宽运行完整模型。

但是可以通过逻辑周期模拟验证控制器和架构。

例如：


| 参数 | 目标 ASIC | FPGA 原型 |
| --- | --- | --- |
| ROM 容量 | 40 GB | 地址模型及部分真实数据 |
| ROM 数量 | 24 颗 | 24 个逻辑控制器 |
| 读出请求间隔 | 8 ns | 预设的逻辑 Tick |
| 每 Tick 读出量 | 每颗 9,600 bit | 分多个 FPGA 周期模拟 |
| 数据内容 | 固定 W8A16 权重 | 确定性生成数据及真实权重切片 |
| 计算阵列 | 完整规模 | 小规模 MAC 验证阵列 |


需要分别进行两类 FPGA 实验。

A. 控制器和调度验证

使用虚拟 ROM、请求描述符及精确周期计数。

验证：

实际带宽利用率。
每个 Bank 的忙闲情况。
24 个 Channel 是否均衡。
FIFO 深度是否足够。
ECC 是否导致流水线停顿。
真实路由下的最坏延迟。
预取是否有效。
每秒等效 Token 数量。
B. 实际数值计算验证

选择真实的 Expert Matrix 和 Attention Projection 权重片段。

验证：

INT8 × BF16 的乘法结果。
G32 分组 Scale。
FP32 Accumulator。
BF16 Outlier Weight。
ECC 读出后权重的逐位一致性。
Layer 输出与 PyTorch Reference 的误差。
不同计算顺序是否引发路由变化。

我已经在验证包里生成了一个 Token 对应的 1,002 条逻辑权重访问描述符，包含 960 个专家投影访问及常用权重访问。

该 Token 的有效读取总量已经核对为：

3
,
672
,
386
,
880
 
𝐵
𝑦
𝑡
𝑒
𝑠
3,672,386,880 Bytes
	​


可以直接作为控制器 Testbench 的第一批输入向量。地址向量已经生成，RTL 实现及 FPGA 综合仍是下一阶段的工作。

十、建议的研发团队和实施时间

这三个项目适合并行开展。

10.1 第一阶段团队配置

| 人员 | 人数 | 主要任务 |
| --- | --- | --- |
| 模型架构及量化研究 | 2–3 | W8A16、敏感度、蒸馏 |
| 推理框架及编译器 | 2 | 路由采集、ROM Compiler |
| 数字 IC 架构 | 2 | Bank、NoC、Dataflow |
| FPGA / RTL | 2–3 | 控制器及 MAC 原型 |
| 存储电路与模拟 IC | 2–3 | ROM Cell、Sense Amp、PEX |
| 物理设计 | 1–2 | Layout、Floorplan、DRC |
| 先进封装与测试 | 1–2 | TSV、联合仿真、测试载体 |
| 合计 | 12–17 人 |  |


如果能够与清华相关研究团队联合开发 ROM Macro，并与封装厂共同承担测试载体工作，创业公司内部核心团队可以进一步集中在模型、编译器、架构和数字实现上。

10.2 研发时间规划

以下为项目排期建议，MPW 和封装测试的具体时间需要与供应链确定。


| 时间 | ROM 团队 | 封装团队 | 模型及 FPGA 团队 |
| --- | --- | --- | --- |
| 第 1–4 周 | PDK、单元复现 | ADK、工艺剖面 | 真实模型 Trace |
| 第 5–8 周 | Macro 版图 | TSV、联合 Floorplan | 周期模拟器 |
| 第 9–12 周 | PEX、PVT、误码分析 | 两层测试载体设计 | FPGA Controller |
| 第 13–16 周 | MPW 设计冻结 | 六层载体设计 | MAC、ECC、归约 |
| 第 5–6 个月 | MPW 制造 | 两层及六层测试 | 真实工作负载回放 |
| 第 7–9 个月 | 硅片测量 | 单栈高速及可靠性 | 联合设计修正 |
| 第 9–12 个月 | ROM IP 定型 | 四栈联合验证 | 产品 RTL 冻结 |


在这个计划中，最重要的是前三个月。

通过前三个月的工作，即使 MPW 尚未返回，也应该能够判断六层 ROM 方案是否值得继续投入。

十一、第一阶段真正应该验收的指标

我会在公司内部建立如下技术验收表。


| 技术指标 | 合格线 | 优秀目标 | 验证手段 |
| --- | --- | --- | --- |
| ROM Tile 净密度 | 140 Mbit/mm² | 150 Mbit/mm² | PEX + MPW |
| ROM 全路径读出能耗 | 0.5 pJ/bit | 0.35 pJ/bit | MPW + 单栈测试 |
| 单颗 ROM 持续吞吐 | 100 GB/s | 110 GB/s | 有源测试片 |
| TSV 等效节距 | ≤20 µm | ≤15 µm | 联合版图 |
| Bonding Pitch | ≤10 µm | ≤8 µm | 封装测试载体 |
| 单键合界面良率 | ≥98.26% | ≥99.5% | 多批次样本 |
| 每 Stack 有效带宽 | 600 GB/s | 650 GB/s | 六层载体 |
| 整体有效供数能力 | 2.4 TB/s | 2.6 TB/s | 四栈测试 |
| W8A16 主权重容量 | ≤39.75 GB | ≤38.5 GB | 模型编译 |
| 32K 单用户解码 | ≥500 t/s | ≥550 t/s | RTL + FPGA + 最终硅片 |
| P95 Token 延迟 | ≤2 ms | ≤1.8 ms | 真实路由 |
| 完整芯片功耗 | ≤25 W | ≤20 W | 硅片测量 |
| 模型任务精度损失 | ≤1 个百分点 | ≤0.5 个百分点 | BF16 对照测试 |


表中的合格线和优秀目标是我建议的项目内部标准。

十二、如果由我负责这个项目，我现在会优先做什么？

我会立即启动三个工作，同时暂缓完整计算底片的物理设计投入。

第一件事，与清华李学清团队讨论联合验证

重点讨论四个问题：

能否取得 3D-METRO 的原始电路、版图和仿真模型。
能否从存内计算结构衍生出独立数字读出的高密度 Metal ROM。
165.6 Mbit/mm² 条件下的误码来源，以及通过纠错和冗余解决的成本。
是否可以联合申请一次 14nm MPW，验证纯 ROM Macro。

这项工作的价值最高，因为它决定了整个商业模型中的存储密度前提是否成立。

第二件事，向武汉新芯和长电分别提交封装联合定义

直接提供：

400 mm² 底片。
四颗并排 95 mm² ROM Stack。
六层物理堆叠。
14,400 个每栈底部连接位置。
12,000 个最底层贯穿位置。
750 Mbps。
600 GB/s 每 Stack。

要求对方给出工艺剖面、可制造性意见、联合测试计划和分项报价。

第三件事，模型团队立即完成真实 Trace 和 ROM Compiler

这项工作可以独立于半导体供应链开展。

我尤其希望团队同时测试三个模型版本：

原始 Qwen4-35B-A3B BF16。
当前 39.75 GB 的 W8A16 高精度版本。
针对 ROM 物理结构优化、容量控制在 38.5 GB 以内的混合量化版本。

同时比较每一个模型的任务能力、实际权重读取量、Bank 冲突、ECC 开销和硬件执行时间。

我认为我们最有价值的研发成果，很可能是一套能够自动完成模型与 ROM 物理设计协同优化的编译系统。

它可以将一个训练完成的模型作为输入，经过量化、敏感度分析、专家布局、数据交织、冗余映射、ECC 编码和硬件调度，最终生成：

ROM 权重版图数据。
计算底片控制程序。
每层物理地址映射。
FPGA 和 RTL 验证向量。
存储容量、带宽、功耗和良率预测。
对应的量化感知训练约束。

未来每一代大模型升级，都可以重新运行这套系统，在不改变计算底片的情况下生成新一代 ROM 权重版本。

这正是我们此前讨论的 Hardware–Kernel–Model Architecture Co-optimization 最终应该形成的工程能力，也是这家创业公司能够持续积累的核心知识产权。

ROM_3D_W8A16_Validation_Kit.zip
Signoff_plan_CN.md

---
