//! What a solid measures (docs/model/kernel.md#measures): the volume it holds, the area of each of
//! its faces, the length of each of its edges. Exact geometry, integrated by the kernel away from the
//! interface ([`crate::Task::Measure`]), then kept with the solid.

use serde::{Deserialize, Serialize};

use crate::Solid;
#[cfg(feature = "engine")]
use crate::{Error, Result};

/// How near the integrals come (relative).
#[cfg(feature = "engine")]
const ACCURACY: f64 = 1e-6;

/// A solid's measures, in its own axes.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Measures {
    /// mm³; none when the kernel cannot tell it.
    pub volume: Option<f64>,
    /// By face, in the record's order, its area (mm²); none for one the kernel cannot measure.
    pub faces: Vec<Option<f64>>,
    /// By edge, alike, its length (mm).
    pub edges: Vec<Option<f64>>,
}

impl Solid {
    /// Its measures if the kernel has taken them, here or in a worker
    /// ([`Solid::keep_measures`]). Never computes.
    pub fn known_measures(&self) -> Option<&Measures> {
        self.measured.all.get().map(|m| &**m)
    }

    /// Keeps the measures a worker took on this solid.
    pub fn keep_measures(&self, m: Measures) {
        self.measured.all.get_or_init(|| std::sync::Arc::new(m));
    }

    /// Its measures, taken once.
    #[cfg(feature = "engine")]
    pub fn measures(&self) -> Result<Measures> {
        if let Some(m) = self.known_measures() {
            return Ok(m.clone());
        }
        let m = if self.is_empty() { Measures { volume: Some(0.0), ..Default::default() } } else { self.measure()? };
        self.keep_measures(m.clone());
        Ok(m)
    }

    #[cfg(feature = "engine")]
    fn measure(&self) -> Result<Measures> {
        let volume = self.volume().ok();
        crate::engine::guarded("measures", || {
            let refused = |e: solidcore_ops::Error| Error::Kernel { call: "measures".into(), message: format!("{e:?}") };
            let (body, order) = solidcore_ops::Body::from_record(&self.record, true).map_err(refused)?;
            let faces = (0..self.record.faces.len()).map(|i| Some(body.face_area(&order, i, ACCURACY).ok()?.abs())).collect();
            let edges = (0..self.record.edges.len()).map(|i| body.edge_length(&order, i, ACCURACY).ok()).collect();
            Ok(Measures { volume, faces, edges })
        })
    }
}
