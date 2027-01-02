//! The methods an [`Editor`] answers alone (docs/control-protocol.md): the model and
//! the active tool. The window answers them through here, and so will a headless session.

use glam::{DMat3, DVec2, DVec3};
use serde_json::{Value, json};
use skraft_model::{Allowance3, Asset, Core, Id, Material, Operation, PlacedPart};
use skraft_tools::texture::LookSlot;
use skraft_tools::{Editor, Key, Modifiers, OptionValue, PilotPoint, Projection, StandardView, ToolInput, ToolKind};

use crate::json::{self, v3};
use crate::params::{BodyEditParams, BodyOccurrenceEditParams, ComponentEditParams, OccurrenceEditParams};
use crate::params::{
    CameraParams, ComponentParams, DocumentParams, GeometryParams, Input, KeyName, NoParams, PickParams, Pointer, ProjectParams,
    ToolInputParams, ToolStateParams, ViewName,
};
use crate::params::{CloseParams, OpenParams, OptionInput, OptionSetting, SelectParams};
use crate::params::{CoreInput, KindName, MaterialAddParams, MaterialChooseParams, MaterialEditParams, MaterialParams, TextureInput};
use crate::params::{FailuresParams, LogParams, RecordAction, RecordParams};
use crate::{Answer, Call, Error, Outcome};

/// Answers `call` if it is one of the editor's methods (`model.*`, `tool.*`, `view.*`,
/// `context.*`…); `None` for the others.
pub fn call(e: &mut Editor, call: &Call) -> Option<Outcome> {
    if !is_editors(&call.method) {
        return None;
    }
    // What the kernel finished (a window does it every frame; a headless session has none):
    // the meshes picks and inferences need.
    e.poll();
    Some(match call.method.as_str() {
        "model.document" => call.params().and_then(|p| document(e, &p)),
        "model.geometry" => call.params().and_then(|p| geometry(e, &p)),
        "model.components.list" => call.params::<NoParams>().map(|_| components(e)),
        "model.components.place" => call.params().and_then(|p| place(e, &p)),
        "model.components.select" => call.params().and_then(|p| library(e, &p, Library::Select)),
        "model.components.replace" => call.params().and_then(|p| library(e, &p, Library::Replace)),
        "model.components.delete" => call.params().and_then(|p| library(e, &p, Library::Delete)),
        "model.components.purge" => call.params::<NoParams>().and_then(|_| purge(e)),
        "model.components.edit" => call.params().and_then(|p| component_edit(e, &p)),
        "model.components.occurrences.edit" => call.params().and_then(|p| occurrence_edit(e, &p)),
        "model.components.bodies.edit" => call.params().and_then(|p| body_edit(e, &p)),
        "model.components.bodies.occurrences.edit" => call.params().and_then(|p| body_occurrence_edit(e, &p)),
        "model.materials.list" => call.params::<NoParams>().map(|_| Answer::Json(materials(e))),
        "model.materials.add" => call.params().and_then(|p| material_add(e, &p)),
        "model.materials.edit" => call.params().and_then(|p| material_edit(e, &p)),
        "model.materials.choose" => call.params().and_then(|p| material_choose(e, &p)),
        "model.materials.delete" => call.params().and_then(|p| material_delete(e, &p)),
        "model.materials.purge" => call.params::<NoParams>().and_then(|_| material_purge(e)),
        "model.context.open" => call.params().and_then(|p| open(e, &p)),
        "model.context.close" => call.params().map(|p| close(e, &p)),
        "model.context.select" => call.params().and_then(|p| select(e, &p)),
        "tool.list" => call.params::<NoParams>().map(|_| tool_list()),
        "tool.state" => call.params::<ToolStateParams>().map(|p| tool_state(e, p.preview)),
        "tool.input" => call.params().and_then(|p| match ToolInputRun::new(p).step(e) {
            Step::Done(outcome) => outcome,
            // The kernel runs inline in a session without a window: nothing left to wait for.
            Step::Waiting(run) => run.go_on(e),
        }),
        "view.camera" => call.params().and_then(|p| camera(e, &p)),
        "view.project" => call.params().map(|p| project(e, &p)),
        "view.pick" => call.params().map(|p| pick(e, &p)),
        "journal.log" => call.params().map(|p| log(e, &p)),
        "journal.failures" => call.params().and_then(|p| failures(e, &p)),
        "journal.record" => call.params().and_then(|p| record(e, &p)),
        m => Err(Error::UnknownMethod(m.into())),
    })
}

/// Is `method` one the editor answers (an open document's)?
pub fn is_editors(method: &str) -> bool {
    ["model.", "tool.", "view.", "journal."].iter().any(|p| method.starts_with(p))
}

/// `app.state` of the document `document` edited by `e`, saved to `path`: the editor's part
/// ([`state`]), whether it is `modified`, its path and id. The window and a headless session
/// add theirs.
pub fn document_state(e: &Editor, modified: bool, path: impl serde::Serialize, document: impl serde::Serialize) -> Value {
    let mut state = state(e);
    state["modified"] = json!(modified);
    state["path"] = json!(path);
    state["document"] = json!(document);
    state
}

/// The editor's part of `app.state`: the tool, the level open (context, part, composition), the
/// selection, the sign of the bodies drawn, the status, busy, idle, the revision. The window
/// and a headless session add theirs.
pub fn state(e: &Editor) -> Value {
    json!({
        "tool": e.tool_kind().id(),
        "context": json::ids(e.context()),
        "open_part": e.open_part().map(|i| i.0),
        "open_composition": json::ids(e.open_composition()),
        "selection": json::ids(e.selection()),
        "status": e.status(),
        "busy": e.busy(),
        "idle": idle(e),
        "revision": e.history().revision(),
        "links": links(e),
    })
}

/// What the links need the user to see (docs/model/bodies.md#links).
fn links(e: &Editor) -> Value {
    let status = e.link_status();
    json!({
        "off": status.off.iter().map(|s| json!({ "module": s.module.0, "occurrence": s.occurrence.0 })).collect::<Vec<_>>(),
        "broken": status.broken.iter().map(|(part, body)| json!({ "part": part.0, "body": body.0 })).collect::<Vec<_>>(),
        "overlaps": e.link_overlaps().pairs().iter().map(|o| json!({
            "first": { "module": o.first.module.0, "occurrence": o.first.occurrence.0 },
            "second": { "module": o.second.module.0, "occurrence": o.second.occurrence.0 },
            "receiver": o.receiver.0,
        })).collect::<Vec<_>>(),
    })
}

// ---- context.* -------------------------------------------------------------------------------

/// The level the editor is at: the context's depth, the part open, the composition's depth, and
/// whether a body is open (its profile edited).
fn level(e: &Editor) -> (usize, Option<Id>, usize, bool) {
    (e.context().len(), e.open_part(), e.open_composition().len(), e.tool_kind() == ToolKind::Profile)
}

/// `model.context.open`: each id opened in turn, as a double-click does.
fn open(e: &mut Editor, p: &OpenParams) -> Outcome {
    for (i, &id) in p.ids.iter().enumerate() {
        let before = level(e);
        e.enter(Id(id));
        if level(e) == before {
            return Err(Error::Failed(format!(
                "ids {i}: {id} cannot be opened here (an occurrence of the module edited, a group or a body node of the part open)"
            )));
        }
    }
    Ok(Answer::Json(state(e)))
}

/// `model.context.close`: levels left as Esc leaves them (a body open, a composition, the part, a
/// module), what was left selected.
fn close(e: &mut Editor, p: &CloseParams) -> Answer {
    let n = if p.all { u32::MAX } else { p.levels.unwrap_or(1) };
    for _ in 0..n {
        let before = level(e);
        e.exit();
        if level(e) == before {
            break;
        }
    }
    Answer::Json(state(e))
}

/// `model.context.select`: entities of the level open, by id; refused (nothing changed) naming the
/// first that is not one.
fn select(e: &mut Editor, p: &SelectParams) -> Outcome {
    let here = e.selectable_here();
    if let Some((i, id)) = p.ids.iter().enumerate().find(|(_, id)| !here.contains(&Id(**id))) {
        return Err(Error::Failed(format!("ids {i}: {id} is not selectable at the level open")));
    }
    let mut ids: Vec<Id> = if p.add { e.selection().to_vec() } else { Vec::new() };
    for id in p.ids.iter().map(|&i| Id(i)) {
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    e.select(ids);
    Ok(Answer::Json(state(e)))
}

/// The document `document`'s identity and state, as every `app.wait` answers it — the app's
/// window and a session without one alike (docs/control-protocol.md).
pub fn stamp(e: &Editor, document: impl serde::Serialize) -> Value {
    json!({ "document": document, "revision": e.history().revision(), "busy": e.busy(), "idle": idle(e) })
}

/// An editor without a window on `doc`: the kernel inline, a viewport of 1280 × 800, framed, its
/// changes `origin`'s (a pilot's, in the journal). What a session without the app plays on.
#[cfg(feature = "engine")]
pub fn headless(doc: skraft_model::Document, origin: &str) -> Editor {
    let mut editor = Editor::new(doc, Box::new(skraft_kernel::Inline::default()));
    editor.set_origin(skraft_tools::journal::Origin::control(Some(origin)));
    editor.set_viewport_size(DVec2::new(1280.0, 800.0));
    editor.zoom_extents();
    editor
}

/// Is the editor idle: no kernel job — an operation or a preview, an Enter waiting for its
/// preview —, no mesh on its way, no load, no import?
pub fn idle(e: &Editor) -> bool {
    !e.busy() && !e.previewing() && !e.meshing() && e.loading().is_none() && !e.is_importing()
}

/// The components library (docs/ui/components-library.md).
fn components(e: &Editor) -> Answer {
    let doc = e.document();
    let counts = doc.counts_in_model();
    let list: Vec<Value> = doc
        .components()
        .map(|c| {
            let count = counts.get(&c.id).copied();
            json!({
                "id": c.id.0,
                "name": c.name,
                "kind": if c.is_part() { "part" } else { "module" },
                "named": c.named,
                "source": c.source,
                "description": c.description,
                "url": c.url,
                "symmetric": c.symmetric,
                "allowances": c.as_part().map(|p| p.allowances),
                "layers": c.as_part().map(|p| p.layers),
                "axes_kept": c.as_part().map(|p| p.axes_kept),
                "count": count.unwrap_or(0),
                "unused": count.is_none(),
            })
        })
        .collect();
    Answer::Json(json!({
        "revision": e.history().revision(),
        "disabled": e.library_disabled(),
        "chosen": e.chosen_component().map(|c| c.0),
        "components": list,
    }))
}

/// What `components.*` does to one component.
enum Library {
    Select,
    Replace,
    Delete,
}

/// The library's answer: the revision, the selection, whether something is carried.
fn library_state(e: &Editor) -> Answer {
    let deep: Vec<Value> = e
        .deep_selection()
        .iter()
        .map(|p| json!({ "occurrences": p.occurrences.iter().map(|i| i.0).collect::<Vec<_>>(), "entity": p.entity.0 }))
        .collect();
    Answer::Json(json!({
        "revision": e.history().revision(),
        "busy": e.busy(),
        "carrying": e.carrying(),
        "selection": e.selection().iter().map(|i| i.0).collect::<Vec<_>>(),
        "deep_selection": deep,
    }))
}

fn place(e: &mut Editor, p: &ComponentParams) -> Outcome {
    let c = Id(p.component);
    if !e.place_component(c) {
        return Err(Error::Failed(format!(
            "component {} cannot be placed now (a part open, the module edited or one above it, busy, or unknown)",
            p.component
        )));
    }
    Ok(library_state(e))
}

fn library(e: &mut Editor, p: &ComponentParams, what: Library) -> Outcome {
    let c = Id(p.component);
    if e.document().component(c).is_err() || c == e.document().root() {
        return Err(Error::Failed(format!("no component {}", p.component)));
    }
    match what {
        Library::Select => {
            if e.occurrences_under_context(c).is_empty() || e.library_disabled() {
                return Err(Error::Failed(format!("component {} has no occurrence under the active context", p.component)));
            }
            e.select_occurrences_of(c);
        }
        Library::Replace => {
            if !e.can_replace_selection(c) {
                return Err(Error::Failed(format!("the selection cannot be replaced by component {}", p.component)));
            }
            e.replace_selection(c);
        }
        Library::Delete => {
            if !e.can_delete_component(c) {
                return Err(Error::Failed(format!(
                    "component {} cannot be deleted now (the module edited or one above it, or a part open)",
                    p.component
                )));
            }
            e.delete_component(c);
        }
    }
    Ok(library_state(e))
}

fn purge(e: &mut Editor) -> Outcome {
    // Refused as the editor would do nothing: the kernel at work, no library, nothing unused.
    if !e.can_purge_unused() {
        return Err(Error::Failed(if e.busy() { "busy: the kernel is at work".into() } else { "nothing to purge".into() }));
    }
    e.purge_unused();
    Ok(library_state(e))
}

// ---- the edits: model.components.edit, .occurrences.edit, .bodies.edit, .bodies.occurrences.edit
// Each sets what it is given, the rest kept, in one undo; the rules (trimmed, a component's name
// never empty and unique, an occurrence's or a body's cleared when empty) are the model's
// operations', as the app's fields and boxes apply them.

/// The operations `ops` as one step: none refused as nothing to change.
fn apply_all(e: &mut Editor, method: &str, mut ops: Vec<Operation>) -> Result<(), Error> {
    match ops.len() {
        0 => return Err(Error::BadParams(format!("{method}: nothing to change"))),
        1 => apply(e, ops.pop().unwrap())?,
        _ => apply(e, Operation::Batch(ops))?,
    };
    Ok(())
}

fn component_edit(e: &mut Editor, p: &ComponentEditParams) -> Outcome {
    let component = Id(p.component);
    let Ok(c) = e.document().component(component) else {
        return Err(Error::Failed(format!("no component {} (model.components.list lists them)", p.component)));
    };
    let c = c.clone();
    let mut ops = Vec::new();
    if let Some(name) = &p.name {
        ops.push(Operation::RenameComponent { component, name: name.clone() });
    }
    if p.description.is_some() || p.url.is_some() {
        let description = p.description.clone().unwrap_or_else(|| c.description.clone());
        let url = p.url.clone().unwrap_or_else(|| c.url.clone());
        ops.push(Operation::SetComponentNotes { component, description, url });
    }
    if let Some(source) = p.source {
        ops.push(Operation::SetSource { component, source: source.into() });
    }
    if let Some(symmetric) = p.symmetric {
        ops.push(Operation::SetSymmetric { component, symmetric });
    }
    if let Some(a) = p.allowances {
        let Some(part) = c.as_part() else {
            return Err(Error::Failed(format!("component {} is a module: only a part has allowances", p.component)));
        };
        let own = part.allowances;
        let allowances = Allowance3 {
            length: a.length.unwrap_or(own.length),
            width: a.width.unwrap_or(own.width),
            thickness: a.thickness.unwrap_or(own.thickness),
        };
        ops.push(Operation::SetAllowances { part: component, allowances });
    }
    if let Some(layers) = p.layers {
        if !c.is_part() {
            return Err(Error::Failed(format!("component {} is a module: only a part has layers", p.component)));
        }
        ops.push(Operation::SetLayers { part: component, layers });
    }
    if let Some(kept) = p.axes_kept {
        if !c.is_part() {
            return Err(Error::Failed(format!("component {} is a module: only a part has axes to keep", p.component)));
        }
        ops.push(Operation::SetAxesKept { part: component, kept });
    }
    apply_all(e, "model.components.edit", ops)?;
    let c = e.document().component(component).map_err(|err| Error::Failed(err.to_string()))?;
    Ok(Answer::Json(json!({
        "revision": e.history().revision(),
        "name": c.name,
        "description": c.description,
        "url": c.url,
        "source": c.source,
        "symmetric": c.symmetric,
        "allowances": c.as_part().map(|p| p.allowances),
        "layers": c.as_part().map(|p| p.layers),
        "axes_kept": c.as_part().map(|p| p.axes_kept),
    })))
}

fn occurrence_edit(e: &mut Editor, p: &OccurrenceEditParams) -> Outcome {
    let Some((&last, parents)) = p.path.split_last() else {
        return Err(Error::BadParams("model.components.occurrences.edit: `path` is empty".into()));
    };
    let parents: Vec<Id> = parents.iter().map(|&i| Id(i)).collect();
    let (doc, occurrence) = (e.document(), Id(last));
    let context = doc.context_of(&parents).ok().filter(|&m| doc.module(m).ok().and_then(|m| m.child(occurrence)).is_some());
    let Some(context) = context else {
        return Err(Error::Failed(format!("no occurrence at the path {:?} (model.geometry gives the paths)", p.path)));
    };
    let mut ops = Vec::new();
    if let Some(name) = &p.name {
        ops.push(Operation::RenameComponentOccurrence { context, occurrence, name: name.clone() });
    }
    apply_all(e, "model.components.occurrences.edit", ops)?;
    let name = e.document().module(context).ok().and_then(|m| m.child(occurrence)).map(|o| o.name.clone());
    Ok(Answer::Json(json!({ "revision": e.history().revision(), "name": name.unwrap_or_default() })))
}

fn body_edit(e: &mut Editor, p: &BodyEditParams) -> Outcome {
    let (part, def) = (Id(p.component), Id(p.body));
    if e.document().part(part).ok().and_then(|q| q.body(def)).is_none() {
        return Err(Error::Failed(format!("no body definition {} in part {} (model.geometry lists them)", p.body, p.component)));
    }
    let mut ops = Vec::new();
    if let Some(name) = &p.name {
        ops.push(Operation::RenameBody { part, body: def, name: name.clone() });
    }
    apply_all(e, "model.components.bodies.edit", ops)?;
    let name = e.document().part(part).ok().and_then(|q| q.body(def)).map(|d| d.name.clone());
    Ok(Answer::Json(json!({ "revision": e.history().revision(), "name": name.unwrap_or_default() })))
}

fn body_occurrence_edit(e: &mut Editor, p: &BodyOccurrenceEditParams) -> Outcome {
    let (part, occurrence) = (Id(p.component), Id(p.occurrence));
    let doc = e.document();
    let Some(q) = doc.part(part).ok().filter(|q| q.descendant(occurrence).is_some()) else {
        return Err(Error::Failed(format!("no occurrence {} in part {} (model.geometry lists them)", p.occurrence, p.component)));
    };
    let mut ops = Vec::new();
    if let Some(name) = &p.name {
        ops.push(Operation::RenameBodyOccurrence { part, occurrence, name: name.clone() });
    }
    if let Some(sign) = p.sign {
        // The part's own bodies: the operation takes them through a placed occurrence of the
        // part, every occurrence changing with it.
        if q.child(occurrence).is_none() {
            return Err(Error::Failed(format!("occurrence {} is a composition's: its sign is not set here", p.occurrence)));
        }
        let Some(target) = doc.placed_parts().into_iter().find(|placed| placed.part == part).map(|placed| placed.path) else {
            return Err(Error::Failed(format!("part {} is placed nowhere: its bodies' signs are set once it is", p.component)));
        };
        ops.push(Operation::SetSign { target, occurrences: vec![occurrence], sign: sign.into(), scope: skraft_model::Scope::All });
    }
    apply_all(e, "model.components.bodies.occurrences.edit", ops)?;
    let b = e.document().part(part).ok().and_then(|q| q.descendant(occurrence)).cloned();
    Ok(Answer::Json(json!({
        "revision": e.history().revision(),
        "name": b.as_ref().map_or(String::new(), |b| b.name.clone()),
        "sign": b.map(|b| b.sign),
    })))
}

// ---- model.materials.list, materials.* -------------------------------------------------------------

/// `model.materials.list`: the catalog (docs/ui/catalog.md), family by family, each item with how
/// many placed parts show it; the one « Peindre » lays.
fn materials(e: &Editor) -> Value {
    let d = e.document();
    let counts = d.material_counts();
    let list: Vec<Value> = d
        .materials()
        .map(|(id, m)| {
            json!({
                "id": id.0,
                "name": m.name,
                "family": m.family(),
                "kind": m.kind(),
                "color": m.color,
                "texture": m.texture().map(texture_json),
                "core": m.core().map(|c| json!({ "color": c.color, "texture": c.texture.as_ref().map(texture_json), "tinted": c.tinted, "uniform": c.uniform })),
                "description": m.description,
                "url": m.url,
                "count": counts.get(&id).copied().unwrap_or(0),
            })
        })
        .collect();
    json!({ "revision": e.history().revision(), "chosen": e.paint_material().map(|m| m.0), "materials": list })
}

fn texture_json(t: &skraft_model::Texture) -> Value {
    json!({ "image": t.image, "size": t.size, "rotation_deg": t.rotation.to_degrees() })
}

/// Applies `op` as the user's actions do (one undo, the journal's): its outcome.
fn apply(e: &mut Editor, op: Operation) -> Result<skraft_model::Outcome, Error> {
    match e.apply(op) {
        Ok(Some(outcome)) => Ok(outcome),
        Ok(None) => Err(Error::Failed("the kernel is busy: try again once idle".into())),
        Err(msg) => Err(Error::Failed(msg)),
    }
}

/// The item `id`, or the error naming it.
fn material(e: &Editor, id: u64) -> Result<&Material, Error> {
    e.document().material(Id(id)).map_err(|_| Error::Failed(format!("no material {id} (model.materials.list lists them)")))
}

/// What `materials.*` answers after a change: the revision, the item, the one chosen.
fn material_state(e: &Editor, id: Option<Id>) -> Answer {
    Answer::Json(json!({
        "revision": e.history().revision(),
        "material": id.map(|i| i.0),
        "chosen": e.paint_material().map(|m| m.0),
    }))
}

fn material_add(e: &mut Editor, p: &MaterialAddParams) -> Outcome {
    if p.name.trim().is_empty() {
        return Err(Error::BadParams("model.materials.add: `name` is empty".into()));
    }
    let kind = p.kind.unwrap_or(KindName::Generic).into();
    let op = Operation::AddMaterial { name: p.name.clone(), color: p.color.unwrap_or(Material::NEW_COLOR), kind: Some(kind), spec: None };
    let id = apply(e, op)?.material.ok_or_else(|| Error::Failed("no material added".into()))?;
    Ok(material_state(e, Some(id)))
}

fn material_edit(e: &mut Editor, p: &MaterialEditParams) -> Outcome {
    let id = Id(p.material);
    let m = material(e, p.material)?.clone();
    let mut ops = Vec::new();
    if let Some(kind) = p.kind {
        let kind: skraft_model::MaterialKind = kind.into();
        if kind.family() != m.family() {
            return Err(Error::Failed(format!("{kind:?} is not a type of the {:?} family", m.family())));
        }
        if kind != m.kind() {
            ops.push(Operation::SetMaterialKind { material: id, kind, defaults: None });
        }
    }
    // The texture first: a textured material keeps its image's colour, so a colour given with
    // the texture taken off goes on after it (docs/render/look.md#textures).
    match &p.texture {
        None => {}
        Some(None) => ops.push(Operation::SetTexture { material: id, texture: None, image: None, color: None }),
        Some(Some(t)) => ops.push(texture(e, id, &m, LookSlot::Faces, t)?),
    }
    if p.name.is_some() || p.color.is_some() {
        let textured = match &p.texture {
            Some(t) => t.is_some(),
            None => m.texture().is_some(),
        };
        if p.color.is_some() && textured {
            return Err(Error::Failed(
                "a textured material takes its image's mean colour: take its texture off (`texture: null`) to colour it".into(),
            ));
        }
        let name = p.name.clone().unwrap_or_else(|| m.name.clone());
        if name.trim().is_empty() {
            return Err(Error::BadParams("model.materials.edit: `name` is empty".into()));
        }
        ops.push(Operation::EditMaterial { material: id, name, color: p.color.unwrap_or(m.color) });
    }
    if p.description.is_some() || p.url.is_some() {
        let description = p.description.clone().unwrap_or_else(|| m.description.clone());
        let url = p.url.clone().unwrap_or_else(|| m.url.clone());
        ops.push(Operation::SetMaterialNotes { material: id, description, url });
    }
    match &p.core {
        None => {}
        Some(None) => ops.push(Operation::SetCore { material: id, core: None, image: None }),
        Some(Some(c)) => {
            let kind = p.kind.map_or(m.kind(), Into::into);
            // Another type drops the core it had.
            let mut m = m.clone();
            if kind != m.kind() {
                m.spec.set_core(None);
            }
            ops.push(core(e, id, &m, kind, c)?);
        }
    }
    apply_all(e, "model.materials.edit", ops)?;
    Ok(material_state(e, Some(id)))
}

/// The operation giving `m` (`id`), of `kind` once changed, the core `c`.
fn core(e: &Editor, id: Id, m: &Material, kind: skraft_model::MaterialKind, c: &CoreInput) -> Result<Operation, Error> {
    let op = match (&c.ready, c.color, &c.texture) {
        (Some(key), None, None) => {
            let ready = skraft_tools::texture::ready_cores(kind).find(|r| r.key == key).ok_or_else(|| {
                let keys: Vec<&str> = skraft_tools::texture::ready_cores(kind).map(|r| r.key).collect();
                Error::Failed(format!("no core {key:?} for this type; it has: {}", keys.join(", ")))
            })?;
            ready.op(id)
        }
        (None, Some(color), None) if c.tinted != Some(true) && c.uniform != Some(true) => LookSlot::Core.set_color(id, m, color),
        (None, None, Some(t)) => texture(e, id, m, LookSlot::Core, t)?,
        (None, None, None) if (c.tinted.is_some() || c.uniform.is_some()) && LookSlot::Core.texture(m).is_some() => {
            Operation::SetCore { material: id, core: m.core().cloned(), image: None }
        }
        _ => {
            return Err(Error::BadParams(
                "model.materials.edit: `core` takes one of `ready`, `color`, `texture`; `tinted` and `uniform` go with an image".into(),
            ));
        }
    };
    Ok(match op {
        Operation::SetCore { material, core: Some(core), image } if core.texture.is_some() => {
            let (tinted, uniform) = (c.tinted.unwrap_or(core.tinted), c.uniform.unwrap_or(core.uniform));
            Operation::SetCore { material, core: Some(Core { tinted, uniform, ..core }), image }
        }
        op => op,
    })
}

/// The operation giving `m` (`id`) the texture `t` in `slot`: a new image (`path` or `data`), else its
/// own with another size or rotation.
fn texture(e: &Editor, id: Id, m: &Material, slot: LookSlot, t: &TextureInput) -> Result<Operation, Error> {
    let bytes = match (&t.path, &t.data) {
        (Some(_), Some(_)) => return Err(Error::BadParams("model.materials.edit: `texture` takes `path` or `data`, not both".into())),
        (Some(path), None) => Some(read_image(path)?),
        (None, Some(data)) => Some(
            base64::Engine::decode(&base64::engine::general_purpose::STANDARD, data.trim())
                .map_err(|err| Error::BadParams(format!("model.materials.edit: `texture.data` is not base64: {err}")))?,
        ),
        (None, None) => None,
    };
    if let Some([w, h]) = t.size
        && !(w.is_finite() && h.is_finite() && w > 0.0 && h > 0.0)
    {
        return Err(Error::BadParams("model.materials.edit: `texture.size` must be positive".into()));
    }
    let rotation = |op: Operation| match (op, t.rotation_deg) {
        (Operation::SetTexture { material, texture: Some(tex), image, color }, Some(deg)) => {
            Operation::SetTexture { material, texture: Some(skraft_model::Texture { rotation: deg.to_radians(), ..tex }), image, color }
        }
        (Operation::SetCore { material, core: Some(Core { color, texture: Some(tex), tinted, uniform }), image }, Some(deg)) => {
            let texture = Some(skraft_model::Texture { rotation: deg.to_radians(), ..tex });
            Operation::SetCore { material, core: Some(Core { color, texture, tinted, uniform }), image }
        }
        (op, _) => op,
    };
    match bytes {
        Some(bytes) => {
            let image = Asset::new(bytes).ok_or_else(|| Error::Failed("not an image: a PNG or a JPEG".into()))?;
            if skraft_tools::texture::image_size(&image.bytes).is_none() {
                return Err(Error::Failed("not an image: a PNG or a JPEG".into()));
            }
            skraft_tools::texture::texture_op(e.document(), id, slot, image, t.size)
                .map(rotation)
                .ok_or_else(|| Error::Failed(format!("no material {}", id.0)))
        }
        None => {
            let Some(current) = slot.texture(m) else {
                return Err(Error::BadParams(
                    "model.materials.edit: the material has no texture yet: give its image (`path` or `data`)".into(),
                ));
            };
            let texture = skraft_model::Texture { size: t.size.unwrap_or(current.size), ..current.clone() };
            Ok(rotation(slot.set_texture(id, m, Some(texture), None, None)))
        }
    }
}

/// The bytes of the image at `path`, absolute (desktop).
#[cfg(not(target_arch = "wasm32"))]
fn read_image(path: &str) -> Result<Vec<u8>, Error> {
    if !std::path::Path::new(path).is_absolute() {
        return Err(Error::BadParams(format!("model.materials.edit: `texture.path` must be absolute: {path:?}")));
    }
    std::fs::read(path).map_err(|err| Error::Failed(format!("{path}: {err}")))
}

#[cfg(target_arch = "wasm32")]
fn read_image(_: &str) -> Result<Vec<u8>, Error> {
    Err(Error::BadParams("model.materials.edit: no files on the web: give the image as `texture.data`".into()))
}

fn material_choose(e: &mut Editor, p: &MaterialChooseParams) -> Outcome {
    if let Some(id) = p.material {
        material(e, id)?;
    }
    e.set_paint_material(p.material.map(Id));
    Ok(material_state(e, p.material.map(Id)))
}

fn material_delete(e: &mut Editor, p: &MaterialParams) -> Outcome {
    material(e, p.material)?;
    apply(e, Operation::DeleteMaterial { material: Id(p.material) })?;
    Ok(material_state(e, None))
}

fn material_purge(e: &mut Editor) -> Outcome {
    if !e.document().materials_unused() {
        return Err(Error::Failed("nothing to purge".into()));
    }
    apply(e, Operation::PurgeMaterials)?;
    Ok(material_state(e, None))
}

fn document(e: &Editor, p: &DocumentParams) -> Outcome {
    let text = e.document().to_json().map_err(|e| Error::Failed(e.to_string()))?;
    let mut v: Value = serde_json::from_str(&text).map_err(|e| Error::Failed(e.to_string()))?;
    if !p.brep {
        json::sum_up_breps(&mut v);
    }
    Ok(Answer::Json(json!({ "revision": e.history().revision(), "busy": e.busy(), "file": v })))
}

fn geometry(e: &Editor, p: &GeometryParams) -> Outcome {
    let doc = e.document();
    let filter: Option<Vec<Id>> = match (&p.ids, p.selection) {
        (_, true) => Some(e.selection().to_vec()),
        (Some(ids), false) => Some(ids.iter().map(|i| Id(*i)).collect()),
        (None, false) => None,
    };
    let placed: Vec<PlacedPart> = doc
        .placed_parts()
        .into_iter()
        .filter(|pp| filter.as_ref().is_none_or(|ids| pp.path.occurrences.iter().chain([&pp.path.entity]).any(|i| ids.contains(i))))
        .collect();
    let parts: Vec<Value> = placed.iter().skip(p.offset).take(p.limit()).map(|pp| part(e, pp, p)).collect();
    Ok(Answer::Json(json!({
        "revision": e.history().revision(),
        // The kernel is computing: what follows is the document before its result.
        "stale": e.busy(),
        "total": placed.len(),
        "offset": p.offset,
        "count": parts.len(),
        "parts": parts,
    })))
}

/// The box of `solid` in its own axes: the exact one the scene has from the kernel, else the
/// kernel's (engine), else its vertices'; and which.
fn local_bounds(e: &Editor, pp: &PlacedPart) -> Option<((DVec3, DVec3), &'static str)> {
    if let Some(b) = e.scene().bounds_of(&pp.shape) {
        return Some((b, "exact"));
    }
    #[cfg(any(test, feature = "engine"))]
    if let Ok(b) = pp.shape.bounds() {
        return Some((b, "exact"));
    }
    pp.shape.vertex_bounds().map(|b| (b, "vertices"))
}

fn part(e: &Editor, pp: &PlacedPart, p: &GeometryParams) -> Value {
    let doc = e.document();
    let occurrence = doc.resolve(&pp.path).ok();
    let component = doc.component(pp.part).ok();
    let part = doc.part(pp.part).ok();
    let mut out = json!({
        "path": json::path(&pp.path),
        "part": pp.part.0,
        "name": component.map(|c| c.name.as_str()),
        "occurrence_name": occurrence.map(|o| o.name.as_str()).filter(|n| !n.is_empty()),
        "hidden": pp.hidden_at.is_some(),
        "material": pp.material.map(|m| m.0),
        "finish": pp.finish.map(|m| m.0),
        "transform": json::affine(&pp.transform),
        "pieces": pp.shape.pieces(),
    });
    let (faces, edges, vertices) = pp.shape.topology_counts();
    out["topology"] = json!({ "faces": faces, "edges": edges, "vertices": vertices });
    if let Some(((lo, hi), source)) = local_bounds(e, pp) {
        let size = hi - lo;
        let world = skraft_kernel::placed_bounds(&pp.transform, lo, hi);
        out["bounds"] = json!({ "local": json::bounds((lo, hi)), "world": json::bounds(world), "source": source });
        out["size"] = v3(size);
        // Length, width, thickness: the part's box along its red, green and blue axes.
        out["dims"] = json!(size.to_array());
    }
    // Measured on this thread the first time, then kept with the solid (`Solid::volume`).
    if p.volume.unwrap_or(true) {
        out["volume"] = json!(volume(&pp.shape));
    }
    if let Some(part) = part {
        out["children"] = Value::Array(
            part.children
                .iter()
                .map(|b| {
                    let d = part.body_of(b);
                    let mut v = json!({
                        "id": b.id.0,
                        "body": b.body.0,
                        "name": (!d.name.is_empty()).then_some(d.name.as_str()),
                        "nature": format!("{:?}", d.nature()).to_lowercase(),
                        "sign": b.sign,
                        "placement": json::affine(&b.placement),
                        "profiled": d.profile.is_some(),
                        "failed": part.is_failed(b.id),
                        "linked": d.source == skraft_model::BodySource::Linked,
                    });
                    // A composition's children (opened by `model.context.open`); a node's operation, and why
                    // it is in error (docs/model/bodies.md#body-nodes).
                    if d.is_composition() {
                        v["children"] = json::ids(&d.children().iter().map(|c| c.id).collect::<Vec<_>>());
                    }
                    if let Some(op) = d.op() {
                        let mut node = match op {
                            skraft_model::kernel::names::NodeOp::Blend(o) => {
                                json!({ "blend": o.kind, "size": o.size, "edges": o.edges.len() })
                            }
                            skraft_model::kernel::names::NodeOp::Taper(o) => {
                                json!({ "taper": o.angle, "fixed": o.fixed.is_some(), "faces": o.faces.len() })
                            }
                        };
                        node["refused"] = json!(part.refusal_of(b.id));
                        v["node"] = node;
                    }
                    v
                })
                .collect(),
        );
    }
    if p.brep {
        out["brep"] = serde_json::to_value(&*pp.shape).unwrap_or(Value::Null);
    }
    if p.mesh {
        out["mesh"] = e.scene().part_at(&pp.path).map_or(Value::Null, |(_, m)| serde_json::to_value(&*m.mesh).unwrap_or(Value::Null));
    }
    out
}

#[cfg(any(test, feature = "engine"))]
fn volume(solid: &skraft_model::kernel::Solid) -> Option<f64> {
    solid.volume().ok()
}

#[cfg(not(any(test, feature = "engine")))]
fn volume(_: &skraft_model::kernel::Solid) -> Option<f64> {
    None
}

/// Every tool, with its page in the user guide (`guide/tools.txt`, its owner).
fn tool_list() -> Answer {
    let pages = skraft_guide_files::tool_pages();
    let tools: Vec<Value> = ToolKind::ALL
        .into_iter()
        .map(|k| {
            let command = format!("tool.{}", k.id());
            let page = pages.iter().find(|p| p.command == command).map(|p| p.page.clone());
            json!({ "id": k.id(), "name": k.label(), "page": page })
        })
        .collect();
    Answer::Json(json!({ "tools": tools }))
}

fn tool_state(e: &Editor, with_preview: bool) -> Answer {
    let preview = e.preview();
    let options: Vec<Value> = e
        .tool_options()
        .into_iter()
        .map(|o| {
            json!({
                "key": o.key,
                "label": o.label,
                "value": o.value,
                "enabled": o.enabled,
                "choices": o.choices.iter().map(|c| c.value).collect::<Vec<_>>(),
            })
        })
        .collect();
    Answer::Json(json!({
        "tool": e.tool_kind().id(),
        "status": e.status(),
        "busy": e.busy(),
        "revision": e.history().revision(),
        "copying": e.tool_copying(),
        // The tool's own cursor at its step (docs/ui/cursors.md); null: the system's.
        "cursor": e.tool_cursor().map(|c| format!("{c:?}")),
        "vcb": e.vcb().map(|(label, shown)| json!({ "label": label, "shown": shown })),
        "takes_typing": e.takes_typing(),
        "axis_lock": e.axis_lock(),
        "face_lock": e.face_lock().map(v3),
        "options": options,
        // The steps bar and the validation buttons (docs/ui/interface.md#steps-bar).
        "steps": e.tool_steps().map(|s| json!({ "count": s.count, "index": s.index, "text": s.text, "names": (0..s.count).map(|k| s.name(k)).collect::<Vec<_>>() })),
        "awaits_validation": e.tool_awaits_validation(),
        "selection": json::ids(e.selection()),
        "inference": preview.inference.as_ref().map(json::inference),
        "preview": with_preview.then(|| json::preview(&preview)),
    }))
}

// ---- tool.input ------------------------------------------------------------------------------

/// The pixel `p` lands on: its world point projected, or its pixel.
fn pixel(e: &Editor, p: &Pointer) -> Result<DVec2, Error> {
    let offset = p.offset_px.map_or(DVec2::ZERO, DVec2::from_array);
    Ok(offset
        + match (p.at, p.px) {
            (Some(at), None) => e
                .camera
                .project(DVec3::from_array(at), e.viewport_size())
                .ok_or_else(|| Error::Failed(format!("{at:?} is behind the camera"))),
            (None, Some(px)) => Ok(DVec2::from_array(px)),
            _ => Err(Error::BadParams("a pointer is `at` (a world point) or `px` (a pixel), one of them".into())),
        }?)
}

fn mods(toggle: bool, copy: bool) -> Modifiers {
    Modifiers { toggle, copy }
}

fn key(k: KeyName) -> Key {
    match k {
        KeyName::Escape => Key::Escape,
        KeyName::Delete => Key::Delete,
        KeyName::Enter => Key::Enter,
        KeyName::Left => Key::Left,
        KeyName::Right => Key::Right,
        KeyName::Up => Key::Up,
        KeyName::Down => Key::Down,
        KeyName::Copy => Key::Copy,
        KeyName::Shift => Key::Shift,
        KeyName::Alt => Key::Alt,
        KeyName::Tab => Key::Tab,
        KeyName::More => Key::More,
        KeyName::Fewer => Key::Fewer,
    }
}

/// The editor's inputs one input gives, the cursor's pixels resolved now (an input before may
/// have moved the camera… it does not, but the tool may have changed the scene).
fn expand(e: &Editor, input: &Input) -> Result<Vec<ToolInput>, Error> {
    Ok(match input {
        Input::Hover(p) => vec![ToolInput::Hover { px: pixel(e, p)? }],
        Input::Click(p) => {
            let px = pixel(e, p)?;
            vec![ToolInput::Hover { px }, ToolInput::Click { px, mods: mods(p.toggle, p.copy) }]
        }
        Input::DoubleClick(p) => {
            let px = pixel(e, p)?;
            vec![ToolInput::Hover { px }, ToolInput::DoubleClick { px, mods: mods(p.toggle, p.copy) }]
        }
        Input::Drag(d) => {
            let (from, to) = (pixel(e, &d.from)?, pixel(e, &d.to)?);
            let steps = d.steps.unwrap_or(8).clamp(1, 1000);
            let mut out = vec![ToolInput::Hover { px: from }, ToolInput::DragStart { px: from, mods: mods(d.from.toggle, d.from.copy) }];
            out.extend((1..=steps).map(|k| ToolInput::Drag { px: from.lerp(to, k as f64 / steps as f64) }));
            out.push(ToolInput::DragEnd { px: to, mods: mods(d.to.toggle, d.to.copy) });
            out
        }
        Input::Key(k) => vec![ToolInput::Key { key: key(k.name), mods: mods(k.toggle, k.copy) }],
        Input::Vcb(text) => vec![ToolInput::Vcb(text.clone())],
        Input::Tool(_) | Input::Option(_) | Input::Shift(_) => Vec::new(),
    })
}

/// The world points `input` gives (`at`), with their pixels: inferred there, they are taken
/// exactly, not as the pixel's round trip or a snap near them gives them back, unless they
/// snap (docs/control-protocol.md). Not one moved by `offset_px`: it means a pixel.
fn pilot_points(e: &Editor, input: &Input) -> Vec<PilotPoint> {
    let pointers: Vec<&Pointer> = match input {
        Input::Hover(p) | Input::Click(p) | Input::DoubleClick(p) => vec![p],
        Input::Drag(d) => vec![&d.from, &d.to],
        _ => Vec::new(),
    };
    let meant = pointers.into_iter().filter(|p| p.offset_px.is_none_or(|o| o == [0.0, 0.0]));
    meant.filter_map(|p| Some(PilotPoint { px: pixel(e, p).ok()?, at: DVec3::from_array(p.at?), snap: p.snap })).collect()
}

/// An option of the active tool set, as its bar does: refused when the tool has no such
/// option, or the value is not one of its kind (a choice not among its choices).
fn set_option(e: &mut Editor, o: &OptionInput) -> Result<(), Error> {
    let options = e.tool_options();
    let Some(option) = options.iter().find(|x| x.key == o.key) else {
        let keys: Vec<&str> = options.iter().map(|x| x.key).collect();
        return Err(Error::BadParams(format!("the tool has no option {:?} (its options: {keys:?})", o.key)));
    };
    let value = match (&o.value, &option.value) {
        (OptionSetting::Choice(c), OptionValue::Choice(_)) => {
            if !option.choices.iter().any(|x| x.value == c) {
                let choices: Vec<&str> = option.choices.iter().map(|x| x.value).collect();
                return Err(Error::BadParams(format!("{:?} is not a choice of {:?} (its choices: {choices:?})", c, o.key)));
            }
            OptionValue::Choice(c.clone())
        }
        (OptionSetting::Toggle(b), OptionValue::Toggle(_)) => OptionValue::Toggle(*b),
        (OptionSetting::Length(l), OptionValue::Length(_)) if l.is_finite() => OptionValue::Length(*l),
        (OptionSetting::Angle(a), OptionValue::Angle(_)) if a.is_finite() => OptionValue::Angle(*a),
        (OptionSetting::Count(n), OptionValue::Count(_)) => OptionValue::Count(*n),
        _ => return Err(Error::BadParams(format!("{:?} takes a value like {}", o.key, json!(option.value)))),
    };
    if let Some(why) = e.tool_option_refused(&o.key, &value) {
        return Err(Error::BadParams(format!("{:?}: {why}", o.key)));
    }
    e.set_tool_option(&o.key, value);
    Ok(())
}

/// How long a `tool.input` call waits in all for the kernel between its inputs: an
/// `app.wait`'s longest.
pub const TOOL_INPUT_WAIT: std::time::Duration = std::time::Duration::from_secs(120);

/// A `tool.input` call under way: each input is given once the editor is idle — what the one
/// before it made computed, meshed, previewed —, as a user waits to see it before going on.
/// **Why:** in the window the kernel computes in the background; a click given while it did
/// was lost, unsaid (a table's four legs in one call made none; 2026-12-19).
pub struct ToolInputRun {
    params: ToolInputParams,
    /// The next input to give.
    next: usize,
    /// What the inputs given answered.
    done: Vec<Value>,
}

/// Where a [`ToolInputRun`] stands after a step.
pub enum Step {
    /// Answered: every input given, or one refused.
    Done(Outcome),
    /// Waiting for the editor to be idle before its next input ([`idle`]).
    Waiting(ToolInputRun),
}

impl ToolInputRun {
    pub fn new(params: ToolInputParams) -> Self {
        ToolInputRun { params, next: 0, done: Vec::new() }
    }

    /// Gives the inputs in turn while the editor is idle: answered at the last, or waiting.
    pub fn step(mut self, e: &mut Editor) -> Step {
        while self.next < self.params.inputs.len() {
            e.poll();
            if !idle(e) {
                return Step::Waiting(self);
            }
            if let Err(err) = self.give(e) {
                return Step::Done(Err(err));
            }
        }
        Step::Done(self.answer(e))
    }

    /// Gives the inputs left whatever the editor is doing: a session without a window, whose
    /// kernel runs inline, has nothing to wait for.
    pub fn go_on(mut self, e: &mut Editor) -> Outcome {
        while self.next < self.params.inputs.len() {
            e.poll();
            self.give(e)?;
        }
        self.answer(e)
    }

    /// The input waited for, said when the wait ran out.
    pub fn timed_out(&self) -> Error {
        Error::Failed(format!(
            "input {}: the kernel is still computing after {} s; the inputs from this one on were not given",
            self.next,
            TOOL_INPUT_WAIT.as_secs()
        ))
    }

    fn give(&mut self, e: &mut Editor) -> Result<(), Error> {
        let i = self.next;
        let mut done = tool_input_one(e, &self.params.inputs[i]).map_err(|err| Error::Failed(format!("input {i}: {}", err.message())))?;
        // A status said once per call: a call drawing four legs says each step once, not four
        // times (the answer's own `status` is the last).
        if let Some(status) = done.get("status").cloned()
            && self.done.iter().any(|d| d.get("status") == Some(&status))
            && let Some(o) = done.as_object_mut()
        {
            o.remove("status");
        }
        self.done.push(done);
        self.next += 1;
        Ok(())
    }

    fn answer(self, e: &Editor) -> Outcome {
        let mut v = match tool_state(e, false) {
            Answer::Json(v) => v,
            Answer::Png(_) => unreachable!(),
        };
        v["inputs"] = Value::Array(self.done);
        Ok(Answer::Json(v))
    }
}

/// Gives one input of a `tool.input` call; answers what it says of it.
fn tool_input_one(e: &mut Editor, input: &Input) -> Result<Value, Error> {
    match input {
        Input::Tool(id) => {
            let kind = ToolKind::from_id(id).ok_or_else(|| Error::BadParams(format!("no tool {id:?}")))?;
            e.set_tool(kind);
            Ok(json!({ "tool": id }))
        }
        Input::Shift(down) => {
            e.hold_shift(*down);
            Ok(json!({ "shift": down, "status": e.status() }))
        }
        Input::Option(o) => {
            set_option(e, o)?;
            Ok(json!({ "option": o.key, "status": e.status() }))
        }
        _ => {
            let inputs = expand(e, input)?;
            e.set_pilot_points(pilot_points(e, input));
            let px = inputs.iter().find_map(|t| match t {
                ToolInput::Hover { px } => Some(json::v2(*px)),
                _ => None,
            });
            for t in inputs {
                e.input(t);
            }
            if matches!(input, Input::Hover(_)) {
                e.rest();
            }
            Ok(match px {
                Some(px) => json!({ "px": px, "status": e.status() }),
                None => json!({ "status": e.status() }),
            })
        }
    }
}

// ---- view.* ------------------------------------------------------------------------------------

fn camera(e: &mut Editor, p: &CameraParams) -> Outcome {
    if let Some(perspective) = p.perspective {
        e.set_parallel(!perspective);
    }
    if let Some(v) = p.view {
        e.standard_view(match v {
            ViewName::Top => StandardView::Top,
            ViewName::Front => StandardView::Front,
            ViewName::Right => StandardView::Right,
            ViewName::Back => StandardView::Back,
            ViewName::Left => StandardView::Left,
            ViewName::Iso => StandardView::Iso,
        });
    }
    match (p.eye, p.target) {
        (Some(eye), Some(target)) => {
            if !e.camera.look_at(DVec3::from_array(eye), DVec3::from_array(target)) {
                return Err(Error::BadParams("`eye` and `target` are the same point".into()));
            }
        }
        (None, None) => {}
        _ => return Err(Error::BadParams("`eye` and `target` go together".into())),
    }
    match (&mut e.camera.projection, p.fov_deg, p.height) {
        (Projection::Perspective { fov_y }, Some(fov), _) if fov > 0.0 && fov < 180.0 => *fov_y = fov.to_radians(),
        (Projection::Parallel { height }, _, Some(h)) if h > 0.0 => *height = h,
        (_, None, None) => {}
        _ => return Err(Error::BadParams("`fov_deg` (0..180) goes with a perspective, `height` (> 0) with a parallel view".into())),
    }
    if p.fit {
        e.zoom_extents();
    }
    Ok(Answer::Json(camera_json(e)))
}

fn camera_json(e: &Editor) -> Value {
    let c = &e.camera;
    let size = e.viewport_size();
    let frame: DMat3 = c.frame;
    json!({
        "eye": v3(c.eye),
        "target": v3(c.eye + c.forward() * c.focus),
        "forward": v3(c.forward()),
        "up": v3(c.up()),
        "right": v3(c.right()),
        "focus": c.focus,
        "yaw_deg": c.yaw.to_degrees(),
        "pitch_deg": c.pitch.to_degrees(),
        "roll_deg": c.roll.to_degrees(),
        "frame": { "x_axis": v3(frame.x_axis), "y_axis": v3(frame.y_axis), "z_axis": v3(frame.z_axis) },
        "projection": match c.projection {
            Projection::Perspective { fov_y } => json!({ "perspective": true, "fov_deg": fov_y.to_degrees() }),
            Projection::Parallel { height } => json!({ "perspective": false, "height": height }),
        },
        "viewport": json::v2(size),
        "free_area": e.free_area().map(|(lo, hi)| json!({ "min": json::v2(lo), "max": json::v2(hi) })),
    })
}

fn project(e: &Editor, p: &ProjectParams) -> Answer {
    let size = e.viewport_size();
    let points: Vec<Value> = p
        .points
        .iter()
        .map(|q| match e.camera.project(DVec3::from_array(*q), size) {
            Some(px) => json!({ "px": json::v2(px), "in_view": px.x >= 0.0 && px.y >= 0.0 && px.x <= size.x && px.y <= size.y }),
            None => json!({ "px": null, "in_view": false }),
        })
        .collect();
    Answer::Json(json!({ "viewport": json::v2(size), "points": points }))
}

fn pick(e: &Editor, p: &PickParams) -> Answer {
    let size = e.viewport_size();
    let pixels = p.px.iter().map(|q| Some(DVec2::from_array(*q))).chain(p.at.iter().map(|q| e.camera.project(DVec3::from_array(*q), size)));
    let doc = e.document();
    let hits: Vec<Value> = pixels
        .map(|px| {
            let Some(px) = px else { return json!({ "px": null, "hit": null }) };
            let ray = e.camera.ray(px, size);
            let hit = e.scene().pick(&ray, |_| true).map(|h| {
                let part = doc.resolve_part(&h.path).ok();
                json!({
                    "path": json::path(&h.path),
                    "part": part.map(|(id, _, _)| id.0),
                    "name": part.and_then(|(id, _, _)| doc.component(id).ok()).map(|c| c.name.as_str()),
                    "face": h.face,
                    "point": v3(h.point),
                    "normal": v3(h.normal),
                    "distance": h.t,
                })
            });
            json!({ "px": json::v2(px), "hit": hit })
        })
        .collect();
    Answer::Json(json!({ "hits": hits }))
}

// ---- journal.* ---------------------------------------------------------------------------------

fn log(e: &Editor, p: &LogParams) -> Answer {
    let j = e.journal();
    let all: Vec<_> = j.since(p.since.unwrap_or(0)).collect();
    let limit = p.limit.unwrap_or(crate::params::LOG_DEFAULT_LIMIT);
    let entries: Vec<Value> = all[all.len().saturating_sub(limit)..].iter().map(|en| json::entry(en)).collect();
    Answer::Json(json!({
        "entries": entries,
        "left_out": all.len().saturating_sub(limit),
        // The `since` that gives what comes after these.
        "last": j.next_seq() - 1,
    }))
}

fn failures(e: &Editor, p: &FailuresParams) -> Outcome {
    let j = e.journal();
    match p.seq {
        Some(seq) => j
            .failures()
            .find(|f| f.seq == seq)
            .map(|f| Answer::Json(json::failure(f, true)))
            .ok_or_else(|| Error::Failed(format!("no failure {seq} (kept: the last {})", skraft_tools::journal::FAILURES_LEN))),
        None => Ok(Answer::Json(json!({ "failures": j.failures().map(|f| json::failure(f, false)).collect::<Vec<_>>() }))),
    }
}

fn record(e: &mut Editor, p: &RecordParams) -> Outcome {
    match p.action {
        RecordAction::Status => {
            let r = e.journal().recording();
            Ok(Answer::Json(json!({ "recording": r.is_some(), "steps": r.map(|r| r.steps.len()) })))
        }
        RecordAction::Start => {
            e.record(true);
            Ok(Answer::Json(json!({ "recording": true, "revision": e.history().revision() })))
        }
        RecordAction::Stop => {
            let name = p.name.clone().unwrap_or_else(|| "recorded".into());
            if !crate::record::valid_name(&name) {
                return Err(Error::BadParams(format!("{name:?}: a test's name is a Rust identifier in lower case")));
            }
            let r = e.record(false).ok_or_else(|| Error::Failed("no recording under way (`\"action\": \"start\"` first)".into()))?;
            let reached = crate::record::Reached { revision: e.history().revision(), parts: e.document().placed_parts().len() };
            Ok(Answer::Json(json!({
                "steps": r.steps.len(),
                "test_file": format!("crates/tools/tests/{name}.rs"),
                "test": crate::record::test_file(&r, &name, &reached),
                "document_file": format!("crates/tools/tests/{name}.skraft"),
                "document": r.document,
            })))
        }
    }
}

#[cfg(test)]
mod tests {
    use glam::{DVec2, DVec3};
    use skraft_model::Document;
    use skraft_tools::{StandardView, ToolInput, ToolKind};

    use super::*;

    fn editor() -> Editor {
        let mut e = Editor::new(Document::new(), Box::new(skraft_kernel::Inline::default()));
        e.set_viewport_size(DVec2::new(1000.0, 1000.0));
        e.set_parallel(true);
        e.camera.set_standard_view(
            StandardView::Top,
            glam::DMat3::IDENTITY,
            Some((DVec3::splat(-1000.0), DVec3::splat(1000.0))),
            skraft_tools::ViewArea::full(e.viewport_size()),
        );
        e
    }

    fn click(e: &mut Editor, p: DVec3) {
        let at = e.camera.project(p, e.viewport_size()).unwrap();
        e.input(ToolInput::Hover { px: at });
        e.input(ToolInput::Click { px: at, mods: Default::default() });
    }

    fn json_of(e: &mut Editor, method: &str, params: Value) -> Value {
        match call(e, &Call::new(method, params)).expect("an editor method") {
            Ok(Answer::Json(v)) => v,
            other => panic!("{other:?}"),
        }
    }

    /// A box of 600 × 400 × 18 drawn with the tool.
    fn draw_box(e: &mut Editor) {
        e.set_tool(ToolKind::Cuboid);
        click(e, DVec3::ZERO);
        click(e, DVec3::new(600.0, 400.0, 0.0));
        e.input(ToolInput::Vcb("18".into()));
        e.set_tool(ToolKind::Select);
    }

    fn refused(e: &mut Editor, method: &str, params: Value) -> String {
        match call(e, &Call::new(method, params)).expect("an editor method") {
            Err(err) => err.message().to_string(),
            other => panic!("{method} not refused: {other:?}"),
        }
    }

    #[test]
    fn context_opens_selects_signs_and_closes() {
        let mut e = editor();
        draw_box(&mut e);
        e.poll();
        let part = json_of(&mut e, "model.geometry", json!({}))["parts"][0].clone();
        let occ = part["path"]["entity"].as_u64().unwrap();
        let body = part["children"][0]["id"].as_u64().unwrap();
        assert_eq!(part["children"][0]["nature"], json!("extrusion"));
        // The part opened by its occurrence; an id that is not there refused.
        let s = json_of(&mut e, "model.context.open", json!({ "ids": [occ] }));
        assert_eq!((s["open_part"].clone(), s["open_composition"].clone()), (json!(occ), json!([])));
        assert!(refused(&mut e, "model.context.open", json!({ "ids": [987654] })).contains("ids 0"));
        // Its body selected; the occurrence is not selectable in it.
        assert_eq!(json_of(&mut e, "model.context.select", json!({ "ids": [body] }))["selection"], json!([body]));
        assert!(refused(&mut e, "model.context.select", json!({ "ids": [occ] })).contains("not selectable"));
        assert_eq!(e.selection(), &[Id(body)], "a refusal changes nothing");
        // An option of the tool's bar; a choice it has not, an option it has not, refused.
        let v = json_of(
            &mut e,
            "tool.input",
            json!({ "inputs": [{ "tool": "cylinder" }, { "option": { "key": "measure", "value": { "choice": "radius" } } }] }),
        );
        let measure = v["options"].as_array().unwrap().iter().find(|o| o["key"] == "measure").unwrap().clone();
        assert_eq!(measure["value"], json!({ "choice": "radius" }));
        let bad = |e: &mut Editor, option: Value| refused(e, "tool.input", json!({ "inputs": [{ "option": option }] }));
        assert!(bad(&mut e, json!({ "key": "measure", "value": { "choice": "side" } })).contains("not a choice"));
        assert!(bad(&mut e, json!({ "key": "measure", "value": { "toggle": true } })).contains("takes a value like"));
        assert!(bad(&mut e, json!({ "key": "colour", "value": { "toggle": true } })).contains("no option"));
        // Closed: back to the model, nothing selected.
        e.set_tool(ToolKind::Select);
        let s = json_of(&mut e, "model.context.close", json!({}));
        assert_eq!((s["open_part"].clone(), s["selection"].clone()), (Value::Null, json!([])));
    }

    #[test]
    fn geometry_shows_a_body_node_and_context_opens_it() {
        let mut e = editor();
        draw_box(&mut e);
        e.poll();
        // The box's edge along y = 0, at its top, rounded 5.
        e.set_tool(ToolKind::Round);
        click(&mut e, DVec3::new(300.0, 0.0, 18.0));
        e.input(ToolInput::Vcb("5".into()));
        e.input(ToolInput::Key { key: Key::Enter, mods: Default::default() });
        e.poll();
        e.set_tool(ToolKind::Select);
        let part = json_of(&mut e, "model.geometry", json!({}))["parts"][0].clone();
        let node = &part["children"][0];
        assert_eq!(node["nature"], json!("round"), "{node}");
        assert_eq!(node["name"], json!("Arrondi#1"));
        assert_eq!(node["node"], json!({ "blend": "round", "size": 5.0, "edges": 1, "refused": null }));
        assert_eq!(node["children"].as_array().map(Vec::len), Some(1));
        // Opened down to the node in one call.
        let (occ, id) = (part["path"]["entity"].as_u64().unwrap(), node["id"].as_u64().unwrap());
        let s = json_of(&mut e, "model.context.open", json!({ "ids": [occ, id] }));
        assert_eq!(s["open_composition"], json!([id]));
        let s = json_of(&mut e, "model.context.close", json!({ "all": true }));
        assert_eq!((s["open_part"].clone(), s["open_composition"].clone(), s["context"].clone()), (Value::Null, json!([]), json!([])));
    }

    #[test]
    fn geometry_gives_sizes_bounds_and_volume() {
        let mut e = editor();
        assert_eq!(json_of(&mut e, "model.geometry", Value::Null)["total"], 0);
        draw_box(&mut e);
        let g = json_of(&mut e, "model.geometry", Value::Null);
        assert_eq!(g["total"], 1, "{g}");
        let part = &g["parts"][0];
        let dims: Vec<f64> = serde_json::from_value(part["dims"].clone()).unwrap();
        // Clicked at world points: exactly there (the projection is f64, the inverse of the ray).
        assert!((dims[0] - 600.0).abs() < 1e-9 && (dims[1] - 400.0).abs() < 1e-9 && (dims[2] - 18.0).abs() < 1e-9, "{part}");
        let volume = part["volume"].as_f64().unwrap();
        assert!((volume - 600.0 * 400.0 * 18.0).abs() < 1.0, "{volume}");
        assert_eq!(part["pieces"], 1);
        assert_eq!(part["topology"]["faces"], 6);
        assert_eq!(part["children"][0]["sign"], "positive");
        assert!(part.get("brep").is_none() && part.get("mesh").is_none());
        // Filtered: by an id that places nothing, nothing.
        assert_eq!(json_of(&mut e, "model.geometry", json!({ "ids": [999_999] }))["total"], 0);
        // Its B-rep on demand, without the volume.
        let g = json_of(&mut e, "model.geometry", json!({ "brep": true, "volume": false }));
        assert_eq!(g["parts"][0]["brep"]["faces"].as_array().unwrap().len(), 6);
        assert!(g["parts"][0].get("volume").is_none());
    }

    #[test]
    fn the_document_sums_up_its_solids_unless_asked() {
        let mut e = editor();
        draw_box(&mut e);
        let d = json_of(&mut e, "model.document", Value::Null);
        let text = d["file"].to_string();
        assert!(text.contains("\"brep\":{\"edges\":12,\"faces\":6,\"vertices\":8}"), "{text}");
        let full = json_of(&mut e, "model.document", json!({ "brep": true }))["file"].to_string();
        assert!(full.len() > text.len());
        assert!(!full.contains("\"brep\":{"));
    }

    #[test]
    fn tool_state_shows_the_tool_at_work() {
        let mut e = editor();
        e.set_tool(ToolKind::Cuboid);
        click(&mut e, DVec3::ZERO);
        let at = e.camera.project(DVec3::new(300.0, 200.0, 0.0), e.viewport_size()).unwrap();
        e.input(ToolInput::Hover { px: at });
        assert!(json_of(&mut e, "tool.state", Value::Null)["preview"].is_null(), "not asked for");
        let s = json_of(&mut e, "tool.state", json!({ "preview": true }));
        assert_eq!(s["tool"], "cuboid", "{s}");
        assert!(s["vcb"].is_object(), "{s}");
        // The rectangle being drawn, its sides written.
        let drawing = &s["preview"]["drawing"];
        let labels: Vec<&str> = drawing["lengths"].as_array().unwrap().iter().map(|l| l["text"].as_str().unwrap()).collect();
        assert_eq!(labels, ["300", "200"], "{s}");
        assert_eq!(drawing["lines"].as_array().unwrap().len(), 4, "{s}");
        assert!(s["preview"].as_object().is_some_and(|p| !p.is_empty()), "{s}");
    }

    #[test]
    fn other_methods_are_not_the_editors() {
        let mut e = editor();
        assert!(call(&mut e, &Call::new("app.state", Value::Null)).is_none());
        let bad = call(&mut e, &Call::new("tool.state", json!({ "x": 1 }))).unwrap();
        assert!(matches!(bad, Err(Error::BadParams(_))));
        assert!(idle(&e));
    }
    #[test]
    fn a_box_drawn_by_inputs_alone_then_picked() {
        let mut e = editor();
        let r = json_of(
            &mut e,
            "tool.input",
            json!({ "inputs": [
                { "tool": "cuboid" },
                { "click": { "at": [0, 0, 0] } },
                { "click": { "at": [600, 400, 0] } },
                { "vcb": "18" },
                { "tool": "select" },
            ] }),
        );
        assert_eq!(r["tool"], "select", "{r}");
        assert_eq!(r["inputs"].as_array().unwrap().len(), 5);
        assert_eq!(r["revision"], 1, "{r}");
        let g = json_of(&mut e, "model.geometry", json!({ "volume": false }));
        assert_eq!(g["total"], 1, "{g}");
        // Seen from above: the box's top face, 18 above the ground, facing up (the pixels first,
        // then the points).
        let p = json_of(&mut e, "view.pick", json!({ "at": [[300, 200, 18]], "px": [[1, 1]] }));
        let hit = &p["hits"][1]["hit"];
        let point: Vec<f64> = serde_json::from_value(hit["point"].clone()).unwrap();
        assert!((point[0] - 300.0).abs() < 1e-9 && (point[1] - 200.0).abs() < 1e-9 && (point[2] - 18.0).abs() < 1e-9, "{p}");
        assert!((hit["normal"][2].as_f64().unwrap() - 1.0).abs() < 1e-6, "{p}");
        assert_eq!(hit["path"], g["parts"][0]["path"]);
        // The corner pixel sees nothing.
        assert!(p["hits"][0]["hit"].is_null(), "{p}");
        // In perspective, a point behind the eye is no pixel: the input says which one.
        json_of(&mut e, "view.camera", json!({ "perspective": true, "eye": [0, -1000, 1000], "target": [0, 0, 0] }));
        let behind = call(&mut e, &Call::new("tool.input", json!({ "inputs": [{ "hover": { "at": [0, -2000, 2000] } }] }))).unwrap();
        assert!(matches!(&behind, Err(Error::Failed(m)) if m.starts_with("input 0")), "{behind:?}");
        let both = call(&mut e, &Call::new("tool.input", json!({ "inputs": [{ "hover": { "at": [0, 0, 0], "px": [1, 1] } }] }))).unwrap();
        assert!(both.is_err());
        let tool = call(&mut e, &Call::new("tool.input", json!({ "inputs": [{ "tool": "hammer" }] }))).unwrap();
        assert!(tool.is_err());
    }

    /// The world bounds of the first part, `[min, max]`.
    fn first_bounds(e: &mut Editor) -> [[f64; 3]; 2] {
        let g = json_of(e, "model.geometry", json!({ "volume": false }));
        let w = &g["parts"][0]["bounds"]["world"];
        serde_json::from_value(json!([w["min"], w["max"]])).unwrap_or_else(|_| panic!("{g}"))
    }

    fn near(a: [[f64; 3]; 2], b: [[f64; 3]; 2]) -> bool {
        a.iter().flatten().zip(b.iter().flatten()).all(|(x, y)| (x - y).abs() < 1e-9)
    }

    #[test]
    fn world_points_are_taken_exactly_unless_they_snap() {
        // Far away: 50 mm from an axis is a few pixels, which the axis would snap.
        let mut e = editor();
        let far = json!({ "perspective": true, "eye": [6000, -6000, 5000], "target": [0, 0, 0] });
        json_of(&mut e, "view.camera", far.clone());
        // Snapping, the corner goes onto the axis.
        let s =
            json_of(&mut e, "tool.input", json!({ "inputs": [{ "tool": "cuboid" }, { "hover": { "at": [50, 50, 0], "snap": true } }] }));
        assert_ne!(s["inference"]["point"], json!([50.0, 50.0, 0.0]), "{s}");
        // Not snapping, a leg near the origin, exactly where it was meant.
        json_of(
            &mut e,
            "tool.input",
            json!({ "inputs": [{ "click": { "at": [50, 50, 0] } }, { "click": { "at": [110, 110, 0] } }, { "vcb": "720" }] }),
        );
        assert!(near(first_bounds(&mut e), [[50.0, 50.0, 0.0], [110.0, 110.0, 720.0]]), "{:?}", first_bounds(&mut e));
        // A point in empty space stays there: a seat drawn in the air, not on the ground.
        let mut e = editor();
        json_of(&mut e, "view.camera", far);
        json_of(
            &mut e,
            "tool.input",
            json!({ "inputs": [{ "tool": "cylinder" }, { "click": { "at": [3000, 0, 420] } }, { "vcb": "175;30" }] }),
        );
        assert!(near(first_bounds(&mut e), [[2825.0, -175.0, 420.0], [3175.0, 175.0, 450.0]]), "{:?}", first_bounds(&mut e));
    }

    /// The part drawn by `tool` clicking `points`, then `typed`, in a new document seen as one
    /// opens in the window (5.5 mm per pixel): its volume.
    fn drawn_volume(tool: &str, before: Value, points: &[[f64; 3]], typed: &str) -> f64 {
        let mut e = editor();
        e.set_viewport_size(DVec2::new(1280.0, 800.0));
        json_of(&mut e, "view.camera", json!({ "perspective": true, "eye": [3325.5, -3325.5, 3325.5], "target": [0, 0, 0] }));
        let mut inputs = vec![json!({ "tool": tool })];
        inputs.extend(before.as_array().unwrap().iter().cloned());
        inputs.extend(points.iter().map(|p| json!({ "click": { "at": p } })));
        if tool == "prism" {
            inputs.push(json!({ "hover": { "at": [200, 0, 0] } }));
        }
        inputs.push(json!({ "vcb": typed }));
        json_of(&mut e, "tool.input", json!({ "inputs": inputs }));
        let g = json_of(&mut e, "model.geometry", Value::Null);
        assert_eq!(g["total"], 1, "{tool} {points:?}: {g}");
        g["parts"][0]["volume"].as_f64().unwrap()
    }

    /// Issue #66: the shape tools' own snaps, in pixels, took a pilot's points seen from afar.
    #[test]
    fn world_points_are_not_taken_by_the_shape_tools_snaps() {
        let right = json!([{ "key": { "name": "right" } }]);
        let prism = |outline: &[[f64; 2]]| {
            // Closed by a click on its first corner.
            let points: Vec<[f64; 3]> = outline.iter().chain(&outline[..1]).map(|p| [0.0, p[0], p[1]]).collect();
            drawn_volume("prism", right.clone(), &points, "200")
        };
        let same = |v: f64, expected: f64| assert!((v - expected).abs() < 1e-6 * expected, "{v}, not {expected}");
        // The last corner 7 px from the one before the first: it closed the outline there.
        same(prism(&[[0.0, 0.0], [0.0, 40.0], [200.0, 40.0], [200.0, 0.0]]), 200.0 * 40.0 * 200.0);
        // Sides a few pixels long.
        same(
            prism(&[[0.0, 0.0], [0.0, 100.0], [300.0, 100.0], [300.0, 60.0], [60.0, 60.0], [60.0, 0.0]]),
            (300.0 * 40.0 + 60.0 * 60.0) * 200.0,
        );
        // The last corner near the foot of the first one: it slid onto it.
        same(prism(&[[0.0, 0.0], [0.0, 300.0], [600.0, 300.0], [570.0, 0.0]]), 585.0 * 300.0 * 200.0);
        // A corner near the middle of a side placed, its grip: taken instead.
        same(
            prism(&[[0.0, 0.0], [0.0, 300.0], [300.0, 300.0], [300.0, 0.0], [160.0, 0.0], [160.0, 280.0], [140.0, 280.0], [140.0, 0.0]]),
            (300.0 * 300.0 - 20.0 * 280.0) * 200.0,
        );
        // Nearly square: made square.
        same(drawn_volume("cuboid", json!([]), &[[0.0; 3], [400.0, 430.0, 0.0]], "200"), 400.0 * 430.0 * 200.0);
        // The rim near an axis through the centre: brought onto it, the radius shorter.
        let radius = json!([{ "option": { "key": "measure", "value": { "choice": "radius" } } }]);
        same(
            drawn_volume("cylinder", radius, &[[0.0; 3], [400.0, 30.0, 0.0]], "200"),
            std::f64::consts::PI * (400.0 * 400.0 + 30.0 * 30.0) * 200.0,
        );
    }

    #[test]
    fn a_call_s_inputs_wait_for_the_kernel_between_them() {
        // A kernel that answers when the test says, as the window's computes in the background.
        let kernel = skraft_kernel::Held::default();
        let mut e = Editor::new(Document::new(), Box::new(kernel.clone()));
        e.set_viewport_size(DVec2::new(1000.0, 1000.0));
        let legs = |x: f64| json!([{ "click": { "at": [x, 0, 0] } }, { "click": { "at": [x + 60.0, 60, 0] } }, { "vcb": "720" }]);
        let mut inputs = vec![json!({ "tool": "cuboid" })];
        for x in [0.0, 200.0] {
            inputs.extend(legs(x).as_array().unwrap().iter().cloned());
        }
        let params: ToolInputParams = serde_json::from_value(json!({ "inputs": inputs })).unwrap();
        // The first leg given, the call waits at the second's first click: the first computes.
        let Step::Waiting(run) = ToolInputRun::new(params).step(&mut e) else { panic!("did not wait") };
        assert_eq!(run.next, 4);
        kernel.settle(|| e.poll());
        let Step::Done(Ok(Answer::Json(v))) = run.step(&mut e) else { panic!("not done") };
        assert_eq!(v["inputs"].as_array().unwrap().len(), 7, "{v}");
        kernel.settle(|| e.poll());
        assert_eq!(json_of(&mut e, "model.geometry", json!({ "volume": false }))["total"], 2, "both legs made");
    }

    #[test]
    fn every_tool_is_listed_with_its_guide_page() {
        let mut e = editor();
        let v = json_of(&mut e, "tool.list", json!({}));
        let tools = v["tools"].as_array().unwrap();
        assert_eq!(tools.len(), ToolKind::ALL.len());
        let cuboid = tools.iter().find(|t| t["id"] == "cuboid").unwrap();
        assert_eq!(cuboid["page"], "cuboid", "{v}");
        assert_eq!(tools.iter().find(|t| t["id"] == "copy_line").unwrap()["page"], "copy-line");
        // Only the tools that no command starts lack a page of their own.
        let without: Vec<&str> = tools.iter().filter(|t| t["page"].is_null()).map(|t| t["id"].as_str().unwrap()).collect();
        assert_eq!(without, ["profile", "imprint"], "{v}");
    }

    #[test]
    fn the_camera_is_read_set_and_projects() {
        let mut e = editor();
        let c = json_of(&mut e, "view.camera", Value::Null);
        assert_eq!(c["projection"]["perspective"], false, "{c}");
        assert_eq!(c["viewport"], json!([1000.0, 1000.0]));
        // Set by its eye and target, in perspective.
        let c =
            json_of(&mut e, "view.camera", json!({ "perspective": true, "eye": [2000, -2000, 1000], "target": [0, 0, 0], "fov_deg": 40 }));
        let target: Vec<f64> = serde_json::from_value(c["target"].clone()).unwrap();
        assert!(target.iter().all(|t| t.abs() < 1e-6), "{c}");
        assert!((c["projection"]["fov_deg"].as_f64().unwrap() - 40.0).abs() < 1e-9, "{c}");
        // What it looks at is in the middle of the view.
        let p = json_of(&mut e, "view.project", json!({ "points": [[0, 0, 0], [-2.0e4, 2.0e4, -1.0e4]] }));
        let px: Vec<f64> = serde_json::from_value(p["points"][0]["px"].clone()).unwrap();
        assert!((px[0] - 500.0).abs() < 1e-6 && (px[1] - 500.0).abs() < 1e-6, "{p}");
        assert_eq!(p["points"][0]["in_view"], true);
        // A standard view, framed.
        let c = json_of(&mut e, "view.camera", json!({ "view": "front", "fit": true }));
        assert!(c["pitch_deg"].as_f64().unwrap().abs() < 1e-9, "{c}");
        // Refused: a height for a perspective, an eye alone.
        assert!(call(&mut e, &Call::new("view.camera", json!({ "height": 100 }))).unwrap().is_err());
        assert!(call(&mut e, &Call::new("view.camera", json!({ "eye": [0, 0, 1] }))).unwrap().is_err());
    }

    #[test]
    fn every_tool_is_found_by_its_id() {
        for k in ToolKind::ALL {
            assert_eq!(ToolKind::from_id(k.id()), Some(k));
        }
    }
    #[test]
    fn the_journal_tells_what_happened() {
        let mut e = editor();
        let first = json_of(&mut e, "journal.log", Value::Null)["last"].as_u64().unwrap();
        draw_box(&mut e);
        let log = json_of(&mut e, "journal.log", json!({ "since": first }));
        let events: Vec<&Value> = log["entries"].as_array().unwrap().iter().map(|en| &en["event"]).collect();
        assert_eq!(events[0], &json!({ "tool": "cuboid" }), "{log}");
        assert!(events.iter().any(|ev| ev["click"].is_object()), "{log}");
        assert!(events.iter().any(|ev| ev["vcb"] == "18"), "{log}");
        assert!(events.iter().any(|ev| ev["job"]["for"] == "operation" && ev["job"]["error"].is_null()), "{log}");
        assert!(events.iter().any(|ev| ev["applied"]["revision"] == 1), "{log}");
        // Nothing after the last one.
        let last = log["last"].as_u64().unwrap();
        assert!(json_of(&mut e, "journal.log", json!({ "since": last }))["entries"].as_array().unwrap().is_empty());
        assert_eq!(json_of(&mut e, "journal.log", json!({ "since": first, "limit": 2 }))["entries"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn a_kernel_failure_keeps_its_job_which_fails_again() {
        use skraft_model::{Operation, Primitive};
        let mut e = editor();
        let root = e.document().root();
        // A box of no height: the kernel refuses it.
        let primitive = Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(10.0, 10.0, 0.0) };
        let op = Operation::AddPrimitive { context: root, primitive, placement: glam::DAffine3::IDENTITY, material: None };
        assert!(e.apply(op).is_err());
        let all = json_of(&mut e, "journal.failures", Value::Null);
        let failures = all["failures"].as_array().unwrap();
        assert_eq!(failures.len(), 1, "{all}");
        assert!(failures[0].get("job").is_none());
        let seq = failures[0]["seq"].as_u64().unwrap();
        let full = json_of(&mut e, "journal.failures", json!({ "seq": seq }));
        assert!(full["operation"].is_object(), "{full}");
        // Its job, read back and run again: the same failure, headless.
        let job: skraft_kernel::Job = serde_json::from_value(full["job"].clone()).unwrap();
        assert!(matches!(job.tasks.as_slice(), [skraft_kernel::Task::Primitive { .. }]), "{:?}", job.tasks);
        assert!(skraft_kernel::run(&job).is_err());
        assert!(call(&mut e, &Call::new("journal.failures", json!({ "seq": 999_999 }))).unwrap().is_err());
    }

    #[test]
    fn a_recording_is_a_test_of_the_inputs() {
        let mut e = editor();
        let started = json_of(&mut e, "journal.record", json!({ "action": "start" }));
        assert_eq!(started["recording"], true);
        draw_box(&mut e);
        // What the editor does itself (its own hovers, the tool it goes back to) is not the
        // recording's: only the calls from outside.
        let status = json_of(&mut e, "journal.record", Value::Null);
        let steps = status["steps"].as_u64().unwrap();
        assert!((6..=9).contains(&steps), "{status}");
        let bad = call(&mut e, &Call::new("journal.record", json!({ "action": "stop", "name": "Bad Name" }))).unwrap();
        assert!(bad.is_err());
        let done = json_of(&mut e, "journal.record", json!({ "action": "stop", "name": "a_box" }));
        let test = done["test"].as_str().unwrap();
        assert!(test.contains("fn a_box()") && test.contains("include_str!(\"a_box.skraft\")"), "{test}");
        assert!(test.contains("ToolInput::Vcb(\"18\".into())"), "{test}");
        assert!(test.contains("assert_eq!(e.history().revision(), 1"), "{test}");
        assert!(skraft_model::Document::from_json(done["document"].as_str().unwrap()).is_ok());
        assert_eq!(json_of(&mut e, "journal.record", Value::Null)["recording"], false);
    }

    #[test]
    fn the_library_lists_places_and_purges() {
        let mut e = editor();
        draw_box(&mut e);
        let list = json_of(&mut e, "model.components.list", Value::Null);
        let first = &list["components"][0];
        assert_eq!((first["kind"].as_str(), first["count"].as_u64(), first["unused"].as_bool()), (Some("part"), Some(1), Some(false)));
        let id = first["id"].as_u64().unwrap();

        // Placed at the cursor: carried, then put down by a click.
        let placed = json_of(&mut e, "model.components.place", json!({ "component": id }));
        assert_eq!(placed["carrying"], json!(true));
        json_of(&mut e, "tool.input", json!({ "inputs": [{ "click": { "at": [800.0, 0.0, 0.0] } }] }));
        let list = json_of(&mut e, "model.components.list", Value::Null);
        assert_eq!(list["components"][0]["count"].as_u64(), Some(2));

        // Its occurrences selected; nothing to purge, nor an unknown component.
        let selected = json_of(&mut e, "model.components.select", json!({ "component": id }));
        assert_eq!(selected["selection"].as_array().map(Vec::len), Some(2));
        assert!(matches!(call(&mut e, &Call::new("model.components.purge", Value::Null)), Some(Err(Error::Failed(_)))));
        assert!(matches!(call(&mut e, &Call::new("model.components.delete", json!({ "component": 999 }))), Some(Err(Error::Failed(_)))));
        json_of(&mut e, "model.components.delete", json!({ "component": id }));
        assert_eq!(json_of(&mut e, "model.components.list", Value::Null)["components"], json!([]));
    }

    #[test]
    fn parts_bodies_and_their_occurrences_are_edited_from_anywhere() {
        let mut e = editor();
        draw_box(&mut e);
        let part = json_of(&mut e, "model.geometry", json!({ "volume": false }))["parts"][0].clone();
        let (component, occurrence) = (part["part"].as_u64().unwrap(), part["path"]["entity"].as_u64().unwrap());
        let (body, def) = (part["children"][0]["id"].as_u64().unwrap(), part["children"][0]["body"].as_u64().unwrap());
        let failed =
            |e: &mut Editor, method: &str, params: Value| matches!(call(e, &Call::new(method, params)), Some(Err(Error::Failed(_))));
        let bad =
            |e: &mut Editor, method: &str, params: Value| matches!(call(e, &Call::new(method, params)), Some(Err(Error::BadParams(_))));

        // The part: its name trimmed, never empty; several properties in one undo, the others kept.
        let revision = e.history().revision();
        let edited = json_of(
            &mut e,
            "model.components.edit",
            json!({ "component": component, "name": "  Pied ", "description": "Chêne massif", "source": "bought", "symmetric": true }),
        );
        assert_eq!(
            (edited["name"].clone(), edited["source"].clone(), edited["symmetric"].clone()),
            (json!("Pied"), json!("bought"), json!(true))
        );
        assert_eq!(e.history().revision(), revision + 1, "one undo");
        let listed = json_of(&mut e, "model.components.list", Value::Null)["components"][0].clone();
        assert_eq!(
            (listed["named"].clone(), listed["description"].clone(), listed["url"].clone()),
            (json!(true), json!("Chêne massif"), json!(""))
        );
        let url = json_of(&mut e, "model.components.edit", json!({ "component": component, "url": "https://example.org" }));
        assert_eq!((url["description"].clone(), url["url"].clone()), (json!("Chêne massif"), json!("https://example.org")));
        let own = json_of(&mut e, "model.components.edit", json!({ "component": component, "allowances": { "length": 30.0 } }));
        assert_eq!(own["allowances"], json!({ "length": 30.0, "width": 0.0, "thickness": 0.0 }));
        assert!(failed(&mut e, "model.components.edit", json!({ "component": component, "allowances": { "width": -1.0 } })));
        let glued = json_of(&mut e, "model.components.edit", json!({ "component": component, "layers": 2 }));
        assert_eq!((glued["layers"].clone(), glued["allowances"]["length"].clone()), (json!(2), json!(30.0)));
        assert!(failed(&mut e, "model.components.edit", json!({ "component": component, "layers": 0 })));
        assert!(failed(&mut e, "model.components.edit", json!({ "component": component, "name": " " })));
        assert!(failed(&mut e, "model.components.edit", json!({ "component": 999, "name": "x" })));
        assert!(bad(&mut e, "model.components.edit", json!({ "component": component })), "nothing to change");

        // The occurrence by its path, nothing opened: its own name, then cleared.
        let edit_occ =
            |e: &mut Editor, name: &str| json_of(e, "model.components.occurrences.edit", json!({ "path": [occurrence], "name": name }));
        assert_eq!(edit_occ(&mut e, " Gauche ")["name"], "Gauche");
        assert_eq!(json_of(&mut e, "model.geometry", json!({ "volume": false }))["parts"][0]["occurrence_name"], "Gauche");
        assert_eq!(edit_occ(&mut e, "")["name"], "");
        assert!(failed(&mut e, "model.components.occurrences.edit", json!({ "path": [987654], "name": "x" })));
        assert!(bad(&mut e, "model.components.occurrences.edit", json!({ "path": [], "name": "x" })));

        // The body, and its occurrence in the part, nothing opened.
        let named = json_of(&mut e, "model.components.bodies.edit", json!({ "component": component, "body": def, "name": "Montant" }));
        assert_eq!(named["name"], "Montant");
        assert!(failed(&mut e, "model.components.bodies.edit", json!({ "component": component, "body": 999, "name": "x" })));
        let method = "model.components.bodies.occurrences.edit";
        assert_eq!(json_of(&mut e, method, json!({ "component": component, "occurrence": body, "name": "Haut" }))["name"], "Haut");
        // Its sign: the part is then a machining alone (empty, docs/model/bodies.md#empty-parts).
        let revision = e.history().revision();
        let signed = json_of(&mut e, method, json!({ "component": component, "occurrence": body, "name": "Trou", "sign": "negative" }));
        assert_eq!((signed["name"].clone(), signed["sign"].clone()), (json!("Trou"), json!("negative")));
        assert_eq!(e.history().revision(), revision + 1, "one undo");
        assert!(failed(&mut e, method, json!({ "component": component, "occurrence": 999, "sign": "positive" })));
        e.undo();
        assert_eq!(json_of(&mut e, "model.geometry", json!({ "volume": false }))["parts"][0]["children"][0]["sign"], json!("positive"));
    }

    /// A PNG of `w` × `h`, its left half black, its right half white: a mean of 188.
    fn png(w: u32, h: u32) -> Vec<u8> {
        let img = image::RgbImage::from_fn(w, h, |x, _| if x < w / 2 { image::Rgb([0, 0, 0]) } else { image::Rgb([255, 255, 255]) });
        let mut png = Vec::new();
        image::DynamicImage::ImageRgb8(img).write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).unwrap();
        png
    }

    fn failed(e: &mut Editor, method: &str, params: Value) -> bool {
        matches!(call(e, &Call::new(method, params)), Some(Err(Error::Failed(_) | Error::BadParams(_))))
    }

    #[test]
    fn materials_are_added_edited_and_textured_without_a_dialog() {
        let mut e = editor();
        assert_eq!(json_of(&mut e, "model.materials.list", Value::Null)["materials"], json!([]));
        let id = json_of(&mut e, "model.materials.add", json!({ "name": "Chêne", "kind": "sheet" }))["material"].as_u64().unwrap();
        let listed = &json_of(&mut e, "model.materials.list", Value::Null)["materials"][0];
        assert_eq!(
            (&listed["id"], &listed["name"], &listed["family"], &listed["kind"], &listed["color"], &listed["texture"]),
            (&json!(id), &json!("Chêne"), &json!("material"), &json!("sheet"), &json!(Material::NEW_COLOR), &Value::Null)
        );
        assert!(failed(&mut e, "model.materials.add", json!({ "name": " " })));

        // Several fields, one undo.
        let before = e.history().revision();
        json_of(
            &mut e,
            "model.materials.edit",
            json!({ "material": id, "name": "Chêne clair", "color": [200, 170, 120], "url": "https://x" }),
        );
        assert_eq!(e.history().revision(), before + 1);
        e.undo();
        assert_eq!(e.document().material(Id(id)).unwrap().name, "Chêne");
        json_of(&mut e, "model.materials.edit", json!({ "material": id, "kind": "solid" }));
        assert!(failed(&mut e, "model.materials.edit", json!({ "material": id, "kind": "veneer" })), "another family");
        assert!(failed(&mut e, "model.materials.edit", json!({ "material": id })), "nothing to change");
        assert!(failed(&mut e, "model.materials.edit", json!({ "material": 999, "name": "x" })));

        // A texture from base64: 600 mm wide, its height the image's, its colour the mean.
        let data = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, png(64, 32));
        json_of(&mut e, "model.materials.edit", json!({ "material": id, "texture": { "data": data } }));
        let m = e.document().material(Id(id)).unwrap().clone();
        assert_eq!((m.texture().unwrap().size, m.color), ([600.0, 300.0], [188, 188, 188]));
        assert!(failed(&mut e, "model.materials.edit", json!({ "material": id, "color": [1, 2, 3] })), "colour locked by the image");
        // Its size and rotation alone, the image kept.
        let image = m.texture().unwrap().image.clone();
        json_of(&mut e, "model.materials.edit", json!({ "material": id, "texture": { "size": [1000, 250], "rotation_deg": 90 } }));
        let t = e.document().material(Id(id)).unwrap().texture().unwrap().clone();
        assert_eq!((&t.image, t.size), (&image, [1000.0, 250.0]));
        assert!((t.rotation - std::f64::consts::FRAC_PI_2).abs() < 1e-12);
        // From a file: an absolute path only.
        let file = std::env::temp_dir().join(format!("skraft-control-texture-{}.png", std::process::id()));
        std::fs::write(&file, png(32, 32)).unwrap();
        json_of(&mut e, "model.materials.edit", json!({ "material": id, "texture": { "path": file } }));
        assert_ne!(e.document().material(Id(id)).unwrap().texture().unwrap().image, t.image);
        assert!(failed(&mut e, "model.materials.edit", json!({ "material": id, "texture": { "path": "oak.png" } })));
        let _ = std::fs::remove_file(&file);
        assert!(
            failed(&mut e, "model.materials.edit", json!({ "material": id, "texture": { "data": "bm90IGFuIGltYWdl" } })),
            "not an image"
        );
        // Taken off, and coloured in the same call.
        json_of(&mut e, "model.materials.edit", json!({ "material": id, "texture": null, "color": [1, 2, 3] }));
        let m = e.document().material(Id(id)).unwrap();
        assert_eq!((m.texture(), m.color), (None, [1, 2, 3]));

        // Its core (docs/render/look.md#cores): ready, a colour, an image; dropped with the type.
        let core = |e: &mut Editor| json_of(e, "model.materials.list", Value::Null)["materials"][0]["core"].clone();
        assert_eq!(core(&mut e), Value::Null, "none by default");
        json_of(&mut e, "model.materials.edit", json!({ "material": id, "core": { "ready": "end_grain" } }));
        assert_eq!(core(&mut e)["texture"]["size"], json!([240.0, 240.0]));
        json_of(&mut e, "model.materials.edit", json!({ "material": id, "core": { "texture": { "rotation_deg": 90 } } }));
        assert_eq!((&core(&mut e)["texture"]["rotation_deg"], &core(&mut e)["tinted"]), (&json!(90.0), &json!(true)));
        json_of(&mut e, "model.materials.edit", json!({ "material": id, "core": { "tinted": false } }));
        assert_eq!(core(&mut e)["tinted"], json!(false));
        assert!(failed(&mut e, "model.materials.edit", json!({ "material": id, "core": { "ready": "plywood" } })), "a sheet's");
        json_of(&mut e, "model.materials.edit", json!({ "material": id, "kind": "sheet", "core": { "ready": "plywood" } }));
        assert_eq!(core(&mut e)["uniform"], json!(false), "layers");
        json_of(&mut e, "model.materials.edit", json!({ "material": id, "core": { "ready": "chipboard" } }));
        assert_eq!(core(&mut e)["uniform"], json!(true));
        json_of(&mut e, "model.materials.edit", json!({ "material": id, "core": { "uniform": false } }));
        assert_eq!(core(&mut e)["uniform"], json!(false));
        json_of(&mut e, "model.materials.edit", json!({ "material": id, "core": { "color": [9, 8, 7] } }));
        assert_eq!(core(&mut e), json!({ "color": [9, 8, 7], "texture": null, "tinted": false, "uniform": false }));
        json_of(&mut e, "model.materials.edit", json!({ "material": id, "core": { "texture": { "data": data } } }));
        assert_eq!(core(&mut e)["texture"]["size"], json!([200.0, 100.0]));
        assert!(failed(&mut e, "model.materials.edit", json!({ "material": id, "kind": "generic", "core": { "color": [1, 1, 1] } })));
        json_of(&mut e, "model.materials.edit", json!({ "material": id, "core": null }));
        assert_eq!(core(&mut e), Value::Null);

        // Chosen for « Peindre », then « Aucune ».
        assert_eq!(json_of(&mut e, "model.materials.choose", json!({ "material": id }))["chosen"], json!(id));
        assert_eq!(e.paint_material(), Some(Id(id)));
        assert!(failed(&mut e, "model.materials.choose", json!({ "material": 999 })));
        json_of(&mut e, "model.materials.choose", json!({}));
        assert_eq!(e.paint_material(), None);

        // Nothing refers to it: purged; then nothing to purge.
        json_of(&mut e, "model.materials.purge", Value::Null);
        assert_eq!(json_of(&mut e, "model.materials.list", Value::Null)["materials"], json!([]));
        assert!(failed(&mut e, "model.materials.purge", Value::Null));
        let other = json_of(&mut e, "model.materials.add", json!({ "name": "Noyer", "kind": "coat" }))["material"].as_u64().unwrap();
        assert_eq!(json_of(&mut e, "model.materials.list", Value::Null)["materials"][0]["family"], "finish");
        json_of(&mut e, "model.materials.delete", json!({ "material": other }));
        assert!(failed(&mut e, "model.materials.delete", json!({ "material": other })));
    }

    /// `model.geometry` over 100 cylinders, their volumes measured, asked twice: what a call
    /// costs on the thread that answers it, the window's (ignored; run with
    /// `cargo nextest run --workspace --run-ignored only bench_geometry --no-capture`).
    #[test]
    #[ignore]
    fn bench_geometry() {
        use skraft_model::{History, Primitive};
        let mut h = History::new(Document::new());
        let root = h.document().root();
        for i in 0..100 {
            let primitive =
                Primitive::Cylinder { origin: DVec3::new(100.0 * i as f64, 0.0, 0.0), radius: 20.0 + i as f64 * 0.1, height: 50.0 };
            h.apply(Operation::AddPrimitive { context: root, primitive, placement: glam::DAffine3::IDENTITY, material: None }).unwrap();
        }
        let mut e = headless(h.document().clone(), "bench");
        while !idle(&e) {
            e.poll();
        }
        for (round, volume) in [("first", true), ("again", true), ("no volume", false)] {
            let t = std::time::Instant::now();
            let g = json_of(&mut e, "model.geometry", json!({ "volume": volume }));
            assert_eq!(g["parts"][99]["volume"].as_f64().is_some_and(|v| v > 0.0), volume);
            eprintln!("model.geometry, {round:<9}: {:>8.2} ms", t.elapsed().as_secs_f64() * 1e3);
        }
    }
}
