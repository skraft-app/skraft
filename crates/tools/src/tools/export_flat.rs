//! « Exporter à plat » (OpenCutList's `SmartExportPart2dActionHandler`,
//! docs/tools/export-flat.md): a part seen flat from the face aimed at, X along the side or the
//! line aimed at, what it gives drawn over the part as the kernel projects it. Shift held keeps
//! the face, X then taken along any line.

use std::sync::Arc;

use glam::{DAffine3, DMat3, DVec2, DVec3};
use skraft_i18n::{t, tp};
use skraft_kernel::flat_file::{DEPTH, DIAMETER, FlatDrawing, FlatFormat, FlatLayout, LineStyle, Rgb};
use skraft_kernel::projection::{Projection, ProjectionTask, Region2, ToolSource, loop_points, parted};
use skraft_kernel::{LengthUnit, Solid};
use skraft_model::{Direction, EntityPath, Frame, Part};

use super::kit::face::{Face, face_triangles};
use super::kit::face_aim::{Hold, axes_on, line_along, line_ends, side_near};
use super::{Command, Cursor, Cx, GREEN, INK, MAGENTA, OptionChoice, OptionValue, Preview, RED, TipKind, Tool};
use super::{ToolInput, ToolKind, ToolOption, alt_key, translucent};
use crate::draw::{BOLD, Brush, Drawer, Drawing, Ends, Pen};
use crate::editor::file_name;
use crate::infer::Curve;

/// The saved choices: the file's format, where the file's origin is, how far an open pocket's tool runs past the
/// edge.
pub const FORMAT: &str = "format";
pub const ORIGIN: &str = "origin";
pub const OVERFLOW: &str = "overflow";
const CORNER: &str = "corner";
const PART: &str = "part";
const DXF: &str = "dxf";
const SVG: &str = "svg";

/// What is drawn of a projection stands this near its curves (mm).
const SAG: f64 = 0.02;
/// The frame around it (pixels off it), its axes' length.
const FRAME_PX: f64 = 15.0;
const AXES_PX: f64 = 60.0;
/// Hidden areas smaller than this are not worth a word (mm²).
const HIDDEN: f64 = 0.1;
/// A projection taking longer than this shows that it is under way (seconds).
const PATIENCE: f64 = 0.15;

/// OpenCutList's colours: the outline, what runs through, the depths; and the faces not read.
const OUTLINE: [f32; 4] = [0.0, 0.0, 1.0, 1.0];
const THROUGH: [f32; 4] = [0.68, 0.227, 1.0, 1.0];
const CLEARED: [f32; 4] = [0.212, 0.212, 1.0, 1.0];
/// An overflow computed, apart from one drawn (magenta).
const COMPUTED: [f32; 4] = [1.0, 0.25, 0.0, 1.0];
const MISSED: [f32; 4] = [1.0, 0.03, 0.02, 0.45];

/// A part to project: its final shape, its machining bodies, how.
#[derive(Clone, Debug)]
pub struct ProjectionPreview {
    pub shape: Arc<Solid>,
    /// In the order of the task's.
    pub tools: Vec<Arc<Solid>>,
    pub task: ProjectionTask,
}

impl ProjectionPreview {
    /// `part` seen in `frame` (its axes), its open pockets run `overflow` past its edge (mm).
    pub(crate) fn of(part: &Part, frame: DAffine3, overflow: f64) -> Self {
        let (tools, placed) = (part.negatives().enumerate()).map(|(i, b)| (part.solid_of(b).clone(), (i as u32 + 1, b.placement))).unzip();
        let task = ProjectionTask { frame, overflow: Some(overflow).filter(|o| *o > 0.0), tools: placed };
        ProjectionPreview { shape: part.shape().clone(), tools, task }
    }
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
    /// Its origin the part's, else the outline's lower left corner.
    from_part: bool,
}

impl FlatExport {
    /// The file, of the projection `p` asked for.
    pub fn file(&self, p: &Projection) -> Vec<u8> {
        FlatDrawing::new(p, origin(p, self.from_part), &self.layout, &self.part).to_file()
    }
}

/// The app's layout of the flat files, in `unit` (docs/decisions/0095-flat-files-laid-out-line-by-line.md):
/// strokes alone, the layers named in the user's language, a depth's by it.
pub fn flat_layout(unit: LengthUnit) -> FlatLayout {
    let line = |name: String, stroke: Rgb| LineStyle { written: true, name, stroke: Some(stroke), fill: None };
    FlatLayout {
        format: FlatFormat::default(),
        unit,
        depth_to_z: false,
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
    /// The slopes, cones and rounds, of no one depth.
    shaped: Vec<Vec<DVec3>>,
    /// By kind ([`cut_kind`]): what runs through, at the part's bottom.
    cuts: [CutLines; 4],
}

/// The lines of the cuts of a kind, a row of the layout's.
#[derive(Debug, Default)]
struct CutLines {
    within: Vec<Vec<DVec3>>,
    /// What of the tools' traces runs past the part's edge, as drawn or found again.
    over: Vec<Vec<DVec3>>,
    /// The same, computed ([`OVERFLOW`]).
    computed: Vec<Vec<DVec3>>,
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
        let borders: Vec<Vec<DVec2>> = p.outline.iter().flat_map(rings).collect();
        let mut out = Lines::default();
        for r in &p.outline {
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
        for m in &p.machinings {
            let depth = if m.through { p.thickness } else { m.depth };
            // As written: what the tool runs over, apart where it runs past the edge.
            let laid = |lines: Vec<Vec<DVec2>>| {
                lines.into_iter().map(|l| l.into_iter().map(|q| q.extend(-depth)).collect::<Vec<_>>()).collect::<Vec<_>>()
            };
            for (cut, ring) in m.cuts.iter().flat_map(|c| rings(&c.region).map(move |r| (c, r))) {
                let runs_over = m.open && !matches!(cut.source, ToolSource::Trace | ToolSource::Refused);
                let CutLines { within, over, computed } = &mut out.cuts[cut_kind(m.through, cut.bore.is_some())];
                let past_edge = if cut.source == ToolSource::Walls { computed } else { over };
                if runs_over {
                    let pieces = parted(&ring, &borders);
                    let lines = |out: bool| chained(pieces.iter().filter(|p| p.2 == out).map(|p| (p.0, p.1)));
                    past_edge.extend(laid(lines(true)));
                    within.extend(laid(lines(false)));
                } else {
                    let closed = ring.iter().chain(ring.first()).copied().collect();
                    within.extend(laid(vec![closed]));
                }
            }
        }
        out
    }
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

pub(crate) fn format(cx: &Cx<'_>) -> FlatFormat {
    if cx.choice(FORMAT) == Some(SVG) { FlatFormat::Svg } else { FlatFormat::Dxf }
}

/// Is the file's origin the part's?
fn from_part(cx: &Cx<'_>) -> bool {
    cx.choice(ORIGIN) == Some(PART)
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

#[derive(Default)]
pub struct ExportFlatTool {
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
        let asked = ProjectionPreview::of(part, frame, cx.length(OVERFLOW));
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
        // The bar's format is the layout's.
        let layout = FlatLayout { format: format(cx), ..cx.flat_layout.clone() };
        let part = self.part_name(cx);
        let name = match self.view {
            Some(v) => format!("{part} - {}", v.label().to_uppercase()),
            None => part.clone(),
        };
        let name = file_name(&name, layout.format.extension());
        FlatExport { asked: self.asked.clone(), name, part, layout, from_part: from_part(cx) }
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
            draw(&cut.within, false, Pen::new(if *through { THROUGH } else { CLEARED }).width(2.0));
        }
        if layout.outline.written {
            draw(&l.outline, true, Pen::new(OUTLINE).width(2.5));
        }
        for (_, _, cut) in cuts.iter().filter(|c| c.1) {
            draw(&cut.over, false, Pen::new(MAGENTA).width(2.0).dashed());
            draw(&cut.computed, false, Pen::new(COMPUTED).width(2.0).dashed());
        }
        if let Some((lo, hi)) = p.bounds() {
            let off = DVec2::splat(d.px(((lo + hi) / 2.0).extend(0.0), FRAME_PX));
            let (from, size) = (lo - off, hi - lo + 2.0 * off);
            d.pen(Pen::new(INK).dashed()).rectangle(from.extend(0.0), DVec3::X * size.x, DVec3::Y * size.y);
            let origin = origin(p, from_part(cx)).extend(0.0);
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
        ToolKind::ExportFlat
    }

    fn cursor(&self, _cx: &Cx<'_>) -> Option<Cursor> {
        Some(Cursor::ExportFlat)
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

    fn options(&self, cx: &Cx<'_>) -> Vec<ToolOption> {
        let choice = |value, label, tip| OptionChoice { value, label, tip, icon: None };
        let origin = if from_part(cx) { PART } else { CORNER };
        let format = if format(cx) == FlatFormat::Svg { SVG } else { DXF };
        vec![
            ToolOption {
                key: FORMAT,
                label: t!("tool.export_flat.option.format"),
                tip: t!("tool.export_flat.option.format_tip"),
                value: OptionValue::Choice(format.into()),
                choices: vec![
                    choice(DXF, t!("tool.export_flat.option.dxf"), t!("tool.export_flat.option.dxf_tip")),
                    choice(SVG, t!("tool.export_flat.option.svg"), t!("tool.export_flat.option.svg_tip")),
                ],
                saved: true,
                icon: None,
                swatch: None,
            },
            ToolOption {
                key: ORIGIN,
                label: t!("tool.export_flat.option.origin"),
                tip: t!("tool.export_flat.option.origin_tip"),
                value: OptionValue::Choice(origin.into()),
                choices: vec![
                    choice(CORNER, t!("tool.export_flat.option.corner"), t!("tool.export_flat.option.corner_tip")),
                    choice(PART, t!("tool.export_flat.option.part"), t!("tool.export_flat.option.part_tip")),
                ],
                saved: true,
                icon: None,
                swatch: None,
            },
            ToolOption {
                key: OVERFLOW,
                label: t!("tool.export_flat.option.overflow"),
                tip: t!("tool.export_flat.option.overflow_tip"),
                value: OptionValue::Length(cx.length(OVERFLOW)),
                choices: vec![],
                saved: true,
                icon: None,
                swatch: None,
            },
        ]
    }

    fn option_refused(&self, key: &str, value: &OptionValue) -> Option<String> {
        let negative = key == OVERFLOW && matches!(value, OptionValue::Length(l) if *l < 0.0);
        negative.then(|| t!("tool.export_flat.say.negative"))
    }

    fn status(&self) -> String {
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
