//! Elements moved, pasted or let go on another sheet, and what the navigator and the clipboard ask
//! of the stage (docs/ui/drawing.md#moving-between-sheets).

use super::*;

/// What is asked of the stage for its next frame.
#[derive(Clone, Debug)]
pub enum SheetAsk {
    /// What was copied, at the pointer or `in_place`; `linked`: from this document, in a state
    /// it still knows.
    Paste { fragment: Arc<skraft_model::Document>, bounds: (DVec2, DVec2), in_place: bool, linked: bool },
    /// A blank sheet in presentation `.0`.
    NewSheet(Id),
    /// A sheet of `template` (`sheet`: none, its first) in `presentation`.
    SheetFrom { template: Arc<skraft_model::Document>, sheet: Option<Id>, name: Option<String>, presentation: Id },
    /// A presentation from a template.
    PresentationFrom(Arc<skraft_model::Document>),
    /// Elements dragged in the navigator onto sheet `to`, moved or copied.
    Drop { elements: Vec<Id>, to: Id, copy: bool },
    /// A copy of sheet `sheet` at `index` of `presentation`, made active.
    CopySheet { sheet: Id, presentation: Id, index: usize },
}

/// What is picked, as a fragment to paste, with the box it covers in the level open.
pub fn copy_selected(e: &Editor, st: &SheetState) -> Option<(Arc<skraft_model::Document>, (DVec2, DVec2))> {
    let ids: Vec<Id> = selection(e, st).iter().map(|el| el.id).collect();
    let to = st.container(e.document().drawing())?;
    let fragment = e.document().elements_fragment(to, &ids).ok()?;
    let bounds = ids.iter().filter_map(|id| st.boxes.get(id).copied()).reduce(around).unwrap_or((DVec2::ZERO, DVec2::ZERO));
    Some((Arc::new(fragment), bounds))
}

/// May the elements `picked` leave their sheet? Not what hangs on a view (a projected view, a
/// dimension, a parts list) without it (docs/ui/drawing.md#moving-between-sheets).
pub(super) fn can_leave_sheet(d: &Drawing, picked: &[Id]) -> bool {
    !picked.is_empty()
        && picked
            .iter()
            .all(|id| d.element(*id).is_some_and(|el| el.kind.hung_on().is_none() || follows(d, *id, picked, ElementKind::hung_on)))
}

/// The selection, dragged by `offset` on sheet `from`, let go over sheet `to`: it moves there, where
/// it was let go on the board, what moved picked, that sheet active, in one step.
pub(super) fn drop_on_sheet(e: &mut Editor, st: &mut SheetState, board: &Board, from: Id, to: Id, offset: DVec2) {
    let (Some(a), Some(b)) = (board.sheet(from), board.sheet(to)) else { return };
    let offset = a.origin + offset - b.origin;
    // A failure is the editor's toast already.
    if let Ok(Some(o)) = e.apply(Operation::MoveElements { elements: st.selected.clone(), to, offset, copy: false }) {
        make_active(st, board, to);
        st.selected = o.elements;
    }
}

/// The box on sheet `sheet` of the elements `ids` with their families, those anchored to the
/// paper left out (they keep their corner on any paper).
fn free_bounds(ctx: &egui::Context, e: &Editor, sheet: Id, ids: &[Id]) -> Option<(DVec2, DVec2)> {
    let doc = e.document();
    let d = doc.drawing();
    let members = doc.families(Container::Sheet(sheet), ids).ok()?;
    let free = d.placed(sheet).into_iter().filter(|shown| members.contains(&shown.top()) && !is_anchored(d, shown.top()));
    let mut views = ViewsCache::default();
    free.filter_map(|shown| shown_box(ctx, e, &mut views, &shown)).reduce(around)
}

/// How far box `lo`–`hi` must move to lie on `paper`; too large for it, centred on it.
pub(super) fn offset_into(lo: DVec2, hi: DVec2, paper: Paper) -> DVec2 {
    let along = |lo: f64, hi: f64, room: f64| {
        if hi - lo > room {
            (room - lo - hi) / 2.0
        } else if lo < 0.0 {
            -lo
        } else if hi > room {
            room - hi
        } else {
            0.0
        }
    };
    DVec2::new(along(lo.x, hi.x, paper.width), along(lo.y, hi.y, paper.height))
}

/// Does what was asked of the stage; `centre`: the stage's on screen.
pub(super) fn run_ask(ctx: &egui::Context, e: &mut Editor, st: &mut SheetState, ask: SheetAsk, centre: egui::Pos2) {
    match ask {
        SheetAsk::NewSheet(presentation) => {
            st.show_presentation(e.document().drawing(), presentation);
            new_sheet(e, st);
        }
        SheetAsk::SheetFrom { template, sheet, name, presentation } => {
            st.show_presentation(e.document().drawing(), presentation);
            sheet_from(e, st, template, sheet, name);
        }
        SheetAsk::PresentationFrom(template) => {
            presentation_from(e, st, template);
        }
        SheetAsk::Paste { fragment, bounds, in_place, linked } => {
            let d = e.document().drawing();
            let Some(sheet) = st.shown(d).map(|s| s.id) else { return };
            let (to, place) = d.opened(sheet, &st.open).unwrap_or((Container::Sheet(sheet), DAffine2::IDENTITY));
            let aside = DVec2::new(10.0, -10.0);
            let offset = match (in_place, st.pointer) {
                (true, _) => DVec2::ZERO,
                // At the pointer while it is on the active sheet's paper.
                (false, Some(p)) => {
                    let origin = Board::of(d).sheet(sheet).map_or(DVec2::ZERO, |s| s.origin);
                    let pv = Paperview::new(centre, st.pan, st.zoom).at(origin);
                    let (on, paper) = (pv.to_sheet(p), d.sheet(sheet).map_or(DVec2::ZERO, |s| s.paper.size()));
                    if on.cmpge(DVec2::ZERO).all() && on.cmple(paper).all() {
                        pv.placed(place).to_sheet(p) - (bounds.0 + bounds.1) / 2.0
                    } else {
                        aside
                    }
                }
                (false, None) => aside,
            };
            // A failure is the editor's toast already.
            if let Ok(Some(o)) = e.apply(Operation::PasteElements { fragment, to, offset, linked }) {
                st.selected = o.elements;
                st.amend = None;
            }
        }
        SheetAsk::CopySheet { sheet, presentation, index } => {
            // A failure is the editor's toast already.
            if let Ok(Some(o)) = e.apply(Operation::CopySheet { sheet, presentation, index })
                && let Some(s) = o.sheet
            {
                st.show_sheet(s);
                st.info = InfoOn::Sheet;
            }
        }
        SheetAsk::Drop { elements, to, copy } => {
            let d = e.document().drawing();
            let Some(Container::Sheet(from)) = elements.first().and_then(|id| d.container_of(*id)) else { return };
            let Some(paper) = d.sheet(to).map(|s| s.paper) else { return };
            let offset = if from == to {
                DVec2::new(5.0, -5.0)
            } else {
                free_bounds(ctx, e, from, &elements).map_or(DVec2::ZERO, |(lo, hi)| offset_into(lo, hi, paper))
            };
            // A failure is the editor's toast already.
            if let Ok(Some(o)) = e.apply(Operation::MoveElements { elements, to, offset, copy }) {
                st.show_sheet(to);
                st.selected = o.elements;
            }
        }
    }
}

/// Is element `id` carried by another of `moved` (a view projected from one, a dimension
/// through one), so that it is not moved itself?
pub(super) fn carried(d: &Drawing, id: Id, moved: &[Id]) -> bool {
    follows(d, id, moved, ElementKind::carried_by)
}

/// Does `id` hang, by what `on` names and at any depth, on one of `others`?
fn follows(d: &Drawing, id: Id, others: &[Id], on: fn(&ElementKind) -> Option<Id>) -> bool {
    let Some(by) = d.element(id).and_then(|el| on(&el.kind)) else { return false };
    others.contains(&by) || follows(d, by, others, on)
}

/// The elements of `moved` that move themselves, and what they become moved by `offset`; `normals`:
/// the way the linear dimensions' offsets go ([`Moving::normals`]).
pub(super) fn moves(d: &Drawing, moved: &[Id], offset: DVec2, normals: &HashMap<Id, DVec2>) -> Vec<(Id, ElementKind)> {
    let to = |el: &skraft_model::Element| {
        let offset = d.axes_of(el.id).inverse().transform_vector2(offset);
        match (&el.kind, normals.get(&el.id)) {
            (ElementKind::Dimension(dim), Some(n)) => line_moved(dim, *n, offset),
            (kind, _) => kind.dragged(offset),
        }
    };
    let own = moved.iter().filter(|id| !carried(d, **id, moved)).filter_map(|id| d.element(*id));
    // Marks go by themselves nowhere.
    own.map(|el| (el.id, el, to(el))).filter(|(_, el, kind)| el.kind != *kind).map(|(id, _, kind)| (id, kind)).collect()
}
