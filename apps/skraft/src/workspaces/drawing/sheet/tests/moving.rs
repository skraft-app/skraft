use super::*;

#[test]
fn a_selection_let_go_over_another_sheet_moves_there() {
    let (mut e, a, title_block) = sheet_with_a_composition();
    let b = e.apply(Operation::AddSheet { presentation: None, name: None, paper: Paper::A3 }).unwrap().unwrap().sheet.unwrap();
    let min = DVec2::new(10.0, 10.0);
    let kind = ElementKind::Rect { min, max: DVec2::new(50.0, 30.0) };
    let rect = e.apply(Operation::AddElement { to: Container::Sheet(a), anchor: None, element: kind }).unwrap().unwrap().element.unwrap();
    let board = Board::of(e.document().drawing());
    let (from, to) = (board.sheet(a).unwrap().origin, board.sheet(b).unwrap().origin);
    let mut st = SheetState { current: Some(a), zoom: 1.0, selected: vec![rect, title_block], ..Default::default() };
    let pan = st.pan;
    drop_on_sheet(&mut e, &mut st, &board, a, b, DVec2::new(5.0, -300.0));
    let d = e.document().drawing();
    assert_eq!((st.current, st.follow, st.pan), (Some(b), Some((b, to)), pan), "active, the camera still");
    assert_eq!(d.container_of(rect), Some(Container::Sheet(b)));
    assert_eq!(st.selected.len(), 2, "what moved picked");
    // Where it was let go on the board.
    let Some(ElementKind::Rect { min: got, .. }) = d.element(rect).map(|el| &el.kind) else { panic!() };
    assert!(got.distance(from + min + DVec2::new(5.0, -300.0) - to) < 1e-9, "{got}");
    // Anchored, it keeps its corner.
    let el = d.element(title_block).unwrap();
    assert_eq!((el.anchor, el.kind.occurrence().unwrap().place.at), (Some(PaperAnchor::BottomRight), DVec2::new(410.0, 10.0)));
    e.undo();
    assert_eq!(e.document().drawing().container_of(rect), Some(Container::Sheet(a)), "one step");
}

#[test]
fn a_projected_view_or_a_dimension_leaves_its_sheet_only_with_its_base() {
    let (mut e, a, title_block) = sheet_with_a_composition();
    let to = Container::Sheet(a);
    let base = View {
        name: "Base".into(),
        kind: ViewKind::Base { subject: Subject::Model, look: Look::Standard(Direction::Front), scale: 1.0, at: DVec2::ZERO },
        style: ViewStyle::Lines,
        crop: None,
        transparent: false,
        tangent_edges: Default::default(),
        centre_lines: false,
        explode: DVec3::ZERO,
        margin: 0.0,
        border: None,
        size: None,
    };
    let base = e.apply(Operation::AddElement { to, anchor: None, element: ElementKind::View(base) }).unwrap().unwrap().element.unwrap();
    let side = View {
        name: "Side".into(),
        kind: ViewKind::Projected { base, side: Side::Right, distance: 100.0 },
        style: ViewStyle::Lines,
        crop: None,
        transparent: false,
        tangent_edges: Default::default(),
        centre_lines: false,
        explode: DVec3::ZERO,
        margin: 0.0,
        border: None,
        size: None,
    };
    let side = e.apply(Operation::AddElement { to, anchor: None, element: ElementKind::View(side) }).unwrap().unwrap().element.unwrap();
    let d = e.document().drawing();
    assert!(!can_leave_sheet(d, &[]));
    assert!(can_leave_sheet(d, &[title_block]));
    assert!(can_leave_sheet(d, &[base]), "with what hangs on it");
    assert!(!can_leave_sheet(d, &[side]), "without its base");
    assert!(!can_leave_sheet(d, &[title_block, side]), "the whole selection stays");
    assert!(can_leave_sheet(d, &[base, side]));
}

#[test]
fn a_sheet_copied_from_the_navigator_becomes_active() {
    let (mut e, sheet, _) = sheet_with_a_composition();
    let o = e.apply(Operation::AddPresentation { name: None, paper: None }).unwrap().unwrap();
    let presentation = o.presentation.unwrap();
    let mut st = SheetState { current: Some(sheet), zoom: 1.0, ..Default::default() };
    run_ask(&egui::Context::default(), &mut e, &mut st, SheetAsk::CopySheet { sheet, presentation, index: 0 }, egui::Pos2::ZERO);
    let d = e.document().drawing();
    let copy = d.presentation(presentation).unwrap().sheets[0].id;
    assert_ne!(copy, sheet);
    assert_eq!(st.current, Some(copy));
}

#[test]
fn a_composition_carried_lands_in_the_level_open_or_right_on_another_sheet() {
    let (mut e, a, i) = sheet_with_a_composition();
    let b = e.apply(Operation::AddSheet { presentation: None, name: None, paper: Paper::A3 }).unwrap().unwrap().sheet.unwrap();
    let d = e.document().drawing();
    let board = Board::of(d);
    let composition = d.element(i).unwrap().kind.occurrence().unwrap().composition;
    let view = Paperview::new(egui::Pos2::ZERO, DVec2::ZERO, 1.0);
    let level = Some((a, Container::Composition(composition), view.at(board.sheet(a).unwrap().origin)));
    let (s, to, _) = carry_target(&board, view, level, a).unwrap();
    assert_eq!((s, to), (a, Container::Composition(composition)), "the level open on the active sheet");
    let (s, to, lv) = carry_target(&board, view, level, b).unwrap();
    assert_eq!((s, to, lv.origin), (b, Container::Sheet(b), board.sheet(b).unwrap().origin), "right on another");
}

#[test]
fn a_box_is_brought_onto_a_smaller_paper() {
    let a4 = Paper::A4;
    let at = |x, y| DVec2::new(x, y);
    assert_eq!(offset_into(at(10.0, 10.0), at(50.0, 50.0), a4), DVec2::ZERO, "on it: left where it is");
    assert_eq!(offset_into(at(300.0, 250.0), at(400.0, 280.0), a4), at(-103.0, -70.0));
    assert_eq!(offset_into(at(-5.0, 10.0), at(20.0, 20.0), a4), at(5.0, 0.0));
    assert_eq!(offset_into(at(0.0, 0.0), at(397.0, 10.0), a4), at(-50.0, 0.0), "too wide: centred");
}

#[test]
fn copying_on_a_sheet_pastes_at_the_pointer_in_the_level_open() {
    let (mut e, sheet, i) = sheet_with_a_composition();
    let mut st = SheetState { current: Some(sheet), zoom: 1.0, ..Default::default() };
    st.selected = vec![i];
    st.frames = vec![(i, egui::Rect::NOTHING)];
    st.boxes.insert(i, (DVec2::new(247.0, 10.0), DVec2::new(287.0, 30.0)));
    let (fragment, bounds) = copy_selected(&e, &st).unwrap();
    // The pointer at the paper's (100, 100), the stage's centre at its origin.
    st.pan = Board::of(e.document().drawing()).sheet(sheet).unwrap().origin;
    st.pointer = Some(egui::pos2(100.0, -100.0));
    run_ask(
        &egui::Context::default(),
        &mut e,
        &mut st,
        SheetAsk::Paste { fragment, bounds, in_place: false, linked: true },
        egui::Pos2::ZERO,
    );
    let d = e.document().drawing();
    assert_eq!(d.sheet(sheet).unwrap().elements.len(), 2);
    let copy = st.selected[0];
    assert_ne!(copy, i);
    let (a, b) = (d.element(i).unwrap().kind.occurrence().unwrap(), d.element(copy).unwrap().kind.occurrence().unwrap());
    assert_eq!(a.composition, b.composition, "the same composition");
    assert!(b.place.at.distance(DVec2::new(120.0, 90.0)) < 1e-9, "its box centred on the pointer");
    select_all(&e, &mut st);
    assert_eq!(st.selected.len(), 2);
}
