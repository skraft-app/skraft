//! A document's drawing as a PDF (docs/ui/drawing.md#pdf): a page per sheet, at its paper's
//! size; the views' lines, the lines, rectangles and texts as vectors (the texts in the app's
//! font, embedded); the views' pictures (*Rendered*, *Hybrid*) and the images as images.

use glam::{DAffine2, DVec2};
use krilla::color::rgb;
use krilla::geom::{PathBuilder, Point, Size, Transform};
use krilla::image::Image;
use krilla::page::PageSettings;
use krilla::paint::{LineCap, LineJoin, Stroke, StrokeDash};
use krilla::text::{Font, TextDirection};
use krilla::{Data, Document};
use skraft_model::{ElementKind, View, ViewKind};
use skraft_tools::Editor;

use skraft_model::drawing::dims::{LINE_STEP_EM, text_width};

use crate::kit::paper::{PdfCanvas, PdfFonts};
use crate::workspaces::drawing::sheet::{DIM_MM, Fields, THIN_MM, ViewsCache, Wanted, hidden_dash, text_box};

/// The pictures' resolution, dots per inch.
pub const DPI: f64 = 200.0;

/// The pixels per point of a view's picture printed at `dpi`: its lines and edges about as wide
/// as on screen at its resolution.
pub fn picture_ppp(dpi: f64) -> f32 {
    (dpi / 150.0) as f32
}

/// Points (PDF units) per millimetre.
const PT: f64 = 72.0 / 25.4;

/// Presentation `presentation` of `e`'s document as a PDF, each of its sheets a page; `title`
/// its `{document}` field; `ctx`'s fonts measure the parts lists; `picture` draws a view's
/// picture (RGBA, rows top first).
pub fn drawing_pdf(
    ctx: &egui::Context,
    e: &Editor,
    title: &str,
    presentation: skraft_model::Id,
    mut picture: impl FnMut(&Wanted) -> Option<(u32, u32, Vec<u8>)>,
) -> Result<Vec<u8>, String> {
    let d = e.document().drawing();
    let sheets = d.presentation(presentation).map_or(&[][..], |p| p.sheets.as_slice());
    if sheets.is_empty() {
        return Err(skraft_i18n::t!("drawing.no_sheet"));
    }
    let font = Font::new(Data::from(crate::kit::style::PLEX_SANS.to_vec()), 0).ok_or("font")?;
    let fonts = PdfFonts::new()?;
    let mut views = ViewsCache::default();
    let mut document = Document::new();
    for sheet in sheets {
        let (w, h) = (sheet.paper.width, sheet.paper.height);
        let settings = PageSettings::from_wh((w * PT) as f32, (h * PT) as f32).ok_or("paper")?;
        let mut page = document.start_page_with(settings);
        let mut surface = page.surface();
        let at = |p: DVec2| page_point(p, h);
        // What it shows through its occurrences (docs/ui/drawing.md#compositions).
        let placed = d.placed(sheet.id);
        let fields = Fields {
            document: title,
            sheet: &sheet.name,
            number: d.sheet_number(sheet.id).map_or(0, |(n, _)| n),
            count: d.sheet_number(sheet.id).map_or(0, |(_, c)| c),
            scale: placed.iter().find_map(|p| match &p.element.kind {
                ElementKind::View(View { kind: ViewKind::Base { scale, .. }, .. }) => Some(*scale),
                _ => None,
            }),
            values: Some((e.document(), sheet.id)),
        };
        // Its frame, under what it holds.
        if let Some(b) = sheet.border {
            let m = DVec2::splat(b.margin);
            print_border(&mut surface, (m, sheet.paper.size() - m), b.width, h);
        }
        for shown in &placed {
            if shown.hidden {
                continue;
            }
            let el = shown.element;
            // Drawn in its container's axes, the page taking it where its occurrences put it.
            surface.push_transform(&page_transform(shown.transform, h));
            'element: {
                match &el.kind {
                    ElementKind::View(v) => print_view(&mut surface, e, shown, v, h, &mut picture),
                    ElementKind::Text { at: base, text, size, by } => {
                        let words = fields.fill(text, &shown.path);
                        let lines: Vec<&str> = words.lines().collect();
                        let n = lines.len().max(1);
                        let base = *base - by.of_box(DVec2::ZERO, text_box(ctx, &words, *size));
                        // Bottom anchored, as on the sheet: the last line's baseline a descent up.
                        for (i, line) in lines.iter().enumerate() {
                            let baseline = base.y + 0.25 * size + (n - 1 - i) as f64 * LINE_STEP_EM * size;
                            surface.draw_text(
                                at(DVec2::new(base.x, baseline)),
                                font.clone(),
                                (size * PT) as f32,
                                line,
                                false,
                                TextDirection::Auto,
                            );
                        }
                    }
                    ElementKind::Line { from, to } => {
                        polylines(&mut surface, &[vec![*from, *to]], |q| at(*q), stroke(THIN_MM, 30, None));
                    }
                    ElementKind::Rect { min, max } => {
                        let ring = vec![*min, DVec2::new(max.x, min.y), *max, DVec2::new(min.x, max.y), *min];
                        polylines(&mut surface, &[ring], |q| at(*q), stroke(THIN_MM, 30, None));
                    }
                    ElementKind::Circle { center, radius } => {
                        circle(&mut surface, *center, *radius, |q| at(*q), stroke(THIN_MM, 30, None));
                    }
                    ElementKind::Dimension(dim) => print_dimension(&mut surface, e, shown, dim, h, &font),
                    ElementKind::Image { asset, min, max } => {
                        let Some(a) = e.document().asset(asset) else { break 'element };
                        let data = Data::from(a.bytes.to_vec());
                        let Ok(image) = Image::from_png(data.clone(), true).or_else(|_| Image::from_jpeg(data, true)) else {
                            break 'element;
                        };
                        let top_left = at(DVec2::new(min.x, max.y));
                        surface.push_transform(&Transform::from_translate(top_left.x, top_left.y));
                        if let Some(size) = Size::from_wh(((max.x - min.x) * PT) as f32, ((max.y - min.y) * PT) as f32) {
                            surface.draw_image(image, size);
                        }
                        surface.pop();
                    }
                    ElementKind::PartsTable(t) => {
                        let laid = views.table(ctx, e, d, t);
                        push_paper_points(&mut surface, at(laid.top_left(t)), laid.scale);
                        laid.draw(&mut PdfCanvas { surface: &mut surface, fonts: &fonts, ctx });
                        surface.pop();
                    }
                    ElementKind::Marks(m) => {
                        let Some(marks) = views.marks(e, d, m, shown.projection) else { break 'element };
                        push_paper_points(&mut surface, at(marks.origin), marks.scale());
                        marks.draw(&mut PdfCanvas { surface: &mut surface, fonts: &fonts, ctx }, e);
                        surface.pop();
                    }
                    // Never one: `placed` goes through them.
                    ElementKind::Occurrence(_) => {}
                }
            }
            surface.pop();
        }
        surface.finish();
        page.finish();
    }
    document.finish().map_err(|e| format!("{e:?}"))
}

/// Sheet millimetres (y up) to page points (y down), on a page `h` millimetres high.
fn page_point(p: DVec2, h: f64) -> Point {
    Point::from_xy((p.x * PT) as f32, ((h - p.y) * PT) as f32)
}

/// The kit's paper points taken to the page, `scale` millimetres each, their origin at `at`.
fn push_paper_points(surface: &mut krilla::surface::Surface<'_>, at: Point, scale: f64) {
    let k = (scale * PT) as f32;
    surface.push_transform(&Transform::from_row(k, 0.0, 0.0, k, at.x, at.y));
}

/// A line `mm` millimetres wide in the grey `grey` (an sRGB byte), dashed as `dash` (millimetres).
fn stroke(mm: f64, grey: u8, dash: Option<[f64; 2]>) -> Stroke {
    Stroke {
        paint: rgb::Color::new(grey, grey, grey).into(),
        width: (mm * PT) as f32,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        dash: dash.map(|[a, b]| StrokeDash { array: vec![(a * PT) as f32, (b * PT) as f32], offset: 0.0 }),
        ..Stroke::default()
    }
}

/// View `v`, placed as `shown`, on a page `h` millimetres high: its picture (`picture` draws it)
/// under its lines.
fn print_view(
    surface: &mut krilla::surface::Surface<'_>,
    e: &Editor,
    shown: &skraft_model::Placed<'_>,
    v: &View,
    h: f64,
    picture: &mut impl FnMut(&Wanted) -> Option<(u32, u32, Vec<u8>)>,
) {
    let d = e.document().drawing();
    let at = |p: DVec2| page_point(p, h);
    let Some(r) = d.resolve_as(shown.element.id, shown.projection) else { return };
    let Some(p) = crate::workspaces::drawing::sheet::printed(e, shown.element.id, v, &r, DPI) else {
        return;
    };
    // Its picture under its lines, past its frame by its margin.
    if let Some(w) = &p.picture
        && let Some((pw, ph, rgba)) = picture(w)
    {
        let (lo, hi) = (p.frame.0 - DVec2::splat(w.margin), p.frame.1 + DVec2::splat(w.margin));
        let top_left = at(DVec2::new(lo.x, hi.y));
        surface.push_transform(&Transform::from_translate(top_left.x, top_left.y));
        if let Some(size) = Size::from_wh(((hi.x - lo.x) * PT) as f32, ((hi.y - lo.y) * PT) as f32) {
            surface.draw_image(Image::from_rgba8(rgba, pw, ph), size);
        }
        surface.pop();
    }
    if let Some(lines) = &p.lines {
        use skraft_tools::hidden_lines::Stroke as Kind;
        let on_sheet = |q: &DVec2| at(r.at + (*q - p.centre) * p.to_paper);
        // Each stroke's lines in one path, the hidden ones under the others.
        for kind in [Kind::Dashed, Kind::Thin, Kind::Bold] {
            let look = crate::workspaces::drawing::sheet::StrokeLook::of(kind);
            let mm = look.mm();
            // Its round caps lengthen each dash by its width, as much off the gap.
            let dash = look.dashed.then(|| {
                let [on, off] = hidden_dash(mm);
                [on - mm, off + mm]
            });
            let lines = lines.strokes(v.tangent_edges, v.style.hidden_lines()).filter(|(k, _)| *k == kind).map(|(_, l)| l);
            polylines(surface, lines, on_sheet, stroke(mm, look.grey(), dash));
        }
    }
    let look = crate::workspaces::drawing::sheet::StrokeLook::of(skraft_tools::hidden_lines::Stroke::Thin);
    polylines(surface, &p.axes, |q| at(*q), stroke(look.mm(), look.grey(), None));
    if let Some(width) = v.border {
        print_border(surface, p.frame, width, h);
    }
}

/// The rectangle `lo`–`hi` of a sheet's border or a view's, on a page `h` millimetres high.
fn print_border(surface: &mut krilla::surface::Surface<'_>, (lo, hi): (DVec2, DVec2), width: f64, h: f64) {
    let ring = vec![lo, DVec2::new(hi.x, lo.y), hi, DVec2::new(lo.x, hi.y), lo];
    polylines(surface, &[ring], |q| page_point(*q, h), stroke(width, 30, None));
}

/// Dimension `dim`, placed as `shown`, on a page `h` millimetres high: its lines, its arrows
/// filled, its text in `font`.
fn print_dimension(
    surface: &mut krilla::surface::Surface<'_>,
    e: &Editor,
    shown: &skraft_model::Placed<'_>,
    dim: &skraft_model::Dimension,
    h: f64,
    font: &Font,
) {
    let at = |p: DVec2| page_point(p, h);
    let Some(s) = crate::workspaces::drawing::sheet::dim_shape(e, dim, shown.projection).filter(|s| s.drawn()) else {
        return;
    };
    let grey = if s.orphan { 0 } else { 25 };
    let lines: Vec<Vec<DVec2>> = s.lines.iter().map(|[a, b]| vec![*a, *b]).collect();
    for ground in s.grounds() {
        print_white(surface, &ground, h);
    }
    let look = crate::workspaces::drawing::sheet::StrokeLook::of(skraft_tools::hidden_lines::Stroke::Thin);
    polylines(surface, &s.fine, |q| at(*q), stroke(look.mm(), if s.orphan { grey } else { look.grey() }, None));
    polylines(surface, &lines, |q| at(*q), stroke(DIM_MM, grey, None));
    // The arrows filled.
    let mut pb = PathBuilder::new();
    for [t, a, b] in &s.arrows {
        let (t, a, b) = (at(*t), at(*a), at(*b));
        pb.move_to(t.x, t.y);
        pb.line_to(a.x, a.y);
        pb.line_to(b.x, b.y);
        pb.close();
    }
    if let Some(path) = pb.finish() {
        surface.set_stroke(None);
        surface.set_fill(Some(krilla::paint::Fill::default()));
        surface.draw_path(&path);
    }
    // The circles empty, over the lines.
    for (c, radius) in &s.circles {
        let round: Vec<DVec2> = (0..=32).map(|i| *c + DVec2::from_angle(i as f64 * std::f64::consts::TAU / 32.0) * *radius).collect();
        print_white(surface, &round, h);
        polylines(surface, &[round], |q| at(*q), stroke(DIM_MM, grey, None));
    }
    surface.set_stroke(None);
    surface.set_fill(Some(krilla::paint::Fill::default()));
    for t in s.texts() {
        print_text_about(surface, &t, s.text_mm, at(t.at), font);
    }
}

/// The shape of corners `points` filled in white, on a page `h` millimetres high.
fn print_white(surface: &mut krilla::surface::Surface<'_>, points: &[DVec2], h: f64) {
    let mut pb = PathBuilder::new();
    for (i, q) in points.iter().map(|q| page_point(*q, h)).enumerate() {
        if i == 0 { pb.move_to(q.x, q.y) } else { pb.line_to(q.x, q.y) }
    }
    pb.close();
    if let Some(path) = pb.finish() {
        surface.set_stroke(None);
        surface.set_fill(Some(krilla::paint::Fill { paint: rgb::Color::white().into(), ..Default::default() }));
        surface.draw_path(&path);
    }
}

/// A dimension's text `t`, `text_mm` high, about its middle `c` on the page, turned (the page's y
/// down).
fn print_text_about(
    surface: &mut krilla::surface::Surface<'_>,
    t: &skraft_model::drawing::dims::DimText,
    text_mm: f64,
    c: Point,
    font: &Font,
) {
    let size = (text_mm * PT) as f32;
    let width = (text_width(&t.text, text_mm) * PT) as f32;
    surface.push_transform(&Transform::from_row(1.0, 0.0, 0.0, 1.0, c.x, c.y));
    surface.push_transform(&Transform::from_rotate(-(t.angle.to_degrees() as f32)));
    surface.draw_text(Point::from_xy(-width / 2.0, size * 0.35), font.clone(), size, &t.text, false, TextDirection::Auto);
    surface.pop();
    surface.pop();
}

/// The fields presentation `presentation` would print as they are written: shown, not filled by
/// Skraft, with no value where they stand. By name.
pub fn missing_fields(e: &Editor, presentation: skraft_model::Id) -> Vec<String> {
    let doc = e.document();
    let d = doc.drawing();
    let mut out = std::collections::BTreeSet::new();
    for s in d.presentation(presentation).map_or(&[][..], |p| p.sheets.as_slice()) {
        for p in d.placed(s.id).iter().filter(|p| !p.hidden) {
            let ElementKind::Text { text, .. } = &p.element.kind else { continue };
            for name in skraft_model::text_fields(text) {
                if !crate::workspaces::drawing::sheet::FIELDS.contains(&name)
                    && !name.trim().is_empty()
                    && doc.field(s.id, &p.path, name).is_none()
                {
                    out.insert(name.to_owned());
                }
            }
        }
    }
    out.into_iter().collect()
}

/// `t`, from a container's axes to the sheet's, as it acts on the page of a sheet `h` high
/// (points, y down).
fn page_transform(t: DAffine2, h: f64) -> Transform {
    let m = t.matrix2;
    let origin = t.transform_point2(DVec2::new(0.0, h));
    Transform::from_row(
        m.x_axis.x as f32,
        -m.x_axis.y as f32,
        -m.y_axis.x as f32,
        m.y_axis.y as f32,
        (origin.x * PT) as f32,
        ((h - origin.y) * PT) as f32,
    )
}

/// `lines` (each a polyline) stroked as one path.
fn polylines<L: AsRef<[DVec2]>>(
    surface: &mut krilla::surface::Surface<'_>,
    lines: impl IntoIterator<Item = L>,
    at: impl Fn(&DVec2) -> Point,
    stroke: Stroke,
) {
    let mut pb = PathBuilder::new();
    for poly in lines.into_iter() {
        let poly = poly.as_ref();
        if poly.len() < 2 {
            continue;
        }
        let p0 = at(&poly[0]);
        pb.move_to(p0.x, p0.y);
        for q in &poly[1..] {
            let q = at(q);
            pb.line_to(q.x, q.y);
        }
    }
    let Some(path) = pb.finish() else { return };
    surface.set_fill(None);
    surface.set_stroke(Some(stroke));
    surface.draw_path(&path);
    surface.set_stroke(None);
}

/// A circle stroked, as four cubic arcs (a curve in the PDF, whatever the zoom).
fn circle(surface: &mut krilla::surface::Surface<'_>, c: DVec2, r: f64, at: impl Fn(&DVec2) -> Point, stroke: Stroke) {
    // The handles' length for a quarter circle.
    const K: f64 = 0.552_284_749_830_793_6;
    let on = |x: f64, y: f64| at(&(c + DVec2::new(x, y) * r));
    let mut pb = PathBuilder::new();
    let start = on(1.0, 0.0);
    pb.move_to(start.x, start.y);
    for [a, b, q] in [
        [(1.0, K), (K, 1.0), (0.0, 1.0)],
        [(-K, 1.0), (-1.0, K), (-1.0, 0.0)],
        [(-1.0, -K), (-K, -1.0), (0.0, -1.0)],
        [(K, -1.0), (1.0, -K), (1.0, 0.0)],
    ] {
        let (a, b, q) = (on(a.0, a.1), on(b.0, b.1), on(q.0, q.1));
        pb.cubic_to(a.x, a.y, b.x, b.y, q.x, q.y);
    }
    pb.close();
    let Some(path) = pb.finish() else { return };
    surface.set_fill(None);
    surface.set_stroke(Some(stroke));
    surface.draw_path(&path);
    surface.set_stroke(None);
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use glam::DVec2;
    use skraft_model::{Container, Direction, Document, ElementKind, Look, Operation, Side, Subject, View, ViewKind, ViewStyle};
    use skraft_tools::Editor;

    /// A sheet from the default template, a view of the model from the front and its right and
    /// above projections, all in lines; written as a PDF.
    fn sheet_of(doc: Document) -> (Editor, Vec<u8>) {
        let hold = skraft_kernel::Held::default();
        let mut e = Editor::new(doc, Box::new(hold.clone()));
        hold.settle(|| e.poll());
        let template = Arc::new(Document::default_template());
        let sheet =
            e.apply(Operation::AddSheetFrom { template, sheet: None, presentation: None, name: None }).unwrap().unwrap().sheet.unwrap();
        hold.settle(|| e.poll());
        let to = Container::Sheet(sheet);
        let view = |kind| {
            ElementKind::View(View {
                name: "V".into(),
                kind,
                style: ViewStyle::Lines,
                crop: None,
                transparent: false,
                tangent_edges: Default::default(),
                centre_lines: false,
                explode: glam::DVec3::ZERO,
                margin: 0.0,
                border: None,
                size: None,
            })
        };
        let base =
            ViewKind::Base { subject: Subject::Model, look: Look::Standard(Direction::Front), scale: 0.1, at: DVec2::new(110.0, 110.0) };
        let front = e.apply(Operation::AddElement { to, anchor: None, element: view(base) }).unwrap().unwrap().element.unwrap();
        for (side, distance) in [(Side::Right, 150.0), (Side::Above, 110.0)] {
            e.apply(Operation::AddElement { to, anchor: None, element: view(ViewKind::Projected { base: front, side, distance }) })
                .unwrap();
        }
        hold.settle(|| e.poll());
        let presentation = e.document().drawing().presentations[0].id;
        let bytes = super::drawing_pdf(&crate::kit::paper::tests::context(), &e, "Test.skraft", presentation, |_| None).unwrap();
        (e, bytes)
    }

    #[test]
    fn a_drawing_is_a_pdf_a_page_a_sheet() {
        let mut doc = Document::new();
        let root = doc.root();
        let mut h = skraft_model::History::new(doc);
        h.apply(Operation::AddPrimitive {
            context: root,
            primitive: skraft_model::Primitive::Box { origin: glam::DVec3::ZERO, size: glam::DVec3::new(600.0, 400.0, 300.0) },
            placement: glam::DAffine3::IDENTITY,
            material: None,
        })
        .unwrap();
        doc = h.document().clone();
        let (_, bytes) = sheet_of(doc);
        assert!(bytes.starts_with(b"%PDF-"), "a PDF");
        assert!(bytes.trim_ascii_end().ends_with(b"%%EOF"), "written to its end");
        assert!(bytes.len() > 2_000, "the title block's font and the lines: {} bytes", bytes.len());
    }

    #[test]
    fn an_occurrence_acts_on_the_page_as_on_the_sheet() {
        let h = 297.0;
        let page = |p: DVec2| DVec2::new(p.x * super::PT, (h - p.y) * super::PT);
        let t = glam::DAffine2::from_angle_translation(0.7, DVec2::new(120.0, 40.0));
        let m = super::page_transform(t, h);
        for p in [DVec2::ZERO, DVec2::new(10.0, 5.0), DVec2::new(-30.0, 200.0)] {
            let q = page(p);
            let got = DVec2::new(
                m.sx() as f64 * q.x + m.kx() as f64 * q.y + m.tx() as f64,
                m.ky() as f64 * q.x + m.sy() as f64 * q.y + m.ty() as f64,
            );
            assert!((got - page(t.transform_point2(p))).length() < 1e-3, "{got} at {p}");
        }
    }

    #[test]
    fn a_presentation_is_a_pdf_of_its_own_sheets() {
        let hold = skraft_kernel::Held::default();
        let mut e = Editor::new(Document::new(), Box::new(hold));
        let add = |e: &mut Editor, paper| e.apply(Operation::AddPresentation { name: None, paper }).unwrap().unwrap().presentation.unwrap();
        let (two, one, none) = (add(&mut e, Some(skraft_model::Paper::A3)), add(&mut e, Some(skraft_model::Paper::A4)), add(&mut e, None));
        e.apply(Operation::AddSheet { presentation: Some(two), name: None, paper: skraft_model::Paper::A3 }).unwrap();
        // Its page objects: « /Type /Page », spaced or not, and not « /Pages ».
        let pages = |bytes: &[u8]| {
            let text = String::from_utf8_lossy(bytes);
            text.match_indices("/Type")
                .filter(|(i, _)| {
                    let rest = text[i + 5..].trim_start();
                    rest.starts_with("/Page") && !rest.starts_with("/Pages")
                })
                .count()
        };
        assert_eq!(pages(&super::drawing_pdf(&crate::kit::paper::tests::context(), &e, "T", two, |_| None).unwrap()), 2);
        assert_eq!(pages(&super::drawing_pdf(&crate::kit::paper::tests::context(), &e, "T", one, |_| None).unwrap()), 1);
        assert!(super::drawing_pdf(&crate::kit::paper::tests::context(), &e, "T", none, |_| None).is_err(), "no sheet, no PDF");
    }

    #[test]
    fn the_fields_a_pdf_would_print_unfilled_are_named() {
        use skraft_model::{Container, FieldOn, Value};
        let mut e = Editor::new(Document::new(), Box::new(skraft_kernel::Held::default()));
        let made = e.apply(Operation::AddPresentation { name: None, paper: Some(skraft_model::Paper::A3) }).unwrap().unwrap();
        let (p, s) = (made.presentation.unwrap(), made.sheet.unwrap());
        let text = |t: &str| ElementKind::Text { at: DVec2::ZERO, text: t.into(), size: 3.0, by: skraft_model::PaperAnchor::BottomLeft };
        for t in ["{client} {indice} {date}", "{sheet.number}"] {
            e.apply(Operation::AddElement { to: Container::Sheet(s), anchor: None, element: text(t) }).unwrap();
        }
        let hidden = e
            .apply(Operation::AddElement { to: Container::Sheet(s), anchor: None, element: text("{secret}") })
            .unwrap()
            .unwrap()
            .element
            .unwrap();
        e.apply(Operation::SetElementState { elements: vec![hidden], hidden: Some(true), locked: None }).unwrap();
        assert_eq!(super::missing_fields(&e, p), ["client", "indice"], "Skraft's own and what is hidden left out");
        let value = Some(Value::Text("Martin".into()));
        e.apply(Operation::SetField { on: FieldOn::Presentation(p), key: "user.client".into(), value }).unwrap();
        assert_eq!(super::missing_fields(&e, p), ["indice"]);
    }

    /// A view's parts list prints its rows; its box is the one it was laid out at.
    #[test]
    fn a_views_parts_list_prints() {
        use skraft_model::{PaperAnchor, PartsTable, TableColumn};
        let mut h = skraft_model::History::new(Document::new());
        let root = h.document().root();
        for k in 1..=3 {
            let primitive = skraft_model::Primitive::Box {
                origin: glam::DVec3::X * 500.0 * k as f64,
                size: glam::DVec3::new(300.0, 100.0 * k as f64, 18.0),
            };
            h.apply(Operation::AddPrimitive { context: root, primitive, placement: glam::DAffine3::IDENTITY, material: None }).unwrap();
        }
        let (mut e, plain) = sheet_of(h.document().clone());
        let d = e.document().drawing();
        let (presentation, sheet) = (d.presentations[0].id, d.presentations[0].sheets[0].id);
        let view = d.presentations[0].sheets[0].elements.iter().find(|el| matches!(el.kind, ElementKind::View(_))).unwrap().id;
        let table = PartsTable::new(view, DVec2::new(20.0, 190.0));
        let ctx = crate::kit::paper::tests::context();
        let mut cache = crate::workspaces::drawing::sheet::PartsCache::default();
        let (lo, hi) = cache.table(&ctx, &e, d, &table).bounds(&table);
        assert_eq!((lo.x, hi.y), (20.0, 190.0));
        // A header and three rows, 14 points each for a text of 8.5.
        assert!(((hi - lo).y - 4.0 * 14.0 * 3.0 / 8.5).abs() < 1e-3, "{lo} {hi}");
        let thin = PartsTable { without: vec![TableColumn::Material, TableColumn::Thickness], ..table.clone() };
        let (a, b) = cache.table(&ctx, &e, d, &thin).bounds(&thin);
        // Placed by its top right corner: that one stays as columns go.
        let (right, fewer) = (table.placed_by(PaperAnchor::TopRight, (lo, hi)), thin.placed_by(PaperAnchor::TopRight, (lo, hi)));
        let same = cache.table(&ctx, &e, d, &right).bounds(&right);
        assert!(same.0.distance(lo) + same.1.distance(hi) < 1e-9, "where it was");
        let (low, high) = cache.table(&ctx, &e, d, &fewer).bounds(&fewer);
        assert!(high.distance(hi) < 1e-9 && low.x > lo.x + 1.0);
        assert!((b - a).x < (hi - lo).x, "two columns less");
        e.apply(Operation::AddElement { to: Container::Sheet(sheet), anchor: None, element: ElementKind::PartsTable(table) }).unwrap();
        let bytes = super::drawing_pdf(&ctx, &e, "T", presentation, |_| None).unwrap();
        assert!(bytes.len() > plain.len(), "{} {}", bytes.len(), plain.len());
        let marks = ElementKind::Marks(skraft_model::Marks { coloured: true, ..skraft_model::Marks::new(view) });
        e.apply(Operation::AddElement { to: Container::Sheet(sheet), anchor: None, element: marks }).unwrap();
        let marked = super::drawing_pdf(&ctx, &e, "T", presentation, |_| None).unwrap();
        assert!(marked.len() > bytes.len(), "{} {}", marked.len(), bytes.len());
        if let Ok(out) = std::env::var("DRAW_OUT") {
            std::fs::write(std::path::Path::new(&out).join("parts_table.pdf"), &marked).unwrap();
        }
        // Turned, they print as much, elsewhere.
        let list = e.document().drawing().presentations[0].sheets[0].elements.clone();
        let table = list.iter().find(|el| matches!(el.kind, ElementKind::PartsTable(_))).unwrap();
        let view = list.iter().find(|el| el.id == view).unwrap();
        for (el, b) in [(view, (DVec2::new(80.0, 95.0), DVec2::new(140.0, 125.0))), (table, (lo, hi))] {
            let el = el.turned(0.5, b);
            e.apply(Operation::TurnElement { element: el.id, rotation: el.rotation, kind: el.kind }).unwrap();
        }
        let turned = super::drawing_pdf(&ctx, &e, "T", presentation, |_| None).unwrap();
        assert!(turned != marked && turned.len().abs_diff(marked.len()) < marked.len() / 10, "{} {}", turned.len(), marked.len());
        if let Ok(out) = std::env::var("DRAW_OUT") {
            std::fs::write(std::path::Path::new(&out).join("turned.pdf"), &turned).unwrap();
        }
    }

    #[test]
    fn a_perspective_view_prints_its_lines_within_its_frame() {
        let mut h = skraft_model::History::new(Document::new());
        let root = h.document().root();
        h.apply(Operation::AddPrimitive {
            context: root,
            primitive: skraft_model::Primitive::Box { origin: glam::DVec3::ZERO, size: glam::DVec3::new(600.0, 400.0, 300.0) },
            placement: glam::DAffine3::IDENTITY,
            material: None,
        })
        .unwrap();
        let hold = skraft_kernel::Held::default();
        let mut e = Editor::new(h.document().clone(), Box::new(hold.clone()));
        hold.settle(|| e.poll());
        let sheet =
            e.apply(Operation::AddPresentation { name: None, paper: Some(skraft_model::Paper::A3) }).unwrap().unwrap().sheet.unwrap();
        let eye = glam::DVec3::new(-700.0, -900.0, 600.0);
        let lens = skraft_model::Perspective { eye, fov_y: 0.5, size: DVec2::new(160.0, 100.0) };
        let look = Look::Camera { forward: glam::DVec3::new(300.0, 200.0, 150.0) - eye, up: glam::DVec3::Z, perspective: Some(lens) };
        let at = DVec2::new(210.0, 150.0);
        let kind = ViewKind::Base { subject: Subject::Model, look, scale: 1.0, at };
        let element = ElementKind::View(View {
            name: "V".into(),
            kind,
            style: ViewStyle::Lines,
            crop: None,
            transparent: false,
            tangent_edges: Default::default(),
            centre_lines: false,
            explode: glam::DVec3::ZERO,
            margin: 0.0,
            border: Some(0.5),
            size: None,
        });
        let id = e.apply(Operation::AddElement { to: Container::Sheet(sheet), anchor: None, element }).unwrap().unwrap().element.unwrap();
        hold.settle(|| e.poll());
        let r = e.document().drawing().resolve(id).unwrap();
        let ElementKind::View(v) = &e.document().drawing().element(id).unwrap().kind else { panic!("a view") };
        let p = crate::workspaces::drawing::sheet::printed(&e, id, v, &r, super::DPI).unwrap();
        let lines = p.lines.as_ref().unwrap();
        let on_paper: Vec<DVec2> = lines.visible.iter().flatten().map(|q| r.at + (*q - p.centre) * p.to_paper).collect();
        assert!(on_paper.len() >= 9, "a box's seen edges");
        let (lo, hi) = on_paper.iter().fold((DVec2::INFINITY, DVec2::NEG_INFINITY), |(a, z), q| (a.min(*q), z.max(*q)));
        assert!(lo.cmpge(p.frame.0 - 1e-6).all() && hi.cmple(p.frame.1 + 1e-6).all(), "{lo} {hi} in {:?}", p.frame);
        assert!((hi - lo).max_element() > 40.0, "and it fills a good part of it: {lo} {hi}");
        if let Ok(out) = std::env::var("DRAW_OUT") {
            let presentation = e.document().drawing().presentations[0].id;
            let bytes = super::drawing_pdf(&crate::kit::paper::tests::context(), &e, "Test.skraft", presentation, |_| None).unwrap();
            std::fs::write(std::path::Path::new(&out).join("perspective.pdf"), bytes).unwrap();
        }
    }

    /// The drawing of a model (`DRAW_MODEL`) written to `DRAW_OUT/drawing.pdf`, to look at.
    #[test]
    #[ignore]
    fn write_a_model_drawing() {
        let (Ok(path), Ok(out)) = (std::env::var("DRAW_MODEL"), std::env::var("DRAW_OUT")) else {
            eprintln!("DRAW_MODEL or DRAW_OUT unset: nothing to do");
            return;
        };
        let doc = Document::read_file(&std::fs::read(path).unwrap()).unwrap().0;
        let (_, bytes) = sheet_of(doc);
        std::fs::write(std::path::Path::new(&out).join("drawing.pdf"), bytes).unwrap();
    }
}
