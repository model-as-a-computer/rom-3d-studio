//! Zero-allocation English / Simplified Chinese (简体中文) i18n dictionary for ROM-3D Studio v4.2.
//! Preserves universal IC/EDA abbreviations (`BEOL`, `TSV`, `ECC`, `PVT`, `TTFT`, `IR-Drop`, `VCD`, `SPICE3`)
//! while translating all workbench chrome, parameter hierarchies, config forms, plots, and dialogs cleanly.

use rom_studio::physics::{DesignParams, ParetoAxisMetric, RequirementGate, Tier0Solution};
use rom_studio::workspace::UiLang;

#[inline]
pub fn tr(lang: UiLang, en: &'static str, zh: &'static str) -> &'static str {
    match lang {
        UiLang::En => en,
        UiLang::Zh => zh,
    }
}

pub fn gate_name_tr(lang: UiLang, id: usize, fallback: &str) -> String {
    if !lang.is_zh() {
        return fallback.to_string();
    }
    match id {
        1 => {
            if let Some(rest) = fallback.strip_prefix("ROM Capacity") {
                format!("ROM 容量{rest}")
            } else {
                "ROM 容量".into()
            }
        }
        2 => "Skydive 5fps 并发吞吐".into(),
        3 => "1K Prefill TTFT 首字延迟".into(),
        4 => "热耦合 ECC 良率".into(),
        5 => "3D 堆叠热点温升 ΔT".into(),
        6 => "3D PDN 峰值压降 IR".into(),
        7 => "Suhir 晶圆 CTE 翘曲".into(),
        8 => "10K 整板 SoM BOM".into(),
        _ => fallback.to_string(),
    }
}

pub fn pareto_axis_label(lang: UiLang, ax: ParetoAxisMetric) -> &'static str {
    if !lang.is_zh() {
        return ax.label();
    }
    match ax {
        ParetoAxisMetric::BomRmb => "整板 SoM BOM (¥)",
        ParetoAxisMetric::SkydiveTps => "Skydive 5fps (t/s)",
        ParetoAxisMetric::DecodeTps => "解码速度 (t/s)",
        ParetoAxisMetric::TtftMs => "1K 首字延迟 TTFT (ms)",
        ParetoAxisMetric::HotspotDtC => "热点温升 ΔT (°C)",
        ParetoAxisMetric::PdnIrMv => "PDN 压降 IR (mV)",
        ParetoAxisMetric::BowUm => "Suhir 翘曲 (µm)",
        ParetoAxisMetric::PowerBurstW => "峰值功耗 (W)",
        ParetoAxisMetric::RomCapGb => "ROM 容量 (GB)",
    }
}

pub fn pareto_axis_short(lang: UiLang, ax: ParetoAxisMetric) -> &'static str {
    if !lang.is_zh() {
        return ax.short();
    }
    match ax {
        ParetoAxisMetric::BomRmb => "BOM ¥",
        ParetoAxisMetric::SkydiveTps => "5fps t/s",
        ParetoAxisMetric::DecodeTps => "解码 t/s",
        ParetoAxisMetric::TtftMs => "TTFT ms",
        ParetoAxisMetric::HotspotDtC => "温升 °C",
        ParetoAxisMetric::PdnIrMv => "压降 mV",
        ParetoAxisMetric::BowUm => "翘曲 µm",
        ParetoAxisMetric::PowerBurstW => "功耗 W",
        ParetoAxisMetric::RomCapGb => "容量 GB",
    }
}

/// Concise plain-EE explanation shown when hovering or clicking one of the 8 top Design Spec chips.
pub fn gate_hover_explanation(lang: UiLang, idx: usize, g: &RequirementGate, p: &DesignParams) -> String {
    let status = if g.pass {
        tr(lang, "PASS", "通过")
    } else {
        tr(lang, "FAIL", "未通过")
    };
    if lang.is_zh() {
        let (title, hint) = match idx {
            0 => ("ROM 容量", "3D ROM 须装下权重；不足可增层数(4H→6H)或切 Q2 量化"),
            1 => ("5FPS 并发吞吐", "5fps 视觉+解码吞吐；偏低可提主频/Vdd、换 7nm 或开 MTP"),
            2 => ("首字延迟 TTFT", "1K 提示词首字响应；偏高可增大 Base MAC 或提主频"),
            3 => ("ECC 良率", "热噪声误码经 BCH 纠错后良率；不达标可升 BCH-4/6 或 14B2"),
            4 => ("热点温升 ΔT", "3D 堆叠中心热点温升；偏高可降主频/Vdd 或改善散热 T_sink"),
            5 => ("3D 供电压降 IR", "C4 至顶层供电网络压降；SS 低压超限时可抬 Vdd 或选 Dist16 TSV"),
            6 => ("Suhir 热翘曲", "硅与铜后道 CTE 失配翘曲；超限可减层数(6H→4H)或缩面积"),
            _ => ("整板 BOM 成本", "10K 量产含晶圆/键合/NRE 成本；超预算可减层数或用单通孔(1×)"),
        };
        format!(
            "{title}[{status}] {} (限 {} · {}) — {hint}",
            g.value_str,
            g.limit_str,
            p.corner.code()
        )
    } else {
        let (title, hint) = match idx {
            0 => (
                "ROM Capacity",
                "Stacked ROM GB must fit quantized weights; increase stack height (4H->6H), denser BEOL, or Q2/Q1 quant",
            ),
            1 => (
                "Skydive 5fps Concurrent Throughput",
                "5fps vision + concurrent decode tok/s; raise clock/Vdd, move Base to 7nm, enlarge MAC, or enable MTP",
            ),
            2 => (
                "1K Prefill TTFT Latency",
                "Time-to-first-token on 1K context; enlarge Base MAC array, raise clock, or switch Base logic to 7nm",
            ),
            3 => (
                "Thermal-Coupled ECC Yield",
                "Heat & IR-drop raise raw BER; upgrade to BCH-4/BCH-6, cool T_sink, or use wider 64nm bitline pitch (14B2)",
            ),
            4 => (
                "3D Hotspot ΔT Rise",
                "Peak Base MAC temperature rise above sink; lower clock/Vdd, cool T_sink, or use Dist16 TSVs",
            ),
            5 => (
                "3D PDN Peak IR-Drop",
                "Supply droop from C4 bumps to top ROM tier; raise Vdd, lower T_sink, or switch to Dist16 TSVs",
            ),
            6 => (
                "Suhir Wafer CTE Warpage",
                "Si/Cu-BEOL CTE mismatch cooldown bow; reduce stack height (6H->4H) or reduce Base die area",
            ),
            _ => (
                "10K All-In SoM BOM",
                "Volume board + 3D-IC + NRE cost; reduce stack tiers, keep Via-Only 1x mask, or use mature Base node",
            ),
        };
        format!(
            "{title} [{status}]: {} (limit {} · {}) — {hint}",
            g.value_str,
            g.limit_str,
            p.corner.code()
        )
    }
}

/// Compact multi-line failure diagnostic summary shown in the Codex Live Diff card when `pass_count < 8`.
pub fn build_failure_diagnosis_text(lang: UiLang, p: &DesignParams, sol: &Tier0Solution) -> String {
    let mut lines: Vec<String> = Vec::new();
    for (idx, g) in sol.gates.iter().enumerate() {
        if g.pass {
            continue;
        }
        let line = if lang.is_zh() {
            match idx {
                0 => format!("• 容量 {} < {}：增层数(4H→6H)或切 Q2 量化", g.value_str, g.limit_str),
                1 => format!(
                    "• 5FPS {} ({})：{} 降频/算力不足 → 提主频/Vdd 或换 7nm",
                    g.value_str,
                    g.limit_str,
                    p.corner.code()
                ),
                2 => format!("• TTFT {} ({})：增大 Base MAC 或提高主频", g.value_str, g.limit_str),
                3 => format!("• ECC {} ({})：升级 BCH-4/6 或加宽位线节距(14B2)", g.value_str, g.limit_str),
                4 => format!("• 温升 {} ({})：降主频/Vdd 或降散热温 T_sink", g.value_str, g.limit_str),
                5 => format!(
                    "• 压降 {} ({})：{} 低压高阻致压降超限 → 提 Vdd/降 T_sink",
                    g.value_str,
                    g.limit_str,
                    p.corner.code()
                ),
                6 => format!("• 翘曲 {} ({})：减堆叠层数(6H→4H)或缩芯片面积", g.value_str, g.limit_str),
                _ => format!("• BOM {} ({})：减层数/用单通孔(1×)或成熟底层工艺", g.value_str, g.limit_str),
            }
        } else {
            match idx {
                0 => format!("• CAP {} ({}): add stack tiers or Q2 quant", g.value_str, g.limit_str),
                1 => format!(
                    "• 5FPS {} ({}): {} derating -> raise clk/Vdd or 7nm Base",
                    g.value_str,
                    g.limit_str,
                    p.corner.code()
                ),
                2 => format!("• TTFT {} ({}): enlarge MAC or boost clock", g.value_str, g.limit_str),
                3 => format!("• ECC {} ({}): use BCH-4/6 or 64nm BEOL 14B2", g.value_str, g.limit_str),
                4 => format!("• ΔT {} ({}): lower clk/Vdd or cool T_sink", g.value_str, g.limit_str),
                5 => format!(
                    "• IR {} ({}): {} droop high -> raise Vdd or Dist16 TSV",
                    g.value_str,
                    g.limit_str,
                    p.corner.code()
                ),
                6 => format!("• BOW {} ({}): lower stack height (6H->4H) or area", g.value_str, g.limit_str),
                _ => format!("• BOM {} ({}): fewer tiers or Via-Only 1x mask", g.value_str, g.limit_str),
            }
        };
        lines.push(line);
        if lines.len() >= 3 {
            let total_failed = sol.gates.iter().filter(|g| !g.pass).count();
            if total_failed > 3 {
                let extra = total_failed - 3;
                lines.push(if lang.is_zh() {
                    format!("…另有 {extra} 项未通过，点击顶部红灯胶囊查看详情")
                } else {
                    format!("…+{extra} more failing gate(s) — click red top chips")
                });
            }
            break;
        }
    }
    lines.join("\n")
}

/// Tailored prompt sent to local Codex when user clicks `✦ Diagnose & Fix` on a failing design.
pub fn build_diagnose_fix_prompt(lang: UiLang, p: &DesignParams, sol: &Tier0Solution) -> String {
    let failed: Vec<String> = sol
        .gates
        .iter()
        .filter(|g| !g.pass)
        .map(|g| format!("{}={} (limit {})", g.name, g.value_str, g.limit_str))
        .collect();
    let list = if failed.is_empty() {
        "none".to_string()
    } else {
        failed.join("; ")
    };
    if lang.is_zh() {
        format!(
            "当前方案 `{}` 在工艺角 `{}` 下有 {}/8 门限未通过：{}。请先调用 rom_get_design_state，然后用 EE 研一学生能立刻看懂的大白话分点解释每个失败门限的物理根因，并调用 MCP 工具或给出最优参数修复方案使 8/8 门限全部通过（请全程使用简体中文回复）。",
            p.summary_tag(),
            p.corner.full_label(),
            8usize.saturating_sub(sol.pass_count),
            list
        )
    } else {
        format!(
            "Active profile `{}` at corner `{}` is failing {}/8 gates: {}. Call rom_get_design_state first, then explain the EE physical root cause of each failing gate in clear, approachable terms and propose or apply an MCP fix to reach 8/8 PASS.",
            p.summary_tag(),
            p.corner.full_label(),
            8usize.saturating_sub(sol.pass_count),
            list
        )
    }
}
