//! A slab of a solid: what lies between two planes across a frame's Z
//! (docs/decisions/0078-generators-parts-made-from-a-source.md). The kernel reads the solid's
//! extent itself, so a bound may be a share of it: the model records the task before the solid
//! it cuts is known.

use serde::{Deserialize, Serialize};

/// Where one face of a slab lies along its frame's Z.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Bound {
    /// No bound on that side: the slab runs past the solid.
    Open,
    /// At this Z of the frame.
    At(f64),
    /// At `fraction` of the solid's extent along Z (0 its lowest, 1 its highest), plus `offset`.
    Extent { fraction: f64, offset: f64 },
}

impl Bound {
    /// Its Z, the solid spanning `low..high`; `open` when it has none.
    pub fn resolve(&self, low: f64, high: f64, open: f64) -> f64 {
        match *self {
            Bound::Open => open,
            Bound::At(z) => z,
            Bound::Extent { fraction, offset } => low + fraction * (high - low) + offset,
        }
    }
}

/// Thinner than this, a slab holds nothing (mm).
pub const THINNEST: f64 = 1e-6;

/// The ids its names put a slab's faces under: those of the solid cut keep their names under
/// [`SLAB_SOURCE`], its two cuts are the faces of a box under [`SLAB_CUT`] — its `Bottom` the
/// lower cut, its `Top` the upper one (docs/decisions/0078-generators-parts-made-from-a-source.md).
pub const SLAB_SOURCE: u64 = 1;
pub const SLAB_CUT: u64 = 2;

/// How a slab's solid names its faces: as given, or (computed earlier in the same job, a part's
/// recipe) by the face map that task gives — read by the kernel, the operation recording the
/// job before it has it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SlabNames {
    Given(crate::names::InputNames),
    Earlier,
    /// The solid is the one body `body` of a part, made earlier in the same job by a task naming
    /// its faces (a generated body: a slab, a panel): named by that task's map, under the body's
    /// id — as the part names them ([`SlabNames::Given`] once it has it).
    EarlierBody(u64),
    /// The solid is the one body `body` of a part, of the recipe `recipe` (a profile's
    /// primitive): its faces named by the kernel as that body's, under its id — as a part of
    /// several bodies names them, so the names hold when it gets more.
    Leaf {
        body: u64,
        recipe: Option<crate::Primitive>,
    },
}

#[cfg(feature = "engine")]
mod engine {
    use glam::{DAffine3, DVec3};

    use super::{Bound, SLAB_CUT, SLAB_SOURCE, THINNEST};
    use crate::names::{FaceMap, InputNames, RecipeNames};
    use crate::{BooleanOp, Error, Primitive, Result, Solid};

    /// Where a slab of a solid lies: nothing of it, all of it, or what a box (in the frame's
    /// coordinates) keeps.
    enum Cut {
        Nothing,
        Whole,
        Box { origin: DVec3, size: DVec3 },
    }

    impl Solid {
        /// What of it lies between `lower` and `upper` along the Z of `frame` (the frame's axes in
        /// the solid's): itself when the slab holds it whole, nothing when it misses it.
        pub fn slab(&self, frame: &DAffine3, lower: Bound, upper: Bound) -> Result<Solid> {
            match self.slab_cut(frame, lower, upper)? {
                Cut::Nothing => Ok(Solid::empty()),
                Cut::Whole => Ok(self.clone()),
                Cut::Box { origin, size } => {
                    let cutter = Solid::new_box(origin, size)?.transformed(frame)?;
                    match self.boolean(&cutter, BooleanOp::Intersection) {
                        Err(Error::Empty(_)) => Ok(Solid::empty()),
                        r => r,
                    }
                }
            }
        }

        /// [`Solid::slab`], its faces named — its own as `names` names them, under
        /// [`SLAB_SOURCE`]; its cuts as a box's caps, under [`SLAB_CUT`] —: the slab and its face
        /// map, so that a round on it holds when the solid changes.
        pub fn slab_named(&self, frame: &DAffine3, lower: Bound, upper: Bound, names: &InputNames) -> Result<(Solid, Option<FaceMap>)> {
            let cut = self.slab_cut(frame, lower, upper)?;
            let (intersects, cutter) = match cut {
                Cut::Nothing => return Ok((Solid::empty(), None)),
                Cut::Whole => (Vec::new(), None),
                Cut::Box { origin, size } => {
                    (vec![(SLAB_CUT, InputNames::Recipe(Some(Primitive::Box { origin, size })))], Some(Solid::new_box(origin, size)?))
                }
            };
            let recipe_names = RecipeNames { positives: vec![(SLAB_SOURCE, names.clone())], negatives: Vec::new(), intersects, base: None };
            let cutters: Vec<(&Solid, DAffine3)> = cutter.as_ref().map(|c| (c, *frame)).into_iter().collect();
            match crate::engine::recipe(None, &[(self, DAffine3::IDENTITY)], &[], &cutters, Some(&recipe_names)) {
                Ok((solid, _, faces)) => Ok((solid, faces)),
                Err(Error::Empty(_)) => Ok((Solid::empty(), None)),
                Err(e) => Err(e),
            }
        }

        /// Its exact box in the axes of `frame` (the frame's axes in its own). Transforming it is
        /// a round trip through the kernel, the most of a slab's time: its own box serves when
        /// the frame's axes are its own but for their order and sense (a reference on its faces,
        /// the common case), its vertices' when its faces are all planar; else it is transformed.
        pub(crate) fn bounds_in(&self, frame: &DAffine3) -> Result<(DVec3, DVec3)> {
            let to = frame.inverse();
            let along_axes = [to.matrix3.x_axis, to.matrix3.y_axis, to.matrix3.z_axis].iter().all(|c| {
                let a = c.abs();
                let k = a.max_element();
                (k - 1.0).abs() < 1e-12 && a.element_sum() - k < 1e-12
            });
            let span = |points: &mut dyn Iterator<Item = DVec3>| {
                points.fold((DVec3::splat(f64::INFINITY), DVec3::splat(f64::NEG_INFINITY)), |(lo, hi), p| (lo.min(p), hi.max(p)))
            };
            if along_axes {
                let (lo, hi) = self.bounds()?;
                let corners = (0..8).map(|i| DVec3::new([lo.x, hi.x][i & 1], [lo.y, hi.y][(i >> 1) & 1], [lo.z, hi.z][(i >> 2) & 1]));
                return Ok(span(&mut corners.map(|c| to.transform_point3(c))));
            }
            let r = self.record();
            if self.planes().count() == r.faces.len() {
                return Ok(span(&mut r.vertices.iter().map(|v| to.transform_point3(DVec3::from_array(v.point)))));
            }
            self.transformed(&to)?.bounds()
        }

        /// Its exact extent along the Z of `frame` (the frame's axes in its own): what the
        /// bounds of a slab are resolved against ([`Bound::resolve`]).
        pub fn extent_along_z(&self, frame: &DAffine3) -> Result<(f64, f64)> {
            let (min, max) = self.bounds_in(frame)?;
            Ok((min.z, max.z))
        }

        fn slab_cut(&self, frame: &DAffine3, lower: Bound, upper: Bound) -> Result<Cut> {
            if self.is_empty() {
                return Ok(Cut::Nothing);
            }
            let (min, max) = self.bounds_in(frame)?;
            let margin = ((max - min).length() * 0.1).max(1.0);
            let lo = lower.resolve(min.z, max.z, min.z - margin).max(min.z - margin);
            let hi = upper.resolve(min.z, max.z, max.z + margin).min(max.z + margin);
            if hi - lo <= THINNEST || lo >= max.z - THINNEST || hi <= min.z + THINNEST {
                return Ok(Cut::Nothing);
            }
            if lo <= min.z && hi >= max.z {
                return Ok(Cut::Whole);
            }
            let origin = DVec3::new(min.x - margin, min.y - margin, lo);
            let size = DVec3::new(max.x - min.x + 2.0 * margin, max.y - min.y + 2.0 * margin, hi - lo);
            Ok(Cut::Box { origin, size })
        }
    }
}

#[cfg(all(test, feature = "engine"))]
mod tests {
    use glam::{DAffine3, DVec3};

    use super::Bound;
    use crate::Solid;

    fn board() -> Solid {
        Solid::new_box(DVec3::ZERO, DVec3::new(1000.0, 200.0, 20.0)).unwrap()
    }

    /// The frame whose Z runs along the solid's X.
    fn along_x() -> DAffine3 {
        DAffine3::from_cols(DVec3::Y, DVec3::Z, DVec3::X, DVec3::ZERO)
    }

    fn length(s: &Solid) -> f64 {
        let (min, max) = s.bounds().unwrap();
        max.x - min.x
    }

    #[test]
    fn a_slab_between_fixed_planes() {
        let s = board().slab(&along_x(), Bound::At(300.0), Bound::At(700.0)).unwrap();
        assert!((length(&s) - 400.0).abs() < 1e-6);
        assert!((s.volume().unwrap() - 400.0 * 200.0 * 20.0).abs() < 1e-3);
    }

    #[test]
    fn open_bounds_run_past_the_solid() {
        let s = board().slab(&along_x(), Bound::Open, Bound::At(250.0)).unwrap();
        assert!((length(&s) - 250.0).abs() < 1e-6);
        let whole = board().slab(&along_x(), Bound::Open, Bound::Open).unwrap();
        assert_eq!(whole.record(), board().record());
    }

    #[test]
    fn shares_of_the_extent() {
        let third = |k: f64| Bound::Extent { fraction: k / 3.0, offset: 0.0 };
        let s = board().slab(&along_x(), third(1.0), third(2.0)).unwrap();
        assert!((length(&s) - 1000.0 / 3.0).abs() < 1e-6);
        // 100 mm pinned from the far end.
        let s = board().slab(&along_x(), Bound::Extent { fraction: 1.0, offset: -100.0 }, Bound::Open).unwrap();
        assert!((length(&s) - 100.0).abs() < 1e-6);
    }

    #[test]
    fn a_slab_named_keeps_its_faces_names() {
        use crate::names::{FaceName, InputNames};
        let names = InputNames::Recipe(Some(crate::Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(1000.0, 200.0, 20.0) }));
        let (s, faces) = board().slab_named(&along_x(), Bound::At(300.0), Bound::Open, &names).unwrap();
        let faces = faces.expect("named");
        assert_eq!(faces.len(), s.record().faces.len());
        // The lower cut, a face of the box under the cut's id; the board's own under the source's.
        let cut = faces.iter().filter(|f| f.iter().any(|t| t.path == [super::SLAB_CUT])).count();
        assert_eq!(cut, 1, "{faces:?}");
        assert!(faces.iter().flatten().all(|t| matches!(t.face, FaceName::Face(_) | FaceName::Bottom | FaceName::Top | FaceName::Side(_))));
        assert!(faces.iter().filter(|f| f.iter().any(|t| t.path.first() == Some(&super::SLAB_SOURCE))).count() >= 5);
    }

    /// Its box in a frame's axes read without transforming it, where that is exact, is the
    /// transformed solid's: along its own axes reordered, a box turned askew, a cylinder askew
    /// (transformed then).
    #[test]
    fn its_box_in_a_frame_is_the_transformed_solid_s() {
        let askew =
            DAffine3::from_rotation_translation(glam::DQuat::from_euler(glam::EulerRot::XYZ, 0.3, -0.7, 1.1), DVec3::new(40.0, -25.0, 7.0));
        let cylinder = Solid::new_cylinder(DVec3::ZERO, 150.0, 400.0).unwrap();
        for (s, frame) in [(board(), along_x()), (board(), askew), (cylinder, askew)] {
            let (lo, hi) = s.bounds_in(&frame).unwrap();
            let (want_lo, want_hi) = s.transformed(&frame.inverse()).unwrap().bounds().unwrap();
            assert!(lo.abs_diff_eq(want_lo, 1e-6) && hi.abs_diff_eq(want_hi, 1e-6), "{lo} {hi} against {want_lo} {want_hi}");
        }
    }

    /// A slab named by the map of an earlier task of its job, which gave none: refused, not named
    /// by its faces' ranks; an empty source has none to give.
    #[test]
    fn a_slab_named_by_a_map_never_given_is_refused() {
        use crate::{EARLIER, Job, Primitive, SlabNames, Task};
        let slab = |primitive: Primitive| Job {
            inputs: Vec::new(),
            tasks: vec![
                Task::Primitive { primitive, placement: DAffine3::IDENTITY },
                Task::Slab {
                    solid: EARLIER,
                    frame: along_x(),
                    lower: Bound::At(300.0),
                    upper: Bound::Open,
                    names: Some(SlabNames::Earlier),
                },
            ],
        };
        let board = Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(1000.0, 200.0, 20.0) };
        assert!(crate::run(&slab(board)).is_err());
    }

    #[test]
    fn a_slab_missing_the_solid_is_empty() {
        assert!(board().slab(&along_x(), Bound::At(1200.0), Bound::Open).unwrap().is_empty());
        assert!(board().slab(&along_x(), Bound::At(500.0), Bound::At(500.0)).unwrap().is_empty());
    }
}
