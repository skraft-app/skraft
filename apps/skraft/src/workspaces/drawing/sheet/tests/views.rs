use super::*;

/// A free frame stays on the paper as what its view shows changes, what it still shows not
/// moving in it, a bubble put by hand neither; nothing left in sight, the new subject at its
/// middle.
#[test]
fn a_free_frame_stays_as_its_subject_changes() {
    use skraft_model::{Crop, EntityPath, Marks, MovedMark, Subject};
    let mut h = skraft_model::History::new(skraft_model::Document::new());
    let context = h.document().root();
    let [a, b, far] = [0.0, 200.0, 9000.0].map(|x| {
        let primitive = skraft_model::Primitive::Box { origin: DVec3::new(x, 0.0, 0.0), size: DVec3::splat(100.0) };
        let add = Operation::AddPrimitive { context, primitive, placement: DAffine3::IDENTITY, material: None };
        EntityPath::new(vec![], h.apply(add).unwrap().created[0])
    });
    let hold = skraft_kernel::Held::default();
    let mut e = Editor::new(h.document().clone(), Box::new(hold.clone()));
    hold.settle(|| e.poll());
    let sheet = e.apply(Operation::AddPresentation { name: None, paper: Some(Paper::A3) }).unwrap().unwrap().sheet.unwrap();
    let (at, crop) = (DVec2::new(200.0, 150.0), Crop { lo: DVec2::splat(-12.0), hi: DVec2::new(20.0, 15.0) });
    let shows = |paths: &[&EntityPath]| Subject::Occurrences(paths.iter().map(|p| (*p).clone()).collect());
    let look = Look::Standard(Direction::Front);
    let view = View {
        name: "V".into(),
        kind: ViewKind::Base { subject: shows(&[&a]), look, scale: 0.1, at },
        style: ViewStyle::Lines,
        crop: Some(crop),
        transparent: false,
        tangent_edges: Default::default(),
        centre_lines: false,
        explode: DVec3::ZERO,
        margin: 0.0,
        border: None,
        size: None,
    };
    let to = Container::Sheet(sheet);
    let add = |e: &mut Editor, element| e.apply(Operation::AddElement { to, anchor: None, element }).unwrap().unwrap().element.unwrap();
    let id = add(&mut e, ElementKind::View(view));
    let moved = vec![MovedMark { of: a.clone(), at: DVec2::new(3.0, 4.0) }];
    let marks = add(&mut e, ElementKind::Marks(Marks { moved, ..Marks::new(id) }));
    let mut st = SheetState::default();
    st.show_sheet(sheet);
    // Where the frame and part `a`'s middle are on the paper.
    let seen = |e: &Editor| {
        let r = e.document().drawing().resolve(id).unwrap();
        let (lo, hi) = subject_box(e, &r).unwrap();
        let middle = r.frame.project(DVec3::splat(50.0)).truncate();
        (view_frame(e, &r), r.at + (middle - (lo + hi) / 2.0) * r.scale, r.at)
    };
    let before = seen(&e);
    picked(&mut e, &mut st, Purpose::Change(id), shows(&[&a, &b])).unwrap();
    let after = seen(&e);
    let same = |a: DVec2, b: DVec2| (a - b).length() < 1e-6;
    assert!(same(before.0.0, after.0.0) && same(before.0.1, after.0.1), "{before:?} {after:?}");
    assert!(same(before.1, after.1) && !same(before.2, after.2), "{before:?} {after:?}");
    let Some(ElementKind::Marks(m)) = e.document().drawing().element(marks).map(|el| el.kind.clone()) else { panic!() };
    assert!(same(after.2 + m.moved[0].at, before.2 + DVec2::new(3.0, 4.0)));
    // Far away: at the frame's middle.
    picked(&mut e, &mut st, Purpose::Change(id), shows(&[&far])).unwrap();
    let last = seen(&e);
    assert!(same(last.0.0, before.0.0) && same(last.0.1, before.0.1) && same(last.2, (before.0.0 + before.0.1) / 2.0));
}
