//! The control channel (docs/ui/commands.md, docs/control-protocol.md), desktop only: the
//! server of `skraft-control` (loopback HTTP, a token per start) as the app holds it,
//! switched on and off while it runs — to drive and inspect the running app from a script or
//! an agent, like the Claude Bridge does SketchUp.
//!
//! Off by default: switched on and off while the app runs ([`Remote`], the command
//! `app.remote_control`, its preference), or at launch by `SKRAFT_CONTROL=1`. Its port:
//! a preference (default 7858), `SKRAFT_CONTROL_PORT` for one launch. The title bar
//! shows it while it is on. The methods and the routes: `skraft_control::server`; the
//! app answers them at its next frame (`SkraftApp::serve_control`, in `App::logic`: the window
//! shown or not).

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use skraft_control::server::Control;

/// The environment asks for the channel at launch (`SKRAFT_CONTROL=1`).
pub fn env_wanted() -> bool {
    std::env::var("SKRAFT_CONTROL").ok().as_deref() == Some("1")
}

/// A launch making the user guide's images (`SKRAFT_GUIDE_SHOTS=1`, docs/guide.md#images):
/// the window as a user sees it, without what only that launch has — the dev build's badge, the
/// control channel's mark — nor the toasts, which come and go; the option cards opaque, as
/// under the pointer, the view not showing through them.
pub fn guide_shots() -> bool {
    std::env::var("SKRAFT_GUIDE_SHOTS").ok().as_deref() == Some("1")
}

/// The port the environment asks for at launch (`SKRAFT_CONTROL_PORT`).
pub fn env_port() -> Option<u16> {
    std::env::var("SKRAFT_CONTROL_PORT").ok().and_then(|p| p.parse().ok())
}

/// The MCP configuration of this app, as an MCP client's file takes it (Claude Desktop's
/// `claude_desktop_config.json`, others alike): this executable with `--mcp`
/// (docs/control-protocol.md). An AppImage's path is the file's (`APPIMAGE`), not the one it
/// runs from, mounted for the run only.
pub fn mcp_config() -> Option<String> {
    let exe = std::env::var_os("APPIMAGE").map(PathBuf::from).or_else(|| std::env::current_exe().ok())?;
    Some(mcp_config_of(&exe))
}

fn mcp_config_of(exe: &std::path::Path) -> String {
    let config = serde_json::json!({
        "mcpServers": { "skraft": { "command": exe, "args": ["--mcp"] } }
    });
    serde_json::to_string_pretty(&config).unwrap_or_default()
}

/// The console's texts in the app's language, by their last name (`skraft_control::console`,
/// its page's script reads them so). Their placeholders are left to the page, which fills them.
fn console_texts() -> serde_json::Value {
    use skraft_i18n::t;
    serde_json::json!({
        "title": t!("console.title"),
        "open_from_app": t!("console.open_from_app"),
        "connected": t!("console.connected"),
        "disconnected": t!("console.disconnected"),
        "network_error": t!("console.network_error", error = "%{error}"),
        "document": t!("console.document"),
        "no_document": t!("console.no_document"),
        "methods": t!("console.methods"),
        "history": t!("console.history"),
        "history_empty": t!("console.history_empty"),
        "filter": t!("console.filter"),
        "clear": t!("console.clear"),
        "reads": t!("console.reads"),
        "reads_tip": t!("console.reads_tip"),
        "changes": t!("console.changes"),
        "changes_tip": t!("console.changes_tip"),
        "headless": t!("console.headless"),
        "headless_tip": t!("console.headless_tip"),
        "pick_method": t!("console.pick_method"),
        "no_params": t!("console.no_params"),
        "form": t!("console.form"),
        "json": t!("console.json"),
        "json_invalid": t!("console.json_invalid", error = "%{error}"),
        "as_json": t!("console.as_json"),
        "optional": t!("console.optional"),
        "default": t!("console.default", value = "%{value}"),
        "unset": t!("console.unset"),
        "variant": t!("console.variant"),
        "add": t!("console.add"),
        "remove": t!("console.remove"),
        "bool_yes": t!("console.bool_yes"),
        "bool_no": t!("console.bool_no"),
        "send": t!("console.send"),
        "send_tip": t!("console.send_tip"),
        "response": t!("console.response"),
        "waiting": t!("console.waiting"),
        "status": t!("console.status", status = "%{status}", ms = "%{ms}"),
        "copy": t!("console.copy"),
        "copied": t!("console.copied"),
        "image": t!("console.image"),
    })
}

/// How long the title bar's mark flashes after a request.
pub const FLASH: Duration = Duration::from_millis(600);

/// The channel as the app holds it: on (running, or failed to start: the user asked for it
/// and the title bar says why it is not running) or off.
pub struct Remote {
    control: Option<Control>,
    error: Option<String>,
    port: u16,
    /// Where its token and discovery files go (none: not written, tests).
    dir: Option<PathBuf>,
    wake: Arc<dyn Fn() + Send + Sync>,
    /// The served count last seen, and when it last grew.
    seen: u64,
    last: Option<Instant>,
    /// No App Nap while it runs: a covered window still answers (`system::awake`).
    #[cfg(target_os = "macos")]
    awake: Option<super::awake::Awake>,
}

/// What the title bar shows of it.
#[derive(Clone, Debug, PartialEq)]
pub enum Status {
    Off,
    On {
        port: u16,
        served: u64,
        /// 1 just after a request, down to 0 after [`FLASH`].
        flash: f32,
        /// Its token file, if written.
        token_file: Option<PathBuf>,
        /// The console's address, its token in it ([`skraft_control::console::url`]).
        console: String,
    },
    Failed {
        port: u16,
        error: String,
    },
}

impl Remote {
    pub fn new(port: u16, dir: Option<PathBuf>, wake: impl Fn() + Send + Sync + 'static) -> Self {
        Remote {
            control: None,
            error: None,
            port,
            dir,
            wake: Arc::new(wake),
            seen: 0,
            last: None,
            #[cfg(target_os = "macos")]
            awake: None,
        }
    }

    /// Asked for: running, or failed to start.
    pub fn is_on(&self) -> bool {
        self.control.is_some() || self.error.is_some()
    }

    /// Switches it on (again: a failed start is tried again) or off. The error, if it fails.
    pub fn set(&mut self, on: bool) -> Result<(), String> {
        self.control = None;
        self.error = None;
        #[cfg(target_os = "macos")]
        {
            self.awake = None;
        }
        if !on {
            return Ok(());
        }
        let wake = self.wake.clone();
        match Control::start(self.port, self.dir.as_deref(), console_texts, move || wake()) {
            Ok(c) => {
                log::info!("control channel on 127.0.0.1:{}", c.port);
                self.seen = c.served();
                self.control = Some(c);
                #[cfg(target_os = "macos")]
                {
                    self.awake = Some(super::awake::Awake::begin());
                }
                Ok(())
            }
            Err(e) => {
                self.error = Some(e.clone());
                Err(e)
            }
        }
    }

    /// Moves it to `port`: started again there only if it is on and the port changes.
    pub fn set_port(&mut self, port: u16) -> Result<(), String> {
        if port == self.port {
            return Ok(());
        }
        self.port = port;
        if self.is_on() { self.set(true) } else { Ok(()) }
    }

    pub fn control(&self) -> Option<&Control> {
        self.control.as_ref()
    }

    /// Its state now; notes the requests served since the last call.
    pub fn status(&mut self) -> Status {
        if let Some(e) = &self.error {
            return Status::Failed { port: self.port, error: e.clone() };
        }
        let Some(c) = &self.control else { return Status::Off };
        let served = c.served();
        if served != self.seen {
            self.seen = served;
            self.last = Some(Instant::now());
        }
        let flash = self.last.map_or(0.0, |t| 1.0 - (t.elapsed().as_secs_f32() / FLASH.as_secs_f32()).min(1.0));
        Status::On { port: c.port, served, flash, token_file: c.token_file(), console: skraft_control::console::url(c.port, c.token()) }
    }
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};
    use std::net::TcpStream;

    use super::*;

    fn ping(port: u16, token: &str) -> String {
        let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
        let body = "{\"method\":\"app.ping\"}";
        let head = format!("POST /call HTTP/1.1\r\nX-Skraft: 1\r\nAuthorization: Bearer {token}\r\nContent-Length: {}\r\n\r\n", body.len());
        s.write_all(format!("{head}{body}").as_bytes()).unwrap();
        let mut out = String::new();
        s.read_to_string(&mut out).unwrap();
        out
    }

    #[test]
    fn the_mcp_configuration_names_this_executable() {
        let config = mcp_config_of(std::path::Path::new(r"C:\Program Files\Skraft\skraft.exe"));
        let v: serde_json::Value = serde_json::from_str(&config).unwrap();
        assert_eq!(v["mcpServers"]["skraft"]["command"], r"C:\Program Files\Skraft\skraft.exe");
        assert_eq!(v["mcpServers"]["skraft"]["args"], serde_json::json!(["--mcp"]));
        // Written as the guide shows it, the backslashes doubled.
        assert!(config.contains(r#""C:\\Program Files\\Skraft\\skraft.exe""#), "{config}");
    }

    #[test]
    fn stopping_frees_the_port_and_starting_again_works() {
        let mut remote = Remote::new(0, None, || {});
        remote.set(true).unwrap();
        let (port, token) = (remote.control().unwrap().port, remote.control().unwrap().token().to_owned());
        let answer = ping(port, &token);
        assert!(answer.contains("\"ok\":true"), "{answer}");
        assert!(matches!(remote.status(), Status::On { served: 1, .. }));
        remote.set(false).unwrap();
        assert_eq!(remote.status(), Status::Off);
        // The listener is gone: the port can be taken again.
        let mut again = None;
        for _ in 0..50 {
            if let Ok(c) = Control::start(port, None, || serde_json::Value::Null, || {}) {
                again = Some(c);
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(again.map(|c| c.port), Some(port));
    }

    #[test]
    fn a_port_taken_leaves_it_failed_but_on() {
        let first = Control::start(0, None, || serde_json::Value::Null, || {}).unwrap();
        let mut remote = Remote::new(first.port, None, || {});
        assert!(remote.set(true).is_err());
        assert!(remote.is_on());
        assert!(matches!(remote.status(), Status::Failed { .. }));
        drop(first);
        remote.set(false).unwrap();
        assert!(!remote.is_on());
    }

    #[test]
    fn a_new_port_restarts_it_only_when_on_and_changed() {
        let mut remote = Remote::new(0, None, || {});
        remote.set(true).unwrap();
        let first = remote.control().unwrap().port;
        // Port 0 again: the same, nothing restarted.
        remote.set_port(0).unwrap();
        assert_eq!(remote.control().unwrap().port, first);
        // Off: the port is only noted.
        remote.set(false).unwrap();
        let taken = Control::start(0, None, || serde_json::Value::Null, || {}).unwrap();
        remote.set_port(taken.port).unwrap();
        assert!(!remote.is_on());
        // On, to a port taken: failed, still on; back to a free one: running.
        remote.set_port(0).unwrap();
        remote.set(true).unwrap();
        assert!(remote.set_port(taken.port).is_err());
        assert!(matches!(remote.status(), Status::Failed { .. }));
        remote.set_port(0).unwrap();
        assert!(matches!(remote.status(), Status::On { .. }));
    }
}
