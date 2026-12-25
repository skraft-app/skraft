//! The kernel as an operation sees it: a [`Solver`] that records the calls ([`Recorder`]),
//! another that hands out their results ([`Replayer`]).

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use glam::DAffine3;
use skraft_kernel::names::{FaceMap, NodeOp, RecipeNames, TreeBody};
use skraft_kernel::paneling::{PanelMade, PanelTask};
use skraft_kernel::{Bound, Display, EARLIER, Job, Output, Primitive, SlabNames, Solid, Stretch, Task};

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
    /// What of `solid` lies between `lower` and `upper` along the Z of `frame` ([`Task::Slab`]);
    /// with `names` (how its faces are named), its face map too when the kernel gives one.
    fn slab(
        &mut self,
        solid: &Arc<Solid>,
        frame: &DAffine3,
        lower: Bound,
        upper: Bound,
        names: Option<&SlabNames>,
    ) -> Result<(Arc<Solid>, Option<FaceMap>)>;
    /// A panel of `solid`, its faces named by `names` ([`Task::Panel`]): its solid in its own
    /// axes, its face map, where it lies and which of its candidates it is equal to. Recorded,
    /// its axes the identity and equal to none.
    fn panel(&mut self, solid: &Arc<Solid>, names: &SlabNames, task: &PanelTask) -> Result<(Arc<Solid>, Option<FaceMap>, PanelMade)>;
    /// The first of `candidates` equal to `solid`, by its rank, and the motion taking it onto
    /// `solid` ([`Task::Congruent`]). Recorded, none.
    fn congruent(&mut self, solid: &Arc<Solid>, candidates: &[Arc<Solid>]) -> Result<Option<(usize, DAffine3)>>;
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

/// Slabs already computed (a preview of « Trancher », docs/decisions/0078-generators-parts-made-from-a-source.md),
/// with their displays: a slab asked again of a solid the operation did not make is taken from
/// here, with no kernel task. Filled by the app's previews at any time: what an operation's first
/// pass took from here is handed to its second ([`FirstPass`]), so both read the same, whatever is
/// remembered or forgotten meanwhile. Each with its source: the key's fingerprint reads only the
/// counts and the vertices, so a source of the same vertices but other curves (a bulge turned
/// over keeps its ends) is told apart by its whole record ([`same_source`]).
type KnownSlab = Entry<SlabKey, SlabOut>;
/// Kept known: a preview's both sides, of a few parts.
static KNOWN_SLABS: Known<SlabKey, SlabOut> = Known::new(32);
/// A slab made: its solid, its display, its face map.
type SlabOut = (Arc<Solid>, std::result::Result<Display, String>, Option<FaceMap>);

/// What was computed of a source, by what makes it: its key, the source, what was made.
type Entry<K, V> = (K, Arc<Solid>, V);

/// What was computed of sources, remembered by key and source ([`same_source`]): the last
/// `max` kept, the oldest forgotten first.
struct Known<K, V> {
    entries: std::sync::Mutex<Vec<Entry<K, V>>>,
    max: usize,
}

impl<K: PartialEq + Clone, V: Clone> Known<K, V> {
    const fn new(max: usize) -> Self {
        Known { entries: std::sync::Mutex::new(Vec::new()), max }
    }

    /// Remembers `value`, made of `source` by `key`, in the stead of what was.
    fn remember(&self, key: K, source: &Arc<Solid>, value: V) {
        let Ok(mut known) = self.entries.lock() else { return };
        known.retain(|(k, of, _)| !(*k == key && same_source(of, source)));
        if known.len() >= self.max {
            drop(known.remove(0));
        }
        known.push((key, source.clone(), value));
    }

    /// What is remembered made of `source` by `key`, if any.
    fn find(&self, key: &K, source: &Solid) -> Option<Entry<K, V>> {
        find(&self.entries.lock().ok()?, key, source).cloned()
    }
}

/// What `key` made of `source` among `entries`, if any.
fn find<'k, K: PartialEq, V>(entries: &'k [Entry<K, V>], key: &K, source: &Solid) -> Option<&'k Entry<K, V>> {
    entries.iter().find(|(k, of, _)| k == key && same_source(of, source))
}

/// A slab by what makes it: its solid's fingerprint, the frame and the bounds, bit for bit, and
/// how the solid's faces are named.
#[derive(Clone, Debug, PartialEq)]
struct SlabKey(u64, [u64; 12], [u64; 6], Option<SlabNames>);

fn slab_key(solid: &Solid, frame: &DAffine3, lower: Bound, upper: Bound, names: Option<&SlabNames>) -> SlabKey {
    let bits = |b: Bound| match b {
        Bound::Open => [0, 0, 0],
        Bound::At(z) => [1, z.to_bits(), 0],
        Bound::Extent { fraction, offset } => [2, fraction.to_bits(), offset.to_bits()],
    };
    let (l, u) = (bits(lower), bits(upper));
    SlabKey(
        skraft_kernel::names::fingerprint(solid.record()),
        frame.to_cols_array().map(f64::to_bits),
        [l[0], l[1], l[2], u[0], u[1], u[2]],
        names.cloned(),
    )
}

/// Is `known`, the source an entry was made of, `source`: the same, or an equal record.
fn same_source(known: &Arc<Solid>, source: &Solid) -> bool {
    std::ptr::eq(Arc::as_ptr(known), source) || **known == *source
}

/// What makes a slab: its source, its frame, its bounds, how its source's faces are named.
pub struct SlabOf<'a> {
    pub source: &'a Arc<Solid>,
    pub frame: &'a DAffine3,
    pub lower: Bound,
    pub upper: Bound,
    pub names: Option<&'a SlabNames>,
}

/// Remembers the slab `of` makes: `slab`, its display and its face map
/// (docs/decisions/0078-generators-parts-made-from-a-source.md).
pub fn remember_slab(of: SlabOf<'_>, slab: Arc<Solid>, display: std::result::Result<Display, String>, faces: Option<FaceMap>) {
    let key = slab_key(of.source, of.frame, of.lower, of.upper, of.names);
    KNOWN_SLABS.remember(key, of.source, (slab, display, faces));
}

/// Panels already computed (a preview of « Panneauter », docs/decisions/0078-generators-parts-made-from-a-source.md),
/// with their displays, face maps and axes: a panel asked again of a solid the operation did not
/// make is taken from here, built no more — which candidate it is equal to, depending on the
/// operation, still asked of the kernel ([`Task::PanelMade`]) when it has candidates. Filled by
/// the app's previews at any time, an operation's second pass reading what its first took
/// ([`FirstPass`]). Each with its source, told apart by its whole record as a slab's
/// ([`KnownSlab`]).
type KnownPanel = Entry<PanelKey, PanelOut>;
/// Kept known: a preview's, of a few sources.
static KNOWN_PANELS: Known<PanelKey, PanelOut> = Known::new(64);
/// A panel made: its solid, its display, its face map, its axes.
type PanelOut = (Arc<Solid>, std::result::Result<Display, String>, Option<FaceMap>, DAffine3);

/// A panel by what makes it: its source's fingerprint, how its faces are named, its task but
/// for its candidates (they decide only which panel it is equal to).
#[derive(Clone, Debug, PartialEq)]
struct PanelKey(u64, SlabNames, PanelTask);

/// The key of the panel `task` makes of `source`; none when its faces are named by a task of the
/// same job (never known).
fn panel_key(source: &Solid, names: &SlabNames, task: &PanelTask) -> Option<PanelKey> {
    if matches!(names, SlabNames::Earlier | SlabNames::EarlierBody(_)) {
        return None;
    }
    let task = PanelTask { candidates: Vec::new(), ..task.clone() };
    Some(PanelKey(skraft_kernel::names::fingerprint(source.record()), names.clone(), task))
}

/// Remembers the panel `task` makes of `source`, its faces named by `names`: `panel`, its
/// display, its face map, its axes (docs/decisions/0078-generators-parts-made-from-a-source.md).
pub fn remember_panel(
    source: &Arc<Solid>,
    names: &SlabNames,
    task: &PanelTask,
    panel: Arc<Solid>,
    display: std::result::Result<Display, String>,
    faces: Option<FaceMap>,
    frame: DAffine3,
) {
    let Some(key) = panel_key(source, names, task) else { return };
    KNOWN_PANELS.remember(key, source, (panel, display, faces, frame));
}

/// What an operation's first pass ([`crate::Document::prepare`]) hands to its second
/// ([`crate::Document::commit`]): the slabs and panels it took from those remembered
/// ([`remember_slab`], [`remember_panel`]) — the second takes them from here, never from what is
/// remembered then, another document's preview may have remembered or forgotten some meanwhile —
/// and the tasks it recorded, which the second makes again and checks, call by call: the two
/// passes must make the same calls, or the outputs handed out are another's
/// (docs/model/kernel.md#pure-kernel-tasks).
#[derive(Clone, Debug, Default)]
pub struct FirstPass {
    slabs: Vec<KnownSlab>,
    panels: Vec<KnownPanel>,
    tasks: Vec<Task>,
}

/// Whether `now`, a call of the second pass, is `first`, the first's at its place: the same
/// shape asked — the same solids, placed alike, the same parameters. How faces are named is left
/// out, and where a node's tree starts from a result computed already: the first pass names a
/// solid, and starts a node from an earlier one ([`Solver::named_later`]), from what it knows
/// before the kernel answers, the shapes the same.
fn same_call(first: &Task, now: &Task) -> bool {
    use Task::*;
    match (first, now) {
        (
            Recipe { base: b1, positives: p1, negatives: n1, intersects: i1, .. },
            Recipe { base: b2, positives: p2, negatives: n2, intersects: i2, .. },
        ) => b1 == b2 && p1 == p2 && n1 == n2 && i1 == i2,
        (Slab { solid: s1, frame: f1, lower: l1, upper: u1, .. }, Slab { solid: s2, frame: f2, lower: l2, upper: u2, .. }) => {
            s1 == s2 && f1 == f2 && l1 == l2 && u1 == u2
        }
        (Panel { solid: s1, panel: p1, .. }, Panel { solid: s2, panel: p2, .. })
        | (PanelMade { solid: s1, panel: p1, .. }, PanelMade { solid: s2, panel: p2, .. }) => s1 == s2 && p1 == p2,
        (Node { children: c1, op: o1, picks: k1 }, Node { children: c2, op: o2, picks: k2 }) => o1 == o2 && k1 == k2 && same_tree(c1, c2),
        (first, now) => first == now,
    }
}

/// Whether the bodies of two levels of a node's tree are the same, placed alike, down to their
/// leaves — a level computed already on either side (an earlier task's, a cache) standing for
/// what is under it.
fn same_tree(first: &[TreeBody], now: &[TreeBody]) -> bool {
    use skraft_kernel::names::TreeNode::{Group, Leaf};
    first.len() == now.len()
        && first.iter().zip(now).all(|(a, b)| {
            a.id == b.id
                && a.negative == b.negative
                && a.intersect == b.intersect
                && a.placement == b.placement
                && match (&a.node, &b.node) {
                    (Leaf { solid: s1, .. }, Leaf { solid: s2, .. }) => s1 == s2,
                    (Group { children: c1, op: o1 }, Group { children: c2, op: o2 }) => o1 == o2 && same_tree(c1, c2),
                    _ => true,
                }
        })
}

/// How the calls of a pass name their solids: as the job does, an input by its index in the
/// job's inputs, a solid an earlier call made as `EARLIER | task`.
trait Numbers {
    fn input(&mut self, s: &Arc<Solid>) -> u32;
}

// The tasks the calls make, written once for both passes: the first records them, the second
// makes them again to check it calls as the first did.

fn primitive_task(primitive: &Primitive) -> Task {
    Task::Primitive { primitive: primitive.clone(), placement: DAffine3::IDENTITY }
}

fn stretch_task(n: &mut impl Numbers, solid: &Arc<Solid>, stretch: &Stretch) -> Task {
    Task::Stretch { solid: n.input(solid), stretch: stretch.clone() }
}

fn transform_task(n: &mut impl Numbers, solid: &Arc<Solid>, transform: &DAffine3) -> Task {
    Task::Transform { solid: n.input(solid), transform: *transform }
}

fn slab_task(n: &mut impl Numbers, solid: &Arc<Solid>, frame: &DAffine3, lower: Bound, upper: Bound, names: Option<&SlabNames>) -> Task {
    Task::Slab { solid: n.input(solid), frame: *frame, lower, upper, names: names.cloned() }
}

fn recipe_task(
    n: &mut impl Numbers,
    base: Option<&Arc<Solid>>,
    positives: &[(Arc<Solid>, DAffine3)],
    negatives: &[(Arc<Solid>, DAffine3)],
    intersects: &[(Arc<Solid>, DAffine3)],
    names: Option<RecipeNames>,
) -> Task {
    let base = base.map(|b| n.input(b));
    let positives = positives.iter().map(|(s, p)| (n.input(s), *p)).collect();
    let negatives = negatives.iter().map(|(s, p)| (n.input(s), *p)).collect();
    let intersects = intersects.iter().map(|(s, p)| (n.input(s), *p)).collect();
    Task::Recipe { base, positives, negatives, intersects, names }
}

fn imprint_task(
    n: &mut impl Numbers,
    source: &Arc<Solid>,
    receiver: &Arc<Solid>,
    placed: &DAffine3,
    previous: Option<&Arc<Solid>>,
    clearance: &skraft_kernel::Clearance,
) -> Task {
    let (source, receiver) = (n.input(source), n.input(receiver));
    let previous = previous.map(|p| n.input(p));
    Task::Imprint { source, receiver, placed: *placed, previous, clearance: *clearance }
}

fn panel_task(n: &mut impl Numbers, solid: &Arc<Solid>, names: &SlabNames, task: &PanelTask, made: bool) -> Task {
    let (solid, names, panel) = (n.input(solid), names.clone(), Box::new(task.clone()));
    if made { Task::PanelMade { solid, names, panel } } else { Task::Panel { solid, names, panel } }
}

fn congruent_task(n: &mut impl Numbers, solid: &Arc<Solid>, candidates: &[Arc<Solid>]) -> Task {
    let solid = n.input(solid);
    let candidates = candidates.iter().map(|c| n.input(c)).collect();
    Task::Congruent { solid, candidates }
}

fn node_task(n: &mut impl Numbers, leaves: &[Arc<Solid>], children: &[TreeBody], op: &NodeOp, picks: &[[f64; 3]]) -> Task {
    let inputs: Vec<u32> = leaves.iter().map(|s| n.input(s)).collect();
    let mut children = children.to_vec();
    skraft_kernel::names::map_leaves(&mut children, &mut |i| inputs[i as usize]);
    Task::Node { children, op: op.clone(), picks: picks.to_vec() }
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
    /// The solids known already (slabs previewed), with their displays: no task for them.
    pub(super) displays: Vec<(Arc<Solid>, std::result::Result<Display, String>)>,
    /// What it took from the slabs and panels remembered, for the second pass.
    pub(super) first: FirstPass,
}

impl Numbers for Recorder {
    fn input(&mut self, s: &Arc<Solid>) -> u32 {
        *self.inputs.entry(Arc::as_ptr(s)).or_insert_with(|| {
            self.job.inputs.push(s.clone());
            (self.job.inputs.len() - 1) as u32
        })
    }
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

    /// The job recorded, and what the second pass is handed: the tasks among it.
    pub(super) fn into_passes(mut self) -> (Job, FirstPass) {
        self.first.tasks = self.job.tasks.clone();
        (self.job, self.first)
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
        self.task(primitive_task(primitive))
    }

    fn recipe(
        &mut self,
        base: Option<&Arc<Solid>>,
        positives: &[(Arc<Solid>, DAffine3)],
        negatives: &[(Arc<Solid>, DAffine3)],
        intersects: &[(Arc<Solid>, DAffine3)],
    ) -> Result<(Arc<Solid>, Vec<usize>)> {
        let task = recipe_task(self, base, positives, negatives, intersects, None);
        Ok((self.task(task)?, Vec::new()))
    }

    fn named_recipe(
        &mut self,
        base: Option<&Arc<Solid>>,
        positives: &[(Arc<Solid>, DAffine3)],
        negatives: &[(Arc<Solid>, DAffine3)],
        intersects: &[(Arc<Solid>, DAffine3)],
        names: Option<RecipeNames>,
    ) -> Result<(Arc<Solid>, Vec<usize>, Option<FaceMap>)> {
        let named = names.is_some();
        let task = recipe_task(self, base, positives, negatives, intersects, names);
        let solid = self.task(task)?;
        // Its face map comes with it: what is cut from it in this job is named by it.
        if named {
            self.nodes.insert(Arc::as_ptr(&solid));
        }
        Ok((solid, Vec::new(), None))
    }

    /// Refused here already when the record cannot be stretched: the operation is refused when
    /// prepared, not when the kernel answers.
    fn stretch(&mut self, solid: &Arc<Solid>, stretch: &Stretch) -> Result<Arc<Solid>> {
        stretch.apply(solid).map_err(skraft_kernel::Error::from)?;
        let task = stretch_task(self, solid, stretch);
        self.task(task)
    }

    fn transform(&mut self, solid: &Arc<Solid>, transform: &DAffine3) -> Result<Arc<Solid>> {
        let task = transform_task(self, solid, transform);
        let moved = self.task(task)?;
        // Its faces in the same order: named as those of the solid moved.
        if self.named_later(solid) {
            self.nodes.insert(Arc::as_ptr(&moved));
        }
        Ok(moved)
    }

    fn imprint(
        &mut self,
        source: &Arc<Solid>,
        receiver: &Arc<Solid>,
        placed: &DAffine3,
        previous: Option<&Arc<Solid>>,
        clearance: &skraft_kernel::Clearance,
    ) -> Result<Arc<Solid>> {
        let task = imprint_task(self, source, receiver, placed, previous, clearance);
        self.task(task)
    }

    fn slab(
        &mut self,
        solid: &Arc<Solid>,
        frame: &DAffine3,
        lower: Bound,
        upper: Bound,
        names: Option<&SlabNames>,
    ) -> Result<(Arc<Solid>, Option<FaceMap>)> {
        // A solid this operation made is a stand-in here: never known (the replay does the same).
        let made = self.inputs.get(&Arc::as_ptr(solid)).is_some_and(|i| i & EARLIER != 0);
        if !made && let Some(known) = KNOWN_SLABS.find(&slab_key(solid, frame, lower, upper, names), solid) {
            let (s, d, f) = known.2.clone();
            self.first.slabs.push(known);
            self.displays.push((s.clone(), d));
            return Ok((s, f));
        }
        let task = slab_task(self, solid, frame, lower, upper, names);
        let s = self.task(task)?;
        // Named, its face map comes with it: a node over it in this job names it so.
        if names.is_some() {
            self.nodes.insert(Arc::as_ptr(&s));
        }
        Ok((s, None))
    }

    fn panel(&mut self, solid: &Arc<Solid>, names: &SlabNames, task: &PanelTask) -> Result<(Arc<Solid>, Option<FaceMap>, PanelMade)> {
        // A solid this operation made is a stand-in here: never known (the replay does the same).
        let made = self.inputs.get(&Arc::as_ptr(solid)).is_some_and(|i| i & EARLIER != 0);
        if !made && let Some(known) = panel_key(solid, names, task).and_then(|key| KNOWN_PANELS.find(&key, solid)) {
            let (s, d, f, frame) = known.2.clone();
            self.first.panels.push(known);
            self.displays.push((s.clone(), d));
            if !task.candidates.is_empty() {
                let made = panel_task(self, solid, names, task, true);
                self.job.tasks.push(made);
            }
            return Ok((s, f, PanelMade { frame, equal: None }));
        }
        let task = panel_task(self, solid, names, task, false);
        let s = self.task(task)?;
        // Named, its face map comes with it: a node over it in this job names it so.
        self.nodes.insert(Arc::as_ptr(&s));
        Ok((s, None, PanelMade::default()))
    }

    fn congruent(&mut self, solid: &Arc<Solid>, candidates: &[Arc<Solid>]) -> Result<Option<(usize, DAffine3)>> {
        let task = congruent_task(self, solid, candidates);
        self.job.tasks.push(task);
        Ok(None)
    }

    fn node(&mut self, leaves: &[Arc<Solid>], children: &[TreeBody], op: &NodeOp, picks: &[[f64; 3]]) -> Result<NodeOutcome> {
        let task = node_task(self, leaves, children, op, picks);
        let solid = self.task(task)?;
        self.nodes.insert(Arc::as_ptr(&solid));
        Ok(NodeOutcome { solid, faces: Vec::new(), op: op.clone(), failed: Vec::new(), refusal: None, inner: Vec::new(), raw: None })
    }

    fn named_later(&self, solid: &Arc<Solid>) -> bool {
        self.nodes.contains(&Arc::as_ptr(solid))
    }
}

/// Hands out the job's outputs, in the order the calls come — each call first made again as a
/// task and checked against the one the first pass recorded at its place: another (a placement
/// that differs, a solid of another task) is refused, [`Refusal::OutOfStep`], rather than given
/// an output computed for another call.
pub(super) struct Replayer {
    outputs: std::vec::IntoIter<Output>,
    pub(super) displays: Vec<(Arc<Solid>, std::result::Result<Display, String>)>,
    /// The solids its calls named, by `Arc` address, as the first pass's job does: an input by
    /// its index, a solid the kernel gave as `EARLIER | task` — what the operation made, never
    /// known.
    numbers: HashMap<*const Solid, u32>,
    /// How many inputs are numbered.
    inputs: u32,
    /// The solids numbered, held so their addresses stay theirs.
    held: Vec<Arc<Solid>>,
    /// The next task, and the output it gave.
    at: usize,
    /// What the first pass handed: its slabs and panels taken from those remembered, its tasks.
    first: FirstPass,
}

impl Numbers for Replayer {
    fn input(&mut self, s: &Arc<Solid>) -> u32 {
        *self.numbers.entry(Arc::as_ptr(s)).or_insert_with(|| {
            self.held.push(s.clone());
            self.inputs += 1;
            self.inputs - 1
        })
    }
}

impl Replayer {
    pub(super) fn new(outputs: Vec<Output>, first: FirstPass) -> Self {
        Replayer { outputs: outputs.into_iter(), displays: Vec::new(), numbers: HashMap::new(), inputs: 0, held: Vec::new(), at: 0, first }
    }

    /// Whether every output was handed out.
    pub(super) fn done(&mut self) -> bool {
        self.outputs.next().is_none()
    }

    /// Did a call of this pass give `solid`, from the kernel?
    fn made(&self, solid: &Arc<Solid>) -> bool {
        self.numbers.get(&Arc::as_ptr(solid)).is_some_and(|i| i & EARLIER != 0)
    }

    /// The output of the call making `task`: refused unless the first pass recorded that task
    /// at its place.
    fn output(&mut self, task: Task) -> Result<Output> {
        let at = self.at;
        self.at += 1;
        if !self.first.tasks.get(at).is_some_and(|first| same_call(first, &task)) {
            return Err(Error::Invalid(Refusal::OutOfStep));
        }
        self.outputs.next().ok_or(Error::Invalid(Refusal::OutOfStep))
    }

    /// `solid`, the kernel's answer to the last call: known from now as that task's.
    fn made_now(&mut self, solid: Solid, display: std::result::Result<Display, String>) -> Arc<Solid> {
        let solid = Arc::new(solid);
        self.displays.push((solid.clone(), display));
        self.numbers.insert(Arc::as_ptr(&solid), EARLIER | (self.at - 1) as u32);
        self.held.push(solid.clone());
        solid
    }

    fn next(&mut self, task: Task) -> Result<Arc<Solid>> {
        match self.output(task)? {
            Output::Solid { solid, display } => Ok(self.made_now(solid, display)),
            _ => Err(Error::Invalid(Refusal::OutOfStep)),
        }
    }

    fn recipe_output(&mut self, task: Task) -> Result<(Arc<Solid>, Vec<usize>, Option<FaceMap>)> {
        match self.output(task)? {
            Output::Recipe { solid, display, failed, faces } => {
                Ok((self.made_now(solid, display), failed.into_iter().map(|k| k as usize).collect(), faces))
            }
            _ => Err(Error::Invalid(Refusal::OutOfStep)),
        }
    }
}

impl Solver for Replayer {
    fn primitive(&mut self, primitive: &Primitive) -> Result<Arc<Solid>> {
        self.next(primitive_task(primitive))
    }

    fn recipe(
        &mut self,
        base: Option<&Arc<Solid>>,
        positives: &[(Arc<Solid>, DAffine3)],
        negatives: &[(Arc<Solid>, DAffine3)],
        intersects: &[(Arc<Solid>, DAffine3)],
    ) -> Result<(Arc<Solid>, Vec<usize>)> {
        let task = recipe_task(self, base, positives, negatives, intersects, None);
        self.recipe_output(task).map(|(solid, failed, _)| (solid, failed))
    }

    fn named_recipe(
        &mut self,
        base: Option<&Arc<Solid>>,
        positives: &[(Arc<Solid>, DAffine3)],
        negatives: &[(Arc<Solid>, DAffine3)],
        intersects: &[(Arc<Solid>, DAffine3)],
        names: Option<RecipeNames>,
    ) -> Result<(Arc<Solid>, Vec<usize>, Option<FaceMap>)> {
        let task = recipe_task(self, base, positives, negatives, intersects, names);
        self.recipe_output(task)
    }

    fn stretch(&mut self, solid: &Arc<Solid>, stretch: &Stretch) -> Result<Arc<Solid>> {
        let task = stretch_task(self, solid, stretch);
        self.next(task)
    }

    fn imprint(
        &mut self,
        source: &Arc<Solid>,
        receiver: &Arc<Solid>,
        placed: &DAffine3,
        previous: Option<&Arc<Solid>>,
        clearance: &skraft_kernel::Clearance,
    ) -> Result<Arc<Solid>> {
        let task = imprint_task(self, source, receiver, placed, previous, clearance);
        self.next(task)
    }

    fn transform(&mut self, solid: &Arc<Solid>, transform: &DAffine3) -> Result<Arc<Solid>> {
        let task = transform_task(self, solid, transform);
        self.next(task)
    }

    fn slab(
        &mut self,
        solid: &Arc<Solid>,
        frame: &DAffine3,
        lower: Bound,
        upper: Bound,
        names: Option<&SlabNames>,
    ) -> Result<(Arc<Solid>, Option<FaceMap>)> {
        if !self.made(solid)
            && let Some((.., (s, d, f))) = find(&self.first.slabs, &slab_key(solid, frame, lower, upper, names), solid).cloned()
        {
            self.displays.push((s.clone(), d));
            return Ok((s, f));
        }
        let task = slab_task(self, solid, frame, lower, upper, names);
        if names.is_none() {
            return Ok((self.next(task)?, None));
        }
        self.recipe_output(task).map(|(solid, _, faces)| (solid, faces))
    }

    fn panel(&mut self, solid: &Arc<Solid>, names: &SlabNames, task: &PanelTask) -> Result<(Arc<Solid>, Option<FaceMap>, PanelMade)> {
        if !self.made(solid)
            && let Some((.., (s, d, f, frame))) =
                panel_key(solid, names, task).and_then(|key| find(&self.first.panels, &key, solid).cloned())
        {
            self.displays.push((s.clone(), d));
            if task.candidates.is_empty() {
                return Ok((s, f, PanelMade { frame, equal: None }));
            }
            let made = panel_task(self, solid, names, task, true);
            return match self.output(made)? {
                Output::PanelMade(made) => Ok((s, f, made)),
                _ => Err(Error::Invalid(Refusal::OutOfStep)),
            };
        }
        let task = panel_task(self, solid, names, task, false);
        match self.output(task)? {
            Output::Panel { solid, display, faces, made } => Ok((self.made_now(solid, display), faces, made)),
            _ => Err(Error::Invalid(Refusal::OutOfStep)),
        }
    }

    fn congruent(&mut self, solid: &Arc<Solid>, candidates: &[Arc<Solid>]) -> Result<Option<(usize, DAffine3)>> {
        let task = congruent_task(self, solid, candidates);
        match self.output(task)? {
            Output::Congruent(found) => Ok(found.map(|(k, t)| (k as usize, t))),
            _ => Err(Error::Invalid(Refusal::OutOfStep)),
        }
    }

    fn node(&mut self, leaves: &[Arc<Solid>], children: &[TreeBody], op: &NodeOp, picks: &[[f64; 3]]) -> Result<NodeOutcome> {
        let task = node_task(self, leaves, children, op, picks);
        match self.output(task)? {
            Output::Node { solid, display, faces, op, failed, refusal, inner, raw } => {
                let solid = self.made_now(solid, display);
                let raw = raw.map(|(s, f)| (Arc::new(s), f));
                Ok(NodeOutcome { solid, faces, op, failed, refusal, inner, raw })
            }
            _ => Err(Error::Invalid(Refusal::OutOfStep)),
        }
    }
}

#[cfg(test)]
mod tests {
    use glam::DVec3;
    use skraft_kernel::names::InputNames;
    use skraft_kernel::paneling::Joint;

    use super::*;

    /// A board's shape, and another of the same vertices but an edge's curve run otherwise (as a
    /// bulge turned over keeps its ends): one fingerprint for both.
    fn twin_shapes() -> (Arc<Solid>, Arc<Solid>) {
        let primitive = Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(1000.0, 200.0, 20.0) };
        let shape = Arc::new(primitive.build().unwrap());
        let mut record = shape.record().clone();
        record.edges[0].interval[1] += 1.0;
        let other = Arc::new(Solid::from_record(record));
        let print = skraft_kernel::names::fingerprint;
        assert_eq!(print(shape.record()), print(other.record()));
        (shape, other)
    }

    /// A call of the second pass is the first's when it asks the same shape, however it names
    /// its faces; a solid placed otherwise is another call.
    #[test]
    fn a_call_placed_otherwise_is_out_of_step() {
        let recipe = |placement: DAffine3, names: Option<RecipeNames>| Task::Recipe {
            base: None,
            positives: vec![(EARLIER, DAffine3::IDENTITY)],
            negatives: vec![(0, placement)],
            intersects: Vec::new(),
            names,
        };
        let first = recipe(DAffine3::IDENTITY, None);
        assert!(
            same_call(
                &first,
                &recipe(
                    DAffine3::IDENTITY,
                    Some(RecipeNames { positives: Vec::new(), negatives: Vec::new(), intersects: Vec::new(), base: None })
                )
            ),
            "named otherwise"
        );
        assert!(!same_call(&first, &recipe(DAffine3::from_rotation_y(0.4), None)), "placed otherwise");
    }

    /// A node's leaf placed otherwise is another call; a level computed already on one side
    /// stands for what is under it on the other.
    #[test]
    fn a_node_s_leaf_placed_otherwise_is_out_of_step() {
        use skraft_kernel::names::TreeNode;
        let body = |placement: DAffine3, node: TreeNode| TreeBody { id: 3, negative: true, intersect: false, placement, node };
        let leaf = || TreeNode::Leaf { solid: 0, recipe: None };
        let group = |placement: DAffine3| TreeNode::Group { children: vec![body(placement, leaf())], op: None };
        let first = [body(DAffine3::IDENTITY, group(DAffine3::IDENTITY))];
        assert!(same_tree(&first, &[body(DAffine3::IDENTITY, group(DAffine3::IDENTITY))]));
        assert!(!same_tree(&first, &[body(DAffine3::IDENTITY, group(DAffine3::from_rotation_y(0.4)))]), "a leaf placed otherwise");
        assert!(same_tree(&first, &[body(DAffine3::IDENTITY, TreeNode::Earlier { solid: EARLIER })]), "computed already");
    }

    #[test]
    fn a_slab_remembered_is_taken_for_its_own_source_alone() {
        let (shape, other) = twin_shapes();
        let (frame, lower, upper) = (DAffine3::IDENTITY, Bound::At(300.0), Bound::Open);
        let slab = Arc::new(Solid::empty());
        remember_slab(SlabOf { source: &shape, frame: &frame, lower, upper, names: None }, slab, Err(String::new()), None);
        let known = |source: &Solid| KNOWN_SLABS.find(&slab_key(source, &frame, lower, upper, None), source);
        assert!(known(&shape).is_some());
        assert!(known(&other).is_none(), "another source of the same vertices");
    }

    #[test]
    fn a_panel_remembered_is_taken_for_its_own_source_alone() {
        let (shape, other) = twin_shapes();
        let names = SlabNames::Given(InputNames::Recipe(None));
        let tags = skraft_kernel::paneling::source_tags(shape.record(), &InputNames::Recipe(None));
        let key = tags[0][0].clone();
        let task = PanelTask {
            faces: vec![key.clone()],
            thickness: 18.0,
            joint: Joint::Flat,
            joints: Vec::new(),
            key,
            candidates: Vec::new(),
            mirrored: false,
        };
        remember_panel(&shape, &names, &task, Arc::new(Solid::empty()), Err(String::new()), None, DAffine3::IDENTITY);
        let known = |source: &Solid| KNOWN_PANELS.find(&panel_key(source, &names, &task).unwrap(), source);
        assert!(known(&shape).is_some());
        assert!(known(&other).is_none(), "another source of the same vertices");
    }
}
