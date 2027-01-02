//! What solids placed in the world measure together — lengths, areas, volume, mass —, from the kernel's
//! measures kept with each (docs/model/kernel.md#measures): the measuring tools' and the entity
//! info's (docs/tools/measure-size.md).

use std::sync::Arc;

use glam::DAffine3;
use skraft_kernel::Solid;
use skraft_model::{Document, FastMap, FastSet, Id, cutlist};

use crate::DisplayScene;

/// What measures something in the world: a solid placed, or one face or edge of it.
#[derive(Clone, Debug)]
pub(crate) struct Measured {
    /// The part it is, or is a body of.
    pub part: Id,
    pub shape: Arc<Solid>,
    pub to_world: DAffine3,
    pub of: Of,
}

/// What of a solid is measured: all of it, or a face or an edge (index in its record).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Of {
    Whole,
    Face(u32),
    Edge(u32),
}

/// What a piece, or several, measure.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Size {
    /// Of edges.
    pub length: f64,
    /// Of faces.
    pub area: f64,
    pub volume: f64,
    pub mass: Option<f64>,
}

impl Measured {
    /// Could the kernel not measure it (`unmeasured`: the solids it failed on)?
    pub fn failed(&self, unmeasured: &[Arc<Solid>]) -> bool {
        let here = self.shape.known_measures().is_some_and(|m| match self.of {
            Of::Whole => m.volume.is_none() || m.faces.iter().any(Option::is_none),
            Of::Face(f) => m.faces.get(f as usize).is_none_or(Option::is_none),
            Of::Edge(e) => m.edges.get(e as usize).is_none_or(Option::is_none),
        });
        here || unmeasured.iter().any(|s| Arc::ptr_eq(s, &self.shape))
    }

    /// What it measures in the world, once known.
    fn size(&self, doc: &Document, scene: &DisplayScene) -> Option<Size> {
        // A part may be placed scaled, the same every way.
        let scale = self.to_world.matrix3.determinant().abs().cbrt();
        let m = self.shape.known_measures()?;
        match self.of {
            Of::Whole => {}
            Of::Face(f) => return Some(Size { area: (*m.faces.get(f as usize)?)? * scale * scale, ..Default::default() }),
            Of::Edge(e) => return Some(Size { length: (*m.edges.get(e as usize)?)? * scale, ..Default::default() }),
        }
        let area = m.faces.iter().copied().sum::<Option<f64>>()? * scale * scale;
        let volume = m.volume? * scale.powi(3);
        let part = doc.part(self.part).ok()?;
        let mass = scene.box_of(&self.shape).and_then(|(lo, hi)| cutlist::mass_of(doc, part, ((hi - lo) * scale).to_array(), volume));
        Some(Size { area, volume, mass, ..Default::default() })
    }

    /// Have all of `pieces`, whole solids, a mass: their materials give a density there?
    pub fn weigh(pieces: &[Measured], doc: &Document, scene: &DisplayScene) -> bool {
        let mut seen = FastSet::default();
        let first = pieces.iter().filter(|p| seen.insert(p.part));
        let weighs = |p: &Measured| {
            let (lo, hi) = scene.box_of(&p.shape)?;
            cutlist::mass_of(doc, doc.part(p.part).ok()?, (hi - lo).to_array(), 1.0)
        };
        !pieces.is_empty() && first.map(weighs).all(|m| m.is_some())
    }

    /// The total of `pieces`: none while one is not known. Their mass only when each has one.
    pub fn total(pieces: &[Measured], doc: &Document, scene: &DisplayScene) -> Option<Size> {
        // The copies of a part measure the same, placed at the same scale.
        let mut known: FastMap<(usize, u64), Size> = Default::default();
        let mut sum = Size { mass: Some(0.0), ..Default::default() };
        for p in pieces {
            let key = (Arc::as_ptr(&p.shape) as usize, p.to_world.matrix3.determinant().abs().to_bits());
            let s = match known.get(&key).filter(|_| p.of == Of::Whole) {
                Some(s) => *s,
                None => {
                    let s = p.size(doc, scene)?;
                    known.insert(key, s);
                    s
                }
            };
            sum = Size {
                length: sum.length + s.length,
                area: sum.area + s.area,
                volume: sum.volume + s.volume,
                mass: sum.mass.zip(s.mass).map(|(a, b)| a + b),
            };
        }
        (!pieces.is_empty()).then_some(sum)
    }
}
