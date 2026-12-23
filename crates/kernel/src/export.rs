//! What an export writes, whatever its format (docs/io/export.md): products — a part or an
//! assembly each — their bodies by the job's inputs, their placements and colours. The model
//! gathers them; the STEP, SketchUp, STL and 3MF writers take them (`step_export.rs`,
//! `skp_export.rs`, `mesh_export.rs`), the meshed ones each body's [`triangles`].

use glam::DAffine3;
use serde::{Deserialize, Serialize};

/// `name` as a file may be named: the signs that part folders replaced.
pub fn as_file_name(name: &str) -> String {
    name.replace(['/', '\\', ':', '"', '<', '>', '|', '?', '*'], "-")
}

/// A part or an assembly: its own bodies and the products it places.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ExportProduct {
    pub name: String,
    pub bodies: Vec<ExportBody>,
    /// The products it places: an index into its export's products, the placement in this
    /// product's axes (rigid for STEP; a mirror for SketchUp), the occurrence's name.
    pub children: Vec<(usize, DAffine3, String)>,
}

/// A body of a product, in its axes (mm).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ExportBody {
    pub name: String,
    /// The job's input holding its record.
    pub solid: u32,
    /// Written mirrored across its YZ plane (x → −x): a mirrored occurrence's twin (STEP).
    pub mirrored: bool,
    /// The whole body's colour.
    pub color: Option<Paint>,
    /// Faces with colours of their own: index in the record's faces, their colour.
    pub faces: Vec<(u32, Paint)>,
}

/// A colour as it goes out: what it is named after (a material, a finish over it), its sRGB,
/// and the texture it shows (a SketchUp export's: STEP has colours only).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Paint {
    pub name: String,
    pub rgb: [u8; 3],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub texture: Option<PaintTexture>,
}

/// A paint's texture: its image among its export's, and its real size (mm: the image's width,
/// then its height).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct PaintTexture {
    pub image: u32,
    pub size: [f64; 2],
}

impl Paint {
    pub fn new(name: &str, rgb: [u8; 3]) -> Self {
        Paint { name: name.to_owned(), rgb, texture: None }
    }

    /// What tells two paints apart: their name, colour, image and size.
    pub(crate) fn key(&self) -> PaintKey {
        (self.name.clone(), self.rgb, self.texture.map(|t| (t.image, t.size.map(f64::to_bits))))
    }
}

/// [`Paint::key`]: a paint's name, colour, image and size (its bits).
pub(crate) type PaintKey = (String, [u8; 3], Option<(u32, [u64; 2])>);

/// The mirror a twin's records are written through, in the component's axes.
pub const MIRROR: DAffine3 =
    DAffine3 { matrix3: glam::DMat3::from_cols(glam::DVec3::NEG_X, glam::DVec3::Y, glam::DVec3::Z), translation: glam::DVec3::ZERO };

/// How finely curved faces are cut into facets (a meshed export's: SketchUp, STL, 3MF).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Facets {
    Coarse,
    /// As Skraft displays them.
    #[default]
    Normal,
    Fine,
}

#[cfg(feature = "engine")]
impl Facets {
    /// The tolerance bodies are meshed at.
    pub(crate) fn tolerance(self) -> solidcore_tess::MeshTolerance {
        use solidcore_tess::{DISPLAY_ANGLE, MeshTolerance};
        let normal = crate::engine::display_tolerance();
        match self {
            Facets::Coarse => MeshTolerance { chord: normal.chord * 4.0, angle: Some(DISPLAY_ANGLE * 2.0) },
            Facets::Normal => normal,
            Facets::Fine => MeshTolerance { chord: normal.chord / 4.0, angle: Some(DISPLAY_ANGLE / 2.0) },
        }
    }
}

/// A body's closed triangles (mm): welded vertices, each triangle turning outwards by the
/// right hand, and the record face it comes from.
#[cfg(feature = "engine")]
#[derive(Debug, Default)]
pub(crate) struct Triangles {
    pub vertices: Vec<glam::DVec3>,
    pub triangles: Vec<[u32; 3]>,
    pub faces: Vec<u32>,
}

/// `solid` meshed at `facets` for a meshed export, its facets' corners welded (to a nanometre),
/// degenerate triangles left out; mirrored across its YZ plane (x → −x, the triangles turned
/// back) when `mirrored`.
#[cfg(feature = "engine")]
pub(crate) fn triangles(solid: &crate::Solid, facets: Facets, mirrored: bool) -> crate::Result<Triangles> {
    let record = solid.record();
    if record.faces.is_empty() {
        return Ok(Triangles::default());
    }
    let size = solid.vertex_bounds().map(|(lo, hi)| (hi - lo).length()).filter(|s| *s > 1e-6).unwrap_or(100.0);
    let tess = crate::engine::guarded("mesh", || {
        let (plan, _) = solidcore_tess::plan(record, &facets.tolerance(), size).map_err(|e| crate::Error::Mesh(e.to_string()))?;
        Ok(plan.evaluate().0)
    })?;
    let mut weld: std::collections::HashMap<[i64; 3], u32> = std::collections::HashMap::new();
    let mut out = Triangles::default();
    let ids: Vec<u32> = tess
        .positions
        .iter()
        .map(|p| {
            let key = [p.x, p.y, p.z].map(|c| (c * 1e6).round() as i64);
            *weld.entry(key).or_insert_with(|| {
                let x = if mirrored { -p.x } else { p.x };
                out.vertices.push(glam::DVec3::new(x, p.y, p.z));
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
