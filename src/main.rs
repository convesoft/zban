//! The `zban` binary: the command line and MCP adapters over the core library.

mod cli;
mod mcp;

fn main() -> std::process::ExitCode {
    // @mara enforces ADR-DEBUG-PAUSE-POINT
    #[cfg(debug_assertions)]
    if let Some(dir) = std::env::var_os("ZBAN_TEST_PAUSE").filter(|dir| !dir.is_empty()) {
        zban::set_test_pause_directory(dir.into());
    }
    cli::run()
}
