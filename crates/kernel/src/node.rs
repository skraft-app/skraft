//! The node task (docs/decisions/0042-body-nodes-operators.md): a node's children computed from
//! their leaves in one kernel session, the leaves' faces tagged by their recipe's names and the
//! tags carried through the booleans by an application attribute of SolidCore's; then the
//! node's operation applied to the edges its names match, and the faces it made tagged in turn.

use std::collections::BTreeSet;

use glam::{DAffine3, DVec3};
use solidcore::boolean::api_brep as b;
use solidcore::geom::attribute::{
    ApplicationValue, Attribute, AttributeHandle, AttributeHandlers, AttributeValue, AttributeView, Behavior, ObjectKey, Placement, ids,
};
use solidcore::topology::brep::p1::num_faces;
use solidcore::{Brep, EntityRef, Kernel};
use solidcore_record::brep::{Brep as Record, Loop};

use crate::engine::{guarded, kernel, kernel_err, move_body, to_record_ordered};
use crate::names::{
    Blend, BlendOp, EdgeName, FaceMap, FaceName, FaceTag, InputNames, NodeEdges, NodeOp, NodeRefusal, STEEPEST, TaperLimit, TaperOp,
    TreeBody, TreeNode, leaf_names, relative, under,
};
use crate::snaps::plane_of;
use crate::{Error, Plane, Result, Solid};

/// The attribute the tags are stored under, among the application's ids.
const TAG: u64 = ids::USER_1 + 42;

/// The leaf faces a face comes from: one, or several where faces merged or one lay on another.
#[derive(Clone, Debug, PartialEq)]
struct Tag(BTreeSet<FaceTag>);

fn tag_on(view: &AttributeView<'_>, x: ObjectKey) -> Option<(AttributeHandle, Tag)> {
    let (h, a) = view.find_attribute(x, TAG)?;
    a.application_value::<Tag>().map(|t| (h, t.clone()))
}

/// `x` given `tag` joined to what it carries.
fn join_onto(view: &AttributeView<'_>, x: ObjectKey, tag: &Tag) -> Vec<Placement> {
    match tag_on(view, x) {
        Some((handle, now)) => {
            let joined = Tag(now.0.union(&tag.0).cloned().collect());
            if joined == now {
                return Vec::new();
            }
            vec![Placement::Edit { handle, value: AttributeValue::Application(ApplicationValue::new(joined)) }]
        }
        None => vec![Placement::Add { on: x, attribute: Attribute::application(TAG, Behavior::Copy, tag.clone()) }],
    }
}

impl AttributeHandlers for Tag {
    // A split: the default, each piece keeps the tag.

    /// The store calls one merge for both sources: each is read from the view, and joined.
    fn merge(&self, view: &AttributeView<'_>, a: ObjectKey, b: ObjectKey, merged: ObjectKey) -> solidcore::Result<Vec<Placement>> {
        let mut all = self.0.clone();
        for x in [a, b, merged] {
            if let Some((_, t)) = tag_on(view, x) {
                all.extend(t.0);
            }
        }
        Ok(join_onto(view, merged, &Tag(all)))
    }

    fn coincident(&self, view: &AttributeView<'_>, _from: ObjectKey, to: ObjectKey) -> solidcore::Result<Vec<Placement>> {
        Ok(join_onto(view, to, self))
    }
}

fn tag(b: &mut Brep, f: solidcore::topology::FaceId, tags: BTreeSet<FaceTag>, call: &str) -> Result<()> {
    if let Some(h) = b.entity_attributes(EntityRef::Face(f)).into_iter().find(|(_, a)| a.attribute_id() == TAG).map(|(h, _)| h) {
        b.remove_attribute(EntityRef::Face(f), h).map_err(|e| kernel_err(call, e))?;
    }
    b.add_attribute(EntityRef::Face(f), Attribute::application(TAG, Behavior::Copy, Tag(tags))).map_err(|e| kernel_err(call, e))?;
    Ok(())
}

// ---- the session ------------------------------------------------------------------------------

/// Each face of `b` (by record index) with its tags, each edge with its faces, and the record's
/// order: what names are read on.
struct Read {
    record: Record,
    order: solidcore_convert::brep::Order,
    tags: Vec<Vec<FaceTag>>,
    edge_faces: Vec<Vec<usize>>,
}

fn read(k: &mut Kernel, b: &mut Brep, call: &str) -> Result<Read> {
    let (record, order) =
        solidcore_convert::brep::to_record(k, b).map_err(|e| Error::Convert { call: call.into(), message: e.to_string() })?;
    let tags = order
        .faces
        .iter()
        .map(|&f| {
            b.find_attribute(EntityRef::Face(f), TAG)
                .and_then(|a| a.application_value::<Tag>())
                .map(|t| t.0.iter().cloned().collect())
                .unwrap_or_default()
        })
        .collect();
    let mut edge_faces = vec![Vec::new(); record.edges.len()];
    for (fi, f) in record.faces.iter().enumerate() {
        for l in &f.loops {
            if let Loop::Edges { edges } = l {
                for e in edges {
                    let list: &mut Vec<usize> = &mut edge_faces[e.edge as usize];
                    if !list.contains(&fi) {
                        list.push(fi);
                    }
                }
            }
        }
    }
    Ok(Read { record, order, tags, edge_faces })
}

impl Read {
    /// The record edge of the kernel edge `e`.
    fn edge_of(&self, e: solidcore::topology::EdgeId) -> Option<usize> {
        self.order.edges.iter().position(|&x| x == e)
    }

    /// The tags of the two faces of record edge `e`, none for a seam or a wire.
    fn faces_of(&self, e: usize) -> Option<(&[FaceTag], &[FaceTag])> {
        match self.edge_faces[e].as_slice() {
            [a, b] => Some((&self.tags[*a], &self.tags[*b])),
            _ => None,
        }
    }

    /// The faces next to record face `fi`, each with the length (chords) of the edges they
    /// share.
    fn next_to(&self, fi: usize) -> Vec<(usize, f64)> {
        let mut out: Vec<(usize, f64)> = Vec::new();
        for (e, fs) in self.edge_faces.iter().enumerate().filter(|(_, fs)| fs.contains(&fi)) {
            let [a, b] = self.record.edges[e].vertices.map(|v| DVec3::from_array(self.record.vertices[v as usize].point));
            for &g in fs.iter().filter(|&&g| g != fi) {
                match out.iter_mut().find(|(h, _)| *h == g) {
                    Some((_, l)) => *l += a.distance(b),
                    None => out.push((g, a.distance(b))),
                }
            }
        }
        out
    }
}

/// The group `children` computed in the session `k`, their leaves' faces tagged from `path`
/// down; `skip` the bodies (paths) left out, `at` the body being added (for a failure).
fn group(k: &mut Kernel, children: &[TreeBody], path: &[u64], cx: &mut Session) -> Result<Option<Brep>> {
    let call = "node";
    let mut shape: Option<Brep> = None;
    // The positives, then the negatives, then the intersections (docs/decisions/0045-intersection-a-third-sign.md).
    let order = children
        .iter()
        .filter(|c| !c.negative && !c.intersect)
        .chain(children.iter().filter(|c| c.negative))
        .chain(children.iter().filter(|c| c.intersect));
    for c in order {
        let here: Vec<u64> = path.iter().copied().chain([c.id]).collect();
        if cx.skip.contains(&here) {
            continue;
        }
        cx.at = Some(here.clone());
        let Some(mut body) = (match &c.node {
            TreeNode::Leaf { solid, recipe } => tagged(k, cx.inputs[*solid as usize], &here, &InputNames::Recipe(recipe.clone()), call)?,
            // A group or a node computed already: its cache, named by its face map.
            TreeNode::Mapped { solid, faces } => tagged(k, cx.inputs[*solid as usize], &here, &InputNames::Map(faces.clone()), call)?,
            // The node's children's result already: named from the node, not from a child.
            TreeNode::Base { solid, faces } => tagged(k, cx.inputs[*solid as usize], path, &InputNames::Map(faces.clone()), call)?,
            // Resolved when the job runs (`names::resolve_earlier`): never here.
            TreeNode::Earlier { .. } => {
                return Err(Error::Convert { call: call.into(), message: "an earlier task's result left unnamed".into() });
            }
            TreeNode::Group { children, op } => {
                let inner = group(k, children, &here, cx)?;
                let inner = match (inner, op) {
                    // Refused, its children's result goes on, and the node is told why.
                    (Some(b), Some(op)) => {
                        let (b, _, refusal) = apply(k, b, op, &[], &here, false)?;
                        if let Some(why) = refusal {
                            cx.inner.push((here.clone(), why));
                        }
                        Some(b)
                    }
                    (inner, _) => inner,
                };
                // Read back and tagged afresh, as a group computed already is: taken as it
                // came out of its booleans, lumps of it flush with the shape it then cuts had
                // their walls tagged with that shape's faces.
                match inner {
                    Some(mut b) => {
                        let (solid, map) = read_map(k, &mut b, call)?;
                        tagged(k, &solid, &[], &InputNames::Map(map), call)?
                    }
                    None => None,
                }
            }
        }) else {
            // An empty child of this node fails in it, as in a recipe (docs/model/bodies.md#empty-parts).
            if path.is_empty() && !matches!(c.node, TreeNode::Base { .. }) {
                cx.empty.push(here);
            }
            continue;
        };
        if !matches!(c.node, TreeNode::Base { .. }) {
            move_body(k, &mut body, &c.placement, call)?;
        }
        let adds = !c.negative && !c.intersect;
        shape = Some(match (shape.take(), adds) {
            (None, true) => body,
            (Some(s), true) => b::boolean_union(k, s, body).map_err(|e| kernel_err(call, e))?,
            (Some(s), false) => {
                let cut = match c.intersect {
                    true => b::boolean_intersection(k, s, body),
                    false => b::boolean_difference(k, s, body),
                }
                .map_err(|e| kernel_err(call, e))?;
                if num_faces(&cut) == 0 {
                    cx.at = None;
                    return Ok(None);
                }
                cut
            }
            // A machining or an intersection with nothing to act on yet: its positives all failed or
            // are empty.
            (None, false) => continue,
        });
    }
    cx.at = None;
    Ok(shape)
}

/// `s` in the session `k`, its faces tagged from `path` down by `names` (a leaf's recipe, or a
/// computed group's face map); none when it is empty.
fn tagged(k: &mut Kernel, s: &Solid, path: &[u64], names: &InputNames, call: &str) -> Result<Option<Brep>> {
    if s.is_empty() {
        return Ok(None);
    }
    let (mut b, order) = solidcore_convert::brep::to_kernel(k, s.record(), true)
        .map_err(|e| Error::Convert { call: call.into(), message: e.to_string() })?;
    let leaf = match names {
        InputNames::Recipe(recipe) => leaf_names(s.record(), recipe.as_ref()),
        InputNames::Map(_) | InputNames::Own(_) => Vec::new(),
    };
    for (i, &f) in order.faces.iter().enumerate() {
        let tags: BTreeSet<FaceTag> = match names {
            InputNames::Recipe(_) => {
                let names = leaf.get(i).cloned().unwrap_or_else(|| vec![FaceName::Face(i as u32)]);
                names.into_iter().map(|face| FaceTag { path: path.to_vec(), face }).collect()
            }
            InputNames::Map(map) => map.get(i).into_iter().flatten().map(|t| under(path, t)).collect(),
            InputNames::Own(map) => map.get(i).into_iter().flatten().cloned().collect(),
        };
        if !tags.is_empty() {
            tag(&mut b, f, tags, call)?;
        }
    }
    Ok(Some(b))
}

/// [`tagged`], then placed by `t`: a recipe's input (`engine::recipe_session`).
pub(crate) fn tagged_placed(k: &mut Kernel, s: &Solid, t: &DAffine3, path: &[u64], names: &InputNames, call: &str) -> Result<Brep> {
    let mut b = tagged(k, s, path, names, call)?.ok_or_else(|| Error::Convert { call: call.into(), message: "an empty input".into() })?;
    move_body(k, &mut b, t, call)?;
    Ok(b)
}

/// `b` as a record, with its face map: each record face's tags.
pub(crate) fn read_map(k: &mut Kernel, b: &mut Brep, call: &str) -> Result<(Solid, FaceMap)> {
    let (solid, order) = to_record_ordered(k, b, call)?;
    let map = order
        .faces
        .iter()
        .map(|&f| {
            b.find_attribute(EntityRef::Face(f), TAG)
                .and_then(|a| a.application_value::<Tag>())
                .map(|t| t.0.iter().cloned().collect())
                .unwrap_or_default()
        })
        .collect();
    Ok((solid, map))
}

/// What a session reads and records.
struct Session<'a> {
    inputs: &'a [&'a Solid],
    skip: Vec<Vec<u64>>,
    at: Option<Vec<u64>>,
    /// The nodes inside, computed from their leaves, that were refused: by path, and why.
    inner: Vec<(Vec<u64>, NodeRefusal)>,
    /// The node's own children left out for being empty, by path.
    empty: Vec<Vec<u64>>,
}

/// `op` applied to `shape`, the result of the node at `path` (its names relative to it); with
/// `picks`, what it takes found at those points instead (the tool's), and named. The shape as
/// it came when the node is refused, and why; the operation as it named what it took.
/// `steepest`: a taper says the steepest angle that builds, whatever its own (a dozen tapers
/// more: [`crate::Task::Steepest`]); else one too steep is refused at once.
fn apply(
    k: &mut Kernel,
    shape: Brep,
    op: &NodeOp,
    picks: &[[f64; 3]],
    path: &[u64],
    steepest: bool,
) -> Result<(Brep, NodeOp, Option<NodeRefusal>)> {
    match op {
        NodeOp::Blend(b) => {
            let (shape, edges, refusal) = apply_blend(k, shape, b, picks, path)?;
            Ok((shape, NodeOp::Blend(BlendOp { edges, ..b.clone() }), refusal))
        }
        NodeOp::Taper(d) => apply_taper(k, shape, d, picks, path, steepest),
    }
}

/// How far from a shape a point picked on its display mesh may lie, mm: the mesh's chord
/// tolerance ([`crate::DISPLAY_CHORD`], its triangles that far inside a curved face at most)
/// twice over, 0.5 at least. The nearest face or edge is taken, so a wider reach takes no
/// neighbour.
fn pick_reach() -> f64 {
    (2.0 * crate::DISPLAY_CHORD).max(0.5)
}

/// [`apply`] for a taper (docs/tools/taper.md): with `picks`, the first on the fixed face, the
/// others on the faces to lean.
fn apply_taper(
    k: &mut Kernel,
    mut shape: Brep,
    op: &TaperOp,
    picks: &[[f64; 3]],
    path: &[u64],
    seek: bool,
) -> Result<(Brep, NodeOp, Option<NodeRefusal>)> {
    let call = "node";
    let before = read(k, &mut shape, call)?;
    let reach = pick_reach();
    let body = solidcore_ops::Body::from_kernel(shape);
    let mut named = op.clone();
    let refused = taper_refused;
    // The record faces taken: the fixed one, then those to lean.
    let (fixed, faces) = if !picks.is_empty() {
        let native: Vec<solidcore::topology::FaceId> = body.kernel().face_list().to_vec();
        let picked = match solidcore_ops::pick::faces(&body, picks, reach) {
            Ok(Ok(p)) => p,
            _ => return refused(body, named, NodeRefusal::NoFace),
        };
        let records: Vec<usize> =
            picked.iter().filter_map(|&x| before.order.faces.iter().position(|&f| Some(&f) == native.get(x))).collect();
        // The fixed face by its own name: of a merged face's, the first; a face to lean by all
        // its names, so that all it covers leans still once split (a drawn cylinder's side, its
        // two half circles, made a prism's two faces).
        let name = |i: usize| before.tags.get(i).and_then(|t| t.first()).map(|t| relative(path, t));
        let names = |i: usize| before.tags.get(i).into_iter().flatten().map(|t| relative(path, t)).collect::<Vec<_>>();
        let Some((&fixed, rest)) = records.split_first().filter(|_| records.len() == picks.len()) else {
            return refused(body, named, NodeRefusal::NoFace);
        };
        named.fixed = name(fixed);
        named.faces.clear();
        let mut faces = Vec::new();
        for &i in rest.iter().filter(|&&i| i != fixed) {
            if !faces.contains(&i) {
                faces.push(i);
                for n in names(i) {
                    if !named.faces.contains(&n) {
                        named.faces.push(n);
                    }
                }
            }
        }
        (fixed, faces)
    } else {
        let matching = |t: &FaceTag| {
            let t = under(path, t);
            (0..before.tags.len()).filter(|&i| before.tags[i].contains(&t)).collect::<Vec<usize>>()
        };
        let Some(f) = &op.fixed else { return refused(body, named, NodeRefusal::NoFace) };
        let mut lost: Vec<FaceTag> = Vec::new();
        let fixed = matching(f).first().copied();
        if fixed.is_none() {
            lost.push(f.clone());
        }
        let mut faces = Vec::new();
        for t in &op.faces {
            let all = matching(t);
            if all.is_empty() {
                lost.push(t.clone());
            }
            for i in all {
                if Some(i) != fixed && !faces.contains(&i) {
                    faces.push(i);
                }
            }
        }
        match fixed {
            Some(fixed) if lost.is_empty() => (fixed, faces),
            _ => return refused(body, named, NodeRefusal::LostFaces(lost)),
        }
    };
    if faces.is_empty() {
        return refused(body, named, NodeRefusal::NoFace);
    }
    lean(body, named, &before, fixed, &faces, seek)
}

/// A taper refused: `body` as it came, the operation as it named what it took, why.
fn taper_refused(body: solidcore_ops::Body, named: TaperOp, why: NodeRefusal) -> Result<(Brep, NodeOp, Option<NodeRefusal>)> {
    Ok((std::mem::take(&mut *body.kernel()), NodeOp::Taper(named), Some(why)))
}

/// [`apply_taper`]'s faces found (`fixed` and `faces`, record faces of `before`): leaned
/// about the fixed face's plane — at the angle `named` keeps, or the one its inset gives at the
/// faces' height —, or, with `seek`, the steepest taper that builds sought instead.
fn lean(
    body: solidcore_ops::Body,
    mut named: TaperOp,
    before: &Read,
    fixed: usize,
    faces: &[usize],
    seek: bool,
) -> Result<(Brep, NodeOp, Option<NodeRefusal>)> {
    use solidcore_record::brep::Surface;
    let (refused, op) = (taper_refused, named.clone());
    // The neutral plane, its normal along the pull.
    let r = &before.record;
    let v = DVec3::from_array;
    let pull = v(op.pull).normalize_or_zero();
    let Some(Plane { point: origin, normal }) = plane_of(&r.faces[fixed].surface).filter(|_| pull != DVec3::ZERO) else {
        return refused(body, named, NodeRefusal::NotFlat);
    };
    let pull = if normal.dot(pull) >= 0.0 { normal } else { -normal };
    // Each face runs along the pull: a plane square to the fixed one, a cylinder about it.
    const ALONG: f64 = 1e-6;
    let upright = faces.iter().all(|&i| match &r.faces[i].surface {
        s @ (Surface::Plane { .. } | Surface::PlaneThrough { .. }) => plane_of(s).is_none_or(|p| p.normal.dot(pull).abs() < ALONG),
        Surface::Cylinder { frame, .. } => v(frame.x_axis).cross(v(frame.y_axis)).normalize_or_zero().cross(pull).length() < ALONG,
        Surface::Cone { .. } => false,
        _ => true,
    });
    if !upright {
        return refused(body, named, NodeRefusal::Inclined);
    }
    // How far the faces reach from the neutral plane along the pull: the height an inset is
    // kept at, the angle following it.
    let height = faces.iter().flat_map(|&i| face_points(r, i)).map(|p| (p - origin).dot(pull)).fold(0.0, f64::max);
    // The inset an angle gives at the far end, a tenth down.
    let inset_of = |degrees: f64| {
        let inset = height * degrees.to_radians().tan();
        ((inset.abs() * 10.0).floor() / 10.0).copysign(inset)
    };
    let angle = match op.inset {
        Some(inset) if height > 0.0 => (inset / height).atan().to_degrees(),
        Some(_) => return refused(body, named, NodeRefusal::NoFace),
        None => op.angle,
    };
    named.angle = angle;
    let (origin, pull) = (origin.to_array(), pull.to_array());
    let taper = |body: &solidcore_ops::Body, order: &solidcore_ops::order::Order, degrees: f64| {
        solidcore_ops::draft(body, order, faces, origin, pull, pull, degrees.to_radians())
    };
    let too_steep = |limit: Option<f64>| match limit {
        Some(angle) => TaperLimit { angle, inset: inset_of(angle), height }.refusal(),
        None => NodeRefusal::TooSteep { angle: None, inset: None, height: None },
    };
    // The steepest sought, whatever the angle: refused with it, or as it is when none is.
    if seek {
        return match steepest(&before.record, angle.signum(), height, &taper)? {
            Some(l) => refused(body, named, l.refusal()),
            None => Ok((std::mem::take(&mut *body.kernel()), NodeOp::Taper(named), None)),
        };
    }
    if !(angle.is_finite() && angle != 0.0 && angle.abs() < STEEPEST) {
        return refused(body, named, too_steep(None));
    }
    if let Err(e) = taper(&body, &before.order, angle) {
        use solidcore_ops::{Error as E, OffsetRefusal as O};
        let why = match e {
            E::OffsetRefused { why: O::DraftClosesWall { largest }, .. } => too_steep(Some(largest.to_degrees())),
            E::OffsetRefused { why: O::DraftConeCloses | O::EdgeVanishes | O::FaceCloses { .. }, .. }
            | E::DraftCutsThrough { .. }
            | E::WallFolds { .. }
            | E::FaceClosesToPoint { .. } => too_steep(None),
            e => NodeRefusal::Kernel(e.to_string()),
        };
        return refused(body, named, why);
    }
    Ok((std::mem::take(&mut *body.kernel()), NodeOp::Taper(named), None))
}

/// The points of record face `i`'s edges, its outline's.
fn face_points(r: &Record, i: usize) -> impl Iterator<Item = DVec3> + '_ {
    r.faces[i]
        .loops
        .iter()
        .filter_map(|l| match l {
            Loop::Edges { edges } => Some(edges),
            _ => None,
        })
        .flatten()
        .flat_map(move |e| r.edges[e.edge as usize].vertices.map(|v| DVec3::from_array(r.vertices[v as usize].point)))
}

/// The steepest taper of `sign` that `taper` builds on the solid `record`, whatever the angle
/// asked: its angle (degrees) and its inset at `height` (mm), each the largest tenth that
/// builds — the inset its own, not the angle's rounded down twice (an angle a tenth down
/// gives an inset short of a ridge's). None when the steepest typed, [`STEEPEST`], builds.
/// The kernel says the angle when it can, else it is found by halving; then each value is
/// tried a tenth up while it builds: some fifteen tapers, each given up when the job is.
fn steepest(
    record: &Record,
    sign: f64,
    height: f64,
    taper: &dyn Fn(&solidcore_ops::Body, &solidcore_ops::order::Order, f64) -> solidcore_ops::Result<()>,
) -> Result<Option<TaperLimit>> {
    // Built, or refused: with the steepest that builds when the kernel says it.
    let builds_at = |degrees: f64| -> Result<std::result::Result<(), Option<f64>>> {
        if solidcore_ops::cancel::current().is_some_and(|t| t.is_cancelled()) {
            return Err(Error::Cancelled);
        }
        let Ok((body, order)) = solidcore_ops::Body::from_record(record, true) else { return Ok(Err(None)) };
        Ok(taper(&body, &order, degrees.copysign(sign)).map_err(|e| match e {
            solidcore_ops::Error::OffsetRefused { why: solidcore_ops::OffsetRefusal::DraftClosesWall { largest }, .. } => {
                Some(largest.to_degrees().abs())
            }
            _ => None,
        }))
    };
    // Between what builds and what fails (or the kernel's word, which builds).
    let (mut builds, mut fails) = (0.0, STEEPEST);
    match builds_at(STEEPEST)? {
        Ok(()) => return Ok(None),
        Err(Some(largest)) if largest < STEEPEST && builds_at(largest)?.is_ok() => (builds, fails) = (largest, largest),
        Err(_) => {}
    }
    // 0.05° apart at most below 89°: eleven halvings.
    if fails > builds {
        for _ in 0..11 {
            let mid = (builds + fails) / 2.0;
            match builds_at(mid)? {
                Ok(()) => builds = mid,
                Err(_) => fails = mid,
            }
        }
    }
    if builds <= 0.0 {
        return Ok(None);
    }
    // Each value a tenth down from what builds, then a tenth up while it builds and the bound
    // found allows it.
    let tenth = |x: f64| (x * 10.0).floor() / 10.0;
    let angle_of = |inset: f64| (inset / height).atan().to_degrees();
    let mut angle = tenth(builds);
    while angle + 0.1 <= fails && builds_at(angle + 0.1)?.is_ok() {
        angle = tenth(angle + 0.1 + 1e-9);
    }
    let mut inset = if height > 0.0 { tenth(height * builds.to_radians().tan()) } else { 0.0 };
    while height > 0.0 && angle_of(inset + 0.1) <= fails && builds_at(angle_of(inset + 0.1))?.is_ok() {
        inset = tenth(inset + 0.1 + 1e-9);
    }
    Ok((angle > 0.0).then(|| TaperLimit { angle: angle.copysign(sign), inset: inset.copysign(sign), height }))
}

/// [`apply`] for a round or a chamfer.
fn apply_blend(
    k: &mut Kernel,
    mut shape: Brep,
    op: &BlendOp,
    picks: &[[f64; 3]],
    path: &[u64],
) -> Result<(Brep, Vec<NodeEdges>, Option<NodeRefusal>)> {
    use solidcore_ops::blend::{Corners, blend};
    let call = "node";
    let before = read(k, &mut shape, call)?;
    let names = EdgeNames::new(&before, shape.edge_list().to_vec(), path);
    let body = solidcore_ops::Body::from_kernel(shape);
    let refused =
        |body: solidcore_ops::Body, taken: Vec<NodeEdges>, why: NodeRefusal| Ok((std::mem::take(&mut *body.kernel()), taken, Some(why)));
    let took = if !picks.is_empty() { names.picked(&body, picks) } else { names.named(k, &body, &op.edges) };
    let (mut edges, taken) = match took {
        Ok(took) => took,
        Err(why) => return refused(body, op.edges.clone(), why),
    };
    edges.sort_unstable();
    edges.dedup();
    if edges.is_empty() {
        return refused(body, taken, NodeRefusal::NoEdge);
    }
    let kind = match op.kind {
        Blend::Round => solidcore_ops::blend::Blend::Round,
        Blend::Chamfer => solidcore_ops::blend::Blend::Chamfer,
    };
    let made = match blend(&body, kind, &edges, &vec![op.size; edges.len()], &[], Corners::Filled) {
        Ok(m) => m.made,
        Err(e) => {
            let why = match e {
                solidcore_ops::Error::TooLarge { size, .. } => NodeRefusal::TooLarge { size: Some(size) },
                solidcore_ops::Error::NoRoom => NodeRefusal::TooLarge { size: None },
                e => NodeRefusal::Kernel(e.to_string()),
            };
            return refused(body, taken, why);
        }
    };
    let mut shape = std::mem::take(&mut *body.kernel());
    let after = read(k, &mut shape, call)?;
    let faces: Vec<solidcore::topology::FaceId> = shape.face_list().to_vec();
    let made: Vec<(solidcore::topology::FaceId, usize)> = made
        .iter()
        .filter_map(|&m| {
            let f = *faces.get(m)?;
            Some((f, after.order.faces.iter().position(|&x| x == f)?))
        })
        .collect();
    let records: Vec<usize> = made.iter().map(|&(_, fi)| fi).collect();
    for (&(f, _), name) in made.iter().zip(made_names(&after, &records, &taken, path)) {
        if let Some(name) = name {
            tag(&mut shape, f, BTreeSet::from([name]), call)?;
        }
    }
    Ok((shape, taken, None))
}

/// The edges of a shape about to be blended, named relative to the node at `path`
/// ([`apply_blend`]).
struct EdgeNames<'a> {
    before: &'a Read,
    /// The shape's kernel edges, and the record edge of each.
    native: Vec<solidcore::topology::EdgeId>,
    record_of: Vec<Option<usize>>,
    path: &'a [u64],
}

impl<'a> EdgeNames<'a> {
    fn new(before: &'a Read, native: Vec<solidcore::topology::EdgeId>, path: &'a [u64]) -> Self {
        let record_of = native.iter().map(|&e| before.edge_of(e)).collect();
        EdgeNames { before, native, record_of, path }
    }

    /// The name of native edge `x`, relative to the node: a tag of each face — of a merged
    /// face, the one nearest the other face's in the tree (most of their paths in common: of
    /// one body first), not the first by id. An edge of board a along a top merged with board
    /// b's would else be named by b's top, and lost once b moved away.
    fn name_of(&self, x: usize) -> Option<EdgeName> {
        let (a, b) = self.before.faces_of(self.record_of[x]?)?;
        let common = |s: &FaceTag, t: &FaceTag| s.path.iter().zip(&t.path).take_while(|(p, q)| p == q).count();
        // The first of the best pairs (`max_by_key` keeps the last of equals: reversed).
        let pairs = a.iter().flat_map(|s| b.iter().map(move |t| (s, t))).collect::<Vec<_>>();
        let (s, t) = pairs.into_iter().rev().max_by_key(|(s, t)| common(s, t))?;
        Some(EdgeName::new(relative(self.path, s), relative(self.path, t)))
    }

    /// The native edges `name` names.
    fn matching(&self, name: &EdgeName) -> Vec<usize> {
        let placed = EdgeName { faces: [under(self.path, &name.faces[0]), under(self.path, &name.faces[1])] };
        (0..self.native.len())
            .filter(|&x| self.record_of[x].and_then(|e| self.before.faces_of(e)).is_some_and(|(a, b)| placed.matches(a, b)))
            .collect()
    }

    /// The edges taken by `picks` on `body`, and their names: by name, all its edges, or only
    /// those picked (their points kept).
    fn picked(&self, body: &solidcore_ops::Body, picks: &[[f64; 3]]) -> std::result::Result<(Vec<usize>, Vec<NodeEdges>), NodeRefusal> {
        let picked = match solidcore_ops::pick::edges(body, picks, pick_reach()) {
            Ok(Ok(p)) => p,
            _ => return Err(NodeRefusal::NoEdge),
        };
        let mut by_name: Vec<(EdgeName, Vec<usize>, Vec<[f64; 3]>)> = Vec::new();
        for (x, p) in picked.iter().zip(picks) {
            let Some(name) = self.name_of(*x) else { continue };
            match by_name.iter_mut().find(|(n, ..)| *n == name) {
                Some((_, xs, ps)) => {
                    if !xs.contains(x) {
                        xs.push(*x);
                        ps.push(*p);
                    }
                }
                None => by_name.push((name, vec![*x], vec![*p])),
            }
        }
        let (mut edges, mut taken) = (Vec::new(), Vec::new());
        for (name, xs, ps) in by_name {
            let all = self.matching(&name);
            let whole = all.iter().all(|x| xs.contains(x));
            edges.extend(if whole { all } else { xs });
            taken.push(NodeEdges { name, near: if whole { Vec::new() } else { ps } });
        }
        Ok((edges, taken))
    }

    /// The edges of `body` the names `taken` name: all of a name's, or those nearest its
    /// points. Refused when a name matches none.
    fn named(
        &self,
        k: &Kernel,
        body: &solidcore_ops::Body,
        taken: &[NodeEdges],
    ) -> std::result::Result<(Vec<usize>, Vec<NodeEdges>), NodeRefusal> {
        let mut edges = Vec::new();
        let mut lost = Vec::new();
        for e in taken {
            let all = self.matching(&e.name);
            if all.is_empty() {
                lost.push(e.name.clone());
                continue;
            }
            if e.near.is_empty() {
                edges.extend(all);
            } else {
                // The kernel's distance to the edge itself: a chord between its ends says
                // nothing of a whole circle (its two ends one vertex).
                let shape = body.kernel();
                for p in &e.near {
                    let p = solidcore::Point3::new(p[0], p[1], p[2]);
                    let d = |x: usize| {
                        solidcore::query::api_queries::edge_closest_point(k, &shape, self.native[x], p)
                            .map_or(f64::INFINITY, |c| c.closest.distance)
                    };
                    // Each distance once: a kernel query (the first of the nearest kept).
                    if let Some((x, _)) = all.iter().map(|&x| (x, d(x))).min_by(|a, b| a.1.total_cmp(&b.1)) {
                        edges.push(x);
                    }
                }
            }
        }
        if !lost.is_empty() {
            return Err(NodeRefusal::Lost(lost));
        }
        Ok((edges, taken.to_vec()))
    }
}

/// The names of the faces a blend made, record faces `made` of `after`, the edges `taken`
/// named relative to the node at `path`, in two passes. A round's (a chamfer's) by the edge it
/// replaces: the taken name whose two faces run longest along it — its rails, not the faces
/// its ends meet. Then a corner's patch, where rounds meet, by the faces around it, the rounds
/// named first (they are all it touches). None for a face left unnamed.
fn made_names(after: &Read, made: &[usize], taken: &[NodeEdges], path: &[u64]) -> Vec<Option<FaceTag>> {
    let mut named: Vec<Option<FaceTag>> = vec![None; made.len()];
    for (k, &fi) in made.iter().enumerate() {
        let next = after.next_to(fi);
        // How long the faces carrying `t` run along it; none when none touches it.
        let along = |t: &FaceTag| {
            let touching: Vec<f64> = next.iter().filter(|(g, _)| after.tags[*g].contains(t)).map(|(_, l)| *l).collect();
            (!touching.is_empty()).then(|| touching.iter().sum::<f64>())
        };
        let best = taken
            .iter()
            .filter_map(|t| {
                let [a, b] = [under(path, &t.name.faces[0]), under(path, &t.name.faces[1])];
                Some((along(&a)?.min(along(&b)?), [relative(path, &a), relative(path, &b)]))
            })
            // The first of the longest (`max_by` keeps the last of equals: reversed).
            .rev()
            .max_by(|x, y| x.0.total_cmp(&y.0));
        named[k] = best.map(|(_, between)| FaceTag { path: path.to_vec(), face: FaceName::Made(Box::new(between)) });
    }
    for k in 0..made.len() {
        if named[k].is_some() {
            continue;
        }
        let around: BTreeSet<FaceTag> = after
            .next_to(made[k])
            .into_iter()
            .flat_map(|(g, _)| match made.iter().position(|&x| x == g) {
                Some(j) => named[j].iter().cloned().collect::<Vec<_>>(),
                None => after.tags[g].clone(),
            })
            .map(|t| relative(path, &t))
            .collect();
        if !around.is_empty() {
            named[k] = Some(FaceTag { path: path.to_vec(), face: FaceName::Corner(around.into_iter().collect()) });
        }
    }
    named
}

/// What [`crate::Task::Node`] gives: the node's solid, what it took by name, the children
/// whose boolean failed (by path), and why it left its children's result as it was.
pub(crate) struct NodeResult {
    pub solid: Solid,
    pub faces: FaceMap,
    /// Its operation, as it named what it took.
    pub op: NodeOp,
    pub failed: Vec<Vec<u64>>,
    pub refusal: Option<NodeRefusal>,
    /// The nodes inside it computed with it that were refused: by path, and why.
    pub inner: Vec<(Vec<u64>, NodeRefusal)>,
    /// Its children's result, before its operation, and its face map: for the node to start
    /// from next time its children are the same, or only cutters were added
    /// ([`TreeNode::Base`]).
    pub raw: Option<(Solid, FaceMap)>,
}

/// [`crate::Task::Node`]: `children` computed in one session, then `op` (with `picks`, its
/// edges taken there); a child whose boolean fails is skipped and the session started again.
/// `steepest`: [`crate::Task::Steepest`]'s, the steepest angle said as a refusal (none when
/// there is no limit).
pub(crate) fn node(inputs: &[&Solid], children: &[TreeBody], op: &NodeOp, picks: &[[f64; 3]], steepest: bool) -> Result<NodeResult> {
    let mut skip: Vec<Vec<u64>> = Vec::new();
    loop {
        let mut cx = Session { inputs, skip: skip.clone(), at: None, inner: Vec::new(), empty: Vec::new() };
        let r = guarded("node", || {
            let mut k = kernel();
            let Some(shape) = group(&mut k, children, &[], &mut cx)? else {
                return Ok(NodeResult {
                    solid: Solid::empty(),
                    faces: Vec::new(),
                    op: op.clone(),
                    failed: Vec::new(),
                    refusal: None,
                    inner: std::mem::take(&mut cx.inner),
                    raw: None,
                });
            };
            cx.at = None;
            let mut shape = shape;
            // Its children's result, unless it is the one it was given as it is.
            let given = matches!(children, [TreeBody { node: TreeNode::Base { .. }, .. }]);
            let raw = if given { None } else { Some(read_map(&mut k, &mut shape, "node")?) };
            let (mut shape, op, refusal) = apply(&mut k, shape, op, picks, &[], steepest)?;
            let (solid, faces) = read_map(&mut k, &mut shape, "node")?;
            Ok(NodeResult { solid, faces, op, failed: Vec::new(), refusal, inner: std::mem::take(&mut cx.inner), raw })
        });
        match r {
            Ok(mut r) => {
                r.failed = skip;
                r.failed.append(&mut cx.empty);
                return Ok(r);
            }
            Err(Error::Cancelled) => return Err(Error::Cancelled),
            Err(e) => match cx.at.take() {
                Some(at) if !skip.contains(&at) => skip.push(at),
                _ => return Err(e),
            },
        }
    }
}
