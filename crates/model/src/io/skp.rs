//! A SketchUp file read by the kernel ([`SkpImport`]) as a document fragment
//! (docs/io/skp-import.md), which [`Operation::Insert`](crate::Operation::Insert) then
//! places in the model.
//!
//! Each definition at a scale becomes a component: its faces a **part** (built by the kernel,
//! kept only if closed), its instances a **module**; a definition holding both becomes a
//! module whose first occurrence is the part of its faces. Instances become occurrences, by
//! the rigid transform the kernel kept on them (their scale is in the geometry).

use std::sync::Arc;
use std::time::Duration;

use glam::DAffine3;
use skraft_i18n::t;
// Not `std::time::Instant`: this runs on the UI's thread in the browser too, where it panics.
use web_time::Instant;

use crate::Result;
use crate::document::{
    Allowance2, Allowance3, AtStd, Behavior, ComponentKind, ComponentOccurrence, CoveringSpec, Density, Document, Family, Id, MAX_LAYERS,
    MassUnit, Material, MaterialKind, MaterialSpec, Module, Per, Price, Rated, Rates, Std, StretchMask, TypeSpec,
};
use skraft_kernel::{SkpChild, SkpImport, ocl_flag};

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

/// OpenCutList's attribute `key`, empty without it.
fn ocl_text<'a>(ocl: &'a [(String, String)], key: &str) -> &'a str {
    ocl.iter().find(|(k, _)| k == key).map_or("", |(_, v)| v.trim())
}

/// A length as OpenCutList writes it (`18 mm`, a fraction of an inch), in mm.
fn ocl_measure(text: &str) -> Option<f64> {
    crate::measure::length(text.trim(), &crate::Units::default(), 0.0).ok().filter(|x| x.is_finite())
}

/// The attribute `key`, a length: 0 when it is missing, negative or does not read.
fn ocl_length(ocl: &[(String, String)], key: &str) -> f64 {
    ocl_measure(ocl_text(ocl, key)).unwrap_or(0.0).max(0.0)
}

/// The allowances OpenCutList's attributes give.
fn ocl_allowances(ocl: &[(String, String)]) -> Allowance3 {
    ["length_increase", "width_increase", "thickness_increase"].map(|key| ocl_length(ocl, key)).into()
}

/// The layers a part is glued up from.
fn ocl_layers(ocl: &[(String, String)]) -> u32 {
    ocl_text(ocl, "thickness_layer_count").parse::<f64>().map_or(1, |n| (n as u32).clamp(1, MAX_LAYERS))
}

/// What OpenCutList's attributes give the type `kind` (docs/io/skp-import.md#materials): its
/// standards, allowances and direction, read as OpenCutList writes them (`18 mm;27 mm`,
/// `2800 mm x 2070 mm`, a fraction of an inch); a value that does not read, or not as a
/// length, is left out. None for a type without values, or one they leave invalid.
fn ocl_spec(kind: MaterialKind, ocl: &[(String, String)]) -> Option<TypeSpec> {
    let text = |key: &str| ocl_text(ocl, key);
    let one = ocl_measure;
    let length = |key: &str| ocl_length(ocl, key);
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
    let directed = ocl_flag(ocl, "grained");
    let two = || Allowance2 { length: length("length_increase"), width: length("width_increase") };
    let spec = match kind {
        MaterialKind::Solid => {
            TypeSpec::Material(MaterialSpec::Solid { thicknesses: lengths("std_thicknesses"), allowances: ocl_allowances(ocl), directed })
        }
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

/// What OpenCutList's `std_prices` and `std_volumic_masses` give the type `kind`
/// (docs/io/skp-import.md#materials): JSON lists of `{"val": "12.5 $_m2", "dim": "…"}`, `dim`
/// none for the default, else the standard's key as OpenCutList writes it — numbers in inches,
/// `;` between its parts, `x` in a section or a size; the unit a mass or a currency over m3,
/// ft3, fbm, m2, ft2, m, ft or the piece (`i`, `p`). An entry that does not read is left out.
fn ocl_rates(kind: MaterialKind, ocl: &[(String, String)]) -> Rates {
    let text = |key: &str| ocl.iter().find(|(k, _)| k == key).map_or("", |(_, v)| v.as_str());
    let entries = |key: &str| -> Vec<(Option<String>, String)> {
        let Ok(serde_json::Value::Array(list)) = serde_json::from_str::<serde_json::Value>(text(key)) else { return Vec::new() };
        list.iter()
            .filter_map(|e| Some((e.get("dim").and_then(|d| d.as_str()).map(str::to_owned), e.get("val")?.as_str()?.to_owned())))
            .collect()
    };
    let inches = |t: &str| t.trim().parse::<f64>().ok().map(|x| x * 25.4).filter(|x| x.is_finite() && *x > 0.0);
    let pair = |t: &str| {
        let (a, b) = t.split_once(['x', 'X'])?;
        Some([inches(a)?, inches(b)?])
    };
    // A key's parts, by the type: (first, then).
    let key = |dim: &str| -> Option<(Std, Option<Std>)> {
        let parts: Vec<&str> = dim.split(';').collect();
        let then = |f: &dyn Fn(&str) -> Option<Std>| parts.get(1).and_then(|p| f(p));
        match kind {
            MaterialKind::Solid => Some((Std::Thickness(inches(parts[0])?), None)),
            MaterialKind::Sheet => Some((Std::Thickness(inches(parts[0])?), then(&|p| pair(p).map(Std::Format)))),
            MaterialKind::Profile => Some((Std::Section(pair(parts[0])?), then(&|p| inches(p).map(Std::Length)))),
            MaterialKind::Edge => Some((Std::Width(inches(parts[0])?), then(&|p| inches(p).map(Std::Length)))),
            MaterialKind::Veneer => Some((Std::Format(pair(parts[0])?), None)),
            _ => None,
        }
    };
    // `12.5 $_m2`: the value, the unit over its per.
    let value = |val: &str| -> Option<(f64, String, Per)> {
        let (number, unit) = val.trim().rsplit_once(' ')?;
        let number: f64 = number.trim().replace(',', ".").parse().ok().filter(|x: &f64| x.is_finite() && *x > 0.0)?;
        let (over, per) = unit.split_once('_')?;
        let per = match per {
            "m3" => Per::M3,
            "ft3" => Per::Ft3,
            "fbm" => Per::BoardFoot,
            "m2" => Per::M2,
            "ft2" => Per::Ft2,
            "m" => Per::M,
            "ft" => Per::Ft,
            "i" | "p" => Per::Piece,
            _ => return None,
        };
        Some((number, over.to_owned(), per))
    };
    let mut rates = Rates::default();
    for (dim, val) in entries("std_prices") {
        let Some((amount, _, per)) = value(&val) else { continue };
        put(&mut rates.prices, dim.as_deref(), Price { amount, per }, &key);
    }
    for (dim, val) in entries("std_volumic_masses") {
        let Some((v, over, per)) = value(&val) else { continue };
        let mass = if over == "lb" { MassUnit::Lb } else { MassUnit::Kg };
        put(&mut rates.densities, dim.as_deref(), Density { value: v, mass, per }, &key);
    }
    rates
}

/// `value` into `rated`: the default without `dim`, else at its key when it reads.
/// A standard key read from OpenCutList's `dim`: its first part, maybe its second.
type KeyOf<'a> = &'a dyn Fn(&str) -> Option<(Std, Option<Std>)>;

fn put<V>(rated: &mut Rated<V>, dim: Option<&str>, value: V, key: KeyOf) {
    match dim {
        None => rated.default = Some(value),
        Some(d) => {
            if let Some((key, then)) = key(d) {
                rated.by_std.push(AtStd { key, then, value });
            }
        }
    }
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
        if let Some(rates) = kind.map(|k| ocl_rates(k, &source.ocl)).filter(|r| !r.is_empty() && r.is_valid()) {
            material.spec.set_rates(rates);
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
    pub modules: usize,
    /// Occurrences in the document (each counted once, in its module).
    pub occurrences: usize,
    /// Parts placed in the scene (through every path).
    pub placed_parts: usize,
    /// Faces of all the parts built.
    pub faces: usize,
    /// Faces of the parts built painted with a material of their own.
    pub painted: usize,
    /// Definitions (at a given scale) whose faces gave no solid, with the reason.
    pub excluded: Vec<(String, String)>,
    /// Occurrences that come hidden (hidden in SketchUp, or on a hidden tag).
    pub hidden: usize,
    /// Instances dropped: hidden by an excluded part (a module emptied by it) or naming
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
                    // Its own cutting options, as OpenCutList has them.
                    let ocl: &[_] = p.definition.map_or(&[], |d| &skp.definitions[d].ocl);
                    part.allowances = ocl_allowances(ocl);
                    part.layers = ocl_layers(ocl);
                    // Locked, its axes are as wanted.
                    part.axes_kept = ocl_flag(ocl, "orientation_locked_on_axis");
                    let id = doc.insert_component(&name, named_def(p.definition), ComponentKind::Part(part));
                    let component = doc.component_mut(id)?;
                    component.behavior = crate::axes::turned_behavior(&behavior(p.definition), &p.axes);
                    component.symmetric = ocl_flag(ocl, "symmetrical");
                    part_ids.push(Some(id));
                }
                Err(why) => {
                    report.excluded.push((name_of(p.definition), why.clone()));
                    part_ids.push(None);
                }
            }
        }
        // A part stands by its own axes, a module by its definition's.
        let part_axes = |p: usize| DAffine3::from_mat3(skp.parts[p].axes);
        let placed = |c: &SkpChild| match skp.nodes[c.node].part {
            Some(p) if skp.nodes[c.node].children.is_empty() => c.transform * part_axes(p),
            _ => c.transform,
        };
        // Nodes come children first (the kernel numbers a node after those it places): one
        // pass bottom-up. A node is its part alone when it has no children, else a module.
        let mut component_of: Vec<Option<Id>> = vec![None; skp.nodes.len()];
        // The instances painted, by (module, occurrence), settled on their parts at the end.
        let mut painted: crate::FastMap<(Id, Id), Id> = crate::FastMap::default();
        for n in 0..skp.nodes.len() {
            if n == skp.root {
                continue;
            }
            let node = &skp.nodes[n];
            let part = node.part.and_then(|p| Some((part_ids[p]?, part_axes(p))));
            let mut occurrences = Vec::new();
            if let Some((p, axes)) = part
                && !node.children.is_empty()
            {
                occurrences.push((p, axes, String::new(), None, false));
            }
            for c in &node.children {
                match component_of[c.node] {
                    Some(id) => occurrences.push((id, placed(c), c.name.clone(), c.material, c.hidden)),
                    None => report.dropped_instances += 1,
                }
            }
            component_of[n] = if node.children.is_empty() {
                part.map(|(p, _)| p)
            } else if occurrences.is_empty() {
                None
            } else {
                let mut list = Vec::with_capacity(occurrences.len());
                let mut paints = Vec::new();
                for (component, transform, name, material, hidden) in occurrences {
                    let id = doc.fresh_id();
                    if let Some(m) = material.and_then(|m| items.item(&mut doc, skp, m, Laid::Instance)) {
                        paints.push((id, m));
                    }
                    report.hidden += usize::from(hidden);
                    list.push(ComponentOccurrence { name, hidden, ..ComponentOccurrence::new(id, component, transform) });
                }
                let module = Module::new(list);
                report.modules += 1;
                let id = doc.insert_component(&name_of(node.definition), named_def(node.definition), ComponentKind::Module(module));
                painted.extend(paints.into_iter().map(|(o, m)| ((id, o), m)));
                doc.component_mut(id)?.behavior = behavior(node.definition);
                Some(id)
            };
        }
        // The model's own entities go straight into the root.
        let root_node = &skp.nodes[skp.root];
        let mut top = Vec::new();
        let mut top_paints = Vec::new();
        if let Some(p) = root_node.part.and_then(|p| Some((part_ids[p]?, part_axes(p)))) {
            top.push(ComponentOccurrence::new(Id(0), p.0, p.1));
        }
        for c in &root_node.children {
            match component_of[c.node] {
                Some(component) => {
                    top_paints.push(c.material.and_then(|m| items.item(&mut doc, skp, m, Laid::Instance)));
                    report.hidden += usize::from(c.hidden);
                    top.push(ComponentOccurrence {
                        name: c.name.clone(),
                        hidden: c.hidden,
                        ..ComponentOccurrence::new(Id(0), component, placed(c))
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
        *doc.module_mut(root_id)?.children_mut() = top;
        // Instances' materials onto their parts (docs/io/skp-import.md): the copies it
        // makes are counted.
        let before: std::collections::HashSet<Id> = doc.components.keys().copied().collect();
        doc.settle_occurrence_paints(&painted)?;
        for c in doc.components.values().filter(|c| !before.contains(&c.id)) {
            if c.is_part() {
                report.parts += 1;
            } else {
                report.modules += 1;
            }
        }
        // Parts nothing places any more (only under excluded modules) are dropped.
        let used: std::collections::HashSet<Id> =
            doc.components.values().filter_map(|c| c.as_module()).flat_map(|a| a.children().iter().map(|o| o.component)).collect();
        let unused: Vec<Id> = doc.components.keys().copied().filter(|id| *id != root_id && !used.contains(id)).collect();
        for id in unused {
            if let Some(c) = doc.components.remove(&id) {
                if c.is_part() {
                    report.parts -= 1;
                } else {
                    report.modules -= 1;
                }
            }
        }
        report.occurrences = doc.components.values().filter_map(|c| c.as_module()).map(|a| a.children().len()).sum();
        report.placed_parts = doc.placed_parts().len();
        doc.settle_names(None);
        report.assemble = t.elapsed();
        Ok((doc, report))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn attributes(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    #[test]
    fn opencutlist_part_options_read() {
        let options = |layers: &str| {
            let keys = [("length_increase", "50 mm"), ("width_increase", "20mm"), ("thickness_increase", "-3 mm")];
            attributes(&[&keys[..], &[("thickness_layer_count", layers)]].concat())
        };
        assert_eq!(ocl_allowances(&options("3")).to_array(), [50.0, 20.0, 0.0]);
        assert_eq!(ocl_allowances(&[]).to_array(), [0.0; 3]);
        assert_eq!(["3", "0", "900", "x"].map(|n| ocl_layers(&options(n))), [3, 1, 100, 1]);
        assert_eq!(ocl_layers(&[]), 1);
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

        // Its prices and densities: the default, a thickness, a thickness and a size (inches).
        let priced = attributes(&[
            (
                "std_prices",
                r#"[{"val":"","dim":null},{"val":"12.5 $_m2","dim":"0.7086614173228347"},{"val":"60 $_p","dim":"0.7086614173228347;98.42519685039371x49.21259842519685"},{"val":"9 $_m2","dim":null}]"#,
            ),
            ("std_volumic_masses", r#"[{"val":"680 kg_m3","dim":null},{"val":"nonsense","dim":"1"}]"#),
        ]);
        let rates = ocl_rates(MaterialKind::Sheet, &priced);
        assert_eq!(rates.prices.default, Some(Price { amount: 9.0, per: Per::M2 }));
        assert_eq!(rates.prices.by_std.len(), 2);
        let at = |t: f64, then: Option<Std>| rates.prices.get(Std::Thickness(t), then, 0.5).map(|p| (p.amount, p.per));
        assert_eq!(at(18.0, None), Some((12.5, Per::M2)));
        assert_eq!(at(18.0, Some(Std::Format([2500.0, 1250.0]))), Some((60.0, Per::Piece)));
        assert_eq!(rates.densities.default, Some(Density { value: 680.0, mass: MassUnit::Kg, per: Per::M3 }));
        assert!(rates.densities.by_std.is_empty(), "what does not read is left out");
    }
}
