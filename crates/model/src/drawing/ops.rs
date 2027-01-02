//! The drawing's operations (docs/ui/drawing.md, decision 0049): presentations, sheets, elements,
//! compositions and their occurrences.

use std::collections::HashMap;

use glam::{DAffine2, DAffine3, DVec2};
use serde::{Deserialize, Serialize};
use skraft_i18n::t;

use super::{
    Border, Container, Drawing, DrawnSheet, Element, ElementComposition, ElementKind, Look, Occurrence, Paper, PaperAnchor, Place,
    Presentation, Projection, Sheet, Subject, ViewKind,
};
use crate::document::{name_base, numbered_name};
use crate::props::is_key;
use crate::{ComponentKind, Document, EXPLODE_MAX, EntityPath, Error, FastSet, Id, PlacedPart, Refusal, Result, Shown, Value};

/// What a field's value is set on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FieldOn {
    Presentation(Id),
    Sheet(Id),
    Occurrence(Id),
}

/// Those of `parts` placed at `paths` or under them.
fn parts_at(mut parts: Vec<PlacedPart>, paths: &[EntityPath]) -> Vec<PlacedPart> {
    let chains: FastSet<Vec<Id>> = paths.iter().map(|p| p.chain().collect()).collect();
    parts.retain(|p| {
        let chain: Vec<Id> = p.path.chain().collect();
        (1..=chain.len()).any(|n| chains.contains(&chain[..n]))
    });
    parts
}

impl Document {
    pub fn drawing(&self) -> &Drawing {
        &self.drawing
    }

    /// The drawing, to compare a later one with.
    pub fn shared_drawing(&self) -> std::sync::Arc<Drawing> {
        self.drawing.clone()
    }

    /// The parts a view shows, in its subject's axes, the hidden ones left out, moved apart when
    /// it is exploded.
    pub fn subject_parts<'a>(&self, shown: impl Into<Shown<'a>>) -> Vec<PlacedPart> {
        let Shown { subject, explode } = shown.into();
        let mut out = match subject {
            Subject::Model => self.placed_parts(),
            Subject::Component(c) => match self.component(*c).map(|c| &c.kind) {
                Ok(ComponentKind::Part(p)) => vec![PlacedPart {
                    path: EntityPath::root(*c),
                    part: *c,
                    transform: DAffine3::IDENTITY,
                    shape: p.shape().clone(),
                    material: p.material,
                    finish: p.finish,
                    hidden_at: None,
                }],
                Ok(ComponentKind::Module(_)) => {
                    let mut out = Vec::new();
                    self.walk(*c, &mut Vec::new(), DAffine3::IDENTITY, None, &mut out, 0, None);
                    out
                }
                Err(_) => Vec::new(),
            },
            Subject::Occurrences(paths) => parts_at(self.placed_parts(), paths),
            Subject::Groups { groups, within } => {
                let parts = parts_at(self.placed_parts(), &crate::cutlist::paths_in_groups(self, groups));
                if within.is_empty() { parts } else { parts_at(parts, within) }
            }
        };
        out.retain(|p| p.hidden_at.is_none());
        super::explode::move_apart(self, &mut out, explode);
        out
    }

    pub(super) fn drawing_mut(&mut self) -> &mut Drawing {
        std::sync::Arc::make_mut(&mut self.drawing)
    }

    // ---- Presentations -------------------------------------------------------------------

    /// A presentation added last, « Présentation n » unless named.
    pub(crate) fn add_presentation(&mut self, name: Option<&str>) -> Result<Id> {
        let id = self.fresh_id();
        let n = self.drawing.presentations.len() + 1;
        let name = name.map(str::to_owned).unwrap_or_else(|| t!("drawing.presentation_name", n = n));
        self.drawing_mut().presentations.push(Presentation {
            id,
            name,
            projection: Projection::default(),
            props: Default::default(),
            sheets: Vec::new(),
        });
        Ok(id)
    }

    pub(crate) fn set_presentation(&mut self, presentation: Id, name: &str, projection: Projection) -> Result<()> {
        let p = self.presentation_mut(presentation)?;
        (p.name, p.projection) = (name.to_owned(), projection);
        Ok(())
    }

    /// The drawing's dimensions' text height (docs/ui/drawing.md#dimensions).
    pub(crate) fn set_dim_text(&mut self, size: f64) -> Result<()> {
        if !crate::DIM_TEXT_RANGE.contains(&size) {
            return Err(Error::Invalid(Refusal::BadElement));
        }
        self.drawing_mut().dim_text = Some(size);
        Ok(())
    }

    fn presentation_mut(&mut self, id: Id) -> Result<&mut Presentation> {
        self.drawing_mut().presentations.iter_mut().find(|p| p.id == id).ok_or(Error::NotFound(id))
    }

    /// A presentation deleted, with its sheets.
    pub(crate) fn delete_presentation(&mut self, presentation: Id) -> Result<()> {
        let d = self.drawing_mut();
        let i = d.presentations.iter().position(|p| p.id == presentation).ok_or(Error::NotFound(presentation))?;
        d.presentations.remove(i);
        self.prune_compositions();
        self.prune_assets();
        Ok(())
    }

    pub(crate) fn move_presentation(&mut self, presentation: Id, index: usize) -> Result<()> {
        let d = self.drawing_mut();
        let i = d.presentations.iter().position(|p| p.id == presentation).ok_or(Error::NotFound(presentation))?;
        let p = d.presentations.remove(i);
        d.presentations.insert(index.min(d.presentations.len()), p);
        Ok(())
    }

    // ---- Sheets --------------------------------------------------------------------------

    /// Where a sheet goes: presentation `id`, else the first, made if there is none.
    fn presentation_for(&mut self, id: Option<Id>) -> Result<Id> {
        match id {
            Some(id) => self.drawing.presentation(id).map(|p| p.id).ok_or(Error::NotFound(id)),
            None => match self.drawing.presentations.first() {
                Some(p) => Ok(p.id),
                None => self.add_presentation(None),
            },
        }
    }

    pub(crate) fn add_sheet(&mut self, presentation: Option<Id>, name: Option<&str>, paper: Paper) -> Result<Id> {
        if !paper.is_valid() {
            return Err(Error::Invalid(Refusal::BadPaper));
        }
        let p = self.presentation_for(presentation)?;
        let id = self.fresh_id();
        let p = self.presentation_mut(p)?;
        let n = p.sheets.len() + 1;
        let name = name.map(str::to_owned).unwrap_or_else(|| t!("drawing.sheet_name", n = n));
        p.sheets.push(Sheet { id, name, paper, elements: Vec::new(), grid: 0.0, border: None, props: Default::default() });
        Ok(id)
    }

    /// `sheets` added last to `presentation` (none: a new one, made for them); the first of them.
    pub(crate) fn add_drawn_sheets(&mut self, presentation: Option<Id>, paper: Paper, sheets: &[DrawnSheet]) -> Result<Id> {
        let presentation = match presentation {
            Some(p) => p,
            None => self.add_presentation(None)?,
        };
        let mut first = None;
        for drawn in sheets {
            let sheet = self.add_sheet(Some(presentation), drawn.name.as_deref(), paper)?;
            first.get_or_insert(sheet);
            let mut ids: Vec<Id> = Vec::new();
            for element in &drawn.elements {
                let mut kind = element.kind.clone();
                if let Some(view) = kind.hung_on_mut() {
                    *view = *ids.get(view.0 as usize).ok_or(Error::Invalid(Refusal::BadElement))?;
                }
                ids.push(self.add_element(Container::Sheet(sheet), &kind, element.anchor)?);
            }
        }
        first.ok_or(Error::Invalid(Refusal::BadElement))
    }

    fn sheet_mut(&mut self, id: Id) -> Result<&mut Sheet> {
        self.drawing_mut().presentations.iter_mut().flat_map(|p| &mut p.sheets).find(|s| s.id == id).ok_or(Error::NotFound(id))
    }

    pub(crate) fn set_sheet(&mut self, sheet: Id, name: &str, paper: Paper, grid: f64, border: Option<Border>) -> Result<()> {
        if !paper.is_valid() || !(0.0..=100.0).contains(&grid) || border.is_some_and(|b| !b.fits(paper)) {
            return Err(Error::Invalid(Refusal::BadPaper));
        }
        let s = self.sheet_mut(sheet)?;
        let from = s.paper;
        if from != paper {
            s.elements.iter_mut().for_each(|e| e.follow(from, paper));
        }
        (s.name, s.paper, s.grid, s.border) = (name.to_owned(), paper, grid, border);
        Ok(())
    }

    pub(crate) fn delete_sheet(&mut self, sheet: Id) -> Result<()> {
        let d = self.drawing_mut();
        let p = d.presentations.iter_mut().find(|p| p.sheets.iter().any(|s| s.id == sheet)).ok_or(Error::NotFound(sheet))?;
        p.sheets.retain(|s| s.id != sheet);
        self.prune_compositions();
        self.prune_assets();
        Ok(())
    }

    /// A sheet moved to `index` of presentation `to` (none: its own).
    pub(crate) fn move_sheet(&mut self, sheet: Id, to: Option<Id>, index: usize) -> Result<()> {
        let from = self.drawing.presentation_of(sheet).ok_or(Error::NotFound(sheet))?.id;
        let to = to.unwrap_or(from);
        self.drawing.presentation(to).ok_or(Error::NotFound(to))?;
        let p = self.presentation_mut(from)?;
        let i = p.sheets.iter().position(|s| s.id == sheet).ok_or(Error::NotFound(sheet))?;
        let s = p.sheets.remove(i);
        let p = self.presentation_mut(to)?;
        p.sheets.insert(index.min(p.sheets.len()), s);
        Ok(())
    }

    /// A copy of sheet `sheet` at `index` of presentation `to`: its elements under fresh ids, what
    /// hangs on a view following it, its occurrences placing the same compositions; its name, or if
    /// that presentation has it the next free « Feuille n » for a default name, else numbered.
    /// Gives it.
    pub(crate) fn copy_sheet(&mut self, sheet: Id, to: Id, index: usize) -> Result<Id> {
        let source = self.drawing.sheet(sheet).ok_or(Error::NotFound(sheet))?.clone();
        self.drawing.presentation(to).ok_or(Error::NotFound(to))?;
        let elements = self.fresh_copies(&source.elements);
        let id = self.fresh_id();
        let p = self.presentation_mut(to)?;
        let name = {
            let taken = |n: &str| p.sheets.iter().any(|s| s.name == n);
            let number = source.name.rsplit(|c: char| !c.is_ascii_digit()).next().and_then(|n| n.parse::<usize>().ok());
            let default = number.is_some_and(|n| t!("drawing.sheet_name", n = n) == source.name);
            if !taken(&source.name) {
                source.name.clone()
            } else if default {
                (p.sheets.len() + 1..).map(|n| t!("drawing.sheet_name", n = n)).find(|n| !taken(n)).expect("a free number")
            } else {
                numbered_name(name_base(&source.name), 2, taken)
            }
        };
        p.sheets.insert(index.min(p.sheets.len()), Sheet { id, name, elements, ..source });
        Ok(id)
    }

    // ---- Elements ------------------------------------------------------------------------

    /// Element `id` stands in `container`.
    fn check_beside(&self, id: Id, container: Container) -> Result<()> {
        if self.drawing.container_of(id) == Some(container) { Ok(()) } else { Err(Error::Invalid(Refusal::SplitView)) }
    }

    /// `view`, what an element of `container` hangs on, is a view there.
    fn check_hung(&self, view: Id, container: Container) -> Result<()> {
        if self.drawing.view(view).is_none() {
            return Err(Error::Invalid(Refusal::BadElement));
        }
        self.check_beside(view, container)
    }

    /// `kind` is fit to be in `container`, as element `own` if it is one already.
    fn check_element(&self, kind: &ElementKind, container: Container, own: Option<Id>) -> Result<()> {
        let finite = |v: DVec2| v.is_finite();
        let ok = match kind {
            ElementKind::View(v) if !(0.0..=100.0).contains(&v.margin) || v.border.is_some_and(|w| !super::BORDER_WIDTHS.contains(&w)) => {
                false
            }
            ElementKind::View(v) => match &v.kind {
                ViewKind::Base { subject, look, scale, at } => {
                    let look_ok = match look {
                        Look::Standard(_) => true,
                        Look::Camera { forward, up, perspective } => {
                            forward.is_finite()
                                && up.is_finite()
                                && forward.length() > 1e-9
                                && perspective.is_none_or(|p| {
                                    p.eye.is_finite() && p.fov_y > 0.0 && p.fov_y < 3.0 && p.size.is_finite() && p.size.min_element() > 0.0
                                })
                        }
                    };
                    // One turned already, from an older file, keeps its look.
                    let same = |o| matches!(self.drawing.view(o).map(|v| &v.kind), Some(ViewKind::Base { look: l, .. }) if l == look);
                    if !look.is_straight() && own.is_some_and(|o| self.drawing.has_projected_views(o) && !same(o)) {
                        return Err(Error::Invalid(Refusal::ProjectedFromTurned));
                    }
                    let subject_ok = match subject {
                        Subject::Model => true,
                        // A material gone leaves it empty, to be set to another.
                        Subject::Groups { groups, .. } => !groups.is_empty(),
                        Subject::Component(c) => self.components.contains_key(c),
                        Subject::Occurrences(paths) => !paths.is_empty(),
                    };
                    let crop_ok = v.crop.is_none_or(|c| finite(c.lo) && finite(c.hi) && c.hi.cmpgt(c.lo).all());
                    let explode_ok = v.explode.to_array().iter().all(|x| (0.0..=EXPLODE_MAX).contains(x));
                    look_ok && subject_ok && crop_ok && explode_ok && scale.is_finite() && *scale > 0.0 && finite(*at)
                }
                ViewKind::Projected { base, distance, .. } => {
                    if Some(*base) == own || own.is_some_and(|o| self.drawing.projections_of(o).contains(base)) {
                        return Err(Error::Invalid(Refusal::ProjectionLoop));
                    }
                    let same = |o| matches!(self.drawing.view(o).map(|v| &v.kind), Some(ViewKind::Projected { base: b, .. }) if b == base);
                    match self.drawing.resolve(*base) {
                        None => return Err(Error::NotFound(*base)),
                        Some(r) if !r.is_straight() && !own.is_some_and(same) => {
                            return Err(Error::Invalid(Refusal::ProjectedFromTurned));
                        }
                        Some(_) => {
                            self.check_beside(*base, container)?;
                            distance.is_finite()
                        }
                    }
                }
            },
            ElementKind::Text { at, size, .. } => finite(*at) && size.is_finite() && *size > 0.0,
            ElementKind::Line { from, to } => finite(*from) && finite(*to),
            ElementKind::Rect { min, max } => finite(*min) && finite(*max),
            ElementKind::Circle { center, radius } => finite(*center) && radius.is_finite() && *radius > 0.0,
            ElementKind::Image { asset, min, max } => self.assets.contains_key(asset) && finite(*min) && finite(*max),
            ElementKind::Dimension(dim) => {
                self.check_hung(dim.view, container)?;
                let anchor_ok = |a: &crate::Anchor| a.at.is_finite();
                dim.text.is_none_or(|t| crate::DIM_TEXT_RANGE.contains(&t))
                    && match &dim.kind {
                        crate::DimKind::Linear { a, b, offset, across, .. } => {
                            anchor_ok(a) && anchor_ok(b) && offset.is_finite() && across.is_none_or(|v| v.is_finite() && v.length() > 1e-9)
                        }
                        crate::DimKind::Run { from, points, orient, offset, .. } => {
                            matches!(orient, crate::Orient::Horizontal | crate::Orient::Vertical)
                                && offset.is_finite()
                                && !points.is_empty()
                                && points.iter().chain([from]).all(anchor_ok)
                        }
                        crate::DimKind::Rise { edge, offset, .. } => anchor_ok(edge) && offset.is_finite(),
                        crate::DimKind::Radius { edge, at, .. }
                        | crate::DimKind::Chamfer { edge, at }
                        | crate::DimKind::Note { on: edge, at, .. } => anchor_ok(edge) && finite(*at),
                        crate::DimKind::Angle { a, b, at } => anchor_ok(a) && anchor_ok(b) && finite(*at),
                    }
            }
            ElementKind::PartsTable(t) => {
                self.check_hung(t.view, container)?;
                // A material gone leaves it empty, to be set to another.
                finite(t.at) && t.text.is_none_or(|h| crate::DIM_TEXT_RANGE.contains(&h))
            }
            ElementKind::Marks(m) => {
                self.check_hung(m.view, container)?;
                m.text.is_none_or(|h| crate::DIM_TEXT_RANGE.contains(&h)) && m.moved.iter().all(|x| finite(x.at))
            }
            ElementKind::Occurrence(i) => {
                self.drawing.composition(i.composition).ok_or(Error::NotFound(i.composition))?;
                if let Container::Composition(b) = container
                    && self.drawing.reaches(i.composition, b)
                {
                    return Err(Error::Invalid(Refusal::CompositionLoop));
                }
                i.place.is_valid() && i.props.iter().all(|(k, v)| is_key(k) && v.is_valid())
            }
        };
        if ok { Ok(()) } else { Err(Error::Invalid(Refusal::BadElement)) }
    }

    pub(crate) fn add_element(&mut self, to: Container, kind: &ElementKind, anchor: Option<PaperAnchor>) -> Result<Id> {
        if self.drawing.elements_in(to).is_none() {
            return Err(Error::NotFound(match to {
                Container::Sheet(id) | Container::Composition(id) => id,
            }));
        }
        self.check_element(kind, to, None)?;
        if anchor.is_some() && !kind.takes_anchor() {
            return Err(Error::Invalid(Refusal::BadElement));
        }
        let id = self.fresh_id();
        let list = self.drawing_mut().elements_in_mut(to).expect("checked above");
        list.push(Element { anchor, ..Element::new(id, kind.clone()) });
        Ok(id)
    }

    pub(crate) fn set_element(&mut self, id: Id, kind: &ElementKind) -> Result<()> {
        let old = self.drawing.element(id).ok_or(Error::NotFound(id))?;
        if std::mem::discriminant(&old.kind) != std::mem::discriminant(kind) {
            return Err(Error::Invalid(Refusal::BadElement));
        }
        let container = self.drawing.container_of(id).ok_or(Error::NotFound(id))?;
        self.check_element(kind, container, Some(id))?;
        self.drawing_mut().element_mut(id).expect("found above").kind = kind.clone();
        if matches!(kind, ElementKind::Occurrence(_)) {
            self.prune_compositions();
        }
        self.prune_assets();
        Ok(())
    }

    /// Deletes the elements `ids`, and what hangs on them.
    pub(crate) fn delete_elements(&mut self, ids: &[Id]) -> Result<()> {
        if ids.is_empty() {
            return Err(Error::Invalid(Refusal::BadElement));
        }
        let mut gone = Vec::new();
        for id in ids {
            self.drawing.element(*id).ok_or(Error::NotFound(*id))?;
            gone.push(*id);
            gone.extend(self.drawing.projections_of(*id));
        }
        for list in self.drawing_mut().lists_mut() {
            list.retain(|e| !gone.contains(&e.id));
        }
        self.prune_compositions();
        self.prune_assets();
        Ok(())
    }

    /// Elements hidden or shown, locked or not (what is `None` left as it is).
    pub(crate) fn set_element_state(&mut self, ids: &[Id], hidden: Option<bool>, locked: Option<bool>) -> Result<()> {
        if ids.is_empty() {
            return Err(Error::Invalid(Refusal::BadElement));
        }
        for id in ids {
            let e = self.drawing_mut().element_mut(*id).ok_or(Error::NotFound(*id))?;
            e.hidden = hidden.unwrap_or(e.hidden);
            e.locked = locked.unwrap_or(e.locked);
        }
        Ok(())
    }

    /// Element `id` held to point `anchor` of the paper (none: placed by itself), where it is.
    pub(crate) fn set_anchor(&mut self, id: Id, anchor: Option<PaperAnchor>) -> Result<()> {
        let e = self.drawing_mut().element_mut(id).ok_or(Error::NotFound(id))?;
        if anchor.is_some() && !e.kind.takes_anchor() {
            return Err(Error::Invalid(Refusal::BadElement));
        }
        e.set_anchor(anchor);
        Ok(())
    }

    /// Element `id` turned to `rotation`, as `kind` in its new axes ([`Element::turned`]).
    pub(crate) fn turn_element(&mut self, id: Id, rotation: f64, kind: &ElementKind) -> Result<()> {
        if !rotation.is_finite() || (rotation != 0.0 && (!kind.takes_turn() || kind.occurrence().is_some())) {
            return Err(Error::Invalid(Refusal::BadElement));
        }
        self.set_element(id, kind)?;
        self.drawing_mut().element_mut(id).ok_or(Error::NotFound(id))?.rotation = rotation;
        Ok(())
    }

    /// An element moved to `index` in its container's order (bottom first).
    pub(crate) fn move_element(&mut self, id: Id, index: usize) -> Result<()> {
        let c = self.drawing.container_of(id).ok_or(Error::NotFound(id))?;
        let list = self.drawing_mut().elements_in_mut(c).ok_or(Error::NotFound(id))?;
        let i = list.iter().position(|e| e.id == id).ok_or(Error::NotFound(id))?;
        let e = list.remove(i);
        list.insert(index.min(list.len()), e);
        Ok(())
    }

    // ---- Compositions --------------------------------------------------------------------------

    /// Drops the compositions neither named nor placed, those they alone placed after them.
    pub(crate) fn prune_compositions(&mut self) {
        loop {
            let used: std::collections::BTreeSet<Id> =
                self.drawing.containers().flat_map(|(_, l)| l).filter_map(|e| e.kind.occurrence().map(|i| i.composition)).collect();
            if !self.drawing.compositions.values().any(|b| !b.named && !used.contains(&b.id)) {
                return;
            }
            self.drawing_mut().compositions.retain(|id, b| b.named || used.contains(id));
        }
    }

    /// `name` if no other composition has it, else numbered.
    pub(super) fn free_composition_name(&self, name: &str, own: Option<Id>) -> String {
        let taken = |n: &str| self.drawing.compositions.values().any(|b| Some(b.id) != own && b.name == n);
        if taken(name) { numbered_name(name_base(name), 2, taken) } else { name.to_owned() }
    }

    /// Copies of `elements` under fresh ids, what hangs on one following it.
    pub(super) fn fresh_copies(&mut self, elements: &[Element]) -> Vec<Element> {
        let map: HashMap<Id, Id> = elements.iter().map(|e| (e.id, self.fresh_id())).collect();
        elements
            .iter()
            .map(|e| {
                let mut c = e.clone();
                c.id = map[&e.id];
                if let Some(view) = c.kind.hung_on_mut() {
                    *view = *map.get(view).unwrap_or(view);
                }
                c
            })
            .collect()
    }

    /// The elements `ids` — one container's — gathered into a new composition placed where they
    /// are, with the views and dimensions tied to them. « Composition#n » unless named. Gives
    /// the occurrence.
    pub(crate) fn group_elements(&mut self, ids: &[Id], name: Option<&str>) -> Result<Id> {
        let first = *ids.first().ok_or(Error::Invalid(Refusal::BadElement))?;
        let container = self.drawing.container_of(first).ok_or(Error::NotFound(first))?;
        let members = self.families(container, ids)?;
        let (composition, occurrence) = (self.fresh_id(), self.fresh_id());
        let composition_name = match name {
            Some(n) => self.free_composition_name(n, None),
            None => {
                let base = t!("drawing.composition.name");
                numbered_name(&base, 1, |n| self.drawing.compositions.values().any(|b| b.name == n))
            }
        };
        let d = self.drawing_mut();
        let list = d.elements_in_mut(container).ok_or(Error::NotFound(first))?;
        // Where the topmost was: what is drawn over them stays over them.
        let last = list.iter().rposition(|e| members.contains(&e.id)).ok_or(Error::NotFound(first))?;
        let at = last + 1 - members.len();
        let (taken, kept): (Vec<Element>, Vec<Element>) = std::mem::take(list).into_iter().partition(|e| members.contains(&e.id));
        *list = kept;
        list.insert(at, Element::new(occurrence, ElementKind::Occurrence(Occurrence::new(composition, Place::at(DVec2::ZERO)))));
        d.compositions.insert(
            composition,
            ElementComposition { id: composition, name: composition_name, named: name.is_some(), elements: taken, source: None },
        );
        Ok(occurrence)
    }

    /// Occurrence `id` and its composition, with its container.
    fn occurrence(&self, id: Id) -> Result<(Container, &Element, &Occurrence, &ElementComposition)> {
        let container = self.drawing.container_of(id).ok_or(Error::NotFound(id))?;
        let e = self.drawing.element(id).ok_or(Error::NotFound(id))?;
        let i = e.kind.occurrence().ok_or(Error::Invalid(Refusal::BadElement))?;
        let b = self.drawing.composition(i.composition).ok_or(Error::NotFound(i.composition))?;
        Ok((container, e, i, b))
    }

    /// An occurrence replaced by copies of what its composition holds, where it shows
    /// them, turned with it. Gives the copies.
    pub(crate) fn ungroup_occurrence(&mut self, id: Id) -> Result<Vec<Id>> {
        let (container, e, i, b) = self.occurrence(id)?;
        let (hidden, locked, anchor, rotation) = (e.hidden, e.locked, e.anchor, i.place.rotation);
        let t: DAffine2 = i.place.transform();
        let elements = b.elements.clone();
        let mut copies = self.fresh_copies(&elements);
        for c in &mut copies {
            c.placed_by(t, rotation);
            c.hidden |= hidden;
            c.locked |= locked;
            // The occurrence's first: what it held together stays so when the paper changes.
            c.set_anchor(anchor.or(c.anchor).filter(|_| c.kind.takes_anchor()));
        }
        let ids: Vec<Id> = copies.iter().map(|c| c.id).collect();
        let list = self.drawing_mut().elements_in_mut(container).ok_or(Error::NotFound(id))?;
        let at = list.iter().position(|x| x.id == id).ok_or(Error::NotFound(id))?;
        list.splice(at..=at, copies);
        self.prune_compositions();
        self.prune_assets();
        Ok(ids)
    }

    /// Occurrence `id` given a composition of its own, a copy of the one it shares (nothing to do when
    /// it is alone). Gives its composition.
    pub(crate) fn make_occurrence_unique(&mut self, id: Id) -> Result<Id> {
        let (_, _, i, b) = self.occurrence(id)?;
        let composition = i.composition;
        if self.drawing.occurrences_of(composition).len() < 2 {
            return Ok(composition);
        }
        let (elements, named, name) = (b.elements.clone(), b.named, b.name.clone());
        let copies = self.fresh_copies(&elements);
        let new = self.fresh_id();
        let name = self.free_composition_name(&name, None);
        let d = self.drawing_mut();
        d.compositions.insert(new, ElementComposition { id: new, name, named, elements: copies, source: None });
        if let Some(ElementKind::Occurrence(i)) = d.element_mut(id).map(|e| &mut e.kind) {
            i.composition = new;
        }
        Ok(new)
    }

    /// A composition named: it now stays while placed nowhere.
    pub(crate) fn rename_composition(&mut self, composition: Id, name: &str) -> Result<()> {
        self.drawing.composition(composition).ok_or(Error::NotFound(composition))?;
        if name.trim().is_empty() {
            return Err(Error::Invalid(Refusal::BadElement));
        }
        let name = self.free_composition_name(name, Some(composition));
        let b = self.drawing_mut().compositions.get_mut(&composition).expect("found above");
        (b.name, b.named) = (name, true);
        Ok(())
    }

    /// A composition deleted, with its occurrences.
    pub(crate) fn delete_composition(&mut self, composition: Id) -> Result<()> {
        self.drawing.composition(composition).ok_or(Error::NotFound(composition))?;
        let occurrences = self.drawing.occurrences_of(composition);
        if !occurrences.is_empty() {
            self.delete_elements(&occurrences)?;
        }
        self.drawing_mut().compositions.remove(&composition);
        self.prune_compositions();
        self.prune_assets();
        Ok(())
    }

    /// The compositions shown on no sheet deleted, with what they place of each other.
    pub(crate) fn purge_compositions(&mut self) {
        let on_sheets = self.drawing.counts_on_sheets();
        self.drawing_mut().compositions.retain(|id, _| on_sheets.contains_key(id));
        self.prune_assets();
    }

    // ---- Fields --------------------------------------------------------------------------

    /// A field's value set on `on`, or cleared.
    pub(crate) fn set_field(&mut self, on: FieldOn, key: &str, value: Option<&Value>) -> Result<()> {
        if !is_key(key) {
            return Err(Error::Invalid(Refusal::BadPropKey));
        }
        if value.is_some_and(|v| !v.is_valid()) {
            return Err(Error::Invalid(Refusal::BadPropValue));
        }
        let value = value.cloned();
        match on {
            FieldOn::Presentation(id) => self.presentation_mut(id)?.props.set(key, value),
            FieldOn::Sheet(id) => self.sheet_mut(id)?.props.set(key, value),
            FieldOn::Occurrence(id) => {
                let e = self.drawing_mut().element_mut(id).ok_or(Error::NotFound(id))?;
                match &mut e.kind {
                    ElementKind::Occurrence(i) => i.props.set(key, value),
                    _ => return Err(Error::Invalid(Refusal::BadElement)),
                }
            }
        }
        Ok(())
    }

    /// The value of field `key` for an element of sheet `sheet` under the occurrences `path`
    /// (outermost first): the innermost occurrence's, the sheet's, its presentation's, else the
    /// document's. A key without a namespace is the user's (`client`: `user.client`).
    pub fn field(&self, sheet: Id, path: &[Id], key: &str) -> Option<&Value> {
        let key = &super::field_key(key);
        let d = &self.drawing;
        path.iter()
            .rev()
            .find_map(|id| d.element(*id)?.kind.occurrence()?.props.get(key))
            .or_else(|| d.sheet(sheet)?.props.get(key))
            .or_else(|| d.presentation_of(sheet)?.props.get(key))
            .or_else(|| self.components.get(&self.root)?.props.get(key))
    }
}
