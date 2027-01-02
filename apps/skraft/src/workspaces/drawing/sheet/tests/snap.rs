use super::*;

#[test]
fn a_point_snaps_on_what_an_occurrence_shows() {
    let (e, sheet, i) = sheet_with_a_composition();
    let d = e.document().drawing();
    let (on, align) = snap_points(&e, d, &mut ViewsCache::default(), sheet, &[], &[]);
    for q in [DVec2::new(247.0, 10.0), DVec2::new(287.0, 30.0), DVec2::new(247.0, 20.0)] {
        assert!(on.iter().any(|p| p.0.distance(q) < 1e-9) && align.iter().any(|p| p.distance(q) < 1e-9), "{q}");
    }
    // The line's middle and the rectangle's sides', snapped on and aligned with.
    for q in [DVec2::new(267.0, 20.0), DVec2::new(267.0, 10.0), DVec2::new(287.0, 20.0)] {
        assert!(on.iter().any(|p| p.0.distance(q) < 1e-9 && p.1 == SnapKind::Midpoint), "{q}");
        assert!(align.iter().any(|p| p.distance(q) < 1e-9), "{q}");
    }
    // Not on the occurrence being dragged.
    assert!(snap_points(&e, d, &mut ViewsCache::default(), sheet, &[], &[i]).0.is_empty());
}

#[test]
fn a_point_snaps_on_the_paper_and_its_border() {
    let mut e = Editor::new(Document::new(), Box::new(NoKernel));
    let sheet = e.apply(Operation::AddSheet { presentation: None, name: None, paper: Paper::A4 }).unwrap().unwrap().sheet.unwrap();
    let s = e.document().drawing().sheet(sheet).unwrap().clone();
    let border = Some(Border { margin: 10.0, width: 0.5 });
    e.apply(Operation::SetSheet { sheet, name: s.name, paper: s.paper, grid: 0.0, border }).unwrap();
    let s = e.document().drawing().sheet(sheet).unwrap();
    let on = paper_points(s, true);
    let align: Vec<DVec2> = on.iter().map(|q| q.0).collect();
    let aim = |p: DVec2| aim_at(&on, &align, p, 2.0, None, 0.0);
    // The paper's centre, a side's middle, a corner; the border's corner and middle.
    let a = aim(DVec2::new(149.0, 104.0));
    assert_eq!((a.at, a.point), (DVec2::new(148.5, 105.0), Some(SnapKind::Center)));
    assert_eq!(aim(DVec2::new(147.0, 209.0)).point, Some(SnapKind::Midpoint));
    assert_eq!(aim(DVec2::new(296.0, 1.0)).at, DVec2::new(297.0, 0.0));
    let a = aim(DVec2::new(11.0, 199.0));
    assert_eq!((a.at, a.point), (DVec2::new(10.0, 200.0), Some(SnapKind::End)));
    assert_eq!(aim(DVec2::new(286.5, 104.0)).at, DVec2::new(287.0, 105.0));
    // Far from them, aligned with the centre: a title centred on the sheet.
    let a = aim(DVec2::new(149.2, 170.0));
    assert_eq!((a.at, a.point), (DVec2::new(148.5, 170.0), None));
    // A box moved takes the corners alone, the centre by its middle (`Moving::centre`).
    let corners = paper_points(s, false);
    assert_eq!(corners.len(), 8);
    assert!(corners.iter().all(|q| q.1 == SnapKind::End));
}

#[test]
fn a_point_snaps_on_a_point_then_aligns_then_takes_the_grid() {
    let corner = DVec2::new(10.0, 10.0);
    let (on, align) = (vec![(corner, SnapKind::End)], vec![corner]);
    // Within reach of the corner: on it.
    let a = aim_at(&on, &align, DVec2::new(11.0, 9.5), 2.0, None, 5.0);
    assert!(a.point == Some(SnapKind::End) && a.at == corner);
    // Far from it but with its x: aligned along y, its y on the grid.
    let a = aim_at(&on, &align, DVec2::new(10.6, 33.0), 2.0, None, 5.0);
    assert_eq!((a.at, a.along_y, a.along_x), (DVec2::new(10.0, 35.0), Some(corner), None));
    // Aligned with where the line started, along x.
    let from = DVec2::new(50.0, 20.0);
    let a = aim_at(&on, &align, DVec2::new(80.3, 21.0), 2.0, Some(from), 0.0);
    assert_eq!((a.at, a.along_x), (DVec2::new(80.3, 20.0), Some(from)));
    // Nothing near, no grid: where the pointer is.
    let p = DVec2::new(73.3, 61.7);
    assert_eq!(aim_at(&on, &align, p, 2.0, None, 0.0).at, p);
}

/// What an upright box held by `by` snaps with.
fn taken((lo, hi): (DVec2, DVec2), by: PaperAnchor) -> ([DVec2; 4], DVec2) {
    (skraft_model::corners_through(DAffine2::IDENTITY, (lo, hi)), by.of_box(lo, hi))
}

#[test]
fn a_box_moved_snaps_on_a_point_then_aligns_then_takes_the_grid() {
    let (lo, hi) = (DVec2::ZERO, DVec2::new(10.0, 20.0));
    let (free, low) = ((true, true), PaperAnchor::BottomLeft);
    let q = DVec2::new(50.0, 50.0);
    // Its top right corner comes on the point.
    let (o, a) = aim_box(&[(q, SnapKind::End)], &[q], None, (lo, hi), taken((lo, hi), low), DVec2::new(39.0, 30.5), 2.0, 5.0, free);
    assert_eq!(a.point, Some(SnapKind::End));
    assert_eq!(o, DVec2::new(40.0, 30.0));
    // Its middle aligned along x, its low side on the grid along y.
    let (o, a) = aim_box(&[], &[q], None, (lo, hi), taken((lo, hi), low), DVec2::new(44.5, 3.2), 2.0, 5.0, free);
    assert_eq!(o, DVec2::new(45.0, 5.0));
    assert_eq!((a.along_y, a.along_x), (Some(q), None));
    // No point, no grid: as the pointer went.
    let free_offset = DVec2::new(3.3, 7.7);
    assert_eq!(aim_box(&[], &[], None, (lo, hi), taken((lo, hi), low), free_offset, 2.0, 0.0, free).0, free_offset);
    // Anchored by its top right corner, that one on the grid.
    let (o, _) = aim_box(
        &[],
        &[],
        None,
        (lo, DVec2::new(11.0, 22.0)),
        taken((lo, DVec2::new(11.0, 22.0)), PaperAnchor::TopRight),
        DVec2::new(3.3, 7.7),
        2.0,
        5.0,
        free,
    );
    assert!(o.distance(DVec2::new(4.0, 8.0)) < 1e-9, "{o}");
    // Along x only: y left alone, and no point can take it.
    let (o, _) =
        aim_box(&[(q, SnapKind::End)], &[q], None, (lo, hi), taken((lo, hi), low), DVec2::new(39.0, 30.5), 2.0, 5.0, (true, false));
    assert_eq!(o, DVec2::new(40.0, 30.5));
}

#[test]
fn a_box_moved_centres_on_the_paper_by_its_middle_only() {
    let (lo, hi) = (DVec2::ZERO, DVec2::new(10.0, 20.0));
    let low = PaperAnchor::BottomLeft;
    let c = Some(DVec2::new(100.0, 100.0));
    // Its middle comes on the centre.
    let (o, a) = aim_box(&[], &[], c, (lo, hi), taken((lo, hi), low), DVec2::new(94.0, 91.0), 2.0, 0.0, (true, true));
    assert_eq!(o, DVec2::new(95.0, 90.0));
    assert_eq!(a.point, Some(SnapKind::Center));
    // Centred along x alone.
    let (o, a) = aim_box(&[], &[], c, (lo, hi), taken((lo, hi), low), DVec2::new(94.0, 40.0), 2.0, 0.0, (true, true));
    assert_eq!(o, DVec2::new(95.0, 40.0));
    assert_eq!((a.along_y, a.along_x), (c, None));
    // Its corner on the centre's line does not snap.
    let free = DVec2::new(99.0, 40.0);
    assert_eq!(aim_box(&[], &[], c, (lo, hi), taken((lo, hi), low), free, 2.0, 0.0, (true, true)).0, free);
}

#[test]
fn a_text_handle_takes_the_grid_by_its_top() {
    let place = DAffine2::from_translation(DVec2::new(0.0, 3.0));
    // On the sheet 21.8 + 3 = 24.8: to 25.
    let q = top_on_grid(DVec2::new(7.0, 21.8), place, 5.0);
    assert!((q.y - 22.0).abs() < 1e-9 && q.x == 7.0);
    let free = DVec2::new(7.0, 21.8);
    assert_eq!(top_on_grid(free, place, 0.0), free);
}

#[test]
fn a_dimension_line_snaps_on_its_neighbours_then_the_grid() {
    // A horizontal dimension's line at y = 20, its offset 5; another's at y = 31.
    let l = DimLine { normal: DVec2::Y, offset: 5.0, others: vec![(DVec2::new(80.0, 31.0), DVec2::X), (DVec2::new(0.0, 26.0), DVec2::Y)] };
    let start = DVec2::new(40.0, 20.0);
    let place = DAffine2::IDENTITY;
    // Within reach of the neighbour's line: on it, across only, marked along x.
    let a = l.aim(start, DVec2::new(47.0, 30.2), place, 2.0, 5.0);
    assert!(a.at.distance(DVec2::new(40.0, 31.0)) < 1e-9);
    assert_eq!(a.along_x, Some(DVec2::new(80.0, 31.0)));
    // A vertical line is no neighbour: the grid's line.
    let a = l.aim(start, DVec2::new(40.0, 26.4), place, 2.0, 5.0);
    assert!(a.at.distance(DVec2::new(40.0, 25.0)) < 1e-9);
    assert_eq!(a.along_x, None);
    // No grid: where the pointer went.
    assert!(l.aim(start, DVec2::new(40.0, 26.4), place, 2.0, 0.0).at.distance(DVec2::new(40.0, 26.4)) < 1e-9);
    // A slanted line: its offset a whole number of steps.
    let n = DVec2::new(1.0, 1.0).normalize();
    let slanted = DimLine { normal: n, offset: 3.0, others: Vec::new() };
    let a = slanted.aim(DVec2::ZERO, n * 5.5, place, 2.0, 5.0);
    assert!(a.at.distance(n * 7.0) < 1e-9);
    // The grip's offset follows it.
    let anchor = || skraft_model::Anchor { path: Vec::new(), part: Id(3), entity: Entity::Vertex, names: Vec::new(), at: DVec3::ZERO };
    let kind = ElementKind::Dimension(Dimension::new(
        Id(1),
        DimKind::Linear { a: anchor(), b: anchor(), orient: Orient::Aligned, offset: 3.0, across: None, diameter: false },
    ));
    let g = Grip {
        element: Id(2),
        handle: Handle::Dim,
        axes: DAffine2::IDENTITY,
        rotation: 0.0,
        start: DVec2::ZERO,
        from: DVec2::ZERO,
        kind,
        lo: DVec2::ZERO,
        hi: DVec2::ZERO,
        by: PaperAnchor::BottomLeft,
        line: Some(slanted),
        mark: None,
    };
    let ElementKind::Dimension(Dimension { kind: DimKind::Linear { offset, .. }, .. }) = regrip(&g, a.at, false) else { panic!() };
    assert!((offset - 10.0).abs() < 1e-9);
}
