//! The running app as a scenario's [`Target`] (docs/guide.md#images): each scenario on a new
//! document of its own, each shot the view's image written to `guide/images/<language>/` (the
//! app launched in that language).

use std::path::PathBuf;
use std::time::Duration;

use serde_json::{Value, json};
use skraft_control::{Answer, Call, Outcome};

use crate::frame::{Rect, frame};
use crate::{Target, UiShot};

/// The guide's images' size in pixels: whatever the screen and the window, the same images;
/// twice what a page shows them at, sharp on a dense screen.
pub const SHOT_SIZE: [u32; 2] = [1600, 1000];

/// The app listening on `port`, with `token`.
pub struct App {
    port: u16,
    token: String,
    /// Where the images go.
    out: PathBuf,
}

impl App {
    /// The app on `port` (its token from `SKRAFT_CONTROL_TOKEN` or its token file), its images
    /// into `out`.
    pub fn connect(port: u16, out: PathBuf) -> Result<App, String> {
        let dir = skraft_control::server::default_dir().unwrap_or_default();
        let (port, token) = skraft_control::server::discover(&dir, Some(port))?;
        let app = App { port, token, out };
        app.json("app.ping", Value::Null)?;
        Ok(app)
    }

    fn png(&self, method: &str, params: Value) -> Result<Vec<u8>, String> {
        match skraft_control::server::call(self.port, &self.token, &Call::new(method, params).from_client(Some("guide".into()))) {
            Ok(Answer::Png(png)) => Ok(png),
            Ok(Answer::Json(v)) => Err(format!("{method}: JSON, not an image: {v}")),
            Err(e) => Err(format!("{method}: {}", e.message())),
        }
    }

    fn json(&self, method: &str, params: Value) -> Result<Value, String> {
        match skraft_control::server::call(self.port, &self.token, &Call::new(method, params).from_client(Some("guide".into()))) {
            Ok(Answer::Json(v)) => Ok(v),
            Ok(Answer::Png(_)) => Err(format!("{method}: an image, not JSON")),
            Err(e) => Err(format!("{method}: {}", e.message())),
        }
    }

    /// A new document, the only one open, in the modelling workspace: where a scenario starts.
    pub fn fresh_document(&mut self) -> Result<(), String> {
        self.json("app.docs", json!({ "action": "new" }))?;
        loop {
            let docs = self.json("app.docs", json!({ "action": "list" }))?;
            let count = docs["docs"].as_array().map_or(0, Vec::len);
            let shown = docs["shown"].as_u64().unwrap_or(0) as usize;
            if count <= 1 {
                break;
            }
            let other = if shown == 0 { 1 } else { 0 };
            self.json("app.docs", json!({ "action": "close", "index": other, "force": true }))?;
        }
        self.json("app.workspace", json!({ "id": "modelling" }))?;
        // A few frames: the new document's view laid out before a click is aimed in it.
        self.json("app.wait", json!({ "idle": true }))?;
        std::thread::sleep(Duration::from_millis(500));
        Ok(())
    }
}

impl Target for App {
    fn call(&mut self, call: &Call) -> Outcome {
        skraft_control::server::call(self.port, &self.token, call)
    }

    fn shot(&mut self, name: &str, ui: Option<&UiShot>) -> Result<(), String> {
        self.json("app.wait", json!({ "idle": true }))?;
        // The kernel done, the view drawn again with it: a few frames.
        std::thread::sleep(Duration::from_millis(400));
        let png = match ui {
            None => {
                // The pointer off the model, as a user's looking at it: nothing hovered.
                self.json("tool.input", json!({ "inputs": [{ "hover": { "px": [4, 4] } }] }))?;
                std::thread::sleep(Duration::from_millis(150));
                self.png("app.screenshot", json!({ "size": SHOT_SIZE }))?
            }
            Some(ui) => {
                // The handles of the last whole frame, then the window as it is drawn.
                let listed = self.json("ui.handles", json!({}))?;
                let ppp = listed["pixels_per_point"].as_f64().unwrap_or(1.0) as f32;
                let handles = listed["handles"].as_array().cloned().unwrap_or_default();
                let window = self.png("ui.screenshot", Value::Null)?;
                let find = |name: &str| {
                    let h = handles.iter().find(|h| h["name"] == name)?;
                    let at = |k: &str, i: usize| h[k][i].as_f64().map(|v| v as f32);
                    Some(Rect { min: [at("min", 0)?, at("min", 1)?], max: [at("max", 0)?, at("max", 1)?] })
                };
                frame(&window, ppp, ui, find)?
            }
        };
        std::fs::create_dir_all(&self.out).map_err(|e| format!("{}: {e}", self.out.display()))?;
        let path = self.out.join(format!("{name}.png"));
        std::fs::write(&path, png).map_err(|e| format!("{}: {e}", path.display()))
    }
}
