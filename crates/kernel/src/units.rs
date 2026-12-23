//! The units of length: the model's, a file's written.

use serde::{Deserialize, Serialize};
use skraft_i18n::t;

/// A unit lengths are shown, or written in a file, in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum LengthUnit {
    #[default]
    Millimeter,
    Centimeter,
    Meter,
    Inch,
    Foot,
}

impl LengthUnit {
    pub const ALL: [LengthUnit; 5] =
        [LengthUnit::Millimeter, LengthUnit::Centimeter, LengthUnit::Meter, LengthUnit::Inch, LengthUnit::Foot];

    /// Millimetres in one unit.
    pub fn mm(self) -> f64 {
        match self {
            LengthUnit::Millimeter => 1.0,
            LengthUnit::Centimeter => 10.0,
            LengthUnit::Meter => 1000.0,
            LengthUnit::Inch => 25.4,
            LengthUnit::Foot => 304.8,
        }
    }

    pub fn symbol(self) -> &'static str {
        match self {
            LengthUnit::Millimeter => "mm",
            LengthUnit::Centimeter => "cm",
            LengthUnit::Meter => "m",
            LengthUnit::Inch => "in",
            LengthUnit::Foot => "ft",
        }
    }

    pub fn name(self) -> String {
        match self {
            LengthUnit::Millimeter => t!("unit.millimeter"),
            LengthUnit::Centimeter => t!("unit.centimeter"),
            LengthUnit::Meter => t!("unit.meter"),
            LengthUnit::Inch => t!("unit.inch"),
            LengthUnit::Foot => t!("unit.foot"),
        }
    }
}
