//! A part seen flat, or a sheet of them, as a file of contours by layer, a DXF or an SVG
//! (docs/io/flat-export.md): made of [`Projection`]s as a [`FlatLayout`] says, without the kernel.

mod dxf;
mod layout;
mod svg;

use std::f64::consts::{PI, TAU};

use glam::{DAffine2, DVec2};

use crate::LengthUnit;
use crate::profile::Side;
use crate::projection::{Machining, Projection, loop_bounds, loop_points, side};
use crate::record::Loop2;

pub use layout::{DEPTH, DIAMETER, FlatFormat, FlatLayout, LineStyle, Rgb};

/// How far the segments standing for a curve that is no arc run from it (mm).
const SAG: f64 = 0.01;
/// The part's text, at most this high (mm).
const TEXT: f64 = 10.0;

/// The mark of an origin chosen, in an SVG (mm): a Shaper Origin takes a red right triangle for the
/// design's own origin, its right angle there, its short side along X, its long one along Y.
/// OpenCutList's size.
pub const ANCHOR: [DVec2; 3] = [DVec2::ZERO, DVec2::new(5.0, 0.0), DVec2::new(0.0, 10.0)];

/// A corner of a contour, and the bulge of what goes from it to the next: none when straight, an
/// arc's quarter tangent otherwise.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vertex {
    pub at: DVec2,
    pub bulge: f64,
}

/// A contour, closed but for a line.
#[derive(Clone, Debug, PartialEq)]
pub enum Contour {
    Circle {
        centre: DVec2,
        radius: f64,
    },
    Path(Vec<Vertex>),
    /// The one that is not closed: a saw's cut.
    Line([DVec2; 2]),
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
    /// Read upwards.
    pub turned: bool,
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
    /// Its origin marked ([`ANCHOR`]).
    anchored: bool,
}

impl Contour {
    fn rectangle(at: DVec2, size: DVec2) -> Contour {
        let corner = |x: f64, y: f64| Vertex { at: at + size * DVec2::new(x, y), bulge: 0.0 };
        Contour::Path(vec![corner(0.0, 0.0), corner(1.0, 0.0), corner(1.0, 1.0), corner(0.0, 1.0)])
    }

    fn of(l: &Loop2, at: &DAffine2) -> Contour {
        let to = |p: DVec2| at.transform_point2(p);
        // Mirrored, an arc turns the other way.
        let hand = at.matrix2.determinant().signum();
        let mut path = Vec::new();
        for s in &l.segs {
            match side(s) {
                Some(Side::Arc { c, r, sweep, .. }) if sweep.abs() > TAU - 1e-9 => {
                    return Contour::Circle { centre: to(c), radius: r };
                }
                Some(arc @ Side::Arc { sweep, .. }) => {
                    // At most half a turn each: beyond, a bulge grows without bound.
                    let n = if sweep.abs() > PI { 2 } else { 1 };
                    let bulge = crate::profile::bulge_of(sweep / f64::from(n)) * hand;
                    path.extend((0..n).map(|k| Vertex { at: to(arc.at(f64::from(k) / f64::from(n))), bulge }));
                }
                Some(line) => path.push(Vertex { at: to(line.at(0.0)), bulge: 0.0 }),
                None => {
                    let curve = loop_points(&Loop2 { segs: vec![*s] }, SAG);
                    path.extend(curve.into_iter().map(|p| Vertex { at: to(p), bulge: 0.0 }));
                }
            }
        }
        Contour::Path(path)
    }
}

/// A part seen flat, where it lies in a file.
#[derive(Clone, Copy, Debug)]
pub struct Laid<'a> {
    pub part: &'a Projection,
    /// From its axes to the file's: moved, turned by quarters, mirrored or not.
    pub at: DAffine2,
    /// Written in its middle, along its length.
    pub text: &'a str,
}

/// A sheet cut, its lower left corner at the origin.
#[derive(Clone, Debug, Default)]
pub struct Sheet<'a> {
    pub size: DVec2,
    pub parts: Vec<Laid<'a>>,
    /// The offcuts kept: their lower left corner, their size.
    pub offcuts: Vec<(DVec2, DVec2)>,
    /// The saw's cuts, from end to end.
    pub cuts: Vec<[DVec2; 2]>,
}

impl FlatDrawing {
    /// The projection from `origin` (in its axes), laid out as `layout` says; `text`, the part's.
    pub fn new(p: &Projection, origin: DVec2, layout: &FlatLayout, text: &str) -> FlatDrawing {
        let mut d = FlatDrawing::empty(layout);
        d.parts(&[Laid { part: p, at: DAffine2::from_translation(-origin), text }], layout);
        if d.layers.is_empty() {
            d.bounds = (DVec2::ZERO, DVec2::ZERO);
        }
        d
    }

    /// A sheet: its edge, its offcuts, its parts, then its cuts over them.
    pub fn of_sheet(sheet: &Sheet, layout: &FlatLayout) -> FlatDrawing {
        let mut d = FlatDrawing::empty(layout);
        // All of it, whatever is written.
        d.bounds = (DVec2::ZERO, sheet.size);
        d.shape(&layout.sheet, Contour::rectangle(DVec2::ZERO, sheet.size));
        for (at, size) in &sheet.offcuts {
            d.shape(&layout.offcut, Contour::rectangle(*at, *size));
        }
        d.parts(&sheet.parts, layout);
        for cut in &sheet.cuts {
            d.shape(&layout.cut, Contour::Line(*cut));
        }
        d
    }

    fn empty(layout: &FlatLayout) -> FlatDrawing {
        FlatDrawing {
            layers: Vec::new(),
            bounds: (DVec2::INFINITY, DVec2::NEG_INFINITY),
            format: layout.format,
            unit: layout.unit,
            depth_to_z: layout.depth_to_z,
            anchored: false,
        }
    }

    /// The same, its origin marked in an SVG ([`ANCHOR`]); a DXF states its own.
    pub fn anchored(mut self) -> FlatDrawing {
        if self.format == FlatFormat::Svg {
            self.anchored = true;
            for p in ANCHOR {
                self.cover([p, p]);
            }
        }
        self
    }

    /// The parts, a kind of line after the other: their outlines, what is cleared from the
    /// shallowest to the deepest — what the tool runs over, a bore a circle each —, what has no
    /// one depth, then what runs through, the texts last. Filled, what is deeper is so seen.
    fn parts(&mut self, parts: &[Laid], layout: &FlatLayout) {
        for l in parts {
            for r in &l.part.outline {
                // Its holes are what runs through.
                self.add(&layout.outline, None, 0.0, &l.at, std::iter::once(&r.outer));
            }
        }
        let machinings = parts.iter().flat_map(|l| l.part.machinings.iter().map(move |m| (l, m)));
        let (through, mut blind): (Vec<_>, Vec<_>) = machinings.partition(|(_, m)| m.through);
        blind.sort_by(|a, b| a.1.depth.total_cmp(&b.1.depth));
        let machined = |d: &mut FlatDrawing, machinings: Vec<(&Laid, &Machining)>| {
            for (l, m) in machinings {
                let depth = if m.through { l.part.thickness } else { m.depth };
                for c in &m.cuts {
                    let diameter = c.bore.as_ref().map(|b| 2.0 * b.radius);
                    d.add(layout.machining(m.through, diameter.is_some()), diameter, depth, &l.at, c.region.loops());
                }
            }
        };
        machined(self, blind);
        for l in parts {
            let p = l.part;
            let shaped =
                (p.slopes.iter().map(|s| &s.region)).chain(p.cones.iter().map(|c| &c.region)).chain(p.rounds.iter().map(|r| &r.region));
            for region in shaped {
                self.add(&layout.shaped, None, 0.0, &l.at, region.loops());
            }
        }
        machined(self, through);
        for l in parts.iter().filter(|l| layout.text.written && !l.text.is_empty()) {
            let Some((lo, hi)) = l.part.bounds() else { continue };
            let size = hi - lo;
            // Within the outline: a letter is some seven tenths as wide as it is high.
            let height = (size.y / 3.0).min(size.x / (0.8 * l.text.chars().count() as f64)).min(TEXT);
            let at = l.at.transform_point2((lo + hi) / 2.0);
            let turned = l.at.matrix2.x_axis.x.abs() < 0.5;
            self.layer(&layout.text, None, 0.0).texts.push(Text { at, height, turned, text: l.text.to_owned() });
            self.cover([lo, hi].map(|p| l.at.transform_point2(p)));
        }
    }

    fn cover(&mut self, points: [DVec2; 2]) {
        for p in points {
            self.bounds = (self.bounds.0.min(p), self.bounds.1.max(p));
        }
    }

    /// A contour of no part, at the sheet's top.
    fn shape(&mut self, style: &LineStyle, contour: Contour) {
        if style.written {
            self.layer(style, None, 0.0).areas.push(Area { contours: vec![contour], depth: 0.0 });
        }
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

    fn add<'a>(&mut self, style: &LineStyle, diameter: Option<f64>, depth: f64, at: &DAffine2, loops: impl Iterator<Item = &'a Loop2>) {
        if !style.written {
            return;
        }
        let contours = loops
            .map(|l| {
                let (lo, hi) = loop_bounds(l);
                self.cover([lo, hi].map(|p| at.transform_point2(p)));
                Contour::of(l, at)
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
