//! The settings a document carries in its file (docs/io/file-format.md): how it is displayed
//! and the units it is measured in. The app's preferences give the values of new documents.
//!
//! Every field has a default, so a file written before a setting existed still loads.

use glam::DVec3;
use serde::{Deserialize, Serialize};
use skraft_i18n::t;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub display: Display,
    pub units: Units,
    /// How money is written: the materials' prices, the costs, the properties; one currency per
    /// document, each amount alone (docs/model/properties.md#money).
    pub money: Money,
}

/// A document's money: its currency's symbol, as the user types it (« € », « CHF », « zł »), and
/// the decimals of the costs computed. Where the symbol goes, the separators: the system's
/// (`skraft_i18n::money`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Money {
    pub symbol: String,
    /// The decimals a cost is rounded to: [`Money::DECIMALS`].
    pub decimals: usize,
}

impl Default for Money {
    fn default() -> Self {
        Money { symbol: "€".to_owned(), decimals: 2 }
    }
}

impl Money {
    /// The decimals offered.
    pub const DECIMALS: [usize; 2] = [0, 2];

    /// A cost computed, rounded to these decimals: `1 240,00 €`.
    pub fn cost(&self, x: f64) -> String {
        skraft_i18n::money(x, &self.symbol, Some(self.decimals))
    }

    /// A cost without its symbol, which its column's header has.
    pub fn bare_cost(&self, x: f64) -> String {
        skraft_i18n::amount(x, Some(self.decimals))
    }

    /// An amount given, never rounded: `12 €`, `12,50 €`.
    pub fn given(&self, x: f64) -> String {
        skraft_i18n::money(x, &self.symbol, None)
    }

    /// `text` without the symbol before or after it.
    pub(crate) fn without_symbol<'a>(&self, text: &'a str) -> &'a str {
        let text = text.trim();
        let symbol = self.symbol.as_str();
        if symbol.is_empty() {
            return text;
        }
        let same = |s: Option<&str>| s.is_some_and(|s| s.to_lowercase() == symbol.to_lowercase());
        let n = symbol.len();
        if same(text.get(..n)) {
            text[n..].trim()
        } else if let Some(at) = text.len().checked_sub(n).filter(|&at| same(text.get(at..))) {
            text[..at].trim()
        } else {
            text
        }
    }

    /// The symbol of a currency known by its ISO 4217 code; the code itself when its symbol would
    /// not tell it apart (« CAD »).
    pub fn symbol_of(code: &str) -> &str {
        match code {
            "EUR" => "€",
            "USD" => "$",
            "GBP" => "£",
            other => other,
        }
    }
}

/// The display style.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Display {
    pub grid: bool,
    pub axes: bool,
    /// The outline of curved faces (docs/render/look.md).
    pub silhouettes: bool,
    /// How the edges joining two faces tangentially are drawn (docs/render/look.md#tangent-edges).
    pub tangent_edges: TangentEdges,
    /// The section plane, if one was placed; shown while `section_active`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub section: Option<Section>,
    pub section_active: bool,
    /// The construction guides (docs/tools/tape-measure.md): drawn, inferred on and picked only when shown.
    pub guides: bool,
    /// While a part is open or a module edited, the rest of the model is hidden (neither
    /// drawn, picked nor inferred on) instead of faded.
    pub hide_rest_of_model: bool,
    /// While a composition of bodies or a body (its profile) is open, the rest of the part is
    /// hidden (neither drawn, inferred on nor framed) instead of faded.
    pub hide_rest_of_part: bool,
    /// While a part or a composition of bodies is open, its result is drawn whole under its
    /// bodies, instead of its bodies alone (docs/model/opening-a-part.md).
    pub show_result: bool,
    /// The occurrences hidden by the user are drawn faded, picked and inferred on, as if
    /// shown (to find them, show them again).
    pub show_hidden: bool,
    /// X-ray (docs/render/look.md#x-ray): every part drawn see-through, its edges all seen, and points behind
    /// faces inferred on.
    pub xray: bool,
    /// The model lit from the sun, with the shadows it casts (docs/render/look.md#shadows).
    pub shadows: bool,
}

impl Default for Display {
    fn default() -> Self {
        Display {
            grid: false,
            axes: true,
            silhouettes: true,
            tangent_edges: TangentEdges::default(),
            section: None,
            section_active: false,
            guides: true,
            hide_rest_of_model: false,
            hide_rest_of_part: false,
            show_result: false,
            show_hidden: false,
            xray: false,
            shadows: false,
        }
    }
}

impl Display {
    /// The section plane, when it is shown.
    pub fn active_section(&self) -> Option<Section> {
        self.section.filter(|_| self.section_active)
    }
}

/// A section plane, in the model's (root) axes: what lies on the side `normal` points to is
/// cut away from the view (docs/render/look.md).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Section {
    pub origin: DVec3,
    /// Unit.
    pub normal: DVec3,
}

impl Section {
    /// Is the world point `p` cut away?
    pub fn cuts(&self, p: DVec3) -> bool {
        (p - self.origin).dot(self.normal) > 0.0
    }
}

/// How lengths are typed and shown. Lengths are always stored in millimetres.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Units {
    /// The unit of a bare number and of displayed lengths.
    pub length: LengthUnit,
    /// Decimals shown (trailing zeros dropped).
    pub decimals: u8,
    /// The lengths shown are followed by the unit's symbol (`12,5 mm`, else `12,5`).
    pub symbol: bool,
}

impl Default for Units {
    fn default() -> Self {
        Units { length: LengthUnit::Millimeter, decimals: 0, symbol: false }
    }
}

/// How the edges joining two faces tangentially (a round and the faces it meets) are drawn
/// (docs/render/look.md#tangent-edges).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum TangentEdges {
    /// As the other edges.
    Visible,
    /// In a softer ink.
    #[default]
    Soft,
    /// Not drawn.
    Hidden,
}

impl TangentEdges {
    pub const ALL: [TangentEdges; 3] = [TangentEdges::Visible, TangentEdges::Soft, TangentEdges::Hidden];

    pub fn name(self) -> String {
        match self {
            TangentEdges::Visible => t!("prefs.model.tangent_edges_visible"),
            TangentEdges::Soft => t!("prefs.model.tangent_edges_soft"),
            TangentEdges::Hidden => t!("prefs.model.tangent_edges_hidden"),
        }
    }
}

pub use skraft_kernel::LengthUnit;

/// What a shown value rounded away from the real one starts with: `~ 12`, as SketchUp does.
pub const APPROX: &str = "~ ";

/// The precision (mm) of the lengths shown: a micron. A rounded length closer than that to the
/// real one is not marked rounded, and the real one is edited to it — what is closer is float
/// noise (a point picked by a ray is off by about 1e-8 of its distance), not a measure.
const PRECISION: f64 = 1e-3;
const PRECISION_DIGITS: i32 = 3;

/// A mass (kg), in grams under one kilogram: `3,02 kg`, `250 g`.
pub fn mass(kg: f64) -> String {
    sized(kg, &[("kg", 1.0, 1.0), ("g", 1e-3, 0.0)])
}

/// `x` in the first of `units` (its symbol, its size, the least `x` it is used from) it is large
/// enough for, to three decimals at most, fewer the larger the number.
fn sized(x: f64, units: &[(&str, f64, f64)]) -> String {
    // What rounds up to a unit's least is in that unit.
    let (symbol, size, _) = units.iter().find(|u| x.abs() >= u.2 * (1.0 - 1e-6)).unwrap_or(&units[units.len() - 1]);
    let v = x / size;
    let decimals = match v.abs() {
        v if v < 10.0 => 3,
        v if v < 100.0 => 2,
        v if v < 1000.0 => 1,
        _ => 0,
    };
    format!("{} {symbol}", crate::props::plain(v, decimals))
}

impl Units {
    /// Are they imperial (inches or feet)? Totals then in ft², ft³, ft, the app's values in
    /// inches (docs/ui/parts-list.md).
    pub fn is_imperial(&self) -> bool {
        matches!(self.length, LengthUnit::Inch | LengthUnit::Foot)
    }

    /// A length in mm, for display in these units, as the locale writes it: `12,5 cm`
    /// (`12,5` when the symbol is not shown), `~ 12,5 cm` when rounded.
    pub fn format(&self, mm: f64) -> String {
        format!("{}{}", self.number(mm), self.suffix())
    }

    /// A length in mm, to the precision of the lengths shown (for editing it), with its symbol
    /// when shown: `12,346 cm`, never marked rounded.
    pub fn exact(&self, mm: f64) -> String {
        format!("{}{}", self.exact_number(mm), self.suffix())
    }

    /// A box's three sizes, as shown, the symbol once: `600 × 400 × 18 mm`.
    pub fn size3(&self, size: DVec3) -> String {
        format!("{} × {} × {}{}", self.number(size.x), self.number(size.y), self.number(size.z), self.suffix())
    }

    /// Does showing `mm` with these decimals round it?
    pub fn is_rounded(&self, mm: f64) -> bool {
        (self.rounded(mm) * self.length.mm() - mm).abs() > PRECISION
    }

    /// What follows a number shown in these units: ` cm`, or nothing when the symbol is not
    /// shown.
    pub fn suffix(&self) -> String {
        if self.symbol { format!(" {}", self.length.symbol()) } else { String::new() }
    }

    /// A length measured (mm), as [`Units::area`], its unit always written: in these units, or from
    /// one meter in meters: `325 mm`, `1,331 m` (from ten feet in feet in imperial).
    pub fn measured_length(&self, mm: f64) -> String {
        let (large, least) = if self.is_imperial() { (LengthUnit::Foot, 10.0 * 304.8) } else { (LengthUnit::Meter, 1000.0) };
        sized(mm, &[(large.symbol(), large.mm(), least), (self.length.symbol(), self.length.mm(), 0.0)])
    }

    /// An area in mm², in the unit that reads best at its size: `85 mm²`, `240 cm²`, `1,44 m²`
    /// (in², ft² in imperial).
    pub fn area(&self, mm2: f64) -> String {
        const METRIC: [(&str, f64, f64); 3] = [("m²", 1e6, 1e5), ("cm²", 1e2, 1e2), ("mm²", 1.0, 0.0)];
        const IMPERIAL: [(&str, f64, f64); 2] = [("ft²", 304.8 * 304.8, 304.8 * 304.8), ("in²", 25.4 * 25.4, 0.0)];
        sized(mm2, if self.is_imperial() { &IMPERIAL } else { &METRIC })
    }

    /// A volume in mm³, as [`Units::area`]: `640 mm³`, `12 cm³`, `4,32 dm³`, `0,25 m³` (in³,
    /// ft³ in imperial).
    pub fn volume(&self, mm3: f64) -> String {
        const METRIC: [(&str, f64, f64); 4] = [("m³", 1e9, 1e8), ("dm³", 1e6, 1e6), ("cm³", 1e3, 1e3), ("mm³", 1.0, 0.0)];
        const FT3: f64 = 304.8 * 304.8 * 304.8;
        const IMPERIAL: [(&str, f64, f64); 2] = [("ft³", FT3, FT3), ("in³", 25.4 * 25.4 * 25.4, 0.0)];
        sized(mm3, if self.is_imperial() { &IMPERIAL } else { &METRIC })
    }

    /// The number alone, in these units, without needless decimals: `12,5`, `~ 12,5` when
    /// rounded.
    pub fn number(&self, mm: f64) -> String {
        let approx = if self.is_rounded(mm) { APPROX } else { "" };
        skraft_i18n::number(&format!("{approx}{}", self.rounded(mm)))
    }

    /// The number to the precision of the lengths shown (for editing it), never marked
    /// rounded: `12,346`.
    pub fn exact_number(&self, mm: f64) -> String {
        // As many decimals as tell the precision in this unit.
        let p = 10f64.powi(PRECISION_DIGITS + self.length.mm().log10().ceil() as i32);
        let r = (mm / self.length.mm() * p).round() / p;
        let r = if r == 0.0 { 0.0 } else { r }; // no "-0"
        skraft_i18n::number(&r.to_string())
    }

    /// `mm` in these units, to these decimals.
    fn rounded(&self, mm: f64) -> f64 {
        let p = 10f64.powi(self.decimals.min(9) as i32);
        let r = (mm / self.length.mm() * p).round() / p;
        if r == 0.0 { 0.0 } else { r } // no "-0"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measures_take_the_unit_of_their_size() {
        let n = |x: &str| x.to_owned();
        let u = Units::default();
        let number = |s: &str| skraft_i18n::number(s);
        assert_eq!(
            [85.0, 100.0, 60_000.0, 1_440_000.0].map(|a| u.area(a)),
            [n("85 mm²"), n("1 cm²"), n("600 cm²"), format!("{} m²", number("1.44"))]
        );
        assert_eq!(
            [640.0, 12_000.0, 4_320_000.0, 2.5e8].map(|v| u.volume(v)),
            [n("640 mm³"), n("12 cm³"), format!("{} dm³", number("4.32")), format!("{} m³", number("0.25"))]
        );
        assert_eq!(
            [325.0, 1331.33, 25_400.0].map(|l| u.measured_length(l)),
            [n("325 mm"), format!("{} m", number("1.331")), format!("{} m", number("25.4"))]
        );
        let cm = Units { length: LengthUnit::Centimeter, ..u };
        assert_eq!([325.0, 1000.0].map(|l| cm.measured_length(l)), [format!("{} cm", number("32.5")), n("1 m")]);
        // Rounded up to a unit's least, in that unit.
        assert_eq!(u.volume(999_999.999_9), "1 dm³");
        let inches = Units { length: LengthUnit::Inch, ..u };
        assert_eq!((inches.area(25.4 * 25.4 * 12.0), inches.volume(304.8f64.powi(3) * 2.0)), (n("12 in²"), n("2 ft³")));
        assert_eq!([2540.0, 3048.0].map(|l| inches.measured_length(l)), [n("100 in"), n("10 ft")]);
        assert_eq!((mass(3.02), mass(0.25)), (format!("{} kg", number("3.02")), n("250 g")));
    }
}
