//! « Effiler » (docs/tools/taper.md): faces of one body of the open part, or of a closed
//! part's shape, leaned by an angle about the plane of a fixed face. The fixed face is clicked
//! first (flat), then the faces to lean (square to it; a double click takes them all round);
//! the angle is typed, or the inset at the faces' far end; the kernel previews the result, Enter applies it — a body node wrapping
//! that body, or the part's bodies (docs/decisions/0042-body-nodes-operators.md). A taper node
//! opened has its faces picked again on its children's result.

use glam::{DAffine3, DVec2, DVec3};
use skraft_i18n::t;
use skraft_model::kernel::Mesh;
use skraft_model::kernel::names::{NodeOp, TaperOp};
use skraft_model::{EntityPath, Id, Operation};

use super::kit::face::{face_triangles, mesh_point};
use super::kit::face_dots;
use super::kit::node_tool::{NodeEdit, NodeSync, NodeTarget, NodeTool};
use super::kit::profile_grips::{SNAP_PX, lit_grip};
use super::{
    BlendPreview, Command, Cx, Key, OptionChoice, OptionValue, Preview, Steps, Tool, ToolInput, ToolKind, ToolOption, kit::node_tool,
    translucent,
};
use crate::draw::{Brush, Drawer, Ends, Pen};
use crate::infer::Inference;
use crate::scene::Piece;
use crate::vcb::{Vcb, VcbKind, VcbValue};

/// The angle option (saved): degrees, positive leaning in.
pub const ANGLE_OPTION: &str = "angle";

/// The inset option (saved): mm at the faces' far end, positive leaning in.
pub const INSET_OPTION: &str = "inset";

/// The measure option (« Mesure », saved): what the taper keeps, its angle or its inset
/// ([`BY_ANGLE`], [`BY_INSET`], the inset at first): an inset follows the body's height, an
/// angle does not.
pub const SLOPE_OPTION: &str = "slope";
const BY_ANGLE: &str = "angle";
const BY_INSET: &str = "inset";

/// A taper's slope as its operation takes it: its angle (degrees, the shape's), and its inset
/// (mm) when it is the measure kept.
type Slope = (f64, Option<f64>);

/// The angle a taper starts with (degrees).
const ANGLE: f64 = 3.0;

/// The inset a taper starts with (mm).
const INSET: f64 = 2.0;

/// The steepest angle typed (degrees), either way: the kernel's limit is a right angle.
const STEEPEST: f64 = skraft_model::kernel::STEEPEST;

/// How far from square to the fixed face a face's triangles may lean and still be taken
/// (the cosine of their normals' angle to its normal): its mesh is `f32`.
const SQUARE: f64 = 1e-3;

/// How long the pull's arrow is on screen (points).
const ARROW_PX: f64 = 60.0;

/// How near the slope grip (points) the cursor takes it.
const GRIP_PX: f64 = 8.0;

/// The radius (points) of the slope grip's angle arc, at most.
const ARC_PX: f64 = 60.0;

/// How far past the far end (points) the slope grip's inset is dimensioned.
const DIMENSION_PX: f64 = 24.0;

/// What the slope grip dragged snaps to: degrees, mm.
const ANGLE_STEP: f64 = 0.5;
const INSET_STEP: f64 = 1.0;
/// What a point inferred gives it is rounded to, degrees or mm: exact to the eye.
const SNAPPED_STEP: f64 = 1e-4;

/// The faces to lean, in the colour of what is selected.
const FACES: [f32; 4] = super::BLUE;
/// A face's dot not taken; a dot under the cursor, its colour darkened by this share.
const DOT_OFF: [f32; 4] = super::GREY;
const DOT_HOVER: f32 = 0.6;
/// The source drawn in wireframe while the faces are taken, its preview in its stead.
const SOURCE_EDGE: [f32; 4] = [0.1, 0.1, 0.1, 1.0];
/// The fixed face and its pull: magenta, apart from the faces' blue (an orange one read as a
/// negative body's).
const FIXED: [f32; 4] = super::MAGENTA;

/// What the angle and inset options start with, which their fields' « × » puts back.
pub fn option_default(key: &str) -> Option<f64> {
    match key {
        ANGLE_OPTION => Some(ANGLE),
        INSET_OPTION => Some(INSET),
        _ => None,
    }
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
        let triangles: Vec<DVec3> = face_triangles(mesh, &t, face).into_iter().flatten().collect();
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

    /// Does it border `fixed` — a side of its outline along `fixed`'s (an edge between them)?
    fn borders(&self, fixed: &FacePick) -> bool {
        let tolerance = 1e-6 * (1.0 + fixed.point.length());
        let on = |p: DVec3| fixed.outline.iter().any(|&(a, b)| crate::segment::nearest_3d(p, a, b).1 < tolerance);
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

    /// Its dot (docs/tools/kit.md#face-dots): its middle, flat (a curved face's point nearest
    /// it), and its normal there.
    fn dot(&self) -> (DVec3, DVec3) {
        if let Some(n) = self.flat {
            return (self.middle(), n);
        }
        let c = self.inside();
        let n = (self.triangles.chunks_exact(3))
            .min_by(|a, b| {
                let d = |t: &[DVec3]| ((t[0] + t[1] + t[2]) / 3.0).distance(c);
                d(a).total_cmp(&d(b))
            })
            .and_then(|t| (t[1] - t[0]).cross(t[2] - t[0]).try_normalize())
            .unwrap_or(DVec3::Z);
        (c, n)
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
    sides.into_iter().filter(|(_, n)| *n == 1).map(|((i, j), _)| (mesh_point(m, t, i), mesh_point(m, t, j))).collect()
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
    /// The inset (mm), the same way.
    inset: Option<f64>,
    /// Is the inset kept rather than the angle: the option's, once read; on a node, its own
    /// until chosen for it.
    by_inset: Option<bool>,
    /// The node opened whose faces the picks were loaded from.
    node: NodeEdit,
    /// The face the slope grip is on (docs/tools/taper.md#the-slope-grip), by its index in
    /// `faces`: the last one hovered.
    grip_face: Option<usize>,
    /// The cursor over the slope grip.
    grip_hot: bool,
    /// The slope grip held.
    held: Option<Held>,
    /// The point inferred the grip held took, marked as inferences are.
    snap: Option<Inference>,
    /// The faces of the fixed face's owner that may lean, a dot on each
    /// (docs/tools/taper.md#picking-the-faces), and its edges, its wireframe: read once the
    /// fixed face is picked, for that face (its owner, its index).
    dots: Vec<FacePick>,
    wire: Vec<(DVec3, DVec3)>,
    dots_of: Option<(EntityPath, Piece, u32)>,
    /// The dot under the cursor: 0 the fixed face's, else `dots[i - 1]`.
    dot_hover: Option<usize>,
    /// A press dragged over the dots: taking them (else letting them go), from where it last was.
    dot_drag: Option<(bool, DVec2)>,
    /// The fixed face a click on its dot let go: a double click takes it again, all round it.
    released: Option<FacePick>,
    /// How far the faces reach from the fixed face's plane as the kernel measures it (on the
    /// B-rep), once it has given the steepest taper: what [`TaperTool::reach`] takes then.
    kernel_reach: Option<f64>,
}

/// The slope grip held: dragged (else clicked, let go by the next click), the slope before it
/// (Esc puts it back).
struct Held {
    drag: bool,
    before: (Option<f64>, Option<f64>),
}

/// Where the slope grip of a face moves: from `base`, the middle of its far end (on a curved
/// face, the point of it nearest the cursor), along `inward`, square to the face into the
/// body; `pivot` the point of the fixed face's plane it leans about; `height` how far its far
/// end is from that plane, `reach` the faces' farthest (where an inset is measured); `far`
/// its far end's sides, on a flat face.
struct GripFrame {
    pivot: DVec3,
    base: DVec3,
    inward: DVec3,
    height: f64,
    reach: f64,
    far: Vec<(DVec3, DVec3)>,
}

impl GripFrame {
    /// The grip's offset from `base` the slope `(angle, inset)` gives (by the inset when kept).
    fn offset(&self, (angle, inset): Slope) -> f64 {
        match inset {
            Some(d) => self.height * d / self.reach,
            None => self.height * angle.to_radians().tan(),
        }
    }

    /// The grip at `offset` from its base.
    fn at(&self, offset: f64) -> DVec3 {
        self.base + self.inward * offset
    }

    /// The angle (degrees) an offset gives, and the inset.
    fn angle_of(&self, offset: f64) -> f64 {
        (offset / self.height).atan().to_degrees()
    }

    fn inset_of(&self, offset: f64) -> f64 {
        offset / self.height * self.reach
    }
}

impl TaperTool {
    /// The angle saved, or the first one's.
    fn saved_angle(cx: &Cx<'_>) -> f64 {
        Some(cx.angle(ANGLE_OPTION)).filter(|a| *a != 0.0).unwrap_or(ANGLE)
    }

    /// Does the option keep the inset: as saved, the inset at first. **Why** the inset first
    /// (decided 2026-12-20): it follows a stretch, the part made longer keeping its taper.
    fn saved_by_inset(cx: &Cx<'_>) -> bool {
        cx.choice(SLOPE_OPTION) != Some(BY_ANGLE)
    }

    /// The inset saved, or the first one's.
    fn saved_inset(cx: &Cx<'_>) -> f64 {
        Some(cx.length(INSET_OPTION)).filter(|a| *a != 0.0).unwrap_or(INSET)
    }

    /// The angle the taper takes: the one typed or chosen (a node's own until then), else the
    /// option's.
    fn angle(&self, cx: &Cx<'_>) -> f64 {
        match Self::node(cx) {
            Some((_, _, op)) => self.angle.unwrap_or(op.angle),
            None => self.angle.unwrap_or_else(|| Self::saved_angle(cx)),
        }
    }

    /// The inset the taper takes, the same way (a node keeping its angle: the option's).
    fn inset(&self, cx: &Cx<'_>) -> f64 {
        match Self::node(cx).and_then(|(_, _, op)| op.inset) {
            Some(inset) => self.inset.unwrap_or(inset),
            None => self.inset.unwrap_or_else(|| Self::saved_inset(cx)),
        }
    }

    /// Does the taper keep its inset rather than its angle: as chosen (a node's own until
    /// then), else the option's.
    fn by_inset(&self, cx: &Cx<'_>) -> bool {
        self.by_inset.unwrap_or_else(|| match Self::node(cx) {
            Some((_, _, op)) => op.inset.is_some(),
            None => Self::saved_by_inset(cx),
        })
    }

    /// The taper's slope as its operation takes it: its angle, and its inset when kept.
    fn slope(&self, cx: &Cx<'_>) -> Slope {
        (self.angle(cx), self.by_inset(cx).then(|| self.inset(cx)))
    }

    /// The taper node open (the composition open is one): the path to what holds it, its id,
    /// its taper. The tool then picks its faces again rather than wrapping a body.
    fn node(cx: &Cx<'_>) -> Option<(EntityPath, Id, TaperOp)> {
        node_tool::open_node(cx, NodeOp::taper)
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
        let node = Self::node(cx);
        let sync = self.node.sync(node.as_ref().map(|(_, id, _)| *id), Self::raw(cx).is_some());
        match (sync, &node) {
            (sync @ (NodeSync::Opened | NodeSync::RawCame), Some((_, _, op))) => {
                (self.fixed, self.faces) = Self::load(cx, op).map_or((None, Vec::new()), |(f, fs)| (Some(f), fs));
                // Its children's result come later: a slope typed for it meanwhile kept.
                if matches!(sync, NodeSync::Opened) {
                    (self.angle, self.inset, self.by_inset) = (Some(op.angle), op.inset, Some(op.inset.is_some()));
                } else {
                    self.angle.get_or_insert(op.angle);
                    self.by_inset.get_or_insert(op.inset.is_some());
                    if self.inset.is_none() {
                        self.inset = op.inset;
                    }
                }
            }
            (NodeSync::Closed, _) => {
                self.fixed = None;
                self.faces.clear();
                (self.angle, self.inset, self.by_inset) = (None, None, None);
            }
            _ => {}
        }
        self.read_dots(cx);
        self.kernel_reach = cx.taper_limit.map(|l| l.height);
        // No node: the options', read again once let go (for the measurements box).
        if node.is_none() && self.by_inset.is_none() {
            (self.angle, self.inset, self.by_inset) =
                (Some(Self::saved_angle(cx)), Some(Self::saved_inset(cx)), Some(Self::saved_by_inset(cx)));
        }
    }

    /// The face under the cursor, whatever it is: on a node opened, of its children's result.
    fn face_at(cx: &Cx<'_>, px: DVec2) -> Option<FacePick> {
        let ray = cx.ray(px);
        if Self::node(cx).is_some() {
            let (_, mesh, t) = Self::raw(cx)?;
            let (face, point, normal) = crate::scene::ray_placed(mesh, &t, &ray)?;
            return Some(FacePick::new(cx.open_part_path()?, Piece::Shape, mesh, t, face, point, normal));
        }
        let hit = cx.scene.pick_inferable(&ray, |o| node_tool::keeps(cx, o))?;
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

    /// Every face of `fixed`'s owner that may lean: square to it (`normal`).
    fn squares(cx: &Cx<'_>, fixed: &FacePick, normal: DVec3) -> Vec<FacePick> {
        let Some(m) = Self::mesh_of(cx, fixed) else { return Vec::new() };
        let count = m.tri_face.iter().max().map_or(0, |f| *f + 1);
        (0..count)
            .filter(|&f| f != fixed.face)
            .map(|f| {
                let p = FacePick::new(fixed.path.clone(), fixed.piece, m, fixed.transform, f, DVec3::ZERO, DVec3::ZERO);
                FacePick { point: p.middle(), ..p }
            })
            .filter(|p| p.square_to(normal))
            .collect()
    }

    /// Every face of `fixed`'s owner that may lean all round it: square to it, bordering it
    /// (an edge between them; a face only reaching its plane, an island's, is not).
    fn all_round(cx: &Cx<'_>, fixed: &FacePick, normal: DVec3) -> Vec<FacePick> {
        Self::squares(cx, fixed, normal).into_iter().filter(|p| p.borders(fixed)).collect()
    }

    /// The dots and the wireframe read for the fixed face picked, once (its owner's mesh).
    fn read_dots(&mut self, cx: &Cx<'_>) {
        let key = self.fixed.as_ref().map(|f| (f.path.clone(), f.piece, f.face));
        if key == self.dots_of {
            return;
        }
        (self.dots, self.wire) = match &self.fixed {
            Some(f) => {
                let dots = f.flat.map_or(Vec::new(), |n| Self::squares(cx, f, n));
                let wire = Self::mesh_of(cx, f).map_or(Vec::new(), |m| {
                    let at = |p: &[f32; 3]| f.transform.transform_point3(m.origin + DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64));
                    m.edges.iter().flat_map(|l| l.windows(2).map(|w| (at(&w[0]), at(&w[1]))).collect::<Vec<_>>()).collect()
                });
                (dots, wire)
            }
            None => (Vec::new(), Vec::new()),
        };
        self.dots_of = key;
        self.dot_hover = None;
    }

    /// The dot `i`'s face: 0 the fixed one's, else `dots[i - 1]`.
    fn dot_face(&self, i: usize) -> Option<&FacePick> {
        if i == 0 { self.fixed.as_ref() } else { self.dots.get(i - 1) }
    }

    /// The dot under `px`.
    fn dot_at(&self, cx: &Cx<'_>, px: DVec2) -> Option<usize> {
        face_dots::dot_at(cx, self.dots.len() + 1, |i| Some(self.dot_face(i)?.dot()), px)
    }

    /// The face of dot `i` (not the fixed face's) taken, or let go.
    fn take(&mut self, i: usize, taking: bool) {
        let Some(f) = self.dot_face(i).filter(|_| i > 0).cloned() else { return };
        let taken = self.faces.iter().any(|p| p.same(&f));
        if taking && !taken {
            self.faces.push(f);
            self.node.change();
        } else if !taking && taken {
            self.faces.retain(|p| !p.same(&f));
            self.node.change();
        }
    }

    /// The second step (the fixed face picked): the faces taken by their dots — a click takes
    /// one or lets it go, a press dragged over them takes them or lets them go, the first
    /// deciding; on the fixed face's, a click lets it go, a double click takes all round it.
    fn input_dots(&mut self, input: &ToolInput, cx: &Cx<'_>) -> Vec<Command> {
        match input {
            ToolInput::Hover { px } => {
                self.grip_hot = self.over_grip(cx, *px);
                self.dot_hover = if self.grip_hot { None } else { self.dot_at(cx, *px) };
                self.hover = None;
                self.refused = None;
                // The grip on the face hovered.
                if let Some(i) = self.dot_hover.and_then(|i| self.dot_face(i)).and_then(|h| self.faces.iter().position(|f| f.same(h))) {
                    self.grip_face = Some(i);
                }
            }
            ToolInput::Click { px, .. } => match self.dot_at(cx, *px) {
                Some(0) => {
                    self.released = self.fixed.take();
                    self.faces.clear();
                    self.node.change();
                }
                Some(i) => {
                    let taking = !self.dot_face(i).is_some_and(|f| self.faces.iter().any(|p| p.same(f)));
                    self.take(i, taking);
                }
                // A node edited, a click on nothing: off its box, validated and left.
                None if self.node.on() && Self::face_at(cx, *px).is_none() => return vec![Command::LeaveNode(*px)],
                None => {}
            },
            // On a dot, the click before took its face; on the fixed face, the click before
            // picked it (the first step's): all round the fixed face with it.
            ToolInput::DoubleClick { px, .. } => {
                let Some(fixed) = self.fixed.clone() else { return Vec::new() };
                let dot = self.dot_at(cx, *px);
                let on_fixed = Self::face_at(cx, *px).is_some_and(|p| p.same(&fixed));
                if let Some(n) = fixed.flat.filter(|_| dot.is_some() || on_fixed) {
                    for f in Self::all_round(cx, &fixed, n) {
                        if !self.faces.iter().any(|p| p.same(&f)) {
                            self.faces.push(f);
                        }
                    }
                    if let Some(i) = dot {
                        self.take(i, true);
                    }
                    self.node.change();
                }
            }
            ToolInput::DragStart { px, .. } => {
                if let Some(i) = self.dot_at(cx, *px).filter(|&i| i > 0) {
                    let taking = !self.dot_face(i).is_some_and(|f| self.faces.iter().any(|p| p.same(f)));
                    self.take(i, taking);
                    self.dot_drag = Some((taking, *px));
                }
            }
            ToolInput::Drag { px } | ToolInput::DragEnd { px, .. } => {
                if let Some((taking, from)) = self.dot_drag {
                    let at = |i: usize| Some(self.dot_face(i)?.dot().0);
                    for i in face_dots::crossed(cx, self.dots.len() + 1, at, from, *px) {
                        self.take(i, taking);
                    }
                    self.dot_drag = matches!(input, ToolInput::Drag { .. }).then_some((taking, *px));
                }
            }
            _ => {}
        }
        Vec::new()
    }

    /// The dots drawn, the farthest first: the fixed face's magenta, a face taken blue, another
    /// grey; darker under the cursor, its face shaded on the source.
    fn draw_dots(&self, cx: &Cx<'_>, d: &mut Drawer<'_>) {
        let darker = |c: [f32; 4]| [c[0] * DOT_HOVER, c[1] * DOT_HOVER, c[2] * DOT_HOVER, c[3]];
        if let Some(f) = self.dot_hover.and_then(|i| self.dot_face(i)) {
            d.brush(Brush::new(translucent(FACES, 0.15)).over()).fill_triangles(&f.triangles);
        }
        // The farthest first: a nearer dot covers it.
        for i in face_dots::back_to_front(cx, self.dots.len() + 1, |i| Some(self.dot_face(i)?.dot().0)) {
            let Some(f) = self.dot_face(i) else { continue };
            let colour = match i {
                0 => FIXED,
                _ if self.faces.iter().any(|p| p.same(f)) => FACES,
                _ => DOT_OFF,
            };
            let colour = if self.dot_hover == Some(i) { darker(colour) } else { colour };
            let (at, normal) = f.dot();
            face_dots::draw_dot(d, at, normal, colour, colour);
        }
    }

    /// The face under the cursor the step takes, or why not.
    fn candidate(&self, cx: &Cx<'_>, px: DVec2) -> Result<Option<FacePick>, String> {
        let Some(p) = Self::face_at(cx, px) else { return Ok(None) };
        if let Some(source) = node_tool::linked(cx, p.piece) {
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

    /// The operation the picks make, with what its preview is drawn instead of.
    fn operation(&self, cx: &Cx<'_>) -> Option<BlendPreview> {
        let fixed = self.fixed.as_ref()?;
        if self.faces.is_empty() {
            return None;
        }
        let (angle, inset) = self.slope(cx);
        // An inset kept: the angle it gives (the shape's), whatever was typed before.
        let angle = inset.zip(self.reach()).map_or(angle, |(d, reach)| Self::angle_at(d, reach));
        let out = fixed.flat?;
        let picks_in = |to: DAffine3| std::iter::once(fixed).chain(&self.faces).map(|p| to.transform_point3(p.inside())).collect();
        // A node opened: its faces picked again, in its axes (the composition open's).
        if let Some((parent, node, _)) = Self::node(cx) {
            let to_node = cx.axes().inverse();
            let pull = -to_node.transform_vector3(out).normalize();
            let op = Operation::SetTaper {
                target: parent,
                occurrence: node,
                angle,
                inset,
                pull: Some(pull),
                picks: picks_in(to_node),
                scope: cx.part_scope,
            };
            return BlendPreview::in_node(cx, op);
        }
        let t = NodeTarget::of(cx, fixed.piece, &fixed.path, fixed.transform)?;
        let pull = -t.to_target.transform_vector3(out).normalize();
        let (target, bodies) = (t.target.clone(), t.bodies.clone());
        let picks = picks_in(t.to_target);
        let op = Operation::Taper { target, occurrences: bodies, angle, inset, pull, picks, scope: cx.part_scope };
        Some(t.preview(op))
    }

    /// The inset `d` kept, and the angle it gives the faces as they are: the angle is always
    /// the shape's, whichever measure is kept (switching measures changes no shape).
    fn set_inset(&mut self, d: f64) {
        self.inset = Some(d);
        if let Some(reach) = self.reach() {
            self.angle = Some(Self::angle_at(d, reach));
        }
    }

    /// The angle (degrees) the inset `d` gives faces reaching `reach` from the fixed face's
    /// plane: one formula, for the operation and the measures switched alike.
    fn angle_at(d: f64, reach: f64) -> f64 {
        (d / reach).atan().to_degrees()
    }

    /// How far the faces to lean reach from the fixed face's plane: the height an inset is
    /// measured at — the kernel's (`crates/kernel/src/node.rs`, on the B-rep) once it has given
    /// it with the steepest taper, else read on the display mesh meanwhile; none without them.
    fn reach(&self) -> Option<f64> {
        if let Some(h) = self.kernel_reach.filter(|h| *h > 0.0) {
            return Some(h);
        }
        let fixed = self.fixed.as_ref()?;
        let (o, pull) = (fixed.middle(), -fixed.flat?);
        let reach =
            self.faces.iter().flat_map(|f| f.outline.iter().flat_map(|&(a, b)| [a, b])).map(|p| (p - o).dot(pull)).fold(0.0, f64::max);
        (reach > 0.0).then_some(reach)
    }

    /// The slope grip's frame on the face `i` of `faces` (docs/tools/taper.md#the-slope-grip),
    /// `near` the cursor (a curved face's far end is long: the grip is on its point nearest).
    fn grip_frame(&self, i: usize, near: Option<DVec3>) -> Option<GripFrame> {
        let fixed = self.fixed.as_ref()?;
        let pull = -fixed.flat?;
        let o = fixed.middle();
        let height_of = |p: DVec3| (p - o).dot(pull);
        let reach = self.reach()?;
        let f = self.faces.get(i)?;
        let height = f.outline.iter().flat_map(|&(a, b)| [a, b]).map(height_of).fold(0.0, f64::max);
        let tolerance = 1e-6 * (1.0 + o.length() + height);
        if height <= tolerance {
            return None;
        }
        let far: Vec<(DVec3, DVec3)> =
            f.outline.iter().copied().filter(|&(a, b)| height_of(a) >= height - tolerance && height_of(b) >= height - tolerance).collect();
        let first = far.first()?;
        let base = match f.flat {
            // Flat: the middle of its far end, from end to end.
            Some(_) => {
                let u = (first.1 - first.0).normalize_or_zero();
                let ends = far.iter().flat_map(|&(a, b)| [a, b]);
                let (lo, hi) = ends.fold((f64::MAX, f64::MIN), |(lo, hi), p| (lo.min(p.dot(u)), hi.max(p.dot(u))));
                first.0 + u * ((lo + hi) / 2.0 - first.0.dot(u))
            }
            None => {
                let near = near.unwrap_or(f.point);
                let d = |&(a, b): &(DVec3, DVec3)| ((a + b) / 2.0).distance(near);
                far.iter().min_by(|x, y| d(x).total_cmp(&d(y))).map(|&(a, b)| (a + b) / 2.0)?
            }
        };
        // Its outward normal there (its triangle's nearest, a curved face's), square to the pull.
        let outward = f.flat.or_else(|| {
            let t = f.triangles.chunks_exact(3).min_by(|a, b| {
                let d = |t: &[DVec3]| ((t[0] + t[1] + t[2]) / 3.0).distance(base);
                d(a).total_cmp(&d(b))
            })?;
            (t[1] - t[0]).cross(t[2] - t[0]).try_normalize()
        })?;
        let inward = -(outward - pull * outward.dot(pull)).try_normalize()?;
        let far = if f.flat.is_some() { far } else { Vec::new() };
        Some(GripFrame { pivot: base - pull * height, base, inward, height, reach, far })
    }

    /// The face the slope grip is on, the grip held's or the last hovered (the first face at
    /// first), and its frame.
    fn grip(&self) -> Option<(usize, GripFrame)> {
        if self.faces.is_empty() {
            return None;
        }
        let i = self.grip_face.filter(|&i| i < self.faces.len()).unwrap_or(0);
        Some((i, self.grip_frame(i, self.hover.as_ref().map(|h| h.point))?))
    }

    /// Is the cursor at `px` over the slope grip?
    fn over_grip(&self, cx: &Cx<'_>, px: DVec2) -> bool {
        let Some((_, g)) = self.grip() else { return false };
        let at = g.at(g.offset(self.slope(cx)));
        cx.camera.project(at, cx.size).is_some_and(|p| p.distance(px) <= GRIP_PX)
    }

    /// The slope the grip dragged to `px` gives, and what inferred it took: as Stretch's grips,
    /// what tells a place along its way (a vertex, a guide point, where curves cross, an edge
    /// or a line across it, a face facing it: [`Inference::tells_place_along`]) projected on
    /// it, exactly; else the cursor's, snapped (0.5°, 1 mm). Stopping at the steepest that builds once known (snapped to it near it on
    /// screen); none at nought.
    fn dragged(&self, cx: &Cx<'_>, px: DVec2) -> Option<(Slope, Option<Inference>)> {
        let (_, g) = self.grip()?;
        // Not on what is tapered (its body, in a part open), as Stretch does not on what it
        // stretches: its source's edges lie on the grip's way, at nought. Whether its preview
        // has come or not: what is inferred does not change as the kernel computes.
        let own = self.fixed.as_ref().map(|f| (&f.path, f.piece));
        let keep = |w: &crate::scene::Owner<'_>| own.is_none_or(|(path, piece)| !(w.path == path && w.piece == piece));
        // A place at nought (a line across the grip's foot, the red axis along a face's) is no
        // slope: the cursor's instead, rather than the grip held where it was.
        let snapped = cx
            .infer(px, keep, None)
            .filter(|i| i.tells_place_along(g.inward))
            .filter(|i| (i.point - g.base).dot(g.inward).abs() > 1e-6 * (1.0 + g.height));
        let by_inset = self.by_inset(cx);
        let step = |x: f64, step: f64| (x / step).round() * step;
        let (offset, mut value) = match &snapped {
            // To a ten-thousandth: the points along an edge (meshes in single precision) give
            // one value, the preview asked once.
            Some(i) => {
                let offset = (i.point - g.base).dot(g.inward);
                (offset, step(if by_inset { g.inset_of(offset) } else { g.angle_of(offset) }, SNAPPED_STEP))
            }
            None => {
                let offset = (cx.ray(px).closest_on_line(g.base, g.inward) - g.base).dot(g.inward);
                (offset, if by_inset { step(g.inset_of(offset), INSET_STEP) } else { step(g.angle_of(offset), ANGLE_STEP) })
            }
        };
        let mut snapped = snapped;
        if let Some(l) = cx.taper_limit {
            let limit = if by_inset { l.inset } else { l.angle };
            let stop = g.at(if by_inset { g.offset((0.0, Some(l.inset))) } else { g.offset((l.angle, None)) });
            let near = cx.camera.project(stop, cx.size).is_some_and(|p| p.distance(px) <= SNAP_PX);
            if limit.signum() == offset.signum() && (near || value.abs() > limit.abs()) {
                value = limit;
                snapped = None;
            }
        }
        if value == 0.0 || (!by_inset && value.abs() >= STEEPEST) {
            return None;
        }
        let slope = if by_inset { (g.angle_of(g.offset((0.0, Some(value)))), Some(value)) } else { (value, None) };
        Some((slope, snapped))
    }

    /// The slope grip held moved to `px`: the angle or the inset it gives, the tool's.
    fn drag_to(&mut self, cx: &Cx<'_>, px: DVec2) {
        self.snap = None;
        if let Some(((angle, inset), snap)) = self.dragged(cx, px) {
            self.snap = snap;
            self.angle = Some(angle);
            if inset.is_some() {
                self.inset = inset;
            }
        }
    }

    /// The slope grip let go: its value the option's (the next taper's), or the node's.
    fn release(&mut self, cx: &Cx<'_>) -> Vec<Command> {
        if self.held.take().is_none() {
            return Vec::new();
        }
        if self.by_inset(cx) {
            self.node.typed(INSET_OPTION, OptionValue::Length(self.inset(cx)))
        } else {
            self.node.typed(ANGLE_OPTION, OptionValue::Angle(self.angle(cx)))
        }
    }

    /// The slope grip drawn: lit when hovered or held, a half moon at the steepest that builds;
    /// always with what it measures — the angle between the face's place and the face through
    /// it at the fixed face, or the inset at the far end — and the way it runs to that
    /// steepest; held, a flat face's far end where it goes.
    fn draw_grip(&self, cx: &Cx<'_>, d: &mut Drawer<'_>) {
        let Some((_, g)) = self.grip() else { return };
        let slope = self.slope(cx);
        let by_inset = slope.1.is_some();
        let offset = g.offset(slope);
        let at = g.at(offset);
        let limit = cx.taper_limit.filter(|l| l.angle.signum() == offset.signum());
        let at_limit = limit.is_some_and(|l| if by_inset { slope.1 == Some(l.inset) } else { slope.0 == l.angle });
        let lit = self.grip_hot || self.held.is_some();
        {
            let pen = Pen::dimension(FACES);
            // The way the grip runs, to the steepest that builds, marked across.
            let stop = limit.map(|l| g.at(g.offset(if by_inset { (0.0, Some(l.inset)) } else { (l.angle, None) })));
            d.pen(pen.dashed()).segments([(g.base, stop.unwrap_or(at))]);
            if let Some(s) = stop {
                let across = (g.base - g.pivot).normalize() * d.px(s, 6.0);
                d.pen(Pen::new(FACES).over()).segments([(s - across, s + across)]);
            }
            let text = |v: String| if at_limit { t!("option_bar.limit", value = v) } else { v };
            if by_inset {
                // A dimension past the far end, its extension lines from the face's place and the
                // grip: the grip clear of its value however short.
                let inset = g.inset_of(offset);
                let past = (g.base - g.pivot).normalize() * d.px(g.base, DIMENSION_PX);
                let (a, b) = (g.base + past, at + past);
                d.pen(pen).segments([(g.base, a + past * 0.3), (at, b + past * 0.3), (a, b)]);
                d.label(a, b, text(crate::vcb::format(inset.abs(), cx.units())), FACES, Some(0), false);
            } else {
                d.pen(pen.dashed()).segments([(g.pivot, g.base)]);
                d.pen(pen).segments([(g.pivot, at)]);
                let (u, v) = ((g.base - g.pivot).normalize(), (at - g.pivot).normalize());
                let r = (g.height * 0.5).min(d.px(g.pivot, ARC_PX));
                if let Some(axis) = u.cross(v).try_normalize() {
                    d.pen(pen).arc(g.pivot, axis, u * r, u.angle_between(v), 0.05);
                }
                d.label(
                    g.pivot + u * r,
                    g.pivot + v * r,
                    text(crate::vcb::format_angle(slope.0.abs().to_radians())),
                    FACES,
                    Some(0),
                    false,
                );
            }
            // Held: a flat face's far end where the grip takes it, at once.
            if self.held.is_some() {
                let moved = |p: DVec3| p + g.inward * offset;
                d.pen(Pen::new(FACES).dashed().over()).segments(g.far.iter().map(|&(a, b)| (moved(a), moved(b))));
            }
        }
        let shape = if at_limit { super::PointShape::Half } else { super::PointShape::Round };
        lit_grip(d, at, 4.0, shape, FACES, lit);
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

impl Tool for TaperTool {
    fn kind(&self) -> ToolKind {
        ToolKind::Taper
    }

    fn option_default(&self, key: &str) -> Option<f64> {
        option_default(key)
    }

    /// On a node open: its faces and its slope at once, for the bar and the measurements box;
    /// else the options'.
    fn started(&mut self, cx: &Cx<'_>) {
        self.sync(cx);
    }

    fn input(&mut self, input: &ToolInput, cx: &Cx<'_>) -> Vec<Command> {
        self.sync(cx);
        // The slope grip (docs/tools/taper.md#the-slope-grip): held, it follows the cursor, a
        // click or the button released lets it go, a value typed takes its place and lets it go
        // (as typed, below); under the cursor, a click or a drag takes it.
        if matches!(input, ToolInput::Value(_)) {
            self.held = None;
        }
        match (input, self.held.as_ref().map(|h| h.drag)) {
            (ToolInput::Hover { px } | ToolInput::Drag { px }, Some(_)) => {
                self.drag_to(cx, *px);
                return Vec::new();
            }
            (ToolInput::Click { .. } | ToolInput::DoubleClick { .. }, Some(false)) | (ToolInput::DragEnd { .. }, Some(true)) => {
                return self.release(cx);
            }
            (ToolInput::Click { px, .. } | ToolInput::DragStart { px, .. }, None) if self.over_grip(cx, *px) => {
                let drag = matches!(input, ToolInput::DragStart { .. });
                self.held = Some(Held { drag, before: (self.angle, self.inset) });
                if self.node.on() {
                    self.node.change();
                }
                return Vec::new();
            }
            _ => {}
        }
        // The fixed face let go by a click on its dot: a double click there takes it again, with
        // all round it.
        let released = self.released.take();
        if let (ToolInput::DoubleClick { .. }, Some(f)) = (input, released)
            && let Some(n) = f.flat
        {
            self.faces = Self::all_round(cx, &f, n);
            self.fixed = Some(f);
            self.node.change();
            self.read_dots(cx);
            return Vec::new();
        }
        if self.fixed.is_some()
            && matches!(
                input,
                ToolInput::Hover { .. }
                    | ToolInput::Click { .. }
                    | ToolInput::DoubleClick { .. }
                    | ToolInput::DragStart { .. }
                    | ToolInput::Drag { .. }
                    | ToolInput::DragEnd { .. }
            )
        {
            let out = self.input_dots(input, cx);
            self.read_dots(cx);
            return out;
        }
        match input {
            ToolInput::Hover { px } => {
                self.grip_hot = false;
                (self.hover, self.refused) = match self.candidate(cx, *px) {
                    Ok(p) => (p, None),
                    Err(why) => (None, Some(why)),
                };
            }
            // The first step: the fixed face, clicked on the part.
            ToolInput::Click { px, .. } => match self.candidate(cx, *px) {
                Ok(Some(p)) => {
                    self.fixed = Some(p);
                    self.node.change();
                    self.read_dots(cx);
                }
                // A node edited, a click on nothing: off its box, validated and left.
                Ok(None) if self.node.on() => return vec![Command::LeaveNode(*px)],
                Ok(None) => {}
                Err(why) => return vec![super::refuse(why)],
            },
            // A double click on the face: it, with all round it.
            ToolInput::DoubleClick { px, .. } => {
                if let Ok(Some(p)) = self.candidate(cx, *px)
                    && let Some(n) = p.flat
                {
                    self.faces = Self::all_round(cx, &p, n);
                    self.fixed = Some(p);
                    self.node.change();
                    self.read_dots(cx);
                }
            }
            ToolInput::Value(VcbValue::Angle(a)) => {
                let a = a.to_degrees();
                if a != 0.0 && a.abs() < STEEPEST {
                    self.angle = Some(a);
                    // A node's angle changed: its own, not the tool's.
                    return self.node.typed(ANGLE_OPTION, OptionValue::Angle(a));
                }
            }
            // The inset, signed (negative: flaring), while it is kept.
            ToolInput::Value(VcbValue::Lengths(v)) => {
                if let Some(&d) = v.first().filter(|d| d.is_finite() && **d != 0.0) {
                    self.set_inset(d);
                    return self.node.typed(INSET_OPTION, OptionValue::Length(d));
                }
            }
            ToolInput::Key { key: Key::Enter, .. } => {
                // A node edited: applied, then closed.
                if let Some(out) = node_tool::entered(self, cx) {
                    return out;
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
            // The fixed face picked: the source in wireframe over its preview, the fixed face's
            // outline bold (docs/tools/taper.md#picking-the-faces).
            if let Some(f) = &self.fixed {
                d.pen(Pen::new(SOURCE_EDGE).over()).segments(self.wire.iter().copied());
                d.pen(Pen::new(FIXED).bold().over()).segments(f.outline.iter().copied());
            }
            // The fixed face to pick, under the cursor.
            if let Some(h) = self.hover.as_ref().filter(|_| self.fixed.is_none()) {
                d.brush(Brush::new(translucent(FIXED, 0.25)).over()).fill_triangles(&h.triangles);
            }
            // The pull, in the fixed face's colour, dashed where the solid hides it.
            if let Some((a, b)) = self.pull_arrow(cx) {
                d.pen(Pen::new(FIXED).x_ray()).edge(a, b, Ends::End);
            }
            if self.fixed.is_some() {
                self.draw_dots(cx, &mut d);
            }
            self.draw_grip(cx, &mut d);
        }
        if self.held.is_some() {
            preview.inference = self.snap.clone();
        }
        node_tool::previewed(&mut preview, self.operation(cx), self.refused.as_ref());
        preview
    }

    /// Its steps' hints, the value typed named: the angle, or the inset while it is kept.
    fn status(&self) -> String {
        let value = if self.by_inset == Some(true) { t!("tool.taper.hint.inset") } else { t!("tool.taper.hint.angle") };
        if self.held.is_some() || self.grip_hot {
            return t!("tool.taper.hint.grip", value = value);
        }
        match (&self.fixed, self.faces.is_empty()) {
            (None, _) => t!("tool.taper.hint.fixed", value = value),
            (Some(_), true) => t!("tool.taper.hint.faces", value = value),
            (Some(_), false) => t!("tool.taper.hint.validate", value = value),
        }
    }

    /// The angle, or the inset while it is kept.
    fn vcb(&self) -> Option<Vcb> {
        Some(match self.by_inset {
            Some(true) => Vcb::new(t!("tool.taper.option.inset"), VcbKind::Lengths(vec![self.inset.unwrap_or(INSET)])),
            _ => Vcb::new(t!("tool.taper.vcb"), VcbKind::Angle(self.angle.unwrap_or(ANGLE).to_radians())),
        })
    }

    fn busy(&self) -> bool {
        self.node.busy(self.fixed.is_some())
    }

    /// What the taper keeps, then its angle or its inset, in the bar: the tool's (saved: the
    /// next taper takes them again), or on a node open the node's own (not saved).
    fn options(&self, cx: &Cx<'_>) -> Vec<ToolOption> {
        let saved = Self::node(cx).is_none();
        let choice = |value: &'static str, label: String, tip: String, icon| OptionChoice { value, label, tip, icon: Some(icon) };
        let by_inset = self.by_inset(cx);
        let slope = ToolOption {
            key: SLOPE_OPTION,
            label: t!("tool.taper.option.slope"),
            tip: t!("tool.taper.option.slope_tip"),
            value: OptionValue::Choice(if by_inset { BY_INSET } else { BY_ANGLE }.into()),
            choices: vec![
                choice(BY_ANGLE, t!("tool.taper.option.by_angle"), t!("tool.taper.option.by_angle_tip"), "slope_angle"),
                choice(BY_INSET, t!("tool.taper.option.by_inset"), t!("tool.taper.option.by_inset_tip"), "slope_inset"),
            ],
            saved,
            icon: None,
            swatch: None,
        };
        let (key, label, tip, value) = if by_inset {
            (INSET_OPTION, t!("tool.taper.option.inset"), t!("tool.taper.option.inset_tip"), OptionValue::Length(self.inset(cx)))
        } else {
            (ANGLE_OPTION, t!("tool.taper.vcb"), t!("tool.taper.option.angle_tip"), OptionValue::Angle(self.angle(cx)))
        };
        vec![slope, ToolOption { key, label, tip, value, choices: Vec::new(), saved, icon: None, swatch: None }]
    }

    fn set_option(&mut self, key: &str, value: &OptionValue) {
        match (key, value) {
            (ANGLE_OPTION, OptionValue::Angle(a)) if *a != 0.0 && a.abs() < STEEPEST => self.angle = Some(*a),
            (INSET_OPTION, OptionValue::Length(d)) if d.is_finite() && *d != 0.0 => self.set_inset(*d),
            (SLOPE_OPTION, OptionValue::Choice(c)) => {
                let by_inset = c == BY_INSET;
                // The other measure of the same slope, at the faces' height (as the kernel
                // takes an inset): the value typed follows from one to the other.
                if self.by_inset != Some(by_inset)
                    && let Some(reach) = self.reach()
                {
                    // The shape unchanged, its preview kept: the other measure of it.
                    match (by_inset, self.angle, self.inset) {
                        (true, Some(a), _) => self.inset = Some(reach * a.to_radians().tan()),
                        (false, _, Some(d)) => self.angle = Some(Self::angle_at(d, reach)),
                        _ => {}
                    }
                }
                self.by_inset = Some(by_inset);
            }
            _ => return,
        }
        // Typed in the bar while the grip is held: it takes the grip's place.
        self.held = None;
        // On a node: its own slope changed, to validate.
        if self.node.on() {
            self.node.change();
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
        self.node.busy(self.fixed.is_some() && !self.faces.is_empty())
    }

    fn leave(&mut self) {
        self.hover = None;
        self.refused = None;
        self.grip_hot = false;
        self.dot_hover = None;
    }

    /// The faces let go, then the fixed face; a node's, its own taken again (its changes
    /// undone): read again from its children's result.
    fn back(&mut self) {
        // The grip held: the slope as it was.
        if let Some(h) = self.held.take() {
            (self.angle, self.inset) = h.before;
            return;
        }
        if self.node.on() {
            self.node.back();
            (self.angle, self.inset, self.by_inset) = (None, None, None);
        } else if self.faces.is_empty() {
            self.fixed = None;
        } else {
            self.faces.clear();
        }
    }

    fn reset(&mut self) {
        (self.grip_face, self.grip_hot, self.held, self.snap) = (None, false, None, None);
        (self.dot_hover, self.dot_drag, self.released) = (None, None, None);
        self.fixed = None;
        self.faces.clear();
        self.hover = None;
        self.refused = None;
        self.node.reset();
        (self.angle, self.inset, self.by_inset) = (None, None, None);
    }
}

impl NodeTool for TaperTool {
    fn edit(&mut self) -> &mut NodeEdit {
        &mut self.node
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
        Ok(Some(Operation::DissolveNode { target, occurrence: body, scope: cx.part_scope }))
    }
}
