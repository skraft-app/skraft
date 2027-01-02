//! What is anchored put back by its point as it changes size by itself
//! (docs/ui/drawing.md#the-point-an-element-is-held-by): a view whose model changed, an occurrence showing one.
//! What the user changes in a composition stays where they put it.

use std::sync::Arc;

use super::*;

/// What was last looked at.
#[derive(Clone, Debug, Default)]
pub(super) struct Holding {
    /// The document's revision, the scene's generation while some boxes were still to come, and
    /// whether the drawing was shown.
    at: Option<(u64, Option<u64>, bool)>,
    /// The drawing then, to tell the compositions edited since.
    seen: Option<Arc<Drawing>>,
    /// Those edited since the occurrences were last looked at.
    edited: Vec<Id>,
}

impl Holding {
    /// Puts back what changed size, no step to undo: the views as the model changes, then, while
    /// the drawing is `shown`, the occurrences as what they show does. Looked at once a revision,
    /// and again as the boxes missing come.
    pub fn hold(&mut self, ctx: &egui::Context, e: &mut Editor, shown: bool, cache: &mut ViewsCache) {
        let (revision, generation) = (e.history().revision(), e.scene().generation());
        if e.busy() || self.at.is_some_and(|(r, g, was)| r == revision && g.is_none_or(|g| g == generation) && was == shown) {
            return;
        }
        self.see_edited(e);
        let (ops, mut known) = held_views(e);
        if !ops.is_empty() {
            e.complete(&Operation::Batch(ops));
        }
        if shown {
            known &= self.hold_occurrences(ctx, e, cache);
        }
        self.seen = Some(e.document().shared_drawing());
        self.at = Some((revision, (!known).then(|| e.scene().generation()), shown));
    }

    /// Notes the compositions whose elements changed since the last look.
    fn see_edited(&mut self, e: &Editor) {
        let now = e.document().shared_drawing();
        let Some(was) = self.seen.as_ref().filter(|was| !Arc::ptr_eq(was, &now)) else { return };
        let changed = now.compositions.values().filter(|c| was.composition(c.id).is_some_and(|w| w.elements != c.elements));
        self.edited.extend(changed.map(|c| c.id));
    }

    /// False while the boxes of what a view shows are not all known.
    fn hold_occurrences(&mut self, ctx: &egui::Context, e: &mut Editor, cache: &mut ViewsCache) -> bool {
        let mut known = true;
        // One in a composition moves those showing it in turn.
        for _ in 0..=e.document().drawing().compositions.len() {
            let (ops, seen, inside) = held_occurrences(ctx, e, &self.edited, cache);
            known &= seen;
            if !ops.is_empty() {
                e.complete(&Operation::Batch(ops));
            }
            if !inside {
                break;
            }
        }
        if known {
            self.edited.clear();
        }
        known
    }
}

/// The exact boxes of all view `r` shows, are they known?
fn boxes_known(e: &Editor, r: &Resolved<'_>) -> bool {
    let parts = e.document().subject_parts(skraft_model::Shown { subject: r.subject, explode: r.explode });
    parts.iter().all(|p| e.scene().bounds_of(&p.shape).is_some())
}

/// The anchored views put back, or their size taken; and whether all could be looked at.
pub(super) fn held_views(e: &Editor) -> (Vec<Operation>, bool) {
    let (mut known, mut ops) = (true, Vec::new());
    let d = e.document().drawing();
    for el in d.containers().flat_map(|(_, list)| list) {
        let (Some(_), ElementKind::View(v)) = (el.anchor, &el.kind) else { continue };
        let by = el.held_own();
        let Some(r) = d.resolve(el.id) else { continue };
        if by == PaperAnchor::Center || !matches!(v.kind, ViewKind::Base { .. }) || r.crop.is_some() || r.perspective.is_some() {
            continue;
        }
        if !boxes_known(e, &r) {
            known = false;
            continue;
        }
        let Some((lo, hi)) = subject_box(e, &r).map(|b| frame_of(&r, Some(b))) else { continue };
        let (size, was) = (hi - lo, v.size.unwrap_or(hi - lo));
        if v.size.is_some() && size.distance(was) < 1e-6 {
            continue;
        }
        let offset = by.of_box(-was / 2.0, was / 2.0) - by.of_box(-size / 2.0, size / 2.0);
        let kind = ElementKind::View(View { kind: v.kind.dragged(offset), size: Some(size), ..v.clone() });
        ops.push(Operation::SetElement { element: el.id, kind });
    }
    (ops, known)
}

/// The same for the anchored occurrences ([`skraft_model::drawing::Occurrence::hold`]), and whether
/// one is in a composition. Showing a composition of `edited`, one stays where it is.
pub(super) fn held_occurrences(ctx: &egui::Context, e: &Editor, edited: &[Id], cache: &mut ViewsCache) -> (Vec<Operation>, bool, bool) {
    /// Less (millimetres of paper), a text measured otherwise.
    const STILL: f64 = 0.01;
    let (mut known, mut ops) = (true, Vec::new());
    let d = e.document().drawing();
    let mut inside = false;
    for (container, el) in d.containers().flat_map(|(c, list)| list.iter().map(move |el| (c, el))) {
        let (Some(_), Some(i)) = (el.anchor, el.kind.occurrence()) else { continue };
        let axes = el.box_axes();
        let shown = d.placed_in(i.composition, d.projection_of(el.id));
        let seen = |p: &skraft_model::drawing::Placed<'_>| {
            !matches!(p.element.kind, ElementKind::View(_)) || d.resolve(p.element.id).is_none_or(|r| boxes_known(e, &r))
        };
        if !shown.iter().filter(|p| !p.hidden).all(seen) {
            known = false;
            continue;
        }
        let place = axes.inverse() * i.place.transform();
        let boxes = shown.into_iter().filter(|p| !p.hidden).filter_map(|mut p| {
            p.transform = place * p.transform;
            super::shown_box(ctx, e, cache, &p)
        });
        let Some((lo, hi)) = boxes.reduce(around) else { continue };
        let now = axes.transform_point2(el.held_own().of_box(lo, hi)) - i.place.at;
        let changed = edited.iter().any(|c| *c == i.composition || d.reaches(i.composition, *c));
        let was = i.hold.filter(|_| !changed).unwrap_or(now);
        if i.hold.is_some_and(|hold| now.distance(hold) < STILL) {
            continue;
        }
        let place = Place { at: i.place.at + was - now, ..i.place };
        let kind = ElementKind::Occurrence(skraft_model::drawing::Occurrence { place, hold: Some(now), ..i.clone() });
        inside |= matches!(container, skraft_model::Container::Composition(_));
        ops.push(Operation::SetElement { element: el.id, kind });
    }
    (ops, known, inside)
}
