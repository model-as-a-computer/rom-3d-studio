# ADR-0003: Local-Only OpenAI Codex Integration, 17-Tool MCP Bridge & Host Security Boundary

- **Status:** Accepted *(Implemented in v3; Gate `G5.1: PARTIAL` — v3.1 async approval resume pending)*
- **Date:** 2026-12-19
- **Inspired By:** Aisle Studio ADR-0003 (Host-Owned Capability & Approval Boundary)
- **Primary Code:**
  - `src/codex_bridge/security.rs`
  - `src/codex_bridge/codex_client.rs`
  - `src/codex_bridge/mcp_server.rs`
  - `src/codex_bridge/mod.rs`
  - `src/bin/rom_mcp_bridge.rs`
  - `src/widgets/agent_pane.rs`
  - `src/widgets/approval_modal.rs`
  - `src/widgets/agent_onboarding.rs`
  - `tests/codex_live_e2e.rs`

---

## 1. Context

An agentic EDA tool must let an AI agent inspect physics, manipulate design parameters, load models, run Tier-1 verification, navigate 2D/3D views, and trigger Tier-2 tapeout exports—**without**:
1. Asking engineers to paste cloud API keys into desktop forms or leaking host environment secrets to child processes.
2. Bundling competing agent runtimes or ad-hoc prompt wrappers that diverge from the user's authenticated CLI workflow.
3. Allowing an LLM (or prompt-injected file/config) to silently overwrite protected golden baselines (`main`) or write signoff tapeout artifacts to disk without explicit human operator approval.

---

## 2. Decision

### 2.1 Local-Only OpenAI Codex Runtime
- ROM-3D Studio integrates **exclusively** with the user's pre-authenticated local OpenAI Codex CLI (`codex app-server` over JSON-RPC stdio, verified on `codex-cli 0.179.0`).
- Zero cloud API key entry forms, zero secondary agent engines (no Octos, no Claude Code).
- On launch (and via `AgentOnboardingModal`), `qualify_local_codex()` verifies binary availability, version, and local login session before enabling live turns.

### 2.2 17-Tool Full-Lifecycle MCP Bridge (`rom_mcp_bridge` → Unix Control Socket)
- Codex spawns `rom_mcp_bridge` as a stdio MCP server, which bridges JSON-RPC `tools/call` requests to the running GUI host over an owner-only (`0600`) Unix domain socket (`ROM_CONTROL_SOCK`).
- All 17 tools span the full EDA lifecycle and are classified in the host-owned `ToolRegistry` into 4 immutable `SafetyTier`s:
  - **`ReadOnly` (6 tools):** `rom_get_state`, `rom_probe_spatial`, `rom_query_pareto`, `rom_project_list`, `rom_model_list`, `rom_profile_compare`
  - **`DraftMutation` (7 tools):** `rom_set_params`, `rom_set_constraints`, `rom_set_viewport`, `rom_set_time_cursor`, `rom_model_select`, `rom_model_import_hf`, `rom_project_save`
  - **`ComputeJob` (2 tools):** `rom_run_tier1_verify`, `rom_sweep_pareto` *(host explicitly releases `SharedHostState` mutex during Tier-1 compute so GUI stays responsive)*
  - **`RequiresApproval` (2 tools):** `rom_commit_branch`, `rom_export_tier2_signoff`

### 2.3 Host-Enforced Security Invariants (ADR-0003)
1. **Sanitized Child Environment Allowlist (`apply_sanitized_env`):** Clears all environment variables (`env_clear()`) and forwards only `INHERITED_ENV_KEYS` (`PATH`, `HOME`, `CODEX_HOME`, `XDG_*`, locale) — stripping any host cloud/AWS/GitHub/API secrets.
2. **Owner-Only Socket & Audit Log (`0600`):** Runtime Unix socket and JSONL security audit trail are created with strict `0600` permissions.
3. **Per-Session Capability Token & Fence Generation:** Every bridge request must carry the 48-hex-char cryptographic `ROM_AGENT_CAPABILITY`, `ROM_SESSION_ID`, and monotonic `ROM_FENCE_GEN`.
4. **Anti-Spoofing Tool Registry:** Any incoming MCP argument containing client-supplied `safety_tier` / `approved` overrides is unconditionally rejected; safety classification is resolved solely from the host's compiled `ToolRegistry`.
5. **Default-Deny Operator Approval Gate (`ApprovalModal`):** `RequiresApproval` calls cannot execute directly; they enqueue a structured `PendingApproval` into the centered, scrimmed host `ApprovalModal` showing exact target, parameters, and diff summary.

---

## 3. Consequences

### Positive
- End-to-end live Codex turns and 17-tool MCP roundtrips pass automated verification (`tests/codex_live_e2e.rs` and `v3_kf13`→`v3_kf14`).
- Prompt injection or rogue tool calls cannot overwrite `main` or emit signoff artifacts without an interactive human Approve click.

### Remaining v3.1 Gaps (`G5.1: PARTIAL`)
The independent V3 critic rated Gate `G5.1` as **`PARTIAL`** (13/15 on D5) due to three concrete gaps targeted for v3.1:
1. **`P1-03` — Synchronous `APPROVAL_REQUIRED` Without Async Codex Turn Resume (`src/codex_bridge/mcp_server.rs:732-775`, `src/main.rs:2639-2652`):** Currently, when Codex calls a `RequiresApproval` tool, the socket server immediately returns `isError: true` (`APPROVAL_REQUIRED`) while opening `ApprovalModal`. Clicking **Approve** executes the action in the GUI out-of-band, but Codex's active turn is not resumed with the result. **v3.1 Fix:** Park the per-request control-socket worker thread on a `Condvar` (with timeout) until the human clicks Approve/Deny, then return the real JSON execution payload or explicit denial directly to Codex's waiting `tools/call`.
2. **`P1-04` — MCP `rom_project_save` Resets Dragged Splitters (`src/codex_bridge/mcp_server.rs:1340`):** `SharedHostState` does not mirror `StudioState.layout`, so agent-initiated saves write `LayoutPrefs::default()`. **v3.1 Fix:** Mirror `st.layout` into `SharedHostState` on every splitter commit.
3. **`P1-06` — `AgentPane` Transcript Scrollback & Turn Controls (`src/widgets/agent_pane.rs:123-128, 164-179`):** Transcript currently renders 16 static view slots (truncating the 48-entry buffer) and lacks a `Stop/Cancel` button for in-flight turns and a `Copy` message action. *(Note: the critic's minor `P2-04` finding — stale `"ROM-3D Studio v2"` in `codex_client.rs:191, 400` — has already been patched to `"ROM-3D Studio v3"`.)*
