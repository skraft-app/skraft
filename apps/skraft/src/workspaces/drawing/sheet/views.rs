//! What the commands do to a sheet's views: new, projected, showing something else, in another
//! style (docs/ui/drawing.md).

use super::*;

/// A new view being placed: what it shows, the size of its box seen from the front (model units).
#[derive(Clone, Debug)]
pub struct Placing {
    pub(super) subject: Subject,
    pub(super) size: Option<DVec2>,
}

/// What a new view of the editor's selection shows: the part open, else the one occurrence
/// selected (its component, in its own axes), else the occurrences selected where they stand,
/// else the model.
fn subject_of_selection(e: &Editor) -> Subject {
    if let Some(part) = e.open_part() {
        return Subject::Component(part);
    }
    let paths: Vec<EntityPath> = e.selection().iter().map(|id| EntityPath::new(e.context().to_vec(), *id)).collect();
    subject_of_paths(e.document(), &paths)
}

/// « Nouvelle vue »: the dialog asking what it shows, the 3D selection ticked in advance
/// (decision 0051).
pub fn add_view(e: &mut Editor, st: &mut SheetState) -> Result<(), String> {
    st.shown(e.document().drawing()).ok_or_else(|| t!("drawing.no_sheet"))?;
    let subject = subject_of_selection(e);
    st.picker = Some(ViewPicker::new(e.document(), Purpose::New, subject));
    Ok(())
}

/// The dialog's answer: a new view to place, or view `id` showing `subject`, its scale, its place
/// and its frame, when it is free, kept.
pub fn picked(e: &mut Editor, st: &mut SheetState, purpose: Purpose, subject: Subject) -> Result<(), String> {
    match purpose {
        Purpose::New => {
            let (frame, perspective) = Look::Standard(Direction::Front).frame();
            let probe = Resolved {
                subject: &subject,
                frame,
                perspective,
                scale: 1.0,
                at: DVec2::ZERO,
                crop: None,
                margin: 0.0,
                explode: DVec3::ZERO,
            };
            let size = subject_box(e, &probe).map(|(lo, hi)| hi - lo);
            st.set_tool(SheetTool::Place);
            st.placing = Some(Placing { subject, size });
            Ok(())
        }
        Purpose::Change(id) => {
            let Some(ElementKind::View(view)) = e.document().drawing().element(id).map(|el| el.kind.clone()) else { return Ok(()) };
            if matches!(&view.kind, ViewKind::Base { subject: was, .. } if *was == subject) {
                return Ok(());
            }
            let (next, moved) = showing(e, id, view.clone(), subject);
            let view = framer::held(e, id, &view, next);
            // The bubbles put by hand stay on the paper as the picture does.
            let d = e.document().drawing();
            let marks = st.container(d).and_then(|c| d.elements_in(c)).into_iter().flatten().filter_map(|el| match &el.kind {
                ElementKind::Marks(m) if m.view == id && moved != DVec2::ZERO && !m.moved.is_empty() => {
                    let mut m = m.clone();
                    m.moved.iter_mut().for_each(|b| b.at -= moved);
                    Some(Operation::SetElement { element: el.id, kind: ElementKind::Marks(m) })
                }
                _ => None,
            });
            let mut all: Vec<Operation> = marks.collect();
            let set = Operation::SetElement { element: id, kind: ElementKind::View(view) };
            if all.is_empty() {
                return e.apply(set).map(|_| ());
            }
            all.insert(0, set);
            e.apply(Operation::Batch(all)).map(|_| ())
        }
    }
}

/// Base view `id`, `view`, showing `subject`, and how far on the paper what it hangs on moves. A free
/// frame stays where it is: what it showed and still shows does not move in it, else the new
/// subject comes at its middle. An automatic one is the new subject's box, its middle kept.
fn showing(e: &Editor, id: Id, view: View, subject: Subject) -> (View, DVec2) {
    let ViewKind::Base { subject: was, look, scale, at } = view.kind.clone() else { return (view, DVec2::ZERO) };
    let (frame, perspective) = look.frame();
    if perspective.is_some() {
        // Its eye stands from the subject's middle: a free frame alone is kept.
        let next = View { kind: ViewKind::Base { subject, look, scale, at }, ..view.clone() };
        let next = framer::following(e, id, &view, next);
        let to = if let ViewKind::Base { at, .. } = &next.kind { *at } else { at };
        return (next, to - at);
    }
    let resolved =
        |subject| Resolved { subject, frame, perspective, scale, at, crop: view.crop, margin: view.margin, explode: view.explode };
    let (mut to, mut crop) = (at, view.crop);
    if let Some(c) = view.crop {
        // A component is seen in its own axes, the other subjects in the model's.
        let alike = !matches!(was, Subject::Component(_)) && !matches!(subject, Subject::Component(_));
        let boxes = alike.then(|| subject_box(e, &resolved(&was)).zip(subject_box(e, &resolved(&subject)))).flatten();
        let held = boxes.and_then(|((lo, hi), (new_lo, new_hi))| {
            let by = ((new_lo + new_hi) - (lo + hi)) / 2.0 * scale;
            let half = (new_hi - new_lo) * scale / 2.0;
            // In sight still?
            ((by - half).cmplt(c.hi).all() && (by + half).cmpgt(c.lo).all()).then_some(by)
        });
        to = at + held.unwrap_or_else(|| c.middle());
        crop = Some(skraft_model::Crop { lo: c.lo + at - to, hi: c.hi + at - to });
    }
    (View { kind: ViewKind::Base { subject, look, scale, at: to }, crop, ..view }, to - at)
}

/// The view picked on the sheet shown, if it is still there.
pub fn selected_view<'a>(e: &'a Editor, st: &SheetState) -> Option<(Id, &'a View)> {
    selected_element(e, st).and_then(|el| match &el.kind {
        ElementKind::View(v) => Some((el.id, v)),
        _ => None,
    })
}

/// The views among them.
pub fn selected_views<'a>(e: &'a Editor, st: &SheetState) -> Vec<(Id, &'a View)> {
    selection(e, st)
        .into_iter()
        .filter_map(|el| match &el.kind {
            ElementKind::View(v) => Some((el.id, v)),
            _ => None,
        })
        .collect()
}

/// « Orienter la vue » on the view picked.
pub fn frame_view(e: &Editor, st: &mut SheetState) -> Result<(), String> {
    let id = selected_view(e, st).map(|(id, _)| id).ok_or_else(|| t!("drawing.no_view_selected"))?;
    framer::open(e, st, id)
}

/// Can a view be projected from the view picked, one along an axis?
pub fn can_project(e: &Editor, st: &SheetState) -> bool {
    selected_view(e, st).is_some_and(|(id, _)| e.document().drawing().resolve(id).is_some_and(|r| r.is_straight()))
}

/// « Vue projetée » from the view picked.
pub fn project_view(e: &Editor, st: &mut SheetState) -> Result<(), String> {
    if !can_project(e, st) {
        return Err(t!("drawing.no_view_selected"));
    }
    let base = selected_view(e, st).map_or(Id(0), |(id, _)| id);
    st.set_tool(SheetTool::Project { base });
    Ok(())
}

/// Where a view projected from `base` goes for the pointer at `p` (in its axes): the
/// side it is on, past the base view's frame, and the distance between the frames' centres.
pub(super) fn projection_at(e: &Editor, d: &Drawing, base: Id, p: DVec2, projection: Projection) -> Option<(Side, f64)> {
    let r = d.resolve_as(base, projection)?;
    let (lo, hi) = view_frame(e, &r);
    let half = ((hi - lo) / 2.0).max(DVec2::ONE);
    let off = p - r.at;
    if off.x.abs() <= half.x && off.y.abs() <= half.y {
        return None;
    }
    Some(if off.x.abs() / half.x >= off.y.abs() / half.y {
        (if off.x > 0.0 { Side::Right } else { Side::Left }, off.x.abs())
    } else {
        (if off.y > 0.0 { Side::Above } else { Side::Below }, off.y.abs())
    })
}

/// The style command `id` (`drawing.style_lines`, `_visible_lines`, `_rendered`, `_hybrid`) stands for.
pub fn style_of(id: &str) -> Option<ViewStyle> {
    match id {
        "drawing.style_lines" => Some(ViewStyle::Lines),
        "drawing.style_visible_lines" => Some(ViewStyle::VisibleLines),
        "drawing.style_rendered" => Some(ViewStyle::Rendered),
        "drawing.style_hybrid" => Some(ViewStyle::Hybrid),
        _ => None,
    }
}

/// The view picked drawn in `style`.
pub fn set_style(e: &mut Editor, st: &SheetState, style: ViewStyle) -> Result<(), String> {
    let views = selected_views(e, st);
    if views.is_empty() {
        return Err(t!("drawing.no_view_selected"));
    }
    let ops: Vec<Operation> = views
        .into_iter()
        .filter(|(_, v)| v.style != style)
        .map(|(id, v)| Operation::SetElement { element: id, kind: ElementKind::View(View { style, ..v.clone() }) })
        .collect();
    match ops.len() {
        0 => Ok(()),
        1 => e.apply(ops.into_iter().next().unwrap()).map(|_| ()),
        _ => e.apply(Operation::Batch(ops)).map(|_| ()),
    }
}
