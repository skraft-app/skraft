use super::*;

#[test]
fn a_box_handle_moves_its_sides_and_a_corner_with_shift_keeps_proportions() {
    let (min, max) = (DVec2::new(0.0, 0.0), DVec2::new(40.0, 20.0));
    // The right side's middle: the width alone.
    assert_eq!(resized(min, max, 1, 0, DVec2::new(60.0, 99.0), false), (min, DVec2::new(60.0, 20.0)));
    // Past the opposite side: the box turned over, still min / max.
    assert_eq!(resized(min, max, 1, 0, DVec2::new(-10.0, 0.0), false), (DVec2::new(-10.0, 0.0), DVec2::new(0.0, 20.0)));
    // The top right corner with Shift: twice as wide, so twice as high.
    assert_eq!(resized(min, max, 1, 1, DVec2::new(80.0, 25.0), true), (min, DVec2::new(80.0, 40.0)));
}

#[test]
fn a_circle_takes_its_radius_from_its_handle_or_a_value() {
    let units = skraft_model::Units::default();
    let g = sketch_grip(SheetTool::Circle, DVec2::new(10.0, 10.0), DVec2::new(13.0, 14.0));
    assert_eq!(g.kind, ElementKind::Circle { center: DVec2::new(10.0, 10.0), radius: 5.0 });
    assert_eq!(regrip(&g, DVec2::new(10.0, 18.0), false), ElementKind::Circle { center: DVec2::new(10.0, 10.0), radius: 8.0 });
    assert_eq!(typed_kind(&g, "12", &units).unwrap(), ElementKind::Circle { center: DVec2::new(10.0, 10.0), radius: 12.0 });
    assert!(typed_kind(&g, "0", &units).is_err());
}

#[test]
fn a_value_typed_sizes_a_shape_the_way_it_goes() {
    let units = skraft_model::Units::default();
    // A rectangle going down and left from (10, 10): 100 × 50 that way.
    let g = sketch_grip(SheetTool::Rect, DVec2::new(10.0, 10.0), DVec2::new(0.0, 5.0));
    let kind = typed_kind(&g, "100;50", &units).unwrap();
    assert_eq!(kind, ElementKind::Rect { min: DVec2::new(-90.0, -40.0), max: DVec2::new(10.0, 10.0) });
    // A line: its length along where it goes, or its end relative to its start.
    let g = sketch_grip(SheetTool::Line, DVec2::ZERO, DVec2::new(3.0, 4.0));
    let ElementKind::Line { to, .. } = typed_kind(&g, "100", &units).unwrap() else { panic!() };
    assert!(to.distance(DVec2::new(60.0, 80.0)) < 1e-9);
    let ElementKind::Line { to, .. } = typed_kind(&g, "<30;40>", &units).unwrap() else { panic!() };
    assert!(to.distance(DVec2::new(30.0, 40.0)) < 1e-9);
    // Nonsense is refused.
    assert!(typed_kind(&g, "abc", &units).is_err());
}

#[test]
fn values_are_in_the_documents_unit() {
    let units = skraft_model::Units { length: skraft_model::LengthUnit::Inch, ..Default::default() };
    let g = sketch_grip(SheetTool::Rect, DVec2::ZERO, DVec2::new(10.0, 10.0));
    let ElementKind::Rect { max, .. } = typed_kind(&g, "2;1", &units).unwrap() else { panic!() };
    assert!(max.distance(DVec2::new(50.8, 25.4)) < 1e-9);
    // An explicit unit wins.
    let ElementKind::Rect { max, .. } = typed_kind(&g, "10mm;1", &units).unwrap() else { panic!() };
    assert!(max.distance(DVec2::new(10.0, 25.4)) < 1e-9);
}

#[test]
fn a_side_handle_takes_one_length_from_the_opposite_side() {
    let units = skraft_model::Units::default();
    let kind = ElementKind::Rect { min: DVec2::ZERO, max: DVec2::new(40.0, 20.0) };
    let g = Grip {
        element: Id(1),
        handle: Handle::Side(-1, 0),
        axes: DAffine2::IDENTITY,
        rotation: 0.0,
        start: DVec2::ZERO,
        from: DVec2::ZERO,
        kind,
        lo: DVec2::ZERO,
        hi: DVec2::ONE,
        by: PaperAnchor::BottomLeft,
        line: None,
        mark: None,
    };
    assert_eq!(typed_kind(&g, "100", &units).unwrap(), ElementKind::Rect { min: DVec2::new(-60.0, 0.0), max: DVec2::new(40.0, 20.0) });
}

#[test]
fn scales_are_typed_as_ratios() {
    assert_eq!(parse_scale("1:20"), Some(0.05));
    assert_eq!(parse_scale("2:1"), Some(2.0));
    assert_eq!(parse_scale("1/4"), Some(0.25));
    assert_eq!(parse_scale("0,5"), Some(0.5));
    assert_eq!(parse_scale("0:1"), None);
    assert_eq!(parse_scale("abc"), None);
}

#[test]
fn a_text_grows_from_the_point_it_is_held_by() {
    let e = Editor::new(Document::new(), Box::new(skraft_kernel::Held::default()));
    let ctx = crate::kit::paper::tests::context();
    let bounds_of = |kind| {
        extent_of(
            &ctx,
            &e,
            &mut ViewsCache::default(),
            &skraft_model::Element { id: Id(1), hidden: false, locked: false, anchor: None, rotation: 0.0, kind },
            Projection::FirstAngle,
        )
        .and_then(|x| x.through(DAffine2::IDENTITY))
        .unwrap()
    };
    let at = DVec2::new(200.0, 20.0);
    for by in PaperAnchor::ALL {
        let point = |text: &str| {
            let (lo, hi) = bounds_of(ElementKind::Text { at, text: text.into(), size: 5.0, by });
            (by.of_box(lo, hi), hi.x - lo.x)
        };
        let ((a, short), (b, long)) = (point("Table"), point("Table de la cuisine"));
        assert!(a.distance(at) < 1e-9 && b.distance(at) < 1e-9 && long > 2.0 * short, "{by:?}");
    }
    // Held by another point where it is: nothing moves.
    let text = |by| ElementKind::Text { at, text: "Table".into(), size: 5.0, by };
    let bounds = bounds_of(text(PaperAnchor::BottomLeft));
    let held = text(PaperAnchor::BottomLeft).held_at(PaperAnchor::TopRight, bounds);
    let now = bounds_of(held);
    assert!(now.0.distance(bounds.0) < 1e-9 && now.1.distance(bounds.1) < 1e-9);
}

#[test]
fn a_text_handle_sets_its_height() {
    let kind = ElementKind::Text { at: DVec2::new(10.0, 10.0), text: "T".into(), size: 3.5, by: PaperAnchor::BottomLeft };
    let g = Grip {
        element: Id(1),
        handle: Handle::Size(1, 1),
        axes: DAffine2::IDENTITY,
        rotation: 0.0,
        start: DVec2::ZERO,
        from: DVec2::ZERO,
        kind,
        lo: DVec2::new(10.0, 10.0),
        hi: DVec2::new(20.0, 15.0),
        by: PaperAnchor::BottomLeft,
        line: None,
        mark: None,
    };
    // The box 5 mm high for 3.5: its top at 20, twice as high.
    assert_eq!(
        regrip(&g, DVec2::new(30.0, 20.0), false),
        ElementKind::Text { at: DVec2::new(10.0, 10.0), text: "T".into(), size: 7.0, by: PaperAnchor::BottomLeft }
    );
    // Anchored by its top right, its bottom left taken 5 mm lower: that corner stays.
    let g = Grip { handle: Handle::Size(-1, -1), by: PaperAnchor::TopRight, ..g };
    assert_eq!(
        regrip(&g, DVec2::new(0.0, 5.0), false),
        ElementKind::Text { at: DVec2::new(0.0, 5.0), text: "T".into(), size: 7.0, by: PaperAnchor::BottomLeft }
    );
}

#[test]
fn a_parts_list_grows_from_its_anchor() {
    let t = skraft_model::PartsTable { text: Some(3.0), ..skraft_model::PartsTable::new(Id(9), DVec2::new(100.0, 90.0)) };
    let (lo, hi) = (DVec2::new(100.0, 70.0), DVec2::new(160.0, 90.0));
    for (by, p, at) in [
        (PaperAnchor::TopLeft, DVec2::new(220.0, 0.0), DVec2::new(100.0, 90.0)),
        (PaperAnchor::TopRight, DVec2::new(40.0, 0.0), DVec2::new(40.0, 90.0)),
        (PaperAnchor::BottomRight, DVec2::new(40.0, 0.0), DVec2::new(40.0, 110.0)),
        (PaperAnchor::Top, DVec2::new(190.0, 0.0), DVec2::new(70.0, 90.0)),
    ] {
        let g = Grip {
            element: Id(1),
            handle: Handle::Size(by.inward().x as i8, by.inward().y as i8),
            axes: DAffine2::IDENTITY,
            rotation: 0.0,
            start: DVec2::ZERO,
            from: DVec2::ZERO,
            kind: ElementKind::PartsTable(t.clone()),
            lo,
            hi,
            by,
            line: None,
            mark: None,
        };
        let ElementKind::PartsTable(grown) = regrip(&g, p, false) else { panic!() };
        assert_eq!((grown.at, grown.text), (at, Some(6.0)), "{by:?}");
    }
}
