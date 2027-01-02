use super::*;

/// Hidden lines are dashed as ISO 128's dashed line, from the width drawn: 12 widths, a gap of 3.
#[test]
fn hidden_dash_is_iso_from_the_width() {
    let [on, off] = hidden_dash(HIDDEN_MM);
    assert!((on - 2.16).abs() < 1e-9 && (off - 0.54).abs() < 1e-9, "{on} / {off}");
    // On screen, the width capped zoomed in, the dashes stay as fine.
    let (_, capped) = screen_widths(100.0);
    assert_eq!(hidden_dash(capped as f64), [9.0, 2.25]);
}

/// The pattern runs on along a polyline: each segment starts where the one before left it, so
/// that a curve cut into short segments stays dashed.
#[test]
fn hidden_dashes_run_on_along_a_polyline() {
    let poly = [DVec2::ZERO, DVec2::new(1.0, 0.0), DVec2::new(1.0, 2.0), DVec2::new(1.0, 10.0)];
    // 2 points a unit, a period of 5 points: 0, then 2, then 2 + 4 = 6 → 1.
    let phases: Vec<f32> = dash_phases(&poly, 2.0, [4.0, 1.0]).collect();
    assert_eq!(phases, [0.0, 2.0, 1.0]);
}

/// What a press lands on, the sheet drawn at a point per millimetre about the screen's origin.
fn frames_of(e: &Editor, sheet: Id) -> Vec<(Id, egui::Rect)> {
    let ctx = egui::Context::default();
    let mut out = Vec::new();
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
        let painter = ui.ctx().layer_painter(egui::LayerId::background());
        let pv = Paperview::new(egui::Pos2::ZERO, DVec2::ZERO, 1.0);
        let d = e.document().drawing();
        let placed = d.placed(sheet);
        let (mut lines, mut views, mut wanted) = (Default::default(), ViewsCache::default(), Vec::new());
        let level = Level {
            open: &[],
            place: DAffine2::IDENTITY,
            printed: false,
            accent: egui::Color32::BLUE,
            hovered: None,
            tied: &[],
            clear: None,
        };
        out = draw_elements(
            &painter,
            &pv,
            e,
            d,
            sheet,
            &placed,
            level,
            &[],
            &HashMap::new(),
            &mut lines,
            &mut views,
            &mut wanted,
            &mut HashSet::new(),
            None,
        )
        .frames;
    });
    // No renderer to take the font atlas.
    output.textures_delta.clear();
    out
}

#[test]
fn an_occurrence_is_picked_whole_where_it_shows_its_composition() {
    let (mut e, sheet, i) = sheet_with_a_composition();
    // Its origin at (287, 10): the rectangle from (247, 10) to (287, 30), y down on screen,
    // and 3 points on each side for its line's reach.
    let frames = frames_of(&e, sheet);
    assert_eq!(frames.len(), 1, "one box for what it shows");
    assert_eq!(frames[0].0, i);
    let want = egui::Rect::from_min_max(egui::pos2(244.0, -30.0), egui::pos2(290.0, -10.0));
    assert!(frames[0].1.min.distance(want.min) < 1e-3 && frames[0].1.max.distance(want.max) < 1e-3, "{:?}", frames[0].1);
    // Locked: drawn, not picked. Hidden: neither.
    e.apply(Operation::SetElementState { elements: vec![i], hidden: None, locked: Some(true) }).unwrap();
    assert!(frames_of(&e, sheet).is_empty());
    e.apply(Operation::SetElementState { elements: vec![i], hidden: Some(true), locked: Some(false) }).unwrap();
    assert!(frames_of(&e, sheet).is_empty());
}

#[test]
fn a_composition_entered_is_what_a_press_lands_on_in_its_own_axes() {
    let (mut e, sheet, i) = sheet_with_a_composition();
    // Something else on the sheet: faded, out of reach.
    e.apply(Operation::AddElement {
        to: Container::Sheet(sheet),
        anchor: None,
        element: ElementKind::Rect { min: DVec2::ZERO, max: DVec2::ONE },
    })
    .unwrap();
    let d = e.document().drawing();
    let (to, place) = d.opened(sheet, &[i]).unwrap();
    let list = d.elements_in(to).unwrap();
    let ctx = egui::Context::default();
    let mut drawn = Drawn::default();
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
        let painter = ui.ctx().layer_painter(egui::LayerId::background());
        let pv = Paperview::new(egui::Pos2::ZERO, DVec2::ZERO, 1.0);
        let placed = d.placed(sheet);
        let (mut lines, mut views, mut wanted) = (Default::default(), ViewsCache::default(), Vec::new());
        let level = Level { open: &[i], place, printed: false, accent: egui::Color32::BLUE, hovered: None, tied: &[], clear: None };
        drawn = draw_elements(
            &painter,
            &pv,
            &e,
            d,
            sheet,
            &placed,
            level,
            &[],
            &HashMap::new(),
            &mut lines,
            &mut views,
            &mut wanted,
            &mut HashSet::new(),
            None,
        );
    });
    output.textures_delta.clear();
    let ids: Vec<Id> = drawn.frames.iter().map(|(id, _)| *id).collect();
    assert_eq!(ids, list.iter().map(|el| el.id).collect::<Vec<_>>(), "what the composition holds, nothing else");
    assert_eq!(drawn.boxes[&list[0].id], (DVec2::new(-40.0, 0.0), DVec2::new(0.0, 20.0)), "in the composition's axes");
    // Its box a little wider than what it shows.
    assert_eq!(drawn.level_box, Some((DVec2::new(-42.0, -2.0), DVec2::new(2.0, 22.0))));
    // The pointer read in its axes: the paper's (287, 10) is its origin.
    let lv = Paperview::new(egui::Pos2::ZERO, DVec2::ZERO, 1.0).placed(place);
    assert!(lv.to_sheet(egui::pos2(287.0, -10.0)).length() < 1e-3);
}

#[test]
fn what_a_placed_view_draws_turns_with_it() {
    let pv = Paperview::new(egui::pos2(100.0, 100.0), DVec2::ZERO, 2.0);
    assert!(!pv.turned() && pv.angle() == 0.0);
    let turned = pv.placed(DAffine2::from_angle_translation(std::f64::consts::FRAC_PI_2, DVec2::new(10.0, 0.0)));
    assert!(turned.turned());
    assert!((turned.angle() + std::f32::consts::FRAC_PI_2).abs() < 1e-6, "counterclockwise on paper, y down on screen");
    // (1, 0) turned to (0, 1), moved to (10, 1): 20 right of the centre, 2 up.
    assert!(turned.to_screen(DVec2::X).distance(egui::pos2(120.0, 98.0)) < 1e-3);
    // The box's top left corner (0, 1): at (9, 0).
    assert!(turned.quad(DVec2::ZERO, DVec2::new(2.0, 1.0))[0].distance(egui::pos2(118.0, 100.0)) < 1e-3);
    // What it covers on screen, whatever its turn: 2 wide × 4 high… at 2 points a millimetre.
    let r = turned.rect(DVec2::ZERO, DVec2::new(2.0, 1.0));
    assert!((r.size() - egui::vec2(2.0, 4.0)).length() < 1e-3, "{r:?}");
}
