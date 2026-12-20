//! Real Local OpenAI Codex (`codex app-server --stdio`) JSON-RPC 2.0 Transport — Codex ONLY!
//! Mirrors Aisle Studio (`dorobot-agent-bridge/src/transports/codex.rs`) faithfully:
//! - Auto-probes local `codex` binary and runs `initialize` -> `initialized` -> `account/read` -> `model/list`
//! - Injects `rom-studio --mcp-bridge` via `-c mcp_servers.rom_studio.*` TOML CLI overrides
//! - Enforces dual-level sandbox (`"read-only"` in `thread/start`, `{"type":"readOnly","networkAccess":false}` in `turn/start`)
//! - Default-denies server-initiated shell/file approvals so Codex acts strictly through the Host MCP ToolRegistry
//! - Streams live `AssistantDelta`, `ToolStarted`, `ToolFinished`, `TurnCompleted`, and `Error` events to Makepad!

use super::mcp_server::{ControlSocketServer, HostRomDispatcher};
use super::security::{
    apply_sanitized_env, BridgeCredentials, ENV_AGENT_CAPABILITY, ENV_CONTROL_SOCK, ENV_FENCE_GEN,
    ENV_SESSION_ID,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CodexQualification {
    pub found: bool,
    pub binary_path: String,
    pub version: String,
    pub initialized: bool,
    pub init_latency_ms: u64,
    pub authenticated: bool,
    pub account_summary: String,
    pub models: Vec<String>,
    pub selected_model: String,
    pub reasoning_effort: String,
    pub trace_line: String,
    pub error: Option<String>,
}

impl Default for CodexQualification {
    fn default() -> Self {
        Self {
            found: false,
            binary_path: String::new(),
            version: "not probed".into(),
            initialized: false,
            init_latency_ms: 0,
            authenticated: false,
            account_summary: "Not checked".into(),
            models: vec!["gpt-5.4".into(), "gpt-5.3-codex".into(), "gpt-5.4-mini".into()],
            selected_model: "gpt-5.4".into(),
            reasoning_effort: "high".into(),
            trace_line: "Pending local codex app-server probe...".into(),
            error: None,
        }
    }
}

#[derive(Clone, Debug)]
pub enum CodexUiEvent {
    QualificationDone(CodexQualification),
    SessionStarted { thread_id: String, model: String },
    AssistantDelta(String),
    AssistantFinal(String),
    McpToolStarted { tool: String, args_brief: String },
    McpToolFinished { tool: String, ok: bool, summary: String },
    TurnCompleted { status: String },
    Error(String),
}

/// Auto-discover local `codex` binary across PATH, `~/.local/bin/codex`, Homebrew, `/usr/local/bin`.
pub fn find_local_codex_binary() -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(home) = std::env::var("HOME") {
        candidates.push(PathBuf::from(format!("{home}/.local/bin/codex")));
    }
    candidates.push(PathBuf::from("/opt/homebrew/bin/codex"));
    candidates.push(PathBuf::from("/usr/local/bin/codex"));
    if let Ok(out) = Command::new("which").arg("codex").output() {
        if out.status.success() {
            let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !s.is_empty() {
                candidates.insert(0, PathBuf::from(s));
            }
        }
    }
    candidates.into_iter().find(|p| p.exists() && p.is_file())
}

fn read_codex_version(bin: &Path) -> String {
    Command::new(bin)
        .arg("--version")
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "codex-cli".into())
}

fn escape_toml_string(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Spawn `codex app-server`, run `initialize` -> `initialized` -> `account/read` -> `model/list`,
/// and cleanly shut down the qualification probe process.
pub fn qualify_codex_native(custom_path: Option<&Path>) -> CodexQualification {
    let bin = custom_path
        .map(PathBuf::from)
        .filter(|p| p.exists())
        .or_else(find_local_codex_binary);
    let Some(bin_path) = bin else {
        return CodexQualification {
            found: false,
            error: Some("Local `codex` CLI not found in PATH or ~/.local/bin/codex. Install Codex CLI or continue in Offline EDA Mode.".into()),
            trace_line: "Probe failed: codex binary not found".into(),
            ..Default::default()
        };
    };

    let version = read_codex_version(&bin_path);
    let t0 = Instant::now();
    let mut cmd = Command::new(&bin_path);
    cmd.arg("app-server")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            return CodexQualification {
                found: true,
                binary_path: bin_path.display().to_string(),
                version,
                error: Some(format!("Failed to spawn `codex app-server`: {e}")),
                trace_line: format!("spawn error: {e}"),
                ..Default::default()
            };
        }
    };

    let mut stdin = child.stdin.take().unwrap();
    let stdout = child.stdout.take().unwrap();
    let (tx, rx) = mpsc::channel::<Value>();
    std::thread::spawn(move || {
        let reader = BufReader::new(stdout);
        for line in reader.lines().map_while(Result::ok) {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            if let Ok(val) = serde_json::from_str::<Value>(trimmed) {
                if tx.send(val).is_err() {
                    break;
                }
            }
        }
    });

    let send_req = |stdin: &mut ChildStdin, id: u64, method: &str, params: Value| -> Result<(), String> {
        let frame = json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params });
        writeln!(stdin, "{frame}").map_err(|e| e.to_string())?;
        stdin.flush().map_err(|e| e.to_string())
    };
    let wait_id = |rx: &Receiver<Value>, target_id: u64, timeout: Duration| -> Result<Value, String> {
        let deadline = Instant::now() + timeout;
        loop {
            let rem = deadline.saturating_duration_since(Instant::now());
            if rem.is_zero() {
                return Err(format!("timeout waiting for json-rpc id={target_id}"));
            }
            match rx.recv_timeout(rem) {
                Ok(v) => {
                    if v.get("id").and_then(Value::as_u64) == Some(target_id) {
                        if let Some(err) = v.get("error") {
                            return Err(format!("json-rpc error: {err}"));
                        }
                        return Ok(v.get("result").cloned().unwrap_or(Value::Null));
                    }
                }
                Err(_) => return Err(format!("stream closed waiting for id={target_id}")),
            }
        }
    };

    // 1. initialize
    if let Err(e) = send_req(
        &mut stdin,
        1,
        "initialize",
        json!({
            "clientInfo": { "name": "rom_3d_studio", "title": "ROM-3D Studio v3", "version": env!("CARGO_PKG_VERSION") },
            "capabilities": { "experimentalApi": false }
        }),
    ) {
        let _ = child.kill();
        return CodexQualification {
            found: true,
            binary_path: bin_path.display().to_string(),
            version,
            error: Some(e),
            ..Default::default()
        };
    }
    let init_res = wait_id(&rx, 1, Duration::from_secs(10));
    let init_ms = t0.elapsed().as_millis() as u64;
    if let Err(e) = init_res {
        let _ = child.kill();
        return CodexQualification {
            found: true,
            binary_path: bin_path.display().to_string(),
            version,
            error: Some(format!("initialize failed: {e}")),
            ..Default::default()
        };
    }
    let _ = writeln!(stdin, "{}", json!({ "jsonrpc": "2.0", "method": "initialized", "params": {} }));
    let _ = stdin.flush();

    // 2. account/read
    let mut authenticated = false;
    let mut account_summary = "Unauthenticated — run `codex login`".to_string();
    if send_req(&mut stdin, 2, "account/read", json!({})).is_ok() {
        if let Ok(acc) = wait_id(&rx, 2, Duration::from_secs(6)) {
            let acc_obj = acc.get("account").unwrap_or(&acc);
            let email = acc_obj
                .get("email")
                .or_else(|| acc_obj.get("planType"))
                .or_else(|| acc_obj.get("type"))
                .and_then(Value::as_str);
            let requires_auth = acc
                .get("requiresOpenaiAuth")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            if !acc_obj.is_null() && (!requires_auth || email.is_some()) {
                authenticated = true;
                account_summary = match email {
                    Some(e) => format!("Local ~/.codex session active ({e})"),
                    None => "Local ~/.codex session active".into(),
                };
            }
        }
    }

    // 3. model/list
    let mut models = Vec::new();
    if send_req(&mut stdin, 3, "model/list", json!({})).is_ok() {
        if let Ok(ml) = wait_id(&rx, 3, Duration::from_secs(6)) {
            if let Some(arr) = ml.get("data").or_else(|| ml.get("models")).and_then(Value::as_array) {
                for item in arr {
                    if let Some(id) = item
                        .get("id")
                        .or_else(|| item.get("model"))
                        .or_else(|| item.get("slug"))
                        .and_then(Value::as_str)
                    {
                        if !models.iter().any(|m| m == id) {
                            models.push(id.to_string());
                        }
                    }
                }
            }
        }
    }
    if models.is_empty() {
        models = vec!["gpt-5.4".into(), "gpt-5.3-codex".into(), "gpt-5.4-mini".into()];
    }
    let selected_model = models
        .iter()
        .find(|m| m.contains("5.4") && !m.contains("mini"))
        .or_else(|| models.iter().find(|m| m.contains("codex")))
        .cloned()
        .unwrap_or_else(|| models[0].clone());

    drop(stdin);
    let _ = child.kill();
    let _ = child.wait();

    let trace_line = format!(
        "initialize({init_ms}ms) -> initialized -> account/read({}) -> model/list({}) -> mcp:10",
        if authenticated { "ok" } else { "unauth" },
        models.len()
    );

    CodexQualification {
        found: true,
        binary_path: bin_path.display().to_string(),
        version,
        initialized: true,
        init_latency_ms: init_ms,
        authenticated,
        account_summary,
        models,
        selected_model,
        reasoning_effort: "high".into(),
        trace_line,
        error: None,
    }
}

/// Interactive persistent local `codex app-server` session wired to our Host `ControlSocketServer`
/// and `rom-studio --mcp-bridge`!
pub struct CodexLiveSession {
    child: Child,
    stdin: ChildStdin,
    rx: Receiver<Value>,
    next_id: u64,
    pub thread_id: String,
    pub model: String,
    pub reasoning_effort: String,
    _control_server: ControlSocketServer,
}

impl CodexLiveSession {
    /// Start a real local `codex app-server` child process with our `rom-studio --mcp-bridge`
    /// MCP server injected over an authenticated `0600` local Unix control socket.
    pub fn start(
        codex_bin: &Path,
        mcp_bridge_exe: &Path,
        workspace_cwd: &Path,
        model: &str,
        reasoning_effort: &str,
        dispatcher: Arc<HostRomDispatcher>,
    ) -> Result<Self, String> {
        let runtime_dir = std::env::temp_dir().join("rom-studio-run");
        let creds = BridgeCredentials::generate(&runtime_dir);
        let control_server = ControlSocketServer::start(creds.clone(), dispatcher)
            .map_err(|e| format!("failed to start 0600 Unix control socket: {e}"))?;

        let exe_str = escape_toml_string(&mcp_bridge_exe.display().to_string());
        let needs_flag = mcp_bridge_exe
            .file_name()
            .and_then(|s| s.to_str())
            .map(|n| !n.contains("mcp_bridge") && !n.contains("mcp-bridge"))
            .unwrap_or(true);
        let args_toml = if needs_flag { "[\"--mcp-bridge\"]" } else { "[]" };
        let mut cmd = Command::new(codex_bin);
        cmd.arg("app-server")
            .arg("--listen")
            .arg("stdio://")
            .arg("-c")
            .arg("cli_auth_credentials_store=\"auto\"")
            .arg("-c")
            .arg(format!("mcp_servers.rom_studio.command=\"{exe_str}\""))
            .arg("-c")
            .arg(format!("mcp_servers.rom_studio.args={args_toml}"))
            .arg("-c")
            .arg(format!(
                "mcp_servers.rom_studio.env_vars=[\"{ENV_CONTROL_SOCK}\",\"{ENV_AGENT_CAPABILITY}\",\"{ENV_SESSION_ID}\",\"{ENV_FENCE_GEN}\"]"
            ))
            .arg("-c")
            .arg("mcp_servers.rom_studio.required=true")
            .arg("-c")
            .arg("mcp_servers.rom_studio.startup_timeout_sec=15")
            .current_dir(workspace_cwd)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        apply_sanitized_env(&mut cmd, &creds);

        let mut child = cmd
            .spawn()
            .map_err(|e| format!("failed to spawn local codex app-server: {e}"))?;
        let stdin = child.stdin.take().ok_or("missing codex stdin")?;
        let stdout = child.stdout.take().ok_or("missing codex stdout")?;

        let (tx, rx) = mpsc::channel::<Value>();
        std::thread::Builder::new()
            .name("codex-app-server-rx".into())
            .spawn(move || {
                let reader = BufReader::new(stdout);
                for line in reader.lines().map_while(Result::ok) {
                    let trimmed = line.trim();
                    if trimmed.is_empty() {
                        continue;
                    }
                    if let Ok(v) = serde_json::from_str::<Value>(trimmed) {
                        if tx.send(v).is_err() {
                            break;
                        }
                    }
                }
            })
            .map_err(|e| e.to_string())?;

        let mut sess = Self {
            child,
            stdin,
            rx,
            next_id: 1,
            thread_id: String::new(),
            model: model.to_string(),
            reasoning_effort: reasoning_effort.to_string(),
            _control_server: control_server,
        };

        // 1. initialize (60s timeout since it launches & verifies required rom_studio MCP server!)
        sess.rpc(
            "initialize",
            json!({
                "clientInfo": { "name": "rom_3d_studio", "title": "ROM-3D Studio v3", "version": env!("CARGO_PKG_VERSION") },
                "capabilities": { "experimentalApi": false }
            }),
            Duration::from_secs(30),
        )?;
        sess.notify("initialized", json!({}))?;

        // 2. thread/start with exact kebab-case `"read-only"` sandbox & concise EDA system prompt
        let base_instructions = "You are the embedded Silicon EDA & DSE Agent inside ROM-3D Studio v3 (Multi-Model 3D-ROM Co-Design & Multi-Physics Workbench). \
            Always use the `rom_studio` MCP tools (`rom_get_design_state`, `rom_sweep_pareto`, `rom_probe_point`, `rom_set_viewport`, `rom_scrub_timecursor`, `rom_set_params`, `rom_set_constraints`, `rom_load_model`, `rom_profile_manage`, `rom_undo_redo`, `rom_stage_branch_diff`, `rom_project_new`, `rom_project_open`, `rom_project_save`, `rom_run_tier1_verify`, `rom_run_scope_sim`, `rom_commit_branch`, `rom_export_tier2_signoff`) to inspect live physics, open the mixed-signal Scope tool, switch models, save/load workspaces & profiles, and steer/maximize viewports directly instead of guessing numbers. \
            Keep replies crisp, plain-text tabular (avoid raw markdown ** stars), and quantitative like a principal 3D-IC architect. Never bypass approval gates.";

        let thread_res = sess.rpc(
            "thread/start",
            json!({
                "model": model,
                "cwd": workspace_cwd.display().to_string(),
                "approvalPolicy": "on-request",
                "sandbox": "read-only",
                "baseInstructions": base_instructions,
            }),
            Duration::from_secs(30),
        )?;
        sess.thread_id = thread_res
            .get("thread")
            .and_then(|t| t.get("id"))
            .or_else(|| thread_res.get("threadId"))
            .and_then(Value::as_str)
            .ok_or_else(|| format!("thread/start returned no thread id: {thread_res}"))?
            .to_string();

        Ok(sess)
    }

    fn send_raw(&mut self, val: &Value) -> Result<(), String> {
        writeln!(self.stdin, "{val}").map_err(|e| format!("write to codex stdin failed: {e}"))?;
        self.stdin.flush().map_err(|e| e.to_string())
    }

    fn notify(&mut self, method: &str, params: Value) -> Result<(), String> {
        self.send_raw(&json!({ "jsonrpc": "2.0", "method": method, "params": params }))
    }

    fn handle_server_request(&mut self, id: &Value, method: &str, params: &Value) {
        // Strictly allow MCP tool forwarding ONLY to our own `rom_studio` Host MCP bridge
        // (where HostRomDispatcher + ApprovalGate enforce default-deny on commit/Tier-2!).
        // All shell commands, file writes, and external permissions remain strictly DECLINED!
        let result = match method {
            "mcpServer/elicitation/request" => {
                let server = params
                    .get("serverName")
                    .or_else(|| params.get("server"))
                    .and_then(Value::as_str)
                    .unwrap_or("");
                if server == "rom_studio" || params.to_string().contains("rom_studio") {
                    json!({ "action": "accept" })
                } else {
                    json!({ "action": "decline" })
                }
            }
            "execCommandApproval" | "applyPatchApproval" => json!({ "decision": "denied" }),
            "item/permissions/requestApproval" => json!({ "permissions": {} }),
            _ => json!({ "decision": "decline" }),
        };
        let _ = self.send_raw(&json!({ "jsonrpc": "2.0", "id": id, "result": result }));
    }

    fn rpc(&mut self, method: &str, params: Value, timeout: Duration) -> Result<Value, String> {
        let id = self.next_id;
        self.next_id += 1;
        self.send_raw(&json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }))?;

        let deadline = Instant::now() + timeout;
        loop {
            let rem = deadline.saturating_duration_since(Instant::now());
            if rem.is_zero() {
                return Err(format!("codex rpc timeout for `{method}`"));
            }
            match self.rx.recv_timeout(rem) {
                Ok(v) => {
                    // Handle server-initiated approval request with default-deny!
                    if v.get("method").is_some() && v.get("id").is_some() {
                        if let (Some(rid), Some(m)) = (v.get("id"), v.get("method").and_then(Value::as_str)) {
                            let p = v.get("params").unwrap_or(&Value::Null);
                            self.handle_server_request(rid, m, p);
                        }
                        continue;
                    }
                    if v.get("id").and_then(Value::as_u64) == Some(id) {
                        if let Some(err) = v.get("error") {
                            return Err(format!("codex `{method}` error: {err}"));
                        }
                        return Ok(v.get("result").cloned().unwrap_or(Value::Null));
                    }
                }
                Err(_) => return Err(format!("codex stream closed during `{method}`")),
            }
        }
    }

    /// Execute one real user turn on the live local `codex app-server` thread, streaming deltas
    /// & MCP tool calls directly via `ev_tx` until `turn/completed` (or timeout).
    pub fn run_turn(
        &mut self,
        prompt: &str,
        ev_tx: &Sender<CodexUiEvent>,
        timeout: Duration,
    ) -> Result<String, String> {
        self.run_turn_cancellable(prompt, ev_tx, timeout, None)
    }

    pub fn run_turn_cancellable(
        &mut self,
        prompt: &str,
        ev_tx: &Sender<CodexUiEvent>,
        timeout: Duration,
        cancel_flag: Option<&AtomicBool>,
    ) -> Result<String, String> {
        if let Some(cf) = cancel_flag {
            cf.store(false, Ordering::Relaxed);
        }
        // Exact camelCase sandboxPolicy per Aisle Studio codex.rs invariant!
        let turn_res = self.rpc(
            "turn/start",
            json!({
                "threadId": self.thread_id,
                "input": [{ "type": "text", "text": prompt }],
                "model": self.model,
                "effort": self.reasoning_effort,
                "approvalPolicy": "on-request",
                "sandboxPolicy": {
                    "type": "readOnly",
                    "networkAccess": false
                }
            }),
            Duration::from_secs(20),
        )?;
        let turn_id = turn_res
            .get("turn")
            .and_then(|t| t.get("id"))
            .or_else(|| turn_res.get("turnId"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();

        let deadline = Instant::now() + timeout;
        let mut accum = String::new();

        loop {
            if let Some(cf) = cancel_flag {
                if cf.swap(false, Ordering::Relaxed) {
                    let _ = self.notify(
                        "turn/interrupt",
                        json!({ "threadId": self.thread_id, "turnId": turn_id }),
                    );
                    let _ = ev_tx.send(CodexUiEvent::AssistantDelta(
                        "\n\n[Turn cancelled by operator]".into(),
                    ));
                    let _ = ev_tx.send(CodexUiEvent::TurnCompleted {
                        status: "cancelled".into(),
                    });
                    return Ok(accum);
                }
            }
            let rem = deadline.saturating_duration_since(Instant::now());
            if rem.is_zero() {
                return Err("Codex turn timed out".into());
            }
            match self.rx.recv_timeout(rem.min(Duration::from_millis(250))) {
                Ok(v) => {
                    // Server-initiated request -> default deny
                    if v.get("method").is_some() && v.get("id").is_some() {
                        if let (Some(rid), Some(m)) = (v.get("id"), v.get("method").and_then(Value::as_str)) {
                            let p = v.get("params").unwrap_or(&Value::Null);
                            self.handle_server_request(rid, m, p);
                        }
                        continue;
                    }
                    let method = v.get("method").and_then(Value::as_str).unwrap_or("");
                    let params = v.get("params").unwrap_or(&Value::Null);
                    match method {
                        "item/agentMessage/delta" => {
                            if let Some(delta) = params.get("delta").and_then(Value::as_str) {
                                accum.push_str(delta);
                                let _ = ev_tx.send(CodexUiEvent::AssistantDelta(delta.to_string()));
                            }
                        }
                        "item/started" => {
                            if let Some(item) = params.get("item") {
                                if item.get("type").and_then(Value::as_str) == Some("mcpToolCall") {
                                    let tool = item
                                        .get("tool")
                                        .or_else(|| item.get("name"))
                                        .and_then(Value::as_str)
                                        .unwrap_or("mcp_tool")
                                        .to_string();
                                    let args = item
                                        .get("arguments")
                                        .map(|a| a.to_string())
                                        .unwrap_or_else(|| "{}".into());
                                    let brief = if args.len() > 72 { format!("{}…", &args[..72]) } else { args };
                                    let _ = ev_tx.send(CodexUiEvent::McpToolStarted { tool, args_brief: brief });
                                }
                            }
                        }
                        "item/completed" => {
                            if let Some(item) = params.get("item") {
                                match item.get("type").and_then(Value::as_str) {
                                    Some("mcpToolCall") => {
                                        let tool = item
                                            .get("tool")
                                            .or_else(|| item.get("name"))
                                            .and_then(Value::as_str)
                                            .unwrap_or("mcp_tool")
                                            .to_string();
                                        let status = item.get("status").and_then(Value::as_str).unwrap_or("completed");
                                        let has_err = !matches!(item.get("error"), None | Some(Value::Null));
                                        let ok = status != "failed" && !has_err;
                                        let _ = ev_tx.send(CodexUiEvent::McpToolFinished {
                                            tool,
                                            ok,
                                            summary: status.to_string(),
                                        });
                                    }
                                    Some("agentMessage") => {
                                        if let Some(txt) = item.get("text").and_then(Value::as_str) {
                                            if accum.is_empty() {
                                                accum = txt.to_string();
                                            }
                                            let _ = ev_tx.send(CodexUiEvent::AssistantFinal(txt.to_string()));
                                        }
                                    }
                                    _ => {}
                                }
                            }
                        }
                        "turn/completed" => {
                            let status = params
                                .get("turn")
                                .and_then(|t| t.get("status"))
                                .and_then(Value::as_str)
                                .unwrap_or("completed")
                                .to_string();
                            let _ = ev_tx.send(CodexUiEvent::TurnCompleted { status });
                            return Ok(accum);
                        }
                        _ => {}
                    }
                }
                Err(mpsc::RecvTimeoutError::Timeout) => continue,
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    return Err("Codex app-server disconnected".into());
                }
            }
        }
    }
}

impl Drop for CodexLiveSession {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Commands sent from the Makepad GUI thread to the background Codex worker thread.
pub enum CodexWorkerCmd {
    Qualify { custom_path: Option<PathBuf> },
    Configure { model: String, effort: String },
    SendPrompt { prompt: String },
    ResetSession,
}

/// Non-blocking persistent background manager owning the local `codex app-server` thread.
pub struct CodexRuntimeManager {
    pub cmd_tx: Sender<CodexWorkerCmd>,
    pub ui_rx: Receiver<CodexUiEvent>,
    pub cancel_flag: Arc<AtomicBool>,
}

impl CodexRuntimeManager {
    pub fn cancel_current_turn(&self) {
        self.cancel_flag.store(true, Ordering::Relaxed);
    }

    pub fn spawn(
        workspace_cwd: PathBuf,
        mcp_bridge_exe: PathBuf,
        dispatcher: Arc<HostRomDispatcher>,
    ) -> Self {
        let (cmd_tx, cmd_rx) = mpsc::channel::<CodexWorkerCmd>();
        let (ui_tx, ui_rx) = mpsc::channel::<CodexUiEvent>();
        let cancel_flag = Arc::new(AtomicBool::new(false));
        let cancel_bg = Arc::clone(&cancel_flag);

        std::thread::Builder::new()
            .name("rom-codex-worker".into())
            .spawn(move || {
                let mut qual = CodexQualification::default();
                let mut session: Option<CodexLiveSession> = None;

                while let Ok(cmd) = cmd_rx.recv() {
                    match cmd {
                        CodexWorkerCmd::Qualify { custom_path } => {
                            qual = qualify_codex_native(custom_path.as_deref());
                            let _ = ui_tx.send(CodexUiEvent::QualificationDone(qual.clone()));
                        }
                        CodexWorkerCmd::Configure { model, effort } => {
                            qual.selected_model = model.clone();
                            qual.reasoning_effort = effort.clone();
                            if let Some(sess) = session.as_mut() {
                                sess.model = model;
                                sess.reasoning_effort = effort;
                            }
                        }
                        CodexWorkerCmd::ResetSession => {
                            session = None;
                        }
                        CodexWorkerCmd::SendPrompt { prompt } => {
                            if !qual.found {
                                qual = qualify_codex_native(None);
                                let _ = ui_tx.send(CodexUiEvent::QualificationDone(qual.clone()));
                            }
                            if !qual.found || !qual.authenticated {
                                let _ = ui_tx.send(CodexUiEvent::Error(
                                    qual.error.clone().unwrap_or_else(|| {
                                        "Local Codex CLI not authenticated. Run `codex login` or use Offline EDA Mode.".into()
                                    }),
                                ));
                                continue;
                            }
                            if session.is_none() {
                                let bin = PathBuf::from(&qual.binary_path);
                                match CodexLiveSession::start(
                                    &bin,
                                    &mcp_bridge_exe,
                                    &workspace_cwd,
                                    &qual.selected_model,
                                    &qual.reasoning_effort,
                                    Arc::clone(&dispatcher),
                                ) {
                                    Ok(s) => {
                                        let _ = ui_tx.send(CodexUiEvent::SessionStarted {
                                            thread_id: s.thread_id.clone(),
                                            model: s.model.clone(),
                                        });
                                        session = Some(s);
                                    }
                                    Err(e) => {
                                        let _ = ui_tx.send(CodexUiEvent::Error(format!(
                                            "Failed to launch local codex app-server: {e}"
                                        )));
                                        continue;
                                    }
                                }
                            }
                            if let Some(sess) = session.as_mut() {
                                if let Err(e) = sess.run_turn_cancellable(
                                    &prompt,
                                    &ui_tx,
                                    Duration::from_secs(75),
                                    Some(cancel_bg.as_ref()),
                                ) {
                                    let _ = ui_tx.send(CodexUiEvent::Error(e));
                                    session = None; // restart cleanly on next turn
                                }
                            }
                        }
                    }
                }
            })
            .expect("spawn rom-codex-worker");

        Self {
            cmd_tx,
            ui_rx,
            cancel_flag,
        }
    }
}
