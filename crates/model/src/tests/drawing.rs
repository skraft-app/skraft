//! The drawing's tree: presentations, sheets, compositions and occurrences, views (docs/ui/drawing.md,
//! decision 0049).

use std::sync::Arc;

use glam::{DAffine3, DVec2, DVec3};
use skraft_kernel::topo::EdgeShape;

use crate::*;

fn close(a: DVec3, b: DVec3) -> bool {
    (a - b).length() < 1e-12
}

fn near(a: DVec2, b: DVec2) -> bool {
    (a - b).length() < 1e-9
}

pub(super) fn sheet_of(h: &mut History, presentation: Option<Id>, paper: Paper) -> Id {
    h.apply(Operation::AddSheet { presentation, name: None, paper }).unwrap().sheet.unwrap()
}

pub(super) fn sheet(h: &mut History) -> Id {
    sheet_of(h, None, Paper::A3)
}

fn base(look: Look) -> ElementKind {
    ElementKind::View(View {
        name: "Face".into(),
        kind: ViewKind::Base { subject: Subject::Model, look, scale: 0.1, at: DVec2::new(100.0, 150.0) },
        style: ViewStyle::Lines,
        crop: None,
        transparent: false,
        tangent_edges: Default::default(),
        centre_lines: false,
        explode: DVec3::ZERO,
        margin: 0.0,
        border: None,
        size: None,
    })
}

fn front() -> ElementKind {
    base(Look::Standard(Direction::Front))
}

fn projected(base: Id, side: Side) -> ElementKind {
    ElementKind::View(View {
        name: "P".into(),
        kind: ViewKind::Projected { base, side, distance: 80.0 },
        style: ViewStyle::Lines,
        crop: None,
        transparent: false,
        tangent_edges: Default::default(),
        centre_lines: false,
        explode: DVec3::ZERO,
        margin: 0.0,
        border: None,
        size: None,
    })
}

pub(super) fn rect() -> ElementKind {
    ElementKind::Rect { min: DVec2::ZERO, max: DVec2::new(10.0, 5.0) }
}

fn line() -> ElementKind {
    ElementKind::Line { from: DVec2::ZERO, to: DVec2::X }
}

fn text(at: DVec2) -> ElementKind {
    ElementKind::Text { at, text: "{client}".into(), size: 3.5, by: PaperAnchor::BottomLeft }
}

pub(super) fn occurrence(composition: Id, place: Place) -> ElementKind {
    ElementKind::Occurrence(drawing::Occurrence::new(composition, place))
}

fn add_to(h: &mut History, to: Container, element: ElementKind) -> Result<Id> {
    h.apply(Operation::AddElement { to, anchor: None, element }).map(|o| o.element.unwrap())
}

pub(super) fn add(h: &mut History, sheet: Id, element: ElementKind) -> Result<Id> {
    add_to(h, Container::Sheet(sheet), element)
}

pub(super) fn compose(h: &mut History, elements: Vec<Id>, name: Option<&str>) -> Id {
    h.apply(Operation::GroupElements { elements, name: name.map(str::to_owned) }).unwrap().element.unwrap()
}

pub(super) fn composition_of(h: &History, occurrence: Id) -> Id {
    h.document().drawing().element(occurrence).unwrap().kind.occurrence().unwrap().composition
}

/// A named composition holding `element`, its one occurrence on `sheet`.
pub(super) fn composition_with(h: &mut History, sheet: Id, element: ElementKind, name: &str) -> (Id, Id) {
    let e = add(h, sheet, element).unwrap();
    let i = compose(h, vec![e], Some(name));
    (composition_of(h, i), i)
}

#[test]
fn a_first_sheet_comes_in_a_presentation() {
    let mut h = History::new(Document::new());
    let s = sheet(&mut h);
    let d = h.document().drawing();
    assert_eq!(d.presentations.len(), 1, "made for it");
    assert_eq!(d.presentations[0].sheets[0].id, s);
    assert_eq!(d.sheet(s).unwrap().paper, Paper::A3);
    assert!(!d.sheet(s).unwrap().name.is_empty());
    let s2 = sheet(&mut h);
    let d = h.document().drawing();
    assert_eq!(d.presentations.len(), 1, "the next ones go in it");
    assert_ne!(d.sheet(s).unwrap().name, d.sheet(s2).unwrap().name);
    assert_eq!((d.sheet_number(s), d.sheet_number(s2)), (Some((1, 2)), Some((2, 2))));
    h.apply(Operation::MoveSheet { sheet: s2, presentation: None, index: 0 }).unwrap();
    assert_eq!(h.document().drawing().sheet_number(s2), Some((1, 2)));
    let set = |paper, grid, border| Operation::SetSheet { sheet: s, name: "Plan".into(), paper, grid, border };
    assert!(h.apply(set(Paper { width: 0.0, height: 10.0 }, 0.0, None)).is_err());
    assert!(h.apply(set(Paper::A4, -1.0, None)).is_err());
    assert!(h.apply(set(Paper::A4, 0.0, Some(Border { margin: 105.0, width: 0.25 }))).is_err(), "no paper left inside");
    assert!(h.apply(set(Paper::A4, 0.0, Some(Border { margin: 10.0, width: 0.0 }))).is_err());
    h.apply(set(Paper::A4, 5.0, Some(Border { margin: 10.0, width: 0.25 }))).unwrap();
    let got = h.document().drawing().sheet(s).unwrap();
    assert_eq!((got.grid, got.name.as_str(), got.border.unwrap().margin), (5.0, "Plan", 10.0));
    // Undone as the rest of the document.
    assert!(h.undo() && h.undo() && h.undo());
    assert_eq!(h.document().drawing().sheets().count(), 1);
    assert!(h.undo());
    assert!(h.document().drawing().is_empty());
}

#[test]
fn projected_views_turn_and_follow_their_base() {
    let mut h = History::new(Document::new());
    let s = sheet(&mut h);
    let front = add(&mut h, s, base(Look::Standard(Direction::Front))).unwrap();
    let right = add(&mut h, s, projected(front, Side::Right)).unwrap();
    let above = add(&mut h, s, projected(front, Side::Above)).unwrap();
    let below = add(&mut h, s, projected(front, Side::Below)).unwrap();
    let d = h.document().drawing();
    let f = d.resolve(front).unwrap();
    assert!(close(f.frame.forward, DVec3::Y) && close(f.frame.up, DVec3::Z) && close(f.frame.right, DVec3::X));
    // First-angle (European): the view placed right is seen from the left, the one above
    // from below; the front face away from the front view.
    let r = d.resolve(right).unwrap();
    assert!(close(r.frame.forward, DVec3::X) && close(r.frame.up, DVec3::Z), "{:?}", r.frame);
    assert!(close(r.frame.right, -DVec3::Y), "the front face on its left, by the front view");
    assert_eq!(r.at, DVec2::new(180.0, 150.0));
    assert_eq!(r.scale, 0.1);
    let a = d.resolve(above).unwrap();
    assert!(close(a.frame.forward, DVec3::Z) && close(a.frame.up, -DVec3::Y), "the front face up: {:?}", a.frame);
    assert!(close(a.frame.right, DVec3::X), "not turned: {:?}", a.frame);
    assert_eq!(a.at, DVec2::new(100.0, 230.0));
    // The top view placed below as the standard top view, not turned (issue #14).
    let b = d.resolve(below).unwrap();
    assert!(close(b.frame.forward, -DVec3::Z) && close(b.frame.up, DVec3::Y) && close(b.frame.right, DVec3::X), "{:?}", b.frame);
    // Third-angle: the view placed right is seen from the right.
    let p = d.presentations[0].clone();
    h.apply(Operation::SetPresentation { presentation: p.id, name: p.name, projection: Projection::ThirdAngle }).unwrap();
    let d = h.document().drawing();
    let r = d.resolve(right).unwrap();
    assert!(close(r.frame.forward, -DVec3::X) && close(r.frame.right, DVec3::Y), "{:?}", r.frame);
    let a = d.resolve(above).unwrap();
    assert!(close(a.frame.forward, -DVec3::Z) && close(a.frame.up, DVec3::Y), "the top view, the front face down");
    assert!(close(a.frame.right, DVec3::X), "not turned: {:?}", a.frame);
    // A projection of a projection: the right view's own right.
    let back = add(&mut h, s, projected(right, Side::Right)).unwrap();
    let b = h.document().drawing().resolve(back).unwrap();
    assert!(close(b.frame.forward, -DVec3::Y), "the back view: {:?}", b.frame);
    assert_eq!(b.at, DVec2::new(260.0, 150.0));
    // Moving the base moves its projections.
    let mut moved = base(Look::Standard(Direction::Front));
    if let ElementKind::View(View { kind: ViewKind::Base { at, .. }, .. }) = &mut moved {
        *at = DVec2::new(50.0, 50.0);
    }
    h.apply(Operation::SetElement { element: front, kind: moved }).unwrap();
    assert_eq!(h.document().drawing().resolve(back).unwrap().at, DVec2::new(210.0, 50.0));
}

#[test]
fn views_refuse_loops_perspective_bases_and_bad_values() {
    let mut h = History::new(Document::new());
    let s = sheet(&mut h);
    let front = add(&mut h, s, base(Look::Standard(Direction::Front))).unwrap();
    let right = add(&mut h, s, projected(front, Side::Right)).unwrap();
    // The base made a projection of its own projection, a view projected from itself.
    let err = h.apply(Operation::SetElement { element: front, kind: projected(right, Side::Left) }).unwrap_err();
    assert!(matches!(err, Error::Invalid(Refusal::ProjectionLoop)), "projected from its own projection");
    let err = h.apply(Operation::SetElement { element: right, kind: projected(right, Side::Left) }).unwrap_err();
    assert!(matches!(err, Error::Invalid(Refusal::ProjectionLoop)));
    let persp = Look::Camera {
        forward: DVec3::new(1.0, 1.0, -0.5),
        up: DVec3::Z,
        perspective: Some(Perspective { eye: DVec3::new(-1000.0, -1000.0, 800.0), fov_y: 0.6, size: DVec2::new(120.0, 80.0) }),
    };
    let err = h.apply(Operation::SetElement { element: front, kind: base(persp.clone()) }).unwrap_err();
    assert!(matches!(err, Error::Invalid(Refusal::ProjectedFromTurned)), "a base with projected views stays straight");
    let turned = Look::Camera { forward: DVec3::new(1.0, 1.0, -0.5), up: DVec3::Z, perspective: None };
    for look in [Look::Standard(Direction::Iso), turned] {
        let err = h.apply(Operation::SetElement { element: front, kind: base(look.clone()) }).unwrap_err();
        assert!(matches!(err, Error::Invalid(Refusal::ProjectedFromTurned)), "nor turned");
        let own = add(&mut h, s, base(look)).unwrap();
        assert!(matches!(add(&mut h, s, projected(own, Side::Right)).unwrap_err(), Error::Invalid(Refusal::ProjectedFromTurned)));
    }
    // Along an axis, whether it is named or not.
    let along = Look::Camera { forward: -DVec3::X, up: DVec3::Z, perspective: None };
    h.apply(Operation::SetElement { element: front, kind: base(along) }).unwrap();
    h.apply(Operation::SetElement { element: front, kind: base(Look::Standard(Direction::Front)) }).unwrap();
    // A file made while it could be turned: both views still change, but not to another turn.
    let mut json: serde_json::Value = serde_json::from_str(&h.document().to_json().unwrap()).unwrap();
    let elements = json.pointer_mut("/document/drawing/presentations/0/sheets/0/elements").unwrap().as_array_mut().unwrap();
    elements[0]["kind"]["view"]["kind"]["base"]["look"] = serde_json::to_value(Look::Standard(Direction::Iso)).unwrap();
    let mut old = History::new(Document::from_json(&json.to_string()).unwrap());
    for id in [front, right] {
        let mut v = old.document().drawing().view(id).unwrap().clone();
        v.transparent = true;
        old.apply(Operation::SetElement { element: id, kind: ElementKind::View(v) }).unwrap();
    }
    old.apply(Operation::SetElement { element: front, kind: base(Look::Standard(Direction::Top)) }).unwrap();
    let p = add(&mut h, s, base(persp)).unwrap();
    assert!(matches!(add(&mut h, s, projected(p, Side::Right)).unwrap_err(), Error::Invalid(Refusal::ProjectedFromTurned)));
    assert!(matches!(add(&mut h, s, projected(Id(9999), Side::Right)).unwrap_err(), Error::NotFound(Id(9999))));
    let mut zero = base(Look::Standard(Direction::Top));
    if let ElementKind::View(View { kind: ViewKind::Base { scale, .. }, .. }) = &mut zero {
        *scale = 0.0;
    }
    assert!(matches!(add(&mut h, s, zero).unwrap_err(), Error::Invalid(Refusal::BadElement)));
    let gone = ElementKind::View(View {
        name: "x".into(),
        kind: ViewKind::Base { subject: Subject::Component(Id(4242)), look: Look::Standard(Direction::Top), scale: 1.0, at: DVec2::ZERO },
        style: ViewStyle::Rendered,
        crop: None,
        transparent: false,
        tangent_edges: Default::default(),
        centre_lines: false,
        explode: DVec3::ZERO,
        margin: 0.0,
        border: None,
        size: None,
    });
    assert!(matches!(add(&mut h, s, gone).unwrap_err(), Error::Invalid(Refusal::BadElement)));
}

#[test]
fn a_view_and_what_hangs_on_it_stay_in_one_container() {
    let mut h = History::new(Document::new());
    let s1 = sheet(&mut h);
    let s2 = sheet(&mut h);
    let f = add(&mut h, s1, front()).unwrap();
    let right = add(&mut h, s1, projected(f, Side::Right)).unwrap();
    assert!(matches!(add(&mut h, s2, projected(f, Side::Below)).unwrap_err(), Error::Invalid(Refusal::SplitView)));
    let note = add(&mut h, s1, text(DVec2::ONE)).unwrap();
    h.apply(Operation::DeleteElements { elements: vec![f] }).unwrap();
    let d = h.document().drawing();
    assert!(d.element(f).is_none() && d.element(right).is_none(), "its projection with it");
    assert!(d.element(note).is_some());
    h.undo();
    h.apply(Operation::DeleteSheet { sheet: s1 }).unwrap();
    assert_eq!(h.document().drawing().sheets().count(), 1);
    assert!(h.document().drawing().element(right).is_none());
}

#[test]
fn an_anchored_composition_follows_the_corner_of_any_paper() {
    let mut h = History::new(Document::new());
    let a3 = sheet(&mut h);
    let a4 = sheet_of(&mut h, None, Paper::A4);
    let (composition, first) = composition_with(&mut h, a3, rect(), "Cartouche");
    let anchor = PaperAnchor::BottomRight;
    let at_corner = |p: Paper| occurrence(composition, Place::at(anchor.on(p) + DVec2::new(-10.0, 10.0)));
    h.apply(Operation::SetElement { element: first, kind: at_corner(Paper::A3) }).unwrap();
    h.apply(Operation::SetAnchor { element: first, anchor: Some(anchor) }).unwrap();
    h.apply(Operation::AddElement { to: Container::Sheet(a4), element: at_corner(Paper::A4), anchor: Some(anchor) }).unwrap();
    let at = |h: &History, s: Id| h.document().drawing().placed(s)[0].transform.translation;
    assert!(near(at(&h, a3), DVec2::new(410.0, 10.0)));
    assert!(near(at(&h, a4), DVec2::new(287.0, 10.0)), "at its own corner");
    // The sheet's format changed: it follows.
    h.apply(Operation::SetSheet { sheet: a3, name: "A".into(), paper: Paper::A2, grid: 0.0, border: None }).unwrap();
    assert!(near(at(&h, a3), DVec2::new(584.0, 10.0)));
    // The definition changed: on both.
    add_to(&mut h, Container::Composition(composition), line()).unwrap();
    let d = h.document().drawing();
    assert_eq!((d.placed(a3).len(), d.placed(a4).len()), (2, 2));
    for (corner, want) in [
        (PaperAnchor::BottomLeft, DVec2::ZERO),
        (PaperAnchor::BottomRight, DVec2::new(297.0, 0.0)),
        (PaperAnchor::TopLeft, DVec2::new(0.0, 210.0)),
        (PaperAnchor::TopRight, DVec2::new(297.0, 210.0)),
        (PaperAnchor::Top, DVec2::new(148.5, 210.0)),
        (PaperAnchor::Right, DVec2::new(297.0, 105.0)),
        (PaperAnchor::Center, DVec2::new(148.5, 105.0)),
    ] {
        assert_eq!(corner.on(Paper::A4), want);
    }
}

#[test]
fn occurrences_nest_turn_and_pass_on_hidden_and_locked() {
    let mut h = History::new(Document::new());
    let s = sheet(&mut h);
    let (inner, inner_i) = composition_with(&mut h, s, line(), "Inner");
    let turned = Place { at: DVec2::new(1.0, 0.0), rotation: std::f64::consts::FRAC_PI_2 };
    h.apply(Operation::SetElement { element: inner_i, kind: occurrence(inner, turned) }).unwrap();
    let outer_i = compose(&mut h, vec![inner_i], Some("Outer"));
    let outer = composition_of(&h, outer_i);
    h.apply(Operation::SetElement { element: outer_i, kind: occurrence(outer, Place::at(DVec2::new(10.0, 20.0))) }).unwrap();
    let d = h.document().drawing();
    let p = &d.placed(s)[0];
    assert_eq!(p.path, vec![outer_i, inner_i], "the occurrences down to it");
    assert_eq!(p.top(), outer_i, "what a click on the sheet picks");
    assert_eq!(p.under(&[outer_i]), Some(inner_i), "in the outer composition, the occurrence in it");
    assert_eq!(p.under(&[outer_i, inner_i]), Some(p.element.id), "in the inner one, the line");
    assert_eq!(p.under(&[inner_i]), None, "not in there");
    let (c, t) = d.opened(s, &[outer_i, inner_i]).unwrap();
    assert_eq!(c, Container::Composition(inner));
    assert!(near(t.transform_point2(DVec2::X), DVec2::new(11.0, 21.0)), "what takes the line to the sheet");
    assert_eq!(d.opened(s, &[]).unwrap().0, Container::Sheet(s));
    assert!(d.opened(s, &[inner_i]).is_none(), "not right on the sheet");
    // The line's end (1, 0): turned to (0, 1), moved by (1, 0), then by (10, 20).
    assert!(near(p.transform.transform_point2(DVec2::X), DVec2::new(11.0, 21.0)));
    h.apply(Operation::SetElementState { elements: vec![outer_i], hidden: Some(true), locked: Some(true) }).unwrap();
    let d = h.document().drawing();
    let p = &d.placed(s)[0];
    assert!(p.hidden && p.locked && !p.element.hidden, "through the occurrence above it");
    // Within the outer composition: the line through the inner occurrence, to the outer's axes.
    let within = d.placed_in(outer, Projection::default());
    assert_eq!(within.len(), 1);
    assert_eq!(within[0].path, vec![inner_i]);
    assert!(near(within[0].transform.transform_point2(DVec2::X), DVec2::new(1.0, 1.0)));
    assert!(!within[0].hidden, "the outer's occurrence is not in it");
    assert!(d.placed_in(Id(9999), Projection::default()).is_empty());
    // The order of a container.
    let a = add(&mut h, s, rect()).unwrap();
    h.apply(Operation::MoveElement { element: a, index: 0 }).unwrap();
    assert_eq!(h.document().drawing().sheet(s).unwrap().elements[0].id, a);
}

#[test]
fn grouping_takes_a_views_family_and_copies_stay_linked() {
    let mut h = History::new(Document::new());
    let s = sheet(&mut h);
    let f = add(&mut h, s, front()).unwrap();
    let right = add(&mut h, s, projected(f, Side::Right)).unwrap();
    let note = add(&mut h, s, text(DVec2::new(5.0, 5.0))).unwrap();
    let over = add(&mut h, s, line()).unwrap();
    // The projection alone asked for: its base comes along, and the caption.
    let i = compose(&mut h, vec![right, note], None);
    let b = composition_of(&h, i);
    let d = h.document().drawing();
    assert_eq!(d.container_of(f), Some(Container::Composition(b)));
    assert_eq!(d.container_of(right), Some(Container::Composition(b)));
    assert!(!d.composition(b).unwrap().named);
    assert!(d.composition(b).unwrap().name.ends_with("#1"), "{}", d.composition(b).unwrap().name);
    let ids: Vec<Id> = d.sheet(s).unwrap().elements.iter().map(|e| e.id).collect();
    assert_eq!(ids, vec![i, over], "where they were, under what was over them");
    assert!(near(d.resolve(right).unwrap().at, DVec2::new(180.0, 150.0)), "still where it was");
    assert_eq!(d.view_ids().collect::<Vec<_>>(), vec![f, right], "those in compositions too");
    // A copy shares it; made unique, it has its own, its projection on its own view.
    let copy = add(&mut h, s, occurrence(b, Place::at(DVec2::new(20.0, 30.0)))).unwrap();
    assert_eq!(h.document().drawing().occurrences_of(b).len(), 2);
    assert_eq!(h.document().drawing().composition_uses().get(&b), Some(&2));
    let own = h.apply(Operation::MakeOccurrenceUnique { occurrence: copy }).unwrap().composition.unwrap();
    let d = h.document().drawing();
    assert_ne!(own, b);
    assert_eq!(d.occurrences_of(b), vec![i]);
    let elements = &d.composition(own).unwrap().elements;
    let own_base = elements.iter().find(|e| matches!(&e.kind, ElementKind::View(View { kind: ViewKind::Base { .. }, .. }))).unwrap().id;
    assert_ne!(own_base, f);
    assert!(elements.iter().any(|e| e.kind.hung_on() == Some(own_base)));
    assert_eq!(h.apply(Operation::MakeOccurrenceUnique { occurrence: copy }).unwrap().composition, Some(own), "alone: nothing to do");
    // Ungrouped where it shows them; a composition placed nowhere goes.
    let out = h.apply(Operation::UngroupOccurrence { occurrence: copy }).unwrap().elements;
    assert_eq!(out.len(), 3);
    let d = h.document().drawing();
    assert!(d.composition(own).is_none(), "not named, placed nowhere");
    assert!(out.iter().all(|e| d.container_of(*e) == Some(Container::Sheet(s))));
    let moved = out.iter().find_map(|e| match &d.element(*e).unwrap().kind {
        ElementKind::Text { at, .. } => Some(*at),
        _ => None,
    });
    assert_eq!(moved, Some(DVec2::new(25.0, 35.0)));
    let view = out.iter().find(|e| matches!(d.element(**e).unwrap().kind, ElementKind::View(View { kind: ViewKind::Base { .. }, .. })));
    assert!(near(d.resolve(*view.unwrap()).unwrap().at, DVec2::new(120.0, 180.0)));
}

#[test]
fn compositions_refuse_to_hold_themselves() {
    let mut h = History::new(Document::new());
    let s = sheet(&mut h);
    let (a, _) = composition_with(&mut h, s, rect(), "A");
    let (b, _) = composition_with(&mut h, s, line(), "B");
    let free = Place::at(DVec2::ZERO);
    assert!(matches!(
        add_to(&mut h, Container::Composition(a), occurrence(a, free)).unwrap_err(),
        Error::Invalid(Refusal::CompositionLoop)
    ));
    add_to(&mut h, Container::Composition(b), occurrence(a, free)).unwrap();
    assert!(matches!(
        add_to(&mut h, Container::Composition(a), occurrence(b, free)).unwrap_err(),
        Error::Invalid(Refusal::CompositionLoop)
    ));
    assert!(matches!(add(&mut h, s, occurrence(Id(9999), free)).unwrap_err(), Error::NotFound(Id(9999))));
}

#[test]
fn an_element_keeps_the_point_it_is_held_by_in_a_composition() {
    let mut h = History::new(Document::new());
    let s = sheet(&mut h);
    let to = Container::Sheet(s);
    let held = Operation::AddElement { to, element: line(), anchor: Some(PaperAnchor::TopRight) };
    let id = h.apply(held).unwrap().element.unwrap();
    let by = |h: &History, id: Id| h.document().drawing().element(id).unwrap().anchor;
    let group = |h: &mut History, id: Id| h.apply(Operation::GroupElements { elements: vec![id], name: None }).unwrap().element.unwrap();
    let ungroup = |h: &mut History, id: Id| h.apply(Operation::UngroupOccurrence { occurrence: id }).unwrap().elements[0];
    let made = group(&mut h, id);
    assert_eq!((by(&h, made), by(&h, id)), (None, Some(PaperAnchor::TopRight)));
    let back = ungroup(&mut h, made);
    assert_eq!(by(&h, back), Some(PaperAnchor::TopRight), "as it was");
    // What an anchored composition held together follows the paper together.
    let made = group(&mut h, back);
    h.apply(Operation::SetAnchor { element: made, anchor: Some(PaperAnchor::BottomLeft) }).unwrap();
    let back = ungroup(&mut h, made);
    assert_eq!(by(&h, back), Some(PaperAnchor::BottomLeft));
}

#[test]
fn a_turned_occurrence_ungroups_with_its_turn() {
    let mut h = History::new(Document::new());
    let s = sheet(&mut h);
    let turned = Place { at: DVec2::new(10.0, 0.0), rotation: std::f64::consts::FRAC_PI_2 };
    let (a, ai) = composition_with(&mut h, s, rect(), "A");
    h.apply(Operation::SetElement { element: ai, kind: occurrence(a, turned) }).unwrap();
    let shown = |h: &History| {
        let placed = h.document().drawing().placed(s);
        let ElementKind::Rect { min, max } = placed[0].element.kind else { panic!() };
        corners_through(placed[0].transform, (min, max))
    };
    let was = shown(&h);
    let out = h.apply(Operation::UngroupOccurrence { occurrence: ai }).unwrap().elements;
    assert!(shown(&h).iter().zip(was).all(|(p, q)| near(*p, q)));
    assert_eq!(h.document().drawing().element(out[0]).unwrap().rotation, std::f64::consts::FRAC_PI_2);
    let (b, bi) = composition_with(&mut h, s, line(), "B");
    h.apply(Operation::SetElement { element: bi, kind: occurrence(b, turned) }).unwrap();
    let out = h.apply(Operation::UngroupOccurrence { occurrence: bi }).unwrap().elements;
    match &h.document().drawing().element(out[0]).unwrap().kind {
        ElementKind::Line { from, to } => assert!(near(*from, DVec2::new(10.0, 0.0)) && near(*to, DVec2::new(10.0, 1.0))),
        k => panic!("{k:?}"),
    }
    assert!(h.document().drawing().composition(b).is_some(), "named: it stays");
    h.apply(Operation::DeleteComposition { composition: a }).unwrap();
    let d = h.document().drawing();
    assert!(d.composition(a).is_none() && d.element(ai).is_none());
    h.apply(Operation::RenameComposition { composition: b, name: "Logo".into() }).unwrap();
    assert_eq!(h.document().drawing().composition(b).unwrap().name, "Logo");
    assert!(h.apply(Operation::RenameComposition { composition: b, name: "  ".into() }).is_err());
}

#[test]
fn presentations_number_their_sheets_and_project_their_way() {
    let mut h = History::new(Document::new());
    let atelier = h.apply(Operation::AddPresentation { name: Some("Atelier".into()), paper: None }).unwrap().presentation.unwrap();
    let made = h.apply(Operation::AddPresentation { name: Some("Client".into()), paper: Some(Paper::A4) }).unwrap();
    let client = made.presentation.unwrap();
    let first = made.sheet.unwrap();
    assert_eq!(h.document().drawing().presentation_of(first).unwrap().id, client, "with its first sheet");
    assert_eq!(h.document().drawing().sheet(first).unwrap().paper, Paper::A4);
    h.apply(Operation::DeleteSheet { sheet: first }).unwrap();
    h.apply(Operation::SetPresentation { presentation: client, name: "Client".into(), projection: Projection::ThirdAngle }).unwrap();
    let a1 = sheet_of(&mut h, Some(atelier), Paper::A3);
    let a2 = sheet_of(&mut h, Some(atelier), Paper::A4);
    let c1 = sheet_of(&mut h, Some(client), Paper::A3);
    let d = h.document().drawing();
    assert_eq!((d.sheet_number(a2), d.sheet_number(c1)), (Some((2, 2)), Some((1, 1))));
    // One composition with a projected view, placed in both: each its presentation's projection.
    let f = add(&mut h, a1, front()).unwrap();
    let right = add(&mut h, a1, projected(f, Side::Right)).unwrap();
    let i = compose(&mut h, vec![f], Some("Vues"));
    let b = composition_of(&h, i);
    add(&mut h, c1, occurrence(b, Place::at(DVec2::ZERO))).unwrap();
    let d = h.document().drawing();
    let of = |s: Id| d.placed(s).iter().find(|p| p.element.id == right).unwrap().projection;
    assert_eq!((of(a1), of(c1)), (Projection::FirstAngle, Projection::ThirdAngle));
    let forward = |p| d.resolve_as(right, p).unwrap().frame.forward;
    assert!(close(forward(of(a1)), DVec3::X) && close(forward(of(c1)), -DVec3::X));
    // A sheet moved to the other.
    h.apply(Operation::MoveSheet { sheet: a2, presentation: Some(client), index: 0 }).unwrap();
    let d = h.document().drawing();
    assert_eq!(d.presentation_of(a2).unwrap().id, client);
    assert_eq!((d.sheet_number(a1), d.sheet_number(c1)), (Some((1, 1)), Some((2, 2))));
    // Deleted with its sheets; what they alone placed goes when not named.
    let g = add(&mut h, c1, line()).unwrap();
    let gi = compose(&mut h, vec![g], None);
    let gb = composition_of(&h, gi);
    h.apply(Operation::DeletePresentation { presentation: client }).unwrap();
    let d = h.document().drawing();
    assert!(d.sheet(c1).is_none() && d.composition(gb).is_none());
    assert!(d.composition(b).is_some(), "named");
    assert!(h.apply(Operation::AddSheet { presentation: Some(client), name: None, paper: Paper::A3 }).is_err());
}

#[test]
fn fields_look_up_from_the_occurrence_to_the_document() {
    let text = |s: &str| Value::Text(s.into());
    let mut doc = Document::new();
    let root = doc.root();
    Arc::make_mut(doc.components.get_mut(&root).unwrap()).props.set("user.client", Some(text("Document")));
    let mut h = History::new(doc);
    let s = sheet(&mut h);
    let p = h.document().drawing().presentation_of(s).unwrap().id;
    let (_, i) = composition_with(&mut h, s, rect(), "Cartouche");
    let got = |h: &History| h.document().field(s, &[i], "client").cloned();
    assert_eq!(got(&h), Some(text("Document")));
    let set = |on, v: Option<Value>| Operation::SetField { on, key: "user.client".into(), value: v };
    h.apply(set(FieldOn::Presentation(p), Some(text("Présentation")))).unwrap();
    assert_eq!(got(&h), Some(text("Présentation")));
    h.apply(set(FieldOn::Sheet(s), Some(text("Feuille")))).unwrap();
    assert_eq!(got(&h), Some(text("Feuille")));
    h.apply(set(FieldOn::Occurrence(i), Some(text("Occurrence")))).unwrap();
    assert_eq!(got(&h), Some(text("Occurrence")));
    assert_eq!(h.document().field(s, &[], "user.client"), Some(&text("Feuille")), "not under the occurrence");
    h.apply(set(FieldOn::Occurrence(i), None)).unwrap();
    assert_eq!(got(&h), Some(text("Feuille")));
    assert_eq!(h.document().field(s, &[i], "other"), None);
    assert!(h.apply(Operation::SetField { on: FieldOn::Sheet(s), key: "nokey".into(), value: None }).is_err());
    let line_id = add(&mut h, s, line()).unwrap();
    assert!(h.apply(set(FieldOn::Occurrence(line_id), Some(text("x")))).is_err());
}

#[test]
fn a_template_saved_from_a_document_comes_back_without_doubling_its_compositions() {
    let mut h = History::new(Document::new());
    let s = sheet(&mut h);
    let (composition, _) = composition_with(&mut h, s, rect(), "Cartouche");
    // A composition of views alone: nothing of it in a template.
    let f = add(&mut h, s, front()).unwrap();
    let views = compose(&mut h, vec![f], Some("Vues"));
    let p = h.document().drawing().presentations[0].id;
    let t = Arc::new(h.document().template_of(p).unwrap());
    assert_eq!(t.drawing().compositions.len(), 1, "the composition of views left out");
    assert!(t.drawing().element(views).is_none(), "and its occurrence");
    // Back in the document it came from: its composition is there, not doubled.
    let again =
        h.apply(Operation::AddSheetFrom { template: t.clone(), sheet: None, presentation: None, name: None }).unwrap().sheet.unwrap();
    let d = h.document().drawing();
    assert_eq!(d.compositions.len(), 2, "no copy of it");
    assert_eq!(d.sheet(again).unwrap().elements[0].kind.occurrence().unwrap().composition, composition);
    // Changed since: what the template holds is another definition.
    add_to(&mut h, Container::Composition(composition), line()).unwrap();
    h.apply(Operation::AddSheetFrom { template: t.clone(), sheet: None, presentation: None, name: None }).unwrap();
    assert_eq!(h.document().drawing().compositions.len(), 3);
    // A presentation from it takes its name, numbered when it is taken.
    let made = h.apply(Operation::AddPresentationFrom { template: t, name: None }).unwrap().presentation.unwrap();
    let d = h.document().drawing();
    assert_ne!(d.presentation(made).unwrap().name, d.presentations[0].name);
    assert!(d.presentation(made).unwrap().name.ends_with("#2"), "{}", d.presentation(made).unwrap().name);
}

#[test]
fn pasting_in_its_document_keeps_families_and_links() {
    let mut h = History::new(Document::new());
    let s1 = sheet(&mut h);
    let s2 = sheet_of(&mut h, None, Paper::A4);
    let f = add(&mut h, s1, front()).unwrap();
    let right = add(&mut h, s1, projected(f, Side::Right)).unwrap();
    let (c, i) = anchored_composition(&mut h, s1);
    // The projection alone asked for: its base comes along.
    let fragment = Arc::new(h.document().elements_fragment(Container::Sheet(s1), &[right, i]).unwrap());
    let paste = |to, linked| Operation::PasteElements { fragment: fragment.clone(), to, offset: DVec2::new(5.0, -5.0), linked };
    let out = h.apply(paste(Container::Sheet(s2), true)).unwrap().elements;
    assert_eq!(out.len(), 3);
    let d = h.document().drawing();
    assert_eq!(d.composition_uses().get(&c), Some(&2), "an occurrence of the same composition");
    let there = &d.sheet(s2).unwrap().elements;
    let view = there.iter().find(|e| matches!(&e.kind, ElementKind::View(View { kind: ViewKind::Base { .. }, .. }))).unwrap();
    assert_ne!(view.id, f);
    assert!(near(d.resolve(view.id).unwrap().at, DVec2::new(105.0, 145.0)), "moved");
    assert!(there.iter().any(|e| e.kind.hung_on() == Some(view.id)), "its projection on its own copy");
    let inst = there.iter().find(|e| e.kind.occurrence().is_some()).unwrap();
    let at = |e: &Element| e.kind.occurrence().unwrap().place.at;
    assert_eq!((inst.anchor, at(inst)), (Some(PaperAnchor::BottomRight), DVec2::new(415.0, 5.0)), "where it is asked");
    // In place, on the other paper: as far from its corner.
    let in_place = Operation::PasteElements { fragment: fragment.clone(), to: Container::Sheet(s2), offset: DVec2::ZERO, linked: true };
    let out = h.apply(in_place).unwrap().elements;
    let inst = out.iter().map(|id| h.document().drawing().element(*id).unwrap()).find(|e| e.kind.occurrence().is_some()).unwrap();
    assert_eq!(at(inst), DVec2::new(287.0, 10.0));
    // Into itself: refused.
    let err = h.apply(paste(Container::Composition(c), true)).unwrap_err();
    assert!(matches!(err, Error::Invalid(Refusal::CompositionLoop)), "{err:?}");
    assert_eq!(h.document().drawing().composition(c).unwrap().elements.len(), 1, "nothing left of it");
}

#[test]
fn purging_takes_what_no_sheet_shows_even_placed_in_another_unused() {
    let mut h = History::new(Document::new());
    let s = sheet(&mut h);
    let line = ElementKind::Line { from: DVec2::ZERO, to: DVec2::X };
    let (a, kept) = (add(&mut h, s, line.clone()).unwrap(), add(&mut h, s, line).unwrap());
    let inner = h.apply(Operation::GroupElements { elements: vec![a], name: Some("Dedans".into()) }).unwrap().element.unwrap();
    let outer = h.apply(Operation::GroupElements { elements: vec![inner], name: Some("Dehors".into()) }).unwrap().element.unwrap();
    let k = h.apply(Operation::GroupElements { elements: vec![kept], name: Some("Gardée".into()) }).unwrap().element.unwrap();
    let k = composition_of(&h, k);
    h.apply(Operation::DeleteElements { elements: vec![outer] }).unwrap();
    assert_eq!(h.document().drawing().compositions.len(), 3, "named: they stay");
    assert_eq!(h.document().drawing().counts_on_sheets().len(), 1, "only one on a sheet");
    h.apply(Operation::PurgeCompositions).unwrap();
    assert_eq!(h.document().drawing().compositions.keys().copied().collect::<Vec<_>>(), vec![k]);
    assert!(h.undo());
    assert_eq!(h.document().drawing().compositions.len(), 3);
}

#[test]
fn cutting_a_compositions_last_occurrence_then_pasting_brings_it_back_whole() {
    let mut h = History::new(Document::new());
    let s = sheet(&mut h);
    let f = add(&mut h, s, front()).unwrap();
    let right = add(&mut h, s, projected(f, Side::Right)).unwrap();
    let i = compose(&mut h, vec![right], None);
    let c = composition_of(&h, i);
    let fragment = Arc::new(h.document().elements_fragment(Container::Sheet(s), &[i]).unwrap());
    h.apply(Operation::DeleteElements { elements: vec![i] }).unwrap();
    assert!(h.document().drawing().composition(c).is_none(), "gone with its last occurrence");
    let paste = || Operation::PasteElements { fragment: fragment.clone(), to: Container::Sheet(s), offset: DVec2::ZERO, linked: true };
    h.apply(paste()).unwrap();
    h.apply(paste()).unwrap();
    let d = h.document().drawing();
    assert_eq!(d.compositions.len(), 1, "one composition, however many pastes");
    assert_eq!(d.composition_uses().get(&c), Some(&2));
    assert_eq!(d.composition(c).unwrap().elements.len(), 2, "its view and projection kept");
    assert!(d.resolve(right).is_some());
    let bytes = h.document().to_file().unwrap();
    assert_eq!(Document::from_file(&bytes).unwrap().drawing(), h.document().drawing());
}

#[test]
fn pasting_into_another_document_leaves_the_model_behind() {
    let mut h = History::new(Document::new());
    let s = sheet(&mut h);
    let f = add(&mut h, s, front()).unwrap();
    let note = add(&mut h, s, text(DVec2::ONE)).unwrap();
    let (c, i) = anchored_composition(&mut h, s);
    let both = Arc::new(h.document().elements_fragment(Container::Sheet(s), &[f, note, i]).unwrap());
    let views = Arc::new(h.document().elements_fragment(Container::Sheet(s), &[f]).unwrap());
    let _ = c;
    let mut other = History::new(Document::new());
    let t = sheet(&mut other);
    let paste = |fragment| Operation::PasteElements { fragment, to: Container::Sheet(t), offset: DVec2::ZERO, linked: false };
    let out = other.apply(paste(both.clone())).unwrap().elements;
    assert_eq!(out.len(), 2, "the text and the occurrence, no view");
    assert_eq!(other.document().drawing().compositions.len(), 1);
    other.apply(paste(both)).unwrap();
    assert_eq!(other.document().drawing().compositions.len(), 1, "its composition brought once");
    assert!(matches!(other.apply(paste(views)).unwrap_err(), Error::Invalid(Refusal::NothingToPaste)));
}

#[test]
fn elements_move_between_sheets_with_what_hangs_on_them() {
    let mut h = History::new(Document::new());
    let a3 = sheet(&mut h);
    let a4 = sheet_of(&mut h, None, Paper::A4);
    let f = add(&mut h, a3, front()).unwrap();
    let right = add(&mut h, a3, projected(f, Side::Right)).unwrap();
    let (_, i) = anchored_composition(&mut h, a3);
    let moved = |elements: Vec<Id>, copy| Operation::MoveElements { elements, to: a4, offset: DVec2::new(-10.0, 0.0), copy };
    let out = h.apply(moved(vec![right, i], false)).unwrap().elements;
    assert_eq!(out, vec![f, right, i], "ids kept");
    let d = h.document().drawing();
    assert!(d.sheet(a3).unwrap().elements.is_empty());
    assert_eq!(d.container_of(right), Some(Container::Sheet(a4)));
    assert!(near(d.resolve(f).unwrap().at, DVec2::new(90.0, 150.0)), "by the offset");
    let el = d.element(i).unwrap();
    let at = el.kind.occurrence().unwrap().place.at;
    assert_eq!((el.anchor, at), (Some(PaperAnchor::BottomRight), DVec2::new(287.0, 10.0)), "keeps its corner");
    h.undo();
    assert_eq!(h.document().drawing().sheet(a3).unwrap().elements.len(), 3, "one step");
    // A copy: ids of its own, the source left.
    let out = h.apply(moved(vec![f], true)).unwrap().elements;
    assert_eq!(out.len(), 2);
    assert!(!out.contains(&f));
    assert_eq!(h.document().drawing().sheet(a3).unwrap().elements.len(), 3);
}

#[test]
fn a_sheet_is_copied_with_what_hangs_on_its_views() {
    let mut h = History::new(Document::new());
    let a3 = sheet(&mut h);
    let f = add(&mut h, a3, front()).unwrap();
    add(&mut h, a3, projected(f, Side::Right)).unwrap();
    let (c, _) = anchored_composition(&mut h, a3);
    let client = h.apply(Operation::AddPresentation { name: Some("Client".into()), paper: Some(Paper::A4) }).unwrap();
    let (q, other) = (client.presentation.unwrap(), client.sheet.unwrap());
    let copy = h.apply(Operation::CopySheet { sheet: a3, presentation: q, index: 0 }).unwrap().sheet.unwrap();
    let d = h.document().drawing();
    let list: Vec<Id> = d.presentation(q).unwrap().sheets.iter().map(|s| s.id).collect();
    assert_eq!(list, vec![copy, other], "at its index");
    let (s, from) = (d.sheet(copy).unwrap(), d.sheet(a3).unwrap());
    assert_eq!((s.paper, s.elements.len(), from.elements.len()), (Paper::A3, 3, 3));
    assert!(s.elements.iter().all(|e| from.elements.iter().all(|x| x.id != e.id)), "ids of its own");
    assert_eq!(s.name, skraft_i18n::t!("drawing.sheet_name", n = 2), "a default name taken: the next free one");
    match &s.elements[1].kind {
        ElementKind::View(View { kind: ViewKind::Projected { base, .. }, .. }) => {
            assert_eq!(*base, s.elements[0].id, "on the copy of its base")
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(s.elements[2].kind.occurrence().unwrap().composition, c, "the same composition");
    h.undo();
    assert!(h.document().drawing().sheet(copy).is_none(), "one step");
    // A name of one's own, taken: numbered.
    h.apply(Operation::SetSheet { sheet: other, name: "Plan".into(), paper: Paper::A4, grid: 0.0, border: None }).unwrap();
    let copy = h.apply(Operation::CopySheet { sheet: other, presentation: q, index: 1 }).unwrap().sheet.unwrap();
    assert_eq!(h.document().drawing().sheet(copy).unwrap().name, "Plan#2");
}

/// A named composition holding a rectangle, its occurrence anchored 10 mm from the bottom right.
fn anchored_composition(h: &mut History, s: Id) -> (Id, Id) {
    let (c, i) = composition_with(h, s, rect(), "Cartouche");
    let (anchor, paper) = (PaperAnchor::BottomRight, h.document().drawing().sheet(s).unwrap().paper);
    let place = Place::at(anchor.on(paper) + DVec2::new(-10.0, 10.0));
    h.apply(Operation::SetElement { element: i, kind: occurrence(c, place) }).unwrap();
    h.apply(Operation::SetAnchor { element: i, anchor: Some(anchor) }).unwrap();
    (c, i)
}

#[test]
fn a_place_turns_about_a_point() {
    // Its origin 20 left of the point: a quarter turn takes it 20 below.
    let (place, c) = (Place::at(DVec2::new(247.0, 20.0)), DVec2::new(267.0, 20.0));
    let turned = place.turned_about(c, std::f64::consts::FRAC_PI_2);
    assert!(near(turned.at, DVec2::new(267.0, 0.0)) && turned.rotation == std::f64::consts::FRAC_PI_2);
    assert!(near(turned.turned_about(c, 0.0).at, place.at));
}

/// Anchored, each kind stays as far from its point of the paper, a view with its projections; a
/// projected view has no anchor.
#[test]
fn what_is_anchored_stays_as_far_from_its_point_of_the_paper() {
    let mut h = History::new(Document::new());
    let s = sheet(&mut h);
    let f = add(&mut h, s, front()).unwrap();
    let right = add(&mut h, s, projected(f, Side::Right)).unwrap();
    let t = add(&mut h, s, text(DVec2::new(210.0, 280.0))).unwrap();
    let free = add(&mut h, s, text(DVec2::new(20.0, 20.0))).unwrap();
    let before = h.document().drawing().resolve(f).unwrap().at;
    h.apply(Operation::SetAnchor { element: f, anchor: Some(PaperAnchor::Center) }).unwrap();
    h.apply(Operation::SetAnchor { element: t, anchor: Some(PaperAnchor::Top) }).unwrap();
    let err = h.apply(Operation::SetAnchor { element: right, anchor: Some(PaperAnchor::Top) }).unwrap_err();
    assert!(matches!(err, Error::Invalid(Refusal::BadElement)));
    assert!(near(h.document().drawing().resolve(f).unwrap().at, before), "anchored where it is");
    h.apply(Operation::SetSheet { sheet: s, name: "A".into(), paper: Paper::A4, grid: 0.0, border: None }).unwrap();
    let d = h.document().drawing();
    let at = |id: Id| match &d.element(id).unwrap().kind {
        ElementKind::Text { at, .. } => *at,
        k => panic!("{k:?}"),
    };
    assert!(near(d.resolve(f).unwrap().at, before + (Paper::A4.size() - Paper::A3.size()) / 2.0));
    assert!(near(at(t), DVec2::new(148.5, 193.0)));
    assert_eq!(at(free), DVec2::new(20.0, 20.0));
}

#[test]
fn field_names_are_read_from_the_texts_through_the_occurrences() {
    assert_eq!(text_fields("a {client} b {sheet.number} {x").collect::<Vec<_>>(), vec!["client", "sheet.number"]);
    assert_eq!((field_key("client"), field_key("skp.ref")), ("user.client".to_owned(), "skp.ref".to_owned()));
    let mut h = History::new(Document::new());
    let s = sheet(&mut h);
    let (b, _) = composition_with(&mut h, s, text(DVec2::ZERO), "Cartouche");
    let (_, outer) = composition_with(
        &mut h,
        s,
        ElementKind::Text { at: DVec2::ONE, text: "{indice}".into(), size: 3.0, by: PaperAnchor::BottomLeft },
        "Autre",
    );
    let inner = add(&mut h, s, occurrence(b, Place::at(DVec2::ZERO))).unwrap();
    let g = compose(&mut h, vec![outer, inner], None);
    let d = h.document().drawing();
    let names: Vec<String> = d.field_names(&d.sheet(s).unwrap().elements).into_iter().collect();
    assert_eq!(names, vec!["client".to_owned(), "indice".to_owned()], "through {g:?}");
    assert_eq!(d.all_field_names().len(), 2);
}

#[test]
fn a_drawing_goes_through_the_file() {
    let mut h = History::new(Document::new());
    let root = h.document().root();
    let part = h
        .apply(Operation::AddPrimitive {
            context: root,
            primitive: Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(600.0, 400.0, 18.0) },
            placement: DAffine3::IDENTITY,
            material: None,
        })
        .unwrap()
        .created[0];
    let component = h.document().root_module().child(part).unwrap().component;
    let s = sheet(&mut h);
    let front = add(
        &mut h,
        s,
        ElementKind::View(View {
            name: "Plateau".into(),
            kind: ViewKind::Base {
                subject: Subject::Component(component),
                look: Look::Standard(Direction::Top),
                scale: 0.2,
                at: DVec2::ONE,
            },
            style: ViewStyle::Hybrid,
            crop: None,
            transparent: false,
            tangent_edges: Default::default(),
            centre_lines: false,
            explode: DVec3::ZERO,
            margin: 0.0,
            border: None,
            size: None,
        }),
    )
    .unwrap();
    add(&mut h, s, projected(front, Side::Below)).unwrap();
    let (composition, _) = composition_with(&mut h, s, rect(), "Cartouche");
    let held = occurrence(composition, Place::at(DVec2::new(415.0, 292.0)));
    h.apply(Operation::AddElement { to: Container::Sheet(s), element: held, anchor: Some(PaperAnchor::TopRight) }).unwrap();
    let p = h.document().drawing().presentations[0].clone();
    h.apply(Operation::SetPresentation { presentation: p.id, name: "Atelier".into(), projection: Projection::ThirdAngle }).unwrap();
    let bytes = h.document().to_file().unwrap();
    let back = Document::from_file(&bytes).unwrap();
    assert_eq!(back.drawing(), h.document().drawing());
    // A model without a drawing writes none.
    let json = Document::new().to_json().unwrap();
    assert!(!json.contains("drawing"), "{json}");
    // A composition holding itself is refused.
    let mut bad = h.document().clone();
    let id = bad.fresh_id();
    let looped = Element::new(id, occurrence(composition, Place::at(DVec2::ZERO)));
    Arc::make_mut(&mut bad.drawing).compositions.get_mut(&composition).unwrap().elements.push(looped);
    assert!(matches!(Document::from_file(&bad.to_file().unwrap()), Err(Error::File(FileError::BadDrawing(i))) if i == id));
}

#[test]
fn templates_hold_a_presentation_their_compositions_brought_once() {
    // The template Skraft comes with goes through its file.
    let default = Document::default_template();
    let presentation = default.drawing().presentations[0].id;
    let bytes = default.template_file(presentation).unwrap();
    let (template, content) = Document::read_file(&bytes).unwrap();
    assert_eq!(content, Content::Template);
    assert!(Document::from_file(&bytes).is_err(), "a template is not opened as a model");
    assert_eq!(template.drawing().compositions.len(), 1);
    let held = template.drawing().compositions.values().next().unwrap().elements.len();
    assert!(held >= 5, "a title block and its texts");
    let template = Arc::new(template);
    let mut h = History::new(Document::new());
    let from = |name: Option<&str>| Operation::AddSheetFrom {
        template: template.clone(),
        sheet: None,
        presentation: None,
        name: name.map(str::to_owned),
    };
    let s1 = h.apply(from(None)).unwrap().sheet.unwrap();
    let d = h.document().drawing();
    assert_eq!(d.sheet(s1).unwrap().paper, Paper::A4);
    assert_eq!(d.sheet(s1).unwrap().border, Some(Border { margin: 10.0, width: 0.25 }));
    assert_eq!(d.placed(s1).len(), held);
    assert!(near(d.placed(s1)[0].transform.translation, DVec2::new(287.0, 10.0)), "at the paper's corner");
    // A second sheet from it: the composition is there already, not doubled.
    let s2 = h.apply(from(Some("Détails"))).unwrap().sheet.unwrap();
    let d = h.document().drawing();
    assert_eq!(d.compositions.len(), 1);
    assert_eq!(d.placed(s2).len(), held);
    assert_eq!(d.sheet(s2).unwrap().name, "Détails");
    // A whole presentation from it, its sheets keeping their names, the composition still one.
    let p = h.apply(Operation::AddPresentationFrom { template: template.clone(), name: None }).unwrap().presentation.unwrap();
    let d = h.document().drawing();
    assert_eq!(d.compositions.len(), 1);
    assert_eq!(d.presentation(p).unwrap().sheets[0].name, template.drawing().presentations[0].sheets[0].name);
    // Made a template with a view on a sheet and in a composition: the views left out.
    let f = add(&mut h, s1, front()).unwrap();
    let side = add(&mut h, s1, projected(f, Side::Right)).unwrap();
    let plain = add(&mut h, s1, front()).unwrap();
    compose(&mut h, vec![side], Some("Vues"));
    let first = h.document().drawing().presentation_of(s1).unwrap().id;
    let t = h.document().template_of(first).unwrap();
    assert!(t.drawing().element(plain).is_none());
    assert!(t.drawing().containers().flat_map(|(_, l)| l).all(|e| !matches!(e.kind, ElementKind::View(_) | ElementKind::Dimension(_))));
    assert!(t.drawing().compositions.values().all(|b| b.source.is_some()), "each named for bringing it once");
    assert_eq!(Document::read_file(&h.document().template_file(first).unwrap()).unwrap().1, Content::Template);
}

#[test]
fn a_dimension_anchor_follows_its_vertex_by_name_through_a_stretch() {
    let mut h = History::new(Document::new());
    let root = h.document().root();
    let b = h
        .apply(Operation::AddPrimitive {
            context: root,
            primitive: Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(100.0, 50.0, 20.0) },
            placement: DAffine3::IDENTITY,
            material: None,
        })
        .unwrap()
        .created[0];
    let doc = h.document();
    let placed = doc.subject_parts(&Subject::Model).into_iter().find(|p| p.path.entity == b).unwrap();
    let corner = DVec3::new(100.0, 50.0, 20.0);
    let shape = doc.part(placed.part).unwrap().shape().clone();
    let v = shape.vertex_points().iter().position(|p| (*p - corner).length() < 1e-9).unwrap() as u32;
    let anchor = doc.anchor(&placed, Entity::Vertex, v, corner).unwrap();
    assert_eq!(anchor.names.len(), 3, "a box's corner: three faces named");
    assert_eq!(doc.find(&Subject::Model, &anchor), Some(Found::Point(corner)));
    // Stretched 50 along X past its middle: the corner by its faces' names, 50 further.
    h.apply(Operation::Stretch {
        context: vec![],
        occurrences: vec![b],
        frame: DAffine3::IDENTITY,
        axis: DVec3::X,
        cuts: vec![50.0],
        moves: vec![0.0, 50.0],
        scope: Scope::All,
        cutters: None,
    })
    .unwrap();
    let found = h.document().find(&Subject::Model, &anchor).unwrap().point();
    assert!((found - DVec3::new(150.0, 50.0, 20.0)).length() < 1e-6, "{found}");
    // Without its names, the point picked is too far now: an orphan.
    let bare = Anchor { names: Vec::new(), ..anchor.clone() };
    assert_eq!(h.document().find(&Subject::Model, &bare), None);
    // Moved: where it stands now.
    h.apply(Operation::Transform { context: root, entities: vec![b], transform: DAffine3::from_translation(DVec3::Z * 100.0) }).unwrap();
    let found = h.document().find(&Subject::Model, &anchor).unwrap().point();
    assert!((found - DVec3::new(150.0, 50.0, 120.0)).length() < 1e-6, "{found}");
    // The part gone: an orphan.
    h.apply(Operation::Delete { context: root, entities: vec![b] }).unwrap();
    assert_eq!(h.document().find(&Subject::Model, &anchor), None);
}

#[test]
fn a_dimension_anchor_follows_a_regular_polygons_centre_through_a_stretch() {
    let mut h = History::new(Document::new());
    let root = h.document().root();
    // A heptagonal prism of radius 500 about (100, 50), 20 high (issue #60).
    let profile: Vec<skraft_kernel::profile::Corner> = (0..7)
        .map(|i| {
            let a = std::f64::consts::TAU * i as f64 / 7.0;
            skraft_kernel::profile::Corner::new(DVec2::new(100.0, 50.0) + DVec2::new(a.cos(), a.sin()) * 500.0)
        })
        .collect();
    let b = h
        .apply(Operation::AddPrimitive {
            context: root,
            primitive: Primitive::Prism { origin: DVec3::ZERO, profile, height: 20.0 },
            placement: DAffine3::IDENTITY,
            material: None,
        })
        .unwrap()
        .created[0];
    let doc = h.document();
    let placed = doc.subject_parts(&Subject::Model).into_iter().find(|p| p.path.entity == b).unwrap();
    let top = DVec3::new(100.0, 50.0, 20.0);
    let shape = doc.part(placed.part).unwrap().shape().clone();
    // In the part's axes.
    let local = placed.transform.inverse().transform_point3(top);
    let k = shape.centres().iter().position(|c| (c.point - local).length() < 1e-6).unwrap() as u32;
    let anchor = doc.anchor(&placed, Entity::Centre, k, local).unwrap();
    assert_eq!(anchor.names.len(), 8, "its cap and its sides named");
    let found = doc.find(&Subject::Model, &anchor).unwrap().point();
    assert!((found - top).length() < 1e-6, "{found}");
    // Stretched 30 up past its middle: the top's centre by its faces' names, 30 higher.
    h.apply(Operation::Stretch {
        context: vec![],
        occurrences: vec![b],
        frame: DAffine3::IDENTITY,
        axis: DVec3::Z,
        cuts: vec![10.0],
        moves: vec![0.0, 30.0],
        scope: Scope::All,
        cutters: None,
    })
    .unwrap();
    let found = h.document().find(&Subject::Model, &anchor).unwrap().point();
    assert!((found - (top + DVec3::Z * 30.0)).length() < 1e-6, "{found}");
}

/// A part made of several bodies (issue #15: a rail and its tenon, joined): its shape's faces
/// named by the kernel, as it is joined, cut and stretched, so that a dimension follows its
/// corner as on a single body.
#[test]
fn a_dimension_anchor_follows_its_vertex_on_a_part_of_several_bodies() {
    let mut h = History::new(Document::new());
    let root = h.document().root();
    let add = |h: &mut History, origin: DVec3, size: DVec3| {
        h.apply(Operation::AddPrimitive {
            context: root,
            primitive: Primitive::Box { origin, size },
            placement: DAffine3::IDENTITY,
            material: None,
        })
        .unwrap()
        .created[0]
    };
    let rail = add(&mut h, DVec3::ZERO, DVec3::new(500.0, 50.0, 20.0));
    let tenon = add(&mut h, DVec3::new(500.0, 10.0, 5.0), DVec3::new(30.0, 30.0, 10.0));
    let block = add(&mut h, DVec3::new(200.0, 0.0, 20.0), DVec3::new(50.0, 50.0, 10.0));
    // Joined one after the other, as the tool does: the second joins the part named by the
    // first.
    for tool in [tenon, block] {
        h.apply(Operation::Boolean {
            targets: vec![EntityPath::root(rail)],
            tools: vec![EntityPath::root(tool)],
            op: Boolean::Union,
            scope: Scope::This,
            keep_targets: false,
            keep_tools: false,
            drop_unused: true,
        })
        .unwrap();
        let doc = h.document();
        let part = doc.resolve_part(&EntityPath::root(rail)).unwrap().1;
        assert!(part.face_names().is_some(), "joined to the part as it was: named");
    }
    let doc = h.document();
    let placed = doc.subject_parts(&Subject::Model).into_iter().find(|p| p.path.entity == rail).unwrap();
    let part = doc.part(placed.part).unwrap();
    assert_eq!(part.positives().count(), 3, "three bodies");
    assert!(part.face_names().is_some(), "joined to the part as it was: named");
    let anchor_at = |doc: &Document, corner: DVec3| {
        let shape = doc.part(placed.part).unwrap().shape().clone();
        let v = shape.vertex_points().iter().position(|p| (*p - corner).length() < 1e-9).unwrap() as u32;
        doc.anchor(&placed, Entity::Vertex, v, corner).unwrap()
    };
    let end = anchor_at(doc, DVec3::new(530.0, 40.0, 15.0));
    let start = anchor_at(doc, DVec3::ZERO);
    assert_eq!(end.names.len(), 3, "the tenon's corner: three faces named");
    // A drill added cuts the part as it is: still named.
    let drill = add(&mut h, DVec3::new(100.0, 20.0, -5.0), DVec3::new(10.0, 10.0, 40.0));
    h.apply(Operation::boolean(EntityPath::root(rail), EntityPath::root(drill), Boolean::Difference, Scope::All)).unwrap();
    assert!(h.document().part(placed.part).unwrap().face_names().is_some(), "cut as it was: named");
    // Stretched 100 along X past the block: the tenon's corner by its names, 100 further; the
    // rail's start where it was.
    h.apply(Operation::Stretch {
        context: vec![],
        occurrences: vec![rail],
        frame: DAffine3::IDENTITY,
        axis: DVec3::X,
        cuts: vec![300.0],
        moves: vec![0.0, 100.0],
        scope: Scope::All,
        cutters: None,
    })
    .unwrap();
    let doc = h.document();
    let found = doc.find(&Subject::Model, &end).unwrap().point();
    assert!((found - DVec3::new(630.0, 40.0, 15.0)).length() < 1e-6, "{found}");
    assert!(doc.find(&Subject::Model, &start).unwrap().point().length() < 1e-6);
    assert_eq!(doc.find(&Subject::Model, &Anchor { names: Vec::new(), ..end.clone() }), None, "without its names, an orphan");
    // The names go through the file with the shape.
    let back = Document::read_file(&doc.to_file().unwrap()).unwrap().0;
    let found = back.find(&Subject::Model, &end).unwrap().point();
    assert!((found - DVec3::new(630.0, 40.0, 15.0)).length() < 1e-6, "{found}");
}

/// A blank sheet takes the paper of its presentation's sheet made last, as it is now; an empty
/// presentation, A4 landscape.
#[test]
fn next_paper_is_the_last_made_sheets() {
    let mut h = History::new(Document::new());
    let p = h.apply(Operation::AddPresentation { name: None, paper: None }).unwrap().presentation.unwrap();
    let paper = |h: &History| h.document().drawing().presentations.iter().find(|x| x.id == p).unwrap().next_paper();
    assert_eq!(paper(&h), Paper::A4);
    let first = sheet_of(&mut h, Some(p), Paper::A2);
    let last = sheet_of(&mut h, Some(p), Paper::A3);
    assert_eq!(paper(&h), Paper::A3);
    h.apply(Operation::MoveSheet { sheet: last, presentation: Some(p), index: 0 }).unwrap();
    assert_eq!(paper(&h), Paper::A3, "made last, not listed last");
    h.apply(Operation::SetSheet { sheet: last, name: "Plan".into(), paper: Paper::A1, grid: 0.0, border: None }).unwrap();
    assert_eq!(paper(&h), Paper::A1, "its paper as it is now");
    h.apply(Operation::DeleteSheet { sheet: last }).unwrap();
    assert_eq!(paper(&h), h.document().drawing().sheet(first).unwrap().paper);
}

#[test]
fn dimensions_take_the_drawings_text_height_unless_they_have_their_own() {
    let mut h = History::new(Document::new());
    let s = sheet(&mut h);
    let view = add(&mut h, s, front()).unwrap();
    let at = DVec3::ZERO;
    let anchor = Anchor { path: Vec::new(), part: Id(999), entity: Entity::Vertex, names: Vec::new(), at };
    let kind = DimKind::Linear { a: anchor.clone(), b: anchor, orient: Orient::Horizontal, offset: 5.0, across: None, diameter: false };
    let dim = Dimension::new(view, kind);
    assert_eq!(h.document().drawing().dim_text_of(&dim), DIM_TEXT_MM);
    h.apply(Operation::SetDimText { size: 5.0 }).unwrap();
    assert_eq!(h.document().drawing().dim_text_of(&dim), 5.0);
    assert_eq!(h.document().drawing().dim_text_of(&Dimension { text: Some(2.5), ..dim.clone() }), 2.5);
    // Out of range: refused, the drawing's kept; undone, the default again.
    assert!(h.apply(Operation::SetDimText { size: 0.0 }).is_err());
    assert!(add(&mut h, s, ElementKind::Dimension(Dimension { text: Some(500.0), ..dim.clone() })).is_err());
    assert_eq!(h.document().drawing().dim_text, Some(5.0));
    h.undo();
    assert_eq!(h.document().drawing().dim_text_of(&dim), DIM_TEXT_MM);
}

/// A board 200 × 50 × 18 drilled ø8, its top front edge rounded 3 and top back edge chamfered 4,
/// then turned a quarter about z: its id and part.
fn rounded_and_chamfered(h: &mut History) -> (Id, Id) {
    use skraft_kernel::names::Blend;
    let root = h.document().root();
    let b = h
        .apply(Operation::AddPrimitive {
            context: root,
            primitive: Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(200.0, 50.0, 18.0) },
            placement: DAffine3::IDENTITY,
            material: None,
        })
        .unwrap()
        .created[0];
    let target = EntityPath::root(b);
    // Drilled through: the round and the chamfer made on a boolean's result.
    let primitive = Primitive::Cylinder { origin: DVec3::new(100.0, 25.0, -5.0), radius: 4.0, height: 30.0 };
    let drill =
        h.apply(Operation::AddPrimitive { context: root, primitive, placement: DAffine3::IDENTITY, material: None }).unwrap().created[0];
    h.apply(Operation::boolean(target.clone(), EntityPath::root(drill), Boolean::Difference, Scope::All)).unwrap();
    for (blend, size, pick) in [(Blend::Round, 3.0, DVec3::new(100.0, 0.0, 18.0)), (Blend::Chamfer, 4.0, DVec3::new(100.0, 50.0, 18.0))] {
        let (_, p, _) = h.document().resolve_part(&target).unwrap();
        let bodies = p.children.iter().map(|b| b.id).collect();
        let op = Operation::Blend { target: target.clone(), occurrences: bodies, blend, size, picks: vec![pick], scope: Scope::All };
        h.apply(op).unwrap();
    }
    h.apply(Operation::Transform { context: root, entities: vec![b], transform: DAffine3::from_rotation_z(std::f64::consts::FRAC_PI_2) })
        .unwrap();
    let (part, _, _) = h.document().resolve_part(&target).unwrap();
    (b, part)
}

/// Issue #34: a round's straight edges read its cylinder's radius, a chamfer's edges its size,
/// through the part's placement.
#[test]
fn a_rounds_and_a_chamfers_edges_read_their_size() {
    {
        let (legs, angle) = ([4.0, 4.0], 45.0);
        let mut h = History::new(Document::new());
        let (b, part) = rounded_and_chamfered(&mut h);
        let doc = h.document();
        let shape = doc.part(part).unwrap().shape().clone();
        let edges = 0..shape.edge_count() as u32;
        // The round's two tangent lines (its arcs are circles), radius 3.
        let rounds: Vec<f64> = edges.clone().filter_map(|e| shape.edge_cylinder(e)).collect();
        assert_eq!(rounds, vec![3.0, 3.0], "equal");
        // The chamfer's four edges (its two long ones, its two ends), nothing else.
        let chamfers: Vec<(u32, ChamferSize)> = edges.filter_map(|e| shape.edge_chamfer(e).map(|c| (e, c))).collect();
        assert_eq!(chamfers.len(), 4, "{chamfers:?}");
        for (_, c) in &chamfers {
            assert!((c.legs[0] - legs[0]).abs() < 1e-6 && (c.legs[1] - legs[1]).abs() < 1e-6, "{c:?}");
            assert!((c.corner.to_degrees() - 90.0).abs() < 1e-6 && (c.angle().to_degrees() - angle).abs() < 1e-6, "{c:?}");
        }
        // Found through its anchor, on the board turned: the edge's point picked, turned.
        let placed = doc.subject_parts(&Subject::Model).into_iter().find(|p| p.path.entity == b).unwrap();
        let (e, _) = chamfers
            .iter()
            .find(|(e, _)| matches!(shape.edge_shape(*e), Some(EdgeShape::Line { a, b }) if (b - a).x.abs() > 100.0))
            .unwrap();
        let at = match shape.edge_shape(*e).unwrap() {
            EdgeShape::Line { a, b } => (a + b) / 2.0,
            _ => unreachable!(),
        };
        let anchor = doc.anchor(&placed, Entity::Edge, *e, at).unwrap();
        let (size, q) = doc.find_chamfer(&Subject::Model, &anchor).unwrap();
        assert!((size.legs[1] - legs[1]).abs() < 1e-6);
        assert!(close(q, placed.transform.transform_point3(at)), "{q}");
        assert_eq!(doc.find_cylinder(&Subject::Model, &anchor), None, "a chamfer's edge has no cylinder");
    }
}

/// A part dimensioned, then rounded elsewhere: its body wrapped in the round's node, its faces'
/// names under the node's id, the dimension still finds its corner; the round undone, too.
#[test]
fn a_dimension_anchor_follows_its_vertex_into_a_round_and_out() {
    use skraft_kernel::names::Blend;
    let mut h = History::new(Document::new());
    let root = h.document().root();
    let primitive = Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(100.0, 50.0, 20.0) };
    let b =
        h.apply(Operation::AddPrimitive { context: root, primitive, placement: DAffine3::IDENTITY, material: None }).unwrap().created[0];
    let doc = h.document();
    let placed = doc.subject_parts(&Subject::Model).into_iter().find(|p| p.path.entity == b).unwrap();
    let corner = DVec3::new(100.0, 50.0, 0.0);
    let shape = doc.part(placed.part).unwrap().shape().clone();
    let v = shape.vertex_points().iter().position(|p| (*p - corner).length() < 1e-9).unwrap() as u32;
    let anchor = doc.anchor(&placed, Entity::Vertex, v, corner).unwrap();
    // The top front edge rounded, then the top back one chamfered: a node in a node.
    let target = EntityPath::root(b);
    for (blend, pick) in [(Blend::Round, DVec3::new(50.0, 0.0, 20.0)), (Blend::Chamfer, DVec3::new(50.0, 50.0, 20.0))] {
        let bodies = h.document().resolve_part(&target).unwrap().1.children.iter().map(|b| b.id).collect();
        let op = Operation::Blend { target: target.clone(), occurrences: bodies, blend, size: 3.0, picks: vec![pick], scope: Scope::All };
        h.apply(op).unwrap();
        assert_eq!(h.document().find(&Subject::Model, &anchor), Some(Found::Point(corner)), "{blend:?}");
    }
    // An edge of the round, named in the nodes, found again once they are undone and redone.
    let doc = h.document();
    let shape = doc.part(placed.part).unwrap().shape().clone();
    let e = (0..shape.edge_count() as u32).find(|&e| shape.edge_cylinder(e).is_some()).unwrap();
    let at = match shape.edge_shape(e).unwrap() {
        EdgeShape::Line { a, b } => (a + b) / 2.0,
        _ => unreachable!(),
    };
    let edge = doc.anchor(&placed, Entity::Edge, e, at).unwrap();
    assert!(h.undo());
    assert_eq!(h.document().find(&Subject::Model, &anchor), Some(Found::Point(corner)), "the chamfer undone");
    assert!(h.document().find_cylinder(&Subject::Model, &edge).is_some(), "the round's edge, its outer node gone");
    assert!(h.undo());
    assert_eq!(h.document().find(&Subject::Model, &anchor), Some(Found::Point(corner)), "the round undone");
    assert!(h.redo() && h.redo());
    assert_eq!(h.document().find_cylinder(&Subject::Model, &edge).map(|(r, _)| r), Some(3.0));
}

/// A perspective's lens on the paper: a direction's tangent from a point of the paper and back
/// (docs/ui/drawing.md), and its near plane short of the subject, never at the eye.
#[test]
fn a_perspective_reads_its_paper() {
    let p = Perspective { eye: DVec3::ZERO, fov_y: std::f64::consts::FRAC_PI_2, size: glam::DVec2::new(200.0, 100.0) };
    // A 90° opening across 100 mm: the frame's top edge is 45° off the axis.
    assert!((p.to_paper() - 50.0).abs() < 1e-9);
    assert!((p.tangent(glam::DVec2::new(0.0, 50.0)).y - 1.0).abs() < 1e-9);
    assert!((Perspective::near(100.0, 20.0) - 90.0).abs() < 1e-9);
    assert!(Perspective::near(-5.0, 20.0) > 0.0, "the eye among the subject");
}

/// Issue #59: a cylinder seen from its side, dimensioned on its silhouettes: its diameter, a
/// linear dimension across to the other silhouette, « Ø 24 ».
#[test]
fn a_cylinder_seen_from_its_side_is_dimensioned_on_its_silhouettes() {
    let mut h = History::new(Document::new());
    let root = h.document().root();
    let primitive = Primitive::Cylinder { origin: DVec3::new(10.0, 20.0, 0.0), radius: 12.0, height: 200.0 };
    let c =
        h.apply(Operation::AddPrimitive { context: root, primitive, placement: DAffine3::IDENTITY, material: None }).unwrap().created[0];
    let s = sheet(&mut h);
    let view = add(&mut h, s, front()).unwrap();
    let doc = h.document();
    let r = doc.drawing().resolve(view).unwrap();
    let placed = doc.subject_parts(&Subject::Model).into_iter().find(|p| p.path.entity == c).unwrap();
    let shape = doc.part(placed.part).unwrap().shape().clone();
    let f = (0..shape.face_count() as u32).find(|&f| shape.face_turned(f).is_some()).unwrap();
    let lines = shape.face_turned(f).unwrap().silhouettes(r.frame.forward);
    assert_eq!(lines.len(), 2, "{lines:?}");
    let at = (lines[0].0 + lines[0].1) / 2.0;
    let a = doc.anchor(&placed, Entity::Face, f, at).unwrap();
    assert_eq!(a.names.len(), 1, "the face's own name");
    let b = doc.silhouette_across(&Subject::Model, &a, r.frame.forward).unwrap();
    assert!((b.at - at).length() > 23.9, "the other side: {at} {}", b.at);
    let found = doc.find(&Subject::Model, &a).unwrap();
    // Found in the subject's axes: the point picked, placed.
    let (p, q) = found.line(r.frame.forward).unwrap();
    assert!(((p + q) / 2.0).distance(placed.transform.transform_point3(at)) < 1e-6, "{p} {q} {at}");
    assert_eq!(found.line(DVec3::Z), None, "seen end on");
    let kind = DimKind::Linear { a, b, orient: Orient::Aligned, offset: 10.0, across: None, diameter: true };
    let dim = Dimension::new(view, kind);
    let shape = drawing::dims::shape(doc, &r, DVec2::ZERO, &dim);
    assert!(!shape.orphan);
    assert!(shape.value.is_some_and(|v| (v - 24.0).abs() < 1e-6), "{:?}", shape.value);
    assert!(shape.text.starts_with("Ø 24"), "{}", shape.text);
}

/// Two shelves of one part and a side, a view of them all on a sheet.
fn shelves() -> (History, Id, Id, [Id; 3]) {
    let mut h = History::new(Document::new());
    let root = h.document().root();
    let place = |h: &mut History, size: DVec3| {
        let primitive = Primitive::Box { origin: DVec3::ZERO, size };
        h.apply(Operation::AddPrimitive { context: root, primitive, placement: DAffine3::IDENTITY, material: None }).unwrap().created[0]
    };
    let shelf = place(&mut h, DVec3::new(800.0, 300.0, 18.0));
    let side = place(&mut h, DVec3::new(18.0, 300.0, 900.0));
    let up = DAffine3::from_translation(DVec3::Z * 400.0);
    let copy = h.apply(Operation::Duplicate { context: root, entities: vec![shelf], transform: up }).unwrap().created[0];
    let s = sheet(&mut h);
    let view = add(&mut h, s, front()).unwrap();
    (h, s, view, [shelf, copy, side])
}

#[test]
fn a_views_parts_list_goes_with_its_view_and_stands_by_itself() {
    let (mut h, s, view, _) = shelves();
    let at = DVec2::new(20.0, 280.0);
    let table = |view| ElementKind::PartsTable(PartsTable::new(view, at));
    assert!(add(&mut h, s, table(Id(999))).is_err(), "of no view");
    let other = sheet(&mut h);
    assert!(add(&mut h, other, table(view)).is_err(), "a view of another sheet");
    let id = add(&mut h, s, table(view)).unwrap();
    // Copied with its view, it is of the copy.
    let made = h.apply(Operation::MoveElements { elements: vec![id], to: other, offset: DVec2::X * 5.0, copy: true }).unwrap().elements;
    let d = h.document().drawing();
    assert_eq!(made.len(), 2, "its view with it");
    let kinds: Vec<&ElementKind> = made.iter().map(|id| &d.element(*id).unwrap().kind).collect();
    let copy = kinds.iter().find_map(|k| if let ElementKind::PartsTable(t) = k { Some(t) } else { None }).unwrap();
    assert!(copy.view != view && made.contains(&copy.view), "{copy:?}");
    assert!(near(copy.at, at + DVec2::X * 5.0));
    assert_eq!(d.element(id).unwrap().kind.carried_by(), None, "dragging the view leaves it where it is");
    // Deleted with its view; none in a template.
    let plain = h.document().template_of(d.presentations[0].id).unwrap();
    assert!(plain.drawing().presentations[0].sheets.iter().all(|s| s.elements.is_empty()));
    let back = Document::from_json(&h.document().to_json().unwrap()).unwrap();
    assert_eq!(back.drawing(), h.document().drawing(), "kept by the file");
    h.apply(Operation::DeleteElements { elements: vec![view] }).unwrap();
    assert!(h.document().drawing().element(id).is_none());
}

#[test]
fn a_view_counts_its_parts_under_the_whole_models_numbers() {
    let (h, _, _, [shelf, copy, side]) = shelves();
    let doc = h.document();
    let options = cutlist::PartsOptions::default();
    let bounds = |s: &std::sync::Arc<kernel::Solid>| s.vertex_bounds();
    let whole = cutlist::whole(doc, cutlist::rows(doc, bounds), &options);
    let rows = |subject: &Subject| -> Vec<(String, usize, String)> {
        let groups = cutlist::shown(doc, subject, &options, &whole, bounds);
        groups.iter().flat_map(|g| &g.rows).map(|r| (r.name.clone(), r.quantity(), r.number_text())).collect()
    };
    let all = rows(&Subject::Model);
    assert_eq!(all.iter().map(|r| r.1).collect::<Vec<_>>().iter().sum::<usize>(), 3);
    let of = |id: Id| doc.resolve(&EntityPath::root(id)).unwrap().component;
    let number = |id: Id| all.iter().find(|r| r.0 == doc.component(of(id)).unwrap().name).unwrap().2.clone();
    // One shelf and one alone: one placed, the number it has in the model.
    let one = rows(&Subject::Occurrences(vec![EntityPath::root(copy)]));
    assert_eq!(one.iter().map(|r| (r.1, r.2.clone())).collect::<Vec<_>>(), [(1, number(shelf))]);
    let own = rows(&Subject::Component(of(side)));
    assert_eq!(own.iter().map(|r| (r.1, r.2.clone())).collect::<Vec<_>>(), [(1, number(side))]);
    // By itself, a part tells how many the model has.
    let own = rows(&Subject::Component(of(shelf)));
    assert_eq!(own.iter().map(|r| (r.1, r.2.clone())).collect::<Vec<_>>(), [(2, number(shelf))]);
}

#[test]
fn each_part_a_view_shows_has_its_mark() {
    let (mut h, s, view, [shelf, copy, side]) = shelves();
    let id = add(&mut h, s, ElementKind::Marks(Marks::new(view))).unwrap();
    let marks = |h: &History, m: &Marks| {
        let doc = h.document();
        let bounds = |s: &std::sync::Arc<kernel::Solid>| s.vertex_bounds();
        let options = cutlist::PartsOptions::default();
        let whole = cutlist::whole(doc, cutlist::rows(doc, bounds), &options);
        let r = doc.drawing().resolve(view).unwrap();
        let groups = cutlist::shown(doc, r.subject, &options, &whole, bounds);
        let placed = doc.subject_parts(r.subject);
        // The whole seen from the front: 800 by 900, at 1:10.
        let half = DVec2::new(40.0, 45.0);
        let half = half + r.margin;
        let mut out = drawing::marks::marks(
            &r,
            DVec2::new(400.0, 450.0),
            (r.at - half, r.at + half),
            &placed,
            &cutlist::kept(doc, &groups, &m.groups),
            m,
            |p| p.shape.vertex_bounds(),
        );
        m.put(&mut out);
        out
    };
    let m = Marks::new(view);
    let all = marks(&h, &m);
    let of = |id: Id| all.iter().find(|x| x.of == EntityPath::root(id)).unwrap();
    assert_eq!(all.len(), 3, "one an occurrence");
    assert_eq!(of(shelf).text, of(copy).text, "one part, one number");
    assert_ne!(of(shelf).text, of(side).text);
    assert!(near(of(shelf).anchor, DVec2::new(0.0, -44.1)), "the middle of the part, from where the view stands: {:?}", of(shelf));
    assert!(all.iter().all(|x| x.at.x.abs() > 40.0 || x.at.y.abs() > 45.0), "off the view");
    // A margin around what the view shows: they stand out of it, on the same parts.
    let plain = h.document().drawing().view(view).unwrap().clone();
    let framed = |h: &mut History, margin, border| {
        h.apply(Operation::SetElement { element: view, kind: ElementKind::View(View { margin, border, ..plain.clone() }) })
    };
    framed(&mut h, 20.0, Some(0.25)).unwrap();
    let out = marks(&h, &m);
    assert!(out.iter().all(|x| x.at.x.abs() > 60.0 || x.at.y.abs() > 65.0), "off its frame");
    assert!(all.iter().zip(&out).all(|(a, b)| near(a.anchor, b.anchor)));
    for (margin, border) in [(-1.0, Some(0.25)), (2.0, Some(0.0)), (f64::NAN, None)] {
        assert!(framed(&mut h, margin, border).is_err());
    }
    h.apply(Operation::SetElement { element: view, kind: ElementKind::View(plain) }).unwrap();
    assert_eq!(marks(&h, &Marks { one_per_part: true, ..m.clone() }).len(), 2);
    assert_eq!(marks(&h, &Marks { groups: vec![crate::PartsGroup::Bare], ..m.clone() }).len(), 3, "its only group");
    assert!(marks(&h, &Marks { groups: vec![crate::PartsGroup::Bought], ..m.clone() }).is_empty(), "a group it does not show");
    let named = marks(&h, &Marks { named: true, ..m.clone() });
    assert!(named.iter().all(|x| !x.round && x.text.contains(" · ")));
    // One put by hand stays, the others where they were; kept by the file.
    let put = m.with_moved(of(copy), DVec2::new(70.0, 5.0));
    let after = marks(&h, &put);
    for (a, b) in all.iter().zip(&after) {
        assert_eq!(b.at, if a.of == EntityPath::root(copy) { DVec2::new(70.0, 5.0) } else { a.at });
    }
    h.apply(Operation::SetElement { element: id, kind: ElementKind::Marks(put.clone()) }).unwrap();
    let back = Document::from_json(&h.document().to_json().unwrap()).unwrap();
    assert_eq!(back.drawing().element(id).unwrap().kind, ElementKind::Marks(put));
}

#[test]
fn an_exploded_view_moves_its_parts_from_the_middle() {
    let (mut h, s, view, [shelf, copy, side]) = shelves();
    let explode = |h: &mut History, by: DVec3| {
        let ElementKind::View(v) = h.document().drawing().element(view).unwrap().kind.clone() else { panic!() };
        h.apply(Operation::SetElement { element: view, kind: ElementKind::View(View { explode: by, ..v }) })
    };
    let places = |h: &History| {
        let doc = h.document();
        doc.subject_parts(&doc.drawing().resolve(view).unwrap())
    };
    let before = places(&h);
    explode(&mut h, DVec3::ONE).unwrap();
    let after = places(&h);
    let centre = |p: &PlacedPart| {
        let (lo, hi) = p.shape.bounds().unwrap();
        p.transform.transform_point3((lo + hi) / 2.0)
    };
    let all: Vec<_> = before.iter().map(|p| (p, p.shape.bounds().unwrap())).collect();
    let (lo, hi) =
        all.iter().map(|(p, (lo, hi))| kernel::placed_bounds(&p.transform, *lo, *hi)).reduce(|a, b| (a.0.min(b.0), a.1.max(b.1))).unwrap();
    for (a, b) in before.iter().zip(&after) {
        let middle = (lo + hi) / 2.0;
        assert!((centre(b) - middle).distance((centre(a) - middle) * 1.5) < 1e-6, "half as far again from the middle");
    }
    // A projected view takes it; a dimension between two parts is not drawn, on one part it is.
    let right = add(&mut h, s, projected(view, Side::Right)).unwrap();
    assert_eq!(h.document().drawing().resolve(right).unwrap().explode, DVec3::ONE);
    let doc = h.document();
    let anchor = |id: Id, v: u32| {
        let p = before.iter().find(|p| p.path == EntityPath::root(id)).unwrap();
        doc.anchor(p, Entity::Vertex, v, p.shape.vertex_points()[v as usize]).unwrap()
    };
    let r = doc.drawing().resolve(view).unwrap();
    assert!(doc.moved_apart(&r, &anchor(shelf, 0), &anchor(side, 0)) && doc.moved_apart(&r, &anchor(shelf, 0), &anchor(copy, 0)));
    assert!(!doc.moved_apart(&r, &anchor(shelf, 0), &anchor(shelf, 1)));
    assert!(!doc.moved_apart(r.subject, &anchor(shelf, 0), &anchor(side, 0)), "as in the model");
    // Kept by the file, refused out of bounds.
    let back = Document::from_json(&doc.to_json().unwrap()).unwrap();
    assert_eq!(back.drawing().resolve(view).unwrap().explode, DVec3::ONE);
    assert!(explode(&mut h, DVec3::splat(3.5)).is_err() && explode(&mut h, DVec3::new(0.0, f64::NAN, 0.0)).is_err());
    // Along one axis alone.
    explode(&mut h, DVec3::Z * 2.0).unwrap();
    for (a, b) in before.iter().zip(&places(&h)) {
        let by = b.transform.translation - a.transform.translation;
        assert!(by.truncate().length() < 1e-9 && (by.z - (centre(a) - (lo + hi) / 2.0).z).abs() < 1e-6, "{by}");
    }
}

/// A sheet made at once, and a view of a material's group: the parts the list puts there now.
#[test]
fn a_drawn_sheet_shows_a_materials_group_as_it_is_now() {
    let (mut h, _, _, [shelf, copy, side]) = shelves();
    let wood = h
        .apply(Operation::AddMaterial { name: "Wood".into(), color: [200, 160, 100], kind: Some(MaterialKind::Generic), spec: None })
        .unwrap()
        .material
        .unwrap();
    let part = |h: &History, id: Id| h.document().component_at(&[id]).unwrap().0;
    let paint = |h: &mut History, id: Id| {
        let part = part(h, id);
        h.apply(Operation::PaintPart { part, layer: Family::Material, material: Some(wood) }).unwrap();
    };
    paint(&mut h, shelf);
    let rows = cutlist::rows(h.document(), |s| s.bounds().ok());
    let groups = cutlist::whole(h.document(), rows, &Default::default());
    let dim = groups
        .iter()
        .find_map(|g| match g.kind {
            cutlist::GroupKind::Material { material, dim, .. } if material == wood => Some(dim),
            _ => None,
        })
        .unwrap();
    let subject = Subject::from(PartsGroup::Material { material: wood, dim });
    let ElementKind::View(base) = front() else { panic!() };
    let ViewKind::Base { look, scale, at, .. } = base.kind.clone() else { panic!() };
    let view = ElementKind::View(View { kind: ViewKind::Base { subject: subject.clone(), look, scale, at }, ..base });
    let elements = vec![view, ElementKind::Marks(Marks::new(Id(0))), ElementKind::PartsTable(PartsTable::new(Id(0), DVec2::ZERO))];
    let before = h.document().drawing().clone();
    let drawn = |elements: Vec<ElementKind>| crate::DrawnSheet {
        name: Some("Caisson".into()),
        elements: elements.into_iter().map(Into::into).collect(),
    };
    let add = |sheets| Operation::AddDrawnSheets { presentation: None, paper: Paper::DEFAULT, sheets };
    let sheet = h.apply(add(vec![drawn(elements.clone()), drawn(elements)])).unwrap().sheet.unwrap();
    let made = h.document().drawing().elements_in(Container::Sheet(sheet)).unwrap().to_vec();
    assert_eq!(made.iter().filter(|e| e.kind.hung_on() == Some(made[0].id)).count(), 2, "what hangs on the view follows it");
    let own = h.document().drawing().presentation_of(sheet).unwrap();
    assert_eq!(own.sheets[0].name, "Caisson");
    assert!(before.presentation(own.id).is_none() && own.sheets.len() == 2, "in a presentation made for them");
    assert_eq!(own.sheets[0].id, sheet, "the first told");
    let other = own.sheets[1].elements.clone();
    assert!(other[1..].iter().all(|e| e.kind.hung_on() == Some(other[0].id)), "each on its own view");
    assert!(h.apply(add(vec![drawn(vec![ElementKind::Marks(Marks::new(Id(3)))])])).is_err(), "no such view");
    assert!(h.apply(add(Vec::new())).is_err(), "nothing to add");
    let shown = |h: &History| {
        let mut ids: Vec<Id> = h.document().subject_parts(&subject).iter().map(|p| p.path.entity).collect();
        ids.sort();
        assert_eq!(h.document().listed_in(&subject).len(), ids.len());
        ids
    };
    assert_eq!(shown(&h), [shelf, copy]);
    paint(&mut h, side);
    let mut all = [shelf, copy, side];
    all.sort();
    assert_eq!(shown(&h), all, "a part given the material joins it");
    // Crossed with occurrences, and of one component only.
    let of = |component, within: &[Id]| {
        let group = PartsGroup::Material { material: wood, dim };
        let groups = vec![crate::GroupPick { group, component }];
        let subject = Subject::Groups { groups, within: within.iter().map(|i| EntityPath::root(*i)).collect() };
        let mut ids: Vec<Id> = h.document().subject_parts(&subject).iter().map(|p| p.path.entity).collect();
        ids.sort();
        assert_eq!(h.document().listed_in(&subject).len(), ids.len());
        ids
    };
    assert_eq!(of(None, &[copy]), [copy]);
    assert_eq!(of(Some(part(&h, shelf)), &[]), [shelf, copy]);
    assert!(of(Some(part(&h, side)), &[shelf]).is_empty(), "nothing in common");
    assert!(h.document().subject_parts(&Subject::from(PartsGroup::Bare)).is_empty(), "none left without a material");
    let back = Document::from_json(&h.document().to_json().unwrap()).unwrap();
    assert_eq!(back.drawing().resolve(made[0].id).unwrap().subject, &subject);
    h.undo();
    h.undo();
    assert_eq!(h.document().drawing(), &before, "undone at once");
}

/// The overall dimensions of round shapes, square, turned and mirrored: their true size, on the side asked;
/// none of a sphere, whose far points are on no vertex nor circle.
#[test]
fn an_overall_dimension_reaches_the_farthest_points() {
    let corner = |x: f64, y: f64, bulge: f64| kernel::profile::Corner { p: DVec2::new(x, y), bulge, fillet: 0.0, id: 0 };
    let origin = DVec3::ZERO;
    let disc = Primitive::Cylinder { origin, radius: 100.0, height: 18.0 };
    // A board 300 long between two half circles of 50.
    let profile = vec![corner(0.0, 0.0, 0.0), corner(300.0, 0.0, 1.0), corner(300.0, 100.0, 0.0), corner(0.0, 100.0, 1.0)];
    let board = Primitive::Prism { origin, profile, height: 18.0 };
    let ball = Primitive::Sphere { center: origin, radius: 50.0 };
    let turn = 37f64.to_radians();
    let (turned, straight) = (DAffine3::from_rotation_z(turn), DAffine3::IDENTITY);
    let mirror = DAffine3::from_scale(DVec3::new(-1.0, 1.0, 1.0));
    let cases = [
        (disc.clone(), straight, Some([200.0, 200.0])),
        (disc, turned, Some([200.0, 200.0])),
        (board.clone(), straight, Some([400.0, 100.0])),
        (board.clone(), mirror, Some([400.0, 100.0])),
        (board, turned, Some([300.0 * turn.cos() + 100.0, 300.0 * turn.sin() + 100.0])),
        (ball, straight, None),
    ];
    for (primitive, placement, sizes) in cases {
        let mut h = History::new(Document::new());
        let context = h.document().root();
        h.apply(Operation::AddPrimitive { context, primitive, placement, material: None }).unwrap();
        let s = sheet(&mut h);
        let view = add(&mut h, s, base(Look::Standard(Direction::Top))).unwrap();
        let doc = h.document();
        let r = doc.drawing().resolve(view).unwrap();
        let placed = doc.subject_parts(&r);
        let half = DVec2::splat(200.0);
        let made = |side| {
            let bounds = |s: &std::sync::Arc<kernel::Solid>| s.bounds().ok();
            doc.overall_dimension(&r, view, &placed, (-half, half), (side, 8.0), bounds)
        };
        for (k, side) in [Side::Above, Side::Left, Side::Below, Side::Right].into_iter().enumerate() {
            let Some(sizes) = sizes else {
                assert!(made(side).is_none(), "a sphere");
                continue;
            };
            let dim = made(side).unwrap();
            let shape = drawing::dims::shape(doc, &r, DVec2::ZERO, &dim);
            let value = shape.value.unwrap();
            assert!(!shape.orphan && (value - sizes[k % 2]).abs() < 1e-6, "{value} for {}", sizes[k % 2]);
            // Its line 8 mm past the box, 20 mm of paper from where the view stands.
            let off = (shape.grip - r.at).dot(Side::dir(side));
            assert!((off - 28.0).abs() < 1e-6, "{off}");
        }
    }
}

/// A run under a notched board: a fine line from level with its origin up to a vertex, to the near
/// end of an edge, none to a point already level with it.
#[test]
fn a_runs_fine_lines_reach_its_vertices_and_edges() {
    let corner = |x: f64, y: f64| kernel::profile::Corner::new(DVec2::new(x, y));
    // 3000 × 2000, a notch from its top down to 500, between 1000 and 2000.
    let notch = [(2000.0, 2000.0), (2000.0, 500.0), (1000.0, 500.0), (1000.0, 2000.0)];
    let outline = [(0.0, 0.0), (3000.0, 0.0), (3000.0, 2000.0)].into_iter().chain(notch).chain([(0.0, 2000.0)]);
    let profile = outline.map(|(x, y)| corner(x, y)).collect();
    let mut h = History::new(Document::new());
    let context = h.document().root();
    let primitive = Primitive::Prism { origin: DVec3::ZERO, profile, height: 18.0 };
    h.apply(Operation::AddPrimitive { context, primitive, placement: DAffine3::IDENTITY, material: None }).unwrap();
    let s = sheet(&mut h);
    let view = add(&mut h, s, base(Look::Standard(Direction::Top))).unwrap();
    let doc = h.document();
    let r = doc.drawing().resolve(view).unwrap();
    let placed = doc.subject_parts(&r).remove(0);
    let solid = doc.part(placed.part).unwrap().shape().clone();
    let vertex = |x: f64, y: f64| {
        let p = DVec3::new(x, y, 18.0);
        let local = placed.transform.inverse().transform_point3(p);
        let k = solid.vertex_points().iter().position(|q| q.distance(local) < 1e-6).unwrap();
        doc.anchor(&placed, Entity::Vertex, k as u32, local).unwrap()
    };
    let ends = [DVec3::new(2000.0, 500.0, 18.0), DVec3::new(2000.0, 2000.0, 18.0)].map(|p| placed.transform.inverse().transform_point3(p));
    let is_side = |e: &u32| {
        matches!(solid.edge_shape(*e), Some(EdgeShape::Line { a, b })
            if ends.iter().all(|q| a.distance(*q).min(b.distance(*q)) < 1e-6))
    };
    let e = (0..solid.edge_count() as u32).find(is_side).unwrap();
    let side = doc.anchor(&placed, Entity::Edge, e, (ends[0] + ends[1]) / 2.0).unwrap();
    let points = vec![vertex(1000.0, 2000.0), side, vertex(3000.0, 0.0)];
    let kind = DimKind::Run { from: vertex(0.0, 0.0), points, orient: Orient::Horizontal, offset: -20.0, steps: false };
    let shape = drawing::dims::shape(doc, &r, DVec2::ZERO, &Dimension::new(view, kind));
    assert!(!shape.orphan);
    // At a tenth: 1 mm under the origin to 1 mm before the vertex, 200 up, and the edge, 50 up.
    let origin = drawing::dims::Sight::of(&r, DVec2::ZERO).on_sheet(DVec3::new(0.0, 0.0, 18.0));
    let want = [[(100.0, -1.0), (100.0, 199.0)], [(200.0, -1.0), (200.0, 49.0)]];
    assert_eq!(shape.fine.len(), want.len(), "{:?}", shape.fine);
    for (got, want) in shape.fine.iter().zip(want) {
        for (q, (x, y)) in got.iter().zip(want) {
            assert!((*q - origin).distance(DVec2::new(x, y)) < 1e-6, "{got:?} from {origin}, not {want:?}");
        }
    }
}

/// Issue #89: a radius's and a diameter's arrow stay on the arc and along its radius wherever the
/// text is put, the part mirrored too: the text where it is put when its radius meets the arc, on
/// either side of the centre, else on the nearest end's.
#[test]
fn a_radius_arrow_stays_on_its_arc() {
    let corner = |x: f64, y: f64, bulge: f64| kernel::profile::Corner { p: DVec2::new(x, y), bulge, fillet: 0.0, id: 0 };
    // A board 300 × 100, its left end a shallow arc.
    let profile = vec![corner(0.0, 0.0, 0.0), corner(300.0, 0.0, 0.0), corner(300.0, 100.0, 0.0), corner(0.0, 100.0, 0.2)];
    for side in [1.0, -1.0] {
        let mut h = History::new(Document::new());
        let context = h.document().root();
        let primitive = Primitive::Prism { origin: DVec3::ZERO, profile: profile.clone(), height: 18.0 };
        let placement = DAffine3::from_scale(DVec3::new(side, 1.0, 1.0));
        h.apply(Operation::AddPrimitive { context, primitive, placement, material: None }).unwrap();
        let s = sheet(&mut h);
        let view = add(&mut h, s, base(Look::Standard(Direction::Top))).unwrap();
        let doc = h.document();
        let r = doc.drawing().resolve(view).unwrap();
        let placed = doc.subject_parts(&r).remove(0);
        let solid = doc.part(placed.part).unwrap().shape().clone();
        let is_arc = |e: &u32| matches!(solid.edge_shape(*e), Some(EdgeShape::Circle { .. }));
        let e = (0..solid.edge_count() as u32).find(is_arc).unwrap();
        let anchor = doc.anchor(&placed, Entity::Edge, e, solid.edge_shape(e).unwrap().points(2)[1]).unwrap();
        let arc = doc.find_arc(&r, &anchor).unwrap();
        let EdgeShape::Circle { centre, radius, .. } = arc else { panic!("{arc:?}") };
        let sight = drawing::dims::Sight::of(&r, DVec2::ZERO);
        let (c, ends) = (sight.on_sheet(centre), [arc.ends().0, arc.ends().1].map(|p| sight.on_sheet(p)));
        let rim = radius * sight.per_mm(centre);
        for diameter in [false, true] {
            for turn in 0..24 {
                let way = DVec2::from_angle(f64::from(turn) * std::f64::consts::TAU / 24.0);
                for far in [0.5, 1.5] {
                    let at = way * rim * far;
                    let dim = Dimension::new(view, DimKind::Radius { edge: anchor.clone(), diameter, at });
                    let shape = drawing::dims::shape(doc, &r, DVec2::ZERO, &dim);
                    let [text, tip] = shape.lines[0];
                    assert!(!shape.orphan && text == shape.grip);
                    let middle = (sight.on_sheet(arc.points(2)[1]) - c).normalize();
                    let along = (tip - c).normalize();
                    let reach = (ends[0] - c).normalize().dot(middle);
                    assert!((tip.distance(c) - rim).abs() < 1e-6 && along.dot(middle) >= reach - 1e-9, "on the arc");
                    assert!((text - c).perp_dot(along).abs() < 1e-6, "along a radius");
                    let asked = c + at;
                    if way.dot(middle).abs() >= reach {
                        assert!(text.distance(asked) < 1e-6, "where it is put");
                    } else {
                        let off = |q: DVec2| at.perp_dot((q - c).normalize()).abs();
                        assert!((text.distance(asked) - off(ends[0]).min(off(ends[1]))).abs() < 1e-6, "no farther than it must");
                    }
                    // Kept where it is drawn.
                    let kept = drawing::dims::settled(doc, &r, DVec2::ZERO, dim);
                    assert!(matches!(kept.kind, DimKind::Radius { at, .. } if (c + at).distance(text) < 1e-9));
                }
            }
        }
    }
}

/// A board stretched: its overall dimension reads its new length, its ends square or round.
#[test]
fn an_overall_dimension_follows_its_part() {
    for bulge in [0.0, 1.0] {
        let mut h = History::new(Document::new());
        let context = h.document().root();
        let corner = |x: f64, y: f64, bulge: f64| kernel::profile::Corner { p: DVec2::new(x, y), bulge, fillet: 0.0, id: 0 };
        let profile = vec![corner(0.0, 0.0, 0.0), corner(300.0, 0.0, bulge), corner(300.0, 100.0, 0.0), corner(0.0, 100.0, bulge)];
        let primitive = Primitive::Prism { origin: DVec3::ZERO, profile, height: 18.0 };
        let add_board = Operation::AddPrimitive { context, primitive, placement: DAffine3::IDENTITY, material: None };
        let board = h.apply(add_board).unwrap().created[0];
        let s = sheet(&mut h);
        let view = add(&mut h, s, base(Look::Standard(Direction::Top))).unwrap();
        let dim = {
            let doc = h.document();
            let r = doc.drawing().resolve(view).unwrap();
            let half = DVec2::splat(200.0);
            let bounds = |s: &std::sync::Arc<kernel::Solid>| s.bounds().ok();
            doc.overall_dimension(&r, view, &doc.subject_parts(&r), (-half, half), (Side::Above, 8.0), bounds).unwrap()
        };
        let read = |h: &History| {
            let r = h.document().drawing().resolve(view).unwrap();
            let shape = drawing::dims::shape(h.document(), &r, DVec2::ZERO, &dim);
            assert!(!shape.orphan);
            shape.value.unwrap()
        };
        let length = 300.0 + 100.0 * bulge;
        assert!((read(&h) - length).abs() < 1e-6);
        h.apply(Operation::Stretch {
            context: vec![],
            occurrences: vec![board],
            frame: DAffine3::IDENTITY,
            axis: DVec3::X,
            cuts: vec![150.0],
            moves: vec![0.0, 50.0],
            scope: Scope::All,
            cutters: None,
        })
        .unwrap();
        assert!((read(&h) - length - 50.0).abs() < 1e-6, "{}", read(&h));
    }
}

/// What `view` shows: each part's path, sorted.
fn shown_by(h: &History, view: Id) -> Vec<Vec<Id>> {
    let doc = h.document();
    let r = doc.drawing().resolve(view).unwrap();
    let mut out: Vec<Vec<Id>> = doc.subject_parts(&r).iter().map(|p| p.path.chain().collect()).collect();
    out.sort();
    out
}

#[test]
fn a_view_keeps_its_parts_when_they_change_place_in_the_tree() {
    let (mut h, s, whole, [shelf, copy, side]) = shelves();
    let root = h.document().root();
    let only = |h: &mut History, subject: Subject| {
        let ElementKind::View(mut v) = front() else { unreachable!() };
        let ViewKind::Base { subject: of, .. } = &mut v.kind else { unreachable!() };
        *of = subject;
        add(h, s, ElementKind::View(v)).unwrap()
    };
    let one = only(&mut h, Subject::Occurrences(vec![EntityPath::root(shelf)]));
    let within = only(&mut h, Subject::Groups { groups: vec![GroupPick::whole(PartsGroup::Bare)], within: vec![EntityPath::root(shelf)] });
    let kept = |h: &History| match h.document().drawing().resolve(within).unwrap().subject {
        Subject::Groups { within, .. } => within.iter().map(|p| p.chain().collect::<Vec<Id>>()).collect::<Vec<_>>(),
        _ => unreachable!(),
    };
    // A mark put by hand and a dimension on the shelf, in the view of the whole.
    let marks = Marks { moved: vec![MovedMark { of: EntityPath::root(shelf), at: DVec2::X }], ..Marks::new(whole) };
    let marks = add(&mut h, s, ElementKind::Marks(marks)).unwrap();
    let dim = {
        let doc = h.document();
        let placed = doc.placed_parts().into_iter().find(|p| p.path == EntityPath::root(shelf)).unwrap();
        let at = |i: u32| doc.anchor(&placed, Entity::Vertex, i, DVec3::ZERO).unwrap();
        let kind = DimKind::Linear { a: at(0), b: at(1), orient: Orient::Aligned, offset: 5.0, across: None, diameter: false };
        ElementKind::Dimension(Dimension::new(whole, kind))
    };
    let dim = add(&mut h, s, dim).unwrap();
    let follow = |h: &History, path: &[Id]| {
        assert_eq!(shown_by(h, one), vec![path.to_vec()]);
        assert_eq!(kept(h), vec![path.to_vec()]);
        let d = h.document().drawing();
        let ElementKind::Marks(m) = &d.element(marks).unwrap().kind else { unreachable!() };
        assert_eq!(m.moved[0].of.chain().collect::<Vec<Id>>(), path);
        let ElementKind::Dimension(x) = &d.element(dim).unwrap().kind else { unreachable!() };
        let DimKind::Linear { a, b, .. } = &x.kind else { unreachable!() };
        assert!(a.path == path && b.path == path);
        assert!(h.document().find(d.resolve(whole).unwrap().subject, a).is_some());
    };
    follow(&h, &[shelf]);

    // Gathered in a module, that module in another.
    let gather = |h: &mut History, entities: Vec<Id>| h.apply(Operation::Group { context: root, entities, name: None }).unwrap().created[0];
    let inner = gather(&mut h, vec![shelf, copy]);
    follow(&h, &[inner, shelf]);
    let outer = gather(&mut h, vec![inner]);
    follow(&h, &[outer, inner, shelf]);
    // Out to the root, then into the module again.
    let go = |from: Vec<Id>, to: Vec<Id>| Operation::MoveOccurrences { from, occurrences: vec![shelf], to, copy: false };
    h.apply(go(vec![outer, inner], vec![])).unwrap();
    follow(&h, &[shelf]);
    h.apply(go(vec![], vec![outer, inner])).unwrap();
    follow(&h, &[outer, inner, shelf]);
    // A view of a whole module shows what it held once it is ungrouped.
    let module = only(&mut h, Subject::Occurrences(vec![EntityPath::root(outer)]));
    assert_eq!(shown_by(&h, module).len(), 2);
    let freed = h.apply(Operation::Ungroup { context: root, occurrence: outer }).unwrap().created[0];
    follow(&h, &[freed, shelf]);
    assert_eq!(shown_by(&h, module).len(), 2);
    let made = h.apply(Operation::Ungroup { context: root, occurrence: freed }).unwrap().created;
    assert_eq!(shown_by(&h, module).len(), 2, "each on its own: not the other parts");
    let mine = made.iter().find(|id| shown_by(&h, one) == vec![vec![**id]]).copied().unwrap();
    follow(&h, &[mine]);
    assert!(!shown_by(&h, module).contains(&vec![side]));
    // One undo, one step back, the drawing with the model.
    h.undo();
    follow(&h, &[freed, shelf]);
}

#[test]
fn a_distance_from_a_paper_anchor_goes_into_the_paper() {
    let paper = Paper { width: 300.0, height: 200.0 };
    let at = DVec2::new(290.0, 190.0);
    for (a, want) in [
        (PaperAnchor::BottomLeft, DVec2::new(290.0, 190.0)),
        (PaperAnchor::TopRight, DVec2::new(10.0, 10.0)),
        (PaperAnchor::TopLeft, DVec2::new(290.0, 10.0)),
        (PaperAnchor::BottomRight, DVec2::new(10.0, 190.0)),
        (PaperAnchor::Center, DVec2::new(140.0, 90.0)),
        (PaperAnchor::Top, DVec2::new(140.0, 10.0)),
    ] {
        assert_eq!(a.distance_to(paper, at), want, "{a:?}");
    }
}

#[test]
fn an_element_turns_about_its_middle() {
    let mut h = History::new(Document::new());
    let s = sheet(&mut h);
    let id = add(&mut h, s, rect()).unwrap();
    let bounds = (DVec2::ZERO, DVec2::new(10.0, 5.0));
    let el = h.document().drawing().element(id).unwrap().clone();
    let turned = el.turned(std::f64::consts::FRAC_PI_2, bounds);
    h.apply(Operation::TurnElement { element: id, rotation: turned.rotation, kind: turned.kind.clone() }).unwrap();
    let placed = &h.document().drawing().placed(s)[0];
    let ElementKind::Rect { min, max } = placed.element.kind else { panic!() };
    let (lo, hi) = box_through(placed.transform, (min, max));
    assert!(near(lo, DVec2::new(2.5, -2.5)) && near(hi, DVec2::new(7.5, 7.5)), "{lo} {hi}");
    // Its bottom left corner on the paper is another one of it.
    let el = h.document().drawing().element(id).unwrap();
    assert_eq!((el.held_by(), el.held_own()), (PaperAnchor::BottomLeft, PaperAnchor::TopLeft));
    assert!(near(placed.transform.transform_point2(el.held_own().of_box(min, max)), lo));
    // And back.
    let back = el.turned(0.0, (min, max));
    let ElementKind::Rect { min, .. } = back.kind else { panic!() };
    assert!(near(min, DVec2::ZERO) && back.rotation == 0.0);
}

#[test]
fn what_hangs_on_a_view_turns_with_it_and_not_alone() {
    let mut h = History::new(Document::new());
    let s = sheet(&mut h);
    let front = add(&mut h, s, base(Look::Standard(Direction::Front))).unwrap();
    let left = add(&mut h, s, projected(front, Side::Right)).unwrap();
    let kind = |h: &History, id: Id| h.document().drawing().element(id).unwrap().kind.clone();
    let k = kind(&h, front);
    h.apply(Operation::TurnElement { element: front, rotation: 0.5, kind: k }).unwrap();
    let d = h.document().drawing();
    assert_eq!(d.axes_of(left), d.axes_of(front));
    assert!(d.placed(s).iter().all(|p| p.transform == d.axes_of(front)));
    let k = kind(&h, left);
    assert!(h.apply(Operation::TurnElement { element: left, rotation: 0.5, kind: k }).is_err());
    let l = add(&mut h, s, line()).unwrap();
    assert!(h.apply(Operation::TurnElement { element: l, rotation: 0.5, kind: line() }).is_err());
    let r = add(&mut h, s, rect()).unwrap();
    assert!(h.apply(Operation::TurnElement { element: r, rotation: f64::NAN, kind: rect() }).is_err());
}

#[test]
fn a_turned_element_moves_straight_and_keeps_its_turn_in_the_file() {
    let mut h = History::new(Document::new());
    let s = sheet(&mut h);
    let id = add(&mut h, s, rect()).unwrap();
    h.apply(Operation::TurnElement { element: id, rotation: 0.5, kind: rect() }).unwrap();
    h.apply(Operation::SetAnchor { element: id, anchor: Some(PaperAnchor::TopRight) }).unwrap();
    let el = h.document().drawing().element(id).unwrap().clone();
    let at = |el: &Element| {
        let ElementKind::Rect { min, .. } = el.kind else { panic!() };
        el.axes().transform_point2(min)
    };
    let mut other = el.clone();
    other.follow(Paper::A3, Paper::A4);
    let (from, to) = (PaperAnchor::TopRight.on(Paper::A3), PaperAnchor::TopRight.on(Paper::A4));
    assert!(near(at(&other) - at(&el), to - from) && other.rotation == 0.5);
    let json = serde_json::to_value(&el).unwrap();
    assert_eq!(json["rotation"], 0.5);
    assert_eq!(serde_json::from_value::<Element>(json).unwrap(), el);
}
