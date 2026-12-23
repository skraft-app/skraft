//! The parts seen flat that the cutting diagrams draw (docs/ui/parts-list.md#the-parts-shapes):
//! each part's shape projected by the kernel in the background, once per side, and kept as it is
//! drawn — points and triangles — while the document holds that shape.

use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

use glam::{DAffine3, DVec2, Vec2};
use skraft_kernel::profile::ring_triangles;
use skraft_kernel::projection::{Projection, ProjectionTask, Region2, loop_bounds, loop_points};
use skraft_model::cutting::PartShapes;
use skraft_model::kernel::{JobId, Solid};
use skraft_model::{Document, FastMap, Id};

use super::Editor;
use crate::tools::export_flat::{ProjectionPreview, along_part};

/// How far the chords drawn stand off the arcs (mm): a sheet is drawn at a third of a point a
/// millimetre. The finer one, where the chords of two borders would cross.
const SAGS: [f64; 2] = [0.2, 0.01];
/// The most parts asked of the kernel at a time: the others leave it to what the user does.
#[cfg(not(target_arch = "wasm32"))]
const MAX_JOBS: usize = 4;
#[cfg(target_arch = "wasm32")]
const MAX_JOBS: usize = 2;

/// A part seen flat, its length along X, its width along Y, about its middle (mm).
#[derive(Debug, PartialEq)]
pub struct FlatPart {
    /// Its length and width.
    pub size: DVec2,
    /// What it covers, its holes through left out.
    pub outline: FlatArea,
    /// The machinings that do not run through, the shallowest first.
    pub floors: Vec<FlatArea>,
}

/// An area with its holes, as drawn.
#[derive(Debug, Default, PartialEq)]
pub struct FlatArea {
    pub points: Vec<Vec2>,
    /// Its closed borders, in `points`, the first point not said again.
    pub rings: Vec<Range<usize>>,
    /// Its inside, in `points`.
    pub triangles: Vec<[u32; 3]>,
}

impl FlatArea {
    /// `regions` about `middle`; none when one cannot be filled.
    fn of(regions: &[Region2], middle: DVec2) -> Option<FlatArea> {
        let mut out = FlatArea::default();
        for r in regions {
            let filled = SAGS.iter().find_map(|sag| {
                let rings: Vec<Vec<DVec2>> = r.loops().map(|l| loop_points(l, *sag)).collect();
                let (points, sizes) = (rings.concat(), rings.iter().map(Vec::len).collect::<Vec<_>>());
                let triangles = ring_triangles(&points, &sizes);
                (!triangles.is_empty()).then_some((points, sizes, triangles))
            });
            let (points, sizes, triangles) = filled?;
            let mut from = out.points.len();
            out.triangles.extend(triangles.into_iter().map(|t| t.map(|i| (from + i) as u32)));
            for n in sizes {
                out.rings.push(from..from + n);
                from += n;
            }
            out.points.extend(points.into_iter().map(|p| (p - middle).as_vec2()));
        }
        Some(out)
    }
}

impl FlatPart {
    /// None when it covers nothing that can be drawn.
    fn of(p: &Projection) -> Option<FlatPart> {
        let bounds = p.outline.iter().flat_map(Region2::loops).map(loop_bounds);
        let (lo, hi) = bounds.reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))?;
        let middle = lo.midpoint(hi);
        let outline = FlatArea::of(&p.outline, middle)?;
        let blind = p.machinings.iter().filter(|m| !m.through);
        let floors = blind.filter_map(|m| FlatArea::of(std::slice::from_ref(&m.trace), middle)).collect();
        Some(FlatPart { size: hi - lo, outline, floors })
    }
}

/// A part's shape, and the side it is seen from.
pub(super) type Asked = (Arc<Solid>, PartShapes);

fn key((shape, side): &Asked) -> (usize, PartShapes) {
    (Arc::as_ptr(shape) as usize, *side)
}

/// A shape, held so that its address stays its own, and it seen flat; none: it cannot be drawn.
type Known = (Arc<Solid>, Option<Arc<FlatPart>>);

/// The parts seen flat, and those the kernel is making.
#[derive(Default)]
pub(super) struct FlatParts {
    /// By their shape's address and their side.
    known: FastMap<(usize, PartShapes), Known>,
    asked: HashMap<JobId, Asked>,
}

impl FlatParts {
    pub fn under_way(&self) -> bool {
        !self.asked.is_empty()
    }

    pub fn take_asked(&mut self, id: JobId) -> Option<Asked> {
        self.asked.remove(&id)
    }

    pub fn answered(&mut self, asked: Asked, result: Result<Projection, String>) {
        let flat = result.ok().and_then(|p| FlatPart::of(&p)).map(Arc::new);
        self.known.insert(key(&asked), (asked.0, flat));
    }

    /// Lets go of the shapes no part of `doc` has any more.
    pub fn keep_those_of(&mut self, doc: &Document) {
        if self.known.is_empty() {
            return;
        }
        let there: std::collections::HashSet<usize> =
            doc.components().filter_map(|c| c.as_part()).map(|p| Arc::as_ptr(p.shape()) as usize).collect();
        self.known.retain(|(shape, _), _| there.contains(shape));
    }
}

impl Editor {
    /// The part `component` seen from `side`: none until the kernel has made it
    /// ([`Editor::see_flat`]), `Some(None)` when it cannot be drawn.
    pub fn flat_part(&self, component: Id, side: PartShapes) -> Option<Option<&Arc<FlatPart>>> {
        let shape = self.document().part(component).ok()?.shape();
        self.flat_parts.known.get(&(Arc::as_ptr(shape) as usize, side)).map(|(_, flat)| flat.as_ref())
    }

    /// Asks the kernel for the parts `components` seen from `side`, a few at a time: to call
    /// again while [`Editor::flat_part`] lacks some. Nothing while the kernel has more pressing
    /// work ([`Editor::kernel_wanted`]).
    pub fn see_flat(&mut self, components: &[Id], side: PartShapes) {
        let Some(normal) = side.normal() else { return };
        if self.kernel_wanted() {
            return;
        }
        for &c in components {
            if self.flat_parts.asked.len() >= MAX_JOBS {
                break;
            }
            let Ok(part) = self.document().part(c) else { continue };
            let asked = (part.shape().clone(), side);
            let k = key(&asked);
            if self.flat_parts.known.contains_key(&k) || self.flat_parts.asked.values().any(|a| key(a) == k) {
                continue;
            }
            let frame = DAffine3::from_mat3(along_part(normal, &DAffine3::IDENTITY, false));
            let task = ProjectionTask { frame, overflow: None, tools: Vec::new() };
            let id = self.project(&ProjectionPreview { shape: asked.0.clone(), tools: Vec::new(), task });
            self.flat_parts.asked.insert(id, asked);
        }
    }
}

/// A part as a cutting diagram's file has it.
#[derive(Clone, Debug)]
pub struct FilePart {
    pub seen: Projection,
    /// Is there something to machine from its other side, that the file does not tell?
    pub behind: bool,
}

/// The parts seen for a cutting diagram's files, each from its two sides, in turn.
#[derive(Default)]
pub(super) struct FileParts {
    components: Vec<Id>,
    asked: Vec<ProjectionPreview>,
    /// By their place in `asked`, as the answers.
    jobs: HashMap<JobId, usize>,
    next: usize,
    seen: Vec<Option<Result<Projection, String>>>,
}

impl FileParts {
    pub fn under_way(&self) -> bool {
        self.seen.iter().any(Option::is_none)
    }

    pub fn take_asked(&mut self, id: JobId) -> Option<usize> {
        self.jobs.remove(&id)
    }

    pub fn answered(&mut self, k: usize, result: Result<Projection, String>) {
        self.seen[k] = Some(result);
    }
}

impl Editor {
    /// Asks the kernel for the parts `components` as the files of a cutting diagram have them:
    /// seen from `side`, their machinings run `overflow` past their edge (mm). In place of those
    /// asked before; a component named twice is seen once.
    pub fn see_for_files(&mut self, components: &[Id], side: PartShapes, overflow: f64) {
        self.drop_file_parts();
        let mut files = FileParts::default();
        if let Some(normal) = side.normal() {
            let from = |normal| DAffine3::from_mat3(along_part(normal, &DAffine3::IDENTITY, false));
            for id in components {
                if files.components.contains(id) {
                    continue;
                }
                let Ok(part) = self.history.document().part(*id) else { continue };
                files.components.push(*id);
                files.asked.push(ProjectionPreview::of(part, from(normal), overflow));
                files.asked.push(ProjectionPreview::of(part, from(-normal), 0.0));
            }
        }
        files.seen = vec![None; files.asked.len()];
        self.file_parts = Some(files);
        self.ask_file_parts();
    }

    /// Has the kernel see the next ones, a few at a time.
    pub(super) fn ask_file_parts(&mut self) {
        while let Some(files) = &self.file_parts
            && files.jobs.len() < MAX_JOBS
            && let Some(asked) = files.asked.get(files.next).cloned()
        {
            let id = self.project(&asked);
            if let Some(files) = &mut self.file_parts {
                files.jobs.insert(id, files.next);
                files.next += 1;
            }
        }
    }

    /// Are parts asked for ([`Editor::see_for_files`]), and neither taken nor given up on?
    pub fn awaits_file_parts(&self) -> bool {
        self.file_parts.is_some()
    }

    /// The parts asked for, by their component, once all have come; `Err`, why one could not be
    /// seen. A component that is no part has none.
    pub fn take_file_parts(&mut self) -> Option<HashMap<Id, Result<FilePart, String>>> {
        let files = self.file_parts.take_if(|f| !f.under_way())?;
        let mut seen = files.seen.into_iter().flatten();
        let mut out = HashMap::new();
        for id in files.components {
            let (Some(front), Some(back)) = (seen.next(), seen.next()) else { break };
            let machined = |p: &Projection| {
                p.machinings.iter().any(|m| !m.through) || !(p.slopes.is_empty() && p.cones.is_empty() && p.rounds.is_empty())
            };
            out.insert(id, front.map(|seen| FilePart { seen, behind: back.is_ok_and(|p| machined(&p)) }));
        }
        Some(out)
    }

    /// Gives up on the parts asked for.
    pub(super) fn drop_file_parts(&mut self) {
        for id in self.file_parts.take().into_iter().flat_map(|f| f.jobs.into_keys()) {
            self.kernel.cancel(id);
        }
    }
}
