//! « Effiler » (docs/tools/taper.md): faces of one body of the open part, or of a closed
//! part's shape, leaned by an angle about the plane of a fixed face. The fixed face is clicked
//! first (flat), then the faces to lean (square to it; a double click takes them all round);
//! the angle is typed; the kernel previews the result, Enter applies it — a body node wrapping
//! that body, or the part's bodies (docs/decisions/0042-body-nodes-operators.md). A taper node
//! opened has its faces picked again on its children's result.

use glam::{DAffine3, DVec2, DVec3};
use skraft_i18n::t;
use skraft_model::kernel::Mesh;
use skraft_model::kernel::names::TaperOp;
use skraft_model::{EntityPath, Id, Operation};

use super::blend::BlendPreview;
use super::{Command, Cx, Key, OptionValue, Preview, Steps, Tool, ToolInput, ToolKind, ToolOption};
use crate::camera::Ray;
use crate::draw::{Brush, Ends, Pen};
use crate::scene::{Owner, Piece};
use crate::vcb::{Vcb, VcbKind, VcbValue};

/// The angle option (saved): degrees, positive leaning in.
pub const ANGLE_OPTION: &str = "angle";

/// The angle a taper starts with (degrees).
const ANGLE: f64 = 3.0;

/// The steepest angle typed (degrees), either way: the kernel's limit is a right angle.
const STEEPEST: f64 = 89.0;

/// How far from square to the fixed face a face's triangles may lean and still be taken
/// (the cosine of their normals' angle to its normal): its mesh is `f32`.
const SQUARE: f64 = 1e-3;

/// How long the pull's arrow is on screen (points).
const ARROW_PX: f64 = 60.0;

/// The faces to lean, in the colour of what is selected.
const FACES: [f32; 4] = super::BLUE;
/// The fixed face and its pull: magenta, apart from the faces' blue (an orange one read as a
/// negative body's).
const FIXED: [f32; 4] = super::MAGENTA;

/// What the angle option starts with, which its field's « × » puts back.
pub fn option_default(key: &str) -> Option<f64> {
    (key == ANGLE_OPTION).then_some(ANGLE)
}

/// A face picked: whose it is (on a node opened, its children's result: the part open's path,
/// [`Piece::Shape`]), its record index there, a point of it and its normal there towards the
/// eye — out of the solid — (world), its triangles (world), its owner's placement.
#[derive(Clone, Debug, PartialEq)]
struct FacePick {
    path: EntityPath,
    piece: Piece,
    face: u32,
    point: DVec3,
    normal: DVec3,
    triangles: Vec<DVec3>,
    /// Its outline (world segments): its triangles' sides no other of them shares.
    outline: Vec<(DVec3, DVec3)>,
    transform: DAffine3,
    /// Flat, its plane's unit normal (out of the solid).
    flat: Option<DVec3>,
}

impl FacePick {
    /// Face `face` of `mesh` placed by `t`, seen at `point` with `normal` towards the eye.
    fn new(path: EntityPath, piece: Piece, mesh: &Mesh, t: DAffine3, face: u32, point: DVec3, normal: DVec3) -> FacePick {
        let triangles = triangles_of(mesh, &t, face);
        let outline = outline_of(mesh, &t, face);
        let normals: Vec<DVec3> = triangles.chunks_exact(3).filter_map(|t| (t[1] - t[0]).cross(t[2] - t[0]).try_normalize()).collect();
        let flat = normals
            .first()
            .filter(|n| normals.iter().all(|m| m.dot(**n).abs() > 1.0 - 1e-6))
            .map(|n| if n.dot(normal) < 0.0 { -*n } else { *n });
        FacePick { path, piece, face, point, normal, triangles, outline, transform: t, flat }
    }

    fn same_owner(&self, other: &FacePick) -> bool {
        self.path == other.path && self.piece == other.piece
    }

    fn same(&self, other: &FacePick) -> bool {
        self.same_owner(other) && self.face == other.face
    }

    /// Does it run along `normal` (a fixed face's): every triangle square to it?
    fn square_to(&self, normal: DVec3) -> bool {
        !self.triangles.is_empty()
            && self.triangles.chunks_exact(3).all(|t| {
                let n = (t[1] - t[0]).cross(t[2] - t[0]);
                n.length() < 1e-12 || n.normalize().dot(normal).abs() < SQUARE
            })
    }

    /// Does it reach the plane of `fixed` (a vertex on it)?
    /// Does it border `fixed` — a side of its outline along `fixed`'s (an edge between them)?
    fn borders(&self, fixed: &FacePick) -> bool {
        let tolerance = 1e-6 * (1.0 + fixed.point.length());
        let on = |p: DVec3| fixed.outline.iter().any(|&(a, b)| distance_to_segment(p, a, b) < tolerance);
        self.outline.iter().any(|&(a, b)| a.distance(b) > tolerance && on(a) && on(b) && on((a + b) / 2.0))
    }

    /// Its middle: its triangles' centroid, weighed by their areas.
    fn middle(&self) -> DVec3 {
        let (sum, area) = self.triangles.chunks_exact(3).fold((DVec3::ZERO, 0.0), |(s, a), t| {
            let w = (t[1] - t[0]).cross(t[2] - t[0]).length();
            (s + (t[0] + t[1] + t[2]) / 3.0 * w, a + w)
        });
        if area > 0.0 { sum / area } else { self.point }
    }

    /// A point of it for the kernel to find it by: the centroid of its triangle nearest where
    /// it was clicked, on the face whatever its curve (the click lies on the mesh's chord).
    fn inside(&self) -> DVec3 {
        self.triangles
            .chunks_exact(3)
            .min_by(|a, b| {
                let d = |t: &[DVec3]| ((t[0] + t[1] + t[2]) / 3.0).distance(self.point);
                d(a).total_cmp(&d(b))
            })
            .map_or(self.point, |t| (t[0] + t[1] + t[2]) / 3.0)
    }
}

/// Mesh vertex `i` placed by `t`.
fn vertex(m: &Mesh, t: &DAffine3, i: u32) -> DVec3 {
    let [x, y, z] = m.positions[i as usize];
    t.transform_point3(m.origin + DVec3::new(x as f64, y as f64, z as f64))
}

/// Face `face`'s triangles, placed by `t`, three corners each.
fn triangles_of(m: &Mesh, t: &DAffine3, face: u32) -> Vec<DVec3> {
    (m.tri_face.iter().enumerate())
        .filter(|(_, f)| **f == face)
        .flat_map(|(k, _)| [0, 1, 2].map(|j| vertex(m, t, m.indices[3 * k + j])))
        .collect()
}

/// How far `p` is from the segment `a`–`b`.
fn distance_to_segment(p: DVec3, a: DVec3, b: DVec3) -> f64 {
    let ab = b - a;
    let t = if ab.length_squared() > 0.0 { ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0) } else { 0.0 };
    p.distance(a + ab * t)
}

/// The outline of face `face` of `m` placed by `t`: the sides of its triangles that no other of
/// them shares (by the mesh's vertices).
fn outline_of(m: &Mesh, t: &DAffine3, face: u32) -> Vec<(DVec3, DVec3)> {
    let mut sides: std::collections::HashMap<(u32, u32), u32> = std::collections::HashMap::new();
    for (k, _) in m.tri_face.iter().enumerate().filter(|(_, f)| **f == face) {
        let [a, b, c] = [0, 1, 2].map(|j| m.indices[3 * k + j]);
        for (i, j) in [(a, b), (b, c), (c, a)] {
            *sides.entry((i.min(j), i.max(j))).or_default() += 1;
        }
    }
    sides.into_iter().filter(|(_, n)| *n == 1).map(|((i, j), _)| (vertex(m, t, i), vertex(m, t, j))).collect()
}

/// The nearest triangle of `m` (placed by `t`) along `ray`: its face, the point, its normal
/// towards the eye.
fn ray_hit(m: &Mesh, t: &DAffine3, ray: &Ray) -> Option<(u32, DVec3, DVec3)> {
    let mut best: Option<(f64, u32, DVec3)> = None;
    for k in 0..m.indices.len() / 3 {
        let [a, b, c] = [0, 1, 2].map(|j| vertex(m, t, m.indices[3 * k + j]));
        // Möller–Trumbore.
        let (e1, e2) = (b - a, c - a);
        let p = ray.dir.cross(e2);
        let det = e1.dot(p);
        if det.abs() < 1e-12 {
            continue;
        }
        let s = ray.origin - a;
        let u = s.dot(p) / det;
        let q = s.cross(e1);
        let v = ray.dir.dot(q) / det;
        let d = e2.dot(q) / det;
        if u < 0.0 || v < 0.0 || u + v > 1.0 || d < ray.t_min || best.is_some_and(|(b, ..)| b <= d) {
            continue;
        }
        let n = e1.cross(e2).normalize();
        best = Some((d, m.tri_face.get(k).copied().unwrap_or(0), if n.dot(ray.dir) > 0.0 { -n } else { n }));
    }
    best.map(|(d, f, n)| (f, ray.at(d), n))
}

/// The taper tool.
#[derive(Default)]
pub struct TaperTool {
    hover: Option<FacePick>,
    fixed: Option<FacePick>,
    faces: Vec<FacePick>,
    /// Why the face under the cursor is not taken.
    refused: Option<String>,
    /// The angle (degrees) typed or chosen: the option's, once read; on a node, typed for it.
    angle: Option<f64>,
    /// The node opened whose faces the picks were loaded from, whether they (or its angle) were
    /// changed since, and whether its children's result was there to load them from.
    loaded: Option<Id>,
    changed: bool,
    raw_loaded: bool,
}

impl TaperTool {
    /// The angle saved, or the first one's.
    fn saved_angle(cx: &Cx<'_>) -> f64 {
        Some(cx.angle(ANGLE_OPTION)).filter(|a| *a != 0.0).unwrap_or(ANGLE)
    }

    /// The angle the taper takes: the one typed or chosen (a node's own until then), else the
    /// option's.
    fn angle(&self, cx: &Cx<'_>) -> f64 {
        match Self::node(cx) {
            Some((_, _, op)) => self.angle.unwrap_or(op.angle),
            None => self.angle.unwrap_or_else(|| Self::saved_angle(cx)),
        }
    }

    /// The taper node open (the composition open is one): the path to what holds it, its id,
    /// its taper. The tool then picks its faces again rather than wrapping a body.
    fn node(cx: &Cx<'_>) -> Option<(EntityPath, Id, TaperOp)> {
        let (&node, above) = cx.open_composition.split_last()?;
        let parent = cx.open_part_path()?.in_composition(above.to_vec());
        let (_, p, _) = cx.doc.resolve_container(&parent).ok()?;
        let op = p.body(node).and_then(|b| p.def_of(b).op())?.taper()?.clone();
        Some((parent, node, op))
    }

    /// The open node's children's result, meshed, in the world: what its faces are picked on.
    fn raw<'a>(cx: &'a Cx<'_>) -> Option<(&'a skraft_model::RawCache, &'a Mesh, DAffine3)> {
        let (raw, part) = cx.scene.node_raw_mesh()?;
        Some((raw, &part.mesh, cx.axes()))
    }

    /// The node's fixed face and faces as they are, on its children's result.
    fn load(cx: &Cx<'_>, op: &TaperOp) -> Option<(FacePick, Vec<FacePick>)> {
        let path = cx.open_part_path()?;
        let (raw, mesh, t) = Self::raw(cx)?;
        let pick = |face: u32, normal: DVec3| {
            let p = FacePick::new(path.clone(), Piece::Shape, mesh, t, face, DVec3::ZERO, normal);
            let point = p.middle();
            FacePick { point, ..p }
        };
        let named = |tag: &skraft_model::kernel::names::FaceTag| {
            (0..raw.faces.len() as u32).filter(|&i| raw.faces[i as usize].contains(tag)).collect::<Vec<u32>>()
        };
        // Out of the solid: against the pull.
        let out = -t.transform_vector3(DVec3::from_array(op.pull)).normalize_or_zero();
        let fixed = pick(*named(op.fixed.as_ref()?).first()?, out);
        let mut faces: Vec<FacePick> = Vec::new();
        for tag in &op.faces {
            for f in named(tag) {
                if !faces.iter().any(|p| p.face == f) {
                    faces.push(pick(f, DVec3::ZERO));
                }
            }
        }
        Some((fixed, faces))
    }

    /// The picks follow the node opened: its faces loaded when it is (once its children's
    /// result is there), let go when it closes.
    fn sync(&mut self, cx: &Cx<'_>) {
        match Self::node(cx) {
            Some((_, id, op)) if self.loaded != Some(id) || (!self.raw_loaded && Self::raw(cx).is_some()) => {
                let loaded = Self::load(cx, &op);
                self.raw_loaded = Self::raw(cx).is_some();
                (self.fixed, self.faces) = loaded.map_or((None, Vec::new()), |(f, fs)| (Some(f), fs));
                self.loaded = Some(id);
                self.changed = false;
                self.angle = Some(op.angle);
            }
            None if self.loaded.is_some() => {
                self.fixed = None;
                self.faces.clear();
                self.loaded = None;
                self.changed = false;
                self.angle = None;
            }
            _ => {}
        }
    }

    /// What can be picked: a body of the open part, else a closed part's shape.
    fn keeps(cx: &Cx<'_>, o: &Owner<'_>) -> bool {
        match cx.open_part_path() {
            Some(open) => {
                matches!(o.piece, Piece::Blank(_) | Piece::Tool(_))
                    && o.path.occurrences == open.occurrences
                    && o.path.entity == open.entity
            }
            None => o.piece == Piece::Shape,
        }
    }

    /// The source's name, if `piece` is a linked body of the open part: its faces follow their
    /// source, never tapered (docs/model/bodies.md#links).
    fn linked(cx: &Cx<'_>, piece: Piece) -> Option<String> {
        match piece {
            Piece::Blank(id) | Piece::Tool(id) => cx.linked_body(id),
            _ => None,
        }
    }

    /// The face under the cursor, whatever it is: on a node opened, of its children's result.
    fn face_at(cx: &Cx<'_>, px: DVec2) -> Option<FacePick> {
        let ray = cx.ray(px);
        if Self::node(cx).is_some() {
            let (_, mesh, t) = Self::raw(cx)?;
            let (face, point, normal) = ray_hit(mesh, &t, &ray)?;
            return Some(FacePick::new(cx.open_part_path()?, Piece::Shape, mesh, t, face, point, normal));
        }
        let hit = cx.scene.pick_inferable(&ray, |o| Self::keeps(cx, o))?;
        let (t, part) = cx.scene.inferable_at(&hit)?;
        Some(FacePick::new(hit.path.clone(), hit.piece, &part.mesh, t, hit.face, hit.point, hit.normal))
    }

    /// The mesh and placement `p` was picked on.
    fn mesh_of<'a>(cx: &'a Cx<'_>, p: &FacePick) -> Option<&'a Mesh> {
        if Self::node(cx).is_some() {
            return Self::raw(cx).map(|(_, m, _)| m);
        }
        let hit = crate::scene::Hit { path: p.path.clone(), piece: p.piece, face: p.face, point: p.point, normal: p.normal, t: 0.0 };
        cx.scene.inferable_at(&hit).map(|(_, part)| &*part.mesh)
    }

    /// Every face of `fixed`'s owner that may lean all round it: square to it, bordering it
    /// (an edge between them; a face only reaching its plane, an island's, is not).
    fn all_round(cx: &Cx<'_>, fixed: &FacePick, normal: DVec3) -> Vec<FacePick> {
        let Some(m) = Self::mesh_of(cx, fixed) else { return Vec::new() };
        let count = m.tri_face.iter().max().map_or(0, |f| *f + 1);
        (0..count)
            .filter(|&f| f != fixed.face)
            .map(|f| {
                let p = FacePick::new(fixed.path.clone(), fixed.piece, m, fixed.transform, f, DVec3::ZERO, DVec3::ZERO);
                FacePick { point: p.middle(), ..p }
            })
            .filter(|p| p.square_to(normal) && p.borders(fixed))
            .collect()
    }

    /// The face under the cursor the step takes, or why not.
    fn candidate(&self, cx: &Cx<'_>, px: DVec2) -> Result<Option<FacePick>, String> {
        let Some(p) = Self::face_at(cx, px) else { return Ok(None) };
        if let Some(source) = Self::linked(cx, p.piece) {
            return Err(t!("tool.taper.linked_body", source = source));
        }
        match &self.fixed {
            None if p.flat.is_none() => Err(t!("tool.taper.not_flat")),
            None => Ok(Some(p)),
            // The fixed face itself: clicked, let go, another to pick.
            Some(f) if p.same(f) => Ok(Some(p)),
            Some(f) if !p.same_owner(f) => Ok(None),
            Some(f) => match f.flat {
                Some(n) if p.square_to(n) => Ok(Some(p)),
                _ => Err(t!("tool.taper.not_square")),
            },
        }
    }

    /// `faces` picked or, all picked already, let go.
    fn toggle(&mut self, faces: Vec<FacePick>) {
        self.changed = true;
        if faces.iter().all(|f| self.faces.iter().any(|p| p.same(f))) {
            self.faces.retain(|p| !faces.iter().any(|f| p.same(f)));
        } else {
            for f in faces {
                if !self.faces.iter().any(|p| p.same(&f)) {
                    self.faces.push(f);
                }
            }
        }
    }

    /// The operation the picks make, with what its preview is drawn instead of.
    fn operation(&self, cx: &Cx<'_>) -> Option<BlendPreview> {
        let fixed = self.fixed.as_ref()?;
        if self.faces.is_empty() {
            return None;
        }
        let angle = self.angle(cx);
        let out = fixed.flat?;
        let picks_in = |to: DAffine3| std::iter::once(fixed).chain(&self.faces).map(|p| to.transform_point3(p.inside())).collect();
        // A node opened: its faces picked again, in its axes (the composition open's).
        if let Some((parent, node, _)) = Self::node(cx) {
            let to_node = cx.axes().inverse();
            let pull = -to_node.transform_vector3(out).normalize();
            // Its result previewed in the stead of its first child.
            let body = cx.scene.recipe().and_then(|r| r.bodies().next()).map(|b| b.body);
            let op =
                Operation::SetTaper { target: parent, body: node, angle, pull: Some(pull), picks: picks_in(to_node), scope: cx.part_scope };
            return Some(BlendPreview { op, path: cx.open_part_path()?, body, world: DAffine3::IDENTITY });
        }
        let (target, bodies, body, to_target, world) = match (fixed.piece, cx.open_part_path()) {
            (Piece::Blank(id) | Piece::Tool(id), Some(open)) => (open, vec![id], Some(id), cx.axes().inverse(), DAffine3::IDENTITY),
            (Piece::Shape, None) => {
                let (_, part, _) = cx.doc.resolve_part(&fixed.path).ok()?;
                let bodies: Vec<Id> = part.bodies.iter().map(|b| b.id).collect();
                (fixed.path.clone(), bodies, None, fixed.transform.inverse(), fixed.transform)
            }
            _ => return None,
        };
        let pull = -to_target.transform_vector3(out).normalize();
        let op = Operation::Taper { target: target.clone(), bodies, angle, pull, picks: picks_in(to_target), scope: cx.part_scope };
        Some(BlendPreview { op, path: target, body, world })
    }

    /// What validating the node open applies. No face left to lean (the fixed face kept or let
    /// go), its faces known: the user let go of them all, the node is undone (every copy, as a
    /// round's: docs/tools/rounds.md); its faces not known (its children's result still to
    /// come, names no longer matching), nothing.
    fn node_validated(&self, cx: &Cx<'_>) -> Result<Option<Operation>, String> {
        if !self.faces.is_empty() {
            return Ok(self.operation(cx).map(|p| p.op));
        }
        let Some((target, body, now)) = Self::node(cx) else { return Ok(None) };
        if Self::load(cx, &now).is_none_or(|(_, faces)| faces.is_empty()) {
            return Ok(None);
        }
        cx.doc.check_dissolve_node(&target, body).map_err(|e| e.to_string())?;
        Ok(Some(Operation::DissolveNode { target, body, scope: cx.part_scope }))
    }

    /// The pull drawn: from the fixed face's middle into the solid, an arrow as long on screen
    /// whatever the zoom.
    fn pull_arrow(&self, cx: &Cx<'_>) -> Option<(DVec3, DVec3)> {
        let f = self.fixed.as_ref()?;
        let out = f.flat?;
        let from = f.middle();
        let length = ARROW_PX * cx.camera.world_per_pixel(cx.size, from);
        Some((from, from - out * length))
    }
}

/// `c` at opacity `a`.
fn translucent(c: [f32; 4], a: f32) -> [f32; 4] {
    [c[0], c[1], c[2], a]
}

impl Tool for TaperTool {
    fn kind(&self) -> ToolKind {
        ToolKind::Taper
    }

    fn option_default(&self, key: &str) -> Option<f64> {
        option_default(key)
    }

    /// On a node open: its faces and its angle at once, for the bar and the measurements box.
    fn started(&mut self, cx: &Cx<'_>) {
        self.sync(cx);
        if self.loaded.is_none() {
            self.angle = Some(Self::saved_angle(cx));
        }
    }

    fn input(&mut self, input: &ToolInput, cx: &Cx<'_>) -> Vec<Command> {
        self.sync(cx);
        match input {
            ToolInput::Hover { px } => {
                (self.hover, self.refused) = match self.candidate(cx, *px) {
                    Ok(p) => (p, None),
                    Err(why) => (None, Some(why)),
                };
            }
            ToolInput::Click { px, .. } => match self.candidate(cx, *px) {
                Ok(Some(p)) if self.fixed.is_none() => {
                    self.fixed = Some(p);
                    self.changed = true;
                }
                // The fixed face let go, with its faces (square to it): back to the first step.
                Ok(Some(p)) if self.fixed.as_ref().is_some_and(|f| f.same(&p)) => {
                    self.fixed = None;
                    self.faces.clear();
                    self.changed = true;
                }
                Ok(Some(p)) => self.toggle(vec![p]),
                // A node edited, a click on nothing: off its box, validated and left.
                Ok(None) if self.loaded.is_some() => return vec![Command::LeaveNode(*px)],
                Ok(None) => {}
                Err(why) => return vec![super::refuse(why)],
            },
            ToolInput::DoubleClick { px, .. } => {
                // On the fixed face the click before took (or let go: taken again), nothing
                // else picked: it and all round it.
                if let Ok(Some(p)) = self.candidate(cx, *px)
                    && self.faces.is_empty()
                    && self.fixed.as_ref().is_none_or(|f| f.same(&p))
                    && let Some(n) = p.flat
                {
                    self.faces = Self::all_round(cx, &p, n);
                    self.fixed = Some(p);
                    self.changed = true;
                    return Vec::new();
                }
                // The click before took the face: the double click takes them all round.
                if let (Some(fixed), Some(n)) = (self.fixed.clone(), self.fixed.as_ref().and_then(|f| f.flat))
                    && let Ok(Some(p)) = self.candidate(cx, *px)
                    && !fixed.same(&p)
                {
                    let mut all = Self::all_round(cx, &fixed, n);
                    if !all.iter().any(|f| f.same(&p)) {
                        all.push(p);
                    }
                    self.changed = true;
                    for f in all {
                        if !self.faces.iter().any(|x| x.same(&f)) {
                            self.faces.push(f);
                        }
                    }
                }
            }
            ToolInput::Value(VcbValue::Angle(a)) => {
                let a = a.to_degrees();
                if a != 0.0 && a.abs() < STEEPEST {
                    self.angle = Some(a);
                    // A node's angle changed: its own, not the tool's.
                    if self.loaded.is_some() {
                        self.changed = true;
                        return Vec::new();
                    }
                    return vec![Command::SetOption { key: ANGLE_OPTION, value: OptionValue::Angle(a) }];
                }
            }
            ToolInput::Key { key: Key::Enter, .. } => {
                // A node edited: applied, then closed — back in its parent, it selected, the
                // selection tool on (where « Choisir les faces » was asked).
                if self.loaded.is_some() {
                    if !self.changed {
                        return Vec::new();
                    }
                    let op = match self.node_validated(cx) {
                        Ok(Some(op)) => op,
                        Ok(None) => return Vec::new(),
                        Err(refused) => return vec![super::refuse(refused)],
                    };
                    self.reset();
                    // Undone, it is closed first: what it held is selected, not the node gone.
                    if matches!(op, Operation::DissolveNode { .. }) {
                        return vec![Command::Exit, Command::Start(ToolKind::Select), Command::Apply(op)];
                    }
                    return vec![Command::Apply(op), Command::Exit, Command::Start(ToolKind::Select)];
                }
                let Some(p) = self.operation(cx) else { return Vec::new() };
                self.fixed = None;
                self.faces.clear();
                return vec![Command::Apply(p.op)];
            }
            _ => {}
        }
        Vec::new()
    }

    fn cursor(&self, _: &Cx<'_>) -> Option<super::Cursor> {
        Some(if self.refused.is_some() { super::Cursor::Refused } else { super::Cursor::Taper })
    }

    fn preview(&self, cx: &Cx<'_>) -> Preview {
        let mut preview = Preview::default();
        {
            let mut d = cx.drawer(&mut preview.drawing);
            for f in &self.faces {
                d.brush(Brush::new(translucent(FACES, 0.2)).over()).fill_triangles(&f.triangles);
                d.pen(Pen::new(FACES).over()).segments(f.outline.iter().copied());
            }
            // After the faces: its outline over theirs, along the edges they share.
            if let Some(f) = &self.fixed {
                d.brush(Brush::new(translucent(FIXED, 0.4)).over()).fill_triangles(&f.triangles);
                d.pen(Pen::new(FIXED).bold().over()).segments(f.outline.iter().copied());
            }
            if let Some(h) = &self.hover {
                // The fixed face to pick (or picked) in its colour, a face to lean in theirs.
                let fixed = self.fixed.as_ref().is_none_or(|f| f.same(h));
                let (colour, alpha) = if fixed { (FIXED, 0.25) } else { (FACES, 0.15) };
                d.brush(Brush::new(translucent(colour, alpha)).over()).fill_triangles(&h.triangles);
            }
            // The pull, in the fixed face's colour, dashed where the solid hides it.
            if let Some((a, b)) = self.pull_arrow(cx) {
                d.pen(Pen::new(FIXED).x_ray()).edge(a, b, Ends::End);
            }
        }
        preview.blend = self.operation(cx);
        preview.tip = self.refused.clone();
        if preview.tip.is_some() {
            preview.tip_kind = super::TipKind::Error;
        }
        preview
    }

    fn status(&self) -> String {
        match (&self.fixed, self.faces.is_empty()) {
            (None, _) => t!("tool.taper.hint.fixed"),
            (Some(_), true) => t!("tool.taper.hint.faces"),
            (Some(_), false) => t!("tool.taper.hint.validate"),
        }
    }

    fn vcb(&self) -> Option<Vcb> {
        Some(Vcb::new(t!("tool.taper.vcb"), VcbKind::Angle(self.angle.unwrap_or(ANGLE).to_radians())))
    }

    fn busy(&self) -> bool {
        if self.loaded.is_some() { self.changed } else { self.fixed.is_some() }
    }

    /// The angle, in the bar: the tool's (saved: the next taper takes it again), or on a node
    /// open the node's own (not saved).
    fn options(&self, cx: &Cx<'_>) -> Vec<ToolOption> {
        vec![ToolOption {
            key: ANGLE_OPTION,
            label: t!("tool.taper.vcb"),
            tip: t!("tool.taper.option.angle_tip"),
            value: OptionValue::Angle(self.angle(cx)),
            choices: Vec::new(),
            saved: Self::node(cx).is_none(),
            icon: None,
            swatch: None,
        }]
    }

    fn set_option(&mut self, key: &str, value: &OptionValue) {
        if key == ANGLE_OPTION
            && let OptionValue::Angle(a) = value
            && *a != 0.0
            && a.abs() < STEEPEST
        {
            self.angle = Some(*a);
            // On a node: its own angle changed, to validate.
            if self.loaded.is_some() {
                self.changed = true;
            }
        }
    }

    fn picking(&self) -> bool {
        true
    }

    /// The fixed face, then the faces to lean (OCL's steps bar of the solid actions).
    fn steps(&self) -> Option<Steps> {
        let (index, text) = match &self.fixed {
            None => (0, t!("tool.taper.step.fixed")),
            Some(_) => (1, t!("tool.taper.step.faces")),
        };
        Some(Steps { count: 2, index, text, names: Vec::new() })
    }

    /// A node's faces wait for it once changed (all let go: to undo it); new ones as soon as
    /// one is picked.
    fn awaits_validation(&self) -> bool {
        let picked = self.fixed.is_some() && !self.faces.is_empty();
        if self.loaded.is_some() { self.changed } else { picked }
    }

    fn leave(&mut self) {
        self.hover = None;
        self.refused = None;
    }

    /// The faces let go, then the fixed face; a node's, its own taken again (its changes
    /// undone): read again from its children's result.
    fn back(&mut self) {
        if self.loaded.is_some() {
            self.raw_loaded = false;
            self.changed = false;
            self.angle = None;
        } else if self.faces.is_empty() {
            self.fixed = None;
        } else {
            self.faces.clear();
        }
    }

    fn reset(&mut self) {
        self.fixed = None;
        self.faces.clear();
        self.hover = None;
        self.refused = None;
        self.loaded = None;
        self.changed = false;
        self.raw_loaded = false;
        self.angle = None;
    }
}
