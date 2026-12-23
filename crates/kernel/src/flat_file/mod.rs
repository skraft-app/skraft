//! A part seen flat as a file of closed contours by layer, a DXF or an SVG (docs/io/flat-export.md):
//! made of its [`Projection`], without the kernel.

mod dxf;
mod svg;

use std::f64::consts::{PI, TAU};

use glam::DVec2;

use crate::profile::Side;
use crate::projection::{Projection, loop_bounds, loop_points, side};
use crate::record::{Loop2, Region2};

/// How far the segments standing for a curve that is no arc run from it (mm).
const SAG: f64 = 0.01;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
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

/// The layers' names, in the user's language.
#[derive(Clone, Debug, PartialEq)]
pub struct LayerNames {
    pub outline: String,
    /// What runs right through.
    pub through: String,
    /// A depth's, which follows it: `POCHE_11.0`.
    pub pocket: String,
    /// What has no one depth: slopes, countersinks, rounds. To look at, not to machine as it is.
    pub shaped: String,
}

/// A colour: its index in a DXF, and as a web colour.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Ink(u8, &'static str);

const OUTLINE: Ink = Ink(5, "#0000ff");
const THROUGH: Ink = Ink(6, "#ff00ff");
const POCKET: Ink = Ink(140, "#00bfff");
const SHAPED: Ink = Ink(8, "#808080");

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

#[derive(Clone, Debug, PartialEq)]
pub struct Layer {
    pub name: String,
    ink: Ink,
    pub contours: Vec<Contour>,
}

/// What a flat file holds, in mm, Y up, its origin where asked.
#[derive(Clone, Debug, PartialEq)]
pub struct FlatDrawing {
    /// The outline first; none empty.
    pub layers: Vec<Layer>,
    /// What all of it covers.
    pub bounds: (DVec2, DVec2),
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
    /// The projection from `origin` (in its axes): its outline, then what runs through, what is
    /// cleared at each depth — what the tool runs over, a bore a circle each —, and what has no
    /// one depth.
    pub fn new(p: &Projection, origin: DVec2, names: &LayerNames) -> FlatDrawing {
        let mut layers: Vec<Layer> = Vec::new();
        let mut bounds = (DVec2::INFINITY, DVec2::NEG_INFINITY);
        let mut add = |name: String, ink: Ink, loops: &mut dyn Iterator<Item = &Loop2>| {
            for l in loops {
                let (lo, hi) = loop_bounds(l);
                bounds = (bounds.0.min(lo - origin), bounds.1.max(hi - origin));
                let contour = Contour::of(l, origin);
                match layers.iter_mut().find(|l| l.name == name) {
                    Some(layer) => layer.contours.push(contour),
                    None => layers.push(Layer { name: name.clone(), ink, contours: vec![contour] }),
                }
            }
        };
        add(layer_name(&names.outline), OUTLINE, &mut p.outline.iter().map(|r| &r.outer));
        for m in p.machinings.iter().filter(|m| m.through) {
            add(layer_name(&names.through), THROUGH, &mut m.cuts.iter().flat_map(|c| c.region.loops()));
        }
        for m in p.machinings.iter().filter(|m| !m.through) {
            add(
                layer_name(&format!("{}_{}", names.pocket, depth_name(m.depth))),
                POCKET,
                &mut m.cuts.iter().flat_map(|c| c.region.loops()),
            );
        }
        let shaped =
            (p.slopes.iter().map(|s| &s.region)).chain(p.cones.iter().map(|c| &c.region)).chain(p.rounds.iter().map(|r| &r.region));
        add(layer_name(&names.shaped), SHAPED, &mut shaped.flat_map(Region2::loops));
        FlatDrawing { layers, bounds }
    }

    pub fn to_file(&self, format: FlatFormat) -> Vec<u8> {
        match format {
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

/// A depth in a layer's name: a decimal at least, three at most.
fn depth_name(depth: f64) -> String {
    let s = format!("{depth:.3}");
    let s = s.trim_end_matches('0');
    if s.ends_with('.') { format!("{s}0") } else { s.to_owned() }
}

/// A name every reader takes: letters without accents, digits, `.`, `_` and `-`.
fn layer_name(name: &str) -> String {
    let plain = |c: char| if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') { c } else { '_' };
    skraft_i18n::fold(name).chars().map(plain).collect::<String>().to_uppercase()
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
        assert_eq!(layer_name("Durchgängig groß"), "DURCHGANGIG_GROSS");
        assert_eq!(layer_name("Évidé_11.0"), "EVIDE_11.0");
    }
}
