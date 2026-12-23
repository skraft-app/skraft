//! A part seen flat as a file of closed contours by layer, a DXF or an SVG (docs/io/flat-export.md):
//! made of its [`Projection`] as a
//! [`FlatLayout`] says, without the kernel.

mod dxf;
mod layout;
mod svg;

use std::f64::consts::{PI, TAU};

use glam::DVec2;

use crate::LengthUnit;
use crate::profile::Side;
use crate::projection::{Machining, Projection, loop_bounds, loop_points, side};
use crate::record::Loop2;

pub use layout::{DEPTH, DIAMETER, FlatFormat, FlatLayout, LineStyle, Rgb};

/// How far the segments standing for a curve that is no arc run from it (mm).
const SAG: f64 = 0.01;
/// The part's text, at most this high (mm).
const TEXT: f64 = 10.0;

/// A corner of a contour, and the bulge of what goes from it to the next: none when straight, an
/// arc's quarter tangent otherwise.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vertex {
    pub at: DVec2,
    pub bulge: f64,
}

/// A closed contour.
#[derive(Clone, Debug, PartialEq)]
pub enum Contour {
    Circle { centre: DVec2, radius: f64 },
    Path(Vec<Vertex>),
}

/// What is filled as one: a contour, those of its holes.
#[derive(Clone, Debug, PartialEq)]
pub struct Area {
    pub contours: Vec<Contour>,
    /// Under the part's top (mm).
    pub depth: f64,
}

/// A line of text, centred on a point.
#[derive(Clone, Debug, PartialEq)]
pub struct Text {
    pub at: DVec2,
    /// Its capitals' (mm).
    pub height: f64,
    pub text: String,
}

/// The lines of one name and one look. Two layers may share a name, not their colours.
#[derive(Clone, Debug, PartialEq)]
pub struct Layer {
    pub name: String,
    pub stroke: Option<Rgb>,
    pub fill: Option<Rgb>,
    pub areas: Vec<Area>,
    pub texts: Vec<Text>,
}

/// What a flat file holds, in mm, Y up, its origin where asked.
#[derive(Clone, Debug, PartialEq)]
pub struct FlatDrawing {
    /// In the order they are drawn, each over the ones before it; none empty.
    pub layers: Vec<Layer>,
    /// What all of it covers.
    pub bounds: (DVec2, DVec2),
    format: FlatFormat,
    unit: LengthUnit,
    depth_to_z: bool,
}

impl Contour {
    fn of(l: &Loop2, origin: DVec2) -> Contour {
        let mut path = Vec::new();
        for s in &l.segs {
            match side(s) {
                Some(Side::Arc { c, r, sweep, .. }) if sweep.abs() > TAU - 1e-9 => {
                    return Contour::Circle { centre: c - origin, radius: r };
                }
                Some(arc @ Side::Arc { sweep, .. }) => {
                    // At most half a turn each: beyond, a bulge grows without bound.
                    let n = if sweep.abs() > PI { 2 } else { 1 };
                    let bulge = crate::profile::bulge_of(sweep / f64::from(n));
                    path.extend((0..n).map(|k| Vertex { at: arc.at(f64::from(k) / f64::from(n)) - origin, bulge }));
                }
                Some(line) => path.push(Vertex { at: line.at(0.0) - origin, bulge: 0.0 }),
                None => {
                    let curve = loop_points(&Loop2 { segs: vec![*s] }, SAG);
                    path.extend(curve.into_iter().map(|p| Vertex { at: p - origin, bulge: 0.0 }));
                }
            }
        }
        Contour::Path(path)
    }
}

impl FlatDrawing {
    /// The projection from `origin` (in its axes), laid out as `layout` says: its outline, what is
    /// cleared from the shallowest to the deepest — what the tool runs over, a bore a circle
    /// each —, what has no one depth, then what runs through, `text` last. Filled, what is deeper
    /// is so seen.
    pub fn new(p: &Projection, origin: DVec2, layout: &FlatLayout, text: &str) -> FlatDrawing {
        let mut d = FlatDrawing {
            layers: Vec::new(),
            bounds: (DVec2::INFINITY, DVec2::NEG_INFINITY),
            format: layout.format,
            unit: layout.unit,
            depth_to_z: layout.depth_to_z,
        };
        for r in &p.outline {
            // Its holes are what runs through.
            d.add(&layout.outline, None, 0.0, origin, std::iter::once(&r.outer));
        }
        let (through, mut blind): (Vec<_>, Vec<_>) = p.machinings.iter().partition(|m| m.through);
        blind.sort_by(|a, b| a.depth.total_cmp(&b.depth));
        let machined = |d: &mut FlatDrawing, machinings: Vec<&Machining>| {
            for m in machinings {
                let depth = if m.through { p.thickness } else { m.depth };
                for c in &m.cuts {
                    let diameter = c.bore.as_ref().map(|b| 2.0 * b.radius);
                    d.add(layout.cut(m.through, diameter.is_some()), diameter, depth, origin, c.region.loops());
                }
            }
        };
        machined(&mut d, blind);
        let shaped =
            (p.slopes.iter().map(|s| &s.region)).chain(p.cones.iter().map(|c| &c.region)).chain(p.rounds.iter().map(|r| &r.region));
        for region in shaped {
            d.add(&layout.shaped, None, 0.0, origin, region.loops());
        }
        machined(&mut d, through);
        if let Some((lo, hi)) = p.bounds().filter(|_| layout.text.written && !text.is_empty()) {
            let size = hi - lo;
            // Within the outline: a letter is some seven tenths as wide as it is high.
            let height = (size.y / 3.0).min(size.x / (0.8 * text.chars().count() as f64)).min(TEXT);
            let text = Text { at: (lo + hi) / 2.0 - origin, height, text: text.to_owned() };
            d.layer(&layout.text, None, 0.0).texts.push(text);
            d.bounds = (d.bounds.0.min(lo - origin), d.bounds.1.max(hi - origin));
        }
        if d.layers.is_empty() {
            d.bounds = (DVec2::ZERO, DVec2::ZERO);
        }
        d
    }

    /// The layer of `style`, for a machining of this diameter and depth: the one there is, or a
    /// new one over the others.
    fn layer(&mut self, style: &LineStyle, diameter: Option<f64>, depth: f64) -> &mut Layer {
        let told = |mm: f64| told(mm, self.unit);
        let name = style.name.replace(DEPTH, &told(depth)).replace(DIAMETER, &diameter.map(told).unwrap_or_default());
        let name = layer_name(&name);
        let same = |l: &Layer| l.name == name && l.stroke == style.stroke && l.fill == style.fill;
        let at = self.layers.iter().position(same).unwrap_or_else(|| {
            self.layers.push(Layer { name, stroke: style.stroke, fill: style.fill, areas: vec![], texts: vec![] });
            self.layers.len() - 1
        });
        &mut self.layers[at]
    }

    fn add<'a>(&mut self, style: &LineStyle, diameter: Option<f64>, depth: f64, origin: DVec2, loops: impl Iterator<Item = &'a Loop2>) {
        if !style.written {
            return;
        }
        let contours = loops
            .map(|l| {
                let (lo, hi) = loop_bounds(l);
                self.bounds = (self.bounds.0.min(lo - origin), self.bounds.1.max(hi - origin));
                Contour::of(l, origin)
            })
            .collect();
        self.layer(style, diameter, depth).areas.push(Area { contours, depth });
    }

    pub fn to_file(&self) -> Vec<u8> {
        match self.format {
            FlatFormat::Dxf => dxf::write(self),
            FlatFormat::Svg => svg::write(self),
        }
        .into_bytes()
    }
}

impl Projection {
    /// What its outline covers; none when there is none.
    pub fn bounds(&self) -> Option<(DVec2, DVec2)> {
        self.outline.iter().map(|r| loop_bounds(&r.outer)).reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))
    }

    /// How many bores, pockets and cutouts (what runs through and is no bore) its machinings are.
    pub fn machinings_told(&self) -> [usize; 3] {
        let cuts = self.machinings.iter().flat_map(|m| m.cuts.iter().map(|c| (c.bore.is_some(), m.through)));
        cuts.fold([0; 3], |[bores, pockets, cutouts], cut| match cut {
            (true, _) => [bores + 1, pockets, cutouts],
            (_, true) => [bores, pockets, cutouts + 1],
            _ => [bores, pockets + 1, cutouts],
        })
    }
}

/// A length in a layer's name, in the file's unit: a decimal at least, three at most in
/// millimetres.
fn told(mm: f64, unit: LengthUnit) -> String {
    let s = number(mm / unit.mm(), 3 + finer(unit));
    if s.contains('.') { s } else { s + ".0" }
}

/// A name every reader takes: letters without accents, digits, `.`, `_` and `-`; the DXF's own
/// layer when nothing is left.
fn layer_name(name: &str) -> String {
    let plain = |c: char| if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') { c } else { '_' };
    // Folded apart: the capitals typed are kept.
    let fold = |c: char| {
        let folded = skraft_i18n::fold(c.encode_utf8(&mut [0; 4]));
        if c.is_uppercase() { folded.to_uppercase() } else { folded }
    };
    let name: String = name.trim().chars().flat_map(|c| fold(c).chars().collect::<Vec<_>>()).map(plain).collect();
    if name.is_empty() { "0".to_owned() } else { name }
}

/// The decimals to add to a number's in millimetres for it to be as exact in `unit`.
fn finer(unit: LengthUnit) -> usize {
    match unit {
        LengthUnit::Millimeter => 0,
        LengthUnit::Centimeter => 1,
        LengthUnit::Inch => 2,
        LengthUnit::Meter | LengthUnit::Foot => 3,
    }
}

/// A number as the files write it: at most `decimals`, never `-0`.
fn number(x: f64, decimals: usize) -> String {
    let s = format!("{x:.decimals$}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".to_owned() } else { s.to_owned() }
}

#[cfg(test)]
mod tests {
    use super::layer_name;

    #[test]
    fn a_layer_is_named_without_accents_nor_spaces() {
        assert_eq!(layer_name("Durchgängig groß"), "Durchgangig_gross");
        assert_eq!(layer_name("Évidé_11.0"), "Evide_11.0");
        assert_eq!(layer_name("TOURILLON 5"), "TOURILLON_5");
        assert_eq!(layer_name("  "), "0");
    }
}
