//! Body nodes, rounds and chamfers (docs/decisions/0042-body-nodes-operators.md): made, changed,
//! their preview job and their children's result.

use std::collections::BTreeSet;
use std::sync::Arc;

use glam::{DAffine3, DVec3};
use skraft_kernel::names::{Blend, FaceMap, NodeEdges, NodeOp, NodeRefusal, Section, Side, TreeBody, TreeNode};
use skraft_kernel::{Job, Solid};

use crate::document::{Body, BodyDef, Document, EntityPath, Id};
use crate::{Error, Refusal, Result};

use super::bodies::{composition_sign, tree};
use super::{Operation, Outcome, Recorder, Scope, Solver};

/// What [`Operation::Blend`] and [`Operation::SetBlend`] ask of a node: its kind, size and
/// section, its edges nearest `picks`, their `sides`.
pub(super) struct BlendAsked<'a> {
    pub blend: Blend,
    pub size: f64,
    pub section: Section,
    pub picks: &'a [DVec3],
    pub sides: &'a [Side],
}

impl BlendAsked<'_> {
    /// A size and a section the kind takes, `sides` one per pick or none.
    fn sound(&self) -> bool {
        self.size.is_finite()
            && self.size > 0.0
            && self.section.fits(self.blend)
            && (self.sides.is_empty() || self.sides.len() == self.picks.len())
    }

    fn op(&self, edges: Vec<NodeEdges>) -> NodeOp {
        NodeOp::blend_with(self.blend, self.size, self.section, edges)
    }

    fn picks(&self) -> Vec<[f64; 3]> {
        self.picks.iter().map(|p| p.to_array()).collect()
    }
}

impl Document {
    /// Wraps `bodies` of the part `target` places in a new round or chamfer node ([`Operation::Blend`]).
    pub(super) fn blend(
        &mut self,
        target: &EntityPath,
        bodies: &[Id],
        asked: BlendAsked<'_>,
        scope: Scope,
        solver: &mut dyn Solver,
    ) -> Result<Outcome> {
        let (part, _, ids) = self.bodies_of(target, bodies, scope)?;
        let ids = self.editable(part, ids)?;
        if ids.is_empty() || !asked.sound() {
            return Err(Error::Invalid(Refusal::NoBodies));
        }
        let p = self.part(part)?;
        let defs = p.defs.clone();
        let mut children: Vec<Body> = p.bodies.iter().filter(|b| ids.contains(&b.id)).cloned().collect();
        // Negatives alone: a machining rounded, its children the shape it takes away
        // (intersections alone, an intersection rounded).
        let sign = composition_sign(&mut children);
        let composition =
            crate::BodyComposition { op: Some(asked.op(Vec::new())), ..crate::BodyComposition::plain(children, BTreeSet::new()) };
        let (solid, composition, inner) = Self::computed_composition(&defs, composition, &asked.picks(), asked.sides, solver)?;
        if let Some(r) = &composition.refused {
            return Err(Error::Blend(r.clone()));
        }
        note_refused(&mut self.part_mut(part)?.defs, inner);
        let def = BodyDef { composition: Some(composition), ..BodyDef::new(self.fresh_id(), solid) };
        let body = Body::new(self.fresh_id(), def.id, sign, DAffine3::IDENTITY);
        let id = body.id;
        let p = self.part_mut(part)?;
        let at = p.bodies.iter().position(|b| ids.contains(&b.id)).unwrap_or(p.bodies.len());
        p.bodies.retain(|b| !ids.contains(&b.id));
        p.bodies.insert(at.min(p.bodies.len()), body);
        p.defs.push(def);
        p.failed.retain(|f| !ids.contains(f));
        self.recompute(part, None, solver)?;
        let relocated = ids.iter().map(|&b| (vec![b], vec![id, b])).collect();
        Ok(Outcome { bodies: vec![id], relocated, ..Outcome::default() })
    }

    /// Changes the round or chamfer node `body` ([`Operation::SetBlend`]).
    pub(super) fn set_blend(
        &mut self,
        target: &EntityPath,
        body: Id,
        asked: BlendAsked<'_>,
        scope: Scope,
        solver: &mut dyn Solver,
    ) -> Result<Outcome> {
        if !asked.sound() {
            return Err(Error::Invalid(Refusal::NotANode));
        }
        let (_, p, _) = self.resolve_part(target)?;
        let b = p.body(body).ok_or(Error::NotFound(body))?;
        let def = b.def;
        if p.def(def).and_then(|d| d.op()).and_then(|o| o.blend()).is_none() {
            return Err(Error::Invalid(Refusal::NotANode));
        }
        if scope == Scope::This {
            self.separate(target)?;
        }
        let (part, p, _) = self.resolve_part(target)?;
        let defs = p.defs.clone();
        let mut composition = defs.iter().find(|d| d.id == def).and_then(|d| d.composition.clone()).ok_or(Error::NotFound(def))?;
        // Its edges picked again: their names given again by the kernel, which reads the
        // sides they had from the ones it is given.
        let kept = composition.op.as_ref().map(|o| o.edges().to_vec()).unwrap_or_default();
        let picks = asked.picks();
        let op = asked.op(kept);
        composition.op = Some(op);
        let (solid, composition, inner) = Self::computed_composition(&defs, composition, &picks, asked.sides, solver)?;
        if let Some(r) = &composition.refused {
            return Err(Error::Blend(r.clone()));
        }
        note_refused(&mut self.part_mut(part)?.defs, inner);
        // Its definition's: every copy of the node shows it.
        if let Some(d) = self.part_mut(part)?.defs.iter_mut().find(|d| d.id == def) {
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
        let (Operation::Blend { target, .. } | Operation::SetBlend { target, .. }) = op else {
            return Err(Error::Invalid(Refusal::NotANode));
        };
        let (_, p, _) = self.resolve_container(target)?;
        let (children, node, picks, group) = match op {
            Operation::Blend { bodies, blend, size, section, picks, sides, .. } => {
                let mut children: Vec<Body> = p.bodies.iter().filter(|b| bodies.contains(&b.id)).cloned().collect();
                // As the operation makes it: negatives alone, a machining rounded (intersections alone, an intersection).
                composition_sign(&mut children);
                (children, NodeOp::blend_with(*blend, *size, *section, Vec::new()), (picks, sides), None)
            }
            // A node changed: its children as they are, its edges kept unless picked again —
            // from their result cached, when it holds.
            Operation::SetBlend { body, blend, size, section, picks, sides, .. } => {
                let b = p.body(*body).ok_or(Error::NotFound(*body))?;
                let g = p.def(b.def).and_then(|d| d.composition.as_ref()).ok_or(Error::Invalid(Refusal::NotANode))?;
                // Its edges kept: by their names, or (picked again) for the sides they had.
                let edges = match &g.op {
                    Some(op) if op.blend().is_some() => op.edges().to_vec(),
                    _ => return Err(Error::Invalid(Refusal::NotANode)),
                };
                (g.children.clone(), NodeOp::blend_with(*blend, *size, *section, edges), (picks, sides), Some(g))
            }
            _ => return Err(Error::Invalid(Refusal::NotANode)),
        };
        if children.is_empty() {
            return Err(Error::Invalid(Refusal::NoBodies));
        }
        let mut leaves = Vec::new();
        let children = tree(&p.defs, &children, &mut leaves)?;
        let (children, leaves) = match group {
            Some(g) => {
                let (children, leaves, _) = node_input(g, &children, &leaves);
                (children, leaves)
            }
            None => (children, leaves),
        };
        let mut recorder = Recorder::default();
        let (picks, sides) = picks;
        let picks: Vec<[f64; 3]> = picks.iter().map(|p| p.to_array()).collect();
        recorder.node(&leaves, &children, &node, &picks, sides)?;
        Ok(recorder.job)
    }

    /// The children's result of the body node `node` of what `target` leads into, where its
    /// edges lie (docs/tools/rounds.md): the node's own cache or `known` when one holds for its
    /// children as they are, else the job computing it (the node's task with no edge to take:
    /// its output is that result, its face map and its display).
    pub fn node_raw(&self, target: &EntityPath, node: Id, known: Option<&Arc<crate::RawCache>>) -> Result<NodeRaw> {
        let (_, p, _) = self.resolve_container(target)?;
        let b = p.body(node).ok_or(Error::NotFound(node))?;
        let g = p.def(b.def).and_then(|d| d.composition.as_ref()).ok_or(Error::Invalid(Refusal::NotANode))?;
        let op = g.op.as_ref().ok_or(Error::Invalid(Refusal::NotANode))?;
        let mut leaves = Vec::new();
        let tree = tree(&p.defs, &g.children, &mut leaves)?;
        if let Some(c) = g.raw.0.iter().chain(known).find(|c| c.holds(&tree, &leaves)) {
            return Ok(NodeRaw::Ready(c.clone()));
        }
        let (task, task_leaves, _) = node_input(g, &tree, &leaves);
        let mut recorder = Recorder::default();
        recorder.node(&task_leaves, &task, &op.clone().with_edges(Vec::new()), &[], &[])?;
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
    pub edges: Vec<NodeEdges>,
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

/// The nodes inside a composition computed with it that were refused: their definitions, and why
/// ([`Document::computed_group`]), for [`note_refused`].
pub(crate) type InnerRefusals = Vec<(Id, NodeRefusal)>;

/// The refusals of the nodes inside a composition computed with it, on their definitions (`defs`):
/// computed from their leaves with their parent (no face map of their own), they were not
/// on their own, and would else show their last state.
pub(crate) fn note_refused(defs: &mut [BodyDef], inner: InnerRefusals) {
    for (def, why) in inner {
        if let Some(g) = defs.iter_mut().find(|d| d.id == def).and_then(|d| d.composition.as_mut()) {
            g.refused = Some(why);
        }
    }
}
