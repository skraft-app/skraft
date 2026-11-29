//! Guides (docs/tools/tape-measure.md): held by their component, erased, moved, copied.

use glam::{DAffine3, DVec3};

use crate::*;

use super::support::*;

#[test]
fn guides_belong_to_their_component() {
    let mut h = History::new(Document::new());
    let root = h.document().root();
    let a = add(&mut h, cube(DVec3::new(100.0, 0.0, 0.0), 10.0));
    let part = occ(h.document(), &EntityPath::root(a)).component;
    let line = GuideShape::Line { origin: DVec3::new(0.0, 5.0, 0.0), dir: DVec3::X };
    let g = h.apply(Operation::AddGuide { component: part, shape: line }).unwrap().guide.unwrap();
    assert_eq!(h.document().component(part).unwrap().guide(g).unwrap().shape, line);
    // Placed by its occurrence, as the part.
    let placed = h.document().placed_guides();
    assert_eq!(placed.len(), 1);
    assert_eq!(placed[0].path, vec![a]);
    assert!(close(placed[0].transform.translation, DVec3::new(100.0, 0.0, 0.0)));

    // Refused: no direction, no radius; unknown component.
    let flat = GuideShape::Line { origin: DVec3::ZERO, dir: DVec3::ZERO };
    assert!(h.apply(Operation::AddGuide { component: root, shape: flat }).is_err());
    let dot = GuideShape::Circle { center: DVec3::ZERO, normal: DVec3::Z, radius: 0.0 };
    assert!(h.apply(Operation::AddGuide { component: root, shape: dot }).is_err());
    assert!(h.apply(Operation::AddGuide { component: Id(999), shape: line }).is_err());

    // Saved and read back; undone.
    let back = Document::from_json(&h.document().to_json().unwrap()).unwrap();
    assert_eq!(back.component(part).unwrap().guides.len(), 1);
    assert!(h.undo());
    assert!(h.document().component(part).unwrap().guides.is_empty());
    assert!(h.redo());

    // A separate part keeps its guides, ids and all.
    let b = h.apply(Operation::Duplicate { context: root, entities: vec![a], transform: DAffine3::IDENTITY }).unwrap().created[0];
    h.apply(Operation::MakeUnique { context: root, occurrence: b }).unwrap();
    let copy = occ(h.document(), &EntityPath::root(b)).component;
    assert_ne!(copy, part);
    assert_eq!(h.document().component(copy).unwrap().guide(g).unwrap().shape, line);

    // An exploded assembly hands its guides to the context, where they stood.
    let asm = h.apply(Operation::MakeAssembly { context: root, entities: vec![a], name: None }).unwrap().created[0];
    // Its axes have their origin at the low corner of its content.
    assert!(close(occ(h.document(), &EntityPath::root(asm)).transform.translation, DVec3::new(100.0, 0.0, 0.0)));
    let asm_def = occ(h.document(), &EntityPath::root(asm)).component;
    h.apply(Operation::AddGuide { component: asm_def, shape: line }).unwrap();
    let shift = DAffine3::from_translation(DVec3::new(0.0, 0.0, 50.0));
    h.apply(Operation::Transform { context: root, entities: vec![asm], transform: shift }).unwrap();
    h.apply(Operation::Explode { context: root, occurrence: asm }).unwrap();
    let guides = &h.document().component(root).unwrap().guides;
    assert_eq!(guides.len(), 1);
    assert_eq!(guides[0].shape, GuideShape::Line { origin: DVec3::new(100.0, 5.0, 50.0), dir: DVec3::X });
}

#[test]
fn guides_are_erased_moved_copied_and_grouped_like_occurrences() {
    let mut h = History::new(Document::new());
    let root = h.document().root();
    let a = add(&mut h, cube(DVec3::ZERO, 10.0));
    let line = GuideShape::Line { origin: DVec3::new(0.0, 5.0, 0.0), dir: DVec3::X };
    let g = h.apply(Operation::AddGuide { component: root, shape: line }).unwrap().guide.unwrap();
    let guides = |h: &History| h.document().component(root).unwrap().guides.clone();
    let up = DAffine3::from_translation(DVec3::new(0.0, 0.0, 20.0));

    // Moved with an occurrence.
    h.apply(Operation::Transform { context: root, entities: vec![a, g], transform: up }).unwrap();
    assert_eq!(guides(&h)[0].shape, GuideShape::Line { origin: DVec3::new(0.0, 5.0, 20.0), dir: DVec3::X });
    assert!(close(occ(h.document(), &EntityPath::root(a)).transform.translation, DVec3::new(0.0, 0.0, 20.0)));
    // Copied, alone (no kernel): the copy among what was created.
    let out = h.apply(Operation::Array { context: root, entities: vec![g], step: up, count: 2 }).unwrap();
    assert_eq!(out.created.len(), 2);
    assert_eq!(guides(&h).len(), 3);
    assert_eq!(guides(&h)[2].shape, GuideShape::Line { origin: DVec3::new(0.0, 5.0, 60.0), dir: DVec3::X });
    // Erased.
    h.apply(Operation::Delete { context: root, entities: vec![out.created[0]] }).unwrap();
    assert_eq!(guides(&h).len(), 2);
    // Grouped: the guide goes into the assembly, where it stood — in its axes, whose origin is
    // the low corner of its content.
    let asm = h.apply(Operation::MakeAssembly { context: root, entities: vec![a, g], name: None }).unwrap().created[0];
    assert_eq!(guides(&h).len(), 1);
    assert!(close(occ(h.document(), &EntityPath::root(asm)).transform.translation, DVec3::new(0.0, 0.0, 20.0)));
    let def = occ(h.document(), &EntityPath::root(asm)).component;
    let moved = GuideShape::Line { origin: DVec3::new(0.0, 5.0, 0.0), dir: DVec3::X };
    assert_eq!(h.document().component(def).unwrap().guide(g).unwrap().shape, moved);
    // Only guides: no assembly.
    let rest = guides(&h)[0].id;
    assert!(h.apply(Operation::MakeAssembly { context: root, entities: vec![rest], name: None }).is_err());
}

#[test]
fn a_part_s_guides_go_with_its_machinings() {
    let mut h = History::new(Document::new());
    let a = add(&mut h, cube(DVec3::ZERO, 100.0));
    let b = add(&mut h, Primitive::Cylinder { origin: DVec3::new(50.0, 50.0, 80.0), radius: 5.0, height: 30.0 });
    h.apply(Operation::boolean(EntityPath::root(a), EntityPath::root(b), Boolean::Difference, Scope::All)).unwrap();
    let target = EntityPath::root(a);
    let part = occ(h.document(), &target).component;
    let circle = GuideShape::Circle { center: DVec3::new(50.0, 50.0, 100.0), normal: DVec3::Z, radius: 20.0 };
    let g = h.apply(Operation::AddGuide { component: part, shape: circle }).unwrap().guide.unwrap();
    let m = h.document().part(part).unwrap().machinings()[0].id;
    let shift = DAffine3::from_translation(DVec3::new(10.0, 0.0, 0.0));

    // Guides alone: no kernel, no separate part even "only this one".
    let doc = h.document().clone();
    let op = Operation::TransformBodies { target: target.clone(), bodies: vec![g], transform: shift, scope: Scope::This };
    assert!(matches!(doc.prepare(&op).unwrap(), Prepared::Done(_)));
    h.apply(op).unwrap();
    assert_eq!(occ(h.document(), &target).component, part);
    let GuideShape::Circle { center, .. } = h.document().component(part).unwrap().guide(g).unwrap().shape else { panic!() };
    assert!(close(center, DVec3::new(60.0, 50.0, 100.0)));
    // Copied with a machining: both copies created.
    let out = h.apply(Operation::DuplicateBodies { target: target.clone(), bodies: vec![m, g], transform: shift, scope: Scope::All });
    assert_eq!(out.unwrap().machinings().len(), 2);
    assert_eq!(h.document().component(part).unwrap().guides.len(), 2);
    // Erased alone.
    h.apply(Operation::DeleteBodies { target, bodies: vec![g], scope: Scope::All }).unwrap();
    assert_eq!(h.document().component(part).unwrap().guides.len(), 1);
    assert_eq!(h.document().part(part).unwrap().machinings().len(), 2);
}
