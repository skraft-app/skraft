//! The format's revisions while it stays at version 1 (docs/io/file-format.md#revisions):
//! each step brings a document's JSON from one revision to the next, before it is read as a
//! `Document`. Test builds only: the module goes, steps and counter, at 0.1.0
//! (docs/decisions/0065-format-revisions-during-test-builds.md).

use serde_json::Value;

/// One step: the document's JSON at revision `n`, brought to `n + 1`.
pub(crate) type Step = fn(&mut Value);

/// The steps, in order: `STEPS[n]` brings revision `n` to `n + 1`. A step is added, never
/// changed nor removed, each with a file of its revision in the tests.
const STEPS: &[Step] = &[
    typed_catalog,
    spacing_and_margin,
    compositions,
    modules,
    tapers,
    generated_names,
    generators_in_place,
    generator_frames,
    body_occurrences,
    module_children,
    parts_options,
    view_groups,
    table_groups,
    money_symbol,
    element_anchors,
    text_points,
];

/// 0 → 1 (2026-11-30): the catalog's items typed by family then by type
/// (docs/decisions/0064-material-standards-and-parts-list-groups.md). An item's `kind` becomes
/// its `type`, one of its table's (else the table's first: « Générique », a coat), a covering's
/// `generic_covering` plain `generic`; what its type does not hold is dropped (a coat's blend
/// and intensity elsewhere, a sequence's coats elsewhere, a finish's texture).
fn typed_catalog(document: &mut Value) {
    let Some(catalog) = document.get_mut("catalog").and_then(Value::as_object_mut) else { return };
    let tables: [(&str, &[&str], &[&str]); 3] = [
        ("materials", &["generic", "solid", "sheet", "profile"], &["blend", "intensity", "coats"]),
        ("coverings", &["generic", "veneer", "edge"], &["blend", "intensity", "coats"]),
        ("finishes", &["coat", "sequence"], &["texture"]),
    ];
    for (table, types, dropped) in tables {
        let Some(items) = catalog.get_mut(table).and_then(Value::as_object_mut) else { continue };
        for item in items.values_mut().filter_map(Value::as_object_mut) {
            let kind = match item.remove("kind").as_ref().and_then(Value::as_str) {
                Some("generic_covering") => "generic",
                Some(k) if types.contains(&k) => k,
                _ => types[0],
            }
            .to_owned();
            for key in dropped {
                item.remove(*key);
            }
            match kind.as_str() {
                "coat" => drop(item.remove("coats")),
                "sequence" => {
                    item.remove("blend");
                    item.remove("intensity");
                }
                _ => {}
            }
            item.insert("type".to_owned(), Value::String(kind));
        }
    }
}

/// 1 → 2 (2026-12-02): a group's cutting settings name their common lengths alike for every
/// type (docs/ui/parts-list.md): `kerf` becomes `spacing`, `trim` becomes `margin`.
fn spacing_and_margin(document: &mut Value) {
    let Some(groups) = document.get_mut("cutting").and_then(Value::as_array_mut) else { return };
    for settings in groups.iter_mut().filter_map(|g| g.get_mut("settings").and_then(Value::as_object_mut)) {
        for (old, new) in [("kerf", "spacing"), ("trim", "margin")] {
            if let Some(v) = settings.remove(old) {
                settings.insert(new.to_owned(), v);
            }
        }
    }
}

/// 2 → 3 (2026-12-04): a part's group of bodies is a composition (docs/model/bodies.md#compositions,
/// docs/decisions/0073-group-and-compositions.md): a body definition's `group` becomes its
/// `composition`, in every part's `defs`, wherever the part is.
fn compositions(document: &mut Value) {
    match document {
        Value::Object(map) => {
            if let Some(Value::Array(defs)) = map.get_mut("defs") {
                for def in defs.iter_mut().filter_map(Value::as_object_mut) {
                    if let Some(v) = def.remove("group") {
                        def.insert("composition".to_owned(), v);
                    }
                }
            }
            map.values_mut().for_each(compositions);
        }
        Value::Array(items) => items.iter_mut().for_each(compositions),
        _ => {}
    }
}

/// 3 → 4 (2026-12-07): an assembly is a module (docs/decisions/0074-modules.md): every key
/// `assembly` becomes `module` — a component's kind, a link's source — and a property
/// definition's `applies_to` names `module`.
fn modules(document: &mut Value) {
    match document {
        Value::Object(map) => {
            if let Some(v) = map.remove("assembly") {
                map.insert("module".to_owned(), v);
            }
            if let Some(Value::Array(kinds)) = map.get_mut("applies_to") {
                for kind in kinds.iter_mut().filter(|k| k.as_str() == Some("assembly")) {
                    *kind = Value::String("module".to_owned());
                }
            }
            map.values_mut().for_each(modules);
        }
        Value::Array(items) => items.iter_mut().for_each(modules),
        _ => {}
    }
}

/// 4 → 5 (2026-12-11): « Dépouiller » is « Effiler », Draft is Taper (docs/tools/taper.md): a
/// body node's operation `{"draft": …}` becomes `{"taper": …}`, in every composition's `op`,
/// wherever the part is.
fn tapers(document: &mut Value) {
    match document {
        Value::Object(map) => {
            if let Some(Value::Object(op)) = map.get_mut("op")
                && let Some(v) = op.remove("draft")
            {
                op.insert("taper".to_owned(), v);
            }
            map.values_mut().for_each(tapers);
        }
        Value::Array(items) => items.iter_mut().for_each(tapers),
        _ => {}
    }
}

/// 5 → 6 (2026-12-11): a generated body is named after what its generator makes (« Tranche »,
/// docs/model/generators.md#the-parts-made), no longer after its source as the user named it:
/// a body definition whose `source` is `generated` loses its `named`, its name then settled.
fn generated_names(document: &mut Value) {
    match document {
        Value::Object(map) => {
            if map.get("source").and_then(Value::as_str) == Some("generated") {
                map.remove("named");
            }
            map.values_mut().for_each(generated_names);
        }
        Value::Array(items) => items.iter_mut().for_each(generated_names),
        _ => {}
    }
}

/// 6 → 7 (2026-12-14): a generator made in the part it consumed says so (`in_place`,
/// docs/model/generators.md#making-and-changing-them), told from the document as it is: one
/// whose parts no module holds alone but the model's root — a module holding only parts it made,
/// or, a part made consumed by another generator since, modules standing for it in turn, is the
/// one its gesture made. A part made in place grouped alone since reads as made in a module.
fn generators_in_place(document: &mut Value) {
    let root = document.get("root").and_then(Value::as_u64);
    let modules: Vec<(u64, Vec<u64>)> = document
        .get("components")
        .and_then(Value::as_object)
        .map(|components| {
            components
                .values()
                .filter_map(|c| {
                    let id = c.get("id")?.as_u64()?;
                    let occurrences = c.get("kind")?.get("module")?.get("occurrences")?.as_array()?;
                    Some((id, occurrences.iter().filter_map(|o| o.get("component")?.as_u64()).collect::<Vec<u64>>()))
                })
                .filter(|(id, held)| Some(*id) != root && !held.is_empty())
                .collect()
        })
        .unwrap_or_default();
    let Some(generators) = document.get_mut("generators").and_then(Value::as_array_mut) else { return };
    let parts: Vec<(u64, Vec<u64>)> = generators
        .iter()
        .filter_map(|g| {
            let outputs = g.get("outputs")?.as_array()?;
            Some((g.get("id")?.as_u64()?, outputs.iter().filter_map(|o| o.get("part")?.as_u64()).collect()))
        })
        .collect();
    // What stands for the parts the generator `g` made: those parts, and the modules holding
    // only what stands for the parts of a generator chained to it.
    fn standing(g: u64, parts: &[(u64, Vec<u64>)], modules: &[(u64, Vec<u64>)], depth: usize) -> Vec<u64> {
        let Some((_, made)) = parts.iter().find(|(id, _)| *id == g) else { return Vec::new() };
        let mut out = Vec::new();
        for &p in made {
            match parts.iter().any(|(id, _)| *id == p) {
                false => out.push(p),
                true if depth < 16 => {
                    let inner = standing(p, parts, modules, depth + 1);
                    out.extend(modules.iter().filter(|(_, held)| held.iter().all(|c| inner.contains(c))).map(|(id, _)| *id));
                }
                true => {}
            }
        }
        out
    }
    for g in generators.iter_mut() {
        let Some(id) = g.get("id").and_then(Value::as_u64) else { continue };
        let made = standing(id, &parts, &modules, 0);
        let in_module = modules.iter().any(|(_, held)| held.iter().all(|c| made.contains(c)));
        if !in_module && let Some(map) = g.as_object_mut() {
            map.insert("in_place".to_owned(), Value::Bool(true));
        }
    }
}

/// 7 → 8 (2026-12-14): a generator's output keeps its frame, where its generated body's own axes
/// lie in the source, no longer where the part's do: those are read from the part
/// (docs/decisions/0085-generators-keep-their-frames.md). The placement kept so far was that frame
/// always — the generated body held in the part's axes, but in a part « Réorienter » turned since,
/// whose placement it left behind —: `placement` → `frame`.
fn generator_frames(document: &mut Value) {
    let Some(generators) = document.get_mut("generators").and_then(Value::as_array_mut) else { return };
    for g in generators {
        let Some(outputs) = g.get_mut("outputs").and_then(Value::as_array_mut) else { continue };
        for o in outputs.iter_mut().filter_map(Value::as_object_mut) {
            if let Some(v) = o.remove("placement") {
                o.insert("frame".to_owned(), v);
            }
        }
    }
}

/// 12 → 13 (2026-12-30): a sheet's parts list keeps groups of the parts list, no longer a material
/// (docs/ui/drawing.md#parts-lists): `by_material` → `by_group`, `material` → `groups`. A generic
/// material is one group; the groups of another cannot be told here: its table shows them all.
fn table_groups(document: &mut Value) {
    let types = document.pointer("/catalog/materials").cloned().unwrap_or_default();
    in_drawing(document, &mut |kind| {
        let Some(table) = kind.get_mut("parts_table").and_then(Value::as_object_mut) else { return };
        if let Some(on) = table.remove("by_material") {
            table.insert("by_group".to_owned(), on);
        }
        let Some(material) = table.remove("material") else { return };
        if types.get(material.to_string()).and_then(|m| m.get("type")) == Some(&Value::from("generic")) {
            table.insert("groups".to_owned(), serde_json::json!([{ "material": { "material": material, "dim": "none" } }]));
        }
    });
}

/// The revision this build writes, and the newest it reads.
pub const REVISION: u32 = STEPS.len() as u32;

/// Whether a document at `revision` needs steps.
pub(crate) fn behind(revision: u32) -> bool {
    STEPS.get(revision as usize).is_some()
}

/// `document`, written at `revision`, brought to [`REVISION`].
pub(crate) fn catch_up(revision: u32, document: &mut Value) {
    catch_up_with(STEPS, revision, document);
}

/// 8 → 9 (2026-12-20): the code's names follow the control protocol's
/// (docs/model/bodies.md): a body definition is a body, a body an occurrence of it. A part's
/// `defs` become its `bodies` and its `bodies` its `children` — a component's part, a generator's
/// `source` —; an occurrence's `def`, in a part or a composition, and a generator's output's
/// become `body`; a property definition's
/// `applies_to` names `body` (was `body_def`) and `body_occurrence` (was `body`). A part
/// without `defs` is left as it is: every part of an older file has them.
fn body_occurrences(document: &mut Value) {
    fn occurrences(items: Option<&mut Value>) {
        for o in items.and_then(Value::as_array_mut).into_iter().flatten().filter_map(Value::as_object_mut) {
            if let Some(v) = o.remove("def") {
                o.insert("body".to_owned(), v);
            }
        }
    }
    fn part(part: Option<&mut Value>) {
        let Some(part) = part.and_then(Value::as_object_mut) else { return };
        let Some(mut defs) = part.remove("defs") else { return };
        for def in defs.as_array_mut().into_iter().flatten() {
            occurrences(def.get_mut("composition").and_then(|g| g.get_mut("children")));
        }
        if let Some(mut bodies) = part.insert("bodies".to_owned(), defs) {
            occurrences(Some(&mut bodies));
            part.insert("children".to_owned(), bodies);
        }
    }
    let components = document.get_mut("components").and_then(Value::as_object_mut).into_iter().flat_map(|c| c.values_mut());
    for c in components {
        part(c.get_mut("kind").and_then(|k| k.get_mut("part")));
    }
    for g in document.get_mut("generators").and_then(Value::as_array_mut).into_iter().flatten() {
        part(g.get_mut("source"));
        occurrences(g.get_mut("outputs"));
    }
    let defs = document.get_mut("prop_defs").and_then(Value::as_object_mut).into_iter().flat_map(|d| d.values_mut());
    for kinds in defs.filter_map(|d| d.get_mut("applies_to")?.as_array_mut()) {
        for kind in kinds.iter_mut() {
            let renamed = match kind.as_str() {
                Some("body") => "body_occurrence",
                Some("body_def") => "body",
                _ => continue,
            };
            *kind = Value::String(renamed.to_owned());
        }
    }
}

/// 9 → 10 (2026-12-20): a module holds its `children`, as a part does, `occurrences` naming
/// only the copies of something (docs/model/data-model.md): a module's `occurrences` become its
/// `children`, and a property definition's `applies_to` names `component_occurrence` (was
/// `occurrence`), as it names `body_occurrence`. A module without `occurrences` is left as it is:
/// every module of an older file has them.
fn module_children(document: &mut Value) {
    let components = document.get_mut("components").and_then(Value::as_object_mut).into_iter().flat_map(|c| c.values_mut());
    for module in components.filter_map(|c| c.get_mut("kind")?.get_mut("module")?.as_object_mut()) {
        if let Some(occurrences) = module.remove("occurrences") {
            module.insert("children".to_owned(), occurrences);
        }
    }
    let defs = document.get_mut("prop_defs").and_then(Value::as_object_mut).into_iter().flat_map(|d| d.values_mut());
    for kinds in defs.filter_map(|d| d.get_mut("applies_to")?.as_array_mut()) {
        for kind in kinds.iter_mut().filter(|k| k.as_str() == Some("occurrence")) {
            *kind = Value::String("component_occurrence".to_owned());
        }
    }
}

/// Before the steps run on `document`, written at `revision`: what a step takes from the file's
/// `view.json` put where it looks for it.
pub(crate) fn with_view(revision: u32, document: &mut Value, mut view: Value) {
    if revision <= 10
        && let (Some(sort), Some(document)) = (view.get_mut("parts_sort"), document.as_object_mut())
    {
        document.insert("parts_sort".to_owned(), sort.take());
    }
}

/// 10 → 11 (2026-12-29): the parts list's sort is the document's (docs/ui/parts-list.md#sorting):
/// `view.json`'s `parts_sort`, put in the document by [`with_view`], becomes its
/// `parts_options`. One that does not read is dropped, as it was: the user's defaults.
fn parts_options(document: &mut Value) {
    let Some(sort) = document.as_object_mut().and_then(|d| d.remove("parts_sort")) else { return };
    if sort.is_object() && serde_json::from_value::<crate::cutlist::PartsOptions>(sort.clone()).is_ok() {
        document["parts_options"] = sort;
    }
}

/// 11 → 12 (2026-12-30): a view shows several groups of the parts list, within occurrences
/// (docs/decisions/0100-drawing-what-a-view-shows-two-filters.md): a base view's subject
/// `{"group": g}` becomes `{"groups": {"groups": [{"group": g}], "within": []}}`, wherever the
/// drawing holds it (a sheet, a composition).
fn view_groups(document: &mut Value) {
    in_drawing(document, &mut |v| {
        if let Some(subject) = v.get_mut("base").and_then(|b| b.get_mut("subject"))
            && let Some(group) = subject.get_mut("group").map(Value::take)
        {
            *subject = serde_json::json!({ "groups": { "groups": [{ "group": group }], "within": [] } });
        }
    });
}

/// `change` on every value the drawing holds, in a sheet or a composition, those holding others
/// before them.
fn in_drawing(document: &mut Value, change: &mut dyn FnMut(&mut Value)) {
    fn walk(v: &mut Value, change: &mut dyn FnMut(&mut Value)) {
        change(v);
        match v {
            Value::Object(map) => map.values_mut().for_each(|v| walk(v, change)),
            Value::Array(items) => items.iter_mut().for_each(|v| walk(v, change)),
            _ => {}
        }
    }
    if let Some(drawing) = document.get_mut("drawing") {
        walk(drawing, change);
    }
}

/// 13 → 14 (2027-01-01): a document has its money's symbol, no longer a currency's code, and its
/// amounts are in it (docs/model/properties.md#money): the settings' `currency` becomes `money`,
/// its symbol; a property's `{"money": {"amount": x, "currency": c}}`, wherever it is, `{"money":
/// x}`, `c` left behind.
fn money_symbol(document: &mut Value) {
    fn amounts(v: &mut Value) {
        match v {
            Value::Object(map) => {
                if let Some(money) = map.get_mut("money")
                    && let Some(amount) = money.get("amount").filter(|a| a.is_number()).cloned()
                {
                    *money = amount;
                }
                map.values_mut().for_each(amounts);
            }
            Value::Array(items) => items.iter_mut().for_each(amounts),
            _ => {}
        }
    }
    amounts(document);
    if let Some(settings) = document.get_mut("settings").and_then(Value::as_object_mut)
        && let Some(Value::String(code)) = settings.remove("currency")
    {
        settings.insert("money".to_owned(), serde_json::json!({ "symbol": crate::Money::symbol_of(&code) }));
    }
}

/// 14 → 15 (2027-01-02): what a sheet holds is anchored by itself, placed from the paper's bottom
/// left corner (docs/ui/drawing.md#changing-the-paper): an occurrence's `corner`, in its place,
/// becomes its element's `anchor`, and its `at`, measured from that corner, is from the paper's.
fn element_anchors(document: &mut Value) {
    in_drawing(document, &mut |v| {
        let Some(paper) = v.get("paper").and_then(|p| Some([p.get("width")?.as_f64()?, p.get("height")?.as_f64()?])) else { return };
        for element in v.get_mut("elements").and_then(Value::as_array_mut).into_iter().flatten() {
            let Some(place) = element.pointer_mut("/kind/occurrence/place").and_then(Value::as_object_mut) else { continue };
            let Some(Value::String(corner)) = place.remove("corner") else { continue };
            let past = [corner.ends_with("right"), corner.starts_with("top")];
            for (k, past) in past.into_iter().enumerate() {
                if let Some(x) = place.get_mut("at").and_then(|at| at.get_mut(k))
                    && let Some(from) = x.as_f64()
                {
                    *x = Value::from(from + if past { paper[k] } else { 0.0 });
                }
            }
            element["anchor"] = Value::String(corner);
        }
    });
}

/// 15 → 16 (2027-01-02): a text says which point of its box it is placed by: a `centred` one, the
/// middle of its bottom.
fn text_points(document: &mut Value) {
    in_drawing(document, &mut |v| {
        if let Some(text) = v.get_mut("text").and_then(Value::as_object_mut)
            && text.remove("centred") == Some(Value::Bool(true))
        {
            text.insert("by".into(), "bottom".into());
        }
    });
}

fn catch_up_with(steps: &[Step], revision: u32, document: &mut Value) {
    for step in steps.iter().skip(revision as usize) {
        step(document);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn push(document: &mut Value, n: u32) {
        document["steps"].as_array_mut().unwrap().push(n.into());
    }

    #[test]
    fn catalog_typed() {
        let mut document = json!({ "catalog": {
            "materials": {
                "1": { "name": "CP", "color": [1, 2, 3], "kind": "sheet" },
                "2": { "name": "Verre", "color": [1, 2, 3] },
                "3": { "name": "Égaré", "color": [1, 2, 3], "kind": "veneer", "coats": [] },
            },
            "coverings": { "4": { "name": "Stratifié", "color": [1, 2, 3], "kind": "generic_covering" } },
            "finishes": {
                "5": { "name": "Teinte", "color": [1, 2, 3], "kind": "coat", "blend": "tint", "intensity": 0.5, "coats": [] },
                "6": { "name": "Noyer verni", "color": [1, 2, 3], "kind": "sequence", "coats": [5], "texture": { "image": "x" } },
                "7": { "name": "Vieux", "color": [1, 2, 3] },
            },
        }});
        typed_catalog(&mut document);
        let c = &document["catalog"];
        assert_eq!(c["materials"]["1"], json!({ "name": "CP", "color": [1, 2, 3], "type": "sheet" }));
        assert_eq!(c["materials"]["2"]["type"], "generic");
        assert_eq!(c["materials"]["3"], json!({ "name": "Égaré", "color": [1, 2, 3], "type": "generic" }));
        assert_eq!(c["coverings"]["4"]["type"], "generic");
        assert_eq!(c["finishes"]["5"], json!({ "name": "Teinte", "color": [1, 2, 3], "type": "coat", "blend": "tint", "intensity": 0.5 }));
        assert_eq!(c["finishes"]["6"], json!({ "name": "Noyer verni", "color": [1, 2, 3], "type": "sequence", "coats": [5] }));
        assert_eq!(c["finishes"]["7"]["type"], "coat");
    }

    #[test]
    fn money_has_a_symbol() {
        let mut document = json!({
            "settings": { "currency": "USD", "units": {} },
            "components": { "2": { "props": {
                "user.prix": { "money": { "amount": 12.5, "currency": "EUR" } },
                "user.prices": { "list": [{ "money": { "amount": 1.0, "currency": "USD" } }] },
                "user.money": { "text": "money" },
            } } },
        });
        money_symbol(&mut document);
        assert_eq!(document["settings"], json!({ "money": { "symbol": "$" }, "units": {} }));
        let props = &document["components"]["2"]["props"];
        assert_eq!(props["user.prix"], json!({ "money": 12.5 }));
        assert_eq!(props["user.prices"], json!({ "list": [{ "money": 1.0 }] }));
        assert_eq!(props["user.money"], json!({ "text": "money" }));
        let mut canadian = json!({ "settings": { "currency": "CAD" } });
        money_symbol(&mut canadian);
        assert_eq!(canadian["settings"]["money"]["symbol"], "CAD", "no « $ » that would read as the American one");
    }

    #[test]
    fn spacing_and_margin_renamed() {
        let mut document = json!({ "cutting": [
            { "material": 2, "dim": "None", "settings": { "problem": "Bars", "kerf": 4.0, "trim": 5.0 } },
            { "material": 3, "dim": "None", "settings": { "kerf": 2.0 } },
        ]});
        spacing_and_margin(&mut document);
        let c = &document["cutting"];
        assert_eq!(c[0]["settings"], json!({ "problem": "Bars", "spacing": 4.0, "margin": 5.0 }));
        assert_eq!(c[1]["settings"], json!({ "spacing": 2.0 }));
    }

    #[test]
    fn compositions_renamed() {
        let mut document = json!({ "components": { "2": { "kind": { "Part": { "defs": [
            { "id": 3, "group": { "children": [] } },
            { "id": 4, "profile": null },
        ] } } } } });
        compositions(&mut document);
        let defs = &document["components"]["2"]["kind"]["Part"]["defs"];
        assert_eq!(defs[0], json!({ "id": 3, "composition": { "children": [] } }));
        assert_eq!(defs[1], json!({ "id": 4, "profile": null }));
    }

    #[test]
    fn modules_renamed() {
        let mut document = json!({
            "components": { "1": { "name": "Modèle", "kind": { "assembly": { "occurrences": [] } } } },
            "links": [{ "source": { "assembly": 1, "occurrence": 2 } }],
            "props": { "defs": [{ "key": "x", "applies_to": ["part", "assembly"] }] },
        });
        modules(&mut document);
        assert_eq!(document["components"]["1"]["kind"], json!({ "module": { "occurrences": [] } }));
        assert_eq!(document["links"][0]["source"], json!({ "module": 1, "occurrence": 2 }));
        assert_eq!(document["props"]["defs"][0]["applies_to"], json!(["part", "module"]));
    }

    #[test]
    fn tapers_renamed() {
        let draft = json!({ "angle": 3.0, "pull": [0.0, 0.0, -1.0], "faces": [] });
        let mut document = json!({ "defs": [
            { "id": 3, "composition": { "children": [], "op": { "draft": draft.clone() } } },
            { "id": 4, "composition": { "children": [], "op": { "blend": { "kind": "round" } } } },
            { "id": 5, "name": "draft" },
        ] });
        tapers(&mut document);
        let defs = &document["defs"];
        assert_eq!(defs[0]["composition"]["op"], json!({ "taper": draft }));
        assert_eq!(defs[1]["composition"]["op"], json!({ "blend": { "kind": "round" } }));
        assert_eq!(defs[2], json!({ "id": 5, "name": "draft" }));
    }

    #[test]
    fn generated_names_unnamed() {
        let mut document = json!({ "defs": [
            { "id": 3, "name": "Plateau", "named": true, "source": "generated" },
            { "id": 4, "name": "Pied", "named": true, "source": "linked" },
            { "id": 5, "name": "Plateau", "named": true },
        ] });
        generated_names(&mut document);
        let defs = &document["defs"];
        assert_eq!(defs[0], json!({ "id": 3, "name": "Plateau", "source": "generated" }));
        assert_eq!(defs[1]["named"], true);
        assert_eq!(defs[2]["named"], true);
    }

    /// Two panelings made in place, the second on the first's panel (parts 4 at the root); a
    /// slicing whose module 20 holds its slabs 21 and 22; a paneling whose panels were all
    /// panelled again, its module 30 holding the modules 31 and 32 standing for them.
    #[test]
    fn generators_in_place_told() {
        let module = |id: u64, held: &[u64]| json!({ "id": id, "kind": { "module": { "occurrences": held.iter().map(|c| json!({ "component": c })).collect::<Vec<_>>() } } });
        let part = |id: u64| json!({ "id": id, "kind": { "part": {} } });
        let generator =
            |id: u64, parts: &[u64]| json!({ "id": id, "outputs": parts.iter().map(|p| json!({ "part": p })).collect::<Vec<_>>() });
        let mut document = json!({
            "root": 1,
            "components": {
                "1": module(1, &[4, 20, 30]), "4": part(4),
                "20": module(20, &[21, 22]), "21": part(21), "22": part(22),
                "30": module(30, &[31, 32]), "31": module(31, &[41, 42]), "32": module(32, &[43, 44]),
                "41": part(41), "42": part(42), "43": part(43), "44": part(44),
            },
            "generators": [
                generator(6, &[9]), generator(9, &[4]),
                generator(10, &[21, 22]),
                generator(11, &[12, 13]), generator(12, &[41, 42]), generator(13, &[43, 44]),
            ],
        });
        generators_in_place(&mut document);
        let told: Vec<bool> = document["generators"].as_array().unwrap().iter().map(|g| g["in_place"] == true).collect();
        assert_eq!(told, [true, true, false, false, false, false]);
    }

    #[test]
    fn generator_frames_renamed() {
        let mut document = json!({ "generators": [
            { "id": 6, "outputs": [{ "part": 4, "def": 7, "placement": [0, 1, 0, -1, 0, 0, 0, 0, 1, 5, 6, 7] }, { "part": 5, "def": 8 }] },
        ] });
        generator_frames(&mut document);
        let outputs = &document["generators"][0]["outputs"];
        assert_eq!(outputs[0], json!({ "part": 4, "def": 7, "frame": [0, 1, 0, -1, 0, 0, 0, 0, 1, 5, 6, 7] }));
        assert_eq!(outputs[1], json!({ "part": 5, "def": 8 }));
    }

    #[test]
    fn bodies_and_their_occurrences_renamed() {
        let composition = json!({ "id": 3, "composition": { "children": [{ "id": 5, "def": 4, "sign": "positive" }] } });
        let mut document = json!({
            "components": {
                "1": { "kind": { "module": { "occurrences": [{ "id": 9, "component": 2 }] } } },
                "2": { "kind": { "part": { "defs": [composition, { "id": 4 }], "bodies": [{ "id": 6, "def": 3, "sign": "positive" }] } } },
            },
            "generators": [{
                "id": 7,
                "source": { "defs": [{ "id": 4 }], "bodies": [{ "id": 8, "def": 4 }] },
                "outputs": [{ "part": 2, "def": 3, "frame": [] }],
            }],
            "prop_defs": { "x": { "applies_to": ["part", "body_def", "body"] }, "y": {} },
            "props": { "def": 1 },
        });
        body_occurrences(&mut document);
        let part = &document["components"]["2"]["kind"]["part"];
        assert_eq!(part["children"], json!([{ "id": 6, "body": 3, "sign": "positive" }]));
        assert_eq!(part["bodies"][0]["composition"]["children"], json!([{ "id": 5, "body": 4, "sign": "positive" }]));
        assert_eq!(part["bodies"][1], json!({ "id": 4 }));
        assert!(part.get("defs").is_none());
        assert_eq!(document["components"]["1"]["kind"]["module"]["occurrences"][0], json!({ "id": 9, "component": 2 }));
        assert_eq!(document["generators"][0]["outputs"][0], json!({ "part": 2, "body": 3, "frame": [] }));
        assert_eq!(document["generators"][0]["source"], json!({ "bodies": [{ "id": 4 }], "children": [{ "id": 8, "body": 4 }] }));
        assert_eq!(document["prop_defs"]["x"]["applies_to"], json!(["part", "body", "body_occurrence"]));
        assert_eq!(document["props"], json!({ "def": 1 }), "a property's key left alone");
    }

    #[test]
    fn modules_hold_their_children() {
        let mut document = json!({
            "components": {
                "1": { "kind": { "module": { "occurrences": [{ "id": 9, "component": 2 }], "links": [] } } },
                "2": { "kind": { "part": { "bodies": [], "children": [] } } },
            },
            "prop_defs": { "x": { "applies_to": ["occurrence", "body_occurrence"] } },
        });
        module_children(&mut document);
        assert_eq!(document["components"]["1"]["kind"]["module"], json!({ "children": [{ "id": 9, "component": 2 }], "links": [] }));
        assert_eq!(document["components"]["2"]["kind"]["part"], json!({ "bodies": [], "children": [] }));
        assert_eq!(document["prop_defs"]["x"]["applies_to"], json!(["component_occurrence", "body_occurrence"]));
    }

    #[test]
    fn a_views_group_becomes_a_list_of_them() {
        let view = |subject: Value| json!({ "kind": { "view": { "kind": { "base": { "subject": subject, "scale": 1.0 } } } } });
        let held = |a: Value, b: Value| {
            json!({ "drawing": { "presentations": [{ "sheets": [{ "elements": [view(a), view(json!("model"))] }] }],
                                 "compositions": { "7": { "elements": [view(b)] } } } })
        };
        let mut document =
            held(json!({ "group": { "material": { "material": 4, "dim": { "thickness": 18.0 } } } }), json!({ "group": "bare" }));
        view_groups(&mut document);
        let groups = |g: Value| json!({ "groups": { "groups": [{ "group": g }], "within": [] } });
        assert_eq!(document, held(groups(json!({ "material": { "material": 4, "dim": { "thickness": 18.0 } } })), groups(json!("bare"))));
        let read: crate::Subject = serde_json::from_value(groups(json!("bare"))).unwrap();
        assert_eq!(read, crate::PartsGroup::Bare.into());
    }

    #[test]
    fn a_tables_material_becomes_its_groups() {
        let held = |tables: [Value; 3]| {
            let elements: Vec<Value> = tables.into_iter().map(|t| json!({ "kind": { "parts_table": t } })).collect();
            json!({ "catalog": { "materials": { "4": { "type": "generic" }, "5": { "type": "sheet" } } },
                    "drawing": { "presentations": [{ "sheets": [{ "elements": elements }] }] } })
        };
        let mut document =
            held([json!({ "view": 1, "material": 4, "by_material": true }), json!({ "view": 1, "material": 5 }), json!({ "view": 1 })]);
        table_groups(&mut document);
        let groups = json!([{ "material": { "material": 4, "dim": "none" } }]);
        assert_eq!(document, held([json!({ "view": 1, "groups": groups, "by_group": true }), json!({ "view": 1 }), json!({ "view": 1 })]));
        let read: Vec<crate::PartsGroup> = serde_json::from_value(groups).unwrap();
        assert_eq!(read, [crate::PartsGroup::Material { material: crate::Id(4), dim: crate::StdDim::None }]);
    }

    #[test]
    fn a_composition_s_corner_becomes_its_anchor() {
        let held = |elements: Value| json!({ "drawing": { "presentations": [{ "sheets": [{ "paper": { "width": 297.0, "height": 210.0 }, "elements": elements }] }] } });
        let element = |place: Value| json!({ "id": 3, "kind": { "occurrence": { "composition": 2, "place": place } } });
        let mut document = held(json!([
            element(json!({ "corner": "bottom_right", "at": [-10.0, 10.0] })),
            element(json!({ "corner": "top_left", "at": [5.0, -5.0], "rotation": 1.0 })),
            element(json!({ "at": [20.0, 30.0] })),
        ]));
        element_anchors(&mut document);
        let anchored = |anchor: &str, place: Value| {
            let mut e = element(place);
            e["anchor"] = json!(anchor);
            e
        };
        let want = json!([
            anchored("bottom_right", json!({ "at": [287.0, 10.0] })),
            anchored("top_left", json!({ "at": [5.0, 205.0], "rotation": 1.0 })),
            element(json!({ "at": [20.0, 30.0] })),
        ]);
        assert_eq!(document, held(want.clone()));
        let read: Vec<crate::Element> = serde_json::from_value(want).unwrap();
        assert_eq!(read[0].anchor, Some(crate::drawing::PaperAnchor::BottomRight));
    }

    #[test]
    fn a_centred_text_is_placed_by_its_bottom() {
        let texts = |a: Value, b: Value| {
            let text = |v: Value| json!({ "id": 3, "kind": { "text": v } });
            json!({ "drawing": { "presentations": [{ "sheets": [{ "elements": [text(a), text(b)] }] }] } })
        };
        let plain = json!({ "at": [5.0, 5.0], "text": "a", "size": 3.0 });
        let mut document = texts(json!({ "at": [9.0, 5.0], "text": "b", "size": 3.0, "centred": true }), plain.clone());
        text_points(&mut document);
        let by = json!({ "at": [9.0, 5.0], "text": "b", "size": 3.0, "by": "bottom" });
        assert_eq!(document, texts(by.clone(), plain));
        let read: crate::ElementKind = serde_json::from_value(json!({ "text": by })).unwrap();
        assert!(matches!(read, crate::ElementKind::Text { by: crate::drawing::PaperAnchor::Bottom, .. }));
    }

    #[test]
    fn steps_from_the_files_revision_on() {
        let steps: &[Step] = &[|d| push(d, 0), |d| push(d, 1), |d| push(d, 2)];
        for (from, ran) in [(0, json!([0, 1, 2])), (1, json!([1, 2])), (3, json!([]))] {
            let mut document = json!({ "steps": [] });
            catch_up_with(steps, from, &mut document);
            assert_eq!(document["steps"], ran, "from {from}");
        }
    }
}
