//! The kernel itself (feature `engine`): SolidCore calls on records, [`run`] for a whole
//! [`Job`], and the services that run jobs inline or on a thread.

use glam::{DAffine3, DVec2, DVec3};
use solidcore::kernel::{Kernel, KernelOptions};
use solidcore::primitive::api_primitives as prim;
use solidcore_record::brep::{Brep as Record, Loop};

use solidcore::kernel::CancelToken;
use solidcore_ops::cancel;

use crate::job::{Display, EARLIER, Job, JobId, JobResult, KernelService, Output, Progress, Quality, Task};
use crate::snaps::EdgeJoin;
use crate::{BooleanOp, Error, Join, Mesh, Primitive, Result, Snaps, Solid, Stretch, is_identity};

impl Primitive {
    pub fn build(&self) -> Result<Solid> {
        match *self {
            Primitive::Prism { origin, ref profile, height } => Solid::new_prism(origin, profile, height),
            Primitive::Revolution { origin, ref profile } => Solid::new_revolution(origin, profile),
            Primitive::Box { origin, size } => Solid::new_box(origin, size),
            Primitive::Cylinder { origin, radius, height } => Solid::new_cylinder(origin, radius, height),
            Primitive::Sphere { center, radius } => Solid::new_sphere(center, radius),
            Primitive::Cone { origin, base_radius, top_radius, height } => Solid::new_cone(origin, base_radius, top_radius, height),
            Primitive::Torus { center, major_radius, minor_radius } => Solid::new_torus(center, major_radius, minor_radius),
        }
    }
}

impl Solid {
    /// A box with one corner at `origin` and the given extents along X, Y, Z.
    pub fn new_box(origin: DVec3, size: DVec3) -> Result<Self> {
        create("box", |k| prim::create_box(k, p3(origin), size.x, size.y, size.z))
    }

    /// A cylinder standing on the XY plane at `origin`, along +Z.
    pub fn new_cylinder(origin: DVec3, radius: f64, height: f64) -> Result<Self> {
        create("cylinder", |k| prim::create_cylinder(k, p3(origin), radius, height))
    }

    /// A sphere centred at `center`.
    pub fn new_sphere(center: DVec3, radius: f64) -> Result<Self> {
        create("sphere", |k| prim::create_sphere(k, p3(center), radius))
    }

    /// A cone (or truncated cone) standing on the XY plane at `origin`, along +Z.
    pub fn new_cone(origin: DVec3, base_radius: f64, top_radius: f64, height: f64) -> Result<Self> {
        create("cone", |k| prim::create_cone(k, p3(origin), base_radius, top_radius, height))
    }

    /// The outline `profile` (corners in the XY plane through `origin`, relative to it, each
    /// with the bulge of its side) extruded along +Z by `height`: SolidCore's planar region of
    /// lines and arcs swept between two levels. Sides of no length and straight corners are
    /// dropped, its fillets made arcs ([`crate::profile::rounded`]); an outline that is not
    /// simple is refused.
    pub fn new_prism(origin: DVec3, profile: &[crate::profile::Corner], height: f64) -> Result<Self> {
        use crate::profile::{self as pr, Side};
        use solidcore::prism::profile::{Loop2, Region2, Seg2};
        let p = pr::rounded(profile);
        if !pr::is_simple(&p) || !(height.is_finite() && height > 0.0) {
            return Err(Error::Kernel { call: "prism".into(), message: "profile not a simple outline, or no height".into() });
        }
        // The outer loop counter-clockwise.
        let p = pr::counter_clockwise(&p);
        let pt = |v: DVec2| solidcore::Point2::new(v.x, v.y);
        let segs = pr::merged_arcs(pr::sides(&p))
            .into_iter()
            .map(|s| match s {
                Side::Line { a, b } => Seg2::Line { a: pt(a), b: pt(b) },
                Side::Arc { c, r, start, sweep, .. } => Seg2::Arc { center: pt(c), radius: r, start, sweep },
            })
            .collect();
        let region = Region2 { outer: Loop2 { segs }, holes: Vec::new() };
        let frame = solidcore::eval::Frame { origin: origin.to_array(), x_axis: [1.0, 0.0, 0.0], y_axis: [0.0, 1.0, 0.0] };
        create("prism", |k| solidcore::prism::extrude::extrude_region(k, &frame, &region, 0.0, height))
    }

    /// A planar region of lines and arcs (`segs`, its outer loop counter-clockwise in the plane,
    /// `holes` clockwise
    /// in it, through `origin` along `x_axis`, `y_axis`) extruded between levels `lo` and `hi` along
    /// its normal: SolidCore's prism (a paneling's cut along an arc,
    /// docs/decisions/0079-paneling-exact-curved-edges.md).
    pub(crate) fn new_extruded_region(
        origin: DVec3,
        x_axis: DVec3,
        y_axis: DVec3,
        segs: Vec<solidcore::prism::profile::Seg2>,
        holes: Vec<Vec<solidcore::prism::profile::Seg2>>,
        lo: f64,
        hi: f64,
    ) -> Result<Self> {
        use solidcore::prism::profile::{Loop2, Region2};
        let region = Region2 { outer: Loop2 { segs }, holes: holes.into_iter().map(|segs| Loop2 { segs }).collect() };
        let frame = solidcore::eval::Frame { origin: origin.to_array(), x_axis: x_axis.to_array(), y_axis: y_axis.to_array() };
        create("prism", |k| solidcore::prism::extrude::extrude_region(k, &frame, &region, lo, hi))
    }

    /// The closed polygon `profile` (in a plane through the axis) turned `angle` radians
    /// (0 < angle ≤ 2π) right-handed about the axis through `origin` along `axis`: SolidCore's
    /// rotational sweep (a paneling's cut along an arc, docs/decisions/0079-paneling-exact-curved-edges.md).
    pub(crate) fn new_turned(profile: &[DVec3], origin: DVec3, axis: DVec3, angle: f64) -> Result<Self> {
        use solidcore_ops::sweep::Curve;
        const CALL: &str = "turned";
        let n = profile.len();
        let curves: Vec<Curve> =
            (0..n).map(|i| Curve::Line { start: profile[i].to_array(), end: profile[(i + 1) % n].to_array() }).collect();
        guarded(CALL, || {
            let kernel_error = |e: solidcore_ops::Error| Error::Kernel { call: CALL.into(), message: e.to_string() };
            let body = solidcore_ops::sweep::revolve(&curves, origin.to_array(), axis.to_array(), angle.min(std::f64::consts::TAU), true)
                .map_err(kernel_error)?;
            let (record, _) = body.to_record().map_err(kernel_error)?;
            Ok(Solid::from_record(record))
        })
    }

    /// The half profile `profile` (corners `(x, z)` in the XZ plane through `origin`, relative
    /// to it, `x` never negative, fillets made arcs) turned a whole turn about the Z axis
    /// through `origin`: SolidCore's rotational sweep. A profile that is not simple, or that
    /// crosses the axis, is refused ([`crate::profile::is_turnable`]).
    pub fn new_revolution(origin: DVec3, profile: &[crate::profile::Corner]) -> Result<Self> {
        use crate::profile::{self as pr, Side};
        use solidcore_ops::sweep::Curve;
        const CALL: &str = "revolution";
        if !pr::is_turnable(profile) {
            return Err(Error::Kernel { call: CALL.into(), message: "half profile not simple, or across its axis".into() });
        }
        // (x, z) in the XZ plane; a point a rounding off the axis put on it.
        let at = |v: DVec2| (origin + DVec3::new(v.x.max(0.0), 0.0, v.y)).to_array();
        let centre = |v: DVec2| (origin + DVec3::new(v.x, 0.0, v.y)).to_array();
        let curves: Vec<Curve> = pr::sides(&pr::rounded(profile))
            .into_iter()
            .map(|s| match s {
                Side::Line { a, b } => Curve::Line { start: at(a), end: at(b) },
                // The 2D angle runs from X towards Z: counter-clockwise about −Y. A clockwise
                // arc turns counter-clockwise about +Y, from the negated angles.
                Side::Arc { c, r, start, sweep, .. } if sweep > 0.0 => Curve::Arc {
                    center: centre(c),
                    axis: [0.0, -1.0, 0.0],
                    reference: [1.0, 0.0, 0.0],
                    radius: r,
                    start,
                    end: start + sweep,
                },
                Side::Arc { c, r, start, sweep, .. } => Curve::Arc {
                    center: centre(c),
                    axis: [0.0, 1.0, 0.0],
                    reference: [1.0, 0.0, 0.0],
                    radius: r,
                    start: -start,
                    end: -start - sweep,
                },
            })
            .collect();
        guarded(CALL, || {
            let kernel_error = |e: solidcore_ops::Error| Error::Kernel { call: CALL.into(), message: e.to_string() };
            let body = solidcore_ops::sweep::revolve(&curves, origin.to_array(), [0.0, 0.0, 1.0], std::f64::consts::TAU, true)
                .map_err(kernel_error)?;
            let (record, _) = body.to_record().map_err(kernel_error)?;
            Ok(Solid::from_record(record))
        })
    }

    /// A torus centred at `center`, around +Z.
    pub fn new_torus(center: DVec3, major_radius: f64, minor_radius: f64) -> Result<Self> {
        create("torus", |k| prim::create_torus(k, p3(center), major_radius, minor_radius))
    }

    /// This solid stretched (docs/tools/stretch.md): its record rewritten, then read
    /// back by the kernel, which checks it.
    pub fn stretched(&self, stretch: &Stretch) -> Result<Self> {
        let record = stretch.apply(self)?.record().clone();
        guarded("stretch", || {
            let mut k = kernel();
            let mut body = to_kernel(&mut k, &record, "stretch")?;
            to_record(&mut k, &mut body, "stretch")
        })
    }

    /// This solid moved by the rigid (or uniformly scaled) transform `t`.
    pub fn transformed(&self, t: &DAffine3) -> Result<Self> {
        if self.is_empty() {
            return Ok(self.clone());
        }
        let m = row_major(t);
        guarded("transform", || {
            let mut k = kernel();
            let mut body = to_kernel(&mut k, &self.record, "transform")?;
            solidcore::topology::brep::mirror::transform_matrix(&mut k, &mut body, &m, false).map_err(|e| kernel_err("transform", e))?;
            to_record(&mut k, &mut body, "transform")
        })
    }

    /// `self op other`, both in the same coordinate system.
    pub fn boolean(&self, other: &Solid, op: BooleanOp) -> Result<Self> {
        let call = op.call();
        guarded(call, || {
            use solidcore::boolean::api_brep as b;
            let mut k = kernel();
            let a = to_kernel(&mut k, &self.record, call)?;
            let o = to_kernel(&mut k, &other.record, call)?;
            let r = match op {
                BooleanOp::Union => b::boolean_union(&mut k, a, o),
                BooleanOp::Difference => b::boolean_difference(&mut k, a, o),
                BooleanOp::Intersection => b::boolean_intersection(&mut k, a, o),
            };
            let mut body = r.map_err(|e| kernel_err(call, e))?;
            // Nothing left (a tool swallowing the target): said so, before the conversion
            // refuses a body without shells.
            if solidcore::topology::brep::p1::num_faces(&body) == 0 {
                return Err(Error::Empty(call.into()));
            }
            let out = to_record(&mut k, &mut body, call)?;
            if out.record.faces.is_empty() {
                return Err(Error::Empty(call.into()));
            }
            Ok(out)
        })
    }

    /// The volume of material it holds (mm³), to a millionth; measured once.
    pub fn volume(&self) -> Result<f64> {
        measured(&self.measured.volume, || {
            guarded("volume", || {
                let mut k = kernel();
                let mut b = to_kernel(&mut k, &self.record, "volume")?;
                solidcore::mass::integrator::properties::brep_volume_default(&k, &mut b, 1e-6).map_err(|e| kernel_err("volume", e))
            })
        })
    }

    /// The solid's exact bounding box, in its own coordinates (the extremes of its faces, not
    /// only of its vertices — a cylinder has a vertex per circle): SolidCore's tight box, its
    /// loose one (which always holds the solid, larger once turned) should the tight one fail;
    /// measured once.
    pub fn bounds(&self) -> Result<(DVec3, DVec3)> {
        measured(&self.measured.bounds, || self.box_of(true))
    }

    /// SolidCore's loose box: it always holds the solid, up to a few times larger, for a
    /// fraction of the exact one's cost on curved faces (docs/ui/loading.md#preview-then-final).
    fn loose_bounds(&self) -> Result<(DVec3, DVec3)> {
        self.box_of(false)
    }

    fn box_of(&self, tight: bool) -> Result<(DVec3, DVec3)> {
        guarded("bounds", || {
            use solidcore::query::api_queries::brep_bounding_box;
            let mut k = kernel();
            let b = to_kernel(&mut k, &self.record, "bounds")?;
            let corners = |e: solidcore::geom::extent3d::Extent3d| {
                (DVec3::new(e.min_at(0), e.min_at(1), e.min_at(2)), DVec3::new(e.max_at(0), e.max_at(1), e.max_at(2)))
            };
            let loose = brep_bounding_box(&k, &b, false).map_err(|e| kernel_err("bounds", e))?;
            if !loose.is_defined() {
                return Err(Error::Empty("bounds".into()));
            }
            if !tight {
                return Ok(corners(loose));
            }
            Ok(brep_bounding_box(&k, &b, true).ok().filter(|t| t.is_defined()).map_or_else(|| corners(loose), corners))
        })
    }

    /// A display mesh of the solid, in its own coordinates.
    pub fn mesh(&self) -> Result<Mesh> {
        self.display().map(|d| d.mesh)
    }

    /// The display mesh and the snap features (what tools infer on), in the solid's own
    /// coordinates: one tessellation for both.
    pub fn display(&self) -> Result<Display> {
        self.display_at(Quality::Final)
    }

    /// [`Solid::display`] at `quality`: the final mesh at [`display_tolerance`], a preview at
    /// a hundredth of the body (`solidcore_tess::preview`), in a fraction of the time; a tier
    /// finer than the final ([`tier_tolerance`]), its mesh alone. Its bounds are its mesh's, widened
    /// by that tolerance within the loose box: the exact box took most of a curved body's time.
    pub fn display_at(&self, quality: Quality) -> Result<Display> {
        // Nothing to draw nor to infer on (an empty part, docs/model/bodies.md).
        if self.is_empty() {
            return Ok(Display::default());
        }
        let bounds = match quality {
            Quality::Preview | Quality::Tier(_) => self.loose_bounds().ok(),
            Quality::Final => self.bounds().ok(),
        };
        // The diagonal of a record's absurd vertices overflows: refused here, SolidCore's mesher
        // taking seconds over its edges before it does (docs/tests.md#fuzzing).
        let diagonal = bounds.or_else(|| self.vertex_bounds()).map(|(lo, hi)| (hi - lo).length());
        if diagonal.is_some_and(|d| !d.is_finite()) {
            return Err(Error::Mesh("vertices too far to have a size".into()));
        }
        let size = diagonal.filter(|s| *s > 1e-6).unwrap_or(100.0);
        guarded("mesh", || {
            let tol = match quality {
                Quality::Preview => solidcore_tess::preview::tolerance(size, 1),
                Quality::Final => display_tolerance(),
                Quality::Tier(k) => tier_tolerance(k),
            };
            let (plan, _) = solidcore_tess::plan(&self.record, &tol, size).map_err(|e| Error::Mesh(e.to_string()))?;
            let (m, _refused) = plan.evaluate();
            let visible: Vec<bool> = (0..m.edges.len()).map(|i| edge_drawn(&self.record, &m, i)).collect();
            let (smooth, joins) = edge_joins(&self.record, &m, &visible);
            if let Quality::Tier(_) = quality {
                return Ok(Display { mesh: Mesh::from_tess(&m, &visible, &smooth), snaps: Snaps::default(), bounds: None, bent: None });
            }
            let polylines: Vec<Vec<DVec3>> = m.edges.iter().map(|e| e.iter().map(|p| DVec3::new(p.x, p.y, p.z)).collect()).collect();
            let bounds = match quality {
                Quality::Preview => preview_bounds(m.positions.iter().map(|p| DVec3::new(p.x, p.y, p.z)), tol.chord, bounds),
                Quality::Final | Quality::Tier(_) => bounds,
            };
            let mesh = Mesh::from_tess(&m, &visible, &smooth);
            Ok(Display {
                bent: if quality == Quality::Final { mesh.bent() } else { None },
                mesh,
                snaps: Snaps::build(&self.record, &polylines, &visible, &joins),
                bounds,
            })
        })
    }
}

/// The display mesh's tolerance: [`crate::DISPLAY_CHORD`], and no facet turning more than
/// `solidcore_tess::DISPLAY_ANGLE` (20°), so small radii look round too.
pub(crate) fn display_tolerance() -> solidcore_tess::MeshTolerance {
    solidcore_tess::MeshTolerance::display(crate::DISPLAY_CHORD)
}

/// Display tier `k`'s tolerance: the chord halved `k` times ([`crate::tier_chord`]), the facet
/// angle divided by √2 `k` times — a facet's sag goes with the square of its angle, so both
/// keep pace (as SolidCraft's `refined_angle`).
pub(crate) fn tier_tolerance(k: u8) -> solidcore_tess::MeshTolerance {
    let k = k.min(crate::DISPLAY_TIERS);
    solidcore_tess::MeshTolerance {
        chord: crate::tier_chord(k),
        angle: Some(solidcore_tess::DISPLAY_ANGLE / std::f64::consts::SQRT_2.powi(i32::from(k))),
    }
}

/// A preview's box: its mesh's, widened by the mesh's tolerance (the faces lie that far from it
/// at most), kept within `loose`, the box holding the solid; `loose` without a mesh.
fn preview_bounds(points: impl Iterator<Item = DVec3>, chord: f64, loose: Option<(DVec3, DVec3)>) -> Option<(DVec3, DVec3)> {
    let Some((lo, hi)) = points.fold(None, |b: Option<(DVec3, DVec3)>, p| Some(b.map_or((p, p), |(lo, hi)| (lo.min(p), hi.max(p))))) else {
        return loose;
    };
    let (lo, hi) = (lo - DVec3::splat(chord), hi + DVec3::splat(chord));
    Some(loose.map_or((lo, hi), |(l, h)| (lo.max(l), hi.min(h))))
}

// ---- jobs -----------------------------------------------------------------------------------

/// The solid a task input names: one of the job's inputs, or what an earlier task produced.
fn input<'a>(job: &'a Job, out: &'a [Output], i: u32) -> Result<&'a Solid> {
    let found = if i & EARLIER != 0 {
        match out.get((i & !EARLIER) as usize) {
            Some(Output::Solid { solid, .. } | Output::Recipe { solid, .. } | Output::Node { solid, .. } | Output::Panel { solid, .. }) => {
                Some(solid)
            }
            _ => None,
        }
    } else {
        job.inputs.get(i as usize).map(|s| &**s)
    };
    found.ok_or_else(|| Error::Convert { call: "job".into(), message: format!("no input {i:#x}") })
}

/// How a slab's or a panel's source `solid` (the job's input `i`) names its faces, read now that
/// the tasks before have run. Named by an earlier task's map, a source it gave none is an empty
/// one (a node whose bodies all went): any other, the job out of step — refused, not named by
/// its faces' ranks, which a round over the slab would follow to other edges.
fn slab_input_names(names: &crate::SlabNames, job: &Job, out: &[Output], i: u32, solid: &Solid) -> Result<crate::names::InputNames> {
    use crate::names::InputNames;
    let earlier = || match earlier_faces(job, out, i) {
        Some(m) => Ok(Some(m)),
        None if solid.is_empty() => Ok(None),
        None => Err(Error::Convert { call: "job".into(), message: format!("no face map from {i:#x}") }),
    };
    Ok(match names {
        crate::SlabNames::Given(n) => n.clone(),
        crate::SlabNames::Earlier => earlier()?.map_or(InputNames::Recipe(None), InputNames::Map),
        crate::SlabNames::EarlierBody(body) => earlier()?.map_or(InputNames::Recipe(None), |m| {
            InputNames::Map(m.iter().map(|tags| tags.iter().map(|t| crate::names::under(&[*body], t)).collect()).collect())
        }),
        crate::SlabNames::Leaf { body, recipe } => InputNames::Map(crate::names::leaf_map(solid.record(), recipe.as_ref(), *body)),
    })
}

/// The face map of what the earlier task `i` (an [`EARLIER`] input) produced, when it gave one:
/// a node's, or a recipe's named; a solid moved, its faces in the same order, that of the solid.
fn earlier_faces(job: &Job, out: &[Output], i: u32) -> Option<crate::names::FaceMap> {
    if i & EARLIER == 0 {
        return None;
    }
    let task = (i & !EARLIER) as usize;
    if let Some(Task::Transform { solid, .. }) = job.tasks.get(task) {
        return earlier_faces(job, out, *solid);
    }
    match out.get(task)? {
        Output::Node { faces, .. } if !faces.is_empty() => Some(faces.clone()),
        Output::Recipe { faces: Some(faces), .. } | Output::Panel { faces: Some(faces), .. } if !faces.is_empty() => Some(faces.clone()),
        _ => None,
    }
}

/// What a job runs with: where its progress goes, and the token that stops it.
pub struct Context<'a> {
    pub report: &'a (dyn Fn(Progress) + Sync),
    pub cancel: Option<CancelToken>,
}

impl Context<'_> {
    /// Nothing reported, nothing to stop.
    pub fn none() -> Context<'static> {
        Context { report: &|_| {}, cancel: None }
    }

    fn cancelled(&self) -> bool {
        self.cancel.as_ref().is_some_and(CancelToken::is_cancelled)
    }
}

/// Runs every task of `job` in order. A task producing a solid that fails fails the job.
pub fn run(job: &Job) -> JobResult {
    run_with(job, &Context::none())
}

/// [`run`], reporting its progress to `cx` and stopped by its token: every SolidCore call the
/// job makes, on this thread and on those it starts ([`parallel_map`]), polls it; a job
/// cancelled at any point fails with [`Error::Cancelled`].
pub fn run_with(job: &Job, cx: &Context) -> JobResult {
    let out = match &cx.cancel {
        Some(token) => cancel::within(token, || run_tasks(job, cx)),
        None => run_tasks(job, cx),
    };
    if cx.cancelled() { Err(Error::Cancelled) } else { out }
}

fn run_tasks(job: &Job, cx: &Context) -> JobResult {
    let solid = |s: Solid| {
        let display = s.display().map_err(|e| e.to_string());
        Output::Solid { solid: s, display }
    };
    let mut out = Vec::with_capacity(job.tasks.len());
    // Each source paneled, by its input: its mesh and its panelings made once for all its panels.
    let mut panel_sources = std::collections::HashMap::new();
    for task in &job.tasks {
        if cx.cancelled() {
            return Err(Error::Cancelled);
        }
        let input = |i: u32| input(job, &out, i);
        let done = match task {
            Task::Primitive { primitive, placement } => {
                let mut s = primitive.build()?;
                if !is_identity(placement) {
                    s = s.transformed(placement)?;
                }
                solid(s)
            }
            Task::Transform { solid: i, transform } => solid(input(*i)?.transformed(transform)?),
            Task::Boolean { target, tool, tool_transform, op } => {
                let (target, tool) = (input(*target)?, input(*tool)?);
                let r = match (op, target.is_empty(), tool.is_empty()) {
                    // A difference never fails for want of material (docs/model/bodies.md#empty-parts):
                    // nothing cut from nothing, nothing cut by nothing, a tool swallowing the
                    // whole target leaving nothing.
                    (BooleanOp::Difference, true, _) => Solid::empty(),
                    (BooleanOp::Difference, false, true) => target.clone(),
                    _ => {
                        let r = match tool_transform {
                            Some(t) => target.boolean(&tool.transformed(t)?, *op),
                            None => target.boolean(tool, *op),
                        };
                        match r {
                            Err(Error::Empty(_)) if *op == BooleanOp::Difference => Solid::empty(),
                            r => r?,
                        }
                    }
                };
                solid(r)
            }
            Task::Recipe { base, positives, negatives, intersects, names } => {
                let placed = |list: &[(u32, DAffine3)]| list.iter().map(|(i, t)| Ok((input(*i)?, *t))).collect::<Result<Vec<_>>>();
                let base = base.map(input).transpose()?;
                let (shape, failed, faces) = recipe(base, &placed(positives)?, &placed(negatives)?, &placed(intersects)?, names.as_ref())?;
                let display = shape.display().map_err(|e| e.to_string());
                Output::Recipe { solid: shape, display, failed, faces }
            }
            Task::Stretch { solid: i, stretch } => solid(input(*i)?.stretched(stretch)?),
            Task::Imprint { source, receiver, placed, previous, clearance } => {
                let previous = previous.map(input).transpose()?;
                solid(input(*receiver)?.imprint_tool(input(*source)?, placed, clearance, previous)?)
            }
            Task::Slab { solid: i, frame, lower, upper, names: None } => solid(input(*i)?.slab(frame, *lower, *upper)?),
            // Named: its face map with it, as a recipe's.
            Task::Slab { solid: i, frame, lower, upper, names: Some(names) } => {
                // Its solid made earlier in the job: named by the map that task gave.
                let names = slab_input_names(names, job, &out, *i, input(*i)?)?;
                let (shape, faces) = input(*i)?.slab_named(frame, *lower, *upper, &names)?;
                let display = shape.display().map_err(|e| e.to_string());
                Output::Recipe { solid: shape, display, failed: Vec::new(), faces }
            }
            Task::Panel { solid: i, names, panel } | Task::PanelMade { solid: i, names, panel } => {
                let names = slab_input_names(names, job, &out, *i, input(*i)?)?;
                let source = input(*i)?;
                let paneled = panel_sources.entry(*i).or_insert_with(|| source.panel_source());
                if matches!(task, Task::PanelMade { .. }) {
                    Output::PanelMade(source.panel_made_on(paneled, &names, panel)?)
                } else {
                    let (shape, faces, made) = source.panel_named_on(paneled, &names, panel)?;
                    let display = shape.display().map_err(|e| e.to_string());
                    Output::Panel { solid: shape, display, faces, made }
                }
            }
            Task::Contact { source, receiver, placed } => Output::Contact(input(*receiver)?.has_contact(input(*source)?, placed)?),
            Task::Project { solid: i, projection } => {
                let tools = projection.bodies().map(|(i, _)| input(*i)).collect::<Result<Vec<_>>>()?;
                Output::Projection(input(*i)?.project(projection, &tools).map(Box::new).map_err(|e| e.to_string()))
            }
            Task::Measure { solid: i } => Output::Measures(input(*i)?.measures().map_err(|e| e.to_string())),
            Task::Congruent { solid: i, candidates } => {
                let solid = input(*i)?;
                let mut found = None;
                for (k, c) in candidates.iter().enumerate() {
                    if let Some(t) = input(*c)?.congruent_to(solid) {
                        found = Some((k as u32, t));
                        break;
                    }
                }
                Output::Congruent(found)
            }
            Task::Node { children, op, picks } | Task::Steepest { children, op, picks } => {
                // The leaves' solids (inputs, or earlier tasks' outputs), indexed afresh.
                let mut children = children.clone();
                let mut at = Vec::new();
                crate::names::map_leaves(&mut children, &mut |i| {
                    at.push(i);
                    (at.len() - 1) as u32
                });
                // A group or a node an earlier task computed: named by that task's face map.
                crate::names::resolve_earlier(&mut children, &mut |i| earlier_faces(job, &out, at[i as usize]));
                let inputs = at.iter().map(|&i| input(i)).collect::<Result<Vec<_>>>()?;
                let steepest = matches!(task, Task::Steepest { .. });
                let r = crate::node::node(&inputs, &children, op, picks, steepest)?;
                if steepest {
                    Output::Steepest(r.refusal.as_ref().and_then(crate::names::TaperLimit::of))
                } else {
                    let display = r.solid.display().map_err(|e| e.to_string());
                    Output::Node {
                        solid: r.solid,
                        display,
                        faces: r.faces,
                        op: r.op,
                        failed: r.failed,
                        refusal: r.refusal,
                        inner: r.inner,
                        raw: r.raw,
                    }
                }
            }
            Task::Display { solid: i, quality } => Output::Display(input(*i)?.display_at(*quality).map_err(|e| e.to_string())),
            Task::ImportStep { bytes } => Output::Step(Box::new(crate::step::read::import(bytes, cx.report)?)),
            Task::ImportSkp { bytes } => Output::Skp(Box::new(crate::skp::read::import(bytes, cx.report)?)),
            Task::ExportSkp { export } => {
                let (bytes, notes) = crate::skp_export::write::export(export, &input)?;
                Output::SkpFile { bytes, notes }
            }
            Task::ExportStep { export } => Output::StepFile(crate::step_export::write::export(export, &input)?),
            Task::ExportMesh { export } => Output::MeshFile(crate::mesh_export::write::export(export, &input)?),
            Task::Panic { message } => guarded("panic", || -> Result<Output> { panic!("{message}") })?,
        };
        out.push(done);
    }
    Ok(out)
}

// ---- recipes ---------------------------------------------------------------------------------

/// The step of [`recipe_session`] joining the base.
const BASE: usize = usize::MAX;

/// `solid` read into the kernel `k`, moved by `t` unless it is the identity.
fn placed_in(k: &mut Kernel, solid: &Solid, t: &DAffine3, call: &str) -> Result<solidcore::Brep> {
    let mut b = to_kernel(k, &solid.record, call)?;
    move_body(k, &mut b, t, call)?;
    Ok(b)
}

/// [`Task::Recipe`]: the union of the placed `positives` minus each placed negative,
/// intersected with each placed intersection, joined to `base` when given; the solid, and the bodies
/// that failed (by index, positives, negatives then intersections), skipped.
///
/// Every step runs in **one kernel session**, the shape read back to a record only at the end:
/// a shape between two steps may be one the record cannot be read back from — two blanks
/// touching along an edge only, until a third fills the corner (SolidCore refuses « a sheet
/// touching itself along an edge ») — while the kernel carries on with it. A boolean consumes
/// the shape: a step that fails is marked and the session starts again without it (at most
/// one session per failure).
/// With `names` (a group's, a part's), its inputs' faces tagged — the base's too, with its
/// map — and its result's face map given (docs/decisions/0042-body-nodes-operators.md); none
/// when it is not built in one session, or a base comes without its map.
pub(crate) fn recipe(
    base: Option<&Solid>,
    positives: &[(&Solid, DAffine3)],
    negatives: &[(&Solid, DAffine3)],
    intersects: &[(&Solid, DAffine3)],
    names: Option<&crate::names::RecipeNames>,
) -> Result<(Solid, Vec<u32>, Option<crate::names::FaceMap>)> {
    // Empty bodies (a group with nothing left, docs/model/bodies.md#empty-parts) are reported as failed
    // and left out; without a positive holding material the result is the base, or nothing.
    let base = base.filter(|b| !b.is_empty());
    let names = names.filter(|n| {
        n.positives.len() == positives.len()
            && n.negatives.len() == negatives.len()
            && n.intersects.len() == intersects.len()
            && (base.is_none() || n.base.is_some())
    });
    let named: Option<Vec<(u64, &crate::names::InputNames)>> =
        names.map(|n| n.positives.iter().chain(&n.negatives).chain(&n.intersects).map(|(id, f)| (*id, f)).collect());
    // The base's map, given back with it when it is the result as it was.
    let base_map = names.and_then(|n| n.base.as_ref()).filter(|_| base.is_some());
    let steps: Vec<(&Solid, &DAffine3, BooleanOp)> = positives
        .iter()
        .map(|(s, t)| (*s, t, BooleanOp::Union))
        .chain(negatives.iter().map(|(s, t)| (*s, t, BooleanOp::Difference)))
        .chain(intersects.iter().map(|(s, t)| (*s, t, BooleanOp::Intersection)))
        .collect();
    let no_positive = || Error::Convert { call: "recipe".into(), message: "no positive body".into() };
    let empty: Vec<u32> = steps.iter().enumerate().filter(|(_, (s, _, _))| s.is_empty()).map(|(k, _)| k as u32).collect();
    if positives.iter().all(|(s, _)| s.is_empty()) {
        return Ok((base.cloned().unwrap_or_else(Solid::empty), empty, base_map.cloned()));
    }
    let mut failed = empty.clone();
    loop {
        if (0..positives.len() as u32).all(|i| failed.contains(&i)) {
            return Err(no_positive());
        }
        if cancel::current().is_some_and(|t| t.is_cancelled()) {
            return Err(Error::Cancelled);
        }
        let at = std::cell::Cell::new(None);
        match guarded("recipe", || recipe_session(base, base_map, &steps, named.as_deref(), &failed, &at)) {
            Ok((shape, faces)) => {
                failed.sort_unstable();
                return Ok((shape, failed, faces));
            }
            Err(Error::Cancelled) => return Err(Error::Cancelled),
            Err(e) => match at.get() {
                // Nothing added: every positive given failed.
                Some(BASE) => {
                    return Ok((base.ok_or_else(no_positive)?.clone(), (0..positives.len() as u32).collect(), base_map.cloned()));
                }
                Some(i) => failed.push(i as u32),
                // The shape computed but not read back to a record: step by step, as before,
                // tells which step brings it.
                None if !matches!(e, Error::Convert { .. } | Error::Panic { .. }) => return Err(e),
                None => return recipe_stepwise(base, positives, negatives, intersects, &empty).map(|(s, f)| (s, f, None)),
            },
        }
    }
}

/// One session of [`recipe`], the steps in `skip` left out; `at` says which step runs (none
/// while the shape goes back to a record). Named (`named`), the base is tagged with `base_map`.
fn recipe_session(
    base: Option<&Solid>,
    base_map: Option<&crate::names::FaceMap>,
    steps: &[(&Solid, &DAffine3, BooleanOp)],
    named: Option<&[(u64, &crate::names::InputNames)]>,
    skip: &[u32],
    at: &std::cell::Cell<Option<usize>>,
) -> Result<(Solid, Option<crate::names::FaceMap>)> {
    use solidcore::boolean::api_brep as b;
    use solidcore::topology::brep::p1::num_faces;
    let call = "recipe";
    let mut k = kernel();
    let mut shape: Option<solidcore::Brep> = None;
    for (i, (solid, t, op)) in steps.iter().enumerate() {
        if skip.contains(&(i as u32)) {
            continue;
        }
        at.set(Some(i));
        let placed = match named.and_then(|n| n.get(i)) {
            // The result as it was: its tags relative to it already.
            Some((_, names @ crate::names::InputNames::Own(_))) => crate::node::tagged_placed(&mut k, solid, t, &[], names, call)?,
            Some((id, names)) => crate::node::tagged_placed(&mut k, solid, t, &[*id], names, call)?,
            None => placed_in(&mut k, solid, t, call)?,
        };
        shape = Some(match (shape, op) {
            (None, BooleanOp::Union) => placed,
            (Some(s), BooleanOp::Union) => b::boolean_union(&mut k, s, placed).map_err(|e| kernel_err(call, e))?,
            (Some(s), op) => {
                let cut = match op {
                    BooleanOp::Intersection => b::boolean_intersection(&mut k, s, placed),
                    _ => b::boolean_difference(&mut k, s, placed),
                }
                .map_err(|e| kernel_err(call, e))?;
                // A tool swallowing the whole shape (an intersection missing it): nothing left, the base
                // alone (docs/model/bodies.md « Empty parts »).
                if num_faces(&cut) == 0 {
                    at.set(None);
                    return Ok((base.cloned().unwrap_or_else(Solid::empty), None));
                }
                cut
            }
            (None, _) => {
                at.set(None);
                return Err(Error::Convert { call: call.into(), message: "no positive body".into() });
            }
        });
    }
    at.set(None);
    let Some(mut shape) = shape else {
        return Err(Error::Convert { call: call.into(), message: "no positive body".into() });
    };
    if let Some(base) = base {
        at.set(Some(BASE));
        let base = match (named, base_map) {
            (Some(_), Some(map)) => {
                crate::node::tagged_placed(&mut k, base, &DAffine3::IDENTITY, &[], &crate::names::InputNames::Own(map.clone()), call)?
            }
            _ => to_kernel(&mut k, &base.record, call)?,
        };
        shape = b::boolean_union(&mut k, base, shape).map_err(|e| kernel_err(call, e))?;
        at.set(None);
    }
    // Named: its faces' names read with it.
    if named.is_some() {
        let (out, faces) = crate::node::read_map(&mut k, &mut shape, call)?;
        if out.record.faces.is_empty() {
            return Ok((Solid::empty(), None));
        }
        return Ok((out, Some(faces)));
    }
    let out = to_record(&mut k, &mut shape, call)?;
    if out.record.faces.is_empty() {
        return Ok((Solid::empty(), None));
    }
    Ok((out, None))
}

/// [`recipe`] one boolean at a time, each result read back to a record: the fallback when the
/// final shape cannot be. The steps `empty` (empty bodies) are left out, reported as failed.
fn recipe_stepwise(
    base: Option<&Solid>,
    positives: &[(&Solid, DAffine3)],
    negatives: &[(&Solid, DAffine3)],
    intersects: &[(&Solid, DAffine3)],
    empty: &[u32],
) -> Result<(Solid, Vec<u32>)> {
    let placed = |s: &Solid, t: &DAffine3| if is_identity(t) { Ok(s.clone()) } else { s.transformed(t) };
    let mut failed = empty.to_vec();
    let mut shape: Option<Solid> = None;
    for (k, (s, t)) in positives.iter().enumerate() {
        if empty.contains(&(k as u32)) {
            continue;
        }
        let joined = placed(s, t).and_then(|p| match &shape {
            None => Ok(p),
            Some(s) => s.boolean(&p, BooleanOp::Union),
        });
        match joined {
            Ok(s) => shape = Some(s),
            Err(_) => failed.push(k as u32),
        }
    }
    let Some(mut shape) = shape else {
        return Err(Error::Convert { call: "recipe".into(), message: "no positive body".into() });
    };
    let tools = negatives.iter().map(|x| (x, BooleanOp::Difference)).chain(intersects.iter().map(|x| (x, BooleanOp::Intersection)));
    for (k, ((s, t), op)) in tools.enumerate() {
        let step = (positives.len() + k) as u32;
        if empty.contains(&step) {
            continue;
        }
        match placed(s, t).and_then(|n| shape.boolean(&n, op)) {
            Ok(s) => shape = s,
            // A tool swallowing the whole shape: the base alone, or nothing (docs/model/bodies.md).
            Err(Error::Empty(_)) => {
                failed.sort_unstable();
                return Ok((base.cloned().unwrap_or_else(Solid::empty), failed));
            }
            Err(_) => failed.push(step),
        }
    }
    if let Some(base) = base {
        match base.boolean(&shape, BooleanOp::Union) {
            Ok(s) => shape = s,
            // Nothing added: every positive given failed.
            Err(_) => return Ok((base.clone(), (0..positives.len() as u32).collect())),
        }
    }
    failed.sort_unstable();
    Ok((shape, failed))
}

/// Runs each job as it is submitted: results are ready at the next [`KernelService::poll`].
/// For tests, and wherever blocking is fine.
#[derive(Default)]
pub struct Inline {
    ready: Vec<(JobId, JobResult)>,
}

impl KernelService for Inline {
    fn submit(&mut self, id: JobId, job: Job) {
        self.ready.push((id, run(&job)));
    }

    fn poll(&mut self) -> Vec<(JobId, JobResult)> {
        std::mem::take(&mut self.ready)
    }
}

/// Holds the jobs submitted until [`Held::run`] runs them, on every core: for a test or a bench
/// that chooses when the kernel answers (and times it). Its clones share the jobs.
#[derive(Clone, Default)]
pub struct Held {
    jobs: std::rc::Rc<std::cell::RefCell<Vec<(JobId, Job)>>>,
    ready: std::rc::Rc<std::cell::RefCell<Vec<(JobId, JobResult)>>>,
}

impl Held {
    /// The jobs held, taken away: to be run as the caller chooses, then [`Held::answer`]ed.
    pub fn take(&self) -> Vec<(JobId, Job)> {
        std::mem::take(&mut *self.jobs.borrow_mut())
    }

    /// Hands `results` out at the next [`KernelService::poll`].
    pub fn answer(&self, results: impl IntoIterator<Item = (JobId, JobResult)>) {
        self.ready.borrow_mut().extend(results);
    }

    /// Runs the jobs held on every core, their results handed out at the next poll; how many ran.
    pub fn run(&self) -> usize {
        let jobs = self.take();
        self.answer(parallel_map(&jobs, |(id, job)| (*id, run(job))));
        jobs.len()
    }

    /// Runs the jobs held, then `poll` (an editor's, its answer unread), again while that submits
    /// more: the kernel settled.
    pub fn settle<R>(&self, mut poll: impl FnMut() -> R) {
        while self.run() > 0 {
            poll();
        }
    }
}

impl KernelService for Held {
    fn submit(&mut self, id: JobId, job: Job) {
        self.jobs.borrow_mut().push((id, job));
    }

    fn poll(&mut self) -> Vec<(JobId, JobResult)> {
        std::mem::take(&mut *self.ready.borrow_mut())
    }
}

/// `f` over `items`, on every core where threads exist (each with [`crate::KERNEL_STACK`]), in
/// order; one after the other in the browser.
pub fn parallel_map<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let threads = std::thread::available_parallelism().map_or(1, |n| n.get()).min(items.len());
        if threads > 1 {
            // The job's cancel token, over the calls of every thread.
            let token = cancel::current();
            let next = AtomicUsize::new(0);
            let mut done: Vec<(usize, R)> = std::thread::scope(|s| {
                let workers: Vec<_> = (0..threads)
                    .filter_map(|_| {
                        std::thread::Builder::new()
                            .stack_size(crate::KERNEL_STACK)
                            .spawn_scoped(s, || {
                                let work = || {
                                    let mut mine = Vec::new();
                                    loop {
                                        let i = next.fetch_add(1, Ordering::Relaxed);
                                        let Some(item) = items.get(i) else { break };
                                        mine.push((i, f(item)));
                                    }
                                    mine
                                };
                                match &token {
                                    Some(t) => cancel::within(t, work),
                                    None => work(),
                                }
                            })
                            .ok()
                    })
                    .collect();
                workers.into_iter().flat_map(|w| w.join().unwrap_or_default()).collect()
            });
            // A worker that could not start or panicked left items: done here.
            let mut have = vec![false; items.len()];
            for (i, _) in &done {
                have[*i] = true;
            }
            for (i, item) in items.iter().enumerate().filter(|(i, _)| !have[*i]) {
                done.push((i, f(item)));
            }
            done.sort_unstable_by_key(|(i, _)| *i);
            return done.into_iter().map(|(_, r)| r).collect();
        }
    }
    items.iter().map(f).collect()
}

/// Runs jobs on a pool of threads, one per core (the desktop app): an operation's job before
/// the meshes asked in the background (a job of `Display` tasks only), each kind in the order
/// submitted. Results come back as each job ends.
#[cfg(not(target_arch = "wasm32"))]
pub struct Pool {
    shared: std::sync::Arc<PoolShared>,
    results: std::sync::mpsc::Receiver<(JobId, JobResult)>,
    /// To answer a job cancelled before it started.
    sender: std::sync::mpsc::Sender<(JobId, JobResult)>,
    waker: Option<crate::Waker>,
}

#[cfg(not(target_arch = "wasm32"))]
#[derive(Default)]
struct PoolQueues {
    urgent: std::collections::VecDeque<(JobId, Job)>,
    background: std::collections::VecDeque<(JobId, Job)>,
    /// The jobs running, with their cancel tokens.
    running: std::collections::HashMap<JobId, CancelToken>,
    /// The latest progress of each job, since the service last took it.
    progress: std::collections::HashMap<JobId, Progress>,
    closed: bool,
}

#[cfg(not(target_arch = "wasm32"))]
impl PoolQueues {
    /// The next job to run (an urgent one first), now running.
    fn next(&mut self) -> Option<(JobId, Job, CancelToken)> {
        let (id, job) = self.urgent.pop_front().or_else(|| self.background.pop_front())?;
        let token = CancelToken::new();
        self.running.insert(id, token.clone());
        Some((id, job, token))
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[derive(Default)]
struct PoolShared {
    queues: std::sync::Mutex<PoolQueues>,
    work: std::sync::Condvar,
}

#[cfg(not(target_arch = "wasm32"))]
impl PoolShared {
    fn lock(&self) -> std::sync::MutexGuard<'_, PoolQueues> {
        // A thread panicking while it holds the lock leaves plain data: still usable.
        self.queues.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Pool {
    /// A thread per core.
    pub fn new(waker: Option<crate::Waker>) -> Self {
        Pool::with_threads(std::thread::available_parallelism().map_or(1, |n| n.get()), waker)
    }

    /// `threads` threads, each with SolidCore's stack ([`crate::KERNEL_STACK`]: it recurses
    /// legitimately, and a stack overflow aborts, it is no panic). None: nothing runs (tests).
    pub fn with_threads(threads: usize, waker: Option<crate::Waker>) -> Self {
        let shared = std::sync::Arc::new(PoolShared::default());
        let (sender, results) = std::sync::mpsc::channel();
        for n in 0..threads {
            let (shared, sender, waker) = (shared.clone(), sender.clone(), waker.clone());
            std::thread::Builder::new()
                .name(format!("kernel {n}"))
                .stack_size(crate::KERNEL_STACK)
                .spawn(move || pool_thread(&shared, &sender, waker.as_ref()))
                .expect("a kernel thread starts");
        }
        Pool { shared, results, sender, waker }
    }

    fn wake(&self) {
        if let Some(w) = &self.waker {
            w();
        }
    }
}

/// A pool thread: takes the next job (an urgent one first) until the pool is dropped.
#[cfg(not(target_arch = "wasm32"))]
fn pool_thread(shared: &PoolShared, sender: &std::sync::mpsc::Sender<(JobId, JobResult)>, waker: Option<&crate::Waker>) {
    let wake = || {
        if let Some(w) = waker {
            w();
        }
    };
    loop {
        let (id, job, token) = {
            let mut q = shared.lock();
            loop {
                if q.closed {
                    return;
                }
                if let Some((id, job, token)) = q.next() {
                    break (id, job, token);
                }
                q = shared.work.wait(q).unwrap_or_else(std::sync::PoisonError::into_inner);
            }
        };
        let report = |p: Progress| {
            shared.lock().progress.insert(id, p);
            wake();
        };
        let result = run_with(&job, &Context { report: &report, cancel: Some(token) });
        {
            let mut q = shared.lock();
            q.running.remove(&id);
            q.progress.remove(&id);
        }
        if sender.send((id, result)).is_err() {
            return;
        }
        wake();
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl KernelService for Pool {
    fn submit(&mut self, id: JobId, job: Job) {
        let background = !job.tasks.is_empty() && job.tasks.iter().all(|t| matches!(t, Task::Display { .. }));
        let mut q = self.shared.lock();
        if background {
            q.background.push_back((id, job))
        } else {
            q.urgent.push_back((id, job))
        }
        drop(q);
        self.shared.work.notify_one();
    }

    fn poll(&mut self) -> Vec<(JobId, JobResult)> {
        self.results.try_iter().collect()
    }

    fn progress(&mut self) -> Vec<(JobId, Progress)> {
        self.shared.lock().progress.drain().collect()
    }

    fn cancel(&mut self, id: JobId) {
        let mut q = self.shared.lock();
        let queued = |d: &mut std::collections::VecDeque<(JobId, Job)>| d.iter().position(|(j, _)| *j == id).and_then(|i| d.remove(i));
        if queued(&mut q.urgent).or_else(|| queued(&mut q.background)).is_some() {
            drop(q);
            let _ = self.sender.send((id, Err(Error::Cancelled)));
            self.wake();
        } else if let Some(token) = q.running.get(&id) {
            token.cancel();
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Drop for Pool {
    fn drop(&mut self) {
        // Every job left is stopped; the threads end with the job they run.
        let mut q = self.shared.lock();
        q.closed = true;
        q.urgent.clear();
        q.background.clear();
        for token in q.running.values() {
            token.cancel();
        }
        drop(q);
        self.shared.work.notify_all();
    }
}

// ---- helpers --------------------------------------------------------------------------------

/// Does the viewport draw edge `i` of `record`'s tessellation `m`? Not a seam: the mesher
/// leaves `seams` empty, so they are told from the record.
fn edge_drawn(record: &Record, m: &solidcore_tess::Mesh, i: usize) -> bool {
    m.shaded_edge_visible(i) && !m.seams.get(i).copied().unwrap_or(false) && !is_seam(record, i)
}

/// The two faces edge `i` of `record` bounds (the same one twice where a face meets itself);
/// `None` for an edge of one face (a sheet's border) or of more.
fn edge_faces(record: &Record, i: usize) -> Option<[u32; 2]> {
    match record.edges.get(i)?.uses.as_slice() {
        [a, b] => Some([a.face, b.face]),
        _ => None,
    }
}

/// Is edge `i` a seam: where a face meets itself (a cylinder's side), or between two pieces
/// of one surface?
fn is_seam(record: &Record, i: usize) -> bool {
    let Some([a, b]) = edge_faces(record, i) else { return false };
    if a == b {
        return true;
    }
    match (record.faces.get(a as usize), record.faces.get(b as usize)) {
        (Some(fa), Some(fb)) => fa.surface == fb.surface,
        _ => false,
    }
}

/// The most a tangent join's two normals may differ (radians, 0.1°): the faces meet smoothly to
/// the precision the mesher evaluates their normals at; a slight crease is a sharp edge.
const TANGENT_ANGLE: f64 = 0.1 * std::f64::consts::PI / 180.0;

/// A tangent join's normals, its faces', at its points; none for another edge.
type SmoothNormals = Option<Vec<[f32; 3]>>;

/// Per edge of `record`'s tessellation `m`: does it join its two faces tangentially all along —
/// at each of its points, the normals of both faces there alike within [`TANGENT_ANGLE`]? The
/// mesher gives each face its own vertices with its surface's exact normal, so an edge's points
/// are vertices of both its faces. Edges not `drawn` are not looked at
/// (docs/render/look.md#tangent-edges). Per tangent join, its faces' normal at its points
/// (where a view sees it edge-on, it is the outline: docs/ui/drawing.md#tangent-edges). From the
/// same normals, how each edge's faces meet and its tangents at its ends ([`EdgeJoin`]).
fn edge_joins(record: &Record, m: &solidcore_tess::Mesh, drawn: &[bool]) -> (Vec<SmoothNormals>, Vec<EdgeJoin>) {
    // The edges' points and the faces' vertices are the same points, computed alike.
    let weld = crate::PositionKey::of_cloud(m.positions.iter().map(|p| [p.x, p.y, p.z]), 1e-9);
    let key = |p: &solidcore_record::Vec3| weld.key([p.x, p.y, p.z]);
    // The faces met at each point of a drawn edge joining two faces.
    let mut faces: crate::FastMap<[i64; 3], Vec<(u32, DVec3)>> = crate::FastMap::default();
    let pair = |i: usize| edge_faces(record, i).filter(|[a, b]| a != b);
    for (i, poly) in m.edges.iter().enumerate() {
        if drawn.get(i).copied().unwrap_or(false) && pair(i).is_some() {
            for p in poly {
                faces.entry(key(p)).or_default();
            }
        }
    }
    // Each vertex once (a face's own, the triangles sharing it): one lookup each.
    let mut vertex_face = vec![u32::MAX; m.positions.len()];
    for (tri, &face) in m.triangles.iter().zip(&m.tri_face) {
        for &v in tri {
            if let Some(f) = vertex_face.get_mut(v as usize) {
                *f = face;
            }
        }
    }
    for ((p, n), &face) in m.positions.iter().zip(&m.normals).zip(&vertex_face) {
        if face == u32::MAX {
            continue;
        }
        if let Some(at) = faces.get_mut(&key(p))
            && !at.iter().any(|(f, _)| *f == face)
        {
            at.push((face, DVec3::new(n.x, n.y, n.z)));
        }
    }
    let cos = TANGENT_ANGLE.cos();
    let outwards = crate::topo::outward_faces(record);
    (0..m.edges.len())
        .map(|i| {
            let Some([a, b]) = pair(i).filter(|_| drawn.get(i).copied().unwrap_or(false)) else { return (None, EdgeJoin::default()) };
            let normal = |at: &[(u32, DVec3)], f: u32| at.iter().find(|(g, _)| *g == f).and_then(|(_, n)| n.try_normalize());
            // Both faces' normals at each point; none where one face has no vertex (a pole, a
            // degenerate side): passed over.
            let normals: Vec<Option<(DVec3, DVec3)>> =
                m.edges[i].iter().map(|p| faces.get(&key(p)).and_then(|at| normal(at, a).zip(normal(at, b)))).collect();
            let mut known = normals.iter().flatten().peekable();
            if known.peek().is_some() && known.all(|(na, nb)| na.dot(*nb) >= cos) {
                let smooth = normals.iter().flatten().map(|(na, _)| na.as_vec3().to_array()).collect();
                return (Some(smooth), EdgeJoin { join: Join::Smooth, ..EdgeJoin::default() });
            }
            let points: Vec<DVec3> = m.edges[i].iter().map(|p| DVec3::new(p.x, p.y, p.z)).collect();
            (None, sharp_join(record, i, &points, &normals, &outwards))
        })
        .unzip()
}

/// How the faces of sharp edge `i`, drawn along `points`, meet, `normals` theirs at each point
/// (its first face's, then its second's); [`EdgeJoin::default`] for a closed edge.
fn sharp_join(record: &Record, i: usize, points: &[DVec3], normals: &[Option<(DVec3, DVec3)>], outwards: &[Option<bool>]) -> EdgeJoin {
    let edge = &record.edges[i];
    let ([s, t], n) = (edge.vertices, points.len());
    if s == t || n < 2 {
        return EdgeJoin::default();
    }
    // Along the edge at an end, out of it: square to both normals. The chord only tells the way.
    let tangent = |k: usize, beside: usize| {
        let (na, nb) = normals[k]?;
        let across = na.cross(nb);
        let out = points[k] - points[beside];
        (across.length() > FACES_APART).then(|| across.normalize() * across.dot(out).signum())
    };
    let tangents = [tangent(0, 1), tangent(n - 1, n - 2)];
    // The first face lies on the left of its loop, seen from its surface's natural normal: the
    // edge is convex where the way into that face goes away from the second face's normal.
    let into = || {
        let u = edge.uses.first()?;
        let Loop::Edges { edges } = record.faces.get(u.face as usize)?.loops.get(u.r#loop as usize)? else { return None };
        let along = edges.get(u.position as usize)?.forward;
        let start = DVec3::from_array(record.vertices.get(s as usize)?.point);
        let drawn_along = points[0].distance_squared(start) <= points[n - 1].distance_squared(start);
        let outward = (*outwards.get(u.face as usize)?)?;
        let sign = if (along == drawn_along) == outward { 1.0 } else { -1.0 };
        let sum: f64 = (0..n)
            .filter_map(|k| {
                let (na, nb) = normals[k]?;
                let way = points[(k + 1).min(n - 1)] - points[k.saturating_sub(1)];
                Some(na.cross(way.normalize_or_zero()).dot(nb))
            })
            .sum();
        Some(sum * sign)
    };
    let join = match into() {
        Some(d) if d < 0.0 => Join::Convex,
        Some(d) if d > 0.0 => Join::Concave,
        _ => Join::Unknown,
    };
    EdgeJoin { join, tangents }
}

/// The least sine between two faces' normals for them to tell the way their edge goes.
const FACES_APART: f64 = 1e-3;

impl Mesh {
    /// `drawn[i]`: is edge `i` drawn; `smooth[i]`: its normals when a tangent join.
    fn from_tess(m: &solidcore_tess::Mesh, drawn: &[bool], smooth: &[SmoothNormals]) -> Self {
        let d = |p: &solidcore_record::Vec3| DVec3::new(p.x, p.y, p.z);
        let origin = m
            .positions
            .iter()
            .map(d)
            .fold(None, |b: Option<(DVec3, DVec3)>, p| Some(b.map_or((p, p), |(lo, hi)| (lo.min(p), hi.max(p)))))
            .map_or(DVec3::ZERO, |(lo, hi)| (lo + hi) * 0.5);
        let rel = |p: &solidcore_record::Vec3| (d(p) - origin).as_vec3().to_array();
        let dir = |p: &solidcore_record::Vec3| d(p).as_vec3().to_array();
        let kept: Vec<usize> = (0..m.edges.len()).filter(|i| drawn.get(*i).copied().unwrap_or(false)).collect();
        let normals_of = |i: usize| smooth.get(i).and_then(Option::as_ref);
        let edges = kept.iter().map(|&i| m.edges[i].iter().map(rel).collect()).collect();
        let edge_ids = kept.iter().map(|&i| i as u32).collect();
        let edge_smooth = kept.iter().map(|&i| normals_of(i).is_some()).collect();
        let edge_normals = kept.iter().map(|&i| normals_of(i).cloned().unwrap_or_default()).collect();
        Mesh {
            origin,
            positions: m.positions.iter().map(rel).collect(),
            normals: m.normals.iter().map(dir).collect(),
            indices: m.triangles.iter().flatten().copied().collect(),
            tri_face: m.tri_face.clone(),
            edges,
            edge_ids,
            edge_smooth,
            edge_normals,
        }
    }
}

/// SolidCore's opt-in fixes of upstream SMLib defects: every one on, as SolidCraft runs them
/// (they are off by default, upstream's behaviour); the calls `solidcore-ops` makes take them
/// too, named once.
fn fixes() -> solidcore::kernel::UpstreamFixes {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        // Refused, `solidcore-ops`' own calls run without them: a line in the log, no crash.
        if let Err(e) = solidcore_ops::session::set_fixes(solidcore::kernel::UpstreamFixes::NAMES.iter().copied()) {
            log::error!("SolidCore's upstream fixes not set for its operations: {e}");
        }
    });
    solidcore::kernel::UpstreamFixes::all()
}

/// A fresh SolidCore kernel, stopped by the cancel token of the job running on this thread.
pub(crate) fn kernel() -> Kernel {
    let mut k = Kernel::new(&KernelOptions::default());
    k.fixes = fixes();
    if let Some(token) = cancel::current() {
        k.set_cancel_token(token);
    }
    k
}

fn p3(v: DVec3) -> solidcore::Point3 {
    solidcore::Point3::new(v.x, v.y, v.z)
}

/// SolidCore's matrix convention: row vectors, linear part in rows 0..3, translation in row 3.
pub(crate) fn row_major(t: &DAffine3) -> [[f64; 4]; 4] {
    let (x, y, z, w) = (t.matrix3.x_axis, t.matrix3.y_axis, t.matrix3.z_axis, t.translation);
    [[x.x, x.y, x.z, 0.0], [y.x, y.y, y.z, 0.0], [z.x, z.y, z.z, 0.0], [w.x, w.y, w.z, 1.0]]
}

/// The body `b` of the session `k` moved by `t`, unless `t` is the identity.
pub(crate) fn move_body(k: &mut Kernel, b: &mut solidcore::Brep, t: &DAffine3, call: &str) -> Result<()> {
    if !is_identity(t) {
        solidcore::topology::brep::mirror::transform_matrix(k, b, &row_major(t), false).map_err(|e| kernel_err(call, e))?;
    }
    Ok(())
}

pub(crate) fn kernel_err(call: &str, e: solidcore::SolidError) -> Error {
    if e.is_cancelled() {
        return Error::Cancelled;
    }
    Error::Kernel { call: call.into(), message: e.to_string() }
}

pub(crate) fn to_kernel(k: &mut Kernel, r: &Record, call: &str) -> Result<solidcore::Brep> {
    solidcore_convert::brep::to_kernel_body(k, r, true).map_err(|e| Error::Convert { call: call.into(), message: e.to_string() })
}

pub(crate) fn to_record(k: &mut Kernel, b: &mut solidcore::Brep, call: &str) -> Result<Solid> {
    to_record_ordered(k, b, call).map(|(s, _)| s)
}

/// [`to_record`], with which kernel entity each record one is.
pub(crate) fn to_record_ordered(k: &mut Kernel, b: &mut solidcore::Brep, call: &str) -> Result<(Solid, solidcore_convert::brep::Order)> {
    solidcore_convert::brep::to_record(k, b)
        .map(|(record, order)| (Solid::from_record(record), order))
        .map_err(|e| Error::Convert { call: call.into(), message: e.to_string() })
}

fn create(call: &'static str, f: impl FnOnce(&mut Kernel) -> solidcore::Result<solidcore::Brep>) -> Result<Solid> {
    guarded(call, || {
        let mut k = kernel();
        let mut body = f(&mut k).map_err(|e| kernel_err(call, e))?;
        to_record(&mut k, &mut body, call)
    })
}

/// The measure kept in `kept`, else `measure`'s, kept when it succeeds (a failure is measured
/// again next time).
fn measured<T: Copy>(kept: &std::sync::OnceLock<T>, measure: impl FnOnce() -> Result<T>) -> Result<T> {
    if let Some(v) = kept.get() {
        return Ok(*v);
    }
    let v = measure()?;
    Ok(*kept.get_or_init(|| v))
}

/// Runs `f`, turning a kernel panic into an error where unwinding is available.
pub(crate) fn guarded<T>(call: &str, f: impl FnOnce() -> Result<T>) -> Result<T> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        Ok(r) => r,
        Err(p) => {
            let message = p
                .downcast_ref::<&str>()
                .map(|s| (*s).to_owned())
                .or_else(|| p.downcast_ref::<String>().cloned())
                .unwrap_or_else(|| "unknown".to_owned());
            Err(Error::Panic { call: call.into(), message })
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::{SnapCurve, decode, encode};

    /// A record whose vertex and edge are pushed to 1e308, from the fuzzing of the file
    /// (docs/tests.md#fuzzing): its vertices' diagonal overflows, and the mesher, given that
    /// infinite size, takes seconds to mesh what it refuses at once at any finite one.
    #[test]
    fn absurd_vertices_do_not_size_the_mesh() {
        let solid: Solid = serde_json::from_str(include_str!("../tests/fixtures/absurd-vertex.json")).unwrap();
        let start = std::time::Instant::now();
        assert!(solid.display().is_err());
        assert!(start.elapsed().as_secs_f64() < 2.0, "{:?}", start.elapsed());
    }

    /// A preview's box, made without the exact one, holds its mesh and stays close to the exact
    /// box; the final mesh brings the exact box.
    #[test]
    fn a_preview_box_holds_its_mesh_near_the_exact_box() {
        let solids = [
            Solid::new_sphere(DVec3::new(5.0, -3.0, 2.0), 40.0).unwrap(),
            Solid::new_torus(DVec3::ZERO, 60.0, 12.0).unwrap(),
            Solid::new_cylinder(DVec3::new(0.0, 0.0, 10.0), 500.0, 2.0).unwrap(),
        ];
        for solid in &solids {
            let exact = solid.bounds().unwrap();
            let diagonal = (exact.1 - exact.0).length();
            let preview = solid.display_at(Quality::Preview).unwrap();
            let (lo, hi) = preview.bounds.unwrap();
            assert!((lo - exact.0).abs().max_element() < 0.03 * diagonal, "{lo} against {}", exact.0);
            assert!((hi - exact.1).abs().max_element() < 0.03 * diagonal, "{hi} against {}", exact.1);
            for v in &preview.mesh.positions {
                let p = preview.mesh.point(v);
                assert!(p.cmpge(lo - DVec3::splat(1e-3)).all() && p.cmple(hi + DVec3::splat(1e-3)).all(), "{p} out of its box");
            }
            assert_eq!(solid.display_at(Quality::Final).unwrap().bounds, Some(exact));
        }
    }

    #[test]
    fn box_meshes() {
        let b = Solid::new_box(DVec3::ZERO, DVec3::new(10.0, 20.0, 30.0)).unwrap();
        assert_eq!(b.topology_counts(), (6, 12, 8));
        let m = b.mesh().unwrap();
        // The mesher refines planar faces too: count nothing but what the model relies on.
        assert_eq!(m.indices.len(), m.tri_face.len() * 3);
        let mut faces: Vec<u32> = m.tri_face.clone();
        faces.sort_unstable();
        faces.dedup();
        assert_eq!(faces, (0..6).collect::<Vec<_>>());
        assert_eq!(m.edges.len(), 12);
        assert_eq!(m.normals.len(), m.positions.len());
        for n in &m.normals {
            let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            assert!((l - 1.0).abs() < 1e-4);
        }
        assert!((m.origin - DVec3::new(5.0, 10.0, 15.0)).length() < 1e-9);
    }

    #[test]
    fn far_mesh_keeps_precision() {
        // 100 km from the origin, a 0.01 mm step must survive: positions are relative.
        let at = DVec3::new(1e8, 0.0, 0.0);
        let m = Solid::new_box(at, DVec3::new(0.01, 1.0, 1.0)).unwrap().mesh().unwrap();
        let xs: Vec<f32> = m.positions.iter().map(|p| p[0]).collect();
        let (lo, hi) = xs.iter().fold((f32::MAX, f32::MIN), |(lo, hi), x| (lo.min(*x), hi.max(*x)));
        assert!(((hi - lo) - 0.01).abs() < 1e-6, "{lo} {hi}");
    }

    #[test]
    fn primitives_mesh() {
        for s in [
            Solid::new_cylinder(DVec3::ZERO, 5.0, 10.0),
            Solid::new_sphere(DVec3::ZERO, 5.0),
            Solid::new_cone(DVec3::ZERO, 5.0, 2.0, 10.0),
            Solid::new_torus(DVec3::ZERO, 10.0, 3.0),
        ] {
            let m = s.unwrap().mesh().unwrap();
            assert!(m.indices.len() > 30);
        }
    }

    #[test]
    fn boolean_difference_and_transform() {
        let a = Solid::new_box(DVec3::ZERO, DVec3::splat(20.0)).unwrap();
        let c = Solid::new_cylinder(DVec3::new(10.0, 10.0, -5.0), 4.0, 30.0).unwrap();
        let d = a.boolean(&c, BooleanOp::Difference).unwrap();
        assert!(d.topology_counts().0 >= 7, "{:?}", d.topology_counts());
        let u = a.boolean(&Solid::new_box(DVec3::splat(10.0), DVec3::splat(20.0)).unwrap(), BooleanOp::Union);
        assert!(u.unwrap().topology_counts().0 >= 9);
        let moved = a.transformed(&DAffine3::from_translation(DVec3::new(100.0, 0.0, 0.0))).unwrap();
        let (lo, _) = moved.vertex_bounds().unwrap();
        assert!((lo.x - 100.0).abs() < 1e-9);
        d.mesh().unwrap();
    }

    #[test]
    fn box_snaps() {
        let b = Solid::new_box(DVec3::ZERO, DVec3::new(10.0, 20.0, 30.0)).unwrap();
        let Display { mesh: m, snaps: s, .. } = b.display().unwrap();
        assert_eq!(m.edge_ids.len(), m.edges.len());
        assert_eq!(s.vertices.len(), 8);
        assert!(s.vertices.contains(&DVec3::new(10.0, 20.0, 30.0)));
        assert_eq!(s.edges.len(), 12);
        assert!(s.edges.iter().all(|e| matches!(e.curve, SnapCurve::Segment { .. })));
        let mids: Vec<DVec3> = s.edges.iter().filter_map(|e| e.curve.midpoint()).collect();
        assert!(mids.contains(&DVec3::new(5.0, 0.0, 0.0)), "{mids:?}");
        assert_eq!(s.planes.len(), 6);
        assert!(s.planes.iter().all(Option::is_some));
    }

    #[test]
    fn cylinder_snaps() {
        let c = Solid::new_cylinder(DVec3::new(1.0, 2.0, 3.0), 5.0, 10.0).unwrap();
        let s = c.display().unwrap().snaps;
        // Two circles; the side's seam is not drawn, and a circle's vertex is no endpoint.
        assert!(s.vertices.is_empty(), "{:?} {:?}", s.vertices, s.edges);
        assert_eq!(c.mesh().unwrap().edges.len(), 2, "the side's seam is not drawn");
        assert_eq!(s.edges.len(), 2, "{:?}", s.edges);
        let mut centers: Vec<DVec3> = s.edges.iter().filter_map(|e| e.curve.center()).collect();
        centers.sort_by(|a, b| a.z.total_cmp(&b.z));
        assert!((centers[0] - DVec3::new(1.0, 2.0, 3.0)).length() < 1e-9, "{centers:?}");
        assert!((centers[1] - DVec3::new(1.0, 2.0, 13.0)).length() < 1e-9, "{centers:?}");
        assert!(s.edges.iter().all(|e| e.curve.is_closed_arc()));
        assert_eq!(s.planes.iter().filter(|p| p.is_some()).count(), 2);
    }

    #[test]
    fn half_disc_arc_snaps() {
        // A box cut by a cylinder through its side: the cut leaves open arcs.
        let a = Solid::new_box(DVec3::ZERO, DVec3::splat(20.0)).unwrap();
        let c = Solid::new_cylinder(DVec3::new(10.0, 0.0, -5.0), 4.0, 30.0).unwrap();
        let d = a.boolean(&c, BooleanOp::Difference).unwrap();
        let s = d.display().unwrap().snaps;
        let arcs: Vec<&SnapCurve> = s.edges.iter().map(|e| &e.curve).filter(|c| matches!(c, SnapCurve::Arc { .. })).collect();
        assert_eq!(arcs.len(), 2, "{:?}", s.edges);
        for arc in arcs {
            let SnapCurve::Arc { center, sweep, .. } = arc else { unreachable!() };
            assert!((sweep - std::f64::consts::PI).abs() < 1e-6, "{sweep}");
            let m = arc.midpoint().unwrap();
            // The middle of the half circle is the deepest point of the notch.
            assert!((m - (*center + DVec3::new(0.0, 4.0, 0.0))).length() < 1e-9, "{m} {center}");
        }
    }

    #[test]
    fn serde_round_trip() {
        let a = Solid::new_cylinder(DVec3::ZERO, 3.0, 7.0).unwrap();
        let json = serde_json::to_string(&a).unwrap();
        let b: Solid = serde_json::from_str(&json).unwrap();
        assert_eq!(a, b);
        b.mesh().unwrap();
    }

    /// A job and its result cross the worker boundary as MessagePack, exactly.
    #[test]
    fn job_round_trip_messagepack() {
        let a = Arc::new(Solid::new_box(DVec3::ZERO, DVec3::splat(20.0)).unwrap());
        let c = Arc::new(Solid::new_cylinder(DVec3::new(10.0, 10.0, -5.0), 4.0, 30.0).unwrap());
        let job = Job {
            inputs: vec![a.clone(), c],
            tasks: vec![
                Task::Boolean { target: 0, tool: 1, tool_transform: Some(DAffine3::from_translation(DVec3::X)), op: BooleanOp::Difference },
                Task::Primitive { primitive: Primitive::Sphere { center: DVec3::ZERO, radius: 2.0 }, placement: DAffine3::IDENTITY },
                Task::Display { solid: 0, quality: Quality::Final },
            ],
        };
        let back: Job = decode(&encode(&job).unwrap()).unwrap();
        assert_eq!(back.tasks, job.tasks);
        assert_eq!(*back.inputs[0], *a);
        let result = run(&back);
        let bytes = encode(&result).unwrap();
        let outputs = decode::<JobResult>(&bytes).unwrap().unwrap();
        let expected = result.unwrap();
        assert_eq!(outputs.len(), 3);
        for (o, e) in outputs.iter().zip(&expected) {
            match (o, e) {
                (Output::Solid { solid: s, display: Ok(d) }, Output::Solid { solid: t, display: Ok(f) }) => {
                    assert_eq!(s, t);
                    assert_eq!(d.mesh.positions, f.mesh.positions);
                    assert_eq!(d.snaps, f.snaps);
                }
                (Output::Display(Ok(d)), Output::Display(Ok(f))) => assert_eq!(d.mesh.indices, f.mesh.indices),
                _ => panic!("unexpected outputs"),
            }
        }
    }

    #[test]
    fn exact_bounds_of_curved_solids() {
        let close = |(lo, hi): (DVec3, DVec3), (a, b): (DVec3, DVec3)| (lo - a).length() < 1e-6 && (hi - b).length() < 1e-6;
        let cyl = Solid::new_cylinder(DVec3::ZERO, 4.0, 30.0).unwrap();
        assert!(close(cyl.bounds().unwrap(), (DVec3::new(-4.0, -4.0, 0.0), DVec3::new(4.0, 4.0, 30.0))), "{:?}", cyl.bounds());
        let sphere = Solid::new_sphere(DVec3::splat(1.0), 5.0).unwrap();
        assert!(close(sphere.bounds().unwrap(), (DVec3::splat(-4.0), DVec3::splat(6.0))), "{:?}", sphere.bounds());
        let torus = Solid::new_torus(DVec3::ZERO, 10.0, 2.0).unwrap();
        assert!(close(torus.bounds().unwrap(), (DVec3::new(-12.0, -12.0, -2.0), DVec3::new(12.0, 12.0, 2.0))), "{:?}", torus.bounds());
        let cone = Solid::new_cone(DVec3::ZERO, 6.0, 2.0, 10.0).unwrap();
        assert!(close(cone.bounds().unwrap(), (DVec3::new(-6.0, -6.0, 0.0), DVec3::new(6.0, 6.0, 10.0))), "{:?}", cone.bounds());
        // Mirrored (SolidCore's tight box of a mirrored cylinder was wrong along its axis until
        // `7c4c2f4`) and turned (its loose box grows).
        let mirrored = cyl.transformed(&DAffine3::from_scale(DVec3::new(-1.0, 1.0, 1.0))).unwrap();
        assert!(close(mirrored.bounds().unwrap(), (DVec3::new(-4.0, -4.0, 0.0), DVec3::new(4.0, 4.0, 30.0))), "{:?}", mirrored.bounds());
        let turned = cyl.transformed(&DAffine3::from_rotation_z(0.5)).unwrap();
        assert!(close(turned.bounds().unwrap(), (DVec3::new(-4.0, -4.0, 0.0), DVec3::new(4.0, 4.0, 30.0))), "{:?}", turned.bounds());
        // Cut: a box with a half cylinder off one side keeps the box's extents.
        let b = Solid::new_box(DVec3::ZERO, DVec3::new(20.0, 10.0, 5.0)).unwrap();
        let cut = b.boolean(&Solid::new_cylinder(DVec3::new(10.0, 0.0, -1.0), 3.0, 7.0).unwrap(), BooleanOp::Difference).unwrap();
        assert!(close(cut.bounds().unwrap(), (DVec3::ZERO, DVec3::new(20.0, 10.0, 5.0))), "{:?}", cut.bounds());
    }

    #[test]
    fn a_mirrored_box_keeps_straight_edges_and_its_cut() {
        // Until `5552d4c` (upstream #15862), SolidCore turned each straight edge of a mirrored
        // body into the degree 1 B-spline of its whole infinite line (knots ±1234567, control
        // points ~1e7 mm out): a boolean of it with a spline face could take the wrong side.
        use solidcore_record::brep::Curve;
        let mirror = DAffine3::from_scale(DVec3::new(-1.0, 1.0, 1.0));
        let b = Solid::new_box(DVec3::ZERO, DVec3::new(20.0, 10.0, 5.0)).unwrap().transformed(&mirror).unwrap();
        for (i, e) in b.record().edges.iter().enumerate() {
            let shown: String = format!("{:?}", e.curve).chars().take(80).collect();
            assert!(matches!(e.curve, Curve::Line { .. }), "edge {i} is no longer a line: {shown}");
        }
        // A hole through it: the mirrored box keeps its extents, less the cylinder's volume.
        let cyl = Solid::new_cylinder(DVec3::new(-10.0, 5.0, -1.0), 3.0, 7.0).unwrap();
        let cut = b.boolean(&cyl, BooleanOp::Difference).unwrap();
        let expected = 20.0 * 10.0 * 5.0 - std::f64::consts::PI * 9.0 * 5.0;
        let v = cut.volume().unwrap();
        assert!((v - expected).abs() < 1e-3, "{v}, expected {expected}");
        let (lo, hi) = cut.bounds().unwrap();
        assert!((lo - DVec3::new(-20.0, 0.0, 0.0)).length() < 1e-6 && (hi - DVec3::new(0.0, 10.0, 5.0)).length() < 1e-6, "{lo} {hi}");
    }

    #[test]
    fn a_recipe_joins_blanks_touching_along_an_edge_on_the_way() {
        // The four blanks of a 2 × 2 stack, the first one shallower: once the first three are
        // joined, the second and the third touch along an edge only (y in 8..10), a shape
        // SolidCore writes to a record but refuses to read back; the fourth fills the corner.
        let b = |o: DVec3, size: DVec3| Arc::new(Solid::new_box(o, size).unwrap());
        let inputs = vec![
            b(DVec3::ZERO, DVec3::new(10.0, 8.0, 5.0)),
            b(DVec3::new(0.0, 0.0, 5.0), DVec3::new(10.0, 10.0, 5.0)),
            b(DVec3::new(10.0, 0.0, 0.0), DVec3::new(10.0, 10.0, 5.0)),
            b(DVec3::new(10.0, 0.0, 5.0), DVec3::new(10.0, 10.0, 5.0)),
        ];
        let all = |n: u32| (0..n).map(|i| (i, DAffine3::IDENTITY)).collect::<Vec<_>>();
        let job =
            Job { inputs, tasks: vec![Task::Recipe { base: None, positives: all(4), negatives: vec![], intersects: vec![], names: None }] };
        let out = run(&job).unwrap();
        let [Output::Recipe { solid, display, failed, .. }] = out.as_slice() else { panic!("{out:?}") };
        assert!(failed.is_empty(), "{failed:?}");
        assert!(display.is_ok());
        assert_eq!(solid.pieces(), 1);
        assert!((solid.volume().unwrap() - 1900.0).abs() < 1e-6, "{:?}", solid.volume());
    }

    #[test]
    fn a_solid_keeps_what_it_measured_once_unsaved() {
        let solid = Solid::new_box(DVec3::ZERO, DVec3::new(10.0, 20.0, 30.0)).unwrap();
        let copy = solid.clone();
        assert!((solid.volume().unwrap() - 6000.0).abs() < 1e-6);
        assert_eq!(solid.measured.volume.get(), Some(&solid.volume().unwrap()), "kept");
        assert!(copy.measured.volume.get().is_none() && solid.bounds().is_ok());
        // Its box from elsewhere: its vertices' until it comes.
        let cylinder = Solid::new_cylinder(DVec3::ZERO, 4.0, 30.0).unwrap();
        assert_eq!(cylinder.known_bounds(), cylinder.vertex_bounds());
        let exact = (DVec3::new(-4.0, -4.0, 0.0), DVec3::new(4.0, 4.0, 30.0));
        cylinder.keep_bounds(exact);
        assert_eq!(cylinder.known_bounds(), Some(exact));
        assert_eq!(solid, copy, "the same record: equal");
        assert_eq!(serde_json::to_string(&solid).unwrap(), serde_json::to_string(&copy).unwrap(), "never saved");
    }

    #[test]
    fn a_recipe_without_material_leaves_nothing() {
        let board = Arc::new(Solid::new_box(DVec3::ZERO, DVec3::new(100.0, 50.0, 18.0)).unwrap());
        let drill = Arc::new(Solid::new_cylinder(DVec3::ZERO, 4.0, 30.0).unwrap());
        let huge = Arc::new(Solid::new_box(DVec3::splat(-10.0), DVec3::splat(200.0)).unwrap());
        let empty = Arc::new(Solid::empty());
        let at = |x: f64| DAffine3::from_translation(DVec3::new(x, 25.0, -5.0));
        let recipe = |base: Option<u32>, positives: Vec<(u32, DAffine3)>, negatives: Vec<(u32, DAffine3)>| {
            let job = Job {
                inputs: vec![board.clone(), drill.clone(), huge.clone(), empty.clone()],
                tasks: vec![Task::Recipe { base, positives, negatives, intersects: vec![], names: None }],
            };
            let mut out = run(&job).unwrap();
            let Some(Output::Recipe { solid, display, failed, .. }) = out.pop() else { panic!("{out:?}") };
            assert!(display.is_ok());
            (solid, failed)
        };
        let id = DAffine3::IDENTITY;
        // A tool swallowing the whole board, between two holes: nothing left, no failure.
        let (s, failed) = recipe(None, vec![(0, id)], vec![(1, at(20.0)), (2, id), (1, at(80.0))]);
        assert!(s.is_empty() && failed.is_empty(), "{failed:?}");
        // No positive: nothing.
        let (s, failed) = recipe(None, vec![], vec![(1, at(20.0))]);
        assert!(s.is_empty() && failed.is_empty());
        // Empty bodies (a group with nothing left) fail and are left out, whatever their sign.
        let (s, failed) = recipe(None, vec![(3, id), (0, id)], vec![(3, id), (1, at(20.0))]);
        assert_eq!(failed, &[0, 2]);
        assert!(s.topology_counts().0 > board.topology_counts().0, "{:?}", s.topology_counts());
        let (s, failed) = recipe(None, vec![(3, id)], vec![]);
        assert!(s.is_empty());
        assert_eq!(failed, &[0]);
        // An empty part given a positive: that positive, cut.
        let (s, failed) = recipe(Some(3), vec![(0, id)], vec![(1, at(20.0))]);
        assert!(failed.is_empty() && s.pieces() == 1);
    }

    #[test]
    fn a_difference_leaves_nothing_rather_than_failing() {
        let board = Arc::new(Solid::new_box(DVec3::ZERO, DVec3::new(100.0, 50.0, 18.0)).unwrap());
        let huge = Arc::new(Solid::new_box(DVec3::splat(-10.0), DVec3::splat(200.0)).unwrap());
        let difference = |target: u32, tool: u32| {
            let job = Job {
                inputs: vec![board.clone(), huge.clone(), Arc::new(Solid::empty())],
                tasks: vec![Task::Boolean { target, tool, tool_transform: None, op: BooleanOp::Difference }],
            };
            let mut out = run(&job).unwrap();
            let Some(Output::Solid { solid, display }) = out.pop() else { panic!("{out:?}") };
            assert!(display.is_ok());
            solid
        };
        assert!(difference(0, 1).is_empty());
        assert!(difference(2, 0).is_empty());
        assert_eq!(difference(0, 2).topology_counts(), board.topology_counts());
    }

    #[test]
    fn a_recipe_joins_its_positives_and_counts_its_pieces() {
        let board = Arc::new(Solid::new_box(DVec3::ZERO, DVec3::new(100.0, 50.0, 18.0)).unwrap());
        assert_eq!(board.pieces(), 1);
        let at = |x: f64| DAffine3::from_translation(DVec3::new(x, 0.0, 0.0));
        let drill = Arc::new(Solid::new_cylinder(DVec3::new(0.0, 25.0, -5.0), 4.0, 30.0).unwrap());
        let recipe = |base: Option<u32>, positives: Vec<(u32, DAffine3)>, negatives: Vec<(u32, DAffine3)>| {
            let job = Job {
                inputs: vec![board.clone(), drill.clone()],
                tasks: vec![Task::Recipe { base, positives, negatives, intersects: vec![], names: None }],
            };
            let mut out = run(&job).unwrap();
            let Some(Output::Recipe { solid, failed, .. }) = out.pop() else { panic!("{out:?}") };
            (solid, failed)
        };
        // An L of two boards overlapping, a hole through the joint cutting both.
        let (l, failed) = recipe(None, vec![(0, DAffine3::IDENTITY), (0, at(80.0))], vec![(1, at(90.0))]);
        assert!(failed.is_empty(), "{failed:?}");
        assert_eq!(l.pieces(), 1);
        let (lo, hi) = l.bounds().unwrap();
        assert!((hi.x - lo.x - 180.0).abs() < 1e-6, "{lo} {hi}");
        // Two boards apart: two pieces.
        let (apart, _) = recipe(None, vec![(0, DAffine3::IDENTITY), (0, at(300.0))], vec![]);
        assert_eq!(apart.pieces(), 2);
        // A positive added to a part as it is, the negatives cutting it.
        let job = Job {
            inputs: vec![board.clone(), drill.clone()],
            tasks: vec![
                Task::Recipe {
                    base: None,
                    positives: vec![(0, DAffine3::IDENTITY)],
                    negatives: vec![(1, at(90.0))],
                    intersects: vec![],
                    names: None,
                },
                Task::Recipe {
                    base: Some(EARLIER),
                    positives: vec![(0, at(80.0))],
                    negatives: vec![(1, at(90.0))],
                    intersects: vec![],
                    names: None,
                },
            ],
        };
        let out = run(&job).unwrap();
        let Some(Output::Recipe { solid, failed, .. }) = out.last() else { panic!("{out:?}") };
        assert!(failed.is_empty());
        assert_eq!(solid.pieces(), 1);
        assert_eq!(solid.record().faces.len(), l.record().faces.len());
        // Nothing positive: nothing (docs/model/bodies.md#empty-parts).
        let nothing = Job {
            inputs: vec![board.clone()],
            tasks: vec![Task::Recipe { base: None, positives: vec![], negatives: vec![], intersects: vec![], names: None }],
        };
        assert!(matches!(run(&nothing).unwrap().as_slice(), [Output::Recipe { solid, .. }] if solid.is_empty()));
    }

    #[test]
    fn failing_task_fails_the_job() {
        let a = Arc::new(Solid::new_box(DVec3::ZERO, DVec3::splat(1.0)).unwrap());
        let far = Arc::new(Solid::new_box(DVec3::splat(10.0), DVec3::splat(1.0)).unwrap());
        let job = Job {
            inputs: vec![a, far],
            tasks: vec![Task::Boolean { target: 0, tool: 1, tool_transform: None, op: BooleanOp::Intersection }],
        };
        assert!(run(&job).is_err());
        let mut inline = Inline::default();
        inline.submit(7, job);
        let r = inline.poll();
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].0, 7);
        assert!(r[0].1.is_err());
    }

    #[test]
    fn panic_task_is_caught_natively() {
        let job = Job { inputs: vec![], tasks: vec![Task::Panic { message: "exprès".into() }] };
        match run(&job) {
            Err(Error::Panic { message, .. }) => assert_eq!(message, "exprès"),
            other => panic!("{other:?}"),
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn box_job() -> Job {
        Job {
            inputs: vec![],
            tasks: vec![Task::Primitive {
                primitive: Primitive::Box { origin: DVec3::ZERO, size: DVec3::ONE },
                placement: DAffine3::IDENTITY,
            }],
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn wait(p: &mut Pool, n: usize) -> Vec<(JobId, JobResult)> {
        let mut got = Vec::new();
        let start = std::time::Instant::now();
        while got.len() < n && start.elapsed().as_secs() < 30 {
            got.extend(p.poll());
            std::thread::yield_now();
        }
        got.sort_by_key(|(id, _)| *id);
        got
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn pool_runs_and_wakes() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let woken = Arc::new(AtomicUsize::new(0));
        let w = woken.clone();
        let mut p = Pool::with_threads(
            2,
            Some(Arc::new(move || {
                w.fetch_add(1, Ordering::SeqCst);
            })),
        );
        p.submit(1, box_job());
        p.submit(2, box_job());
        let got = wait(&mut p, 2);
        assert_eq!(got.iter().map(|(id, _)| *id).collect::<Vec<_>>(), vec![1, 2]);
        assert!(got.iter().all(|(_, r)| r.is_ok()));
        let start = std::time::Instant::now();
        while woken.load(Ordering::SeqCst) < 2 && start.elapsed().as_secs() < 30 {
            std::thread::yield_now();
        }
        assert!(woken.load(Ordering::SeqCst) >= 2);
    }

    /// An operation goes before the meshes waiting; a job cancelled before it starts comes back
    /// cancelled at once; one running is stopped through its token.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn pool_puts_operations_first_and_cancels() {
        let solid = Arc::new(Solid::new_box(DVec3::ZERO, DVec3::ONE).unwrap());
        let mesh = Job { inputs: vec![solid], tasks: vec![Task::Display { solid: 0, quality: Quality::Final }] };
        // No thread: the queues as they stand.
        let mut p = Pool::with_threads(0, None);
        p.submit(1, mesh.clone());
        p.submit(2, mesh.clone());
        p.submit(3, mesh.clone());
        p.submit(9, box_job());
        p.cancel(2);
        let got = p.poll();
        assert_eq!(got.len(), 1);
        assert!(matches!(got[0], (2, Err(Error::Cancelled))));
        let (first, _, _) = p.shared.lock().next().unwrap();
        let (second, _, token) = p.shared.lock().next().unwrap();
        assert_eq!((first, second), (9, 1), "the operation first, then the meshes in order");
        p.cancel(1);
        assert!(token.is_cancelled(), "a running job's token is cancelled");
    }

    /// A job cancelled while it runs stops: a STEP read between its bodies.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn a_running_job_is_cancelled() {
        let token = CancelToken::new();
        token.cancel();
        let job = box_job();
        assert!(matches!(run_with(&job, &Context { report: &|_| {}, cancel: Some(token) }), Err(Error::Cancelled)));
    }
}
