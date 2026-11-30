//! Exporting a model for a printer's slicer (docs/io/export.md,
//! docs/decisions/0059-exporters-step-exact-skp-meshed.md): each part's final shape meshed into
//! closed triangles, written as a binary STL — every placed part in one triangle list — or as a
//! 3MF — an object per part, placed by a build item per occurrence, its colour a base
//! material —, off the UI thread.

use serde::{Deserialize, Serialize};

use crate::{ExportProduct, Facets};

/// What to write: products, the top one, the format, how fine curved faces are.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MeshExport {
    /// Every product written; placements rigid, a mirror placing a mirrored twin.
    pub products: Vec<ExportProduct>,
    /// Index of the top product, placed at the file's origin.
    pub root: usize,
    pub format: MeshFormat,
    pub facets: Facets,
    /// The model's title (a 3MF's metadata).
    pub title: String,
    /// The program that writes it (an STL's header, a 3MF's metadata).
    pub program: String,
}

/// A triangle file format.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum MeshFormat {
    /// Binary STL: triangles only, no units (millimetres by custom), no colours.
    #[default]
    Stl,
    /// 3MF: objects in millimetres, placed, coloured.
    ThreeMf,
}

#[cfg(feature = "engine")]
pub(crate) mod write {
    use std::collections::HashMap;
    use std::fmt::Write as _;
    use std::io::Write as _;

    use glam::{DAffine3, DVec3};

    use super::{MeshExport, MeshFormat};
    use crate::export::PaintKey;
    use crate::{Error, ExportBody, ExportProduct, Facets, Paint, Result, Solid};

    fn err(message: impl Into<String>) -> Error {
        Error::Kernel { call: "mesh export".into(), message: message.into() }
    }

    /// A body's closed triangles (mm): welded vertices, each triangle turning outwards by the
    /// right hand, and the record face it comes from.
    #[derive(Debug, Default)]
    pub(crate) struct Triangles {
        pub vertices: Vec<DVec3>,
        pub triangles: Vec<[u32; 3]>,
        pub faces: Vec<u32>,
    }

    /// `solid` meshed at `facets`, its facets' corners welded (to a nanometre), degenerate
    /// triangles left out; mirrored across its YZ plane (x → −x, the triangles turned back)
    /// when `mirrored`.
    pub(crate) fn triangles(solid: &Solid, facets: Facets, mirrored: bool) -> Result<Triangles> {
        let record = solid.record();
        if record.faces.is_empty() {
            return Ok(Triangles::default());
        }
        let size = solid.vertex_bounds().map(|(lo, hi)| (hi - lo).length()).filter(|s| *s > 1e-6).unwrap_or(100.0);
        let tess = crate::engine::guarded("mesh", || {
            let (plan, _) = solidcore_tess::plan(record, &facets.tolerance(size), size).map_err(|e| Error::Mesh(e.to_string()))?;
            Ok(plan.evaluate().0)
        })?;
        let mut weld: HashMap<[i64; 3], u32> = HashMap::new();
        let mut out = Triangles::default();
        let ids: Vec<u32> = tess
            .positions
            .iter()
            .map(|p| {
                let key = [p.x, p.y, p.z].map(|c| (c * 1e6).round() as i64);
                *weld.entry(key).or_insert_with(|| {
                    let x = if mirrored { -p.x } else { p.x };
                    out.vertices.push(DVec3::new(x, p.y, p.z));
                    (out.vertices.len() - 1) as u32
                })
            })
            .collect();
        for (t, f) in tess.triangles.iter().zip(&tess.tri_face) {
            let [a, b, c] = t.map(|i| ids[i as usize]);
            if a != b && b != c && a != c {
                out.triangles.push(if mirrored { [a, c, b] } else { [a, b, c] });
                out.faces.push(*f);
            }
        }
        Ok(out)
    }

    /// Every body `products[i]` places, at its placement in the file (`t`, from the top).
    fn placed<'a>(products: &'a [ExportProduct], i: usize, t: DAffine3, out: &mut Vec<(&'a ExportBody, DAffine3)>) {
        let Some(p) = products.get(i) else { return };
        out.extend(p.bodies.iter().map(|b| (b, t)));
        for (c, placement, _) in &p.children {
            placed(products, *c, t * *placement, out);
        }
    }

    /// The bytes of `export` as an STL or a 3MF file; the bodies' records found by `input`, each
    /// meshed once, in parallel.
    pub(crate) fn export<'a>(export: &MeshExport, input: &dyn Fn(u32) -> Result<&'a Solid>) -> Result<Vec<u8>> {
        let products = &export.products;
        if export.root >= products.len() {
            return Err(err("no top product"));
        }
        let bodies: Vec<(&ExportBody, &Solid)> =
            products.iter().flat_map(|p| &p.bodies).map(|b| Ok((b, input(b.solid)?))).collect::<Result<_>>()?;
        let facets = export.facets;
        let meshes = crate::parallel_map(&bodies, |(b, s)| triangles(s, facets, b.mirrored));
        let mut meshed: HashMap<*const ExportBody, Triangles> = HashMap::new();
        for ((b, _), m) in bodies.iter().zip(meshes) {
            meshed.insert(*b as *const ExportBody, m?);
        }
        let mut items = Vec::new();
        placed(products, export.root, DAffine3::IDENTITY, &mut items);
        let mesh_of = |b: &ExportBody| meshed.get(&(b as *const ExportBody));
        match export.format {
            MeshFormat::Stl => Ok(stl(&items, &mesh_of, &export.program)),
            MeshFormat::ThreeMf => three_mf(export, &bodies, &items, &mesh_of),
        }
    }

    /// A binary STL: an 80-byte header, the count, then each triangle — its normal, its three
    /// corners (f32, mm) and two zero bytes —, every placed body's in the file's axes.
    fn stl<'a>(items: &[(&ExportBody, DAffine3)], mesh_of: &dyn Fn(&ExportBody) -> Option<&'a Triangles>, program: &str) -> Vec<u8> {
        let count: usize = items.iter().filter_map(|(b, _)| mesh_of(b)).map(|m| m.triangles.len()).sum();
        let mut out = Vec::with_capacity(84 + 50 * count);
        // Not starting with « solid »: some readers take such a header for an ASCII file.
        let mut header = format!("{program} binary STL, millimetres").into_bytes();
        header.resize(80, b' ');
        out.extend_from_slice(&header);
        out.extend_from_slice(&(count as u32).to_le_bytes());
        for (b, t) in items {
            let Some(m) = mesh_of(b) else { continue };
            let world: Vec<DVec3> = m.vertices.iter().map(|v| t.transform_point3(*v)).collect();
            for tri in &m.triangles {
                let [a, b, c] = tri.map(|i| world[i as usize]);
                let n = (b - a).cross(c - a).normalize_or_zero();
                for v in [n, a, b, c] {
                    for x in v.to_array() {
                        out.extend_from_slice(&(x as f32).to_le_bytes());
                    }
                }
                out.extend_from_slice(&[0, 0]);
            }
        }
        out
    }

    /// The paints of a 3MF, each once: its base materials (`basematerials`).
    #[derive(Default)]
    struct Bases {
        index: HashMap<PaintKey, usize>,
        list: Vec<Paint>,
    }

    impl Bases {
        fn of(&mut self, p: &Paint) -> usize {
            *self.index.entry(p.key()).or_insert_with(|| {
                self.list.push(p.clone());
                self.list.len() - 1
            })
        }
    }

    /// A length as 3MF writes it: the shortest decimal reading back the same, to a nanometre.
    fn num(x: f64) -> String {
        let r = (x * 1e6).round() / 1e6;
        format!("{}", r + 0.0)
    }

    /// A coefficient of a turn as 3MF writes it: the shortest decimal reading back the same,
    /// its noise around zero dropped.
    fn unit(x: f64) -> String {
        if x.abs() < 1e-12 { "0".into() } else { format!("{x}") }
    }

    /// `s` fit for an XML attribute or text.
    fn escape(s: &str) -> String {
        let mut out = String::with_capacity(s.len());
        for c in s.chars() {
            match c {
                '&' => out.push_str("&amp;"),
                '<' => out.push_str("&lt;"),
                '>' => out.push_str("&gt;"),
                '"' => out.push_str("&quot;"),
                '\'' => out.push_str("&apos;"),
                c if (c as u32) < 0x20 && !matches!(c, '\t' | '\n' | '\r') => {}
                c => out.push(c),
            }
        }
        out
    }

    /// The base material id: the paints' group, the objects numbered after it.
    const BASES_ID: usize = 1;

    /// A 3MF (3MF Core 1.3): an object per body — its mesh written once, named after its part,
    /// its colour a base material, the faces painted on their own by their triangles —, a
    /// build item per placed body, its placement in the item's transform; in millimetres.
    fn three_mf<'a>(
        export: &MeshExport,
        bodies: &[(&ExportBody, &Solid)],
        items: &[(&ExportBody, DAffine3)],
        mesh_of: &dyn Fn(&ExportBody) -> Option<&'a Triangles>,
    ) -> Result<Vec<u8>> {
        let mut bases = Bases::default();
        let mut objects = String::new();
        let mut object_of: HashMap<*const ExportBody, usize> = HashMap::new();
        for (b, _) in bodies {
            let Some(m) = mesh_of(b).filter(|m| !m.triangles.is_empty()) else { continue };
            let id = BASES_ID + 1 + object_of.len();
            object_of.insert(*b as *const ExportBody, id);
            // A triangle's colour needs one on its object (3MF): a part without colour, but faces
            // with theirs, takes a neutral one.
            let color = match &b.color {
                Some(p) => Some(bases.of(p)),
                None if !b.faces.is_empty() => Some(bases.of(&Paint::new("Skraft", [200, 200, 200]))),
                None => None,
            };
            let faces: HashMap<u32, usize> = b.faces.iter().map(|(f, p)| (*f, bases.of(p))).collect();
            let _ = write!(objects, r#"<object id="{id}" type="model" name="{}""#, escape(&b.name));
            if let Some(c) = color {
                let _ = write!(objects, r#" pid="{BASES_ID}" pindex="{c}""#);
            }
            objects.push_str("><mesh><vertices>");
            for v in &m.vertices {
                let _ = write!(objects, r#"<vertex x="{}" y="{}" z="{}"/>"#, num(v.x), num(v.y), num(v.z));
            }
            objects.push_str("</vertices><triangles>");
            for (t, f) in m.triangles.iter().zip(&m.faces) {
                let _ = write!(objects, r#"<triangle v1="{}" v2="{}" v3="{}""#, t[0], t[1], t[2]);
                if let Some(p) = faces.get(f).filter(|p| Some(**p) != color) {
                    let _ = write!(objects, r#" pid="{BASES_ID}" p1="{p}""#);
                }
                objects.push_str("/>");
            }
            objects.push_str("</triangles></mesh></object>\n");
        }

        let mut model = String::new();
        model.push_str(concat!(
            r#"<?xml version="1.0" encoding="UTF-8"?>"#,
            "\n",
            r#"<model unit="millimeter" xml:lang="en-US" xmlns="http://schemas.microsoft.com/3dmanufacturing/core/2015/02">"#,
            "\n"
        ));
        let _ = writeln!(model, r#"<metadata name="Title">{}</metadata>"#, escape(&export.title));
        let _ = writeln!(model, r#"<metadata name="Application">{}</metadata>"#, escape(&export.program));
        model.push_str("<resources>\n");
        if !bases.list.is_empty() {
            let _ = write!(model, r#"<basematerials id="{BASES_ID}">"#);
            for p in &bases.list {
                let [r, g, b] = p.rgb;
                let _ = write!(model, r##"<base name="{}" displaycolor="#{r:02X}{g:02X}{b:02X}"/>"##, escape(&p.name));
            }
            model.push_str("</basematerials>\n");
        }
        model.push_str(&objects);
        model.push_str("</resources>\n<build>\n");
        for (b, t) in items {
            let Some(id) = object_of.get(&(*b as *const ExportBody)) else { continue };
            // 3MF's matrix multiplies a row vector: its rows are the axes' images, then the move.
            let (m, o) = (t.matrix3, t.translation);
            // The axes at full precision (rounded, a turn would no longer be one), the move as
            // a length.
            let axes = [m.x_axis, m.y_axis, m.z_axis].map(|v| v.to_array().map(unit).join(" "));
            let rows = [axes[0].clone(), axes[1].clone(), axes[2].clone(), o.to_array().map(num).join(" ")];
            let _ = writeln!(model, r#"<item objectid="{id}" transform="{}"/>"#, rows.join(" "));
        }
        model.push_str("</build>\n</model>\n");

        let parts: [(&str, &str); 3] = [
            (
                "[Content_Types].xml",
                concat!(
                    r#"<?xml version="1.0" encoding="UTF-8"?>"#,
                    r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">"#,
                    r#"<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>"#,
                    r#"<Default Extension="model" ContentType="application/vnd.ms-package.3dmanufacturing-3dmodel+xml"/>"#,
                    "</Types>"
                ),
            ),
            (
                "_rels/.rels",
                concat!(
                    r#"<?xml version="1.0" encoding="UTF-8"?>"#,
                    r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">"#,
                    r#"<Relationship Target="/3D/3dmodel.model" Id="rel0" Type="http://schemas.microsoft.com/3dmanufacturing/2013/01/3dmodel"/>"#,
                    "</Relationships>"
                ),
            ),
            ("3D/3dmodel.model", &model),
        ];
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let options = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        let zip_err = |e: &dyn std::fmt::Display| err(e.to_string());
        for (name, text) in parts {
            zip.start_file(name, options).map_err(|e| zip_err(&e))?;
            zip.write_all(text.as_bytes()).map_err(|e| zip_err(&e))?;
        }
        Ok(zip.finish().map_err(|e| zip_err(&e))?.into_inner())
    }
}

#[cfg(all(test, feature = "engine"))]
mod tests {
    use std::collections::HashMap;
    use std::io::Read;
    use std::sync::Arc;

    use glam::{DAffine3, DVec3};

    use super::*;
    use crate::{ExportBody, Job, Output, Paint, Solid, Task};

    fn written(export: MeshExport, inputs: Vec<Arc<Solid>>) -> Vec<u8> {
        let job = Job { inputs, tasks: vec![Task::ExportMesh { export: Box::new(export) }] };
        match crate::run(&job).unwrap().pop() {
            Some(Output::MeshFile(bytes)) => bytes,
            o => panic!("{o:?}"),
        }
    }

    /// An STL's triangles read back.
    fn read_stl(bytes: &[u8]) -> Vec<[DVec3; 3]> {
        let count = u32::from_le_bytes(bytes[80..84].try_into().unwrap()) as usize;
        assert_eq!(bytes.len(), 84 + 50 * count);
        let f = |at: usize| f32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()) as f64;
        (0..count)
            .map(|k| {
                let at = 84 + 50 * k + 12;
                [0, 1, 2].map(|c| DVec3::new(f(at + 12 * c), f(at + 12 * c + 4), f(at + 12 * c + 8)))
            })
            .collect()
    }

    /// The volume triangles enclose (positive when they turn outwards), and whether every edge
    /// is run once each way (closed and consistently turned), corners welded to a micrometre.
    fn volume_closed(tris: &[[DVec3; 3]]) -> (f64, bool) {
        let key = |p: DVec3| [p.x, p.y, p.z].map(|c| (c * 1e3).round() as i64);
        let mut edges: HashMap<([i64; 3], [i64; 3]), i32> = HashMap::new();
        let mut volume = 0.0;
        for [a, b, c] in tris {
            volume += a.dot(b.cross(*c)) / 6.0;
            for (p, q) in [(a, b), (b, c), (c, a)] {
                let (p, q) = (key(*p), key(*q));
                *edges.entry((p.min(q), p.max(q))).or_default() += if p < q { 1 } else { -1 };
            }
        }
        (volume, edges.values().all(|n| *n == 0))
    }

    fn body(solid: u32, mirrored: bool, color: Option<Paint>) -> ExportBody {
        ExportBody { name: "Planche".into(), solid, mirrored, color, faces: vec![] }
    }

    /// A holed plate placed twice, once through a mirror (its twin, as the model gathers it):
    /// one closed STL holding both, each where it was placed, turned outwards, its volume the
    /// solid's to the facets' chord.
    #[test]
    fn an_stl_holds_every_placed_part_closed() {
        let plate = Solid::new_box(DVec3::ZERO, DVec3::new(100.0, 100.0, 10.0)).unwrap();
        let hole = crate::Primitive::Cylinder { origin: DVec3::new(50.0, 50.0, -1.0), radius: 10.0, height: 12.0 }.build().unwrap();
        let plate = Arc::new(plate.boolean(&hole, crate::BooleanOp::Difference).unwrap());
        let exact = plate.volume().unwrap();
        let export = MeshExport {
            products: vec![
                ExportProduct { name: "Plaque".into(), bodies: vec![body(0, false, None)], children: vec![] },
                ExportProduct { name: "Plaque".into(), bodies: vec![body(0, true, None)], children: vec![] },
                ExportProduct {
                    name: "Meuble".into(),
                    bodies: vec![],
                    children: vec![
                        (0, DAffine3::IDENTITY, "A".into()),
                        (1, DAffine3::from_translation(DVec3::new(-300.0, 0.0, 0.0)), "B".into()),
                    ],
                },
            ],
            root: 2,
            format: MeshFormat::Stl,
            facets: Facets::Normal,
            title: "Meuble".into(),
            program: "Skraft test".into(),
        };
        let bytes = written(export, vec![plate]);
        assert!(!bytes.starts_with(b"solid"));
        let tris = read_stl(&bytes);
        let (volume, closed) = volume_closed(&tris);
        assert!(closed);
        assert!((volume - 2.0 * exact).abs() < 0.01 * exact, "{volume} vs {}", 2.0 * exact);
        let xs: Vec<f64> = tris.iter().flatten().map(|p| p.x).collect();
        let (lo, hi) = xs.iter().fold((f64::MAX, f64::MIN), |(l, h), x| (l.min(*x), h.max(*x)));
        assert!((lo + 400.0).abs() < 1e-3 && (hi - 100.0).abs() < 1e-3, "{lo} {hi}");
    }

    /// Finer facets make more triangles, the curved faces closer to the solid.
    #[test]
    fn facets_follow_the_choice() {
        let cyl = crate::Primitive::Cylinder { origin: DVec3::ZERO, radius: 20.0, height: 10.0 }.build().unwrap();
        let count = |f| write::triangles(&cyl, f, false).unwrap().triangles.len();
        let (c, n, f) = (count(Facets::Coarse), count(Facets::Normal), count(Facets::Fine));
        assert!(c < n && n < f, "{c} {n} {f}");
    }

    /// A 3MF: its parts in millimetres, an object per part written once and placed by an item
    /// per occurrence, the part's colour and a face's own as base materials.
    #[test]
    fn a_3mf_places_coloured_objects() {
        let board = Arc::new(Solid::new_box(DVec3::ZERO, DVec3::new(100.0, 20.0, 10.0)).unwrap());
        let mut painted = body(0, false, Some(Paint::new("Chêne & co", [200, 100, 50])));
        painted.faces = vec![(0, Paint::new("Noyer", [10, 20, 30]))];
        let export = MeshExport {
            products: vec![
                ExportProduct { name: "Planche".into(), bodies: vec![painted], children: vec![] },
                ExportProduct { name: "Planche".into(), bodies: vec![body(0, true, None)], children: vec![] },
                ExportProduct {
                    name: "Meuble".into(),
                    bodies: vec![],
                    children: vec![
                        (0, DAffine3::IDENTITY, "A".into()),
                        (0, DAffine3::from_translation(DVec3::Y * 50.0), "B".into()),
                        (1, DAffine3::from_translation(DVec3::X * -300.0), "C".into()),
                    ],
                },
            ],
            root: 2,
            format: MeshFormat::ThreeMf,
            facets: Facets::Normal,
            title: "Meuble".into(),
            program: "Skraft test".into(),
        };
        let bytes = written(export, vec![board]);
        let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
        for name in ["[Content_Types].xml", "_rels/.rels"] {
            assert!(zip.by_name(name).is_ok(), "{name}");
        }
        let mut model = String::new();
        zip.by_name("3D/3dmodel.model").unwrap().read_to_string(&mut model).unwrap();
        assert!(model.contains(r#"unit="millimeter""#));
        assert!(model.contains(r##"<base name="Chêne &amp; co" displaycolor="#C86432"/>"##), "{model}");
        assert!(model.contains(r##"displaycolor="#0A141E""##));
        assert_eq!(model.matches("<object ").count(), 2);
        assert_eq!(model.matches("<item ").count(), 3);
        assert!(model.contains(r#"<item objectid="2" transform="1 0 0 0 1 0 0 0 1 0 50 0"/>"#), "{model}");
        assert!(model.contains(r#"pid="1" pindex="0""#));
        assert!(model.contains(r#"pid="1" p1="1""#));
    }
}
