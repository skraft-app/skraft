//! What a rectangle dragged takes (SketchUp's): left to right what it encloses entirely, right
//! to left what it touches — the entities of the active context (in an open part, the bodies of
//! its level), its guides, or at any depth (« Parts ») its parts and guides; and a selection
//! toggled by a Shift click or rectangle.
//! Select's, the [`Picker`](super::pick::Picker)'s and Paint's (docs/tools/selection.md).

use glam::{DVec2, DVec3};
use skraft_model::{EntityPath, FastMap, GuidePath, Id};

use crate::camera::Projector;
use crate::segment::meets_rect;
use crate::tools::Cx;

/// `selection` with each of `ids` removed if in it, else added.
pub(in crate::tools) fn toggled(selection: &[Id], ids: &[Id]) -> Vec<Id> {
    let mut sel = selection.to_vec();
    for id in ids {
        match sel.iter().position(|s| s == id) {
            Some(i) => {
                sel.remove(i);
            }
            None => sel.push(*id),
        }
    }
    sel
}

/// The entities of the active context the rectangle `a`–`b` (pixels) takes: those whose every
/// part lies entirely inside it, or with `crossing`, those any part of which it touches. In
/// the order of the scene, then its guides. In an open part, its level's bodies, whatever
/// their sign (docs/model/opening-a-part.md#editing-the-bodies).
pub(in crate::tools) fn marquee_hits(cx: &Cx<'_>, a: DVec2, b: DVec2, crossing: bool) -> Vec<Id> {
    let rect = (a.min(b), a.max(b));
    let proj = cx.camera.projector(cx.size);
    let path = cx.guide_path();
    let guides = guides_in(cx, a, b, crossing, |p| p == path.as_slice()).map(|g| g.id);
    if cx.machinings_shown() {
        let mut out = marquee_bodies(cx, &proj, rect, crossing);
        out.extend(guides);
        return out;
    }
    // Only a part whose box, seen, meets the rectangle can touch it or lie in it.
    let meets = |b: &(DVec3, DVec3)| box_meets(&proj, b, rect);
    // Per entity: are all its parts met inside, does any touch, how many are met?
    let mut met = Vec::new();
    let mut state: FastMap<Id, (bool, bool, usize)> = Default::default();
    for (_, placement, part) in cx.scene.parts_where(meets) {
        let Some(id) = cx.selectable(&placement.entity_path()) else { continue };
        let m = &part.mesh;
        let world = |p: &[f32; 3]| placement.transform.transform_point3(m.origin + DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64));
        let s = state.entry(id).or_insert_with(|| {
            met.push(id);
            (true, false, 0)
        });
        s.2 += 1;
        if crossing {
            if !s.1 && mesh_taken(&proj, m, &world, rect, true) {
                s.1 = true;
            }
        } else if s.0 {
            s.0 = mesh_taken(&proj, m, &world, rect, false);
        }
    }
    // Inside the rectangle: every part of the entity, those not met included. In the scene's
    // order (of each entity's first part).
    let mut taken: Vec<(usize, Id)> = met
        .into_iter()
        .filter_map(|id| {
            let (all, any, n) = state[&id];
            let chain: Vec<Id> = cx.context.iter().copied().chain([id]).collect();
            let (total, first) = cx.scene.parts_under(&chain);
            let ok = if crossing { any } else { all && n == total };
            ok.then_some((first.unwrap_or(usize::MAX), id))
        })
        .collect();
    taken.sort_by_key(|(rank, _)| *rank);
    let mut out: Vec<Id> = taken.into_iter().map(|(_, id)| id).collect();
    out.extend(guides);
    out
}

/// The bodies of the open part's level the rectangle `rect` takes, positive or negative: those
/// lying entirely inside it, or with `crossing`, those it touches, as an occurrence's parts.
fn marquee_bodies(cx: &Cx<'_>, proj: &Projector, rect: (DVec2, DVec2), crossing: bool) -> Vec<Id> {
    let mut order = Vec::new();
    let mut state: FastMap<Id, bool> = Default::default();
    for (id, placement, part) in cx.scene.open_bodies() {
        let m = &part.mesh;
        let world = |p: &[f32; 3]| placement.transform.transform_point3(m.origin + DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64));
        let meets = || part.bounds.is_some_and(|b| box_meets(proj, &crate::scene::transform_bounds(&placement.transform, b), rect));
        let s = state.entry(id).or_insert_with(|| {
            order.push(id);
            !crossing
        });
        // One piece touched takes it crossing; one not inside leaves it in a window.
        if *s != crossing {
            *s = meets() && mesh_taken(proj, m, &world, rect, crossing);
        }
    }
    order.into_iter().filter(|id| state[id]).collect()
}

/// The guides at any depth under the active context the rectangle `a`–`b` (pixels) takes
/// (« Parts », docs/tools/selection.md), by their paths from the root.
pub(in crate::tools) fn marquee_guides(cx: &Cx<'_>, a: DVec2, b: DVec2, crossing: bool) -> Vec<GuidePath> {
    guides_in(cx, a, b, crossing, |p| p.starts_with(cx.context)).map(|g| GuidePath::new(g.path.clone(), g.id)).collect()
}

/// The guides (docs/tools/tape-measure.md) whose path `keep` keeps that the rectangle `a`–`b`
/// takes: those lying entirely inside it, or with `crossing`, those it touches.
fn guides_in<'a>(
    cx: &'a Cx<'_>,
    a: DVec2,
    b: DVec2,
    crossing: bool,
    keep: impl Fn(&[Id]) -> bool + 'a,
) -> impl Iterator<Item = &'a crate::scene::SceneGuide> + 'a {
    let rect = (a.min(b), a.max(b));
    cx.scene.guides().iter().filter(move |g| {
        keep(&g.path) && {
            let (all, any) = crate::guides::in_rect(cx.camera, cx.size, &g.shape, rect);
            if crossing { any } else { all }
        }
    })
}

/// The parts at any depth under the active context the rectangle `a`–`b` (pixels) takes
/// (« Parts », docs/tools/selection.md): those lying entirely inside it, or with `crossing`, those it
/// touches. In the order of the scene.
pub(in crate::tools) fn marquee_parts(cx: &Cx<'_>, a: DVec2, b: DVec2, crossing: bool) -> Vec<EntityPath> {
    let rect = (a.min(b), a.max(b));
    let proj = cx.camera.projector(cx.size);
    let meets = |b: &(DVec3, DVec3)| box_meets(&proj, b, rect);
    let mut out = Vec::new();
    for (_, placement, part) in cx.scene.parts_where(meets) {
        if placement.path.len() <= cx.context.len() || !placement.path.starts_with(cx.context) {
            continue;
        }
        let m = &part.mesh;
        let world = |p: &[f32; 3]| placement.transform.transform_point3(m.origin + DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64));
        if mesh_taken(&proj, m, &world, rect, crossing) {
            out.push(placement.entity_path());
        }
    }
    out
}

/// `selection` with each of `paths` removed if in it, else added.
pub(in crate::tools) fn toggled_paths<T: Clone + PartialEq>(selection: &[T], paths: &[T]) -> Vec<T> {
    let mut sel = selection.to_vec();
    for p in paths {
        match sel.iter().position(|s| s == p) {
            Some(i) => {
                sel.remove(i);
            }
            None => sel.push(p.clone()),
        }
    }
    sel
}

/// The screen rectangle the box `b` (world) covers; none when a corner is behind the eye.
fn screen_box(proj: &Projector, (lo, hi): &(DVec3, DVec3)) -> Option<(DVec2, DVec2)> {
    let mut out: Option<(DVec2, DVec2)> = None;
    for c in skraft_kernel::box_corners(*lo, *hi) {
        let s = proj.project(c)?;
        out = Some(out.map_or((s, s), |(a, b)| (a.min(s), b.max(s))));
    }
    out
}

/// Can the rectangle `rect` meet what lies in the box `b` (world): does the box, seen, meet it?
/// A box partly behind the eye may.
fn box_meets(proj: &Projector, b: &(DVec3, DVec3), rect: (DVec2, DVec2)) -> bool {
    screen_box(proj, b).is_none_or(|(lo, hi)| lo.cmple(rect.1).all() && hi.cmpge(rect.0).all())
}

/// Does the rectangle take the mesh: does it lie entirely inside, or with `crossing`, does the
/// rectangle touch it?
fn mesh_taken(proj: &Projector, m: &skraft_kernel::Mesh, world: &dyn Fn(&[f32; 3]) -> DVec3, rect: (DVec2, DVec2), crossing: bool) -> bool {
    if crossing {
        part_touches(proj, m, world, rect)
    } else {
        !m.positions.is_empty() && m.positions.iter().all(|p| proj.project(world(p)).is_some_and(|q| inside(q, rect)))
    }
}

fn part_touches(proj: &Projector, m: &skraft_kernel::Mesh, world: &dyn Fn(&[f32; 3]) -> DVec3, rect: (DVec2, DVec2)) -> bool {
    let screen: Vec<Option<DVec2>> = m.positions.iter().map(|p| proj.project(world(p))).collect();
    // Triangles; a stand-in (a box outline) has edges only.
    if m.indices.is_empty() {
        let at = |p: &[f32; 3]| proj.project(world(p));
        return m
            .edges
            .iter()
            .any(|e| e.windows(2).any(|w| matches!((at(&w[0]), at(&w[1])), (Some(p), Some(q)) if meets_rect(p, q, rect))));
    }
    let center = (rect.0 + rect.1) * 0.5;
    m.indices.chunks_exact(3).any(|t| {
        let v = |i: u32| screen.get(i as usize).copied().flatten();
        // A triangle partly behind the eye is left out.
        let (Some(p), Some(q), Some(r)) = (v(t[0]), v(t[1]), v(t[2])) else { return false };
        meets_rect(p, q, rect) || meets_rect(q, r, rect) || meets_rect(r, p, rect) || in_triangle(center, p, q, r)
    })
}

fn inside(p: DVec2, (lo, hi): (DVec2, DVec2)) -> bool {
    p.cmpge(lo).all() && p.cmple(hi).all()
}

fn in_triangle(p: DVec2, a: DVec2, b: DVec2, c: DVec2) -> bool {
    let side = |u: DVec2, v: DVec2| (v - u).perp_dot(p - u);
    let (s0, s1, s2) = (side(a, b), side(b, c), side(c, a));
    (s0 >= 0.0 && s1 >= 0.0 && s2 >= 0.0) || (s0 <= 0.0 && s1 <= 0.0 && s2 <= 0.0)
}

#[cfg(test)]
mod tests {
    use glam::{DAffine3, DVec2, DVec3};
    use skraft_model::{Document, Id, Operation, Primitive};

    use super::*;
    use crate::{Editor, StandardView, ViewArea};

    /// What the rectangle takes, testing every part of the scene (the index must agree).
    fn marquee_by_scan(cx: &Cx<'_>, a: DVec2, b: DVec2, crossing: bool) -> Vec<Id> {
        let rect = (a.min(b), a.max(b));
        let proj = cx.camera.projector(cx.size);
        let mut order = Vec::new();
        let mut state: FastMap<Id, (bool, bool)> = Default::default();
        for (placement, part) in cx.scene.parts() {
            let Some(id) = cx.selectable(&placement.entity_path()) else { continue };
            let m = &part.mesh;
            let world = |p: &[f32; 3]| placement.transform.transform_point3(m.origin + DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64));
            let s = state.entry(id).or_insert_with(|| {
                order.push(id);
                (true, false)
            });
            if crossing {
                if !s.1 && mesh_taken(&proj, m, &world, rect, true) {
                    s.1 = true;
                }
            } else if s.0 {
                s.0 = mesh_taken(&proj, m, &world, rect, false);
            }
        }
        order.into_iter().filter(|id| state.get(id).is_some_and(|&(all, any)| if crossing { any } else { all })).collect()
    }

    #[test]
    fn the_rectangle_takes_what_a_scan_takes() {
        // Boxes of several sizes in a grid, a few gathered in a module (copied), one of
        // them holding a module in turn: entities of one part or of several, far apart.
        let mut doc = Document::new();
        let root = doc.root();
        let mut made = Vec::new();
        for i in 0..10 {
            for j in 0..10 {
                let size = DVec3::new(40.0 + (i % 3) as f64 * 20.0, 50.0, 30.0 + (j % 2) as f64 * 40.0);
                let at = DVec3::new(i as f64 * 90.0, j as f64 * 90.0, 0.0);
                let primitive = Primitive::Box { origin: at, size };
                let (d, out) = doc
                    .apply(&Operation::AddPrimitive { context: root, primitive, placement: DAffine3::IDENTITY, material: None })
                    .unwrap();
                doc = d;
                made.push(out.created[0]);
            }
        }
        let (d, inner) = doc.apply(&Operation::Group { context: root, entities: vec![made[0], made[55]], name: None }).unwrap();
        let (d, outer) =
            d.apply(&Operation::Group { context: root, entities: vec![inner.created[0], made[9], made[90]], name: None }).unwrap();
        let outer = outer.created[0];
        doc = d
            .apply(&Operation::Duplicate { context: root, entities: vec![outer], transform: DAffine3::from_translation(DVec3::Z * 150.0) })
            .unwrap()
            .0;
        let mut e = Editor::new(doc, Box::new(skraft_kernel::Inline::default()));
        e.set_viewport_size(DVec2::new(800.0, 600.0));
        let scene = (DVec3::ZERO, DVec3::new(900.0, 900.0, 250.0));
        let mut seed = 7u64;
        let mut next = move || {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (seed >> 33) as f64 / (1u64 << 31) as f64
        };
        let mut taken = 0;
        // At the model's level, then inside the module (its occurrences the entities).
        for (view, parallel, inside) in [
            (StandardView::Iso, false, false),
            (StandardView::Top, true, false),
            (StandardView::Front, false, false),
            (StandardView::Iso, false, true),
        ] {
            if inside {
                e.enter(outer);
                assert_eq!(e.context(), &[outer]);
            }
            e.set_parallel(parallel);
            e.camera.set_standard_view(view, glam::DMat3::IDENTITY, Some(scene), ViewArea::full(e.viewport_size()));
            let cx = e.cx();
            for _ in 0..60 {
                let a = DVec2::new(next() * 800.0, next() * 600.0);
                let b = DVec2::new(next() * 800.0, next() * 600.0);
                for crossing in [false, true] {
                    let found = marquee_hits(&cx, a, b, crossing);
                    assert_eq!(found, marquee_by_scan(&cx, a, b, crossing), "{view:?} {a} {b} {crossing}");
                    taken += found.len();
                }
            }
        }
        assert!(taken > 100, "{taken}");
    }
}
