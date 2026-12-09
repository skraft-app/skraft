//! Generators (docs/decisions/0078-generators-parts-made-from-a-source.md): « Trancher » makes
//! parts of the slabs of a part, which follow it.

use glam::{DAffine3, DVec3};
use skraft_kernel::Bound;

use crate::*;

const LENGTH: f64 = 1000.0;
const SECTION: f64 = 200.0 * 20.0;

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-3
}

/// A board 1000 × 200 × 20 drawn at the origin: its occurrence.
fn board(h: &mut History) -> Id {
    let root = h.document().root();
    let primitive = Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(LENGTH, 200.0, 20.0) };
    h.apply(Operation::AddPrimitive { context: root, primitive, placement: DAffine3::IDENTITY, material: None }).unwrap().created[0]
}

/// The planes across the board's length.
fn along_x(cuts: Vec<Bound>, dropped: Vec<u32>) -> Slice {
    Slice { frame: frame_across(DVec3::ZERO, DVec3::X), cuts, dropped }
}

fn slice(h: &mut History, occurrence: Id, slice: Slice, scope: Scope) -> Result<Outcome> {
    h.apply(Operation::Generate { targets: vec![(EntityPath::root(occurrence), GeneratorKind::Slice(slice))], scope })
}

/// The module the occurrence `occurrence` of the model now places, and its generator.
fn sliced(h: &History, occurrence: Id) -> (Id, Generator) {
    let d = h.document();
    let module = d.resolve(&EntityPath::root(occurrence)).unwrap().component;
    (module, d.module(module).unwrap().generators()[0].clone())
}

fn volume(h: &History, part: Id) -> f64 {
    h.document().part(part).unwrap().shape().volume().unwrap()
}

fn lengths(h: &History, g: &Generator) -> Vec<f64> {
    g.outputs.iter().map(|o| volume(h, o.part) / SECTION).collect()
}

fn refused(r: Result<Outcome>, why: Refusal) {
    match r {
        Err(Error::Invalid(w)) => assert_eq!(w, why),
        other => panic!("expected {why:?}, got {other:?}"),
    }
}

/// A part added to the source of `module` (by the model's occurrence `occurrence`), making it
/// `more` longer.
fn lengthen(h: &mut History, occurrence: Id, more: f64) {
    let source = h.document().module(sliced(h, occurrence).0).unwrap().occurrences()[0].id;
    let target = EntityPath::new(vec![occurrence], source);
    let primitive = Primitive::Box { origin: DVec3::new(LENGTH, 0.0, 0.0), size: DVec3::new(more, 200.0, 20.0) };
    h.apply(Operation::AddBody { target, primitive, placement: DAffine3::IDENTITY, sign: Sign::Positive, scope: Scope::All }).unwrap();
}

#[test]
fn a_part_sliced_becomes_a_module_of_its_source_and_its_slabs() {
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    let part = h.document().resolve(&EntityPath::root(o)).unwrap().component;
    let name = h.document().component(part).unwrap().name.clone();
    slice(&mut h, o, along_x(vec![Bound::At(300.0)], vec![]), Scope::This).unwrap();
    let (module, g) = sliced(&h, o);
    let d = h.document();
    // The module named after what it is; the part, hidden in it, its source, keeps its name.
    assert_eq!(d.component(module).unwrap().name, "Tranchage#1");
    assert!(!d.component(module).unwrap().named);
    assert_eq!(g.source, part);
    assert!(d.is_generator_source(part));
    assert_eq!(d.component(part).unwrap().name, name);
    let occurrences = d.module(module).unwrap().occurrences();
    assert!(occurrences[0].hidden && occurrences[0].component == part);
    assert_eq!(occurrences.len(), 3);
    // Two slabs, numbered after the part (automatic, as its name).
    assert_eq!(g.outputs.iter().map(|o| o.key).collect::<Vec<_>>(), [0, 1]);
    let lengths = lengths(&h, &g);
    assert!(close(lengths[0], 300.0) && close(lengths[1], 700.0), "{lengths:?}");
    let names: Vec<String> = g.outputs.iter().map(|o| d.component(o.part).unwrap().name.clone()).collect();
    assert_eq!(names, [format!("{}#2", name_base(&name)), format!("{}#3", name_base(&name))]);
    assert!(g.outputs.iter().all(|o| !d.component(o.part).unwrap().named));
    assert_eq!(d.generator_of(g.outputs[1].part).map(|(_, o)| o.key), Some(1));
    // A part named: its slabs too, from #1.
    let o2 = board(&mut h);
    let part2 = h.document().resolve(&EntityPath::root(o2)).unwrap().component;
    h.apply(Operation::RenameComponent { component: part2, name: "Plateau".into() }).unwrap();
    slice(&mut h, o2, along_x(vec![Bound::At(300.0)], vec![]), Scope::This).unwrap();
    let d = h.document();
    let g2 = sliced(&h, o2).1;
    let names: Vec<String> = g2.outputs.iter().map(|o| d.component(o.part).unwrap().name.clone()).collect();
    assert_eq!(names, ["Plateau#1", "Plateau#2"]);
    assert_eq!(d.component(sliced(&h, o2).0).unwrap().name, "Tranchage#2");
}

#[test]
fn shares_of_the_extent_follow_the_source() {
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    let half = Bound::Extent { fraction: 0.5, offset: 0.0 };
    let fixed = Bound::At(300.0);
    slice(&mut h, o, along_x(vec![half], vec![]), Scope::This).unwrap();
    let o2 = board(&mut h);
    slice(&mut h, o2, along_x(vec![fixed], vec![]), Scope::This).unwrap();
    lengthen(&mut h, o, 400.0);
    lengthen(&mut h, o2, 400.0);
    // Halves stay halves; a fixed plane stays where it was.
    let halves = lengths(&h, &sliced(&h, o).1);
    assert!(close(halves[0], 700.0) && close(halves[1], 700.0), "{halves:?}");
    let fixed = lengths(&h, &sliced(&h, o2).1);
    assert!(close(fixed[0], 300.0) && close(fixed[1], 1100.0), "{fixed:?}");
    // One step of undo: the slabs as they were.
    h.undo();
    let fixed = lengths(&h, &sliced(&h, o2).1);
    assert!(close(fixed[1], 700.0), "{fixed:?}");
}

#[test]
fn a_cut_keeps_the_slabs_not_dropped() {
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    slice(&mut h, o, along_x(vec![Bound::At(250.0)], vec![1]), Scope::This).unwrap();
    let g = sliced(&h, o).1;
    assert_eq!(g.outputs.len(), 1);
    assert!(close(lengths(&h, &g)[0], 250.0));
    let other = board(&mut h);
    refused(slice(&mut h, other, along_x(vec![Bound::At(250.0)], vec![0, 1]), Scope::This), Refusal::BadGenerator);
    refused(slice(&mut h, other, along_x(vec![], vec![]), Scope::This), Refusal::BadGenerator);
}

#[test]
fn a_slab_with_no_material_is_an_empty_part() {
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    slice(&mut h, o, along_x(vec![Bound::At(1200.0)], vec![]), Scope::This).unwrap();
    let g = sliced(&h, o).1;
    assert!(close(volume(&h, g.outputs[0].part) / SECTION, LENGTH));
    assert!(h.document().part(g.outputs[1].part).unwrap().shape().is_empty());
}

#[test]
fn every_occurrence_of_the_part_becomes_the_module() {
    let mut h = History::new(Document::new());
    let a = board(&mut h);
    let root = h.document().root();
    let b = h
        .apply(Operation::Duplicate { context: root, entities: vec![a], transform: DAffine3::from_translation(DVec3::Y * 500.0) })
        .unwrap()
        .created[0];
    slice(&mut h, a, along_x(vec![Bound::At(300.0)], vec![]), Scope::All).unwrap();
    assert_eq!(sliced(&h, a).0, sliced(&h, b).0);
    // Only the one: the other keeps the part.
    let mut h = History::new(Document::new());
    let a = board(&mut h);
    let b = h
        .apply(Operation::Duplicate { context: root, entities: vec![a], transform: DAffine3::from_translation(DVec3::Y * 500.0) })
        .unwrap()
        .created[0];
    slice(&mut h, a, along_x(vec![Bound::At(300.0)], vec![]), Scope::This).unwrap();
    let d = h.document();
    assert!(d.part(d.resolve(&EntityPath::root(b)).unwrap().component).is_ok());
}

#[test]
fn a_generated_body_is_not_edited_but_what_is_added_to_its_part_stays() {
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    slice(&mut h, o, along_x(vec![Bound::At(500.0)], vec![]), Scope::This).unwrap();
    let (module, g) = sliced(&h, o);
    let piece = g.outputs[0];
    let occurrence = h.document().module(module).unwrap().occurrences()[1].id;
    let target = EntityPath::new(vec![o], occurrence);
    let body = h.document().part(piece.part).unwrap().bodies[0].id;
    let moved = DAffine3::from_translation(DVec3::Z * 10.0);
    refused(
        h.apply(Operation::TransformBodies { target: target.clone(), bodies: vec![body], transform: moved, scope: Scope::All }),
        Refusal::GeneratedBody,
    );
    refused(h.apply(Operation::DeleteBodies { target: target.clone(), bodies: vec![body], scope: Scope::All }), Refusal::GeneratedBody);
    // A hole drilled in the piece stays through a change of the source.
    let primitive = Primitive::Box { origin: DVec3::new(100.0, 50.0, 0.0), size: DVec3::new(10.0, 10.0, 20.0) };
    h.apply(Operation::AddBody { target, primitive, placement: DAffine3::IDENTITY, sign: Sign::Negative, scope: Scope::All }).unwrap();
    assert!(close(volume(&h, piece.part), 500.0 * SECTION - 2000.0));
    let source = h.document().module(module).unwrap().occurrences()[0].id;
    let primitive = Primitive::Box { origin: DVec3::new(0.0, 0.0, 20.0), size: DVec3::new(LENGTH, 200.0, 5.0) };
    let target = EntityPath::new(vec![o], source);
    h.apply(Operation::AddBody { target, primitive, placement: DAffine3::IDENTITY, sign: Sign::Positive, scope: Scope::All }).unwrap();
    assert!(close(volume(&h, piece.part), 500.0 * 200.0 * 25.0 - 2000.0), "{}", volume(&h, piece.part));
}

#[test]
fn a_part_detached_keeps_its_shape() {
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    slice(&mut h, o, along_x(vec![Bound::Extent { fraction: 0.5, offset: 0.0 }], vec![]), Scope::This).unwrap();
    let g = sliced(&h, o).1;
    h.apply(Operation::Detach { parts: vec![g.outputs[0].part] }).unwrap();
    assert_eq!(sliced(&h, o).1.outputs.len(), 1);
    assert!(h.document().generator_of(g.outputs[0].part).is_none());
    refused(h.apply(Operation::Detach { parts: vec![g.outputs[0].part] }), Refusal::NotGenerated);
    lengthen(&mut h, o, 400.0);
    assert!(close(volume(&h, g.outputs[0].part) / SECTION, 500.0));
    assert!(close(volume(&h, g.outputs[1].part) / SECTION, 700.0));
}

#[test]
fn generators_chain() {
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    slice(&mut h, o, along_x(vec![Bound::Extent { fraction: 0.5, offset: 0.0 }], vec![]), Scope::This).unwrap();
    let (module, g) = sliced(&h, o);
    // The first half sliced again across its width.
    let half = h.document().module(module).unwrap().occurrences()[1].id;
    let across = Slice { frame: frame_across(DVec3::ZERO, DVec3::Y), cuts: vec![Bound::At(50.0)], dropped: vec![] };
    h.apply(Operation::Generate { targets: vec![(EntityPath::new(vec![o], half), GeneratorKind::Slice(across))], scope: Scope::This })
        .unwrap();
    let inner = h.document().generators().find(|(_, x)| x.source == g.outputs[0].part).unwrap().1.clone();
    let area = |h: &History, part: Id| volume(h, part) / 20.0;
    assert!(close(area(&h, inner.outputs[0].part), 500.0 * 50.0));
    // The board made longer: its halves, then the strips of the first one, follow.
    lengthen(&mut h, o, 400.0);
    assert!(close(area(&h, inner.outputs[0].part), 700.0 * 50.0), "{}", area(&h, inner.outputs[0].part));
    assert!(close(area(&h, inner.outputs[1].part), 700.0 * 150.0));
}

#[test]
fn a_file_keeps_its_generators() {
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    slice(&mut h, o, along_x(vec![Bound::Extent { fraction: 0.5, offset: 0.0 }], vec![]), Scope::This).unwrap();
    let d = Document::from_file(&h.document().to_file().unwrap()).unwrap();
    assert_eq!(d.generators().count(), 1);
    let mut h = History::new(d);
    lengthen(&mut h, o, 400.0);
    let halves = lengths(&h, &sliced(&h, o).1);
    assert!(close(halves[0], 700.0) && close(halves[1], 700.0), "{halves:?}");
}

#[test]
fn a_part_made_is_not_stretched() {
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    slice(&mut h, o, along_x(vec![Bound::At(300.0)], vec![]), Scope::This).unwrap();
    let (module, _) = sliced(&h, o);
    let root = h.document().root();
    let stretch = |context: Vec<Id>, occurrences: Vec<Id>| Operation::Stretch {
        context,
        occurrences,
        frame: DAffine3::IDENTITY,
        axis: DVec3::X,
        cuts: vec![100.0],
        moves: vec![0.0, 50.0],
        scope: Scope::All,
        cutters: None,
    };
    // The module holding the slabs, a slab: refused.
    refused(h.apply(stretch(vec![], vec![o])), Refusal::GeneratedBody);
    let piece = h.document().module(module).unwrap().occurrences()[1].id;
    refused(h.apply(stretch(vec![o], vec![piece])), Refusal::GeneratedBody);
    // Its source: the slabs follow.
    let source = h.document().module(module).unwrap().occurrences()[0].id;
    h.apply(stretch(vec![o], vec![source])).unwrap();
    let lengths = lengths(&h, &sliced(&h, o).1);
    assert!(close(lengths[0], 300.0) && close(lengths[1], 750.0), "{lengths:?} {root:?}");
}

#[test]
fn a_part_whose_generator_is_gone_is_a_part_of_its_own() {
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    slice(&mut h, o, along_x(vec![Bound::At(300.0)], vec![]), Scope::This).unwrap();
    let (module, g) = sliced(&h, o);
    // The module ungrouped, it is unused, its generator still there: then purged, its slabs
    // keep their shape as their own.
    let root = h.document().root();
    h.apply(Operation::Ungroup { context: root, occurrence: o }).unwrap();
    assert!(h.document().generator_of(g.outputs[0].part).is_some());
    h.apply(Operation::PurgeUnused).unwrap();
    let d = h.document();
    assert!(d.module(module).is_err() && d.generators().next().is_none());
    let p = d.part(g.outputs[0].part).unwrap();
    assert!(p.defs.iter().all(|d| d.source == BodySource::Local));
}

#[test]
fn a_slab_previewed_is_taken_as_it_is() {
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    let part = h.document().resolve(&EntityPath::root(o)).unwrap().component;
    let shape = h.document().part(part).unwrap().shape().clone();
    let s = along_x(vec![Bound::At(300.0)], vec![0]);
    // The slab kept, computed as a preview would, remembered.
    let slab = std::sync::Arc::new(shape.slab(&s.frame, Bound::At(300.0), Bound::Open).unwrap());
    let display = slab.display().map_err(|e| e.to_string());
    remember_slab(&shape, &s.frame, Bound::At(300.0), Bound::Open, slab.clone(), display);
    let op = Operation::Generate { targets: vec![(EntityPath::root(o), GeneratorKind::Slice(s))], scope: Scope::This };
    let Ok(Prepared::Done(applied)) = h.document().prepare(&op) else { panic!("the kernel asked again") };
    let g = applied.document.generators().next().unwrap().1.clone();
    let made = applied.document.part(g.outputs[0].part).unwrap().shape().clone();
    assert!(std::sync::Arc::ptr_eq(&made, &slab));
    assert!(applied.displays.iter().any(|(s, _)| std::sync::Arc::ptr_eq(s, &slab)), "its display with it");
}

#[test]
fn a_slicing_changed_keeps_the_slabs_still_there() {
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    let third = |k: f64| Bound::Extent { fraction: k / 3.0, offset: 0.0 };
    slice(&mut h, o, along_x(vec![Bound::Extent { fraction: 0.5, offset: 0.0 }], vec![]), Scope::This).unwrap();
    let (module, g) = sliced(&h, o);
    let first = g.outputs[0];
    // Three slabs now: the first two keep their parts, a third is made beside them.
    let op = Operation::SetGenerator { module, generator: g.id, kind: GeneratorKind::Slice(along_x(vec![third(1.0), third(2.0)], vec![])) };
    let created = h.apply(op).unwrap().created;
    let g = sliced(&h, o).1;
    assert_eq!(g.outputs.len(), 3);
    assert_eq!(g.outputs[0], first);
    let lengths = lengths(&h, &g);
    assert!(lengths.iter().all(|l| close(*l, LENGTH / 3.0)), "{lengths:?}");
    assert_eq!(created.len(), 1);
    assert_eq!(h.document().module(module).unwrap().occurrences().len(), 4);
    // One cut, the first slab dropped: one part left, the others out of the module.
    let op = Operation::SetGenerator { module, generator: g.id, kind: GeneratorKind::Slice(along_x(vec![Bound::At(400.0)], vec![0])) };
    h.apply(op).unwrap();
    let g2 = sliced(&h, o).1;
    assert_eq!(g2.outputs.iter().map(|o| o.part).collect::<Vec<_>>(), [g.outputs[1].part]);
    assert!(close(lengths_of(&h, &g2)[0], 600.0));
    assert_eq!(h.document().module(module).unwrap().occurrences().len(), 2);
    // Undone: as it was.
    h.undo();
    assert_eq!(sliced(&h, o).1, g);
}

fn lengths_of(h: &History, g: &Generator) -> Vec<f64> {
    lengths(h, g)
}
