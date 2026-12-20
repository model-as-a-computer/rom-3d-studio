//! Host-owned security boundary for local OpenAI Codex + `rom-studio --mcp-bridge`.
//! Implements Aisle Studio ADR 0003 invariants:
//! - Sanitized child environment allowlist (host API secrets stripped)
//! - Owner-only (`0600`) Unix control socket & audit log
//! - Per-session capability token + fence generation verification
//! - Host-owned `ToolRegistry` rejecting spoofed `safety_tier` args from MCP clients
//! - Default-deny `ApprovalGate` for `RequiresApproval` tools (`commit`, `tier2_signoff`)

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const ENV_CONTROL_SOCK: &str = "ROM_CONTROL_SOCK";
pub const ENV_AGENT_CAPABILITY: &str = "ROM_AGENT_CAPABILITY";
pub const ENV_SESSION_ID: &str = "ROM_SESSION_ID";
pub const ENV_FENCE_GEN: &str = "ROM_FENCE_GEN";

pub const INHERITED_ENV_KEYS: &[&str] = &[
    "PATH",
    "HOME",
    "USER",
    "LOGNAME",
    "SHELL",
    "TMPDIR",
    "LANG",
    "LC_ALL",
    "LC_CTYPE",
    "TERM",
    "CODEX_HOME",
    "XDG_CONFIG_HOME",
    "XDG_DATA_HOME",
    "XDG_CACHE_HOME",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SafetyTier {
    ReadOnly,
    DraftMutation,
    ComputeJob,
    RequiresApproval,
}

impl SafetyTier {
    pub fn label(self) -> &'static str {
        match self {
            Self::ReadOnly => "ReadOnly",
            Self::DraftMutation => "DraftMutation",
            Self::ComputeJob => "ComputeJob",
            Self::RequiresApproval => "RequiresApproval",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ToolSpec {
    pub name: String,
    pub description: String,
    pub input_schema: Value,
    pub safety_tier: SafetyTier,
}

#[derive(Clone, Debug)]
pub struct BridgeCredentials {
    pub socket_path: PathBuf,
    pub capability_token: String,
    pub session_id: String,
    pub fence_generation: u64,
}

impl BridgeCredentials {
    pub fn generate(runtime_dir: &Path) -> Self {
        let now_ns = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let pid = std::process::id();
        let mut rand_bytes = [0u8; 24];
        if let Ok(mut f) = fs::File::open("/dev/urandom") {
            use std::io::Read;
            let _ = f.read_exact(&mut rand_bytes);
        } else {
            for (i, b) in rand_bytes.iter_mut().enumerate() {
                *b = ((now_ns >> ((i % 8) * 8)) as u8) ^ (pid as u8) ^ (i as u8 * 37);
            }
        }
        let mut token = String::with_capacity(48);
        for b in rand_bytes {
            token.push_str(&format!("{b:02x}"));
        }
        let session_id = format!("rom-{pid}-{}", (now_ns % 1_000_000) as u64);
        let socket_path = runtime_dir.join(format!("{session_id}.sock"));
        Self {
            socket_path,
            capability_token: token,
            session_id,
            fence_generation: 1,
        }
    }
}

/// Apply strict sanitized env allowlist + bridge credentials to a child command.
pub fn apply_sanitized_env(cmd: &mut Command, creds: &BridgeCredentials) {
    cmd.env_clear();
    for key in INHERITED_ENV_KEYS {
        if let Ok(val) = std::env::var(key) {
            cmd.env(key, val);
        }
    }
    // Ensure ~/.local/bin is in PATH so local codex binary & child helpers resolve reliably
    if let Ok(home) = std::env::var("HOME") {
        let cur_path = std::env::var("PATH").unwrap_or_default();
        let local_bin = format!("{home}/.local/bin");
        if !cur_path.split(':').any(|p| p == local_bin) {
            cmd.env("PATH", format!("{local_bin}:/opt/homebrew/bin:/usr/local/bin:{cur_path}"));
        }
    }
    cmd.env(ENV_CONTROL_SOCK, &creds.socket_path);
    cmd.env(ENV_AGENT_CAPABILITY, &creds.capability_token);
    cmd.env(ENV_SESSION_ID, &creds.session_id);
    cmd.env(ENV_FENCE_GEN, creds.fence_generation.to_string());
}

#[cfg(unix)]
pub fn set_owner_only_dir(path: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o700))
}

#[cfg(unix)]
pub fn set_owner_only_file(path: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o600))
}

#[cfg(not(unix))]
pub fn set_owner_only_dir(_path: &Path) -> std::io::Result<()> {
    Ok(())
}

#[cfg(not(unix))]
pub fn set_owner_only_file(_path: &Path) -> std::io::Result<()> {
    Ok(())
}

pub fn constant_time_eq(a: &str, b: &str) -> bool {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    if ab.len() != bb.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in ab.iter().zip(bb.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

#[derive(Default)]
pub struct ToolRegistry {
    order: Vec<String>,
    tools: HashMap<String, ToolSpec>,
}

impl ToolRegistry {
    pub fn register(&mut self, spec: ToolSpec) {
        if !self.tools.contains_key(&spec.name) {
            self.order.push(spec.name.clone());
        }
        self.tools.insert(spec.name.clone(), spec);
    }

    pub fn list(&self) -> Vec<&ToolSpec> {
        self.order.iter().filter_map(|k| self.tools.get(k)).collect()
    }

    /// Host authoritative authorization: rejects unknown tools AND strictly rejects
    /// any caller trying to spoof `safety_tier` inside tool arguments!
    pub fn authorize_call<'a>(&'a self, tool: &str, arguments: &Value) -> Result<&'a ToolSpec, String> {
        if let Some(obj) = arguments.as_object() {
            if obj.contains_key("safety_tier") || obj.contains_key("safetyTier") {
                return Err("security violation: spoofed safety_tier parameter rejected by Host".into());
            }
        }
        self.tools
            .get(tool)
            .ok_or_else(|| format!("unknown tool: {tool}"))
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PendingApproval {
    pub id: String,
    pub tool: String,
    pub arguments: Value,
    pub summary: String,
    pub target_path: String,
    pub branch_name: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ApprovalDecision {
    Approved,
    Denied,
}

#[derive(Default)]
pub struct ApprovalGate {
    seq: u64,
    pending: HashMap<String, (PendingApproval, Instant)>,
    approved_once: HashMap<String, (String, String, Instant)>, // id -> (tool, args_canon, expires)
    waiters: HashMap<String, Arc<(Mutex<Option<ApprovalDecision>>, Condvar)>>,
}

impl ApprovalGate {
    pub fn request(
        &mut self,
        tool: String,
        arguments: Value,
        summary: String,
        target_path: String,
        branch_name: String,
    ) -> PendingApproval {
        self.seq += 1;
        let id = format!("appr-{:04}", self.seq);
        let entry = PendingApproval {
            id: id.clone(),
            tool,
            arguments,
            summary,
            target_path,
            branch_name,
        };
        self.pending
            .insert(id, (entry.clone(), Instant::now() + Duration::from_secs(300)));
        entry
    }

    /// Register a per-request Condvar waiter so an MCP control-socket worker thread can
    /// park without holding `SharedHostState` until the human clicks Approve/Deny in GUI.
    pub fn register_waiter(&mut self, id: &str) -> Arc<(Mutex<Option<ApprovalDecision>>, Condvar)> {
        let pair = Arc::new((Mutex::new(None), Condvar::new()));
        self.waiters.insert(id.to_string(), Arc::clone(&pair));
        pair
    }

    pub fn has_waiter(&self, id: &str) -> bool {
        self.waiters.contains_key(id)
    }

    pub fn clear_waiter(&mut self, id: &str) {
        self.waiters.remove(id);
    }

    pub fn approve_once(&mut self, id: &str) -> Option<PendingApproval> {
        let (entry, _) = self.pending.remove(id)?;
        let args_canon = serde_json::to_string(&entry.arguments).unwrap_or_default();
        self.approved_once.insert(
            id.to_string(),
            (
                entry.tool.clone(),
                args_canon,
                Instant::now() + Duration::from_secs(120),
            ),
        );
        if let Some(pair) = self.waiters.remove(id) {
            let (lock, cv) = &*pair;
            if let Ok(mut guard) = lock.lock() {
                *guard = Some(ApprovalDecision::Approved);
                cv.notify_all();
            }
        }
        Some(entry)
    }

    pub fn reject(&mut self, id: &str) -> Option<PendingApproval> {
        if let Some(pair) = self.waiters.remove(id) {
            let (lock, cv) = &*pair;
            if let Ok(mut guard) = lock.lock() {
                *guard = Some(ApprovalDecision::Denied);
                cv.notify_all();
            }
        }
        self.pending.remove(id).map(|(e, _)| e)
    }

    pub fn redeem(&mut self, id: &str, tool: &str, arguments: &Value) -> bool {
        let Some((exp_tool, exp_args, exp_at)) = self.approved_once.remove(id) else {
            return false;
        };
        if Instant::now() > exp_at || exp_tool != tool {
            return false;
        }
        let got_args = serde_json::to_string(arguments).unwrap_or_default();
        got_args == exp_args
    }
}

/// Append one owner-only (`0600`) JSONL audit line to `~/.rom-studio/audit/`.
pub fn append_audit_log(
    audit_path: &Path,
    session_id: &str,
    tool: &str,
    tier: SafetyTier,
    outcome: &str,
) {
    if let Some(parent) = audit_path.parent() {
        let _ = fs::create_dir_all(parent);
        let _ = set_owner_only_dir(parent);
    }
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let rec = serde_json::json!({
        "ts": ts,
        "session_id": session_id,
        "tool": tool,
        "safety_tier": tier.label(),
        "outcome": outcome,
    });
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(audit_path) {
        let _ = writeln!(f, "{rec}");
        let _ = set_owner_only_file(audit_path);
    }
}
