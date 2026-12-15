//! A body's profile, kept in the part's recipe (docs/tools/prism.md, docs/model/bodies.md): the
//! outline in the body's XY plane, extruded from `z0` by `height` along its Z, drawn on the plane
//! `drawn` above `z0` — or a half
//! profile in its XZ plane turned a whole turn about its Z (docs/tools/turned-bodies.md). The body's solid is
//! built from it and stays its cache. Its fillets are radii on its sharp corners
//! ([`profile::rounded`] makes them arcs).

use std::f64::consts::FRAC_PI_2;

use glam::{DVec2, DVec3};
use serde::{Deserialize, Serialize};
use skraft_kernel::profile::{self, Corner, Side};
use skraft_kernel::{Primitive, Stretch};

/// The profile a body is made of: its corners — `(x, y)` in the body's XY plane for an
/// extrusion, `(x, z)` in its XZ plane for a revolution (`x` the radius) — and how it is swept.
/// Its corners always have ids of their own ([`profile::settle_ids`]: made so, and read so).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(from = "Stored")]
pub struct BodyProfile {
    pub profile: Vec<Corner>,
    #[serde(flatten)]
    pub sweep: Sweep,
}

/// A [`BodyProfile`] as read, its ids settled once read.
#[derive(Deserialize)]
struct Stored {
    profile: Vec<Corner>,
    #[serde(flatten)]
    sweep: Sweep,
}

impl From<Stored> for BodyProfile {
    fn from(s: Stored) -> BodyProfile {
        BodyProfile { profile: s.profile, sweep: s.sweep }.settled()
    }
}

/// How a body's profile is swept into its solid.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Sweep {
    /// Along the body's Z, from `z0` by `height`; the outline lies on the plane it was drawn
    /// on, `drawn` above `z0` (0: the bottom cap; `height`: the top one; between: within).
    Extrusion {
        z0: f64,
        height: f64,
        #[serde(default, skip_serializing_if = "is_zero")]
        drawn: f64,
    },
    /// About the body's Z, `revolution` the turn (a whole one).
    Revolution { revolution: Turn },
}

fn is_zero(x: &f64) -> bool {
    *x == 0.0
}

/// How far a revolution turns.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Turn {
    Whole,
}

/// Below this, a direction is across an axis; above 1 − this, along it.
const SQUARE: f64 = 1e-9;
/// How near a bulge of 1 an arc is a half circle.
const HALF: f64 = 1e-9;

impl BodyProfile {
    /// The profile of `primitive` drawn on its XY plane, as built at its own origin
    /// ([`Primitive::at_origin`]): [`BodyProfile::of`] the primitive moved there, the outline on
    /// the plane it was drawn on (its own `z = 0`, within the extrusion: on the nearest cap
    /// otherwise).
    pub fn drawn(primitive: &Primitive) -> Option<BodyProfile> {
        let (local, at) = primitive.at_origin();
        let b = BodyProfile::of(&local)?;
        match b.sweep {
            Sweep::Extrusion { z0, .. } => Some(b.drawn_at(z0 - at.z)),
            Sweep::Revolution { .. } => Some(b),
        }
    }

    /// The profile of a primitive built at its own origin ([`Primitive::at_origin`]): a box's
    /// rectangle, a cylinder's disc (two half circles), a prism's outline (its arcs tangent at both
    /// ends recorded as fillets, chains of them included, [`profile::recognized`]); none for the
    /// others. An extrusion's outline on its bottom cap.
    pub fn of(primitive: &Primitive) -> Option<BodyProfile> {
        match *primitive {
            Primitive::Box { origin, size } => {
                let (lo, s) = (origin.min(origin + size), size.abs());
                let r = [DVec2::ZERO, DVec2::new(s.x, 0.0), DVec2::new(s.x, s.y), DVec2::new(0.0, s.y)];
                Some(BodyProfile::extruded(profile::polygon(&r.map(|p| p + lo.truncate())), lo.z, s.z))
            }
            Primitive::Cylinder { origin, radius, height } => {
                let c = origin.truncate();
                let disc = vec![Corner::arc(c + DVec2::X * radius, 1.0), Corner::arc(c - DVec2::X * radius, 1.0)];
                Some(BodyProfile::extruded(disc, origin.z, height))
            }
            Primitive::Prism { origin, ref profile, height } => Some(BodyProfile::extruded(
                profile::recognized(profile).iter().map(|c| Corner { p: c.p + origin.truncate(), ..*c }).collect(),
                origin.z,
                height,
            )),
            // Turned about the body's Z: its axis must be the body's.
            Primitive::Revolution { origin, ref profile } if origin.truncate() == DVec2::ZERO => Some(BodyProfile::turned(
                profile::recognized(profile).iter().map(|c| Corner { p: c.p + DVec2::Y * origin.z, ..*c }).collect(),
            )),
            _ => None,
        }
    }

    /// The outline `profile` extruded from `z0` by `height`, drawn on the bottom cap.
    pub fn extruded(profile: Vec<Corner>, z0: f64, height: f64) -> BodyProfile {
        BodyProfile { profile, sweep: Sweep::Extrusion { z0, height, drawn: 0.0 } }.settled()
    }

    /// The same, an extrusion's outline on the plane `z` (in the body's axes), within it: on
    /// the nearest cap when outside.
    pub fn drawn_at(mut self, z: f64) -> BodyProfile {
        if let Sweep::Extrusion { z0, height, ref mut drawn } = self.sweep {
            *drawn = (z - z0).clamp(0.0, height.max(0.0));
        }
        self
    }

    /// The plane an extrusion's outline lies on, along the body's Z: the one it was drawn on.
    pub fn plane(&self) -> Option<f64> {
        match self.sweep {
            Sweep::Extrusion { z0, drawn, .. } => Some(z0 + drawn),
            Sweep::Revolution { .. } => None,
        }
    }

    /// The half profile `profile` turned a whole turn.
    pub fn turned(profile: Vec<Corner>) -> BodyProfile {
        BodyProfile { profile, sweep: Sweep::Revolution { revolution: Turn::Whole } }.settled()
    }

    /// The same, each corner with an id of its own (one just made, or split from another,
    /// given the next free one): its sides' names (docs/decisions/0042-body-nodes-operators.md).
    pub fn settled(mut self) -> BodyProfile {
        profile::settle_ids(&mut self.profile);
        self
    }

    /// An extrusion's base and height; none for a revolution.
    pub fn extrusion(&self) -> Option<(f64, f64)> {
        match self.sweep {
            Sweep::Extrusion { z0, height, .. } => Some((z0, height)),
            Sweep::Revolution { .. } => None,
        }
    }

    /// Is it a half profile turned about the body's Z?
    pub fn is_turned(&self) -> bool {
        matches!(self.sweep, Sweep::Revolution { .. })
    }

    /// The primitive the body is built from.
    pub fn primitive(&self) -> Primitive {
        match self.sweep {
            Sweep::Extrusion { z0, height, .. } => {
                Primitive::Prism { origin: DVec3::new(0.0, 0.0, z0), profile: self.profile.clone(), height }
            }
            Sweep::Revolution { .. } => Primitive::Revolution { origin: DVec3::ZERO, profile: self.profile.clone() },
        }
    }

    /// The outline's shape: its fillets made arcs.
    pub fn outline(&self) -> Vec<Corner> {
        profile::rounded(&self.profile)
    }

    /// Can a body be built from it: a simple outline, sharp and rounded, a height?
    /// For a revolution: all on the side of positive X, touching the axis or not.
    pub fn is_valid(&self) -> bool {
        let simple = profile::is_simple(&profile::cleaned(&self.profile)) && profile::is_simple(&self.outline());
        match self.sweep {
            Sweep::Extrusion { z0, height, .. } => height.is_finite() && height > 0.0 && z0.is_finite() && simple,
            Sweep::Revolution { .. } => simple && profile::is_turnable(&self.profile),
        }
    }

    /// Does its outline fold back at a corner (an arc tangent there to its neighbour, a corner of
    /// no angle)? One reason it is not valid, told apart from a crossing.
    pub fn is_folded(&self) -> bool {
        profile::is_folded(&profile::cleaned(&self.profile)) || profile::is_folded(&self.outline())
    }

    /// The profile stretched as its body is (docs/tools/stretch.md, in the body's axes), when it stays one.
    /// An extrusion: along Z, its caps follow their sections, and the plane it was drawn on its
    /// own; along an axis in its plane, each
    /// corner moves with its section, its fillet's radius kept, and an arc across a cutter stays
    /// an arc of a circle, through its ends and its middle each moved with its section (its
    /// sagitta kept along its chord, grown along itself). A revolution: along Z (its profile's
    /// Y), the same; across its axis, never (it would not stay round). None across a half circle
    /// or more, along an axis neither in its plane nor along Z, or when the outline would not
    /// stay simple (docs/decisions/0084-stretch-keeps-profile-arcs-circular.md).
    pub fn stretched(&self, s: &Stretch) -> Option<BodyProfile> {
        let a = s.axis();
        match self.sweep {
            Sweep::Extrusion { z0, height, drawn } if a.z.abs() > 1.0 - SQUARE => {
                // The caps' positions along the axis, and the plane drawn on, each moved by its
                // section.
                let moved = |z: f64| z + s.move_at(a.z * z) * a.z;
                let (lo, hi) = (moved(z0), moved(z0 + height));
                let b = BodyProfile::extruded(self.profile.clone(), lo, hi - lo).drawn_at(moved(z0 + drawn));
                b.is_valid().then_some(b)
            }
            Sweep::Extrusion { .. } if a.z.abs() > SQUARE => None,
            Sweep::Extrusion { .. } => self.stretched_in_plane(s, a.truncate().normalize()),
            Sweep::Revolution { .. } if a.z.abs() > 1.0 - SQUARE => self.stretched_in_plane(s, DVec2::Y * a.z.signum()),
            Sweep::Revolution { .. } => None,
        }
    }

    /// The profile stretched along `u`, the stretch's axis in the profile's plane: each corner
    /// moved with its section; a free arc's middle with its own, the arc made again through its
    /// ends and its middle; a half circle or more across a cutter refused.
    fn stretched_in_plane(&self, s: &Stretch, u: DVec2) -> Option<BodyProfile> {
        let moved = |p: DVec2| p + u * s.move_at(u.dot(p));
        let n = self.profile.len();
        let mut profile = Vec::with_capacity(n);
        for (i, c) in self.profile.iter().enumerate() {
            let next = self.profile[(i + 1) % n].p;
            let side = Side::new(c.p, next, c.bulge);
            let bulge = match side {
                Side::Line { .. } => c.bulge,
                Side::Arc { .. } if arc_across(&side, s, u).is_none() => c.bulge,
                Side::Arc { .. } if c.bulge.abs() >= 1.0 - HALF => return None,
                Side::Arc { c: o, r, start, sweep, .. } => {
                    let middle = o + DVec2::from_angle(start + sweep / 2.0) * r;
                    let b = profile::bulge_through(moved(c.p), moved(middle), moved(next));
                    // Flattened through, or turned past a half circle: not an arc of it any more.
                    if b * c.bulge <= 0.0 || b.abs() >= 1.0 - HALF {
                        return None;
                    }
                    b
                }
            };
            profile.push(Corner { p: moved(c.p), bulge, ..*c });
        }
        let b = BodyProfile { profile, ..self.clone() };
        b.is_valid().then_some(b)
    }

    /// Does `s` cross an arc of its outline — a free one or a fillet's — so that its solid,
    /// stretched, is built again from the profile rather than rewritten (the rewrite would
    /// scale the arc into an ellipse, docs/decisions/0058-stretch-scales-curves-across-a-cutter.md)?
    pub fn arcs_across(&self, s: &Stretch) -> bool {
        let a = s.axis();
        let u = match self.sweep {
            Sweep::Extrusion { .. } if a.z.abs() <= SQUARE => a.truncate().normalize(),
            Sweep::Revolution { .. } if a.z.abs() > 1.0 - SQUARE => DVec2::Y * a.z.signum(),
            _ => return false,
        };
        profile::sides(&self.outline()).iter().any(|side| matches!(side, Side::Arc { .. }) && arc_across(side, s, u).is_some())
    }
}

impl BodyProfile {
    /// Its edges as polylines, in the body's axes: an extrusion's outline at both levels and an
    /// edge up from each of its corners and tangent points; a revolution's circle at each corner
    /// of its half profile and its half profile at four quarter turns. What a stretch's preview
    /// draws of a body it builds again from its profile
    /// (docs/decisions/0084-stretch-keeps-profile-arcs-circular.md).
    pub fn wire(&self) -> Vec<Vec<DVec3>> {
        let outline = self.outline();
        let sides = profile::sides(&outline);
        let ring: Vec<DVec2> = sides.iter().flat_map(|s| side_points(s).into_iter().skip(1)).collect();
        let closed = |pts: &[DVec2], at: &dyn Fn(DVec2) -> DVec3| -> Vec<DVec3> { pts.iter().chain(pts.first()).map(|p| at(*p)).collect() };
        match self.sweep {
            Sweep::Extrusion { z0, height, .. } => {
                let mut out: Vec<Vec<DVec3>> = [z0, z0 + height].iter().map(|z| closed(&ring, &|p| p.extend(*z))).collect();
                out.extend(sides.iter().map(|s| vec![s.a().extend(z0), s.a().extend(z0 + height)]));
                out
            }
            Sweep::Revolution { .. } => {
                let turn = |q: DVec2, t: f64| DVec3::new(q.x * t.cos(), q.x * t.sin(), q.y);
                let mut out: Vec<Vec<DVec3>> = sides
                    .iter()
                    .map(|s| s.a())
                    .filter(|a| a.x > 1e-9)
                    .map(|a| (0..=64).map(|i| turn(a, i as f64 * std::f64::consts::TAU / 64.0)).collect())
                    .collect();
                out.extend((0..4).map(|k| closed(&ring, &|q| turn(q, k as f64 * FRAC_PI_2))));
                out
            }
        }
    }

    /// Does `p` (in the body's axes) lie on its outline's faces, `tol` off at most: on an
    /// extrusion's sides between its levels, or on its caps' rims; on a revolution's surfaces.
    pub fn on_outline(&self, p: DVec3, tol: f64) -> bool {
        let q = match self.sweep {
            Sweep::Extrusion { z0, height, .. } if p.z < z0 - tol || p.z > z0 + height + tol => return false,
            Sweep::Extrusion { .. } => p.truncate(),
            Sweep::Revolution { .. } => DVec2::new(p.truncate().length(), p.z),
        };
        profile::sides(&self.outline()).iter().any(|s| side_distance(s, q) <= tol)
    }
}

/// Points along `side`, its ends included: a line's ends, an arc every 5° at most, its middle
/// among them (an arch's top).
fn side_points(side: &Side) -> Vec<DVec2> {
    match *side {
        Side::Line { a, b } => vec![a, b],
        Side::Arc { c, r, start, sweep, .. } => {
            let n = (sweep.abs() / 10f64.to_radians()).ceil().max(1.0) as usize * 2;
            (0..=n).map(|i| c + DVec2::from_angle(start + sweep * i as f64 / n as f64) * r).collect()
        }
    }
}

/// How far `q` is from `side`.
fn side_distance(side: &Side, q: DVec2) -> f64 {
    match *side {
        Side::Line { a, b } => {
            let d = b - a;
            let t = if d.length_squared() > 0.0 { ((q - a).dot(d) / d.length_squared()).clamp(0.0, 1.0) } else { 0.0 };
            q.distance(a + d * t)
        }
        Side::Arc { c, r, .. } => {
            let on = c + (q - c).normalize_or_zero() * r;
            if arc_holds(side, on) { q.distance(on) } else { q.distance(side.a()).min(q.distance(side.b())) }
        }
    }
}

/// When `s` crosses the arc `side` (its extent along `u`, the axis in the profile's plane, over
/// sections moving apart): its extent; none for a line, or an arc moving as one piece.
fn arc_across(side: &Side, s: &Stretch, u: DVec2) -> Option<(f64, f64)> {
    let Side::Arc { c, r, .. } = *side else { return None };
    let along = |p: DVec2| u.dot(p);
    let mut pts = vec![side.a(), side.b()];
    // Its extremes along the axis, where they lie on it.
    for k in 0..4 {
        let q = c + DVec2::from_angle(u.to_angle() + k as f64 * FRAC_PI_2) * r;
        if arc_holds(side, q) {
            pts.push(q);
        }
    }
    let (lo, hi) = pts.iter().fold((f64::MAX, f64::MIN), |(l, h), p| (l.min(along(*p)), h.max(along(*p))));
    s.rigid_move(lo, hi).is_none().then_some((lo, hi))
}

/// Is `q` (on its circle) within the arc's sweep?
fn arc_holds(side: &Side, q: DVec2) -> bool {
    let Side::Arc { c, start, sweep, .. } = *side else { return false };
    let along = (((q - c).to_angle() - start) * sweep.signum()).rem_euclid(std::f64::consts::TAU);
    along <= sweep.abs() + 1e-9
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_extrusion_lies_on_the_plane_it_was_drawn_on() {
        // The primitive's own XY: pulled up, the bottom cap; down, the top one; centred, the
        // middle; a primitive off it, the nearest cap.
        let board = |z: f64, h: f64| Primitive::Box { origin: DVec3::new(0.0, 0.0, z), size: DVec3::new(60.0, 30.0, h) };
        let plane = |p: &Primitive| BodyProfile::drawn(p).and_then(|b| b.plane()).unwrap();
        assert_eq!(plane(&board(0.0, 18.0)), 0.0);
        assert_eq!(plane(&board(0.0, -18.0)), 18.0);
        assert_eq!(plane(&board(-9.0, 18.0)), 9.0);
        assert_eq!(plane(&board(5.0, 18.0)), 0.0);
        assert_eq!(plane(&board(-30.0, 18.0)), 18.0);
        let disc = Primitive::Cylinder { origin: DVec3::new(10.0, 0.0, -40.0), radius: 5.0, height: 40.0 };
        let b = BodyProfile::drawn(&disc).unwrap();
        assert_eq!((b.extrusion(), b.plane()), (Some((0.0, 40.0)), Some(40.0)));
        // Kept in the file only when off the bottom cap; read back so, and as before without it.
        let json = serde_json::to_string(&b).unwrap();
        assert!(json.contains("\"drawn\":40"), "{json}");
        assert_eq!(serde_json::from_str::<BodyProfile>(&json).unwrap(), b);
        let base = BodyProfile::drawn(&board(0.0, 18.0)).unwrap();
        let json = serde_json::to_string(&base).unwrap();
        assert!(!json.contains("drawn"), "{json}");
        assert_eq!(serde_json::from_str::<BodyProfile>(&json).unwrap().plane(), Some(0.0));
    }

    #[test]
    fn the_plane_drawn_on_follows_its_section() {
        // A board 18 thick drawn on its top cap, a cutter in its middle.
        let b = BodyProfile::drawn(&Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(60.0, 30.0, -18.0) }).unwrap();
        assert_eq!(b.plane(), Some(18.0));
        let along_z = |moves: [f64; 2]| b.stretched(&Stretch::new(DVec3::Z, vec![9.0], moves.to_vec()).unwrap()).unwrap();
        // The top moved: the outline with it.
        let up = along_z([0.0, 10.0]);
        assert_eq!((up.extrusion(), up.plane()), (Some((0.0, 28.0)), Some(28.0)));
        // The bottom moved: the outline stays on the top cap.
        let down = along_z([-10.0, 0.0]);
        assert_eq!((down.extrusion(), down.plane()), (Some((-10.0, 28.0)), Some(18.0)));
        // Along -Z, the top's section moved 10 down that way: the outline with it.
        let flipped = b.stretched(&Stretch::new(DVec3::NEG_Z, vec![-9.0], vec![10.0, 0.0]).unwrap()).unwrap();
        assert_eq!((flipped.extrusion(), flipped.plane()), (Some((0.0, 8.0)), Some(8.0)));
        // In its plane: where it was.
        let wide = b.stretched(&Stretch::new(DVec3::X, vec![30.0], vec![0.0, 10.0]).unwrap()).unwrap();
        assert_eq!(wide.plane(), Some(18.0));
    }

    #[test]
    fn of_the_shapes() {
        let b = BodyProfile::of(&Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(600.0, 300.0, 18.0) }).unwrap();
        assert_eq!(b.profile.len(), 4);
        assert_eq!(b.extrusion(), Some((0.0, 18.0)));
        assert!(b.is_valid());
        let c = BodyProfile::of(&Primitive::Cylinder { origin: DVec3::ZERO, radius: 5.0, height: 10.0 }).unwrap();
        assert!(c.is_valid() && profile::signed_area2(&c.profile) > 0.0);
        assert!(BodyProfile::of(&Primitive::Sphere { center: DVec3::ZERO, radius: 1.0 }).is_none());
    }

    #[test]
    fn stretched_along_its_axes() {
        let board = BodyProfile::of(&Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(600.0, 300.0, 18.0) }).unwrap();
        // Along X, a cutter at 300 moving what lies beyond by 100.
        let s = Stretch::new(DVec3::X, vec![300.0], vec![0.0, 100.0]).unwrap();
        let b = board.stretched(&s).unwrap();
        assert_eq!(profile::bounds(&b.profile).unwrap().1, DVec2::new(700.0, 300.0));
        // Along Z: the top cap up by 2.
        let s = Stretch::new(DVec3::Z, vec![9.0], vec![0.0, 2.0]).unwrap();
        let b = board.stretched(&s).unwrap();
        assert_eq!(b.extrusion(), Some((0.0, 20.0)));
        // Askew in its plane: each corner slides along it, kept.
        let s = Stretch::new(DVec3::new(1.0, 1.0, 0.0), vec![300.0], vec![0.0, 100.0]).unwrap();
        assert!(board.stretched(&s).is_some());
        // Out of its plane, not along Z: dropped.
        let s = Stretch::new(DVec3::new(1.0, 0.0, 1.0), vec![300.0], vec![0.0, 100.0]).unwrap();
        assert!(board.stretched(&s).is_none());
        // A disc cut across: dropped; moved whole: kept.
        let disc = BodyProfile::of(&Primitive::Cylinder { origin: DVec3::ZERO, radius: 5.0, height: 10.0 }).unwrap();
        assert!(disc.stretched(&Stretch::new(DVec3::X, vec![0.0], vec![0.0, 3.0]).unwrap()).is_none());
        let moved = disc.stretched(&Stretch::new(DVec3::X, vec![-10.0], vec![0.0, 3.0]).unwrap()).unwrap();
        assert!((profile::bounds(&moved.profile).unwrap().0 - DVec2::new(-2.0, -5.0)).length() < 1e-9);
    }

    #[test]
    fn turned() {
        let v = DVec2::new;
        let half = profile::polygon(&[v(0.0, 0.0), v(20.0, 0.0), v(20.0, 100.0), v(0.0, 100.0)]);
        // Of a revolution about the body's Z only.
        let b = BodyProfile::of(&Primitive::Revolution { origin: DVec3::Z * 5.0, profile: half.clone() }).unwrap();
        assert!(b.is_turned() && b.is_valid());
        assert_eq!(profile::bounds(&b.profile).unwrap().0, v(0.0, 5.0));
        assert!(BodyProfile::of(&Primitive::Revolution { origin: DVec3::X, profile: half.clone() }).is_none());
        assert_eq!(b.primitive(), Primitive::Revolution { origin: DVec3::ZERO, profile: b.profile.clone() });
        // Across its axis: not valid.
        assert!(!BodyProfile::turned(profile::polygon(&[v(-1.0, 0.0), v(20.0, 0.0), v(20.0, 100.0)])).is_valid());
        // Stretched along Z: its heights follow; across: dropped.
        let t = BodyProfile::turned(half);
        let up = t.stretched(&Stretch::new(DVec3::Z, vec![50.0], vec![0.0, 10.0]).unwrap()).unwrap();
        assert_eq!(profile::bounds(&up.profile).unwrap().1, v(20.0, 110.0));
        let down = t.stretched(&Stretch::new(DVec3::NEG_Z, vec![-50.0], vec![0.0, 10.0]).unwrap()).unwrap();
        assert_eq!(profile::bounds(&down.profile).unwrap().0, v(0.0, -10.0));
        assert!(t.stretched(&Stretch::new(DVec3::X, vec![10.0], vec![0.0, 10.0]).unwrap()).is_none());
    }

    #[test]
    fn saved_by_its_sweep() {
        let square = profile::polygon(&[DVec2::ZERO, DVec2::X, DVec2::ONE, DVec2::Y]);
        let e = BodyProfile::extruded(square.clone(), 0.0, 18.0);
        let json = serde_json::to_string(&e).unwrap();
        assert!(json.contains("\"z0\":0.0") && json.contains("\"height\":18.0"), "{json}");
        assert_eq!(serde_json::from_str::<BodyProfile>(&json).unwrap(), e);
        let t = BodyProfile::turned(square);
        let json = serde_json::to_string(&t).unwrap();
        assert!(json.contains("\"revolution\":\"whole\"") && !json.contains("z0"), "{json}");
        assert_eq!(serde_json::from_str::<BodyProfile>(&json).unwrap(), t);
    }

    #[test]
    fn fillets_are_kept_as_radii() {
        let square = profile::polygon(&[DVec2::ZERO, DVec2::new(600.0, 0.0), DVec2::new(600.0, 300.0), DVec2::new(0.0, 300.0)]);
        // A prism made with its fillets as arcs (a face taken whole): recorded as radii.
        let arcs = profile::rounded(&profile::with_fillets(&square, 20.0));
        let b = BodyProfile::of(&Primitive::Prism { origin: DVec3::new(10.0, 0.0, 0.0), profile: arcs, height: 18.0 }).unwrap();
        assert_eq!(b.profile.len(), 4);
        assert!(b.profile.iter().all(|c| (c.fillet - 20.0).abs() < 1e-9), "{:?}", b.profile);
        assert!(b.is_valid());
        let near = |a: DVec2, b: DVec2| a.distance(b) < 1e-9;
        let (lo, hi) = profile::bounds(&b.outline()).unwrap();
        assert!(near(lo, DVec2::new(10.0, 0.0)) && near(hi, DVec2::new(610.0, 300.0)), "{lo} {hi}");
        // Stretched beside its fillets: they follow, radius kept.
        let s = Stretch::new(DVec3::X, vec![300.0], vec![0.0, 100.0]).unwrap();
        let w = b.stretched(&s).unwrap();
        assert!(w.profile.iter().all(|c| (c.fillet - 20.0).abs() < 1e-9));
        assert!(near(profile::bounds(&w.outline()).unwrap().1, DVec2::new(710.0, 300.0)));
        // Across a fillet: kept, its radius too, the arc rebuilt from the profile.
        let s = Stretch::new(DVec3::X, vec![600.0], vec![0.0, 100.0]).unwrap();
        let w = b.stretched(&s).unwrap();
        assert!(w.profile.iter().all(|c| (c.fillet - 20.0).abs() < 1e-9));
        assert!(near(profile::bounds(&w.outline()).unwrap().1, DVec2::new(710.0, 300.0)));
        assert!(b.arcs_across(&s) && !b.arcs_across(&Stretch::new(DVec3::X, vec![300.0], vec![0.0, 100.0]).unwrap()));
    }

    /// The middle of a side's arc and its sagitta.
    fn sagitta(p: &[Corner], i: usize) -> f64 {
        let (a, b) = (p[i].p, p[(i + 1) % p.len()].p);
        p[i].bulge.abs() * a.distance(b) / 2.0
    }

    #[test]
    fn free_arcs_stay_circles_across_a_cutter() {
        let v = DVec2::new;
        // A rail 600 × 100, its top bent up by 40 (the side from (600, 100) to (0, 100)).
        let mut rail = profile::polygon(&[v(0.0, 0.0), v(600.0, 0.0), v(600.0, 100.0), v(0.0, 100.0)]);
        rail[2].bulge = profile::bulge_through(v(600.0, 100.0), v(300.0, 140.0), v(0.0, 100.0));
        let b = BodyProfile::extruded(rail, 0.0, 18.0);
        assert!(b.is_valid() && (sagitta(&b.profile, 2) - 40.0).abs() < 1e-9);
        // Along its chord: longer, its sagitta kept.
        let s = Stretch::new(DVec3::X, vec![200.0], vec![0.0, 100.0]).unwrap();
        let w = b.stretched(&s).unwrap();
        assert!(b.arcs_across(&s));
        assert_eq!(w.profile[2].p, v(700.0, 100.0));
        assert!((sagitta(&w.profile, 2) - 40.0).abs() < 1e-9, "{}", sagitta(&w.profile, 2));
        // Along its sagitta, the cutter through the arc: its ends stay, its middle rises.
        let s = Stretch::new(DVec3::Y, vec![120.0], vec![0.0, 30.0]).unwrap();
        let w = b.stretched(&s).unwrap();
        assert_eq!(w.profile[2].p, v(600.0, 100.0));
        assert!((sagitta(&w.profile, 2) - 70.0).abs() < 1e-9, "{}", sagitta(&w.profile, 2));
        // Shortened along it past flat: not an arc of it any more.
        assert!(b.stretched(&Stretch::new(DVec3::Y, vec![120.0], vec![0.0, -45.0]).unwrap()).is_none());
        // Below the arc: the whole top moves, its shape kept.
        let w = b.stretched(&Stretch::new(DVec3::Y, vec![50.0], vec![0.0, 30.0]).unwrap()).unwrap();
        assert!((w.profile[2].bulge - b.profile[2].bulge).abs() < 1e-12);
        // A slot's half circle end, across: dropped.
        let mut slot = profile::polygon(&[v(0.0, 0.0), v(100.0, 0.0), v(100.0, 20.0), v(0.0, 20.0)]);
        slot[1].bulge = 1.0;
        let b = BodyProfile::extruded(slot, 0.0, 18.0);
        assert!(b.is_valid());
        assert!(b.stretched(&Stretch::new(DVec3::X, vec![105.0], vec![0.0, 10.0]).unwrap()).is_none());
        assert!(b.stretched(&Stretch::new(DVec3::X, vec![50.0], vec![0.0, 10.0]).unwrap()).is_some());
    }
}
