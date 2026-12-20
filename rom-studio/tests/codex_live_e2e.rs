//! Real End-to-End Integration Test:
//! Spawns REAL local `/Users/ychen/.local/bin/codex app-server`, injects our compiled
//! `rom_mcp_bridge` over an authenticated `0600` Unix control socket, runs a real Codex turn,
//! and verifies that Codex genuinely invokes `rom_get_design_state` over MCP!

use rom_studio::codex_bridge::{
    find_local_codex_binary, qualify_codex_native, CodexLiveSession, CodexUiEvent,
    HostBridgeEvent, HostRomDispatcher, SharedHostState,
};
use std::path::PathBuf;
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

#[test]
fn test_real_local_codex_mcp_tool_roundtrip_e2e() {
    let codex_bin = find_local_codex_binary().expect("local codex binary not found");
    let q = qualify_codex_native(Some(&codex_bin));
    assert!(q.authenticated, "local codex must be signed in: {q:#?}");

    // Locate compiled rom_mcp_bridge binary next to target/debug/
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let bridge_exe = manifest_dir.join("target/debug/rom_mcp_bridge");
    assert!(
        bridge_exe.exists(),
        "build rom_mcp_bridge first: cargo build --bin rom_mcp_bridge"
    );

    let tmp = std::env::temp_dir().join("rom_studio_codex_live_e2e");
    let _ = std::fs::remove_dir_all(&tmp);
    let mut host = SharedHostState::new(
        tmp.join("signoff"),
        tmp.join("audit.jsonl"),
        "e2e-live-01".into(),
    );
    let (host_tx, host_rx) = mpsc::channel::<HostBridgeEvent>();
    host.ui_tx = Some(host_tx);
    let state = Arc::new(Mutex::new(host));
    let dispatcher = Arc::new(HostRomDispatcher::new(Arc::clone(&state)));

    let mut session = CodexLiveSession::start(
        &codex_bin,
        &bridge_exe,
        &manifest_dir,
        &q.selected_model,
        "low",
        dispatcher,
    )
    .expect("CodexLiveSession::start failed");
    println!("Live Codex thread started: {} (model={})", session.thread_id, session.model);

    let (ui_tx, ui_rx) = mpsc::channel::<CodexUiEvent>();
    let reply = session
        .run_turn(
            "Call the `rom_get_design_state` MCP tool now and reply in one concise sentence with the exact 10K BOM (RMB), 5fps decode speed, and pass_count returned by the tool.",
            &ui_tx,
            Duration::from_secs(45),
        )
        .expect("Codex live turn failed");
    println!("LIVE CODEX REPLY: {reply}");

    let mut saw_tool_call = false;
    while let Ok(ev) = host_rx.try_recv() {
        if let HostBridgeEvent::ToolAuditNote { tool, detail, latency_ms } = ev {
            println!("HOST MCP SOCKET EXECUTED: {tool} ({detail}, {latency_ms}ms)");
            if tool == "rom_get_design_state" {
                saw_tool_call = true;
            }
        }
    }
    while let Ok(ev) = ui_rx.try_recv() {
        if let CodexUiEvent::McpToolFinished { tool, ok, .. } = ev {
            println!("CODEX UI EVENT: tool={tool} ok={ok}");
            if tool.contains("rom_get_design_state") && ok {
                saw_tool_call = true;
            }
        }
    }

    assert!(saw_tool_call, "Expected Codex to genuinely invoke rom_get_design_state over MCP!");
    assert!(
        reply.contains("5859") || reply.contains("5,859") || reply.contains("540"),
        "Expected live Codex reply to report real physics values from MCP tool, got: {reply}"
    );
    let _ = std::fs::remove_dir_all(&tmp);
}
