//! The kernel as an operation sees it: a [`Solver`] that records the calls ([`Recorder`]),
//! another that hands out their results ([`Replayer`]).

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use glam::DAffine3;
use skraft_kernel::names::{FaceMap, NodeOp, RecipeNames, TreeBody};
use skraft_kernel::{Bound, Display, EARLIER, Job, Output, Primitive, Solid, Stretch, Task};

use crate::{Error, Refusal, Result};

use super::NodeOutcome;

/// The kernel, as an operation sees it.
pub(crate) trait Solver {
    fn primitive(&mut self, primitive: &Primitive) -> Result<Arc<Solid>>;
    /// The union of the placed `positives` minus each placed negative, intersected with each
    /// placed intersection, joined to `base` when given ([`Task::Recipe`]); the solid, and the bodies
    /// (by index, positives, negatives then intersections) that failed.
    fn recipe(
        &mut self,
        base: Option<&Arc<Solid>>,
        positives: &[(Arc<Solid>, DAffine3)],
        negatives: &[(Arc<Solid>, DAffine3)],
        intersects: &[(Arc<Solid>, DAffine3)],
    ) -> Result<(Arc<Solid>, Vec<usize>)>;
    /// A recipe, its inputs named ([`Task::Recipe`]'s `names`; a part's base too): the solid,
    /// the bodies that failed, its face map when the kernel gives one.
    fn named_recipe(
        &mut self,
        base: Option<&Arc<Solid>>,
        positives: &[(Arc<Solid>, DAffine3)],
        negatives: &[(Arc<Solid>, DAffine3)],
        intersects: &[(Arc<Solid>, DAffine3)],
        names: Option<RecipeNames>,
    ) -> Result<(Arc<Solid>, Vec<usize>, Option<FaceMap>)>;
    /// `solid` stretched.
    fn stretch(&mut self, solid: &Arc<Solid>, stretch: &Stretch) -> Result<Arc<Solid>>;
    /// `solid` moved by the rigid `transform`, its faces in the same order.
    fn transform(&mut self, solid: &Arc<Solid>, transform: &DAffine3) -> Result<Arc<Solid>>;
    /// The tool `source`, placed by `placed` in `receiver`'s axes, cuts in it, in the axes `frame`
    /// takes them to; `previous` when they no longer meet ([`Task::Imprint`]).
    fn imprint(
        &mut self,
        source: &Arc<Solid>,
        receiver: &Arc<Solid>,
        placed: &DAffine3,
        previous: Option<&Arc<Solid>>,
        clearance: &skraft_kernel::Clearance,
    ) -> Result<Arc<Solid>>;
    /// What of `solid` lies between `lower` and `upper` along the Z of `frame` ([`Task::Slab`]).
    fn slab(&mut self, solid: &Arc<Solid>, frame: &DAffine3, lower: Bound, upper: Bound) -> Result<Arc<Solid>>;
    /// A body node: `children` (their leaves `leaves[i]`) computed, then `op` ([`Task::Node`]).
    fn node(&mut self, leaves: &[Arc<Solid>], children: &[TreeBody], op: &NodeOp, picks: &[[f64; 3]]) -> Result<NodeOutcome>;
    /// Is `solid` what a node task of this job will give, its face map with it — a node above,
    /// in the same operation, then starts from it ([`TreeNode::Earlier`]) rather than computing
    /// it again from its leaves.
    ///
    /// [`TreeNode::Earlier`]: skraft_kernel::names::TreeNode::Earlier
    fn named_later(&self, _solid: &Arc<Solid>) -> bool {
        false
    }
}

/// Records the calls into a job and answers with stand-ins (the operation only stores them,
/// or hands them to a later call: they then name that task's output, [`EARLIER`]).
#[derive(Default)]
pub(crate) struct Recorder {
    pub(super) job: Job,
    /// Inputs already in the job, and the stand-ins handed out (as `EARLIER | task`), by
    /// `Arc` address.
    inputs: HashMap<*const Solid, u32>,
    /// Held so their addresses stay theirs.
    stand_ins: Vec<Arc<Solid>>,
    /// The stand-ins for nodes' results, by `Arc` address ([`Solver::named_later`]).
    nodes: HashSet<*const Solid>,
}

impl Recorder {
    /// Asks whether `source`, placed by `placed`, and `receiver` share material: the index of
    /// the task answering ([`Task::Contact`]).
    pub(crate) fn contact(&mut self, source: &Arc<Solid>, receiver: &Arc<Solid>, placed: DAffine3) -> usize {
        let (source, receiver) = (self.input(source), self.input(receiver));
        self.job.tasks.push(Task::Contact { source, receiver, placed });
        self.job.tasks.len() - 1
    }

    /// The job recorded.
    pub(crate) fn into_job(self) -> Job {
        self.job
    }

    fn input(&mut self, s: &Arc<Solid>) -> u32 {
        *self.inputs.entry(Arc::as_ptr(s)).or_insert_with(|| {
            self.job.inputs.push(s.clone());
            (self.job.inputs.len() - 1) as u32
        })
    }

    fn task(&mut self, task: Task) -> Result<Arc<Solid>> {
        let at = self.job.tasks.len() as u32;
        self.job.tasks.push(task);
        let stand_in = Arc::new(Solid::empty());
        self.inputs.insert(Arc::as_ptr(&stand_in), EARLIER | at);
        self.stand_ins.push(stand_in.clone());
        Ok(stand_in)
    }
}

impl Solver for Recorder {
    fn primitive(&mut self, primitive: &Primitive) -> Result<Arc<Solid>> {
        self.task(Task::Primitive { primitive: primitive.clone(), placement: DAffine3::IDENTITY })
    }

    fn recipe(
        &mut self,
        base: Option<&Arc<Solid>>,
        positives: &[(Arc<Solid>, DAffine3)],
        negatives: &[(Arc<Solid>, DAffine3)],
        intersects: &[(Arc<Solid>, DAffine3)],
    ) -> Result<(Arc<Solid>, Vec<usize>)> {
        let base = base.map(|b| self.input(b));
        let positives = positives.iter().map(|(s, p)| (self.input(s), *p)).collect();
        let negatives = negatives.iter().map(|(s, p)| (self.input(s), *p)).collect();
        let intersects = intersects.iter().map(|(s, p)| (self.input(s), *p)).collect();
        Ok((self.task(Task::Recipe { base, positives, negatives, intersects, names: None })?, Vec::new()))
    }

    fn named_recipe(
        &mut self,
        base: Option<&Arc<Solid>>,
        positives: &[(Arc<Solid>, DAffine3)],
        negatives: &[(Arc<Solid>, DAffine3)],
        intersects: &[(Arc<Solid>, DAffine3)],
        names: Option<RecipeNames>,
    ) -> Result<(Arc<Solid>, Vec<usize>, Option<FaceMap>)> {
        let base = base.map(|b| self.input(b));
        let positives = positives.iter().map(|(s, p)| (self.input(s), *p)).collect();
        let negatives = negatives.iter().map(|(s, p)| (self.input(s), *p)).collect();
        let intersects = intersects.iter().map(|(s, p)| (self.input(s), *p)).collect();
        Ok((self.task(Task::Recipe { base, positives, negatives, intersects, names })?, Vec::new(), None))
    }

    /// Refused here already when the record cannot be stretched: the operation is refused when
    /// prepared, not when the kernel answers.
    fn stretch(&mut self, solid: &Arc<Solid>, stretch: &Stretch) -> Result<Arc<Solid>> {
        stretch.apply(solid).map_err(skraft_kernel::Error::from)?;
        let solid = self.input(solid);
        self.task(Task::Stretch { solid, stretch: stretch.clone() })
    }

    fn transform(&mut self, solid: &Arc<Solid>, transform: &DAffine3) -> Result<Arc<Solid>> {
        let solid = self.input(solid);
        self.task(Task::Transform { solid, transform: *transform })
    }

    fn imprint(
        &mut self,
        source: &Arc<Solid>,
        receiver: &Arc<Solid>,
        placed: &DAffine3,
        previous: Option<&Arc<Solid>>,
        clearance: &skraft_kernel::Clearance,
    ) -> Result<Arc<Solid>> {
        let (source, receiver) = (self.input(source), self.input(receiver));
        let previous = previous.map(|p| self.input(p));
        self.task(Task::Imprint { source, receiver, placed: *placed, previous, clearance: *clearance })
    }

    fn slab(&mut self, solid: &Arc<Solid>, frame: &DAffine3, lower: Bound, upper: Bound) -> Result<Arc<Solid>> {
        let solid = self.input(solid);
        self.task(Task::Slab { solid, frame: *frame, lower, upper })
    }

    fn node(&mut self, leaves: &[Arc<Solid>], children: &[TreeBody], op: &NodeOp, picks: &[[f64; 3]]) -> Result<NodeOutcome> {
        let inputs: Vec<u32> = leaves.iter().map(|s| self.input(s)).collect();
        let mut children = children.to_vec();
        skraft_kernel::names::map_leaves(&mut children, &mut |i| inputs[i as usize]);
        let solid = self.task(Task::Node { children, op: op.clone(), picks: picks.to_vec() })?;
        self.nodes.insert(Arc::as_ptr(&solid));
        Ok(NodeOutcome { solid, faces: Vec::new(), op: op.clone(), failed: Vec::new(), refusal: None, inner: Vec::new(), raw: None })
    }

    fn named_later(&self, solid: &Arc<Solid>) -> bool {
        self.nodes.contains(&Arc::as_ptr(solid))
    }
}

/// Hands out the job's outputs, in the order the calls come (the order they were recorded).
pub(super) struct Replayer {
    pub(super) outputs: std::vec::IntoIter<Output>,
    pub(super) displays: Vec<(Arc<Solid>, std::result::Result<Display, String>)>,
}

impl Replayer {
    fn next(&mut self) -> Result<Arc<Solid>> {
        match self.outputs.next() {
            Some(Output::Solid { solid, display }) => {
                let solid = Arc::new(solid);
                self.displays.push((solid.clone(), display));
                Ok(solid)
            }
            _ => Err(Error::Invalid(Refusal::OutOfStep)),
        }
    }
}

impl Solver for Replayer {
    fn primitive(&mut self, _: &Primitive) -> Result<Arc<Solid>> {
        self.next()
    }

    fn recipe(
        &mut self,
        _: Option<&Arc<Solid>>,
        _: &[(Arc<Solid>, DAffine3)],
        _: &[(Arc<Solid>, DAffine3)],
        _: &[(Arc<Solid>, DAffine3)],
    ) -> Result<(Arc<Solid>, Vec<usize>)> {
        match self.outputs.next() {
            Some(Output::Recipe { solid, display, failed, .. }) => {
                let solid = Arc::new(solid);
                self.displays.push((solid.clone(), display));
                Ok((solid, failed.into_iter().map(|k| k as usize).collect()))
            }
            _ => Err(Error::Invalid(Refusal::OutOfStep)),
        }
    }

    fn named_recipe(
        &mut self,
        _: Option<&Arc<Solid>>,
        _: &[(Arc<Solid>, DAffine3)],
        _: &[(Arc<Solid>, DAffine3)],
        _: &[(Arc<Solid>, DAffine3)],
        _: Option<RecipeNames>,
    ) -> Result<(Arc<Solid>, Vec<usize>, Option<FaceMap>)> {
        match self.outputs.next() {
            Some(Output::Recipe { solid, display, failed, faces }) => {
                let solid = Arc::new(solid);
                self.displays.push((solid.clone(), display));
                Ok((solid, failed.into_iter().map(|k| k as usize).collect(), faces))
            }
            _ => Err(Error::Invalid(Refusal::OutOfStep)),
        }
    }

    fn stretch(&mut self, _: &Arc<Solid>, _: &Stretch) -> Result<Arc<Solid>> {
        self.next()
    }

    fn imprint(
        &mut self,
        _: &Arc<Solid>,
        _: &Arc<Solid>,
        _: &DAffine3,
        _: Option<&Arc<Solid>>,
        _: &skraft_kernel::Clearance,
    ) -> Result<Arc<Solid>> {
        self.next()
    }

    fn transform(&mut self, _: &Arc<Solid>, _: &DAffine3) -> Result<Arc<Solid>> {
        self.next()
    }

    fn slab(&mut self, _: &Arc<Solid>, _: &DAffine3, _: Bound, _: Bound) -> Result<Arc<Solid>> {
        self.next()
    }

    fn node(&mut self, _: &[Arc<Solid>], _: &[TreeBody], _: &NodeOp, _: &[[f64; 3]]) -> Result<NodeOutcome> {
        match self.outputs.next() {
            Some(Output::Node { solid, display, faces, op, failed, refusal, inner, raw }) => {
                let solid = Arc::new(solid);
                self.displays.push((solid.clone(), display));
                let raw = raw.map(|(s, f)| (Arc::new(s), f));
                Ok(NodeOutcome { solid, faces, op, failed, refusal, inner, raw })
            }
            _ => Err(Error::Invalid(Refusal::OutOfStep)),
        }
    }
}
