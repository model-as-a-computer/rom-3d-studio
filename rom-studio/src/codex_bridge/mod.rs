//! Local OpenAI Codex ONLY (`codex app-server --stdio` + `rom-studio --mcp-bridge`) integration.

pub mod codex_client;
pub mod mcp_server;
pub mod security;

pub use codex_client::*;
pub use mcp_server::*;
pub use security::*;

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::sync::{Arc, Mutex};

    #[test]
    fn test_host_security_and_mcp_17_tool_roundtrip() {
        let tmp = std::env::temp_dir().join("rom_studio_mcp_v3_test");
        let _ = std::fs::remove_dir_all(&tmp);
        let state = Arc::new(Mutex::new(SharedHostState::new(
            tmp.join("signoff"),
            tmp.join("audit.jsonl"),
            "test-sess-01".into(),
        )));
        let dispatcher = Arc::new(HostRomDispatcher::new(Arc::clone(&state)));

        // 1. Verify all 18 V3.2 tools registered (including rom_run_scope_sim!)
        let list = dispatcher.list_tools_json();
        let arr = list["tools"].as_array().unwrap();
        assert_eq!(arr.len(), 18, "expected exactly 18 V3.2 MCP tools");

        let sc = dispatcher
            .dispatch("rom_run_scope_sim", &json!({}), None)
            .expect("rom_run_scope_sim via MCP failed");
        assert_eq!(sc["simulated"], true);
        assert_eq!(sc["channels"].as_array().unwrap().len(), 11);

        // 2. Spoofed safety_tier MUST be rejected by HostSecurityDispatcher!
        let spoof = dispatcher.dispatch(
            "rom_export_tier2_signoff",
            &json!({ "branch_name": "cand-01", "safety_tier": "ReadOnly" }),
            None,
        );
        assert!(spoof.is_err(), "spoofed safety_tier must be rejected");
        assert!(spoof.unwrap_err().contains("spoofed safety_tier"));

        // 3. Default-deny ApprovalGate MUST block Tier-2 export until human approves once!
        let blocked = dispatcher.dispatch(
            "rom_export_tier2_signoff",
            &json!({ "branch_name": "cand-01" }),
            None,
        );
        assert!(blocked.is_err());
        let err_msg = blocked.unwrap_err();
        assert!(err_msg.contains("APPROVAL_REQUIRED"), "got: {err_msg}");

        // Approve once via host ApprovalGate and redeem exact call -> writes real files to disk!
        let appr_id = {
            let mut st = state.lock().unwrap();
            let entry = st.approval_gate.approve_once("appr-0001").expect("pending approval missing");
            entry.id
        };
        let exported = dispatcher
            .dispatch(
                "rom_export_tier2_signoff",
                &json!({ "branch_name": "cand-01" }),
                Some(&appr_id),
            )
            .expect("approved Tier-2 export should succeed");
        assert_eq!(exported["exported"], true);
        assert_eq!(exported["artifact_count"], 10);

        // 4. Live Unix 0600 control socket round-trip!
        let creds = BridgeCredentials::generate(&tmp);
        let _server = ControlSocketServer::start(creds.clone(), Arc::clone(&dispatcher))
            .expect("start unix control socket");
        let r1 = call_host_socket(
            &creds,
            SocketRequestKind::CallTool {
                tool: "rom_get_design_state".into(),
                arguments: json!({}),
                approval_id: None,
            },
        )
        .expect("unix socket call");
        assert!(r1.ok);
        let state_val = r1.result.unwrap();
        assert_eq!(state_val["pass_count"], 8);
        assert_eq!(state_val["bond_pitch_um"], 10.0);

        // 5. Verify V3 model load + save project (preserving dragged layout!) + undo/redo via MCP!
        {
            let mut st = state.lock().unwrap();
            st.layout_prefs.inspector_w = 342.0;
            st.layout_prefs.drawer_h = 288.0;
        }
        let m_load = dispatcher
            .dispatch("rom_load_model", &json!({ "model_id": "qwen3_8b_edge" }), None)
            .expect("load model via MCP failed");
        assert_eq!(m_load["loaded_model"], "Qwen3-8B Edge");
        let p_save = dispatcher
            .dispatch("rom_project_save", &json!({ "name": "mcp_saved_8b" }), None)
            .expect("save project via MCP failed");
        assert_eq!(p_save["saved"], true);
        let saved_ws = crate::workspace::load_workspace(std::path::Path::new(p_save["path"].as_str().unwrap()))
            .expect("re-load MCP saved workspace");
        assert!((saved_ws.layout_prefs.inspector_w - 342.0).abs() < 0.5, "MCP save must preserve dragged splitter layout!");
        assert!((saved_ws.layout_prefs.drawer_h - 288.0).abs() < 0.5, "MCP save must preserve dragged drawer height!");
        let undone = dispatcher
            .dispatch("rom_undo_redo", &json!({ "action": "undo" }), None)
            .expect("undo via MCP failed");
        assert_eq!(undone["action"], "undo");

        // 6. Verify Condvar async approval resume over the live Unix control socket (P1-03)!
        let (tx, rx) = std::sync::mpsc::channel();
        state.lock().unwrap().ui_tx = Some(tx);
        let creds_bg = creds.clone();
        let worker = std::thread::spawn(move || {
            call_host_socket(
                &creds_bg,
                SocketRequestKind::CallTool {
                    tool: "rom_export_tier2_signoff".into(),
                    arguments: json!({ "branch_name": "cand-01" }),
                    approval_id: None,
                },
            )
        });
        // Wait for ApprovalRequested event emitted by parked socket worker, then approve!
        let mut got_id = None;
        for _ in 0..20 {
            if let Ok(ev) = rx.recv_timeout(std::time::Duration::from_millis(250)) {
                if let HostBridgeEvent::ApprovalRequested(p) = ev {
                    got_id = Some(p.id);
                    break;
                }
            }
        }
        let async_appr_id = got_id.expect("parked MCP call must emit ApprovalRequested");
        {
            let mut st = state.lock().unwrap();
            assert!(st.approval_gate.has_waiter(&async_appr_id), "socket worker must be parked on Condvar");
            st.approval_gate.approve_once(&async_appr_id).expect("approve parked call");
        }
        let async_resp = worker.join().unwrap().expect("parked socket call should resume");
        assert!(async_resp.ok, "approved async MCP call must resume with ok=true, got: {:?}", async_resp.error);
        assert_eq!(async_resp.result.unwrap()["exported"], true);

        // Wrong capability token MUST be rejected!
        let mut bad_creds = creds.clone();
        bad_creds.capability_token = "deadbeef".into();
        let r_bad = call_host_socket(&bad_creds, SocketRequestKind::ListTools).unwrap();
        assert!(!r_bad.ok);

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_live_local_codex_qualification() {
        let q = qualify_codex_native(None);
        println!("LOCAL CODEX QUALIFICATION: {q:#?}");
        assert!(q.found, "Local codex binary expected at ~/.local/bin/codex");
        assert!(q.initialized, "codex app-server JSON-RPC initialize must succeed: {:?}", q.error);
        assert!(!q.models.is_empty(), "model/list should return models");
    }
}
