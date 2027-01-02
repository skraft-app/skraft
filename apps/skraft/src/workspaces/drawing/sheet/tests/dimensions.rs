use super::*;

/// Where view `id` shows the edges of its part that `wanted` takes (the part's shape, an edge,
/// its shape in the part's axes), on the sheet: each one's middle.
fn edges_shown(
    e: &Editor,
    id: Id,
    wanted: impl Fn(&skraft_model::kernel::Solid, u32, &skraft_model::kernel::topo::EdgeShape) -> bool,
) -> Vec<DVec2> {
    let d = e.document().drawing();
    let r = d.resolve(id).unwrap();
    let data = ViewsCache::default().get(e, id, &r);
    let snaps = data.snaps(e, &r);
    let shape = e.document().part(data.placed[0].part).unwrap().shape();
    snaps.edges.iter().filter(|(_, i, s, _, _)| wanted(shape, *i, s)).map(|(_, _, _, _, line)| line[line.len() / 2]).collect()
}

/// The dimension tool `tool` makes on the sheet of view `id`, picked at `p` and placed 10 mm
/// up and right of it, drawn.
fn dimension_made(e: &Editor, id: Id, tool: SheetTool, p: DVec2) -> Option<(Dimension, skraft_model::drawing::dims::DimShape)> {
    let d = e.document().drawing();
    let list: Vec<_> = d.sheets().next()?.elements.iter().filter(|el| el.id == id).cloned().collect();
    let mut views = ViewsCache::default();
    let mut lines = lines::LinesCache::default();
    let (view, anchor, _) = pick_at(e, d, &mut views, &mut lines, &mut false, &list, Projection::default(), tool, p, 1.0, None)?;
    let dim = dimension_of(e, d, &mut views, tool, &[(view, anchor)], None, p + DVec2::splat(10.0), Projection::default())?;
    let shape = dim_shape(e, &dim, Projection::default())?;
    Some((dim, shape))
}

#[test]
fn a_dimension_picks_what_a_rendered_view_hides_only_in_lines() {
    // A slab 100 × 20 × 100 in front of a cube 20 behind it, seen from the front.
    let mut h = skraft_model::History::new(Document::new());
    let root = h.document().root();
    for (origin, size) in [(DVec3::ZERO, DVec3::new(100.0, 20.0, 100.0)), (DVec3::new(30.0, 50.0, 30.0), DVec3::splat(20.0))] {
        let primitive = skraft_model::Primitive::Box { origin, size };
        h.apply(Operation::AddPrimitive { context: root, primitive, placement: DAffine3::IDENTITY, material: None }).unwrap();
    }
    // And a cube turned about y behind it, a corner on the slab's right edge, its edges going
    // left, slanted, behind the slab.
    let primitive = skraft_model::Primitive::Box { origin: DVec3::ZERO, size: DVec3::splat(20.0) };
    let turn = DAffine3::from_rotation_y(5.0 * std::f64::consts::FRAC_PI_4);
    let placement = DAffine3::from_translation(DVec3::new(100.0, 50.0, 50.0)) * turn;
    h.apply(Operation::AddPrimitive { context: root, primitive, placement, material: None }).unwrap();
    // And a block behind it, its top 0.1 under the slab's: its top edge along the slab's.
    let primitive = skraft_model::Primitive::Box { origin: DVec3::new(20.0, 50.0, 79.9), size: DVec3::splat(20.0) };
    h.apply(Operation::AddPrimitive { context: root, primitive, placement: DAffine3::IDENTITY, material: None }).unwrap();
    let hold = skraft_kernel::Held::default();
    let mut e = Editor::new(h.document().clone(), Box::new(hold.clone()));
    hold.settle(|| e.poll());
    let sheet = e.apply(Operation::AddPresentation { name: None, paper: Some(Paper::A3) }).unwrap().unwrap().sheet.unwrap();
    let look = skraft_model::Look::Camera { forward: DVec3::Y, up: DVec3::Z, perspective: None };
    let kind = ViewKind::Base { subject: skraft_model::Subject::Model, look, scale: 1.0, at: DVec2::new(150.0, 150.0) };
    let element = ElementKind::View(View {
        name: "V".into(),
        kind,
        style: ViewStyle::Hybrid,
        crop: None,
        transparent: false,
        tangent_edges: Default::default(),
        centre_lines: false,
        explode: DVec3::ZERO,
        margin: 0.0,
        border: None,
        size: None,
    });
    let id = e.apply(Operation::AddElement { to: Container::Sheet(sheet), anchor: None, element }).unwrap().unwrap().element.unwrap();

    // Where the view shows a point of the model.
    let at = |e: &Editor, w: DVec3| {
        let d = e.document().drawing();
        let r = d.resolve(id).unwrap();
        let data = ViewsCache::default().get(e, id, &r);
        skraft_model::drawing::dims::Sight::of(&r, data.centre().unwrap()).on_sheet(w)
    };
    let (hidden_corner, hidden_edge, seen_corner, on_edge, under_top) = (
        at(&e, DVec3::new(30.0, 50.0, 30.0)),
        at(&e, DVec3::new(40.0, 50.0, 50.0)),
        at(&e, DVec3::new(0.0, 0.0, 100.0)),
        at(&e, DVec3::new(100.0, 50.0, 50.0)),
        at(&e, DVec3::new(30.0, 50.0, 99.9)),
    );
    let hit = |e: &Editor, lines: &mut lines::LinesCache, tool: SheetTool, p: DVec2, waiting: &mut bool| {
        let d = e.document().drawing();
        let list = d.sheets().next().unwrap().elements.clone();
        pick_at(e, d, &mut ViewsCache::default(), lines, waiting, &list, Projection::default(), tool, p, 1.0, None)
    };
    let picks = |e: &Editor, lines: &mut lines::LinesCache, tool: SheetTool, p: DVec2| {
        let mut waiting = false;
        (hit(e, lines, tool, p, &mut waiting).is_some(), waiting)
    };
    // A vertex picked (its mark a point), not an edge (its ends).
    let vertex = |e: &Editor, lines: &mut lines::LinesCache, p: DVec2| {
        hit(e, lines, SheetTool::Linear, p, &mut false).is_some_and(|h| h.2.len() == 1)
    };

    // Hybrid: nothing until its lines come, then only what they show.
    let mut lines = lines::LinesCache::default();
    assert_eq!(picks(&e, &mut lines, SheetTool::Linear, seen_corner), (false, true), "its lines on their way");
    lines.finish();
    assert_eq!(picks(&e, &mut lines, SheetTool::Linear, seen_corner), (true, false));
    assert!(!picks(&e, &mut lines, SheetTool::Linear, hidden_corner).0, "a corner behind the slab");
    assert!(!picks(&e, &mut lines, SheetTool::Angle, hidden_edge).0, "an edge behind the slab");
    assert!(!vertex(&e, &mut lines, on_edge), "a corner behind the slab, on its edge: the edge, not the corner");
    // On the block's top edge, 0.1 under the slab's: the slab's (100 long), not the block's.
    let top = hit(&e, &mut lines, SheetTool::Angle, under_top, &mut false).expect("the slab's top edge");
    assert!((top.2[0].distance(top.2[top.2.len() - 1]) - 100.0).abs() < 1e-6, "{:?}", top.2);

    // Lines: the hidden ones drawn, picked.
    let mut kind = e.document().drawing().element(id).unwrap().kind.clone();
    if let ElementKind::View(v) = &mut kind {
        v.style = ViewStyle::Lines;
    }
    e.apply(Operation::SetElement { element: id, kind }).unwrap();
    let mut lines = lines::LinesCache::default();
    assert_eq!(picks(&e, &mut lines, SheetTool::Linear, hidden_corner), (true, false));
    assert!(picks(&e, &mut lines, SheetTool::Angle, hidden_edge).0);
    assert!(vertex(&e, &mut lines, on_edge));
    let top = hit(&e, &mut lines, SheetTool::Angle, under_top, &mut false).unwrap();
    assert!((top.2[0].distance(top.2[top.2.len() - 1]) - 20.0).abs() < 1e-6, "the block's, nearest: {:?}", top.2);
}

#[test]
fn a_linear_dimension_takes_circles_and_regular_polygons_centres() {
    // A heptagonal prism of radius 50 about the origin, a cylinder of radius 10 at x = 150,
    // seen from the top (issue #60).
    let mut h = skraft_model::History::new(Document::new());
    let root = h.document().root();
    let profile: Vec<skraft_kernel::profile::Corner> = (0..7)
        .map(|i| {
            let a = std::f64::consts::TAU * i as f64 / 7.0;
            skraft_kernel::profile::Corner::new(DVec2::new(a.cos(), a.sin()) * 50.0)
        })
        .collect();
    for primitive in [
        skraft_model::Primitive::Prism { origin: DVec3::ZERO, profile, height: 20.0 },
        skraft_model::Primitive::Cylinder { origin: DVec3::new(150.0, 0.0, 0.0), radius: 10.0, height: 20.0 },
    ] {
        h.apply(Operation::AddPrimitive { context: root, primitive, placement: DAffine3::IDENTITY, material: None }).unwrap();
    }
    let hold = skraft_kernel::Held::default();
    let mut e = Editor::new(h.document().clone(), Box::new(hold.clone()));
    hold.settle(|| e.poll());
    let sheet = e.apply(Operation::AddPresentation { name: None, paper: Some(Paper::A3) }).unwrap().unwrap().sheet.unwrap();
    let look = skraft_model::Look::Camera { forward: -DVec3::Z, up: DVec3::Y, perspective: None };
    let kind = ViewKind::Base { subject: skraft_model::Subject::Model, look, scale: 1.0, at: DVec2::new(200.0, 150.0) };
    let element = ElementKind::View(View {
        name: "V".into(),
        kind,
        style: ViewStyle::Lines,
        crop: None,
        transparent: false,
        tangent_edges: Default::default(),
        centre_lines: false,
        explode: DVec3::ZERO,
        margin: 0.0,
        border: None,
        size: None,
    });
    let id = e.apply(Operation::AddElement { to: Container::Sheet(sheet), anchor: None, element }).unwrap().unwrap().element.unwrap();

    let d = e.document().drawing();
    let r = d.resolve(id).unwrap();
    let mut views = ViewsCache::default();
    let centre = views.get(&e, id, &r).centre().unwrap();
    let at = |w: DVec3| skraft_model::drawing::dims::Sight::of(&r, centre).on_sheet(w);
    let list = d.sheets().next().unwrap().elements.clone();
    let mut lines = lines::LinesCache::default();
    let mut pick = |p: DVec2| {
        let (view, anchor, mark) =
            pick_at(&e, d, &mut views, &mut lines, &mut false, &list, Projection::default(), SheetTool::Linear, p, 1.0, None).unwrap();
        assert_eq!(mark.len(), 1, "a point");
        (view, anchor)
    };
    let (prism, cylinder, corner) =
        (pick(at(DVec3::Z * 20.0)), pick(at(DVec3::new(150.0, 0.0, 20.0))), pick(at(DVec3::new(50.0, 0.0, 20.0))));
    assert_eq!((prism.1.entity, cylinder.1.entity, corner.1.entity), (Entity::Centre, Entity::Centre, Entity::Vertex));
    // Placed above them: horizontal, the centres' distance, then the polygon's radius.
    let made = |picks: &[(Id, skraft_model::Anchor)], above: DVec2| {
        let dim = dimension_of(&e, d, &mut ViewsCache::default(), SheetTool::Linear, picks, None, above, Projection::default()).unwrap();
        dim_shape(&e, &dim, Projection::default()).unwrap()
    };
    for (picks, value) in [([prism.clone(), cylinder], 150.0), ([prism, corner], 50.0)] {
        let s = made(&picks, at(DVec3::new(value / 2.0, 80.0, 20.0)));
        assert!(s.value.is_some_and(|v| (v - value).abs() < 1e-9) && !s.orphan && s.text == format!("{value}"), "{s:?}");
    }
}

#[test]
fn a_rounds_radius_and_a_chamfers_size_are_dimensioned_on_a_turned_part() {
    use skraft_model::kernel::topo::EdgeShape;
    // Looking along the board's length (world y, the board turned): its round's arcs face on.
    let front = (DVec3::Y, DVec3::Z);
    let top = (-DVec3::Z, DVec3::Y);
    let (e, views) = rounded_board_views(&[front, top]);
    // An arc, its normal along x in the part's axes, along y once turned.
    let arcs = edges_shown(&e, views[0], |_, _, s| matches!(s, EdgeShape::Circle { .. }));
    assert!(!arcs.is_empty());
    let (dim, s) = dimension_made(&e, views[0], SheetTool::Radius, arcs[0]).expect("the arc seen face on, through the part's turn");
    assert!(matches!(dim.kind, DimKind::Radius { .. }) && s.value == Some(3.0) && !s.orphan, "{s:?}");

    // Seen from the top: the round's tangent line, its cylinder's radius.
    let lines = edges_shown(&e, views[1], |sh, i, s| matches!(s, EdgeShape::Line { .. }) && sh.edge_cylinder(i).is_some());
    assert!(!lines.is_empty());
    let (_, s) = dimension_made(&e, views[1], SheetTool::Radius, lines[0]).expect("a round's tangent line");
    assert_eq!((s.value, s.text.as_str(), s.orphan), (Some(3.0), "R 3", false));
    let (_, s) = dimension_made(&e, views[1], SheetTool::Diameter, lines[0]).unwrap();
    assert_eq!(s.value, Some(6.0));
    // Its leader: from the text's point down to the edge, its arrow there.
    assert!(s.lines[0][1].distance(lines[0]) < 1e-6 && s.arrows[0][0].distance(lines[0]) < 1e-6, "{s:?}");

    // A chamfer's edge: « 4 × 45° »; the tool takes no other edge.
    let chamfers = edges_shown(&e, views[1], |sh, i, _| sh.edge_chamfer(i).is_some());
    assert!(!chamfers.is_empty());
    let (dim, s) = dimension_made(&e, views[1], SheetTool::Chamfer, chamfers[0]).expect("a chamfer's edge");
    assert!(matches!(dim.kind, DimKind::Chamfer { .. }));
    assert_eq!((s.value, s.text.as_str(), s.orphan), (Some(4.0), "4 × 45°", false));
    assert!(dimension_made(&e, views[1], SheetTool::Chamfer, lines[0]).is_none(), "a round's edge is no chamfer's");
    assert!(dimension_made(&e, views[1], SheetTool::Radius, chamfers[0]).is_none(), "nor a chamfer's a round's");
}

#[test]
fn an_arcs_rise_is_dimensioned_whichever_way_its_chord_goes() {
    use skraft_model::kernel::topo::EdgeShape;
    // The board's round of 3 seen face on, its chord at 45°; the view rolled so that the chord is
    // along the sheet; and an iso view.
    let front = (DVec3::Y, DVec3::Z);
    let rolled = (DVec3::Y, DVec3::new(1.0, 0.0, 1.0).normalize());
    let iso = (DVec3::new(-1.0, 1.0, -1.0).normalize(), DVec3::Z);
    let (e, views) = rounded_board_views(&[front, rolled, iso]);
    let want = 3.0 * (1.0 - std::f64::consts::FRAC_PI_4.cos());
    let d = e.document().drawing();
    for (k, view) in views.iter().enumerate() {
        let arcs = edges_shown(&e, *view, |_, _, s| matches!(s, EdgeShape::Circle { .. }));
        let list: Vec<_> = d.sheets().next().unwrap().elements.iter().filter(|el| el.id == *view).cloned().collect();
        let (mut cache, mut lines) = (ViewsCache::default(), lines::LinesCache::default());
        let proj = Projection::default();
        let (id, anchor, _) =
            pick_at(&e, d, &mut cache, &mut lines, &mut false, &list, proj, SheetTool::Rise, arcs[0], 1.0, None).expect("an arc");
        // Placed on every side: its line under the pointer, its true length.
        for away in [DVec2::new(12.0, 7.0), DVec2::new(-12.0, 7.0), DVec2::new(-12.0, -7.0), DVec2::new(12.0, -7.0)] {
            let p = arcs[0] + away;
            let dim = dimension_of(&e, d, &mut cache, SheetTool::Rise, &[(id, anchor.clone())], None, p, proj).unwrap();
            let s = dim_shape(&e, &dim, proj).unwrap();
            assert!(!s.orphan && s.value.is_some_and(|v| (v - want).abs() < 1e-9), "{k} {s:?}");
            let [from, to] = *s.lines.last().unwrap();
            assert!((p - from).perp_dot((to - from).normalize()).abs() < 1e-6, "{k} {away}: its line through the pointer");
            let DimKind::Rise { orient, .. } = dim.kind else { panic!("{:?}", dim.kind) };
            assert_eq!(orient == Orient::Aligned, k != 1, "{k} {orient:?}");
            // Dragged itself, its line goes as the pointer does along its free axis.
            if k == 1 {
                let moved = ElementKind::Dimension(dim.clone()).dragged(DVec2::splat(4.0));
                let ElementKind::Dimension(moved) = moved else { panic!() };
                let by = dim_shape(&e, &moved, proj).unwrap().grip - s.grip;
                let along = if orient == Orient::Vertical { DVec2::X } else { DVec2::Y };
                assert!(by.distance(along * 4.0) < 1e-6, "{by}");
            }
        }
    }
    // Seen edge on, from the top: nothing to measure; nor a straight edge.
    let (e, views) = rounded_board_views(&[(-DVec3::Z, DVec3::Y)]);
    for p in edges_shown(&e, views[0], |_, _, _| true) {
        assert!(dimension_made(&e, views[0], SheetTool::Rise, p).is_none());
    }
}
