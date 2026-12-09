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

#[cfg(feature = "engine")]
mod engine {
    use glam::{DAffine3, DVec3};

    use super::{Bound, THINNEST};
    use crate::{BooleanOp, Error, Result, Solid};

    impl Solid {
        /// What of it lies between `lower` and `upper` along the Z of `frame` (the frame's axes in
        /// the solid's): itself when the slab holds it whole, nothing when it misses it.
        pub fn slab(&self, frame: &DAffine3, lower: Bound, upper: Bound) -> Result<Solid> {
            if self.is_empty() {
                return Ok(self.clone());
            }
            let (min, max) = self.transformed(&frame.inverse())?.bounds()?;
            let margin = ((max - min).length() * 0.1).max(1.0);
            let lo = lower.resolve(min.z, max.z, min.z - margin).max(min.z - margin);
            let hi = upper.resolve(min.z, max.z, max.z + margin).min(max.z + margin);
            if hi - lo <= THINNEST || lo >= max.z - THINNEST || hi <= min.z + THINNEST {
                return Ok(Solid::empty());
            }
            if lo <= min.z && hi >= max.z {
                return Ok(self.clone());
            }
            let origin = DVec3::new(min.x - margin, min.y - margin, lo);
            let size = DVec3::new(max.x - min.x + 2.0 * margin, max.y - min.y + 2.0 * margin, hi - lo);
            let cutter = Solid::new_box(origin, size)?.transformed(frame)?;
            match self.boolean(&cutter, BooleanOp::Intersection) {
                Err(Error::Empty(_)) => Ok(Solid::empty()),
                r => r,
            }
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
    fn a_slab_missing_the_solid_is_empty() {
        assert!(board().slab(&along_x(), Bound::At(1200.0), Bound::Open).unwrap().is_empty());
        assert!(board().slab(&along_x(), Bound::At(500.0), Bound::At(500.0)).unwrap().is_empty());
    }
}
