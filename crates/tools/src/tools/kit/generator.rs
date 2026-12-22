//! What the tools making generators share (« Trancher », « Rogner », « Panneauter »,
//! docs/model/generators.md#in-the-editor): the parts they take, whole; the operation making a
//! generator, or changing the one open; the generator open — the state of the editor it is, its
//! source shown in the stead of the parts it made. Each tool keeps its own gesture.

use glam::{DAffine3, DVec3};
use skraft_i18n::{t, tp};
use skraft_model::{EntityPath, Generator, GeneratorKind, Id, Operation, Scope};

use crate::tools::kit::pick::Picker;
use crate::tools::{Cx, Preview, ToolKind};

/// A generator open, edited by its kind's tool (docs/decisions/0078-generators-parts-made-from-a-source.md):
/// its id, its source's occurrence path and axes to world, what it makes pending — applied once
/// it is left validated.
#[derive(Clone, Debug, PartialEq)]
pub struct GeneratorEdit {
    pub generator: Id,
    pub source: EntityPath,
    pub source_world: DAffine3,
    pub kind: GeneratorKind,
}

/// The tool a generator of kind `kind` is made and edited with (docs/decisions/0078): a slice
/// keeping one slab is a trim.
pub fn generator_tool(kind: &GeneratorKind) -> ToolKind {
    match kind {
        GeneratorKind::Slice(s) if !s.dropped.is_empty() => ToolKind::Trim,
        GeneratorKind::Slice(_) => ToolKind::Slice,
        GeneratorKind::Paneling(_) => ToolKind::Paneling,
    }
}

/// The generator open `e` as its tool previews it (docs/model/generators.md#in-the-editor): its
/// source shown, the parts it made beside it hidden — those in the module it was opened in, a
/// part made, or a module standing for one consumed since (generators chained), hidden with
/// all it holds.
fn show_generator_source(cx: &Cx<'_>, e: &GeneratorEdit, p: &mut Preview) {
    p.shows = vec![e.source.clone()];
    let Ok(m) = cx.doc.context_of(&e.source.occurrences).and_then(|c| cx.doc.module(c)) else { return };
    for o in m.children() {
        if cx.doc.source_for(o, e.generator).is_none() {
            continue;
        }
        let path = EntityPath::new(e.source.occurrences.clone(), o.id);
        match cx.doc.part(o.component) {
            Ok(_) => p.hides.push(path),
            Err(_) => p.hides_deep.push(path),
        }
    }
}

/// The entry of a part's menu that opens its generator (« Modifier le tranchage »).
pub fn generator_edit_label(kind: &GeneratorKind) -> String {
    match generator_tool(kind) {
        ToolKind::Trim => t!("node_menu.edit_trim"),
        ToolKind::Paneling => t!("node_menu.edit_paneling"),
        _ => t!("node_menu.edit_slice"),
    }
}

/// The entry of its menus that takes the generator `g` away (« Retirer le tranchage »), and what
/// it does: the parts that go counted, or the part trimmed as it was.
pub fn generator_remove_entry(doc: &skraft_model::Document, g: &Generator) -> (String, String) {
    let label = match generator_tool(&g.kind) {
        ToolKind::Trim => t!("node_menu.remove_trim"),
        ToolKind::Paneling => t!("node_menu.remove_paneling"),
        _ => t!("node_menu.remove_slice"),
    };
    let tip =
        if doc.stays_when_removed(g) { t!("node_menu.remove_tip_in_place") } else { tp!("node_menu.remove_tip", doc.parts_with(g.id)) };
    (label, tip)
}

/// A part a generator tool takes, whole: its path from the model, its axes to world, its box
/// in them.
#[derive(Clone, Debug)]
pub(in crate::tools) struct TakenPart {
    pub path: EntityPath,
    pub to_world: DAffine3,
    pub lo: DVec3,
    pub hi: DVec3,
    /// The part is that box exactly: its box is not drawn (over its edges).
    pub filled: bool,
}

impl TakenPart {
    /// Its extent along the unit world direction `n`, from the origin.
    pub fn extent(&self, n: DVec3) -> (f64, f64) {
        let mut out = (f64::INFINITY, f64::NEG_INFINITY);
        for c in skraft_kernel::box_corners(self.lo, self.hi) {
            let z = self.to_world.transform_point3(c).dot(n);
            out = (out.0.min(z), out.1.max(z));
        }
        out
    }
}

/// The scope a generator is made in: this occurrence's part unless every occurrence is chosen
/// (OpenCutList's slice makes its part unique by default).
pub(in crate::tools) fn scope(cx: &Cx<'_>) -> Scope {
    crate::tools::kit::scope::scope(cx, Scope::This)
}

/// The scope option of a generator tool, `texts` its words: none in a generator open, whose
/// generator is what changes.
pub(in crate::tools) fn scope_option(cx: &Cx<'_>, texts: crate::tools::kit::scope::ScopeTexts) -> Option<crate::tools::ToolOption> {
    cx.generator_edit.is_none().then(|| crate::tools::kit::scope::scope_option(cx, Scope::This, texts))
}

/// The other modifier tapped, out of a generator open: the scope switched.
pub(in crate::tools) fn switch_scope(input: &crate::tools::ToolInput, cx: &Cx<'_>) -> Option<Vec<crate::tools::Command>> {
    if cx.generator_edit.is_some() {
        return None;
    }
    crate::tools::kit::scope::switch_scope(input, cx, Scope::This)
}

/// Still picking the parts (none taken, or not aimed at yet), out of a generator open.
pub(in crate::tools) fn picking(picker: &Picker, cx: &Cx<'_>) -> bool {
    cx.generator_edit.is_none() && (!picker.taken(cx) || !picker.aims())
}

/// The preview's start: the picker's while picking (then `false`); else the parts taken left to
/// the tool's own drawing, not their selection's marks, and in a generator open its source
/// shown, the parts it made hidden.
pub(in crate::tools) fn preview_start(picker: &Picker, cx: &Cx<'_>, p: &mut Preview) -> bool {
    if picking(picker, cx) {
        picker.preview(p);
        return false;
    }
    p.hide_selection = true;
    if let Some(e) = cx.generator_edit {
        show_generator_source(cx, e, p);
    }
    true
}

/// The operation of the generators `targets` (each part's path and kind), the parts taken but
/// not changed `kept` and those erased `removed`: in a generator open, its one generator set,
/// pending; else the generators made, in the scope chosen.
pub(in crate::tools) fn operation(
    cx: &Cx<'_>,
    targets: Vec<(EntityPath, GeneratorKind)>,
    kept: Vec<EntityPath>,
    removed: Vec<EntityPath>,
) -> Option<Operation> {
    if let Some(e) = cx.generator_edit {
        let (_, kind) = targets.into_iter().next()?;
        return Some(Operation::SetGenerator { generator: e.generator, kind });
    }
    Some(Operation::Generate { targets, kept, removed, scope: scope(cx) })
}

/// The parts the module `module` holds at any depth, shown (none under a hidden occurrence),
/// from the path `at` leading to it.
fn parts_under(cx: &Cx<'_>, module: Id, at: &[Id], out: &mut Vec<EntityPath>) {
    out.extend(cx.doc.parts_below(module).into_iter().filter(|p| p.hidden_at.is_none()).map(|p| {
        let occurrences = at.iter().copied().chain(p.path.occurrences).collect();
        EntityPath::new(occurrences, p.path.entity)
    }));
}

/// The parts `picker` holds, at any depth — in a generator open, its source standing in the
/// part made it was opened on: what the tools reshaping parts take (« Trancher », « Rogner »,
/// « Panneauter »).
pub(in crate::tools) fn picked(picker: &Picker, cx: &Cx<'_>) -> Vec<TakenPart> {
    taken_parts(cx, picked_paths(picker, cx))
}

/// The paths of the parts `picker` holds ([`picked`]).
pub(in crate::tools) fn picked_paths(picker: &Picker, cx: &Cx<'_>) -> Vec<EntityPath> {
    let mut paths = Vec::new();
    // The generator open: the part made it was opened on, its source standing there.
    if let Some(e) = cx.generator_edit {
        paths.push(e.source.clone());
    } else if cx.open_part.is_some() || !picker.taken(cx) {
        return Vec::new();
    }
    for p in picker.deep(cx).into_iter().filter(|_| cx.generator_edit.is_none()) {
        if cx.doc.resolve(&p).is_ok_and(|o| cx.doc.part(o.component).is_ok()) {
            paths.push(p);
        } else if let Ok(o) = cx.doc.resolve(&p) {
            let at: Vec<Id> = p.chain().collect();
            parts_under(cx, o.component, &at, &mut paths);
        }
    }
    if let Ok(m) = cx.doc.module(cx.context_def)
        && cx.generator_edit.is_none()
    {
        for id in picker.selection(cx) {
            let Some(o) = m.child(id) else { continue };
            if cx.doc.part(o.component).is_ok() {
                paths.push(EntityPath::new(cx.context.to_vec(), id));
            } else {
                let at: Vec<Id> = cx.context.iter().copied().chain([id]).collect();
                parts_under(cx, o.component, &at, &mut paths);
            }
        }
    }
    paths
}

/// The parts at `paths`, as they stand in `cx`'s document.
pub(in crate::tools) fn taken_parts(cx: &Cx<'_>, paths: Vec<EntityPath>) -> Vec<TakenPart> {
    paths
        .into_iter()
        .filter_map(|path| {
            let o = cx.doc.resolve(&path).ok()?;
            // Its shape, or what stands in its stead (a generator open's source).
            let shape = cx.placed_shape(&path.occurrences, o)?;
            if shape.is_empty() {
                return None;
            }
            let (lo, hi) = cx.scene.bounds_of(shape).or_else(|| shape.vertex_bounds())?;
            // A generator open's source: where it stands, in its own axes.
            let to_world = match cx.generator_edit.filter(|e| e.source == path) {
                Some(e) => e.source_world,
                None => cx.doc.transform_of(&path.occurrences).ok()? * o.transform,
            };
            let filled = crate::tools::kit::handle::fills(shape, DAffine3::IDENTITY);
            Some(TakenPart { path, to_world, lo, hi, filled })
        })
        .collect()
}
