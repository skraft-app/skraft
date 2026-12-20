//! Booleans between parts (docs/tools/solid-tools.md).

use std::sync::Arc;

use glam::{DAffine3, DVec3};

use crate::*;

use super::bodies::volume;
use super::support::*;

#[test]
fn a_difference_machines_the_part_for_all_its_occurrences() {
    let mut h = History::new(Document::new());
    let root = h.document().root();
    let board = add(&mut h, Primitive::Box { origin: DVec3::new(1000.0, 0.0, 0.0), size: DVec3::new(600.0, 300.0, 18.0) });
    let copy = h
        .apply(Operation::Duplicate { context: root, entities: vec![board], transform: DAffine3::from_translation(DVec3::Y * 500.0) })
        .unwrap()
        .created[0];
    // A drill through the first board's top, in a module moved elsewhere.
    let drill = add(&mut h, Primitive::Cylinder { origin: DVec3::new(0.0, 0.0, 6.0), radius: 4.0, height: 20.0 });
    let g = h.apply(Operation::Group { context: root, entities: vec![drill], name: None }).unwrap().created[0];
    h.apply(Operation::Transform {
        context: root,
        entities: vec![g],
        transform: DAffine3::from_translation(DVec3::new(1100.0, 50.0, 0.0)),
    })
    .unwrap();
    let part = occ(h.document(), &EntityPath::root(board)).component;
    let blank = h.document().part(part).unwrap().blank().clone();

    let target = EntityPath::root(board);
    let tool = EntityPath::new(vec![g], drill);
    h.apply(Operation::boolean(target.clone(), tool, Boolean::Difference, Scope::All)).unwrap();
    let doc = h.document();
    let p = doc.part(part).unwrap();
    assert!(Arc::ptr_eq(&p.blank(), &blank), "the blank stays");
    assert_eq!(p.machinings().len(), 1);
    // The drill, in the board's axes: 100, 50 from its corner, its base 6 up.
    assert!(close(p.machinings()[0].placement.translation, DVec3::new(100.0, 50.0, 6.0)), "{}", p.machinings()[0].placement.translation);
    assert!(p.shape().topology_counts().0 > blank.topology_counts().0);
    // Both occurrences show the hole; the drill left the model (its module emptied: the
    // editor takes it away), its part unused.
    assert_eq!(doc.resolve_part(&EntityPath::root(copy)).unwrap().0, part);
    assert!(doc.resolve(&EntityPath::root(g)).is_err() || doc.module(doc.context_of(&[g]).unwrap()).unwrap().occurrences().is_empty());
    let counts = doc.counts_in_model();
    assert_eq!(doc.components().filter(|c| c.is_part() && counts.contains_key(&c.id)).count(), 1);

    // A union gives the target the tool's bodies (docs/model/bodies.md): its blank and its hole
    // stay, grouped so the hole keeps off the tool.
    let other = add(&mut h, Primitive::Box { origin: DVec3::new(1590.0, 0.0, 0.0), size: DVec3::new(20.0, 300.0, 100.0) });
    h.apply(Operation::boolean(target, EntityPath::root(other), Boolean::Union, Scope::All)).unwrap();
    let p = h.document().part(part).unwrap();
    assert_eq!((p.positives().count(), p.negatives().count()), (2, 0));
    let own = p.body_of(&p.children[0]).children();
    assert_eq!(own.iter().map(|c| c.sign).collect::<Vec<_>>(), [Sign::Positive, Sign::Negative]);
    assert!(Arc::ptr_eq(p.solid_of(&own[0]), &blank));
    assert!(own.iter().chain(&p.children[1..]).all(|b| p.profile_of(b).is_some()), "the profiles kept");
    let (_, hi) = p.shape().vertex_bounds().unwrap();
    assert!((hi.x - 610.0).abs() < 1e-9 && (hi.z - 100.0).abs() < 1e-9, "{hi}");
    assert_eq!(p.pieces(), 1);
}

/// A boolean of several targets and tools (docs/tools/solid-tools.md).
fn booleans(targets: &[Id], tools: &[Id], op: Boolean, scope: Scope, keep: (bool, bool, bool)) -> Operation {
    Operation::Boolean {
        targets: targets.iter().map(|o| EntityPath::root(*o)).collect(),
        tools: tools.iter().map(|o| EntityPath::root(*o)).collect(),
        op,
        scope,
        keep_targets: keep.0,
        keep_tools: keep.1,
        drop_unused: keep.2,
    }
}

#[test]
fn a_difference_cuts_each_target_with_the_tools_reaching_it() {
    let mut h = History::new(Document::new());
    let left = add(&mut h, Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(100.0, 100.0, 18.0) });
    let right = add(&mut h, Primitive::Box { origin: DVec3::new(200.0, 0.0, 0.0), size: DVec3::new(100.0, 100.0, 18.0) });
    let hole = |x: f64| Primitive::Cylinder { origin: DVec3::new(x, 50.0, -5.0), radius: 4.0, height: 30.0 };
    let tools = [add(&mut h, hole(20.0)), add(&mut h, hole(80.0)), add(&mut h, hole(250.0)), add(&mut h, hole(500.0))];
    h.apply(booleans(&[left, right], &tools, Boolean::Difference, Scope::All, (false, false, false))).unwrap();
    let doc = h.document();
    let machinings = |o: Id| doc.resolve_part(&EntityPath::root(o)).unwrap().1.machinings().len();
    assert_eq!((machinings(left), machinings(right)), (2, 1));
    // The tools that cut left; the one reaching nothing stays.
    let root: Vec<Id> = doc.root_module().occurrences().iter().map(|o| o.id).collect();
    assert_eq!(root, vec![left, right, tools[3]]);
    assert!(h.undo());
    assert_eq!(h.document().root_module().occurrences().len(), 6, "one step");
}

#[test]
fn occurrences_of_one_tool_part_share_one_definition_in_the_target() {
    let mut h = History::new(Document::new());
    let root = h.document().root();
    let board = add(&mut h, Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(200.0, 100.0, 18.0) });
    let drill = add(&mut h, Primitive::Cylinder { origin: DVec3::new(20.0, 50.0, -5.0), radius: 4.0, height: 30.0 });
    let drill_part = occ(h.document(), &EntityPath::root(drill)).component;
    let first = occ(h.document(), &EntityPath::root(drill)).transform;
    let mut tools = vec![drill];
    for k in 1..4 {
        let t = DAffine3::from_translation(DVec3::X * (40.0 * k as f64)) * first;
        tools.push(h.apply(Operation::PlaceOccurrence { context: root, component: drill_part, transform: t }).unwrap().created[0]);
    }
    // A drill of another part, drawn alike: a definition of its own.
    tools.push(add(&mut h, Primitive::Cylinder { origin: DVec3::new(180.0, 50.0, -5.0), radius: 4.0, height: 30.0 }));
    let one = volume(h.document(), drill_part);
    let inner = h.document().part(drill_part).unwrap().children[0].placement;
    let wanted: Vec<f64> = tools[..4].iter().map(|t| (occ(h.document(), &EntityPath::root(*t)).transform * inner).translation.x).collect();
    h.apply(booleans(&[board], &tools, Boolean::Difference, Scope::All, (false, false, false))).unwrap();
    let doc = h.document();
    let part = occ(doc, &EntityPath::root(board)).component;
    let p = doc.part(part).unwrap();
    let negatives: Vec<&BodyOccurrence> = p.children.iter().filter(|b| b.sign == Sign::Negative).collect();
    assert_eq!(negatives.len(), 5);
    let defs: Vec<Id> = negatives.iter().map(|b| b.body).collect();
    assert!(defs[1..4].iter().all(|d| *d == defs[0]), "the four copies share: {defs:?}");
    assert_ne!(defs[4], defs[0], "another part does not");
    let xs: Vec<f64> = negatives[..4].iter().map(|b| b.placement.translation.x).collect();
    // The board stands at the origin: its axes are the world's.
    assert_eq!(occ(doc, &EntityPath::root(board)).transform, DAffine3::IDENTITY);
    assert_eq!(xs, wanted, "each copy where its occurrence was");
    let cut = 200.0 * 100.0 * 18.0 - 5.0 * one * 18.0 / 30.0;
    assert!((volume(doc, part) - cut).abs() < 1e-3 * cut, "five holes: {} vs {cut}", volume(doc, part));

    // An intersection's composition too.
    let mut h = History::new(Document::new());
    let root = h.document().root();
    let board = add(&mut h, Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(200.0, 100.0, 18.0) });
    let pin = add(&mut h, cube(DVec3::new(10.0, 10.0, -5.0), 20.0));
    let pin_part = occ(h.document(), &EntityPath::root(pin)).component;
    let t = DAffine3::from_translation(DVec3::X * 100.0) * occ(h.document(), &EntityPath::root(pin)).transform;
    let other = h.apply(Operation::PlaceOccurrence { context: root, component: pin_part, transform: t }).unwrap().created[0];
    h.apply(booleans(&[board], &[pin, other], Boolean::Intersection, Scope::All, (false, false, false))).unwrap();
    let doc = h.document();
    let p = doc.part(occ(doc, &EntityPath::root(board)).component).unwrap();
    let group = p.children.iter().find(|b| b.sign == Sign::Intersect).unwrap();
    let children = p.body_of(group).children();
    assert_eq!(children.len(), 2);
    assert_eq!(children[0].body, children[1].body);
}

#[test]
fn a_union_takes_one_target_and_nothing_reached_is_refused() {
    let mut h = History::new(Document::new());
    let a = add(&mut h, cube(DVec3::ZERO, 10.0));
    let b = add(&mut h, cube(DVec3::new(5.0, 0.0, 0.0), 10.0));
    let c = add(&mut h, cube(DVec3::new(100.0, 0.0, 0.0), 10.0));
    let r = h.apply(booleans(&[a, b], &[c], Boolean::Union, Scope::All, (false, false, false)));
    assert!(matches!(r, Err(Error::Invalid(Refusal::UnionTargets))), "{r:?}");
    let r = h.apply(booleans(&[a], &[c], Boolean::Difference, Scope::All, (false, false, false)));
    assert!(matches!(r, Err(Error::Invalid(Refusal::NothingReached))), "{r:?}");
    let r = h.apply(booleans(&[a, b], &[b], Boolean::Difference, Scope::All, (false, false, false)));
    assert!(matches!(r, Err(Error::Invalid(Refusal::SelfBoolean))), "{r:?}");
    // A union joins every tool, reaching or not.
    h.apply(booleans(&[a], &[b, c], Boolean::Union, Scope::All, (false, false, false))).unwrap();
    let p = h.document().resolve_part(&EntityPath::root(a)).unwrap().1;
    assert_eq!(p.positives().count(), 3);
    assert_eq!(h.document().root_module().occurrences().len(), 1);
}

#[test]
fn kept_targets_and_tools_stay_as_they_were() {
    let mut h = History::new(Document::new());
    let board = add(&mut h, Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(100.0, 100.0, 18.0) });
    let drill = add(&mut h, Primitive::Cylinder { origin: DVec3::new(50.0, 50.0, -5.0), radius: 4.0, height: 30.0 });
    let part = occ(h.document(), &EntityPath::root(board)).component;
    let out = h.apply(booleans(&[board], &[drill], Boolean::Difference, Scope::All, (true, true, false))).unwrap();
    let doc = h.document();
    assert!(doc.part(part).unwrap().machinings().is_empty(), "the target left as it was");
    let result = out.created[0];
    assert_ne!(result, board);
    let (copy, p, _) = doc.resolve_part(&EntityPath::root(result)).unwrap();
    assert_ne!(copy, part);
    assert_eq!(p.machinings().len(), 1);
    assert_eq!(occ(doc, &EntityPath::root(result)).transform, occ(doc, &EntityPath::root(board)).transform);
    assert!(doc.resolve(&EntityPath::root(drill)).is_ok(), "the tool kept");
}

#[test]
fn unused_tool_parts_go_even_named() {
    let mut h = History::new(Document::new());
    let board = add(&mut h, Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(100.0, 100.0, 18.0) });
    let drill = add(&mut h, Primitive::Cylinder { origin: DVec3::new(50.0, 50.0, -5.0), radius: 4.0, height: 30.0 });
    let tool = occ(h.document(), &EntityPath::root(drill)).component;
    h.apply(Operation::RenameComponent { component: tool, name: "Mèche".into() }).unwrap();
    h.apply(booleans(&[board], &[drill], Boolean::Difference, Scope::All, (false, false, false))).unwrap();
    assert!(h.document().component(tool).is_ok(), "named: kept in the model");
    assert!(h.undo());
    h.apply(booleans(&[board], &[drill], Boolean::Difference, Scope::All, (false, false, true))).unwrap();
    assert!(h.document().component(tool).is_err(), "dropped");
}

#[test]
fn targets_of_one_part_cut_alike_share_it_and_the_others_get_their_own() {
    let mut h = History::new(Document::new());
    let root = h.document().root();
    let a = add(&mut h, Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(100.0, 100.0, 18.0) });
    let step = DAffine3::from_translation(DVec3::X * 200.0);
    let copies = h.apply(Operation::Array { context: root, entities: vec![a], step, count: 3 }).unwrap().created;
    let (b, c, d) = (copies[0], copies[1], copies[2]);
    let part = occ(h.document(), &EntityPath::root(a)).component;
    // One hole at the same place in a and b, one elsewhere in c; d not targeted.
    let hole = |x: f64, y: f64| Primitive::Cylinder { origin: DVec3::new(x, y, -5.0), radius: 4.0, height: 30.0 };
    let tools = [add(&mut h, hole(50.0, 50.0)), add(&mut h, hole(250.0, 50.0)), add(&mut h, hole(420.0, 20.0))];
    h.apply(booleans(&[a, b, c], &tools, Boolean::Difference, Scope::All, (false, false, false))).unwrap();
    let doc = h.document();
    let of = |o: Id| doc.resolve_part(&EntityPath::root(o)).unwrap().0;
    assert_eq!((of(a), of(b), of(d)), (part, part, part), "the change most take, in place");
    assert_ne!(of(c), part);
    assert_eq!(doc.part(part).unwrap().machinings().len(), 1);

    // Only these: every placement of a part targeted alike changes it in place.
    assert!(h.undo());
    let all = [a, b, c, d];
    let holes: Vec<Id> = all.iter().map(|_| 0).enumerate().map(|(i, _)| add(&mut h, hole(50.0 + 200.0 * i as f64, 50.0))).collect();
    h.apply(booleans(&all, &holes, Boolean::Difference, Scope::This, (false, false, false))).unwrap();
    let doc = h.document();
    let parts: Vec<Id> = all.iter().map(|o| doc.resolve_part(&EntityPath::root(*o)).unwrap().0).collect();
    assert!(parts.iter().all(|p| *p == part), "{parts:?} {part:?}");
    assert_eq!(doc.part(part).unwrap().machinings().len(), 1);
}

#[test]
fn an_intersection_keeps_what_each_target_shares_with_the_tools() {
    let mut h = History::new(Document::new());
    let a = add(&mut h, cube(DVec3::ZERO, 10.0));
    let t1 = add(&mut h, cube(DVec3::new(-5.0, 0.0, 0.0), 10.0));
    let t2 = add(&mut h, cube(DVec3::new(8.0, 0.0, 0.0), 10.0));
    h.apply(booleans(&[a], &[t1, t2], Boolean::Intersection, Scope::All, (false, false, false))).unwrap();
    let (lo, hi) = world_bounds(h.document(), &EntityPath::root(a));
    assert!(close(lo, DVec3::ZERO) && close(hi, DVec3::splat(10.0)), "{lo} {hi}");
    // A ∩ (B1 ∪ B2): [0, 5] and [8, 10] along x, not A ∩ B1 ∩ B2 (nothing).
    let p = h.document().resolve_part(&EntityPath::root(a)).unwrap().1;
    assert_eq!(p.pieces(), 2);
}
