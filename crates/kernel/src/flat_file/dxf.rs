//! A DXF of AutoCAD 2000 (AC1015), in millimetres: closed polylines, their arcs as bulges, and
//! circles, all at Z 0. The tables are the ones that version asks for, no more.

use std::fmt::Display;

use super::{Contour, FlatDrawing, number};

#[derive(Default)]
struct Writer {
    out: String,
    handle: u32,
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
    let mut w = Writer::default();
    let (lo, hi) = d.bounds;
    w.put(999, "Skraft");
    w.section("HEADER", |w| {
        w.put(9, "$ACADVER").put(1, "AC1015");
        w.put(9, "$DWGCODEPAGE").put(3, "ANSI_1252");
        w.put(9, "$HANDSEED").put(5, "FFFFF");
        // Millimetres, metric.
        w.put(9, "$INSUNITS").put(70, 4);
        w.put(9, "$MEASUREMENT").put(70, 1);
        w.put(9, "$LUNITS").put(70, 2);
        w.put(9, "$EXTMIN").real(10, lo.x).real(20, lo.y).real(30, 0.0);
        w.put(9, "$EXTMAX").real(10, hi.x).real(20, hi.y).real(30, 0.0);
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
            for c in &layer.contours {
                contour(w, c, &layer.name, &spaces[0]);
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
        w.put(70, 0).real(10, 0.0).real(20, 0.0).real(11, 1.0).real(21, 1.0).real(12, centre.x).real(22, centre.y);
        w.real(13, 0.0).real(23, 0.0).real(14, 10.0).real(24, 10.0).real(15, 10.0).real(25, 10.0);
        w.real(16, 0.0).real(26, 0.0).real(36, 1.0).real(17, 0.0).real(27, 0.0).real(37, 0.0);
        // The whole drawing in view when opened.
        w.real(40, 1.1 * size.y.max(size.x / 1.5).max(1.0)).real(41, 1.5).real(42, 50.0).real(43, 0.0).real(44, 0.0);
        w.real(50, 0.0).real(51, 0.0).put(71, 0).put(72, 1000).put(73, 1).put(74, 3).put(75, 0).put(76, 0).put(77, 0).put(78, 0);
    });
    w.table("LTYPE", 3, |w, t| {
        for (name, says) in [("ByBlock", ""), ("ByLayer", ""), ("Continuous", "Solid line")] {
            w.record("LTYPE", "AcDbLinetypeTableRecord", name, t);
            w.put(70, 0).put(3, says).put(72, 65).put(73, 0).real(40, 0.0);
        }
    });
    w.table("LAYER", d.layers.len() + 1, |w, t| {
        let own = d.layers.iter().map(|l| (l.name.as_str(), l.ink.0));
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

fn contour(w: &mut Writer, c: &Contour, layer: &str, space: &str) {
    let id = w.handle();
    let kind = if matches!(c, Contour::Circle { .. }) { "CIRCLE" } else { "LWPOLYLINE" };
    w.put(0, kind).put(5, id).put(330, space).put(100, "AcDbEntity").put(8, layer);
    match c {
        Contour::Circle { centre, radius } => {
            w.put(100, "AcDbCircle").real(10, centre.x).real(20, centre.y).real(30, 0.0).real(40, *radius);
        }
        Contour::Path(p) => {
            // Closed.
            w.put(100, "AcDbPolyline").put(90, p.len()).put(70, 1);
            for v in p {
                w.real(10, v.at.x).real(20, v.at.y);
                if v.bulge != 0.0 {
                    // Unlike a length's, a bulge's last digits count.
                    w.put(42, format!("{:.12}", v.bulge));
                }
            }
        }
    }
}
