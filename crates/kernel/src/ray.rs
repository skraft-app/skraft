//! What a ray meets: a box, a triangle.

use glam::{DVec2, DVec3};

/// Where the ray `o + t·d` (t ≥ `t_min`) enters the box (slab test, slightly padded), if it
/// meets it: `t_min` when it starts inside (−∞ for a parallel projection's ray).
pub fn ray_box_entry(o: DVec3, d: DVec3, (lo, hi): &(DVec3, DVec3), t_min: f64) -> Option<f64> {
    let pad = ((*hi - *lo).length() * 1e-6).max(1e-9);
    let (lo, hi) = (*lo - pad, *hi + pad);
    let (mut t0, mut t1) = (t_min, f64::INFINITY);
    for k in 0..3 {
        if d[k].abs() < 1e-300 {
            if o[k] < lo[k] || o[k] > hi[k] {
                return None;
            }
            continue;
        }
        let (a, b) = ((lo[k] - o[k]) / d[k], (hi[k] - o[k]) / d[k]);
        t0 = t0.max(a.min(b));
        t1 = t1.min(a.max(b));
        if t0 > t1 {
            return None;
        }
    }
    Some(t0)
}

/// The ray `o + t·d`, ready to be tried on many triangles. Two triangles with an edge in common
/// leave no gap along it.
///
/// **Why:** a face's middle is often on the diagonal its mesh is cut along, and a ray between its
/// two triangles picked what is behind. The triangles are looked at along the ray, as in Woop,
/// Benthin and Wald's « Watertight Ray/Triangle Intersection »: which side of an edge the ray goes
/// by is worked out from that edge's ends alone, so both triangles round it alike.
pub struct TriangleRay {
    o: DVec3,
    /// Two directions across the ray, and the one along it, which gives `t`.
    across: [DVec3; 2],
    along: DVec3,
}

impl TriangleRay {
    pub fn new(o: DVec3, d: DVec3) -> Self {
        let (x, y) = d.normalize_or(DVec3::Z).any_orthonormal_pair();
        Self { o, across: [x, y], along: d / d.length_squared() }
    }

    /// Where it crosses the triangle `a`, `b`, `c`, from either side: `t`, and the weights of `b`
    /// and `c` there.
    #[inline]
    pub fn crosses(&self, [a, b, c]: [DVec3; 3]) -> Option<(f64, f64, f64)> {
        let (a, b, c) = (a - self.o, b - self.o, c - self.o);
        let seen = |p: DVec3| DVec2::new(p.dot(self.across[0]), p.dot(self.across[1]));
        let (pa, pb, pc) = (seen(a), seen(b), seen(c));
        // Opposite, to the bit, for the edge taken the other way.
        let (wa, wb, wc) = (pb.perp_dot(pc), pc.perp_dot(pa), pa.perp_dot(pb));
        if wa.min(wb).min(wc) < 0.0 && wa.max(wb).max(wc) > 0.0 {
            return None;
        }
        let sum = wa + wb + wc;
        // Seen on edge, or flat.
        if !sum.is_normal() {
            return None;
        }
        let (u, w) = (wb / sum, wc / sum);
        Some(((a * (wa / sum) + b * u + c * w).dot(self.along), u, w))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Numbers in 0..1, the same at each run.
    fn numbers() -> impl FnMut() -> f64 {
        let mut s = 0x9e37_79b9_7f4a_7c15_u64;
        move || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            (s >> 11) as f64 / (1u64 << 53) as f64
        }
    }

    #[test]
    fn a_ray_never_slips_between_two_triangles() {
        let mut x = numbers();
        let mut missed = [0; 2];
        for _ in 0..100_000 {
            // As in a mesh: single precision.
            let mut p = |size: f64| DVec3::new(x() - 0.5, x() - 0.5, x() - 0.5).as_vec3().as_dvec3() * size;
            let (a, u, v) = (p(1024.0), p(1024.0), p(1024.0));
            let quad = [a, a + u, a + u + v, a + v].map(|p| p.as_vec3().as_dvec3());
            let eye = p(8192.0);
            let (from, to) = (quad[0], quad[2]);
            let halves = [[quad[0], quad[1], quad[2]], [quad[0], quad[2], quad[3]]];
            // Seen on edge, no point of its diagonal is well inside.
            let n = u.cross(v).normalize_or_zero();
            for (k, s) in [0.5, 0.05 + 0.9 * x()].into_iter().enumerate() {
                let d = (from.lerp(to, s) - eye).normalize();
                if n.dot(d).abs() > 1e-3 && {
                    let ray = TriangleRay::new(eye, d);
                    halves.iter().all(|t| ray.crosses(*t).is_none())
                } {
                    missed[k] += 1;
                }
            }
        }
        assert_eq!(missed, [0, 0], "rays through the middle of the diagonal, anywhere on it");
    }

    #[test]
    fn a_ray_meets_a_triangle_where_its_weights_say() {
        let t = [DVec3::new(0.0, 0.0, 5.0), DVec3::new(10.0, 0.0, 5.0), DVec3::new(0.0, 10.0, 5.0)];
        let d = DVec3::new(0.0, 0.0, 2.0);
        for (t, (u, w)) in [(t, (0.2, 0.3)), ([t[0], t[2], t[1]], (0.3, 0.2))] {
            let hit = TriangleRay::new(DVec3::new(2.0, 3.0, 1.0), d).crosses(t).unwrap();
            assert!((hit.0 - 2.0).abs() < 1e-12 && (hit.1 - u).abs() < 1e-12 && (hit.2 - w).abs() < 1e-12, "{hit:?}");
        }
        // Behind: the distance says so.
        assert!(TriangleRay::new(DVec3::new(2.0, 3.0, 9.0), d).crosses(t).is_some_and(|h| (h.0 + 2.0).abs() < 1e-12));
        assert_eq!(TriangleRay::new(DVec3::new(6.0, 6.0, 1.0), d).crosses(t), None, "beside it");
        assert_eq!(TriangleRay::new(DVec3::new(2.0, 3.0, 5.0), DVec3::X).crosses(t), None, "in its plane");
        assert_eq!(TriangleRay::new(DVec3::new(2.0, 3.0, 1.0), d).crosses([t[0], t[1], t[1]]), None, "a flat triangle");
    }

    #[test]
    #[ignore]
    fn bench_triangle_ray() {
        let mut x = numbers();
        let soup: Vec<[DVec3; 3]> = (0..100_000).map(|_| [0; 3].map(|_| DVec3::new(x(), x(), x()) * 100.0)).collect();
        let rays: Vec<(DVec3, DVec3)> =
            (0..100).map(|_| (DVec3::new(x(), x(), -5.0) * 100.0, DVec3::new(x() - 0.5, x() - 0.5, 1.0).normalize())).collect();
        for _ in 0..3 {
            let t = std::time::Instant::now();
            let hits = rays
                .iter()
                .map(|(o, d)| (TriangleRay::new(*o, *d), &soup))
                .map(|(r, s)| s.iter().filter(|t| r.crosses(**t).is_some()).count())
                .sum::<usize>();
            eprintln!("{:.2} ns a triangle, {hits} hits", t.elapsed().as_secs_f64() * 1e9 / 1e7);
        }
    }
}
