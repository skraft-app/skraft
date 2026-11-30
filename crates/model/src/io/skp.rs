//! A SketchUp file read by the kernel ([`SkpImport`]) as a document fragment
//! (docs/io/skp-import.md), which [`Operation::Insert`](crate::Operation::Insert) then
//! places in the model.
//!
//! Each definition at a scale becomes a component: its faces a **part** (built by the kernel,
//! kept only if closed), its instances an **assembly**; a definition holding both becomes an
//! assembly whose first occurrence is the part of its faces. Instances become occurrences, by
//! the rigid transform the kernel kept on them (their scale is in the geometry).

use std::sync::Arc;
use std::time::Duration;

use glam::DAffine3;
use skraft_i18n::t;
// Not `std::time::Instant`: this runs on the UI's thread in the browser too, where it panics.
use web_time::Instant;

use crate::Result;
use crate::document::{
    Allowance2, Allowance3, Assembly, Behavior, ComponentKind, CoveringSpec, Document, Family, Id, Material, MaterialKind, MaterialSpec,
    Occurrence, StretchMask, TypeSpec,
};
use skraft_kernel::SkpImport;

/// How many of the slowest builds the report keeps.
const SLOWEST: usize = 15;

// ---- the catalog's items -----------------------------------------------------------------

/// Where a SketchUp material is laid: on an instance (what its parts are made of), or on a face.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Laid {
    Instance,
    Face,
}

/// The type a SketchUp material takes where it is laid (none: a finish), by OpenCutList's
/// type when it has one (docs/io/skp-import.md#materials): a material on an instance, a
/// covering on a face where its type is one; else, a finish for what only colours or does
/// not go there, a generic material on an instance, a finish on a face.
fn kind_of(ocl: Option<u8>, laid: Laid) -> Option<MaterialKind> {
    match (laid, ocl) {
        (Laid::Instance, Some(2)) => Some(MaterialKind::Sheet),
        (Laid::Instance, Some(3)) => Some(MaterialKind::Profile),
        // An edge, a veneer on a whole instance, a machining: their look.
        (Laid::Instance, Some(4 | 6 | 7)) => None,
        (Laid::Instance, Some(1)) => Some(MaterialKind::Solid),
        // Hardware (bought, later), none.
        (Laid::Instance, _) => Some(MaterialKind::Generic),
        (Laid::Face, Some(4)) => Some(MaterialKind::Edge),
        (Laid::Face, Some(6)) => Some(MaterialKind::Veneer),
        (Laid::Face, _) => None,
    }
}

/// What OpenCutList's attributes give the type `kind` (docs/io/skp-import.md#materials): its
/// standards, allowances and direction, read as OpenCutList writes them (`18 mm;27 mm`,
/// `2800 mm x 2070 mm`, a fraction of an inch); a value that does not read, or not as a
/// length, is left out. None for a type without values, or one they leave invalid.
fn ocl_spec(kind: MaterialKind, ocl: &[(String, String)]) -> Option<TypeSpec> {
    let text = |key: &str| ocl.iter().find(|(k, _)| k == key).map_or("", |(_, v)| v.as_str());
    let one = |t: &str| crate::measure::length(t.trim(), &crate::Units::default(), 0.0).ok().filter(|x| x.is_finite());
    let length = |key: &str| one(text(key)).unwrap_or(0.0).max(0.0);
    let lengths = |key: &str| -> Vec<f64> { text(key).split(';').filter_map(one).filter(|x| *x > 0.0).collect() };
    let pairs = |key: &str| -> Vec<[f64; 2]> {
        text(key)
            .split(';')
            .filter_map(|p| {
                let (a, b) = p.split_once(['x', 'X', '×'])?;
                Some([one(a)?, one(b)?]).filter(|[a, b]| *a > 0.0 && *b > 0.0)
            })
            .collect()
    };
    let directed = text("grained").trim() == "1" || text("grained").trim() == "true";
    let two = || Allowance2 { length: length("length_increase"), width: length("width_increase") };
    let spec = match kind {
        MaterialKind::Solid => TypeSpec::Material(MaterialSpec::Solid {
            thicknesses: lengths("std_thicknesses"),
            allowances: Allowance3 {
                length: length("length_increase"),
                width: length("width_increase"),
                thickness: length("thickness_increase"),
            },
            directed,
        }),
        MaterialKind::Sheet => TypeSpec::Material(MaterialSpec::Sheet {
            thicknesses: lengths("std_thicknesses"),
            formats: pairs("std_sizes"),
            allowances: two(),
            directed,
        }),
        MaterialKind::Profile => TypeSpec::Material(MaterialSpec::Profile {
            sections: pairs("std_sections"),
            lengths: lengths("std_lengths"),
            allowance: length("length_increase"),
        }),
        MaterialKind::Veneer => TypeSpec::Covering(CoveringSpec::Veneer {
            thickness: length("thickness"),
            formats: pairs("std_sizes"),
            allowances: two(),
            directed,
        }),
        MaterialKind::Edge => TypeSpec::Covering(CoveringSpec::Edge {
            thickness: length("thickness"),
            widths: lengths("std_widths"),
            lengths: lengths("std_lengths"),
            allowances: two(),
        }),
        _ => return None,
    };
    spec.normalized()
}

/// The items made, by SketchUp material and type: one material laid two ways is two items of
/// one name.
#[derive(Default)]
struct Items {
    made: std::collections::HashMap<(usize, Option<MaterialKind>), Id>,
}

impl Items {
    /// The item SketchUp's material `m` is where it is `laid`, made on first use with its
    /// texture, its image among the assets: laid at its real size, the image's width along the
    /// part's length (docs/render/look.md#textures). A finish keeps its colour alone, the
    /// image's mean.
    fn item(&mut self, doc: &mut Document, skp: &SkpImport, m: usize, laid: Laid) -> Option<Id> {
        let source = skp.materials.get(m)?;
        let kind = kind_of(source.ocl_type, laid);
        if let Some(id) = self.made.get(&(m, kind)) {
            return Some(*id);
        }
        let id = doc.fresh_id();
        let mut material = Material::of_kind(source.name.clone(), source.color, kind);
        if let Some(spec) = kind.and_then(|k| ocl_spec(k, &source.ocl)) {
            material.spec.set_type(spec);
        }
        if let Some(t) = &source.texture
            && material.family() != Family::Finish
            && let Some(asset) = crate::Asset::new(t.image.clone())
        {
            let texture = crate::Texture { image: asset.id(), size: t.size, rotation: 0.0 };
            if texture.is_valid() {
                doc.assets.insert(texture.image.clone(), asset);
                material.spec.set_texture(Some(texture));
            }
        }
        doc.materials.insert(id, material);
        self.made.insert((m, kind), id);
        Some(id)
    }
}

// ---- the report --------------------------------------------------------------------------

/// What an import did.
#[derive(Clone, Debug, Default)]
pub struct ImportReport {
    pub parts: usize,
    pub assemblies: usize,
    /// Occurrences in the document (each counted once, in its assembly).
    pub occurrences: usize,
    /// Parts placed in the scene (through every path).
    pub placed_parts: usize,
    /// Faces of all the parts built.
    pub faces: usize,
    /// Faces of the parts built painted with a material of their own.
    pub painted: usize,
    /// Definitions (at a given scale) whose faces gave no solid, with the reason.
    pub excluded: Vec<(String, String)>,
    /// Instances dropped: hidden by an excluded part (an assembly emptied by it) or naming
    /// an unknown definition.
    pub dropped_instances: usize,
    /// The slowest builds: time, name, faces, built or not.
    pub slowest: Vec<(Duration, String, usize, bool)>,
    /// What the file reader noticed (records skipped…), in English.
    pub diagnostics: Vec<String>,
    /// Reading the file, building the solids (the kernel's clock), making the components.
    pub read: Duration,
    pub build: Duration,
    pub assemble: Duration,
}

impl Document {
    /// The document of a SketchUp file read by the kernel: its root (named `name`) holds what
    /// stands at the model's top. Definitions whose faces make no closed solid are left out
    /// and reported, with the instances only they filled.
    pub fn from_skp(skp: &SkpImport, name: &str) -> Result<(Document, ImportReport)> {
        let mut report = ImportReport {
            dropped_instances: skp.dropped,
            diagnostics: skp.diagnostics.clone(),
            read: skp.read,
            build: skp.build,
            ..Default::default()
        };
        let t = Instant::now();
        let mut doc = Document::new();
        let root_id = doc.root;
        doc.component_mut(root_id)?.name = name.to_owned();
        // The catalog's items, made as they are laid (docs/io/skp-import.md#materials).
        let mut items = Items::default();
        let name_of = |def: Option<usize>| def.map_or_else(|| t!("default_name.model"), |d| skp.definitions[d].name.clone());
        let named_def = |def: Option<usize>| def.is_some_and(|d| !skp.definitions[d].group);
        let behavior = |def: Option<usize>| Behavior {
            no_stretch: StretchMask(def.map_or(0, |d| skp.definitions[d].no_scale_mask & StretchMask::ALL)),
            cutters: None,
        };
        // The part of each request, or none.
        let mut times: Vec<(Duration, String, usize, bool)> =
            skp.parts.iter().map(|p| (p.time, name_of(p.definition), p.faces, p.solid.is_ok())).collect();
        times.sort_by_key(|t| std::cmp::Reverse(t.0));
        times.truncate(SLOWEST);
        report.slowest = times;
        let mut part_ids: Vec<Option<Id>> = Vec::with_capacity(skp.parts.len());
        for p in &skp.parts {
            match &p.solid {
                Ok(solid) => {
                    report.faces += p.faces;
                    report.painted += p.painted.len();
                    report.parts += 1;
                    let name = if p.loose { t!("default_name.loose_faces", name = name_of(p.definition)) } else { name_of(p.definition) };
                    let mut part = doc.plain_part(Arc::new(solid.clone()));
                    // Its painted faces: a covering, else a finish.
                    for &(face, m) in &p.painted {
                        let Some(item) = items.item(&mut doc, skp, m, Laid::Face) else { continue };
                        match doc.material(item).map(|x| x.family()) {
                            Ok(Family::Covering) => part.coverings.insert(face, item),
                            _ => part.faces.insert(face, item),
                        };
                    }
                    let id = doc.insert_component(&name, named_def(p.definition), ComponentKind::Part(part));
                    doc.component_mut(id)?.behavior = behavior(p.definition);
                    part_ids.push(Some(id));
                }
                Err(why) => {
                    report.excluded.push((name_of(p.definition), why.clone()));
                    part_ids.push(None);
                }
            }
        }
        // Nodes come children first (the kernel numbers a node after those it places): one
        // pass bottom-up. A node is its part alone when it has no children, else an assembly.
        let mut component_of: Vec<Option<Id>> = vec![None; skp.nodes.len()];
        // The instances painted, by (assembly, occurrence), settled on their parts at the end.
        let mut painted: crate::FastMap<(Id, Id), Id> = crate::FastMap::default();
        for n in 0..skp.nodes.len() {
            if n == skp.root {
                continue;
            }
            let node = &skp.nodes[n];
            let part = node.part.and_then(|p| part_ids[p]);
            let mut occurrences = Vec::new();
            if let Some(p) = part
                && !node.children.is_empty()
            {
                occurrences.push((p, DAffine3::IDENTITY, String::new(), None));
            }
            for c in &node.children {
                match component_of[c.node] {
                    Some(id) => occurrences.push((id, c.transform, c.name.clone(), c.material)),
                    None => report.dropped_instances += 1,
                }
            }
            component_of[n] = if node.children.is_empty() {
                part
            } else if occurrences.is_empty() {
                None
            } else {
                let mut list = Vec::with_capacity(occurrences.len());
                let mut paints = Vec::new();
                for (component, transform, name, material) in occurrences {
                    let id = doc.fresh_id();
                    if let Some(m) = material.and_then(|m| items.item(&mut doc, skp, m, Laid::Instance)) {
                        paints.push((id, m));
                    }
                    list.push(Occurrence { id, name, component, transform, hidden: false, props: Default::default() });
                }
                let assembly = Assembly::new(list);
                report.assemblies += 1;
                let id = doc.insert_component(&name_of(node.definition), named_def(node.definition), ComponentKind::Assembly(assembly));
                painted.extend(paints.into_iter().map(|(o, m)| ((id, o), m)));
                doc.component_mut(id)?.behavior = behavior(node.definition);
                Some(id)
            };
        }
        // The model's own entities go straight into the root.
        let root_node = &skp.nodes[skp.root];
        let mut top = Vec::new();
        let mut top_paints = Vec::new();
        if let Some(p) = root_node.part.and_then(|p| part_ids[p]) {
            top.push(Occurrence {
                id: Id(0),
                name: String::new(),
                component: p,
                transform: DAffine3::IDENTITY,
                hidden: false,
                props: Default::default(),
            });
        }
        for c in &root_node.children {
            match component_of[c.node] {
                Some(component) => {
                    top_paints.push(c.material.and_then(|m| items.item(&mut doc, skp, m, Laid::Instance)));
                    top.push(Occurrence {
                        id: Id(0),
                        name: c.name.clone(),
                        component,
                        transform: c.transform,
                        hidden: false,
                        props: Default::default(),
                    });
                }
                None => report.dropped_instances += 1,
            }
        }
        for o in &mut top {
            o.id = doc.fresh_id();
        }
        // The root's own part, first when it has one, is not painted.
        let painted_top = top.iter().skip(top.len() - top_paints.len()).zip(&top_paints);
        painted.extend(painted_top.filter_map(|(o, m)| m.map(|m| ((root_id, o.id), m))));
        *doc.assembly_mut(root_id)?.occurrences_mut() = top;
        // Instances' materials onto their parts (docs/io/skp-import.md): the copies it
        // makes are counted.
        let before: std::collections::HashSet<Id> = doc.components.keys().copied().collect();
        doc.settle_occurrence_paints(&painted)?;
        for c in doc.components.values().filter(|c| !before.contains(&c.id)) {
            if c.is_part() {
                report.parts += 1;
            } else {
                report.assemblies += 1;
            }
        }
        // Parts nothing places any more (only under excluded assemblies) are dropped.
        let used: std::collections::HashSet<Id> =
            doc.components.values().filter_map(|c| c.as_assembly()).flat_map(|a| a.occurrences().iter().map(|o| o.component)).collect();
        let unused: Vec<Id> = doc.components.keys().copied().filter(|id| *id != root_id && !used.contains(id)).collect();
        for id in unused {
            if let Some(c) = doc.components.remove(&id) {
                if c.is_part() {
                    report.parts -= 1;
                } else {
                    report.assemblies -= 1;
                }
            }
        }
        report.occurrences = doc.components.values().filter_map(|c| c.as_assembly()).map(|a| a.occurrences().len()).sum();
        report.placed_parts = doc.placed_parts().len();
        report.assemble = t.elapsed();
        doc.settle_names(None);
        Ok((doc, report))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn attributes(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    /// As `ocl-materials.skp`'s materials hold them (crates/kernel/tests/fixtures).
    #[test]
    fn opencutlist_standards_typed() {
        let pano = attributes(&[
            ("type", "2"),
            ("grained", "1"),
            ("std_thicknesses", "19 mm;8 mm"),
            ("std_sizes", "2800 mm x 2070 mm;"),
            ("length_increase", "0"),
        ]);
        let sheet = TypeSpec::Material(MaterialSpec::Sheet {
            thicknesses: vec![8.0, 19.0],
            formats: vec![[2800.0, 2070.0]],
            allowances: Allowance2::default(),
            directed: true,
        });
        assert_eq!(ocl_spec(MaterialKind::Sheet, &pano), Some(sheet));
        let barre = attributes(&[
            ("std_sections", "30 mm x 40 mm;40 mm x 50 mm"),
            ("std_lengths", "6000 mm;2400 mm"),
            ("length_increase", "50 mm"),
        ]);
        let profile = TypeSpec::Material(MaterialSpec::Profile {
            sections: vec![[30.0, 40.0], [40.0, 50.0]],
            lengths: vec![2400.0, 6000.0],
            allowance: 50.0,
        });
        assert_eq!(ocl_spec(MaterialKind::Profile, &barre), Some(profile));
        let chant = attributes(&[
            ("thickness", "1 mm"),
            ("std_widths", "23 mm;33 mm;nonsense"),
            ("std_lengths", "75 m"),
            ("width_increase", "3/4\""),
        ]);
        let Some(TypeSpec::Covering(CoveringSpec::Edge { thickness, widths, lengths, allowances })) = ocl_spec(MaterialKind::Edge, &chant)
        else {
            panic!("an edge");
        };
        assert_eq!((thickness, widths, lengths, allowances.length), (1.0, vec![23.0, 33.0], vec![75000.0], 0.0));
        assert!((allowances.width - 19.05).abs() < 1e-9, "3/4 of an inch");
        assert_eq!(ocl_spec(MaterialKind::Generic, &pano), None);
    }
}
