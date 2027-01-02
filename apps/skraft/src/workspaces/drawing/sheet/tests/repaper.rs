use super::*;
use crate::workspaces::drawing::sheet::repaper::set_paper;

/// A3 to A4 and back: a frame and its text together, a view with its projection, the anchored
/// title block by its corner; one step to undo.
#[test]
fn a_sheets_elements_keep_their_place_on_another_paper() {
    let (mut e, sheet, title_block) = sheet_with_a_composition();
    let to = Container::Sheet(sheet);
    let ctx = egui::Context::default();
    let mut add = |element| e.apply(Operation::AddElement { to, anchor: None, element }).unwrap().unwrap().element.unwrap();
    // Flush with the top right corner, its text inside.
    let frame = add(ElementKind::Rect { min: DVec2::new(197.0, 180.0), max: DVec2::new(297.0, 210.0) });
    let text = add(ElementKind::Text { at: DVec2::new(200.0, 190.0), text: "A".into(), size: 5.0, by: PaperAnchor::BottomLeft });
    let circle = add(ElementKind::Circle { center: DVec2::new(148.5, 105.0), radius: 20.0 });
    let before = e.document().drawing().sheet(sheet).unwrap().clone();
    let at = |e: &Editor, id: Id| match &e.document().drawing().element(id).unwrap().kind {
        ElementKind::Rect { max, .. } => *max,
        ElementKind::Text { at, .. } => *at,
        ElementKind::Circle { center, .. } => *center,
        ElementKind::Occurrence(i) => i.place.at,
        _ => panic!(),
    };
    let op = set_paper(&ctx, &e, &before, Paper::A3);
    e.apply(op).unwrap();
    assert!(at(&e, frame).distance(DVec2::new(420.0, 297.0)) < 1e-9, "still in its corner");
    assert!(at(&e, text).distance(DVec2::new(323.0, 277.0)) < 1e-9, "with its frame");
    assert!(at(&e, circle).distance(DVec2::new(210.0, 148.5)) < 1e-9, "still centred");
    assert_eq!(at(&e, title_block), DVec2::new(410.0, 10.0), "by its corner");
    let now = e.document().drawing().sheet(sheet).unwrap().clone();
    let op = set_paper(&ctx, &e, &now, Paper::A4);
    e.apply(op).unwrap();
    assert!(at(&e, text).distance(DVec2::new(200.0, 190.0)) < 1e-9, "back where it was");
    e.undo();
    e.undo();
    assert_eq!(*e.document().drawing().sheet(sheet).unwrap(), before, "a step each");
}

/// A rectangle's anchor holds what is inside it; what is beside goes its own way.
#[test]
fn what_an_anchored_rectangle_holds_goes_with_it() {
    let mut e = Editor::new(Document::new(), Box::new(NoKernel));
    let sheet = e.apply(Operation::AddSheet { presentation: None, name: None, paper: Paper::A4 }).unwrap().unwrap().sheet.unwrap();
    let to = Container::Sheet(sheet);
    let mut add = |element, anchor| e.apply(Operation::AddElement { to, element, anchor }).unwrap().unwrap().element.unwrap();
    let circle = |x: f64, y: f64| ElementKind::Circle { center: DVec2::new(x, y), radius: 5.0 };
    add(ElementKind::Rect { min: DVec2::new(187.0, 160.0), max: DVec2::new(287.0, 200.0) }, Some(PaperAnchor::TopRight));
    let held = add(circle(230.0, 180.0), None);
    let beside = add(circle(148.5, 105.0), None);
    let now = e.document().drawing().sheet(sheet).unwrap().clone();
    let op = set_paper(&egui::Context::default(), &e, &now, Paper::A3);
    e.apply(op).unwrap();
    let at = |id: Id| match e.document().drawing().element(id).unwrap().kind {
        ElementKind::Circle { center, .. } => center,
        _ => panic!(),
    };
    assert!(at(held).distance(DVec2::new(353.0, 267.0)) < 1e-9, "{}", at(held));
    assert!(at(beside).distance(DVec2::new(210.0, 148.5)) < 1e-9);
}

/// A0 to A4 and back: a view in the middle stays there though its parts list is aside and it is
/// larger than the A4, where they overlap; each comes back to its place.
#[test]
fn a_view_in_the_middle_stays_there_on_a_smaller_paper() {
    let mut e = Editor::new(Document::new(), Box::new(NoKernel));
    let sheet = e.apply(Operation::AddSheet { presentation: None, name: None, paper: Paper::A0 }).unwrap().unwrap().sheet.unwrap();
    let to = Container::Sheet(sheet);
    let half = DVec2::new(105.0, 171.0);
    let view = View {
        name: "Vue".into(),
        kind: ViewKind::Base { subject: Subject::Model, look: Look::Standard(Direction::Front), scale: 1.0, at: Paper::A0.size() / 2.0 },
        style: ViewStyle::Lines,
        crop: Some(skraft_model::Crop { lo: -half, hi: half }),
        transparent: false,
        tangent_edges: Default::default(),
        centre_lines: false,
        explode: DVec3::ZERO,
        margin: 2.0,
        border: None,
        size: None,
    };
    let view = e.apply(Operation::AddElement { to, anchor: None, element: ElementKind::View(view) }).unwrap().unwrap().element.unwrap();
    let table = skraft_model::PartsTable::new(view, DVec2::new(941.0, 526.0));
    let table =
        e.apply(Operation::AddElement { to, anchor: None, element: ElementKind::PartsTable(table) }).unwrap().unwrap().element.unwrap();
    let place = |e: &Editor| {
        let d = e.document().drawing();
        let ElementKind::PartsTable(t) = &d.element(table).unwrap().kind else { panic!() };
        (d.resolve(view).unwrap().at, t.at)
    };
    let ctx = egui::Context::default();
    ctx.run_ui(Default::default(), |_| {}).textures_delta.clear();
    for (paper, back) in [(Paper::A4, false), (Paper::A4.oriented(true), false), (Paper::A0, true)] {
        let now = e.document().drawing().sheet(sheet).unwrap().clone();
        let op = set_paper(&ctx, &e, &now, paper);
        e.apply(op).unwrap();
        let (at, table) = place(&e);
        assert!(at.distance(paper.size() / 2.0) < 1e-6, "{at} on {paper:?}");
        assert!(!back || table.distance(DVec2::new(941.0, 526.0)) < 1e-6, "{table}");
    }
}
