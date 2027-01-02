//! Paint (SketchUp's paint bucket, OpenCutList's Smart Paint, docs/render/look.md): a click paints
//! the part under the cursor — every part of a module, the whole selection when it is in
//! it — or a single face of its part, with the current material (none: the paint is removed).
//! The selection's scope says which, « Faces » one of its choices. A part's material is on its
//! definition: the scope says whether its other copies take it too, or the ones painted become a
//! part of their own
//! (docs/decisions/0057-materials-on-the-definition-typed-sources.md). Under
//! « Parts » (docs/tools/selection.md), the part under the cursor at any depth, in its module —
//! the parts selected when it is one of them —, and the level chosen in the tree drop-up.
//! Painting parts, a drag draws a rectangle: what it encloses (left to right) or touches
//! (right to left) is painted, at once when it is released (one step); Esc drops it. What a click
//! would paint is drawn in the colour it would take. The other modifier held (Command on macOS,
//! Alt elsewhere) holds « Prélever » over it (`sample.rs`, the tool stack,
//! docs/tools/interaction.md#tool-stack).

use super::DragClicks;
use skraft_i18n::t;
use skraft_model::{EntityPath, Family, Operation, Scope};

use super::kit::marquee::{MIN_MARQUEE, marquee_hits, marquee_parts};
use super::{Command, Cx, Marquee, OptionValue, PaintPreview, PaintTarget, Preview, Tool, ToolInput, ToolKind, ToolOption, alt_key};
use crate::scene::Hit;

/// The scope chosen: every occurrence by default.
fn scope(cx: &Cx<'_>) -> Scope {
    super::kit::scope::scope(cx, Scope::All)
}

/// Where what the tool lays goes, on a part and on a face (none: not there): a material on the
/// part, a covering on a face, a finish on either (docs/decisions/0057-materials-on-the-definition-typed-sources.md).
fn layers(cx: &Cx<'_>) -> (Option<Family>, Option<Family>) {
    match cx.family {
        Family::Material => (Some(Family::Material), None),
        Family::Covering => (None, Some(Family::Covering)),
        Family::Finish => (Some(Family::Finish), Some(Family::Finish)),
    }
}

#[derive(Default)]
pub struct PaintTool {
    hover: Option<Hit>,
    /// The rectangle dragged (painting parts).
    marquee: Option<Marquee>,
    /// Where what it lays goes on a part and on a face, does it go on faces (the selection's scope)?
    by_face: bool,
    /// Painting faces at the last input: so chosen, or what it lays goes only there.
    faces: bool,
    /// The other modifier held at the last input: pressed, it holds « Prélever »; still held
    /// once that hands back (Esc), it does not again.
    alt: bool,
}

impl PaintTool {
    /// Does a click paint a face: what the tool lays goes only there, or the selection's scope
    /// says so where it goes on either.
    fn paints_faces(&self, cx: &Cx<'_>) -> bool {
        match layers(cx) {
            (None, _) => true,
            (_, None) => false,
            _ => self.by_face,
        }
    }

    /// The part `hit` is on, under the active context (« Parts »).
    fn part(hit: &Hit, cx: &Cx<'_>) -> Option<EntityPath> {
        Some(hit.path.part_path()).filter(|p| p.occurrences.starts_with(cx.context))
    }

    /// The occurrences `ids` of the active context, as paths from the root (its guides left
    /// out).
    fn paths_of(ids: &[skraft_model::Id], cx: &Cx<'_>) -> Vec<EntityPath> {
        ids.iter().filter(|id| cx.is_occurrence(**id)).map(|id| EntityPath::new(cx.context.to_vec(), *id)).collect()
    }

    /// The parts (or modules) `paths` painted.
    fn parts(paths: Vec<EntityPath>, cx: &Cx<'_>) -> PaintTarget {
        PaintTarget::Parts { paths, layer: layers(cx).0.unwrap_or(Family::Material), scope: scope(cx) }
    }

    /// What the rectangle `m` takes: parts at any depth (« Parts »), else the active context's
    /// occurrences (its guides left out).
    fn hits(m: &Marquee, cx: &Cx<'_>) -> (Vec<skraft_model::Id>, Vec<EntityPath>) {
        if cx.parts {
            return (Vec::new(), marquee_parts(cx, m.from, m.to, m.crossing));
        }
        let ids = marquee_hits(cx, m.from, m.to, m.crossing).into_iter().filter(|id| cx.is_occurrence(*id)).collect();
        (ids, Vec::new())
    }

    /// What the rectangle `m` (its hits worked out) paints, if anything.
    fn rectangle_target(m: &Marquee, cx: &Cx<'_>) -> Option<PaintTarget> {
        let paths = if m.paths.is_empty() { Self::paths_of(&m.hits, cx) } else { m.paths.clone() };
        (!paths.is_empty()).then(|| Self::parts(paths, cx))
    }

    /// What a click on `hit` paints.
    fn target(&self, hit: &Hit, cx: &Cx<'_>) -> Result<PaintTarget, String> {
        if self.faces {
            let layer = layers(cx).1.unwrap_or(Family::Covering);
            return Ok(PaintTarget::Face { path: hit.path.clone(), face: hit.face, layer });
        }
        if cx.parts {
            let path = Self::part(hit, cx).ok_or_else(|| t!("tool.paint.outside"))?;
            let paths = if cx.deep.contains(&path) { cx.deep.to_vec() } else { vec![path] };
            return Ok(Self::parts(paths, cx));
        }
        let id = cx.selectable(&hit.path).ok_or_else(|| t!("tool.paint.outside"))?;
        let ids = if cx.selection.contains(&id) { cx.selection.to_vec() } else { vec![id] };
        Ok(Self::parts(Self::paths_of(&ids, cx), cx))
    }

    /// The operation painting `target` with the current material.
    fn paint(target: PaintTarget, cx: &Cx<'_>) -> Result<Operation, String> {
        let material = cx.material;
        Ok(match target {
            PaintTarget::Parts { paths, layer, scope } => Operation::PaintParts { targets: paths, layer, material, scope },
            PaintTarget::Face { path, face, layer } => {
                let (part, _, _) = cx.doc.resolve_part(&path).map_err(|e| e.to_string())?;
                Operation::PaintFaces { part, faces: vec![face], layer, material }
            }
        })
    }
}

impl Tool for PaintTool {
    fn kind(&self) -> ToolKind {
        ToolKind::Paint
    }

    fn cursor(&self, cx: &Cx<'_>) -> Option<crate::tools::Cursor> {
        Some(if self.paints_faces(cx) { crate::tools::Cursor::PaintFace } else { crate::tools::Cursor::PaintPart })
    }

    fn input(&mut self, input: &ToolInput, cx: &Cx<'_>) -> Vec<Command> {
        self.faces = self.paints_faces(cx);
        // The other modifier pressed: « Prélever » over it, until released (not while a
        // rectangle is dragged).
        let pressed = cx.alt_down && !self.alt;
        self.alt = cx.alt_down;
        if pressed && self.marquee.is_none() {
            self.hover = None;
            return vec![Command::Hold(ToolKind::Sample)];
        }
        match input {
            ToolInput::Hover { px } => self.hover = if self.marquee.is_some() { None } else { cx.pick(*px) },
            ToolInput::DragStart { px, .. } => {
                self.hover = None;
                self.marquee = Some(Marquee::new(*px, *px));
            }
            ToolInput::Drag { px } => {
                if let Some(m) = &self.marquee {
                    let mut m = Marquee { selects: false, ..Marquee::new(m.from, *px) };
                    (m.hits, m.paths) = Self::hits(&m, cx);
                    self.marquee = Some(m);
                }
            }
            ToolInput::DragEnd { px, mods } => {
                // Esc during the drag dropped it.
                let Some(m) = self.marquee.take() else { return vec![] };
                if (*px - m.from).abs().max_element() < MIN_MARQUEE {
                    return self.input(&ToolInput::Click { px: *px, mods: *mods }, cx);
                }
                let mut m = Marquee::new(m.from, *px);
                (m.hits, m.paths) = Self::hits(&m, cx);
                return match Self::rectangle_target(&m, cx).map(|t| Self::paint(t, cx)) {
                    Some(Ok(op)) => vec![Command::Apply(op)],
                    Some(Err(why)) => vec![super::refuse(why)],
                    None => vec![],
                };
            }
            ToolInput::Click { px, .. } => {
                let Some(hit) = cx.pick(*px) else { return vec![] };
                return match self.target(&hit, cx).and_then(|t| Self::paint(t, cx)) {
                    Ok(op) => vec![Command::Apply(op)],
                    Err(why) => vec![super::refuse(why)],
                };
            }
            _ => {}
        }
        vec![]
    }

    fn preview(&self, cx: &Cx<'_>) -> Preview {
        let paint = |target| Some(PaintPreview { material: cx.material, target });
        if let Some(m) = &self.marquee {
            return Preview { marquee: Some(m.clone()), paint: Self::rectangle_target(m, cx).and_then(paint), ..Default::default() };
        }
        let Some(hit) = &self.hover else { return Preview::default() };
        let paint = self.target(hit, cx).ok().and_then(paint);
        if self.faces {
            // A face belongs to the part: every occurrence of it changes.
            let path: EntityPath = hit.path.clone();
            return Preview { hover_solid: Some(path.clone()), propagate: Some(path), paint, ..Default::default() };
        }
        if cx.parts {
            return Preview { hover_solid: Self::part(hit, cx), paint, ..Default::default() };
        }
        Preview { hover: cx.selectable(&hit.path), paint, ..Default::default() }
    }

    fn options(&self, cx: &Cx<'_>) -> Vec<ToolOption> {
        let faces = self.paints_faces(cx);
        let aimed = self.hover.as_ref().and_then(|h| Self::part(h, cx));
        let texts = super::kit::scope::ScopeTexts {
            label: t!("tool.paint.option.scope"),
            tip: t!("tool.paint.option.scope_tip"),
            all: t!("tool.paint.option.all"),
            all_tip: t!("tool.paint.option.all_tip"),
            this: t!("tool.paint.option.this"),
            this_tip: t!("tool.paint.option.this_tip"),
        };
        vec![if faces {
            // A face is painted on every copy of its part, whatever the scope kept for the parts.
            let option = ToolOption {
                value: OptionValue::Choice(super::kit::scope::ALL.into()),
                ..super::kit::scope::scope_option(cx, Scope::All, texts)
            };
            super::kit::scope::greyed(option, &t!("tool.paint.option.scope_faces"))
        } else {
            super::kit::scope::copies_scope_option(cx, aimed.as_ref(), texts, |n| t!("tool.paint.option.all_count", count = n))
        }]
    }

    /// The choice offered only where what the tool lays goes on both.
    fn faces(&self, cx: &Cx<'_>) -> Option<bool> {
        matches!(layers(cx), (Some(_), Some(_))).then_some(self.by_face)
    }

    fn take_faces(&mut self, faces: bool) {
        (self.by_face, self.faces) = (faces, faces);
        self.hover = None;
    }

    fn status(&self, _: &Cx<'_>) -> String {
        match &self.marquee {
            Some(m) if m.crossing => t!("tool.select.hint.crossing"),
            Some(_) => t!("tool.select.hint.window"),
            None if self.faces => t!("tool.paint.hint", alt_key = alt_key()),
            None => t!("tool.paint.hint_rectangle", alt_key = alt_key()),
        }
    }

    /// Painting faces, a drag paints where it is released; parts, it draws a rectangle.
    fn drag_clicks(&self) -> DragClicks {
        if self.faces { DragClicks::Release } else { DragClicks::No }
    }

    fn busy(&self) -> bool {
        self.marquee.is_some()
    }

    /// Painting parts only: a face is a part's, at any depth already.
    fn picks_parts(&self) -> bool {
        !self.faces
    }

    /// The level chosen in the tree drop-up is painted, not selected (docs/tools/selection.md).
    fn tree_pick(&self, path: &EntityPath, cx: &Cx<'_>) -> Option<Vec<Command>> {
        if self.paints_faces(cx) {
            return Some(Vec::new());
        }
        let PaintTarget::Parts { paths, layer, scope } = Self::parts(vec![path.clone()], cx) else { return None };
        let op = Operation::PaintParts { targets: paths, layer, material: cx.material, scope };
        Some(vec![Command::Apply(op)])
    }

    fn leave(&mut self) {
        self.hover = None;
    }

    fn reset(&mut self) {
        self.hover = None;
        self.marquee = None;
    }
}
