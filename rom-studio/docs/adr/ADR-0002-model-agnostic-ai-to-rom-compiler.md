# ADR-0002: Model-Agnostic AI-to-3D-ROM Compiler & HuggingFace Ingestion

- **Status:** Accepted (Implemented in v3; Verified by `veteran-eda-tool-critic` Gate `G1.2: PASS`)
- **Date:** 2026-12-19
- **Primary Code:**
  - `src/physics/model_spec.rs`
  - `src/physics/params.rs`
  - `src/physics/tier0_system.rs`
  - `src/widgets/workspace_modal.rs`
  - `projects/models/*.json`

---

## 1. Context

In ROM-3D Studio v2, the entire solver pipeline was hardcoded around a single flagship target (**Qwen4-16B Dense** — 40 layers, fixed weight GB, fixed `TimeCursor` layer indices). That design failed a fundamental requirement of a reusable Model-to-ROM compiler startup: **every new model generation (Dense or MoE, 7B to 70B+, different layer depths, KV head ratios, and quantization sensitivity profiles) must recompile cleanly onto the same or re-sized Compute Base Die without rewriting solver code.**

---

## 2. Decision

Introduce `ModelArchitectureSpec` (`src/physics/model_spec.rs`) as a first-class input to `DesignParams` and drive **every** downstream physics, capacity, timing, floorplan, and signoff calculation from it.

### Core Design
1. **Built-In Model Library (`>= 4` Diverse Architectures):**
   - `Qwen4-16B` (Dense 40L, 16B params — baseline Skydive target)
   - `Qwen3-8B` (Dense 36L, 8B params — compact edge deployment)
   - `Llama-3.1-8B` (Dense 32L, GQA 8 KV heads)
   - `Mixtral-8x7B` (MoE 32L, 46.7B total / 12.9B active params, 2-of-8 routed experts)
2. **Direct HuggingFace `config.json` Importer (`ModelArchitectureSpec::from_hf_config_str`):**
   - Parses standard HF fields (`architectures`, `num_hidden_layers`, `hidden_size`, `intermediate_size`, `num_attention_heads`, `num_key_value_heads`, `vocab_size`, `num_local_experts`, `num_experts_per_tok`, `moe_intermediate_size`).
   - Derives exact total parameter count, active parameter count per decode token, KV-cache footprint per token, sensitive-layer / ultra-sensitive parameter fractions (embeddings, norms, router/head weights pinned to Base SRAM), and compute MACs/token.
   - Bundled sample HF configs under `projects/models/` (`mistral_small_24b_hf_config.json`, `mixtral_8x7b_moe_hf_config.json`) load live via both GUI (`WorkspaceModal` → `AI Models & HF`) and Codex MCP (`rom_model_import_hf`, `rom_model_select`).
3. **End-to-End Physical Coupling:**
   - **Capacity & Via-Only Mode:** Weight footprint `GB = total_params * bits / 8 + ECC + redundancy` checks physical ROM tile capacity across `2H/4H/6H` stacks and via-only vs. transistor-ROM density.
   - **MoE vs. Dense Compute/Bandwidth Coupling:** Active parameters govern per-token ROM read traffic and MAC utilization; total parameters govern ROM stack die count (`H`) and wafer cost.
   - **Model-Agnostic `TimeCursor`:** Layer execution timeline, KV-cache overlap, active ROM bank/die trace (`sample.active_die`), and instantaneous power waveform adapt automatically to `model.num_layers` (e.g., 32L, 36L, 40L, 80L).
   - **Tier-2 Signoff Coupling:** Generated physical ROM address maps, QAT constraints, and RTL validation vectors reflect the active model's exact layer topology.

---

## 3. Consequences

### Positive
- Switching models (e.g., `Qwen4-16B` → `Qwen3-8B` → imported HF `Mistral` → `Mixtral-8x7B MoE`) updates capacity, BOM, stack height feasibility, TTFT, 5fps token/s, `TimeCursor`, and Pareto frontiers instantaneously without code changes.
- Enables true **Hardware–Kernel–Model Co-Optimization**: architects can hold the Compute Base Die constant and evaluate next-generation LLM weights as drop-in ROM stack revisions.

### Trade-offs & Known v3.1 Refinements (`P2-03`)
- Bundled sample `projects/models/mistral_small_24b_hf_config.json` currently sets `intermediate_size: 14336` (~10.9B derived params) instead of true Mistral-Small-24B `32768` (~24B); v3.1 will update the sample JSON so its filename and derived parameter count match exactly.
- Current HF parser supports standard Llama/Qwen/Mistral/Mixtral schemas; v3.1 will add DeepSeek MLA (`kv_lora_rank`) and hybrid SSM/Mamba layer schemas.
