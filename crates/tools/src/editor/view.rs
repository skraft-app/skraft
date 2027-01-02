//! What the viewport draws this frame: the parts' placements, the highlights, the tools'
//! lines and the inferred point.

use glam::{DAffine3, DVec2, DVec3};
use skraft_model::{EntityPath, Id, Section, Seen};

use super::Editor;
use crate::draw::{BoxStyle, Color, Drawer, Pen, Stipple, ThemeColor};
use crate::infer::InferKind;
use crate::scene::ContextIndex;
use crate::tools::{self, Marquee};

/// How a highlighted solid is marked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Selected,
    Hover,
    /// Hovered (in the navigator) outside the context being edited: hovered, still faded.
    HoverFaded,
    /// Picked by a two-step tool as what it changes (the solid tools' targets): as selected
    /// (docs/tools/solid-tools.md).
    Picked,
    /// Another occurrence of a target picked, which changes with it: as selected, lighter.
    PickedRelated,
    /// The selection where the move tool would put it.
    Ghost,
    /// Another occurrence of the part a change is aimed at: it changes too (docs/model/data-model.md).
    Related,
    /// What the paint tool would paint, in the colour it would take: no tint, hovered edges
    /// (docs/render/look.md).
    Painted,
    /// Selected, and what the tool measures (docs/tools/measure-size.md): its volume, as selected,
    /// its faces tinted too.
    Measured,
    /// The area of its faces: tinted as a face measured alone is, its edges left as they are.
    MeasuredFaces,
    /// Hovered by the tool measuring so: as a face it hovers.
    HoverFaces,
}

/// How a placement is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Look {
    /// A part's shape.
    #[default]
    Shape,
    /// An open part's blank, its machinings shown (docs/model/opening-a-part.md).
    Blank,
    /// One of its machinings' tools.
    Tool,
    /// A linked body's (docs/model/bodies.md#links): a machining's look, its edges dashed.
    LinkedTool,
    /// A generated body's (docs/decisions/0078-generators-parts-made-from-a-source.md): a
    /// blank's look, its edges dashed — it follows its source, as a linked body does.
    LinkedBlank,
    /// A tool that failed to cut.
    FailedTool,
    /// One of its intersections (∩ bodies, docs/decisions/0045-intersection-a-third-sign.md).
    Intersect,
}

/// One occurrence of a definition to draw.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewPlacement {
    pub transform: DAffine3,
    /// Outside the context being edited (drawn faded).
    pub faded: bool,
    /// The material its faces take.
    pub material: Seen,
    pub look: Look,
    /// Drawn as a ghost — translucent faces, edges as they are —: an open part's blank, or
    /// what the eraser would take.
    pub ghost: bool,
    /// Its edges see-through too: what the eraser would take (the blank keeps its edges).
    pub faint_edges: bool,
    /// Its faces over everything, see-through: the body hovered in the navigator; the body a
    /// drawing tool makes, inside the result drawn whole (docs/model/opening-a-part.md).
    pub over: bool,
}

/// One solid of one occurrence drawn again, marked.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewHighlight {
    /// The definition whose mesh holds the solid.
    pub definition: Id,
    pub solid: Id,
    pub transform: DAffine3,
    pub mark: Mark,
    /// The material the part takes there.
    pub material: Seen,
    /// An open part's blank, drawn as a ghost: highlighted see-through (docs/model/bodies.md).
    pub ghost: bool,
    /// Only this face of the solid (its index in the record), in `material` over its own
    /// paint, without edges: the face the paint tool would paint.
    pub face: Option<u32>,
}

/// What the viewport draws this frame (meshes come from [`Editor::scene`]).
#[derive(Clone, Debug, Default)]
pub struct View {
    pub batches: Vec<(Id, Vec<ViewPlacement>)>,
    pub highlights: Vec<ViewHighlight>,
    /// What the tool and the editor draw through a [`crate::draw::Drawer`] (docs/render/drawer.md). The
    /// editor's, in the scene but where said:
    /// - the open part's profiled bodies' outlines, on the plane each was drawn on, bold in
    ///   the edges' colour, so that a see-through body shows which way it stands (docs/model/bodies.md); its
    ///   turned bodies' axes along their half profiles, dashed (docs/tools/turned-bodies.md);
    /// - the bounding boxes of the selected occurrences (parts and modules), in their own
    ///   axes, dashed in the selection's colour; the same box for the part open or the module
    ///   being edited, grown by a few pixels, in the context box's (none at the model's level);
    /// - the guides (docs/tools/tape-measure.md): the active context's, selected (where they are or where a
    ///   move puts them), hovered (or taken by the selection rectangle) or not; those of the
    ///   other components and of the open part's other occurrences faded, blended;
    /// - the context's axes, as far as the view shows them, their negative halves fainter,
    ///   when shown;
    /// - the dashed lines from tracked points to the inference, over the scene.
    pub drawing: crate::draw::Drawing,
    /// The inferred point to mark, with its kind (the app draws the marker and the tooltip).
    pub inference: Option<(DVec3, InferKind)>,
    /// The selection rectangle being dragged (the app draws it).
    pub marquee: Option<Marquee>,
    /// The section to draw: a tool's preview, else the document's active one.
    pub section: Option<Section>,
    /// Its cut lines (docs/render/look.md): those of the placements drawn opaque, then those of the
    /// highlights drawn over them, marked.
    pub section_cuts: Vec<SectionCut>,
    /// What it leaves out of the editing state (« Capturer », docs/ui/capture.md): the app
    /// leaves out the grid with the axes.
    pub left_out: tools::LeftOut,
    /// World bounds of what is drawn, for a parallel projection's depth range: the scene's and
    /// what a tool previews out of them (a part moved, its copies, a shape drawn). In
    /// perspective, whose depth has no end, the scene's alone.
    pub bounds: Option<(DVec3, DVec3)>,
}

/// A segment of a section's cut line, in the world.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SectionCut {
    pub a: DVec3,
    pub b: DVec3,
    /// Its part is outside the context being edited (drawn faded).
    pub faded: bool,
    /// Its part is highlighted so: drawn in the mark's edge colour.
    pub mark: Option<Mark>,
}

/// How the selection is drawn where it is — its solids marked, its occurrences' boxes —, and
/// the set of its ids: the same from one frame to the next while the scene (its generation),
/// the context, the selection and the recipe shown stay, worked out again only then. A move's
/// ghost is the same, moved.
pub(crate) struct SelectionDrawing {
    key: DrawingKey,
    marks: Vec<ViewHighlight>,
    boxes: Vec<OrientedBox>,
    /// Whose marks and box each are: an entity selected, by its chain of ids from the root —
    /// what a rectangle under way would drop is left out of its preview.
    owners: Vec<SelectionOwner>,
    set: skraft_model::FastSet<Id>,
    /// The occurrence chains of the parts selected at any depth (docs/tools/selection.md).
    deep: skraft_model::FastSet<Vec<Id>>,
}

/// An entity selected and its part of [`SelectionDrawing`]'s marks and boxes.
struct SelectionOwner {
    chain: Vec<Id>,
    marks: std::ops::Range<usize>,
    boxes: std::ops::Range<usize>,
}

/// What the selection's drawing hangs on: the scene's generation, the context, the selection,
/// the recipe shown, x-ray, the parts selected at any depth.
type DrawingKey = (u64, Vec<Id>, Vec<Id>, bool, bool, Vec<EntityPath>);

/// Is the placement `path` (occurrences from the root, its part's included) under one of
/// `chains` (occurrence chains), below the first `depth` (the active context's)?
fn under_any(chains: &skraft_model::FastSet<Vec<Id>>, path: &[Id], depth: usize) -> bool {
    !chains.is_empty() && (depth + 1..=path.len()).any(|k| chains.contains(&path[..k]))
}

/// How far the box of the module being edited stands off its content on screen, in points, at
/// every depth (docs/render/drawer.md#boxes).
pub(crate) const CONTEXT_BOX_OFFSET_PX: f64 = 8.0;

/// A box in its own axes: `frame` (rigid) maps them to the world.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OrientedBox {
    pub frame: DAffine3,
    pub lo: DVec3,
    pub hi: DVec3,
}

impl OrientedBox {
    /// Its corners in the world, corner `i` taking `hi` along the axes of the bits of `i`.
    pub fn corners(&self) -> [DVec3; 8] {
        std::array::from_fn(|i| {
            let pick = |bit: usize, k: usize| if i & bit == 0 { self.lo[k] } else { self.hi[k] };
            self.frame.transform_point3(DVec3::new(pick(1, 0), pick(2, 1), pick(4, 2)))
        })
    }

    /// Does `ray` pass through the box (slab test in its axes)?
    pub fn hit_by(&self, ray: &crate::camera::Ray) -> bool {
        let inv = self.frame.inverse();
        let (o, d) = (inv.transform_point3(ray.origin), inv.transform_vector3(ray.dir));
        let (mut t0, mut t1) = (ray.t_min, f64::INFINITY);
        for k in 0..3 {
            if d[k].abs() < 1e-12 {
                if o[k] < self.lo[k] || o[k] > self.hi[k] {
                    return false;
                }
                continue;
            }
            let (a, b) = ((self.lo[k] - o[k]) / d[k], (self.hi[k] - o[k]) / d[k]);
            t0 = t0.max(a.min(b));
            t1 = t1.min(a.max(b));
            if t0 > t1 {
                return false;
            }
        }
        true
    }

    /// Does `ray` pass through the box grown by `grow` (each face pushed out by as much as it
    /// says at each point: a plane still, its offset linear in the depth)?
    pub fn hit_by_grown(&self, ray: &crate::camera::Ray, grow: &Growth) -> bool {
        let inv = self.frame.inverse();
        let (o, d) = (inv.transform_point3(ray.origin), inv.transform_vector3(ray.dir));
        // The growth along the ray: `g0 + t g1`.
        let g0 = grow.constant + grow.per_depth * (ray.origin - grow.eye).dot(grow.forward);
        let g1 = grow.per_depth * ray.dir.dot(grow.forward);
        let (mut t0, mut t1) = (ray.t_min, f64::INFINITY);
        // Each side `a + b t <= 0`: under the top, over the bottom.
        let sides = (0..3).flat_map(|k| [(o[k] - self.hi[k] - g0, d[k] - g1), (self.lo[k] - o[k] - g0, -d[k] - g1)]);
        for (a, b) in sides {
            if b.abs() < 1e-12 {
                if a > 0.0 {
                    return false;
                }
            } else if b > 0.0 {
                t1 = t1.min(-a / b);
            } else {
                t0 = t0.max(-a / b);
            }
            if t0 > t1 {
                return false;
            }
        }
        true
    }
}

/// How far a box drawn grown stands off its bounds in the world, at a point:
/// `constant + per_depth ×` its depth along `forward` from `eye` — so many pixels at every depth
/// (perspective: `per_depth`; parallel: `constant`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Growth {
    pub eye: DVec3,
    pub forward: DVec3,
    pub constant: f64,
    pub per_depth: f64,
}

impl Editor {
    // ---- drawing -------------------------------------------------------------------------------

    /// The box bounding what the occurrence `id` of the context `ctx_path` holds, in its own
    /// axes, moved by `extra`: its frame (to world) and its bounds in it (a part's recipe shown:
    /// its blank's).
    pub(super) fn content_bounds(&self, ctx: &ContextIndex<'_>, id: Id, extra: DAffine3) -> Option<OrientedBox> {
        let o = ctx.occurrence(id)?;
        self.content_box(extra * ctx.transform() * o.transform, extra, &ctx.solids_under(id))
    }

    /// The box bounding the body `id` of the open part (its recipe shown), in the body's axes.
    pub(super) fn body_bounds(&self, id: Id) -> Option<OrientedBox> {
        let r = self.scene.recipe()?;
        let body = r.body(id)?;
        let (_, _, at) = self.document().resolve_container(&self.open_part_path()?).ok()?;
        let frame = at * body.placement;
        let dm = self.scene.definition_mesh(body.key)?;
        let (lo, hi) = dm.parts.iter().filter_map(|p| p.bounds).reduce(|(l, h), (lo, hi)| (l.min(lo), h.max(hi)))?;
        Some(OrientedBox { frame, lo, hi })
    }

    /// [`Editor::content_bounds`] for the parts `under` the occurrence (placed by
    /// [`ContextIndex::solids_under`]), its axes to world being `frame` (`extra` included).
    fn content_box(&self, frame: DAffine3, extra: DAffine3, under: &[crate::scene::Under]) -> Option<OrientedBox> {
        let to_local = frame.inverse();
        let mut bounds: Option<(DVec3, DVec3)> = None;
        for u in under {
            // A part's recipe shown: its positive bodies hold the tools' cuts.
            let keys = match self.scene.recipe().filter(|r| r.part == u.part) {
                Some(r) => r.blanks.iter().map(|b| (b.key, r.within * b.placement)).collect(),
                None => vec![(u.part, DAffine3::IDENTITY)],
            };
            for (key, placement) in keys {
                let Some(dm) = self.scene.definition_mesh(key) else { continue };
                let rel = to_local * extra * u.transform * placement;
                for (lo, hi) in dm.parts.iter().filter_map(|p| crate::scene::placed_bounds(&rel, p)) {
                    bounds = Some(bounds.map_or((lo, hi), |(l, h)| (l.min(lo), h.max(hi))));
                }
            }
        }
        let (lo, hi) = bounds?;
        Some(OrientedBox { frame, lo, hi })
    }

    /// Does the pixel `px` fall in the grey box drawn around the body open, the part open or the
    /// module being edited ([`Editor::context_bounds`], grown as it is drawn)? `None` at the
    /// model's level.
    pub(crate) fn in_context_box(&self, px: DVec2) -> Option<bool> {
        let b = self.context_bounds()?;
        let per_px = self.camera.world_per_pixel(self.size, self.camera.eye + self.camera.forward());
        let (constant, per_depth) = match self.camera.projection {
            crate::camera::Projection::Perspective { .. } => (0.0, per_px),
            crate::camera::Projection::Parallel { .. } => (per_px, 0.0),
        };
        let grow = Growth {
            eye: self.camera.eye,
            forward: self.camera.forward(),
            constant: constant * CONTEXT_BOX_OFFSET_PX,
            per_depth: per_depth * CONTEXT_BOX_OFFSET_PX,
        };
        Some(b.hit_by_grown(&self.camera.ray(px, self.size), &grow))
    }

    /// The box bounding what the grey box is drawn around: the body open (its profile edited),
    /// else the part open, else the module being edited (`None` at the model's level). Drawn
    /// [`CONTEXT_BOX_OFFSET_PX`] off it on screen.
    pub(super) fn context_bounds(&self) -> Option<OrientedBox> {
        // The generator open: its source's, standing in the stead of the part made
        // (docs/decisions/0078).
        if let Some(e) = &self.generator_edit {
            let chain: Vec<Id> = e.source.chain().collect();
            if self.scene.stand_in_at(&chain).is_some() {
                let u = crate::scene::Under { part: crate::scene::SOURCE_KEY, transform: e.source_world, material: Default::default() };
                return self.content_box(e.source_world, DAffine3::IDENTITY, &[u]);
            }
            let index = ContextIndex::new(self.document(), &e.source.occurrences)?;
            return self.content_bounds(&index, e.source.entity, DAffine3::IDENTITY);
        }
        if let Some(b) = self.profile_body().and_then(|id| self.body_bounds(id)) {
            return Some(b);
        }
        // A part made entered to its generator's source: the source's axes, where it lies at
        // the part made's place, as when its generator is open (docs/model/generators.md#reaching-the-source).
        if let Some(path) = self.open_part_path().filter(|p| !p.composition.is_empty()) {
            let doc = self.document();
            if let Some((_, _, placed)) = doc.sources_through(&path).pop() {
                let index = ContextIndex::new(doc, &self.context)?;
                let (_, _, part) = doc.resolve_part(&path).ok()?;
                return self.content_box(part * placed, DAffine3::IDENTITY, &index.solids_under(path.entity));
            }
        }
        match (self.open_part, self.context.split_last()) {
            (Some(id), _) => self.content_bounds(&ContextIndex::new(self.document(), &self.context)?, id, DAffine3::IDENTITY),
            (None, Some((&id, parent))) => self.content_bounds(&ContextIndex::new(self.document(), parent)?, id, DAffine3::IDENTITY),
            (None, None) => None,
        }
    }

    /// The selection drawn where it is ([`SelectionDrawing`]), for `key`.
    fn selection_drawing_of(&self, key: DrawingKey) -> SelectionDrawing {
        let doc = self.document();
        let mut marks = Vec::new();
        let mut boxes = Vec::new();
        let mut owners = Vec::new();
        // The recipe as the view shows it (`key.3`).
        let recipe = self.scene.recipe().filter(|_| key.3);
        if let Some(r) = recipe {
            // The open part's machinings: their tools, where the part is.
            let at = self.open_part_path().and_then(|o| doc.resolve_container(&o).ok()).map(|(_, _, t)| t);
            for id in &self.selection {
                if let (Some(t), Some(tool)) = (at, r.body(*id)) {
                    let chain = self.context.iter().copied().chain([*id]).collect();
                    owners.push(SelectionOwner { chain, marks: marks.len()..marks.len() + 1, boxes: 0..0 });
                    marks.push(ViewHighlight {
                        definition: tool.key,
                        solid: tool.key,
                        transform: t * tool.placement,
                        mark: Mark::Selected,
                        material: Seen::NONE,
                        ghost: key.4 || r.is_ghost(*id),
                        face: None,
                    });
                }
            }
            // The other copies of the bodies selected (one body, one mesh): a change to
            // the shape shows there too.
            let keys: Vec<Id> = self.selection.iter().filter_map(|id| r.body(*id)).map(|b| b.key).collect();
            for b in r.bodies().filter(|b| keys.contains(&b.key) && !self.selection.contains(&b.body)) {
                if let Some(t) = at {
                    marks.push(ViewHighlight {
                        definition: b.key,
                        solid: b.key,
                        transform: t * b.placement,
                        mark: Mark::Related,
                        material: Seen::NONE,
                        ghost: key.4 || r.is_ghost(b.body),
                        face: None,
                    });
                }
            }
        }
        // Each occurrence's parts, found once for its marks and its box. The box, in the
        // occurrence's axes, is its component's: worked out once per component.
        let mut component_bounds: skraft_model::FastMap<Id, Option<(DVec3, DVec3)>> = Default::default();
        if let Some(index) = (!self.selection.is_empty()).then(|| ContextIndex::new(doc, &self.context)).flatten() {
            let mut under = Vec::new();
            // Neighbours often share their component: the last one's bounds first.
            let mut last: Option<(Id, Option<(DVec3, DVec3)>)> = None;
            for id in &self.selection {
                let Some(o) = index.occurrence(*id) else { continue };
                let (from_mark, from_box) = (marks.len(), boxes.len());
                under.clear();
                index.solids_under_into(*id, &mut under);
                let frame = index.transform() * o.transform;
                let bounds = match last {
                    Some((c, b)) if c == o.component => b,
                    _ => *component_bounds
                        .entry(o.component)
                        .or_insert_with(|| self.content_box(frame, DAffine3::IDENTITY, &under).map(|b| (b.lo, b.hi))),
                };
                last = Some((o.component, bounds));
                boxes.extend(bounds.map(|(lo, hi)| OrientedBox { frame, lo, hi }));
                if recipe.is_none() {
                    marks.extend(under.iter().map(|u| ViewHighlight {
                        definition: u.part,
                        solid: u.part,
                        transform: u.transform,
                        mark: Mark::Selected,
                        material: u.material,
                        ghost: key.4,
                        face: None,
                    }));
                }
                let chain = self.context.iter().copied().chain([*id]).collect();
                owners.push(SelectionOwner { chain, marks: from_mark..marks.len(), boxes: from_box..boxes.len() });
            }
        }
        // The parts selected at any depth (« Parts », docs/tools/selection.md): each from its own module.
        for p in &self.deep {
            let Some(index) = ContextIndex::new(doc, &p.occurrences) else { continue };
            let Some(o) = index.occurrence(p.entity) else { continue };
            let (from_mark, from_box) = (marks.len(), boxes.len());
            let under = index.solids_under(p.entity);
            let frame = index.transform() * o.transform;
            let bounds = *component_bounds
                .entry(o.component)
                .or_insert_with(|| self.content_box(frame, DAffine3::IDENTITY, &under).map(|b| (b.lo, b.hi)));
            boxes.extend(bounds.map(|(lo, hi)| OrientedBox { frame, lo, hi }));
            marks.extend(under.iter().map(|u| ViewHighlight {
                definition: u.part,
                solid: u.part,
                transform: u.transform,
                mark: Mark::Selected,
                material: u.material,
                ghost: key.4,
                face: None,
            }));
            let chain = p.chain().collect();
            owners.push(SelectionOwner { chain, marks: from_mark..marks.len(), boxes: from_box..boxes.len() });
        }
        let set = self.selection.iter().copied().collect();
        let deep = self.deep.iter().map(|p| p.chain().collect()).collect();
        SelectionDrawing { key, marks, boxes, owners, set, deep }
    }

    /// Is the result of the level open drawn instead of its bodies (docs/model/opening-a-part.md)?
    /// Not around a body open (its profile edited).
    pub(super) fn result_drawn(&self) -> bool {
        self.document().settings().display.show_result
            && self.showing_machinings()
            && self.profile_body().is_none()
            && self.scene.definition_mesh(crate::scene::RESULT_KEY).is_some()
    }

    /// What to draw now: each step below adds to the view in the order it is drawn.
    pub fn view(&self) -> View {
        let mut v = View::default();
        let preview = self.preview();
        let left_out = preview.left_out;
        self.draw_axes(&mut v, left_out);
        let open = self.open_part_path();
        // What a tool previews stretched (docs/tools/stretch.md): each occurrence it changes drawn from its
        // preview mesh, or where it moves (`stretch_swaps`).
        let swapping = preview.stretch.is_some() || preview.blend.is_some() || preview.slab.is_some();
        // An open part showing its machinings is drawn as its recipe instead — but stretched,
        // as its shape.
        let recipe = self
            .scene
            .recipe()
            .filter(|_| self.showing_machinings())
            .filter(|_| open.as_ref().is_none_or(|o| !swapping || !self.stretch_swaps.contains_key(o)));
        let drawing = self.selection_drawing_now(recipe.is_some());
        let f = ViewFrame::new(self, &preview, &drawing, open, swapping, recipe);
        let moved = self.push_placements(&f, &mut v);
        let caps = self.push_open_part_bodies(&f, &mut v);
        self.push_body_ghost(&f, &mut v);
        self.draw_navigator_body(&f, &mut v);
        self.mark_selection(&f, &mut v);
        self.draw_selection_boxes(&f, &mut v);
        self.draw_guides(&f, &mut v);
        self.mark_hovered(&f, &mut v);
        self.mark_pointed(&f, &mut v);
        self.mark_related(&f, &mut v);
        // What the paint tool would paint, in the colour it would take, over its marks (not in an
        // open part: its bodies are not painted).
        if let Some(paint) = preview.paint.as_ref().filter(|_| f.recipe.is_none()) {
            self.paint_marks(paint, &mut v.highlights);
        }
        mark_ghosts(&f, &mut v);
        self.unmark_unseen(&f, &mut v);
        follow_moved(&moved, &mut v);
        self.draw_outlines(&f, &caps, &mut v);
        self.draw_marks_over_result(&f, &mut v);
        drop(f);
        v.drawing.append(preview.drawing);
        self.draw_tracked_lines(preview.inference.as_ref(), &mut v);
        v.inference = preview.inference.map(|i| (i.point, i.kind));
        v.marquee = preview.marquee;
        v.left_out = left_out;
        v.section = preview.section.or_else(|| self.document().settings().display.active_section());
        if let Some(s) = v.section {
            v.section_cuts = self.section_cuts_of(&v, &s);
        }
        self.observe_display_lod(&v);
        v.bounds = self.drawn_bounds(&v);
        v
    }

    /// The axes, across the view, when shown (an open part always shows its axes, docs/model/opening-a-part.md):
    /// their negative halves fainter. Drawn first: the lifted lines of the editor and of the
    /// tool (x-ray), drawn after them in their pass, lie over them — a reference picked on an
    /// edge along an axis (docs/render/display.md#depth-of-lines).
    fn draw_axes(&self, v: &mut View, left_out: tools::LeftOut) {
        let doc = self.document();
        if (doc.settings().display.axes || self.open_part.is_some()) && !left_out.axes {
            let frame = self.axes_transform();
            let d = &mut Drawer::new(&self.camera, self.size, &doc.settings().units, &mut v.drawing);
            for (k, [r, g, b, _]) in [tools::RED, tools::GREEN, tools::BLUE].into_iter().enumerate() {
                let dir = frame.matrix3.col(k);
                for (range, alpha) in [((0.0, f64::INFINITY), 1.0), ((f64::NEG_INFINITY, 0.0), AXIS_NEGATIVE_ALPHA)] {
                    if let Some((p, q)) = crate::guides::visible_line(&self.camera, self.size, frame.translation, dir, range) {
                        d.pen(Pen::new([r, g, b, alpha]).lifted().blended()).line(p, q);
                    }
                }
            }
        }
    }

    /// The selection's marks, boxes and set (looked up for every placement: a selection can
    /// hold tens of thousands), kept from the last frame when nothing they hang on changed: the
    /// recipe shown (`recipe_shown`) among them. X-ray (`key.4`): the marks drawn see-through.
    fn selection_drawing_now(&self, recipe_shown: bool) -> std::cell::Ref<'_, SelectionDrawing> {
        let key = (self.scene.generation(), self.context.clone(), self.selection.clone(), recipe_shown, self.xray(), self.deep.clone());
        if self.selection_drawing.borrow().as_ref().is_none_or(|d| d.key != key) {
            let drawing = self.selection_drawing_of(key);
            *self.selection_drawing.borrow_mut() = Some(drawing);
        }
        std::cell::Ref::map(self.selection_drawing.borrow(), |d| d.as_ref().expect("worked out above"))
    }

    /// The placements of the scene, by the mesh they draw: those shown, those moved or stretched
    /// (in batches of their own), what the eraser would take and the parts picked that make a
    /// change (ghosts, in batches of their own). Returns the highlights to move with them: from
    /// the part where it was to where it is drawn.
    fn push_placements(&self, f: &ViewFrame<'_>, v: &mut View) -> Vec<(Id, DAffine3, Id, DAffine3)> {
        let preview = f.preview;
        let mut ghosts: Batches = Vec::new();
        // The parts picked that make a change (the solid tools' tools): see-through, as the
        // bodies they become (docs/tools/solid-tools.md).
        let acting: skraft_model::FastSet<Vec<Id>> = preview.picked_tools.iter().map(|p| p.chain().collect()).collect();
        let acting_look = match preview.picked_sign {
            Some(skraft_model::Sign::Negative) => Look::Tool,
            Some(skraft_model::Sign::Intersect) => Look::Intersect,
            _ => Look::Blank,
        };
        let mut acting_ghosts: Batches = Vec::new();
        let mut swapped: Vec<(Id, Vec<ViewPlacement>)> = Vec::new();
        let mut moved: Vec<(Id, DAffine3, Id, DAffine3)> = Vec::new();
        for (def, places) in self.scene.placements() {
            let mut ps = Vec::with_capacity(places.len());
            for p in places.iter().filter(|p| !f.hidden(p)) {
                let veiled = p.hidden && !f.shown_now(p);
                let vp = ViewPlacement {
                    transform: p.transform,
                    faded: f.outside(p) || veiled,
                    material: p.material,
                    look: Look::Shape,
                    ghost: self.xray() || veiled,
                    faint_edges: false,
                    over: false,
                };
                if f.erased(p) && preview.erasing_shows {
                    // To be shown again (Shift+eraser on the hidden): drawn as it will be.
                    ps.push(ViewPlacement { faded: f.outside(p), ghost: self.xray(), ..vp });
                    continue;
                }
                if f.erased(p) {
                    push_to(&mut ghosts, def, ViewPlacement { ghost: true, faint_edges: true, ..vp });
                    continue;
                }
                if under_any(&acting, &p.path, 0) {
                    push_to(&mut acting_ghosts, def, ViewPlacement { ghost: true, look: acting_look, ..vp });
                    continue;
                }
                match f.swap(p) {
                    Some((key, t)) => {
                        moved.push((def, p.transform, key, t));
                        push_to(&mut swapped, key, ViewPlacement { transform: t, ..vp });
                    }
                    None => ps.push(vp),
                }
            }
            v.batches.push((def, ps));
        }
        v.batches.extend(swapped);
        v.batches.extend(ghosts);
        v.batches.extend(acting_ghosts);
        moved
    }

    /// The open part's bodies, its machinings shown: its result, its blanks, its tools and the
    /// bodies of the levels above a composition open. Returns the profiled bodies whose outlines
    /// are drawn (body, mesh, where), once their marks are known: in their mark's ink.
    fn push_open_part_bodies(&self, f: &ViewFrame<'_>, v: &mut View) -> Vec<(Id, Id, DAffine3)> {
        let (doc, preview) = (f.doc, f.preview);
        let mut caps: Vec<(Id, Id, DAffine3)> = Vec::new();
        let (Some(r), Some(o)) = (f.recipe, &f.open) else {
            return caps;
        };
        let Ok((_, part, t)) = doc.resolve_container(o) else {
            return caps;
        };
        // A body stretched is drawn as previewed (docs/model/bodies.md).
        let body_swaps = if preview.stretch.is_some() || preview.blend.is_some() { Some(&self.body_swaps) } else { None };
        let drawn = |b: &crate::scene::RecipeTool| body_swaps.and_then(|s| s.get(&b.body)).copied().unwrap_or((b.key, b.placement));
        // A body open (its profile edited): the others faded, as what lies outside any
        // context (docs/model/bodies.md#edit-levels).
        let open_body = self.profile_body();
        let faded = |id: Id| open_body.is_some_and(|o| o != id);
        // With the rest of the part hidden: none around a body open, its outline alone.
        let shown = |_: Id| !(f.hide_rest_of_part && open_body.is_some());
        // The result shown instead of the bodies (docs/model/opening-a-part.md): the part's
        // shape in its material, a composition's solid in its sign's hue; none around a body
        // open.
        let result_drawn = self.result_drawn();
        if result_drawn {
            let look = match open_sign(doc, o) {
                skraft_model::Sign::Positive => Look::Shape,
                skraft_model::Sign::Negative => Look::Tool,
                skraft_model::Sign::Intersect => Look::Intersect,
            };
            let material = if look == Look::Shape {
                let places = self.scene.placements().find(|(p, _)| *p == r.part).map(|(_, places)| places);
                places.and_then(|ps| ps.iter().find(|p| p.entity_path() == *o)).map_or(Seen::NONE, |p| p.material)
            } else {
                Seen::NONE
            };
            let p = ViewPlacement { transform: t, faded: false, material, look, ghost: self.xray(), faint_edges: false, over: false };
            v.batches.push((crate::scene::RESULT_KEY, vec![p]));
        }
        let stretched = |id: Id| body_swaps.is_some_and(|s| s.contains_key(&id));
        // With the result drawn, a body only while a tool shows it (stretched, about to be
        // erased) or when it failed; picked all the same.
        let body_drawn = |id: Id, failed: bool| !result_drawn || failed || stretched(id) || f.erasing.contains(&id);
        let (hide_original, selected) = (f.hide_original, &f.drawing.set);
        // A positive body moved without a copy is drawn only where it goes, as a tool.
        for b in r.blanks.iter().filter(|b| !(hide_original && selected.contains(&b.body)) && shown(b.body) && body_drawn(b.body, false)) {
            let (key, placement) = drawn(b);
            let p = ViewPlacement {
                transform: t * placement,
                faded: faded(b.body),
                material: Seen::NONE,
                look: if b.linked { Look::LinkedBlank } else { Look::Blank },
                ghost: true,
                faint_edges: f.erasing.contains(&b.body),
                over: false,
            };
            v.batches.push((key, vec![p]));
        }
        let (mut tools, mut tool_ghosts, mut tool_faint): (Batches, Batches, Batches) = (Vec::new(), Vec::new(), Vec::new());
        // A tool moved without a copy is drawn only where it goes.
        for tool in r
            .tools
            .iter()
            .filter(|tool| !(hide_original && selected.contains(&tool.body)) && shown(tool.body) && body_drawn(tool.body, tool.failed))
        {
            // A ghost, a little more opaque than a blank; one that failed opaque (docs/model/bodies.md).
            let look = match (tool.failed, tool.intersect, tool.linked) {
                (true, ..) => Look::FailedTool,
                (false, true, _) => Look::Intersect,
                (false, false, true) => Look::LinkedTool,
                (false, false, false) => Look::Tool,
            };
            let faint = f.erasing.contains(&tool.body);
            let ghost = faint || !tool.failed || self.xray();
            let (key, placement) = drawn(tool);
            let p = ViewPlacement {
                transform: t * placement,
                faded: faded(tool.body),
                material: Seen::NONE,
                look,
                ghost,
                faint_edges: faint,
                over: false,
            };
            // Batches of one kind: a batch's edges are faint, or not, as a whole.
            let out = match (ghost, faint) {
                (_, true) => &mut tool_faint,
                (true, false) => &mut tool_ghosts,
                (false, false) => &mut tools,
            };
            push_to(out, key, p);
        }
        v.batches.extend(tools);
        v.batches.extend(tool_ghosts);
        v.batches.extend(tool_faint);
        if !f.hide_rest_of_part {
            push_around_bodies(r, t, v);
        }
        // Each profiled body's outline, where it is drawn: not one stretched (its
        // preview mesh no longer matches its profile), nor one moved (drawn elsewhere), nor
        // one faded, nor under the result drawn. Drawn once the marks are known.
        caps.extend(
            r.bodies()
                .filter(|b| !result_drawn && !stretched(b.body) && !(hide_original && selected.contains(&b.body)) && !faded(b.body))
                .filter(|b| part.child(b.body).and_then(|x| part.profile_of(x)).is_some())
                .map(|b| (b.body, b.key, t * b.placement)),
        );
        caps
    }

    /// The body a drawing tool makes in the open part: a ghost in its sign's hue, as it will
    /// show (docs/model/bodies.md#the-interface-of-bodies) — once meshed for it.
    fn push_body_ghost(&self, f: &ViewFrame<'_>, v: &mut View) {
        if let Some(g) = &f.preview.body
            && f.open.is_some()
            && self.body_meshed.as_ref() == Some(g)
            && self.scene.definition_mesh(crate::scene::BODY_GHOST_KEY).is_some()
        {
            let look = match self.body_sign() {
                skraft_model::Sign::Positive => Look::Blank,
                skraft_model::Sign::Negative => Look::Tool,
                skraft_model::Sign::Intersect => Look::Intersect,
            };
            // Inside the result drawn, seen through it.
            let over = self.result_drawn();
            let p =
                ViewPlacement { transform: g.placement, faded: false, material: Seen::NONE, look, ghost: true, faint_edges: false, over };
            v.batches.push((crate::scene::BODY_GHOST_KEY, vec![p]));
        }
    }

    /// The body hovered in the navigator, its part closed: its faces see-through over
    /// everything in the colour of what it is, its edges in the hover's ink, plain where seen and dashed where hidden — as the shape a drawing tool
    /// draws —, over the edges they lie on as the model's axes are; once meshed for the solid
    /// it has now. Its profile hovered: that profile's lines alone. Neither when its part is
    /// hidden, unless the hidden are shown (docs/render/look.md#a-body-hovered-in-the-navigator).
    fn draw_navigator_body(&self, f: &ViewFrame<'_>, v: &mut View) {
        let doc = f.doc;
        let hovered = self.navigator_body_now().filter(|h| {
            let active = self.context.iter().copied().chain(self.open_part).collect::<Vec<Id>>();
            f.show_hidden || !crate::scene::is_chain_hidden(doc, &h.chain, &active)
        });
        let hover_pen = Pen::new(Color::Theme(ThemeColor::Hover)).x_ray();
        if let Some(h) = &hovered
            && let Some(profile) = &h.profile
        {
            let d = &mut Drawer::new(&self.camera, self.size, &doc.settings().units, &mut v.drawing);
            draw_profile(d, profile, &h.transform, hover_pen, hover_pen.stipple(Stipple::LongDashes));
        } else if let Some(h) = hovered
            && self.scene.hovered_body().is_some_and(|s| std::sync::Arc::ptr_eq(s, &h.solid))
        {
            let faces = ViewPlacement {
                transform: h.transform,
                faded: false,
                material: Seen::NONE,
                look: h.look,
                ghost: true,
                faint_edges: false,
                over: true,
            };
            v.batches.push((crate::scene::HOVERED_BODY_KEY, vec![faces]));
            if let Some(mesh) = self.scene.definition_mesh(crate::scene::HOVERED_BODY_KEY).and_then(|m| m.parts.first()) {
                let d = &mut Drawer::new(&self.camera, self.size, &doc.settings().units, &mut v.drawing);
                d.pen(hover_pen);
                draw_edges(d, &mesh.snaps.edges, &h.transform);
            }
        }
    }

    /// The selection's marks where it is, but what a rectangle under way would drop; none while
    /// the original is hidden or the tool hides the selection.
    fn mark_selection(&self, f: &ViewFrame<'_>, v: &mut View) {
        let drawing = f.drawing;
        let shown = |h: &ViewHighlight| ViewHighlight { mark: f.selected_mark(), ..*h };
        if !f.hide_original && !f.preview.hide_selection {
            if f.dropped.is_empty() {
                v.highlights.extend(drawing.marks.iter().map(shown));
            } else {
                let keep = f.kept(drawing.marks.len(), |o| o.marks.clone());
                v.highlights.extend(drawing.marks.iter().zip(keep).filter(|(_, k)| *k).map(|(h, _)| shown(h)));
            }
        }
    }

    /// The selected occurrences' boxes (parts and modules), where the selection is drawn (moved with the ghost
    /// when the original is hidden). None with the stretch and copy tools: they take the selection as
    /// what it stretches and draws its own box (grips, cutters), which this one would only
    /// clutter — and leave behind, unstretched, while it previews. None with « Panneauter »
    /// either: the part it panels is drawn in wireframe, under its panels. None while what is
    /// selected is measured: the box is not what the measure is of. Then the box of the
    /// part open, else of the module being edited.
    fn draw_selection_boxes(&self, f: &ViewFrame<'_>, v: &mut View) {
        let (preview, drawing) = (f.preview, f.drawing);
        let left_out = preview.left_out;
        let box_at = if matches!(
            self.tool_kind(),
            tools::ToolKind::Stretch
                | tools::ToolKind::CopyLine
                | tools::ToolKind::CopyGrid
                | tools::ToolKind::Distribute
                | tools::ToolKind::Flip
                | tools::ToolKind::Paneling
        ) || preview.away
            || preview.measures_selection.is_some()
            || left_out.selection
        {
            None
        } else if f.hide_original {
            preview.ghost
        } else {
            Some(DAffine3::IDENTITY)
        };
        let units = &f.doc.settings().units;
        let d = &mut Drawer::new(&self.camera, self.size, units, &mut v.drawing);
        // Wholly in the scene: they wrap what they mark (a large selection's would cover the
        // view).
        let in_scene = BoxStyle { shell_on_top: false, ..Default::default() };
        d.pen(Pen::new(Color::Theme(ThemeColor::Selected)).dashed());
        if let Some(g) = box_at {
            if f.dropped.is_empty() {
                d.oriented_boxes(drawing.boxes.iter(), g, in_scene);
            } else {
                let keep = f.kept(drawing.boxes.len(), |o| o.boxes.clone());
                let boxes: Vec<&OrientedBox> = drawing.boxes.iter().zip(keep).filter(|(_, k)| *k).map(|(b, _)| b).collect();
                d.oriented_boxes(boxes.into_iter(), g, in_scene);
            }
        }
        // The part open, else the module being edited: its content's box, a few pixels off it.
        if let Some(b) = self.context_bounds().filter(|_| !left_out.selection) {
            let grown = BoxStyle { grow: CONTEXT_BOX_OFFSET_PX as f32, ..in_scene };
            d.pen(Pen::new(Color::Theme(ThemeColor::ContextBox)).dashed()).oriented_box(&b, grown);
        }
    }

    /// The guides: the active context's (the open part's occurrence, else the context) and
    /// those under it in full — selected, hovered or not —, the others faded
    /// (docs/tools/tape-measure.md#display). A click reaches those under the context only
    /// under « Parts » (docs/tools/selection.md).
    fn draw_guides(&self, f: &ViewFrame<'_>, v: &mut View) {
        let preview = f.preview;
        let (selected, selecting, toggle) = (&f.drawing.set, f.selecting, f.toggle);
        let d = &mut Drawer::new(&self.camera, self.size, &f.doc.settings().units, &mut v.drawing);
        let active = &f.active;
        let marquee_hits: skraft_model::FastSet<Id> = preview.marquee.iter().flat_map(|m| m.hits.iter().copied()).collect();
        let at = |g: &crate::scene::SceneGuide| skraft_model::GuidePath::new(g.path.clone(), g.id);
        let in_marquee = |g: &crate::scene::SceneGuide| preview.marquee.as_ref().is_some_and(|m| m.guides.contains(&at(g)));
        let guide = |c: ThemeColor| Pen::guide(Color::Theme(c));
        let faded = guide(ThemeColor::FadedGuide).blended();
        for g in self.scene.guides().iter().filter(|_| !preview.left_out.guides) {
            if !g.is_under(active) {
                d.pen(faded).guide(&g.shape);
                continue;
            }
            let here = g.path == *active;
            let was_selected = (here && selected.contains(&g.id)) || self.deep_guides.contains(&at(g));
            let taken = (here && marquee_hits.contains(&g.id)) || in_marquee(g);
            // A rectangle under way: the guides selected it would drop, no longer; those it adds, hovered.
            let is_selected = match selecting {
                Some(_) if toggle => was_selected && !taken,
                Some(_) => was_selected && taken,
                None => was_selected,
            };
            let hovered = (here && preview.hover == Some(g.id))
                || preview.hover_guide.as_ref() == Some(&at(g))
                || (taken && !(selecting.is_some() && toggle && was_selected));
            let erased = (here && f.erasing.contains(&g.id)) || preview.erasing_guides.contains(&at(g));
            let rest = guide(ThemeColor::Guide);
            if is_selected && let Some(t) = preview.ghost {
                d.pen(guide(ThemeColor::Selected)).guide(&g.shape.transformed(&t));
                if !f.hide_original {
                    d.pen(rest).guide(&g.shape);
                }
                continue;
            }
            // Copied by a copy tool: drawn at each copy too.
            if is_selected {
                for t in &preview.copies {
                    d.pen(guide(ThemeColor::Selected)).guide(&g.shape.transformed(t));
                }
            }
            let pen = if erased {
                faded
            } else if is_selected {
                guide(ThemeColor::Selected)
            } else if hovered {
                guide(ThemeColor::Hover)
            } else {
                rest
            };
            d.pen(pen).guide(&g.shape);
        }
    }

    /// What the cursor hovers in the view (an open part's machining hovered in its list, its
    /// faces tinted, its edges the selection's when selected too), then the occurrence hovered in
    /// the navigator.
    fn mark_hovered(&self, f: &ViewFrame<'_>, v: &mut View) {
        let listed = self.listed_hover.filter(|_| f.recipe.is_some());
        // Selected too: its faces tinted, its edges the selection's.
        if let Some(h) = listed.or(f.preview.hover) {
            f.mark(&mut v.highlights, &self.context, h, f.hover_mark(), DAffine3::IDENTITY);
        }
        // The occurrence hovered in the navigator, in any context, as if hovered in the view —
        // unless open (already marked so) —, still faded outside the active path.
        let (doc, active) = (f.doc, &f.active);
        if let Some(p) = &self.navigator_hover
            && f.open.as_ref() != Some(p)
            && let hovered = p.chain().collect::<Vec<Id>>()
            // Hidden (it or a module above it, out of the active path): not marked, unless
            // the hidden are shown. What is hidden below it, `solids_under` leaves out.
            && (f.show_hidden || !crate::scene::is_chain_hidden(doc, &hovered, active))
            && let Some(index) = ContextIndex::new(doc, &p.occurrences)
        {
            // A module holding the active path: only the solids under it are not faded.
            let inside = match active.split_last() {
                Some((last, above)) if !hovered.starts_with(active) && active.starts_with(&hovered) => {
                    ContextIndex::new(doc, above).map(|i| i.solids_under(*last))
                }
                _ => None,
            };
            let all_inside = hovered.starts_with(active);
            for u in index.solids_under(p.entity) {
                let faded = !all_inside
                    && inside.as_ref().is_none_or(|i| !i.iter().any(|w| w.part == u.part && w.transform.abs_diff_eq(u.transform, 1e-9)));
                v.highlights.push(ViewHighlight {
                    definition: u.part,
                    solid: u.part,
                    transform: u.transform,
                    mark: if faded { Mark::HoverFaded } else { Mark::Hover },
                    material: u.material,
                    ghost: self.xray(),
                    face: None,
                });
            }
        }
    }

    /// What the rest points at: what a rectangle would take, the row of the parts list hovered,
    /// the object whose menu is open, the row hovered in the tree drop-up, the solids a tool
    /// hovers or picked.
    fn mark_pointed(&self, f: &ViewFrame<'_>, v: &mut View) {
        let preview = f.preview;
        // What a rectangle would take: as if selected when it selects (docs/tools/selection.md),
        // else hovered (the paint tool's, its paint drawn over).
        let taking = if f.selecting.is_some() { f.selected_mark() } else { Mark::Hover };
        for h in preview.marquee.iter().flat_map(|m| &m.hits).filter(|h| !f.drawing.set.contains(h)) {
            f.mark(&mut v.highlights, &self.context, *h, taking, DAffine3::IDENTITY);
        }
        // The row of the parts list hovered: its occurrences (docs/ui/parts-list.md).
        for p in &self.parts_hover {
            f.mark(&mut v.highlights, &p.occurrences, p.entity, Mark::Hover, DAffine3::IDENTITY);
        }
        // The object whose menu is open (docs/tools/interaction.md#object-menu).
        match self.object_menu.as_ref().map(|m| &m.target) {
            Some(super::MenuTarget::ComponentOccurrence(p)) => {
                f.mark(&mut v.highlights, &p.occurrences, p.entity, Mark::Hover, DAffine3::IDENTITY)
            }
            Some(super::MenuTarget::BodyOccurrence(_, b)) => f.mark(&mut v.highlights, &self.context, *b, Mark::Hover, DAffine3::IDENTITY),
            None => {}
        }
        // The row hovered in the tree drop-up (docs/tools/selection.md).
        if let Some(p) = self.tree_hovered() {
            f.mark(&mut v.highlights, &p.occurrences, p.entity, Mark::Hover, DAffine3::IDENTITY);
        }
        // The parts at any depth it would take (« Parts », docs/tools/selection.md).
        for p in preview.marquee.iter().flat_map(|m| &m.paths).filter(|p| !self.deep.contains(p)) {
            f.mark(&mut v.highlights, &p.occurrences, p.entity, taking, DAffine3::IDENTITY);
        }
        let picked = preview.picked_solids.iter().map(|p| (p, Mark::Picked));
        for (p, m) in preview.hover_solid.iter().map(|p| (p, f.hover_mark())).chain(picked) {
            let from = v.highlights.len();
            f.mark(&mut v.highlights, &p.occurrences, p.entity, m, DAffine3::IDENTITY);
            // A part picked as a tool stays see-through under the cursor.
            if preview.picked_tools.contains(p) {
                v.highlights[from..].iter_mut().for_each(|h| h.ghost = true);
            }
        }
    }

    /// The other occurrences a change reaches, the one aimed at excepted: those of the open
    /// part (docs/model/opening-a-part.md), else of the part a tool aims at.
    fn mark_related(&self, f: &ViewFrame<'_>, v: &mut View) {
        let preview = f.preview;
        let open_reaches_all = f.open.as_ref().filter(|_| self.part_scope == skraft_model::Scope::All && !preview.left_out.selection);
        if let Some(aimed) = open_reaches_all.or(preview.propagate.as_ref())
            && let Ok((part, _, _)) = f.doc.resolve_part(aimed)
            && let Some((_, places)) = self.scene.placements().find(|(p, _)| *p == part)
        {
            // Those not shown (the rest of the model hidden, or hidden by the user) are not marked either.
            let aimed = aimed.part_path();
            // A two-step tool's target: its copies as it is, lighter.
            let related = if preview.picked_sign.is_some() { Mark::PickedRelated } else { Mark::Related };
            for p in places.iter().filter(|p| p.entity_path() != aimed && self.scene.is_shown(p)) {
                v.highlights.push(ViewHighlight {
                    definition: part,
                    solid: part,
                    transform: p.transform,
                    mark: related,
                    material: p.material,
                    ghost: self.xray(),
                    face: None,
                });
            }
        }
    }

    /// The marks drawing what is not seen full, taken back: what the eraser would take (a mark
    /// draws it opaque) and what the tool hides; the hidden shown see-through, their marks too.
    fn unmark_unseen(&self, f: &ViewFrame<'_>, v: &mut View) {
        let preview = f.preview;
        // What the eraser would take is not marked (selected): a mark draws it opaque.
        if !f.erasing.is_empty() || !preview.erasing_paths.is_empty() {
            let mut gone = Vec::new();
            for id in &f.erasing {
                f.mark(&mut gone, &self.context, *id, Mark::Hover, DAffine3::IDENTITY);
            }
            for p in &preview.erasing_paths {
                f.mark(&mut gone, &p.occurrences, p.entity, Mark::Hover, DAffine3::IDENTITY);
            }
            v.highlights.retain(|h| !gone.iter().any(|g| g.definition == h.definition && g.transform.abs_diff_eq(h.transform, 1e-9)));
        }
        // Hidden by the tool (the parts made a stretch reaches, following their source): not
        // marked either — a mark draws its part, as it was until the kernel makes it again.
        if !f.hidden_deep.is_empty() {
            let gone: Vec<(Id, DAffine3)> = self
                .scene
                .placements()
                .flat_map(|(def, places)| places.iter().filter(|p| under_any(&f.hidden_deep, &p.path, 0)).map(move |p| (def, p.transform)))
                .collect();
            v.highlights.retain(|h| !gone.iter().any(|(def, t)| *def == h.definition && t.abs_diff_eq(h.transform, 1e-9)));
        }
        // The hidden, shown see-through: their marks too (hovered, selected), not drawn full.
        if f.show_hidden {
            let hidden: Vec<(Id, DAffine3)> = self
                .scene
                .placements()
                .flat_map(|(def, places)| places.iter().filter(|p| p.hidden).map(move |p| (def, p.transform)))
                .collect();
            if !hidden.is_empty() {
                for h in v.highlights.iter_mut() {
                    if hidden.iter().any(|(def, t)| *def == h.definition && t.abs_diff_eq(h.transform, 1e-9)) {
                        h.ghost = true;
                    }
                }
            }
        }
    }

    /// The outlines of the profiled bodies `caps`, a body selected's in the selection's blue,
    /// the others in the edges' black — a body hovered's too: its edges are not lit either
    /// (docs/model/opening-a-part.md).
    fn draw_outlines(&self, f: &ViewFrame<'_>, caps: &[(Id, Id, DAffine3)], v: &mut View) {
        if let Some(o) = f.open.as_ref().filter(|_| !caps.is_empty())
            && let Ok((_, part, _)) = f.doc.resolve_container(o)
        {
            let d = &mut Drawer::new(&self.camera, self.size, &f.doc.settings().units, &mut v.drawing);
            for (body, key, at) in caps {
                let Some(profile) = part.child(*body).and_then(|b| part.profile_of(b)) else {
                    continue;
                };
                let selected = v.highlights.iter().any(|h| {
                    h.definition == *key
                        && h.transform.abs_diff_eq(*at, 1e-9)
                        && matches!(h.mark, Mark::Selected | Mark::Picked | Mark::Measured | Mark::MeasuredFaces)
                });
                let ink = if selected { ThemeColor::Selected } else { ThemeColor::Edge };
                let pen = Pen::new(Color::Theme(ink));
                draw_profile(d, profile, at, pen.bold(), pen.stipple(Stipple::LongDashes));
            }
        }
    }

    /// With the result drawn instead of the bodies, a body hovered or selected shows over it
    /// as a body hovered in the navigator: its faces see-through over everything, its edges
    /// and its profile in the mark's ink, dashed where hidden (docs/model/opening-a-part.md).
    fn draw_marks_over_result(&self, f: &ViewFrame<'_>, v: &mut View) {
        let doc = f.doc;
        if let (Some(r), Some(o)) = (f.recipe.filter(|_| self.result_drawn()), &f.open) {
            let part = doc.resolve_container(o).ok().map(|(_, p, _)| p);
            let mut drawn: Vec<(Id, DAffine3)> = Vec::new();
            v.highlights.retain(|h| {
                let ink = match h.mark {
                    Mark::Hover | Mark::HoverFaces => ThemeColor::Hover,
                    Mark::Selected | Mark::Picked | Mark::Related | Mark::Measured | Mark::MeasuredFaces => ThemeColor::Selected,
                    _ => return true,
                };
                let Some(b) = r.bodies().find(|b| b.key == h.definition) else {
                    return true;
                };
                if !drawn.iter().any(|(k, at)| *k == h.definition && at.abs_diff_eq(h.transform, 1e-9)) {
                    drawn.push((h.definition, h.transform));
                    let look = if r.blanks.iter().any(|x| x.key == b.key) {
                        Look::Blank
                    } else if b.intersect {
                        Look::Intersect
                    } else {
                        Look::Tool
                    };
                    let p = ViewPlacement {
                        transform: h.transform,
                        faded: false,
                        material: Seen::NONE,
                        look,
                        ghost: true,
                        faint_edges: false,
                        over: true,
                    };
                    v.batches.push((h.definition, vec![p]));
                }
                let d = &mut Drawer::new(&self.camera, self.size, &doc.settings().units, &mut v.drawing);
                let pen = Pen::new(Color::Theme(ink)).x_ray();
                if let Some(mesh) = self.scene.definition_mesh(h.definition).and_then(|m| m.parts.first()) {
                    d.pen(pen);
                    draw_edges(d, &mesh.snaps.edges, &h.transform);
                }
                if let Some(profile) = part.as_ref().and_then(|p| p.child(b.body).and_then(|x| p.profile_of(x))) {
                    draw_profile(d, profile, &h.transform, pen, pen.stipple(Stipple::LongDashes));
                }
                false
            });
        }
    }

    /// Guides from tracked points to the inference `inference`, dashed over the scene (the
    /// tools draw those from their start point).
    fn draw_tracked_lines(&self, inference: Option<&crate::infer::Inference>, v: &mut View) {
        if let Some(i) = inference {
            let units = &self.document().settings().units;
            let d = &mut Drawer::new(&self.camera, self.size, units, &mut v.drawing);
            d.pen(Pen::new(tools::guide_color(i.kind)).over().dashed());
            for (origin, _) in [i.line, i.line2].into_iter().flatten() {
                if self.tracked.contains(&origin) {
                    d.line(origin, i.point);
                }
            }
        }
    }

    /// The bounds of what `v` draws ([`View::bounds`]): the scene's, grown by the placements, the
    /// highlights and the fills out of them. Most placements are the scene's own, so each is
    /// first tried by its mesh's sphere, its box worked out only when that reaches out.
    fn drawn_bounds(&self, v: &View) -> Option<(DVec3, DVec3)> {
        let mut out = self.scene.bounds();
        if !self.camera.is_parallel() {
            return out;
        }
        let mut grow = |def: Id, transforms: &mut dyn Iterator<Item = DAffine3>| {
            let Some(dm) = self.scene.definition_mesh(def) else { return };
            let Some((lo, hi)) = dm.parts.iter().filter_map(|p| p.bounds).reduce(|a, b| crate::scene::union(Some(a), b)) else { return };
            let (centre, radius) = ((lo + hi) * 0.5, DVec3::splat((hi - lo).length() * 0.5));
            for t in transforms {
                let c = t.transform_point3(centre);
                if out.is_none_or(|(l, h)| (c - radius).cmplt(l).any() || (c + radius).cmpgt(h).any()) {
                    out = Some(crate::scene::union(out, crate::scene::transform_bounds(&t, (lo, hi))));
                }
            }
        };
        for (def, places) in &v.batches {
            grow(*def, &mut places.iter().map(|p| p.transform));
        }
        for h in &v.highlights {
            grow(h.definition, &mut std::iter::once(h.transform));
        }
        v.drawing.fills.iter().flat_map(|f| &f.corners).fold(out, |out, c| Some(crate::scene::union(out, (*c, *c))))
    }

    /// What is drawn, for the display tiers (docs/decisions/0088).
    fn observe_display_lod(&self, v: &View) {
        if let Ok(mut lod) = self.display_lod.try_borrow_mut() {
            let transforms: Vec<(Id, Vec<DAffine3>)> =
                v.batches.iter().map(|(key, ps)| (*key, ps.iter().map(|p| p.transform).collect())).collect();
            lod.observe(transforms.iter().map(|(k, t)| (*k, t.as_slice())), &self.scene, &self.camera, self.size, self.pixels_per_point);
        }
    }

    /// The cut lines of `section` through what `v` draws opaque (docs/render/look.md): the placements',
    /// then the highlights' (their own solid only), marked.
    fn section_cuts_of(&self, v: &View, section: &Section) -> Vec<SectionCut> {
        let cuts = &self.section_cuts;
        cuts.next_frame();
        let mut out = Vec::new();
        let mut push = |t: &DAffine3, segments: &[[DVec3; 2]], faded: bool, mark: Option<Mark>| {
            out.extend(segments.iter().map(|[a, b]| SectionCut { a: t.transform_point3(*a), b: t.transform_point3(*b), faded, mark }));
        };
        for (def, places) in &v.batches {
            for p in places.iter().filter(|p| !p.ghost) {
                for (_, segments) in cuts.cut(&self.scene, *def, &p.transform, section).iter().flat_map(|c| c.iter()) {
                    push(&p.transform, segments, p.faded, None);
                }
            }
        }
        // A single face's (the paint tool's) leaves the part's cut as it is.
        for h in v.highlights.iter().filter(|h| !h.ghost && h.face.is_none()) {
            let Some(cut) = cuts.cut(&self.scene, h.definition, &h.transform, section) else { continue };
            for (_, segments) in cut.iter().filter(|(solid, _)| *solid == h.solid) {
                push(&h.transform, segments, false, Some(h.mark));
            }
        }
        out
    }

    /// The highlights of what the paint tool would paint, in the colour it would take
    /// (docs/render/look.md): the parts under the targets, in the material (a painted face its
    /// paint) — every copy of them shown under « all occurrences »; a face alone, on every
    /// occurrence of its part shown.
    fn paint_marks(&self, paint: &tools::PaintPreview, out: &mut Vec<ViewHighlight>) {
        let doc = self.document();
        let xray = self.xray();
        let mut mark = |part: Id, transform: DAffine3, material: Seen| {
            out.push(ViewHighlight { definition: part, solid: part, transform, mark: Mark::Painted, material, ghost: xray, face: None });
        };
        match &paint.target {
            tools::PaintTarget::Parts { paths, layer, scope } => {
                let mut parts = std::collections::HashMap::new();
                for p in paths {
                    let index = ContextIndex::new(doc, &p.occurrences);
                    for u in index.map(|i| i.solids_under_painted(p.entity, *layer, paint.material)).into_iter().flatten() {
                        match scope {
                            skraft_model::Scope::All => {
                                parts.insert(u.part, u.material);
                            }
                            skraft_model::Scope::This => mark(u.part, u.transform, u.material),
                        }
                    }
                }
                for (part, places) in self.scene.placements() {
                    let Some(material) = parts.get(&part) else { continue };
                    for p in places.iter().filter(|p| self.scene.is_shown(p)) {
                        mark(part, p.transform, *material);
                    }
                }
            }
            tools::PaintTarget::Face { path, face, layer } => {
                let Ok((part, q, _)) = doc.resolve_part(path) else { return };
                // What the face would show, its layer of `layer` painted.
                let mut shown = q.faces_shown().get(face).copied().unwrap_or(q.shown());
                match layer {
                    skraft_model::Family::Covering => shown.under = paint.material.or(q.material),
                    _ => shown.over = paint.material.or(q.finish),
                }
                let Some((_, places)) = self.scene.placements().find(|(p, _)| *p == part) else { return };
                for p in places.iter().filter(|p| self.scene.is_shown(p)) {
                    out.push(ViewHighlight {
                        definition: part,
                        solid: part,
                        transform: p.transform,
                        mark: Mark::Painted,
                        material: shown,
                        ghost: xray,
                        face: Some(*face),
                    });
                }
            }
        }
    }
}

/// What the steps of a frame's view ([`Editor::view`]) hang on, worked out once at its start.
struct ViewFrame<'a> {
    editor: &'a Editor,
    doc: &'a skraft_model::Document,
    preview: &'a tools::Preview,
    /// The selection drawn where it is.
    drawing: &'a SelectionDrawing,
    /// Moved or turned without copying, the selection is only drawn where it goes: the
    /// original stays in place only when a copy is left behind.
    hide_original: bool,
    /// The depth of the context being edited.
    depth: usize,
    open: Option<EntityPath>,
    /// The context, then the part open: the path whose guides and marks are not faded.
    active: Vec<Id>,
    /// A generator's source open through a part made: that part's shape, all the source
    /// made there, not drawn over the source's bodies (docs/model/generators.md#in-the-editor).
    source_open: bool,
    /// A tool previews a stretch: the occurrences it changes drawn from their `stretch_swaps`.
    swapping: bool,
    /// The open part's recipe, drawn instead of its shape.
    recipe: Option<&'a crate::scene::RecipeMeshes>,
    /// A rectangle under way shows the selection it would leave (docs/tools/selection.md):
    /// Shift held (`toggle`, as at its start: the gesture keeps its modifiers), the selection
    /// with what it takes toggled; else what it takes alone.
    selecting: Option<&'a Marquee>,
    toggle: bool,
    /// What it drops, left out of the drawing.
    dropped: Vec<&'a SelectionOwner>,
    /// Outside the context being edited: faded, or hidden with the rest of the model.
    hide_rest_of_model: bool,
    /// Inside the part, outside the level open in it — a composition, a body —: faded, or
    /// hidden with the rest of the part (docs/model/bodies.md#edit-levels).
    hide_rest_of_part: bool,
    /// The generator open: its source (docs/decisions/0078).
    opened_source: Option<EntityPath>,
    /// Hidden by the user: not drawn, or faded and see-through with the hidden shown
    /// (docs/tools/interaction.md#hiding).
    show_hidden: bool,
    /// Hidden by the tool at any depth: the parts made a stretch reaches, following their source.
    hidden_deep: skraft_model::FastSet<Vec<Id>>,
    /// What the eraser would take: the context's occurrences (and the solids under them)
    /// or the open part's machinings, drawn as ghosts, in batches of their own.
    erasing: skraft_model::FastSet<Id>,
    erasing_deep: skraft_model::FastSet<Vec<Id>>,
    /// The occurrences of the context, indexed once, when something is marked.
    index: std::cell::OnceCell<Option<ContextIndex<'a>>>,
}

impl<'a> ViewFrame<'a> {
    fn new(
        editor: &'a Editor,
        preview: &'a tools::Preview,
        drawing: &'a SelectionDrawing,
        open: Option<EntityPath>,
        swapping: bool,
        recipe: Option<&'a crate::scene::RecipeMeshes>,
    ) -> Self {
        let doc = editor.document();
        let hide_original = (preview.ghost.is_some() || preview.away) && !editor.tool_copying();
        let source_open = open.as_ref().is_some_and(|o| !o.composition.is_empty() && doc.source_through(o).is_some());
        let toggle = editor.shift;
        let selecting = preview.marquee.as_ref().filter(|m| m.selects);
        let dropped = match selecting {
            Some(m) => {
                let hits = m.hits.iter().map(|h| editor.context.iter().copied().chain([*h]).collect());
                let taken: skraft_model::FastSet<Vec<Id>> = hits.chain(m.paths.iter().map(|p| p.chain().collect())).collect();
                drawing.owners.iter().filter(|o| taken.contains(&o.chain) == toggle).collect()
            }
            None => Vec::new(),
        };
        let display = &doc.settings().display;
        ViewFrame {
            editor,
            doc,
            preview,
            drawing,
            hide_original,
            depth: editor.context.len(),
            open,
            active: editor.context.iter().copied().chain(editor.open_part).collect(),
            source_open,
            swapping,
            recipe,
            selecting,
            toggle,
            dropped,
            hide_rest_of_model: display.hide_rest_of_model,
            hide_rest_of_part: display.hide_rest_of_part,
            opened_source: editor.generator_edit.as_ref().map(|e| e.source.clone()),
            show_hidden: display.show_hidden,
            hidden_deep: preview.hides_deep.iter().map(|p| p.chain().collect()).collect(),
            erasing: preview.erasing.iter().copied().collect(),
            erasing_deep: preview.erasing_paths.iter().map(|p| p.chain().collect()).collect(),
            index: std::cell::OnceCell::new(),
        }
    }

    /// How what is selected is marked: as measured while the tool measures it.
    fn selected_mark(&self) -> Mark {
        self.preview.measures_selection.unwrap_or(Mark::Selected)
    }

    /// How what the tool hovers is marked: in the ink of what it measures.
    fn hover_mark(&self) -> Mark {
        if self.preview.measures_selection == Some(Mark::MeasuredFaces) { Mark::HoverFaces } else { Mark::Hover }
    }

    /// Of [`SelectionDrawing`]'s `len` marks or boxes (`range` an owner's), those kept: all but
    /// the dropped's.
    fn kept(&self, len: usize, range: fn(&SelectionOwner) -> std::ops::Range<usize>) -> Vec<bool> {
        let mut keep = vec![true; len];
        self.dropped.iter().for_each(|o| keep[range(o)].fill(false));
        keep
    }

    /// The occurrence `p` stretched or moved by the tool's preview: the mesh it is drawn from
    /// and where.
    fn swap(&self, p: &crate::scene::Placement) -> Option<(Id, DAffine3)> {
        if !self.swapping {
            return None;
        }
        self.editor.stretch_swaps.get(&p.entity_path()).copied()
    }

    /// Is `p` outside what is edited: the generator open (all but its source, docs/decisions/0078),
    /// the part open, else the context?
    fn outside(&self, p: &crate::scene::Placement) -> bool {
        match (&self.opened_source, &self.open) {
            (Some(s), _) => p.entity_path() != *s,
            (None, Some(o)) => p.entity_path() != *o,
            (None, None) => !p.path.starts_with(&self.editor.context),
        }
    }

    /// Is `p` the part's shape around a composition open? Not drawn, the bodies of the levels
    /// above drawn faded instead (docs/model/bodies.md#edit-levels) — it holds the
    /// composition's result, which would show over its bodies.
    fn around_composition(&self, p: &crate::scene::Placement) -> bool {
        self.open.as_ref().is_some_and(|o| !o.composition.is_empty() && p.entity_path() == o.part_path())
    }

    /// Is `p`, hidden, shown by the tool? A tool may show some hidden and hide some shown (a
    /// generator edited, its source).
    fn shown_now(&self, p: &crate::scene::Placement) -> bool {
        !self.preview.shows.is_empty() && self.preview.shows.contains(&p.entity_path())
    }

    /// Is `p` hidden by the tool?
    fn hidden_now(&self, p: &crate::scene::Placement) -> bool {
        let preview = self.preview;
        if p.stand_in { preview.hide_stand_in } else { !preview.hides.is_empty() && preview.hides.contains(&p.entity_path()) }
    }

    /// Is `p` left out of the drawing?
    fn hidden(&self, p: &crate::scene::Placement) -> bool {
        let (context, depth, selected) = (&self.editor.context, self.depth, &self.drawing.set);
        (self.hide_rest_of_model && self.outside(p))
            || (p.hidden && !self.show_hidden && !self.shown_now(p))
            || self.hidden_now(p)
            || under_any(&self.hidden_deep, &p.path, 0)
            || (self.hide_original && p.path.starts_with(context) && p.path.get(depth).is_some_and(|id| selected.contains(id)))
            || (self.hide_original && under_any(&self.drawing.deep, &p.path, depth))
            || (self.recipe.is_some() && self.open.as_ref().is_some_and(|o| p.entity_path() == *o))
            || ((self.recipe.is_some() || self.source_open) && self.around_composition(p))
    }

    /// Would the eraser take `p`?
    fn erased(&self, p: &crate::scene::Placement) -> bool {
        (!self.erasing.is_empty()
            && self.open.is_none()
            && p.path.starts_with(&self.editor.context)
            && p.path.get(self.depth).is_some_and(|id| self.erasing.contains(id)))
            || under_any(&self.erasing_deep, &p.path, self.depth)
    }

    /// The open part's machining `id` while its machinings show: its mesh, where it is drawn,
    /// whether see-through.
    fn tool_at(&self, id: Id) -> Option<(Id, DAffine3, bool)> {
        let r = self.recipe?;
        let t = self.doc.resolve_container(self.open.as_ref()?).ok()?.2;
        r.body(id).map(|tool| (tool.key, t * tool.placement, self.editor.xray() || r.is_ghost(id)))
    }

    /// Marks `m` in `out`, moved by `extra`, the solids under the occurrence `id` of the context
    /// `ctx`: while an open part's machinings show, the selection and hover are its machinings,
    /// `id` one of them.
    fn mark(&self, out: &mut Vec<ViewHighlight>, ctx: &[Id], id: Id, m: Mark, extra: DAffine3) {
        if self.recipe.is_some() {
            if let Some((key, t, ghost)) = self.tool_at(id) {
                out.push(ViewHighlight {
                    definition: key,
                    solid: key,
                    transform: extra * t,
                    mark: m,
                    material: Seen::NONE,
                    ghost,
                    face: None,
                });
            }
            return;
        }
        let under = if ctx == self.editor.context.as_slice() {
            self.index.get_or_init(|| ContextIndex::new(self.doc, &self.editor.context)).as_ref().map(|i| i.solids_under(id))
        } else {
            ContextIndex::new(self.doc, ctx).map(|i| i.solids_under(id))
        };
        for u in under.into_iter().flatten() {
            out.push(ViewHighlight {
                definition: u.part,
                solid: u.part,
                transform: extra * u.transform,
                mark: m,
                material: u.material,
                ghost: self.editor.xray(),
                face: None,
            });
        }
    }
}

/// Around a composition open: the bodies of the levels above in the recipe `r`, faded ghosts
/// in their sign's hue, each where it is (`t`, the part's place;
/// docs/model/bodies.md#edit-levels).
fn push_around_bodies(r: &crate::scene::RecipeMeshes, t: DAffine3, v: &mut View) {
    let part_to_world = t * r.within.inverse();
    for a in &r.around {
        let look = match a.sign {
            skraft_model::Sign::Positive => Look::Blank,
            skraft_model::Sign::Negative => Look::Tool,
            skraft_model::Sign::Intersect => Look::Intersect,
        };
        let transform = part_to_world * a.placement;
        let p = ViewPlacement { transform, faded: true, material: Seen::NONE, look, ghost: true, faint_edges: false, over: false };
        v.batches.push((a.key, vec![p]));
    }
}

/// The selection where a move or a copy tool would put it, marked as its ghost: the selection
/// alone moves, not the other occurrences of its bodies (`Related`).
fn mark_ghosts(f: &ViewFrame<'_>, v: &mut View) {
    for g in f.preview.ghost.iter().chain(&f.preview.copies) {
        let selection = f.drawing.marks.iter().filter(|h| h.mark == Mark::Selected);
        v.highlights.extend(selection.map(|h| ViewHighlight { transform: *g * h.transform, mark: Mark::Ghost, ..*h }));
    }
}

/// What is drawn stretched or moved (`moved`, from [`Editor::view`]'s placements) is marked so:
/// the selection's mark would draw it as it was.
fn follow_moved(moved: &[(Id, DAffine3, Id, DAffine3)], v: &mut View) {
    for h in v.highlights.iter_mut() {
        if let Some((_, _, key, t)) = moved.iter().find(|(def, at, _, _)| *def == h.definition && at.abs_diff_eq(h.transform, 1e-9)) {
            (h.definition, h.solid, h.transform) = (*key, *key, *t);
        }
    }
}

/// The opacity of the axes' negative halves.
const AXIS_NEGATIVE_ALPHA: f32 = 0.35;

/// Placements by the mesh they draw.
type Batches = Vec<(Id, Vec<ViewPlacement>)>;

/// Adds `p` to the batch of `key` in `batches`, or to a new one.
fn push_to(batches: &mut Batches, key: Id, p: ViewPlacement) {
    match batches.iter_mut().find(|(k, _)| *k == key) {
        Some((_, ps)) => ps.push(p),
        None => batches.push((key, vec![p])),
    }
}

/// The edges `edges` (in their solid's axes) placed by `t`, with the drawer's pen.
fn draw_edges(d: &mut Drawer<'_>, edges: &[skraft_model::kernel::SnapEdge], t: &DAffine3) {
    use skraft_model::kernel::SnapCurve;
    for e in edges {
        match &e.curve {
            SnapCurve::Segment { a, b } => {
                d.line(t.transform_point3(*a), t.transform_point3(*b));
            }
            SnapCurve::Arc { center, x, y, radius, sweep } => {
                let (x, y) = (t.transform_vector3(*x), t.transform_vector3(*y));
                d.arc(t.transform_point3(*center), x.cross(y), x * *radius, *sweep, std::f64::consts::TAU / 96.0);
            }
            SnapCurve::Polyline { points, .. } => {
                d.curve(&points.iter().map(|p| t.transform_point3(*p)).collect::<Vec<_>>(), false);
            }
        }
    }
}

/// The profile of a profiled body placed by `place` (the body's axes to the world's), with
/// `outline`: an extrusion's outline on the plane it was drawn on; a turned body's half
/// profile in its XZ plane, then its axis along it with `axis` (docs/model/bodies.md).
fn draw_profile(d: &mut Drawer<'_>, profile: &skraft_model::BodyProfile, place: &DAffine3, outline: Pen, axis: Pen) {
    let shape = profile.outline();
    let at = |q: glam::DVec2| match profile.plane() {
        Some(z) => place.transform_point3(q.extend(z)),
        None => place.transform_point3(DVec3::new(q.x, 0.0, q.y)),
    };
    let pts = d.outline_points(&shape, at);
    d.pen(outline).curve(&pts, true);
    if profile.is_turned()
        && let Some((lo, hi)) = skraft_model::kernel::profile::bounds(&shape)
    {
        let over = (hi.y - lo.y) * 0.1;
        let (a, b) = (place.transform_point3(DVec3::Z * (lo.y - over)), place.transform_point3(DVec3::Z * (hi.y + over)));
        d.pen(axis).line(a, b);
    }
}

/// The sign of the composition `open` leads into, in the level above it; the part's own:
/// positive.
fn open_sign(doc: &skraft_model::Document, open: &EntityPath) -> skraft_model::Sign {
    let Some((&last, above)) = open.composition.split_last() else { return skraft_model::Sign::Positive };
    let parent = open.part_path().in_composition(above.to_vec());
    doc.resolve_container(&parent).ok().and_then(|(_, p, _)| p.child(last).map(|b| b.sign)).unwrap_or(skraft_model::Sign::Positive)
}
