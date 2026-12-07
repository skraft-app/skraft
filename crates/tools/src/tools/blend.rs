//! « Arrondir » and « Chanfreiner » (docs/tools/rounds.md): edges of one body of the open part,
//! or of a closed part's shape, picked one by one (a double click: their tangent chain), the
//! size typed; the kernel previews the result, Enter applies it — a body node wrapping that
//! body, or the part's bodies (docs/decisions/0042-body-nodes-operators.md).

use glam::{DAffine3, DVec3};
use skraft_i18n::t;
use skraft_model::kernel::names::{Blend, BlendOp, Section, Side, edges_named};
use skraft_model::{EntityPath, Id, Operation, RawCache};

use super::{Command, Cx, Key, OptionChoice, OptionValue, Preview, Steps, Tool, ToolInput, ToolKind, ToolOption, alt_key};
use crate::draw::{Color, Pen, ThemeColor};
use crate::infer::{EdgeFace, EdgeHit, EdgesOn, edge_at, edge_faces, tangent_chain};
use crate::scene::{Owner, Piece};
use crate::vcb::{Vcb, VcbKind, VcbValue};

/// What the preview of a round shows (the editor has the kernel compute it,
/// docs/tools/rounds.md): the operation, and what its result is drawn instead of.
#[derive(Clone, Debug, PartialEq)]
pub struct BlendPreview {
    pub op: Operation,
    /// The closed part's occurrence drawn otherwise, at `world`; or, in the open part, the body.
    pub path: EntityPath,
    pub body: Option<Id>,
    pub world: DAffine3,
}

/// The round and chamfer tools.
pub struct BlendTool {
    blend: Blend,
    /// The radius or the distance (mm).
    size: f64,
    hover: Option<EdgeHit>,
    /// Why the edge under the cursor is not taken: a linked body's, its source named
    /// (docs/model/bodies.md#links).
    refused: Option<String>,
    /// The edges picked, all of one body or one part (in a node opened, of its children's
    /// result).
    picks: Vec<EdgeHit>,
    /// The node opened whose edges the picks were loaded from (docs/tools/rounds.md), whether
    /// they (or its size) were changed since, and whether its children's result was there to
    /// load them from (it may come after the node is opened).
    loaded: Option<Id>,
    changed: bool,
    raw_loaded: bool,
    /// The node's size was typed here: `size` is what it will take. Else `size` follows the
    /// node's, which the entity info may change while the tool is on.
    size_typed: bool,
    /// The node's section changed here (in the bar): what it will take, else its own.
    section_typed: Option<Section>,
    /// The side of each edge picked, by its id (docs/tools/rounds.md#the-section): the outward
    /// normal of the face the cursor was on when it was clicked (world), and whether it was
    /// flipped since.
    sides: Vec<(u32, Option<DVec3>, bool)>,
    /// The section measures its edges from a side (for the status bar), and a chamfer's second
    /// distance and angle (degrees) as the bar shows them: the tool's, or the node's.
    sided: bool,
    second: f64,
    angle: f64,
    /// The faces of the edges picked or hovered, by edge id, read on their mesh once
    /// (docs/tools/rounds.md#the-section): what the arrows run along.
    faces: Vec<(u32, Option<[EdgeFace; 2]>)>,
    /// The outward normal of the face under the cursor: the side a click would take.
    hover_facing: Option<DVec3>,
}

/// The size option (saved per tool): the radius, the distance.
pub const SIZE_OPTION: &str = "size";

/// The size a round or a chamfer starts with (mm).
const SIZE: f64 = 2.0;

/// The section option (saved per tool): a round's circular or continuous, a chamfer's equal,
/// by two distances or by a distance and an angle (docs/tools/rounds.md#the-section).
pub const SECTION_OPTION: &str = "section";
pub const CIRCULAR: &str = "circular";
pub const CONTINUOUS: &str = "continuous";
pub const EQUAL: &str = "equal";
pub const DISTANCES: &str = "distances";
pub const ANGLE: &str = "angle";
/// Below this cosine between a face's normal and the view (about 80°), the face is seen edge
/// on: not the one the user points at.
const GRAZING: f64 = 0.17;

/// The room a value takes on screen (pixels): an arrow at least this long has it written at
/// its middle, a shorter one past its tip.
const LABEL_PX: f64 = 32.0;
/// The dot ending each line (pixels, its radius).
const DOT_PX: f32 = 2.5;

/// A chamfer's second distance (mm) and its angle (degrees), saved per tool.
pub const SECOND_OPTION: &str = "second";
pub const ANGLE_OPTION: &str = "angle";
/// What they start with.
const SECOND: f64 = 4.0;
const ANGLE_DEGREES: f64 = 30.0;

/// The choice's value of `section`.
fn section_value(section: Section, blend: Blend) -> &'static str {
    match (section, blend) {
        (Section::Continuous, _) => CONTINUOUS,
        (Section::Distances(_), _) => DISTANCES,
        (Section::Angle(_), _) => ANGLE,
        (Section::Plain, Blend::Round) => CIRCULAR,
        (Section::Plain, Blend::Chamfer) => EQUAL,
    }
}

impl BlendTool {
    pub fn new(blend: Blend) -> Self {
        BlendTool {
            blend,
            size: SIZE,
            hover: None,
            refused: None,
            picks: Vec::new(),
            loaded: None,
            changed: false,
            raw_loaded: false,
            size_typed: false,
            section_typed: None,
            sides: Vec::new(),
            sided: false,
            second: SECOND,
            angle: ANGLE_DEGREES,
            faces: Vec::new(),
            hover_facing: None,
        }
    }

    /// The faces of `e`, read once on its mesh (the open node's children's result, or its shape
    /// or body), kept by its id.
    fn note_faces(&mut self, cx: &Cx<'_>, e: &EdgeHit) {
        if self.faces.iter().any(|(id, _)| *id == e.edge) {
            return;
        }
        let mesh = if Self::node(cx).is_some() { cx.scene.node_raw_mesh() } else { cx.scene.inferable_mesh(&e.path, e.piece) };
        self.faces.push((e.edge, mesh.and_then(|m| edge_faces(m, e))));
    }

    /// The face the cursor is on at `px`, its outward normal; seen edge on (a side face square
    /// to the view, on the edge itself), the way the view looks: the face turned to it.
    fn facing_at(cx: &Cx<'_>, px: glam::DVec2) -> DVec3 {
        let ray = cx.camera.ray(px, cx.size);
        let hit = cx.scene.pick_inferable(&ray, |o| Self::keeps(cx, o)).map(|h| h.normal);
        hit.filter(|n| n.dot(-ray.dir) > GRAZING).unwrap_or(-ray.dir)
    }

    /// The arrows of an edge at its middle `at` — a line ended by a dot, its value written small:
    /// along its first face, its size; along the
    /// other, the second distance (or the leg the angle makes, written as the angle). As long as
    /// what they measure; each value written at its middle when there is room ([`LABEL_PX`]),
    /// else past its tip.
    fn arrows(&self, d: &mut crate::draw::Drawer<'_>, cx: &Cx<'_>, at: DVec3, faces: (EdgeFace, EdgeFace), size: f64, section: Section) {
        let units = &cx.doc.settings().units;
        let (along, label) = match section {
            Section::Distances(v) => (v, crate::vcb::format(v, units)),
            Section::Angle(a) => (size * a.tan().abs(), crate::vcb::format_angle(a)),
            _ => return,
        };
        let room = d.px(at, LABEL_PX);
        for (face, length, text) in [(faces.0, size, crate::vcb::format(size, units)), (faces.1, along, label)] {
            let tip = at + face.into * length;
            // A line and a dot at its end, seen however short it is.
            d.pen(Pen::new(Color::Rgba(super::INK)).over()).line(at, tip);
            d.grip(tip, DOT_PX, Some(super::INK), None, super::PointShape::Round);
            match length >= room {
                true => d.small_label(at, tip, text, super::INK),
                // Too short to hold it: written past the dot, the line left seen.
                false => d.small_label(tip, tip + face.into * room, text, super::INK),
            };
        }
    }

    /// Of the two faces of the edge `id`, which takes the first distance: the one facing the
    /// way given most, the other when flipped. None when its faces or its side are not known
    /// here (an edge of a node loaded: its side is its name's).
    fn first_face(&self, id: u32, facing: Option<DVec3>, flip: bool) -> Option<(EdgeFace, EdgeFace)> {
        let [a, b] = self.faces.iter().find(|(e, _)| *e == id)?.1?;
        let facing = facing?;
        let a_first = a.normal.dot(facing) >= b.normal.dot(facing);
        Some(if a_first != flip { (a, b) } else { (b, a) })
    }

    /// The section saved for the tool, its second distance or angle from their own options.
    fn saved_section(&self, cx: &Cx<'_>) -> Section {
        let second = Some(cx.length(SECOND_OPTION)).filter(|v| *v > 0.0).unwrap_or(SECOND);
        let angle = Some(cx.angle(ANGLE_OPTION)).filter(|v| *v > 0.0 && *v < 180.0).unwrap_or(ANGLE_DEGREES);
        match (self.blend, cx.choice(SECTION_OPTION)) {
            (Blend::Round, Some(CONTINUOUS)) => Section::Continuous,
            (Blend::Chamfer, Some(DISTANCES)) => Section::Distances(second),
            (Blend::Chamfer, Some(ANGLE)) => Section::Angle(angle.to_radians()),
            _ => Section::Plain,
        }
    }

    /// The section the operation takes: on a node open, the one changed here or its own; else
    /// the tool's.
    fn section(&self, cx: &Cx<'_>) -> Section {
        match Self::node(cx) {
            Some((_, _, op)) => self.section_typed.unwrap_or(op.section),
            None => self.saved_section(cx),
        }
    }

    /// The sides of the picks, in the axes `to` takes the world to; none when none was given.
    fn sides_of(&self, to: &DAffine3) -> Vec<Side> {
        let sides: Vec<Side> = self
            .picks
            .iter()
            .map(|p| match self.sides.iter().find(|(e, ..)| *e == p.edge) {
                Some((_, facing, flip)) => Side { facing: facing.map(|n| to.transform_vector3(n).normalize().to_array()), flip: *flip },
                None => Side::default(),
            })
            .collect();
        if sides.iter().all(|s| *s == Side::default()) { Vec::new() } else { sides }
    }

    /// The body node open (the composition open is one), a round's or a chamfer's: the path to what
    /// holds it, its id, its operation. The tool then picks its edges again rather than
    /// wrapping a body.
    pub(crate) fn node(cx: &Cx<'_>) -> Option<(EntityPath, Id, BlendOp)> {
        let (&node, above) = cx.open_composition.split_last()?;
        let parent = cx.open_part_path()?.in_composition(above.to_vec());
        let (_, p, _) = cx.doc.resolve_container(&parent).ok()?;
        let op = p.body(node).and_then(|b| p.def_of(b).op())?.blend()?.clone();
        Some((parent, node, op))
    }

    /// The open node's children's result and its edges, in the node's axes, once they are there.
    fn raw_edges<'a>(cx: &'a Cx<'_>, path: &'a EntityPath) -> Option<(&'a RawCache, EdgesOn<'a>)> {
        let (raw, snaps) = cx.scene.node_raw()?;
        Some((raw, EdgesOn { snaps, path, transform: cx.axes() }))
    }

    /// The node's edges as they are, on its children's result: an edge between two children
    /// lies on neither of them as shown.
    pub(crate) fn load(cx: &Cx<'_>, op: &BlendOp) -> Vec<EdgeHit> {
        let Some(path) = cx.open_part_path() else { return Vec::new() };
        let Some((raw, on)) = Self::raw_edges(cx, &path) else { return Vec::new() };
        let to_world = cx.axes();
        let mut out: Vec<EdgeHit> = Vec::new();
        for e in &op.edges {
            let hits = on.with_ids(&edges_named(raw.solid.record(), &raw.faces, &e.name));
            if e.near.is_empty() {
                out.extend(hits);
            } else {
                for q in &e.near {
                    let q = to_world.transform_point3(DVec3::from_array(*q));
                    if let Some(h) = hits.iter().min_by(|x, y| x.middle.distance(q).total_cmp(&y.middle.distance(q))) {
                        out.push(h.clone());
                    }
                }
            }
        }
        out
    }

    /// The picks follow the node opened: its edges loaded when it is, let go when it closes.
    fn sync(&mut self, cx: &Cx<'_>) {
        let node = Self::node(cx);
        match &node {
            // Its edges, as they are.
            Some((_, id, op)) if self.loaded != Some(*id) => {
                self.picks = Self::load(cx, op);
                self.raw_loaded = cx.scene.node_raw().is_some();
                self.loaded = Some(*id);
                self.changed = false;
                self.size_typed = false;
                self.section_typed = None;
                self.sides.clear();
            }
            // Its children's result come since it was opened: its edges known only now.
            Some((_, _, op)) if self.awaits_raw(cx) => {
                self.picks = Self::load(cx, op);
                self.raw_loaded = true;
            }
            None if self.loaded.is_some() => {
                self.picks.clear();
                self.sides.clear();
                self.loaded = None;
                self.changed = false;
                self.size_typed = false;
                self.section_typed = None;
            }
            _ => {}
        }
        if let Some((_, _, op)) = &node {
            self.size = self.node_size(op);
        }
        let section = self.section(cx);
        self.sided = section.sided();
        let saved = self.saved_section(cx);
        (self.second, self.angle) = (SECOND, ANGLE_DEGREES);
        for s in [saved, section] {
            match s {
                Section::Distances(d) => self.second = d,
                Section::Angle(a) => self.angle = a.to_degrees(),
                _ => {}
            }
        }
        if node.is_none() {
            self.second = Some(cx.length(SECOND_OPTION)).filter(|v| *v > 0.0).unwrap_or(self.second);
            self.angle = Some(cx.angle(ANGLE_OPTION)).filter(|v| *v > 0.0).unwrap_or(self.angle);
        }
    }

    /// The section `value` (a choice's) makes with the second distance and angle shown.
    fn section_of(&self, value: &str) -> Section {
        match (self.blend, value) {
            (Blend::Round, CONTINUOUS) => Section::Continuous,
            (Blend::Chamfer, DISTANCES) => Section::Distances(self.second),
            (Blend::Chamfer, ANGLE) => Section::Angle(self.angle.to_radians()),
            _ => Section::Plain,
        }
    }

    /// The size the node `op` is edited to: the one typed here, else its own.
    fn node_size(&self, op: &BlendOp) -> f64 {
        if self.size_typed { self.size } else { op.size }
    }

    /// Has the node's children's result come since its edges were loaded?
    fn awaits_raw(&self, cx: &Cx<'_>) -> bool {
        !self.raw_loaded && cx.scene.node_raw().is_some()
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

    /// The edge under the cursor: in a node opened, of its children's result; else, once one
    /// is picked, only of its body or part — the others still hiding what lies behind them.
    fn edge(&self, cx: &Cx<'_>, px: glam::DVec2) -> Option<EdgeHit> {
        if Self::node(cx).is_some() {
            let path = cx.open_part_path()?;
            let (_, on) = Self::raw_edges(cx, &path)?;
            return on.at(cx.scene, cx.camera, cx.size, px, &|o| Self::keeps(cx, o));
        }
        let first = self.picks.first().filter(|_| self.loaded.is_none());
        let keep = |o: &Owner<'_>| {
            Self::keeps(cx, o) && Self::linked(cx, o).is_none() && first.is_none_or(|f| *o.path == f.path && o.piece == f.piece)
        };
        edge_at(cx.scene, cx.camera, cx.size, px, &keep, &|o| Self::keeps(cx, o))
    }

    /// The source's name, if `o` is a linked body of the open part: its edges follow their
    /// source, never rounded (docs/model/bodies.md#links).
    fn linked(cx: &Cx<'_>, o: &Owner<'_>) -> Option<String> {
        match o.piece {
            Piece::Blank(id) | Piece::Tool(id) => cx.linked_body(id),
            _ => None,
        }
    }

    /// Why no edge is taken at `px`: the linked body whose edge is there, its source named.
    fn refusal(cx: &Cx<'_>, px: glam::DVec2) -> Option<String> {
        if Self::node(cx).is_some() {
            return None;
        }
        let mut name = None;
        let keep = |o: &Owner<'_>| Self::keeps(cx, o) && Self::linked(cx, o).is_some();
        let hit = edge_at(cx.scene, cx.camera, cx.size, px, &keep, &|o| Self::keeps(cx, o))?;
        if let Piece::Blank(id) | Piece::Tool(id) = hit.piece {
            name = cx.linked_body(id);
        }
        Some(t!("tool.blend.linked_body", source = name?))
    }

    /// The edges running on from `e` tangentially, among those it was picked from.
    fn chain(cx: &Cx<'_>, e: &EdgeHit) -> Vec<EdgeHit> {
        if Self::node(cx).is_some()
            && let Some((_, on)) = Self::raw_edges(cx, &e.path)
        {
            return on.chain(e);
        }
        tangent_chain(cx.scene, e)
    }

    /// The size saved, or the first one's.
    fn size(cx: &Cx<'_>) -> f64 {
        Some(cx.length(SIZE_OPTION)).filter(|s| *s > 0.0).unwrap_or(SIZE)
    }

    fn same_owner(a: &EdgeHit, b: &EdgeHit) -> bool {
        a.path == b.path && a.piece == b.piece
    }

    /// `edges` picked or, all picked already, let go; another body or part's starts again.
    fn toggle(&mut self, edges: Vec<EdgeHit>) {
        let Some(first) = edges.first() else { return };
        self.changed = true;
        // Only the first's body or part is picked from ([`BlendTool::edge`]); a node's edges may
        // be of several of its children.
        if self.loaded.is_none() && self.picks.first().is_some_and(|p| !Self::same_owner(p, first)) {
            return;
        }
        let picked = |e: &EdgeHit, picks: &[EdgeHit]| picks.iter().any(|p| p.edge == e.edge && Self::same_owner(p, e));
        if edges.iter().all(|e| picked(e, &self.picks)) {
            self.picks.retain(|p| !edges.iter().any(|e| e.edge == p.edge));
            self.sides.retain(|(id, ..)| !edges.iter().any(|e| e.edge == *id));
        } else {
            for e in edges {
                if !picked(&e, &self.picks) {
                    self.picks.push(e);
                }
            }
        }
    }

    /// The operation the picks make, with what its preview is drawn instead of.
    fn operation(&self, cx: &Cx<'_>) -> Option<BlendPreview> {
        let first = self.picks.first()?;
        // In a node opened: its edges picked again, in its axes (the composition open's).
        if let Some((parent, node, now)) = Self::node(cx) {
            let to_node = cx.axes().inverse();
            let picks: Vec<DVec3> = self.picks.iter().map(|p| to_node.transform_point3(p.middle)).collect();
            // Its result previewed in the stead of its first child.
            let body = cx.scene.recipe().and_then(|r| r.bodies().next()).map(|b| b.body);
            let size = self.node_size(&now);
            let (section, sides) = (self.section(cx), self.sides_of(&to_node));
            let op =
                Operation::SetBlend { target: parent, body: node, blend: self.blend, size, section, picks, sides, scope: cx.part_scope };
            return Some(BlendPreview { op, path: cx.open_part_path()?, body, world: DAffine3::IDENTITY });
        }
        let (target, bodies, body, to_target, world) = match (first.piece, cx.open_part_path()) {
            (Piece::Blank(id) | Piece::Tool(id), Some(open)) => (open, vec![id], Some(id), cx.axes().inverse(), DAffine3::IDENTITY),
            (Piece::Shape, None) => {
                let (_, part, _) = cx.doc.resolve_part(&first.path).ok()?;
                let bodies: Vec<Id> = part.bodies.iter().map(|b| b.id).collect();
                (first.path.clone(), bodies, None, first.transform.inverse(), first.transform)
            }
            _ => return None,
        };
        let picks: Vec<DVec3> = self.picks.iter().map(|p| to_target.transform_point3(p.middle)).collect();
        let op = Operation::Blend {
            target: target.clone(),
            bodies,
            blend: self.blend,
            size: Self::size(cx),
            section: self.section(cx),
            picks,
            sides: self.sides_of(&to_target),
            scope: cx.part_scope,
        };
        Some(BlendPreview { op, path: target, body, world })
    }

    /// What validating the node open applies. No edge picked, its edges known: the user let go
    /// of its last one, the node is undone (every copy); its edges not known (its children's
    /// result still to come, names no longer matching), only a size typed is applied.
    fn node_validated(&self, cx: &Cx<'_>) -> Result<Option<Operation>, String> {
        if !self.picks.is_empty() {
            return Ok(self.operation(cx).map(|p| p.op));
        }
        let Some((target, body, now)) = Self::node(cx) else { return Ok(None) };
        if !Self::load(cx, &now).is_empty() {
            cx.doc.check_dissolve_node(&target, body).map_err(|e| e.to_string())?;
            return Ok(Some(Operation::DissolveNode { target, body, scope: cx.part_scope }));
        }
        Ok((self.size_typed || self.section_typed.is_some()).then(|| Operation::SetBlend {
            target,
            body,
            blend: self.blend,
            size: if self.size_typed { self.size } else { now.size },
            section: self.section_typed.unwrap_or(now.section),
            picks: Vec::new(),
            sides: Vec::new(),
            scope: cx.part_scope,
        }))
    }
}

impl Tool for BlendTool {
    fn kind(&self) -> ToolKind {
        match self.blend {
            Blend::Round => ToolKind::Round,
            Blend::Chamfer => ToolKind::Chamfer,
        }
    }

    /// On a node open: its edges and its size at once, for the bar and the measurements box.
    fn started(&mut self, cx: &Cx<'_>) {
        self.sync(cx);
    }

    fn input(&mut self, input: &ToolInput, cx: &Cx<'_>) -> Vec<Command> {
        self.sync(cx);
        match input {
            ToolInput::Hover { px } => {
                // A node's own size while it is edited; else the tool's.
                if self.loaded.is_none() {
                    self.size = Self::size(cx);
                }
                self.hover = self.edge(cx, *px);
                self.refused = if self.hover.is_none() { Self::refusal(cx, *px) } else { None };
                if let Some(h) = self.hover.clone().filter(|_| self.sided) {
                    self.note_faces(cx, &h);
                    self.hover_facing = Some(Self::facing_at(cx, *px));
                }
            }
            ToolInput::Click { px, .. } => {
                if let Some(e) = self.edge(cx, *px) {
                    let id = e.edge;
                    self.toggle(vec![e]);
                    // Taken: its side, the face under the cursor (docs/tools/rounds.md#the-section).
                    if let Some(e) = self.picks.iter().find(|p| p.edge == id).cloned()
                        && !self.sides.iter().any(|(e, ..)| *e == id)
                    {
                        self.note_faces(cx, &e);
                        self.sides.push((id, Some(Self::facing_at(cx, *px)), false));
                    }
                }
            }
            // The side of the edge under the cursor turned over, else the last one's.
            ToolInput::Key { key: Key::Alt, .. } if self.section(cx).sided() && !self.picks.is_empty() => {
                let id = match &self.hover {
                    Some(h) if self.picks.iter().any(|p| p.edge == h.edge) => h.edge,
                    _ => self.picks.last().map(|p| p.edge).unwrap_or_default(),
                };
                match self.sides.iter_mut().find(|(e, ..)| *e == id) {
                    Some((_, _, flip)) => *flip = !*flip,
                    None => self.sides.push((id, None, true)),
                }
                self.changed = true;
            }
            ToolInput::DoubleClick { px, .. } => {
                // The click before took the edge: the double click takes its whole chain.
                if let Some(e) = self.edge(cx, *px) {
                    let chain = Self::chain(cx, &e);
                    if !self.picks.iter().any(|p| p.edge == e.edge && Self::same_owner(p, &e)) {
                        self.toggle(vec![e.clone()]);
                    }
                    let rest: Vec<EdgeHit> =
                        chain.into_iter().filter(|c| !self.picks.iter().any(|p| p.edge == c.edge && Self::same_owner(p, c))).collect();
                    // The chain takes the side of the edge clicked: the same way faced.
                    let side = self.sides.iter().find(|(id, ..)| *id == e.edge).map(|(_, f, flip)| (*f, *flip));
                    for c in &rest {
                        self.note_faces(cx, c);
                        if let Some((facing, flip)) = side {
                            self.sides.push((c.edge, facing, flip));
                        }
                    }
                    if !rest.is_empty() {
                        self.toggle(rest);
                    }
                }
            }
            // Kept as the tool's option: the next round takes it again.
            ToolInput::Value(VcbValue::Lengths(v)) => {
                if let Some(s) = v.first().map(|s| s.abs()).filter(|s| *s > 0.0) {
                    self.size = s;
                    // A node's size changed: its own, not the tool's.
                    if self.loaded.is_some() {
                        self.changed = true;
                        self.size_typed = true;
                        return Vec::new();
                    }
                    return vec![Command::SetOption { key: SIZE_OPTION, value: OptionValue::Length(s) }];
                }
            }
            ToolInput::Key { key: Key::Enter, .. } => {
                // A node edited: applied, then closed — back in its parent, it selected, the
                // selection tool on (where « Choisir les arêtes » was asked).
                if self.loaded.is_some() {
                    if !self.changed {
                        return Vec::new();
                    }
                    let op = match self.node_validated(cx) {
                        Ok(Some(op)) => op,
                        Ok(None) => return Vec::new(),
                        Err(refused) => return vec![super::refuse(refused)],
                    };
                    self.picks.clear();
                    self.sides.clear();
                    self.loaded = None;
                    self.changed = false;
                    self.size_typed = false;
                    self.section_typed = None;
                    // Undone, it is closed first: what it held is selected, not the node gone.
                    if matches!(op, Operation::DissolveNode { .. }) {
                        return vec![Command::Exit, Command::Start(ToolKind::Select), Command::Apply(op)];
                    }
                    return vec![Command::Apply(op), Command::Exit, Command::Start(ToolKind::Select)];
                }
                if let Some(p) = self.operation(cx) {
                    self.picks.clear();
                    self.sides.clear();
                    return vec![Command::Apply(p.op)];
                }
            }
            _ => {}
        }
        Vec::new()
    }

    fn preview(&self, cx: &Cx<'_>) -> Preview {
        let mut preview = Preview::default();
        {
            let mut d = cx.drawer(&mut preview.drawing);
            // A node just opened, before any input: its edges lit already.
            let loading = Self::node(cx)
                .filter(|(_, node, _)| self.loaded != Some(*node) || self.awaits_raw(cx))
                .map(|(_, _, op)| Self::load(cx, &op));
            for p in loading.as_ref().unwrap_or(&self.picks) {
                d.pen(Pen::new(Color::Theme(ThemeColor::Selected)).bold().over()).polyline(&p.drawn);
            }
            if let Some(h) = &self.hover {
                d.pen(Pen::new(Color::Theme(ThemeColor::Hover)).bold().over()).polyline(&h.drawn);
            }
            // Measured from a side: on each edge, an arrow along each face, written with its
            // value — the edge hovered shows the side a click would take.
            let section = self.section(cx);
            if section.sided() {
                let size = Self::node(cx).map_or_else(|| Self::size(cx), |(_, _, op)| self.node_size(&op));
                let mut edges: Vec<(&EdgeHit, Option<DVec3>, bool)> = self
                    .picks
                    .iter()
                    .map(|p| match self.sides.iter().find(|(e, ..)| *e == p.edge) {
                        Some((_, facing, flip)) => (p, *facing, *flip),
                        None => (p, None, false),
                    })
                    .collect();
                if let Some(h) = self.hover.as_ref().filter(|h| !self.picks.iter().any(|p| p.edge == h.edge)) {
                    edges.push((h, self.hover_facing, false));
                }
                for (e, facing, flip) in edges {
                    let Some((first, other)) = self.first_face(e.edge, facing, flip) else { continue };
                    self.arrows(&mut d, cx, e.middle, (first, other), size, section);
                }
            }
        }
        preview.blend = self.operation(cx);
        preview.tip = self.refused.clone();
        preview
    }

    fn cursor(&self, _: &Cx<'_>) -> Option<crate::tools::Cursor> {
        use crate::tools::Cursor;
        Some(match (&self.refused, self.blend) {
            (Some(_), _) => Cursor::Refused,
            (None, Blend::Round) => Cursor::Round,
            (None, Blend::Chamfer) => Cursor::Chamfer,
        })
    }

    fn status(&self) -> String {
        let hint = match (self.picks.is_empty(), self.blend) {
            (true, Blend::Round) => t!("tool.round.hint.pick"),
            (true, Blend::Chamfer) => t!("tool.chamfer.hint.pick"),
            (false, _) => t!("tool.blend.hint.validate"),
        };
        // Measured from a side: the face clicked takes the first distance.
        match self.sided {
            true => format!("{hint} · {}", t!("tool.chamfer.hint.side", alt_key = alt_key())),
            false => hint,
        }
    }

    fn vcb(&self) -> Option<Vcb> {
        let label = match self.blend {
            Blend::Round => t!("tool.round.vcb"),
            Blend::Chamfer => t!("tool.chamfer.vcb"),
        };
        Some(Vcb::new(label, VcbKind::Lengths(vec![self.size])))
    }

    fn busy(&self) -> bool {
        if self.loaded.is_some() { self.changed } else { !self.picks.is_empty() }
    }

    /// The section first (docs/tools/rounds.md#the-section), then the size: the tool's (saved:
    /// the next round takes it again), or on a node open the node's own (not saved); and a
    /// chamfer's second distance or angle.
    fn options(&self, cx: &Cx<'_>) -> Vec<ToolOption> {
        let node = Self::node(cx);
        let saved = node.is_none();
        let size = node.as_ref().map_or_else(|| Self::size(cx), |(_, _, op)| self.node_size(op));
        let section = self.section(cx);
        let (label, tip) = match (self.blend, section) {
            (Blend::Round, _) => (t!("tool.round.vcb"), t!("tool.round.option.size_tip")),
            (Blend::Chamfer, Section::Distances(_)) => (t!("tool.chamfer.option.first"), t!("tool.chamfer.option.first_tip")),
            (Blend::Chamfer, _) => (t!("tool.chamfer.vcb"), t!("tool.chamfer.option.size_tip")),
        };
        let choice = |value: &'static str, label: String, tip: String| OptionChoice { value, label, tip, icon: None };
        let choices = match self.blend {
            Blend::Round => vec![
                choice(CIRCULAR, t!("tool.blend.section.circular"), t!("tool.blend.section.circular_tip")),
                choice(CONTINUOUS, t!("tool.blend.section.continuous"), t!("tool.blend.section.continuous_tip")),
            ],
            Blend::Chamfer => vec![
                choice(EQUAL, t!("tool.blend.section.equal"), t!("tool.blend.section.equal_tip")),
                choice(DISTANCES, t!("tool.blend.section.distances"), t!("tool.blend.section.distances_tip")),
                choice(ANGLE, t!("tool.blend.section.angle"), t!("tool.blend.section.angle_tip")),
            ],
        };
        let section_option = ToolOption {
            key: SECTION_OPTION,
            label: t!("tool.blend.section.label"),
            tip: t!("tool.blend.section.tip"),
            value: OptionValue::Choice(section_value(section, self.blend).to_owned()),
            choices,
            saved,
            icon: None,
            swatch: None,
        };
        let option = |key, label, tip, value| ToolOption { key, label, tip, value, choices: Vec::new(), saved, icon: None, swatch: None };
        // The profile first: it decides the fields after it.
        let mut out = vec![section_option, option(SIZE_OPTION, label, tip, OptionValue::Length(size))];
        match section {
            Section::Distances(d) => out.push(option(
                SECOND_OPTION,
                t!("tool.chamfer.option.second"),
                t!("tool.chamfer.option.second_tip"),
                OptionValue::Length(d),
            )),
            Section::Angle(a) => out.push(option(
                ANGLE_OPTION,
                t!("tool.chamfer.option.angle"),
                t!("tool.chamfer.option.angle_tip"),
                OptionValue::Angle(a.to_degrees()),
            )),
            _ => {}
        }
        out
    }

    fn set_option(&mut self, key: &str, value: &OptionValue) {
        let section = match (key, value) {
            (SIZE_OPTION, OptionValue::Length(v)) if *v > 0.0 => {
                self.size = *v;
                // On a node: its own size changed, to validate.
                if self.loaded.is_some() {
                    self.changed = true;
                    self.size_typed = true;
                }
                return;
            }
            (SECTION_OPTION, OptionValue::Choice(c)) => self.section_of(c),
            (SECOND_OPTION, OptionValue::Length(v)) if *v > 0.0 => {
                self.second = *v;
                Section::Distances(*v)
            }
            (ANGLE_OPTION, OptionValue::Angle(v)) if *v > 0.0 && *v < 180.0 => {
                self.angle = *v;
                Section::Angle(v.to_radians())
            }
            _ => return,
        };
        self.sided = section.sided();
        // On a node: its own section changed, to validate.
        if self.loaded.is_some() {
            self.section_typed = Some(section);
            self.changed = true;
        }
    }

    fn picking(&self) -> bool {
        true
    }

    /// The edges, then the validation (OCL's steps bar of the solid actions).
    fn steps(&self) -> Option<Steps> {
        Some(Steps { count: 1, index: 0, text: t!("tool.blend.step.edges"), names: Vec::new() })
    }

    /// A node's edges wait for it once changed; new ones as soon as one is picked.
    fn awaits_validation(&self) -> bool {
        if self.loaded.is_some() { self.changed } else { !self.picks.is_empty() }
    }

    fn leave(&mut self) {
        self.hover = None;
        self.refused = None;
    }

    /// Every edge let go; a node's, its own taken again (its changes undone): it stays the one
    /// loaded, its edges read again from its children's result.
    fn back(&mut self) {
        self.picks.clear();
        self.raw_loaded = false;
        self.changed = false;
        self.size_typed = false;
    }

    fn reset(&mut self) {
        self.picks.clear();
        self.hover = None;
        self.loaded = None;
        self.changed = false;
        self.size_typed = false;
    }
}
