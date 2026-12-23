//! A DXF of AutoCAD 2000 (AC1015), in the file's unit: closed polylines, their arcs as bulges,
//! circles and texts, at Z 0 or at their depth. The tables are the ones that version asks for, no
//! more; its colours are indexed, true ones came later.

use std::fmt::Display;

use super::{Contour, FlatDrawing, Layer, Rgb, finer, number};
use crate::LengthUnit;

struct Writer {
    out: String,
    handle: u32,
    unit: LengthUnit,
}

impl Writer {
    fn put(&mut self, code: u16, value: impl Display) -> &mut Self {
        self.out.push_str(&format!("{code:>3}\n{value}\n"));
        self
    }

    fn real(&mut self, code: u16, x: f64) -> &mut Self {
        let s = number(x, 6);
        self.put(code, if s.contains('.') { s } else { s + ".0" })
    }

    /// A length (mm), in the file's unit.
    fn length(&mut self, code: u16, mm: f64) -> &mut Self {
        let s = number(mm / self.unit.mm(), 6 + finer(self.unit));
        self.put(code, if s.contains('.') { s } else { s + ".0" })
    }

    fn handle(&mut self) -> String {
        self.handle += 1;
        format!("{:X}", self.handle)
    }

    fn section(&mut self, name: &str, fill: impl FnOnce(&mut Self)) {
        self.put(0, "SECTION").put(2, name);
        fill(self);
        self.put(0, "ENDSEC");
    }

    /// A table of `count` records, each written by `fill` with the table's handle.
    fn table(&mut self, name: &str, count: usize, fill: impl FnOnce(&mut Self, &str)) {
        let id = self.handle();
        self.put(0, "TABLE").put(2, name).put(5, &id).put(330, 0).put(100, "AcDbSymbolTable").put(70, count);
        if name == "DIMSTYLE" {
            self.put(100, "AcDbDimStyleTable");
        }
        fill(self, &id);
        self.put(0, "ENDTAB");
    }

    /// A record of a table: its handle.
    fn record(&mut self, table: &str, class: &str, name: &str, owner: &str) -> String {
        let id = self.handle();
        self.put(0, table).put(if table == "DIMSTYLE" { 105 } else { 5 }, &id).put(330, owner);
        self.put(100, "AcDbSymbolTableRecord").put(100, class).put(2, name);
        id
    }
}

pub(super) fn write(d: &FlatDrawing) -> String {
    let mut w = Writer { out: String::new(), handle: 0, unit: d.unit };
    let (lo, hi) = d.bounds;
    let deepest = d.layers.iter().flat_map(|l| &l.areas).map(|a| z(d, a.depth)).fold(0.0, f64::min);
    let (insunits, metric) = match d.unit {
        LengthUnit::Inch => (1, 0),
        LengthUnit::Foot => (2, 0),
        LengthUnit::Millimeter => (4, 1),
        LengthUnit::Centimeter => (5, 1),
        LengthUnit::Meter => (6, 1),
    };
    w.put(999, "Skraft");
    w.section("HEADER", |w| {
        w.put(9, "$ACADVER").put(1, "AC1015");
        w.put(9, "$DWGCODEPAGE").put(3, "ANSI_1252");
        w.put(9, "$HANDSEED").put(5, "FFFFF");
        w.put(9, "$INSUNITS").put(70, insunits);
        w.put(9, "$MEASUREMENT").put(70, metric);
        w.put(9, "$LUNITS").put(70, 2);
        w.put(9, "$EXTMIN").length(10, lo.x).length(20, lo.y).length(30, deepest);
        w.put(9, "$EXTMAX").length(10, hi.x).length(20, hi.y).real(30, 0.0);
    });
    w.section("CLASSES", |_| {});
    let mut spaces = [String::new(), String::new()];
    w.section("TABLES", |w| spaces = tables(w, d));
    w.section("BLOCKS", |w| {
        for (name, owner) in ["*Model_Space", "*Paper_Space"].iter().zip(&spaces) {
            let (begin, end) = (w.handle(), w.handle());
            w.put(0, "BLOCK").put(5, begin).put(330, owner).put(100, "AcDbEntity").put(8, 0).put(100, "AcDbBlockBegin");
            w.put(2, name).put(70, 0).real(10, 0.0).real(20, 0.0).real(30, 0.0).put(3, name).put(1, "");
            w.put(0, "ENDBLK").put(5, end).put(330, owner).put(100, "AcDbEntity").put(8, 0).put(100, "AcDbBlockEnd");
        }
    });
    w.section("ENTITIES", |w| {
        for layer in &d.layers {
            // The table's colour is the first layer's of the name.
            let own = named(d)
                .find(|l| l.name.eq_ignore_ascii_case(&layer.name))
                .filter(|l| l.stroke != layer.stroke)
                .map(|_| index(layer.stroke));
            for area in &layer.areas {
                for c in &area.contours {
                    let kind = match c {
                        Contour::Circle { .. } => "CIRCLE",
                        Contour::Path(_) => "LWPOLYLINE",
                        Contour::Line(_) => "LINE",
                    };
                    entity(w, kind, &layer.name, own, &spaces[0]);
                    contour(w, c, z(d, area.depth));
                }
            }
            for t in &layer.texts {
                entity(w, "TEXT", &layer.name, own, &spaces[0]);
                // Centred both ways on its point.
                w.put(100, "AcDbText").length(10, t.at.x).length(20, t.at.y).real(30, 0.0).length(40, t.height);
                w.put(1, escaped(&t.text));
                if t.turned {
                    w.real(50, 90.0);
                }
                w.put(72, 1).length(11, t.at.x).length(21, t.at.y).real(31, 0.0);
                w.put(100, "AcDbText").put(73, 2);
            }
        }
    });
    w.section("OBJECTS", |w| {
        let (root, groups) = (w.handle(), w.handle());
        w.put(0, "DICTIONARY").put(5, &root).put(330, 0).put(100, "AcDbDictionary").put(281, 1).put(3, "ACAD_GROUP").put(350, &groups);
        w.put(0, "DICTIONARY").put(5, &groups).put(330, &root).put(100, "AcDbDictionary").put(281, 1);
    });
    w.put(0, "EOF");
    w.out
}

/// The tables; the handles of the model's and the paper's spaces.
fn tables(w: &mut Writer, d: &FlatDrawing) -> [String; 2] {
    let (lo, hi) = d.bounds;
    let (centre, size) = ((lo + hi) / 2.0, hi - lo);
    w.table("VPORT", 1, |w, t| {
        w.record("VPORT", "AcDbViewportTableRecord", "*Active", t);
        w.put(70, 0).real(10, 0.0).real(20, 0.0).real(11, 1.0).real(21, 1.0).length(12, centre.x).length(22, centre.y);
        w.real(13, 0.0).real(23, 0.0).real(14, 10.0).real(24, 10.0).real(15, 10.0).real(25, 10.0);
        w.real(16, 0.0).real(26, 0.0).real(36, 1.0).real(17, 0.0).real(27, 0.0).real(37, 0.0);
        // The whole drawing in view when opened.
        w.length(40, 1.1 * size.y.max(size.x / 1.5).max(1.0)).real(41, 1.5).real(42, 50.0).real(43, 0.0).real(44, 0.0);
        w.real(50, 0.0).real(51, 0.0).put(71, 0).put(72, 1000).put(73, 1).put(74, 3).put(75, 0).put(76, 0).put(77, 0).put(78, 0);
    });
    w.table("LTYPE", 3, |w, t| {
        for (name, says) in [("ByBlock", ""), ("ByLayer", ""), ("Continuous", "Solid line")] {
            w.record("LTYPE", "AcDbLinetypeTableRecord", name, t);
            w.put(70, 0).put(3, says).put(72, 65).put(73, 0).real(40, 0.0);
        }
    });
    let own: Vec<(&str, u8)> = named(d).filter(|l| l.name != "0").map(|l| (l.name.as_str(), index(l.stroke))).collect();
    w.table("LAYER", own.len() + 1, |w, t| {
        for (name, colour) in std::iter::once(("0", 7)).chain(own) {
            w.record("LAYER", "AcDbLayerTableRecord", name, t);
            w.put(70, 0).put(62, colour).put(6, "Continuous");
        }
    });
    w.table("STYLE", 1, |w, t| {
        w.record("STYLE", "AcDbTextStyleTableRecord", "Standard", t);
        w.put(70, 0).real(40, 0.0).real(41, 1.0).real(50, 0.0).put(71, 0).real(42, 2.5).put(3, "txt").put(4, "");
    });
    w.table("VIEW", 0, |_, _| {});
    w.table("UCS", 0, |_, _| {});
    w.table("APPID", 1, |w, t| {
        w.record("APPID", "AcDbRegAppTableRecord", "ACAD", t);
        w.put(70, 0);
    });
    w.table("DIMSTYLE", 1, |w, t| {
        w.record("DIMSTYLE", "AcDbDimStyleTableRecord", "Standard", t);
        w.put(70, 0);
    });
    let mut spaces = [String::new(), String::new()];
    w.table("BLOCK_RECORD", 2, |w, t| {
        spaces = ["*Model_Space", "*Paper_Space"].map(|name| w.record("BLOCK_RECORD", "AcDbBlockTableRecord", name, t));
    });
    spaces
}

/// The first layer of each name: a DXF's names tell no capitals apart.
fn named(d: &FlatDrawing) -> impl Iterator<Item = &Layer> {
    let first = |i: usize| !d.layers[..i].iter().any(|l| l.name.eq_ignore_ascii_case(&d.layers[i].name));
    d.layers.iter().enumerate().filter(move |(i, _)| first(*i)).map(|(_, l)| l)
}

/// Where a contour `depth` deep is written: the part's top at 0.
fn z(d: &FlatDrawing, depth: f64) -> f64 {
    if d.depth_to_z { -depth } else { 0.0 }
}

/// An entity's head, its colour its layer's but `own`.
fn entity(w: &mut Writer, kind: &str, layer: &str, own: Option<u8>, space: &str) {
    let id = w.handle();
    w.put(0, kind).put(5, id).put(330, space).put(100, "AcDbEntity").put(8, layer);
    if let Some(own) = own {
        w.put(62, own);
    }
}

fn contour(w: &mut Writer, c: &Contour, z: f64) {
    match c {
        Contour::Circle { centre, radius } => {
            w.put(100, "AcDbCircle").length(10, centre.x).length(20, centre.y).length(30, z).length(40, *radius);
        }
        Contour::Line([a, b]) => {
            w.put(100, "AcDbLine").length(10, a.x).length(20, a.y).length(30, z).length(11, b.x).length(21, b.y).length(31, z);
        }
        Contour::Path(p) => {
            // Closed.
            w.put(100, "AcDbPolyline").put(90, p.len()).put(70, 1);
            if z != 0.0 {
                w.length(38, z);
            }
            for v in p {
                w.length(10, v.at.x).length(20, v.at.y);
                if v.bulge != 0.0 {
                    // Unlike a length's, a bulge's last digits count.
                    w.put(42, format!("{:.12}", v.bulge));
                }
            }
        }
    }
}

/// Text in ASCII, whatever the reader's code page; `%%` starts a code of its own.
fn escaped(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars().filter(|c| !c.is_control()) {
        match c {
            '%' => out.push_str("%%%"),
            c if c.is_ascii() => out.push(c),
            c => {
                let mut units = [0; 2];
                for u in c.encode_utf16(&mut units) {
                    out.push_str(&format!("\\U+{u:04X}"));
                }
            }
        }
    }
    out
}

/// The nearest of AutoCAD's indexed colours; none, 7: black on a light ground, white on a dark
/// one, as black itself.
fn index(c: Option<Rgb>) -> u8 {
    let Some(c) = c else { return 7 };
    let off = |i: u8| {
        let d = palette(i);
        (0..3).map(|k| (i32::from(c[k]) - i32::from(d[k])).pow(2)).sum::<i32>()
    };
    (1..=255).min_by_key(|i| off(*i)).unwrap_or(7)
}

/// AutoCAD's colour `i`, from 1: nine named, then ten shades of each of 24 hues, then greys.
fn palette(i: u8) -> Rgb {
    const NAMED: [Rgb; 9] =
        [[255, 0, 0], [255, 255, 0], [0, 255, 0], [0, 255, 255], [0, 0, 255], [255, 0, 255], [0, 0, 0], [128, 128, 128], [192, 192, 192]];
    const GREYS: [u8; 6] = [51, 91, 132, 173, 214, 255];
    const VALUES: [f64; 5] = [255.0, 165.0, 127.0, 76.0, 38.0];
    match i {
        0..=9 => NAMED[usize::from(i.max(1)) - 1],
        250.. => [GREYS[usize::from(i) - 250]; 3],
        _ => {
            let hue = f64::from(i / 10 - 1) / 4.0;
            let value = VALUES[usize::from(i % 10 / 2)];
            let pale = if i % 2 == 1 { 0.5 } else { 0.0 };
            [5.0, 3.0, 1.0].map(|n: f64| {
                let k = (n + hue) % 6.0;
                let full = 1.0 - k.min(4.0 - k).clamp(0.0, 1.0);
                (value * (pale + (1.0 - pale) * full)) as u8
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{escaped, index, palette};

    #[test]
    fn a_colour_takes_the_nearest_index() {
        let near = |c| index(Some(c));
        assert_eq!([near([0, 0, 255]), near([255, 0, 255]), near([0, 191, 255]), near([128, 128, 128])], [5, 6, 140, 8]);
        assert_eq!([near([0, 0, 0]), near([255, 255, 255]), index(None)], [7, 255, 7]);
        assert_eq!([palette(11), palette(20), palette(94)], [[255, 127, 127], [255, 63, 0], [0, 127, 0]]);
    }

    #[test]
    fn a_text_is_ascii() {
        assert_eq!(escaped("Côté 5 %"), "C\\U+00F4t\\U+00E9 5 %%%");
    }
}
