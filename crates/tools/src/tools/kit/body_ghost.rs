//! The body a drawing tool makes in an open part, drawn while it is drawn as the ghost it will
//! show — in the hue of its sign, « Enlever » or « Ajouter » —, flat while its base is drawn
//! (docs/model/bodies.md#the-interface-of-bodies). Meshed here, at each move, from the outline
//! the tool draws: no kernel.

use glam::{DAffine3, DVec2, DVec3};
use skraft_kernel::{Mesh, profile};

/// Two sides meeting at less than this angle share their normal there: an arc's facets shade
/// smooth, a corner stays sharp.
const SMOOTH: f64 = 0.866; // cos 30°

/// What a drawing tool previews of the body it makes.
#[derive(Clone, Debug, PartialEq)]
pub struct BodyGhost {
    /// From the outline's plane (its XY, extruded along its Z) to the world.
    pub placement: DAffine3,
    /// The outline made (offset and fillets applied), sampled, in its plane, closing back to its
    /// first point implicitly; either way round.
    pub outline: Vec<DVec2>,
    /// Its extrusion along Z, from one height to the other; none: its base alone, flat on Z = 0.
    pub span: Option<(f64, f64)>,
}

impl BodyGhost {
    /// Its faces, in its plane's axes (`placement` places them); none when the outline has no
    /// face (fewer than three points, crossing itself).
    pub fn mesh(&self) -> Option<Mesh> {
        let mut ring: Vec<DVec2> = Vec::with_capacity(self.outline.len());
        for &p in &self.outline {
            if ring.last().is_none_or(|q: &DVec2| q.distance(p) > 1e-9) {
                ring.push(p);
            }
        }
        while ring.len() > 1 && ring[0].distance(ring[ring.len() - 1]) <= 1e-9 {
            ring.pop();
        }
        let area2: f64 = (0..ring.len()).map(|i| ring[i].perp_dot(ring[(i + 1) % ring.len()])).sum();
        if area2 < 0.0 {
            ring.reverse();
        }
        let triangles = profile::triangulate(&ring);
        if triangles.is_empty() {
            return None;
        }
        let (z0, z1) = self.span.map_or((0.0, 0.0), |(a, b)| (a.min(b), a.max(b)));
        let (lo, hi) = ring.iter().fold((ring[0], ring[0]), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
        let origin = ((lo + hi) / 2.0).extend((z0 + z1) / 2.0);
        let mut m = Mesh { origin, ..Mesh::default() };
        let push = |m: &mut Mesh, p: DVec3, n: DVec3| {
            m.positions.push((p - origin).as_vec3().to_array());
            m.normals.push(n.as_vec3().to_array());
            m.positions.len() as u32 - 1
        };
        let face = |m: &mut Mesh, tri: [u32; 3], f: u32| {
            m.indices.extend(tri);
            m.tri_face.push(f);
        };
        // The top (the base itself when flat), then the bottom turned over.
        for (z, n, f) in [(z1, DVec3::Z, 0), (z0, -DVec3::Z, 1)].into_iter().take(if z1 > z0 { 2 } else { 1 }) {
            for t in &triangles {
                let [a, b, c] = t.map(|q| push(&mut m, q.extend(z), n));
                face(&mut m, if f == 0 { [a, b, c] } else { [a, c, b] }, f);
            }
        }
        if z1 > z0 {
            // The sides, counter-clockwise seen from above: outward to the right of each.
            let k = ring.len();
            let side_n = |i: usize| {
                let d = ring[(i + 1) % k] - ring[i];
                DVec2::new(d.y, -d.x).normalize_or_zero()
            };
            let normals: Vec<DVec2> = (0..k).map(side_n).collect();
            // At corner `i` (start of side `i`) and seen from side `s`: smooth with the other
            // side when they meet at a small angle.
            let at = |i: usize, s: usize| {
                let other = if s == i { normals[(i + k - 1) % k] } else { normals[(i + 1) % k] };
                let own = normals[s];
                if own.dot(other) >= SMOOTH { (own + other).normalize_or_zero() } else { own }
            };
            for i in 0..k {
                let j = (i + 1) % k;
                let (na, nb) = (at(i, i).extend(0.0), at(j, i).extend(0.0));
                let a0 = push(&mut m, ring[i].extend(z0), na);
                let b0 = push(&mut m, ring[j].extend(z0), nb);
                let b1 = push(&mut m, ring[j].extend(z1), nb);
                let a1 = push(&mut m, ring[i].extend(z1), na);
                face(&mut m, [a0, b0, b1], 2);
                face(&mut m, [a0, b1, a1], 2);
            }
        }
        Some(m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square() -> Vec<DVec2> {
        vec![DVec2::ZERO, DVec2::new(10.0, 0.0), DVec2::new(10.0, 10.0), DVec2::new(0.0, 10.0)]
    }

    #[test]
    fn a_base_is_one_face() {
        let g = BodyGhost { placement: DAffine3::IDENTITY, outline: square(), span: None };
        let m = g.mesh().expect("a square has a face");
        assert_eq!(m.tri_face, vec![0, 0]);
        assert!(m.positions.iter().all(|p| p[2] == 0.0));
    }

    #[test]
    fn an_extrusion_is_closed_and_faces_out() {
        // Clockwise and pulled down: the same box.
        let mut outline = square();
        outline.reverse();
        let g = BodyGhost { placement: DAffine3::IDENTITY, outline, span: Some((5.0, -5.0)) };
        let m = g.mesh().expect("a box");
        assert_eq!(m.tri_face.len(), 2 + 2 + 4 * 2);
        // Every triangle turns outwards: its normal away from the box's middle.
        for t in m.indices.chunks(3) {
            let p = |k: usize| DVec3::from(m.positions[t[k] as usize].map(f64::from)) + m.origin;
            let n = (p(1) - p(0)).cross(p(2) - p(0));
            let mid = (p(0) + p(1) + p(2)) / 3.0;
            assert!(n.dot(mid - DVec3::new(5.0, 5.0, 0.0)) > 0.0, "a triangle turned inwards");
        }
    }

    #[test]
    fn no_face_no_mesh() {
        let g = BodyGhost { placement: DAffine3::IDENTITY, outline: vec![DVec2::ZERO, DVec2::X], span: Some((0.0, 1.0)) };
        assert!(g.mesh().is_none());
    }
}
