//! Blank profiles (docs/tools/prism.md, step 3).

use glam::{DAffine3, DVec3};

use crate::*;

use super::stretch::stretch;
use super::support::*;

fn profile_of(doc: &Document, path: &EntityPath) -> Option<BodyProfile> {
    let p = doc.resolve_part(path).unwrap().1;
    p.profiled().and_then(|b| p.profile_of(b).cloned())
}

#[test]
fn a_turned_body_keeps_its_half_profile() {
    use skraft_kernel::profile::polygon;
    let v = glam::DVec2::new;
    let mut h = History::new(Document::new());
    let root = h.document().root();
    // A leg Ø 40 × 700 lying along X: turned about the body's Z, placed with its Z along X.
    let half = polygon(&[v(0.0, 10.0), v(20.0, 10.0), v(20.0, 710.0), v(0.0, 710.0)]);
    let lying = DAffine3::from_translation(DVec3::new(0.0, 100.0, 50.0)) * DAffine3::from_rotation_y(std::f64::consts::FRAC_PI_2);
    let leg = h
        .apply(Operation::AddPrimitive {
            context: root,
            primitive: Primitive::Revolution { origin: DVec3::ZERO, profile: half },
            placement: lying,
            material: None,
        })
        .unwrap()
        .created[0];
    let path = EntityPath::root(leg);
    // Its profile stands on its lowest height, turned.
    let b = profile_of(h.document(), &path).unwrap();
    assert!(b.is_turned() && b.extrusion().is_none());
    assert_eq!(skraft_kernel::profile::bounds(&b.profile), Some((v(0.0, 0.0), v(20.0, 700.0))));
    let world = |h: &History| {
        let (_, part, t) = h.document().resolve_part(&path).unwrap();
        let (lo, hi) = part.shape().bounds().unwrap();
        let (a, b) = (t.transform_point3(lo), t.transform_point3(hi));
        (a.min(b), a.max(b))
    };
    let (lo, hi) = world(&h);
    assert!((lo - DVec3::new(10.0, 80.0, 30.0)).length() < 1e-6 && (hi - DVec3::new(710.0, 120.0, 70.0)).length() < 1e-6, "{lo} {hi}");

    // Its profile set: thinner; across its axis, refused.
    let body = h.document().resolve_part(&path).unwrap().1.profiled().unwrap().id;
    let set = |profile| Operation::SetProfile {
        target: path.clone(),
        occurrence: body,
        profile: BodyProfile::turned(profile),
        scope: Scope::All,
    };
    h.apply(set(polygon(&[v(0.0, 0.0), v(15.0, 0.0), v(15.0, 700.0), v(0.0, 700.0)]))).unwrap();
    let (lo, hi) = world(&h);
    assert!((lo.y - 85.0).abs() < 1e-6 && (hi.y - 115.0).abs() < 1e-6, "{lo} {hi}");
    assert!(h.apply(set(polygon(&[v(-5.0, 0.0), v(15.0, 0.0), v(15.0, 700.0), v(-5.0, 700.0)]))).is_err());

    // Stretched along its axis (the part's Z, the world's X): the half profile follows, still
    // turned.
    h.apply(stretch(h.document(), &path, DVec3::Z, vec![300.0], vec![0.0, 100.0], Scope::All)).unwrap();
    let b = profile_of(h.document(), &path).unwrap();
    assert!(b.is_turned());
    assert_eq!(skraft_kernel::profile::bounds(&b.profile).unwrap().1, v(15.0, 800.0));
    assert!((world(&h).1.x - 810.0).abs() < 1e-6, "{:?}", world(&h));
    // Across its axis (the part's X), cut through: refused.
    let e = h.apply(stretch(h.document(), &path, DVec3::X, vec![0.0], vec![0.0, 10.0], Scope::All)).unwrap_err();
    assert!(matches!(e, Error::Invalid(Refusal::TurnedAcross)), "{e:?}");

    // Saved and read back.
    let json = h.document().to_json().unwrap();
    assert!(json.contains("\"revolution\":\"whole\""));
    assert_eq!(Document::from_json(&json).unwrap(), *h.document());
}

#[test]
fn a_profile_is_kept_set_and_stretched() {
    use skraft_kernel::profile::{Corner, polygon};
    let mut h = History::new(Document::new());
    let root = h.document().root();
    let board = add(&mut h, Primitive::Box { origin: DVec3::new(100.0, 0.0, 0.0), size: DVec3::new(600.0, 300.0, 18.0) });
    let path = EntityPath::root(board);
    // The box's rectangle, at the part's origin (its lowest corner).
    let b = profile_of(h.document(), &path).unwrap();
    assert_eq!(skraft_kernel::profile::bounds(&b.profile), Some((glam::DVec2::ZERO, glam::DVec2::new(600.0, 300.0))));
    assert_eq!(b.extrusion(), Some((0.0, 18.0)));

    // A copy of it, then the profile set for all: an L, thicker.
    h.apply(Operation::Duplicate { context: root, entities: vec![board], transform: DAffine3::from_translation(DVec3::Y * 500.0) })
        .unwrap();
    let copy = h.document().module(root).unwrap().occurrences().last().unwrap().id;
    let l = polygon(
        &[(0.0, 0.0), (600.0, 0.0), (600.0, 100.0), (100.0, 100.0), (100.0, 300.0), (0.0, 300.0)].map(|(x, y)| glam::DVec2::new(x, y)),
    );
    let body = h.document().resolve_part(&path).unwrap().1.profiled().unwrap().id;
    let set = |profile: Vec<Corner>, height: f64, scope| Operation::SetProfile {
        target: path.clone(),
        occurrence: body,
        profile: BodyProfile::extruded(profile, 0.0, height),
        scope,
    };
    h.apply(set(l.clone(), 19.0, Scope::All)).unwrap();
    let (_, part, _) = h.document().resolve_part(&path).unwrap();
    assert_eq!(part.shape().topology_counts(), (8, 18, 12));
    assert!(close(world_bounds(h.document(), &EntityPath::root(copy)).1, DVec3::new(700.0, 800.0, 19.0)), "the copy follows");

    // Only this one: a separate part; the copy keeps the L.
    let square = polygon(&[(0.0, 0.0), (50.0, 0.0), (50.0, 50.0), (0.0, 50.0)].map(|(x, y)| glam::DVec2::new(x, y)));
    h.apply(set(square, 10.0, Scope::This)).unwrap();
    assert_ne!(occ(h.document(), &path).component, occ(h.document(), &EntityPath::root(copy)).component);
    assert_eq!(profile_of(h.document(), &EntityPath::root(copy)).unwrap().profile.len(), 6);
    assert!(close(world_bounds(h.document(), &path).1, DVec3::new(150.0, 50.0, 10.0)));

    // Refused: crossing itself.
    let bow = polygon(&[(0.0, 0.0), (10.0, 10.0), (10.0, 0.0), (0.0, 10.0)].map(|(x, y)| glam::DVec2::new(x, y)));
    assert!(h.apply(set(bow, 10.0, Scope::All)).is_err());

    // Stretched along X across the L: the corners beyond move, the profile kept.
    let copy_path = EntityPath::root(copy);
    h.apply(stretch(h.document(), &copy_path, DVec3::X, vec![300.0], vec![0.0, 100.0], Scope::All)).unwrap();
    let b = profile_of(h.document(), &copy_path).unwrap();
    assert_eq!(skraft_kernel::profile::bounds(&b.profile).unwrap().1, glam::DVec2::new(700.0, 300.0));

    // A top bent up by 40, stretched along X through its arc: the profile kept, the arc still
    // a circle (docs/decisions/0084-stretch-keeps-profile-arcs-circular.md); built again from it.
    let v = glam::DVec2::new;
    let mut arched = polygon(&[v(0.0, 0.0), v(600.0, 0.0), v(600.0, 100.0), v(0.0, 100.0)]);
    arched[2].bulge = skraft_kernel::profile::bulge_through(v(600.0, 100.0), v(300.0, 140.0), v(0.0, 100.0));
    let body = h.document().resolve_part(&copy_path).unwrap().1.profiled().unwrap().id;
    let profile = BodyProfile::extruded(arched, 0.0, 18.0);
    h.apply(Operation::SetProfile { target: copy_path.clone(), occurrence: body, profile, scope: Scope::All }).unwrap();
    let op = stretch(h.document(), &copy_path, DVec3::X, vec![200.0], vec![0.0, 100.0], Scope::All);
    assert_eq!(h.document().stretch_warnings(&op).profiles_lost, 0);
    h.apply(op).unwrap();
    let b = profile_of(h.document(), &copy_path).unwrap();
    assert_eq!(b.profile[2].p, v(700.0, 100.0));
    assert!((b.profile[2].bulge.abs() * 350.0 - 40.0).abs() < 1e-9, "the sagitta kept");
    assert!((world_bounds(h.document(), &copy_path).1.x - 800.0).abs() < 1e-6, "the solid built again, longer");
    // Through its arc: pushed down, it would flatten past 40; pulled up, its sagitta would reach
    // half its chord of 700 (a half circle) past 310 — the stretch stops at both
    // (docs/decisions/0084-stretch-keeps-profile-arcs-circular.md).
    let unit = stretch(h.document(), &copy_path, DVec3::Y, vec![120.0], vec![0.0, 1.0], Scope::All);
    let r = h.document().profile_range(&unit, (-1000.0, f64::INFINITY));
    assert!((r.range.0 + 40.0).abs() < 1e-2 && (r.range.1 - 310.0).abs() < 1e-2 && r.lost == (1, 1), "{r:?}");
    // Within a range already shorter: as it was.
    let r = h.document().profile_range(&unit, (-10.0, 50.0));
    assert_eq!((r.range, r.lost), ((-10.0, 50.0), (0, 0)));
    // Its top made a half circle, stretched through it: the profile lost, counted before.
    let mut round = polygon(&[v(0.0, 0.0), v(200.0, 0.0), v(200.0, 100.0), v(0.0, 100.0)]);
    round[2].bulge = 1.0;
    let profile = BodyProfile::extruded(round, 0.0, 18.0);
    let body = h.document().resolve_part(&copy_path).unwrap().1.profiled().unwrap().id;
    h.apply(Operation::SetProfile { target: copy_path.clone(), occurrence: body, profile, scope: Scope::All }).unwrap();
    let op = stretch(h.document(), &copy_path, DVec3::X, vec![100.0], vec![0.0, 50.0], Scope::All);
    assert_eq!(h.document().stretch_warnings(&op).profiles_lost, 1);
    h.apply(op).unwrap();
    assert!(profile_of(h.document(), &copy_path).is_none());

    // A free part (a sphere) has no profile to set.
    let a = add(&mut h, Primitive::Sphere { center: DVec3::new(-500.0, 0.0, 0.0), radius: 20.0 });
    let common = EntityPath::root(a);
    assert!(profile_of(h.document(), &common).is_none());
    let any = profile_of(h.document(), &path).unwrap();
    let only = h.document().resolve_part(&common).unwrap().1.children[0].id;
    assert!(h.apply(Operation::SetProfile { target: common, occurrence: only, profile: any, scope: Scope::All }).is_err());
}
