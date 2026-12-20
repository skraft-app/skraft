//! Editing inside compositions, and the names of bodies (docs/model/bodies.md#compositions).

use std::sync::Arc;

use glam::{DAffine3, DVec3};

use crate::*;

use super::bodies::{board_and_drilled_block, volume};
use super::machinings::drilled_board;
use super::support::*;
use super::weld::{add_body, faces_of, weld_board};

#[test]
fn bodies_are_edited_inside_a_composition_for_every_copy() {
    let (mut h, part, target) = board_and_drilled_block();
    let hole = |length: f64| std::f64::consts::PI * 16.0 * length;
    let whole = 200.0 * 50.0 * 18.0 + 30.0 * 30.0 * 20.0;
    let p = h.document().part(part).unwrap();
    let group = p.positives().find(|b| p.body_of(b).is_composition()).unwrap().clone();
    let inside = target.clone().in_composition(vec![group.id]);
    // Seen as a part: its children, in the composition's axes, placed in the world.
    let (_, g, t) = h.document().resolve_container(&inside).unwrap();
    assert_eq!(g.children.len(), 2);
    assert!(close(t.translation, group.placement.translation));
    let drill = g.negatives().next().unwrap().id;

    // The drill moved down 13 inside the composition (5..45 → -8..32): still the composition's, it cuts the
    // block over 14 only and never the board, the composition's shape and the part computed again.
    let down = DAffine3::from_translation(DVec3::Z * -13.0);
    h.apply(Operation::TransformBodies { target: inside.clone(), occurrences: vec![drill], transform: down, scope: Scope::All }).unwrap();
    let p = h.document().part(part).unwrap();
    assert_eq!(p.children.len(), 2, "nothing came out of the group");
    let (_, g, _) = h.document().resolve_container(&inside).unwrap();
    assert!(
        close(g.child(drill).unwrap().placement.translation.z * DVec3::Z, DVec3::Z * (5.0 - 13.0 - 18.0)),
        "{}",
        g.child(drill).unwrap().placement.translation
    );
    assert!((volume(h.document(), part) - (whole - hole(14.0))).abs() < 1e-3, "{}", volume(h.document(), part));

    // A body drawn in the composition: a second hole, through the block only.
    let second = Primitive::Cylinder { origin: DVec3::new(5.0, 5.0, -10.0), radius: 2.0, height: 40.0 };
    let out = h
        .apply(Operation::AddBody {
            target: inside.clone(),
            primitive: second,
            placement: DAffine3::IDENTITY,
            sign: Sign::Negative,
            scope: Scope::All,
        })
        .unwrap();
    let (_, g, _) = h.document().resolve_container(&inside).unwrap();
    assert!(g.child(out.body_occurrences[0]).is_some());
    assert!((volume(h.document(), part) - (whole - hole(14.0) - std::f64::consts::PI * 4.0 * 20.0)).abs() < 1e-3);

    // Copied along the board: the copies show what is done inside the composition.
    let dx = DAffine3::from_translation(DVec3::X * 100.0);
    h.apply(Operation::DuplicateBodies { target: target.clone(), occurrences: vec![group.id], transform: dx, scope: Scope::All }).unwrap();
    h.apply(Operation::DeleteBodies { target: inside.clone(), occurrences: vec![out.body_occurrences[0]], scope: Scope::All }).unwrap();
    let both = 200.0 * 50.0 * 18.0 + 2.0 * (30.0 * 30.0 * 20.0 - hole(14.0));
    assert!((volume(h.document(), part) - both).abs() < 1e-3, "{}", volume(h.document(), part));
    // Its last positive deleted: the composition is empty, and failed in the part — every copy of it
    // —, the board alone left (docs/model/bodies.md#empty-parts).
    let (_, g, _) = h.document().resolve_container(&inside).unwrap();
    let block = g.positives().next().unwrap().id;
    h.apply(Operation::DeleteBodies { target: inside.clone(), occurrences: vec![block], scope: Scope::All }).unwrap();
    let p = h.document().part(part).unwrap();
    assert!(p.solid_of(&group).is_empty());
    assert!(p.children.iter().filter(|b| b.body == group.body).all(|b| p.is_failed(b.id)));
    assert!((volume(h.document(), part) - 200.0 * 50.0 * 18.0).abs() < 1e-3, "{}", volume(h.document(), part));
    let back = Document::from_json(&h.document().to_json().unwrap()).unwrap();
    assert_eq!(back.part(part).unwrap(), h.document().part(part).unwrap());
    // A file of revision 2 named a composition `group` (docs/io/file-format.md#revisions).
    let mut file: serde_json::Value = serde_json::from_str(&h.document().to_json().unwrap()).unwrap();
    with_body_definitions(&mut file);
    let older = file.to_string().replace(r#""composition":{"#, r#""group":{"#);
    assert_ne!(older, file.to_string(), "the file holds a composition");
    file = serde_json::from_str(&older).unwrap();
    file["revision"] = 2.into();
    let back = Document::from_json(&file.to_string()).unwrap();
    assert_eq!(back.part(part).unwrap(), h.document().part(part).unwrap());
    // Undone in one step each.
    assert!(h.undo());
    assert!((volume(h.document(), part) - both).abs() < 1e-3);
    assert!(h.undo());
    assert!((volume(h.document(), part) - (both - 2.0 * std::f64::consts::PI * 4.0 * 20.0)).abs() < 1e-3);
}

#[test]
fn compositions_nest_and_never_hold_themselves() {
    let (mut h, part, target) = board_and_drilled_block();
    let p = h.document().part(part).unwrap();
    let group = p.positives().find(|b| p.body_of(b).is_composition()).unwrap().id;
    let inside = target.clone().in_composition(vec![group]);
    let (_, g, _) = h.document().resolve_container(&inside).unwrap();
    let drill = g.negatives().next().unwrap().id;
    // The drill grouped inside the composition: a compound machining two levels down.
    let out = h.apply(Operation::GroupBodies { target: inside.clone(), occurrences: vec![drill], scope: Scope::All }).unwrap();
    let deeper = target.clone().in_composition(vec![group, out.body_occurrences[0]]);
    let (_, g2, _) = h.document().resolve_container(&deeper).unwrap();
    assert_eq!(g2.children.len(), 1);
    let hole = |length: f64| std::f64::consts::PI * 16.0 * length;
    let whole = 200.0 * 50.0 * 18.0 + 30.0 * 30.0 * 20.0;
    assert!((volume(h.document(), part) - (whole - hole(20.0))).abs() < 1e-3);
    // Edited two levels down: wider, every level computed again.
    let (_, g2, _) = h.document().resolve_container(&deeper).unwrap();
    let inner = g2.children[0].id;
    let mut disc = g2.profile_of(&g2.children[0]).cloned().unwrap();
    disc.profile = kernel::profile::with_radius(&disc.profile, 6.0).unwrap();
    h.apply(Operation::SetProfile { target: deeper.clone(), occurrence: inner, profile: disc, scope: Scope::All }).unwrap();
    assert!((volume(h.document(), part) - (whole - std::f64::consts::PI * 36.0 * 20.0)).abs() < 1e-3, "{}", volume(h.document(), part));

    // The composition copied, then pasted into itself: refused.
    let fragment = Arc::new(h.document().bodies_fragment(&target, &[group]).unwrap());
    let op = Operation::PasteBodies { target: inside.clone(), fragment, transform: DAffine3::IDENTITY, scope: Scope::All };
    assert!(matches!(h.apply(op), Err(Error::Cycle)));
    // A path through a leaf, or to nothing: refused.
    let blank = h.document().part(part).unwrap().children[0].id;
    let op = Operation::DeleteBodies { target: target.clone().in_composition(vec![blank]), occurrences: vec![drill], scope: Scope::All };
    assert!(h.apply(op).is_err());
}

#[test]
fn only_this_one_separates_the_part_before_editing_inside_its_composition() {
    let (mut h, part, target) = board_and_drilled_block();
    let root = h.document().root();
    let twin = h
        .apply(Operation::Duplicate {
            context: root,
            entities: vec![target.entity],
            transform: DAffine3::from_translation(DVec3::Y * 200.0),
        })
        .unwrap()
        .created[0];
    let p = h.document().part(part).unwrap();
    let group = p.positives().find(|b| p.body_of(b).is_composition()).unwrap().id;
    let inside = target.clone().in_composition(vec![group]);
    let (_, g, _) = h.document().resolve_container(&inside).unwrap();
    let drill = g.negatives().next().unwrap().id;
    h.apply(Operation::DeleteBodies { target: inside.clone(), occurrences: vec![drill], scope: Scope::This }).unwrap();
    let mine = h.document().resolve_part(&target).unwrap().0;
    assert_ne!(mine, part, "the part made its own");
    assert_eq!(h.document().resolve_part(&EntityPath::root(twin)).unwrap().0, part);
    let whole = 200.0 * 50.0 * 18.0 + 30.0 * 30.0 * 20.0;
    assert!((volume(h.document(), mine) - whole).abs() < 1e-3);
    assert!(volume(h.document(), part) < whole - 1.0);
}

#[test]
fn guides_move_with_bodies_inside_a_placed_composition_in_its_axes() {
    let (mut h, part, target) = board_and_drilled_block();
    let p = h.document().part(part).unwrap();
    // The block's composition, placed at the block's corner (50, 10, 18) in the part.
    let group = p.positives().find(|b| p.body_of(b).is_composition()).unwrap().clone();
    assert!(close(group.placement.translation, DVec3::new(50.0, 10.0, 18.0)));
    let line = |origin: DVec3| GuideShape::Line { origin, dir: DVec3::X };
    let mut ids = Vec::new();
    for at in [DVec3::new(60.0, 20.0, 38.0), DVec3::new(0.0, 0.0, 18.0)] {
        ids.push(h.apply(Operation::AddGuide { component: part, shape: line(at) }).unwrap().guide.unwrap());
    }
    let inside = target.clone().in_composition(vec![group.id]);
    let (_, g, _) = h.document().resolve_container(&inside).unwrap();
    let drill = g.negatives().next().unwrap().id;
    // A quarter turn about the composition's Z, through its origin, the drill and the first guide.
    let turn = DAffine3::from_rotation_z(std::f64::consts::FRAC_PI_2);
    let op = Operation::TransformBodies { target: inside.clone(), occurrences: vec![drill, ids[0]], transform: turn, scope: Scope::All };
    h.apply(op).unwrap();
    let c = h.document().component(part).unwrap();
    // In the composition's axes (10, 10, 20) → (-10, 10, 20): (40, 20, 38) in the part's, along Y.
    let expected = GuideShape::Line { origin: DVec3::new(40.0, 20.0, 38.0), dir: DVec3::Y };
    match (c.guide(ids[0]).unwrap().shape, expected) {
        (GuideShape::Line { origin, dir }, GuideShape::Line { origin: o, dir: d }) => {
            assert!(close(origin, o) && close(dir, d), "{origin} {dir}");
        }
        (s, _) => panic!("{s:?}"),
    }
    // The other one left exactly as it was.
    assert_eq!(c.guide(ids[1]).unwrap().shape, line(DVec3::new(0.0, 0.0, 18.0)));

    // Copied from inside the composition: in its axes; pasted at the part's level, back where the
    // composition puts it (the fragment's world, the composition's).
    let fragment = h.document().bodies_fragment(&inside, &[ids[0]]).unwrap();
    match fragment.guides.iter().map(|g| g.shape).collect::<Vec<_>>()[..] {
        [GuideShape::Line { origin, .. }] => assert!(close(origin, DVec3::new(-10.0, 10.0, 20.0)), "{origin}"),
        _ => panic!("{:?}", fragment.guides),
    }
}

#[test]
fn bodies_inside_compositions_weld_onto_bodies_anywhere_in_the_part() {
    let mut h = History::new(Document::new());
    let board = weld_board(&mut h);
    let target = EntityPath::root(board);
    // Two holes through, grouped: a compound machining (its children positive).
    let mut holes = Vec::new();
    for x in [100.0, 200.0] {
        let hole = Primitive::Cylinder { origin: DVec3::new(x, 100.0, -5.0), radius: 5.0, height: 30.0 };
        holes.push(add_body(&mut h, board, hole, Sign::Negative).body_occurrences[0]);
    }
    let group =
        h.apply(Operation::GroupBodies { target: target.clone(), occurrences: holes, scope: Scope::All }).unwrap().body_occurrences[0];
    let inside = target.clone().in_composition(vec![group]);
    // A third one drawn in the composition, 1.4e-5 above the board's bottom (a body outside the composition):
    // welded onto it, through.
    let hole = Primitive::Cylinder { origin: DVec3::new(300.0, 100.0, 1.4e-5), radius: 5.0, height: 18.0 - 1.4e-5 };
    let op = Operation::AddBody {
        target: inside.clone(),
        primitive: hole,
        placement: DAffine3::IDENTITY,
        sign: Sign::Positive,
        scope: Scope::All,
    };
    let out = h.apply(op).unwrap();
    let id = out.body_occurrences[0];
    assert_eq!(out.welds.len(), 1, "{:?}", out.welds);
    assert_eq!(out.welds[0].body, id);
    let (_, g, _) = h.document().resolve_container(&inside).unwrap();
    let b = g.child(id).unwrap();
    let (lo, _) = g.solid_of(b).vertex_bounds().unwrap();
    assert!(b.placement.transform_point3(lo).z.abs() < 1e-12);
    // Through: the board's six faces and three holes' sides, no skin.
    assert_eq!(faces_of(&h, board), 9);

    // The composition copied: a hair-short body drawn in it is never moved (it would be elsewhere in
    // each copy).
    let dy = DAffine3::from_translation(DVec3::Y * 100.0);
    h.apply(Operation::DuplicateBodies { target: target.clone(), occurrences: vec![group], transform: dy, scope: Scope::All }).unwrap();
    let hole = Primitive::Cylinder { origin: DVec3::new(400.0, 100.0, 1.4e-5), radius: 5.0, height: 18.0 - 1.4e-5 };
    let op = Operation::AddBody {
        target: inside.clone(),
        primitive: hole,
        placement: DAffine3::IDENTITY,
        sign: Sign::Positive,
        scope: Scope::All,
    };
    assert!(h.apply(op).unwrap().welds.is_empty());
}

#[test]
fn body_definitions_take_a_name_their_copies_share() {
    let mut h = History::new(Document::new());
    let (target, part, hole) = drilled_board(&mut h);
    let def = h.document().part(part).unwrap().child(hole).unwrap().body;
    // The name given, None while automatic.
    let name = |h: &History, body: Id| {
        let p = h.document().part(part).unwrap();
        let d = p.body_of(p.child(body).unwrap());
        d.named.then(|| d.name.clone())
    };
    let auto = |h: &History, body: Id| {
        let p = h.document().part(part).unwrap();
        p.body_of(p.child(body).unwrap()).name.clone()
    };
    assert_eq!(name(&h, hole), None);
    assert_eq!(auto(&h, hole), "Extrusion#2");

    // Named, trimmed; the shape left alone: no kernel.
    let op = Operation::RenameBody { part, body: def, name: " Trou de tourillon ".into() };
    assert!(matches!(h.document().prepare(&op).unwrap(), Prepared::Done(_)));
    h.apply(op).unwrap();
    assert_eq!(name(&h, hole).as_deref(), Some("Trou de tourillon"));

    // A copy shares it; made unique, keeps it; a name twice is fine.
    let dx = DAffine3::from_translation(DVec3::X * 40.0);
    let op = Operation::DuplicateBodies { target: target.clone(), occurrences: vec![hole], transform: dx, scope: Scope::All };
    let copy = h.apply(op).unwrap().machinings()[0];
    assert_eq!(name(&h, copy).as_deref(), Some("Trou de tourillon"));
    h.apply(Operation::MakeBodiesUnique { target: target.clone(), occurrences: vec![copy], scope: Scope::All }).unwrap();
    let p = h.document().part(part).unwrap();
    assert_ne!(p.child(copy).unwrap().body, def);
    assert_eq!(name(&h, copy).as_deref(), Some("Trou de tourillon"));

    // Saved and read back.
    let back = Document::from_json(&h.document().to_json().unwrap()).unwrap();
    assert_eq!(back.part(part).unwrap(), h.document().part(part).unwrap());

    // Empty clears it: automatic again; an unknown body or part is refused.
    h.apply(Operation::RenameBody { part, body: def, name: "  ".into() }).unwrap();
    assert_eq!(name(&h, hole), None);
    assert_eq!(auto(&h, hole), "Extrusion#2");
    assert!(h.apply(Operation::RenameBody { part, body: Id(999), name: "x".into() }).is_err());
    assert!(h.apply(Operation::RenameBody { part: Id(999), body: def, name: "x".into() }).is_err());
}

#[test]
fn named_parts_name_the_bodies_they_become_and_back() {
    let mut h = History::new(Document::new());
    let root = h.document().root();
    let board = add(&mut h, Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(200.0, 50.0, 18.0) });
    let dowel = add(&mut h, Primitive::Cylinder { origin: DVec3::new(20.0, 25.0, 10.0), radius: 4.0, height: 30.0 });
    let target = EntityPath::root(board);
    let (part, _, _) = h.document().resolve_part(&target).unwrap();
    let (dowel_part, _, _) = h.document().resolve_part(&EntityPath::root(dowel)).unwrap();
    h.apply(Operation::RenameComponent { component: dowel_part, name: "Tourillon".into() }).unwrap();
    // The names given, None where automatic.
    let names = |h: &History| -> Vec<Option<String>> {
        let p = h.document().part(part).unwrap();
        p.children.iter().map(|b| p.body_of(b)).map(|d| d.named.then(|| d.name.clone())).collect()
    };

    // A part pasted into a part: the body it becomes takes its name, an unnamed one none.
    let other = add(&mut h, cube(DVec3::new(0.0, 0.0, 100.0), 10.0));
    let fragment = Arc::new(h.document().entities_fragment(&[], &[dowel, other]).unwrap());
    let (_, _, t) = h.document().resolve_part(&target).unwrap();
    let pasted = Operation::PasteParts { target: target.clone(), fragment, transform: t.inverse(), scope: Scope::All };
    h.apply(pasted).unwrap();
    assert_eq!(names(&h), vec![None, Some("Tourillon".into()), None]);

    // The union's tool too.
    h.apply(Operation::boolean(target.clone(), EntityPath::root(dowel), Boolean::Union, Scope::All)).unwrap();
    assert_eq!(names(&h)[3].as_deref(), Some("Tourillon"));

    // A named body pasted out of its part: a new part of its name (made unique).
    let body = h.document().part(part).unwrap().children[1].id;
    let fragment = Arc::new(h.document().bodies_fragment(&target, &[body]).unwrap());
    let out = h.apply(Operation::PasteAsPart { context: root, fragment, transform: DAffine3::IDENTITY }).unwrap();
    let (new, _, _) = h.document().resolve_part(&EntityPath::root(out.created[0])).unwrap();
    let new = h.document().component(new).unwrap();
    assert!(new.name.starts_with("Tourillon") && new.name != "Tourillon", "{}", new.name);
}

#[test]
fn bodies_take_names_of_their_own_as_occurrences_do() {
    let mut h = History::new(Document::new());
    let root = h.document().root();
    let (target, part, hole) = drilled_board(&mut h);
    let name = |h: &History, body: Id| h.document().part(part).unwrap().child(body).unwrap().name.clone();
    assert_eq!(name(&h, hole), "");

    // Named, trimmed, no kernel; its copy keeps it, the body's name untouched.
    let op = Operation::RenameBodyOccurrence { part, occurrence: hole, name: " Haut ".into() };
    assert!(matches!(h.document().prepare(&op).unwrap(), Prepared::Done(_)));
    h.apply(op).unwrap();
    assert_eq!(name(&h, hole), "Haut");
    let dx = DAffine3::from_translation(DVec3::X * 40.0);
    let op = Operation::DuplicateBodies { target: target.clone(), occurrences: vec![hole], transform: dx, scope: Scope::All };
    let copy = h.apply(op).unwrap().machinings()[0];
    assert_eq!(name(&h, copy), "Haut");
    let p = h.document().part(part).unwrap();
    assert!(!p.body_of(p.child(hole).unwrap()).named);
    h.apply(Operation::RenameBodyOccurrence { part, occurrence: copy, name: "".into() }).unwrap();
    assert_eq!((name(&h, hole), name(&h, copy)), ("Haut".into(), "".into()));
    assert!(h.apply(Operation::RenameBodyOccurrence { part, occurrence: Id(999), name: "x".into() }).is_err());

    // A single body pasted out as a part: its name the occurrence's.
    let fragment = Arc::new(h.document().bodies_fragment(&target, &[hole]).unwrap());
    let out = h.apply(Operation::PasteAsPart { context: root, fragment, transform: DAffine3::IDENTITY }).unwrap();
    let o = h.document().root_module().occurrence(out.created[0]).unwrap();
    assert_eq!(o.name, "Haut");
    let (_, p, _) = h.document().resolve_part(&EntityPath::root(o.id)).unwrap();
    assert_eq!(p.children[0].name, "");

    // And back: an occurrence's name, the body's it becomes (pasted into a part).
    let tool = o.id;
    let fragment = Arc::new(h.document().entities_fragment(&[], &[tool]).unwrap());
    let (_, _, t) = h.document().resolve_part(&target).unwrap();
    let pasted = Operation::PasteParts { target: target.clone(), fragment, transform: t.inverse(), scope: Scope::All };
    let bodies = h.apply(pasted).unwrap().body_occurrences;
    assert_eq!(name(&h, bodies[0]), "Haut");
}

#[test]
fn automatic_names_are_numbered_by_nature_and_follow_it() {
    let mut h = History::new(Document::new());
    let board = add(&mut h, Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(200.0, 50.0, 18.0) });
    add(&mut h, Primitive::Box { origin: DVec3::Z * 100.0, size: DVec3::splat(10.0) });
    let target = EntityPath::root(board);
    let (part, _, _) = h.document().resolve_part(&target).unwrap();
    // Components from #1, as SketchUp's.
    let names: Vec<String> = h.document().components().filter(|c| c.id != h.document().root()).map(|c| c.name.clone()).collect();
    assert!(names.contains(&"Pièce#1".to_owned()) && names.contains(&"Pièce#2".to_owned()), "{names:?}");
    let defs = |h: &History| -> Vec<String> {
        let p = h.document().part(part).unwrap();
        p.children.iter().map(|b| p.body_of(b).name.clone()).collect()
    };
    assert_eq!(defs(&h), ["Extrusion#1"]);

    // A copy shares its body's name; made unique, numbered anew.
    let b0 = h.document().part(part).unwrap().children[0].id;
    let dx = DAffine3::from_translation(DVec3::Y * 60.0);
    let op = Operation::DuplicateBodies { target: target.clone(), occurrences: vec![b0], transform: dx, scope: Scope::All };
    let copy = h.apply(op).unwrap().machinings()[0];
    assert_eq!(defs(&h), ["Extrusion#1", "Extrusion#1"]);
    h.apply(Operation::MakeBodiesUnique { target: target.clone(), occurrences: vec![copy], scope: Scope::All }).unwrap();
    assert_eq!(defs(&h), ["Extrusion#1", "Extrusion#2"]);

    // Its nature changed (no profile any more): renamed after it, a given name kept.
    let mut p = h.document().part(part).unwrap().clone();
    p.bodies[1].profile = None;
    p.bodies[0].set_name(Some("Plateau".into()));
    assert!(p.settle_names());
    assert_eq!(p.children.iter().map(|b| p.body_of(b).name.as_str()).collect::<Vec<_>>(), ["Plateau", "Solide#1"]);
    assert!(!p.settle_names());
    // An automatic name a given one took: renumbered.
    p.bodies[0].set_name(Some("Solide#1".into()));
    p.settle_names();
    assert_eq!(p.body_of(&p.children[1]).name, "Solide#2");

    // A named component's copy: the next number of its base.
    assert_eq!(h.document().unique_name("Caisson#2", true), "Caisson#2");
    assert_eq!(h.document().unique_name("Pièce#1", true), "Pièce#3");
    assert_eq!(h.document().unique_name("Pièce#2", false), "Pièce#3");
}
