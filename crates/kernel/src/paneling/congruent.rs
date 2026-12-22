//! Equal panels (OpenCutList's `_find_reusable_panel_def`, « Réutiliser les pièces »): the
//! placement taking one panel onto another, mirrored or not, read on the panels themselves —
//! never on the faces they line: a corner is where three planes meet, and whether a neighbour
//! gives its plane or its plane offset hangs on the joints and the order, so two equal faces
//! routinely give two different panels.

use glam::{DAffine3, DMat3, DVec3};

use super::geom::{AREA_NIL, TOLERANCE};
use super::{Panel, PanelMesh};
use crate::Solid;
use crate::congruent::{Best, superposes};
use crate::polyhedron::newell;

/// A panel as an oriented solid: its corners and its faces' outer loops, turning about their
/// outward normals; then points of its arcs' edges, which must superpose too — its polyhedron
/// is loose along them (docs/decisions/0079-paneling-exact-curved-edges.md).
struct Shape {
    points: Vec<DVec3>,
    faces: Vec<Vec<u32>>,
}

impl Shape {
    /// A panel the kernel cut, `solid` in the panel's axes: its corners and its faces' outer
    /// loops, in the source's space. None along an arc: what it cannot tell is not equal.
    fn of_solid(solid: &Solid, frame: &DAffine3) -> Option<Shape> {
        let (mesh, _) = PanelMesh::from_record(solid.record()).ok()?;
        Some(Shape {
            points: mesh.points.iter().map(|p| frame.transform_point3(*p)).collect(),
            faces: mesh.faces.iter().map(|f| f.iter().map(|&i| i as u32).collect()).collect(),
        })
    }

    fn of(panel: &Panel) -> Option<Shape> {
        let (poly, _) = panel.polyhedron().0.oriented().ok()?;
        let mut points = poly.vertices;
        for c in &panel.cuts {
            let u = (c.start - c.centre).normalize();
            let v = c.axis.cross(u);
            for h in c.heights {
                for a in [0.0, c.sweep / 2.0, c.sweep] {
                    points.push(c.centre + (u * a.cos() + v * a.sin()) * c.radius_at(h) + c.axis * h);
                }
            }
        }
        Some(Shape { faces: poly.faces.iter().map(|f| f.loops[0].clone()).collect(), points })
    }

    fn mirrored(&self, m: &DAffine3) -> Shape {
        Shape {
            points: self.points.iter().map(|p| m.transform_point3(*p)).collect(),
            faces: self.faces.iter().map(|f| f.iter().rev().copied().collect()).collect(),
        }
    }

    /// Sorted distances from the centroid: the same for two congruent shapes, whatever their
    /// placement.
    fn signature(&self) -> Vec<f64> {
        let c = self.points.iter().copied().sum::<DVec3>() / self.points.len().max(1) as f64;
        let mut d: Vec<f64> = self.points.iter().map(|p| p.distance(c)).collect();
        d.sort_by(f64::total_cmp);
        d
    }

    fn normal(&self, face: usize) -> DVec3 {
        newell(self.faces[face].iter().map(|&i| self.points[i as usize]))
    }

    /// The frame on corner `k` of `face`: its next corner along red, its outward normal blue.
    fn frame(&self, face: usize, k: usize) -> Option<DAffine3> {
        let ring = &self.faces[face];
        let (a, b) = (self.points[ring[k] as usize], self.points[ring[(k + 1) % ring.len()] as usize]);
        let z = self.normal(face).normalize();
        let x = (b - a - z * (b - a).dot(z)).try_normalize()?;
        Some(DAffine3::from_mat3_translation(DMat3::from_cols(x, z.cross(x), z), a))
    }
}

/// A panel whose equals are sought: its shape made once for all its candidates.
pub(super) struct Sought<'a> {
    panel: &'a Panel,
    shape: Shape,
}

impl Panel {
    /// The placement taking `other` onto this panel (both in the source's space), a mirrored
    /// one too when `mirrored`; none when they differ: [`Sought::congruent`].
    pub fn congruent(&self, other: &Panel, mirrored: bool) -> Option<DAffine3> {
        self.sought(None)?.congruent(other, None, mirrored)
    }

    /// This panel ready to be compared with its candidates — as `settled`, its solid in its axes,
    /// when it gives something up ([`Panel::trims`]) —; none when it has no shape.
    pub(super) fn sought(&self, settled: Option<&Solid>) -> Option<Sought<'_>> {
        Some(Sought { panel: self, shape: self.shape(settled)? })
    }

    fn shape(&self, settled: Option<&Solid>) -> Option<Shape> {
        settled.map_or_else(|| Shape::of(self), |s| Shape::of_solid(s, &self.frame))
    }
}

impl Sought<'_> {
    /// The placement taking `other` onto this panel (both in the source's space), a mirrored
    /// one too when `mirrored`; none when they differ. Of the placements that fit, OCL's best:
    /// the one keeping the front face outside, then the one nearest the identity (on two facing
    /// sides of a carcass, only a mirror keeps both).
    pub(super) fn congruent(&self, other: &Panel, settled: Option<&Solid>, mirrored: bool) -> Option<DAffine3> {
        let a = &self.shape;
        let b = other.shape(settled)?;
        let (sa, sb) = (a.signature(), b.signature());
        if sa.len() != sb.len() || sa.iter().zip(&sb).any(|(x, y)| (x - y).abs() > TOLERANCE) {
            return None;
        }
        // The largest face of this one, onto which each face of the other is laid.
        let reference = (0..a.faces.len()).max_by(|&i, &j| a.normal(i).length().total_cmp(&a.normal(j).length()))?;
        let reference_area = a.normal(reference).length() / 2.0;
        let to_reference = a.frame(reference, 0)?;
        let reflection = DAffine3::from_scale(DVec3::new(-1.0, 1.0, 1.0));
        let mut variants = vec![(b, DAffine3::IDENTITY)];
        if mirrored {
            variants.push((variants[0].0.mirrored(&reflection), reflection));
        }
        // The other's own points: `pre` mirrors them first.
        let points = &variants[0].0.points;
        let mut best = Best::new();
        for (shape, pre) in &variants {
            for face in 0..shape.faces.len() {
                let ring = &shape.faces[face];
                if ring.len() != a.faces[reference].len()
                    || (shape.normal(face).length() / 2.0 - reference_area).abs() > AREA_NIL.max(reference_area * 1e-9)
                {
                    continue;
                }
                // Every way round: a symmetric face lies on another several ways, and only
                // some of them may lay the whole solid.
                for k in 0..ring.len() {
                    let Some(from) = shape.frame(face, k) else { continue };
                    let t = to_reference * from.inverse() * *pre;
                    // The front face kept outside first; laying the whole asked only of a
                    // placement better than the one kept, the costlier check.
                    let front = t.transform_point3(other.front).distance(self.panel.front) < TOLERANCE;
                    if best.better(&t, &front) && superposes(&a.points, points, &t, TOLERANCE) {
                        best.offer(t, front);
                    }
                }
            }
        }
        best.motion()
    }
}
