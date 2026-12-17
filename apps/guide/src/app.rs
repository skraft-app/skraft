//! The running app as a scenario's [`Target`] (docs/guide.md#images): each scenario on a new
//! document of its own, each shot the view's image written to `guide/images/<language>/` (the
//! app launched in that language).

use std::path::PathBuf;
use std::time::Duration;

use serde_json::{Value, json};
use skraft_control::{Answer, Call, Outcome};

use crate::clip::{BUDGET, Frame, encode};
use crate::frame::{Cursor, Rect, draw_cursor, framed};
use crate::{Mark, Pointer, Target, UiShot};

/// A clip's density, pixels per point: half the images', the clips staying light.
const CLIP_DENSITY: f32 = 1.0;
/// Room around a clip's `fit` (points): [`frame`]'s margin, the grips drawn past the box.
const FIT_MARGIN: f32 = 10.0;

/// The guide's images' size in pixels: whatever the screen and the window, the same images;
/// twice what a page shows them at, sharp on a dense screen.
pub const SHOT_SIZE: [u32; 2] = [1600, 1000];

/// The app listening on `port`, with `token`.
pub struct App {
    port: u16,
    token: String,
    /// Where the images go.
    out: PathBuf,
    /// The app's interface language, the images'.
    language: String,
    /// The frames of the clip being filmed.
    frames: Vec<Frame>,
    /// Its region cut down to its `fit` (the window's points), the same for all its frames.
    fit: Option<Rect>,
}

impl App {
    /// The app on `port` (its token from `SKRAFT_CONTROL_TOKEN` or its token file), in
    /// `language`, its images into `out`.
    pub fn connect(port: u16, language: &str, out: PathBuf) -> Result<App, String> {
        let dir = skraft_control::server::default_dir().unwrap_or_default();
        let (port, token) = skraft_control::server::discover(&dir, Some(port))?;
        let app = App { port, token, out, language: language.to_string(), frames: Vec::new(), fit: None };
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

    /// The image `ui` asks for: the window framed on its region ([`framed`]), at `density`, the
    /// handle `fit` standing for the rect `fit`; and that region, in the window's points.
    fn ui_image(&self, ui: &UiShot, density: f32, fit: Option<Rect>) -> Result<(image::RgbaImage, Rect), String> {
        // The handles of the last whole frame, then the window as it is drawn.
        let listed = self.json("ui.handles", json!({}))?;
        let ppp = listed["pixels_per_point"].as_f64().unwrap_or(1.0) as f32;
        let handles = listed["handles"].as_array().cloned().unwrap_or_default();
        // `view`: the 3D view's free part — the window's pixels, with what is drawn over
        // the scene (grips, markers, labels) —, its rect in the window's points.
        let view = match ui.around.iter().any(|a| a == "view") {
            true => {
                let camera = self.json("view.camera", Value::Null)?;
                let viewport = handles.iter().find(|h| h["name"] == "viewport").ok_or("no viewport drawn")?;
                let origin = [viewport["min"][0].as_f64().unwrap_or(0.0), viewport["min"][1].as_f64().unwrap_or(0.0)];
                let free = &camera["free_area"];
                let at = |k: &str, i: usize| free[k][i].as_f64().map(|v| (v + origin[i]) as f32);
                Some(Rect {
                    min: [at("min", 0).ok_or("no free area")?, at("min", 1).ok_or("no free area")?],
                    max: [at("max", 0).ok_or("no free area")?, at("max", 1).ok_or("no free area")?],
                })
            }
            false => None,
        };
        let window = self.png("ui.screenshot", Value::Null)?;
        let find = |name: &str| {
            if name == "view" {
                return view;
            }
            if name == "fit" {
                return fit;
            }
            let h = handles.iter().find(|h| h["name"] == name)?;
            let at = |k: &str, i: usize| h[k][i].as_f64().map(|v| v as f32);
            Some(Rect { min: [at("min", 0)?, at("min", 1)?], max: [at("max", 0)?, at("max", 1)?] })
        };
        framed(&window, ppp, ui, find, density)
    }

    /// Where `pointer` is in the window's points: its viewport pixel from the viewport's top left
    /// corner; none behind the eye.
    fn pointer_at(&self, pointer: &Pointer) -> Result<Option<[f32; 2]>, String> {
        let listed = self.json("ui.handles", json!({ "prefix": "viewport" }))?;
        let viewport = listed["handles"].as_array().and_then(|h| h.iter().find(|h| h["name"] == "viewport")).ok_or("no viewport drawn")?;
        let origin = [viewport["min"][0].as_f64().unwrap_or(0.0), viewport["min"][1].as_f64().unwrap_or(0.0)];
        let px = match pointer {
            Pointer::Px(px) => Some(*px),
            Pointer::At(at, offset) => {
                let projected = self.json("view.project", json!({ "points": [at] }))?;
                serde_json::from_value::<[f64; 2]>(projected["points"][0]["px"].clone())
                    .ok()
                    .map(|px| [px[0] + offset[0], px[1] + offset[1]])
            }
        };
        Ok(px.map(|px| [(px[0] + origin[0]) as f32, (px[1] + origin[1]) as f32]))
    }

    /// [`Self::ui_image`], tried again 2 s at most while a handle is not drawn: a region being laid
    /// out again (the ribbon after a change of tool) may lack it for a frame or two.
    fn ui_image_retried(&self, ui: &UiShot, density: f32, fit: Option<Rect>) -> Result<(image::RgbaImage, Rect), String> {
        let mut tries = 0;
        loop {
            match self.ui_image(ui, density, fit) {
                Err(e) if e.starts_with("no handle") && tries < 10 => {
                    tries += 1;
                    std::thread::sleep(Duration::from_millis(200));
                }
                done => return done,
            }
        }
    }

    fn json(&self, method: &str, params: Value) -> Result<Value, String> {
        match skraft_control::server::call(self.port, &self.token, &Call::new(method, params).from_client(Some("guide".into()))) {
            Ok(Answer::Json(v)) => Ok(v),
            Ok(Answer::Png(_)) => Err(format!("{method}: an image, not JSON")),
            Err(e) => Err(format!("{method}: {}", e.message())),
        }
    }

    /// The window's rect (points) of the box of `points` as the camera shows it, its eight
    /// corners projected, kept inside the view's free part; [`frame`]'s margin then goes around.
    fn fit_rect(&self, points: &[[f64; 3]]) -> Result<Rect, String> {
        let (lo, hi) = points.iter().fold(([f64::MAX; 3], [f64::MIN; 3]), |(lo, hi), p| {
            (std::array::from_fn(|i| lo[i].min(p[i])), std::array::from_fn(|i| hi[i].max(p[i])))
        });
        let corners: Vec<[f64; 3]> = (0..8)
            .map(|k| {
                [if k & 1 == 0 { lo[0] } else { hi[0] }, if k & 2 == 0 { lo[1] } else { hi[1] }, if k & 4 == 0 { lo[2] } else { hi[2] }]
            })
            .collect();
        let projected = self.json("view.project", json!({ "points": corners }))?;
        let listed = self.json("ui.handles", json!({ "prefix": "viewport" }))?;
        let viewport = listed["handles"].as_array().and_then(|h| h.iter().find(|h| h["name"] == "viewport")).ok_or("no viewport drawn")?;
        let origin = [viewport["min"][0].as_f64().unwrap_or(0.0), viewport["min"][1].as_f64().unwrap_or(0.0)];
        let free = &self.json("view.camera", Value::Null)?["free_area"];
        let (mut min, mut max) = ([f64::MAX; 2], [f64::MIN; 2]);
        for p in projected["points"].as_array().ok_or("view.project: no points")? {
            let px: [f64; 2] = serde_json::from_value(p["px"].clone()).map_err(|_| "fit: a point behind the eye")?;
            for i in 0..2 {
                min[i] = min[i].min(px[i]);
                max[i] = max[i].max(px[i]);
            }
        }
        let at = |k: &str, i: usize| free[k][i].as_f64().ok_or("no free area");
        let (fmin, fmax) = ([at("min", 0)?, at("min", 1)?], [at("max", 0)?, at("max", 1)?]);
        // Inside the free part, the margin included.
        let m = f64::from(FIT_MARGIN);
        let rect = |i: usize| ((min[i] - m).max(fmin[i]) + m + origin[i], (max[i] + m).min(fmax[i]) - m + origin[i]);
        let (x, y) = (rect(0), rect(1));
        if x.1 <= x.0 || y.1 <= y.0 {
            return Err("fit: its box is out of the view (a clip's camera to show it)".into());
        }
        Ok(Rect { min: [x.0 as f32, y.0 as f32], max: [x.1 as f32, y.1 as f32] })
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
        // The ribbon keeps the tab a scenario left it on (« Inspecter » after `capture`): a
        // ribbon too narrow for all its groups starts again on its first tab.
        let tabs = self.json("ui.handles", json!({ "prefix": "ribbon_tab:build" }))?;
        if tabs["handles"].as_array().is_some_and(|h| !h.is_empty()) {
            self.json("ui.click", json!({ "where": { "handle": "ribbon_tab:build" } }))?;
            std::thread::sleep(Duration::from_millis(200));
        }
        Ok(())
    }
}

impl Target for App {
    fn call(&mut self, call: &Call) -> Outcome {
        // A widget shown by the step before (an item's entity info after its tile's click) may
        // lack its handle for a frame or two: tried again, 2 s at most, as the shots.
        let mut tries = 0;
        loop {
            match skraft_control::server::call(self.port, &self.token, call) {
                Err(skraft_control::Error::Failed(e)) if call.method.starts_with("ui.") && e.starts_with("no handle") && tries < 10 => {
                    tries += 1;
                    std::thread::sleep(Duration::from_millis(200));
                }
                done => return done,
            }
        }
    }

    fn windowed(&self) -> bool {
        true
    }

    fn language(&self) -> &str {
        &self.language
    }

    fn shot(&mut self, name: &str, ui: Option<&UiShot>, pointer: bool) -> Result<(), String> {
        self.json("app.wait", json!({ "idle": true }))?;
        // The kernel done, the view drawn again with it: a few frames.
        std::thread::sleep(Duration::from_millis(400));
        let png = match ui {
            None => {
                // The pointer off the model, as a user's looking at it: nothing hovered — unless
                // the image is of what follows it.
                if !pointer {
                    self.json("tool.input", json!({ "inputs": [{ "hover": { "px": [4, 4] } }] }))?;
                    std::thread::sleep(Duration::from_millis(150));
                }
                self.png("app.screenshot", json!({ "size": SHOT_SIZE }))?
            }
            Some(ui) => {
                let (image, _) = self.ui_image_retried(ui, crate::frame::DENSITY, None)?;
                let mut bytes = Vec::new();
                image.write_to(&mut std::io::Cursor::new(&mut bytes), image::ImageFormat::Png).map_err(|e| e.to_string())?;
                bytes
            }
        };
        std::fs::create_dir_all(&self.out).map_err(|e| format!("{}: {e}", self.out.display()))?;
        let path = self.out.join(format!("{name}.png"));
        std::fs::write(&path, png).map_err(|e| format!("{}: {e}", path.display()))
    }

    fn frame(&mut self, around: &[String], fit: &[[f64; 3]], marks: &[(Mark, f32)]) -> Result<(), String> {
        self.json("app.wait", json!({ "idle": true }))?;
        // The view drawn again with the last input: a few frames.
        std::thread::sleep(Duration::from_millis(150));
        if !fit.is_empty() && self.fit.is_none() {
            self.fit = Some(self.fit_rect(fit)?);
        }
        let mut ui = UiShot { around: around.to_vec(), mark: Vec::new(), number: Vec::new() };
        if self.fit.is_some() {
            ui.around = vec!["fit".into()];
        }
        // One capture, a frame per mark drawn over it: what the hand does while the window stays.
        let (image, region) = self.ui_image_retried(&ui, CLIP_DENSITY, self.fit)?;
        let mut known: Vec<(Pointer, Option<[f32; 2]>)> = Vec::new();
        for (mark, hold) in marks {
            let mut image = image.clone();
            if let Some(pointer) = &mark.pointer {
                let at = match known.iter().find(|(p, _)| p == pointer) {
                    Some((_, at)) => *at,
                    None => {
                        let at = self.pointer_at(pointer)?;
                        known.push((pointer.clone(), at));
                        at
                    }
                };
                if let Some(at) = at {
                    let cursor = Cursor { at, down: mark.down, release: mark.release, keys: mark.keys.clone() };
                    draw_cursor(&mut image, region, CLIP_DENSITY, &cursor)?;
                }
            }
            self.frames.push(Frame { image, hold: *hold });
        }
        Ok(())
    }

    fn clip(&mut self, name: &str, hold: f32) -> Result<(), String> {
        let mut frames = std::mem::take(&mut self.frames);
        self.fit = None;
        if let Some(last) = frames.last_mut() {
            last.hold = hold;
        }
        let apng = encode(&frames)?;
        std::fs::create_dir_all(&self.out).map_err(|e| format!("{}: {e}", self.out.display()))?;
        let path = self.out.join(format!("{name}.png"));
        std::fs::write(&path, &apng).map_err(|e| format!("{}: {e}", path.display()))?;
        // Written, to be looked at, but refused past the budget.
        if apng.len() > BUDGET {
            return Err(format!("clip {name}: {} KB, more than {} KB: fewer frames or a smaller region", apng.len() / 1024, BUDGET / 1024));
        }
        Ok(())
    }
}
