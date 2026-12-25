//! The operations crossed with what follows them: one document where panels, slabs, rounds,
//! copies and linked machinings hang together ([`crossed`]), every operation played on every
//! place of it ([`plays`]), then the whole stretched (docs/tests.md#crossed-operations).

use std::collections::{BTreeMap, BTreeSet};
use std::panic::{AssertUnwindSafe, catch_unwind};

use glam::{DAffine3, DVec3};
use skraft_kernel::paneling::Joint;
use skraft_kernel::{BooleanOp, Output};

use super::operations::{variant, variants};
use super::support::world_bounds;
use crate::ops::Recorder;
use crate::*;

/// The operations not crossed: none changes a shape, a placement or a link of what stands in
/// the model, or it wraps one that is crossed. A variant is crossed ([`plays`]) or here.
const APART: &[&str] = &[
    // What is brought in beside the model, wrappers, and what the generators ask themselves.
    "AddPrimitive",
    "DrawPrimitive",
    "PlaceOccurrence",
    "AddGuide",
    "Insert",
    "Paste",
    "PasteBodies",
    "PasteParts",
    "PasteAsPart",
    "At",
    "Batch",
    "FollowMade",
    "BringLinkedBody",
    // What the document is built with.
    "Imprint",
    // Names, notes, settings, hiding.
    "RenameComponentOccurrence",
    "RenameComponent",
    "RenameBody",
    "RenameBodyOccurrence",
    "SetBehavior",
    "SetSource",
    "SetSymmetric",
    "SetComponentNotes",
    "SetSettings",
    "SetProps",
    "SetPropDef",
    "SetField",
    "SetHidden",
    "ShowAll",
    // Materials.
    "AddMaterial",
    "SetMaterialKind",
    "SetMaterialSpec",
    "SetMaterialRates",
    "SetCutting",
    "EditMaterial",
    "SetMaterialNotes",
    "SetCoat",
    "SetCoats",
    "DeleteMaterial",
    "PurgeMaterials",
    "SetTexture",
    "ImportMaterials",
    "PaintParts",
    "PaintPart",
    "PaintFaces",
    // The drawing.
    "AddPresentation",
    "AddPresentationFrom",
    "SetPresentation",
    "DeletePresentation",
    "SetDimText",
    "MovePresentation",
    "AddSheet",
    "SetSheet",
    "DeleteSheet",
    "MoveSheet",
    "CopySheet",
    "AddElement",
    "SetElement",
    "DeleteElements",
    "SetElementState",
    "MoveElement",
    "AddSheetFrom",
    "GroupElements",
    "PasteElements",
    "MoveElements",
    "UngroupOccurrence",
    "MakeOccurrenceUnique",
    "RenameComposition",
    "DeleteComposition",
    "PurgeCompositions",
];

/// What marks the name of a place that is its module's second copy of a component.
const SECOND: &str = " (2)";

/// What starts a problem found once the whole is stretched after the play.
const THEN: &str = "then stretched, ";

fn moved(x: f64, y: f64, z: f64) -> DAffine3 {
    DAffine3::from_translation(DVec3::new(x, y, z))
}

fn made(h: &mut History, op: Operation) -> Outcome {
    let name = variant(&op);
    h.apply(op).unwrap_or_else(|e| panic!("the crossed document: {name} refused: {e:?}"))
}

fn component(d: &Document, path: &EntityPath) -> Id {
    d.resolve(path).unwrap().component
}

/// The path of ids `path` leads by.
fn ids(path: &EntityPath) -> Vec<Id> {
    path.occurrences.iter().copied().chain([path.entity]).collect()
}

/// The slice of a part across its X axis at `fractions` of its length.
fn slice(fractions: &[f64]) -> GeneratorKind {
    let cuts = fractions.iter().map(|&fraction| kernel::Bound::Extent { fraction, offset: 0.0 }).collect();
    GeneratorKind::Slice(Slice { frame: frame_across(DVec3::ZERO, DVec3::X), cuts, dropped: vec![], reuse: true })
}

fn generate(target: EntityPath, kind: GeneratorKind, scope: Scope) -> Operation {
    Operation::Generate { targets: vec![(target, kind)], kept: vec![], removed: vec![], scope }
}

/// The document where what follows an operation meets: a cabinet, twice, of a paneled box — its
/// two sides one part, mirrored, its top rounded, its bottom sliced (a generator chained on a
/// panel) — and a shelf imprinted in both sides; beside it, a plank sliced in three equal slabs
/// and a peg, imprinted in one base, a side of it tapered.
fn crossed() -> History {
    let mut h = History::new(Document::new());
    let root = h.document().root();
    let add = |h: &mut History, primitive| super::support::add(h, primitive);
    let block = |at: [f64; 3], size: [f64; 3]| Primitive::Box { origin: at.into(), size: size.into() };

    let carcass = add(&mut h, block([0.0; 3], [600.0, 400.0, 300.0]));
    let p = h.document().part(component(h.document(), &EntityPath::root(carcass))).unwrap();
    let (tags, (mesh, records)) = (source_face_tags(p), p.shape().panel_mesh().unwrap());
    let face = |normal: DVec3| {
        let faces = |f: &usize| {
            let ring = &mesh.faces[*f];
            let area: DVec3 = (0..ring.len()).map(|i| mesh.points[ring[i]].cross(mesh.points[ring[(i + 1) % ring.len()]])).sum();
            area.normalize().distance(normal) < 1e-9
        };
        tags[records[(0..mesh.faces.len()).find(faces).unwrap()] as usize][0].clone()
    };
    let faces = [DVec3::NEG_X, DVec3::X, DVec3::NEG_Z, DVec3::Z, DVec3::Y].map(face).to_vec();
    let paneling = Paneling { faces, thickness: 18.0, outward: false, joint: Joint::Flat, joints: vec![], reuse: true, mirrored: true };
    made(&mut h, generate(EntityPath::root(carcass), GeneratorKind::Paneling(paneling), Scope::This));

    // The panel whose lowest corner stands there.
    let panel = |h: &History, corner: [f64; 3]| {
        let d = h.document();
        let children = d.module(component(d, &EntityPath::root(carcass))).unwrap().children();
        let mut paths = children.iter().map(|o| EntityPath::new(vec![carcass], o.id));
        paths.find(|p| world_bounds(d, p).0.distance(corner.into()) < 1e-6).expect("a panel there")
    };
    let sides = [panel(&h, [0.0; 3]), panel(&h, [582.0, 0.0, 0.0])];
    assert_eq!(component(h.document(), &sides[0]), component(h.document(), &sides[1]), "the sides share a part");
    let (bottom, top) = (panel(&h, [18.0, 0.0, 0.0]), panel(&h, [18.0, 0.0, 282.0]));
    let p = h.document().part(component(h.document(), &top)).unwrap();
    let (occurrences, (lo, hi)) = (vec![p.children[0].id], p.shape().vertex_bounds().unwrap());
    let picks = vec![DVec3::new((lo.x + hi.x) / 2.0, lo.y, hi.z)];
    let blend = kernel::names::Blend::Round;
    made(&mut h, Operation::Blend { target: top, occurrences, blend, size: 4.0, picks, scope: Scope::All });
    made(&mut h, generate(bottom, slice(&[0.5]), Scope::This));

    let shelf = add(&mut h, block([9.0, 50.0, 100.0], [582.0, 300.0, 20.0]));
    let pairs = sides.iter().map(|s| ImprintPair { source: vec![shelf], receiver: ids(s) }).collect();
    made(&mut h, Operation::Imprint { context: root, pairs, around: 0.0, deep: 0.0 });
    let cabinet = Operation::Group { context: root, entities: vec![carcass, shelf], name: Some("Caisson".into()) };
    let cabinet = made(&mut h, cabinet).created[0];
    made(&mut h, Operation::Duplicate { context: root, entities: vec![cabinet], transform: moved(0.0, 1000.0, 0.0) });

    let plank = add(&mut h, block([0.0, 600.0, 0.0], [900.0, 100.0, 40.0]));
    made(&mut h, generate(EntityPath::root(plank), slice(&[1.0 / 3.0, 2.0 / 3.0]), Scope::This));
    let base = add(&mut h, block([-50.0, 550.0, -20.0], [1000.0, 200.0, 30.0]));
    let target = EntityPath::root(base);
    let p = h.document().part(component(h.document(), &target)).unwrap();
    let (occurrences, (lo, hi)) = (vec![p.children[0].id], p.shape().vertex_bounds().unwrap());
    let c = (lo + hi) / 2.0;
    let picks = vec![DVec3::new(c.x, c.y, hi.z), DVec3::new(c.x, lo.y, c.z)];
    let (inset, pull, scope) = (None, DVec3::NEG_Z, Scope::All);
    made(&mut h, Operation::Taper { target, occurrences, angle: 3.0, inset, pull, picks, scope });
    let peg = add(&mut h, Primitive::Cylinder { origin: DVec3::new(100.0, 725.0, -5.0), radius: 8.0, height: 40.0 });
    let slabs = h.document().module(component(h.document(), &EntityPath::root(plank))).unwrap().children();
    let sources: Vec<Vec<Id>> = slabs.iter().map(|s| vec![plank, s.id]).chain([vec![peg]]).collect();
    let pairs = sources.into_iter().map(|source| ImprintPair { source, receiver: vec![base] }).collect();
    made(&mut h, Operation::Imprint { context: root, pairs, around: 0.0, deep: 0.0 });
    h
}

/// An occurrence an operation is played on.
struct Place {
    /// Its components' names from the root, and its rank among its module's copies of it.
    name: String,
    path: EntityPath,
    context: Id,
    component: Id,
}

/// The places of `d`: in each module, met once, the first two occurrences of each component.
fn places(d: &Document) -> Vec<Place> {
    fn walk(d: &Document, context: Id, path: &mut Vec<Id>, name: &str, seen: &mut BTreeSet<Id>, out: &mut Vec<Place>) {
        if !seen.insert(context) {
            return;
        }
        let mut copies: BTreeMap<Id, usize> = BTreeMap::new();
        for o in d.module(context).unwrap().children() {
            let copy = copies.entry(o.component).or_default();
            *copy += 1;
            if *copy > 2 {
                continue;
            }
            let name = format!("{name}/{}{}", d.component(o.component).unwrap().name, if *copy == 2 { SECOND } else { "" });
            out.push(Place { name: name.clone(), path: EntityPath::new(path.clone(), o.id), context, component: o.component });
            if d.module(o.component).is_ok() {
                path.push(o.id);
                walk(d, o.component, path, &name, seen, out);
                path.pop();
            }
        }
    }
    let mut out = Vec::new();
    walk(d, d.root(), &mut Vec::new(), "", &mut BTreeSet::new(), &mut out);
    out
}

/// An operation to play, told by its variant and where.
struct Play {
    name: String,
    op: Operation,
    /// The links it must leave seated, their sources filling what they cut: nothing they join
    /// moves apart.
    seats: bool,
}

/// Every occurrence of the model stretched by `by` along `axis`, cut at `at`.
fn stretch_all(d: &Document, axis: DVec3, at: f64, by: f64) -> Operation {
    let occurrences = d.root_module().children().iter().map(|o| o.id).collect();
    stretch(vec![], occurrences, axis, at, by, Scope::All)
}

fn stretch(context: Vec<Id>, occurrences: Vec<Id>, axis: DVec3, at: f64, by: f64, scope: Scope) -> Operation {
    Operation::Stretch { context, occurrences, frame: DAffine3::IDENTITY, axis, cuts: vec![at], moves: vec![0.0, by], scope, cutters: None }
}

const AXES: [(&str, DVec3); 3] = [("x", DVec3::X), ("y", DVec3::Y), ("z", DVec3::Z)];

/// The operations, each on every place of `d` it is meant for. A new operation changing the
/// model is added here once, where it applies.
fn plays(d: &Document) -> Vec<Play> {
    let mut out = Vec::new();
    let mut play = |on: &str, seats: bool, op: Operation| out.push(Play { name: format!("{}{on}", variant(&op)), op, seats });
    for (n, axis, at) in [("x", DVec3::X, 300.0), ("z", DVec3::Z, 60.0)] {
        play(&format!(" {n} all"), true, stretch_all(d, axis, at, 500.0));
        play(&format!(" {n} all, shorter"), true, stretch_all(d, axis, at, -37.0));
    }
    play(" y all", false, stretch_all(d, DVec3::Y, 200.0, 500.0));
    play("", true, Operation::PurgeUnused);

    let all = places(d);
    // A part of the root beside the generated ones.
    let peg = all.iter().rev().find(|p| p.path.occurrences.is_empty()).unwrap();
    for p in &all {
        let (context, on) = (p.context, &p.name);
        let one = || vec![p.path.entity];
        let up = moved(0.0, 0.0, 700.0);
        play(&format!(" {on}"), false, Operation::Transform { context, entities: one(), transform: moved(3.0, 5.0, 7.0) });
        play(&format!(" {on}"), true, Operation::Duplicate { context, entities: one(), transform: up });
        play(&format!(" {on}"), true, Operation::Array { context, entities: one(), step: up, count: 2 });
        let copies = Operation::Copies { context, entities: one(), moved: moved(0.0, 0.0, 5.0), placements: vec![up] };
        play(&format!(" {on}"), false, copies);
        play(&format!(" {on}"), false, Operation::Delete { context, entities: one() });
        play(&format!(" {on}"), false, Operation::DeleteComponent { component: p.component });
        play(&format!(" {on}"), true, Operation::MakeUnique { context, occurrence: p.path.entity });
        play(&format!(" {on}"), true, Operation::Group { context, entities: one(), name: None });
        let axes = DAffine3::from_rotation_z(std::f64::consts::FRAC_PI_2);
        play(&format!(" {on}"), true, Operation::ChangeAxes { component: p.component, axes });
        if p.component != peg.component {
            play(&format!(" {on}"), false, Operation::ReplaceOccurrences { context, entities: one(), component: peg.component });
        }
        if !p.path.occurrences.is_empty() {
            let from = p.path.occurrences.clone();
            play(&format!(" {on}"), false, Operation::MoveOccurrences { from, occurrences: one(), to: vec![], copy: false });
        }
        // Across its middle, in its module's axes.
        let up = d.transform_of(&p.path.occurrences).unwrap().inverse();
        let (mut lo, mut hi) = (DVec3::INFINITY, DVec3::NEG_INFINITY);
        for q in d.placed_parts().iter().filter(|q| ids(&q.path).starts_with(&ids(&p.path))) {
            let (_, part, t) = d.resolve_part(&q.path).unwrap();
            for v in &part.shape().record().vertices {
                let v = (up * t).transform_point3(v.point.into());
                (lo, hi) = (lo.min(v), hi.max(v));
            }
        }
        for (n, axis) in AXES {
            for scope in [Scope::All, Scope::This] {
                let op = stretch(p.path.occurrences.clone(), one(), axis, axis.dot(lo + hi) / 2.0, 41.0, scope);
                play(&format!(" {n} {scope:?} {on}"), false, op);
            }
        }
        if d.module(p.component).is_ok() {
            play(&format!(" {on}"), true, Operation::Ungroup { context, occurrence: p.path.entity });
        } else {
            on_part(d, p, peg, &mut play);
        }
    }

    for g in d.generators() {
        play(&format!(" {}", g.name), false, Operation::RemoveGenerator { generator: g.id, at: None });
        let kind = match &g.kind {
            GeneratorKind::Paneling(p) => GeneratorKind::Paneling(Paneling { thickness: 25.0, ..p.clone() }),
            GeneratorKind::Slice(_) => slice(&[0.3]),
        };
        play(&format!(" {}", g.name), false, Operation::SetGenerator { generator: g.id, kind });
    }
    for c in d.components() {
        let ComponentKind::Module(m) = &c.kind else { continue };
        for (i, l) in m.links().iter().enumerate() {
            let (_, part, _) = d.link_pose(c.id, l).unwrap();
            let (sources, on) = (vec![d.link_source(c.id, l).unwrap()], format!(" {} link {i}", c.name));
            play(&on, true, Operation::SetClearance { part, occurrence: l.body, around: 0.3, deep: 1.0 });
            play(&on, false, Operation::Unlink { part, occurrences: vec![l.body] });
            play(&on, false, Operation::UnlinkSources { sources: sources.clone() });
            play(&on, false, Operation::RemoveLinked { occurrences: vec![(part, l.body)] });
            play(&on, true, Operation::ReseatSources { sources: sources.clone() });
            play(&on, true, Operation::SeparateReceivers { sources });
        }
    }
    out
}

/// [`plays`] on the part `p` places, and on its bodies.
fn on_part(d: &Document, p: &Place, peg: &Place, play: &mut impl FnMut(&str, bool, Operation)) {
    let part = d.part(p.component).unwrap();
    if d.generator_of(p.component).is_some() {
        play(&format!(" {}", p.name), true, Operation::Detach { parts: vec![p.component] });
    }
    if p.component != peg.component {
        let to = peg.path.clone();
        let op = Operation::MoveParts { from: p.path.occurrences.clone(), occurrences: vec![p.path.entity], to, copy: true };
        play(&format!(" {}", p.name), true, op);
    }
    let (lo, hi) = part.shape().vertex_bounds().unwrap();
    let c = (lo + hi) / 2.0;
    let through = Primitive::Box { origin: c - 6.0, size: DVec3::new(12.0, 12.0, 400.0) };
    let edge = DVec3::new(c.x, lo.y, hi.z);
    for scope in [Scope::All, Scope::This] {
        let on = format!(" {scope:?} {}", p.name);
        for sign in [Sign::Positive, Sign::Negative] {
            let (target, primitive) = (p.path.clone(), through.clone());
            let op = Operation::AddBody { target, primitive, placement: DAffine3::IDENTITY, sign, scope };
            play(&format!(" {sign:?}{on}"), false, op);
        }
        if p.component != peg.component {
            let op = Operation::Boolean {
                targets: vec![p.path.clone()],
                tools: vec![peg.path.clone()],
                op: Boolean::Union,
                scope,
                keep_targets: false,
                keep_tools: true,
                drop_unused: false,
            };
            play(&on, false, op);
        }
        play(&on, false, Operation::FlattenPart { target: p.path.clone(), scope });
        play(&on, false, generate(p.path.clone(), slice(&[0.5]), scope));
        for (i, b) in part.children.iter().enumerate() {
            let sign = if b.sign == Sign::Negative { "−" } else { "+" };
            // Linked bodies of equal sources have one name: their ranks.
            let rank = part.children[..i].iter().filter(|o| part.body_of(o).name == part.body_of(b).name).count();
            let rank = if rank > 0 { format!(" [{rank}]") } else { String::new() };
            let on = format!("{on}, {}{rank} {sign}", part.body_of(b).name);
            let (target, one) = (|| p.path.clone(), || vec![b.id]);
            let aside = moved(4.0, 0.0, 0.0);
            let mut on_body = |op| play(&on, false, op);
            on_body(Operation::DeleteBodies { target: target(), occurrences: one(), scope });
            on_body(Operation::TransformBodies { target: target(), occurrences: one(), transform: aside, scope });
            on_body(Operation::DuplicateBodies { target: target(), occurrences: one(), transform: aside, scope });
            on_body(Operation::ArrayBodies { target: target(), occurrences: one(), step: aside, count: 2, scope });
            let placements = vec![aside];
            on_body(Operation::CopyBodies { target: target(), occurrences: one(), moved: DAffine3::IDENTITY, placements, scope });
            on_body(Operation::MakeBodiesUnique { target: target(), occurrences: one(), scope });
            on_body(Operation::GroupBodies { target: target(), occurrences: one(), scope });
            on_body(Operation::UngroupBodies { target: target(), occurrences: one(), scope });
            on_body(Operation::FlattenBodies { target: target(), occurrences: one(), scope });
            on_body(Operation::DissolveNode { target: target(), occurrence: b.id, scope });
            let sign = if b.sign == Sign::Negative { Sign::Positive } else { Sign::Negative };
            on_body(Operation::SetSign { target: target(), occurrences: one(), sign, scope });
            let to = BodiesTo::NewPart(vec![]);
            on_body(Operation::MoveBodies { from: target(), occurrences: one(), to, copy: false, scope });
            let blend = kernel::names::Blend::Chamfer;
            on_body(Operation::Blend { target: target(), occurrences: one(), blend, size: 2.0, picks: vec![edge], scope });
            on_body(Operation::SetBlend { target: target(), occurrence: b.id, blend, size: 2.0, picks: vec![], scope });
            let (inset, pull) = (None, DVec3::NEG_Z);
            let picks = vec![DVec3::new(c.x, c.y, hi.z), DVec3::new(c.x, lo.y, c.z)];
            on_body(Operation::Taper { target: target(), occurrences: one(), angle: 3.0, inset, pull, picks, scope });
            on_body(Operation::SetTaper { target: target(), occurrence: b.id, angle: 5.0, inset, pull: None, picks: vec![], scope });
            on_body(Operation::StretchBodies {
                target: target(),
                occurrences: one(),
                frame: DAffine3::IDENTITY,
                axis: DVec3::Y,
                cuts: vec![c.y],
                moves: vec![0.0, 41.0],
                scope,
            });
            if let Some(profile) = part.body_of(b).profile.clone() {
                on_body(Operation::SetProfile { target: target(), occurrence: b.id, profile, scope });
            }
            // Through a part made, the source it is made from.
            let source = target().in_composition(vec![b.id]);
            if part.body_of(b).is_generated()
                && let Ok((_, q, _)) = d.resolve_container(&source)
            {
                let (lo, hi) = q.shape().vertex_bounds().unwrap();
                let op = Operation::StretchBodies {
                    target: source,
                    occurrences: q.children.iter().map(|b| b.id).collect(),
                    frame: DAffine3::IDENTITY,
                    axis: DVec3::Z,
                    cuts: vec![(lo.z + hi.z) / 2.0],
                    moves: vec![0.0, 41.0],
                    scope,
                };
                play(&format!("{on}, its source"), false, op);
            }
        }
    }
}

/// What is wrong in `d`, by kind, its parts equal to `before`'s taken as sound.
fn wrong(d: &Document, before: &Document, seats: bool) -> BTreeSet<&'static str> {
    let mut out = BTreeSet::new();
    let volume = |s: &kernel::Solid| if s.is_empty() { 0.0 } else { s.volume().unwrap() };
    for c in d.components() {
        let ComponentKind::Part(p) = &c.kind else { continue };
        if before.part(c.id).is_ok_and(|b| b == p) {
            continue;
        }
        // Its recipe computed again, apart from the operation, gives its shape.
        let mut asked = Recorder::default();
        let recipe = d.clone().recompute(c.id, None, &mut asked).ok().and_then(|()| {
            let job = asked.into_job();
            if job.tasks.is_empty() {
                return Some(volume(p.shape()));
            }
            match kernel::run(&job).ok()?.pop()? {
                Output::Solid { solid, .. } | Output::Recipe { solid, .. } | Output::Node { solid, .. } => Some(volume(&solid)),
                _ => None,
            }
        });
        if recipe.is_none_or(|v| (v - volume(p.shape())).abs() > 1e-3) {
            out.insert("a shape apart from its recipe");
        }
    }
    match d.to_file().and_then(|f| Document::from_file(&f)) {
        Ok(back) if back == *d => {}
        Ok(_) => _ = out.insert("its file reads back otherwise"),
        Err(_) => _ = out.insert("its file does not read back"),
    }
    for c in d.components().filter(|_| seats) {
        let ComponentKind::Module(m) = &c.kind else { continue };
        for l in m.links() {
            let clear = d.link_pose(c.id, l).is_ok_and(|(source, receiver, pose)| {
                let source = d.part(source).unwrap().shape().transformed(&pose).unwrap();
                match d.part(receiver).unwrap().shape().boolean(&source, BooleanOp::Intersection) {
                    Ok(common) => volume(&common) < 1e-3,
                    Err(e) => matches!(e, kernel::Error::Empty(_)),
                }
            });
            if d.link_state(c.id, l) != LinkState::Seated || !clear {
                out.insert("a link let go");
            }
        }
    }
    out
}

/// `play` on `h`'s document, and `then` the whole stretched: what is wrong, by kind; none when
/// the model refuses it for a reason of its own.
fn problems(mut h: History, play: &Play, then: bool) -> Option<BTreeSet<&'static str>> {
    let before = h.document().clone();
    match h.apply(play.op.clone()) {
        Ok(_) => {}
        Err(Error::Invalid(Refusal::OutOfStep)) => return Some(["out of step"].into()),
        Err(_) => return None,
    }
    let after = h.document().clone();
    let mut out = wrong(&after, &before, play.seats);
    if after != before && (!h.undo() || *h.document() != before || !h.redo() || *h.document() != after) {
        out.insert("not undone in one step");
    }
    if !then {
        return Some(out);
    }
    match h.apply(stretch_all(&after, DVec3::X, 300.0, 500.0)) {
        Ok(_) => {
            if !wrong(h.document(), &after, false).is_subset(&out) {
                out.insert("then stretched, wrong");
            }
        }
        Err(Error::Invalid(Refusal::OutOfStep)) => _ = out.insert("then stretched, out of step"),
        Err(_) => _ = out.insert("then stretched, refused"),
    }
    Some(out)
}

#[test]
fn the_crossed_document_is_sound() {
    let h = crossed();
    assert_eq!(wrong(h.document(), &Document::new(), true), BTreeSet::new());
}

/// The lines of `crossed.txt`: a play's name, then what it is known to do wrong. A list that
/// only goes down.
fn known() -> Vec<(&'static str, &'static str)> {
    let lines = include_str!("crossed.txt").lines().filter(|l| !l.is_empty() && !l.starts_with('#'));
    lines.map(|l| l.rsplit_once(": ").expect("<play>: <what is wrong>")).collect()
}

/// `plays` on `h`'s document, `then` the whole stretched after each, against [`known`].
fn check(h: &History, plays: &[&Play], then: bool) {
    let results = kernel::parallel_map(plays, |play| {
        catch_unwind(AssertUnwindSafe(|| problems(h.clone(), play, then))).unwrap_or_else(|_| Some(["a panic"].into()))
    });
    let mut told = Vec::new();
    for (play, found) in plays.iter().zip(results) {
        let found = found.unwrap_or_default();
        let known: BTreeSet<&str> = known()
            .into_iter()
            .filter(|(name, what)| *name == play.name && (then || !what.starts_with(THEN)))
            .map(|(_, what)| what)
            .collect();
        told.extend(found.difference(&known).map(|what| format!("{}: {what}", play.name)));
        told.extend(known.difference(&found).map(|what| format!("mended, take it off crossed.txt: {}: {what}", play.name)));
    }
    assert!(told.is_empty(), "{}\n(docs/tests.md#crossed-operations)", told.join("\n"));
}

/// The plays shared among the tests below, each a process of its own under nextest.
const SHARES: usize = 16;

/// One share of the plays, those on a module's second copy of a component left to
/// [`every_operation_leaves_a_document_that_stretches`].
fn share(k: usize) {
    let h = crossed();
    let plays = plays(h.document());
    let first: Vec<&Play> = plays.iter().filter(|p| !p.name.contains(SECOND)).skip(k).step_by(SHARES).collect();
    check(&h, &first, false);
}

macro_rules! shares {
    ($($name:ident: $k:literal),*) => { $(#[test] fn $name() { share($k) })* };
}
shares!(
    operations_land_00: 0,
    operations_land_01: 1,
    operations_land_02: 2,
    operations_land_03: 3,
    operations_land_04: 4,
    operations_land_05: 5,
    operations_land_06: 6,
    operations_land_07: 7,
    operations_land_08: 8,
    operations_land_09: 9,
    operations_land_10: 10,
    operations_land_11: 11,
    operations_land_12: 12,
    operations_land_13: 13,
    operations_land_14: 14,
    operations_land_15: 15
);

#[test]
#[ignore = "about 35 s on every core (docs/tests.md#crossed-operations)"]
fn every_operation_leaves_a_document_that_stretches() {
    let h = crossed();
    check(&h, &plays(h.document()).iter().collect::<Vec<_>>(), true);
}

#[test]
fn every_operation_is_crossed_or_set_apart() {
    let h = crossed();
    let plays = plays(h.document());
    let mut told = Vec::new();
    for name in variants() {
        // One that lands: refused everywhere, it would show nothing.
        let lands = plays.iter().any(|p| variant(&p.op) == name && h.clone().apply(p.op.clone()).is_ok());
        match (lands, APART.contains(&name.as_str())) {
            (false, false) => told.push(format!("{name}: never lands — play it in plays(), or add it to APART")),
            (true, true) => told.push(format!("{name}: played, take it off APART")),
            _ => {}
        }
    }
    let names: BTreeSet<&str> = plays.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names.len(), plays.len(), "each play has a name of its own");
    told.extend(known().iter().filter(|(name, _)| !names.contains(name)).map(|(name, _)| format!("crossed.txt: no play {name}")));
    assert!(told.is_empty(), "{}\n(docs/tests.md#crossed-operations)", told.join("\n"));
}
