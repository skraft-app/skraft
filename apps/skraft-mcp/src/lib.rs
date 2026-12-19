//! Skraft as an MCP server, over stdio (docs/control-protocol.md): the app's `skraft --mcp`,
//! the one the installers ship, and this crate's own `skraft-mcp`, for a checkout.
//!
//! ```text
//! (no option)          the running app if its control channel answers, else headless
//! --remote             the running app (found again at each call, even if started later):
//!                          the one this Claude Code session launched, else one built from
//!                          this worktree, else the last started
//! --connect 7858       the app on that port
//! --headless           an editor of its own, no window
//! --in a.skraft        headless, on that document
//! ```
//!
//! In Claude Code: `claude mcp add skraft -- <path>/skraft --mcp`.

mod backend;
mod docs;
mod mcp;

use std::io::{BufRead, Write};
use std::path::PathBuf;

use backend::{Backend, Headless, Remote};
use skraft_control::{Call, Method, Outcome};

const USAGE: &str = "\
{program}: Skraft as an MCP server (stdio)
  (no option)        the running app if its control channel answers, else headless
  --remote           the running app, found again at each call
  --connect PORT     the app listening on PORT
  --headless         an editor of its own, without a window
  --in FILE          headless, on the document FILE (.skraft)";

impl Backend for Box<dyn Backend> {
    fn call(&mut self, call: &Call) -> Outcome {
        (**self).call(call)
    }

    fn serves(&self, m: &Method) -> bool {
        (**self).serves(m)
    }

    fn describe(&self) -> String {
        (**self).describe()
    }
}

/// What the command line asks for.
#[derive(Debug, Default, PartialEq)]
struct Options {
    remote: bool,
    headless: bool,
    port: Option<u16>,
    input: Option<PathBuf>,
}

fn options(args: impl Iterator<Item = String>) -> Result<Options, String> {
    let mut o = Options::default();
    let mut args = args.peekable();
    while let Some(a) = args.next() {
        match a.as_str() {
            "--remote" => o.remote = true,
            "--headless" => o.headless = true,
            "--connect" => {
                let p = args.next().ok_or("--connect: a port")?;
                o.port = Some(p.parse().map_err(|_| format!("--connect: not a port: {p}"))?);
            }
            "--in" => o.input = Some(PathBuf::from(args.next().ok_or("--in: a file")?)),
            "-h" | "--help" => return Err(USAGE.into()),
            other => return Err(format!("unknown argument {other}\n{USAGE}")),
        }
    }
    if (o.remote || o.port.is_some()) && (o.headless || o.input.is_some()) {
        return Err(format!("--remote / --connect and --headless / --in exclude each other\n{USAGE}"));
    }
    Ok(o)
}

fn backend(o: &Options) -> Result<Box<dyn Backend>, String> {
    let remote = Remote::new(o.port);
    if !(o.headless || o.input.is_some()) && (o.remote || o.port.is_some() || remote.reachable()) {
        return Ok(Box::new(remote));
    }
    // No user here: its texts (a tool's status, its options' names) in the agent's language,
    // the guide's pages it reads being English too. The app's window keeps its user's.
    skraft_i18n::set_locale(HEADLESS_LOCALE);
    Ok(Box::new(Headless::new(o.input.clone())?))
}

/// The language of a session without a window.
const HEADLESS_LOCALE: &str = "en";

/// Serves MCP on stdin and stdout until stdin ends; `program` names the command in the log and
/// the usage (`skraft --mcp`, `skraft-mcp`), `args` are its options. Returns the exit code: 0,
/// 1 when the backend could not start, 2 on a wrong command line.
pub fn run(program: &str, args: impl Iterator<Item = String>) -> i32 {
    let o = match options(args) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("{}", e.replace("{program}", program));
            return 2;
        }
    };
    let backend = match backend(&o) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("{program}: {e}");
            return 1;
        }
    };
    // The log is stderr's: stdout carries the protocol only.
    eprintln!("{program}: {}", backend.describe());
    let mut server = mcp::Server::new(backend);
    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout().lock();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        if let Some(reply) = server.handle(&line)
            && writeln!(stdout, "{reply}").and_then(|_| stdout.flush()).is_err()
        {
            break;
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Options, String> {
        options(args.iter().map(|a| a.to_string()))
    }

    #[test]
    fn the_command_line() {
        assert_eq!(parse(&[]).unwrap(), Options::default());
        assert_eq!(parse(&["--connect", "7868"]).unwrap().port, Some(7868));
        assert_eq!(parse(&["--in", "a.skraft"]).unwrap().input, Some(PathBuf::from("a.skraft")));
        assert!(parse(&["--connect", "x"]).is_err());
        assert!(parse(&["--remote", "--headless"]).is_err());
        assert!(parse(&["--nope"]).is_err());
    }
}
