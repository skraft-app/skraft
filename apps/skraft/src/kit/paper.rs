//! Drawing for the screen and for paper alike (docs/io/printing.md#the-canvas): what is printed
//! is drawn once, on a [`Canvas`] — egui's painter on the screen, a PDF page ([`PdfCanvas`])
//! on paper —, in points, y down. Texts are laid out by egui's fonts on both, the PDF embedding
//! the same fonts (IBM Plex Sans, its semibold, the key symbols), so that a text placed by its
//! ink on the screen stands at the same spot on paper.

use std::ops::Range;
use std::sync::Arc;

use egui::{Color32, FontId, Galley, Pos2, Rect, Stroke, pos2, vec2};
use krilla::color::rgb;
use krilla::geom::{PathBuilder, Point, Transform};
use krilla::num::NormalizedF32;
use krilla::paint::{Fill, FillRule, LineCap, LineJoin, StrokeDash};
use krilla::text::{Font, Tag, TextDirection};

/// What a picture for the screen and for paper is drawn on: points, y down.
pub trait Canvas {
    /// `text` laid out on one line in `font`.
    fn layout(&self, text: String, font: FontId, color: Color32) -> Arc<Galley>;
    /// A rectangle filled with `fill`, its outline `stroke` centred on its edges.
    fn rect(&mut self, r: Rect, fill: Color32, stroke: Stroke);
    /// A disc filled with `fill`, its outline `stroke` centred on its edge.
    fn circle(&mut self, center: Pos2, radius: f32, fill: Color32, stroke: Stroke);
    /// A polyline.
    fn line(&mut self, points: &[Pos2], stroke: Stroke);
    /// A polyline dashed, `dash` long, `gap` apart.
    fn dashed(&mut self, points: &[Pos2], stroke: Stroke, dash: f32, gap: f32);
    /// An area with its holes: its closed borders `rings` in `points`, its inside `triangles`,
    /// filled with `fill`, its borders `stroke`.
    fn area(&mut self, points: Vec<Pos2>, rings: &[Range<usize>], triangles: &[[u32; 3]], fill: Color32, stroke: Stroke);
    /// A text laid out, its top left at `at`, turned by `angle` (radians, clockwise on the
    /// screen) about it.
    fn galley(&mut self, at: Pos2, galley: Arc<Galley>, color: Color32, angle: f32);
}

/// A text placed by its line's box at `pos`, as `egui::Painter::text`: where it went.
pub fn text(c: &mut dyn Canvas, pos: Pos2, align: egui::Align2, text: impl ToString, font: FontId, color: Color32) -> Rect {
    let galley = c.layout(text.to_string(), font, color);
    let r = align.anchor_size(pos, galley.size());
    c.galley(r.min, galley, color, 0.0);
    r
}

/// Where a text's glyphs are inked, from where it is drawn: its line's box less the room above
/// and under the figures.
pub fn ink_of(galley: &Galley) -> Rect {
    let mut ink = Rect::NOTHING;
    for row in &galley.rows {
        for g in &row.row.glyphs {
            if !g.uv_rect.is_nothing() {
                let min = row.pos + g.pos.to_vec2() + g.uv_rect.offset;
                ink = ink.union(Rect::from_min_size(min, g.uv_rect.size));
            }
        }
    }
    if ink.is_positive() { ink } else { Rect::from_min_size(Pos2::ZERO, galley.size()) }
}

impl Canvas for egui::Painter {
    fn layout(&self, text: String, font: FontId, color: Color32) -> Arc<Galley> {
        self.layout_no_wrap(text, font, color)
    }

    fn rect(&mut self, r: Rect, fill: Color32, stroke: Stroke) {
        egui::Painter::rect(self, r, 0.0, fill, stroke, egui::StrokeKind::Middle);
    }

    fn circle(&mut self, center: Pos2, radius: f32, fill: Color32, stroke: Stroke) {
        egui::Painter::circle(self, center, radius, fill, stroke);
    }

    fn line(&mut self, points: &[Pos2], stroke: Stroke) {
        self.add(egui::Shape::line(points.to_vec(), stroke));
    }

    fn dashed(&mut self, points: &[Pos2], stroke: Stroke, dash: f32, gap: f32) {
        self.extend(egui::Shape::dashed_line(points, stroke, dash, gap));
    }

    fn area(&mut self, points: Vec<Pos2>, rings: &[Range<usize>], triangles: &[[u32; 3]], fill: Color32, stroke: Stroke) {
        let borders: Vec<egui::Shape> = rings.iter().map(|r| egui::Shape::closed_line(points[r.clone()].to_vec(), stroke)).collect();
        let mut mesh = egui::Mesh::default();
        mesh.vertices.extend(points.into_iter().map(|pos| egui::epaint::Vertex { pos, uv: egui::epaint::WHITE_UV, color: fill }));
        mesh.indices.extend(triangles.iter().flatten());
        self.add(mesh);
        self.extend(borders);
    }

    fn galley(&mut self, at: Pos2, galley: Arc<Galley>, color: Color32, angle: f32) {
        if angle == 0.0 {
            egui::Painter::galley(self, at, galley, color);
        } else {
            self.add(egui::epaint::TextShape::new(at, galley, color).with_angle(angle));
        }
    }
}

/// Points (PDF units) per millimetre.
pub const PT_PER_MM: f32 = 72.0 / 25.4;

/// A paper's size in millimetres, portrait: A4, A3, US Letter.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Paper {
    #[default]
    A4,
    A3,
    Letter,
}

impl Paper {
    pub const ALL: [Paper; 3] = [Paper::A4, Paper::A3, Paper::Letter];

    /// Its width and height, portrait (millimetres).
    pub fn mm(self) -> [f32; 2] {
        match self {
            Paper::A4 => [210.0, 297.0],
            Paper::A3 => [297.0, 420.0],
            Paper::Letter => [215.9, 279.4],
        }
    }

    /// Its size in points, landscape or portrait.
    pub fn points(self, landscape: bool) -> egui::Vec2 {
        let [w, h] = self.mm();
        let v = vec2(w, h) * PT_PER_MM;
        if landscape { vec2(v.y, v.x) } else { v }
    }

    /// Its name as the system's print dialogs give it.
    pub fn name(self) -> &'static str {
        match self {
            Paper::A4 => "A4",
            Paper::A3 => "A3",
            Paper::Letter => "Letter",
        }
    }
}

/// The fonts a PDF embeds: the app's.
pub struct PdfFonts {
    regular: Font,
    semibold: Font,
    symbols: Font,
    /// Which characters Plex Sans draws: the others go to the key symbols' font, as egui falls
    /// back to it.
    plex: ttf_parser::Face<'static>,
}

impl PdfFonts {
    pub fn new() -> Result<PdfFonts, String> {
        let plex = krilla::Data::from(crate::kit::style::PLEX_SANS.to_vec());
        let weight = |w: f32| Font::new_variable(plex.clone(), 0, &[(Tag::new(b"wght"), w)]).ok_or("font");
        Ok(PdfFonts {
            regular: weight(400.0)?,
            semibold: weight(600.0)?,
            symbols: Font::new(krilla::Data::from(crate::kit::style::KEY_SYMBOLS.to_vec()), 0).ok_or("font")?,
            plex: ttf_parser::Face::parse(crate::kit::style::PLEX_SANS, 0).map_err(|e| e.to_string())?,
        })
    }
}

/// A PDF of pages drawn on [`PdfCanvas`]es, texts laid out by `ctx`'s fonts.
pub struct PdfDocument {
    document: krilla::Document,
    fonts: PdfFonts,
    ctx: egui::Context,
}

impl PdfDocument {
    pub fn new(ctx: &egui::Context) -> Result<PdfDocument, String> {
        Ok(PdfDocument { document: krilla::Document::new(), fonts: PdfFonts::new()?, ctx: ctx.clone() })
    }

    /// A page `size` points large, drawn by `draw`.
    pub fn page(&mut self, size: egui::Vec2, draw: impl FnOnce(&mut PdfCanvas)) -> Result<(), String> {
        let settings = krilla::page::PageSettings::from_wh(size.x, size.y).ok_or("paper")?;
        let mut page = self.document.start_page_with(settings);
        let mut surface = page.surface();
        {
            let mut c = PdfCanvas { surface: &mut surface, fonts: &self.fonts, ctx: &self.ctx };
            draw(&mut c);
        }
        surface.finish();
        page.finish();
        Ok(())
    }

    pub fn finish(self) -> Result<Vec<u8>, String> {
        self.document.finish().map_err(|e| format!("{e:?}"))
    }
}

/// A PDF page as a [`Canvas`].
pub struct PdfCanvas<'a, 'b> {
    pub surface: &'a mut krilla::surface::Surface<'b>,
    pub fonts: &'a PdfFonts,
    pub ctx: &'a egui::Context,
}

/// A colour and its opacity, as the PDF takes them.
fn paint(c: Color32) -> (krilla::paint::Paint, NormalizedF32) {
    let [r, g, b, a] = c.to_srgba_unmultiplied();
    (rgb::Color::new(r, g, b).into(), NormalizedF32::new(a as f32 / 255.0).unwrap_or(NormalizedF32::ONE))
}

fn point(p: Pos2) -> Point {
    Point::from_xy(p.x, p.y)
}

impl PdfCanvas<'_, '_> {
    fn stroke(stroke: Stroke, dash: Option<[f32; 2]>) -> krilla::paint::Stroke {
        let (paint, opacity) = paint(stroke.color);
        krilla::paint::Stroke {
            paint,
            opacity,
            width: stroke.width,
            line_cap: LineCap::Butt,
            line_join: LineJoin::Miter,
            dash: dash.map(|[a, b]| StrokeDash { array: vec![a, b], offset: 0.0 }),
            ..krilla::paint::Stroke::default()
        }
    }

    /// `path` filled with `fill` (none when clear), then outlined with `stroke` (none when
    /// clear or of no width); the surface left filling in the default, as it was.
    fn draw(&mut self, path: &krilla::geom::Path, fill: Color32, stroke: Stroke) {
        if fill.a() > 0 {
            let (paint, opacity) = paint(fill);
            self.surface.set_stroke(None);
            self.surface.set_fill(Some(Fill { paint, opacity, rule: FillRule::EvenOdd }));
            self.surface.draw_path(path);
        }
        if stroke.width > 0.0 && stroke.color.a() > 0 {
            self.surface.set_fill(None);
            self.surface.set_stroke(Some(Self::stroke(stroke, None)));
            self.surface.draw_path(path);
            self.surface.set_stroke(None);
        }
        self.surface.set_fill(Some(Fill::default()));
    }

    fn polyline(&mut self, points: &[Pos2], stroke: krilla::paint::Stroke) {
        let Some((first, rest)) = points.split_first() else { return };
        let mut pb = PathBuilder::new();
        pb.move_to(first.x, first.y);
        for p in rest {
            pb.line_to(p.x, p.y);
        }
        let Some(path) = pb.finish() else { return };
        self.surface.set_fill(None);
        self.surface.set_stroke(Some(stroke));
        self.surface.draw_path(&path);
        self.surface.set_stroke(None);
    }
}

impl Canvas for PdfCanvas<'_, '_> {
    fn layout(&self, text: String, font: FontId, color: Color32) -> Arc<Galley> {
        self.ctx.fonts_mut(|f| f.layout(text, font, color, f32::INFINITY))
    }

    fn rect(&mut self, r: Rect, fill: Color32, stroke: Stroke) {
        let Some(rect) = krilla::geom::Rect::from_xywh(r.left(), r.top(), r.width().max(0.01), r.height().max(0.01)) else { return };
        let mut pb = PathBuilder::new();
        pb.push_rect(rect);
        let Some(path) = pb.finish() else { return };
        self.draw(&path, fill, stroke);
    }

    fn circle(&mut self, center: Pos2, radius: f32, fill: Color32, stroke: Stroke) {
        // Four cubic quarters, their handles at the usual 0.5523 of the radius.
        let (x, y, r) = (center.x, center.y, radius);
        let k = 0.552_284_8 * r;
        let mut pb = PathBuilder::new();
        pb.move_to(x + r, y);
        pb.cubic_to(x + r, y + k, x + k, y + r, x, y + r);
        pb.cubic_to(x - k, y + r, x - r, y + k, x - r, y);
        pb.cubic_to(x - r, y - k, x - k, y - r, x, y - r);
        pb.cubic_to(x + k, y - r, x + r, y - k, x + r, y);
        pb.close();
        let Some(path) = pb.finish() else { return };
        self.draw(&path, fill, stroke);
    }

    fn line(&mut self, points: &[Pos2], stroke: Stroke) {
        self.polyline(points, Self::stroke(stroke, None));
    }

    fn dashed(&mut self, points: &[Pos2], stroke: Stroke, dash: f32, gap: f32) {
        self.polyline(points, Self::stroke(stroke, Some([dash, gap])));
    }

    /// By its borders alone, a point inside where an odd number go round it.
    fn area(&mut self, points: Vec<Pos2>, rings: &[Range<usize>], _: &[[u32; 3]], fill: Color32, stroke: Stroke) {
        let mut pb = PathBuilder::new();
        for r in rings {
            let Some((first, rest)) = points[r.clone()].split_first() else { continue };
            pb.move_to(first.x, first.y);
            for p in rest {
                pb.line_to(p.x, p.y);
            }
            pb.close();
        }
        let Some(path) = pb.finish() else { return };
        self.draw(&path, fill, stroke);
    }

    fn galley(&mut self, at: Pos2, galley: Arc<Galley>, color: Color32, angle: f32) {
        let Some(section) = galley.job.sections.first() else { return };
        let size = section.format.font_id.size;
        let bold = section.format.font_id.family == crate::kit::style::semibold(size).family;
        let (paint, opacity) = paint(color);
        self.surface.push_transform(&Transform::from_translate(at.x, at.y));
        if angle != 0.0 {
            self.surface.push_transform(&Transform::from_rotate(angle.to_degrees()));
        }
        self.surface.set_stroke(None);
        self.surface.set_fill(Some(Fill { paint, opacity, ..Fill::default() }));
        // Each row in runs of one font: Plex Sans, else the key symbols, as egui falls back.
        for row in &galley.rows {
            let glyphs = &row.row.glyphs;
            let mut i = 0;
            while i < glyphs.len() {
                let plex = self.fonts.plex.glyph_index(glyphs[i].chr).is_some();
                let mut j = i + 1;
                while j < glyphs.len() && self.fonts.plex.glyph_index(glyphs[j].chr).is_some() == plex {
                    j += 1;
                }
                let run: String = glyphs[i..j].iter().map(|g| g.chr).collect();
                let font = match (plex, bold) {
                    (false, _) => self.fonts.symbols.clone(),
                    (true, false) => self.fonts.regular.clone(),
                    (true, true) => self.fonts.semibold.clone(),
                };
                let start = row.pos + glyphs[i].pos.to_vec2();
                if !run.trim().is_empty() {
                    self.surface.draw_text(point(start), font, size, &run, false, TextDirection::Auto);
                }
                i = j;
            }
        }
        if angle != 0.0 {
            self.surface.pop();
        }
        self.surface.pop();
    }
}

/// The ink of a printed page: black on white, no grey fill (docs/io/printing.md#the-page).
#[derive(Clone, Copy)]
pub struct Inks {
    pub ink: Color32,
    pub weak: Color32,
    /// A table's grid, a separator's bar.
    pub rule: Color32,
    /// What went wrong (the parts not placed).
    pub error: Color32,
}

impl Inks {
    pub const PAPER: Inks = Inks {
        ink: Color32::from_rgb(0x1d, 0x1d, 0x1d),
        weak: Color32::from_rgb(0x6e, 0x6e, 0x6e),
        rule: Color32::from_rgb(0x8c, 0x8c, 0x8c),
        error: Color32::from_rgb(0xc0, 0x39, 0x2b),
    };
}

/// The room around a page, its heading's line, its foot's, the room between blocks (points).
/// 5 mm: about the least a printer leaves unprinted at a sheet's edges (4 to 5 mm for most
/// office printers); the PDF is made before a printer is chosen.
pub const MARGIN: f32 = 5.0 * PT_PER_MM;
pub const HEAD: f32 = 20.0;
pub const FOOT: f32 = 12.0;
pub const GAP: f32 = 9.0;

/// What a page holds within its margins, its foot under it: under the heading on the first page.
pub fn content(page: egui::Vec2, first: bool) -> Rect {
    let top = MARGIN + if first { HEAD + GAP } else { 0.0 };
    Rect::from_min_max(pos2(MARGIN, top), pos2(page.x - MARGIN, page.y - MARGIN - FOOT))
}

/// How the parts of a printed text are told apart in the catalogs (« Calepinage · CP Bouleau »):
/// drawn on paper as a thin vertical bar ([`runs`]).
pub const SEP: &str = " · ";

/// A piece of a printed line, in its font and colour.
#[derive(Clone)]
pub struct Run {
    pub text: String,
    pub font: FontId,
    pub color: Color32,
}

impl Run {
    pub fn new(text: impl Into<String>, font: FontId, color: Color32) -> Run {
        Run { text: text.into(), font, color }
    }
}

/// What a line of runs is drawn as: texts, and the bars of their [`SEP`]s, `f32` its font's size.
enum Piece {
    Text(Arc<Galley>, Color32),
    Bar(f32),
}

fn pieces(c: &dyn Canvas, runs: &[Run]) -> Vec<Piece> {
    let mut out = Vec::new();
    for run in runs {
        for (i, part) in run.text.split(SEP).enumerate() {
            if i > 0 {
                out.push(Piece::Bar(run.font.size));
            }
            if !part.is_empty() {
                out.push(Piece::Text(c.layout(part.to_owned(), run.font.clone(), run.color), run.color));
            }
        }
    }
    out
}

fn piece_width(p: &Piece) -> f32 {
    match p {
        Piece::Text(g, _) => g.size().x,
        Piece::Bar(size) => size * 1.0 + 0.7,
    }
}

/// The width of `runs` on one line.
pub fn runs_width(c: &dyn Canvas, runs: &[Run]) -> f32 {
    pieces(c, runs).iter().map(piece_width).sum()
}

/// `runs` side by side on one line, placed by their line's box at `pos` as [`text`]; each
/// [`SEP`] in them a thin bar in `bar`'s colour: where they went.
pub fn runs(c: &mut dyn Canvas, pos: Pos2, align: egui::Align2, runs: &[Run], bar: Color32) -> Rect {
    let pieces = pieces(c, runs);
    let width: f32 = pieces.iter().map(piece_width).sum();
    let height = pieces.iter().map(|p| if let Piece::Text(g, _) = p { g.size().y } else { 0.0 }).fold(0.0, f32::max);
    let r = align.anchor_size(pos, vec2(width, height));
    let mut x = r.left();
    for p in pieces {
        let w = piece_width(&p);
        match p {
            Piece::Text(g, color) => {
                let y = r.top() + (height - g.size().y);
                c.galley(pos2(x, y), g, color, 0.0);
            }
            Piece::Bar(size) => {
                let mid = pos2(x + w / 2.0, r.center().y + size * 0.05);
                let half = size * 0.47;
                c.line(&[mid - vec2(0.0, half), mid + vec2(0.0, half)], Stroke::new(0.7, bar));
            }
        }
        x += w;
    }
    r
}

/// What a printed document's pages name: its title (« Liste des pièces »), the document, the
/// date, the document's unit (« Millimètres »).
pub struct Heading {
    pub title: String,
    pub document: String,
    pub date: String,
    pub unit: String,
}

/// `pages` as [`Pages`] laid them out (each block's top and what it is), printed as a PDF of
/// pages `page` large: the first under its [`heading`] (`head`'s title; its document, date and
/// unit), every one over its [`footer`] (its document, title and date; its number), each block
/// drawn by `block` from its top left in the page's [`content`], as wide as it.
pub fn print<T>(
    egui_ctx: &egui::Context,
    page: egui::Vec2,
    head: &Heading,
    pages: &[Vec<(f32, T)>],
    mut block: impl FnMut(&mut PdfCanvas, Pos2, f32, &T),
) -> Result<Vec<u8>, String> {
    let meta = [head.document.clone(), head.date.clone(), head.unit.clone()];
    let foot = [head.document.clone(), head.title.clone(), head.date.clone()];
    let mut doc = PdfDocument::new(egui_ctx)?;
    let count = pages.len();
    for (n, items) in pages.iter().enumerate() {
        doc.page(page, |c| {
            if n == 0 {
                heading(c, page, &head.title, &meta);
            }
            footer(c, page, &foot, n + 1, count);
            let content = content(page, n == 0);
            for (y, item) in items {
                block(c, pos2(content.left(), *y), content.width(), item);
            }
        })?;
    }
    doc.finish()
}

/// A page's heading, on the first page only: `title` at the left; `meta` (the document, the
/// date, the unit) at the right, the first in bold.
fn heading(c: &mut dyn Canvas, page: egui::Vec2, title: &str, meta: &[String]) {
    let ink = Inks::PAPER;
    let t = runs(c, pos2(MARGIN, MARGIN), egui::Align2::LEFT_TOP, &[Run::new(title, crate::kit::style::semibold(14.0), ink.ink)], ink.rule);
    let mut parts = Vec::new();
    for (i, m) in meta.iter().enumerate() {
        if i == 0 {
            parts.push(Run::new(m.clone(), crate::kit::style::semibold(8.5), ink.ink));
        } else {
            parts.push(Run::new(format!("{SEP}{m}"), FontId::proportional(8.5), ink.weak));
        }
    }
    runs(c, pos2(page.x - MARGIN, t.bottom() - 2.0), egui::Align2::RIGHT_BOTTOM, &parts, ink.rule);
}

/// A page's foot, on every page: `parts` (the document, the title, the date) at the left, its
/// number at the right (« 2 / 3 »).
fn footer(c: &mut dyn Canvas, page: egui::Vec2, parts: &[String], n: usize, count: usize) {
    let ink = Inks::PAPER;
    let font = FontId::proportional(7.0);
    let y = page.y - MARGIN;
    runs(c, pos2(MARGIN, y), egui::Align2::LEFT_BOTTOM, &[Run::new(parts.join(SEP), font.clone(), ink.weak)], ink.rule);
    text(c, pos2(page.x - MARGIN, y), egui::Align2::RIGHT_BOTTOM, format!("{n} / {count}"), font, ink.weak);
}

/// A mark at the end of a name, the screen's info marks drawn in ink.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    /// The copy tools' mirror (a part placed mirrored).
    Mirror,
    /// A bent strip (a part bent from a sheet).
    Bent,
    /// Two sheets over one another (a part glued up in layers).
    Layers,
    /// A board ruled across (a part whose grain runs along its short side).
    CrossGrain,
    /// A dashed square in a plain one (a dimension cut larger by the part's own allowance), a
    /// full one within when its `material` adds one too.
    Allowance { material: bool },
}

const MARK: f32 = 9.0;

/// `mark` within the square `r`, in `ink`: the screen's icon, as lines.
pub fn mark(c: &mut dyn Canvas, mark: Mark, r: Rect, ink: Color32) {
    // The icons' 24 units.
    let at = |x: f32, y: f32| r.min + vec2(x, y) * (r.width() / 24.0);
    let stroke = Stroke::new(1.6 * r.width() / 24.0, ink);
    match mark {
        Mark::Mirror => {
            // assets/icons/options/mirror.svg: its axis dashed, a triangle on each side.
            for (a, b) in [(3.0, 6.6), (10.2, 13.8), (17.4, 21.0)] {
                c.line(&[at(12.0, a), at(12.0, b)], stroke);
            }
            c.line(&[at(3.0, 6.6), at(8.4, 12.0), at(3.0, 17.4), at(3.0, 6.6), at(8.4, 12.0)], stroke);
            c.line(&[at(21.0, 6.6), at(15.6, 12.0), at(21.0, 17.4), at(21.0, 6.6), at(15.6, 12.0)], stroke);
        }
        Mark::Bent => {
            // assets/icons/options/bent.svg: a strip bent square, its two arcs about one centre.
            const STEPS: u8 = 8;
            let arc = |radius: f32| {
                (0..=STEPS).map(move |i| {
                    let (sin, cos) = (std::f32::consts::FRAC_PI_2 * f32::from(i) / f32::from(STEPS)).sin_cos();
                    at(11.0 + radius * sin, 13.0 - radius * cos)
                })
            };
            let mut line = vec![at(3.0, 4.0)];
            line.extend(arc(9.0));
            line.extend([at(20.0, 21.0), at(14.5, 21.0)]);
            line.extend(arc(3.5).rev());
            line.extend([at(3.0, 9.5), at(3.0, 4.0), at(11.0, 4.0)]);
            c.line(&line, stroke);
        }
        Mark::Layers => {
            // assets/icons/options/layers.svg.
            c.line(&[at(12.0, 3.0), at(21.5, 9.25), at(12.0, 15.5), at(2.5, 9.25), at(12.0, 3.0), at(21.5, 9.25)], stroke);
            c.line(&[at(5.6, 12.7), at(2.5, 14.75), at(12.0, 21.0), at(21.5, 14.75), at(18.4, 12.7)], stroke);
        }
        Mark::CrossGrain => {
            // A board, its grain along its short side.
            c.rect(Rect::from_min_max(at(2.5, 6.0), at(21.5, 18.0)), Color32::TRANSPARENT, stroke);
            for x in [7.25, 12.0, 16.75] {
                c.line(&[at(x, 9.0), at(x, 15.0)], stroke);
            }
        }
        Mark::Allowance { material } => {
            // assets/icons/options/allowance_part.svg and allowance_both.svg.
            c.rect(Rect::from_min_max(at(2.5, 2.5), at(21.5, 21.5)), Color32::TRANSPARENT, stroke);
            if material {
                c.rect(Rect::from_min_max(at(9.0, 9.0), at(15.0, 15.0)), ink, Stroke::NONE);
            }
            for turn in 0..4 {
                let on = |x: f32, y: f32| match turn {
                    0 => at(x, y),
                    1 => at(24.0 - y, x),
                    2 => at(24.0 - x, 24.0 - y),
                    _ => at(y, 24.0 - x),
                };
                c.line(&[on(6.0, 8.5), on(6.0, 6.0), on(8.5, 6.0)], stroke);
                c.line(&[on(10.75, 6.0), on(13.25, 6.0)], stroke);
            }
        }
    }
}

/// A table's look on paper: its fonts, its rows' heights, the room in its cells, its lines.
pub const TABLE_FONT: f32 = 8.5;
const HEADER_FONT: f32 = 7.5;
const TITLE_FONT: f32 = 10.0;
pub const TABLE_ROW: f32 = 14.0;
pub const TITLE_ROW: f32 = 18.0;
const TABLE_PAD: f32 = 5.0;
pub const FRAME: f32 = 1.0;
pub const GRID: f32 = 0.6;
/// A material's chip before a text: its diameter, the room after it.
const CHIP: f32 = 8.0;
const CHIP_GAP: f32 = 5.0;

/// A printed table (docs/io/printing.md#tables): a title row in its frame, its columns'
/// headers, its rows; framed in the ink, its grid lighter, nothing filled. Laid by
/// [`Table::layout`] across a width, drawn a slice of rows at a time ([`Table::draw`]) so that
/// it breaks across pages, its title and headers again on each.
#[derive(Clone, Debug)]
pub struct Table {
    pub title: Option<Title>,
    pub headers: Vec<String>,
    /// The headers sharing a title above them, each the columns under it: a header row more.
    pub spans: Vec<(std::ops::Range<usize>, String)>,
    pub rows: Vec<Vec<TableCell>>,
    /// Each column's alignment: left (a name), centred (a letter), right (a number).
    pub align: Vec<egui::Align>,
    /// The column taking what the others leave of the width (a name).
    pub fill: usize,
    /// Its last row a total: a rule in the ink above it.
    pub total: bool,
}

/// A table's title row: a material's chip, its text (bold from a byte on), a note at its right
/// end, and a count in its corner, white on black (« × 2 »).
#[derive(Clone, Debug, Default)]
pub struct Title {
    pub text: String,
    pub strong_from: Option<usize>,
    pub chip: Option<Color32>,
    pub side: Option<String>,
    pub badge: Option<String>,
    /// In the error's colour (the parts not placed).
    pub error: bool,
}

impl Title {
    /// The width it takes with its chip, its note and badge apart.
    pub fn width(&self, c: &dyn Canvas) -> f32 {
        let (font, bold) = (FontId::proportional(TITLE_FONT), crate::kit::style::semibold(TITLE_FONT));
        let from = self.strong_from.unwrap_or(self.text.len()).min(self.text.len());
        let text = |t: &str, font: FontId| c.layout(t.to_owned(), font, Color32::BLACK).size().x;
        let chip = if self.chip.is_some() { CHIP + CHIP_GAP } else { 0.0 };
        chip + text(&self.text[..from], font) + text(&self.text[from..], bold) + 2.0 * TABLE_PAD + 2.0
    }

    /// All bold (a summary's).
    pub fn strong(text: impl Into<String>) -> Title {
        Title { text: text.into(), strong_from: Some(0), ..Title::default() }
    }
}

/// A cell of a [`Table`]: its text, faint or bold or bold from a byte on, a material's chip
/// before it, marks at its right end (a number's before it).
#[derive(Clone, Debug, Default)]
pub struct TableCell {
    pub text: String,
    pub weak: bool,
    pub strong: bool,
    /// Its text bold from this byte on (a group's title, its dimension in bold).
    pub strong_from: Option<usize>,
    pub chip: Option<Color32>,
    pub marks: Vec<Mark>,
}

impl TableCell {
    pub fn new(text: impl Into<String>) -> TableCell {
        TableCell { text: text.into(), ..TableCell::default() }
    }

    pub fn weak(text: impl Into<String>) -> TableCell {
        TableCell { text: text.into(), weak: true, ..TableCell::default() }
    }

    /// In bold (a part's letter, a total).
    pub fn strong(text: impl Into<String>) -> TableCell {
        TableCell { text: text.into(), strong: true, ..TableCell::default() }
    }

    /// Regular, then bold from its byte `from` on (a group's title, its dimension in bold).
    pub fn strong_from(text: impl Into<String>, from: usize) -> TableCell {
        TableCell { text: text.into(), strong_from: Some(from), ..TableCell::default() }
    }

    /// Its text as runs, in `color`.
    fn runs(&self, color: Color32) -> Vec<Run> {
        let font = FontId::proportional(TABLE_FONT);
        let bold = crate::kit::style::semibold(TABLE_FONT);
        match self.strong_from {
            Some(from) => {
                let from = from.min(self.text.len());
                vec![Run::new(&self.text[..from], font, color), Run::new(&self.text[from..], bold, color)]
            }
            None => vec![Run::new(self.text.clone(), if self.strong { bold } else { font }, color)],
        }
    }

    /// Its width: its chip, its text, its marks.
    fn width(&self, c: &dyn Canvas) -> f32 {
        let chip = if self.chip.is_some() { CHIP + CHIP_GAP } else { 0.0 };
        let marks = self.marks.len() as f32 * (MARK + 4.0);
        chip + runs_width(c, &self.runs(Color32::BLACK)) + marks
    }
}

/// Which of a table's outer lines are drawn: all in its frame, or none but its last row's rule
/// within a cell of another table (a layout's parts, docs/io/printing.md#cutting-diagrams).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edges {
    Framed,
    Within { bottom: bool },
}

impl Table {
    /// Its columns' widths across `width`: each as wide as its widest text, but [`Self::fill`],
    /// which takes what is left.
    pub fn layout(&self, c: &dyn Canvas, width: f32) -> Vec<f32> {
        let mut widths = self.natural(c);
        if self.fill < widths.len() {
            let others: f32 = widths.iter().enumerate().filter(|(i, _)| *i != self.fill).map(|(_, w)| w).sum();
            widths[self.fill] = (width - others).max(widths[self.fill].min(width / 2.0));
        }
        widths
    }

    /// Its columns' widths, each as wide as its widest text.
    pub fn natural(&self, c: &dyn Canvas) -> Vec<f32> {
        let header = FontId::proportional(HEADER_FONT);
        (0..self.headers.len())
            .map(|i| {
                let h = c.layout(self.headers[i].clone(), header.clone(), Color32::BLACK).size().x;
                let cells = self.rows.iter().filter_map(|r| r.get(i)).map(|cell| cell.width(c));
                cells.fold(h, f32::max) + 2.0 * TABLE_PAD + 2.0
            })
            .collect()
    }

    fn has_headers(&self) -> bool {
        !self.headers.iter().all(String::is_empty)
    }

    fn header_height(&self) -> f32 {
        if self.spans.is_empty() { TABLE_ROW } else { 2.0 * TABLE_ROW }
    }

    /// The height of its title, its headers and `rows` rows.
    pub fn height(&self, rows: usize) -> f32 {
        let title = if self.title.is_some() { TITLE_ROW } else { 0.0 };
        let header = if self.has_headers() { self.header_height() } else { 0.0 };
        title + header + rows as f32 * TABLE_ROW
    }

    /// Its title, headers and rows `rows` at `at` (top left), columns `widths`; `continued`, a
    /// slice after the first (its title followed by « (suite) », without its note): where it
    /// ends.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(&self, c: &mut dyn Canvas, at: Pos2, widths: &[f32], rows: std::ops::Range<usize>, continued: bool, edges: Edges) -> f32 {
        let ink = Inks::PAPER;
        let total: f32 = widths.iter().sum();
        let grid = Stroke::new(GRID, ink.rule);
        let mut y = at.y;
        if let Some(title) = &self.title {
            title_row(c, Rect::from_min_size(at, vec2(total, TITLE_ROW)), title, continued);
            y += TITLE_ROW;
            c.line(&[pos2(at.x, y), pos2(at.x + total, y)], grid);
        }
        let grid_top = y;
        if self.has_headers() {
            let mut x = at.x;
            let font = FontId::proportional(HEADER_FONT);
            for (i, h) in self.headers.iter().enumerate() {
                let cell = TableCell { text: h.clone(), ..TableCell::default() };
                let run = vec![Run::new(h.clone(), font.clone(), ink.ink)];
                // Under its title, on the second row; else across both.
                let titled = self.spans.iter().any(|(s, _)| s.contains(&i));
                let (top, height) = if titled { (y + TABLE_ROW, TABLE_ROW) } else { (y, self.header_height()) };
                draw_cell(c, Rect::from_min_size(pos2(x, top), vec2(widths[i], height)), self.align[i], &cell, &run);
                x += widths[i];
            }
            for (span, title) in &self.spans {
                let left = at.x + widths[..span.start].iter().sum::<f32>();
                let r = Rect::from_min_size(pos2(left, y), vec2(widths[span.clone()].iter().sum(), TABLE_ROW));
                let run = vec![Run::new(title.clone(), font.clone(), ink.ink)];
                draw_cell(c, r, egui::Align::Center, &TableCell::new(title.clone()), &run);
                c.line(&[r.left_bottom(), r.right_bottom()], grid);
            }
            y += self.header_height();
            c.line(&[pos2(at.x, y), pos2(at.x + total, y)], Stroke::new(FRAME, ink.ink));
        }
        let last = self.rows.len().saturating_sub(1);
        let end = rows.end;
        for k in rows {
            if self.total && k == last && k > 0 {
                c.line(&[pos2(at.x, y), pos2(at.x + total, y)], Stroke::new(FRAME, ink.ink));
            }
            let mut x = at.x;
            for (i, cell) in self.rows[k].iter().enumerate() {
                let color = if cell.weak { ink.weak } else { ink.ink };
                let runs = cell.runs(color);
                draw_cell(c, Rect::from_min_size(pos2(x, y), vec2(widths[i], TABLE_ROW)), self.align[i], cell, &runs);
                x += widths[i];
            }
            y += TABLE_ROW;
            let rule = k + 1 < end || matches!(edges, Edges::Within { bottom: true });
            if rule {
                c.line(&[pos2(at.x, y), pos2(at.x + total, y)], grid);
            }
        }
        let mut x = at.x;
        for (i, w) in widths[..widths.len().saturating_sub(1)].iter().enumerate() {
            x += w;
            // Not through a title over both sides.
            let titled = self.spans.iter().any(|(s, _)| s.contains(&i) && s.contains(&(i + 1)));
            let top = if titled { grid_top + TABLE_ROW } else { grid_top };
            c.line(&[pos2(x, top), pos2(x, y)], grid);
        }
        if edges == Edges::Framed {
            c.rect(Rect::from_min_max(at, pos2(at.x + total, y)), Color32::TRANSPARENT, Stroke::new(FRAME, ink.ink));
        }
        y
    }
}

/// A cell's chip, runs and marks within `r`, its runs aligned by `align`.
fn draw_cell(c: &mut dyn Canvas, r: Rect, align: egui::Align, cell: &TableCell, runs: &[Run]) {
    let ink = Inks::PAPER;
    let mut left = r.left() + TABLE_PAD;
    let mut right = r.right() - TABLE_PAD;
    if let Some(chip) = cell.chip {
        c.circle(pos2(left + CHIP / 2.0, r.center().y), CHIP / 2.0, chip, Stroke::new(GRID, ink.ink));
        left += CHIP + CHIP_GAP;
    }
    for m in cell.marks.iter().rev() {
        // At the end of a name; before a number, whose digits stay under one another.
        let before = align == egui::Align::Max;
        let x = if before { left + MARK / 2.0 } else { right - MARK / 2.0 };
        mark(c, *m, Rect::from_center_size(pos2(x, r.center().y), vec2(MARK, MARK)), ink.ink);
        if before {
            left += MARK + 4.0;
        } else {
            right -= MARK + 4.0;
        }
    }
    let (x, a) = match align {
        egui::Align::Min => (left, egui::Align2::LEFT_CENTER),
        egui::Align::Center => ((left + right) / 2.0, egui::Align2::CENTER_CENTER),
        egui::Align::Max => (right, egui::Align2::RIGHT_CENTER),
    };
    self::runs(c, pos2(x, r.center().y), a, runs, ink.rule);
}

/// A title row within `r`: its chip, its text, « (suite) » when `continued`, else its note at
/// the right; its count in its corner, white on black.
fn title_row(c: &mut dyn Canvas, r: Rect, title: &Title, continued: bool) {
    let ink = Inks::PAPER;
    let color = if title.error { ink.error } else { ink.ink };
    let mut left = r.left() + TABLE_PAD;
    let mut right = r.right();
    if let Some(chip) = title.chip {
        c.circle(pos2(left + CHIP / 2.0, r.center().y), CHIP / 2.0, chip, Stroke::new(GRID, ink.ink));
        left += CHIP + CHIP_GAP;
    }
    let (font, bold) = (FontId::proportional(TITLE_FONT), crate::kit::style::semibold(TITLE_FONT));
    let mut parts = match title.strong_from {
        Some(from) => {
            let from = from.min(title.text.len());
            vec![Run::new(&title.text[..from], font.clone(), color), Run::new(&title.text[from..], bold.clone(), color)]
        }
        None => vec![Run::new(title.text.clone(), font.clone(), color)],
    };
    if continued {
        parts.push(Run::new(format!(" {}", skraft_i18n::t!("print.continued")), font.clone(), ink.weak));
    }
    runs(c, pos2(left, r.center().y), egui::Align2::LEFT_CENTER, &parts, ink.rule);
    if let Some(badge) = &title.badge {
        let g = c.layout(badge.clone(), bold, Color32::WHITE);
        let w = (g.size().x + 14.0).max(34.0);
        let b = Rect::from_min_max(pos2(right - w, r.top()), pos2(right, r.bottom()));
        c.rect(b, ink.ink, Stroke::NONE);
        c.galley(b.center() - g.size() / 2.0, g, Color32::WHITE, 0.0);
        right -= w;
    }
    if let (Some(side), false) = (&title.side, continued) {
        let side = [Run::new(side.clone(), FontId::proportional(8.0), ink.weak)];
        runs(c, pos2(right - TABLE_PAD, r.center().y), egui::Align2::RIGHT_CENTER, &side, ink.rule);
    }
}

/// The height of a row of [`figures`].
pub const FIGURES_ROW: f32 = 34.0;

/// A row of figures in their frame (a cutting diagram's summary): each cell its label small
/// over its value, the first's large; across `width` at `at`: where it ends.
pub fn figures(c: &mut dyn Canvas, at: Pos2, width: f32, cells: &[(String, String)]) -> f32 {
    const HEIGHT: f32 = FIGURES_ROW;
    let ink = Inks::PAPER;
    let label = FontId::proportional(7.0);
    let value = |i: usize| crate::kit::style::semibold(if i == 0 { 14.0 } else { 10.0 });
    let natural: Vec<f32> = cells
        .iter()
        .enumerate()
        .map(|(i, (l, v))| {
            let lw = c.layout(l.clone(), label.clone(), Color32::BLACK).size().x;
            let vw = runs_width(c, &[Run::new(v.clone(), value(i), Color32::BLACK)]);
            lw.max(vw) + 2.0 * TABLE_PAD
        })
        .collect();
    let sum: f32 = natural.iter().sum();
    let extra = ((width - sum) / cells.len().max(1) as f32).max(0.0);
    let mut x = at.x;
    for (i, (l, v)) in cells.iter().enumerate() {
        let w = natural[i] + extra;
        text(c, pos2(x + TABLE_PAD, at.y + 3.0), egui::Align2::LEFT_TOP, l, label.clone(), ink.weak);
        runs(c, pos2(x + TABLE_PAD, at.y + HEIGHT - 2.0), egui::Align2::LEFT_BOTTOM, &[Run::new(v.clone(), value(i), ink.ink)], ink.rule);
        x += w;
        if i + 1 < cells.len() {
            c.line(&[pos2(x, at.y), pos2(x, at.y + HEIGHT)], Stroke::new(GRID, ink.rule));
        }
    }
    c.rect(Rect::from_min_size(at, vec2(width, HEIGHT)), Color32::TRANSPARENT, Stroke::new(FRAME, ink.ink));
    at.y + HEIGHT
}

/// Where each block of a printed document goes, page by page from the top: the first page under
/// its heading, the others from their top margin.
pub struct Pages<T> {
    pub pages: Vec<Vec<(f32, T)>>,
    y: f32,
    size: egui::Vec2,
}

impl<T> Pages<T> {
    pub fn new(size: egui::Vec2) -> Pages<T> {
        Pages { pages: vec![Vec::new()], y: content(size, true).top(), size }
    }

    /// What the current page holds.
    pub fn content(&self) -> Rect {
        content(self.size, self.pages.len() == 1)
    }

    fn empty(&self) -> bool {
        self.pages.last().is_none_or(Vec::is_empty)
    }

    /// The room left on the current page.
    pub fn room(&self) -> f32 {
        self.content().bottom() - self.y
    }

    /// A new page, unless the current one is still empty.
    pub fn new_page(&mut self) {
        if !self.empty() {
            self.pages.push(Vec::new());
        }
        self.y = self.content().top();
    }

    /// A block `height` high, on a new page when it does not fit what is left of this one.
    pub fn put(&mut self, height: f32, item: T) {
        if height > self.room() && !self.empty() {
            self.new_page();
        }
        self.pages.last_mut().expect("a page").push((self.y, item));
        self.y += height + GAP;
    }

    /// `table`, broken across pages: kept whole on a page when `whole` and it fits one, else its
    /// first rows at least with its title; `item` of each slice, its rows and whether it goes on.
    pub fn put_table(&mut self, table: &Table, whole: bool, item: impl Fn(std::ops::Range<usize>, bool) -> T) {
        let n = table.rows.len();
        let fits_a_page = table.height(n) <= content(self.size, false).height();
        let least = if whole && fits_a_page { n } else { n.min(3) };
        if table.height(least) > self.room() && !self.empty() {
            self.new_page();
        }
        let mut from = 0;
        while from < n || (n == 0 && from == 0) {
            let room = ((self.room() - table.height(0)) / TABLE_ROW).floor().max(0.0) as usize;
            let mut fit = room.min(n - from);
            if fit == 0 && n > 0 {
                if self.empty() {
                    // A page too short for a row: one anyway, never an endless break.
                    fit = 1;
                } else {
                    self.new_page();
                    continue;
                }
            }
            self.pages.last_mut().expect("a page").push((self.y, item(from..from + fit, from > 0)));
            self.y += table.height(fit);
            from += fit;
            if n == 0 {
                break;
            }
            if from < n {
                self.new_page();
            }
        }
        self.y += GAP;
    }

    /// The pages, the empty ones dropped.
    pub fn finish(mut self) -> Vec<Vec<(f32, T)>> {
        self.pages.retain(|p| !p.is_empty());
        self.pages
    }
}
#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A PDF's pages, counted by their dictionaries.
    pub(crate) fn pages(bytes: &[u8]) -> usize {
        let text = String::from_utf8_lossy(bytes);
        text.match_indices("/Type")
            .filter(|(i, _)| {
                let rest = text[i + 5..].trim_start();
                rest.starts_with("/Page") && !rest.starts_with("/Pages")
            })
            .count()
    }

    /// A context whose fonts are the app's, ready to lay out.
    pub(crate) fn context() -> egui::Context {
        let ctx = egui::Context::default();
        crate::kit::style::install_fonts(&ctx);
        ctx.run_ui(egui::RawInput::default(), |_| {}).textures_delta.clear();
        ctx
    }

    #[test]
    fn a_page_of_texts_rects_and_lines_is_a_pdf() {
        let ctx = context();
        let mut doc = PdfDocument::new(&ctx).unwrap();
        doc.page(Paper::A4.points(true), |c| {
            c.rect(Rect::from_min_size(pos2(20.0, 20.0), vec2(100.0, 50.0)), Color32::LIGHT_BLUE, Stroke::new(1.0, Color32::BLACK));
            c.dashed(&[pos2(20.0, 80.0), pos2(200.0, 80.0)], Stroke::new(0.5, Color32::GRAY), 4.0, 4.0);
            text(c, pos2(30.0, 30.0), egui::Align2::LEFT_TOP, "Panneau 2440 × 1220 ↻", FontId::proportional(11.0), Color32::BLACK);
            let g = c.layout("1220".into(), crate::kit::style::semibold(10.0), Color32::BLACK);
            c.galley(pos2(10.0, 200.0), g, Color32::BLACK, -std::f32::consts::FRAC_PI_2);
        })
        .unwrap();
        let bytes = doc.finish().unwrap();
        assert!(bytes.starts_with(b"%PDF"), "a PDF");
        assert!(bytes.len() > 2_000, "its fonts embedded: {} bytes", bytes.len());
    }

    #[test]
    fn a_table_takes_its_width_and_its_rows_height() {
        let ctx = context();
        let painter = egui::Painter::new(ctx.clone(), egui::LayerId::background(), Rect::EVERYTHING);
        let table = Table {
            title: Some(Title::strong("CP Bouleau / 18")),
            headers: vec!["Nom".into(), "Qté".into(), "Longueur".into()],
            spans: Vec::new(),
            rows: vec![vec![TableCell::new("Côté"), TableCell::new("2"), TableCell::new("720")]; 3],
            align: vec![egui::Align::Min, egui::Align::Max, egui::Align::Max],
            fill: 0,
            total: false,
        };
        let widths = table.layout(&painter, 400.0);
        assert!((widths.iter().sum::<f32>() - 400.0).abs() < 0.01, "{widths:?}");
        assert!(widths[1] < widths[2], "a column as wide as its widest text");
        assert_eq!(table.height(3), TITLE_ROW + 4.0 * TABLE_ROW);
        let titled = Table { spans: vec![(1..3, "Débit".into())], ..table };
        assert_eq!(titled.height(3), TITLE_ROW + 5.0 * TABLE_ROW, "a header row more");
    }

    #[test]
    fn papers_turn_landscape() {
        let a4 = Paper::A4.points(false);
        assert!((a4.x - 595.28).abs() < 0.1 && (a4.y - 841.89).abs() < 0.1, "{a4:?}");
        assert_eq!(Paper::A4.points(true), vec2(a4.y, a4.x));
    }
}
