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
use skraft_kernel::paneling::{Joint, Panel, PanelMesh, PanelTask, SourceError, panels};
use skraft_model::{EntityPath, GeneratorKind, Operation, Paneling, Scope, source_face_tags};

use super::cut_plane::{SCOPE, picked, scope};
use super::pick::Picker;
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
const ALL: &str = "all";
const THIS: &str = "this";

/// OCL's default thickness (mm).
const DEFAULT_THICKNESS: f64 = 18.0;
/// A dot's radius (OCL's 25 px across), how far from its centre it is hovered (a little more
/// than drawn: easier to hit), how near a drag passes to take a dot, how near an edge is
/// hovered (pixels).
const DOT: f32 = 12.5;
const DOT_PICK: f64 = 18.0;
const DRAG_PICK: f64 = 15.0;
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
/// A dot's white ring and its inside, as shares of its radius (OCL's look).
const RING_WHITE: f64 = 0.84;
const RING_INNER: f64 = 0.66;
const WHITE: [f32; 4] = [1.0, 1.0, 1.0, 1.0];
/// A dot's chords.
const DISC_SEGMENTS: usize = 32;
/// The ring turning round a dot whose panel the kernel computes: its radius (a share of the
/// dot's), its turns a second, its chords.
const SPIN_RADIUS: f64 = 1.4;
const SPIN_TURNS: f64 = 1.5;
const SPIN_SEGMENTS: usize = 12;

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
        let (mesh, records) = match PanelMesh::from_record(shape.record()) {
            Ok(m) => m,
            Err(SourceError::Curved(_) | SourceError::CurvedEdge(_)) => {
                // In the generator open, the source's own mesh, once it stands there: the part
                // made it is opened on is drawn there until then.
                let drawn = match cx.generator_edit {
                    Some(_) => {
                        let chain: Vec<_> = path.occurrences.iter().copied().chain([path.entity]).collect();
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
        Some(Source { path, to_world, shape, mesh, tags, dots, normals, edges, names })
    }

    fn ring(&self, f: usize) -> Vec<DVec3> {
        self.mesh.faces[f].iter().map(|&i| self.mesh.points[i]).collect()
    }

    fn name(&self, f: usize) -> Option<FaceTag> {
        self.tags[f].first().cloned()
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

/// The distance from `p` to the segment `a`–`b` (pixels).
fn to_segment(p: DVec2, a: DVec2, b: DVec2) -> f64 {
    let d = b - a;
    let t = if d.length_squared() > 0.0 { ((p - a).dot(d) / d.length_squared()).clamp(0.0, 1.0) } else { 0.0 };
    p.distance(a + d * t)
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
    thickness: f64,
    outward: bool,
    joint: Option<Joint>,
    reuse: bool,
    mirrored: bool,
    /// The dot under the cursor, the edges it would switch.
    hover: Option<usize>,
    hover_edges: Vec<(usize, usize)>,
    /// A drag over the dots: taking them (true) or letting them go, from where it last was.
    drag: Option<(bool, DVec2, bool)>,
    /// The panels as they will be made.
    made: Vec<Panel>,
    /// Started in a generator open: its kind read on each input.
    editing: bool,
    /// An option changed in the generator open: pending at the next input.
    pend: bool,
}

impl Default for PanelingTool {
    fn default() -> Self {
        PanelingTool {
            // Parts alone: a module selected is not taken (it has no faces to line).
            picker: Picker::keeping(parts_here),
            source: None,
            faces: Vec::new(),
            joints: Vec::new(),
            thickness: 0.0,
            outward: false,
            joint: None,
            reuse: false,
            mirrored: false,
            hover: None,
            hover_edges: Vec::new(),
            drag: None,
            made: Vec::new(),
            editing: false,
            pend: false,
        }
    }
}

/// The occurrences of the active context among `ids` that place a part (« Panneauter » takes
/// parts alone, [`super::Tool::parts_only`]).
fn parts_here(cx: &Cx<'_>, ids: Vec<skraft_model::Id>) -> Vec<skraft_model::Id> {
    let Ok(m) = cx.doc.module(cx.context_def) else { return Vec::new() };
    ids.into_iter().filter(|id| m.occurrence(*id).is_some_and(|o| cx.doc.part(o.component).is_ok())).collect()
}

impl PanelingTool {
    fn joint(&self) -> Joint {
        self.joint.unwrap_or(Joint::Flat)
    }

    /// The options read: saved, else OCL's defaults.
    fn read_options(&mut self, cx: &Cx<'_>) {
        let toggle = |key: &str| match cx.options.get(key) {
            Some(OptionValue::Toggle(b)) => *b,
            _ => true,
        };
        self.thickness = Some(cx.length(THICKNESS)).filter(|t| *t > 0.0).unwrap_or(DEFAULT_THICKNESS);
        self.outward = cx.choice(DIRECTION) == Some(OUTWARD);
        self.joint = Some(if cx.choice(JOINT) == Some(MITRE) { Joint::Mitre } else { Joint::Flat });
        self.reuse = toggle(REUSE);
        self.mirrored = toggle(MIRRORED);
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
        (self.thickness, self.outward, self.joint, self.reuse, self.mirrored) =
            (p.thickness, p.outward, Some(p.joint), p.reuse, p.mirrored);
        self.compute();
    }

    /// The paneling as the model keeps it.
    fn paneling(&self) -> Option<Paneling> {
        let s = self.source.as_ref()?;
        let faces: Vec<FaceTag> = self.faces.iter().filter_map(|&f| s.name(f)).collect();
        Some(Paneling {
            faces,
            thickness: self.thickness,
            outward: self.outward,
            joint: self.joint(),
            joints: self.joints.clone(),
            reuse: self.reuse,
            mirrored: self.mirrored,
        })
    }

    /// The panels made again, as the kernel will (docs/tools/paneling.md).
    fn compute(&mut self) {
        self.made = match (&self.source, self.paneling()) {
            (Some(s), Some(p)) if !self.faces.is_empty() => {
                let task = PanelTask {
                    faces: p.faces.clone(),
                    thickness: if p.outward { p.thickness } else { -p.thickness },
                    joint: p.joint,
                    joints: p.joints.clone(),
                    key: p.faces[0].clone(),
                    candidates: Vec::new(),
                    mirrored: p.mirrored,
                };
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
        let ray = cx.ray(px);
        (0..s.dots.len())
            .filter_map(|f| {
                let c = s.to_world.transform_point3(s.dots[f]?);
                let n = s.to_world.transform_vector3(s.normals[f]).normalize_or_zero();
                let across = ray.dir.dot(n);
                if across.abs() < 1e-6 {
                    return None;
                }
                let hit = ray.origin + ray.dir * ((c - ray.origin).dot(n) / across);
                let d = hit.distance(c) / (cx.camera.world_per_pixel(cx.size, c) * DOT_PICK);
                (d <= 1.0).then_some((f, d))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(f, _)| f)
    }

    /// The edges of faces taken under `px` (with no dot there): each by its two faces.
    fn edge_at(&self, cx: &Cx<'_>, px: DVec2) -> Option<(usize, usize)> {
        let s = self.source.as_ref()?;
        let mut best: Option<((usize, usize), f64)> = None;
        for (i, &a) in self.faces.iter().enumerate() {
            for &b in &self.faces[i + 1..] {
                for (u, v) in s.mesh.edges_between(a, b) {
                    let (Some(pu), Some(pv)) = (self.screen(cx, s.mesh.points[u]), self.screen(cx, s.mesh.points[v])) else { continue };
                    let d = to_segment(px, pu, pv);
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
                let other = if self.joint() == Joint::Flat { Joint::Mitre } else { Joint::Flat };
                self.joints.push((name, other));
            }
        }
    }

    /// Face `f` (and, the copy modifier held, those of its shape) taken or let go.
    fn take(&mut self, f: usize, taking: bool, alike: bool) {
        let Some(s) = &self.source else { return };
        let faces = if alike { s.alike(f) } else { vec![f] };
        for g in faces {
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
        (0..s.dots.len())
            .filter(|&f| s.dots[f].and_then(|d| self.screen(cx, d)).is_some_and(|p| to_segment(p, from, to) <= DRAG_PICK))
            .collect()
    }

    /// The operation making the panels: a generator on the part (in the generator open, its
    /// changes pending).
    /// The faces taken whose panel the kernel failed to make in the preview.
    fn failed(&self, cx: &Cx<'_>) -> Vec<usize> {
        let (Some(s), Some(paneling)) = (self.source.as_ref(), self.paneling()) else { return Vec::new() };
        self.faces
            .iter()
            .copied()
            .filter(|&f| s.name(f).is_some_and(|name| cx.panels_failed.contains(&paneling.task(name, Vec::new()))))
            .collect()
    }

    fn operation(&self, cx: &Cx<'_>) -> Option<Operation> {
        let s = self.source.as_ref()?;
        let p = self.paneling().filter(|p| !p.faces.is_empty())?;
        if let Some(e) = cx.generator_edit {
            return Some(Operation::SetGenerator { generator: e.generator, kind: GeneratorKind::Paneling(p) });
        }
        Some(Operation::Generate {
            targets: vec![(s.path.clone(), GeneratorKind::Paneling(p))],
            kept: Vec::new(),
            removed: Vec::new(),
            scope: scope(cx),
        })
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
                self.drag = Some((taking, *px, alike));
                self.changed(cx)
            }
            ToolInput::Drag { px } => {
                let Some((taking, from, alike)) = self.drag else { return Vec::new() };
                for f in self.crossed(cx, from, *px) {
                    self.take(f, taking, alike);
                }
                self.drag = Some((taking, *px, alike));
                self.changed(cx)
            }
            ToolInput::DragEnd { px, .. } => {
                if let Some((taking, from, alike)) = self.drag.take() {
                    for f in self.crossed(cx, from, *px) {
                        self.take(f, taking, alike);
                    }
                }
                self.changed(cx)
            }
            ToolInput::Value(VcbValue::Lengths(l)) => {
                let Some(t) = l.first().copied() else { return Vec::new() };
                if t <= 0.0 {
                    return vec![super::refuse(t!("tool.paneling.say.thickness"))];
                }
                self.thickness = t;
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
        // An option changed in the generator open (the bar's, which comes with no input of its
        // own): pending first, as any change there.
        let mut out = Vec::new();
        if std::mem::take(&mut self.pend) && cx.generator_edit.is_some() {
            self.refresh(cx);
            out = self.changed(cx);
        }
        out.extend(self.input_now(input, cx));
        out
    }

    fn preview(&self, cx: &Cx<'_>) -> Preview {
        self.preview_now(cx)
    }

    fn status(&self) -> String {
        self.status_now()
    }

    fn vcb(&self) -> Option<Vcb> {
        self.source.is_some().then(|| Vcb::new(t!("tool.paneling.vcb"), VcbKind::Lengths(vec![self.thickness])))
    }

    fn busy(&self) -> bool {
        self.picker.busy() || !self.faces.is_empty() || self.drag.is_some()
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
                value: OptionValue::Length(self.thickness),
                choices: Vec::new(),
                saved,
                icon: None,
                swatch: None,
            },
            choice(
                DIRECTION,
                t!("tool.paneling.option.direction"),
                t!("tool.paneling.option.direction_tip"),
                if self.outward { OUTWARD } else { INWARD },
                vec![
                    c(INWARD, t!("tool.paneling.option.inward"), t!("tool.paneling.option.inward_tip"), "paneling_inward"),
                    c(OUTWARD, t!("tool.paneling.option.outward"), t!("tool.paneling.option.outward_tip"), "paneling_outward"),
                ],
            ),
            choice(
                JOINT,
                t!("tool.paneling.option.joint"),
                t!("tool.paneling.option.joint_tip"),
                if self.joint() == Joint::Mitre { MITRE } else { FLAT },
                vec![
                    c(FLAT, t!("tool.paneling.option.flat"), t!("tool.paneling.option.flat_tip"), "joint_flat"),
                    c(MITRE, t!("tool.paneling.option.miter"), t!("tool.paneling.option.miter_tip"), "joint_miter"),
                ],
            ),
            toggle(REUSE, t!("tool.paneling.option.reuse"), t!("tool.paneling.option.reuse_tip"), self.reuse, "reuse_parts"),
            toggle(MIRRORED, t!("tool.paneling.option.mirrored"), t!("tool.paneling.option.mirrored_tip"), self.mirrored, "mirror_layout"),
        ];
        if saved {
            options.push(choice(
                SCOPE,
                t!("tool.boolean.option.scope"),
                t!("tool.paneling.option.scope_tip", alt_key = alt_key()),
                if scope(cx) == Scope::All { ALL } else { THIS },
                vec![
                    OptionChoice {
                        value: THIS,
                        label: t!("tool.boolean.option.this"),
                        tip: t!("tool.paneling.option.this_tip"),
                        icon: Some("scope_this"),
                    },
                    OptionChoice {
                        value: ALL,
                        label: t!("tool.boolean.option.all"),
                        tip: t!("tool.paneling.option.all_tip"),
                        icon: Some("scope_all"),
                    },
                ],
            ));
        }
        options
    }

    fn set_option(&mut self, key: &str, value: &OptionValue) {
        match (key, value) {
            (THICKNESS, OptionValue::Length(t)) if *t > 0.0 => self.thickness = *t,
            (DIRECTION, OptionValue::Choice(v)) => self.outward = v == OUTWARD,
            // Another joint: the edges switched go (OCL's).
            (JOINT, OptionValue::Choice(v)) => {
                self.joint = Some(if v == MITRE { Joint::Mitre } else { Joint::Flat });
                self.joints.clear();
            }
            (REUSE, OptionValue::Toggle(b)) => self.reuse = *b,
            (MIRRORED, OptionValue::Toggle(b)) => self.mirrored = *b,
            _ => return,
        }
        self.pend = self.editing;
        self.compute();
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
        if self.picker.back() {
            return;
        }
        self.reset();
    }

    fn reset(&mut self) {
        let editing = self.editing;
        let keep = (self.thickness, self.outward, self.joint, self.reuse, self.mirrored);
        *self = PanelingTool::default();
        (self.thickness, self.outward, self.joint, self.reuse, self.mirrored) = keep;
        self.editing = editing;
        if !editing {
            self.picker.drop();
        }
    }
}

impl PanelingTool {
    /// Still picking the part, out of a generator open.
    fn picking_now(&self, cx: &Cx<'_>) -> bool {
        cx.generator_edit.is_none() && (!self.picker.taken(cx) || !self.picker.aims())
    }
}

impl PanelingTool {
    fn input_now(&mut self, input: &ToolInput, cx: &Cx<'_>) -> Vec<Command> {
        // A part open: its bodies are not what it lines, the part whole is (a generator consumes
        // a part, docs/model/generators.md) — said, not taken.
        if cx.generator_edit.is_none() && cx.open_part.is_some() {
            return match input {
                ToolInput::Click { .. } | ToolInput::DragStart { .. } | ToolInput::Key { key: Key::Enter, .. } => {
                    vec![super::refuse(t!("tool.paneling.say.in_part"))]
                }
                _ => Vec::new(),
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
        if cx.generator_edit.is_none()
            && let ToolInput::Key { key: Key::Alt, .. } = input
        {
            let next = if scope(cx) == Scope::This { ALL } else { THIS };
            return vec![Command::SetOption { key: SCOPE, value: OptionValue::Choice(next.into()) }];
        }
        self.refresh(cx);
        if self.source.is_none() {
            return vec![super::refuse(t!("tool.paneling.say.no_source"))];
        }
        self.input_faces(input, cx)
    }

    fn preview_now(&self, cx: &Cx<'_>) -> Preview {
        let mut p = Preview::default();
        if self.picking_now(cx) {
            self.picker.preview(&mut p);
            return p;
        }
        let Some(s) = &self.source else { return p };
        p.hide_selection = true;
        // In the generator open: its source shown, the parts it made hidden.
        if let Some(e) = cx.generator_edit {
            super::show_generator_source(cx, e, &mut p);
        }
        // The source in wireframe: its faces hidden (OCL's `_hide_drawings`), its edges drawn.
        p.hides.push(s.path.clone());
        p.hide_stand_in = cx.generator_edit.is_some();
        let draw = &mut cx.drawer(&mut p.drawing).with_frame(s.to_world);
        draw.pen(Pen::new(SOURCE_EDGE));
        draw.segments(s.edges.iter().copied());
        // The panels, as they will be made: along an arc, as the kernel makes them, drawn once
        // made (docs/decisions/0079-paneling-exact-curved-edges.md); the others at once.
        let paneling = self.paneling();
        let task = |panel: &Panel| Some(paneling.as_ref()?.task(s.name(panel.face)?, Vec::new()));
        let mut tasks = Vec::new();
        // The faces whose panel the kernel makes still: their dots turn.
        let mut pending: Vec<usize> = Vec::new();
        // Each panel's triangles and lines.
        type Drawn = (Vec<DVec3>, Vec<(DVec3, DVec3)>);
        let mut made: Vec<Drawn> = Vec::new();
        for panel in &self.made {
            if panel.cuts.is_empty() {
                let tris: Vec<DVec3> = panel.triangles().into_iter().flatten().collect();
                let lines = panel.faces.iter().flat_map(|(f, _)| (0..f.len()).map(|i| (f[i], f[(i + 1) % f.len()]))).collect();
                made.push((tris, lines));
                continue;
            }
            let Some(t) = task(panel) else { continue };
            if let Some(k) = cx.panels.iter().find(|k| Arc::ptr_eq(&k.shape, &s.shape) && k.task == t) {
                let m = &k.mesh;
                let at = |p: &[f32; 3]| k.frame.transform_point3(m.origin + DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64));
                let tris = m.indices.iter().map(|&i| at(&m.positions[i as usize])).collect();
                let lines = m.edges.iter().flat_map(|l| l.windows(2).map(|w| (at(&w[0]), at(&w[1]))).collect::<Vec<_>>()).collect();
                made.push((tris, lines));
            } else if !cx.panels_failed.contains(&t) {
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
        let failed = self.failed(cx);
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
        // reads at once), 25 px across where they are; red, the panel the kernel cannot make,
        // a tip by the cursor saying so over it.
        if self.hover.is_some_and(|f| failed.contains(&f)) {
            p.tip = Some(t!("tool.paneling.say.failed"));
            p.tip_error = true;
        }
        for (f, dot) in s.dots.iter().enumerate() {
            let Some(d) = dot else { continue };
            let taken = self.faces.contains(&f);
            let fill = match (failed.contains(&f), taken, hovered.contains(&f)) {
                (true, _, true) => RED_DARK,
                (true, _, false) => RED,
                (false, _, true) => MAGENTA_DARK,
                (false, true, false) => MAGENTA,
                (false, false, false) => GREY,
            };
            // OCL's: a ring of its colour, a white one, its colour within.
            let radius = draw.px(*d, DOT as f64);
            for (k, color) in [(1.0, fill), (RING_WHITE, WHITE), (RING_INNER, fill)] {
                draw.brush(Brush::new(color).over()).fill_disc(*d, s.normals[f], radius * k, DISC_SEGMENTS);
            }
            // Its panel computed still: a third of a ring turning round it.
            if pending.contains(&f) {
                let n = s.normals[f];
                let u = n.any_orthonormal_vector();
                let v = n.cross(u);
                let start = cx.now * SPIN_TURNS * std::f64::consts::TAU;
                let at = |a: f64| *d + (u * a.cos() + v * a.sin()) * radius * SPIN_RADIUS;
                let arc: Vec<DVec3> =
                    (0..=SPIN_SEGMENTS).map(|k| at(start + std::f64::consts::TAU / 3.0 * k as f64 / SPIN_SEGMENTS as f64)).collect();
                draw.pen(Pen::new(MAGENTA).width(3.0).over());
                draw.segments(arc.windows(2).map(|w| (w[0], w[1])));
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
