//! Body nodes, rounds and chamfers (docs/decisions/0042-body-nodes-operators.md): made, changed,
//! their preview job and their children's result.

use std::collections::BTreeSet;
use std::sync::Arc;

use glam::{DAffine3, DVec3};
use skraft_kernel::names::{Blend, FaceMap, NodeOp, NodeRefusal, TreeBody, TreeNode};
use skraft_kernel::{Job, Solid, Task};

use crate::document::{Body, BodyOccurrence, Document, EntityPath, Id};
use crate::{Error, Refusal, Result};

use super::bodies::{composition_sign, tree};
use super::{Operation, Outcome, Recorder, Scope, Solver};

impl Document {
    /// Wraps `bodies` of the part `target` places in a new round or chamfer node ([`Operation::Blend`]).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn blend(
        &mut self,
        target: &EntityPath,
        bodies: &[Id],
        blend: Blend,
        size: f64,
        picks: &[DVec3],
        scope: Scope,
        solver: &mut dyn Solver,
    ) -> Result<Outcome> {
        if !(size.is_finite() && size > 0.0) {
            return Err(Error::Invalid(Refusal::NoBodies));
        }
        self.make_node(target, bodies, NodeOp::blend_of(blend, size, Vec::new()), picks, scope, solver)
    }

    /// Wraps `bodies` of the part `target` places in a new taper node ([`Operation::Taper`]):
    /// `slope` its angle, or its inset kept.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn taper(
        &mut self,
        target: &EntityPath,
        bodies: &[Id],
        slope: (f64, Option<f64>),
        pull: DVec3,
        picks: &[DVec3],
        scope: Scope,
        solver: &mut dyn Solver,
    ) -> Result<Outcome> {
        if !taper_slope(slope) || !pull.is_finite() || pull == DVec3::ZERO {
            return Err(Error::Invalid(Refusal::NoBodies));
        }
        self.make_node(target, bodies, taper_op(slope, pull.to_array()), picks, scope, solver)
    }

    /// Wraps `bodies` of the part `target` places in a new body node doing `op`, what it takes
    /// found at `picks`.
    fn make_node(
        &mut self,
        target: &EntityPath,
        bodies: &[Id],
        op: NodeOp,
        picks: &[DVec3],
        scope: Scope,
        solver: &mut dyn Solver,
    ) -> Result<Outcome> {
        let (part, _, ids) = self.bodies_of(target, bodies, scope)?;
        // A generated body rounded, chamfered, tapered as any: its generator names its faces
        // (docs/decisions/0078-generators-parts-made-from-a-source.md).
        let ids = self.editable(part, &ids, true)?;
        if ids.is_empty() {
            return Err(Error::Invalid(Refusal::NoBodies));
        }
        let p = self.part(part)?;
        let defs = p.bodies.clone();
        let mut children: Vec<BodyOccurrence> = p.children.iter().filter(|b| ids.contains(&b.id)).cloned().collect();
        // Negatives alone: a machining rounded, its children the shape it takes away
        // (intersections alone, an intersection rounded).
        let sign = composition_sign(&mut children);
        let composition = crate::BodyComposition { op: Some(op), ..crate::BodyComposition::plain(children, BTreeSet::new()) };
        let picks: Vec<[f64; 3]> = picks.iter().map(|p| p.to_array()).collect();
        let (solid, composition, inner) = Self::computed_composition(&defs, composition, &picks, solver)?;
        if let Some(r) = &composition.refused {
            return Err(Error::Blend(r.clone()));
        }
        note_refused(&mut self.part_mut(part)?.bodies, inner);
        let def = Body { composition: Some(composition), ..Body::new(self.fresh_id(), solid) };
        let body = BodyOccurrence::new(self.fresh_id(), def.id, sign, DAffine3::IDENTITY);
        let id = body.id;
        let p = self.part_mut(part)?;
        let at = p.children.iter().position(|b| ids.contains(&b.id)).unwrap_or(p.children.len());
        p.children.retain(|b| !ids.contains(&b.id));
        p.children.insert(at.min(p.children.len()), body);
        p.bodies.push(def);
        p.failed.retain(|f| !ids.contains(f));
        self.recompute(part, None, solver)?;
        let relocated = ids.iter().map(|&b| (vec![b], vec![id, b])).collect();
        Ok(Outcome { body_occurrences: vec![id], relocated, ..Outcome::default() })
    }

    /// Changes the round or chamfer node `body` ([`Operation::SetBlend`]).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn set_blend(
        &mut self,
        target: &EntityPath,
        body: Id,
        blend: Blend,
        size: f64,
        picks: &[DVec3],
        scope: Scope,
        solver: &mut dyn Solver,
    ) -> Result<Outcome> {
        if !(size.is_finite() && size > 0.0) {
            return Err(Error::Invalid(Refusal::NotANode));
        }
        let change = |op: &mut NodeOp| match op.blend_mut() {
            Some(op) => {
                op.kind = blend;
                op.size = size;
                if !picks.is_empty() {
                    op.edges.clear();
                }
                true
            }
            None => false,
        };
        self.set_node(target, body, &change, picks, scope, solver)
    }

    /// Changes the taper node `body` ([`Operation::SetTaper`]): `slope` its angle, or its inset
    /// kept.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn set_taper(
        &mut self,
        target: &EntityPath,
        body: Id,
        slope: (f64, Option<f64>),
        pull: Option<DVec3>,
        picks: &[DVec3],
        scope: Scope,
        solver: &mut dyn Solver,
    ) -> Result<Outcome> {
        if !taper_slope(slope) || pull.is_some_and(|p| !p.is_finite() || p == DVec3::ZERO) {
            return Err(Error::Invalid(Refusal::NotANode));
        }
        let change = |op: &mut NodeOp| match op.taper_mut() {
            Some(op) => {
                (op.angle, op.inset) = slope;
                if let Some(pull) = pull {
                    op.pull = pull.to_array();
                }
                if !picks.is_empty() {
                    op.fixed = None;
                    op.faces.clear();
                }
                true
            }
            None => false,
        };
        self.set_node(target, body, &change, picks, scope, solver)
    }

    /// Changes the body node `body` by `change` (false: not a node of its kind), what it takes
    /// found again at `picks` when there are some.
    fn set_node(
        &mut self,
        target: &EntityPath,
        body: Id,
        change: &dyn Fn(&mut NodeOp) -> bool,
        picks: &[DVec3],
        scope: Scope,
        solver: &mut dyn Solver,
    ) -> Result<Outcome> {
        let (_, p, _) = self.resolve_part(target)?;
        let b = p.child(body).ok_or(Error::NotFound(body))?;
        let def = b.body;
        if !p.body(def).and_then(|d| d.op()).is_some_and(|o| change(&mut o.clone())) {
            return Err(Error::Invalid(Refusal::NotANode));
        }
        if scope == Scope::This {
            self.separate(target)?;
        }
        let (part, p, _) = self.resolve_part(target)?;
        let defs = p.bodies.clone();
        let mut composition = defs.iter().find(|d| d.id == def).and_then(|d| d.composition.clone()).ok_or(Error::NotFound(def))?;
        if let Some(op) = composition.op.as_mut() {
            change(op);
        }
        let picks: Vec<[f64; 3]> = picks.iter().map(|p| p.to_array()).collect();
        let (solid, composition, inner) = Self::computed_composition(&defs, composition, &picks, solver)?;
        if let Some(r) = &composition.refused {
            return Err(Error::Blend(r.clone()));
        }
        note_refused(&mut self.part_mut(part)?.bodies, inner);
        // Its body's: every occurrence of the node shows it.
        if let Some(d) = self.part_mut(part)?.bodies.iter_mut().find(|d| d.id == def) {
            d.solid = solid;
            d.composition = Some(composition);
        }
        self.recompute(part, None, solver)?;
        Ok(Outcome::default())
    }

    /// The kernel job previewing the round or chamfer `op` ([`Operation::Blend`], or a node
    /// changed, [`Operation::SetBlend`]) — the node's
    /// task alone, not the part computed again around it: its output is the node's solid, or
    /// why the kernel refuses it (docs/tools/rounds.md).
    pub fn blend_job(&self, op: &Operation) -> Result<Job> {
        let (Operation::Blend { target, .. }
        | Operation::SetBlend { target, .. }
        | Operation::Taper { target, .. }
        | Operation::SetTaper { target, .. }) = op
        else {
            return Err(Error::Invalid(Refusal::NotANode));
        };
        let (_, p, _) = self.resolve_container(target)?;
        let (children, node, picks, group) = match op {
            Operation::Blend { occurrences: bodies, blend, size, picks, .. } => {
                let mut children: Vec<BodyOccurrence> = p.children.iter().filter(|b| bodies.contains(&b.id)).cloned().collect();
                // As the operation makes it: negatives alone, a machining rounded (intersections alone, an intersection).
                composition_sign(&mut children);
                (children, NodeOp::blend_of(*blend, *size, Vec::new()), picks, None)
            }
            Operation::Taper { occurrences: bodies, angle, inset, pull, picks, .. } => {
                let mut children: Vec<BodyOccurrence> = p.children.iter().filter(|b| bodies.contains(&b.id)).cloned().collect();
                composition_sign(&mut children);
                (children, taper_op((*angle, *inset), pull.to_array()), picks, None)
            }
            // A taper changed: its faces kept unless picked again.
            Operation::SetTaper { occurrence: body, angle, inset, pull, picks, .. } => {
                let b = p.child(*body).ok_or(Error::NotFound(*body))?;
                let g = p.body(b.body).and_then(|d| d.composition.as_ref()).ok_or(Error::Invalid(Refusal::NotANode))?;
                let mut op = g.op.as_ref().and_then(|o| o.taper()).ok_or(Error::Invalid(Refusal::NotANode))?.clone();
                (op.angle, op.inset) = (*angle, *inset);
                if let Some(pull) = pull {
                    op.pull = pull.to_array();
                }
                if !picks.is_empty() {
                    op.fixed = None;
                    op.faces.clear();
                }
                (g.children.clone(), NodeOp::Taper(op), picks, Some(g))
            }
            // A node changed: its children as they are, its edges kept unless picked again —
            // from their result cached, when it holds.
            Operation::SetBlend { occurrence: body, blend, size, picks, .. } => {
                let b = p.child(*body).ok_or(Error::NotFound(*body))?;
                let g = p.body(b.body).and_then(|d| d.composition.as_ref()).ok_or(Error::Invalid(Refusal::NotANode))?;
                let edges = match (&g.op, picks.is_empty()) {
                    (Some(op), _) if op.blend().is_none() => return Err(Error::Invalid(Refusal::NotANode)),
                    (Some(op), true) => op.edges().to_vec(),
                    (Some(_), false) => Vec::new(),
                    (None, _) => return Err(Error::Invalid(Refusal::NotANode)),
                };
                (g.children.clone(), NodeOp::blend_of(*blend, *size, edges), picks, Some(g))
            }
            _ => return Err(Error::Invalid(Refusal::NotANode)),
        };
        if children.is_empty() {
            return Err(Error::Invalid(Refusal::NoBodies));
        }
        let mut leaves = Vec::new();
        let children = tree(&p.bodies, &children, &mut leaves, &|_| false)?;
        let (children, leaves) = match group {
            Some(g) => {
                let (children, leaves, _) = node_input(g, &children, &leaves);
                (children, leaves)
            }
            None => (children, leaves),
        };
        let mut recorder = Recorder::default();
        let picks: Vec<[f64; 3]> = picks.iter().map(|p| p.to_array()).collect();
        recorder.node(&leaves, &children, &node, &picks)?;
        Ok(recorder.job)
    }

    /// The kernel job seeking the steepest angle the taper `op` ([`Operation::Taper`],
    /// [`Operation::SetTaper`]) builds at, once refused as too steep: [`Document::blend_job`]'s,
    /// its node's task a [`Task::Steepest`] (docs/tools/taper.md).
    pub fn steepest_job(&self, op: &Operation) -> Result<Job> {
        if !matches!(op, Operation::Taper { .. } | Operation::SetTaper { .. }) {
            return Err(Error::Invalid(Refusal::NotANode));
        }
        let mut job = self.blend_job(op)?;
        match job.tasks.pop() {
            Some(Task::Node { children, op, picks }) => job.tasks.push(Task::Steepest { children, op, picks }),
            _ => return Err(Error::Invalid(Refusal::NotANode)),
        }
        Ok(job)
    }

    /// The children's result of the body node `node` of what `target` leads into, where its
    /// edges lie (docs/tools/rounds.md): the node's own cache or `known` when one holds for its
    /// children as they are, else the job computing it (the node's task with no edge to take:
    /// its output is that result, its face map and its display).
    pub fn node_raw(&self, target: &EntityPath, node: Id, known: Option<&Arc<crate::RawCache>>) -> Result<NodeRaw> {
        let (_, p, _) = self.resolve_container(target)?;
        let b = p.child(node).ok_or(Error::NotFound(node))?;
        let g = p.body(b.body).and_then(|d| d.composition.as_ref()).ok_or(Error::Invalid(Refusal::NotANode))?;
        let op = g.op.as_ref().ok_or(Error::Invalid(Refusal::NotANode))?;
        let mut leaves = Vec::new();
        let tree = tree(&p.bodies, &g.children, &mut leaves, &|_| false)?;
        if let Some(c) = g.raw.0.iter().chain(known).find(|c| c.holds(&tree, &leaves)) {
            return Ok(NodeRaw::Ready(c.clone()));
        }
        let (task, task_leaves, _) = node_input(g, &tree, &leaves);
        let mut recorder = Recorder::default();
        recorder.node(&task_leaves, &task, &op.clone().emptied(), &[])?;
        Ok(NodeRaw::Ask(RawAsk { tree, leaves, job: recorder.job }))
    }
}

/// A body node's children's result, as [`Document::node_raw`] finds it.
#[derive(Debug)]
pub enum NodeRaw {
    Ready(Arc<crate::RawCache>),
    Ask(RawAsk),
}

/// The job computing a node's children's result, and the children it is for.
#[derive(Debug)]
pub struct RawAsk {
    pub tree: Vec<TreeBody>,
    pub leaves: Vec<Arc<Solid>>,
    pub job: Job,
}

impl RawAsk {
    /// Is it for the same children as `other`?
    pub fn same(&self, other: &RawAsk) -> bool {
        self.tree == other.tree
            && self.leaves.len() == other.leaves.len()
            && self.leaves.iter().zip(&other.leaves).all(|(a, b)| Arc::ptr_eq(a, b))
    }
}

/// What the kernel gives for a body node ([`Task::Node`]).
pub(crate) struct NodeOutcome {
    pub solid: Arc<Solid>,
    pub faces: FaceMap,
    /// Its operation, as it named what it took.
    pub op: NodeOp,
    pub failed: Vec<Vec<u64>>,
    pub refusal: Option<NodeRefusal>,
    /// The nodes inside computed with it that were refused (by path), and why.
    pub inner: Vec<(Vec<u64>, NodeRefusal)>,
    /// Its children's result before its operation, and its face map (none from a recording).
    pub raw: Option<(Arc<Solid>, FaceMap)>,
}

/// The children a node's task computes and their leaves: from its children's result cached
/// (`group.raw`), when it holds for `tree` (leaves `leaves`, the node's children as they are)
/// or only lacks cutters added since — then that result and those cutters —, else `tree`
/// itself. And whether it came from the cache.
pub(super) fn node_input(
    composition: &crate::BodyComposition,
    tree: &[TreeBody],
    leaves: &[Arc<Solid>],
) -> (Vec<TreeBody>, Vec<Arc<Solid>>, bool) {
    let base = |solid: u32, c: &crate::RawCache| TreeBody {
        id: 0,
        negative: false,
        intersect: false,
        placement: DAffine3::IDENTITY,
        node: TreeNode::Base { solid, faces: c.faces.clone() },
    };
    match composition.raw.0.as_deref() {
        Some(c) if c.holds(tree, leaves) => (vec![base(0, c)], vec![c.solid.clone()], true),
        Some(c) => match c.cutters(tree, leaves) {
            Some(added) => {
                let mut leaves = leaves.to_vec();
                leaves.push(c.solid.clone());
                let children = std::iter::once(base((leaves.len() - 1) as u32, c)).chain(added.iter().cloned()).collect();
                (children, leaves, true)
            }
            None => (tree.to_vec(), leaves.to_vec(), false),
        },
        None => (tree.to_vec(), leaves.to_vec(), false),
    }
}

/// The nodes inside a composition computed with it that were refused: their bodies, and why
/// ([`Document::computed_group`]), for [`note_refused`].
pub(crate) type InnerRefusals = Vec<(Id, NodeRefusal)>;

/// The refusals of the nodes inside a composition computed with it, on their bodies (`defs`):
/// computed from their leaves with their parent (no face map of their own), they were not
/// on their own, and would else show their last state.
pub(crate) fn note_refused(defs: &mut [Body], inner: InnerRefusals) {
    for (def, why) in inner {
        if let Some(g) = defs.iter_mut().find(|d| d.id == def).and_then(|d| d.composition.as_mut()) {
            g.refused = Some(why);
        }
    }
}

/// Is `slope` a taper's: an angle (degrees) not nought, below a right angle either way; or an
/// inset (mm) not nought.
fn taper_slope((angle, inset): (f64, Option<f64>)) -> bool {
    match inset {
        Some(inset) => inset.is_finite() && inset != 0.0,
        None => angle.is_finite() && angle != 0.0 && angle.abs() < skraft_kernel::STEEPEST,
    }
}

/// A taper of `slope` (its angle, or its inset kept) along `pull`, its faces to pick.
fn taper_op(slope: (f64, Option<f64>), pull: [f64; 3]) -> NodeOp {
    let mut op = NodeOp::taper_of(slope.0, pull);
    if let Some(t) = op.taper_mut() {
        t.inset = slope.1;
    }
    op
}
