//! « Panneauter » (docs/tools/paneling.md, docs/decisions/0078-generators-parts-made-from-a-source.md):
//! panels lining faces of a part, equal ones sharing a part, each placed by its key; they follow
//! their source — its faces, its size — and part when they no longer are equal.

use glam::{DAffine3, DMat3, DVec3};
use skraft_i18n::t;
use skraft_kernel::Solid;
use skraft_kernel::names::FaceTag;
use skraft_kernel::paneling::Joint;

use crate::*;

const THICKNESS: f64 = 18.0;

/// A carcass's volume, 600 wide (X), 400 deep (Y), 300 high (Z), drawn at the origin: its
/// occurrence.
pub(super) fn carcass(h: &mut History) -> Id {
    let root = h.document().root();
    let primitive = Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(600.0, 400.0, 300.0) };
    h.apply(Operation::AddPrimitive { context: root, primitive, placement: DAffine3::IDENTITY, material: None }).unwrap().created[0]
}

/// The faces of the part `part` by their names, each with its outward normal: as the paneling
/// names a source of one body (`slab_names`, a leaf named under its body's id).
fn faces(h: &History, part: Id) -> Vec<(FaceTag, DVec3)> {
    let p = h.document().part(part).unwrap();
    let tags = source_face_tags(p);
    let (mesh, records) = p.shape().panel_mesh().unwrap();
    (0..mesh.faces.len())
        .map(|f| {
            let ring = &mesh.faces[f];
            let n = (0..ring.len()).map(|i| mesh.points[ring[i]].cross(mesh.points[ring[(i + 1) % ring.len()]])).sum::<DVec3>().normalize();
            (tags[records[f] as usize][0].clone(), n)
        })
        .collect()
}

/// The name of the face of `part` whose outward normal is `n`.
fn face(all: &[(FaceTag, DVec3)], n: DVec3) -> FaceTag {
    all.iter().find(|(_, m)| m.distance(n) < 1e-9).map(|(t, _)| t.clone()).expect("a face")
}

/// A carcass with no front: its sides first (they run through), its bottom and top between,
/// its back last.
pub(super) fn open_carcass(h: &History, part: Id) -> Paneling {
    let all = faces(h, part);
    let faces = [DVec3::NEG_X, DVec3::X, DVec3::NEG_Z, DVec3::Z, DVec3::Y].map(|n| face(&all, n)).to_vec();
    Paneling { faces, thickness: THICKNESS, outward: false, joint: Joint::Flat, joints: Vec::new(), reuse: true, mirrored: true }
}

fn panel(h: &mut History, occurrence: Id, p: Paneling) -> Result<Outcome> {
    h.apply(Operation::Generate {
        kept: Vec::new(),
        removed: Vec::new(),
        targets: vec![(EntityPath::root(occurrence), GeneratorKind::Paneling(p))],
        scope: Scope::This,
    })
}

/// The box of `solid`'s corners placed by `t`.
fn placed_box(solid: &Solid, t: &DAffine3) -> (DVec3, DVec3) {
    let r = solid.record();
    r.vertices
        .iter()
        .map(|v| t.transform_point3(DVec3::from_array(v.point)))
        .fold((DVec3::splat(f64::MAX), DVec3::splat(f64::MIN)), |(lo, hi), p| (lo.min(p), hi.max(p)))
}

/// Each occurrence of the module the model's occurrence `occurrence` places: its part and its
/// box in the world.
fn panels(h: &History, occurrence: Id) -> Vec<(Id, (DVec3, DVec3))> {
    let d = h.document();
    let module = d.resolve(&EntityPath::root(occurrence)).unwrap();
    d.module(module.component)
        .unwrap()
        .children()
        .iter()
        .map(|o| (o.component, placed_box(d.part(o.component).unwrap().shape(), &(module.transform * o.transform))))
        .collect()
}

fn near(a: (DVec3, DVec3), lo: [f64; 3], hi: [f64; 3]) -> bool {
    a.0.distance(DVec3::from_array(lo)) < 1e-6 && a.1.distance(DVec3::from_array(hi)) < 1e-6
}

/// The panel whose world box is `lo`–`hi`, by its part.
fn at(all: &[(Id, (DVec3, DVec3))], lo: [f64; 3], hi: [f64; 3]) -> Id {
    all.iter().find(|(_, b)| near(*b, lo, hi)).map(|(p, _)| *p).unwrap_or_else(|| panic!("no panel at {lo:?} {hi:?}: {all:?}"))
}

#[test]
fn a_carcass_is_lined_by_its_panels_equal_ones_sharing_a_part() {
    let mut h = History::new(Document::new());
    let o = carcass(&mut h);
    let part = h.document().resolve(&EntityPath::root(o)).unwrap().component;
    let p = open_carcass(&h, part);
    panel(&mut h, o, p).unwrap();
    let d = h.document();
    let module = d.resolve(&EntityPath::root(o)).unwrap().component;
    assert!(d.component(module).unwrap().name.starts_with(&t!("generator.paneling_name")));
    let all = panels(&h, o);
    assert_eq!(all.len(), 5);
    // The sides run through, the bottom and top between them, the back between all four.
    let left = at(&all, [0.0, 0.0, 0.0], [18.0, 400.0, 300.0]);
    let right = at(&all, [582.0, 0.0, 0.0], [600.0, 400.0, 300.0]);
    let bottom = at(&all, [18.0, 0.0, 0.0], [582.0, 400.0, 18.0]);
    let top = at(&all, [18.0, 0.0, 282.0], [582.0, 400.0, 300.0]);
    let back = at(&all, [18.0, 382.0, 18.0], [582.0, 400.0, 282.0]);
    // Equal panels share a part: the sides, mirrored; the bottom and top.
    assert_eq!(left, right);
    assert_eq!(bottom, top);
    assert!(back != left && back != bottom && left != bottom);
    let g = d.generator_of(left).unwrap().0;
    assert_eq!(g.outputs.len(), 5);
    // Each part made in its own axes: its thickness along blue.
    for part in [left, bottom, back] {
        let (lo, hi) = placed_box(d.part(part).unwrap().shape(), &DAffine3::IDENTITY);
        assert!(((hi - lo).z - THICKNESS).abs() < 1e-6, "{lo} {hi}");
    }
}

/// A carcass's paneling, each panel computed and named as a preview would (no candidates),
/// remembered: the history, the carcass, its paneling, its part's solid and names, the panels
/// remembered, and the operation making them.
struct Previewed {
    h: History,
    o: Id,
    p: Paneling,
    shape: std::sync::Arc<Solid>,
    given: kernel::SlabNames,
    remembered: Vec<std::sync::Arc<Solid>>,
    op: Operation,
}

fn previewed_carcass() -> Previewed {
    let mut h = History::new(Document::new());
    let o = carcass(&mut h);
    let part = h.document().resolve(&EntityPath::root(o)).unwrap().component;
    let shape = h.document().part(part).unwrap().shape().clone();
    let p = open_carcass(&h, part);
    let given = slab_names(h.document().part(part).unwrap(), false);
    let kernel::SlabNames::Leaf { body, recipe } = &given else { panic!("a carcass, one body: {given:?}") };
    let names = kernel::names::InputNames::Map(kernel::names::leaf_map(shape.record(), recipe.as_ref(), *body));
    let mut remembered = Vec::new();
    for key in &p.faces {
        let task = p.task(key.clone(), Vec::new());
        let (panel, faces, made) = shape.panel_named(&names, &task).unwrap();
        let panel = std::sync::Arc::new(panel);
        let display = panel.display().map_err(|e| e.to_string());
        remember_panel(&shape, &given, &task, panel.clone(), display, faces, made.frame);
        remembered.push(panel);
    }
    let op = Operation::Generate {
        kept: Vec::new(),
        removed: Vec::new(),
        targets: vec![(EntityPath::root(o), GeneratorKind::Paneling(p.clone()))],
        scope: Scope::This,
    };
    Previewed { h, o, p, shape, given, remembered, op }
}

/// The panels a preview made, remembered: the operation takes them as they are, built no
/// more — asking the kernel only which candidate each is equal to
/// (docs/decisions/0078-generators-parts-made-from-a-source.md).
#[test]
fn panels_previewed_are_taken_as_they_are() {
    let Previewed { mut h, o, p, remembered, op, .. } = previewed_carcass();
    let Ok(Prepared::Kernel(job, _)) = h.document().prepare(&op) else { panic!("which panels are equal, asked of the kernel") };
    assert!(job.tasks.iter().all(|t| matches!(t, kernel::Task::PanelMade { .. })), "a panel built again: {:?}", job.tasks);
    // Made: the parts the preview's solids, equal ones sharing a part as ever.
    panel(&mut h, o, p.clone()).unwrap();
    let all = panels(&h, o);
    let left = at(&all, [0.0, 0.0, 0.0], [18.0, 400.0, 300.0]);
    let right = at(&all, [582.0, 0.0, 0.0], [600.0, 400.0, 300.0]);
    let bottom = at(&all, [18.0, 0.0, 0.0], [582.0, 400.0, 18.0]);
    let top = at(&all, [18.0, 0.0, 282.0], [582.0, 400.0, 300.0]);
    assert_eq!(left, right);
    assert_eq!(bottom, top);
    let d = h.document();
    for part in [left, bottom] {
        let made = d.part(part).unwrap().shape();
        assert!(remembered.iter().any(|r| std::sync::Arc::ptr_eq(r, made)), "a part's solid built again");
    }
    // Reuse off, no candidates: nothing asked of the kernel at all.
    let mut h = History::new(Document::new());
    let o = carcass(&mut h);
    let op = Operation::Generate {
        kept: Vec::new(),
        removed: Vec::new(),
        targets: vec![(EntityPath::root(o), GeneratorKind::Paneling(Paneling { reuse: false, ..p }))],
        scope: Scope::This,
    };
    assert!(matches!(h.document().prepare(&op), Ok(Prepared::Done(_))), "the kernel asked again");
}

/// The panels a preview made, forgotten between the operation's two passes (another document's
/// previews): the second pass takes what the first did.
#[test]
fn panels_previewed_and_forgotten_between_the_passes_are_still_taken() {
    let Previewed { h, p, shape, given, remembered, op, .. } = previewed_carcass();
    let Ok(Prepared::Kernel(job, previewed)) = h.document().prepare(&op) else { panic!("which panels are equal, asked of the kernel") };
    let outputs = kernel::run(&job).unwrap();
    for k in 0..80 {
        let task = kernel::paneling::PanelTask { thickness: 1.0 + f64::from(k), ..p.task(p.faces[0].clone(), Vec::new()) };
        let empty = std::sync::Arc::new(kernel::Solid::empty());
        remember_panel(&shape, &given, &task, empty, Err(String::new()), None, DAffine3::IDENTITY);
    }
    let applied = h.document().commit(&op, outputs, previewed).expect("the second pass as the first");
    let made: Vec<_> =
        applied.document.generators()[0].outputs.iter().map(|o| applied.document.part(o.part).unwrap().shape().clone()).collect();
    assert!(made.iter().all(|m| remembered.iter().any(|r| std::sync::Arc::ptr_eq(r, m))), "a panel built again");
}

/// The path into the source of the generator of the module the model's occurrence `occurrence`
/// places: through its first occurrence's part, by its generated body (its root).
fn into_source(h: &History, occurrence: Id) -> EntityPath {
    let d = h.document();
    let module = d.resolve(&EntityPath::root(occurrence)).unwrap().component;
    let first = &d.module(module).unwrap().children()[0];
    let p = d.part(first.component).unwrap();
    EntityPath::new(vec![occurrence], first.id).in_composition(vec![p.children[0].id])
}

#[test]
fn a_carcass_widened_moves_its_panels_with_it() {
    let mut h = History::new(Document::new());
    let o = carcass(&mut h);
    let part = h.document().resolve(&EntityPath::root(o)).unwrap().component;
    let p = open_carcass(&h, part);
    panel(&mut h, o, p).unwrap();
    // Stretched 100 wider across its middle: its source stretched, its faces kept.
    h.apply(Operation::Stretch {
        context: Vec::new(),
        occurrences: vec![o],
        frame: DAffine3::IDENTITY,
        axis: DVec3::X,
        cuts: vec![300.0],
        moves: vec![0.0, 100.0],
        scope: Scope::All,
        cutters: None,
    })
    .unwrap();
    let all = panels(&h, o);
    let left = at(&all, [0.0, 0.0, 0.0], [18.0, 400.0, 300.0]);
    let right = at(&all, [682.0, 0.0, 0.0], [700.0, 400.0, 300.0]);
    let bottom = at(&all, [18.0, 0.0, 0.0], [682.0, 400.0, 18.0]);
    let top = at(&all, [18.0, 0.0, 282.0], [682.0, 400.0, 300.0]);
    at(&all, [18.0, 382.0, 18.0], [682.0, 400.0, 282.0]);
    assert_eq!(left, right);
    assert_eq!(bottom, top);
}

#[test]
fn the_parts_of_a_paneling_are_numbered_in_order() {
    let mut h = History::new(Document::new());
    let o = carcass(&mut h);
    let part = h.document().resolve(&EntityPath::root(o)).unwrap().component;
    let base = crate::name_base(&h.document().component(part).unwrap().name).to_owned();
    let p = open_carcass(&h, part);
    panel(&mut h, o, p).unwrap();
    let d = h.document();
    let names: Vec<String> = d.generators()[0].outputs.iter().map(|x| d.component(x.part).unwrap().name.clone()).collect();
    // The sides share one part, the bottom and the top another: no number left out.
    let n = |k: u32| format!("{base}#{k}");
    assert_eq!(names, [n(1), n(1), n(2), n(2), n(3)]);
}

#[test]
fn a_panel_no_longer_equal_gets_a_part_of_its_own() {
    let mut h = History::new(Document::new());
    let o = carcass(&mut h);
    let part = h.document().resolve(&EntityPath::root(o)).unwrap().component;
    let p = open_carcass(&h, part);
    panel(&mut h, o, p).unwrap();
    let before = h.document().components.len();
    // The left side 100 higher: a block on the source's top, at its left.
    let target = into_source(&h, o);
    let primitive = Primitive::Box { origin: DVec3::new(0.0, 0.0, 300.0), size: DVec3::new(100.0, 400.0, 100.0) };
    h.apply(Operation::AddBody { target, primitive, placement: DAffine3::IDENTITY, sign: Sign::Positive, scope: Scope::All }).unwrap();
    let all = panels(&h, o);
    let left = at(&all, [0.0, 0.0, 0.0], [18.0, 400.0, 400.0]);
    let right = at(&all, [582.0, 0.0, 0.0], [600.0, 400.0, 300.0]);
    assert_ne!(left, right, "the sides differ: each its own part");
    // The top, shorter by the block, no longer the bottom's equal either.
    let bottom = at(&all, [18.0, 0.0, 0.0], [582.0, 400.0, 18.0]);
    let top = at(&all, [100.0, 0.0, 282.0], [582.0, 400.0, 300.0]);
    assert_ne!(bottom, top);
    assert_eq!(h.document().components.len(), before + 2);
    // Undone in one step: shared again.
    assert!(h.undo());
    let all = panels(&h, o);
    assert_eq!(at(&all, [0.0, 0.0, 0.0], [18.0, 400.0, 300.0]), at(&all, [582.0, 0.0, 0.0], [600.0, 400.0, 300.0]));
}

#[test]
fn equal_panels_apart_when_reuse_is_off() {
    let mut h = History::new(Document::new());
    let o = carcass(&mut h);
    let part = h.document().resolve(&EntityPath::root(o)).unwrap().component;
    let p = Paneling { reuse: false, ..open_carcass(&h, part) };
    panel(&mut h, o, p).unwrap();
    let all = panels(&h, o);
    let parts: std::collections::BTreeSet<Id> = all.iter().map(|(p, _)| *p).collect();
    assert_eq!(parts.len(), 5);
}

/// One face lined: the part itself becomes its panel, placed where it lies, in its own axes.
#[test]
fn one_face_lined_makes_the_part_its_panel() {
    let mut h = History::new(Document::new());
    let o = carcass(&mut h);
    let part = h.document().resolve(&EntityPath::root(o)).unwrap().component;
    let all = faces(&h, part);
    let p = Paneling { faces: vec![face(&all, DVec3::NEG_Z)], ..open_carcass(&h, part) };
    panel(&mut h, o, p).unwrap();
    let d = h.document();
    let placed = d.resolve(&EntityPath::root(o)).unwrap();
    assert_eq!(placed.component, part);
    let b = placed_box(d.part(part).unwrap().shape(), &placed.transform);
    assert!(near(b, [0.0, 0.0, 0.0], [600.0, 400.0, 18.0]), "{b:?}");
}

#[test]
fn a_paneling_with_no_face_is_refused() {
    let mut h = History::new(Document::new());
    let o = carcass(&mut h);
    let part = h.document().resolve(&EntityPath::root(o)).unwrap().component;
    let p = Paneling { faces: Vec::new(), ..open_carcass(&h, part) };
    assert!(matches!(panel(&mut h, o, p), Err(Error::Invalid(Refusal::BadGenerator))));
}

/// The carcass's top cut in two by a groove across it: both pieces keep the top's name, so
/// neither has a name of its own — not offered (`own_names`), and a paneling naming
/// it refused, whose panel would line the first piece only.
#[test]
fn a_face_the_part_does_not_tell_from_another_is_refused() {
    let mut h = History::new(Document::new());
    let o = carcass(&mut h);
    let part = h.document().resolve(&EntityPath::root(o)).unwrap().component;
    let top = face(&faces(&h, part), DVec3::Z);
    let primitive = Primitive::Box { origin: DVec3::new(250.0, -10.0, 280.0), size: DVec3::new(100.0, 420.0, 30.0) };
    let target = EntityPath::root(o);
    h.apply(Operation::AddBody { target, primitive, placement: DAffine3::IDENTITY, sign: Sign::Negative, scope: Scope::All }).unwrap();
    let p = h.document().part(part).unwrap();
    let tags = source_face_tags(p);
    let names = own_names(&tags);
    let pieces: Vec<usize> = (0..tags.len()).filter(|&f| tags[f].contains(&top)).collect();
    assert_eq!(pieces.len(), 2, "the top in two pieces: {tags:?}");
    assert!(pieces.iter().all(|&f| names[f].is_none()), "{names:?}");
    // Every other face keeps a name of its own.
    assert_eq!(names.iter().filter(|n| n.is_some()).count(), tags.len() - 2, "{names:?}");
    let p = Paneling { faces: vec![top], ..open_carcass(&h, part) };
    assert!(matches!(panel(&mut h, o, p), Err(Error::Invalid(Refusal::SharedFaceName))));
}

/// A paneling changed (« Modifier le panneautage »): a face added gets its panel, sharing the
/// part of the one it is equal to; a face taken out takes out its panel only, not the part it
/// shared.
#[test]
fn a_paneling_changed_adds_and_takes_out_its_panels() {
    let mut h = History::new(Document::new());
    let o = carcass(&mut h);
    let part = h.document().resolve(&EntityPath::root(o)).unwrap().component;
    let p = open_carcass(&h, part);
    let all_faces = faces(&h, part);
    panel(&mut h, o, p.clone()).unwrap();
    let generator = {
        let all = panels(&h, o);
        h.document().generator_of(all[0].0).unwrap().0.id
    };
    // The front added, last: between all four, the back's equal.
    let mut with_front = p.clone();
    with_front.faces.push(face(&all_faces, DVec3::NEG_Y));
    h.apply(Operation::SetGenerator { generator, kind: GeneratorKind::Paneling(with_front.clone()) }).unwrap();
    let all = panels(&h, o);
    assert_eq!(all.len(), 6);
    let back = at(&all, [18.0, 382.0, 18.0], [582.0, 400.0, 282.0]);
    let front = at(&all, [18.0, 0.0, 18.0], [582.0, 18.0, 282.0]);
    assert_eq!(front, back);
    // The top taken out: its occurrence goes, the bottom keeps the part they shared.
    let mut without_top = with_front.clone();
    without_top.faces.retain(|f| *f != face(&all_faces, DVec3::Z));
    h.apply(Operation::SetGenerator { generator, kind: GeneratorKind::Paneling(without_top) }).unwrap();
    let all = panels(&h, o);
    assert_eq!(all.len(), 5);
    let bottom = at(&all, [18.0, 0.0, 0.0], [582.0, 400.0, 18.0]);
    assert!(h.document().part(bottom).is_ok());
    assert!(all.iter().all(|(_, b)| !near(*b, [18.0, 0.0, 282.0], [582.0, 400.0, 300.0])));
}

/// A paneling saved and read back: its keys, its placements, the occurrences saying their key.
#[test]
fn a_paneling_is_read_back_as_saved() {
    let mut h = History::new(Document::new());
    let o = carcass(&mut h);
    let part = h.document().resolve(&EntityPath::root(o)).unwrap().component;
    let p = open_carcass(&h, part);
    panel(&mut h, o, p).unwrap();
    let d = Document::from_file(&h.document().to_file().unwrap()).unwrap();
    assert_eq!(d.generators(), h.document().generators());
    let module = |d: &Document| d.resolve(&EntityPath::root(o)).unwrap().component;
    assert_eq!(d.module(module(&d)).unwrap().children(), h.document().module(module(h.document())).unwrap().children());
}

/// What a stretch's preview draws of a carcass panelled: its source once, where it lies, the
/// stretch in its axes, and the five panels it reaches.
#[test]
fn a_stretch_reaching_panels_reaches_their_source_once() {
    let mut h = History::new(Document::new());
    let o = carcass(&mut h);
    let part = h.document().resolve(&EntityPath::root(o)).unwrap().component;
    let p = open_carcass(&h, part);
    panel(&mut h, o, p).unwrap();
    let d = h.document();
    let reached = d.sources_stretched(&d.stretch_plan(&[], &[o], &DAffine3::IDENTITY, DVec3::X, &[300.0], &[0.0, 100.0]).unwrap()).unwrap();
    assert_eq!(reached.len(), 1);
    let r = &reached[0];
    assert_eq!(r.made.len(), 5);
    assert!(r.to_world.abs_diff_eq(DAffine3::IDENTITY, 1e-9), "{:?}", r.to_world);
    assert!(r.stretch.axis().abs_diff_eq(DVec3::X, 1e-9) && (r.stretch.move_at(500.0) - 100.0).abs() < 1e-9);
    // Its bottom lowered 100: the module's origin, at the bottom, goes down with it, the
    // source's top stretched up 100 relative to it, drawn 100 lower — its top kept, its bottom
    // at -100.
    let reached =
        d.sources_stretched(&d.stretch_plan(&[], &[o], &DAffine3::IDENTITY, DVec3::Z, &[150.0], &[-100.0, 0.0]).unwrap()).unwrap();
    let r = &reached[0];
    let at = |z: f64| r.to_world.transform_point3(DVec3::new(0.0, 0.0, z) + DVec3::Z * r.stretch.move_at(z)).z;
    assert!((at(0.0) + 100.0).abs() < 1e-9 && (at(300.0) - 300.0).abs() < 1e-9, "{} {}", at(0.0), at(300.0));
}

/// A panel of a paneling panelled again (chained): its source the panel, still made by the first
/// paneling; the panels made have volume — their source's faces named alike in both passes of the
/// operation, the panel computed in the same job — (reported 2026-12-11: empty), and follow when
/// either paneling changes.
#[test]
fn a_panel_panelled_again_makes_panels_that_follow() {
    let mut h = History::new(Document::new());
    let (o, first, again) = panelled_again(&mut h);
    let second = |h: &History| {
        h.document().generators().iter().find(|g| matches!(&*g.source.children, [b] if g.source.body_of(b).is_generated())).unwrap().clone()
    };
    let volumes = |h: &History| -> Vec<f64> {
        let d = h.document();
        second(h).outputs.iter().map(|out| d.part(out.part).unwrap().shape().volume().unwrap_or(0.0)).collect()
    };
    // The side panel 18 × 400 × 300 less the top's 18 (flat joint): its edges 10 thick, 18 × 282.
    let v = volumes(&h);
    assert_eq!(v.len(), 2);
    assert!(v.iter().all(|v| *v > 1.0), "empty panels: {v:?}");
    // The second paneling changed: 20 thick, its panels twice as thick.
    let g2 = second(&h);
    h.apply(Operation::SetGenerator { generator: g2.id, kind: GeneratorKind::Paneling(Paneling { thickness: 20.0, ..again }) }).unwrap();
    let w = volumes(&h);
    assert!(w.iter().zip(&v).all(|(w, v)| (w / v - 2.0).abs() < 0.2), "{w:?} {v:?}");
    // The first changed: its side panel 36 thick, the panels lining its edges follow.
    let g1 = h.document().generators().iter().find(|g| g.id != g2.id).unwrap().id;
    h.apply(Operation::SetGenerator { generator: g1, kind: GeneratorKind::Paneling(Paneling { thickness: 36.0, ..first.clone() }) })
        .unwrap();
    let x = volumes(&h);
    assert!(x.iter().zip(&w).all(|(x, w)| (x / w - 2.0).abs() < 0.2), "{x:?} {w:?}");
    // Where the side panel lies, 36 thick inward from the carcass's left face (x 0 to 36), its
    // panels lie: the module standing for it moved with it.
    let d = h.document();
    let within = |path: EntityPath| {
        let x = d.resolve(&path).unwrap();
        placed_box(d.part(x.component).unwrap().shape(), &(d.transform_of(&path.occurrences).unwrap() * x.transform))
    };
    let m = d.resolve(&EntityPath::root(o)).unwrap().component;
    let holder = d.module(m).unwrap().children().iter().find(|x| d.module(x.component).is_ok()).unwrap().clone();
    for x in d.module(holder.component).unwrap().children() {
        let (lo, hi) = within(EntityPath::new(vec![o, holder.id], x.id));
        assert!(lo.x > -1e-6 && hi.x < 36.0 + 1e-6, "a panel of the side off it: {lo} {hi}");
    }
    // Outward now: the side panel from x -36 to 0, its panels with it.
    let first = Paneling { thickness: 36.0, outward: true, ..first };
    h.apply(Operation::SetGenerator { generator: g1, kind: GeneratorKind::Paneling(first) }).unwrap();
    let d = h.document();
    let within = |path: EntityPath| {
        let x = d.resolve(&path).unwrap();
        placed_box(d.part(x.component).unwrap().shape(), &(d.transform_of(&path.occurrences).unwrap() * x.transform))
    };
    for x in d.module(holder.component).unwrap().children() {
        let (lo, hi) = within(EntityPath::new(vec![o, holder.id], x.id));
        assert!(lo.x > -36.0 - 1e-6 && hi.x < 1e-6, "a panel of the side off it: {lo} {hi}");
    }
    // The carcass stretched 100 higher: the side face's middle 50 up, the panel's axes with it;
    // the panels lining its edges with it, together from the floor to 400.
    h.apply(Operation::Stretch {
        context: Vec::new(),
        occurrences: vec![o],
        frame: DAffine3::IDENTITY,
        axis: DVec3::Z,
        cuts: vec![150.0],
        moves: vec![0.0, 100.0],
        scope: Scope::All,
        cutters: None,
    })
    .unwrap();
    let d = h.document();
    let within = |path: EntityPath| {
        let x = d.resolve(&path).unwrap();
        placed_box(d.part(x.component).unwrap().shape(), &(d.transform_of(&path.occurrences).unwrap() * x.transform))
    };
    let boxes: Vec<(DVec3, DVec3)> =
        d.module(holder.component).unwrap().children().iter().map(|x| within(EntityPath::new(vec![o, holder.id], x.id))).collect();
    let low = boxes.iter().map(|b| b.0.z).fold(f64::MAX, f64::min);
    let high = boxes.iter().map(|b| b.1.z).fold(f64::MIN, f64::max);
    assert!(low.abs() < 1e-6 && (high - 400.0).abs() < 1e-6, "the side's panels off it: {boxes:?}");
}

/// A carcass panelled on its left side and its top, its side panel panelled again on two
/// opposite edges: its occurrence, the two panelings.
fn panelled_again(h: &mut History) -> (Id, Paneling, Paneling) {
    let o = carcass(h);
    let part = h.document().resolve(&EntityPath::root(o)).unwrap().component;
    let all = faces(h, part);
    let first = Paneling {
        faces: vec![face(&all, DVec3::NEG_X), face(&all, DVec3::Z)],
        thickness: THICKNESS,
        outward: false,
        joint: Joint::Flat,
        joints: Vec::new(),
        reuse: true,
        mirrored: true,
    };
    panel(h, o, first.clone()).unwrap();
    let d = h.document();
    let module = d.resolve(&EntityPath::root(o)).unwrap().component;
    let side = d.module(module).unwrap().children()[0].clone();
    // Two opposite edges of the side panel (its normals ±Y in its own axes).
    let side_faces = faces(h, side.component);
    let again = Paneling {
        faces: vec![face(&side_faces, DVec3::Y), face(&side_faces, DVec3::NEG_Y)],
        thickness: 10.0,
        outward: false,
        joint: Joint::Flat,
        joints: Vec::new(),
        reuse: false,
        mirrored: true,
    };
    h.apply(Operation::Generate {
        kept: Vec::new(),
        removed: Vec::new(),
        targets: vec![(EntityPath::new(vec![o], side.id), GeneratorKind::Paneling(again.clone()))],
        scope: Scope::This,
    })
    .unwrap();
    (o, first, again)
}

/// The boxes, in the world, of the parts the module standing for the side panel of
/// [`panelled_again`] places.
fn side_panels(h: &History, o: Id) -> Vec<(DVec3, DVec3)> {
    let d = h.document();
    let m = d.resolve(&EntityPath::root(o)).unwrap().component;
    let holder = d.module(m).unwrap().children().iter().find(|x| d.module(x.component).is_ok()).unwrap().clone();
    d.module(holder.component)
        .unwrap()
        .children()
        .iter()
        .map(|x| {
            let path = EntityPath::new(vec![o, holder.id], x.id);
            let at = d.transform_of(&path.occurrences).unwrap() * x.transform;
            placed_box(d.part(x.component).unwrap().shape(), &at)
        })
        .collect()
}

/// A carcass whose side panel is panelled again, stretched from below: the module standing for
/// the side panel is not moved by the stretch, only with the side panel when its generator makes
/// it again — the panels lining its edges from -100 to 300, not twice lower (reported
/// 2026-12-12).
#[test]
fn a_panel_panelled_again_follows_a_stretch_once() {
    let mut h = History::new(Document::new());
    let (o, _, _) = panelled_again(&mut h);
    h.apply(Operation::Stretch {
        context: Vec::new(),
        occurrences: vec![o],
        frame: DAffine3::IDENTITY,
        axis: DVec3::NEG_Z,
        cuts: vec![-150.0],
        moves: vec![0.0, 100.0],
        scope: Scope::All,
        cutters: None,
    })
    .unwrap();
    let boxes = side_panels(&h, o);
    let low = boxes.iter().map(|b| b.0.z).fold(f64::MAX, f64::min);
    let high = boxes.iter().map(|b| b.1.z).fold(f64::MIN, f64::max);
    assert!((low + 100.0).abs() < 1e-6 && (high - 300.0).abs() < 1e-6, "the side's panels off it: {boxes:?}");
}

/// A panelled carcass lying above a stretch's cut is only moved: its panels with it, once —
/// their source unchanged, the module holding them carrying them.
#[test]
fn a_paneling_moved_whole_by_a_stretch_moves_once() {
    let mut h = History::new(Document::new());
    let (o, _, _) = panelled_again(&mut h);
    h.apply(Operation::Stretch {
        context: Vec::new(),
        occurrences: vec![o],
        frame: DAffine3::IDENTITY,
        axis: DVec3::Z,
        cuts: vec![-50.0],
        moves: vec![0.0, 100.0],
        scope: Scope::All,
        cutters: None,
    })
    .unwrap();
    let boxes = side_panels(&h, o);
    let low = boxes.iter().map(|b| b.0.z).fold(f64::MAX, f64::min);
    let high = boxes.iter().map(|b| b.1.z).fold(f64::MIN, f64::max);
    assert!((low - 100.0).abs() < 1e-6 && (high - 400.0).abs() < 1e-6, "the side's panels off it: {boxes:?}");
}

/// The carcass's two sides, equal, one part placed mirrored: its occurrence, the module's, the
/// generator.
fn two_sides(h: &mut History, extra: &[DVec3]) -> (Id, Id, Paneling) {
    let o = carcass(h);
    let part = h.document().resolve(&EntityPath::root(o)).unwrap().component;
    let all = faces(h, part);
    let faces = [DVec3::NEG_X, DVec3::X].iter().chain(extra).map(|n| face(&all, *n)).collect();
    let p = Paneling { faces, thickness: THICKNESS, outward: false, joint: Joint::Flat, joints: Vec::new(), reuse: true, mirrored: true };
    panel(h, o, p.clone()).unwrap();
    let module = h.document().resolve(&EntityPath::root(o)).unwrap().component;
    (o, module, p)
}

/// « Rendre unique » on one of two equal panels sharing a part: separated, not detached — the
/// copy made for its key by the generator, which still remakes both (docs/model/generators.md).
#[test]
fn a_shared_panel_made_unique_keeps_its_generator() {
    let mut h = History::new(Document::new());
    let (_, module, p) = two_sides(&mut h, &[]);
    let occurrences = h.document().module(module).unwrap().children().to_vec();
    assert_eq!(occurrences[0].component, occurrences[1].component, "one part, shared");
    h.apply(Operation::MakeUnique { context: module, occurrence: occurrences[1].id }).unwrap();
    let d = h.document();
    let copy = d.module(module).unwrap().child(occurrences[1].id).unwrap().clone();
    assert_ne!(copy.component, occurrences[0].component);
    assert_eq!(copy.key, None);
    let g = d.generators()[0].clone();
    assert_eq!(g.outputs.iter().map(|o| o.part).collect::<Vec<_>>(), [occurrences[0].component, copy.component]);
    let made = |d: &Document, part: Id| d.part(part).unwrap().bodies.iter().any(|x| x.is_generated());
    assert!(made(d, copy.component), "still made");
    // Thicker: both follow.
    let v = d.part(copy.component).unwrap().shape().volume().unwrap();
    h.apply(Operation::SetGenerator { generator: g.id, kind: GeneratorKind::Paneling(Paneling { thickness: 36.0, ..p }) }).unwrap();
    let d = h.document();
    for part in [occurrences[0].component, copy.component] {
        let w = d.part(part).unwrap().shape().volume().unwrap();
        assert!((w / v - 2.0).abs() < 1e-6, "{w} {v}");
    }
}

/// A part made shared by two equal panels, panelled again, then the two no longer equal (the top
/// laid between them, one shortened): the second paneling copied for the one that changed, each
/// side lined by panels of its own size (reported 2026-12-11: both by the last one's).
#[test]
fn a_shared_panel_panelled_again_splits_when_no_longer_equal() {
    let mut h = History::new(Document::new());
    let (o, module, p) = two_sides(&mut h, &[]);
    let side = h.document().module(module).unwrap().children()[0].clone();
    let side_faces = faces(&h, side.component);
    let edges = Paneling {
        faces: vec![face(&side_faces, DVec3::Y), face(&side_faces, DVec3::NEG_Y)],
        thickness: 10.0,
        outward: false,
        joint: Joint::Flat,
        joints: Vec::new(),
        reuse: false,
        mirrored: true,
    };
    h.apply(Operation::Generate {
        kept: Vec::new(),
        removed: Vec::new(),
        targets: vec![(EntityPath::new(vec![o], side.id), GeneratorKind::Paneling(edges))],
        scope: Scope::All,
    })
    .unwrap();
    assert_eq!(h.document().generators().len(), 2);
    // Thicker, the sides still equal: the split tried undone, one second paneling, one module.
    let g1 = h.document().generators()[0].id;
    h.apply(Operation::SetGenerator { generator: g1, kind: GeneratorKind::Paneling(Paneling { thickness: 36.0, ..p.clone() }) }).unwrap();
    let d = h.document();
    assert_eq!(d.generators().len(), 2, "still one second paneling");
    let held: std::collections::BTreeSet<Id> = d.module(module).unwrap().children().iter().map(|x| x.component).collect();
    assert_eq!(held.len(), 1, "one module for both sides: {held:?}");
    // The top between the sides, after the left one: the right one shortened by it.
    let g1 = h.document().generators()[0].clone();
    let carcass_faces: Vec<(FaceTag, DVec3)> = {
        let source = &g1.source;
        let tags = source_face_tags(source);
        let (mesh, records) = source.shape().panel_mesh().unwrap();
        (0..mesh.faces.len())
            .map(|f| {
                let ring = &mesh.faces[f];
                let n =
                    (0..ring.len()).map(|i| mesh.points[ring[i]].cross(mesh.points[ring[(i + 1) % ring.len()]])).sum::<DVec3>().normalize();
                (tags[records[f] as usize][0].clone(), n)
            })
            .collect()
    };
    let faces = vec![face(&carcass_faces, DVec3::NEG_X), face(&carcass_faces, DVec3::Z), face(&carcass_faces, DVec3::X)];
    h.apply(Operation::SetGenerator { generator: g1.id, kind: GeneratorKind::Paneling(Paneling { faces, thickness: 36.0, ..p }) }).unwrap();
    let d = h.document();
    assert_eq!(d.generators().len(), 3, "the second paneling copied for the side that changed");
    // Each side's edge panels, up to its top: the left's 300, the right's under the top, 264.
    let holders: Vec<ComponentOccurrence> =
        d.module(module).unwrap().children().iter().filter(|x| d.module(x.component).is_ok()).cloned().collect();
    assert_eq!(holders.len(), 2);
    assert_ne!(holders[0].component, holders[1].component, "a module of its own for each side");
    let heights: Vec<f64> = holders
        .iter()
        .map(|x| {
            let t = d.transform_of(&[o, x.id]).unwrap();
            d.module(x.component)
                .unwrap()
                .children()
                .iter()
                .map(|y| {
                    let (lo, hi) = placed_box(d.part(y.component).unwrap().shape(), &(t * y.transform));
                    let _ = lo;
                    hi.z
                })
                .fold(0.0, f64::max)
        })
        .collect();
    let mut heights = heights;
    heights.sort_by(f64::total_cmp);
    assert!((heights[0] - 264.0).abs() < 1e-6 && (heights[1] - 300.0).abs() < 1e-6, "the sides' edges: {heights:?}");
}

/// One of two equal panels sharing a part sliced alone (« Celui-ci »), then cut alone: the
/// generator made takes that panel's key along, its source still made by the paneling — as
/// « Rendre unique » separates it — and both follow it (reported 2026-12-12: the source frozen).
#[test]
fn a_shared_panel_sliced_alone_keeps_its_source_made() {
    for dropped in [vec![], vec![1]] {
        let mut h = History::new(Document::new());
        let (o, module, p) = two_sides(&mut h, &[]);
        let sides = h.document().module(module).unwrap().children().to_vec();
        let shared = sides[0].component;
        let slice = Slice {
            frame: frame_across(DVec3::ZERO, DVec3::Z),
            cuts: vec![skraft_kernel::Bound::Extent { fraction: 0.5, offset: 0.0 }],
            dropped: dropped.clone(),
            reuse: false,
        };
        h.apply(Operation::Generate {
            kept: Vec::new(),
            removed: Vec::new(),
            targets: vec![(EntityPath::new(vec![o], sides[1].id), GeneratorKind::Slice(slice))],
            scope: Scope::This,
        })
        .unwrap();
        let d = h.document();
        let panels = d.generators()[0].clone();
        let sliced = d.generators()[1].clone();
        assert_eq!(d.module(module).unwrap().child(sides[0].id).unwrap().component, shared, "the other side left");
        assert_eq!(panels.outputs.iter().map(|x| x.part).collect::<Vec<_>>(), [shared, sliced.id], "{dropped:?}: the key taken along");
        assert!(sliced.source.bodies.iter().any(|x| x.is_generated()), "{dropped:?}: the source still made");
        // Thicker: the side left and the slices follow.
        let volumes = |d: &Document| -> Vec<f64> {
            [shared]
                .into_iter()
                .chain(sliced.outputs.iter().map(|x| x.part))
                .map(|x| d.part(x).unwrap().shape().volume().unwrap())
                .collect()
        };
        let before = volumes(d);
        h.apply(Operation::SetGenerator { generator: panels.id, kind: GeneratorKind::Paneling(Paneling { thickness: 36.0, ..p }) })
            .unwrap();
        for (w, v) in volumes(h.document()).iter().zip(&before) {
            assert!((w / v - 2.0).abs() < 1e-6, "{dropped:?}: {w} {v}");
        }
    }
}

/// A body added to one of two equal panels sharing a part, « Celui-ci »: its copy still made by
/// the paneling for its key, as « Rendre unique » separates it (`separate`), and both follow it.
#[test]
fn a_shared_panel_changed_alone_keeps_its_generator() {
    let mut h = History::new(Document::new());
    let (o, module, p) = two_sides(&mut h, &[]);
    let sides = h.document().module(module).unwrap().children().to_vec();
    let shared = sides[0].component;
    let primitive = Primitive::Box { origin: DVec3::ZERO, size: DVec3::splat(5.0) };
    h.apply(Operation::AddBody {
        target: EntityPath::new(vec![o], sides[1].id),
        primitive,
        placement: DAffine3::IDENTITY,
        sign: Sign::Negative,
        scope: Scope::This,
    })
    .unwrap();
    let d = h.document();
    let copy = d.module(module).unwrap().child(sides[1].id).unwrap().component;
    assert_ne!(copy, shared, "a copy of its own");
    let g = d.generators()[0].clone();
    assert_eq!(g.outputs.iter().map(|x| x.part).collect::<Vec<_>>(), [shared, copy], "the key taken along");
    assert!(d.part(copy).unwrap().bodies.iter().any(|x| x.is_generated()), "still made");
    // Thicker: both sides follow.
    let v = [shared, copy].map(|x| d.part(x).unwrap().shape().volume().unwrap());
    h.apply(Operation::SetGenerator { generator: g.id, kind: GeneratorKind::Paneling(Paneling { thickness: 36.0, ..p }) }).unwrap();
    let d = h.document();
    let w = [shared, copy].map(|x| d.part(x).unwrap().shape().volume().unwrap());
    assert!((w[0] / v[0] - 2.0).abs() < 1e-6, "{w:?} {v:?}");
    assert!(w[1] > v[1] * 1.5, "the copy thicker too: {w:?} {v:?}");
}

/// A panelled carcass copied, one copy stretched under « Celle-ci »: its module made its own and
/// its panels with it — a generator of their own, its source stretched —, the other copy's
/// panels as they were (reported 2026-12-13: both stretched, the generator shared).
#[test]
fn a_paneling_copy_stretched_alone_gets_its_own_generator() {
    let mut h = History::new(Document::new());
    let o = carcass(&mut h);
    let part = h.document().resolve(&EntityPath::root(o)).unwrap().component;
    let p = open_carcass(&h, part);
    panel(&mut h, o, p).unwrap();
    let root = h.document().root();
    let t = DAffine3::from_translation(DVec3::Y * 1000.0);
    let o2 = h.apply(Operation::Duplicate { context: root, entities: vec![o], transform: t }).unwrap().created[0];
    let before = panels(&h, o2);
    h.apply(Operation::Stretch {
        context: Vec::new(),
        occurrences: vec![o],
        frame: DAffine3::IDENTITY,
        axis: DVec3::X,
        cuts: vec![300.0],
        moves: vec![0.0, 100.0],
        scope: Scope::This,
        cutters: None,
    })
    .unwrap();
    let wide = |boxes: &[(Id, (DVec3, DVec3))]| boxes.iter().map(|(_, b)| b.1.x).fold(f64::MIN, f64::max);
    assert!((wide(&panels(&h, o)) - 700.0).abs() < 1e-6, "{:?}", panels(&h, o));
    assert_eq!(panels(&h, o2), before, "the other copy's panels changed");
    let d = h.document();
    assert_eq!(d.generators().len(), 2);
    let module = |occ: Id| d.resolve(&EntityPath::root(occ)).unwrap().component;
    assert_ne!(module(o), module(o2));
    assert_ne!(d.module_generator(module(o)), d.module_generator(module(o2)));
}

/// Two copies of a paneled carcass side by side, each widened by a cutter of its own: one
/// change of their source, the second only pushed along by the first's widening — one
/// generator still, both carcasses 100 wider, the second 100 further (docs/model/twins.md).
#[test]
fn paneled_copies_widened_alike_by_two_cutters_share_their_generator() {
    let mut h = History::new(Document::new());
    let o = carcass(&mut h);
    let part = h.document().resolve(&EntityPath::root(o)).unwrap().component;
    let p = open_carcass(&h, part);
    panel(&mut h, o, p).unwrap();
    let root = h.document().root();
    let t = DAffine3::from_translation(DVec3::X * 1000.0);
    let o2 = h.apply(Operation::Duplicate { context: root, entities: vec![o], transform: t }).unwrap().created[0];
    h.apply(Operation::Stretch {
        context: Vec::new(),
        occurrences: vec![o, o2],
        frame: DAffine3::IDENTITY,
        axis: DVec3::X,
        cuts: vec![300.0, 1300.0],
        moves: vec![0.0, 100.0, 200.0],
        scope: Scope::All,
        cutters: None,
    })
    .unwrap();
    let span = |occ: Id| {
        let boxes = panels(&h, occ);
        let lo = boxes.iter().map(|(_, b)| b.0.x).fold(f64::MAX, f64::min);
        let hi = boxes.iter().map(|(_, b)| b.1.x).fold(f64::MIN, f64::max);
        (lo, hi)
    };
    let (a, b) = (span(o), span(o2));
    assert!((a.0 - 0.0).abs() < 1e-6 && (a.1 - 700.0).abs() < 1e-6, "{a:?}");
    assert!((b.0 - 1100.0).abs() < 1e-6 && (b.1 - 1800.0).abs() < 1e-6, "{b:?}");
    assert_eq!(h.document().generators().len(), 1, "one generator still");
}

/// The world box of the body `body` of the part `path` leads to.
fn body_box(h: &History, path: &EntityPath, body: Id) -> (DVec3, DVec3) {
    let d = h.document();
    let x = d.resolve(path).unwrap();
    let p = d.part(x.component).unwrap();
    let b = p.child(body).unwrap();
    placed_box(&p.body_of(b).solid, &(d.transform_of(&path.occurrences).unwrap() * x.transform * b.placement))
}

/// Whether the shape of the part `path` leads to is made with its body `body` where its recipe
/// places it ([`crate::testing::shape_follows`]).
fn shape_follows(h: &History, path: &EntityPath, body: Id) -> bool {
    let d = h.document();
    crate::testing::shape_follows(d.part(d.resolve(path).unwrap().component).unwrap(), body)
}

/// A block 10 × 20 × 30 drawn at the origin of the part `path` leads to: its body.
fn block(h: &mut History, path: &EntityPath) -> Id {
    let primitive = Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(10.0, 20.0, 30.0) };
    let op = Operation::AddBody { target: path.clone(), primitive, placement: DAffine3::IDENTITY, sign: Sign::Positive, scope: Scope::All };
    h.apply(op).unwrap().body_occurrences[0]
}

/// A panel's axes turning (its face's longest edge another, the first paneling 500 thick,
/// outward: the side panel's edges 400 × 500 then): what its part holds besides its panel keeps its
/// orientation in the world (docs/model/generators.md#recomputing).
#[test]
fn a_panel_whose_axes_turn_keeps_its_bodies_turned_alike() {
    let mut h = History::new(Document::new());
    let (o, first, _) = panelled_again(&mut h);
    let d = h.document();
    let m = d.resolve(&EntityPath::root(o)).unwrap().component;
    let holder = d.module(m).unwrap().children().iter().find(|x| d.module(x.component).is_ok()).unwrap().clone();
    let path = EntityPath::new(vec![o, holder.id], d.module(holder.component).unwrap().children()[0].id);
    let body = block(&mut h, &path);
    let (lo, hi) = body_box(&h, &path, body);
    let g1 =
        h.document().generators().iter().find(|g| matches!(&*g.source.children, [b] if !g.source.body_of(b).is_generated())).unwrap().id;
    h.apply(Operation::SetGenerator {
        generator: g1,
        kind: GeneratorKind::Paneling(Paneling { thickness: 500.0, outward: true, ..first }),
    })
    .unwrap();
    let (a, b) = body_box(&h, &path, body);
    assert!((b - a).abs_diff_eq(hi - lo, 1e-6), "turned: {:?} for {:?}", b - a, hi - lo);
    assert!(shape_follows(&h, &path, body), "the part's shape made with the body turned");
    // Undone: as it was.
    assert!(h.undo());
    let (a, b) = body_box(&h, &path, body);
    assert!(a.abs_diff_eq(lo, 1e-6) && b.abs_diff_eq(hi, 1e-6));
}

/// The carcass stretched 400 higher: its back face 600 × 700, its panel's red axis up then; the
/// block in the back's part keeps its orientation.
#[test]
fn a_carcass_stretched_past_its_width_keeps_its_panels_bodies_turned_alike() {
    let mut h = History::new(Document::new());
    let o = carcass(&mut h);
    let part = h.document().resolve(&EntityPath::root(o)).unwrap().component;
    let p = open_carcass(&h, part);
    panel(&mut h, o, p).unwrap();
    let d = h.document();
    let m = d.resolve(&EntityPath::root(o)).unwrap().component;
    let back = at(&panels(&h, o), [18.0, 382.0, 18.0], [582.0, 400.0, 282.0]);
    let path = EntityPath::new(vec![o], d.module(m).unwrap().children().iter().find(|x| x.component == back).unwrap().id);
    let body = block(&mut h, &path);
    let (lo, hi) = body_box(&h, &path, body);
    h.apply(Operation::Stretch {
        context: Vec::new(),
        occurrences: vec![o],
        frame: DAffine3::IDENTITY,
        axis: DVec3::Z,
        cuts: vec![150.0],
        moves: vec![0.0, 400.0],
        scope: Scope::All,
        cutters: None,
    })
    .unwrap();
    at(&panels(&h, o), [0.0, 0.0, 0.0], [18.0, 400.0, 700.0]);
    let (a, b) = body_box(&h, &path, body);
    assert!((b - a).abs_diff_eq(hi - lo, 1e-6), "turned: {:?} for {:?}", b - a, hi - lo);
    assert!(shape_follows(&h, &path, body), "the part's shape made with the body turned");
}

/// A thickness through the carcass (150 inward, its top and bottom meeting): the back gives no
/// panel, its part keeps its axes — not the source's — and finds its place again at 18.
#[test]
fn a_panel_gone_empty_keeps_its_axes() {
    let mut h = History::new(Document::new());
    let o = carcass(&mut h);
    let part = h.document().resolve(&EntityPath::root(o)).unwrap().component;
    let p = open_carcass(&h, part);
    panel(&mut h, o, p.clone()).unwrap();
    let transforms = |h: &History| {
        let d = h.document();
        let m = d.resolve(&EntityPath::root(o)).unwrap().component;
        d.module(m).unwrap().children().iter().map(|x| (x.id, x.transform)).collect::<Vec<_>>()
    };
    let back = at(&panels(&h, o), [18.0, 382.0, 18.0], [582.0, 400.0, 282.0]);
    let was = transforms(&h);
    let g = h.document().generators()[0].id;
    h.apply(Operation::SetGenerator { generator: g, kind: GeneratorKind::Paneling(Paneling { thickness: 150.0, ..p.clone() }) }).unwrap();
    assert!(h.document().part(back).unwrap().shape().is_empty(), "the back panel empty");
    let d = h.document();
    let m = d.resolve(&EntityPath::root(o)).unwrap().component;
    let occurrence = d.module(m).unwrap().children().iter().find(|x| x.component == back).unwrap().clone();
    let kept = was.iter().find(|(id, _)| *id == occurrence.id).unwrap().1;
    assert!(occurrence.transform.abs_diff_eq(kept, 1e-9), "{:?}", occurrence.transform);
    h.apply(Operation::SetGenerator { generator: g, kind: GeneratorKind::Paneling(p) }).unwrap();
    for ((_, a), (_, b)) in transforms(&h).iter().zip(&was) {
        assert!(a.abs_diff_eq(*b, 1e-9));
    }
}

/// A carcass's right side lined in place, its panel lined in place again on its top (one part
/// standing for both), then the carcass made 100 higher at its right through them: its source
/// stays where it is — and the part with it, alone, as drawn at the model's root or grouped
/// with another part (reported 2026-12-14: the source opened jumped; grouped, the whole module
/// moved). The part given other axes before (« Réorienter »): alike.
#[test]
fn a_source_changed_through_panelings_made_in_place_stays_where_it_is() {
    for (grouped, turned) in [(false, false), (true, false), (false, true)] {
        let mut h = History::new(Document::new());
        let o = carcass(&mut h);
        let root = h.document().root();
        let mut path = EntityPath::root(o);
        if grouped {
            let primitive = Primitive::Box { origin: DVec3::new(1000.0, 0.0, 0.0), size: DVec3::splat(100.0) };
            let other = h
                .apply(Operation::AddPrimitive { context: root, primitive, placement: DAffine3::IDENTITY, material: None })
                .unwrap()
                .created[0];
            let m = h.apply(Operation::Group { context: root, entities: vec![o, other], name: None }).unwrap().created[0];
            let d = h.document();
            let module = d.resolve(&EntityPath::root(m)).unwrap().component;
            let inner = d
                .module(module)
                .unwrap()
                .children()
                .iter()
                .find(|x| d.part(x.component).unwrap().shape().volume().unwrap() > 1e6)
                .unwrap()
                .id;
            path = EntityPath::new(vec![m], inner);
        }
        let line = |h: &mut History, n: DVec3| {
            let part = h.document().resolve(&path).unwrap().component;
            let all = faces(h, part);
            let p = Paneling {
                faces: vec![face(&all, n)],
                thickness: THICKNESS,
                outward: false,
                joint: Joint::Flat,
                joints: Vec::new(),
                reuse: true,
                mirrored: true,
            };
            let targets = vec![(path.clone(), GeneratorKind::Paneling(p))];
            h.apply(Operation::Generate { kept: Vec::new(), removed: Vec::new(), targets, scope: Scope::This }).unwrap();
        };
        line(&mut h, DVec3::X);
        line(&mut h, DVec3::Z);
        assert!(h.document().generators().iter().all(|g| g.in_place));
        if turned {
            let part = h.document().resolve(&path).unwrap().component;
            h.apply(Operation::ChangeAxes { component: part, axes: quarter() }).unwrap();
        }
        // Where the first paneling's source lies in the world, through both; every occurrence.
        let source = |h: &History| {
            let d = h.document();
            let x = d.resolve(&path).unwrap();
            let t = d.transform_of(&path.occurrences).unwrap() * x.transform;
            let (second, out) = d.generator_of(x.component).unwrap();
            let first = d.generators().iter().find(|g| g.outputs[0].part == second.id).unwrap();
            placed_box(first.source.shape(), &(t * d.placement_of(&out).inverse() * d.placement_of(&first.outputs[0]).inverse()))
        };
        let others = |h: &History| -> Vec<DAffine3> {
            let d = h.document();
            let part = d.resolve(&path).unwrap().component;
            d.components
                .values()
                .filter_map(|c| c.as_module())
                .flat_map(|m| m.children().iter().filter(|o| o.component != part).map(|o| o.transform).collect::<Vec<_>>())
                .collect()
        };
        assert!(near(source(&h), [0.0, 0.0, 0.0], [600.0, 400.0, 300.0]), "{:?}", source(&h));
        let kept = others(&h);
        // A block on the source's top at its right: the right face 400 high, its middle 50 up.
        let d = h.document();
        let x = d.resolve(&path).unwrap();
        let (second, out) = d.generator_of(x.component).unwrap();
        let made = d.part(x.component).unwrap().children.iter().find(|b| b.body == out.body).unwrap().id;
        let target = path.clone().in_composition(vec![made, second.source.children[0].id]);
        let primitive = Primitive::Box { origin: DVec3::new(500.0, 0.0, 300.0), size: DVec3::new(100.0, 400.0, 100.0) };
        h.apply(Operation::AddBody { target, primitive, placement: DAffine3::IDENTITY, sign: Sign::Positive, scope: Scope::All }).unwrap();
        assert!(near(source(&h), [0.0, 0.0, 0.0], [600.0, 400.0, 400.0]), "grouped {grouped}: {:?}", source(&h));
        assert!(others(&h).iter().zip(&kept).all(|(a, b)| a.abs_diff_eq(*b, 1e-9)), "grouped {grouped}: the rest moved");
    }
}

/// A quarter turn about Z: new axes for a part, red where green was.
fn quarter() -> DAffine3 {
    DAffine3::from_mat3(DMat3::from_cols(DVec3::Y, -DVec3::X, DVec3::Z))
}

/// The occurrences of `part` the module the model's occurrence `o` places: by id, its
/// transform in the world.
fn placed(h: &History, o: Id, part: Id) -> Vec<(Id, DAffine3)> {
    let d = h.document();
    let module = d.resolve(&EntityPath::root(o)).unwrap();
    let m = d.module(module.component).unwrap();
    m.children().iter().filter(|x| x.component == part).map(|x| (x.id, module.transform * x.transform)).collect()
}

/// The box, in the world, of the source of the generator that made `part`, placed through its
/// occurrence `occurrence` in the module the model's occurrence `o` places: as « Modifier le
/// panneautage » draws it there.
fn source_through(h: &History, o: Id, part: Id, occurrence: Id) -> (DVec3, DVec3) {
    let d = h.document();
    let module = d.resolve(&EntityPath::root(o)).unwrap();
    let x = d.module(module.component).unwrap().child(occurrence).unwrap();
    let g = d.generator_of(part).unwrap().0;
    placed_box(g.source.shape(), &(module.transform * x.transform * d.source_in_part(x)))
}

/// The box, in the world, of the source « Éditer la pièce source » opens through the generated
/// body of `part`, placed by its occurrence `occurrence` in the module the model's occurrence
/// `o` places ([`Document::source_through`]).
fn source_entered(h: &History, o: Id, part: Id, occurrence: Id) -> (DVec3, DVec3) {
    let d = h.document();
    let module = d.resolve(&EntityPath::root(o)).unwrap();
    let x = d.module(module.component).unwrap().child(occurrence).unwrap();
    let (g, out) = d.generator_of(part).unwrap();
    let body = d.part(part).unwrap().children.iter().find(|b| b.body == out.body).unwrap().id;
    let path = EntityPath::new(vec![o], occurrence).in_composition(vec![body]);
    let (through, _, placed) = d.source_through(&path).expect("its source reached");
    assert_eq!(through, g.id);
    placed_box(g.source.shape(), &(module.transform * x.transform * placed))
}

/// The back of a carcass given other axes (« Réorienter »), a quarter turn: its paneling opened,
/// or its source, draws that source where it is, through it; made thicker, the back thicker where it was, its
/// axes as they were given — read from the part, which holds its generated body turned
/// (docs/decisions/0085-generators-keep-their-frames.md; reported 2026-12-14: the preview turned).
#[test]
fn a_panel_given_other_axes_keeps_them_when_its_paneling_changes() {
    let mut h = History::new(Document::new());
    let o = carcass(&mut h);
    let part = h.document().resolve(&EntityPath::root(o)).unwrap().component;
    let p = open_carcass(&h, part);
    panel(&mut h, o, p.clone()).unwrap();
    let back = at(&panels(&h, o), [18.0, 382.0, 18.0], [582.0, 400.0, 282.0]);
    h.apply(Operation::ChangeAxes { component: back, axes: quarter() }).unwrap();
    at(&panels(&h, o), [18.0, 382.0, 18.0], [582.0, 400.0, 282.0]);
    let [(occurrence, turned)] = placed(&h, o, back)[..] else { panic!("one back") };
    let held = |h: &History| h.document().part(back).unwrap().children[0].placement;
    let kept = held(&h);
    assert!(!kept.abs_diff_eq(DAffine3::IDENTITY, 1e-9), "its generated body held turned");
    assert!(near(source_through(&h, o, back, occurrence), [0.0, 0.0, 0.0], [600.0, 400.0, 300.0]));
    assert!(near(source_entered(&h, o, back, occurrence), [0.0, 0.0, 0.0], [600.0, 400.0, 300.0]));
    let g = h.document().generators()[0].id;
    h.apply(Operation::SetGenerator { generator: g, kind: GeneratorKind::Paneling(Paneling { thickness: 36.0, ..p }) }).unwrap();
    at(&panels(&h, o), [36.0, 364.0, 36.0], [564.0, 400.0, 264.0]);
    let [(_, now)] = placed(&h, o, back)[..] else { panic!("one back") };
    assert!(now.matrix3.abs_diff_eq(turned.matrix3, 1e-9), "its axes as given: {now:?} {turned:?}");
    assert!(held(&h).abs_diff_eq(kept, 1e-9));
    assert!(near(source_through(&h, o, back, occurrence), [0.0, 0.0, 0.0], [600.0, 400.0, 300.0]));
    assert!(near(source_entered(&h, o, back, occurrence), [0.0, 0.0, 0.0], [600.0, 400.0, 300.0]));
}

/// The sides of a carcass, one part placed for both (the right mirrored), given other axes: each
/// side draws the source where it is; made thicker, each side thicker in its place.
#[test]
fn a_shared_panel_given_other_axes_keeps_them_for_each_key() {
    let mut h = History::new(Document::new());
    let o = carcass(&mut h);
    let part = h.document().resolve(&EntityPath::root(o)).unwrap().component;
    let p = open_carcass(&h, part);
    panel(&mut h, o, p.clone()).unwrap();
    let sides = at(&panels(&h, o), [0.0, 0.0, 0.0], [18.0, 400.0, 300.0]);
    h.apply(Operation::ChangeAxes { component: sides, axes: quarter() }).unwrap();
    let both = placed(&h, o, sides);
    assert_eq!(both.len(), 2);
    for (occurrence, _) in &both {
        assert!(near(source_through(&h, o, sides, *occurrence), [0.0, 0.0, 0.0], [600.0, 400.0, 300.0]));
        assert!(near(source_entered(&h, o, sides, *occurrence), [0.0, 0.0, 0.0], [600.0, 400.0, 300.0]));
    }
    let g = h.document().generators()[0].id;
    h.apply(Operation::SetGenerator { generator: g, kind: GeneratorKind::Paneling(Paneling { thickness: 36.0, ..p }) }).unwrap();
    let all = panels(&h, o);
    assert_eq!(at(&all, [0.0, 0.0, 0.0], [36.0, 400.0, 300.0]), sides);
    assert_eq!(at(&all, [564.0, 0.0, 0.0], [600.0, 400.0, 300.0]), sides);
    for ((occurrence, was), (_, now)) in both.iter().zip(placed(&h, o, sides)) {
        assert!(now.matrix3.abs_diff_eq(was.matrix3, 1e-9));
        assert!(near(source_through(&h, o, sides, *occurrence), [0.0, 0.0, 0.0], [600.0, 400.0, 300.0]));
        assert!(near(source_entered(&h, o, sides, *occurrence), [0.0, 0.0, 0.0], [600.0, 400.0, 300.0]));
    }
}

/// A block added to the sides' part, one part for both: the paneling made thicker, then the
/// carcass stretched, each applied, the sides still sharing their part — the part a shared key
/// would get computed in both passes of the operation alike, its content more than its panel
/// (reported 2026-12-14: `OutOfStep`).
#[test]
fn a_shared_panel_holding_more_than_its_panel_follows_its_paneling() {
    let mut h = History::new(Document::new());
    let o = carcass(&mut h);
    let part = h.document().resolve(&EntityPath::root(o)).unwrap().component;
    let p = open_carcass(&h, part);
    panel(&mut h, o, p.clone()).unwrap();
    let sides = at(&panels(&h, o), [0.0, 0.0, 0.0], [18.0, 400.0, 300.0]);
    let target = EntityPath::new(vec![o], placed(&h, o, sides)[0].0);
    let primitive = Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(10.0, 20.0, 30.0) };
    h.apply(Operation::AddBody { target, primitive, placement: DAffine3::IDENTITY, sign: Sign::Positive, scope: Scope::All }).unwrap();
    let g = h.document().generators()[0].id;
    h.apply(Operation::SetGenerator { generator: g, kind: GeneratorKind::Paneling(Paneling { thickness: 36.0, ..p }) }).unwrap();
    assert_eq!(placed(&h, o, sides).len(), 2, "still shared");
    h.apply(Operation::Stretch {
        context: Vec::new(),
        occurrences: vec![o],
        frame: DAffine3::IDENTITY,
        axis: DVec3::Z,
        cuts: vec![150.0],
        moves: vec![0.0, 100.0],
        scope: Scope::All,
        cutters: None,
    })
    .unwrap();
    assert_eq!(placed(&h, o, sides).len(), 2, "still shared");
}

/// A carcass lined on its right side (+X) and its top, 150 thick: its occurrence, the module of
/// its panels, the side's occurrence.
fn side_and_top(h: &mut History) -> (Id, Id, Id) {
    let o = carcass(h);
    let part = h.document().resolve(&EntityPath::root(o)).unwrap().component;
    let all = faces(h, part);
    let faces = [DVec3::X, DVec3::Z].map(|n| face(&all, n)).to_vec();
    panel(h, o, Paneling { faces, thickness: 150.0, outward: false, joint: Joint::Flat, joints: Vec::new(), reuse: true, mirrored: true })
        .unwrap();
    let module = h.document().resolve(&EntityPath::root(o)).unwrap().component;
    let side = panels(h, o)
        .iter()
        .zip(h.document().module(module).unwrap().children())
        .find(|((_, b), _)| b.0.x > 300.0)
        .map(|(_, x)| x.id)
        .unwrap();
    (o, module, side)
}

/// Every part a generator makes is placed somewhere.
fn no_orphan(h: &History) {
    let d = h.document();
    let counts = d.counts_in_model();
    for g in d.generators() {
        for out in &g.outputs {
            assert!(counts.get(&out.part).copied().unwrap_or(0) > 0, "{:?} makes {:?}, placed nowhere", g.id, out.part);
        }
    }
}

#[test]
fn one_panel_stretched_alone_is_detached_and_stretched() {
    for (axis, scope) in [(DVec3::X, Scope::All), (DVec3::X, Scope::This), (DVec3::Y, Scope::All), (DVec3::Y, Scope::This)] {
        let mut h = History::new(Document::new());
        let (o, module, side) = side_and_top(&mut h);
        let before = panels(&h, o);
        let (lo, hi) = before.iter().find(|(_, b)| b.0.x > 300.0).unwrap().1;
        let mid = (lo + hi).dot(axis) / 2.0;
        h.apply(Operation::Stretch {
            context: vec![o],
            occurrences: vec![side],
            frame: DAffine3::IDENTITY,
            axis,
            cuts: vec![mid],
            moves: vec![0.0, 100.0],
            scope,
            cutters: None,
        })
        .unwrap();
        let after = panels(&h, o);
        let d = h.document();
        let (k, _) = before.iter().enumerate().find(|(_, (_, b))| b.0.x > 300.0).unwrap();
        // The side stretched, the top as it was.
        assert!(near(after[k].1, lo.to_array(), (hi + axis * 100.0).to_array()), "{axis} {scope:?}: {:?}", after[k].1);
        assert!(near(after[1 - k].1, before[1 - k].1.0.to_array(), before[1 - k].1.1.to_array()), "{axis} {scope:?}: the top moved");
        // The side no longer made, the top still: one generator, nothing it makes left unplaced.
        let placed = d.module(module).unwrap().child(side).unwrap().clone();
        assert!(d.generator_of(placed.component).is_none() && placed.key.is_none(), "{axis} {scope:?}: the side detached");
        assert!(d.part(placed.component).unwrap().bodies.iter().all(|x| !x.is_generated()));
        assert_eq!(d.generators().len(), 1, "{axis} {scope:?}");
        no_orphan(&h);
    }
}

#[test]
fn one_of_two_equal_panels_stretched_alone() {
    // The sides share a part: « Celle-ci » detaches a copy, the other side still made; « toutes
    // les occurrences » the part itself, both sides detached.
    for scope in [Scope::This, Scope::All] {
        let mut h = History::new(Document::new());
        let (o, module, _) = two_sides(&mut h, &[DVec3::Z]);
        let occs = h.document().module(module).unwrap().children().to_vec();
        let shares = |x: &ComponentOccurrence| occs.iter().filter(|y| y.component == x.component).count() == 2;
        let (first, other) = {
            let sides: Vec<Id> = occs.iter().filter(|x| shares(x)).map(|x| x.id).collect();
            (sides[0], sides[1])
        };
        h.apply(Operation::Stretch {
            context: vec![o],
            occurrences: vec![first],
            frame: DAffine3::IDENTITY,
            axis: DVec3::Y,
            cuts: vec![200.0],
            moves: vec![0.0, 100.0],
            scope,
            cutters: None,
        })
        .unwrap();
        let d = h.document();
        let made = |id: Id| d.generator_of(d.module(module).unwrap().child(id).unwrap().component).is_some();
        assert!(!made(first), "{scope:?}: the side stretched detached");
        assert_eq!(made(other), scope == Scope::This, "{scope:?}: the other side");
        no_orphan(&h);
    }
}

#[test]
fn a_panel_detached_is_not_made_again() {
    let mut h = History::new(Document::new());
    let (o, module, side) = side_and_top(&mut h);
    let g = h.document().generators()[0].clone();
    let Some(GeneratorKind::Paneling(p)) = Some(g.kind.clone()) else { panic!("a paneling") };
    // The side stretched alone: detached, its face kept in the paneling, made no more.
    h.apply(Operation::Stretch {
        context: vec![o],
        occurrences: vec![side],
        frame: DAffine3::IDENTITY,
        axis: DVec3::Y,
        cuts: vec![200.0],
        moves: vec![0.0, 100.0],
        scope: Scope::All,
        cutters: None,
    })
    .unwrap();
    let count = |h: &History| h.document().module(module).unwrap().children().len();
    let detached = |h: &History| h.document().generator(g.id).unwrap().detached.len();
    assert_eq!((count(&h), detached(&h)), (2, 1));
    // Validated again, unchanged: nothing made over it.
    h.apply(Operation::SetGenerator { generator: g.id, kind: GeneratorKind::Paneling(p.clone()) }).unwrap();
    assert_eq!((count(&h), detached(&h), h.document().generator(g.id).unwrap().outputs.len()), (2, 1, 1));
    // Kept by a file.
    let d = Document::from_file(&h.document().to_file().unwrap()).unwrap();
    assert_eq!(d.generator(g.id).unwrap().detached.len(), 1);
    // Its face taken out, then put back: a panel made again.
    let without = Paneling {
        faces: p
            .faces
            .iter()
            .filter(|f| !h.document().generator(g.id).unwrap().detached.contains(&OutputKey::Face((*f).clone())))
            .cloned()
            .collect(),
        ..p.clone()
    };
    h.apply(Operation::SetGenerator { generator: g.id, kind: GeneratorKind::Paneling(without) }).unwrap();
    assert_eq!(detached(&h), 0);
    h.apply(Operation::SetGenerator { generator: g.id, kind: GeneratorKind::Paneling(p) }).unwrap();
    assert_eq!((count(&h), h.document().generator(g.id).unwrap().outputs.len()), (3, 2));
    no_orphan(&h);
}

#[test]
fn a_stretch_of_a_source_says_its_detached_parts_stay() {
    let mut h = History::new(Document::new());
    let (o, module, side) = side_and_top(&mut h);
    let op = |o: Id| Operation::Stretch {
        context: vec![],
        occurrences: vec![o],
        frame: DAffine3::IDENTITY,
        axis: DVec3::Y,
        cuts: vec![200.0],
        moves: vec![0.0, 100.0],
        scope: Scope::All,
        cutters: None,
    };
    assert_eq!(h.document().stretch_warnings(&op(o)).left_behind, 0);
    // The side detached: the carcass stretched leaves it as it is.
    let part = h.document().module(module).unwrap().child(side).unwrap().component;
    h.apply(Operation::Detach { parts: vec![part] }).unwrap();
    assert_eq!(h.document().stretch_warnings(&op(o)).left_behind, 1);
}

#[test]
fn a_panel_alone_pulled_across_its_thickness_is_detached() {
    // One face lined: the part is its panel. Across its thickness the source stretched would
    // only move it: detached, made thicker; along it, its source stretched, still made.
    for (axis, detached) in [(DVec3::X, true), (DVec3::Y, false)] {
        let mut h = History::new(Document::new());
        let o = carcass(&mut h);
        let part = h.document().resolve(&EntityPath::root(o)).unwrap().component;
        let all = faces(&h, part);
        panel(
            &mut h,
            o,
            Paneling {
                faces: vec![face(&all, DVec3::X)],
                thickness: 150.0,
                outward: false,
                joint: Joint::Flat,
                joints: Vec::new(),
                reuse: true,
                mirrored: true,
            },
        )
        .unwrap();
        let d = h.document();
        let placed = d.resolve(&EntityPath::root(o)).unwrap().clone();
        let before = placed_box(d.part(placed.component).unwrap().shape(), &placed.transform);
        let mid = (before.0 + before.1).dot(axis) / 2.0;
        let op = Operation::Stretch {
            context: vec![],
            occurrences: vec![o],
            frame: DAffine3::IDENTITY,
            axis,
            cuts: vec![mid],
            moves: vec![0.0, 100.0],
            scope: Scope::All,
            cutters: None,
        };
        assert_eq!(d.stretch_warnings(&op).detached, usize::from(detached), "{axis}: said at the grip");
        h.apply(op).unwrap();
        let d = h.document();
        let placed = d.resolve(&EntityPath::root(o)).unwrap().clone();
        let after = placed_box(d.part(placed.component).unwrap().shape(), &placed.transform);
        assert!(near(after, before.0.to_array(), (before.1 + axis * 100.0).to_array()), "{axis}: {before:?} → {after:?}");
        assert_eq!(d.generator_of(placed.component).is_none(), detached, "{axis}");
    }
}

/// A carcass tapered 10° on its four sides, its top fixed, its sides lined (mitred): its
/// occurrence, the taper's node.
fn tapered_carcass(h: &mut History) -> (Id, Id) {
    let o = carcass(h);
    let target = EntityPath::root(o);
    let (part, p, _) = h.document().resolve_part(&target).unwrap();
    let bodies = vec![p.children[0].id];
    // The top fixed, then the four sides.
    let picks = [[300.0, 200.0, 300.0], [0.0, 200.0, 150.0], [600.0, 200.0, 150.0], [300.0, 0.0, 150.0], [300.0, 400.0, 150.0]];
    let picks = picks.map(DVec3::from_array).to_vec();
    let node = h
        .apply(Operation::Taper { target, occurrences: bodies, angle: 10.0, inset: None, pull: DVec3::NEG_Z, picks, scope: Scope::All })
        .unwrap()
        .body_occurrences[0];
    let all = faces(h, part);
    let sides: Vec<FaceTag> = all.iter().filter(|(_, n)| n.z.abs() < 0.9).map(|(t, _)| t.clone()).collect();
    assert_eq!(sides.len(), 4, "{all:?}");
    let p = Paneling {
        faces: sides,
        thickness: THICKNESS,
        outward: false,
        joint: Joint::Mitre,
        joints: Vec::new(),
        reuse: true,
        mirrored: true,
    };
    panel(h, o, p).unwrap();
    (o, node)
}

/// A box tapered on its four sides, its sides lined, the taper changed through a panel: its
/// faces named under the node's body in the operation as after it, the panels made again
/// (reported 2026-12-19: emptied, their faces named under the node's child only).
#[test]
fn a_tapered_source_changed_through_a_panel_keeps_its_panels() {
    let mut h = History::new(Document::new());
    let (o, node) = tapered_carcass(&mut h);
    let made =
        |h: &History| panels(h, o).iter().map(|(p, _)| h.document().part(*p).unwrap().shape().record().faces.len()).collect::<Vec<_>>();
    assert!(made(&h).iter().all(|&n| n > 0), "{:?}", made(&h));
    let target = into_source(&h, o);
    h.apply(Operation::SetTaper { target, occurrence: node, angle: 5.0, inset: None, pull: None, picks: Vec::new(), scope: Scope::All })
        .unwrap();
    assert!(made(&h).iter().all(|&n| n > 0), "{:?}", made(&h));
}

/// A box tapered on its four sides, its sides lined, a block in a side panel's part, the taper
/// changed through a panel: the panel's face tilts, its axes with it, not turned in its plane —
/// the block follows the panel, held in its part as it was, and the part's shape is made with
/// it there (reported 2026-12-20: a hole through a panel kept its orientation in the world
/// instead, and the part's shape kept the hole as it was before the change).
#[test]
fn a_panel_whose_face_tilts_carries_its_bodies_with_it() {
    let mut h = History::new(Document::new());
    let (o, node) = tapered_carcass(&mut h);
    let d = h.document();
    let m = d.resolve(&EntityPath::root(o)).unwrap().component;
    let path = EntityPath::new(vec![o], d.module(m).unwrap().children()[0].id);
    let body = block(&mut h, &path);
    let held = |h: &History| {
        let d = h.document();
        d.part(d.resolve(&path).unwrap().component).unwrap().child(body).unwrap().placement
    };
    let was = held(&h);
    let target = into_source(&h, o);
    h.apply(Operation::SetTaper { target, occurrence: node, angle: 5.0, inset: None, pull: None, picks: Vec::new(), scope: Scope::All })
        .unwrap();
    assert!(held(&h).abs_diff_eq(was, 1e-9), "held as it was: {:?} for {:?}", held(&h), was);
    assert!(shape_follows(&h, &path, body), "the part's shape made with the block where it is held");
}

/// The carcass's two sides sharing a part and its top, a shelf let into both sides: the carcass, its module, the top's part, the shelf's part.
fn sides_holding_a_shelf(h: &mut History) -> (Id, Id, Id, Id) {
    let (o, module, _) = two_sides(h, &[DVec3::Z]);
    let root = h.document().root();
    let primitive = Primitive::Box { origin: DVec3::new(9.0, 50.0, 100.0), size: DVec3::new(582.0, 300.0, 20.0) };
    let shelf =
        h.apply(Operation::AddPrimitive { context: root, primitive, placement: DAffine3::IDENTITY, material: None }).unwrap().created[0];
    let sides = h.document().module(module).unwrap().children().to_vec();
    let top = at(&panels(h, o), [18.0, 0.0, 282.0], [582.0, 400.0, 300.0]);
    let pairs: Vec<ImprintPair> =
        sides.iter().filter(|x| x.component != top).map(|x| ImprintPair { source: vec![shelf], receiver: vec![o, x.id] }).collect();
    assert_eq!(pairs.len(), 2);
    h.apply(Operation::Imprint { context: root, pairs, around: 0.0, deep: 0.0 }).unwrap();
    (o, module, top, shelf)
}

/// Each side holds the shelf's housing, 9 deep, where the shelf lies, its links seated.
fn housings_hold(h: &History, o: Id, module: Id, top: Id, shelf: (DVec3, DVec3)) {
    let d = h.document();
    let root = d.root();
    let links = d.root_module().links();
    assert_eq!(links.len(), 2);
    for l in links {
        assert_eq!(d.link_state(root, l), LinkState::Seated);
    }
    let sides: Vec<_> = d.module(module).unwrap().children().iter().filter(|x| x.component != top).cloned().collect();
    assert_eq!(sides.len(), 2);
    for x in sides {
        let p = d.part(x.component).unwrap();
        let (mut housings, mut whole) = (0, 0.0);
        for b in &p.children {
            let t = d.transform_of(&[o]).unwrap() * x.transform * b.placement;
            let (lo, hi) = placed_box(&p.body_of(b).solid, &t);
            if b.sign == Sign::Positive {
                whole = (hi - lo).element_product();
                continue;
            }
            housings += 1;
            assert!(lo.y >= shelf.0.y - 1e-6 && hi.y <= shelf.1.y + 1e-6 && lo.z >= shelf.0.z - 1e-6 && hi.z <= shelf.1.z + 1e-6);
            let shape: Vec<DVec3> = p.shape().record().vertices.iter().map(|v| DVec3::from_array(v.point)).collect();
            // The tool is the whole shelf: its corners in the panel are the housing's bottom.
            let panel = p.children.iter().find(|x| p.body_of(x).is_generated()).unwrap();
            let (lo, hi) = placed_box(&p.body_of(panel).solid, &panel.placement);
            let corners = p.body_of(b).solid.record().vertices.iter().map(|v| b.placement.transform_point3(DVec3::from_array(v.point)));
            let bottom: Vec<DVec3> = corners.filter(|q| q.cmpgt(lo + 1e-6).all() && q.cmplt(hi - 1e-6).all()).collect();
            assert_eq!(bottom.len(), 4);
            for q in bottom {
                assert!(shape.iter().any(|v| v.distance(q) < 1e-6), "the shape made with the housing where it lies");
            }
        }
        assert_eq!(housings, 1);
        let size = shelf.1 - shelf.0;
        let volume = p.shape().volume().unwrap();
        assert!((whole - volume - 9.0 * size.y * size.z).abs() < 1e-3, "{volume} of {whole}");
    }
}

const SHELF: (DVec3, DVec3) = (DVec3::new(9.0, 50.0, 100.0), DVec3::new(591.0, 350.0, 120.0));

/// « Détacher » the top while the two sides, equal, share a part holding linked machinings: the
/// sides made again share it still, their machinings built again by the operation following, in
/// one undo step (docs/model/generators.md#recomputing).
#[test]
fn a_panel_is_detached_beside_equal_panels_holding_linked_machinings() {
    let mut h = History::new(Document::new());
    let (o, module, top, _) = sides_holding_a_shelf(&mut h);
    housings_hold(&h, o, module, top, SHELF);
    let sides = |h: &History| {
        let d = h.document();
        d.module(module).unwrap().children().iter().map(|x| x.component).filter(|c| *c != top).collect::<std::collections::BTreeSet<_>>()
    };
    let shared = sides(&h);
    assert_eq!(shared.len(), 1);
    h.apply(Operation::Detach { parts: vec![top] }).unwrap();
    assert!(h.document().generator_of(top).is_none());
    assert_eq!(sides(&h), shared, "one part still");
    housings_hold(&h, o, module, top, SHELF);
    assert!(h.undo());
    assert!(h.document().generator_of(top).is_some(), "one step");
}

/// The carcass and the shelf in it widened, then made higher: the panels' axes move, their
/// housings follow.
#[test]
fn panels_holding_linked_machinings_follow_a_stretch() {
    let mut h = History::new(Document::new());
    let (o, module, top, shelf) = sides_holding_a_shelf(&mut h);
    let stretch = |axis: DVec3, cut: f64, by: f64| Operation::Stretch {
        context: Vec::new(),
        occurrences: vec![o, shelf],
        frame: DAffine3::IDENTITY,
        axis,
        cuts: vec![cut],
        moves: vec![0.0, by],
        scope: Scope::All,
        cutters: None,
    };
    h.apply(stretch(DVec3::X, 300.0, 200.0)).unwrap();
    housings_hold(&h, o, module, top, (SHELF.0, SHELF.1 + DVec3::X * 200.0));
    // Past its depth: the sides' longest edge another, their axes turn.
    h.apply(stretch(DVec3::Z, 200.0, 400.0)).unwrap();
    housings_hold(&h, o, module, top, (SHELF.0, SHELF.1 + DVec3::X * 200.0));
}

/// Equal panels imprinting a part: the panels made again, the machinings they shape follow.
#[test]
fn equal_panels_imprinting_a_part_are_made_again() {
    let mut h = History::new(Document::new());
    let (o, module, _) = two_sides(&mut h, &[DVec3::Z]);
    let root = h.document().root();
    let primitive = Primitive::Box { origin: DVec3::new(-50.0, -50.0, -20.0), size: DVec3::new(700.0, 500.0, 30.0) };
    let base =
        h.apply(Operation::AddPrimitive { context: root, primitive, placement: DAffine3::IDENTITY, material: None }).unwrap().created[0];
    let top = at(&panels(&h, o), [18.0, 0.0, 282.0], [582.0, 400.0, 300.0]);
    let sides: Vec<Id> = h.document().module(module).unwrap().children().iter().filter(|x| x.component != top).map(|x| x.id).collect();
    let pairs = sides.iter().map(|x| ImprintPair { source: vec![o, *x], receiver: vec![base] }).collect();
    h.apply(Operation::Imprint { context: root, pairs, around: 0.0, deep: 0.0 }).unwrap();
    let volume = |h: &History| {
        let c = h.document().resolve(&EntityPath::root(base)).unwrap().component;
        h.document().part(c).unwrap().shape().volume().unwrap()
    };
    let grooved = |thickness: f64| 700.0 * 500.0 * 30.0 - 2.0 * thickness * 400.0 * 10.0;
    assert!((volume(&h) - grooved(18.0)).abs() < 1e-3);
    h.apply(Operation::Detach { parts: vec![top] }).unwrap();
    assert!((volume(&h) - grooved(18.0)).abs() < 1e-3);
    let g = h.document().generators()[0].clone();
    let GeneratorKind::Paneling(p) = g.kind.clone() else { panic!("a paneling") };
    h.apply(Operation::SetGenerator { generator: g.id, kind: GeneratorKind::Paneling(Paneling { thickness: 25.0, ..p }) }).unwrap();
    assert!((volume(&h) - grooved(25.0)).abs() < 1e-3, "{} for {}", volume(&h), grooved(25.0));
}

/// A paneled carcass stretched under « Celle-ci » beside its copy, one of its equal sides
/// drilled: the generator's copy makes the parts it took, none shared anew, each side what it
/// held (docs/model/generators.md#recomputing).
#[test]
fn a_paneling_copied_by_a_stretch_keeps_what_its_panels_hold() {
    let mut h = History::new(Document::new());
    let (o, module, _) = two_sides(&mut h, &[]);
    let root = h.document().root();
    let sides: Vec<EntityPath> = h.document().module(module).unwrap().children().iter().map(|x| EntityPath::new(vec![o], x.id)).collect();
    h.apply(Operation::MakeUnique { context: module, occurrence: sides[1].entity }).unwrap();
    let hole = |h: &mut History, path: &EntityPath| {
        let (lo, hi) = h.document().resolve_part(path).unwrap().1.shape().vertex_bounds().unwrap();
        let primitive = Primitive::Box { origin: (lo + hi) / 2.0 - 5.0, size: DVec3::splat(10.0) };
        let target = path.clone();
        h.apply(Operation::AddBody { target, primitive, placement: DAffine3::IDENTITY, sign: Sign::Negative, scope: Scope::All }).unwrap();
    };
    hole(&mut h, &sides[0]);
    let t = DAffine3::from_translation(DVec3::Y * 1000.0);
    h.apply(Operation::Duplicate { context: root, entities: vec![o], transform: t }).unwrap();
    h.apply(Operation::Stretch {
        context: Vec::new(),
        occurrences: vec![o],
        frame: DAffine3::IDENTITY,
        axis: DVec3::Y,
        cuts: vec![200.0],
        moves: vec![0.0, 100.0],
        scope: Scope::This,
        cutters: None,
    })
    .unwrap();
    let bodies = |path: &EntityPath| h.document().resolve_part(path).unwrap().1.children.len();
    assert_eq!((bodies(&sides[0]), bodies(&sides[1])), (2, 1), "each side what it held");
    assert_eq!(h.document().generators().len(), 2, "the copy left has its own");
    no_orphan(&h);
}
