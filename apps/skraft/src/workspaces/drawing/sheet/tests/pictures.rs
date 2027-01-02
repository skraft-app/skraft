use super::*;

/// The stamp of view `id`'s picture in `style`, at a fixed size: what changes it is the model.
fn picture_stamp(e: &Editor, id: Id, style: ViewStyle) -> u64 {
    let r = e.document().drawing().resolve(id).unwrap();
    let data = ViewsCache::default().get(e, id, &r);
    wanted_picture((id, None), style, false, Default::default(), &r, &data, None, false, egui::vec2(400.0, 300.0), 2.0).unwrap().stamp
}

/// A picture grown by its margin sees as far past its frame: the frame's edge, at the
/// whole picture's edge before, lands `margin` short of it, a line on it drawn whole.
#[test]
fn a_picture_grown_by_its_margin_keeps_its_frame_inside() {
    let camera = (glam::DMat4::IDENTITY, glam::Mat4::IDENTITY);
    let (lo, hi) = (DVec2::ZERO, DVec2::new(100.0, 50.0));
    let (_, proj) = grown(camera, (lo, hi), 1.0);
    // The frame's corner (clip 1, 1 before): 50 mm and 25 mm from the middle, the picture
    // now 51 and 26.
    let corner = proj * glam::Vec4::new(1.0, 1.0, 0.0, 1.0);
    assert!((corner.x - 50.0 / 51.0).abs() < 1e-6 && (corner.y - 25.0 / 26.0).abs() < 1e-6, "{corner}");
    assert_eq!(grown(camera, (lo, hi), 0.0).1, glam::Mat4::IDENTITY, "no margin, as it was");
}

#[test]
fn a_view_picture_is_drawn_again_when_the_model_changes() {
    let mut h = skraft_model::History::new(Document::new());
    let root = h.document().root();
    let material = h
        .apply(Operation::AddMaterial { name: "M".into(), color: [200, 40, 40], kind: Default::default(), spec: None })
        .unwrap()
        .material
        .unwrap();
    let other = h
        .apply(Operation::AddMaterial { name: "O".into(), color: [10, 10, 10], kind: Default::default(), spec: None })
        .unwrap()
        .material
        .unwrap();
    let primitive = skraft_model::Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(1000.0, 500.0, 300.0) };
    let made =
        h.apply(Operation::AddPrimitive { context: root, primitive, placement: DAffine3::IDENTITY, material: Some(material) }).unwrap();
    let occurrence = made.created[0];
    let hold = skraft_kernel::Held::default();
    let mut e = Editor::new(h.document().clone(), Box::new(hold.clone()));
    hold.settle(|| e.poll());
    let sheet = e.apply(Operation::AddPresentation { name: None, paper: Some(Paper::A3) }).unwrap().unwrap().sheet.unwrap();
    let look = skraft_model::Look::Camera { forward: DVec3::Y, up: DVec3::Z, perspective: None };
    let kind = ViewKind::Base { subject: skraft_model::Subject::Model, look, scale: 0.2, at: DVec2::new(200.0, 150.0) };
    let element = ElementKind::View(View {
        name: "V".into(),
        kind,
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
    let id = e.apply(Operation::AddElement { to: Container::Sheet(sheet), anchor: None, element }).unwrap().unwrap().element.unwrap();
    hold.settle(|| e.poll());
    let rendered = picture_stamp(&e, id, ViewStyle::Rendered);
    let lines = picture_stamp(&e, id, ViewStyle::Lines);
    // On a clear ground: another picture.
    let r = e.document().drawing().resolve(id).unwrap();
    let data = ViewsCache::default().get(&e, id, &r);
    let clear =
        wanted_picture((id, None), ViewStyle::Rendered, true, Default::default(), &r, &data, None, false, egui::vec2(400.0, 300.0), 2.0)
            .unwrap();
    assert!(clear.clear);
    assert_ne!(clear.stamp, rendered);

    // Its lines 0.35 and 0.18 mm wide on paper, 200 mm here: at 2 points a millimetre, 0.7
    // and a pixel (0.36 is less) on screen; at 10, capped at 1.5 and 0.75 (within a fifth).
    let width = |points: f32| {
        let lines = Some(Arc::new(skraft_tools::hidden_lines::ViewLines::default()));
        let w = wanted_picture(
            (id, None),
            ViewStyle::Lines,
            false,
            Default::default(),
            &r,
            &data,
            lines,
            false,
            egui::vec2(points, points * 0.3),
            2.0,
        )
        .unwrap();
        let l = w.lines.unwrap();
        // In the picture's points, to the screen's.
        (l.width as f64 * (points as f64 * 2.0) / w.size[0] as f64, l.hidden_width as f64 * (points as f64 * 2.0) / w.size[0] as f64)
    };
    let near = |a: f64, b: f64| (a / b - 1.0).abs() < 0.11;
    let (seen, hidden) = width(400.0);
    assert!(near(seen, 0.7) && near(hidden, 0.5), "{seen} {hidden}");
    let (seen, hidden) = width(2000.0);
    assert!(near(seen, 1.5) && near(hidden, 0.75), "{seen} {hidden}");

    // In visible lines: its lines alone, as in lines, but not its hidden ones.
    let ask = |style| {
        let lines = Some(Arc::new(skraft_tools::hidden_lines::ViewLines::default()));
        wanted_picture((id, None), style, false, Default::default(), &r, &data, lines, false, egui::vec2(400.0, 300.0), 2.0).unwrap()
    };
    let (visible, all) = (ask(ViewStyle::VisibleLines), ask(ViewStyle::Lines));
    assert!(visible.parts.is_empty() && all.parts.is_empty());
    assert!(!visible.lines.unwrap().hidden && all.lines.unwrap().hidden);
    assert_ne!(visible.stamp, all.stamp);
    // Until its lines come, its parts white stand in for them, in the styles of lines alone.
    let without = |style| {
        wanted_picture((id, None), style, false, Default::default(), &r, &data, None, false, egui::vec2(400.0, 300.0), 2.0).unwrap()
    };
    let stand_in = without(ViewStyle::VisibleLines);
    assert!(stand_in.white && stand_in.edges && !stand_in.parts.is_empty() && stand_in.stamp != visible.stamp);
    assert!(!visible.white && !without(ViewStyle::Hybrid).white);
    let visible_lines = picture_stamp(&e, id, ViewStyle::VisibleLines);

    // A material it does not use: nothing to draw again.
    e.apply(Operation::EditMaterial { material: other, name: "O".into(), color: [20, 20, 20] }).unwrap();
    hold.settle(|| e.poll());
    assert_eq!(picture_stamp(&e, id, ViewStyle::Rendered), rendered);

    // The one it uses: its picture, not a picture of lines alone.
    e.apply(Operation::EditMaterial { material, name: "M".into(), color: [40, 200, 40] }).unwrap();
    hold.settle(|| e.poll());
    let recoloured = picture_stamp(&e, id, ViewStyle::Rendered);
    assert_ne!(recoloured, rendered);
    assert_eq!(picture_stamp(&e, id, ViewStyle::Lines), lines);
    assert_eq!(picture_stamp(&e, id, ViewStyle::VisibleLines), visible_lines);

    // Its shape, the part keeping its id and place.
    e.apply(Operation::Stretch {
        context: vec![],
        occurrences: vec![occurrence],
        frame: DAffine3::IDENTITY,
        axis: DVec3::X,
        cuts: vec![500.0],
        moves: vec![0.0, 20.0],
        scope: Default::default(),
        cutters: None,
    })
    .unwrap();
    hold.settle(|| e.poll());
    assert_ne!(picture_stamp(&e, id, ViewStyle::Rendered), recoloured);
    assert_ne!(picture_stamp(&e, id, ViewStyle::Lines), lines, "its frame moved");
}

#[test]
fn a_view_lists_the_texture_images_it_shows() {
    let mut h = skraft_model::History::new(Document::new());
    let root = h.document().root();
    let textured = |h: &mut skraft_model::History, byte: u8| {
        let material = h
            .apply(Operation::AddMaterial {
                name: format!("M{byte}"),
                color: [9, 9, 9],
                kind: Some(skraft_model::MaterialKind::Solid),
                spec: None,
            })
            .unwrap()
            .material
            .unwrap();
        let image = skraft_model::Asset::new([&b"\x89PNG\r\n\x1a\n"[..], &[byte]].concat()).unwrap();
        let texture = skraft_model::Texture { image: image.id(), size: [100.0, 100.0], rotation: 0.0 };
        let id = texture.image.clone();
        h.apply(Operation::SetTexture { material, texture: Some(texture), image: Some(image), color: None }).unwrap();
        (material, id)
    };
    let (shown, image) = textured(&mut h, 1);
    textured(&mut h, 2);
    let primitive = skraft_model::Primitive::Box { origin: DVec3::ZERO, size: DVec3::splat(100.0) };
    h.apply(Operation::AddPrimitive { context: root, primitive, placement: DAffine3::IDENTITY, material: Some(shown) }).unwrap();
    let hold = skraft_kernel::Held::default();
    let mut e = Editor::new(h.document().clone(), Box::new(hold.clone()));
    hold.settle(|| e.poll());
    let placed = e.document().subject_parts(&skraft_model::Subject::Model);
    let parts: Vec<(Id, Vec<Placed>)> = placed.iter().map(|p| (p.part, vec![(p.transform, p.shown())])).collect();
    assert_eq!(&*images_of(&e, &parts), &[image], "the material it shows, not the other");
}

#[test]
fn a_projected_view_is_kept_per_projection_and_a_base_view_once() {
    let id = Id(5);
    let view = |kind| View {
        name: String::new(),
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
    };
    let projected = view(ViewKind::Projected { base: Id(4), side: Side::Left, distance: 10.0 });
    assert_ne!(slot_of(id, &projected, Projection::FirstAngle), slot_of(id, &projected, Projection::ThirdAngle));
    let base = view(ViewKind::Base { subject: Subject::Model, look: Look::Standard(Direction::Front), scale: 1.0, at: DVec2::ZERO });
    assert_eq!(slot_of(id, &base, Projection::FirstAngle), slot_of(id, &base, Projection::ThirdAngle));
}

#[test]
fn pictures_on_screen_over_the_budget_are_drawn_coarser() {
    let asked = vec![[100, 100], [40, 20], [100, 100]];
    assert_eq!(within_budget(asked.clone(), 83_200), asked, "they fit");
    assert_eq!(within_budget(asked.clone(), 60_000), [[100, 100], [40, 20], [50, 50]], "the last of the largest first");
    assert_eq!(within_budget(asked, 30_000), [[50, 50], [40, 20], [50, 50]]);
    assert_eq!(within_budget(vec![[3, 2]], 0), [[1, 1]], "it ends");
}

#[test]
fn pictures_over_the_budget_go_the_least_recently_seen_first() {
    let pictures = [('a', 40, 3), ('b', 40, 1), ('c', 40, 5), ('d', 40, 2)];
    assert!(over_budget(pictures.into_iter(), 5, 160).is_empty(), "they fit");
    assert_eq!(over_budget(pictures.into_iter(), 5, 100), ['b', 'd']);
    // What is on screen stays, however much it takes.
    assert_eq!(over_budget(pictures.map(|(k, b, _)| (k, b, 5)).into_iter(), 5, 10), Vec::<char>::new());
}
