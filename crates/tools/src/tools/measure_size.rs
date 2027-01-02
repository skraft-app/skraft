//! « Mesurer une surface » and « Mesurer un volume » (docs/tools/measure-size.md): what was clicked
//! has its measure written on it, or the total of several, at the centre of them all. Nothing is
//! said of what the cursor is over: it would be read as the total. Parts, modules and an open
//! part's bodies are the selection, taken as every tool takes it ([`Picker`], docs/tools/selection.md): what was
//! selected before is measured at once, and what is selected in the tool let go when it is left.
//! Faces, which are no selection, are the tool's ([`Taking`]): a click, Shift to add or take off,
//! a drag over them. The measures are the kernel's, exact, taken in the
//! background ([`Tool::measured`]). Nothing of it is saved.

use std::cell::RefCell;
use std::collections::HashSet;
use std::sync::Arc;

use glam::{DVec2, DVec3};
use skraft_i18n::{t, tp};
use skraft_kernel::{Solid, placed_bounds};
use skraft_model::{EntityPath, Id, mass};

use super::kit::face::face_triangles;
use super::kit::marquee::{toggled, toggled_paths};
use super::kit::pick::Picker;
use super::kit::taken::{Aimed, Taking};
use super::kit::total::{Bounds, around, joined, write_total};
use super::{Command, Cursor, Cx, MAGENTA, Preview, Tool, ToolInput, ToolKind};
use crate::draw::{Brush, Drawing};
use crate::editor::Mark;
use crate::measured::{Measured, Of, Size};

/// The tint of a face under the cursor, or of a part's (`Mark::HoverFaces`).
pub const HOVERED: [f32; 4] = [MAGENTA[0], MAGENTA[1], MAGENTA[2], 0.12];
/// The tint of what is measured: a face, or the faces of a part selected (`Mark::MeasuredFaces`).
pub const MEASURED: [f32; 4] = [MAGENTA[0], MAGENTA[1], MAGENTA[2], 0.25];

/// The parts shown of the occurrences `ids` of the active context and of those at `paths`, each
/// once; in an open part, its bodies `ids`.
fn pieces(cx: &Cx<'_>, ids: &[Id], paths: &[EntityPath]) -> Vec<Measured> {
    if let Some(path) = cx.open_part_path() {
        let Ok((part, level, _)) = cx.doc.resolve_container(&path) else { return vec![] };
        let bodies = cx.scene.open_bodies().filter(|(id, ..)| ids.contains(id));
        return bodies
            .filter_map(|(id, _, at, _)| {
                let shape = level.solid_of(level.child(id)?).clone();
                Some(Measured { part, shape, to_world: at.transform, of: Of::Whole })
            })
            .collect();
    }
    let here = ids.iter().map(|id| cx.context.iter().copied().chain([*id]).collect::<Vec<Id>>());
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for chain in here.chain(paths.iter().map(|p| p.chain().collect())) {
        for at in cx.scene.shown_under(&chain) {
            if let Ok((part, p, to_world)) = cx.doc.resolve_part(&at.entity_path())
                && seen.insert(&at.path)
            {
                out.push(Measured { part, shape: p.shape().clone(), to_world, of: Of::Whole });
            }
        }
    }
    out
}

/// What some of the model is made of, and the box around it, as last worked out: asked at each
/// input and preview, costly for a large module.
#[derive(Default)]
struct Memo(RefCell<Option<(MemoKey, Taken)>>);

#[derive(PartialEq)]
struct MemoKey {
    generation: u64,
    context: Vec<Id>,
    open: Option<EntityPath>,
    ids: Vec<Id>,
    paths: Vec<EntityPath>,
}

#[derive(Clone, Default)]
struct Taken {
    pieces: Arc<[Measured]>,
    bounds: Option<Bounds>,
}

impl Memo {
    fn of(&self, cx: &Cx<'_>, ids: Vec<Id>, paths: Vec<EntityPath>) -> Taken {
        let key = MemoKey { generation: cx.scene.generation(), context: cx.context.to_vec(), open: cx.open_part_path(), ids, paths };
        if let Some((k, t)) = &*self.0.borrow()
            && *k == key
        {
            return t.clone();
        }
        let pieces = pieces(cx, &key.ids, &key.paths);
        let boxes = pieces.iter().filter_map(|p| cx.scene.box_of(&p.shape).map(|(lo, hi)| placed_bounds(&p.to_world, lo, hi)));
        let taken = Taken { bounds: boxes.reduce(joined), pieces: pieces.into() };
        *self.0.borrow_mut() = Some((key, taken.clone()));
        taken
    }
}

/// A face, as it was aimed at.
#[derive(Clone, Debug)]
struct Face {
    path: EntityPath,
    face: u32,
    /// Its part's shape then: once it changed, what was measured is no more.
    shape: Arc<Solid>,
}

impl PartialEq for Face {
    fn eq(&self, o: &Self) -> bool {
        self.path == o.path && self.face == o.face
    }
}

impl Face {
    /// Its triangles, in the world.
    fn triangles(&self, cx: &Cx<'_>) -> Vec<DVec3> {
        let (Some(p), Some((_, part))) = (self.piece(cx), cx.scene.part_at(&self.path)) else { return vec![] };
        face_triangles(&part.mesh, &p.to_world, self.face).into_iter().flatten().collect()
    }
}

impl Aimed for Face {
    fn at(cx: &Cx<'_>, px: DVec2, _: bool) -> Vec<Face> {
        let Some(hit) = cx.pick(px) else { return vec![] };
        let path = hit.path.part_path();
        let Ok((_, part, _)) = cx.doc.resolve_part(&path) else { return vec![] };
        vec![Face { shape: part.shape().clone(), path, face: hit.face }]
    }

    fn piece(&self, cx: &Cx<'_>) -> Option<Measured> {
        let (part, p, to_world) = cx.doc.resolve_part(&self.path).ok()?;
        Arc::ptr_eq(p.shape(), &self.shape).then(|| Measured { part, shape: self.shape.clone(), to_world, of: Of::Face(self.face) })
    }
}

/// « Mesurer une surface » (`surface`), « Mesurer un volume ».
pub struct MeasureSizeTool {
    surface: bool,
    /// Measuring faces, as the selection's scope says; else parts, modules, bodies: the selection.
    by_face: bool,
    faces: Taking<Face>,
    picker: Picker,
    /// What was selected as it started: kept once it is left, unlike what is selected in it.
    found: (Vec<Id>, Vec<EntityPath>),
    /// Shift held as the rectangle was started.
    toggles: bool,
    taken: Memo,
}

impl MeasureSizeTool {
    pub fn surface() -> Self {
        MeasureSizeTool { surface: true, by_face: true, ..Self::volume() }
    }

    pub fn volume() -> Self {
        MeasureSizeTool {
            surface: false,
            by_face: false,
            faces: Taking::default(),
            picker: Picker::default(),
            found: Default::default(),
            toggles: false,
            taken: Memo::default(),
        }
    }

    /// What is measured: the faces taken, or the selection, as the rectangle under way would
    /// leave it.
    fn measures(&self, cx: &Cx<'_>) -> Taken {
        if self.by_face {
            let corners = self.faces.taken.iter().flat_map(|f| f.triangles(cx));
            return Taken { bounds: around(corners), pieces: self.faces.pieces(cx).into() };
        }
        let (ids, paths) = match &self.picker.marquee {
            Some(m) if self.toggles => (toggled(cx.selection, &m.hits), toggled_paths(cx.deep, &m.paths)),
            Some(m) => (m.hits.clone(), m.paths.clone()),
            None => (cx.selection.to_vec(), cx.deep.to_vec()),
        };
        self.taken.of(cx, ids, paths)
    }

    /// A measure alone, as it is written on what it is of.
    fn short(&self, s: &Size, cx: &Cx<'_>) -> String {
        if self.surface {
            return cx.units().area(s.area);
        }
        let volume = cx.units().volume(s.volume);
        s.mass.map_or(volume.clone(), |m| format!("{volume} · {}", mass(m)))
    }

    /// What is measured together, said in full.
    fn said(&self, total: &Size, n: usize, cx: &Cx<'_>) -> String {
        let size = self.short(total, cx);
        match n {
            1 => size,
            n if self.by_face => tp!("tool.measure_size.total_faces", n, size = size),
            n if cx.open_part.is_some() => tp!("tool.measure_size.total_bodies", n, size = size),
            n => tp!("tool.measure_size.total_parts", n, size = size),
        }
    }
}

impl Tool for MeasureSizeTool {
    fn kind(&self) -> ToolKind {
        if self.surface { ToolKind::MeasureSurface } else { ToolKind::MeasureVolume }
    }

    fn input(&mut self, input: &ToolInput, cx: &Cx<'_>) -> Vec<Command> {
        if self.by_face {
            self.faces.input(input, cx);
            return vec![];
        }
        self.picker.shift_released(cx);
        if let ToolInput::DragStart { mods, .. } = input {
            self.toggles = mods.toggle;
        }
        let (out, _) = self.picker.input(input, cx);
        match input {
            // A click beside lets go of what is measured, as Select's.
            ToolInput::Click { mods, .. } if out.is_empty() && !mods.toggle => vec![Command::Select(Vec::new())],
            _ => out,
        }
    }

    fn measured(&self, cx: &Cx<'_>) -> Vec<Arc<Solid>> {
        self.measures(cx).pieces.iter().map(|p| p.shape.clone()).collect()
    }

    fn preview(&self, cx: &Cx<'_>) -> Preview {
        let mut preview = Preview::default();
        if !self.by_face {
            self.picker.preview(&mut preview);
            preview.measures_selection = Some(if self.surface { Mark::MeasuredFaces } else { Mark::Measured });
            // Measured already: its tint left as it is under the cursor.
            preview.hover = preview.hover.filter(|id| !cx.selection.contains(id));
            preview.hover_solid = preview.hover_solid.filter(|p| !cx.in_selection(p));
        }
        let mut drawing = Drawing::default();
        let d = &mut cx.drawer(&mut drawing);
        let hovered = self.faces.hovered().map(|h| (h, HOVERED));
        for (f, tint) in self.faces.taken.iter().map(|f| (f, MEASURED)).chain(hovered) {
            let triangles = f.triangles(cx);
            if !triangles.is_empty() {
                d.brush(Brush::new(tint)).fill_triangles(&triangles);
            }
        }
        let Taken { pieces, bounds } = self.measures(cx);
        write_total(d, cx, &pieces, bounds, |total| self.said(total, pieces.len(), cx));
        preview.drawing = drawing;
        preview
    }

    fn faces(&self, _: &Cx<'_>) -> Option<bool> {
        self.surface.then_some(self.by_face)
    }

    fn take_faces(&mut self, faces: bool) {
        self.by_face = faces;
        self.reset();
    }

    fn started(&mut self, cx: &Cx<'_>) {
        self.found = (cx.selection.to_vec(), cx.deep.to_vec());
    }

    fn lets_go(&self, cx: &Cx<'_>) -> bool {
        (cx.selection, cx.deep) != (&self.found.0[..], &self.found.1[..])
    }

    fn status(&self, cx: &Cx<'_>) -> String {
        if self.by_face {
            return match (self.faces.sweeping(), self.faces.taken.is_empty()) {
                (true, _) => t!("tool.measure_surface.hint.sweep"),
                (false, true) => t!("tool.measure_surface.hint.first"),
                (false, false) => t!("tool.measure_surface.hint.more"),
            };
        }
        let first = if self.surface {
            [t!("tool.measure_surface.hint.pick"), t!("tool.measure_surface.hint.pick_body")]
        } else {
            [t!("tool.measure_volume.hint.pick"), t!("tool.measure_volume.hint.pick_body")]
        };
        let more = [t!("tool.measure_size.hint.more"), t!("tool.measure_size.hint.more_bodies")];
        let any = !cx.selection.is_empty() || !cx.deep.is_empty();
        self.picker.status_in(cx, if any { more.clone() } else { first }, more)
    }

    fn cursor(&self, cx: &Cx<'_>) -> Option<Cursor> {
        let own = if self.surface { Cursor::MeasureSurface } else { Cursor::MeasureVolume };
        Some(match self.by_face {
            true if cx.shift_down => Cursor::SelectPlusMinus,
            true => own,
            false => self.picker.cursor(cx, own),
        })
    }

    fn busy(&self) -> bool {
        self.faces.busy() || self.picker.busy()
    }

    /// Esc during a drag leaves what was measured before it; then it clears that.
    fn back(&mut self) {
        if !self.faces.drop_drag() && !self.picker.back() {
            self.reset();
        }
    }

    fn picks_first(&self) -> bool {
        !self.by_face
    }

    fn keeps_picking(&self) -> bool {
        true
    }

    fn picks_parts(&self) -> bool {
        !self.by_face
    }

    fn leave(&mut self) {
        self.faces.hover.clear();
        self.picker.leave();
    }

    fn reset(&mut self) {
        self.faces = Taking::default();
        self.picker = Picker::default();
    }
}
