use super::*;

#[test]
fn levels_are_entered_and_left_nothing_picked() {
    let (e, sheet, i) = sheet_with_a_composition();
    let d = e.document().drawing();
    let mut st = SheetState { current: Some(sheet), ..Default::default() };
    assert_eq!(st.container(d), Some(Container::Sheet(sheet)));
    st.selected = vec![i];
    edit_selected(&e, &mut st).unwrap();
    let composition = d.element(i).unwrap().kind.occurrence().unwrap().composition;
    assert_eq!((st.container(d), st.selected.len()), (Some(Container::Composition(composition)), 0));
    st.leave();
    assert_eq!((st.container(d), st.selected.as_slice()), (Some(Container::Sheet(sheet)), &[][..]));
}

#[test]
fn a_definition_placed_on_another_sheet_takes_its_corner() {
    let (mut e, _, i) = sheet_with_a_composition();
    let composition = e.document().drawing().element(i).unwrap().kind.occurrence().unwrap().composition;
    let other = e.apply(Operation::AddSheet { presentation: None, name: None, paper: Paper::A3 }).unwrap().unwrap().sheet.unwrap();
    let mut st = SheetState { current: Some(other), ..Default::default() };
    place_composition(&mut e, &mut st, composition);
    let d = e.document().drawing();
    let placed = st.selected[0];
    let el = d.element(placed).unwrap();
    assert_eq!((el.anchor, el.kind.occurrence().unwrap().place.at), (Some(PaperAnchor::BottomRight), DVec2::new(410.0, 10.0)));
    assert_eq!(d.container_of(placed), Some(Container::Sheet(other)));
    // Again on the same sheet: a little aside.
    place_composition(&mut e, &mut st, composition);
    let p = e.document().drawing().element(st.selected[0]).unwrap().kind.occurrence().unwrap().place;
    assert_eq!(p.at, DVec2::new(420.0, 0.0));
}

#[test]
fn the_board_comes_back_from_what_a_file_keeps() {
    let (e, sheet, _) = sheet_with_a_composition();
    let d = e.document().drawing();
    assert_eq!(SheetState::default().seen(), None, "never shown: nothing to keep");
    let seen =
        SeenBoard { sheet: Some(sheet), presentation: d.presentation_of(sheet).map(|p| p.id), pan: DVec2::new(12.0, -3.0), zoom: 2.5 };
    let mut st = SheetState::default();
    st.restore(d, &seen);
    assert_eq!(st.seen(), Some(seen));
    // Kept as it is: the first frame does not bring the sheet back on screen.
    follow_active(&mut st, &Board::of(d), Some(sheet));
    assert_eq!((st.framing, st.pan), (None, seen.pan));

    let mut gone = SheetState::default();
    gone.restore(d, &SeenBoard { sheet: Some(Id(999_999)), presentation: Some(Id(999_998)), ..seen });
    assert_eq!((gone.current, gone.presentation), (None, None));
    let mut bad = SheetState::default();
    bad.restore(d, &SeenBoard { zoom: f64::NAN, ..seen });
    assert_eq!(bad.seen(), None, "left to be framed");
}

/// A real click at `at` at time `t` (seconds), through egui: was it taken from the tools?
fn click_on_stage(ctx: &egui::Context, st: &mut SheetState, board: &Board, d: &Drawing, at: egui::Pos2, t: f64) -> bool {
    let stage = egui::Rect::from_center_size(egui::pos2(500.0, 500.0), egui::Vec2::splat(1000.0));
    let press =
        |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
    let mut taken = false;
    for (k, event) in [egui::Event::PointerMoved(at), press(true), press(false)].into_iter().enumerate() {
        let raw = egui::RawInput { time: Some(t + k as f64 * 0.01), events: vec![event], ..Default::default() };
        let mut output = ctx.run_ui(raw, |ui| {
            let r = ui.interact(stage, egui::Id::unique("stage"), egui::Sense::click_and_drag());
            let active = st.shown(d).map(|s| s.id);
            taken |= activate(&r, st, board, stage.center(), active);
        });
        output.textures_delta.clear();
    }
    taken
}

#[test]
fn a_click_makes_another_sheet_active_and_a_double_click_frames_it() {
    let (mut e, a, _) = sheet_with_a_composition();
    let b = e.apply(Operation::AddSheet { presentation: None, name: None, paper: Paper::A3 }).unwrap().unwrap().sheet.unwrap();
    let d = e.document().drawing();
    let board = Board::of(d);
    let (lo, hi) = board.bounds().unwrap();
    let mut st = SheetState { current: Some(a), zoom: 1.0, pan: (lo + hi) / 2.0, ..Default::default() };
    let view = Paperview::new(egui::pos2(500.0, 500.0), st.pan, 1.0);
    let middle = |id: Id| {
        let s = board.sheet(id).unwrap();
        view.at(s.origin).to_screen(s.size / 2.0)
    };
    let ctx = egui::Context::default();
    let mut output = ctx.run_ui(egui::RawInput::default(), |_| {});
    output.textures_delta.clear();
    let pan = st.pan;
    // A click: active, the camera still, nothing for the tools.
    assert!(click_on_stage(&ctx, &mut st, &board, d, middle(b), 1.0));
    assert_eq!((st.current, st.framing, st.pan), (Some(b), None, pan));
    // The second of a double click frames it, and is not the tools' either.
    assert!(click_on_stage(&ctx, &mut st, &board, d, middle(b), 1.1));
    assert_eq!(st.framing, Some(Framing::Sheet(b)));
    st.framing = None;
    // Later, a click on the active sheet is the tools'.
    assert!(!click_on_stage(&ctx, &mut st, &board, d, middle(b), 3.0));
    assert_eq!((st.current, st.framing), (Some(b), None));
    // While a tool is under way its clicks are its own.
    st.sketch = Some(DVec2::ZERO);
    assert!(!click_on_stage(&ctx, &mut st, &board, d, middle(a), 5.0));
    assert_eq!(st.current, Some(b));
    st.sketch = None;
    // What the active sheet shows past its paper is picked before the sheet under it.
    st.frames = vec![(Id(99), egui::Rect::from_center_size(middle(a), egui::Vec2::splat(20.0)))];
    assert!(!click_on_stage(&ctx, &mut st, &board, d, middle(a), 7.0));
    assert_eq!(st.current, Some(b));
}

#[test]
fn the_camera_follows_the_active_sheet_and_reveals_a_new_one() {
    let (mut e, a, _) = sheet_with_a_composition();
    let b = e.apply(Operation::AddSheet { presentation: None, name: None, paper: Paper::A3 }).unwrap().unwrap().sheet.unwrap();
    let board = Board::of(e.document().drawing());
    let at = board.sheet(b).unwrap().origin;
    let mut st = SheetState { current: Some(b), zoom: 1.0, follow: Some((b, at + DVec2::new(0.0, 100.0))), ..Default::default() };
    follow_active(&mut st, &board, Some(b));
    assert_eq!((st.pan, st.framing), (DVec2::new(0.0, -100.0), None), "moved with it");
    // Another one active, not by a click on it: brought on screen if it is not.
    follow_active(&mut st, &board, Some(a));
    assert_eq!(st.framing, Some(Framing::Reveal(a)));
}
