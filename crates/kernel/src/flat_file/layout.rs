//! How a flat file is laid out (docs/decisions/0095-flat-files-laid-out-line-by-line.md): its
//! format, its unit, and for each kind of line whether it is written, on which layer, in which
//! colours.

use serde::{Deserialize, Serialize};

/// A colour, sRGB.
pub type Rgb = [u8; 3];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FlatFormat {
    #[default]
    Dxf,
    Svg,
}

impl FlatFormat {
    pub fn extension(self) -> &'static str {
        match self {
            FlatFormat::Dxf => "dxf",
            FlatFormat::Svg => "svg",
        }
    }
}

/// The unit a file's numbers are in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FlatUnit {
    #[default]
    Millimeter,
    Centimeter,
    Meter,
    Inch,
    Foot,
}

impl FlatUnit {
    pub const ALL: [FlatUnit; 5] = [FlatUnit::Millimeter, FlatUnit::Centimeter, FlatUnit::Meter, FlatUnit::Inch, FlatUnit::Foot];

    /// Millimetres in one.
    pub fn mm(self) -> f64 {
        match self {
            FlatUnit::Millimeter => 1.0,
            FlatUnit::Centimeter => 10.0,
            FlatUnit::Meter => 1000.0,
            FlatUnit::Inch => 25.4,
            FlatUnit::Foot => 304.8,
        }
    }

    /// The decimals to add to a number's in millimetres for it to be as exact in this unit.
    pub(super) fn decimals(self) -> usize {
        match self {
            FlatUnit::Millimeter => 0,
            FlatUnit::Centimeter => 1,
            FlatUnit::Inch => 2,
            FlatUnit::Meter | FlatUnit::Foot => 3,
        }
    }
}

/// How a kind of line is written.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LineStyle {
    pub written: bool,
    /// Its layer's, [`DEPTH`] and [`DIAMETER`] standing for the machining's.
    pub name: String,
    pub stroke: Option<Rgb>,
    /// An SVG's only.
    pub fill: Option<Rgb>,
}

/// In a layer's name: the machining's depth, a bore's diameter.
pub const DEPTH: &str = "{depth}";
pub const DIAMETER: &str = "{diameter}";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FlatLayout {
    pub format: FlatFormat,
    pub unit: FlatUnit,
    /// In a DXF, each contour at its depth in Z, the part's top at 0; else all at 0.
    pub depth_to_z: bool,
    pub outline: LineStyle,
    /// A cutout: what runs right through and is no bore.
    pub through: LineStyle,
    /// A bore right through: another tool than a cutout's makes it.
    pub through_bore: LineStyle,
    /// A blind bore: another tool than a pocket's makes it.
    pub bore: LineStyle,
    pub pocket: LineStyle,
    /// What has no one depth: slopes, countersinks, rounds. To look at, not to machine as it is.
    pub shaped: LineStyle,
    /// The part's name, in its stroke's colour.
    pub text: LineStyle,
}

impl FlatLayout {
    /// How a machining's cut is written.
    pub fn cut(&self, through: bool, bore: bool) -> &LineStyle {
        match (through, bore) {
            (true, true) => &self.through_bore,
            (true, false) => &self.through,
            (false, true) => &self.bore,
            (false, false) => &self.pocket,
        }
    }
}
