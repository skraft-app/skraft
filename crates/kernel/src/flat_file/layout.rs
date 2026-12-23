//! How a flat file is laid out (docs/decisions/0095-flat-files-laid-out-line-by-line.md): its
//! format, its unit, and for each kind of line whether it is written, on which layer, in which
//! colours.

use serde::{Deserialize, Serialize};

use crate::LengthUnit;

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
    pub const ALL: [FlatFormat; 2] = [FlatFormat::Dxf, FlatFormat::Svg];

    pub fn extension(self) -> &'static str {
        match self {
            FlatFormat::Dxf => "dxf",
            FlatFormat::Svg => "svg",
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
    /// The one its numbers are in.
    pub unit: LengthUnit,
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
    /// A cutting diagram's only, as the two below: the sheet's edge.
    pub sheet: LineStyle,
    /// The offcuts kept.
    pub offcut: LineStyle,
    /// The saw's cuts, a line each in the middle of its kerf.
    pub cut: LineStyle,
}

impl FlatLayout {
    /// How a machining's cut is written.
    pub fn machining(&self, through: bool, bore: bool) -> &LineStyle {
        match (through, bore) {
            (true, true) => &self.through_bore,
            (true, false) => &self.through,
            (false, true) => &self.bore,
            (false, false) => &self.pocket,
        }
    }
}
