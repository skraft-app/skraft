//! Paneling (« Panneauter », docs/tools/paneling.md): faces of a part lined with panels of a
//! thickness, after OpenCutList's `SmartReshapePanelingActionHandler`, its states, picking,
//! previews and keys. What it makes is a generator (docs/decisions/0078-generators-parts-made-from-a-source.md):
//! the panels follow their source, its faces picked, their order and their joints.
//!
//! - **The part**: the selection, else a click on a part (the picker).
//! - **The faces**: a dot on each planar face; a press dragged over dots takes them, or lets
//!   them go when the first was taken (a click is a drag over one dot); the order taken is the
//!   panels' order. The copy modifier takes every face of the same shape. An edge between two
//!   faces taken, hovered, switches its joint at a click; Shift over a dot, the edges between
//!   that face and the faces taken. The panels shown are computed here, as the kernel will.
//!   Enter (or ✓) makes them; in the generator open, the changes are pending until it is left.

use std::sync::Arc;

use glam::{DAffine3, DVec2, DVec3};
use skraft_i18n::t;
use skraft_kernel::Solid;
use skraft_kernel::names::{EdgeName, FaceTag};
use skraft_kernel::paneling::{Joint, Panel, PanelMesh, SourceError, panels};
use skraft_model::{EntityPath, GeneratorKind, Operation, Paneling, own_names, source_face_tags};

use super::kit::face_dots;
use super::kit::generator::picked;
use super::kit::pick::Picker;
use super::{
    Command, Cursor, Cx, Key, OptionChoice, OptionValue, Preview, Steps, Tool, ToolInput, ToolKind, ToolOption, alt_key, copy_key,
};
use crate::draw::{Brush, Pen};
use crate::vcb::{Vcb, VcbKind, VcbValue};

/// The options (saved, OCL's defaults): the thickness, the direction, the joint, the reuse of
/// equal panels and their mirrored placing.
pub(super) const THICKNESS: &str = "thickness";
const DIRECTION: &str = "paneling_direction";
const INWARD: &str = "inward";
const OUTWARD: &str = "outward";
const JOINT: &str = "paneling_joint";
const FLAT: &str = "flat";
const MITRE: &str = "miter";
const REUSE: &str = "reuse";
const MIRRORED: &str = "mirrored";

/// OCL's default thickness (mm).
const DEFAULT_THICKNESS: f64 = 18.0;
/// How near an edge is hovered (pixels); the dots' sizes are the kit's (`face_dots`).
const EDGE_PX: f64 = 8.0;
/// OCL's colours: a dot off, taken, under the cursor; the panels.
const GREY: [f32; 4] = [0.45, 0.45, 0.45, 1.0];
const MAGENTA: [f32; 4] = [1.0, 0.0, 1.0, 1.0];
const MAGENTA_DARK: [f32; 4] = [0.6, 0.0, 0.6, 1.0];
/// A dot whose panel the kernel cannot make, under the cursor or not, and its face: an
/// error's red, as pure as the magenta of a dot taken.
const RED: [f32; 4] = [1.0, 0.0, 0.0, 1.0];
const RED_DARK: [f32; 4] = [0.6, 0.0, 0.0, 1.0];
const RED_FILL: [f32; 4] = [1.0, 0.0, 0.0, 0.35];
const HOVER_FILL: [f32; 4] = [1.0, 0.0, 1.0, 0.25];
const PANEL_FILL: [f32; 4] = [0.93, 0.82, 0.62, 0.6];
const PANEL_EDGE: [f32; 4] = [0.2, 0.15, 0.1, 1.0];
const SOURCE_EDGE: [f32; 4] = [0.1, 0.1, 0.1, 1.0];
const WHITE: [f32; 4] = [1.0, 1.0, 1.0, 1.0];
/// The ring turning round a dot whose panel the kernel computes: its radius (a share of the
/// dot's).
const SPIN_RADIUS: f64 = 1.4;

/// The part lined, as the tool reads it.
#[derive(Clone)]
struct Source {
    path: EntityPath,
    to_world: DAffine3,
    /// Its shape, the mesh read when it was this one.
    shape: Arc<Solid>,
    mesh: PanelMesh,
    /// Each mesh face's names, as the generator names the source's faces.
    tags: Vec<Vec<FaceTag>>,
    /// Each mesh face's name of its own, which the paneling takes it by: none when the part
    /// does not tell it from another face (`skraft_model::own_names`), never taken.
    own: Vec<Option<FaceTag>>,
    /// Each face's dot (its centroid, in the part's axes): none for a facet of a curved face.
    dots: Vec<Option<DVec3>>,
    /// Each face's outward unit normal (the part's axes): its dot lies in its plane.
    normals: Vec<DVec3>,
    /// Its edges, drawn as its wireframe: between faces of two of its faces (not a curved
    /// face's facets apart).
    edges: Vec<(DVec3, DVec3)>,
    /// Its faces' names as the kernel reads them: its panels along an arc made there for the
    /// preview (docs/decisions/0079-paneling-exact-curved-edges.md).
    names: skraft_kernel::SlabNames,
}

/// The part the tool lines now: its path, where it lies, its shape, and the part whose faces
/// name it — in the generator open, its source, where it stands (never the part made it stands
/// for, nor what the scene shows there yet).
fn current<'c>(picker: &Picker, cx: &'c Cx<'_>) -> Option<(EntityPath, DAffine3, Arc<Solid>, &'c skraft_model::Part)> {
    if let Some(e) = cx.generator_edit {
        let source = cx.doc.source_of(e.generator)?;
        return Some((e.source.clone(), e.source_world, source.shape().clone(), source));
    }
    let s = picked(picker, cx).into_iter().next()?;
    let o = cx.doc.resolve(&s.path).ok()?;
    let shape = cx.placed_shape(&s.path.occurrences, o)?.clone();
    Some((s.path, s.to_world, shape, cx.doc.part(o.component).ok()?))
}

impl Source {
    /// The part `cx`'s pick holds first (one source: OCL's one solid), read.
    fn of(picker: &Picker, cx: &Cx<'_>) -> Option<Source> {
        let (path, to_world, shape, part) = current(picker, cx)?;
        // Named as the generator will name them.
        let by_record = source_face_tags(part);
        let own_by_record = own_names(&by_record);
        let (mesh, records) = match PanelMesh::from_record(shape.record()) {
            Ok(m) => m,
            Err(SourceError::Curved(_) | SourceError::CurvedEdge(_)) => {
                // In the generator open, the source's own mesh, once it stands there: the part
                // made it is opened on is drawn there until then.
                let drawn = match cx.generator_edit {
                    Some(_) => {
                        let chain: Vec<_> = path.chain().collect();
                        if !cx.scene.stand_in_at(&chain).is_some_and(|s| Arc::ptr_eq(s, &shape)) {
                            return None;
                        }
                        cx.scene.stand_in_part_at(&path)?.1
                    }
                    None => cx.scene.part_at(&path)?.1,
                };
                PanelMesh::from_faceted(shape.record(), &drawn.mesh).ok()?
            }
            Err(_) => return None,
        };
        let tags = records.iter().map(|&r| by_record.get(r as usize).cloned().unwrap_or_default()).collect();
        let own = records.iter().map(|&r| own_by_record.get(r as usize).cloned().flatten()).collect();
        let dots = (0..mesh.faces.len()).map(|f| (!mesh.is_facet(f)).then(|| centroid(&mesh, f))).collect();
        let normals = (0..mesh.faces.len()).map(|f| ring_normal(&mesh, f)).collect();
        // Each mesh edge with the faces along it: drawn between two faces of the solid.
        let mut along: std::collections::HashMap<(usize, usize), Vec<usize>> = std::collections::HashMap::new();
        for f in 0..mesh.faces.len() {
            for e in mesh.ring_edges(f) {
                along.entry(e).or_default().push(f);
            }
        }
        let edges = along
            .iter()
            .filter(|(_, fs)| fs.len() < 2 || fs.iter().any(|g| records[*g] != records[fs[0]]))
            .map(|((a, b), _)| (mesh.points[*a], mesh.points[*b]))
            .collect();
        let names = skraft_model::slab_names(part, false);
        Some(Source { path, to_world, shape, mesh, tags, own, dots, normals, edges, names })
    }

    fn ring(&self, f: usize) -> Vec<DVec3> {
        self.mesh.faces[f].iter().map(|&i| self.mesh.points[i]).collect()
    }

    fn name(&self, f: usize) -> Option<FaceTag> {
        self.own[f].clone()
    }

    /// Has face `f` a name of its own, to be taken by?
    fn has_name(&self, f: usize) -> bool {
        self.own[f].is_some()
    }

    /// The face named `tag`, never a facet.
    fn face(&self, tag: &FaceTag) -> Option<usize> {
        (0..self.tags.len()).find(|&f| self.dots[f].is_some() && self.tags[f].contains(tag))
    }

    /// The edge between faces `a` and `b`, named.
    fn edge_name(&self, a: usize, b: usize) -> Option<EdgeName> {
        Some(EdgeName::new(self.name(a)?, self.name(b)?))
    }

    /// The faces of the same shape as `f`, mirrored too (OCL's `_find_matching_face_manipulators`):
    /// the same corners, sides and area, whatever their order.
    fn alike(&self, f: usize) -> Vec<usize> {
        let sign = |g: usize| {
            let ring = self.ring(g);
            let n = ring.len();
            let mut sides: Vec<f64> = (0..n).map(|i| ring[i].distance(ring[(i + 1) % n])).collect();
            sides.sort_by(f64::total_cmp);
            (n, sides, area(&ring))
        };
        let (n, sides, a) = sign(f);
        (0..self.mesh.faces.len())
            .filter(|&g| self.dots[g].is_some())
            .filter(|&g| {
                let (m, s, b) = sign(g);
                m == n && (a - b).abs() < 1e-3 * a.max(1.0) && s.iter().zip(&sides).all(|(x, y)| (x - y).abs() < 1e-3)
            })
            .collect()
    }
}

fn area(ring: &[DVec3]) -> f64 {
    let n = ring.len();
    (0..n).map(|i| ring[i].cross(ring[(i + 1) % n])).sum::<DVec3>().length() / 2.0
}

/// The outward unit normal of face `f` of `mesh`.
fn ring_normal(mesh: &PanelMesh, f: usize) -> DVec3 {
    let ring = &mesh.faces[f];
    (0..ring.len()).map(|i| mesh.points[ring[i]].cross(mesh.points[ring[(i + 1) % ring.len()]])).sum::<DVec3>().normalize_or_zero()
}

/// The area centroid of face `f` of `mesh`.
fn centroid(mesh: &PanelMesh, f: usize) -> DVec3 {
    let ring: Vec<DVec3> = mesh.faces[f].iter().map(|&i| mesh.points[i]).collect();
    let normal = (0..ring.len()).map(|i| ring[i].cross(ring[(i + 1) % ring.len()])).sum::<DVec3>();
    let (mut sum, mut total) = (DVec3::ZERO, 0.0);
    for k in 1..ring.len().saturating_sub(1) {
        let a = (ring[k] - ring[0]).cross(ring[k + 1] - ring[0]).dot(normal.normalize_or_zero()) / 2.0;
        sum += (ring[0] + ring[k] + ring[k + 1]) / 3.0 * a;
        total += a;
    }
    if total.abs() > 1e-9 { sum / total } else { ring.iter().copied().sum::<DVec3>() / ring.len().max(1) as f64 }
}

/// The paneling's parameters but its faces and the edges switched (theirs are the source's).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Params {
    thickness: f64,
    outward: bool,
    joint: Joint,
    reuse: bool,
    mirrored: bool,
}

impl Default for Params {
    fn default() -> Self {
        Params { thickness: 0.0, outward: false, joint: Joint::Flat, reuse: false, mirrored: false }
    }
}

/// A drag over the dots: taking them or letting them go, those of their shape with them (the
/// copy modifier), from where it last was.
#[derive(Clone, Copy)]
struct Drag {
    taking: bool,
    alike: bool,
    from: DVec2,
}

#[derive(Clone)]
pub struct PanelingTool {
    picker: Picker,
    source: Option<Source>,
    /// The faces taken, in the panels' order.
    faces: Vec<usize>,
    /// The edges whose joint is not the option's, by name.
    joints: Vec<(EdgeName, Joint)>,
    /// The parameters now: the saved options, or the generator open's.
    params: Params,
    /// The dot under the cursor, the edges it would switch.
    hover: Option<usize>,
    hover_edges: Vec<(usize, usize)>,
    drag: Option<Drag>,
    /// The panels as they will be made.
    made: Vec<Panel>,
    /// Started in a generator open: its kind read on each input.
    editing: bool,
}

impl Default for PanelingTool {
    fn default() -> Self {
        PanelingTool {
            // Parts alone: a module selected is not taken (it has no faces to line).
            picker: Picker::keeping(parts_here),
            source: None,
            faces: Vec::new(),
            joints: Vec::new(),
            params: Params::default(),
            hover: None,
            hover_edges: Vec::new(),
            drag: None,
            made: Vec::new(),
            editing: false,
        }
    }
}

/// The occurrences of the active context among `ids` that place a part (« Panneauter » takes
/// parts alone, [`super::Tool::parts_only`]).
fn parts_here(cx: &Cx<'_>, ids: Vec<skraft_model::Id>) -> Vec<skraft_model::Id> {
    let Ok(m) = cx.doc.module(cx.context_def) else { return Vec::new() };
    ids.into_iter().filter(|id| m.child(*id).is_some_and(|o| cx.doc.part(o.component).is_ok())).collect()
}

impl PanelingTool {
    /// The options read: saved, else OCL's defaults.
    fn read_options(&mut self, cx: &Cx<'_>) {
        let toggle = |key: &str| match cx.options.get(key) {
            Some(OptionValue::Toggle(b)) => *b,
            _ => true,
        };
        self.params = Params {
            thickness: Some(cx.length(THICKNESS)).filter(|t| *t > 0.0).unwrap_or(DEFAULT_THICKNESS),
            outward: cx.choice(DIRECTION) == Some(OUTWARD),
            joint: if cx.choice(JOINT) == Some(MITRE) { Joint::Mitre } else { Joint::Flat },
            reuse: toggle(REUSE),
            mirrored: toggle(MIRRORED),
        };
    }

    /// The source read again when its shape is another (the part edited, the generator open's
    /// pending source): the faces kept by their names.
    fn refresh(&mut self, cx: &Cx<'_>) {
        let names: Vec<FaceTag> = match &self.source {
            Some(s) => self.faces.iter().filter_map(|&f| s.name(f)).collect(),
            None => Vec::new(),
        };
        let same = self.source.as_ref().is_some_and(|s| {
            current(&self.picker, cx)
                .is_some_and(|(path, to_world, shape, _)| path == s.path && to_world == s.to_world && Arc::ptr_eq(&shape, &s.shape))
        });
        if same {
            return;
        }
        // The generator open read once its source stands there (meshed): its faces then.
        if self.source.is_none() && cx.generator_edit.is_some() {
            self.read_open(cx);
            return;
        }
        self.source = Source::of(&self.picker, cx);
        // Another part taken: the saved options read for it (the part taken by a click is known
        // only at the next input, after the selection the click made).
        if self.source.is_some() && cx.generator_edit.is_none() {
            self.read_options(cx);
        }
        self.faces = match &self.source {
            Some(s) => names.iter().filter_map(|n| s.face(n)).collect(),
            None => Vec::new(),
        };
        self.compute();
    }

    /// The generator open's paneling read into the tool: its faces, joints and parameters.
    fn read_open(&mut self, cx: &Cx<'_>) {
        let Some(GeneratorKind::Paneling(p)) = cx.generator_edit.map(|e| &e.kind) else { return };
        self.source = Source::of(&self.picker, cx);
        let Some(s) = &self.source else { return };
        self.faces = p.faces.iter().filter_map(|t| s.face(t)).collect();
        self.joints = p.joints.clone();
        self.params = Params { thickness: p.thickness, outward: p.outward, joint: p.joint, reuse: p.reuse, mirrored: p.mirrored };
        self.compute();
    }

    /// The paneling as the model keeps it.
    fn paneling(&self) -> Option<Paneling> {
        let s = self.source.as_ref()?;
        let faces: Vec<FaceTag> = self.faces.iter().filter_map(|&f| s.name(f)).collect();
        let Params { thickness, outward, joint, reuse, mirrored } = self.params;
        Some(Paneling { faces, thickness, outward, joint, joints: self.joints.clone(), reuse, mirrored })
    }

    /// The panels made again, as the kernel will (docs/tools/paneling.md).
    fn compute(&mut self) {
        self.made = match (&self.source, self.paneling()) {
            // Every panel, as the model's task asks for one: its key only picks the panel built.
            (Some(s), Some(p)) if !p.faces.is_empty() => {
                let task = p.task(p.faces[0].clone(), Vec::new());
                panels(&s.mesh, &s.mesh.paneling(&s.tags, &task))
            }
            _ => Vec::new(),
        };
    }

    /// A change in the generator open: pending, applied once it is left validated.
    fn changed(&mut self, cx: &Cx<'_>) -> Vec<Command> {
        self.compute();
        if cx.generator_edit.is_some()
            && let Some(p) = self.paneling().filter(|p| !p.faces.is_empty())
        {
            return vec![Command::PendGenerator(GeneratorKind::Paneling(p))];
        }
        Vec::new()
    }

    fn screen(&self, cx: &Cx<'_>, local: DVec3) -> Option<DVec2> {
        let s = self.source.as_ref()?;
        cx.camera.project(s.to_world.transform_point3(local), cx.size)
    }

    /// The dot under `px`, the nearest to its centre: a disc in its face's plane, drawn over
    /// everything, where the cursor's ray crosses that plane.
    fn dot_at(&self, cx: &Cx<'_>, px: DVec2) -> Option<usize> {
        let s = self.source.as_ref()?;
        let at = |f: usize| {
            let n = s.to_world.transform_vector3(s.normals[f]).normalize_or_zero();
            Some((s.to_world.transform_point3(s.dots[f]?), n))
        };
        face_dots::dot_at(cx, s.dots.len(), at, px)
    }

    /// The edges of faces taken under `px` (with no dot there): each by its two faces.
    fn edge_at(&self, cx: &Cx<'_>, px: DVec2) -> Option<(usize, usize)> {
        let s = self.source.as_ref()?;
        let mut best: Option<((usize, usize), f64)> = None;
        for (i, &a) in self.faces.iter().enumerate() {
            for &b in &self.faces[i + 1..] {
                for (u, v) in s.mesh.edges_between(a, b) {
                    let (Some(pu), Some(pv)) = (self.screen(cx, s.mesh.points[u]), self.screen(cx, s.mesh.points[v])) else { continue };
                    let d = crate::segment::nearest(px, pu, pv).1;
                    if d <= EDGE_PX && best.is_none_or(|(_, e)| d < e) {
                        best = Some(((a, b), d));
                    }
                }
            }
        }
        best.map(|(e, _)| e)
    }

    /// The edges between face `f` and the faces taken (Shift over its dot).
    fn edges_of(&self, f: usize) -> Vec<(usize, usize)> {
        let Some(s) = &self.source else { return Vec::new() };
        self.faces.iter().filter(|&&g| g != f && s.mesh.edge_between(f, g).is_some()).map(|&g| (f, g)).collect()
    }

    /// The joint switched on the edges `edges`, each back to the option's when it was not.
    fn switch(&mut self, edges: &[(usize, usize)]) {
        let Some(s) = self.source.clone() else { return };
        for &(a, b) in edges {
            let Some(name) = s.edge_name(a, b) else { continue };
            if let Some(i) = self.joints.iter().position(|(n, _)| *n == name) {
                self.joints.remove(i);
            } else {
                let other = if self.params.joint == Joint::Flat { Joint::Mitre } else { Joint::Flat };
                self.joints.push((name, other));
            }
        }
    }

    /// Face `f` (and, the copy modifier held, those of its shape) taken or let go.
    fn take(&mut self, f: usize, taking: bool, alike: bool) {
        let Some(s) = &self.source else { return };
        let faces = if alike { s.alike(f) } else { vec![f] };
        for g in faces.into_iter().filter(|&g| s.has_name(g)) {
            let has = self.faces.contains(&g);
            if taking && !has {
                self.faces.push(g);
            } else if !taking && has {
                self.faces.retain(|x| *x != g);
            }
        }
        // A joint switched only between faces taken (OCL's).
        let names: Vec<FaceTag> = self.faces.iter().filter_map(|&f| s.name(f)).collect();
        self.joints.retain(|(n, _)| n.faces.iter().all(|t| names.contains(t)));
    }

    /// The dots crossed from `from` to `to` (a drag's move).
    fn crossed(&self, cx: &Cx<'_>, from: DVec2, to: DVec2) -> Vec<usize> {
        let Some(s) = &self.source else { return Vec::new() };
        face_dots::crossed(cx, s.dots.len(), |f| Some(s.to_world.transform_point3(s.dots[f]?)), from, to)
    }

    /// The faces taken whose panels were detached, in the generator open: lined still for the
    /// others' joints, made no more (docs/model/generators.md#the-parts-made).
    fn detached(&self, cx: &Cx<'_>) -> Vec<usize> {
        let Some(s) = self.source.as_ref() else { return Vec::new() };
        let Some(g) = cx.generator_edit.and_then(|e| cx.doc.generator(e.generator)) else { return Vec::new() };
        self.faces
            .iter()
            .copied()
            .filter(|&f| s.name(f).is_some_and(|name| g.detached.contains(&skraft_model::OutputKey::Face(name))))
            .collect()
    }

    /// The faces taken whose panel the kernel failed to make in the preview, each with whether it
    /// would be too thin.
    fn failures(&self, cx: &Cx<'_>) -> Vec<(usize, bool)> {
        let (Some(s), Some(paneling)) = (self.source.as_ref(), self.paneling()) else { return Vec::new() };
        self.faces
            .iter()
            .copied()
            .filter_map(|f| {
                let task = paneling.task(s.name(f)?, Vec::new());
                cx.panels_failed.iter().find(|p| p.task == task).map(|p| (f, p.thin))
            })
            .collect()
    }

    /// The faces of [`PanelingTool::failures`].
    fn failed(&self, cx: &Cx<'_>) -> Vec<usize> {
        self.failures(cx).into_iter().map(|(f, _)| f).collect()
    }

    /// The operation making the panels: a generator on the part (in the generator open, its
    /// changes pending).
    fn operation(&self, cx: &Cx<'_>) -> Option<Operation> {
        let s = self.source.as_ref()?;
        let p = self.paneling().filter(|p| !p.faces.is_empty())?;
        super::kit::generator::operation(cx, vec![(s.path.clone(), GeneratorKind::Paneling(p))], Vec::new(), Vec::new())
    }

    fn input_faces(&mut self, input: &ToolInput, cx: &Cx<'_>) -> Vec<Command> {
        if let Some(px) = input_px(input) {
            self.hover = self.dot_at(cx, px);
            self.hover_edges = match self.hover {
                Some(f) if cx.shift_down => self.edges_of(f),
                Some(_) => Vec::new(),
                None => self.edge_at(cx, px).into_iter().collect(),
            };
        }
        match input {
            ToolInput::Click { px, mods } => {
                if let Some(f) = self.dot_at(cx, *px) {
                    if cx.shift_down {
                        let edges = self.edges_of(f);
                        self.switch(&edges);
                    } else {
                        if self.source.as_ref().is_some_and(|s| !s.has_name(f)) {
                            return vec![super::refuse(t!("tool.paneling.say.unnamed"))];
                        }
                        let taking = !self.faces.contains(&f);
                        self.take(f, taking, mods.copy || cx.copy_down);
                    }
                    return self.changed(cx);
                }
                if let Some(e) = self.edge_at(cx, *px) {
                    self.switch(&[e]);
                    return self.changed(cx);
                }
                // In the generator open, a click off its source leaves it, validated.
                if cx.generator_edit.is_some() {
                    let on_source = self.source.as_ref().is_some_and(|s| cx.scene.pick(&cx.ray(*px), |p| *p == s.path).is_some());
                    if !on_source {
                        if !self.failed(cx).is_empty() {
                            return vec![super::refuse(t!("tool.paneling.say.refused"))];
                        }
                        return vec![Command::LeaveGenerator(Some(*px))];
                    }
                }
                Vec::new()
            }
            ToolInput::DragStart { px, mods } => {
                let Some(f) = self.dot_at(cx, *px) else { return Vec::new() };
                let taking = !self.faces.contains(&f);
                let alike = mods.copy || cx.copy_down;
                self.take(f, taking, alike);
                self.drag = Some(Drag { taking, alike, from: *px });
                self.changed(cx)
            }
            ToolInput::Drag { px } => {
                let Some(d) = self.drag else { return Vec::new() };
                let before = self.faces.clone();
                for f in self.crossed(cx, d.from, *px) {
                    self.take(f, d.taking, d.alike);
                }
                self.drag = Some(Drag { from: *px, ..d });
                // No dot crossed: the same panels, not computed again at each move.
                if self.faces == before { Vec::new() } else { self.changed(cx) }
            }
            ToolInput::DragEnd { px, .. } => {
                if let Some(d) = self.drag.take() {
                    for f in self.crossed(cx, d.from, *px) {
                        self.take(f, d.taking, d.alike);
                    }
                }
                self.changed(cx)
            }
            ToolInput::Value(VcbValue::Lengths(l)) => {
                let Some(t) = self.thickness(l) else { return vec![super::refuse(t!("tool.paneling.say.thickness"))] };
                let mut out = self.changed(cx);
                if cx.generator_edit.is_none() {
                    out.push(Command::SetOption { key: THICKNESS, value: OptionValue::Length(t) });
                }
                out
            }
            ToolInput::Key { key: Key::Enter, .. } => {
                if !self.failed(cx).is_empty() {
                    return vec![super::refuse(t!("tool.paneling.say.refused"))];
                }
                if cx.generator_edit.is_some() {
                    return vec![Command::LeaveGenerator(None)];
                }
                let Some(op) = self.operation(cx) else { return vec![super::refuse(t!("tool.paneling.say.no_face"))] };
                // Started again, its parameters kept (a default tool's thickness is none).
                self.reset();
                vec![Command::Apply(op), Command::Select(Vec::new())]
            }
            _ => Vec::new(),
        }
    }
}

fn input_px(input: &ToolInput) -> Option<DVec2> {
    match input {
        ToolInput::Hover { px }
        | ToolInput::Click { px, .. }
        | ToolInput::DragStart { px, .. }
        | ToolInput::Drag { px }
        | ToolInput::DragEnd { px, .. } => Some(*px),
        _ => None,
    }
}

impl Tool for PanelingTool {
    fn kind(&self) -> ToolKind {
        ToolKind::Paneling
    }

    fn cursor(&self, cx: &Cx<'_>) -> Option<Cursor> {
        if self.picking_now(cx) {
            return Some(self.picker.cursor(cx, Cursor::Paneling));
        }
        Some(Cursor::Paneling)
    }

    fn input(&mut self, input: &ToolInput, cx: &Cx<'_>) -> Vec<Command> {
        self.input_now(input, cx)
    }

    fn preview(&self, cx: &Cx<'_>) -> Preview {
        self.preview_now(cx)
    }

    fn status(&self, _: &Cx<'_>) -> String {
        self.status_now()
    }

    /// The thickness, from the start: typed before a part is taken, the next one's.
    fn vcb(&self) -> Option<Vcb> {
        Some(Vcb::new(t!("tool.paneling.vcb"), VcbKind::Lengths(vec![self.params.thickness])))
    }

    /// Something to step back from (Esc): in the generator open, a drag only — its faces are
    /// what is edited, Esc then leaves it.
    fn busy(&self) -> bool {
        if self.editing { self.drag.is_some() } else { self.picker.busy() || !self.faces.is_empty() || self.drag.is_some() }
    }

    fn picks_first(&self) -> bool {
        true
    }

    fn picks_parts(&self) -> bool {
        true
    }

    fn parts_only(&self) -> bool {
        true
    }

    fn steps(&self) -> Option<Steps> {
        // OCL's: the solid, the faces; in the generator open, its faces only.
        if self.editing {
            return Some(Steps { count: 1, index: 0, text: t!("tool.paneling.step.faces"), names: Vec::new() });
        }
        let (index, text) = if self.source.is_none() { (0, t!("tool.paneling.step.pick")) } else { (1, t!("tool.paneling.step.faces")) };
        Some(Steps { count: 2, index, text, names: Vec::new() })
    }

    fn awaits_validation(&self) -> bool {
        !self.faces.is_empty()
    }

    fn options(&self, cx: &Cx<'_>) -> Vec<ToolOption> {
        let saved = cx.generator_edit.is_none();
        let choice = |key: &'static str, label: String, tip: String, value: &str, choices: Vec<OptionChoice>| ToolOption {
            key,
            label,
            tip,
            value: OptionValue::Choice(value.into()),
            choices,
            saved,
            icon: None,
            swatch: None,
        };
        // OCL's motifs (`SmartReshapeTool#get_action_option_btn_child`).
        let toggle = |key: &'static str, label: String, tip: String, on: bool, icon: &'static str| ToolOption {
            key,
            label,
            tip,
            value: OptionValue::Toggle(on),
            choices: Vec::new(),
            saved,
            icon: Some(icon),
            swatch: None,
        };
        let c = |value: &'static str, label: String, tip: String, icon: &'static str| OptionChoice { value, label, tip, icon: Some(icon) };
        let mut options = vec![
            ToolOption {
                key: THICKNESS,
                label: t!("tool.paneling.vcb"),
                tip: t!("tool.paneling.option.thickness_tip"),
                value: OptionValue::Length(self.params.thickness),
                choices: Vec::new(),
                saved,
                icon: None,
                swatch: None,
            },
            choice(
                DIRECTION,
                t!("tool.paneling.option.direction"),
                t!("tool.paneling.option.direction_tip"),
                if self.params.outward { OUTWARD } else { INWARD },
                vec![
                    c(INWARD, t!("tool.paneling.option.inward"), t!("tool.paneling.option.inward_tip"), "paneling_inward"),
                    c(OUTWARD, t!("tool.paneling.option.outward"), t!("tool.paneling.option.outward_tip"), "paneling_outward"),
                ],
            ),
            choice(
                JOINT,
                t!("tool.paneling.option.joint"),
                t!("tool.paneling.option.joint_tip"),
                if self.params.joint == Joint::Mitre { MITRE } else { FLAT },
                vec![
                    c(FLAT, t!("tool.paneling.option.flat"), t!("tool.paneling.option.flat_tip"), "joint_flat"),
                    c(MITRE, t!("tool.paneling.option.miter"), t!("tool.paneling.option.miter_tip"), "joint_miter"),
                ],
            ),
            toggle(REUSE, t!("tool.paneling.option.reuse"), t!("tool.paneling.option.reuse_tip"), self.params.reuse, "reuse_parts"),
            toggle(
                MIRRORED,
                t!("tool.paneling.option.mirrored"),
                t!("tool.paneling.option.mirrored_tip"),
                self.params.mirrored,
                "mirror_layout",
            ),
        ];
        let texts = super::kit::scope::ScopeTexts {
            label: t!("tool.boolean.option.scope"),
            tip: t!("tool.paneling.option.scope_tip", alt_key = alt_key()),
            all: t!("tool.boolean.option.all"),
            all_tip: t!("tool.paneling.option.all_tip"),
            this: t!("tool.boolean.option.this"),
            this_tip: t!("tool.paneling.option.this_tip"),
        };
        options.extend(super::kit::generator::scope_option(cx, texts));
        options
    }

    fn set_option(&mut self, key: &str, value: &OptionValue) {
        match (key, value) {
            (THICKNESS, OptionValue::Length(t)) if *t > 0.0 => self.params.thickness = *t,
            (DIRECTION, OptionValue::Choice(v)) => self.params.outward = v == OUTWARD,
            // Another joint: the edges switched go (OCL's).
            (JOINT, OptionValue::Choice(v)) => {
                self.params.joint = if v == MITRE { Joint::Mitre } else { Joint::Flat };
                self.joints.clear();
            }
            (REUSE, OptionValue::Toggle(b)) => self.params.reuse = *b,
            (MIRRORED, OptionValue::Toggle(b)) => self.params.mirrored = *b,
            _ => return,
        }
        self.compute();
    }

    /// An option changed in the generator open: its change pending at once.
    fn option_changed(&mut self, _key: &str, _value: &OptionValue, cx: &Cx<'_>) -> Vec<Command> {
        if cx.generator_edit.is_none() {
            return Vec::new();
        }
        self.refresh(cx);
        self.changed(cx)
    }

    fn started(&mut self, cx: &Cx<'_>) {
        self.read_options(cx);
        self.editing = cx.generator_edit.is_some();
        if self.editing {
            self.read_open(cx);
        } else if !self.picking_now(cx) {
            self.refresh(cx);
            self.compute();
        }
    }

    fn leave(&mut self) {
        self.hover = None;
        self.hover_edges.clear();
        self.picker.leave();
    }

    fn back(&mut self) {
        // In the generator open, the drag stopped, the faces it crossed kept as they are.
        if self.editing {
            self.drag = None;
            return;
        }
        if self.picker.back() {
            return;
        }
        self.reset();
    }

    fn reset(&mut self) {
        let editing = self.editing;
        let params = self.params;
        *self = PanelingTool { params, ..PanelingTool::default() };
        self.editing = editing;
        if !editing {
            self.picker.drop();
        }
    }
}

impl PanelingTool {
    /// The thickness typed `l` taken; none, refused, when not positive.
    fn thickness(&mut self, l: &[f64]) -> Option<f64> {
        let t = l.first().copied().filter(|t| *t > 0.0)?;
        self.params.thickness = t;
        Some(t)
    }

    /// Still picking the part, out of a generator open.
    fn picking_now(&self, cx: &Cx<'_>) -> bool {
        super::kit::generator::picking(&self.picker, cx)
    }
}

impl PanelingTool {
    fn input_now(&mut self, input: &ToolInput, cx: &Cx<'_>) -> Vec<Command> {
        // No part yet: the thickness of the panels the next one is lined with.
        if let (true, ToolInput::Value(VcbValue::Lengths(l))) = (self.picking_now(cx), input) {
            return match self.thickness(l) {
                Some(t) => vec![Command::SetOption { key: THICKNESS, value: OptionValue::Length(t) }],
                None => vec![super::refuse(t!("tool.paneling.say.thickness"))],
            };
        }
        if self.picking_now(cx) {
            let out = self.picker.input(input, cx).0;
            if !self.picking_now(cx) {
                self.read_options(cx);
                self.refresh(cx);
                self.compute();
            }
            return out;
        }
        if let Some(out) = super::kit::generator::switch_scope(input, cx) {
            return out;
        }
        self.refresh(cx);
        if self.source.is_none() {
            return vec![super::refuse(t!("tool.paneling.say.no_source"))];
        }
        self.input_faces(input, cx)
    }

    fn preview_now(&self, cx: &Cx<'_>) -> Preview {
        let mut p = Preview::default();
        // The part taken drawn its own way; in the generator open, its source shown, the parts
        // it made hidden.
        if !super::kit::generator::preview_start(&self.picker, cx, &mut p) {
            return p;
        }
        let Some(s) = &self.source else { return p };
        // The source in wireframe: its faces hidden (OCL's `_hide_drawings`), its edges drawn.
        p.hides.push(s.path.clone());
        p.hide_stand_in = cx.generator_edit.is_some();
        let draw = &mut cx.drawer(&mut p.drawing).with_frame(s.to_world);
        draw.pen(Pen::new(SOURCE_EDGE));
        draw.segments(s.edges.iter().copied());
        // The panels, as they will be made: along an arc, or cut past their neighbours, as the
        // kernel makes them, drawn once made (docs/decisions/0079-paneling-exact-curved-edges.md);
        // the others at once.
        let paneling = self.paneling();
        let task = |panel: &Panel| Some(paneling.as_ref()?.task(s.name(panel.face)?, Vec::new()));
        let mut tasks = Vec::new();
        // The faces whose panel the kernel makes still: their dots turn.
        let mut pending: Vec<usize> = Vec::new();
        // Each panel's triangles and lines.
        type Drawn = (Vec<DVec3>, Vec<(DVec3, DVec3)>);
        let mut made: Vec<Drawn> = Vec::new();
        // The faces whose panels were detached: not drawn, their dots hollow.
        let detached = self.detached(cx);
        for panel in &self.made {
            if detached.contains(&panel.face) {
                continue;
            }
            if panel.is_plain() {
                let tris: Vec<DVec3> = panel.triangles().into_iter().flatten().collect();
                let lines = panel.faces.iter().flat_map(|(f, _)| (0..f.len()).map(|i| (f[i], f[(i + 1) % f.len()]))).collect();
                made.push((tris, lines));
                continue;
            }
            let Some(t) = task(panel) else { continue };
            if let Some(k) = cx.panels.iter().find(|k| Arc::ptr_eq(&k.shape, &s.shape) && k.task == t) {
                let m = &k.mesh;
                let at = |p: &[f32; 3]| k.frame.transform_point3(m.point(p));
                let tris = m.indices.iter().map(|&i| at(&m.positions[i as usize])).collect();
                let lines = m.edges.iter().flat_map(|l| l.windows(2).map(|w| (at(&w[0]), at(&w[1]))).collect::<Vec<_>>()).collect();
                made.push((tris, lines));
            } else if !cx.panels_failed.iter().any(|f| f.task == t) {
                pending.push(panel.face);
            }
            tasks.push(t);
        }
        if !tasks.is_empty() {
            p.panels = Some(super::PanelsPreview { shape: s.shape.clone(), names: s.names.clone(), tasks });
        }
        draw.brush(Brush::new(PANEL_FILL));
        for (tris, _) in &made {
            draw.fill_triangles(tris);
        }
        // Their edges over them: the scene draws the tools' lines before their fills.
        draw.pen(Pen::new(PANEL_EDGE).over());
        for (_, lines) in &made {
            draw.segments(lines.iter().copied());
        }
        // The face under the cursor, shaded; with the copy modifier, every face of its shape,
        // which a click takes with it (OCL).
        let hovered: Vec<usize> = match self.hover {
            Some(f) if cx.copy_down && !cx.shift_down => s.alike(f),
            Some(f) => vec![f],
            None => Vec::new(),
        };
        // The faces whose panel the kernel cannot make, red.
        let failures = self.failures(cx);
        let failed: Vec<usize> = failures.iter().map(|(f, _)| *f).collect();
        draw.brush(Brush::new(RED_FILL).over());
        for &f in &failed {
            let tris: Vec<DVec3> = skraft_kernel::paneling::triangles(&s.ring(f)).into_iter().flatten().collect();
            draw.fill_triangles(&tris);
        }
        draw.brush(Brush::new(HOVER_FILL).over());
        for &f in &hovered {
            // Triangulated: a concave face (an L) is no fan from a corner.
            let tris: Vec<DVec3> = skraft_kernel::paneling::triangles(&s.ring(f)).into_iter().flatten().collect();
            draw.fill_triangles(&tris);
        }
        // The edges a click switches; those switched, dashed.
        draw.pen(Pen::new(MAGENTA).width(3.0).over());
        for &(a, b) in &self.hover_edges {
            for (u, v) in s.mesh.edges_between(a, b) {
                draw.line(s.mesh.points[u], s.mesh.points[v]);
            }
        }
        draw.pen(Pen::new(MAGENTA).dashed().over());
        for (name, _) in &self.joints {
            let (Some(a), Some(b)) = (s.face(&name.faces[0]), s.face(&name.faces[1])) else { continue };
            for (u, v) in s.mesh.edges_between(a, b) {
                draw.line(s.mesh.points[u], s.mesh.points[v]);
            }
        }
        // The dots, over everything: discs lying in their faces' planes (which face a dot is
        // reads at once), 25 px across where they are; red, the panel the kernel cannot make or
        // the face the part does not tell from another, a tip by the cursor saying so over it;
        // hollow, the panel detached, said over it too.
        if self.hover.is_some_and(|f| !s.has_name(f)) {
            p.tip = Some(t!("tool.paneling.say.unnamed"));
            p.tip_kind = super::TipKind::Error;
        } else if let Some((_, thin)) = failures.iter().find(|(f, _)| self.hover == Some(*f)) {
            p.tip = Some(if *thin { t!("tool.paneling.say.thin") } else { t!("tool.paneling.say.failed") });
            p.tip_kind = super::TipKind::Error;
        } else if self.hover.is_some_and(|f| detached.contains(&f)) {
            p.tip = Some(t!("tool.paneling.say.detached"));
        }
        // The farthest first: a nearer dot covers it.
        for f in face_dots::back_to_front(cx, s.dots.len(), |f| Some(s.to_world.transform_point3(s.dots[f]?))) {
            let Some(d) = &s.dots[f] else { continue };
            let taken = self.faces.contains(&f);
            let fill = match (failed.contains(&f) || !s.has_name(f), taken, hovered.contains(&f)) {
                (true, _, true) => RED_DARK,
                (true, _, false) => RED,
                (false, _, true) => MAGENTA_DARK,
                (false, true, false) => MAGENTA,
                (false, false, false) => GREY,
            };
            // OCL's: a ring of its colour, a white one, its colour within — white within, hollow
            // and crossed, its panel detached.
            let hollow = detached.contains(&f) && !failed.contains(&f);
            let inner = if hollow { WHITE } else { fill };
            let radius = face_dots::draw_dot(draw, *d, s.normals[f], fill, inner);
            // Hollow, a cross within: detached.
            if hollow {
                let n = s.normals[f];
                let u = n.any_orthonormal_vector();
                let v = n.cross(u);
                let r = radius * face_dots::RING_INNER * 0.6;
                draw.pen(Pen::new(fill).width(2.0).over());
                draw.segments([(*d - (u + v) * r, *d + (u + v) * r), (*d - (u - v) * r, *d + (u - v) * r)]);
            }
            // Its panel computed still: a third of a ring turning round it.
            if pending.contains(&f) {
                draw.pen(Pen::new(MAGENTA).width(3.0).over()).turning_arc(*d, s.normals[f], radius * SPIN_RADIUS, cx.now);
            }
        }
        p
    }

    fn status_now(&self) -> String {
        if self.source.is_none() {
            return self.picker.status(t!("tool.paneling.hint.pick"), t!("tool.paneling.hint.pick"));
        }
        if self.editing {
            t!("tool.paneling.hint.edit", copy_key = copy_key())
        } else {
            t!("tool.paneling.hint.faces", copy_key = copy_key(), alt_key = alt_key())
        }
    }
}
