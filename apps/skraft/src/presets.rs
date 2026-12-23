//! The presets of the actions' settings (docs/ui/presets.md, decision 0067): per kind of action
//! (a dictionary), the user's defaults (« Mes valeurs par défaut »), named presets and the
//! settings an action last ran with, kept in the preferences; each laid over the app's values key
//! by key, so that an option a later version adds takes their value.

use std::collections::BTreeMap;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use skraft_i18n::t;
use skraft_model::Units;

use crate::window::toasts::{Note, Toasts};

/// The settings of an action, kept by presets.
pub trait Preset: Serialize + DeserializeOwned + Clone {
    /// Its kind of action: the presets' key (`cutting`, `export`).
    const DICTIONARY: &'static str;

    /// The keys that are the project's (a cutting diagram's stock): never kept in a preset, left as
    /// they are when one is restored. Top level only.
    const PROJECT_KEYS: &'static [&'static str] = &[];

    /// The app's values (« Valeurs d'origine »), for the document's units (a 3.2 mm kerf, or ⅛″).
    fn origin(units: &Units) -> Self;
}

/// Where a box's settings are restored from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    Origin,
    Mine,
    Named(String),
}

/// What the « Préréglages » menu decided, once named or confirmed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PresetEvent {
    /// The box filled from it.
    Restore(Source),
    /// The box's settings kept as the user's defaults.
    SaveMine,
    /// The box's settings kept in this named preset, in place of what it held.
    Replace(String),
    /// The box's settings kept in a new named preset.
    New(String),
    Rename {
        from: String,
        to: String,
    },
    Delete(String),
}

/// What a dictionary keeps: each a JSON object of the settings, the project's keys out.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Dictionary {
    /// « Mes valeurs par défaut ».
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mine: Option<Value>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub named: BTreeMap<String, Value>,
    /// The settings the action last ran with, for an action whose settings are not the project's
    /// (an export; a cutting diagram's are in the document).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last: Option<Value>,
}

impl Dictionary {
    fn is_empty(&self) -> bool {
        self.mine.is_none() && self.named.is_empty() && self.last.is_none()
    }
}

/// The presets of every kind of action (`Preferences::presets`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Presets(BTreeMap<String, Dictionary>);

/// What handling a [`PresetEvent`] gives.
#[derive(Clone, Debug, PartialEq)]
pub enum Handled<T> {
    /// The box's settings, restored.
    Fill(T),
    /// The presets changed: their file to write, this said to the user.
    Changed(String),
    /// Not done, and why.
    Refused(String),
}

impl<T> Handled<T> {
    /// The settings to fill the box with, if any; else what was kept or refused, said in a toast.
    pub fn filled(self, toasts: &mut Toasts) -> Option<T> {
        match self {
            Handled::Fill(settings) => return Some(settings),
            Handled::Changed(said) => toasts.push(Note::success(said)),
            Handled::Refused(why) => toasts.push(Note::info(why)),
        }
        None
    }
}

/// A dictionary and how its values are made: a [`Preset`]'s, or one named at run time (a
/// material type's, `material.<kind>`, its app values its type's).
pub struct Dict<'a, T> {
    pub name: &'a str,
    /// « Valeurs d'origine ».
    pub origin: T,
    /// The project's keys ([`Preset::PROJECT_KEYS`]).
    pub project_keys: &'a [&'a str],
}

impl<T: Preset> Dict<'static, T> {
    /// `T`'s, in `units`.
    pub fn of(units: &Units) -> Self {
        Dict { name: T::DICTIONARY, origin: T::origin(units), project_keys: T::PROJECT_KEYS }
    }
}

impl Presets {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    fn dictionary(&self, name: &str) -> Option<&Dictionary> {
        self.0.get(name)
    }

    fn dictionary_mut(&mut self, name: &str) -> &mut Dictionary {
        self.0.entry(name.to_owned()).or_default()
    }

    /// Drops a dictionary left empty, so the file says nothing of it.
    fn tidy(&mut self, name: &str) {
        if self.dictionary(name).is_some_and(Dictionary::is_empty) {
            self.0.remove(name);
        }
    }

    /// The named presets of `T`, in order.
    pub fn names<T: Preset>(&self) -> Vec<String> {
        self.names_in(T::DICTIONARY)
    }

    /// The named presets of the dictionary `name`, in order.
    pub fn names_in(&self, name: &str) -> Vec<String> {
        self.dictionary(name).map(|d| d.named.keys().cloned().collect()).unwrap_or_default()
    }

    /// « Mes valeurs par défaut », laid over the app's values.
    pub fn mine<T: Preset>(&self, units: &Units) -> T {
        self.mine_in(Dict::<T>::of(units))
    }

    /// [`Presets::mine`] of a dictionary named at run time.
    pub fn mine_in<T: Serialize + DeserializeOwned>(&self, dict: Dict<T>) -> T {
        layered(dict.origin, self.dictionary(dict.name).and_then(|d| d.mine.as_ref()).into_iter())
    }

    /// Sets « Mes valeurs par défaut » of the dictionary `name`, unless it has some (values read
    /// back from an older place: a material type's defaults).
    pub fn adopt_mine(&mut self, name: &str, values: Value) {
        let d = self.dictionary_mut(name);
        if d.mine.is_none() {
            d.mine = Some(values);
        }
    }

    /// A named preset, laid over the app's values.
    #[cfg(test)]
    fn named<T: Preset>(&self, name: &str, units: &Units) -> Option<T> {
        self.named_in(Dict::<T>::of(units), name)
    }

    fn named_in<T: Serialize + DeserializeOwned>(&self, dict: Dict<T>, name: &str) -> Option<T> {
        let preset = self.dictionary(dict.name)?.named.get(name)?;
        Some(layered(dict.origin, std::iter::once(preset)))
    }

    /// What a box opens on when its settings are not the project's: the last run's, laid over
    /// mine, over the app's.
    pub fn last<T: Preset>(&self, units: &Units) -> T {
        self.last_in(Dict::<T>::of(units))
    }

    /// [`Presets::last`] of a dictionary named at run time.
    pub fn last_in<T: Serialize + DeserializeOwned>(&self, dict: Dict<T>) -> T {
        let d = self.dictionary(dict.name);
        layered(dict.origin, d.and_then(|d| d.mine.as_ref()).into_iter().chain(d.and_then(|d| d.last.as_ref())))
    }

    /// Keeps `settings` as the action's last run (whole: its project's keys too, there are none).
    pub fn set_last<T: Preset>(&mut self, settings: &T) {
        self.set_last_in(T::DICTIONARY, settings);
    }

    /// [`Presets::set_last`] in the dictionary `name`.
    pub fn set_last_in<T: Serialize>(&mut self, name: &str, settings: &T) {
        self.dictionary_mut(name).last = Some(value(settings));
    }

    /// Does what the menu decided, on the box's `current` settings.
    pub fn handle<T: Preset>(&mut self, event: PresetEvent, current: &T, units: &Units) -> Handled<T> {
        self.handle_in(Dict::<T>::of(units), event, current)
    }

    /// [`Presets::handle`] in a dictionary named at run time.
    pub fn handle_in<T: Serialize + DeserializeOwned + Clone>(&mut self, dict: Dict<T>, event: PresetEvent, current: &T) -> Handled<T> {
        let name_of = dict.name;
        let keys = dict.project_keys;
        let kept = to_preset(current, keys);
        let handled = match event {
            PresetEvent::Restore(source) => {
                let from = match &source {
                    Source::Origin => Some(dict.origin),
                    Source::Mine => Some(self.mine_in(dict)),
                    Source::Named(name) => self.named_in(dict, name),
                };
                match from {
                    Some(from) => Handled::Fill(restored(current, from, keys)),
                    None => Handled::Refused(t!("preset.missing")),
                }
            }
            PresetEvent::SaveMine => {
                self.dictionary_mut(name_of).mine = Some(kept);
                Handled::Changed(t!("preset.saved", name = t!("preset.mine")))
            }
            PresetEvent::Replace(name) => match self.dictionary_mut(name_of).named.get_mut(&name) {
                Some(preset) => {
                    *preset = kept;
                    Handled::Changed(t!("preset.saved", name = name))
                }
                None => Handled::Refused(t!("preset.missing")),
            },
            PresetEvent::New(name) => match name_refusal(&self.names_in(name_of), &name, None) {
                Some(why) => Handled::Refused(why),
                None => {
                    let name = name.trim().to_owned();
                    self.dictionary_mut(name_of).named.insert(name.clone(), kept);
                    Handled::Changed(t!("preset.created", name = name))
                }
            },
            PresetEvent::Rename { from, to } => match name_refusal(&self.names_in(name_of), &to, Some(&from)) {
                Some(why) => Handled::Refused(why),
                None => {
                    let to = to.trim().to_owned();
                    let named = &mut self.dictionary_mut(name_of).named;
                    match named.remove(&from) {
                        Some(preset) => {
                            named.insert(to.clone(), preset);
                            Handled::Changed(t!("preset.renamed", name = from, new_name = to))
                        }
                        None => Handled::Refused(t!("preset.missing")),
                    }
                }
            },
            PresetEvent::Delete(name) => match self.dictionary_mut(name_of).named.remove(&name) {
                Some(_) => Handled::Changed(t!("preset.deleted", name = name)),
                None => Handled::Refused(t!("preset.missing")),
            },
        };
        self.tidy(name_of);
        handled
    }
}

/// Why `name` cannot name a preset among `names` (`from`: the one renamed, its own name free).
pub fn name_refusal(names: &[String], name: &str, from: Option<&str>) -> Option<String> {
    let name = name.trim();
    if name.is_empty() {
        Some(t!("preset.name_empty"))
    } else if from != Some(name) && names.iter().any(|n| n == name) {
        Some(t!("preset.name_taken"))
    } else {
        None
    }
}

fn value<T: Serialize>(settings: &T) -> Value {
    serde_json::to_value(settings).unwrap_or(Value::Null)
}

/// `settings` as a preset keeps them: without the project's `keys`.
fn to_preset<T: Serialize>(settings: &T, keys: &[&str]) -> Value {
    let mut v = value(settings);
    if let Value::Object(map) = &mut v {
        for key in keys {
            map.remove(*key);
        }
    }
    v
}

/// `from`, the project's `keys` of `current` kept.
fn restored<T: Serialize + DeserializeOwned>(current: &T, from: T, keys: &[&str]) -> T {
    let (mut v, now) = (value(&from), value(current));
    if let (Value::Object(map), Value::Object(now)) = (&mut v, &now) {
        for key in keys {
            match now.get(*key) {
                Some(kept) => map.insert((*key).to_owned(), kept.clone()),
                None => map.remove(*key),
            };
        }
    }
    serde_json::from_value(v).unwrap_or(from)
}

/// Lays `over` onto `base`: an object's keys one by one (those `base` lacks added), anything
/// else replaced.
fn lay(base: &mut Value, over: &Value) {
    match (base, over) {
        (Value::Object(base), Value::Object(over)) => {
            for (key, v) in over {
                match base.get_mut(key) {
                    Some(b) => lay(b, v),
                    None => {
                        base.insert(key.clone(), v.clone());
                    }
                }
            }
        }
        (base, over) => *base = over.clone(),
    }
}

/// `origin`, each layer laid over it in turn; a layer that would not read back as `T` (a value
/// of an older version, its type changed) is skipped whole.
fn layered<'a, T: Serialize + DeserializeOwned>(origin: T, layers: impl Iterator<Item = &'a Value>) -> T {
    let mut v = value(&origin);
    for layer in layers {
        let mut next = v.clone();
        lay(&mut next, layer);
        if serde_json::from_value::<T>(next.clone()).is_ok() {
            v = next;
        }
    }
    serde_json::from_value(v).unwrap_or(origin)
}

#[cfg(test)]
mod tests {
    use super::*;
    use skraft_model::LengthUnit;

    #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
    struct Saw {
        kerf: f64,
        stages: Option<u8>,
        inner: Inner,
        stock: Vec<u32>,
    }

    #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
    struct Inner {
        keep: f64,
        mode: String,
    }

    impl Preset for Saw {
        const DICTIONARY: &'static str = "saw";
        const PROJECT_KEYS: &'static [&'static str] = &["stock"];
        fn origin(units: &Units) -> Self {
            let kerf = if units.is_imperial() { 3.175 } else { 3.2 };
            Saw { kerf, stages: Some(3), inner: Inner { keep: 0.0, mode: "area".into() }, stock: Vec::new() }
        }
    }

    fn mm() -> Units {
        Units::default()
    }

    fn with(kerf: f64, stock: Vec<u32>) -> Saw {
        Saw { kerf, stock, ..Saw::origin(&mm()) }
    }

    #[test]
    fn origin_follows_the_unit_system() {
        let p = Presets::default();
        assert_eq!(p.mine::<Saw>(&mm()).kerf, 3.2);
        let inches = Units { length: LengthUnit::Inch, ..mm() };
        assert_eq!(p.mine::<Saw>(&inches).kerf, 3.175);
    }

    #[test]
    fn a_layer_lacking_keys_takes_them_from_below() {
        // A preset from a version without `stages` nor `inner.mode`.
        let old = serde_json::json!({ "kerf": 4.0, "inner": { "keep": 300.0 }, "gone": true });
        let mut p = Presets::default();
        p.0.insert("saw".into(), Dictionary { mine: Some(old), ..Dictionary::default() });
        let s = p.mine::<Saw>(&mm());
        assert_eq!((s.kerf, s.stages, s.inner.keep, s.inner.mode.as_str()), (4.0, Some(3), 300.0, "area"));
    }

    #[test]
    fn a_layer_that_does_not_read_back_is_skipped() {
        let bad = serde_json::json!({ "kerf": "wide" });
        let mut p = Presets::default();
        p.0.insert("saw".into(), Dictionary { mine: Some(bad), ..Dictionary::default() });
        assert_eq!(p.mine::<Saw>(&mm()), Saw::origin(&mm()));
    }

    #[test]
    fn an_option_set_to_none_stays_none() {
        let mut p = Presets::default();
        let s = Saw { stages: None, ..Saw::origin(&mm()) };
        p.handle(PresetEvent::SaveMine, &s, &mm());
        assert_eq!(p.mine::<Saw>(&mm()).stages, None);
    }

    #[test]
    fn the_project_keys_stay_out_of_presets_and_in_the_box() {
        let mut p = Presets::default();
        p.handle(PresetEvent::New("Atelier".into()), &with(2.5, vec![1, 2]), &mm());
        assert!(p.0["saw"].named["Atelier"].get("stock").is_none());
        let Handled::Fill(s) = p.handle(PresetEvent::Restore(Source::Named("Atelier".into())), &with(3.2, vec![7]), &mm()) else {
            panic!()
        };
        assert_eq!((s.kerf, s.stock), (2.5, vec![7]));
        let Handled::Fill(s) = p.handle(PresetEvent::Restore(Source::Origin), &with(2.5, vec![7]), &mm()) else { panic!() };
        assert_eq!((s.kerf, s.stock), (3.2, vec![7]));
    }

    #[test]
    fn names_are_checked() {
        let mut p = Presets::default();
        let s = Saw::origin(&mm());
        assert!(matches!(p.handle(PresetEvent::New("  ".into()), &s, &mm()), Handled::Refused(_)));
        assert!(matches!(p.handle(PresetEvent::New(" Scie ".into()), &s, &mm()), Handled::Changed(_)));
        assert_eq!(p.names::<Saw>(), vec!["Scie".to_owned()]);
        assert!(matches!(p.handle(PresetEvent::New("Scie".into()), &s, &mm()), Handled::Refused(_)));
        p.handle(PresetEvent::New("CNC".into()), &s, &mm());
        let to = |to: &str| PresetEvent::Rename { from: "CNC".into(), to: to.into() };
        assert!(matches!(p.handle(to("Scie"), &s, &mm()), Handled::Refused(_)));
        assert!(matches!(p.handle(to("CNC"), &s, &mm()), Handled::Changed(_)));
        assert!(matches!(p.handle(to("Fraise 6"), &s, &mm()), Handled::Changed(_)));
        assert_eq!(p.names::<Saw>(), vec!["Fraise 6".to_owned(), "Scie".to_owned()]);
    }

    #[test]
    fn replace_and_delete_then_tidy() {
        let mut p = Presets::default();
        p.handle(PresetEvent::New("A".into()), &with(2.0, vec![]), &mm());
        p.handle(PresetEvent::Replace("A".into()), &with(5.0, vec![]), &mm());
        assert_eq!(p.named::<Saw>("A", &mm()).unwrap().kerf, 5.0);
        assert!(matches!(p.handle(PresetEvent::Replace("B".into()), &with(1.0, vec![]), &mm()), Handled::Refused(_)));
        p.handle(PresetEvent::Delete("A".into()), &with(1.0, vec![]), &mm());
        assert!(p.is_empty(), "an empty dictionary is dropped: {p:?}");
    }

    #[test]
    fn the_last_run_is_laid_over_mine() {
        let mut p = Presets::default();
        p.handle(PresetEvent::SaveMine, &Saw { stages: Some(2), ..with(4.0, vec![]) }, &mm());
        let raw = serde_json::json!({ "kerf": 1.0 });
        p.dictionary_mut("saw").last = Some(raw);
        let s = p.last::<Saw>(&mm());
        assert_eq!((s.kerf, s.stages), (1.0, Some(2)));
        p.set_last(&with(6.0, vec![]));
        assert_eq!(p.last::<Saw>(&mm()).kerf, 6.0);
    }

    #[test]
    fn presets_read_back_from_the_preferences_file() {
        let mut p = Presets::default();
        p.handle(PresetEvent::New("Scie".into()), &with(2.8, vec![]), &mm());
        let text = serde_json::to_string(&p).unwrap();
        let back: Presets = serde_json::from_str(&text).unwrap();
        assert_eq!(back, p);
        assert_eq!(back.named::<Saw>("Scie", &mm()).unwrap().kerf, 2.8);
    }
}
