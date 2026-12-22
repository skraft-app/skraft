//! « Retirer le panneautage » (docs/model/generators.md#taking-one-away): the source a part
//! again where its parts were, those gone with all made of them, those detached left.

use glam::{DAffine3, DVec3};
use skraft_kernel::Bound;
use skraft_kernel::paneling::Joint;

use crate::*;

const SIZE: DVec3 = DVec3::new(1000.0, 200.0, 20.0);

fn root(h: &History) -> Id {
    h.document().root()
}

/// A board drawn at the origin: its occurrence.
fn board(h: &mut History) -> Id {
    let primitive = Primitive::Box { origin: DVec3::ZERO, size: SIZE };
    let context = root(h);
    h.apply(Operation::AddPrimitive { context, primitive, placement: DAffine3::IDENTITY, material: None }).unwrap().created[0]
}

fn along(axis: DVec3, cuts: &[f64]) -> GeneratorKind {
    let cuts = cuts.iter().map(|c| Bound::At(*c)).collect();
    GeneratorKind::Slice(Slice { frame: frame_across(DVec3::ZERO, axis), cuts, dropped: vec![], reuse: false })
}

/// `kind` on the part at `path`: the generator made.
fn generate(h: &mut History, path: EntityPath, kind: GeneratorKind) -> Id {
    let before: Vec<Id> = h.document().generators().iter().map(|g| g.id).collect();
    h.apply(Operation::Generate { kept: vec![], removed: vec![], targets: vec![(path, kind)], scope: Scope::This }).unwrap();
    h.document().generators().iter().map(|g| g.id).find(|g| !before.contains(g)).unwrap()
}

fn remove(h: &mut History, generator: Id, at: Option<EntityPath>) -> Outcome {
    let out = h.apply(Operation::RemoveGenerator { generator, at }).unwrap();
    let d = h.document();
    assert!(d.generator(generator).is_none());
    // Nothing left of it that a file would refuse, nor to purge.
    assert!(Document::from_file(&d.to_file().unwrap()).is_ok());
    out
}

fn child(h: &History, module: &[Id], k: usize) -> EntityPath {
    let d = h.document();
    let m = d.context_of(module).unwrap();
    EntityPath::new(module.to_vec(), d.module(m).unwrap().children()[k].id)
}

/// Every part laid in the model: its name, its box, its volume.
fn laid(h: &History) -> Vec<(String, DVec3, DVec3, f64)> {
    fn walk(d: &Document, m: Id, t: DAffine3, out: &mut Vec<(String, DVec3, DVec3, f64)>) {
        for o in d.module(m).unwrap().children() {
            let t = t * o.transform;
            let Ok(p) = d.part(o.component) else {
                walk(d, o.component, t, out);
                continue;
            };
            let at = p.shape().record().vertices.iter().map(|v| t.transform_point3(DVec3::from_array(v.point)));
            let (lo, hi) = at.fold((DVec3::INFINITY, DVec3::NEG_INFINITY), |(lo, hi), p| (lo.min(p), hi.max(p)));
            out.push((d.component(o.component).unwrap().name.clone(), lo, hi, p.shape().volume().unwrap()));
        }
    }
    let mut out = Vec::new();
    walk(h.document(), root(h), DAffine3::IDENTITY, &mut out);
    out
}

/// A whole board of `laid` lies at `at`.
fn whole(b: &(String, DVec3, DVec3, f64), at: DVec3) -> bool {
    b.1.distance(at) < 1e-6 && b.2.distance(at + SIZE) < 1e-6 && (b.3 - SIZE.element_product()).abs() < 1e-3
}

#[test]
fn a_slicing_removed_gives_the_board_back() {
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    let before = laid(&h);
    let g = generate(&mut h, EntityPath::root(o), along(DVec3::X, &[300.0, 600.0]));
    assert_eq!(h.document().parts_with(g), 3);
    let done = remove(&mut h, g, None);
    // The same occurrence, a part again, under its name; no component left behind.
    assert_eq!((done.created, done.warning), (vec![o], None));
    assert_eq!(laid(&h), before);
    assert_eq!(h.document().components().count(), 1);
    assert!(h.undo());
    assert_eq!(laid(&h).len(), 3);
}

#[test]
fn a_cut_removed_gives_the_part_its_shape_back() {
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    let part = h.document().resolve(&EntityPath::root(o)).unwrap().component;
    let before = laid(&h);
    let GeneratorKind::Slice(s) = along(DVec3::X, &[750.0]) else { unreachable!() };
    let g = generate(&mut h, EntityPath::root(o), GeneratorKind::Slice(Slice { dropped: vec![1], ..s }));
    // Given other axes since: it stays where it is.
    let axes = DAffine3::from_rotation_z(std::f64::consts::FRAC_PI_2);
    h.apply(Operation::ChangeAxes { component: part, axes }).unwrap();
    assert_eq!(remove(&mut h, g, Some(EntityPath::root(o))).created, vec![o]);
    assert_eq!(h.document().resolve(&EntityPath::root(o)).unwrap().component, part);
    let after = laid(&h);
    assert!(after.len() == 1 && after[0].0 == before[0].0 && whole(&after[0], DVec3::ZERO), "{after:?}");
}

#[test]
fn a_chain_goes_back_one_step_or_all_the_way() {
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    let g = generate(&mut h, EntityPath::root(o), along(DVec3::X, &[300.0]));
    let halves = laid(&h);
    let first = child(&h, &[o], 0);
    let strips = generate(&mut h, first, along(DVec3::Y, &[50.0, 100.0]));
    assert_eq!((h.document().parts_with(strips), h.document().parts_with(g)), (3, 4));
    // The strips' slicing alone: the half back, made by the first slicing still.
    remove(&mut h, strips, None);
    let spans = |l: &[(String, DVec3, DVec3, f64)]| l.iter().map(|b| (b.1, b.2)).collect::<Vec<_>>();
    assert_eq!(spans(&laid(&h)), spans(&halves));
    let part = h.document().resolve(&child(&h, &[o], 0)).unwrap().component;
    assert_eq!(h.document().generator_of(part).map(|(x, _)| x.id), Some(g));
    // The first one: the strips go with it.
    assert!(h.undo());
    assert_eq!(remove(&mut h, g, None).created, vec![o]);
    assert!(h.document().generators().is_empty());
    let after = laid(&h);
    assert!(after.len() == 1 && whole(&after[0], DVec3::ZERO), "{after:?}");
}

#[test]
fn a_part_detached_stays() {
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    let g = generate(&mut h, EntityPath::root(o), along(DVec3::X, &[300.0, 600.0]));
    let first = child(&h, &[o], 0);
    generate(&mut h, first, along(DVec3::Y, &[50.0]));
    // A strip of the first slab, deep in the chain, and the last slab.
    let deep = child(&h, &child(&h, &[o], 0).chain().collect::<Vec<_>>(), 1);
    let part = |h: &History, p: &EntityPath| h.document().resolve(p).unwrap().component;
    let parts = vec![part(&h, &deep), part(&h, &child(&h, &[o], 2))];
    h.apply(Operation::Detach { parts: parts.clone() }).unwrap();
    let done = remove(&mut h, g, None);
    assert_eq!(done.warning, Some(Warning::DetachedLeft(2)));
    let after = laid(&h);
    assert_eq!(after.len(), 3, "{after:?}");
    assert_eq!(after.iter().filter(|b| whole(b, DVec3::ZERO)).count(), 1, "one board, not one by module: {after:?}");
    assert!(parts.iter().all(|p| h.document().part(*p).is_ok()));
}

#[test]
fn a_part_moved_aside_brings_no_board_of_its_own() {
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    let g = generate(&mut h, EntityPath::root(o), along(DVec3::X, &[300.0, 600.0]));
    let context = root(&h);
    let slabs = h.apply(Operation::Ungroup { context, occurrence: o }).unwrap().created;
    let slabs = if slabs.is_empty() { h.document().root_module().children().iter().map(|x| x.id).collect() } else { slabs };
    let transform = DAffine3::from_translation(DVec3::Y * 700.0);
    h.apply(Operation::Transform { context, entities: vec![slabs[2]], transform }).unwrap();
    remove(&mut h, g, None);
    let after = laid(&h);
    assert!(after.len() == 1 && whole(&after[0], DVec3::ZERO), "{after:?}");
    // Asked from the one moved: where the others say all the same.
    assert!(h.undo());
    remove(&mut h, g, Some(EntityPath::root(slabs[2])));
    let after = laid(&h);
    assert!(after.len() == 1 && whole(&after[0], DVec3::ZERO), "{after:?}");
}

#[test]
fn a_module_laid_several_times_gives_as_many_boards() {
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    let g = generate(&mut h, EntityPath::root(o), along(DVec3::X, &[300.0]));
    let context = root(&h);
    let step = DVec3::Y * 500.0;
    let transform = DAffine3::from_translation(step);
    let copy = h.apply(Operation::Duplicate { context, entities: vec![o], transform }).unwrap().created[0];
    let boards = |h: &History| {
        let after = laid(h);
        after.len() == 2 && whole(&after[0], DVec3::ZERO) | whole(&after[1], DVec3::ZERO) && after.iter().any(|b| whole(b, step))
    };
    let mut created = remove(&mut h, g, None).created;
    created.sort();
    assert_eq!(created, vec![o, copy]);
    assert!(boards(&h), "{:?}", laid(&h));
    // One of the two ungrouped, in the model with the other: as many.
    assert!(h.undo());
    h.apply(Operation::Ungroup { context, occurrence: copy }).unwrap();
    remove(&mut h, g, None);
    assert!(boards(&h), "{:?}", laid(&h));
    // Both in a group of the user's, that one laid twice: inside it still.
    assert!(h.undo() && h.undo());
    let group = h.apply(Operation::Group { context, entities: vec![o, copy], name: Some("Rayons".into()) }).unwrap().created[0];
    let far = DAffine3::from_translation(DVec3::Z * 900.0);
    h.apply(Operation::Duplicate { context, entities: vec![group], transform: far }).unwrap();
    remove(&mut h, g, None);
    assert_eq!(laid(&h).len(), 4);
    assert_eq!(h.document().root_module().children().len(), 2);
    let held = h.document().context_of(&[group]).unwrap();
    assert_eq!(h.document().module(held).unwrap().children().len(), 2);
}

/// Panels in axes of their own, one of them panelled again in itself: the panel, then the
/// volume, back where they were.
#[test]
fn a_paneling_removed_puts_its_volume_back() {
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    let part = h.document().resolve(&EntityPath::root(o)).unwrap().component;
    let all =
        |h: &History, part: Id| source_face_tags(h.document().part(part).unwrap()).into_iter().map(|t| t[0].clone()).collect::<Vec<_>>();
    let lined = |faces| {
        let (joint, joints) = (Joint::Flat, Vec::new());
        GeneratorKind::Paneling(Paneling { faces, thickness: 5.0, outward: false, joint, joints, reuse: true, mirrored: true })
    };
    let faces = all(&h, part);
    let g = generate(&mut h, EntityPath::root(o), lined(faces));
    let panels = laid(&h);
    let first = child(&h, &[o], 0);
    let panel = h.document().resolve(&first).unwrap().component;
    let one = all(&h, panel)[..1].to_vec();
    let again = generate(&mut h, first.clone(), lined(one));
    assert_ne!(laid(&h), panels);
    remove(&mut h, again, Some(first));
    let back = laid(&h);
    assert_eq!(back.len(), panels.len());
    for (a, b) in back.iter().zip(&panels) {
        assert!(a.1.distance(b.1) < 1e-6 && a.2.distance(b.2) < 1e-6 && (a.3 - b.3).abs() < 1e-3, "{a:?} {b:?}");
    }
    remove(&mut h, g, None);
    let after = laid(&h);
    assert!(after.len() == 1 && whole(&after[0], DVec3::ZERO), "{after:?}");
}

/// Equal pieces share a part; one sliced again leaves it, and shares it again, under its name,
/// once that slicing is gone — whichever of them it was, and not when it was changed meanwhile.
#[test]
fn a_piece_given_back_shares_its_equals_part_again() {
    let parts = |h: &History, g: Id| h.document().generator(g).unwrap().outputs.iter().map(|o| o.part).collect::<Vec<_>>();
    let shared = |h: &History, g: Id| parts(h, g).iter().collect::<std::collections::BTreeSet<_>>().len();
    for paneling in [true, false] {
        for k in 0..3 {
            let mut h = History::new(Document::new());
            let o = board(&mut h);
            let kind = if paneling {
                let part = h.document().resolve(&EntityPath::root(o)).unwrap().component;
                let faces = source_face_tags(h.document().part(part).unwrap()).into_iter().map(|t| t[0].clone()).collect();
                let (joint, joints) = (Joint::Flat, Vec::new());
                GeneratorKind::Paneling(Paneling { faces, thickness: 5.0, outward: false, joint, joints, reuse: true, mirrored: true })
            } else {
                let GeneratorKind::Slice(s) = along(DVec3::X, &[250.0, 500.0, 750.0]) else { unreachable!() };
                GeneratorKind::Slice(Slice { reuse: true, ..s })
            };
            let g = generate(&mut h, EntityPath::root(o), kind);
            let (before, sharing) = (laid(&h), shared(&h, g));
            assert!(sharing < parts(&h, g).len());
            let at = child(&h, &[o], k);
            let inner = generate(&mut h, at, along(DVec3::Y, &[60.0]));
            assert!(shared(&h, g) > sharing || parts(&h, g).contains(&inner));
            remove(&mut h, inner, None);
            assert_eq!(shared(&h, g), sharing, "paneling {paneling}, piece {k}");
            let after = laid(&h);
            for (a, b) in after.iter().zip(&before) {
                assert!(a.0 == b.0 && a.1.distance(b.1) < 1e-6 && a.2.distance(b.2) < 1e-6, "{a:?} {b:?}");
            }
            assert_eq!(after.len(), before.len());
        }
    }
}

#[test]
fn a_piece_changed_meanwhile_keeps_its_own_part() {
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    let halves = Slice { frame: frame_across(DVec3::ZERO, DVec3::X), cuts: vec![Bound::At(500.0)], dropped: vec![], reuse: true };
    let g = generate(&mut h, EntityPath::root(o), GeneratorKind::Slice(halves));
    let first = child(&h, &[o], 0);
    let inner = generate(&mut h, first, along(DVec3::Y, &[60.0]));
    // A hole in the half, through its strips.
    let strip = child(&h, &child(&h, &[o], 0).chain().collect::<Vec<_>>(), 0);
    let part = h.document().resolve(&strip).unwrap().component;
    let body = h.document().part(part).unwrap().children[0].id;
    let target = strip.in_composition(vec![body]);
    let primitive = Primitive::Box { origin: DVec3::new(100.0, 20.0, 0.0), size: DVec3::new(10.0, 10.0, 20.0) };
    h.apply(Operation::AddBody { target, primitive, placement: DAffine3::IDENTITY, sign: Sign::Negative, scope: Scope::All }).unwrap();
    remove(&mut h, inner, None);
    let made = &h.document().generator(g).unwrap().outputs;
    assert_ne!(made[0].part, made[1].part);
    let volumes: Vec<f64> = laid(&h).iter().map(|b| b.3).collect();
    let half = SIZE.element_product() / 2.0;
    assert!((volumes[0] - (half - 2000.0)).abs() < 1e-3 && (volumes[1] - half).abs() < 1e-3, "{volumes:?}");
}

/// Breaking links leaves a generated body its generator's: only « Détacher » takes it from it.
#[test]
fn unlinking_leaves_a_generated_body_to_its_generator() {
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    let g = generate(&mut h, EntityPath::root(o), along(DVec3::X, &[400.0]));
    let part = h.document().generator(g).unwrap().outputs[0].part;
    let body = h.document().part(part).unwrap().children[0].id;
    let _ = h.apply(Operation::Unlink { part, occurrences: vec![body] });
    let p = h.document().part(part).unwrap();
    assert!(p.body_of(&p.children[0]).is_generated());
}

/// A generator opened from a part moved aside opens on one that was not; copies of the whole
/// source each keep theirs.
#[test]
fn the_source_is_seen_where_the_most_parts_say() {
    let mut h = History::new(Document::new());
    let o = board(&mut h);
    let g = generate(&mut h, EntityPath::root(o), along(DVec3::X, &[200.0, 400.0, 600.0, 800.0]));
    let slabs: Vec<Id> = (0..5).map(|k| child(&h, &[o], k).entity).collect();
    let context = h.document().context_of(&[o]).unwrap();
    let seat = |h: &History, id: Id| h.document().source_seat(&EntityPath::new(vec![o], id), g);
    assert!(slabs.iter().all(|s| seat(&h, *s) == *s));
    let aside = |v: DVec3| DAffine3::from_translation(v);
    // One moved, then a second with it.
    h.apply(Operation::Transform { context, entities: vec![slabs[0]], transform: aside(DVec3::Y * 30.0) }).unwrap();
    assert_eq!(seat(&h, slabs[0]), slabs[1]);
    assert_eq!(seat(&h, slabs[3]), slabs[3]);
    h.apply(Operation::Transform { context, entities: vec![slabs[1]], transform: aside(DVec3::Y * 30.0) }).unwrap();
    assert_eq!(seat(&h, slabs[1]), slabs[2]);
    assert!(h.undo() && h.undo());
    // One copied aside; then all of them, one of the copies erased.
    let copy = h.apply(Operation::Duplicate { context, entities: vec![slabs[2]], transform: aside(DVec3::Y * 300.0) }).unwrap().created[0];
    assert_eq!(seat(&h, copy), slabs[0]);
    assert!(h.undo());
    let copies = h.apply(Operation::Duplicate { context, entities: slabs.clone(), transform: aside(DVec3::Y * 300.0) }).unwrap().created;
    h.apply(Operation::Delete { context, entities: vec![copies[4]] }).unwrap();
    assert_eq!(seat(&h, copies[1]), copies[1]);
}
