//! Properties (docs/model/properties.md).

use std::sync::Arc;

use glam::{DAffine3, DVec3};

use crate::*;

use super::file::unzip;
use super::paste::paste;
use super::support::*;

pub(super) fn set_props(target: PropTarget, props: &[(&str, Option<Value>)]) -> Operation {
    Operation::SetProps { target, props: props.iter().map(|(k, v)| (k.to_string(), v.clone())).collect() }
}

#[test]
fn properties_are_typed_kept_by_copies_and_saved() {
    let mut h = History::new(Document::new());
    let root = h.document().root();
    let a = add(&mut h, cube(DVec3::ZERO, 10.0));
    let part = occ(h.document(), &EntityPath::root(a)).component;
    let oak = h
        .apply(Operation::AddMaterial { name: "Chêne".into(), color: [200, 160, 100], kind: Default::default(), spec: None })
        .unwrap()
        .material
        .unwrap();
    let guide = h
        .apply(Operation::AddGuide { component: root, shape: GuideShape::Line { origin: DVec3::ONE, dir: DVec3::X } })
        .unwrap()
        .guide
        .unwrap();
    let (def, body) = {
        let p = h.document().part(part).unwrap();
        (p.bodies[0].id, p.children[0].id)
    };
    let price = Value::Money { amount: 12.5, currency: "EUR".into() };
    let targets = [
        (PropTarget::Component(root), EntityKind::Model),
        (PropTarget::Component(part), EntityKind::Part),
        (PropTarget::ComponentOccurrence { context: root, occurrence: a }, EntityKind::ComponentOccurrence),
        (PropTarget::Body { part, body: def }, EntityKind::Body),
        (PropTarget::BodyOccurrence { part, occurrence: body }, EntityKind::BodyOccurrence),
        (PropTarget::Material(oak), EntityKind::Material),
        (PropTarget::Guide { component: root, guide }, EntityKind::Guide),
    ];
    for (target, kind) in &targets {
        h.apply(set_props(target.clone(), &[("user.prix", Some(price.clone())), ("user.note", Some(Value::Text("à poncer".into())))]))
            .unwrap();
        assert_eq!(h.document().prop_kind(target).unwrap(), *kind);
        assert_eq!(h.document().props(target).unwrap().get("user.prix"), Some(&price));
    }
    // Removed, kept apart.
    let occurrence = PropTarget::ComponentOccurrence { context: root, occurrence: a };
    h.apply(set_props(occurrence.clone(), &[("user.note", None)])).unwrap();
    assert_eq!(h.document().props(&occurrence).unwrap().len(), 1);
    // Changes in a row to the same keys undo in one go.
    let thickness = |t: f64| set_props(PropTarget::Component(part), &[("user.epaisseur", Some(Value::Length(t)))]);
    h.apply(thickness(18.0)).unwrap();
    h.apply(thickness(19.0)).unwrap();
    h.undo();
    assert!(h.document().props(&PropTarget::Component(part)).unwrap().get("user.epaisseur").is_none());

    // A copy keeps its occurrence's and its part's; made unique, the part's go along.
    let copy = h
        .apply(Operation::Duplicate { context: root, entities: vec![a], transform: DAffine3::from_translation(DVec3::X * 50.0) })
        .unwrap()
        .created[0];
    let copy_target = PropTarget::ComponentOccurrence { context: root, occurrence: copy };
    assert_eq!(h.document().props(&copy_target).unwrap(), h.document().props(&occurrence).unwrap());
    h.apply(Operation::MakeUnique { context: root, occurrence: copy }).unwrap();
    let unique = occ(h.document(), &EntityPath::root(copy)).component;
    assert_ne!(unique, part);
    assert_eq!(h.document().props(&PropTarget::Component(unique)).unwrap().get("user.prix"), Some(&price));

    // Saved and read again, each value with its kind.
    let doc = h.document();
    let file = doc.to_file().unwrap();
    assert_eq!(Document::from_file(&file).unwrap(), *doc);
    let document = String::from_utf8(unzip(&file)["document.json"].clone()).unwrap();
    assert!(document.contains(r#""user.prix": {"#) && document.contains(r#""currency": "EUR""#), "{document}");

    // Refused: a key without its namespace, a number not finite, an unknown entity.
    let bad = |op| matches!(h.document().prepare(&op), Err(Error::Invalid(Refusal::BadPropKey | Refusal::BadPropValue)));
    assert!(bad(set_props(PropTarget::Component(part), &[("prix", Some(Value::Int(1)))])));
    assert!(bad(set_props(PropTarget::Component(part), &[("User.prix", Some(Value::Int(1)))])));
    assert!(bad(set_props(PropTarget::Component(part), &[("user.long", Some(Value::Length(f64::INFINITY)))])));
    assert!(bad(set_props(PropTarget::Component(part), &[("user.l", Some(Value::List(vec![Value::Int(1), Value::Text("a".into())])))])));
    assert!(h.document().prepare(&set_props(PropTarget::Material(Id(999)), &[("user.x", Some(Value::Int(1)))])).is_err());
}

#[test]
fn property_definitions_check_their_values() {
    let mut h = History::new(Document::new());
    let root = h.document().root();
    let a = add(&mut h, cube(DVec3::ZERO, 10.0));
    let part = PropTarget::Component(occ(h.document(), &EntityPath::root(a)).component);
    let occurrence = PropTarget::ComponentOccurrence { context: root, occurrence: a };
    let species = PropDef {
        label: "Essence".into(),
        choices: vec!["Chêne".into(), "Hêtre".into()],
        applies_to: [EntityKind::Part, EntityKind::Material].into(),
        ..PropDef::new(ValueKind::Choice)
    };
    let define = |def: Option<PropDef>| Operation::SetPropDef { key: "user.essence".into(), def };
    h.apply(define(Some(species.clone()))).unwrap();
    let choice = |c: &str| Some(Value::Choice(c.into()));
    h.apply(set_props(part.clone(), &[("user.essence", choice("Chêne"))])).unwrap();
    let refused = |h: &History, op: Operation, r: Refusal| matches!(h.document().prepare(&op), Err(Error::Invalid(x)) if x == r);
    // Not one of its choices, another kind, an entity it does not apply to.
    assert!(refused(&h, set_props(part.clone(), &[("user.essence", choice("Pin"))]), Refusal::BadPropValue));
    assert!(refused(&h, set_props(part.clone(), &[("user.essence", Some(Value::Text("Chêne".into())))]), Refusal::BadPropValue));
    assert!(refused(&h, set_props(occurrence.clone(), &[("user.essence", choice("Chêne"))]), Refusal::BadPropValue));
    // A definition its values do not fit, or not well formed.
    assert!(refused(&h, define(Some(PropDef::new(ValueKind::Length))), Refusal::PropDefContradicted));
    let no_choices = PropDef { choices: Vec::new(), ..species.clone() };
    assert!(refused(&h, define(Some(no_choices)), Refusal::BadPropDef));
    let bad_default = PropDef { default: choice("Pin"), ..species.clone() };
    assert!(refused(&h, define(Some(bad_default)), Refusal::BadPropDef));
    assert!(matches!(
        h.document().prepare(&Operation::SetPropDef { key: "essence".into(), def: Some(species.clone()) }),
        Err(Error::Invalid(Refusal::BadPropKey))
    ));
    // A list of its choices.
    let several = PropDef { kind: ValueKind::List(Box::new(ValueKind::Choice)), applies_to: Default::default(), ..species.clone() };
    h.apply(Operation::SetPropDef { key: "user.essences".into(), def: Some(several) }).unwrap();
    let list = |l: &[&str]| Some(Value::List(l.iter().map(|c| Value::Choice(c.to_string())).collect()));
    h.apply(set_props(occurrence.clone(), &[("user.essences", list(&["Chêne", "Hêtre"]))])).unwrap();
    assert!(refused(&h, set_props(occurrence.clone(), &[("user.essences", list(&["Chêne", "Pin"]))]), Refusal::BadPropValue));

    // A file whose value contradicts its definition is refused.
    let json = h.document().to_json().unwrap();
    assert_eq!(Document::from_json(&json).unwrap(), *h.document());
    let tampered = json.replacen(r#"{"choice":"Chêne"}"#, r#"{"choice":"Pin"}"#, 1);
    assert_ne!(tampered, json);
    assert!(matches!(Document::from_json(&tampered), Err(Error::File(FileError::BadProp(k))) if k.starts_with("user.essence")));

    // Its definition removed, its values stay, any kind welcome again.
    h.apply(define(None)).unwrap();
    assert_eq!(h.document().props(&part).unwrap().get("user.essence"), choice("Chêne").as_ref());
    h.apply(set_props(part, &[("user.essence", Some(Value::Text("Pin".into())))])).unwrap();
}

#[test]
fn pasting_renames_properties_defined_otherwise() {
    // The source: « user.x » a length, on a part and its occurrence.
    let mut src = History::new(Document::new());
    let root = src.document().root();
    let a = add(&mut src, cube(DVec3::ZERO, 10.0));
    let part = occ(src.document(), &EntityPath::root(a)).component;
    src.apply(Operation::SetPropDef { key: "user.x".into(), def: Some(PropDef::new(ValueKind::Length)) }).unwrap();
    src.apply(set_props(PropTarget::Component(part), &[("user.x", Some(Value::Length(18.0))), ("user.raw", Some(Value::Int(3)))])).unwrap();
    let fragment = Arc::new(src.document().entities_fragment(&[], &[a]).unwrap());

    // Pasted where it was copied from: nothing renamed.
    let outcome = paste(&mut src, root, &fragment, DAffine3::IDENTITY, true);
    assert_eq!(outcome.warning, None);

    // Elsewhere, « user.x » a text and « user.raw » a length: both renamed, their definitions with them.
    let mut dst = History::new(Document::new());
    let root = dst.document().root();
    for (key, kind) in [("user.x", ValueKind::Text), ("user.raw", ValueKind::Length)] {
        dst.apply(Operation::SetPropDef { key: key.into(), def: Some(PropDef::new(kind)) }).unwrap();
    }
    let outcome = paste(&mut dst, root, &fragment, DAffine3::IDENTITY, false);
    assert_eq!(
        outcome.warning,
        Some(Warning::PropsRenamed(vec![("user.raw".into(), "user.raw_2".into()), ("user.x".into(), "user.x_2".into())]))
    );
    let pasted = occ(dst.document(), &EntityPath::root(outcome.created[0])).component;
    let props = dst.document().props(&PropTarget::Component(pasted)).unwrap();
    assert_eq!(props.get("user.x_2"), Some(&Value::Length(18.0)));
    assert_eq!(props.get("user.raw_2"), Some(&Value::Int(3)));
    assert_eq!(dst.document().prop_defs()["user.x_2"].kind, ValueKind::Length);
    assert_eq!(dst.document().prop_defs()["user.x"].kind, ValueKind::Text);
    assert!(!dst.document().prop_defs().contains_key("user.raw_2"));
    // What it reads checks.
    let doc = dst.document();
    assert_eq!(Document::from_file(&doc.to_file().unwrap()).unwrap(), *doc);
}
