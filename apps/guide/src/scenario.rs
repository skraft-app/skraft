//! A scenario and how it is played (docs/guide.md#scenarios).

use std::path::Path;

use serde::Deserialize;
use serde_json::{Map, Value};
use skraft_control::{Answer, Call, Error, Outcome};
use skraft_model::Document;
use skraft_tools::Editor;

/// What a page of the guide shows, from an empty document.
#[derive(Clone, Debug)]
pub struct Scenario {
    /// Its file's name without `.json`.
    pub name: String,
    /// What it makes, in a sentence (for whoever reads the file).
    pub summary: String,
    pub steps: Vec<Step>,
}

/// One step: a call of the protocol, an image taken, or a clip filmed.
#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    /// `method` with `params`; then each JSON pointer of `expect` must give its value in the
    /// answer (numbers to 1e-6 near, objects by the keys given, `null` also for a value not
    /// there). `window`: a call only the app's window answers (`app.run`, `ui.click`…), or one
    /// that checks what such a call did: played against the app, left out headless. `language`:
    /// played only for that language's images (French headless) — words typed into the
    /// interface, which differ from one language to another.
    Call { method: String, params: Value, expect: Map<String, Value>, window: bool, language: Option<String> },
    /// An image, `guide/images/<language>/<name>.png`: the 3D view, or with `ui` a part of the
    /// window — where to click. `pointer`: the view's image with the pointer left where the last
    /// input put it — a preview that follows it, a tool's hover —, else moved off the model.
    Shot { name: String, ui: Option<UiShot>, pointer: bool },
    /// A clip, `guide/images/<language>/<name>.png` (an animated PNG, docs/guide.md#clips): its
    /// calls played in order, a frame of the window's region `around` taken after each, the
    /// pointer drawn where the last input put it; its last frame held `hold` seconds. `fit`:
    /// world points, the region cut down to their box as the camera shows it, with a margin.
    /// `camera`: `view.camera`'s params for the clip only, the camera before it set again after.
    Clip { name: String, around: Vec<String>, fit: Vec<[f64; 3]>, camera: Option<Value>, frames: Vec<ClipFrame>, hold: f32 },
}

/// A call of a clip and the frame taken after it, held `hold` seconds.
#[derive(Clone, Debug, PartialEq)]
pub struct ClipFrame {
    pub method: String,
    pub params: Value,
    pub expect: Map<String, Value>,
    pub hold: f32,
}

/// How long a clip's frame stays by default: 12 frames a second.
pub const FRAME: f32 = 1.0 / 12.0;
/// How long a clip's last frame stays by default: the result seen before the clip starts again.
pub const END_HOLD: f32 = 1.5;
/// The most frames a clip may have: the guide stays light.
pub const MAX_FRAMES: usize = 60;

/// Where the pointer is in a clip's frame: at a world point moved by pixels (`offset_px`: a grip
/// drawn a set distance on screen from a point), or a pixel of the viewport.
#[derive(Clone, Debug, PartialEq)]
pub enum Pointer {
    At([f64; 3], [f64; 2]),
    Px([f64; 2]),
}

/// What a clip's frame shows over the window, as a screen recording shows the hand: the pointer,
/// its button, the keys typed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mark {
    /// Where the pointer is drawn; not before the clip's first pointer input.
    pub pointer: Option<Pointer>,
    /// How far its button is down, 0 to 1: the pointer sinks a little, a dark halo grows under it.
    pub down: f32,
    /// The button released: how far its halo has widened and faded, 0 to 1.
    pub release: Option<f32>,
    /// The keys typed so far (`80`), on a key cap under the pointer: the measurements' field is
    /// out of the region filmed.
    pub keys: Option<String>,
}

/// What the button does in a call of a clip: a click (pressed, then released: the halo widens and
/// fades) is told apart from a drag (the halo stays while the button is held).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Press {
    #[default]
    None,
    Click,
    Held,
}

impl Press {
    /// What the last pointer input of a `tool.input` call's `params` does with the button.
    fn last_of(params: &Value) -> Press {
        let last = params["inputs"].as_array().and_then(|inputs| {
            inputs.iter().rev().find_map(|input| {
                let kind = input.as_object()?.keys().next()?;
                matches!(kind.as_str(), "hover" | "click" | "double_click" | "drag").then(|| kind.clone())
            })
        });
        match last.as_deref() {
            Some("click" | "double_click") => Press::Click,
            Some("drag") => Press::Held,
            _ => Press::None,
        }
    }
}

impl Pointer {
    /// Where the last pointer input of a `tool.input` call's `params` puts it.
    fn last_of(params: &Value) -> Option<Pointer> {
        let point = |p: &Value| {
            let offset: [f64; 2] = p.get("offset_px").and_then(|o| serde_json::from_value(o.clone()).ok()).unwrap_or_default();
            match (p.get("at"), p.get("px")) {
                (Some(at), _) => serde_json::from_value(at.clone()).ok().map(|at| Pointer::At(at, offset)),
                (None, Some(px)) => {
                    serde_json::from_value::<[f64; 2]>(px.clone()).ok().map(|px| Pointer::Px([px[0] + offset[0], px[1] + offset[1]]))
                }
                _ => None,
            }
        };
        params["inputs"].as_array()?.iter().rev().find_map(|input| {
            let (kind, p) = input.as_object()?.iter().next()?;
            match kind.as_str() {
                "hover" | "click" | "double_click" => point(p),
                "drag" => point(&p["to"]),
                _ => None,
            }
        })
    }
}

/// An image of the interface (docs/guide.md#interface-images): the window framed on a region,
/// what to click ringed, the regions numbered.
#[derive(Clone, Debug, PartialEq)]
pub struct UiShot {
    /// The handles of the app (`ribbon`, `ribbon_label:…`, `tool_card`, `card:view.navigator`…)
    /// the image is framed on — their union, with a margin; `window`: the whole window. A
    /// ribbon group: its label (as wide as the group) and one of its buttons.
    pub around: Vec<String>,
    /// Handles ringed in the accent's colour: what to click.
    pub mark: Vec<String>,
    /// Handles numbered 1, 2…, in this order: the regions a page names.
    pub number: Vec<String>,
}

/// A step as written: one of `call`, `shot` or `clip`; in a clip, one of `call` or `glide`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawStep {
    call: Option<String>,
    #[serde(default)]
    params: Value,
    #[serde(default)]
    expect: Map<String, Value>,
    shot: Option<String>,
    around: Option<OneOrMany>,
    #[serde(default)]
    mark: Vec<String>,
    #[serde(default)]
    number: Vec<String>,
    #[serde(default)]
    pointer: bool,
    #[serde(default)]
    window: bool,
    language: Option<String>,
    clip: Option<String>,
    /// A clip's steps.
    steps: Option<Vec<RawStep>>,
    /// In a clip, the pointer moved from a world point to another, a frame at each of `frames`
    /// hovers.
    glide: Option<Glide>,
    /// How long the frame after this step stays (s); a clip's: its last frame.
    hold: Option<f32>,
    /// A clip's region cut down to these world points' box.
    fit: Option<Vec<[f64; 3]>>,
    /// A clip's camera (`view.camera`'s params), the one before it set again after.
    camera: Option<Value>,
    /// What the step is for, for whoever reads the file.
    #[allow(dead_code)]
    note: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Glide {
    from: [f64; 3],
    to: [f64; 3],
    frames: u32,
}

/// A handle, or several.
#[derive(Deserialize)]
#[serde(untagged)]
enum OneOrMany {
    One(String),
    Many(Vec<String>),
}

impl OneOrMany {
    fn list(self) -> Vec<String> {
        match self {
            OneOrMany::One(s) => vec![s],
            OneOrMany::Many(v) => v,
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawScenario {
    summary: String,
    steps: Vec<RawStep>,
}

impl Scenario {
    pub fn read(path: &Path) -> Result<Scenario, String> {
        let name = path.file_stem().and_then(|s| s.to_str()).ok_or_else(|| format!("{}: no name", path.display()))?.to_string();
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        Scenario::parse(&name, &text).map_err(|e| format!("{}: {e}", path.display()))
    }

    pub fn parse(name: &str, text: &str) -> Result<Scenario, String> {
        let raw: RawScenario = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let steps = raw
            .steps
            .into_iter()
            .enumerate()
            .map(|(i, s)| {
                if s.clip.is_some() {
                    return clip(s).map_err(|e| format!("step {}: {e}", i + 1));
                }
                if s.steps.is_some() || s.glide.is_some() || s.hold.is_some() || s.fit.is_some() || s.camera.is_some() {
                    return Err(format!("step {}: steps, glide, hold and fit are a clip's", i + 1));
                }
                let ui_fields = s.around.is_some() || !s.mark.is_empty() || !s.number.is_empty();
                match (s.call, s.shot) {
                    (Some(_), None) if ui_fields || s.pointer => Err(format!("step {}: around, mark, number, pointer are a shot's", i + 1)),
                    (Some(method), None) => {
                        Ok(Step::Call { method, params: s.params, expect: s.expect, window: s.window, language: s.language })
                    }
                    (None, Some(_)) if s.window || s.language.is_some() => Err(format!("step {}: window and language are a call's", i + 1)),
                    (None, Some(name)) if s.params.is_null() && s.expect.is_empty() => {
                        if !is_shot_name(&name) {
                            return Err(format!("step {}: shot {name:?}: lowercase letters, digits and - only", i + 1));
                        }
                        if s.pointer && ui_fields {
                            return Err(format!("step {}: pointer is for an image of the view, not around", i + 1));
                        }
                        let ui = match s.around {
                            Some(around) => {
                                let around = around.list();
                                if around.is_empty() {
                                    return Err(format!("step {}: around names no handle", i + 1));
                                }
                                Some(UiShot { around, mark: s.mark, number: s.number })
                            }
                            None if ui_fields => return Err(format!("step {}: mark and number need around", i + 1)),
                            None => None,
                        };
                        Ok(Step::Shot { name, ui, pointer: s.pointer })
                    }
                    (None, Some(_)) => Err(format!("step {}: a shot takes no params nor expect", i + 1)),
                    _ => Err(format!("step {}: one of call or shot", i + 1)),
                }
            })
            .collect::<Result<_, _>>()?;
        Ok(Scenario { name: name.into(), summary: raw.summary, steps })
    }

    /// The names of its images and clips, in order.
    pub fn shots(&self) -> impl Iterator<Item = &str> {
        self.steps.iter().filter_map(|s| match s {
            Step::Shot { name, .. } | Step::Clip { name, .. } => Some(name.as_str()),
            Step::Call { .. } => None,
        })
    }
}

/// A clip as written: its name, `around` (the region filmed), its `steps` (calls, glides), maybe
/// its last frame's `hold`.
fn clip(s: RawStep) -> Result<Step, String> {
    let name = s.clip.unwrap_or_default();
    if !is_shot_name(&name) {
        return Err(format!("clip {name:?}: lowercase letters, digits and - only"));
    }
    if s.call.is_some() || s.shot.is_some() || s.glide.is_some() {
        return Err("a clip is no call, shot nor glide".into());
    }
    if s.window
        || s.language.is_some()
        || s.pointer
        || !s.mark.is_empty()
        || !s.number.is_empty()
        || !s.params.is_null()
        || !s.expect.is_empty()
    {
        return Err("a clip takes around, steps and hold only".into());
    }
    let around = s.around.map(OneOrMany::list).unwrap_or_default();
    if around.is_empty() {
        return Err("a clip needs around: the region it films".into());
    }
    let mut frames = Vec::new();
    for (k, step) in s.steps.unwrap_or_default().into_iter().enumerate() {
        let at = |e: &str| format!("its step {}: {e}", k + 1);
        let bad = step.shot.is_some()
            || step.clip.is_some()
            || step.fit.is_some()
            || step.camera.is_some()
            || step.steps.is_some()
            || step.around.is_some()
            || step.window
            || step.language.is_some()
            || step.pointer
            || !step.mark.is_empty()
            || !step.number.is_empty();
        if bad {
            return Err(at("a clip's step is a call or a glide, played everywhere"));
        }
        let hold = step.hold.unwrap_or(FRAME);
        if !(hold > 0.0 && hold <= 10.0) {
            return Err(at("hold: more than 0 and at most 10 s"));
        }
        match (step.call, step.glide) {
            (Some(method), None) => frames.push(ClipFrame { method, params: step.params, expect: step.expect, hold }),
            (None, Some(g)) if step.params.is_null() && step.expect.is_empty() && g.frames > 0 => {
                for f in 1..=g.frames {
                    let t = f64::from(f) / f64::from(g.frames);
                    let p: Vec<f64> = (0..3).map(|c| g.from[c] + (g.to[c] - g.from[c]) * t).collect();
                    let params = serde_json::json!({ "inputs": [{ "hover": { "at": p } }] });
                    frames.push(ClipFrame { method: "tool.input".into(), params, expect: Map::new(), hold: FRAME });
                }
                frames.last_mut().expect("a frame at least").hold = hold;
            }
            (None, Some(_)) => return Err(at("a glide takes frames, more than 0, and no params nor expect")),
            _ => return Err(at("one of call or glide")),
        }
    }
    if frames.is_empty() || frames.len() > MAX_FRAMES {
        return Err(format!("a clip has 1 to {MAX_FRAMES} frames, not {}", frames.len()));
    }
    let hold = s.hold.unwrap_or(END_HOLD);
    if !(hold > 0.0 && hold <= 10.0) {
        return Err("hold: more than 0 and at most 10 s".into());
    }
    Ok(Step::Clip { name, around, fit: s.fit.unwrap_or_default(), camera: s.camera, frames, hold })
}

fn is_shot_name(name: &str) -> bool {
    !name.is_empty() && name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// Where a scenario is played: an editor of its own ([`Headless`]) or the app.
pub trait Target {
    fn call(&mut self, call: &Call) -> Outcome;
    /// Takes the image `name`: the view as it is, or with `ui` the window's region; `pointer`:
    /// the pointer left where it is.
    fn shot(&mut self, name: &str, ui: Option<&UiShot>, pointer: bool) -> Result<(), String>;
    /// Takes a clip's frames of the window as it is: its region `around`, cut down to the box of
    /// `fit` (world points) when given, one frame per mark drawn over it, held its seconds.
    fn frame(&mut self, _around: &[String], _fit: &[[f64; 3]], _marks: &[(Mark, f32)]) -> Result<(), String> {
        Ok(())
    }
    /// Writes the clip `name` of the frames taken since the last one, its last frame held `hold`
    /// seconds.
    fn clip(&mut self, _name: &str, _hold: f32) -> Result<(), String> {
        Ok(())
    }
    /// Whether it is the app's window: the steps marked `window` are played only there.
    fn windowed(&self) -> bool {
        false
    }
    /// The language of its interface: the steps marked with another are left out.
    fn language(&self) -> &str {
        "fr"
    }
}

impl<T: Target + ?Sized> Target for &mut T {
    fn call(&mut self, call: &Call) -> Outcome {
        (**self).call(call)
    }

    fn shot(&mut self, name: &str, ui: Option<&UiShot>, pointer: bool) -> Result<(), String> {
        (**self).shot(name, ui, pointer)
    }

    fn frame(&mut self, around: &[String], fit: &[[f64; 3]], marks: &[(Mark, f32)]) -> Result<(), String> {
        (**self).frame(around, fit, marks)
    }

    fn clip(&mut self, name: &str, hold: f32) -> Result<(), String> {
        (**self).clip(name, hold)
    }

    fn windowed(&self) -> bool {
        (**self).windowed()
    }

    fn language(&self) -> &str {
        (**self).language()
    }
}

/// Plays `scenario` on `target`, step by step; the first one failing stops it, named.
pub fn play(scenario: &Scenario, target: &mut dyn Target) -> Result<(), String> {
    for (i, step) in scenario.steps.iter().enumerate() {
        let at = |e: String| format!("{} step {}: {e}", scenario.name, i + 1);
        match step {
            Step::Call { window: true, .. } if !target.windowed() => {}
            Step::Call { language: Some(l), .. } if l != target.language() => {}
            Step::Call { method, params, expect, .. } => run(target, method, params, expect).map_err(at)?,
            Step::Shot { name, ui, pointer } => target.shot(name, ui.as_ref(), *pointer).map_err(at)?,
            Step::Clip { name, around, fit, camera, frames, hold } => {
                // The clip's camera; the one before it kept, to be set again after.
                let before = match camera {
                    Some(params) => {
                        let before = camera_params(target).map_err(at)?;
                        run(target, "view.camera", params, &Map::new()).map_err(at)?;
                        Some(before)
                    }
                    None => None,
                };
                let mut pointer: Option<Pointer> = None;
                for (k, f) in frames.iter().enumerate() {
                    let at = |e: String| at(format!("frame {}: {e}", k + 1));
                    let input = f.method == "tool.input";
                    let typed = if input { typed(&f.params) } else { None };
                    let press = if input { Press::last_of(&f.params) } else { Press::None };
                    let next = if input { Pointer::last_of(&f.params).or(pointer.clone()) } else { pointer.clone() };
                    // What the hand does before the app answers: the keys typed one by one (Enter, the
                    // call, takes them away), the button going down.
                    let keys = if input { pressed(&f.params) } else { None };
                    let before = match (&typed, press) {
                        (Some(text), _) => typing(pointer.as_ref(), text),
                        (None, _) if keys.is_some() => {
                            vec![(Mark { pointer: pointer.clone(), keys, ..Mark::default() }, KEY_NAMED)]
                        }
                        (None, Press::Click) => pressing(next.as_ref()),
                        _ => Vec::new(),
                    };
                    if !before.is_empty() {
                        target.frame(around, fit, &before).map_err(at)?;
                    }
                    run(target, &f.method, &f.params, &f.expect).map_err(at)?;
                    pointer = next;
                    let after = match press {
                        Press::Click => releasing(pointer.as_ref(), f.hold),
                        Press::Held => vec![(Mark { pointer: pointer.clone(), down: 1.0, ..Mark::default() }, f.hold)],
                        Press::None => vec![(Mark { pointer: pointer.clone(), ..Mark::default() }, f.hold)],
                    };
                    target.frame(around, fit, &after).map_err(at)?;
                }
                target.clip(name, *hold).map_err(at)?;
                if let Some(before) = before {
                    run(target, "view.camera", &before, &Map::new()).map_err(at)?;
                }
            }
        }
    }
    Ok(())
}

/// The camera of `target` as `view.camera`'s params that set it again: its eye, target and
/// projection.
fn camera_params(target: &mut dyn Target) -> Result<Value, String> {
    let call = Call::new("view.camera", Value::Null).from_client(Some("guide".into()));
    let camera = json_of("view.camera", target.call(&call))?;
    let projection = &camera["projection"];
    let mut params = serde_json::json!({ "eye": camera["eye"], "target": camera["target"], "perspective": projection["perspective"] });
    for key in ["height", "fov_deg"] {
        if let Some(v) = projection.get(key) {
            params[key] = v.clone();
        }
    }
    Ok(params)
}

/// A click in a clip: the button going down, its frames' `down` and seconds.
const PRESS: [(f32, f32); 2] = [(0.5, 0.05), (1.0, 0.12)];
/// Then released: its halo widening and fading, its frames' progress and seconds.
const RELEASE: [(f32, f32); 3] = [(0.33, 0.05), (0.66, 0.05), (1.0, 0.05)];
/// Typing, as a hand types: the characters of a number one after the other, a pause between two
/// values (`;`), the last held before Enter (s).
const KEY_NEXT: f32 = 0.18;
const KEY_PAUSE: f32 = 0.45;
const KEY_LAST: f32 = 0.6;
/// A named key pressed (→, esc): its cap, a glance.
const KEY_NAMED: f32 = 0.5;

/// The frames of the button going down at `pointer`, before the click is given.
fn pressing(pointer: Option<&Pointer>) -> Vec<(Mark, f32)> {
    PRESS.iter().map(|&(down, s)| (Mark { pointer: pointer.cloned(), down, ..Mark::default() }, s)).collect()
}

/// The frames of the button released, the click given, the last one held the rest of `hold`.
fn releasing(pointer: Option<&Pointer>, hold: f32) -> Vec<(Mark, f32)> {
    let mut marks: Vec<(Mark, f32)> =
        RELEASE.iter().map(|&(r, s)| (Mark { pointer: pointer.cloned(), release: Some(r), ..Mark::default() }, s)).collect();
    let spent: f32 = RELEASE.iter().map(|r| r.1).sum();
    marks.push((Mark { pointer: pointer.cloned(), ..Mark::default() }, (hold - spent).max(FRAME)));
    marks
}

/// The frames of `text` typed key by key at `pointer`, before Enter.
fn typing(pointer: Option<&Pointer>, text: &str) -> Vec<(Mark, f32)> {
    let chars: Vec<char> = text.chars().collect();
    (1..=chars.len())
        .map(|n| {
            let hold = match chars.get(n) {
                None => KEY_LAST,
                Some(&next) if next == ';' || chars[n - 1] == ';' => KEY_PAUSE,
                Some(_) => KEY_NEXT,
            };
            (Mark { pointer: pointer.cloned(), keys: Some(chars[..n].iter().collect()), ..Mark::default() }, hold)
        })
        .collect()
}

/// What a `tool.input` call's `params` type, when they only type values (`vcb`): their texts,
/// `;` between them as in the measurements' field.
fn typed(params: &Value) -> Option<String> {
    let inputs = params["inputs"].as_array()?;
    let texts: Option<Vec<&str>> = inputs.iter().map(|i| i.get("vcb")?.as_str()).collect();
    texts.filter(|t| !t.is_empty()).map(|t| t.join(";"))
}

/// What a `tool.input` call's `params` press, when they only press named keys (`key`): their
/// labels on a key cap (`→`, `esc`); Enter is not shown, as it is not in the project's videos: it
/// takes the keys typed away.
fn pressed(params: &Value) -> Option<String> {
    use skraft_control::params::KeyName;
    let inputs = params["inputs"].as_array()?;
    let names: Option<Vec<KeyName>> = inputs.iter().map(|i| serde_json::from_value(i.get("key")?.get("name")?.clone()).ok()).collect();
    // The macOS key and its equivalent elsewhere on one cap, as in the project's videos.
    let labels: Vec<&str> = names?
        .into_iter()
        .filter_map(|n| match n {
            KeyName::Enter => None,
            KeyName::Escape => Some("esc"),
            KeyName::Delete => Some("⌫"),
            KeyName::Left => Some("←"),
            KeyName::Right => Some("→"),
            KeyName::Up => Some("↑"),
            KeyName::Down => Some("↓"),
            KeyName::Copy => Some("⌥ / Ctrl"),
            KeyName::Shift => Some("⇧"),
            KeyName::Alt => Some("⌘ / Alt"),
            KeyName::Tab => Some("⇥"),
            KeyName::More => Some("⇧ +"),
            KeyName::Fewer => Some("⇧ −"),
        })
        .collect();
    (!labels.is_empty()).then(|| labels.join(" "))
}

/// The answer of a call of `method`, or its refusal said.
pub(crate) fn answer_of(method: &str, outcome: Outcome) -> Result<Answer, String> {
    outcome.map_err(|e| format!("{method}: {}", e.message()))
}

/// The JSON answer of a call of `method`, or why there is none: its refusal, or an image.
pub(crate) fn json_of(method: &str, outcome: Outcome) -> Result<Value, String> {
    match answer_of(method, outcome)? {
        Answer::Json(v) => Ok(v),
        Answer::Png(_) => Err(format!("{method}: an image, not JSON")),
    }
}

/// The image a call of `method` answers, or why there is none: its refusal, or JSON.
pub(crate) fn png_of(method: &str, outcome: Outcome) -> Result<Vec<u8>, String> {
    match answer_of(method, outcome)? {
        Answer::Png(png) => Ok(png),
        Answer::Json(v) => Err(format!("{method}: JSON, not an image: {v}")),
    }
}

/// Calls `method` with `params` on `target`, then checks `expect` in its answer.
fn run(target: &mut dyn Target, method: &str, params: &Value, expect: &Map<String, Value>) -> Result<(), String> {
    let call = Call::new(method.to_string(), params.clone()).from_client(Some("guide".into()));
    // An image checks nothing: no value in it.
    let answer = match answer_of(method, target.call(&call))? {
        Answer::Json(v) => v,
        Answer::Png(_) => Value::Null,
    };
    for (pointer, want) in expect {
        // `null` expected: the value null or not there at all (an empty list left out).
        let got = match answer.pointer(pointer) {
            None if want.is_null() => continue,
            got => got.ok_or_else(|| format!("{method}: no {pointer:?} in {answer}"))?,
        };
        if !matches(got, want) {
            return Err(format!("{method}: {pointer} is {got}, expected {want}"));
        }
    }
    Ok(())
}

/// Does `got` match `want`: numbers to 1e-6 near (relative past 1), arrays item by item,
/// objects by `want`'s keys only, the rest equal.
fn matches(got: &Value, want: &Value) -> bool {
    match (got, want) {
        (Value::Number(g), Value::Number(w)) => match (g.as_f64(), w.as_f64()) {
            (Some(g), Some(w)) => (g - w).abs() <= 1e-6 * w.abs().max(1.0),
            _ => g == w,
        },
        (Value::Array(g), Value::Array(w)) => g.len() == w.len() && g.iter().zip(w).all(|(g, w)| matches(g, w)),
        (Value::Object(g), Value::Object(w)) => w.iter().all(|(k, w)| g.get(k).is_some_and(|g| matches(g, w))),
        _ => got == want,
    }
}

/// An editor of its own on an empty document, the kernel inline, a viewport of 1280 × 800:
/// what the tests play the scenarios on. It takes no images.
pub struct Headless {
    pub editor: Editor,
}

impl Default for Headless {
    fn default() -> Self {
        Headless { editor: skraft_control::editor::headless(Document::new(), "guide") }
    }
}

impl Target for Headless {
    fn call(&mut self, call: &Call) -> Outcome {
        if let Some(outcome) = skraft_control::editor::call(&mut self.editor, call) {
            return outcome;
        }
        match call.method.as_str() {
            // The kernel runs inline: what was asked is done. Answered as the app answers it.
            "app.wait" => {
                self.editor.poll();
                let mut v = skraft_control::editor::stamp(&self.editor, 1);
                v["timed_out"] = serde_json::json!(false);
                Ok(Answer::Json(v))
            }
            "app.state" => Ok(Answer::Json(skraft_control::editor::state(&self.editor))),
            m => Err(Error::Unavailable(format!("{m}: not played headless (a scenario keeps to the editor's methods)"))),
        }
    }

    fn shot(&mut self, _: &str, _: Option<&UiShot>, _: bool) -> Result<(), String> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn steps_are_read_strictly() {
        let s = Scenario::parse(
            "t",
            r#"{ "summary": "s", "steps": [ { "call": "app.wait" }, { "shot": "t-01" }, { "shot": "t-02", "around": "ribbon", "mark": ["ribbon:tool.cuboid"] } ] }"#,
        )
        .unwrap();
        assert_eq!(s.shots().collect::<Vec<_>>(), ["t-01", "t-02"]);
        assert_eq!(
            s.steps[2],
            Step::Shot {
                name: "t-02".into(),
                ui: Some(UiShot { around: vec!["ribbon".into()], mark: vec!["ribbon:tool.cuboid".into()], number: vec![] }),
                pointer: false,
            }
        );
        for bad in [
            r#"{ "summary": "s", "steps": [ {} ] }"#,
            r#"{ "summary": "s", "steps": [ { "call": "app.wait", "shot": "a" } ] }"#,
            r#"{ "summary": "s", "steps": [ { "shot": "A b" } ] }"#,
            r#"{ "summary": "s", "steps": [ { "shot": "a", "expect": { "/x": 1 } } ] }"#,
            r#"{ "summary": "s", "steps": [ { "call": "app.wait", "typo": 1 } ] }"#,
            r#"{ "summary": "s", "steps": [ { "shot": "a", "mark": ["ribbon:tool.cuboid"] } ] }"#,
            r#"{ "summary": "s", "steps": [ { "call": "app.wait", "around": "ribbon" } ] }"#,
        ] {
            assert!(Scenario::parse("t", bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_clip_is_read_with_its_glides() {
        let s = Scenario::parse(
            "t",
            r#"{ "summary": "s", "steps": [ { "clip": "t-03", "around": "view", "hold": 2, "steps": [
                { "call": "tool.input", "params": { "inputs": [{ "click": { "at": [0, 0, 0] } }] }, "hold": 0.5 },
                { "glide": { "from": [0, 0, 0], "to": [30, 0, 0], "frames": 3 }, "hold": 1 } ] } ] }"#,
        )
        .unwrap();
        assert_eq!(s.shots().collect::<Vec<_>>(), ["t-03"]);
        let Step::Clip { around, frames, hold, .. } = &s.steps[0] else { panic!("{:?}", s.steps[0]) };
        assert_eq!((around.as_slice(), *hold), (["view".to_string()].as_slice(), 2.0));
        assert_eq!(frames.iter().map(|f| f.hold).collect::<Vec<_>>(), [0.5, FRAME, FRAME, 1.0]);
        assert_eq!(frames[2].params["inputs"][0]["hover"]["at"], json!([20.0, 0.0, 0.0]));
        assert_eq!(Pointer::last_of(&frames[0].params), Some(Pointer::At([0.0, 0.0, 0.0], [0.0, 0.0])));
        let grip = json!({ "inputs": [{ "click": { "at": [1, 2, 3], "offset_px": [-4, 5] } }] });
        assert_eq!(Pointer::last_of(&grip), Some(Pointer::At([1.0, 2.0, 3.0], [-4.0, 5.0])));
        assert_eq!(Press::last_of(&frames[0].params), Press::Click);
        assert_eq!(Press::last_of(&frames[1].params), Press::None);
        assert_eq!(typed(&json!({ "inputs": [{ "vcb": "800" }] })).as_deref(), Some("800"));
        assert_eq!(pressed(&json!({ "inputs": [{ "key": { "name": "right" } }] })).as_deref(), Some("→"));
        assert_eq!(pressed(&json!({ "inputs": [{ "key": { "name": "enter" } }] })), None);
        assert_eq!(pressed(&json!({ "inputs": [{ "key": { "name": "copy" } }] })).as_deref(), Some("⌥ / Ctrl"));
        assert_eq!(pressed(&json!({ "inputs": [{ "key": { "name": "right" } }, { "hover": { "px": [0, 0] } }] })), None);
        let keys = typing(None, "60;8");
        assert_eq!(keys.iter().map(|(m, _)| m.keys.clone().unwrap()).collect::<Vec<_>>(), ["6", "60", "60;", "60;8"]);
        assert_eq!(keys.iter().map(|(_, s)| *s).collect::<Vec<_>>(), [KEY_NEXT, KEY_PAUSE, KEY_PAUSE, KEY_LAST]);
        let released = releasing(None, 0.6);
        assert_eq!(released.last().map(|(m, _)| m.release), Some(None));
        assert!((released.iter().map(|(_, s)| s).sum::<f32>() - 0.6).abs() < 1e-6);
        assert_eq!(typed(&json!({ "inputs": [{ "vcb": "8" }, { "click": { "px": [0, 0] } }] })), None);
        assert_eq!(
            Press::last_of(&json!({ "inputs": [{ "drag": { "from": { "px": [0, 0] }, "to": { "px": [9, 9] } } }, { "vcb": "8" }] })),
            Press::Held
        );
        for bad in [
            r#"{ "summary": "s", "steps": [ { "clip": "a", "steps": [ { "call": "app.wait" } ] } ] }"#,
            r#"{ "summary": "s", "steps": [ { "clip": "a", "around": "view", "steps": [] } ] }"#,
            r#"{ "summary": "s", "steps": [ { "clip": "a", "around": "view", "steps": [ { "shot": "b" } ] } ] }"#,
            r#"{ "summary": "s", "steps": [ { "clip": "a", "around": "view", "steps": [ { "call": "app.wait", "window": true } ] } ] }"#,
            r#"{ "summary": "s", "steps": [ { "clip": "a", "around": "view", "steps": [ { "glide": { "from": [0,0,0], "to": [1,0,0], "frames": 0 } } ] } ] }"#,
            r#"{ "summary": "s", "steps": [ { "call": "app.wait", "hold": 1 } ] }"#,
        ] {
            assert!(Scenario::parse("t", bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn answers_match_loosely_where_said() {
        assert!(matches(&json!([600.0000000001, 400, 18]), &json!([600, 400, 18])));
        assert!(!matches(&json!([600, 400]), &json!([600, 400, 18])));
        assert!(matches(&json!({ "a": 1, "b": 2 }), &json!({ "a": 1 })));
        assert!(!matches(&json!({ "a": 1 }), &json!({ "a": 1, "b": 2 })));
        assert!(!matches(&json!("cuboid"), &json!("select")));
    }

    /// Played without a window, `app.wait` answers as the app's does: the document's stamp.
    #[test]
    fn a_wait_answers_as_the_app() {
        let wait = skraft_control::Call::new("app.wait", serde_json::json!({}));
        let Ok(Answer::Json(v)) = Headless::default().call(&wait) else { panic!("app.wait answers") };
        for key in ["document", "revision", "busy", "idle", "timed_out"] {
            assert!(v.get(key).is_some(), "{key}: {v}");
        }
    }

    #[test]
    fn a_failing_expectation_names_its_step() {
        let s =
            Scenario::parse("t", r#"{ "summary": "s", "steps": [ { "call": "app.wait", "expect": { "/tool": "cuboid" } } ] }"#).unwrap();
        let e = play(&s, &mut Headless::default()).unwrap_err();
        assert!(e.contains("t step 1") && e.contains("/tool"), "{e}");
    }
}
