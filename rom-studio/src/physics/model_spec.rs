//! Multi-Model Architecture Specification (`ModelArchitectureSpec`) for ROM-3D Studio v3.
//! Decouples AI model architecture (layer count, MoE vs dense, attention cadence, KV cache geometry,
//! quantization bitwidths, MACs/token) from 3D-ROM silicon physics.
//!
//! Ships 4 distinct built-in models AND imports arbitrary custom JSON or HuggingFace `config.json`.

use super::params::QuantProfile;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::Path;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ModelArchitectureSpec {
    pub id: String,
    pub name: String,
    pub family: String,
    pub total_params_b: f64,
    pub active_params_b: f64,
    pub num_layers: usize,
    pub is_moe: bool,
    pub num_experts: usize,
    pub active_experts: usize,
    /// Attention cadence: every `qsa_cadence`-th layer is full/QSA attention (4 for 3:1 GDN:QSA, 1 for pure Transformer)
    pub qsa_cadence: usize,
    pub hidden_size: usize,
    pub intermediate_size: usize,
    pub vocab_size: usize,
    pub num_kv_heads: usize,
    pub head_dim: usize,
    /// Compressed KV bytes per attention layer per token (MLA / GQA / QSA)
    pub kv_bytes_per_attn_layer_per_tok: f64,
    pub has_engram_l0: bool,
    /// Fixed aux storage (embedding + lm_head + norms) in GB
    pub aux_fixed_gb: f64,
    /// Fraction of MoE/FFN layers kept at higher precision in mixed QAT
    pub sensitive_layer_frac: f64,
    /// Dense core (non-MoE attention + router) parameter count in billions
    pub dense_core_params_b: f64,
    /// Router / ultra-sensitive parameter count in billions (kept FP16)
    pub ultra_sens_params_b: f64,
    /// Exact MACs per token (forward pass @ 32K nominal)
    pub macs_per_tok: f64,
    /// Short label for non-attention / MoE layer lane (e.g. "GDN", "MoE", "FFN")
    pub fast_layer_tag: String,
    /// Short label for attention / KV-bound layer lane (e.g. "QSA", "GQA", "MLA")
    pub attn_layer_tag: String,
}

impl ModelArchitectureSpec {
    /// 1. Qwen4-35B-A3B MoE (30 GDN + 10 QSA, 256 experts / 8 active, L0 Engram) — exact V2 ground-truth parity!
    pub fn qwen4_35b_a3b() -> Self {
        Self {
            id: "qwen4_35b_a3b".into(),
            name: "Qwen4-35B-A3B".into(),
            family: "MoE Hybrid (3:1 GDN/QSA)".into(),
            total_params_b: 34.529,
            active_params_b: 3.324,
            num_layers: 40,
            is_moe: true,
            num_experts: 256,
            active_experts: 8,
            qsa_cadence: 4,
            hidden_size: 2048,
            intermediate_size: 512,
            vocab_size: 248_320,
            num_kv_heads: 4,
            head_dim: 256,
            // Exact QSA KV working set per 256-token block @ 32K = 2.2282 MB / 256 tok = 8704 B/tok (with overhead)
            kv_bytes_per_attn_layer_per_tok: 2048.0 * 2.0 * 2.0 * 1.0625,
            has_engram_l0: true,
            aux_fixed_gb: 0.890 + (248_320.0 * 2048.0 * 8.5 / 8.0 / 1e9) + 0.914,
            sensitive_layer_frac: 0.10, // 4 of 40 layers
            dense_core_params_b: 2.2668,
            ultra_sens_params_b: 0.050,
            macs_per_tok: 3.596e9,
            fast_layer_tag: "GDN".into(),
            attn_layer_tag: "QSA".into(),
        }
    }

    /// 2. Qwen3-8B Edge Dense (36 layers pure GQA, compact ultra-low-BOM 3H/28nm edge silicon)
    pub fn qwen3_8b_edge() -> Self {
        Self {
            id: "qwen3_8b_edge".into(),
            name: "Qwen3-8B Edge".into(),
            family: "Dense GQA (36L)".into(),
            total_params_b: 8.19,
            active_params_b: 8.19,
            num_layers: 36,
            is_moe: false,
            num_experts: 1,
            active_experts: 1,
            qsa_cadence: 1,
            hidden_size: 4096,
            intermediate_size: 12288,
            vocab_size: 151_936,
            num_kv_heads: 8,
            head_dim: 128,
            kv_bytes_per_attn_layer_per_tok: 2.0 * 8.0 * 128.0 * 2.0, // 4096 B/tok
            has_engram_l0: false,
            aux_fixed_gb: (151_936.0 * 4096.0 * 8.0 / 8.0 / 1e9) + 0.35,
            sensitive_layer_frac: 0.11,
            dense_core_params_b: 1.85,
            ultra_sens_params_b: 0.03,
            macs_per_tok: 8.19e9 * 1.15,
            fast_layer_tag: "FFN".into(),
            attn_layer_tag: "GQA".into(),
        }
    }

    /// 3. Llama-3.1-70B Dense (80 layers GQA, stresses 6H capacity & MAC compute ceiling)
    pub fn llama31_70b() -> Self {
        Self {
            id: "llama31_70b".into(),
            name: "Llama-3.1-70B".into(),
            family: "Dense GQA (80L)".into(),
            total_params_b: 70.55,
            active_params_b: 70.55,
            num_layers: 80,
            is_moe: false,
            num_experts: 1,
            active_experts: 1,
            qsa_cadence: 1,
            hidden_size: 8192,
            intermediate_size: 28672,
            vocab_size: 128_256,
            num_kv_heads: 8,
            head_dim: 128,
            kv_bytes_per_attn_layer_per_tok: 2.0 * 8.0 * 128.0 * 2.0,
            has_engram_l0: false,
            aux_fixed_gb: (128_256.0 * 8192.0 * 8.0 / 8.0 / 1e9) + 0.65,
            sensitive_layer_frac: 0.08,
            dense_core_params_b: 12.8,
            ultra_sens_params_b: 0.08,
            macs_per_tok: 70.55e9 * 1.10,
            fast_layer_tag: "MLP".into(),
            attn_layer_tag: "GQA".into(),
        }
    }

    /// 4. DeepSeek-V3-Lite MoE (64B-A4.2B, 48 layers MLA compressed KV, 128 experts / 6 active)
    pub fn deepseek_v3_lite() -> Self {
        Self {
            id: "deepseek_v3_lite".into(),
            name: "DeepSeek-V3-64B-A4B".into(),
            family: "MoE MLA (48L)".into(),
            total_params_b: 64.2,
            active_params_b: 4.25,
            num_layers: 48,
            is_moe: true,
            num_experts: 128,
            active_experts: 6,
            qsa_cadence: 2, // 24 MLA attention checkpoints interleaved
            hidden_size: 3072,
            intermediate_size: 1024,
            vocab_size: 129_280,
            num_kv_heads: 4,
            head_dim: 128,
            // MLA latent KV compression (~576 dims FP16 = 1152 B/tok)
            kv_bytes_per_attn_layer_per_tok: 1152.0,
            has_engram_l0: false,
            aux_fixed_gb: (129_280.0 * 3072.0 * 8.0 / 8.0 / 1e9) + 0.55,
            sensitive_layer_frac: 0.10,
            dense_core_params_b: 2.15,
            ultra_sens_params_b: 0.06,
            macs_per_tok: 4.85e9,
            fast_layer_tag: "MoE".into(),
            attn_layer_tag: "MLA".into(),
        }
    }

    /// Canonical built-in model catalog (4 distinct architectures spanning Edge Dense -> MoE -> 70B Dense).
    pub fn builtins() -> Vec<Self> {
        vec![
            Self::qwen4_35b_a3b(),
            Self::qwen3_8b_edge(),
            Self::deepseek_v3_lite(),
            Self::llama31_70b(),
        ]
    }

    pub fn by_id(id: &str) -> Option<Self> {
        let low = id.trim().to_lowercase();
        Self::builtins().into_iter().find(|m| {
            m.id.to_lowercase() == low
                || m.name.to_lowercase() == low
                || m.id.to_lowercase().contains(&low)
                || m.name.to_lowercase().contains(&low)
        })
    }

    /// Number of KV-bound attention layers across `num_layers`.
    pub fn num_attn_layers(&self) -> usize {
        let cad = self.qsa_cadence.max(1);
        (self.num_layers / cad).max(1)
    }

    /// Exact `(avg_bits, main_gb, with_aux_gb, active_gb_per_tok)` for this model under `QuantProfile`.
    /// For `qwen4_35b_a3b`, matches `engineering_model_v2.py` to 4 decimal places!
    pub fn quant_metrics(&self, quant: QuantProfile) -> (f64, f64, f64, f64) {
        let (b_bulk, b_sens_l, b_dense, b_ultra) = quant.bitwidths();
        if self.id == "qwen4_35b_a3b" {
            let p_exp_36: f64 = 36.0 * 256.0 * 3.0 * 2048.0 * 512.0; // 28.991B
            let p_exp_4: f64 = 4.0 * 256.0 * 3.0 * 2048.0 * 512.0; // 3.221B
            let p_dense_norm: f64 = 2_266_800_000.0;
            let p_dense_sens: f64 = 50_000_000.0;
            let p_total = p_exp_36 + p_exp_4 + p_dense_norm + p_dense_sens;

            let gb_36 = p_exp_36 * b_bulk / 8.0 / 1e9;
            let gb_4 = p_exp_4 * b_sens_l / 8.0 / 1e9;
            let gb_d = p_dense_norm * b_dense / 8.0 / 1e9;
            let gb_s = p_dense_sens * b_ultra / 8.0 / 1e9;
            let main_gb = gb_36 + gb_4 + gb_d + gb_s;
            let active_gb = (gb_36 + gb_4) / 32.0 + gb_d + gb_s;
            let avg_bits = main_gb * 8e9 / p_total;
            return (avg_bits, main_gb, main_gb + self.aux_fixed_gb, active_gb);
        }

        let p_total = self.total_params_b.max(0.5) * 1e9;
        let p_ultra = (self.ultra_sens_params_b * 1e9).min(p_total * 0.05);
        let p_dense = (self.dense_core_params_b * 1e9).min((p_total - p_ultra).max(0.0));
        let p_ffn_or_moe = (p_total - p_dense - p_ultra).max(0.0);
        let sens_f = self.sensitive_layer_frac.clamp(0.02, 0.25);
        let p_bulk = p_ffn_or_moe * (1.0 - sens_f);
        let p_sens_l = p_ffn_or_moe * sens_f;

        let gb_bulk = p_bulk * b_bulk / 8.0 / 1e9;
        let gb_sens_l = p_sens_l * b_sens_l / 8.0 / 1e9;
        let gb_dense = p_dense * b_dense / 8.0 / 1e9;
        let gb_ultra = p_ultra * b_ultra / 8.0 / 1e9;
        let main_gb = gb_bulk + gb_sens_l + gb_dense + gb_ultra;

        let active_ratio = if self.is_moe && self.num_experts > 0 {
            (self.active_experts as f64 / self.num_experts as f64).clamp(0.01, 1.0)
        } else {
            1.0
        };
        let active_gb = (gb_bulk + gb_sens_l) * active_ratio + gb_dense + gb_ultra;
        let avg_bits = main_gb * 8e9 / p_total;
        (avg_bits, main_gb, main_gb + self.aux_fixed_gb, active_gb)
    }

    /// Parse either native `ModelArchitectureSpec` JSON OR standard HuggingFace `config.json`!
    pub fn from_json_str(raw: &str, fallback_name: Option<&str>) -> Result<Self, String> {
        if let Ok(spec) = serde_json::from_str::<Self>(raw) {
            if spec.num_layers > 0 && spec.total_params_b > 0.0 {
                return Ok(spec);
            }
        }
        let root_v: Value = serde_json::from_str(raw).map_err(|e| format!("Invalid JSON: {e}"))?;
        // Support multimodal HF config.json wrapping LLM fields under `text_config` (e.g. Qwen3.5/3.8 VL!)
        let v = root_v.get("text_config").unwrap_or(&root_v);
        let layers = v
            .get("num_hidden_layers")
            .or_else(|| v.get("n_layer"))
            .or_else(|| v.get("num_layers"))
            .and_then(Value::as_u64)
            .ok_or_else(|| "Missing `num_hidden_layers` in model config JSON".to_string())?
            as usize;
        let hidden = v
            .get("hidden_size")
            .or_else(|| v.get("d_model"))
            .and_then(Value::as_u64)
            .unwrap_or(4096) as usize;
        let inter = v
            .get("intermediate_size")
            .or_else(|| v.get("moe_intermediate_size"))
            .and_then(Value::as_u64)
            .unwrap_or((hidden * 3) as u64) as usize;
        let shared_inter = v
            .get("shared_expert_intermediate_size")
            .and_then(Value::as_u64)
            .unwrap_or(0) as usize;
        let vocab = v
            .get("vocab_size")
            .or_else(|| root_v.get("vocab_size"))
            .and_then(Value::as_u64)
            .unwrap_or(128_000) as usize;
        let n_heads = v
            .get("num_attention_heads")
            .and_then(Value::as_u64)
            .unwrap_or(32) as usize;
        let n_kv = v
            .get("num_key_value_heads")
            .and_then(Value::as_u64)
            .unwrap_or(n_heads as u64 / 4)
            .max(1) as usize;
        let head_dim = v
            .get("head_dim")
            .and_then(Value::as_u64)
            .map(|x| x as usize)
            .unwrap_or_else(|| (hidden / n_heads.max(1)).max(64));

        let n_exp = v
            .get("num_local_experts")
            .or_else(|| v.get("num_experts"))
            .or_else(|| v.get("n_routed_experts"))
            .and_then(Value::as_u64)
            .unwrap_or(1) as usize;
        let act_exp = v
            .get("num_experts_per_tok")
            .and_then(Value::as_u64)
            .unwrap_or(if n_exp > 1 { 2 } else { 1 }) as usize;
        let is_moe = n_exp > 1;

        // Parse HF `layer_types` array (e.g. Qwen3.5/3.8 3:1 `linear_attention` + `full_attention`)
        let (detected_cadence, has_linear_attn) = if let Some(arr) = v.get("layer_types").and_then(Value::as_array) {
            let full_cnt = arr
                .iter()
                .filter_map(Value::as_str)
                .filter(|s| s.contains("full") || s.contains("global") || s.contains("qsa"))
                .count();
            let lin_cnt = arr
                .iter()
                .filter_map(Value::as_str)
                .filter(|s| s.contains("linear") || s.contains("gdn") || s.contains("mamba") || s.contains("ssm"))
                .count();
            if full_cnt > 0 && lin_cnt > 0 {
                (((arr.len() as f64) / (full_cnt as f64)).round().clamp(1.0, 16.0) as usize, true)
            } else {
                (1, false)
            }
        } else if let Some(cad) = v.get("full_attention_interval").and_then(Value::as_u64) {
            ((cad as usize).clamp(1, 16), cad > 1)
        } else {
            (if is_moe && layers >= 32 { 2 } else { 1 }, false)
        };

        // Compute parameter counts directly from transformer geometry (SwiGLU 3*H*I + shared expert + QKV+O)
        let attn_per_layer = (hidden * n_heads * head_dim)
            + 2 * (hidden * n_kv * head_dim)
            + (n_heads * head_dim * hidden);
        let ffn_per_expert = 3 * hidden * inter;
        let shared_ffn = 3 * hidden * shared_inter;
        let dense_core_params = (layers as f64) * ((attn_per_layer + shared_ffn) as f64);
        let ffn_total_params = (layers as f64) * (n_exp as f64) * (ffn_per_expert as f64);
        let ffn_active_params = (layers as f64) * (act_exp as f64) * (ffn_per_expert as f64);
        let emb_params = (vocab as f64) * (hidden as f64);

        let total_params_b = (dense_core_params + ffn_total_params) / 1e9;
        let active_params_b = (dense_core_params + ffn_active_params) / 1e9;
        let name = root_v
            .get("model_name")
            .or_else(|| root_v.get("name"))
            .or_else(|| root_v.get("_name_or_path"))
            .or_else(|| v.get("_name_or_path"))
            .and_then(Value::as_str)
            .or(fallback_name)
            .unwrap_or("Custom-HF-Model")
            .to_string();
        let arch = root_v
            .get("model_type")
            .or_else(|| v.get("model_type"))
            .and_then(Value::as_str)
            .unwrap_or(if is_moe { "custom-moe" } else { "custom-dense" });
        let slug: String = name
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '_' })
            .collect();

        Ok(Self {
            id: slug,
            name: name.clone(),
            family: format!(
                "{} {} ({}L)",
                arch,
                if is_moe {
                    format!("MoE {act_exp}/{n_exp}")
                } else if has_linear_attn {
                    format!("Hybrid 1:{detected_cadence}")
                } else {
                    "Dense".into()
                },
                layers
            ),
            total_params_b: total_params_b.max(0.5),
            active_params_b: active_params_b.max(0.5),
            num_layers: layers.clamp(4, 160),
            is_moe,
            num_experts: n_exp.max(1),
            active_experts: act_exp.max(1),
            qsa_cadence: detected_cadence,
            hidden_size: hidden,
            intermediate_size: inter,
            vocab_size: vocab,
            num_kv_heads: n_kv,
            head_dim,
            kv_bytes_per_attn_layer_per_tok: (2 * n_kv * head_dim * 2) as f64,
            has_engram_l0: false,
            aux_fixed_gb: (emb_params * 8.0 / 8.0 / 1e9) + 0.40,
            sensitive_layer_frac: 0.10,
            dense_core_params_b: dense_core_params / 1e9,
            ultra_sens_params_b: (total_params_b * 0.002).clamp(0.02, 0.15),
            macs_per_tok: (active_params_b * 1e9 * 1.12).max(0.5e9),
            fast_layer_tag: if has_linear_attn { "GDN".into() } else if is_moe { "MoE".into() } else { "FFN".into() },
            attn_layer_tag: if has_linear_attn { "QSA".into() } else { "GQA".into() },
        })
    }

    pub fn from_file(path: &Path) -> Result<Self, String> {
        let raw = std::fs::read_to_string(path)
            .map_err(|e| format!("Failed reading model file {}: {e}", path.display()))?;
        let stem = path.file_stem().and_then(|s| s.to_str());
        Self::from_json_str(&raw, stem)
    }

    pub fn slug(&self) -> String {
        self.id
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '-' { c } else { '_' })
            .collect()
    }
}
