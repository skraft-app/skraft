//! The cutting plans' settings (docs/decisions/0066-cutting-plans-in-the-parts-list.md): per
//! group — its material and standard dimension —, kept in the document.

use serde::{Deserialize, Serialize};

use crate::document::{Document, Id, StdDim};

/// Which way the first cuts of a sheet run.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FirstCuts {
    #[default]
    Any,
    AcrossLength,
    AcrossWidth,
}

/// A format of the material, as the plan takes it: offered or not, how many when limited.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct FormatUse {
    /// The format: a sheet's length × width, a bar's length (`[length, 0]`), mm.
    pub size: [f64; 2],
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub off: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copies: Option<u32>,
}

/// An offcut on the shelf, free: a sheet's length × width, a bar's length (`[length, 0]`), mm.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ShelfOffcut {
    pub size: [f64; 2],
    pub copies: u32,
}

/// A group's plan settings (decision 0063's criteria): mm.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CuttingSettings {
    /// The saw's kerf.
    pub kerf: f64,
    /// What is cut off every edge of a sheet, each end of a bar.
    pub trim: f64,
    /// A sheet's stages of cuts; none: no limit.
    pub stages: Option<u32>,
    pub first_cuts: FirstCuts,
    /// The smallest offcut worth keeping (a bar's: its first value); none: the stock alone counts.
    pub keep: Option<[f64; 2]>,
    /// The material's formats as the plan takes them; one not listed is offered, as many as
    /// needed.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub formats: Vec<FormatUse>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub offcuts: Vec<ShelfOffcut>,
}

impl Default for CuttingSettings {
    /// A panel saw's: a kerf of 3.2, a trim of 10, three stages, every offcut kept (decision
    /// 0063); the user's preferences give a new group's own.
    fn default() -> Self {
        CuttingSettings {
            kerf: 3.2,
            trim: 10.0,
            stages: Some(3),
            first_cuts: FirstCuts::Any,
            keep: Some([0.0, 0.0]),
            formats: Vec::new(),
            offcuts: Vec::new(),
        }
    }
}

impl CuttingSettings {
    /// Its lengths finite and not negative, its stages one at least, its quantities one at least.
    pub fn is_valid(&self) -> bool {
        let ok = |x: f64| x.is_finite() && x >= 0.0;
        ok(self.kerf)
            && ok(self.trim)
            && self.stages.is_none_or(|s| s >= 1)
            && self.keep.is_none_or(|[a, b]| ok(a) && ok(b))
            && self.formats.iter().all(|f| f.size.iter().all(|x| ok(*x)) && f.copies.is_none_or(|c| c >= 1))
            && self.offcuts.iter().all(|o| o.size.iter().all(|x| ok(*x)) && o.size[0] > 0.0 && o.copies >= 1)
    }

    #[allow(dead_code)]
    fn format_use(&self, size: [f64; 2]) -> Option<&FormatUse> {
        self.formats.iter().find(|f| (f.size[0] - size[0]).abs() < 1e-6 && (f.size[1] - size[1]).abs() < 1e-6)
    }
}

/// A group's settings in the document: its material and standard dimension.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GroupCutting {
    pub material: Id,
    pub dim: StdDim,
    pub settings: CuttingSettings,
}

fn same(a: StdDim, b: StdDim) -> bool {
    let close = |x: f64, y: f64| (x - y).abs() < 1e-6;
    match (a, b) {
        (StdDim::None, StdDim::None) => true,
        (StdDim::Thickness(x), StdDim::Thickness(y)) => close(x, y),
        (StdDim::Section([a, b]), StdDim::Section([c, d])) => close(a, c) && close(b, d),
        _ => false,
    }
}

impl Document {
    /// The plan settings of the group of `material` at `dim`, when set.
    pub fn cutting(&self, material: Id, dim: StdDim) -> Option<&CuttingSettings> {
        self.cutting.iter().find(|c| c.material == material && same(c.dim, dim)).map(|c| &c.settings)
    }

    /// Sets them, or takes them off (`None`).
    pub(crate) fn set_cutting(&mut self, material: Id, dim: StdDim, settings: Option<CuttingSettings>) {
        self.cutting.retain(|c| !(c.material == material && same(c.dim, dim)));
        if let Some(settings) = settings {
            self.cutting.push(GroupCutting { material, dim, settings });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{History, Operation};

    #[test]
    fn a_groups_settings_are_kept_by_the_document_and_its_file() {
        let mut h = History::new(Document::new());
        let birch = h
            .apply(Operation::AddMaterial { name: "CP Bouleau".into(), color: [1, 2, 3], kind: Some(crate::MaterialKind::Sheet), spec: None })
            .unwrap()
            .material
            .unwrap();
        let settings = CuttingSettings { offcuts: vec![ShelfOffcut { size: [900.0, 400.0], copies: 1 }], ..Default::default() };
        h.apply(Operation::SetCutting { material: birch, dim: StdDim::Thickness(18.0), settings: Some(settings.clone()) }).unwrap();
        assert_eq!(h.document().cutting(birch, StdDim::Thickness(18.0)), Some(&settings));
        assert_eq!(h.document().cutting(birch, StdDim::Thickness(15.0)), None);
        let read = Document::from_json(&h.document().to_json().unwrap()).unwrap();
        assert_eq!(read.cutting(birch, StdDim::Thickness(18.0)), Some(&settings));
        let bad = CuttingSettings { kerf: -1.0, ..Default::default() };
        assert!(h.apply(Operation::SetCutting { material: birch, dim: StdDim::Thickness(18.0), settings: Some(bad) }).is_err());
        h.apply(Operation::DeleteMaterial { material: birch }).unwrap();
        assert!(h.document().cutting.is_empty(), "with its material");
    }
}
