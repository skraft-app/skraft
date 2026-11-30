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

/// One step: a call of the protocol, or an image taken.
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

/// A step as written: one of `call` or `shot`.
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
    /// What the step is for, for whoever reads the file.
    #[allow(dead_code)]
    note: Option<String>,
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

    /// The names of its images, in order.
    pub fn shots(&self) -> impl Iterator<Item = &str> {
        self.steps.iter().filter_map(|s| match s {
            Step::Shot { name, .. } => Some(name.as_str()),
            Step::Call { .. } => None,
        })
    }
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
            Step::Call { method, params, expect, .. } => {
                let call = Call::new(method.clone(), params.clone()).from_client(Some("guide".into()));
                let answer = match target.call(&call) {
                    Ok(Answer::Json(v)) => v,
                    Ok(Answer::Png(_)) => Value::Null,
                    Err(e) => return Err(at(format!("{method}: {}", e.message()))),
                };
                for (pointer, want) in expect {
                    // `null` expected: the value null or not there at all (an empty list left out).
                    let got = match answer.pointer(pointer) {
                        None if want.is_null() => continue,
                        got => got.ok_or_else(|| at(format!("{method}: no {pointer:?} in {answer}")))?,
                    };
                    if !matches(got, want) {
                        return Err(at(format!("{method}: {pointer} is {got}, expected {want}")));
                    }
                }
            }
            Step::Shot { name, ui, pointer } => target.shot(name, ui.as_ref(), *pointer).map_err(at)?,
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
        let mut editor = Editor::new(Document::new(), Box::new(skraft_kernel::Inline::default()));
        editor.set_origin(skraft_tools::journal::Origin::control(Some("guide")));
        editor.set_viewport_size(glam::DVec2::new(1280.0, 800.0));
        editor.zoom_extents();
        Headless { editor }
    }
}

impl Target for Headless {
    fn call(&mut self, call: &Call) -> Outcome {
        if let Some(outcome) = skraft_control::editor::call(&mut self.editor, call) {
            return outcome;
        }
        match call.method.as_str() {
            // The kernel runs inline: what was asked is done. The editor's part of the state,
            // as the app's answer has it.
            "app.wait" => {
                self.editor.poll();
                Ok(Answer::Json(skraft_control::editor::state(&self.editor)))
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
    fn answers_match_loosely_where_said() {
        assert!(matches(&json!([600.0000000001, 400, 18]), &json!([600, 400, 18])));
        assert!(!matches(&json!([600, 400]), &json!([600, 400, 18])));
        assert!(matches(&json!({ "a": 1, "b": 2 }), &json!({ "a": 1 })));
        assert!(!matches(&json!({ "a": 1 }), &json!({ "a": 1, "b": 2 })));
        assert!(!matches(&json!("cuboid"), &json!("select")));
    }

    #[test]
    fn a_failing_expectation_names_its_step() {
        let s =
            Scenario::parse("t", r#"{ "summary": "s", "steps": [ { "call": "app.wait", "expect": { "/tool": "cuboid" } } ] }"#).unwrap();
        let e = play(&s, &mut Headless::default()).unwrap_err();
        assert!(e.contains("t step 1") && e.contains("/tool"), "{e}");
    }
}
