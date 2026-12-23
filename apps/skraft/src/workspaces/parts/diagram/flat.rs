//! A cutting diagram's sheets as DXF or SVG files (docs/io/flat-export.md#a-diagrams-sheets), as
//! OpenCutList's `cutlist_packing_write_worker.rb`: a file a sheet, identical ones once, each part
//! in its place as the kernel sees it flat, without the engine.

use std::collections::HashMap;

use glam::{DAffine2, DVec2};
use skraft_i18n::{t, tp};
use skraft_model::cutlist::{Group, GroupKind};
use skraft_model::cutting::{CuttingSettings, Origin, PartShapes, Problem, problem_of};
use skraft_model::kernel::flat_file::{FlatDrawing, FlatLayout, Laid, Sheet};
use skraft_model::kernel::projection::{Projection, Region2, loop_bounds, polygon};
use skraft_model::{Document, Id, Spec};
use skraft_tools::{Editor, FilePart};

use super::draw::{Kerf, from_origin, laid, mm};
use super::{SAME_SIZE, Solutions, asked};

/// The sheets to write, and the parts laid on them.
pub struct FlatSheets {
    /// The diagram's title: their folder's.
    pub title: String,
    pub side: PartShapes,
    /// The least length between two parts (mm).
    pub spacing: f64,
    /// Each layout, and how many sheets are so.
    sheets: Vec<(SheetLaid, usize)>,
    rows: Vec<PartLaid>,
}

/// A part, by the group's rows.
struct PartLaid {
    component: Id,
    letter: String,
    /// The other hand of the part seen.
    mirrored: bool,
    /// Its length and width.
    size: DVec2,
}

/// A sheet laid, from its lower left corner, Y up (mm).
#[derive(Clone, Debug, PartialEq)]
pub struct SheetLaid {
    pub size: DVec2,
    pub pieces: Vec<Piece>,
    pub offcuts: Vec<(DVec2, DVec2)>,
    pub cuts: Vec<[DVec2; 2]>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Piece {
    /// Its group's row.
    pub row: usize,
    pub middle: DVec2,
    pub turned: bool,
    /// The rectangle it is cut in, as it lies.
    pub size: DVec2,
}

/// From the solver's lengths, their Y down from its own corner, to the file's.
pub(super) struct OnSheet {
    pub size: (i64, i64),
    pub origin: Origin,
}

impl OnSheet {
    /// A rectangle's lower left corner and its size.
    pub fn rect(&self, at: (i64, i64), size: (i64, i64)) -> (DVec2, DVec2) {
        let (x, y) = from_origin(self.origin, self.size, at, size);
        (DVec2::new(mm(x), mm(self.size.1 - y - size.1)), DVec2::new(mm(size.0), mm(size.1)))
    }

    /// The middle of a cut's kerf, from end to end.
    pub fn cut(&self, c: &Kerf) -> [DVec2; 2] {
        let size = if c.across_x { (c.thickness, c.length) } else { (c.length, c.thickness) };
        let (at, size) = self.rect((c.x, c.y), size);
        let half = if c.across_x { DVec2::X * size.x / 2.0 } else { DVec2::Y * size.y / 2.0 };
        [at + half, at + size - half]
    }
}

/// Is `group` cut in sheets, not in bars?
pub fn has_sheets(doc: &Document, group: &Group, defaults: &CuttingSettings) -> bool {
    let GroupKind::Material { material, dim, .. } = &group.kind else { return false };
    let Ok(Spec::Material { kind, .. }) = doc.material(*material).map(|m| &m.spec) else { return false };
    let problem = doc.cutting(*material, *dim).unwrap_or(defaults).problem;
    problem_of(kind, problem).is_some_and(|p| p != Problem::Bars)
}

/// The sheets of the diagram of `group`, its solution computed already; else why not.
pub fn sheets(
    egui_ctx: &egui::Context,
    editor: &Editor,
    mut group: Group,
    solutions: &mut Solutions,
    defaults: &CuttingSettings,
    checked: usize,
) -> Result<FlatSheets, String> {
    let (settings, instance) = asked(editor, &mut group, defaults)?;
    let diagram = solutions.solved(instance, egui_ctx)?;
    let laid = diagram.sets.iter().map(|set| diagram.bins.flat(set[0], &settings).map(|s| (s, set.len())));
    let sheets = laid.collect::<Option<Vec<_>>>().ok_or_else(|| t!("parts_list.diagram.flat_bars"))?;
    let rows = group.rows.iter().map(|r| {
        let [l, w, _] = r.dims.unwrap_or_default();
        PartLaid { component: r.component, letter: r.letter(), mirrored: r.mirrored, size: DVec2::new(l, w) }
    });
    let title = super::title(&group, &editor.document().settings().units, checked);
    Ok(FlatSheets { title, side: settings.shapes, spacing: settings.spacing, sheets, rows: rows.collect() })
}

/// The files written, and what is to be known of them.
pub struct Written {
    /// Each its name and bytes.
    pub files: Vec<(String, Vec<u8>)>,
    pub warnings: Vec<String>,
}

impl FlatSheets {
    /// The parts to see flat ([`Editor::see_for_files`]), a row each; none by their rectangle.
    pub fn parts(&self) -> Vec<Id> {
        if self.side == PartShapes::Rectangle { Vec::new() } else { self.rows.iter().map(|r| r.component).collect() }
    }

    /// The files, of the parts `seen` by their component: a part not seen
    /// whole is written as the rectangle it is cut in, as the diagram draws it.
    pub fn write(&self, seen: &HashMap<Id, Result<FilePart, String>>, layout: &FlatLayout) -> Written {
        let laid_on = |k: usize| self.sheets.iter().flat_map(|(s, _)| &s.pieces).any(|p| p.row == k);
        let parts: Vec<Option<(&FilePart, (DVec2, DVec2))>> = (self.rows.iter())
            .map(|r| {
                let part = seen.get(&r.component)?.as_ref().ok()?;
                let (lo, hi) = part.seen.bounds()?;
                (hi - lo).abs_diff_eq(r.size, SAME_SIZE).then_some((part, (lo, hi)))
            })
            .collect();
        let sheet_name = t!("parts_list.diagram.sheet");
        let digits = self.sheets.len().to_string().len().max(2);
        let files = self.sheets.iter().enumerate().map(|(i, (s, count))| {
            let rectangles: Vec<Projection> = s.pieces.iter().map(|p| rectangle(p.size)).collect();
            let placed = s.pieces.iter().zip(&rectangles).map(|(p, rectangle)| {
                let row = &self.rows[p.row];
                let to = DAffine2::from_translation(p.middle);
                match parts[p.row] {
                    Some((part, (lo, hi))) => {
                        let at = to * DAffine2::from_mat2(laid(p.turned, row.mirrored)) * DAffine2::from_translation(-(lo + hi) / 2.0);
                        Laid { part: &part.seen, at, text: &row.letter }
                    }
                    None => Laid { part: rectangle, at: to, text: &row.letter },
                }
            });
            let sheet = Sheet { size: s.size, parts: placed.collect(), offcuts: s.offcuts.clone(), cuts: s.cuts.clone() };
            let times = if *count > 1 { format!(" (x{count})") } else { String::new() };
            let name = format!("{sheet_name} {:0digits$}{times}.{}", i + 1, layout.format.extension());
            (name, FlatDrawing::of_sheet(&sheet, layout).to_file())
        });
        let files = files.collect();
        let told = |of: &dyn Fn(usize) -> bool| (0..self.rows.len()).filter(|k| laid_on(*k) && of(*k)).count();
        let by_rectangle = if self.side == PartShapes::Rectangle { 0 } else { told(&|k| parts[k].is_none()) };
        let behind = told(&|k| parts[k].is_some_and(|(p, _)| p.behind));
        let over = told(&|k| parts[k].is_some_and(|(p, b)| runs_over(&p.seen, b) > self.spacing + 1e-6));
        let warnings = [
            (by_rectangle > 0).then(|| tp!("parts_list.diagram.flat_rectangles", by_rectangle)),
            (behind > 0).then(|| tp!("parts_list.diagram.flat_behind", behind)),
            (over > 0).then(|| tp!("parts_list.diagram.flat_over", over)),
        ];
        Written { files, warnings: warnings.into_iter().flatten().collect() }
    }
}

/// A part that is its cutting rectangle alone, about its middle.
fn rectangle(size: DVec2) -> Projection {
    let corner = |x: f64, y: f64| size * DVec2::new(x, y);
    let outer = polygon(&[corner(-0.5, -0.5), corner(0.5, -0.5), corner(0.5, 0.5), corner(-0.5, 0.5)]);
    Projection { outline: vec![Region2 { outer, holes: Vec::new() }], ..Projection::default() }
}

/// How far its tools run past the part's `bounds` (mm).
fn runs_over(p: &Projection, (lo, hi): (DVec2, DVec2)) -> f64 {
    let cuts = p.machinings.iter().flat_map(|m| &m.cuts).map(|c| loop_bounds(&c.region.outer));
    cuts.map(|(a, b)| (lo - a).max(b - hi).max_element()).fold(0.0, f64::max)
}

#[cfg(test)]
mod tests {
    use skraft_model::kernel::flat_file::FlatFormat;

    use super::*;

    /// The solver's corner is where the origin says; a file's is the sheet's lower left.
    #[test]
    fn a_rectangle_goes_where_the_diagram_draws_it() {
        let at = |origin| OnSheet { size: (10_000, 5000), origin }.rect((100, 200), (3000, 1000)).0;
        assert_eq!(at(Origin::TopLeft), DVec2::new(10.0, 380.0));
        assert_eq!(at(Origin::BottomLeft), DVec2::new(10.0, 20.0));
        assert_eq!(at(Origin::TopRight), DVec2::new(690.0, 380.0));
        assert_eq!(at(Origin::BottomRight), DVec2::new(690.0, 20.0));
        let on = OnSheet { size: (10_000, 5000), origin: Origin::BottomLeft };
        let kerf = Kerf { x: 3000, y: 100, length: 4900, thickness: 32, across_x: true, stage: 1 };
        let is = |c: [DVec2; 2], a: [f64; 2], b: [f64; 2]| c[0].abs_diff_eq(a.into(), 1e-9) && c[1].abs_diff_eq(b.into(), 1e-9);
        assert!(is(on.cut(&kerf), [301.6, 10.0], [301.6, 500.0]), "{:?}", on.cut(&kerf));
        let kerf = Kerf { x: 0, y: 1000, length: 3000, thickness: 32, across_x: false, stage: 2 };
        assert!(is(on.cut(&kerf), [0.0, 101.6], [300.0, 101.6]), "{:?}", on.cut(&kerf));
    }

    /// Identical sheets are one file; a part not seen is its rectangle, and said to be.
    #[test]
    fn a_part_not_seen_is_its_rectangle() {
        let piece = |row, turned| Piece { row, middle: DVec2::new(200.0, 100.0), turned, size: DVec2::new(100.0, 50.0) };
        let sheet = |row| SheetLaid { size: DVec2::new(1000.0, 500.0), pieces: vec![piece(row, false)], offcuts: vec![], cuts: vec![] };
        let row =
            |id: u64, letter: &str| PartLaid { component: Id(id), letter: letter.into(), mirrored: false, size: DVec2::new(100.0, 50.0) };
        let mut flat = FlatSheets {
            title: String::new(),
            side: PartShapes::Face,
            spacing: 4.0,
            sheets: vec![(sheet(0), 3), (sheet(1), 1)],
            rows: vec![row(1, "A"), row(2, "B"), row(3, "C")],
        };
        let whole = FilePart { seen: rectangle(DVec2::new(100.0, 50.0)), behind: true };
        let short = FilePart { seen: rectangle(DVec2::new(80.0, 50.0)), behind: true };
        let layout = skraft_tools::flat_layout(FlatFormat::Dxf, skraft_model::LengthUnit::Millimeter);
        let written = flat.write(&HashMap::from([(Id(1), Ok(whole)), (Id(2), Ok(short)), (Id(3), Err("no".into()))]), &layout);
        let names: Vec<&str> = written.files.iter().map(|f| f.0.rsplit_once(' ').unwrap().1).collect();
        assert_eq!(names, ["(x3).dxf", "02.dxf"]);
        // The part laid on no sheet is not told of.
        assert_eq!(written.warnings, [tp!("parts_list.diagram.flat_rectangles", 1), tp!("parts_list.diagram.flat_behind", 1)]);
        flat.side = PartShapes::Rectangle;
        assert!(flat.parts().is_empty() && flat.write(&HashMap::new(), &layout).warnings.is_empty());
    }
}
