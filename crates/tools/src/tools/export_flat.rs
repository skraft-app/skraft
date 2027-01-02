//! « Exporter en DXF », « Exporter en SVG » (OpenCutList's `SmartExportPart2dActionHandler`,
//! docs/tools/export-flat.md): a part seen flat from the face aimed at, X along the side or the
//! line aimed at, what it gives drawn over the part as the kernel projects it. Shift held keeps
//! the face, X then taken along any line.

use std::sync::Arc;

use glam::{DAffine3, DMat3, DVec2, DVec3};
use skraft_i18n::{t, tp};
use skraft_kernel::flat_file::{ANCHOR, DEPTH, DIAMETER, FlatDrawing, FlatFormat, FlatLayout, LineStyle, Rgb};
use skraft_kernel::projection::{Blank, Projection, ProjectionTask, Region2, ToolSource, loop_points, parted};
use skraft_kernel::{LengthUnit, Solid};
use skraft_model::{BodyOccurrence, BodySource, Direction, EntityPath, Frame, Part, Sign};

use super::kit::face::{Face, face_triangles};
use super::kit::face_aim::{Hold, axes_on, line_along, line_ends, side_near};
use super::{BLACK, Command, Cursor, Cx, GREEN, INK, MAGENTA, OptionValue, PATIENCE, Preview, RED, TipKind, Tool, WHITE};
use super::{ToolInput, ToolKind, ToolOption, alt_key, translucent};
use crate::draw::{BOLD, Brush, Drawer, Drawing, Ends, Pen};
use crate::editor::file_name;
use crate::infer::Curve;

/// The saved choices: where the file's origin is, how far an open pocket's tool runs past the edge.
pub const ORIGIN: &str = "origin";
pub const OVERFLOW: &str = "overflow";

/// What is drawn of a projection stands this near its curves (mm).
const SAG: f64 = 0.02;
/// The frame around it (pixels off it), its axes' length.
const FRAME_PX: f64 = 15.0;
const AXES_PX: f64 = 60.0;
/// Hidden areas smaller than this are not worth a word (mm²).
const HIDDEN: f64 = 0.1;

/// OpenCutList's colours: the outline, what runs through, the depths; and the faces not read.
const OUTLINE: [f32; 4] = [0.0, 0.0, 1.0, 1.0];
const THROUGH: [f32; 4] = [0.68, 0.227, 1.0, 1.0];
const CLEARED: [f32; 4] = [0.212, 0.212, 1.0, 1.0];
const MISSED: [f32; 4] = [1.0, 0.03, 0.02, 0.45];

/// A part to project: its final shape, its machining bodies, how.
#[derive(Clone, Debug)]
pub struct ProjectionPreview {
    pub shape: Arc<Solid>,
    /// The bodies the task names, in its order.
    pub tools: Vec<Arc<Solid>>,
    pub task: ProjectionTask,
}

impl ProjectionPreview {
    /// `part` seen in `frame` (its axes), its open pockets run `overflow` past its edge when it is not
    /// drawn (mm), its machinings all in the outline when `one_outline`.
    pub(crate) fn of(part: &Part, frame: DAffine3, overflow: f64, one_outline: bool) -> Self {
        let mut machined = Vec::new();
        machinings(part, &part.children, DAffine3::IDENTITY, &mut machined);
        let mut tools: Vec<Arc<Solid>> = Vec::new();
        let mut add = |b: &BodyOccurrence, at: DAffine3| {
            tools.push(part.solid_of(b).clone());
            (tools.len() as u32, at)
        };
        let limited = (0u32..).zip(&machined).filter(|(_, (b, _))| is_linked(part, b)).map(|(i, _)| i).collect();
        let negatives: Vec<_> = machined.iter().map(|(b, at)| add(b, *at)).collect();
        // Without a machining apart, the outline is the finished part's.
        let apart = !one_outline && !negatives.is_empty();
        let blank = apart.then(|| blank(part, &part.children, DAffine3::IDENTITY, &mut add));
        let overflow = Some(overflow).filter(|o| *o > 0.0);
        let task = ProjectionTask { frame, overflow, tools: negatives, limited, blank, reach: None, laid_flat: false };
        ProjectionPreview { shape: part.shape().clone(), tools, task }
    }
}

/// The bodies under `b` when it is a blank rounded, chamfered or tapered with its machinings: they
/// are told as without it. A composition is a blank of its own, whatever cuts it
/// (docs/io/flat-export.md).
fn under_modifier<'a>(part: &'a Part, b: &BodyOccurrence) -> Option<&'a [BodyOccurrence]> {
    let node = part.body_of(b).composition.as_ref().filter(|c| c.op.is_some() && b.sign == Sign::Positive)?;
    let machined = |c: &BodyOccurrence| c.sign == Sign::Negative || under_modifier(part, c).is_some();
    node.children.iter().any(machined).then_some(&node.children)
}

/// The machinings among `bodies`, placed `at`: the first negatives met, each whole.
fn machinings<'a>(part: &'a Part, bodies: &'a [BodyOccurrence], at: DAffine3, out: &mut Vec<(&'a BodyOccurrence, DAffine3)>) {
    for b in bodies {
        let placed = at * b.placement;
        if b.sign == Sign::Negative {
            out.push((b, placed));
        } else if let Some(under) = under_modifier(part, b) {
            machinings(part, under, placed, out);
        }
    }
}

/// `bodies` less their [`machinings`], each body named by `add`.
fn blank(
    part: &Part,
    bodies: &[BodyOccurrence],
    at: DAffine3,
    add: &mut impl FnMut(&BodyOccurrence, DAffine3) -> (u32, DAffine3),
) -> Blank {
    let mut out = Blank::default();
    for b in bodies {
        let placed = at * b.placement;
        match (b.sign, under_modifier(part, b)) {
            (Sign::Positive, Some(under)) => out.nodes.push(blank(part, under, placed, add)),
            (Sign::Positive, None) => out.positives.push(add(b, placed)),
            (Sign::Intersect, _) => out.intersects.push(add(b, placed)),
            (Sign::Negative, _) => {}
        }
    }
    out
}

/// Is the machining `b` another part's shape, whose length is not the machining's: linked, or made
/// of linked bodies?
fn is_linked(part: &Part, b: &BodyOccurrence) -> bool {
    let under = part.children_of(b.body);
    part.body_of(b).source == BodySource::Linked || !under.is_empty() && under.iter().all(|c| is_linked(part, c))
}

impl PartialEq for ProjectionPreview {
    fn eq(&self, other: &Self) -> bool {
        let same = |(a, b): (&Arc<Solid>, &Arc<Solid>)| Arc::ptr_eq(a, b);
        same((&self.shape, &other.shape))
            && self.tools.len() == other.tools.len()
            && self.tools.iter().zip(&other.tools).all(same)
            && self.task == other.task
    }
}

/// A file asked for: the part to see flat, how it is written.
#[derive(Clone, Debug, PartialEq)]
pub struct FlatExport {
    pub asked: ProjectionPreview,
    /// The file's.
    pub name: String,
    /// The part's, written in it when the layout says so.
    part: String,
    layout: FlatLayout,
}

impl FlatExport {
    /// The file, of the projection `p` asked for.
    pub fn file(&self, p: &Projection) -> Vec<u8> {
        let drawing = FlatDrawing::new(p, origin(p, self.layout.from_part), &self.layout, &self.part);
        // The corner is where a machine puts the origin by itself.
        if self.layout.from_part { drawing.anchored() } else { drawing }.to_file()
    }
}

/// The app's layout of the files in `format`, in `unit` (docs/decisions/0095-flat-files-laid-out-line-by-line.md):
/// strokes alone, the layers named in the user's language, a depth's by it.
pub fn flat_layout(format: FlatFormat, unit: LengthUnit) -> FlatLayout {
    let line = |name: String, stroke: Rgb| LineStyle { written: true, name, stroke: Some(stroke), fill: None };
    FlatLayout {
        format,
        unit,
        depth_to_z: false,
        one_outline: false,
        from_part: false,
        overflow: 0.0,
        outline: line(t!("tool.export_flat.layer.outline"), [0, 0, 255]),
        through: line(t!("tool.export_flat.layer.through"), [255, 0, 255]),
        through_bore: line(
            format!("{}_{DIAMETER}_{}", t!("tool.export_flat.layer.bore"), t!("tool.export_flat.layer.through_bore")),
            [255, 0, 255],
        ),
        bore: line(format!("{}_{DIAMETER}_{DEPTH}", t!("tool.export_flat.layer.bore")), [0, 191, 255]),
        pocket: line(format!("{}_{DEPTH}", t!("tool.export_flat.layer.pocket")), [0, 191, 255]),
        shaped: line(t!("tool.export_flat.layer.shaped"), [128, 128, 128]),
        text: LineStyle { written: false, ..line(t!("tool.export_flat.layer.text"), [0, 160, 0]) },
        sheet: line(t!("tool.export_flat.layer.sheet"), [0, 104, 255]),
        offcut: LineStyle { written: false, ..line(t!("tool.export_flat.layer.offcut"), [170, 170, 170]) },
        cut: LineStyle { written: false, ..line(t!("tool.export_flat.layer.cut"), [255, 0, 0]) },
    }
}

/// Where the file's origin is, in the projection's axes.
fn origin(p: &Projection, from_part: bool) -> DVec2 {
    p.bounds().filter(|_| !from_part).map_or(DVec2::ZERO, |b| b.0)
}

/// A projection the kernel made, or why not, with what is drawn of it.
#[derive(Clone, Debug)]
pub struct KnownProjection {
    pub asked: ProjectionPreview,
    pub result: Result<Arc<Projection>, String>,
    lines: Arc<Lines>,
}

impl KnownProjection {
    pub fn new(asked: ProjectionPreview, result: Result<Projection, String>) -> Self {
        let lines = Arc::new(result.as_ref().map(Lines::of).unwrap_or_default());
        KnownProjection { asked, result: result.map(Arc::new), lines }
    }
}

/// The lines drawn of a projection, in its axes, each at its depth: Z none at the part's top.
#[derive(Debug, Default)]
struct Lines {
    outline: Vec<Vec<DVec3>>,
    /// The slopes, cones and rounds, of no one depth; what is hidden, at its shallowest.
    shaped: Vec<Vec<DVec3>>,
    /// By kind ([`cut_kind`]): what runs through, at the part's bottom.
    cuts: [CutLines; 4],
}

/// The lines of the cuts of a kind, a row of the layout's.
#[derive(Debug, Default)]
struct CutLines {
    /// All that the tools run over, as written.
    whole: Vec<Vec<DVec3>>,
    /// The part's edge across them, or a deeper place's: where their overflow starts.
    edge: Vec<Vec<DVec3>>,
}

fn rings(region: &Region2) -> impl Iterator<Item = Vec<DVec2>> + '_ {
    region.loops().map(|l| loop_points(l, SAG))
}

/// The region's loops, each point at the depth `depth` gives there.
fn sunk(region: &Region2, depth: impl Fn(DVec2) -> f64) -> Vec<Vec<DVec3>> {
    rings(region).map(|r| r.into_iter().map(|p| p.extend(-depth(p))).collect()).collect()
}

/// The place of a cut's kind in [`Lines::cuts`].
fn cut_kind(through: bool, bore: bool) -> usize {
    usize::from(through) * 2 + usize::from(bore)
}

impl Lines {
    fn of(p: &Projection) -> Lines {
        let borders: Vec<Vec<DVec2>> = p.contour().iter().flat_map(rings).collect();
        let mut out = Lines::default();
        for r in p.contour() {
            // Its holes are drawn as what runs through.
            out.outline.extend(sunk(r, |_| 0.0).into_iter().take(1));
        }
        for s in &p.slopes {
            out.shaped.extend(sunk(&s.region, |q| s.depth_at(q)));
        }
        for c in &p.cones {
            out.shaped.extend(sunk(&c.region, |q| c.depth_at(q.distance(c.centre))));
        }
        for r in &p.rounds {
            out.shaped.extend(sunk(&r.region, |q| r.depth_at(q)));
        }
        for s in p.undercuts.iter().cloned().chain(p.cross_bores.iter().filter_map(|b| b.seen(p.top))) {
            out.shaped.extend(sunk(&s.region, |_| s.depths[0]));
        }
        for m in &p.machinings {
            let depth = if m.through { p.thickness } else { m.depth };
            let sunk = |line: Vec<DVec2>| line.into_iter().map(|q| q.extend(-depth)).collect::<Vec<_>>();
            for cut in &m.cuts {
                let CutLines { whole, edge } = &mut out.cuts[cut_kind(m.through, cut.bore.is_some())];
                let rings: Vec<Vec<DVec2>> = rings(&cut.region).collect();
                if m.open && !matches!(cut.source, ToolSource::Trace | ToolSource::Refused) {
                    edge.extend(borders.iter().flat_map(|b| across(b, &rings)).map(sunk));
                }
                // Computed over a deeper place too.
                if cut.source == ToolSource::Walls {
                    let deeper = p.machinings.iter().filter(|d| d.depth > m.depth).flat_map(|d| &d.trace);
                    edge.extend(deeper.flat_map(self::rings).flat_map(|b| across(&b, &rings)).map(sunk));
                }
                whole.extend(rings.into_iter().map(sunk));
            }
        }
        out
    }
}

/// The lines of the ring `border` across what `rings` hold: not along their own sides, where
/// nothing runs past it.
fn across(border: &[DVec2], rings: &[Vec<DVec2>]) -> Vec<Vec<DVec2>> {
    let along = |p: DVec2| {
        let mut sides = rings.iter().flat_map(|r| r.iter().zip(r.iter().cycle().skip(1)));
        sides.any(|(&a, &b)| {
            let t = ((p - a).dot(b - a) / (b - a).length_squared().max(f64::MIN_POSITIVE)).clamp(0.0, 1.0);
            p.distance(a.lerp(b, t)) < 2.0 * SAG
        })
    };
    let pieces = parted(border, rings).into_iter().filter(|(a, b, outside)| !outside && !along(a.midpoint(*b)));
    chained(pieces.map(|(a, b, _)| (a, b)))
}

/// The segments of a ring, in order, as lines: those going on from one another together, so that
/// their dashes run on.
fn chained(segments: impl Iterator<Item = (DVec2, DVec2)>) -> Vec<Vec<DVec2>> {
    let meet = |a: DVec2, b: DVec2| a.distance(b) < 1e-6;
    let mut out: Vec<Vec<DVec2>> = Vec::new();
    for (a, b) in segments {
        match out.last_mut() {
            Some(line) if meet(line[line.len() - 1], a) => line.push(b),
            _ => out.push(vec![a, b]),
        }
    }
    // Round past where the ring starts.
    if out.len() > 1 && meet(out[out.len() - 1][out[out.len() - 1].len() - 1], out[0][0]) {
        let first = out.remove(0);
        let last = out.len() - 1;
        out[last].extend(first.into_iter().skip(1));
    }
    out
}

/// What the cursor aims at.
#[derive(Clone, Debug)]
struct Aim {
    path: EntityPath,
    face: Face,
    /// What X runs along, when aimed at; else the part's length.
    along: Option<Curve>,
    /// The projection's axes, at the part's origin (world).
    axes: DAffine3,
    /// The part's axes the face looks along, as a view of it is named.
    view: Option<Direction>,
    asked: ProjectionPreview,
}

/// Both tools, one for each format of the file.
pub struct ExportFlatTool {
    format: FlatFormat,
    aim: Option<Aim>,
    held: Hold<Aim>,
    /// The face under the cursor is curved.
    curved: bool,
}

/// The part's side facing `z` (its axes), when it is one.
fn view_of(z: DVec3) -> Option<Direction> {
    Direction::ALL.into_iter().find(|d| *d != Direction::Iso && Frame::of(*d).forward.dot(z) < 1e-9 - 1.0)
}

/// X along the part's length laid on the face, or its width on a face across it.
pub(crate) fn along_part(normal: DVec3, to_world: &DAffine3, reversed: bool) -> DMat3 {
    let laid = |axis: DVec3| to_world.transform_vector3(axis).normalize_or_zero().reject_from_normalized(normal);
    let length = laid(DVec3::X);
    let x = if length.length() > 0.1 { length } else { laid(DVec3::Y) }.normalize_or(normal.any_orthonormal_vector());
    let x = if reversed { -x } else { x };
    DMat3::from_cols(x, normal.cross(x), normal)
}

impl Aim {
    fn new(path: EntityPath, face: Face, along: Option<Curve>, cx: &Cx<'_>) -> Option<Aim> {
        let (_, part, to_world) = cx.doc.resolve_part(&path).ok()?;
        let reversed = cx.alt_down;
        let axes = match &along {
            Some(c) => axes_on(&face, line_ends(c)?, &DAffine3::IDENTITY, reversed)?,
            None => along_part(face.normal, &to_world, reversed),
        };
        let axes = DAffine3::from_mat3_translation(axes, to_world.translation);
        let frame = DAffine3::from_mat3(to_world.matrix3.inverse() * axes.matrix3);
        let asked = ProjectionPreview::of(part, frame, cx.flat_layout.overflow, cx.flat_layout.one_outline);
        Some(Aim { path, face, along, axes, view: view_of(frame.matrix3.z_axis), asked })
    }

    fn known<'a>(&self, cx: &Cx<'a>) -> Option<&'a KnownProjection> {
        cx.projections.iter().find(|k| k.asked == self.asked)
    }

    fn part_name(&self, cx: &Cx<'_>) -> String {
        let part = cx.doc.resolve_part(&self.path).ok();
        part.and_then(|(id, ..)| cx.doc.component(id).ok()).map(|c| c.name.clone()).unwrap_or_default()
    }

    /// The file asked for now.
    fn export(&self, cx: &Cx<'_>) -> FlatExport {
        let layout = cx.flat_layout.clone();
        let part = self.part_name(cx);
        let name = match self.view {
            Some(v) => format!("{part} - {}", v.label().to_uppercase()),
            None => part.clone(),
        };
        let name = file_name(&name, layout.format.extension());
        FlatExport { asked: self.asked.clone(), name, part, layout }
    }

    /// The part's name and side, its size so seen, its machinings, then what is to be known of
    /// what the file leaves out.
    fn tip(&self, known: Option<&KnownProjection>, cx: &Cx<'_>) -> (String, TipKind) {
        let name = self.part_name(cx);
        let mut lines = vec![self.view.map_or(name.clone(), |v| format!("{name} ({})", v.label()))];
        let p = match known.map(|k| &k.result) {
            None => return (lines.join("\n"), TipKind::Note),
            Some(Err(_)) => {
                lines.push(t!("tool.export_flat.say.failed"));
                return (lines.join("\n"), TipKind::Error);
            }
            Some(Ok(p)) => p,
        };
        if let Some((lo, hi)) = p.bounds() {
            lines.push(cx.units().size3((hi - lo).extend(p.thickness)));
        }
        let [bored, pockets, cutouts] = p.machinings_told();
        let told: Vec<String> = [
            (bored > 0).then(|| tp!("tool.export_flat.bore", bored)),
            (pockets > 0).then(|| tp!("tool.export_flat.pocket", pockets)),
            (cutouts > 0).then(|| tp!("tool.export_flat.cutout", cutouts)),
        ]
        .into_iter()
        .flatten()
        .collect();
        if !told.is_empty() {
            lines.push(told.join(", "));
        }
        let warned = [
            (!p.missed.faces.is_empty(), t!("tool.export_flat.say.missed")),
            (p.missed.blank, t!("tool.export_flat.say.blank")),
            (p.missed.hidden > HIDDEN, t!("tool.export_flat.say.hidden")),
            (!p.cross_bores.is_empty(), t!("tool.export_flat.say.cross_bores")),
            (p.machinings.iter().flat_map(|m| &m.cuts).any(|c| c.source == ToolSource::Refused), t!("tool.export_flat.say.refused")),
        ];
        let kind = if warned.iter().any(|w| w.0) { TipKind::Warning } else { TipKind::Note };
        lines.extend(warned.into_iter().filter(|w| w.0).map(|w| w.1));
        (lines.join("\n"), kind)
    }

    fn draw(&self, known: Option<&KnownProjection>, cx: &Cx<'_>, out: &mut Drawing) {
        let d = &mut cx.drawer(out);
        let triangles: Vec<DVec3> = self.face.triangles().iter().flatten().copied().collect();
        d.brush(Brush::new(translucent(MAGENTA, 0.12)).over()).fill_triangles(&triangles);
        if let Some(c) = &self.along {
            super::draw_aimed(d, c, cx);
        }
        let Some(k) = known else {
            if cx.projecting_since.is_some_and(|t| cx.now - t > PATIENCE) {
                d.waiting_arc(self.face.centroid(), self.face.normal, cx.now);
            }
            return;
        };
        let Ok(p) = &k.result else { return };
        self.draw_missed(&p.missed.faces, d, cx);
        let l = &k.lines;
        let d = &mut cx.drawer(out).with_frame(self.axes * DAffine3::from_translation(DVec3::Z * p.top));
        let mut draw = |lines: &[Vec<DVec3>], closed: bool, pen: Pen| {
            d.pen(pen.over());
            for line in lines {
                d.curve(line, closed);
            }
        };
        // What the file leaves out is not shown.
        let layout = cx.flat_layout;
        if layout.shaped.written {
            draw(&l.shaped, true, Pen::new(CLEARED).dotted());
        }
        let kinds = [(false, false), (false, true), (true, false), (true, true)];
        let cuts = kinds.map(|(through, bore)| (through, layout.machining(through, bore).written, &l.cuts[cut_kind(through, bore)]));
        for (through, _, cut) in cuts.iter().filter(|c| c.1) {
            draw(&cut.whole, true, Pen::new(if *through { THROUGH } else { CLEARED }).width(2.0));
        }
        if layout.outline.written {
            draw(&l.outline, true, Pen::new(OUTLINE).width(2.5));
        }
        for (_, _, cut) in cuts.iter().filter(|c| c.1) {
            // White dashes on black, as OpenCutList's: read on any colour.
            draw(&cut.edge, false, Pen::new(BLACK).width(2.0));
            draw(&cut.edge, false, Pen::new(WHITE).width(2.0).dashed());
        }
        if let Some((lo, hi)) = p.bounds() {
            let off = DVec2::splat(d.px(((lo + hi) / 2.0).extend(0.0), FRAME_PX));
            let (from, size) = (lo - off, hi - lo + 2.0 * off);
            d.pen(Pen::new(INK).dashed()).rectangle(from.extend(0.0), DVec3::X * size.x, DVec3::Y * size.y);
            let origin = origin(p, layout.from_part).extend(0.0);
            if layout.from_part && layout.format == FlatFormat::Svg {
                d.brush(Brush::new(RED).over()).fill_triangles(&ANCHOR.map(|p| origin + p.extend(0.0)));
            }
            let length = d.px(origin, AXES_PX);
            for (axis, color) in [(DVec3::X, RED), (DVec3::Y, GREEN)] {
                d.pen(Pen::new(color).width(BOLD).over()).edge(origin, origin + axis * length, Ends::End);
            }
        }
    }

    /// The faces the projection does not tell, on the part.
    fn draw_missed(&self, faces: &[u32], d: &mut Drawer<'_>, cx: &Cx<'_>) {
        let Ok((id, _, to_world)) = cx.doc.resolve_part(&self.path) else { return };
        let Some(m) = cx.scene.definition_mesh(id) else { return };
        for part in &m.parts {
            let triangles: Vec<DVec3> = faces.iter().flat_map(|f| face_triangles(&part.mesh, &to_world, *f)).flatten().collect();
            d.brush(Brush::new(MISSED).over()).fill_triangles(&triangles);
        }
    }
}

impl ExportFlatTool {
    pub fn new(format: FlatFormat) -> Self {
        ExportFlatTool { format, aim: None, held: Hold::default(), curved: false }
    }

    fn aim_at(&mut self, px: DVec2, cx: &Cx<'_>) {
        self.curved = false;
        let aim = &self.aim;
        self.held.follow(true, cx, || aim.clone());
        self.aim = if let Some(held) = self.held.get() {
            // As aimed when held, until a line of its plane is.
            let along = line_along(&held.face, px, cx).or_else(|| held.along.clone());
            Aim::new(held.path.clone(), held.face.clone(), along, cx)
        } else if let Some(hit) = cx.pick(px) {
            let face = Face::at(cx.scene, &hit);
            self.curved = face.is_none();
            face.and_then(|face| {
                let along = side_near(&face, px, cx).map(|(a, b)| Curve::Segment(a, b)).or_else(|| line_along(&face, px, cx));
                Aim::new(hit.path.part_path(), face, along, cx)
            })
        } else {
            None
        };
    }
}

impl Tool for ExportFlatTool {
    fn kind(&self) -> ToolKind {
        match self.format {
            FlatFormat::Dxf => ToolKind::ExportDxf,
            FlatFormat::Svg => ToolKind::ExportSvg,
        }
    }

    fn cursor(&self, _cx: &Cx<'_>) -> Option<Cursor> {
        Some(match self.format {
            FlatFormat::Dxf => Cursor::ExportDxf,
            FlatFormat::Svg => Cursor::ExportSvg,
        })
    }

    fn input(&mut self, input: &ToolInput, cx: &Cx<'_>) -> Vec<Command> {
        match input {
            ToolInput::Hover { px } => self.aim_at(*px, cx),
            ToolInput::Click { px, .. } => {
                self.aim_at(*px, cx);
                if self.curved {
                    return vec![super::refuse(t!("tool.export_flat.say.not_flat"))];
                }
                let Some(a) = &self.aim else { return vec![] };
                if a.known(cx).is_some_and(|k| k.result.is_err()) {
                    return vec![super::refuse(t!("tool.export_flat.say.failed"))];
                }
                return vec![Command::ExportFlat(Box::new(a.export(cx)))];
            }
            _ => {}
        }
        vec![]
    }

    fn preview(&self, cx: &Cx<'_>) -> Preview {
        if self.curved {
            return Preview { tip: Some(t!("tool.export_flat.say.not_flat")), tip_kind: TipKind::Error, ..Preview::default() };
        }
        // The options may have changed since, or the part.
        let Some(a) = self.aim.as_ref().and_then(|a| Aim::new(a.path.clone(), a.face.clone(), a.along.clone(), cx)) else {
            return Preview::default();
        };
        let known = a.known(cx);
        let mut drawing = Drawing::default();
        a.draw(known, cx, &mut drawing);
        let (tip, tip_kind) = a.tip(known, cx);
        Preview { projection: Some(a.asked), tip: Some(tip), tip_kind, drawing, ..Preview::default() }
    }

    /// Those of the box « Options d'export » that change from a part to the next: the layout's.
    fn options(&self, cx: &Cx<'_>) -> Vec<ToolOption> {
        let option = |key, label, tip, value| ToolOption {
            key,
            label,
            tip,
            value,
            choices: vec![],
            saved: false,
            icon: None,
            swatch: None,
            enabled: true,
        };
        let origin_tip = match self.format {
            FlatFormat::Dxf => t!("tool.export_flat.option.from_part_tip"),
            FlatFormat::Svg => t!("tool.export_flat.option.from_part_svg_tip"),
        };
        vec![
            option(
                OVERFLOW,
                t!("tool.export_flat.option.overflow"),
                t!("tool.export_flat.option.overflow_tip"),
                OptionValue::Length(cx.flat_layout.overflow),
            ),
            ToolOption {
                icon: Some("axes_entity"),
                ..option(ORIGIN, t!("tool.export_flat.option.part"), origin_tip, OptionValue::Toggle(cx.flat_layout.from_part))
            },
        ]
    }

    fn option_changed(&mut self, key: &str, value: &OptionValue, cx: &Cx<'_>) -> Vec<Command> {
        let mut layout = cx.flat_layout.clone();
        match (key, value) {
            (ORIGIN, OptionValue::Toggle(on)) => layout.from_part = *on,
            (OVERFLOW, OptionValue::Length(by)) => layout.overflow = *by,
            _ => return vec![],
        }
        vec![Command::LayFlatFiles(Box::new(layout))]
    }

    fn tab_toggle(&self) -> Option<&'static str> {
        Some(ORIGIN)
    }

    fn option_refused(&self, key: &str, value: &OptionValue) -> Option<String> {
        let negative = key == OVERFLOW && matches!(value, OptionValue::Length(l) if *l < 0.0);
        negative.then(|| t!("tool.export_flat.say.negative"))
    }

    fn status(&self, _: &Cx<'_>) -> String {
        t!("tool.export_flat.hint", alt_key = alt_key())
    }

    fn busy(&self) -> bool {
        false
    }

    fn parts_only(&self) -> bool {
        true
    }

    fn leave(&mut self) {
        self.aim = None;
        self.curved = false;
    }

    fn reset(&mut self) {
        self.leave();
        self.held.let_go();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A groove past both long sides of a board: its edge shows across it, not along its own sides.
    #[test]
    fn the_edge_shows_across_what_runs_past_it() {
        let rectangle = |a: [f64; 2], b: [f64; 2]| vec![a.into(), DVec2::new(b[0], a[1]), b.into(), DVec2::new(a[0], b[1])];
        let board = rectangle([0.0, 0.0], [100.0, 50.0]);
        let length = |lines: Vec<Vec<DVec2>>| lines.iter().flat_map(|l| l.windows(2)).map(|w| w[0].distance(w[1])).sum::<f64>();
        let shown = |a, b| length(across(&board, &[rectangle(a, b)]));
        assert!((shown([20.0, -5.0], [30.0, 55.0]) - 20.0).abs() < 1e-9);
        // Round a corner; flush with the end, past one side only; within.
        assert!((shown([90.0, 40.0], [105.0, 55.0]) - 20.0).abs() < 1e-9);
        assert!((shown([90.0, 40.0], [100.0, 55.0]) - 10.0).abs() < 1e-9);
        assert_eq!(shown([20.0, 10.0], [30.0, 20.0]), 0.0);
    }
}
