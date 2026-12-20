//! Lightweight stdio MCP 2024-11-05 bridge binary spawned by local `codex app-server`.
//! Connects back to ROM-3D Studio Host over authenticated `0600` Unix domain socket (`ROM_CONTROL_SOCK`).

fn main() {
    if let Err(err) = rom_studio::codex_bridge::serve_env_mcp_stdio() {
        eprintln!("rom-mcp-bridge error: {err}");
        std::process::exit(1);
    }
}
