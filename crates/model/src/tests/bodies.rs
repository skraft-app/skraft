//! Bodies: positive and negative solids, compositions, shared bodies, copies (docs/model/bodies.md).

use std::sync::Arc;

use glam::{DAffine3, DVec3};

use crate::*;

use super::machinings::{drilled_board, faces};
use super::stretch::{stretch, stretch_x};
use super::support::*;

/// The bounds of the part `target` places, in its own axes.
fn part_bounds(doc: &Document, target: &EntityPath) -> (DVec3, DVec3) {
    doc.resolve_part(target).unwrap().1.shape().bounds().unwrap()
}

#[test]
fn a_positive_body_joins_the_part_and_every_negative_cuts_it() {
    let mut h = History::new(Document::new());
    let (target, part, hole) = drilled_board(&mut h);
    assert!(!h.document().part(part).unwrap().is_plain());
    // A tenon at the board's end, drawn in the part: one recipe, from the part as it is.
    let tenon = Primitive::Box { origin: DVec3::new(200.0, 15.0, 4.0), size: DVec3::new(30.0, 20.0, 10.0) };
    let op = Operation::AddBody {
        target: target.clone(),
        primitive: tenon,
        placement: DAffine3::IDENTITY,
        sign: Sign::Positive,
        scope: Scope::All,
    };
    let Prepared::Kernel(job, _) = h.document().prepare(&op).unwrap() else { panic!() };
    assert!(
        matches!(&job.tasks[..], [kernel::Task::Primitive { .. }, kernel::Task::Recipe { base: Some(_), positives, negatives, .. }] if positives.len() == 1 && negatives.len() == 1),
        "{:?}",
        job.tasks
    );
    let tenon = h.apply(op).unwrap().body_occurrences[0];
    let p = h.document().part(part).unwrap();
    assert_eq!((p.positives().count(), p.negatives().count()), (2, 1));
    assert_eq!(p.child(tenon).unwrap().sign, Sign::Positive);
    assert!(p.profile_of(p.child(tenon).unwrap()).is_some(), "drawn, it keeps its profile");
    assert_eq!(p.pieces(), 1);
    // The part's size is its final shape's (docs/model/bodies.md): the tenon counts.
    let (lo, hi) = part_bounds(h.document(), &target);
    assert!((hi.x - lo.x - 230.0).abs() < 1e-6, "{lo} {hi}");

    // The hole moved onto the tenon cuts it too, though it was made before.
    let before = faces(h.document(), part);
    h.apply(Operation::TransformBodies {
        target: target.clone(),
        occurrences: vec![hole],
        transform: DAffine3::from_translation(DVec3::X * 195.0),
        scope: Scope::All,
    })
    .unwrap();
    assert!(faces(h.document(), part) >= before, "the hole goes through the tenon");
    assert!(h.document().part(part).unwrap().failed.is_empty());

    // Deleting the blank keeps the tenon; deleting the last positive leaves the part empty
    // (docs/model/bodies.md#empty-parts): no piece, its machinings kept.
    let blank = h.document().part(part).unwrap().positives().next().unwrap().id;
    h.apply(Operation::DeleteBodies { target: target.clone(), occurrences: vec![blank], scope: Scope::All }).unwrap();
    h.apply(Operation::DeleteBodies { target: target.clone(), occurrences: vec![tenon], scope: Scope::All }).unwrap();
    let p = h.document().part(part).unwrap();
    assert!(p.shape().is_empty() && p.pieces() == 0 && p.positives().next().is_none() && p.negatives().count() > 0);

    // Saved and read back with its bodies.
    let back = Document::from_json(&h.document().to_json().unwrap()).unwrap();
    assert_eq!(back.part(part).unwrap().children, h.document().part(part).unwrap().children);
}

#[test]
fn a_body_s_sign_is_toggled() {
    let mut h = History::new(Document::new());
    let (target, part, hole) = drilled_board(&mut h);
    let blank = h.document().part(part).unwrap().positives().next().unwrap().id;
    let full = faces(h.document(), part);
    let set = |bodies: Vec<Id>, sign| Operation::SetSign { target: target.clone(), occurrences: bodies, sign, scope: Scope::All };
    // The hole made a blank: a pin through the board, out of it on both sides.
    h.apply(set(vec![hole], Sign::Positive)).unwrap();
    let p = h.document().part(part).unwrap();
    assert_eq!((p.positives().count(), p.negatives().count()), (2, 0));
    let (lo, hi) = part_bounds(h.document(), &target);
    assert!((lo.z + 5.0).abs() < 1e-6 && (hi.z - 25.0).abs() < 1e-6, "{lo} {hi}");
    // Back to a machining: the part as it was, the body keeping its id and number.
    h.apply(set(vec![hole], Sign::Negative)).unwrap();
    let p = h.document().part(part).unwrap();
    assert_eq!(p.children.iter().map(|b| b.id).collect::<Vec<_>>(), vec![blank, hole]);
    assert_eq!(faces(h.document(), part), full);
    // A sign already held changes nothing; the last blank made a machining leaves the part
    // empty (docs/model/bodies.md#empty-parts), saved and read back as it is; made a blank again, the part
    // as it was.
    h.apply(set(vec![hole], Sign::Negative)).unwrap();
    h.apply(set(vec![blank, hole], Sign::Negative)).unwrap();
    let p = h.document().part(part).unwrap();
    assert!(p.shape().is_empty() && p.pieces() == 0 && p.failed.is_empty());
    let back = Document::from_json(&h.document().to_json().unwrap()).unwrap();
    assert_eq!(back.part(part).unwrap(), p);
    h.apply(set(vec![blank], Sign::Positive)).unwrap();
    assert_eq!(faces(h.document(), part), full);
    // Undone with the history.
    h.apply(set(vec![hole], Sign::Positive)).unwrap();
    h.undo();
    assert_eq!(h.document().part(part).unwrap().child(hole).unwrap().sign, Sign::Negative);
}

#[test]
fn a_part_in_several_pieces_is_counted() {
    let mut h = History::new(Document::new());
    let board = add(&mut h, Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(200.0, 50.0, 18.0) });
    let target = EntityPath::root(board);
    let apart = Primitive::Box { origin: DVec3::new(300.0, 0.0, 0.0), size: DVec3::new(20.0, 20.0, 18.0) };
    h.apply(Operation::AddBody {
        target: target.clone(),
        primitive: apart,
        placement: DAffine3::IDENTITY,
        sign: Sign::Positive,
        scope: Scope::All,
    })
    .unwrap();
    assert_eq!(h.document().resolve_part(&target).unwrap().1.pieces(), 2);
    // A groove right through splits a part too.
    let mut h = History::new(Document::new());
    let board = add(&mut h, Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(200.0, 50.0, 18.0) });
    let target = EntityPath::root(board);
    let groove = Primitive::Box { origin: DVec3::new(90.0, -10.0, -10.0), size: DVec3::new(20.0, 70.0, 40.0) };
    h.apply(Operation::AddBody {
        target: target.clone(),
        primitive: groove,
        placement: DAffine3::IDENTITY,
        sign: Sign::Negative,
        scope: Scope::All,
    })
    .unwrap();
    assert_eq!(h.document().resolve_part(&target).unwrap().1.pieces(), 2);
}

#[test]
fn a_placed_body_keeps_its_profile_in_its_own_axes() {
    let mut h = History::new(Document::new());
    let board = add(&mut h, Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(600.0, 300.0, 18.0) });
    let target = EntityPath::root(board);
    let (part, p, _) = h.document().resolve_part(&target).unwrap();
    let blank = p.children[0].id;
    // Stood up in the part: a quarter turn about X, its profile untouched.
    let up = DAffine3::from_rotation_x(std::f64::consts::FRAC_PI_2);
    h.apply(Operation::TransformBodies { target: target.clone(), occurrences: vec![blank], transform: up, scope: Scope::All }).unwrap();
    let p = h.document().part(part).unwrap();
    assert!(!p.is_plain() && p.shape.is_some());
    let b = p.child(blank).unwrap();
    assert_eq!(kernel::profile::bounds(&p.profile_of(b).unwrap().profile).unwrap().1, glam::DVec2::new(600.0, 300.0));
    let (lo, hi) = part_bounds(h.document(), &target);
    assert!(close(hi - lo, DVec3::new(600.0, 18.0, 300.0)), "{lo} {hi}");

    // Stretched along the part's Z: along the body's Y, in its plane — the profile follows.
    h.apply(stretch(h.document(), &target, DVec3::Z, vec![150.0], vec![0.0, 100.0], Scope::All)).unwrap();
    let p = h.document().part(part).unwrap();
    let b = p.child(blank).unwrap();
    assert_eq!(kernel::profile::bounds(&p.profile_of(b).unwrap().profile).unwrap().1, glam::DVec2::new(600.0, 400.0));
    let (lo, hi) = part_bounds(h.document(), &target);
    assert!((hi.z - lo.z - 400.0).abs() < 1e-6, "{lo} {hi}");

    // Its profile set again, in its own axes: the part stays stood up.
    let square = kernel::profile::polygon(&[(0.0, 0.0), (50.0, 0.0), (50.0, 50.0), (0.0, 50.0)].map(|(x, y)| glam::DVec2::new(x, y)));
    let profile = BodyProfile::extruded(square, 0.0, 10.0);
    h.apply(Operation::SetProfile { target: target.clone(), occurrence: blank, profile, scope: Scope::All }).unwrap();
    let (lo, hi) = part_bounds(h.document(), &target);
    assert!(close(hi - lo, DVec3::new(50.0, 10.0, 50.0)), "{lo} {hi}");
}

#[test]
fn a_union_brings_the_tool_as_a_composition() {
    let mut h = History::new(Document::new());
    let (target, part, _) = drilled_board(&mut h);
    // A second drilled board, crossing the first's end, turned a quarter.
    let other = add(&mut h, Primitive::Box { origin: DVec3::new(180.0, -100.0, 0.0), size: DVec3::new(20.0, 250.0, 18.0) });
    let drill = add(&mut h, Primitive::Cylinder { origin: DVec3::new(190.0, -80.0, -5.0), radius: 3.0, height: 30.0 });
    h.apply(Operation::boolean(EntityPath::root(other), EntityPath::root(drill), Boolean::Difference, Scope::All)).unwrap();
    h.apply(Operation::boolean(target.clone(), EntityPath::root(other), Boolean::Union, Scope::All)).unwrap();
    let p = h.document().part(part).unwrap();
    assert_eq!((p.positives().count(), p.negatives().count()), (2, 0));
    assert!(p.failed.is_empty(), "{:?}", p.failed);
    assert_eq!(p.pieces(), 1);
    // The target's bodies grouped first, its hole with them; the tool, a composition of its blank and
    // its hole, in the target's axes.
    assert_eq!(p.body_of(&p.children[0]).children().len(), 2);
    let group = p.positives().nth(1).unwrap();
    let children = p.body_of(group).children();
    assert_eq!(children.len(), 2);
    let hole = children.iter().find(|c| c.sign == Sign::Negative).unwrap();
    assert!(close((group.placement * hole.placement).translation, DVec3::new(190.0, -80.0, -5.0)));
    let (lo, hi) = part_bounds(h.document(), &target);
    assert!(close(lo, DVec3::new(0.0, -100.0, 0.0)) && close(hi, DVec3::new(200.0, 150.0, 18.0)), "{lo} {hi}");
    let back = Document::from_json(&h.document().to_json().unwrap()).unwrap();
    assert_eq!(back.part(part).unwrap(), p);
}

#[test]
fn a_union_keeps_the_target_s_machinings_off_the_tools() {
    let mut h = History::new(Document::new());
    // The board's hole runs from 5 under it: into a block set under the board.
    let (target, part, hole) = drilled_board(&mut h);
    let block = add(&mut h, Primitive::Box { origin: DVec3::new(10.0, 15.0, -30.0), size: DVec3::new(20.0, 20.0, 30.0) });
    h.apply(Operation::boolean(target.clone(), EntityPath::root(block), Boolean::Union, Scope::All)).unwrap();
    let p = h.document().part(part).unwrap();
    let whole = 200.0 * 50.0 * 18.0 - std::f64::consts::PI * 16.0 * 18.0 + 20.0 * 20.0 * 30.0;
    assert!((volume(h.document(), part) - whole).abs() < 1e-3, "{}", volume(h.document(), part));
    // The board's bodies a composition of their own, the first body; the block beside it.
    let group = &p.children[0];
    assert!(p.body_of(group).is_composition() && group.sign == Sign::Positive);
    assert!(p.body_of(group).children().iter().any(|c| c.id == hole));
    assert!(!p.body_of(&p.children[1]).is_composition());
    let named = p.body_of(group).name.clone();
    assert!(named.contains('#'), "{named}");
    // A second union: no machining at the top level now, nothing grouped again.
    let other = add(&mut h, Primitive::Box { origin: DVec3::new(100.0, 0.0, 18.0), size: DVec3::new(20.0, 20.0, 20.0) });
    h.apply(Operation::boolean(target, EntityPath::root(other), Boolean::Union, Scope::All)).unwrap();
    let p = h.document().part(part).unwrap();
    assert_eq!(p.children.len(), 3);
    assert_eq!(p.bodies.iter().filter(|d| d.is_composition()).count(), 1);
    // Undone: the board as it was, its hole at the top level.
    assert!(h.undo() && h.undo() && h.undo());
    let p = h.document().part(part).unwrap();
    assert!(p.child(hole).is_some() && p.bodies.iter().all(|d| !d.is_composition()));
}

/// A board with a block on it drilled through by a drill longer than it, down into the board,
/// the block joined to the board: its part and the occurrence.
pub(super) fn board_and_drilled_block() -> (History, Id, EntityPath) {
    let mut h = History::new(Document::new());
    let board = add(&mut h, Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(200.0, 50.0, 18.0) });
    let block = add(&mut h, Primitive::Box { origin: DVec3::new(50.0, 10.0, 18.0), size: DVec3::new(30.0, 30.0, 20.0) });
    let drill = add(&mut h, Primitive::Cylinder { origin: DVec3::new(65.0, 25.0, 5.0), radius: 4.0, height: 40.0 });
    h.apply(Operation::boolean(EntityPath::root(block), EntityPath::root(drill), Boolean::Difference, Scope::All)).unwrap();
    let target = EntityPath::root(board);
    h.apply(Operation::boolean(target.clone(), EntityPath::root(block), Boolean::Union, Scope::All)).unwrap();
    let part = h.document().resolve_part(&target).unwrap().0;
    (h, part, target)
}

pub(super) fn volume(doc: &Document, part: Id) -> f64 {
    doc.part(part).unwrap().shape().volume().unwrap()
}

#[test]
fn a_union_s_tool_machinings_cut_the_tool_only_until_ungrouped() {
    let (mut h, part, target) = board_and_drilled_block();
    let hole = |length: f64| std::f64::consts::PI * 16.0 * length;
    // The drill goes through the block (20 long in it), not into the board (13 more).
    let whole = 200.0 * 50.0 * 18.0 + 30.0 * 30.0 * 20.0;
    assert!((volume(h.document(), part) - (whole - hole(20.0))).abs() < 1e-3, "{}", volume(h.document(), part));
    // Flattened, its reach is the part's: it drills the board too.
    let group = h.document().part(part).unwrap().positives().nth(1).unwrap().id;
    let out = h.apply(Operation::UngroupBodies { target: target.clone(), occurrences: vec![group], scope: Scope::All }).unwrap();
    assert_eq!(out.body_occurrences.len(), 2);
    let p = h.document().part(part).unwrap();
    assert!(p.bodies.iter().all(|d| !d.is_composition()), "the group's definition dropped");
    assert_eq!((p.positives().count(), p.negatives().count()), (2, 1));
    assert!((volume(h.document(), part) - (whole - hole(33.0))).abs() < 1e-3, "{}", volume(h.document(), part));
    // Grouped again: the drill's reach is the composition's once more.
    let ids: Vec<Id> = out.body_occurrences.clone();
    let out = h.apply(Operation::GroupBodies { target: target.clone(), occurrences: ids, scope: Scope::All }).unwrap();
    assert_eq!(out.body_occurrences.len(), 1);
    assert!((volume(h.document(), part) - (whole - hole(20.0))).abs() < 1e-3, "{}", volume(h.document(), part));
    assert!(h.undo() && h.undo());
    assert!(h.document().part(part).unwrap().body_of(h.document().part(part).unwrap().positives().nth(1).unwrap()).is_composition());
}

#[test]
fn negatives_grouped_make_a_compound_machining() {
    let mut h = History::new(Document::new());
    let (target, part, hole) = drilled_board(&mut h);
    // A counterbore: a wider, shallow cylinder over the hole.
    let bore = Primitive::Cylinder { origin: DVec3::new(20.0, 25.0, 12.0), radius: 8.0, height: 10.0 };
    let bore = h
        .apply(Operation::AddBody {
            target: target.clone(),
            primitive: bore,
            placement: DAffine3::IDENTITY,
            sign: Sign::Negative,
            scope: Scope::All,
        })
        .unwrap()
        .body_occurrences[0];
    let before = volume(h.document(), part);
    let out = h.apply(Operation::GroupBodies { target: target.clone(), occurrences: vec![hole, bore], scope: Scope::All }).unwrap();
    let p = h.document().part(part).unwrap();
    let group = p.child(out.body_occurrences[0]).unwrap().clone();
    assert_eq!(group.sign, Sign::Negative);
    assert!(p.body_of(&group).children().iter().all(|c| c.sign == Sign::Positive));
    assert_eq!((p.positives().count(), p.negatives().count()), (1, 1));
    assert!((volume(h.document(), part) - before).abs() < 1e-6);
    // Copied along the board: one body, computed once.
    let step = DAffine3::from_translation(DVec3::X * 50.0);
    h.apply(Operation::ArrayBodies { target: target.clone(), occurrences: vec![group.id], step, count: 2, scope: Scope::All }).unwrap();
    let p = h.document().part(part).unwrap();
    assert_eq!(p.negatives().count(), 3);
    assert_eq!(p.bodies.iter().filter(|d| d.is_composition()).count(), 1);
    assert_eq!(p.copies_of(group.body), 3);
    // Made unique: a body of its own, its children too.
    let first = p.negatives().next().unwrap().id;
    h.apply(Operation::MakeBodiesUnique { target: target.clone(), occurrences: vec![first], scope: Scope::All }).unwrap();
    let p = h.document().part(part).unwrap();
    let groups: Vec<&Body> = p.bodies.iter().filter(|d| d.is_composition()).collect();
    assert_eq!(groups.len(), 2);
    let ids = |d: &Body| d.children().iter().map(|c| c.id).collect::<Vec<_>>();
    assert!(ids(groups[0]).iter().all(|id| !ids(groups[1]).contains(id)));
    let back = Document::from_json(&h.document().to_json().unwrap()).unwrap();
    assert_eq!(back.part(part).unwrap(), p);
    // Flattened: two machinings again.
    let out = h.apply(Operation::UngroupBodies { target: target.clone(), occurrences: vec![first], scope: Scope::All }).unwrap();
    assert_eq!(out.body_occurrences.len(), 2);
    assert_eq!(h.document().part(part).unwrap().negatives().count(), 4);
}

#[test]
fn a_negative_composition_sparing_material_is_not_flattened() {
    let mut h = History::new(Document::new());
    let board = add(&mut h, Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(200.0, 50.0, 18.0) });
    // A tool that spares material: a pocket with an island (a drilled block, subtracted).
    let pocket = add(&mut h, Primitive::Box { origin: DVec3::new(50.0, 10.0, 10.0), size: DVec3::new(40.0, 30.0, 20.0) });
    let island = add(&mut h, Primitive::Box { origin: DVec3::new(65.0, 20.0, 0.0), size: DVec3::new(10.0, 10.0, 40.0) });
    h.apply(Operation::boolean(EntityPath::root(pocket), EntityPath::root(island), Boolean::Difference, Scope::All)).unwrap();
    let target = EntityPath::root(board);
    h.apply(Operation::boolean(target.clone(), EntityPath::root(pocket), Boolean::Difference, Scope::All)).unwrap();
    let part = h.document().resolve_part(&target).unwrap().0;
    let p = h.document().part(part).unwrap();
    // The tool, a negative composition of its bodies: still editable.
    let group = p.negatives().next().unwrap().clone();
    assert!(p.body_of(&group).is_composition());
    assert_eq!(p.body_of(&group).children().len(), 2);
    let blank = p.positives().next().unwrap().id;
    // The pocket, 8 deep, around a 10 × 10 island left standing.
    let expected = 200.0 * 50.0 * 18.0 - (40.0 * 30.0 - 100.0) * 8.0;
    assert!((volume(h.document(), part) - expected).abs() < 1e-3, "{}", volume(h.document(), part));
    let op = Operation::UngroupBodies { target: target.clone(), occurrences: vec![group.id], scope: Scope::All };
    assert!(matches!(h.apply(op), Err(Error::Invalid(Refusal::UngroupNegative))));
    // Computed again from its bodies (a body added and deleted): the same.
    let other = h
        .apply(Operation::AddBody {
            target: target.clone(),
            primitive: cube(DVec3::new(150.0, 0.0, 18.0), 10.0),
            placement: DAffine3::IDENTITY,
            sign: Sign::Positive,
            scope: Scope::All,
        })
        .unwrap()
        .body_occurrences[0];
    h.apply(Operation::DeleteBodies { target: target.clone(), occurrences: vec![other], scope: Scope::All }).unwrap();
    assert!((volume(h.document(), part) - expected).abs() < 1e-3);
    assert!(h.document().part(part).unwrap().child(blank).is_some());
}

#[test]
fn a_stretch_goes_through_compositions() {
    let (mut h, part, target) = board_and_drilled_block();
    // Across the block (x 50..80) at x = 70: the block 30 longer, its hole (at 65) left where it
    // is; the board too, 230 long.
    let op = stretch_x(h.document(), &target, 70.0, 30.0, Scope::All);
    h.apply(op).unwrap();
    let p = h.document().part(part).unwrap();
    let group = p.positives().find(|b| p.body_of(b).is_composition()).unwrap();
    let def = p.body_of(group);
    let block = def.children().iter().find(|c| c.sign == Sign::Positive).unwrap();
    let (lo, hi) = p.solid_of(block).vertex_bounds().unwrap();
    let (lo, hi) = (block.placement.transform_point3(lo), block.placement.transform_point3(hi));
    let (lo, hi) = (group.placement.transform_point3(lo), group.placement.transform_point3(hi));
    assert!((hi.x - lo.x - 60.0).abs() < 1e-6, "{lo} {hi}");
    let hole = |length: f64| std::f64::consts::PI * 16.0 * length;
    let whole = 230.0 * 50.0 * 18.0 + 60.0 * 30.0 * 20.0;
    assert!((volume(h.document(), part) - (whole - hole(20.0))).abs() < 1e-3, "{}", volume(h.document(), part));
    let (lo, hi) = part_bounds(h.document(), &target);
    assert!((hi.x - lo.x - 230.0).abs() < 1e-6);
    let back = Document::from_json(&h.document().to_json().unwrap()).unwrap();
    assert_eq!(back.part(part).unwrap(), p);
}

/// A file of revision 8, where a part's bodies were its `defs`, its occurrences its `bodies`
/// and an occurrence's body its `def`, read through its step (docs/io/file-format.md#revisions).
#[test]
fn an_older_file_names_bodies_as_definitions() {
    let (h, part, _) = board_and_drilled_block();
    let json = h.document().to_json().unwrap();
    let mut file: serde_json::Value = serde_json::from_str(&json).unwrap();
    with_body_definitions(&mut file);
    let older = &file["document"]["components"][part.0.to_string()]["kind"]["part"];
    assert!(older["defs"].as_array().unwrap().iter().any(|d| d["composition"]["children"][0]["def"].is_u64()), "{older}");
    file["revision"] = 8.into();
    let back = Document::from_json(&file.to_string()).unwrap();
    assert_eq!(back.to_json().unwrap(), json);
}

#[test]
fn a_file_with_a_composition_holding_itself_is_refused() {
    let (h, part, _) = board_and_drilled_block();
    let p = h.document().part(part).unwrap();
    let group = p.bodies.iter().find(|d| d.is_composition()).unwrap();
    let json = h.document().to_json().unwrap();
    // A child of the composition made an occurrence of the composition itself.
    let child = group.children()[0].body;
    let mut v: serde_json::Value = serde_json::from_str(&json).unwrap();
    fn repoint(v: &mut serde_json::Value, group: u64, from: u64) {
        match v {
            serde_json::Value::Object(m) => {
                if m.get("id").and_then(|i| i.as_u64()) == Some(group)
                    && let Some(children) = m.get_mut("composition").and_then(|g| g.get_mut("children")).and_then(|c| c.as_array_mut())
                {
                    for c in children {
                        if c.get("body").and_then(|d| d.as_u64()) == Some(from) {
                            c["body"] = group.into();
                        }
                    }
                }
                m.values_mut().for_each(|x| repoint(x, group, from));
            }
            serde_json::Value::Array(a) => a.iter_mut().for_each(|x| repoint(x, group, from)),
            _ => {}
        }
    }
    repoint(&mut v, group.id.0, child.0);
    assert!(Document::from_json(&v.to_string()).is_err());
    assert!(Document::from_json(&json).is_ok());
}

#[test]
fn a_difference_keeps_a_drawn_tool_s_profile() {
    let mut h = History::new(Document::new());
    let (target, part, hole) = drilled_board(&mut h);
    let p = h.document().part(part).unwrap();
    let (b, profile) = (p.child(hole).unwrap().clone(), p.profile_of(p.child(hole).unwrap()).cloned());
    assert!(profile.is_some(), "the drill's disc");
    assert!(close(b.placement.translation, DVec3::new(20.0, 25.0, -5.0)), "{}", b.placement.translation);
    // Its profile set: the hole made larger.
    let mut disc = profile.unwrap();
    disc.profile = kernel::profile::with_radius(&disc.profile, 6.0).unwrap();
    h.apply(Operation::SetProfile { target: target.clone(), occurrence: hole, profile: disc, scope: Scope::All }).unwrap();
    let p = h.document().part(part).unwrap();
    let (lo, hi) = p.solid_of(p.child(hole).unwrap()).bounds().unwrap();
    assert!(((hi - lo).x - 12.0).abs() < 1e-6, "{lo} {hi}");
    // A machined tool is taken as its shape, no profile.
    let tool = add(&mut h, Primitive::Box { origin: DVec3::new(100.0, 10.0, -5.0), size: DVec3::new(20.0, 20.0, 30.0) });
    let small = add(&mut h, Primitive::Cylinder { origin: DVec3::new(110.0, 20.0, -10.0), radius: 2.0, height: 40.0 });
    h.apply(Operation::boolean(EntityPath::root(tool), EntityPath::root(small), Boolean::Difference, Scope::All)).unwrap();
    let out = h.apply(Operation::boolean(target, EntityPath::root(tool), Boolean::Difference, Scope::All)).unwrap();
    let _ = out;
    let p = h.document().part(part).unwrap();
    assert!(p.profile_of(p.negatives().last().unwrap()).is_none());
}

#[test]
fn copies_of_a_body_share_its_definition() {
    let mut h = History::new(Document::new());
    let (target, part, hole) = drilled_board(&mut h);
    let dx = DAffine3::from_translation(DVec3::X * 100.0);
    let copy = h
        .apply(Operation::DuplicateBodies { target: target.clone(), occurrences: vec![hole], transform: dx, scope: Scope::All })
        .unwrap()
        .body_occurrences[0];
    let p = h.document().part(part).unwrap();
    let def = p.child(hole).unwrap().body;
    assert_eq!(p.child(copy).unwrap().body, def, "a copy shares the definition");
    assert_eq!((p.bodies.len(), p.copies_of(def)), (2, 2));
    // Saved once.
    let json = h.document().to_json().unwrap();
    let back = Document::from_json(&json).unwrap();
    assert_eq!(back.part(part).unwrap().bodies.len(), 2);

    // The copy's profile set: both holes made larger.
    let width = |h: &History, id: Id| {
        let p = h.document().part(part).unwrap();
        let (lo, hi) = p.solid_of(p.child(id).unwrap()).bounds().unwrap();
        (hi - lo).x
    };
    let mut disc = p.profile_of(p.child(copy).unwrap()).cloned().unwrap();
    disc.profile = kernel::profile::with_radius(&disc.profile, 6.0).unwrap();
    h.apply(Operation::SetProfile { target: target.clone(), occurrence: copy, profile: disc.clone(), scope: Scope::All }).unwrap();
    assert!((width(&h, hole) - 12.0).abs() < 1e-6 && (width(&h, copy) - 12.0).abs() < 1e-6);

    // Made unique, the copy changes alone.
    h.apply(Operation::MakeBodiesUnique { target: target.clone(), occurrences: vec![copy], scope: Scope::All }).unwrap();
    let p = h.document().part(part).unwrap();
    assert_ne!(p.child(copy).unwrap().body, p.child(hole).unwrap().body);
    disc.profile = kernel::profile::with_radius(&disc.profile, 3.0).unwrap();
    h.apply(Operation::SetProfile { target: target.clone(), occurrence: copy, profile: disc, scope: Scope::All }).unwrap();
    assert!((width(&h, hole) - 12.0).abs() < 1e-6 && (width(&h, copy) - 6.0).abs() < 1e-6);
    // Erased, its body goes with it.
    h.apply(Operation::DeleteBodies { target: target.clone(), occurrences: vec![copy], scope: Scope::All }).unwrap();
    assert_eq!(h.document().part(part).unwrap().bodies.len(), 2);
}

#[test]
fn bodies_pasted_share_their_definition_in_their_part_only() {
    let mut h = History::new(Document::new());
    let (target, part, hole) = drilled_board(&mut h);
    let fragment = Arc::new(h.document().bodies_fragment(&target, &[hole]).unwrap());
    let paste = |target: &EntityPath| Operation::PasteBodies {
        target: target.clone(),
        fragment: fragment.clone(),
        transform: DAffine3::from_translation(DVec3::X * 50.0),
        scope: Scope::All,
    };
    let pasted = h.apply(paste(&target)).unwrap().body_occurrences[0];
    let p = h.document().part(part).unwrap();
    assert_eq!(p.child(pasted).unwrap().body, p.child(hole).unwrap().body, "pasted in its part: a copy");
    let other = add(&mut h, Primitive::Box { origin: DVec3::new(0.0, 100.0, 0.0), size: DVec3::new(200.0, 50.0, 18.0) });
    let other = EntityPath::root(other);
    let there = h.apply(paste(&other)).unwrap().body_occurrences[0];
    let (_, q, _) = h.document().resolve_part(&other).unwrap();
    let def = q.child(there).unwrap().body;
    assert!(q.body(def).is_some() && h.document().part(part).unwrap().body(def).is_none(), "elsewhere: a definition of its own");
}

#[test]
fn copies_of_a_body_stretched_alike_or_not() {
    let mut h = History::new(Document::new());
    let (target, part, hole) = drilled_board(&mut h);
    let dx = DAffine3::from_translation(DVec3::X * 100.0);
    let copy = h
        .apply(Operation::DuplicateBodies { target: target.clone(), occurrences: vec![hole], transform: dx, scope: Scope::All })
        .unwrap()
        .body_occurrences[0];
    let height = |h: &History, id: Id| {
        let p = h.document().part(part).unwrap();
        let (lo, hi) = p.solid_of(p.child(id).unwrap()).bounds().unwrap();
        (hi - lo).z
    };
    let stretch = |bodies: Vec<Id>, axis: DVec3, cut: f64| Operation::StretchBodies {
        target: target.clone(),
        occurrences: bodies,
        frame: DAffine3::IDENTITY,
        axis,
        cuts: vec![cut],
        moves: vec![0.0, 5.0],
        scope: Scope::All,
    };
    // One of them stretched along Z: the other, its copy, shows it too.
    h.apply(stretch(vec![hole], DVec3::Z, 10.0)).unwrap();
    let p = h.document().part(part).unwrap();
    assert_eq!(p.child(hole).unwrap().body, p.child(copy).unwrap().body);
    assert!((height(&h, hole) - 35.0).abs() < 1e-6 && (height(&h, copy) - 35.0).abs() < 1e-6);
    // Both, alike: still one body.
    h.apply(stretch(vec![hole, copy], DVec3::Z, 10.0)).unwrap();
    let p = h.document().part(part).unwrap();
    assert_eq!((p.bodies.len(), p.child(hole).unwrap().body), (2, p.child(copy).unwrap().body));
    assert!((height(&h, copy) - 40.0).abs() < 1e-6);
    // The copy raised, a cutter across it only: the hole keeps the shape (moved), the copy goes
    // to a body of its own.
    let up = DAffine3::from_translation(DVec3::Z * 100.0);
    h.apply(Operation::TransformBodies { target: target.clone(), occurrences: vec![copy], transform: up, scope: Scope::All }).unwrap();
    h.apply(stretch(vec![hole, copy], DVec3::Z, 110.0)).unwrap();
    let p = h.document().part(part).unwrap();
    assert_ne!(p.child(hole).unwrap().body, p.child(copy).unwrap().body);
    assert_eq!(p.bodies.len(), 3);
    assert!((height(&h, hole) - 40.0).abs() < 1e-6 && (height(&h, copy) - 45.0).abs() < 1e-6);
}

#[test]
fn a_union_s_bodies_share_their_copied_definitions() {
    let mut h = History::new(Document::new());
    let (_, _, hole) = drilled_board(&mut h);
    let _ = hole;
    let (tool_path, tool_part, tool_hole) = drilled_board(&mut h);
    let dx = DAffine3::from_translation(DVec3::X * 100.0);
    h.apply(Operation::DuplicateBodies { target: tool_path.clone(), occurrences: vec![tool_hole], transform: dx, scope: Scope::All })
        .unwrap();
    let target = add(&mut h, Primitive::Box { origin: DVec3::new(0.0, 100.0, 0.0), size: DVec3::new(50.0, 50.0, 18.0) });
    let target = EntityPath::root(target);
    h.apply(Operation::boolean(target.clone(), tool_path, Boolean::Union, Scope::All)).unwrap();
    let (_, p, _) = h.document().resolve_part(&target).unwrap();
    // In the tool's composition.
    let group = p.positives().find(|b| p.body_of(b).is_composition()).unwrap();
    let holes: Vec<&BodyOccurrence> = p.body_of(group).children().iter().filter(|c| c.sign == Sign::Negative).collect();
    assert_eq!(holes.len(), 2);
    assert_eq!(holes[0].body, holes[1].body, "still copies of one definition");
    let source = h.document().part(tool_part).ok();
    assert!(source.is_none_or(|s| s.body(holes[0].body).is_none()), "a definition of the target's own");
}

#[test]
fn bodies_are_stretched_alone_in_their_axes() {
    let mut h = History::new(Document::new());
    let board = add(&mut h, Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(400.0, 200.0, 18.0) });
    let target = EntityPath::root(board);
    // A block on it, turned a quarter about Z: its own X along the part's Y.
    let turn = DAffine3::from_translation(DVec3::new(300.0, 50.0, 18.0)) * DAffine3::from_rotation_z(std::f64::consts::FRAC_PI_2);
    let block = Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(100.0, 40.0, 30.0) };
    let out = h
        .apply(Operation::AddBody { target: target.clone(), primitive: block, placement: turn, sign: Sign::Positive, scope: Scope::All })
        .unwrap();
    let block = out.body_occurrences[0];
    let (part, p, _) = h.document().resolve_part(&target).unwrap();
    let board_body = p.positives().next().unwrap().clone();
    let placement = p.child(block).unwrap().placement;
    // Along its own X (frame: its placement), a cutter at 50 moving what lies beyond by 60.
    let op = Operation::StretchBodies {
        target: target.clone(),
        occurrences: vec![block],
        frame: placement,
        axis: DVec3::X,
        cuts: vec![50.0],
        moves: vec![0.0, 60.0],
        scope: Scope::All,
    };
    h.apply(op).unwrap();
    let p = h.document().part(part).unwrap();
    let b = p.child(block).unwrap();
    assert_eq!(kernel::profile::bounds(&p.profile_of(b).unwrap().profile).unwrap().1, glam::DVec2::new(160.0, 40.0));
    assert_eq!(p.positives().next().unwrap(), &board_body, "the board untouched");
    let (lo, hi) = part_bounds(h.document(), &target);
    assert!((hi.y - lo.y - 210.0).abs() < 1e-6 && (hi.z - 48.0).abs() < 1e-6, "{lo} {hi}");
    // A body wholly beyond the cutter is only moved.
    let p = h.document().part(part).unwrap();
    let at = p.child(block).unwrap().placement;
    h.apply(Operation::StretchBodies {
        target,
        occurrences: vec![block],
        frame: DAffine3::IDENTITY,
        axis: DVec3::X,
        cuts: vec![10.0],
        moves: vec![0.0, 5.0],
        scope: Scope::All,
    })
    .unwrap();
    let b = h.document().part(part).unwrap().child(block).unwrap().clone();
    assert!(close(b.placement.translation, at.translation + DVec3::X * 5.0), "{}", b.placement.translation);
}

// ---- test helpers over bodies ------------------------------------------------------------

#[test]
fn copies_put_down_each_placement_and_move_the_sources() {
    let mut h = History::new(Document::new());
    let a = add(&mut h, cube(DVec3::ZERO, 10.0));
    let root = h.document().root();
    let part = occ(h.document(), &EntityPath::root(a)).component;
    let line = GuideShape::Line { origin: DVec3::new(0.0, 5.0, 0.0), dir: DVec3::X };
    let g = h.apply(Operation::AddGuide { component: root, shape: line }).unwrap().guide.unwrap();
    let at = |x: f64, y: f64| DAffine3::from_translation(DVec3::new(x, y, 0.0));

    // A grid of 2 × 2 less the source, and a mirrored copy: no kernel, the same part.
    let mirror = DAffine3::from_translation(DVec3::X * 100.0) * DAffine3::from_scale(DVec3::new(-1.0, 1.0, 1.0));
    let placements = vec![at(20.0, 0.0), at(0.0, 30.0), at(20.0, 30.0), mirror];
    let op = Operation::Copies { context: root, entities: vec![a, g], moved: DAffine3::IDENTITY, placements: placements.clone() };
    assert!(matches!(h.document().prepare(&op).unwrap(), Prepared::Done(_)));
    assert_eq!(op.label(), t!("operation.copies"));
    let out = h.apply(op).unwrap();
    assert_eq!(out.created.len(), 8, "4 occurrences, 4 guides");
    assert_eq!(h.document().occurrence_count(part), 5);
    assert_eq!(h.document().components().count(), 1);
    for (id, t) in out.created[..4].iter().zip(&placements) {
        assert!(occ(h.document(), &EntityPath::root(*id)).transform.abs_diff_eq(*t, 1e-12));
    }
    assert!(occ(h.document(), &EntityPath::root(out.created[3])).transform.matrix3.determinant() < 0.0, "mirrored");
    let guides = h.document().component(root).unwrap().guides.clone();
    assert_eq!(guides.len(), 5);
    assert_eq!(guides[3].shape, GuideShape::Line { origin: DVec3::new(20.0, 35.0, 0.0), dir: DVec3::X });
    assert!(occ(h.document(), &EntityPath::root(a)).transform.abs_diff_eq(DAffine3::IDENTITY, 1e-12), "the source stays");

    // Distribute: the source moved to the first slot, the copies placed from where it was.
    let op = Operation::Copies { context: root, entities: vec![a, g], moved: at(0.0, 100.0), placements: vec![at(0.0, 200.0)] };
    assert_eq!(op.label(), t!("operation.distribute"));
    let out = h.apply(op).unwrap();
    assert!(close(occ(h.document(), &EntityPath::root(a)).transform.translation, DVec3::new(0.0, 100.0, 0.0)));
    assert!(close(occ(h.document(), &EntityPath::root(out.created[0])).transform.translation, DVec3::new(0.0, 200.0, 0.0)));
    let guides = h.document().component(root).unwrap().guides.clone();
    assert_eq!(guides.iter().find(|x| x.id == g).unwrap().shape, GuideShape::Line { origin: DVec3::new(0.0, 105.0, 0.0), dir: DVec3::X });
    assert_eq!(guides.last().unwrap().shape, GuideShape::Line { origin: DVec3::new(0.0, 205.0, 0.0), dir: DVec3::X });
    // A move alone (one piece distributed) is fine.
    h.apply(Operation::Copies { context: root, entities: vec![a], moved: at(5.0, 0.0), placements: vec![] }).unwrap();

    // Refused: nothing to do, too many copies, a scale.
    let copies = |moved: DAffine3, placements: Vec<DAffine3>| Operation::Copies { context: root, entities: vec![a], moved, placements };
    assert!(h.apply(copies(DAffine3::IDENTITY, vec![])).is_err());
    assert!(h.apply(copies(DAffine3::IDENTITY, vec![at(1.0, 0.0); MAX_ARRAY as usize + 1])).is_err());
    assert!(h.apply(copies(DAffine3::IDENTITY, vec![DAffine3::from_scale(DVec3::splat(2.0))])).is_err());
    assert!(h.apply(copies(DAffine3::from_scale(DVec3::splat(2.0)), vec![at(1.0, 0.0)])).is_err());
}

#[test]
fn copies_keep_an_identity_move_out_of_the_file() {
    let op = Operation::Copies { context: Id(1), entities: vec![Id(2)], moved: DAffine3::IDENTITY, placements: vec![DAffine3::IDENTITY] };
    let json = serde_json::to_string(&op).unwrap();
    assert!(!json.contains("moved"), "{json}");
    assert_eq!(serde_json::from_str::<Operation>(&json).unwrap(), op);
}

#[test]
fn bodies_are_copied_along_placements_sharing_their_definition() {
    let mut h = History::new(Document::new());
    let (target, part, hole) = drilled_board(&mut h);
    let dx = |x: f64| DAffine3::from_translation(DVec3::X * x);

    // Copies only: cut from the shape as it is.
    let op = Operation::CopyBodies {
        target: target.clone(),
        occurrences: vec![hole],
        moved: DAffine3::IDENTITY,
        placements: vec![dx(40.0), dx(80.0)],
        scope: Scope::All,
    };
    let Prepared::Kernel(job, _) = h.document().prepare(&op).unwrap() else { panic!("needs the kernel") };
    assert!(matches!(&job.tasks[..], [kernel::Task::Recipe { negatives: tools, .. }] if tools.len() == 2), "{:?}", job.tasks);
    let created = h.apply(op).unwrap().machinings();
    let p = h.document().part(part).unwrap();
    assert_eq!(p.machinings().len(), 3);
    assert!(close(p.machining(created[1]).unwrap().placement.translation, DVec3::new(100.0, 25.0, -5.0)));
    assert!(created.iter().all(|c| p.child(*c).unwrap().body == p.child(hole).unwrap().body), "one definition");

    // Distributed: the source moved too, the part computed again from its bodies.
    let op = Operation::CopyBodies {
        target: target.clone(),
        occurrences: vec![hole],
        moved: dx(10.0),
        placements: vec![dx(150.0)],
        scope: Scope::All,
    };
    let Prepared::Kernel(job, _) = h.document().prepare(&op).unwrap() else { panic!("needs the kernel") };
    assert!(matches!(&job.tasks[..], [kernel::Task::Recipe { negatives: tools, .. }] if tools.len() == 4), "{:?}", job.tasks);
    let created = h.apply(op).unwrap().machinings();
    let p = h.document().part(part).unwrap();
    assert!(close(p.machining(hole).unwrap().placement.translation, DVec3::new(30.0, 25.0, -5.0)));
    assert!(close(p.machining(created[0]).unwrap().placement.translation, DVec3::new(170.0, 25.0, -5.0)));
    assert!(p.failed.is_empty());
}

/// Two occurrences of one body side by side, each widened by a cutter of its own: one
/// deformation, the second's shifted by the first's widening — one change of the body,
/// both occurrences taking it (docs/model/bodies.md, the stretch's key).
#[test]
fn bodies_side_by_side_widened_alike_by_two_cutters_share_one_change() {
    let mut h = History::new(Document::new());
    let root = h.document().root();
    let p = Primitive::Box { origin: DVec3::new(-50.0, -25.0, -10.0), size: DVec3::new(100.0, 50.0, 20.0) };
    let o =
        h.apply(Operation::AddPrimitive { context: root, primitive: p, placement: DAffine3::IDENTITY, material: None }).unwrap().created[0];
    let target = EntityPath::root(o);
    let (_, part, _) = h.document().resolve_part(&target).unwrap();
    let body = part.children[0].id;
    h.apply(Operation::CopyBodies {
        target: target.clone(),
        occurrences: vec![body],
        moved: DAffine3::IDENTITY,
        placements: vec![DAffine3::from_translation(DVec3::new(200.0, 0.0, 0.0))],
        scope: Scope::All,
    })
    .unwrap();
    let (_, part, _) = h.document().resolve_part(&target).unwrap();
    assert_eq!(part.children[0].body, part.children[1].body, "one definition");
    // A cutter through each, each widening it by 50: the second also pushed 50 by the first.
    // In the part's axes (at the box's corner) the bodies span 0..100 and 200..300.
    let s = skraft_kernel::Stretch::new(DVec3::X, vec![50.0, 250.0], vec![0.0, 50.0, 100.0]).unwrap();
    let changes = part.body_stretch(None, &s).changes;
    assert_eq!(changes.len(), 1, "one change: {changes:?}");
    assert_eq!(changes[0].bodies.len(), 2);
    // Made: one body still, 150 long, the second shifted by the first's widening.
    let ids: Vec<Id> = part.children.iter().map(|b| b.id).collect();
    h.apply(Operation::StretchBodies {
        target: target.clone(),
        occurrences: ids.clone(),
        frame: DAffine3::IDENTITY,
        axis: DVec3::X,
        cuts: vec![50.0, 250.0],
        moves: vec![0.0, 50.0, 100.0],
        scope: Scope::All,
    })
    .unwrap();
    let (_, part, _) = h.document().resolve_part(&target).unwrap();
    assert_eq!(part.bodies.len(), 1, "one definition still");
    let span = |id: Id| {
        let b = part.child(id).unwrap();
        let (lo, hi) = part.body_of(b).solid.vertex_bounds().unwrap();
        (b.placement.transform_point3(lo).x, b.placement.transform_point3(hi).x)
    };
    let (a, b) = (span(ids[0]), span(ids[1]));
    assert!((a.0 - 0.0).abs() < 1e-6 && (a.1 - 150.0).abs() < 1e-6, "{a:?}");
    assert!((b.0 - 250.0).abs() < 1e-6 && (b.1 - 400.0).abs() < 1e-6, "{b:?}");
    let (lo, hi) = part_bounds(h.document(), &target);
    assert!((hi.x - lo.x - 400.0).abs() < 1e-6, "{lo} {hi}");
    assert!((part.shape().volume().unwrap() - 2.0 * 150.0 * 50.0 * 20.0).abs() < 1e-3);
}

/// Two occurrences of one body, one turned half round, stretched symmetrically: one change of
/// the body, both occurrences taking it (docs/model/bodies.md, the stretch's key).
#[test]
fn bodies_turned_half_round_stretched_alike_share_one_change() {
    let mut h = History::new(Document::new());
    let root = h.document().root();
    let p = Primitive::Box { origin: DVec3::new(-50.0, -25.0, -10.0), size: DVec3::new(100.0, 50.0, 20.0) };
    let o =
        h.apply(Operation::AddPrimitive { context: root, primitive: p, placement: DAffine3::IDENTITY, material: None }).unwrap().created[0];
    let target = EntityPath::root(o);
    let (_, part, _) = h.document().resolve_part(&target).unwrap();
    let body = part.children[0].id;
    let turned = DAffine3::from_rotation_z(std::f64::consts::PI);
    h.apply(Operation::CopyBodies {
        target: target.clone(),
        occurrences: vec![body],
        moved: DAffine3::IDENTITY,
        placements: vec![turned],
        scope: Scope::All,
    })
    .unwrap();
    let (_, part, _) = h.document().resolve_part(&target).unwrap();
    assert_eq!(part.children.len(), 2);
    assert_eq!(part.children[0].body, part.children[1].body, "one definition");
    let s = skraft_kernel::Stretch::new(DVec3::X, vec![-25.0, 25.0], vec![-10.0, 0.0, 10.0]).unwrap();
    let changes = part.body_stretch(None, &s).changes;
    assert_eq!(changes.len(), 1, "one change");
    assert_eq!(changes[0].bodies.len(), 2);
}
