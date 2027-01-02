//! The two skins of a bent sheet, read on its mesh (docs/render/look.md#cores).

use std::collections::{BTreeMap, BTreeSet, HashMap};

use glam::DVec3;

use crate::{Mesh, TriangleRay, ray_box_entry};

/// The least share of a solid's faces that a curved face is, for a sheet to be bent there: under
/// it (a board's holes), the work is spared.
const CURVED_SHARE: f64 = 0.05;
/// The least share of a bent sheet's faces its skins are: under it, a strip cut out along a curve
/// as well as a bent one.
const SKINS_SHARE: f64 = 0.75;
/// How many places of a face its thickness is read at.
const SAMPLES: usize = 8;

/// A face as the search reads it.
#[derive(Default)]
struct FaceOf {
    triangles: Vec<usize>,
    area: f64,
    lo: DVec3,
    hi: DVec3,
    curved: bool,
}

/// A bent sheet's two skins.
pub(crate) struct Skins {
    /// Its faces that are skins, and on which of the two sides: true, the largest face's.
    pub side: BTreeMap<u32, bool>,
    /// About how far apart they are.
    pub thickness: f64,
}

impl Mesh {
    /// The faces (by their index in the record) that are the two skins of a bent sheet: at one
    /// thickness from each other everywhere, the other faces being its cuts. None when it is no
    /// bent sheet: flat, solid, or a tube's core.
    ///
    /// From the largest face, a face is a skin when it is at that thickness and faces a skin, or
    /// goes on smoothly from one: a groove's wall as far from the edge as the sheet is thick is
    /// none.
    pub fn bent_skins(&self) -> Option<BTreeSet<u32>> {
        self.skins().map(|s| s.side.into_keys().collect())
    }

    /// [`Mesh::bent_skins`], each with its side.
    pub(crate) fn skins(&self) -> Option<Skins> {
        let faces = self.faces_read();
        let all: f64 = faces.values().map(|f| f.area).sum();
        let bends: Vec<u32> = faces.iter().filter(|(_, f)| f.curved && f.area > CURVED_SHARE * all).map(|(f, _)| *f).collect();
        if bends.is_empty() {
            return None;
        }
        let first = *faces.iter().max_by(|a, b| a.1.area.total_cmp(&b.1.area))?.0;
        let thickness = self.thickness_of(&faces, first, None)?.0;
        // A flat sheet of a curved outline ends here, before its other faces are read.
        if !bends.iter().any(|&f| self.thickness_of(&faces, f, Some(thickness)).is_some()) {
            return None;
        }
        // Each face at that thickness, and the one it has across.
        let across: BTreeMap<u32, u32> =
            faces.keys().filter_map(|&f| Some((f, self.thickness_of(&faces, f, Some(thickness))?.1))).collect();
        let joined = self.smooth_joins(&across);
        // Two sides: across is the other, a smooth join the same.
        let mut side: BTreeMap<u32, bool> = BTreeMap::from([(first, true)]);
        let mut next = vec![first];
        while let Some(f) = next.pop() {
            let s = side[&f];
            let facing = across.iter().filter(|(a, b)| **a == f || **b == f).map(|(a, b)| (if *a == f { *b } else { *a }, !s));
            let same = joined.iter().filter(|(a, b)| *a == f || *b == f).map(|(a, b)| (if *a == f { *b } else { *a }, s));
            for (g, s) in facing.chain(same) {
                match side.get(&g) {
                    // A bar: its own other side.
                    Some(known) if *known != s => return None,
                    Some(_) => {}
                    None if across.contains_key(&g) => {
                        side.insert(g, s);
                        next.push(g);
                    }
                    None => {}
                }
            }
        }
        let area: f64 = side.keys().map(|f| faces[f].area).sum();
        (area >= SKINS_SHARE * all && side.keys().any(|f| faces[f].curved)).then_some(Skins { side, thickness })
    }

    fn corner(&self, i: u32) -> (DVec3, DVec3) {
        let v = |a: [f32; 3]| DVec3::from_array(a.map(f64::from));
        (v(self.positions[i as usize]), v(self.normals[i as usize]))
    }

    pub(crate) fn corners(&self, triangle: usize) -> [(DVec3, DVec3); 3] {
        [0, 1, 2].map(|k| self.corner(self.indices[3 * triangle + k]))
    }

    fn faces_read(&self) -> BTreeMap<u32, FaceOf> {
        let mut faces: BTreeMap<u32, FaceOf> = BTreeMap::new();
        let mut normal: HashMap<u32, DVec3> = HashMap::new();
        for (t, &f) in self.tri_face.iter().enumerate() {
            let c = self.corners(t);
            let face = faces.entry(f).or_insert_with(|| FaceOf { lo: c[0].0, hi: c[0].0, ..FaceOf::default() });
            face.triangles.push(t);
            face.area += area(&c);
            let first = *normal.entry(f).or_insert(c[0].1);
            for (p, n) in c {
                face.lo = face.lo.min(p);
                face.hi = face.hi.max(p);
                face.curved |= n.dot(first) < 0.9999;
            }
        }
        faces
    }

    /// The solid's thickness at the face `f`, and the face across: at `SAMPLES` of its largest
    /// triangles, how far the first face behind is, when most agree — on `wanted`, when given.
    fn thickness_of(&self, faces: &BTreeMap<u32, FaceOf>, f: u32, wanted: Option<f64>) -> Option<(f64, u32)> {
        let mut triangles: Vec<(f64, usize)> = faces[&f].triangles.iter().map(|&t| (area(&self.corners(t)), t)).collect();
        triangles.sort_by(|a, b| b.0.total_cmp(&a.0));
        triangles.truncate(SAMPLES);
        let total: f64 = triangles.iter().map(|(a, _)| a).sum();
        let mut found: Vec<(f64, f64, u32)> = Vec::new();
        for (a, t) in triangles {
            let c = self.corners(t);
            let (p, n) = on_surface(&c, [1.0 / 3.0; 3]);
            if let Some((d, g)) = self.behind(faces, p, n, wanted) {
                found.push((d, a, g));
            }
        }
        found.sort_by(|a, b| a.0.total_cmp(&b.0));
        let thickness = wanted.or_else(|| found.get(found.len() / 2).map(|f| f.0))?;
        // The mesh's chords are bent back on the surface to the second order.
        let near = 0.03 * thickness + 0.05;
        let mut across: BTreeMap<u32, f64> = BTreeMap::new();
        for (d, a, g) in found {
            if (d - thickness).abs() <= near {
                *across.entry(g).or_default() += a;
            }
        }
        let agreed: f64 = across.values().sum();
        let (g, _) = across.into_iter().max_by(|a, b| a.1.total_cmp(&b.1))?;
        (agreed >= 0.5 * total).then_some((thickness, g))
    }

    /// The first face through which the ray from `p`, against its outward normal `n`, leaves the
    /// solid: how far, and which; none when it does not face `p`, or well past `wanted`.
    fn behind(&self, faces: &BTreeMap<u32, FaceOf>, p: DVec3, n: DVec3, wanted: Option<f64>) -> Option<(f64, u32)> {
        let dir = -n;
        let ray = TriangleRay::new(p, dir);
        let mut best = wanted.map_or(f64::INFINITY, |w| w * 1.5 + 1.0);
        let mut met = None;
        for (&g, face) in faces {
            if ray_box_entry(p, dir, &(face.lo, face.hi), 0.0).is_none_or(|d| d > best) {
                continue;
            }
            for &t in &face.triangles {
                let c = self.corners(t);
                let Some((d, u, v)) = ray.crosses(c.map(|c| c.0)) else { continue };
                // Where it leaves the solid only: `p`, on the surface, is a little over its facet.
                let leaves = c.iter().map(|c| c.1).sum::<DVec3>().dot(dir) > 0.0;
                if leaves && d > 0.0 && d < best {
                    best = d;
                    met = Some((g, on_surface(&c, [1.0 - u - v, u, v])));
                }
            }
        }
        let (g, (q, m)) = met?;
        (m.dot(n) < -0.98).then(|| ((p - q).dot(n), g))
    }

    /// The pairs of `faces` that go on from each other without an edge: a point and its normal in
    /// common.
    fn smooth_joins(&self, faces: &BTreeMap<u32, u32>) -> BTreeSet<(u32, u32)> {
        let mut at: HashMap<[i64; 3], Vec<(u32, DVec3)>> = HashMap::new();
        let mut joins = BTreeSet::new();
        for (t, f) in self.tri_face.iter().enumerate().filter(|(_, f)| faces.contains_key(f)) {
            for (p, n) in self.corners(t) {
                let here = at.entry((p * 1e3).round().as_i64vec3().to_array()).or_default();
                joins.extend(here.iter().filter(|(g, m)| g != f && m.dot(n) > 0.999).map(|(g, _)| (*g.min(f), *g.max(f))));
                if !here.iter().any(|(g, _)| g == f) {
                    here.push((*f, n));
                }
            }
        }
        joins
    }
}

fn area(c: &[(DVec3, DVec3); 3]) -> f64 {
    (c[1].0 - c[0].0).cross(c[2].0 - c[0].0).length() / 2.0
}

/// The point of weights `w` in the triangle `c`, brought back on the surface it is a facet of,
/// and the normal there: half way to its corners' tangent planes, exact to the second order.
fn on_surface(c: &[(DVec3, DVec3); 3], w: [f64; 3]) -> (DVec3, DVec3) {
    let p = c[0].0 * w[0] + c[1].0 * w[1] + c[2].0 * w[2];
    let off = c.iter().zip(w).fold(DVec3::ZERO, |sum, ((q, n), w)| sum + *n * ((p - *q).dot(*n) * w));
    let n = c[0].1 * w[0] + c[1].1 * w[1] + c[2].1 * w[2];
    (p - off * 0.5, n.normalize_or_zero())
}

#[cfg(test)]
pub(crate) mod tests {
    use glam::DVec2;

    use super::*;
    use crate::profile::{Corner, bulge_of};
    use crate::{BooleanOp, Solid};

    /// A strip `t` thick bent by `sweep` (radians) at the radius `r` outside, 500 high, its two
    /// ends going on flat over `flat`.
    pub(crate) fn bent(r: f64, t: f64, sweep: f64, flat: f64) -> Solid {
        let at = |r: f64, a: f64, l: f64| {
            let (s, c) = a.sin_cos();
            DVec2::new(r * c - l * s, r * s + l * c)
        };
        let mut p = vec![Corner::arc(at(r, 0.0, 0.0), bulge_of(sweep)), Corner::new(at(r, sweep, 0.0))];
        if flat > 0.0 {
            p.extend([Corner::new(at(r, sweep, flat)), Corner::new(at(r - t, sweep, flat))]);
        }
        p.extend([Corner::arc(at(r - t, sweep, 0.0), -bulge_of(sweep)), Corner::new(at(r - t, 0.0, 0.0))]);
        if flat > 0.0 {
            p.extend([Corner::new(at(r - t, 0.0, -flat)), Corner::new(at(r, 0.0, -flat))]);
        }
        Solid::new_prism(DVec3::ZERO, &p, 500.0).unwrap()
    }

    /// The share of the faces' area that is skins.
    fn share(s: &Solid) -> Option<f64> {
        let m = s.mesh().unwrap();
        let faces = m.faces_read();
        let all: f64 = faces.values().map(|f| f.area).sum();
        m.bent_skins().map(|skins| skins.iter().map(|f| faces[f].area).sum::<f64>() / all)
    }

    #[test]
    fn a_bent_sheet_s_skins_are_its_two_large_faces() {
        // A little, a lot; more than half a turn; with flat ends; thin at a small radius.
        for (r, t, sweep, flat) in [
            (2000.0, 19.0, 0.3, 0.0),
            (400.0, 19.0, 1.7, 0.0),
            (300.0, 19.0, 1.57, 200.0),
            (400.0, 19.0, 4.0, 0.0),
            (30.0, 6.0, 1.57, 150.0),
        ] {
            let s = bent(r, t, sweep, flat);
            let (outside, inside) = (r * sweep + 2.0 * flat, (r - t) * sweep + 2.0 * flat);
            let skins = (outside + inside) * 500.0;
            let ends = 2.0 * t * 500.0 + (outside + inside) * t;
            let wanted = skins / (skins + ends);
            let got = share(&s).unwrap_or_else(|| panic!("{r} {t} {sweep} {flat}: no skins"));
            assert!((got - wanted).abs() < 0.01, "{r} {t} {sweep} {flat}: {got} against {wanted}");
        }
    }

    /// Drilled and grooved: the hole's wall, the groove's walls and bottom are cuts.
    #[test]
    fn what_is_cut_in_a_bent_sheet_is_no_skin() {
        let s = bent(400.0, 19.0, 1.7, 0.0);
        let groove = Solid::new_box(DVec3::new(0.0, -50.0, 100.0), DVec3::new(500.0, 600.0, 20.0)).unwrap();
        let ring = Solid::new_cylinder(DVec3::new(0.0, 0.0, 90.0), 392.0, 40.0).unwrap();
        let groove = groove.boolean(&ring, BooleanOp::Difference).unwrap();
        let cut = s.boolean(&groove, BooleanOp::Difference).unwrap();
        let m = cut.mesh().unwrap();
        let skins = m.bent_skins().unwrap();
        let faces = m.faces_read();
        // The outside, one face around the groove, and the inside.
        assert_eq!(skins.len(), 2, "{:?}", skins.iter().map(|f| faces[f].area).collect::<Vec<_>>());
        let bottom = 392.0 * 20.0;
        assert!(skins.iter().all(|f| faces[f].area > 2.0 * bottom), "the groove's bottom is no skin");
    }

    #[test]
    fn what_is_no_bent_sheet_has_no_skins() {
        // A board, drilled; a bar; a round block; a strip cut out along a curve, 18 by 15.
        let board = Solid::new_box(DVec3::ZERO, DVec3::new(600.0, 400.0, 19.0)).unwrap();
        let hole = Solid::new_cylinder(DVec3::new(300.0, 200.0, -5.0), 100.0, 40.0).unwrap();
        assert_eq!(share(&board.boolean(&hole, BooleanOp::Difference).unwrap()), None);
        assert_eq!(share(&Solid::new_cylinder(DVec3::ZERO, 15.0, 800.0).unwrap()), None);
        assert_eq!(share(&Solid::new_cylinder(DVec3::ZERO, 200.0, 60.0).unwrap()), None);
        let p = [Corner::arc(DVec2::new(900.0, 0.0), bulge_of(1.0)), Corner::new(DVec2::from_angle(1.0) * 900.0)];
        let q = [Corner::arc(DVec2::from_angle(1.0) * 882.0, -bulge_of(1.0)), Corner::new(DVec2::new(882.0, 0.0))];
        assert_eq!(share(&Solid::new_prism(DVec3::ZERO, &[p, q].concat(), 15.0).unwrap()), None);
    }
}
