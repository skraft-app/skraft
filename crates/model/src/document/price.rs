//! Prices and densities of a material's or a covering's type, at its standards
//! (docs/decisions/0064-material-standards-and-parts-list-groups.md): given in any of
//! OpenCutList's units, a default and values by standard key, and always brought to a value per
//! cubic millimetre of stock — OpenCutList's `std_prices`, `std_volumic_masses`, `_uv_to_inch3`.

use serde::{Deserialize, Serialize};

/// What a price or a density is given per.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Per {
    /// Cubic metre.
    #[default]
    M3,
    /// Cubic foot.
    Ft3,
    /// Board foot (« fbm »: 144 cubic inches).
    #[serde(rename = "fbm")]
    BoardFoot,
    M2,
    Ft2,
    M,
    Ft,
    /// The piece of stock: a sheet, a bar.
    Piece,
}

impl Per {
    pub const ALL: [Per; 8] = [Per::M3, Per::Ft3, Per::BoardFoot, Per::M2, Per::Ft2, Per::M, Per::Ft, Per::Piece];

    /// A value per this unit, as one per mm³ of a stock `thickness` × `width` × `length` (mm),
    /// as OpenCutList's `_uv_to_inch3`: per area divided by the thickness, per length by the
    /// section, per piece by the stock's volume. None when a dimension it needs is not known.
    pub fn per_mm3(self, value: f64, thickness: Option<f64>, width: Option<f64>, length: Option<f64>) -> Option<f64> {
        const FT: f64 = 304.8;
        const IN: f64 = 25.4;
        let known = |x: Option<f64>| x.filter(|x| x.is_finite() && *x > 0.0);
        Some(match self {
            Per::M3 => value / 1e9,
            Per::Ft3 => value / (FT * FT * FT),
            Per::BoardFoot => value / (144.0 * IN * IN * IN),
            Per::M2 => value / 1e6 / known(thickness)?,
            Per::Ft2 => value / (FT * FT) / known(thickness)?,
            Per::M => value / 1e3 / (known(thickness)? * known(width)?),
            Per::Ft => value / FT / (known(thickness)? * known(width)?),
            Per::Piece => value / (known(thickness)? * known(width)? * known(length)?),
        })
    }
}

/// A mass's unit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MassUnit {
    #[default]
    Kg,
    Lb,
}

impl MassUnit {
    pub fn kg(self, value: f64) -> f64 {
        match self {
            MassUnit::Kg => value,
            MassUnit::Lb => value * 0.453_592_37,
        }
    }
}

/// A price, in the document's currency, per `per`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Price {
    pub amount: f64,
    pub per: Per,
}

/// A density: a mass in `mass` per `per`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Density {
    pub value: f64,
    #[serde(default)]
    pub mass: MassUnit,
    pub per: Per,
}

/// A standard a value is given at: a thickness (a sheet's, solid wood's), a section (a
/// profile's), a width (an edge's), a format (a sheet's or a veneer's), a length (a profile's,
/// an edge's); mm.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Std {
    Thickness(f64),
    Section([f64; 2]),
    Width(f64),
    Format([f64; 2]),
    Length(f64),
}

impl Std {
    fn near(&self, other: &Std, tolerance: f64) -> bool {
        let close = |a: f64, b: f64| (a - b).abs() <= tolerance;
        match (self, other) {
            (Std::Thickness(a), Std::Thickness(b)) | (Std::Width(a), Std::Width(b)) | (Std::Length(a), Std::Length(b)) => close(*a, *b),
            (Std::Section(a), Std::Section(b)) | (Std::Format(a), Std::Format(b)) => close(a[0], b[0]) && close(a[1], b[1]),
            _ => false,
        }
    }

    fn is_valid(&self) -> bool {
        let ok = |x: f64| x.is_finite() && x > 0.0;
        match self {
            Std::Thickness(x) | Std::Width(x) | Std::Length(x) => ok(*x),
            Std::Section([a, b]) | Std::Format([a, b]) => ok(*a) && ok(*b),
        }
    }
}

/// A value at a standard key: its first part, and maybe a second (a sheet's thickness, then
/// its format).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AtStd<V> {
    pub key: Std,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub then: Option<Std>,
    pub value: V,
}

/// Values at a type's standards: a default, then values by standard key.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Rated<V> {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<V>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub by_std: Vec<AtStd<V>>,
}

impl<V> Default for Rated<V> {
    fn default() -> Self {
        Rated { default: None, by_std: Vec::new() }
    }
}

impl<V> Rated<V> {
    pub fn is_empty(&self) -> bool {
        self.default.is_none() && self.by_std.is_empty()
    }

    /// The value at `key` (then `then`), `tolerance` near: the full key's, else its first
    /// part's alone, else the default — OpenCutList's `_get_std_price`.
    pub fn get(&self, key: Std, then: Option<Std>, tolerance: f64) -> Option<&V> {
        let at = |then: Option<Std>| {
            self.by_std.iter().find(|e| {
                e.key.near(&key, tolerance)
                    && match (&e.then, &then) {
                        (None, None) => true,
                        (Some(a), Some(b)) => a.near(b, tolerance),
                        _ => false,
                    }
            })
        };
        then.and_then(|t| at(Some(t))).or_else(|| at(None)).map(|e| &e.value).or(self.default.as_ref())
    }

    /// Sets the value at `key` (then `then`): none takes it off.
    pub fn set(&mut self, key: Std, then: Option<Std>, value: Option<V>) {
        self.by_std.retain(|e| !(e.key.near(&key, 0.0) && e.then.map(|t| then.is_some_and(|u| t.near(&u, 0.0))).unwrap_or(then.is_none())));
        if let Some(value) = value {
            self.by_std.push(AtStd { key, then, value });
        }
    }
}

impl Rated<Price> {
    /// Its keys well formed, its amounts finite and not negative.
    pub fn is_valid(&self) -> bool {
        let ok = |p: &Price| p.amount.is_finite() && p.amount >= 0.0;
        self.default.as_ref().is_none_or(ok)
            && self.by_std.iter().all(|e| e.key.is_valid() && e.then.is_none_or(|t| t.is_valid()) && ok(&e.value))
    }
}

impl Rated<Density> {
    pub fn is_valid(&self) -> bool {
        let ok = |d: &Density| d.value.is_finite() && d.value >= 0.0;
        self.default.as_ref().is_none_or(ok)
            && self.by_std.iter().all(|e| e.key.is_valid() && e.then.is_none_or(|t| t.is_valid()) && ok(&e.value))
    }
}

/// What a material's or a covering's type is priced and weighed by.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Rates {
    #[serde(default, skip_serializing_if = "Rated::is_empty")]
    pub prices: Rated<Price>,
    #[serde(default, skip_serializing_if = "Rated::is_empty")]
    pub densities: Rated<Density>,
}

impl Rates {
    pub fn is_empty(&self) -> bool {
        self.prices.is_empty() && self.densities.is_empty()
    }

    pub fn is_valid(&self) -> bool {
        self.prices.is_valid() && self.densities.is_valid()
    }
}

impl Rates {
    /// The price per mm³ of stock at `key` (then `then`), `tolerance` near, the stock's
    /// `thickness` × `width` × `length` (those known), in the document's currency.
    pub fn price_per_mm3(&self, key: Std, then: Option<Std>, tolerance: f64, stock: [Option<f64>; 3]) -> Option<f64> {
        let p = self.prices.get(key, then, tolerance)?;
        p.per.per_mm3(p.amount, stock[0], stock[1], stock[2])
    }

    /// The mass per mm³ (kg) of stock at `key`, as [`Rates::price_per_mm3`].
    pub fn kg_per_mm3(&self, key: Std, then: Option<Std>, tolerance: f64, stock: [Option<f64>; 3]) -> Option<f64> {
        let d = self.densities.get(key, then, tolerance)?;
        d.per.per_mm3(d.mass.kg(d.value), stock[0], stock[1], stock[2])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_is_found_by_its_full_key_its_first_part_or_the_default() {
        let price = |amount| Price { amount, per: Per::M2 };
        let mut rated = Rated { default: Some(price(10.0)), by_std: Vec::new() };
        rated.set(Std::Thickness(18.0), None, Some(price(20.0)));
        rated.set(Std::Thickness(18.0), Some(Std::Format([2500.0, 1250.0])), Some(price(25.0)));
        let get = |key, then| rated.get(key, then, 0.5).map(|p| p.amount);
        assert_eq!(get(Std::Thickness(18.0), Some(Std::Format([2500.0, 1250.0]))), Some(25.0), "the full key");
        assert_eq!(get(Std::Thickness(17.8), Some(Std::Format([2440.0, 1220.0]))), Some(20.0), "its thickness alone");
        assert_eq!(get(Std::Thickness(22.0), None), Some(10.0), "the default");
        rated.set(Std::Thickness(18.0), None, None);
        assert_eq!(rated.get(Std::Thickness(18.0), None, 0.5).map(|p| p.amount), Some(10.0), "taken off");
        assert_eq!(rated.by_std.len(), 1);
    }

    #[test]
    fn every_unit_brought_to_a_value_per_cubic_millimetre() {
        let close = |a: Option<f64>, b: f64| a.is_some_and(|a| (a - b).abs() < 1e-12 * b.abs().max(1.0));
        // A sheet 18 thick, 2500 × 1250: 56.25 dm³.
        let (t, w, l) = (Some(18.0), Some(1250.0), Some(2500.0));
        let volume = 18.0 * 1250.0 * 2500.0;
        assert!(close(Per::M3.per_mm3(900.0, t, w, l), 900.0 / 1e9));
        assert!(close(Per::M2.per_mm3(18.0, t, w, l), 18.0 / 1e6 / 18.0), "per m² divided by the thickness");
        assert!(close(Per::M.per_mm3(5.0, t, w, l), 5.0 / 1e3 / (18.0 * 1250.0)), "per metre by the section");
        assert!(close(Per::Piece.per_mm3(56.25, t, w, l), 56.25 / volume), "per piece by the stock's volume");
        assert!(close(Per::BoardFoot.per_mm3(1.0, t, w, l), 1.0 / (144.0 * 25.4f64.powi(3))));
        assert_eq!(Per::Piece.per_mm3(1.0, t, None, l), None, "a format needed");
        assert_eq!(MassUnit::Lb.kg(1.0), 0.453_592_37);
    }
}
