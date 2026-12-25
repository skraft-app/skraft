//! Generators (docs/decisions/0078-generators-parts-made-from-a-source.md): « Trancher » makes
//! parts of the slabs of a part, which follow it.

use glam::{DAffine3, DMat3, DVec3};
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
    Slice { frame: frame_across(DVec3::ZERO, DVec3::X), cuts, dropped, reuse: false }
}

fn slice(h: &mut History, occurrence: Id, slice: Slice, scope: Scope) -> Result<Outcome> {
    h.apply(Operation::Generate {
        kept: Vec::new(),
        removed: Vec::new(),
        targets: vec![(EntityPath::root(occurrence), GeneratorKind::Slice(slice))],
        scope,
    })
}

/// The module the occurrence `occurrence` of the model now places, and the generator of the
/// parts it holds.
fn sliced(h: &History, occurrence: Id) -> (Id, Generator) {
    let d = h.document();
    let module = d.resolve(&EntityPath::root(occurrence)).unwrap().component;
    // Not one chained into it (a part made cut in itself).
    let chained = |g: &Generator| d.generators().iter().any(|x| x.outputs.iter().any(|o| o.part == g.id));
    let made = d.module(module).unwrap().children().iter().filter_map(|o| d.generator_of(o.component)).map(|(g, _)| g);
    let g = made.clone().find(|g| !chained(g)).or(made.clone().next()).unwrap();
    (module, g.clone())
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

/// The path into the source of the generator the model's occurrence `occurrence` places: through
/// its first part made, by its generated body.
fn into_source(h: &History, occurrence: Id) -> EntityPath {
    let (module, g) = sliced(h, occurrence);
    let d = h.document();
    // A part made placed in the module (not one consumed by a generator chained).
    let (made, out) = g
        .outputs
        .iter()
        .find_map(|out| d.module(module).unwrap().children().iter().find(|o| o.component == out.part).map(|o| (o.id, out.clone())))
        .unwrap();
    // Its generated body, under the nodes over it.
    let p = d.part(out.part).unwrap();
    fn to(p: &Part, bodies: &[BodyOccurrence], def: Id, path: &mut Vec<Id>) -> bool {
        bodies.iter().any(|b| {
            path.push(b.id);
            let found = b.body == def || to(p, p.body_of(b).children(), def, path);
            if !found {
                path.pop();
            }
            found
        })
    }
    let mut chain = Vec::new();
    assert!(to(p, &p.children, out.body, &mut chain));
    EntityPath::new(vec![occurrence], made).in_composition(chain)
}

/// A part added to the source of the generator the model's occurrence `occurrence` places,
/// making it `more` longer.
fn lengthen(h: &mut History, occurrence: Id, more: f64) {
    let target = into_source(h, occurrence);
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
    // The module named after what it is, holding the parts made only; the part consumed, its
    // content the generator's source, its name the generator's, gone from the model.
    assert_eq!(d.component(module).unwrap().name, "Tranchage#1");
    assert!(!d.component(module).unwrap().named);
    assert_eq!(g.name, name);
    assert!(d.component(part).is_err());
    assert!(close(g.source.shape().volume().unwrap(), LENGTH * SECTION));
    assert_eq!(d.module(module).unwrap().children().len(), 2);
    // Two slabs, numbered after the part (automatic, as its name), from #1: the part consumed
    // no longer holds it.
    assert_eq!(g.outputs.iter().map(|o| o.key.clone()).collect::<Vec<_>>(), [OutputKey::Rank(0), OutputKey::Rank(1)]);
    let lengths = lengths(&h, &g);
    assert!(close(lengths[0], 300.0) && close(lengths[1], 700.0), "{lengths:?}");
    let names: Vec<String> = g.outputs.iter().map(|o| d.component(o.part).unwrap().name.clone()).collect();
    assert_eq!(names, [format!("{}#1", name_base(&name)), format!("{}#2", name_base(&name))]);
    assert!(g.outputs.iter().all(|o| !d.component(o.part).unwrap().named));
    assert_eq!(d.generator_of(g.outputs[1].part).map(|(_, o)| o.key), Some(OutputKey::Rank(1)));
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

/// A file of revision 8 holding a generator: its source a part with the names of then — its
/// bodies `defs`, its occurrences `bodies` —, its outputs' body `def` (docs/io/file-format.md#revisions).
#[test]
fn an_older_file_s_generator_reads_its_source() {
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    slice(&mut h, o, along_x(vec![Bound::At(300.0)], vec![]), Scope::This).unwrap();
    let json = h.document().to_json().unwrap();
    let mut file: serde_json::Value = serde_json::from_str(&json).unwrap();
    super::support::as_revision_8(&mut file);
    assert!(file["document"]["generators"][0]["source"]["defs"].is_array());
    assert!(file["document"]["generators"][0]["outputs"][0]["def"].is_u64());
    file["revision"] = 8.into();
    let back = Document::from_json(&file.to_string()).unwrap();
    assert_eq!(back.to_json().unwrap(), json);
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
fn a_cut_is_made_in_the_part_itself() {
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    let root = h.document().root();
    let part = h.document().resolve(&EntityPath::root(o)).unwrap().component;
    let name = h.document().component(part).unwrap().name.clone();
    slice(&mut h, o, along_x(vec![Bound::At(250.0)], vec![1]), Scope::This).unwrap();
    // No module: the part, its id and its name kept, makes itself from its source.
    let d = h.document();
    assert_eq!(d.resolve(&EntityPath::root(o)).unwrap().component, part);
    assert_eq!(d.component(part).unwrap().name, name);
    assert_eq!(d.module(root).unwrap().children().len(), 1);
    let g = d.generator_of(part).unwrap().0.clone();
    assert_eq!(g.outputs.len(), 1);
    assert!(close(lengths(&h, &g)[0], 250.0));
    assert!(Document::from_file(&d.to_file().unwrap()).is_ok());
    // The other side kept: still that part.
    h.apply(Operation::SetGenerator { generator: g.id, kind: GeneratorKind::Slice(along_x(vec![Bound::At(250.0)], vec![0])) }).unwrap();
    let g = h.document().generator_of(part).unwrap().0.clone();
    assert_eq!(g.outputs[0].part, part);
    assert!(close(lengths(&h, &g)[0], 750.0));
    let other = board(&mut h);
    refused(slice(&mut h, other, along_x(vec![Bound::At(250.0)], vec![0, 1]), Scope::This), Refusal::BadGenerator);
    refused(slice(&mut h, other, along_x(vec![], vec![]), Scope::This), Refusal::BadGenerator);
}

#[test]
fn a_cut_of_one_occurrence_leaves_the_others_whole() {
    let mut h = History::new(Document::new());
    let a = board(&mut h);
    let root = h.document().root();
    let b = h
        .apply(Operation::Duplicate { context: root, entities: vec![a], transform: DAffine3::from_translation(DVec3::Y * 500.0) })
        .unwrap()
        .created[0];
    let part = |h: &History, o: Id| h.document().resolve(&EntityPath::root(o)).unwrap().component;
    let whole = part(&h, a);
    slice(&mut h, a, along_x(vec![Bound::At(250.0)], vec![1]), Scope::This).unwrap();
    assert_ne!(part(&h, a), whole, "a part of its own");
    assert_eq!(part(&h, b), whole);
    assert!(h.document().generator_of(whole).is_none());
    assert!(close(volume(&h, part(&h, a)) / SECTION, 250.0));
    // Every occurrence: the part cut where it is, both showing it.
    slice(&mut h, b, along_x(vec![Bound::At(400.0)], vec![1]), Scope::All).unwrap();
    assert_eq!(part(&h, b), whole);
    assert!(close(volume(&h, whole) / SECTION, 400.0));
}

#[test]
fn a_slab_cut_chains_its_generators() {
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    slice(&mut h, o, along_x(vec![Bound::Extent { fraction: 0.5, offset: 0.0 }], vec![]), Scope::This).unwrap();
    let (module, first) = sliced(&h, o);
    let half = h.document().module(module).unwrap().children()[0].clone();
    let half = (half.id, half.component);
    // The first half cut across its width, in itself: its slab now made in the cut's source.
    let across = Slice { frame: frame_across(DVec3::ZERO, DVec3::Y), cuts: vec![Bound::At(50.0)], dropped: vec![1], reuse: false };
    h.apply(Operation::Generate {
        kept: Vec::new(),
        removed: Vec::new(),
        targets: vec![(EntityPath::new(vec![o], half.0), GeneratorKind::Slice(across))],
        scope: Scope::This,
    })
    .unwrap();
    let cut = h.document().generator_of(half.1).unwrap().0.clone();
    assert_ne!(cut.id, first.id);
    assert_eq!(h.document().generator(first.id).unwrap().outputs[0].part, cut.id);
    assert!(close(volume(&h, half.1) / 20.0, 500.0 * 50.0));
    // The board made longer: its half, then the strip cut from it, follow.
    lengthen(&mut h, o, 400.0);
    assert!(close(volume(&h, half.1) / 20.0, 700.0 * 50.0));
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
    let piece = g.outputs[0].clone();
    let occurrence = h.document().module(module).unwrap().children()[0].id;
    let target = EntityPath::new(vec![o], occurrence);
    let body = h.document().part(piece.part).unwrap().children[0].id;
    let moved = DAffine3::from_translation(DVec3::Z * 10.0);
    refused(
        h.apply(Operation::TransformBodies { target: target.clone(), occurrences: vec![body], transform: moved, scope: Scope::All }),
        Refusal::GeneratedBody,
    );
    refused(
        h.apply(Operation::DeleteBodies { target: target.clone(), occurrences: vec![body], scope: Scope::All }),
        Refusal::GeneratedBody,
    );
    // A hole drilled in the piece stays through a change of the source.
    let primitive = Primitive::Box { origin: DVec3::new(100.0, 50.0, 0.0), size: DVec3::new(10.0, 10.0, 20.0) };
    h.apply(Operation::AddBody { target, primitive, placement: DAffine3::IDENTITY, sign: Sign::Negative, scope: Scope::All }).unwrap();
    assert!(close(volume(&h, piece.part), 500.0 * SECTION - 2000.0));
    let _ = module;
    let primitive = Primitive::Box { origin: DVec3::new(0.0, 0.0, 20.0), size: DVec3::new(LENGTH, 200.0, 5.0) };
    let target = into_source(&h, o);
    h.apply(Operation::AddBody { target, primitive, placement: DAffine3::IDENTITY, sign: Sign::Positive, scope: Scope::All }).unwrap();
    assert!(close(volume(&h, piece.part), 500.0 * 200.0 * 25.0 - 2000.0), "{}", volume(&h, piece.part));
}

#[test]
fn a_shared_part_detached_leaves_no_key_on_its_occurrences() {
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    let halves = Slice { reuse: true, ..along_x(vec![Bound::Extent { fraction: 0.5, offset: 0.0 }], vec![]) };
    slice(&mut h, o, halves, Scope::This).unwrap();
    let (module, g) = sliced(&h, o);
    // Equal halves: one part, its second occurrence standing for the second key.
    assert_eq!(g.outputs[0].part, g.outputs[1].part);
    let keys = |h: &History| h.document().module(module).unwrap().children().iter().map(|x| x.key.clone()).collect::<Vec<_>>();
    assert!(keys(&h).iter().any(Option::is_some));
    h.apply(Operation::Detach { parts: vec![g.outputs[0].part] }).unwrap();
    assert!(keys(&h).iter().all(Option::is_none), "{:?}", keys(&h));
}

#[test]
fn the_slabs_are_numbered_from_one_whether_shared_or_not() {
    for reuse in [false, true] {
        let mut h = History::new(Document::new());
        let o = board(&mut h);
        let part = h.document().resolve(&EntityPath::root(o)).unwrap().component;
        let base = crate::name_base(&h.document().component(part).unwrap().name).to_owned();
        let s = Slice { reuse, ..along_x(vec![Bound::At(300.0), Bound::At(600.0)], vec![]) };
        slice(&mut h, o, s, Scope::This).unwrap();
        let (_, g) = sliced(&h, o);
        let d = h.document();
        let names: Vec<String> = g.outputs.iter().map(|x| d.component(x.part).unwrap().name.clone()).collect();
        // 300, 300, 400: the first two equal, sharing a part when asked.
        let want: Vec<String> = if reuse { [1, 1, 2] } else { [1, 2, 3] }.iter().map(|k| format!("{base}#{k}")).collect();
        assert_eq!(names, want, "reuse {reuse}");
    }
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
    // The first half sliced again across its width: consumed, its generator makes it into the
    // second's source.
    let half = h.document().module(module).unwrap().children()[0].id;
    let across = Slice { frame: frame_across(DVec3::ZERO, DVec3::Y), cuts: vec![Bound::At(50.0)], dropped: vec![], reuse: false };
    h.apply(Operation::Generate {
        kept: Vec::new(),
        removed: Vec::new(),
        targets: vec![(EntityPath::new(vec![o], half), GeneratorKind::Slice(across))],
        scope: Scope::This,
    })
    .unwrap();
    let inner = h.document().generators().iter().find(|x| x.id != g.id).unwrap().clone();
    assert_eq!(sliced(&h, o).1.outputs[0].part, inner.id);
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
    assert_eq!(d.generators().len(), 1);
    let mut h = History::new(d);
    lengthen(&mut h, o, 400.0);
    let halves = lengths(&h, &sliced(&h, o).1);
    assert!(close(halves[0], 700.0) && close(halves[1], 700.0), "{halves:?}");
}

#[test]
fn a_stretch_reaching_parts_made_stretches_their_source() {
    let stretch = |context: Vec<Id>, occurrences: Vec<Id>, at: f64| Operation::Stretch {
        context,
        occurrences,
        frame: DAffine3::IDENTITY,
        axis: DVec3::X,
        cuts: vec![at],
        moves: vec![0.0, 100.0],
        scope: Scope::All,
        cutters: None,
    };
    // A plane fixed at 300: the module stretched at 600 (in the second slab), the source once,
    // the first slab as it was, the second longer.
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    slice(&mut h, o, along_x(vec![Bound::At(300.0)], vec![]), Scope::This).unwrap();
    h.apply(stretch(vec![], vec![o], 600.0)).unwrap();
    let l = lengths(&h, &sliced(&h, o).1);
    assert!(close(l[0], 300.0) && close(l[1], 800.0), "{l:?}");
    // A slab alone, in its module: detached, stretched as any part, its source kept.
    let (module, g) = sliced(&h, o);
    let second = h.document().module(module).unwrap().children().iter().find(|x| x.component == g.outputs[1].part).unwrap().id;
    h.apply(stretch(vec![o], vec![second], 700.0)).unwrap();
    let after = sliced(&h, o).1;
    assert_eq!(after.outputs.len(), 1, "the second slab no longer made");
    assert!(close(lengths(&h, &after)[0], 300.0));
    assert!(close(volume(&h, g.outputs[1].part) / SECTION, 900.0));
    // Halves: they stay halves of the source stretched.
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    slice(&mut h, o, along_x(vec![Bound::Extent { fraction: 0.5, offset: 0.0 }], vec![]), Scope::This).unwrap();
    h.apply(stretch(vec![], vec![o], 200.0)).unwrap();
    let l = lengths(&h, &sliced(&h, o).1);
    assert!(close(l[0], 550.0) && close(l[1], 550.0), "{l:?}");
}

/// Two sets of a board's slabs side by side, each widened by a cutter of its own in its
/// second slab: one change of their source, the second set only pushed along by the first's
/// widening — one generator still, the second set's slabs moved by it (docs/model/twins.md).
#[test]
fn slabs_side_by_side_widened_alike_by_two_cutters_share_their_generator() {
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    slice(&mut h, o, along_x(vec![Bound::At(300.0)], vec![]), Scope::This).unwrap();
    let root = h.document().root();
    let t = DAffine3::from_translation(DVec3::X * 2000.0);
    let o2 = h.apply(Operation::Duplicate { context: root, entities: vec![o], transform: t }).unwrap().created[0];
    // Both sets of slabs placed at the root, beside each other.
    h.apply(Operation::Ungroup { context: root, occurrence: o }).unwrap();
    h.apply(Operation::Ungroup { context: root, occurrence: o2 }).unwrap();
    let slabs: Vec<Id> = h.document().module(root).unwrap().children().iter().map(|x| x.id).collect();
    assert_eq!(slabs.len(), 4);
    h.apply(Operation::Stretch {
        context: Vec::new(),
        occurrences: slabs.clone(),
        frame: DAffine3::IDENTITY,
        axis: DVec3::X,
        cuts: vec![600.0, 2600.0],
        moves: vec![0.0, 100.0, 200.0],
        scope: Scope::All,
        cutters: None,
    })
    .unwrap();
    let d = h.document();
    let mut spans: Vec<(f64, f64)> = d
        .module(root)
        .unwrap()
        .children()
        .iter()
        .map(|x| {
            let (lo, hi) = d.part(x.component).unwrap().shape().vertex_bounds().unwrap();
            let (a, b) = (x.transform.transform_point3(lo).x, x.transform.transform_point3(hi).x);
            (a.min(b), a.max(b))
        })
        .collect();
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    let want = [(0.0, 300.0), (300.0, 1100.0), (2100.0, 2400.0), (2400.0, 3200.0)];
    assert!(spans.iter().zip(want).all(|(a, b)| close(a.0, b.0) && close(a.1, b.1)), "{spans:?}");
    assert_eq!(d.generators().len(), 1, "one generator still");
}

/// The spans along X of the parts the root places, in order.
fn root_spans(h: &History) -> Vec<(f64, f64)> {
    let d = h.document();
    let mut spans: Vec<(f64, f64)> = d
        .module(d.root())
        .unwrap()
        .children()
        .iter()
        .map(|x| {
            let (lo, hi) = d.part(x.component).unwrap().shape().vertex_bounds().unwrap();
            let (a, b) = (x.transform.transform_point3(lo).x, x.transform.transform_point3(hi).x);
            (a.min(b), a.max(b))
        })
        .collect();
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    spans
}

/// Two sets of a board's slabs side by side, the first stretched from its low end under « all
/// occurrences »: the source changed in place, its anchor moved; the second set, which the
/// stretch does not reach, shows the same change in its own axes and moves as far as the
/// anchor, as a component's occurrences the walk does not reach (docs/tools/stretch.md#anchors).
#[test]
fn slabs_a_stretch_does_not_reach_follow_their_source_s_anchor() {
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    slice(&mut h, o, along_x(vec![Bound::At(300.0)], vec![]), Scope::This).unwrap();
    let root = h.document().root();
    let t = DAffine3::from_translation(DVec3::X * 2000.0);
    let o2 = h.apply(Operation::Duplicate { context: root, entities: vec![o], transform: t }).unwrap().created[0];
    h.apply(Operation::Ungroup { context: root, occurrence: o }).unwrap();
    h.apply(Operation::Ungroup { context: root, occurrence: o2 }).unwrap();
    // The first set: the slabs starting before the second's.
    let d = h.document();
    let starts = |x: &&ComponentOccurrence| {
        let (lo, _) = d.part(x.component).unwrap().shape().vertex_bounds().unwrap();
        x.transform.transform_point3(lo).x
    };
    let first: Vec<Id> = d.module(root).unwrap().children().iter().filter(|x| starts(x) < 1000.0).map(|x| x.id).collect();
    assert_eq!(first.len(), 2);
    // The second slab cut at 600, its low side and the first slab pulled back 100.
    h.apply(Operation::Stretch {
        context: Vec::new(),
        occurrences: first,
        frame: DAffine3::IDENTITY,
        axis: DVec3::X,
        cuts: vec![600.0],
        moves: vec![-100.0, 0.0],
        scope: Scope::All,
        cutters: None,
    })
    .unwrap();
    let spans = root_spans(&h);
    let want = [(-100.0, 200.0), (200.0, 1000.0), (1900.0, 2200.0), (2200.0, 3000.0)];
    assert!(spans.iter().zip(want).all(|(a, b)| close(a.0, b.0) && close(a.1, b.1)), "{spans:?}");
    assert_eq!(h.document().generators().len(), 1, "one generator still");
}

#[test]
fn ungrouping_the_module_keeps_the_generator() {
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    slice(&mut h, o, along_x(vec![Bound::At(300.0)], vec![]), Scope::This).unwrap();
    let (module, g) = sliced(&h, o);
    // The module ungrouped then purged: the parts made carry their generator, at the root now.
    let root = h.document().root();
    h.apply(Operation::Ungroup { context: root, occurrence: o }).unwrap();
    h.apply(Operation::PurgeUnused).unwrap();
    let d = h.document();
    assert!(d.module(module).is_err());
    assert_eq!(d.generator(g.id).map(|x| x.outputs.len()), Some(2));
    assert!(Document::from_file(&d.to_file().unwrap()).is_ok());
    // Changed, its new part lies beside the first one, where it is.
    let first = d.module(root).unwrap().children().iter().find(|x| x.component == g.outputs[0].part).unwrap().transform;
    let created = h
        .apply(Operation::SetGenerator {
            generator: g.id,
            kind: GeneratorKind::Slice(along_x(vec![Bound::At(300.0), Bound::At(600.0)], vec![])),
        })
        .unwrap()
        .created;
    let d = h.document();
    assert_eq!(created.len(), 1);
    let new = d.module(root).unwrap().child(created[0]).unwrap();
    assert_eq!(new.transform, first);
    assert!(close(volume(&h, new.component) / SECTION, 400.0));
}

#[test]
fn a_generator_goes_with_its_last_part() {
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    slice(&mut h, o, along_x(vec![Bound::At(300.0)], vec![]), Scope::This).unwrap();
    let (module, g) = sliced(&h, o);
    let root = h.document().root();
    h.apply(Operation::Ungroup { context: root, occurrence: o }).unwrap();
    let slabs: Vec<Id> = h.document().module(root).unwrap().children().iter().map(|x| x.id).collect();
    h.apply(Operation::Delete { context: root, entities: slabs }).unwrap();
    h.apply(Operation::PurgeUnused).unwrap();
    let d = h.document();
    assert!(d.module(module).is_err() && d.generators().is_empty());
    assert!(Document::from_file(&d.to_file().unwrap()).is_ok());
    // Undone, it is back with them.
    h.undo();
    assert_eq!(h.document().generator(g.id).map(|x| x.outputs.len()), Some(2));
}

#[test]
fn a_slab_previewed_is_taken_as_it_is() {
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    let part = h.document().resolve(&EntityPath::root(o)).unwrap().component;
    let shape = h.document().part(part).unwrap().shape().clone();
    let given = slab_names(h.document().part(part).unwrap(), false);
    let s = along_x(vec![Bound::At(300.0)], vec![0]);
    // The slab kept, computed and named as a preview would, remembered.
    let kernel::SlabNames::Leaf { body, recipe } = &given else { panic!("a board, one body: {given:?}") };
    let names = kernel::names::InputNames::Map(kernel::names::leaf_map(shape.record(), recipe.as_ref(), *body));
    let (slab, faces) = shape.slab_named(&s.frame, Bound::At(300.0), Bound::Open, &names).unwrap();
    let slab = std::sync::Arc::new(slab);
    let display = slab.display().map_err(|e| e.to_string());
    let of = SlabOf { source: &shape, frame: &s.frame, lower: Bound::At(300.0), upper: Bound::Open, names: Some(&given) };
    remember_slab(of, slab.clone(), display, faces);
    let op = Operation::Generate {
        kept: Vec::new(),
        removed: Vec::new(),
        targets: vec![(EntityPath::root(o), GeneratorKind::Slice(s))],
        scope: Scope::This,
    };
    let Ok(Prepared::Done(applied)) = h.document().prepare(&op) else { panic!("the kernel asked again") };
    let g = applied.document.generators()[0].clone();
    let made = applied.document.part(g.outputs[0].part).unwrap().shape().clone();
    assert!(std::sync::Arc::ptr_eq(&made, &slab));
    assert!(applied.displays.iter().any(|(s, _)| std::sync::Arc::ptr_eq(s, &slab)), "its display with it");
}

#[test]
fn a_slab_previewed_and_forgotten_between_the_passes_is_still_taken() {
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    let part = h.document().resolve(&EntityPath::root(o)).unwrap().component;
    let shape = h.document().part(part).unwrap().shape().clone();
    let given = slab_names(h.document().part(part).unwrap(), false);
    let s = along_x(vec![Bound::At(300.0)], vec![]);
    // The slab past the cut previewed and remembered; the other one asked of the kernel.
    let kernel::SlabNames::Leaf { body, recipe } = &given else { panic!("a board, one body: {given:?}") };
    let names = kernel::names::InputNames::Map(kernel::names::leaf_map(shape.record(), recipe.as_ref(), *body));
    let (slab, faces) = shape.slab_named(&s.frame, Bound::At(300.0), Bound::Open, &names).unwrap();
    let slab = std::sync::Arc::new(slab);
    let display = slab.display().map_err(|e| e.to_string());
    let of = SlabOf { source: &shape, frame: &s.frame, lower: Bound::At(300.0), upper: Bound::Open, names: Some(&given) };
    remember_slab(of, slab.clone(), display, faces);
    let op = Operation::Generate {
        kept: Vec::new(),
        removed: Vec::new(),
        targets: vec![(EntityPath::root(o), GeneratorKind::Slice(s.clone()))],
        scope: Scope::This,
    };
    let Ok(Prepared::Kernel(job, previewed)) = h.document().prepare(&op) else { panic!("the first slab asked of the kernel") };
    // Meanwhile, another document's previews: the slab remembered forgotten.
    for k in 0..64 {
        let at = Bound::At(f64::from(k));
        let of = SlabOf { source: &shape, frame: &s.frame, lower: at, upper: Bound::Open, names: None };
        remember_slab(of, std::sync::Arc::new(kernel::Solid::empty()), Err(String::new()), None);
    }
    let applied = h.document().commit(&op, kernel::run(&job).unwrap(), previewed).expect("the second pass as the first");
    let g = applied.document.generators()[0].clone();
    let made = applied.document.part(g.outputs[1].part).unwrap().shape().clone();
    assert!(std::sync::Arc::ptr_eq(&made, &slab), "the slab previewed taken");
}

#[test]
fn a_slicing_changed_keeps_the_slabs_still_there() {
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    let third = |k: f64| Bound::Extent { fraction: k / 3.0, offset: 0.0 };
    slice(&mut h, o, along_x(vec![Bound::Extent { fraction: 0.5, offset: 0.0 }], vec![]), Scope::This).unwrap();
    let (module, g) = sliced(&h, o);
    let first = g.outputs[0].clone();
    // Three slabs now: the first two keep their parts, a third is made beside them.
    let op = Operation::SetGenerator { generator: g.id, kind: GeneratorKind::Slice(along_x(vec![third(1.0), third(2.0)], vec![])) };
    let created = h.apply(op).unwrap().created;
    let g = sliced(&h, o).1;
    assert_eq!(g.outputs.len(), 3);
    assert_eq!(g.outputs[0], first);
    let lengths = lengths(&h, &g);
    assert!(lengths.iter().all(|l| close(*l, LENGTH / 3.0)), "{lengths:?}");
    assert_eq!(created.len(), 1);
    assert_eq!(h.document().module(module).unwrap().children().len(), 3);
    // One cut, the first slab dropped: one part left, the others out of the module.
    let op = Operation::SetGenerator { generator: g.id, kind: GeneratorKind::Slice(along_x(vec![Bound::At(400.0)], vec![0])) };
    h.apply(op).unwrap();
    let g2 = sliced(&h, o).1;
    assert_eq!(g2.outputs.iter().map(|o| o.part).collect::<Vec<_>>(), [g.outputs[1].part]);
    assert!(close(lengths_of(&h, &g2)[0], 600.0));
    assert_eq!(h.document().module(module).unwrap().children().len(), 1);
    // Undone: as it was.
    h.undo();
    assert_eq!(sliced(&h, o).1, g);
}

/// A slab given other axes (« Réorienter », a quarter turn): its slicing opened draws its source
/// where it is; the slicing changed, the slab cut elsewhere where it is, its axes as they were given — read from the part, which holds its
/// generated body turned (docs/decisions/0085-generators-keep-their-frames.md).
#[test]
fn a_slab_given_other_axes_keeps_them_when_its_slicing_changes() {
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    slice(&mut h, o, along_x(vec![Bound::At(300.0)], vec![]), Scope::This).unwrap();
    let (module, g) = sliced(&h, o);
    let slab = g.outputs[1].part;
    let quarter = DAffine3::from_mat3(DMat3::from_cols(DVec3::Y, -DVec3::X, DVec3::Z));
    h.apply(Operation::ChangeAxes { component: slab, axes: quarter }).unwrap();
    let placed = |h: &History| {
        let d = h.document();
        let at = d.resolve(&EntityPath::root(o)).unwrap().transform;
        let x = d.module(module).unwrap().children().iter().find(|x| x.component == slab).unwrap().transform;
        let r = d.part(slab).unwrap().shape().record();
        let (lo, hi) = r
            .vertices
            .iter()
            .map(|v| (at * x).transform_point3(DVec3::from_array(v.point)))
            .fold((DVec3::splat(f64::MAX), DVec3::splat(f64::MIN)), |(lo, hi), p| (lo.min(p), hi.max(p)));
        (at * x, lo, hi)
    };
    let (turned, lo, hi) = placed(&h);
    assert!(lo.abs_diff_eq(DVec3::new(300.0, 0.0, 0.0), 1e-6) && hi.abs_diff_eq(DVec3::new(LENGTH, 200.0, 20.0), 1e-6), "{lo} {hi}");
    // Its slicing opened on it draws its source where it is, through it.
    let source = |h: &History| {
        let d = h.document();
        let at = d.resolve(&EntityPath::root(o)).unwrap().transform;
        let x = d.module(module).unwrap().children().iter().find(|x| x.component == slab).unwrap().clone();
        let r = d.generator_of(slab).unwrap().0.source.shape().record();
        r.vertices
            .iter()
            .map(|v| (at * x.transform * d.source_in_part(&x)).transform_point3(DVec3::from_array(v.point)))
            .fold((DVec3::splat(f64::MAX), DVec3::splat(f64::MIN)), |(lo, hi), p| (lo.min(p), hi.max(p)))
    };
    let (lo, hi) = source(&h);
    assert!(lo.abs_diff_eq(DVec3::ZERO, 1e-6) && hi.abs_diff_eq(DVec3::new(LENGTH, 200.0, 20.0), 1e-6), "{lo} {hi}");
    // « Éditer la pièce source » from it: the same.
    let entered = |h: &History| {
        let d = h.document();
        let at = d.resolve(&EntityPath::root(o)).unwrap().transform;
        let x = d.module(module).unwrap().children().iter().find(|x| x.component == slab).unwrap().clone();
        let (g, out) = d.generator_of(slab).unwrap();
        let body = d.part(slab).unwrap().children.iter().find(|b| b.body == out.body).unwrap().id;
        let (_, _, placed) = d.source_through(&EntityPath::new(vec![o], x.id).in_composition(vec![body])).unwrap();
        g.source
            .shape()
            .record()
            .vertices
            .iter()
            .map(|v| (at * x.transform * placed).transform_point3(DVec3::from_array(v.point)))
            .fold((DVec3::splat(f64::MAX), DVec3::splat(f64::MIN)), |(lo, hi), p| (lo.min(p), hi.max(p)))
    };
    let (lo, hi) = entered(&h);
    assert!(lo.abs_diff_eq(DVec3::ZERO, 1e-6) && hi.abs_diff_eq(DVec3::new(LENGTH, 200.0, 20.0), 1e-6), "{lo} {hi}");
    let op = Operation::SetGenerator { generator: g.id, kind: GeneratorKind::Slice(along_x(vec![Bound::At(400.0)], vec![])) };
    h.apply(op).unwrap();
    let (now, lo, hi) = placed(&h);
    assert!(lo.abs_diff_eq(DVec3::new(400.0, 0.0, 0.0), 1e-6) && hi.abs_diff_eq(DVec3::new(LENGTH, 200.0, 20.0), 1e-6), "{lo} {hi}");
    assert!(now.matrix3.abs_diff_eq(turned.matrix3, 1e-9), "its axes as given");
    let (lo, hi) = source(&h);
    assert!(lo.abs_diff_eq(DVec3::ZERO, 1e-6) && hi.abs_diff_eq(DVec3::new(LENGTH, 200.0, 20.0), 1e-6), "{lo} {hi}");
}

fn lengths_of(h: &History, g: &Generator) -> Vec<f64> {
    lengths(h, g)
}

#[test]
fn a_part_made_gone_leaves_its_generator() {
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    slice(&mut h, o, along_x(vec![Bound::At(300.0)], vec![]), Scope::This).unwrap();
    let (module, g) = sliced(&h, o);
    let slab = h.document().module(module).unwrap().children().iter().find(|x| x.component == g.outputs[1].part).unwrap().id;
    h.apply(Operation::Delete { context: module, entities: vec![slab] }).unwrap();
    h.apply(Operation::PurgeUnused).unwrap();
    assert_eq!(sliced(&h, o).1.outputs.len(), 1, "its output dropped");
    let d = Document::from_file(&h.document().to_file().unwrap()).unwrap();
    assert_eq!(d.generators().len(), 1);
    lengthen(&mut h, o, 100.0);
}

#[test]
fn a_module_made_unique_shares_the_generator_of_its_parts() {
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    slice(&mut h, o, along_x(vec![Bound::Extent { fraction: 0.5, offset: 0.0 }], vec![]), Scope::This).unwrap();
    let root = h.document().root();
    let copy = h
        .apply(Operation::Duplicate { context: root, entities: vec![o], transform: DAffine3::from_translation(DVec3::Y * 500.0) })
        .unwrap()
        .created[0];
    h.apply(Operation::MakeUnique { context: root, occurrence: copy }).unwrap();
    // A module of its own, placing the same parts made: one generator, carried by them.
    let (a, b) = (sliced(&h, o), sliced(&h, copy));
    assert_ne!(a.0, b.0);
    assert_eq!(a.1.id, b.1.id);
    assert_eq!(h.document().generators().len(), 1);
    assert!(Document::from_file(&h.document().to_file().unwrap()).is_ok());
    lengthen(&mut h, copy, 400.0);
    assert!(close(lengths(&h, &sliced(&h, o).1)[0], 700.0));
}

#[test]
fn a_round_on_a_part_made_follows_its_source() {
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    slice(&mut h, o, along_x(vec![Bound::At(300.0)], vec![]), Scope::This).unwrap();
    let (module, g) = sliced(&h, o);
    let first = g.outputs[0].clone();
    let slab = h.document().module(module).unwrap().children().iter().find(|x| x.component == first.part).unwrap().id;
    let body = h.document().part(first.part).unwrap().children[0].id;
    // The top front edge of the first slab (along X at y = 0, z = 20), rounded 3.
    let target = EntityPath::new(vec![o], slab);
    let op = Operation::Blend {
        target,
        occurrences: vec![body],
        blend: kernel::names::Blend::Round,
        size: 3.0,
        picks: vec![DVec3::new(150.0, 0.0, 20.0)],
        scope: Scope::All,
    };
    h.apply(op).unwrap();
    let rounded = |h: &History| {
        let p = h.document().part(first.part).unwrap();
        let node = p.children[0].id;
        (p.refusal_of(node).cloned(), p.shape().volume().unwrap())
    };
    let (refused, v) = rounded(&h);
    assert!(refused.is_none(), "{refused:?}");
    // A quarter round taken off along 300 mm: (1 − π/4) × 3² each mm.
    let off = (1.0 - std::f64::consts::FRAC_PI_4) * 9.0;
    assert!(close(v, 300.0 * SECTION - 300.0 * off), "{v}");
    // The source longer: the first slab the same, its round kept; the source's top made of two
    // bodies now, its faces named by the recipe computed in the same job.
    lengthen(&mut h, o, 400.0);
    let (refused, v2) = rounded(&h);
    assert!(refused.is_none(), "the round lost its edge: {refused:?}");
    assert!(close(v2, v), "{v2} {v}");
}

#[test]
fn a_body_made_in_a_source_takes_an_automatic_name() {
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    slice(&mut h, o, along_x(vec![Bound::At(300.0)], vec![]), Scope::This).unwrap();
    // A body added through « Éditer la pièce source »: named as in a part, numbered.
    lengthen(&mut h, o, 400.0);
    let unnamed = |d: &Document| -> Vec<String> {
        d.generators().iter().flat_map(|g| g.source.bodies.iter()).filter(|d| !d.name.contains('#')).map(|d| d.name.clone()).collect()
    };
    assert_eq!(unnamed(h.document()), Vec::<String>::new());
    // One left without (an older file): named when read.
    let mut doc = h.document().clone();
    let g = doc.generators.iter_mut().next().unwrap();
    std::sync::Arc::make_mut(&mut g.source).bodies.iter_mut().for_each(|d| d.name.clear());
    let read = Document::from_file(&doc.to_file().unwrap()).unwrap();
    assert_eq!(unnamed(&read), Vec::<String>::new());
}

#[test]
fn a_generated_body_is_named_after_what_its_generator_makes() {
    let names = |h: &History, o: Id| -> Vec<(String, bool)> {
        let (_, g) = sliced(h, o);
        g.outputs
            .iter()
            .map(|out| {
                let d = h.document().part(out.part).unwrap().body(out.body).unwrap();
                (d.name.clone(), d.named)
            })
            .collect()
    };
    // Named after what its generator makes, « Tranche », automatic and not numbered, its source
    // named by the user or not.
    let auto = (skraft_i18n::t!("generator.slice_body"), false);
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    slice(&mut h, o, along_x(vec![Bound::At(300.0)], vec![]), Scope::This).unwrap();
    assert_eq!(names(&h, o), [auto.clone(), auto.clone()]);
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    let part = h.document().root_module().child(o).unwrap().component;
    h.apply(Operation::RenameComponent { component: part, name: "Plateau".into() }).unwrap();
    slice(&mut h, o, along_x(vec![Bound::At(300.0)], vec![]), Scope::This).unwrap();
    assert_eq!(names(&h, o), [auto.clone(), auto.clone()]);
    // Named otherwise (an older file's « Source#1 », another language's): named so again when
    // settled; one the user named keeps its name.
    let mut doc = h.document().clone();
    let (_, g) = sliced(&h, o);
    let (first, second) = (&g.outputs[0], &g.outputs[1]);
    fn def<'a>(doc: &'a mut Document, out: &crate::GeneratorOutput) -> &'a mut crate::Body {
        doc.part_mut(out.part).unwrap().bodies.iter_mut().find(|d| d.id == out.body).unwrap()
    }
    def(&mut doc, first).name = "Source#1".into();
    def(&mut doc, second).set_name(Some("Lame".into()));
    doc.settle_names(None);
    let named = |doc: &Document, out: &crate::GeneratorOutput| doc.part(out.part).unwrap().body(out.body).unwrap().name.clone();
    assert_eq!(named(&doc, first), auto.0);
    assert_eq!(named(&doc, second), "Lame");
    // Trimmed (« Rogner », a side dropped): « Fragment ».
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    slice(&mut h, o, along_x(vec![Bound::At(300.0)], vec![1]), Scope::This).unwrap();
    let d = h.document();
    let part = d.resolve(&EntityPath::root(o)).unwrap().component;
    let (g, _) = d.generator_of(part).unwrap();
    let def = d.part(part).unwrap().body(g.outputs[0].body).unwrap();
    assert_eq!((def.name.clone(), def.named), (skraft_i18n::t!("generator.trim_body"), false));
}

// Twins (docs/model/twins.md): occurrences of one part made alike share their generator.

/// Three copies of the board, each 500 further along Y, the last ones placed by `turn` about
/// their own origin: their occurrences.
fn three_boards(h: &mut History, turn: DAffine3) -> [Id; 3] {
    let a = board(h);
    let root = h.document().root();
    let copy = |h: &mut History, y: f64| {
        let t = DAffine3::from_translation(DVec3::Y * y) * turn;
        h.apply(Operation::Duplicate { context: root, entities: vec![a], transform: t }).unwrap().created[0]
    };
    let b = copy(h, 500.0);
    let c = copy(h, 1000.0);
    [a, b, c]
}

fn part_at(h: &History, o: Id) -> Id {
    h.document().resolve(&EntityPath::root(o)).unwrap().component
}

fn generate(h: &mut History, targets: &[(Id, Slice)], kept: &[Id], scope: Scope) {
    let targets = targets.iter().map(|(o, s)| (EntityPath::root(*o), GeneratorKind::Slice(s.clone()))).collect();
    let kept = kept.iter().map(|o| EntityPath::root(*o)).collect();
    h.apply(Operation::Generate { targets, kept, removed: Vec::new(), scope }).unwrap();
}

#[test]
fn twins_sliced_alike_share_one_generator() {
    let mut h = History::new(Document::new());
    let [a, b, c] = three_boards(&mut h, DAffine3::IDENTITY);
    let whole = part_at(&h, a);
    let s = along_x(vec![Bound::At(300.0)], vec![]);
    generate(&mut h, &[(a, s.clone()), (b, s.clone())], &[], Scope::This);
    // One module, one generator for both; the third keeps the part.
    assert_eq!(part_at(&h, a), part_at(&h, b));
    assert_eq!(h.document().generators().len(), 1);
    assert_eq!(part_at(&h, c), whole);
    // Every occurrence: the third follows them.
    let mut h = History::new(Document::new());
    let [a, b, c] = three_boards(&mut h, DAffine3::IDENTITY);
    let whole = part_at(&h, a);
    generate(&mut h, &[(a, s.clone()), (b, s)], &[], Scope::All);
    assert!(part_at(&h, a) == part_at(&h, b) && part_at(&h, b) == part_at(&h, c));
    assert!(h.document().component(whole).is_err(), "the part consumed");
}

#[test]
fn twins_sliced_otherwise_part() {
    let mut h = History::new(Document::new());
    let [a, b, c] = three_boards(&mut h, DAffine3::IDENTITY);
    let one = along_x(vec![Bound::At(300.0)], vec![]);
    let other = along_x(vec![Bound::At(600.0)], vec![]);
    generate(&mut h, &[(a, one.clone()), (b, other.clone()), (c, one.clone())], &[], Scope::All);
    // Two groups, two generators: the twins keep sharing theirs.
    assert_eq!(h.document().generators().len(), 2);
    assert_eq!(part_at(&h, a), part_at(&h, c));
    assert_ne!(part_at(&h, a), part_at(&h, b));
    let first = |h: &History, o: Id| lengths(h, &sliced(h, o).1)[0];
    assert!(close(first(&h, a), 300.0) && close(first(&h, b), 600.0));
}

#[test]
fn twins_cut_alike_share_one_part() {
    let mut h = History::new(Document::new());
    let [a, b, c] = three_boards(&mut h, DAffine3::IDENTITY);
    let whole = part_at(&h, a);
    let s = along_x(vec![Bound::At(300.0)], vec![1]);
    generate(&mut h, &[(a, s.clone()), (b, s.clone())], &[], Scope::This);
    // A copy of the part for both, cut; the third keeps the whole part.
    assert_eq!(part_at(&h, a), part_at(&h, b));
    assert_ne!(part_at(&h, a), whole);
    assert_eq!(part_at(&h, c), whole);
    assert_eq!(h.document().generators().len(), 1);
    assert!(close(volume(&h, part_at(&h, a)) / SECTION, 300.0));
    assert!(close(volume(&h, whole) / SECTION, LENGTH));
    // Every occurrence: the part itself, the third too.
    let mut h = History::new(Document::new());
    let [a, b, c] = three_boards(&mut h, DAffine3::IDENTITY);
    let whole = part_at(&h, a);
    generate(&mut h, &[(a, s.clone()), (b, s)], &[], Scope::All);
    assert!([a, b, c].iter().all(|o| part_at(&h, *o) == whole));
    assert!(close(volume(&h, whole) / SECTION, 300.0));
}

#[test]
fn a_twin_turned_half_round_slices_alike() {
    let mut h = History::new(Document::new());
    let turn = DAffine3::from_rotation_z(std::f64::consts::PI);
    let [a, b, _] = three_boards(&mut h, turn);
    // The same plane in the part, its normal the other way: the same slabs, the same side kept.
    let s = along_x(vec![Bound::At(300.0)], vec![1]);
    let turned = Slice { frame: frame_across(DVec3::ZERO, -DVec3::X), cuts: vec![Bound::At(-300.0)], dropped: vec![0], reuse: false };
    generate(&mut h, &[(a, s), (b, turned)], &[], Scope::This);
    assert_eq!(part_at(&h, a), part_at(&h, b));
    assert_eq!(h.document().generators().len(), 1);
}

#[test]
fn a_part_taken_but_not_crossed_keeps_its_shape() {
    let mut h = History::new(Document::new());
    let [a, b, _] = three_boards(&mut h, DAffine3::IDENTITY);
    let whole = part_at(&h, a);
    // Every occurrence, yet one taken and not crossed: the part itself is not changed.
    generate(&mut h, &[(a, along_x(vec![Bound::At(300.0)], vec![1]))], &[b], Scope::All);
    assert_ne!(part_at(&h, a), whole);
    assert_eq!(part_at(&h, b), whole);
    assert!(close(volume(&h, whole) / SECTION, LENGTH));
}

#[test]
fn twins_through_a_module_placed_twice_are_one_occurrence() {
    let mut h = History::new(Document::new());
    let inner = board(&mut h);
    let root = h.document().root();
    let m = h.apply(Operation::Group { context: root, entities: vec![inner], name: None }).unwrap().created[0];
    let copy = h
        .apply(Operation::Duplicate { context: root, entities: vec![m], transform: DAffine3::from_translation(DVec3::Y * 500.0) })
        .unwrap()
        .created[0];
    let s = GeneratorKind::Slice(along_x(vec![Bound::At(300.0)], vec![]));
    let targets = vec![(EntityPath::new(vec![m], inner), s.clone()), (EntityPath::new(vec![copy], inner), s)];
    h.apply(Operation::Generate { targets, kept: Vec::new(), removed: Vec::new(), scope: Scope::All }).unwrap();
    // The module still shared, its board sliced once.
    let d = h.document();
    assert_eq!(d.resolve(&EntityPath::root(m)).unwrap().component, d.resolve(&EntityPath::root(copy)).unwrap().component);
    assert_eq!(d.generators().len(), 1);
    assert!(Document::from_file(&d.to_file().unwrap()).is_ok());
}

#[test]
fn a_cut_erases_the_parts_it_leaves_wholly_from_their_module() {
    for scope in [Scope::This, Scope::All] {
        let mut h = History::new(Document::new());
        let inner = board(&mut h);
        let root = h.document().root();
        let primitive = Primitive::Box { origin: DVec3::new(1200.0, 0.0, 0.0), size: DVec3::new(LENGTH, 200.0, 20.0) };
        let far =
            h.apply(Operation::AddPrimitive { context: root, primitive, placement: DAffine3::IDENTITY, material: None }).unwrap().created
                [0];
        let m = h.apply(Operation::Group { context: root, entities: vec![inner, far], name: None }).unwrap().created[0];
        let copy = h
            .apply(Operation::Duplicate { context: root, entities: vec![m], transform: DAffine3::from_translation(DVec3::Y * 500.0) })
            .unwrap()
            .created[0];
        let targets = vec![(EntityPath::new(vec![m], inner), GeneratorKind::Slice(along_x(vec![Bound::At(300.0)], vec![1])))];
        let removed = vec![EntityPath::new(vec![m], far)];
        h.apply(Operation::Generate { targets, kept: Vec::new(), removed, scope }).unwrap();
        let d = h.document();
        let held = |o: Id| d.module(d.resolve(&EntityPath::root(o)).unwrap().component).unwrap().children().len();
        // Out of this module; under « all occurrences », of the module's copy too.
        assert_eq!(held(m), 1, "{scope:?}");
        assert_eq!(held(copy), if scope == Scope::This { 2 } else { 1 }, "{scope:?}");
        assert!(Document::from_file(&d.to_file().unwrap()).is_ok());
    }
}

// « Réutiliser les pièces » (docs/tools/slice.md): equal slabs share a part.

/// The planes across the board's length, equal slabs sharing a part.
fn reused(cuts: Vec<Bound>) -> Slice {
    Slice { reuse: true, ..along_x(cuts, vec![]) }
}

/// The slabs the module places, by where they start along X: the part each is, and its length.
fn laid(h: &History, module: Id) -> Vec<(f64, Id, f64)> {
    let d = h.document();
    let mut out: Vec<(f64, Id, f64)> = d
        .module(module)
        .unwrap()
        .children()
        .iter()
        .map(|o| {
            let (min, max) = d.part(o.component).unwrap().shape().bounds().unwrap();
            let (a, b) = (o.transform.transform_point3(min), o.transform.transform_point3(max));
            (a.x.min(b.x), o.component, (b.x - a.x).abs())
        })
        .collect();
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out
}

fn parts(laid: &[(f64, Id, f64)]) -> usize {
    let mut p: Vec<Id> = laid.iter().map(|l| l.1).collect();
    p.sort_unstable();
    p.dedup();
    p.len()
}

fn quarters() -> Vec<Bound> {
    [0.25, 0.5, 0.75].iter().map(|f| Bound::Extent { fraction: *f, offset: 0.0 }).collect()
}

fn near_all(laid: &[(f64, Id, f64)], starts: &[f64], lengths: &[f64]) -> bool {
    laid.len() == starts.len() && laid.iter().zip(starts).zip(lengths).all(|((l, s), n)| (l.0 - s).abs() < 1e-6 && (l.2 - n).abs() < 1e-6)
}

#[test]
fn equal_slabs_share_a_part() {
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    slice(&mut h, o, reused(quarters()), Scope::This).unwrap();
    let (module, g) = sliced(&h, o);
    let l = laid(&h, module);
    assert_eq!(parts(&l), 1, "{l:?}");
    assert!(near_all(&l, &[0.0, 250.0, 500.0, 750.0], &[250.0; 4]), "{l:?}");
    // One part, each key its placement; the occurrences of the later ones say theirs.
    assert!(g.outputs.iter().all(|x| x.part == g.outputs[0].part && x.body == g.outputs[0].body));
    let d = h.document();
    assert_eq!(d.module(module).unwrap().children().iter().filter(|o| o.key.is_some()).count(), 3);
    assert_eq!(d.components().filter(|c| matches!(c.kind, ComponentKind::Part(_))).count(), 1);
    // Undone and done again: the same.
    h.undo();
    assert!(h.document().generators().is_empty());
    h.redo();
    assert_eq!(laid(&h, module), l);
}

#[test]
fn only_equal_slabs_share() {
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    slice(&mut h, o, reused(vec![Bound::At(200.0), Bound::At(400.0), Bound::At(650.0)]), Scope::This).unwrap();
    let l = laid(&h, sliced(&h, o).0);
    assert_eq!(parts(&l), 3, "{l:?}");
    assert_eq!(l[0].1, l[1].1);
    assert!(near_all(&l, &[0.0, 200.0, 400.0, 650.0], &[200.0, 200.0, 250.0, 350.0]), "{l:?}");
    // Without the option, a part each.
    let o2 = board(&mut h);
    slice(&mut h, o2, along_x(vec![Bound::At(500.0)], vec![]), Scope::This).unwrap();
    assert_eq!(parts(&laid(&h, sliced(&h, o2).0)), 2);
}

#[test]
fn a_shared_slab_no_longer_equal_gets_a_part_of_its_own() {
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    slice(&mut h, o, reused(vec![Bound::At(250.0), Bound::At(500.0), Bound::At(750.0)]), Scope::This).unwrap();
    let module = sliced(&h, o).0;
    assert_eq!(parts(&laid(&h, module)), 1);
    lengthen(&mut h, o, 100.0);
    let l = laid(&h, module);
    assert_eq!(parts(&l), 2, "{l:?}");
    assert!(near_all(&l, &[0.0, 250.0, 500.0, 750.0], &[250.0, 250.0, 250.0, 350.0]), "{l:?}");
    // One step of undo: shared again.
    h.undo();
    assert_eq!(parts(&laid(&h, module)), 1);
    h.redo();
    assert_eq!(laid(&h, module), l);
}

#[test]
fn shared_slabs_of_a_spreading_follow_their_source() {
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    slice(&mut h, o, reused(quarters()), Scope::This).unwrap();
    let module = sliced(&h, o).0;
    lengthen(&mut h, o, 200.0);
    let l = laid(&h, module);
    assert_eq!(parts(&l), 1, "{l:?}");
    assert!(near_all(&l, &[0.0, 300.0, 600.0, 900.0], &[300.0; 4]), "{l:?}");
}

#[test]
fn a_slab_added_to_a_slicing_shares_the_part_it_equals() {
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    slice(&mut h, o, reused(vec![Bound::At(250.0), Bound::At(500.0)]), Scope::This).unwrap();
    let (module, g) = sliced(&h, o);
    assert_eq!(parts(&laid(&h, module)), 2);
    let kind = GeneratorKind::Slice(reused(vec![Bound::At(250.0), Bound::At(500.0), Bound::At(750.0)]));
    h.apply(Operation::SetGenerator { generator: g.id, kind }).unwrap();
    let l = laid(&h, module);
    assert_eq!(l.len(), 4, "{l:?}");
    // The new slab shares the part of the first, as the third, equal now, does.
    assert_eq!(parts(&l), 1, "{l:?}");
}

#[test]
fn a_slicing_changed_groups_the_slabs_there_already() {
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    slice(&mut h, o, reused(vec![Bound::At(300.0)]), Scope::This).unwrap();
    let (module, g) = sliced(&h, o);
    assert_eq!(parts(&laid(&h, module)), 2);
    // In four: the two slabs there and the new ones, all equal, one part.
    h.apply(Operation::SetGenerator { generator: g.id, kind: GeneratorKind::Slice(reused(quarters())) }).unwrap();
    let l = laid(&h, module);
    assert_eq!(l.len(), 4, "{l:?}");
    assert_eq!(parts(&l), 1, "{l:?}");
}

/// Issue #51: in four equal slabs, then the first made shorter and the others spread over the
/// rest — the slabs that leave the shared part, equal to each other, share one again.
#[test]
fn slabs_leaving_a_shared_part_share_one_again() {
    for (cuts, first) in [
        (vec![Bound::At(100.0), Bound::At(400.0), Bound::At(700.0)], true),
        (vec![Bound::At(300.0), Bound::At(600.0), Bound::At(900.0)], false),
    ] {
        let mut h = History::new(Document::new());
        let o = board(&mut h);
        slice(&mut h, o, reused(quarters()), Scope::This).unwrap();
        let (module, g) = sliced(&h, o);
        assert_eq!(parts(&laid(&h, module)), 1);
        h.apply(Operation::SetGenerator { generator: g.id, kind: GeneratorKind::Slice(reused(cuts)) }).unwrap();
        let l = laid(&h, module);
        assert_eq!(parts(&l), 2, "{l:?}");
        let (odd, rest) = if first { (0, [1, 2, 3]) } else { (3, [0, 1, 2]) };
        assert!(rest.iter().all(|&i| l[i].1 == l[rest[0]].1) && l[odd].1 != l[rest[0]].1, "{l:?}");
        assert!(rest.iter().all(|&i| (l[i].2 - 300.0).abs() < 1e-6) && (l[odd].2 - 100.0).abs() < 1e-6, "{l:?}");
        // Back to four equal slabs: one part again.
        h.apply(Operation::SetGenerator { generator: g.id, kind: GeneratorKind::Slice(reused(quarters())) }).unwrap();
        assert_eq!(parts(&laid(&h, module)), 1);
        assert!(Document::from_file(&h.document().to_file().unwrap()).is_ok());
        h.undo();
        assert_eq!(laid(&h, module), l);
    }
}

#[test]
fn a_slab_touched_keeps_its_part() {
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    slice(&mut h, o, reused(vec![Bound::At(300.0)]), Scope::This).unwrap();
    let (module, g) = sliced(&h, o);
    // The second slab given notes of its own: alike no more.
    let second = g.outputs[1].part;
    h.apply(Operation::SetComponentNotes { component: second, description: "Chant".into(), url: String::new() }).unwrap();
    h.apply(Operation::SetGenerator { generator: g.id, kind: GeneratorKind::Slice(reused(quarters())) }).unwrap();
    let l = laid(&h, module);
    assert_eq!(parts(&l), 2, "{l:?}");
    assert!(l.iter().any(|x| x.1 == second));
}

#[test]
fn the_parts_left_are_numbered_again() {
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    let name = h.document().component(part_at(&h, o)).unwrap().name.clone();
    let base = name_base(&name).to_owned();
    slice(&mut h, o, reused(vec![Bound::At(200.0), Bound::At(400.0), Bound::At(650.0)]), Scope::This).unwrap();
    let l = laid(&h, sliced(&h, o).0);
    let d = h.document();
    let names: Vec<String> = l.iter().map(|x| d.component(x.1).unwrap().name.clone()).collect();
    // The part consumed gone: from #1, the shared part once.
    assert_eq!(names, [format!("{base}#1"), format!("{base}#1"), format!("{base}#2"), format!("{base}#3")]);
}

/// Equal slabs sharing a part, that part sliced again (chained), then the slabs no longer equal:
/// the second slicing copied for the slab that changed, each slab cut as it is
/// (docs/model/generators.md#recomputing).
#[test]
fn a_shared_slab_sliced_again_splits_when_no_longer_equal() {
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    let thirds = Slice { reuse: true, ..along_x(vec![Bound::At(LENGTH / 4.0), Bound::At(LENGTH / 2.0)], vec![]) };
    slice(&mut h, o, thirds.clone(), Scope::This).unwrap();
    let (module, g1) = sliced(&h, o);
    let parts: std::collections::BTreeSet<Id> = g1.outputs.iter().map(|x| x.part).collect();
    assert_eq!(parts.len(), 2, "the two first slabs share a part: {:?}", g1.outputs);
    // That part cut in two across Y.
    let d = h.document();
    let shared = g1.outputs[0].part;
    let at = d.module(module).unwrap().children().iter().find(|x| x.component == shared).unwrap().id;
    let across = Slice { frame: frame_across(DVec3::ZERO, DVec3::Y), cuts: vec![Bound::At(100.0)], dropped: vec![], reuse: false };
    h.apply(Operation::Generate {
        kept: Vec::new(),
        removed: Vec::new(),
        targets: vec![(EntityPath::new(vec![o], at), GeneratorKind::Slice(across))],
        scope: Scope::All,
    })
    .unwrap();
    assert_eq!(h.document().generators().len(), 2);
    // The cuts moved: the first slab 200, the second 300 — no longer equal.
    let g1 = h.document().generators().iter().find(|g| g.id == g1.id).unwrap().clone();
    let moved = Slice { cuts: vec![Bound::At(200.0), Bound::At(500.0)], ..thirds };
    h.apply(Operation::SetGenerator { generator: g1.id, kind: GeneratorKind::Slice(moved) }).unwrap();
    let d = h.document();
    assert_eq!(d.generators().len(), 3, "the second slicing copied for the slab that changed");
    // Each pair of pieces as long as its slab: 200 and 300 along X.
    let lengths: Vec<f64> = d
        .module(module)
        .unwrap()
        .children()
        .iter()
        .filter(|x| d.module(x.component).is_ok())
        .map(|x| {
            let t = d.transform_of(&[o, x.id]).unwrap();
            let boxes: Vec<f64> = d
                .module(x.component)
                .unwrap()
                .children()
                .iter()
                .map(|y| {
                    let r = d.part(y.component).unwrap().shape().record().clone();
                    let xs = r.vertices.iter().map(|v| (t * y.transform).transform_point3(DVec3::from_array(v.point)).x);
                    let (lo, hi) = xs.fold((f64::MAX, f64::MIN), |(lo, hi), x| (lo.min(x), hi.max(x)));
                    hi - lo
                })
                .collect();
            boxes[0]
        })
        .collect();
    let mut lengths = lengths;
    lengths.sort_by(f64::total_cmp);
    assert!(lengths.len() == 2 && (lengths[0] - 200.0).abs() < 1e-6 && (lengths[1] - 300.0).abs() < 1e-6, "{lengths:?}");
}

/// A trimmed part 1000 long (its first 100 dropped), placed four times as a table's legs (two
/// turned half round), in a module: the module's occurrence, the module, the part.
fn table(h: &mut History) -> (Id, Id, Id) {
    let legs = [
        DAffine3::from_cols_array(&[0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0]),
        DAffine3::from_cols_array(&[0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0, -1.0, 0.0, 0.0, 1700.0, 0.0]),
        DAffine3::from_cols_array(&[0.0, 0.0, 1.0, -1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 2000.0, 0.0, 0.0]),
        DAffine3::from_cols_array(&[0.0, 0.0, 1.0, -1.0, 0.0, 0.0, 0.0, -1.0, 0.0, 2000.0, 1700.0, 0.0]),
    ];
    let root = h.document().root();
    let primitive = Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(1000.0, 500.0, 500.0) };
    let o =
        h.apply(Operation::AddPrimitive { context: root, primitive, placement: DAffine3::IDENTITY, material: None }).unwrap().created[0];
    slice(h, o, along_x(vec![Bound::At(100.0)], vec![0]), Scope::This).unwrap();
    let part = h.document().resolve(&EntityPath::root(o)).unwrap().component;
    let m = h.apply(Operation::Group { context: root, entities: vec![o], name: None }).unwrap().created[0];
    let module = h.document().resolve(&EntityPath::root(m)).unwrap().component;
    h.apply(Operation::Delete { context: module, entities: vec![o] }).unwrap();
    for t in legs {
        h.apply(Operation::PlaceOccurrence { context: module, component: part, transform: t }).unwrap();
    }
    (m, module, part)
}

/// The table's module stretched along X, a cutter at `cut`.
fn stretch_table(h: &mut History, m: Id, cut: f64, moves: [f64; 2], scope: Scope) {
    h.apply(Operation::Stretch {
        context: vec![],
        occurrences: vec![m],
        frame: DAffine3::IDENTITY,
        axis: DVec3::X,
        cuts: vec![cut],
        moves: moves.to_vec(),
        scope,
        cutters: None,
    })
    .unwrap();
}

#[test]
fn parts_made_no_cutter_crosses_move_with_their_section() {
    // The cutter between the legs: each pair moves as its section, the source kept.
    for moves in [[0.0, 100.0], [-100.0, 0.0]] {
        let mut h = History::new(Document::new());
        let (m, module, part) = table(&mut h);
        let root = h.document().root();
        // Each leg's lowest x in the model.
        let xs = |h: &History| -> Vec<f64> {
            let d = h.document();
            let at = d.module(root).unwrap().child(m).unwrap().transform;
            let (lo, hi) = d.part(part).unwrap().shape().bounds().unwrap();
            d.module(module)
                .unwrap()
                .children()
                .iter()
                .map(|x| {
                    let t = at * x.transform;
                    t.transform_point3(lo).x.min(t.transform_point3(hi).x)
                })
                .collect()
        };
        let before = xs(&h);
        let shape = volume(&h, part);
        stretch_table(&mut h, m, 1500.0, moves, Scope::All);
        let after = xs(&h);
        let want = [moves[0], moves[0], moves[1], moves[1]];
        for k in 0..4 {
            assert!(close(after[k] - before[k], want[k]), "{moves:?}: {before:?} → {after:?}");
        }
        assert!(close(volume(&h, part), shape), "the source kept");
        assert_eq!(h.document().generators().len(), 1);
    }
}

#[test]
fn parts_made_a_cutter_crosses_get_a_source_of_their_own() {
    // The cutter across the far legs (x 1550..2000): they take one change, on a copy of the
    // generator, the near ones only moved keeping the part and its source.
    for scope in [Scope::All, Scope::This] {
        let mut h = History::new(Document::new());
        let (m, module, part) = table(&mut h);
        let shape = volume(&h, part);
        stretch_table(&mut h, m, 1800.0, [0.0, 100.0], scope);
        let d = h.document();
        let parts: Vec<Id> = d.module(module).unwrap().children().iter().map(|o| o.component).collect();
        assert_eq!(parts[0], part, "{scope:?}");
        assert_eq!(parts[1], part, "{scope:?}");
        assert_ne!(parts[2], part, "{scope:?}");
        assert_eq!(parts[2], parts[3], "{scope:?}: the far legs share their copy");
        assert_eq!(d.generators().len(), 2, "{scope:?}");
        assert!(d.generator_of(parts[2]).is_some(), "{scope:?}: the copy is made");
        assert!(close(volume(&h, part), shape), "{scope:?}: the near legs as they were");
        assert!(volume(&h, parts[2]) > shape + 1.0, "{scope:?}: the far legs longer");
    }
    // Across all four (a cutter along the legs' length, x 0..500 and 1500..2000 crossed at
    // their middles alike, mirrored): one change, made in place.
    let mut h = History::new(Document::new());
    let (m, module, part) = table(&mut h);
    h.apply(Operation::Stretch {
        context: vec![],
        occurrences: vec![m],
        frame: DAffine3::IDENTITY,
        axis: DVec3::Z,
        cuts: vec![500.0],
        moves: vec![0.0, 100.0],
        scope: Scope::All,
        cutters: None,
    })
    .unwrap();
    let d = h.document();
    assert!(d.module(module).unwrap().children().iter().all(|o| o.component == part));
    assert_eq!(d.generators().len(), 1);
}

/// A slab detached keeps its place, not its rank, when the planes change: a plane added before
/// it or within it, its part never made over again (docs/model/generators.md#the-parts-made).
#[test]
fn a_slab_detached_is_not_made_again_when_planes_change() {
    let at = |zs: &[f64]| GeneratorKind::Slice(along_x(zs.iter().map(|z| Bound::At(*z)).collect(), vec![]));
    let made = |h: &History, g: Id| -> Vec<f64> {
        let d = h.document();
        let g = d.generator(g).unwrap();
        g.outputs.iter().filter(|o| !g.detached.contains(&o.key)).map(|o| (volume(h, o.part) / SECTION).round()).collect()
    };
    let detached = |h: &History, g: Id| h.document().generator(g).unwrap().detached.clone();
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    slice(&mut h, o, along_x(vec![Bound::At(300.0), Bound::At(600.0)], vec![]), Scope::This).unwrap();
    let g = sliced(&h, o).1;
    // The middle slab, 300–600, detached.
    h.apply(Operation::Detach { parts: vec![g.outputs[1].part] }).unwrap();
    assert_eq!(detached(&h, g.id), [OutputKey::Rank(1)]);
    // A plane before it: its rank is 2 now, the others made, 100, 200 and 400 long.
    h.apply(Operation::SetGenerator { generator: g.id, kind: at(&[100.0, 300.0, 600.0]) }).unwrap();
    assert_eq!(detached(&h, g.id), [OutputKey::Rank(2)]);
    assert_eq!(made(&h, g.id), [100.0, 200.0, 400.0]);
    // A plane within it: both halves detached.
    h.apply(Operation::SetGenerator { generator: g.id, kind: at(&[100.0, 300.0, 450.0, 600.0]) }).unwrap();
    assert_eq!(detached(&h, g.id), [OutputKey::Rank(2), OutputKey::Rank(3)]);
    assert_eq!(made(&h, g.id), [100.0, 200.0, 400.0]);
    // A plane bounding it taken away: the slab spanning it and more made.
    h.apply(Operation::SetGenerator { generator: g.id, kind: at(&[100.0, 450.0, 600.0]) }).unwrap();
    assert_eq!(detached(&h, g.id), [OutputKey::Rank(2)]);
    assert_eq!(made(&h, g.id), [100.0, 350.0, 400.0]);
}

/// A slab picked itself, pulled along its planes: between two fixed planes the generator fixes
/// its length — detached, stretched —; bounded by the source's end, it follows its source.
#[test]
fn a_slab_alone_pulled_between_fixed_planes_is_detached() {
    for (dropped, cut, detached) in [(vec![0, 2], 450.0, true), (vec![0, 1], 800.0, false)] {
        let mut h = History::new(Document::new());
        let o = board(&mut h);
        slice(&mut h, o, along_x(vec![Bound::At(300.0), Bound::At(600.0)], dropped.clone()), Scope::This).unwrap();
        let op = Operation::Stretch {
            context: vec![],
            occurrences: vec![o],
            frame: DAffine3::IDENTITY,
            axis: DVec3::X,
            cuts: vec![cut],
            moves: vec![0.0, 100.0],
            scope: Scope::All,
            cutters: None,
        };
        assert_eq!(h.document().stretch_warnings(&op).detached, usize::from(detached), "{dropped:?}");
        h.apply(op).unwrap();
        let d = h.document();
        let part = d.resolve(&EntityPath::root(o)).unwrap().component;
        assert_eq!(d.generator_of(part).is_none(), detached, "{dropped:?}");
        let kept = if detached { 300.0 } else { 400.0 };
        assert!(close(volume(&h, part) / SECTION, kept + 100.0), "{dropped:?}: {}", volume(&h, part) / SECTION);
    }
}

/// One stretch where a part made both follows its source and is detached: the board sliced at
/// 300 placed twice and ungrouped, its four slabs at the root; picked, the first board's two and
/// the second's long slab (its short one left out: partial, detached). The long slab's
/// occurrence in the first board follows the source; the part stays made, the detached one a
/// copy of it (docs/model/generators.md#the-parts-made).
#[test]
fn a_part_made_both_followed_and_detached_stays_made_where_it_follows() {
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    slice(&mut h, o, along_x(vec![Bound::At(300.0)], vec![]), Scope::This).unwrap();
    let (module, g) = sliced(&h, o);
    let root = h.document().root();
    let second = h
        .apply(Operation::PlaceOccurrence { context: root, component: module, transform: DAffine3::from_translation(DVec3::Y * 500.0) })
        .unwrap()
        .created[0];
    h.apply(Operation::Ungroup { context: root, occurrence: o }).unwrap();
    h.apply(Operation::Ungroup { context: root, occurrence: second }).unwrap();
    let (short, long) = (g.outputs[0].part, g.outputs[1].part);
    let at_root: Vec<ComponentOccurrence> = h.document().module(root).unwrap().children().to_vec();
    let of = |part: Id| at_root.iter().filter(|x| x.component == part).map(|x| x.id).collect::<Vec<Id>>();
    let (shorts, longs) = (of(short), of(long));
    assert_eq!((shorts.len(), longs.len()), (2, 2));
    h.apply(Operation::Stretch {
        context: vec![],
        occurrences: vec![shorts[0], longs[0], longs[1]],
        frame: DAffine3::IDENTITY,
        axis: DVec3::X,
        cuts: vec![600.0],
        moves: vec![0.0, 100.0],
        scope: Scope::All,
        cutters: None,
    })
    .unwrap();
    let d = h.document();
    let component = |id: Id| d.module(root).unwrap().child(id).unwrap().component;
    let made = d.generator(g.id).unwrap();
    assert_eq!(made.outputs.len(), 2, "both slabs still made");
    assert_eq!(component(longs[0]), long, "the first board's long slab follows its source");
    assert!(close(volume(&h, long) / SECTION, 800.0), "made again from the source stretched");
    let copy = component(longs[1]);
    assert_ne!(copy, long, "the second board's long slab detached on a copy");
    assert!(d.generator_of(copy).is_none());
    assert!(close(volume(&h, copy) / SECTION, 800.0));
}

/// A slab holding a hole, flattened: its generated body gone in the result, the slab is
/// detached, the slicing going on with the others; the file is read back
/// (docs/model/generators.md#the-parts-made).
#[test]
fn a_part_made_flattened_is_detached() {
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    slice(&mut h, o, along_x(vec![Bound::At(500.0)], vec![]), Scope::This).unwrap();
    let (module, g) = sliced(&h, o);
    let piece = g.outputs[0].clone();
    let occurrence = h.document().module(module).unwrap().children()[0].id;
    let target = EntityPath::new(vec![o], occurrence);
    let primitive = Primitive::Box { origin: DVec3::new(100.0, 50.0, 0.0), size: DVec3::new(10.0, 10.0, 20.0) };
    let add =
        Operation::AddBody { target: target.clone(), primitive, placement: DAffine3::IDENTITY, sign: Sign::Negative, scope: Scope::All };
    h.apply(add).unwrap();
    let before = volume(&h, piece.part);
    h.apply(Operation::FlattenPart { target, scope: Scope::All }).unwrap();
    let (_, g) = sliced(&h, o);
    assert_eq!((g.outputs.len(), g.detached.as_slice()), (1, &[piece.key][..]));
    assert!(close(volume(&h, piece.part), before));
    assert!(Document::from_file(&h.document().to_file().unwrap()).unwrap() == *h.document());
}

/// The source of a sliced board changed through a slab under « Celle-ci »: this copy's slabs
/// follow, by a generator of their own when another copy places them, the others as they were.
#[test]
fn a_source_changed_for_one_copy_only() {
    for copied in [false, true] {
        let mut h = History::new(Document::new());
        let o = board(&mut h);
        slice(&mut h, o, along_x(vec![Bound::At(500.0)], vec![]), Scope::This).unwrap();
        let root = h.document().root();
        let transform = DAffine3::from_translation(DVec3::Y * 1000.0);
        let other = copied.then(|| h.apply(Operation::Duplicate { context: root, entities: vec![o], transform }).unwrap().created[0]);
        let all = |h: &History, o: Id| -> Vec<f64> {
            let d = h.document();
            let m = d.module(d.resolve(&EntityPath::root(o)).unwrap().component).unwrap();
            m.children().iter().map(|x| volume(h, x.component)).collect()
        };
        let before = all(&h, o);
        let (target, primitive) =
            (into_source(&h, o), Primitive::Box { origin: DVec3::new(0.0, 0.0, 20.0), size: DVec3::new(LENGTH, 200.0, 5.0) });
        h.apply(Operation::AddBody { target, primitive, placement: DAffine3::IDENTITY, sign: Sign::Positive, scope: Scope::This }).unwrap();
        let after = all(&h, o);
        assert_eq!(before.len(), after.len());
        assert!(before.iter().zip(&after).all(|(b, a)| close(*a, b * 25.0 / 20.0)), "{before:?} {after:?}");
        assert_eq!(h.document().generators().len(), if copied { 2 } else { 1 });
        if let Some(other) = other {
            assert_eq!(all(&h, other), before, "the other copy changed");
        }
        assert!(Document::from_file(&h.document().to_file().unwrap()).unwrap() == *h.document());
    }
}

/// A slab moved aside goes with its source changed under « Celle-ci », another copy there or
/// not: the image is by the keys, as a stretch takes it, and nothing is left placed nowhere.
#[test]
fn a_slab_moved_aside_follows_its_source_changed_for_one_copy() {
    for copied in [false, true] {
        let mut h = History::new(Document::new());
        let o = board(&mut h);
        slice(&mut h, o, along_x(vec![Bound::At(500.0)], vec![]), Scope::This).unwrap();
        let root = h.document().root();
        let slabs = |h: &History| h.document().module(sliced(h, o).0).unwrap().children().to_vec();
        let aside = Operation::Transform {
            context: sliced(&h, o).0,
            entities: vec![slabs(&h)[1].id],
            transform: DAffine3::from_translation(DVec3::X * 80.0),
        };
        h.apply(aside).unwrap();
        if copied {
            let transform = DAffine3::from_translation(DVec3::Y * 1000.0);
            h.apply(Operation::Duplicate { context: root, entities: vec![o], transform }).unwrap();
        }
        let volumes = |h: &History| slabs(h).iter().map(|x| volume(h, x.component)).collect::<Vec<_>>();
        let before = volumes(&h);
        let (target, primitive) =
            (into_source(&h, o), Primitive::Box { origin: DVec3::new(0.0, 0.0, 20.0), size: DVec3::new(LENGTH, 200.0, 5.0) });
        h.apply(Operation::AddBody { target, primitive, placement: DAffine3::IDENTITY, sign: Sign::Positive, scope: Scope::This }).unwrap();
        assert!(volumes(&h).iter().zip(&before).all(|(a, b)| close(*a, b * 25.0 / 20.0)), "{before:?} {:?}", volumes(&h));
        let d = h.document();
        let counts = d.counts_in_model();
        assert!(d.components().all(|c| c.id == d.root() || counts.contains_key(&c.id)), "a part placed nowhere");
    }
}

/// A board cut in two and its copy, a block standing on its source: the board's occurrence, the
/// path into the source, and the block there.
fn cut_board_with_a_block(h: &mut History) -> (Id, EntityPath, Id) {
    let o = board(h);
    slice(h, o, along_x(vec![Bound::At(500.0)], vec![]), Scope::This).unwrap();
    let transform = DAffine3::from_translation(DVec3::Y * 1000.0);
    let root = h.document().root();
    h.apply(Operation::Duplicate { context: root, entities: vec![o], transform }).unwrap();
    let target = into_source(h, o);
    let primitive = Primitive::Box { origin: DVec3::new(0.0, 0.0, 20.0), size: DVec3::new(100.0, 200.0, 20.0) };
    let add =
        Operation::AddBody { target: target.clone(), primitive, placement: DAffine3::IDENTITY, sign: Sign::Positive, scope: Scope::All };
    let block = h.apply(add).unwrap().body_occurrences[0];
    (o, target, block)
}

/// The volumes of the slabs the model's occurrence `occurrence` holds, in sections' lengths.
fn slab_lengths(h: &History, occurrence: Id) -> Vec<f64> {
    let d = h.document();
    let module = d.resolve(&EntityPath::root(occurrence)).unwrap().component;
    d.module(module).unwrap().children().iter().map(|o| volume(h, o.component) / SECTION).collect()
}

fn alike(a: &[f64], b: &[f64]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| close(*a, *b))
}

/// The other occurrence of the model.
fn other(h: &History, occurrence: Id) -> Id {
    let d = h.document();
    d.module(d.root()).unwrap().children().iter().map(|o| o.id).find(|o| *o != occurrence).unwrap()
}

fn reopens(h: &History) {
    let back = Document::from_file(&h.document().to_file().unwrap()).unwrap();
    assert!(back == *h.document(), "read back otherwise");
}

/// A round of a source is taken away there: the slabs follow, for every copy or for this one.
#[test]
fn a_node_of_a_source_is_dissolved_there() {
    for scope in [Scope::All, Scope::This] {
        let mut h = History::new(Document::new());
        let (o, target, block) = cut_board_with_a_block(&mut h);
        let copy = other(&h, o);
        let plain = slab_lengths(&h, o);
        let blend = Operation::Blend {
            target: target.clone(),
            occurrences: vec![block],
            blend: skraft_kernel::names::Blend::Chamfer,
            size: 5.0,
            picks: vec![DVec3::new(50.0, 0.0, 40.0)],
            scope: Scope::All,
        };
        let node = h.apply(blend).unwrap().body_occurrences[0];
        let cut = slab_lengths(&h, o);
        assert!(!alike(&cut, &plain), "the chamfer cut the slabs");
        h.document().check_dissolve_node(&target, node).unwrap();
        let done = h.apply(Operation::DissolveNode { target: target.clone(), occurrence: node, scope }).unwrap();
        assert_eq!(done.created, vec![block], "what it held, back at its level");
        assert!(alike(&slab_lengths(&h, o), &plain));
        assert!(alike(&slab_lengths(&h, copy), if scope == Scope::All { &plain } else { &cut }));
        reopens(&h);
    }
}

/// A body of a source is taken out of it: a new part where it was, the slabs without it.
#[test]
fn a_body_of_a_source_is_taken_out() {
    for scope in [Scope::All, Scope::This] {
        let mut h = History::new(Document::new());
        let (o, from, block) = cut_board_with_a_block(&mut h);
        let copy = other(&h, o);
        let with = slab_lengths(&h, o);
        let op = Operation::MoveBodies { from, occurrences: vec![block], to: BodiesTo::NewPart(vec![]), copy: false, scope };
        let made = h.apply(op).unwrap().created[0];
        let part = h.document().resolve(&EntityPath::root(made)).unwrap().component;
        assert!(close(volume(&h, part), 100.0 * 200.0 * 20.0));
        assert!(alike(&slab_lengths(&h, o), &[500.0, 500.0]));
        assert!(alike(&slab_lengths(&h, copy), if scope == Scope::All { &[500.0, 500.0] } else { &with }));
        reopens(&h);
    }
}

/// Inside a source, a body goes from a level to another; out of it, to the slab it was opened
/// through, in its place.
#[test]
fn a_body_moves_between_the_levels_of_a_source() {
    for scope in [Scope::All, Scope::This] {
        let mut h = History::new(Document::new());
        let (o, target, block) = cut_board_with_a_block(&mut h);
        let with = slab_lengths(&h, o);
        let group = Operation::GroupBodies { target: target.clone(), occurrences: vec![block], scope: Scope::All };
        let group = h.apply(group).unwrap().body_occurrences[0];
        let mut inside = target.clone();
        inside.composition.push(group);
        let board = h.document().resolve_container(&target).unwrap().1.children.iter().map(|b| b.id).find(|b| *b != group).unwrap();
        let level = |path: &EntityPath| BodiesTo::Level(path.composition.clone());
        let into = Operation::MoveBodies { from: target.clone(), occurrences: vec![board], to: level(&inside), copy: false, scope };
        h.apply(into).unwrap();
        assert_eq!(h.document().resolve_container(&target).unwrap().1.children.len(), 1);
        assert_eq!(h.document().resolve_container(&inside).unwrap().1.children.len(), 2);
        assert!(alike(&slab_lengths(&h, o), &with), "the same source, its tree changed");
        let up = BodiesTo::Level(target.composition[..target.composition.len() - 1].to_vec());
        h.apply(Operation::MoveBodies { from: inside, occurrences: vec![block], to: up, copy: false, scope }).unwrap();
        assert!(alike(&slab_lengths(&h, o), &with), "the first slab holds the block itself");
        let slab = EntityPath { composition: vec![], ..target };
        assert_eq!(h.document().resolve_part(&slab).unwrap().1.children.len(), 2);
        reopens(&h);
    }
}

/// A source left with no body, its last one taken out or deleted: its slabs are empty, the file
/// reads back, and a body added there makes them again.
#[test]
fn a_source_emptied_reads_back() {
    for deleted in [false, true] {
        let mut h = History::new(Document::new());
        let o = board(&mut h);
        slice(&mut h, o, along_x(vec![Bound::At(500.0)], vec![]), Scope::This).unwrap();
        let target = into_source(&h, o);
        let occurrences = vec![h.document().resolve_container(&target).unwrap().1.children[0].id];
        let op = match deleted {
            true => Operation::DeleteBodies { target: target.clone(), occurrences, scope: Scope::All },
            false => {
                let to = BodiesTo::NewPart(vec![]);
                Operation::MoveBodies { from: target.clone(), occurrences, to, copy: false, scope: Scope::All }
            }
        };
        h.apply(op).unwrap();
        let (_, g) = sliced(&h, o);
        assert!(g.outputs.iter().all(|o| h.document().part(o.part).unwrap().shape().is_empty()));
        reopens(&h);
        let primitive = Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(LENGTH, 200.0, 20.0) };
        let mut h = History::new(Document::from_file(&h.document().to_file().unwrap()).unwrap());
        h.apply(Operation::AddBody { target, primitive, placement: DAffine3::IDENTITY, sign: Sign::Positive, scope: Scope::All }).unwrap();
        assert!(alike(&slab_lengths(&h, o), &[500.0, 500.0]));
    }
}

/// One of equal slabs sharing a part rounded, chamfered or tapered alone (« Celle-ci »): it gets
/// a part of its own, still made by the slicing, its slab not made again; the others keep theirs.
#[test]
fn a_slab_others_share_is_rounded_alone() {
    use skraft_kernel::names::Blend;
    for (which, how) in (0..3).flat_map(|w| [(w, Some(Blend::Round)), (w, Some(Blend::Chamfer)), (w, None)]) {
        let mut h = History::new(Document::new());
        let o = board(&mut h);
        let cuts = vec![Bound::Extent { fraction: 1.0 / 3.0, offset: 0.0 }, Bound::Extent { fraction: 2.0 / 3.0, offset: 0.0 }];
        slice(&mut h, o, Slice { reuse: true, ..along_x(cuts, vec![]) }, Scope::This).unwrap();
        let (module, g) = sliced(&h, o);
        assert!(g.outputs.iter().all(|x| x.part == g.outputs[0].part), "one part for the three");
        let whole = volume(&h, g.outputs[0].part);
        let slab = h.document().module(module).unwrap().children()[which].clone();
        let target = EntityPath::new(vec![o], slab.id);
        let p = h.document().part(slab.component).unwrap();
        let (occurrences, (lo, hi)) = (vec![p.children[0].id], p.shape().vertex_bounds().unwrap());
        let c = (lo + hi) / 2.0;
        let scope = Scope::This;
        let op = match how {
            Some(blend) => Operation::Blend { target, occurrences, blend, size: 5.0, picks: vec![DVec3::new(c.x, lo.y, hi.z)], scope },
            None => {
                let picks = vec![DVec3::new(c.x, c.y, lo.z), DVec3::new(c.x, lo.y, c.z)];
                Operation::Taper { target, occurrences, angle: 5.0, inset: None, pull: DVec3::Z, picks, scope }
            }
        };
        h.apply(op).unwrap_or_else(|e| panic!("{which} {how:?}: {e:?}"));
        let of = |h: &History| {
            h.document().module(sliced(h, o).0).unwrap().children().iter().map(|x| volume(h, x.component)).collect::<Vec<_>>()
        };
        let after = of(&h);
        assert!((0..3).all(|k| (k == which) != close(after[k], whole)), "{which} {how:?}: {whole} {after:?}");
        let (_, g) = sliced(&h, o);
        assert_eq!(g.outputs.len(), 3, "still made by the slicing");
        reopens(&h);
        // Its source changed, all follow, its node with it.
        lengthen(&mut h, o, 300.0);
        let longer = of(&h);
        assert!((0..3).all(|k| longer[k] > after[k] * 1.2 && (k == which) != close(longer[k], whole * 1.3)), "{which} {how:?}: {longer:?}");
        reopens(&h);
    }
}

/// The round over the generated body of the part `part`, if it holds.
fn round_holds(h: &History, part: Id) -> bool {
    let p = h.document().part(part).unwrap();
    p.bodies.iter().filter_map(|b| b.composition.as_ref()).any(|c| c.op.is_some() && c.refused.is_none())
}

/// A slab made unique — alone rounded (« Celle-ci »), or rounded with those sharing its part,
/// then given its own (« Rendre unique ») — keeps its round when the source changes: on an edge
/// along the board, and on one at its end, a cut there and the board's end on the first slab.
#[test]
fn a_slab_given_its_part_keeps_its_round() {
    for (which, end, unique) in (0..3).flat_map(|w| [(w, false, false), (w, false, true), (w, true, false), (w, true, true)]) {
        let tell = format!("slab {which}, end {end}, unique {unique}");
        let mut h = History::new(Document::new());
        let o = board(&mut h);
        let cuts = vec![Bound::Extent { fraction: 1.0 / 3.0, offset: 0.0 }, Bound::Extent { fraction: 2.0 / 3.0, offset: 0.0 }];
        slice(&mut h, o, Slice { reuse: true, ..along_x(cuts, vec![]) }, Scope::This).unwrap();
        let (module, _) = sliced(&h, o);
        let slab = h.document().module(module).unwrap().children()[which].clone();
        let p = h.document().part(slab.component).unwrap();
        let (lo, hi) = p.shape().vertex_bounds().unwrap();
        let c = (lo + hi) / 2.0;
        let pick = if end { DVec3::new(lo.x, c.y, hi.z) } else { DVec3::new(c.x, lo.y, hi.z) };
        let round = Operation::Blend {
            target: EntityPath::new(vec![o], slab.id),
            occurrences: vec![p.children[0].id],
            blend: skraft_kernel::names::Blend::Round,
            size: 5.0,
            picks: vec![pick],
            scope: if unique { Scope::All } else { Scope::This },
        };
        h.apply(round).unwrap_or_else(|e| panic!("{tell}: {e:?}"));
        if unique {
            h.apply(Operation::MakeUnique { context: module, occurrence: slab.id }).unwrap();
        }
        let part = |h: &History| h.document().module(module).unwrap().child(slab.id).unwrap().component;
        assert_ne!(part(&h), slab.component, "{tell}: a part of its own");
        let before = volume(&h, part(&h));
        assert!(round_holds(&h, part(&h)) && before < 1000.0 * SECTION / 3.0 - 1.0, "{tell}: rounded");
        reopens(&h);
        lengthen(&mut h, o, 300.0);
        assert!(round_holds(&h, part(&h)), "{tell}: kept, the source longer");
        assert!(volume(&h, part(&h)) < 1300.0 * SECTION / 3.0 - 1.0, "{tell}");
        reopens(&h);
    }
}

/// Panels alike, laid as a mirror of one another: one rounded alone keeps its round when the
/// thickness changes, the other plain.
#[test]
fn a_panel_others_share_is_rounded_alone() {
    for which in 0..4 {
        let mut h = History::new(Document::new());
        let c = super::paneling::carcass(&mut h);
        let kind = super::paneling::open_carcass(&h, h.document().resolve(&EntityPath::root(c)).unwrap().component);
        let generate = |kind: GeneratorKind| Operation::Generate {
            kept: vec![],
            removed: vec![],
            targets: vec![(EntityPath::root(c), kind)],
            scope: Scope::This,
        };
        h.apply(generate(GeneratorKind::Paneling(kind.clone()))).unwrap();
        let module = h.document().resolve(&EntityPath::root(c)).unwrap().component;
        let panels = |h: &History| h.document().module(module).unwrap().children().to_vec();
        let all = panels(&h);
        let twin = (0..5).find(|&k| k != which && all[k].component == all[which].component).expect("two panels one part");
        let p = h.document().part(all[which].component).unwrap();
        let (lo, hi) = p.shape().vertex_bounds().unwrap();
        let round = Operation::Blend {
            target: EntityPath::new(vec![c], all[which].id),
            occurrences: vec![p.children[0].id],
            blend: skraft_kernel::names::Blend::Round,
            size: 5.0,
            picks: vec![DVec3::new((lo.x + hi.x) / 2.0, lo.y, hi.z)],
            scope: Scope::This,
        };
        h.apply(round).unwrap_or_else(|e| panic!("panel {which}: {e:?}"));
        let holds = |h: &History, k: usize| round_holds(h, panels(h)[k].component);
        assert!(holds(&h, which) && !holds(&h, twin), "panel {which}");
        // Where the round is, in the module.
        let missing = |h: &History| {
            let x = &panels(h)[which];
            let p = h.document().part(x.component).unwrap();
            let (lo, hi) = p.shape().transformed(&x.transform).unwrap().vertex_bounds().unwrap();
            let c = p.shape().transformed(&x.transform).unwrap().vertex_points();
            (lo, hi, c.iter().copied().sum::<DVec3>() / c.len() as f64)
        };
        let (lo, hi, at) = missing(&h);
        reopens(&h);
        let g = h.document().generators()[0].id;
        let thicker = GeneratorKind::Paneling(Paneling { thickness: 20.0, ..kind });
        h.apply(Operation::SetGenerator { generator: g, kind: thicker }).unwrap();
        assert!(holds(&h, which) && !holds(&h, twin), "panel {which}, thicker");
        let (lo2, hi2, at2) = missing(&h);
        // The vertices' mean leans off the round's edge: the same way still.
        let lean = |lo: DVec3, hi: DVec3, at: DVec3| at - (lo + hi) / 2.0;
        assert!(lean(lo, hi, at).dot(lean(lo2, hi2, at2)) > 0.0, "panel {which}: the round where it was");
        reopens(&h);
    }
}
