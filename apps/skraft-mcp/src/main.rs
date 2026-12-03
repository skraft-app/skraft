//! `skraft-mcp`: the MCP server of a checkout, for development (`claude mcp add skraft --
//! <repository>/target/debug/skraft-mcp`); the installers ship it as the app's `skraft --mcp`
//! (src/lib.rs, docs/control-protocol.md).

fn main() {
    std::process::exit(skraft_mcp::run("skraft-mcp", std::env::args().skip(1)));
}
