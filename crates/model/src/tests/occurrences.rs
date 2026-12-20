//! Occurrences and modules (docs/model/data-model.md): placed, moved, copied, made unique,
//! hidden, walked; operations prepared then committed.

use std::sync::Arc;

use glam::{DAffine3, DVec3};

use crate::*;

use super::support::*;

#[test]
fn a_primitive_is_a_part_in_its_own_axes() {
    let mut h = History::new(Document::new());
    let a = add(&mut h, Primitive::Box { origin: DVec3::new(10.0, 20.0, 30.0), size: DVec3::new(-5.0, 6.0, 7.0) });
    let doc = h.document();
    let o = occ(doc, &EntityPath::root(a));
    let part = doc.part(o.component).unwrap();
    // The blank starts at the part's origin; the occurrence puts it back where it was drawn.
    let (lo, hi) = part.blank().vertex_bounds().unwrap();
    assert!(close(lo, DVec3::ZERO) && close(hi, DVec3::new(5.0, 6.0, 7.0)), "{lo} {hi}");
    assert!(close(o.transform.translation, DVec3::new(5.0, 20.0, 30.0)));
    assert_eq!(doc.component(o.component).unwrap().name, "Pièce#1");
    assert!(!doc.component(o.component).unwrap().named);

    assert!(h.undo());
    assert!(h.document().root_module().occurrences().is_empty());
    assert_eq!(h.document().components().count(), 0, "the part went with its occurrence");
    assert!(h.redo());
    assert_eq!(h.document().root_module().occurrences()[0].id, a);
}

#[test]
fn moving_copying_and_arraying_need_no_kernel() {
    let mut h = History::new(Document::new());
    let a = add(&mut h, cube(DVec3::ZERO, 10.0));
    let doc = h.document().clone();
    let root = doc.root();
    let part = occ(&doc, &EntityPath::root(a)).component;
    let t = DAffine3::from_translation(DVec3::new(20.0, 0.0, 0.0));
    let rot = DAffine3::from_rotation_z(0.3) * t;
    for op in [
        Operation::Transform { context: root, entities: vec![a], transform: rot },
        Operation::Duplicate { context: root, entities: vec![a], transform: t },
        Operation::Array { context: root, entities: vec![a], step: t, count: 3 },
    ] {
        assert!(matches!(doc.prepare(&op).unwrap(), Prepared::Done(_)), "{op:?}");
    }

    // Moving changes the occurrence only: the part's B-rep is the same.
    let blank = doc.part(part).unwrap().blank().clone();
    h.apply(Operation::Transform { context: root, entities: vec![a], transform: rot }).unwrap();
    assert!(Arc::ptr_eq(&blank, &h.document().part(part).unwrap().blank()));
    assert!(close(occ(h.document(), &EntityPath::root(a)).transform.translation, rot.translation));

    // Copies are more occurrences of the same part.
    let out = h.apply(Operation::Array { context: root, entities: vec![a], step: t, count: 3 }).unwrap();
    assert_eq!(out.created.len(), 3);
    assert_eq!(h.document().occurrence_count(part), 4);
    assert_eq!(h.document().components().count(), 1);
    let xs: Vec<f64> = out.created.iter().map(|id| occ(h.document(), &EntityPath::root(*id)).transform.translation.x).collect();
    let x0 = rot.translation.x;
    assert!(xs.iter().zip([x0 + 20.0, x0 + 40.0, x0 + 60.0]).all(|(x, e)| (x - e).abs() < 1e-9), "{xs:?}");
    assert!(h.apply(Operation::Array { context: root, entities: vec![a], step: t, count: 0 }).is_err());
}

#[test]
fn mirrors_place_but_scales_are_refused() {
    let mut h = History::new(Document::new());
    let a = add(&mut h, cube(DVec3::ZERO, 10.0));
    let root = h.document().root();
    let mirror = DAffine3::from_scale(DVec3::new(-1.0, 1.0, 1.0));
    h.apply(Operation::Duplicate { context: root, entities: vec![a], transform: mirror }).unwrap();
    assert_eq!(h.document().components().count(), 1, "left and right are the same part");
    for t in [DAffine3::from_scale(DVec3::splat(2.0)), DAffine3::from_scale(DVec3::new(1.0, 2.0, 1.0))] {
        assert!(h.apply(Operation::Transform { context: root, entities: vec![a], transform: t }).is_err());
        assert!(h.apply(Operation::Duplicate { context: root, entities: vec![a], transform: t }).is_err());
    }
}

#[test]
fn unused_parts_stay_until_purged() {
    let mut h = History::new(Document::new());
    let root = h.document().root();
    let a = add(&mut h, cube(DVec3::ZERO, 10.0));
    let b = add(&mut h, cube(DVec3::splat(20.0), 5.0));
    let (pa, pb) = (occ(h.document(), &EntityPath::root(a)).component, occ(h.document(), &EntityPath::root(b)).component);
    assert_eq!(h.document().component(pb).unwrap().name, "Pièce#2");
    h.apply(Operation::RenameComponent { component: pb, name: "Pied".into() }).unwrap();
    assert!(h.apply(Operation::RenameComponent { component: pa, name: "Pied".into() }).is_err(), "names are unique");
    assert!(h.apply(Operation::RenameComponent { component: pa, name: " Pied ".into() }).is_err(), "unique once trimmed");
    assert!(h.apply(Operation::RenameComponent { component: pa, name: "  ".into() }).is_err(), "never empty");
    h.apply(Operation::RenameComponent { component: pa, name: " Plateau ".into() }).unwrap();
    assert_eq!(h.document().component(pa).unwrap().name, "Plateau");
    h.apply(Operation::Delete { context: root, entities: vec![a, b] }).unwrap();
    // Named or not, a part placed nowhere stays, unused (docs/ui/components-library.md)…
    let counts = h.document().counts_in_model();
    assert!(h.document().component(pa).is_ok() && h.document().component(pb).is_ok());
    assert!(!counts.contains_key(&pa) && !counts.contains_key(&pb));
    // …can be placed again…
    let out = h.apply(Operation::PlaceOccurrence { context: root, component: pb, transform: DAffine3::IDENTITY }).unwrap();
    assert_eq!(occ(h.document(), &EntityPath::root(out.created[0])).component, pb);
    // …until purged.
    h.apply(Operation::PurgeUnused).unwrap();
    assert!(h.document().component(pa).is_err() && h.document().component(pb).is_ok());
}

#[test]
fn modules_group_ungroup_and_share() {
    let mut h = History::new(Document::new());
    let root = h.document().root();
    let a = add(&mut h, cube(DVec3::ZERO, 10.0));
    let b = add(&mut h, cube(DVec3::new(20.0, 0.0, 0.0), 10.0));
    let g = h.apply(Operation::Group { context: root, entities: vec![a, b], name: None }).unwrap().created[0];
    let doc = h.document();
    assert_eq!(doc.root_module().occurrences().len(), 1);
    let asm = occ(doc, &EntityPath::root(g)).component;
    assert_eq!(doc.component(asm).unwrap().name, "Module#1");
    assert_eq!(doc.context_of(&[g]).unwrap(), asm);
    assert!(doc.is_module_occurrence(root, g));
    // A file of revision 3 named a module `assembly` (docs/io/file-format.md#revisions).
    let json = doc.to_json().unwrap();
    let older = json.replace(r#""module":"#, r#""assembly":"#);
    assert_ne!(older, json, "the file holds modules");
    let mut file: serde_json::Value = serde_json::from_str(&older).unwrap();
    file["revision"] = 3.into();
    assert_eq!(Document::from_json(&file.to_string()).unwrap().to_json().unwrap(), json);

    // Moving the module moves its occurrence only.
    let t = DAffine3::from_translation(DVec3::new(100.0, 0.0, 0.0));
    h.apply(Operation::Transform { context: root, entities: vec![g], transform: t }).unwrap();
    let placed = h.document().placed_parts();
    assert_eq!(placed.len(), 2);
    assert!(placed.iter().all(|p| p.path.occurrences == vec![g]));
    assert!(close(world_bounds(h.document(), &EntityPath::new(vec![g], a)).0, DVec3::new(100.0, 0.0, 0.0)));

    // A copy of the module shares it: two paths to each part.
    h.apply(Operation::Duplicate { context: root, entities: vec![g], transform: t }).unwrap();
    assert_eq!(h.document().placed_parts().len(), 4);
    assert_eq!(h.document().occurrence_count(asm), 2);

    // Making one copy unique gives it a module of its own, the parts still shared.
    h.apply(Operation::MakeUnique { context: root, occurrence: g }).unwrap();
    let own = occ(h.document(), &EntityPath::root(g)).component;
    assert_ne!(own, asm);
    assert_eq!(h.document().component(own).unwrap().name, "Module#2");
    assert_eq!(h.document().components().filter(|c| c.is_part()).count(), 2);

    // Ungrouping puts its occurrences in place, the module's transform composed; the
    // module stays, unused.
    let out = h.apply(Operation::Ungroup { context: root, occurrence: g }).unwrap();
    assert_eq!(out.created.len(), 2);
    assert!(h.document().component(own).is_ok() && !h.document().counts_in_model().contains_key(&own));
    let xs: Vec<f64> = out.created.iter().map(|id| world_bounds(h.document(), &EntityPath::root(*id)).0.x).collect();
    assert!(xs.iter().zip([100.0, 120.0]).all(|(x, e)| (x - e).abs() < 1e-9), "{xs:?}");
    // A part's occurrence is not ungrouped.
    assert!(h.apply(Operation::Ungroup { context: root, occurrence: out.created[0] }).is_err());
    // No module inside itself.
    assert!(matches!(
        h.apply(Operation::PlaceOccurrence { context: asm, component: asm, transform: DAffine3::IDENTITY }),
        Err(Error::Cycle)
    ));
}

#[test]
fn errors_leave_the_document_unchanged() {
    let mut h = History::new(Document::new());
    let root = h.document().root();
    let before = h.document().clone();
    let r = h.apply(Operation::AddPrimitive {
        context: root,
        primitive: cube(DVec3::ZERO, 0.0),
        placement: DAffine3::IDENTITY,
        material: None,
    });
    assert!(matches!(r, Err(Error::Kernel(_))), "{r:?}");
    assert_eq!(*h.document(), before);
    assert!(!h.can_undo());
    assert!(h.apply(Operation::Delete { context: root, entities: vec![Id(999)] }).is_err());
    let a = add(&mut h, cube(DVec3::ZERO, 10.0));
    let same = EntityPath::root(a);
    assert!(h.apply(Operation::boolean(same.clone(), same, Boolean::Union, Scope::All)).is_err());
}

#[test]
fn prepare_gathers_kernel_calls_and_commit_replays_them() {
    let mut h = History::new(Document::new());
    let a = add(&mut h, cube(DVec3::ZERO, 10.0));
    let b = add(&mut h, cube(DVec3::splat(5.0), 10.0));
    let doc = h.document().clone();

    // A boolean: both shapes cross, one task.
    let op = Operation::boolean(EntityPath::root(a), EntityPath::root(b), Boolean::Union, Scope::All);
    let Prepared::Kernel(job, previewed) = doc.prepare(&op).unwrap() else { panic!("needs the kernel") };
    assert_eq!(job.inputs.len(), 2);
    assert_eq!(job.tasks.len(), 1);
    let outputs = kernel::run(&job).unwrap();

    // Out of step outputs are refused; the right ones give what `apply` gives.
    assert!(doc.commit(&op, Vec::new(), previewed.clone()).is_err());
    let applied = doc.commit(&op, outputs, previewed).unwrap();
    assert_eq!(applied.displays.len(), 1);
    assert!(applied.displays.iter().all(|(_, d)| d.is_ok()));
    let (direct, outcome) = doc.apply(&op).unwrap();
    assert_eq!(applied.document, direct);
    assert_eq!(applied.outcome, outcome);

    // Validation happens before any kernel call.
    let bad = Operation::boolean(EntityPath::root(a), EntityPath::root(Id(999)), Boolean::Union, Scope::All);
    assert!(doc.prepare(&bad).is_err());
}

#[test]
fn only_this_one_makes_the_way_to_it_unique() {
    // A shelf part, in a cabinet module copied twice; plus a loose copy of the shelf.
    let mut h = History::new(Document::new());
    let root = h.document().root();
    let shelf = add(&mut h, Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(500.0, 300.0, 18.0) });
    let loose = h
        .apply(Operation::Duplicate { context: root, entities: vec![shelf], transform: DAffine3::from_translation(DVec3::Y * 1000.0) })
        .unwrap()
        .created[0];
    let cab = h.apply(Operation::Group { context: root, entities: vec![shelf], name: Some("Caisson".into()) }).unwrap().created[0];
    let cab2 = h
        .apply(Operation::Duplicate { context: root, entities: vec![cab], transform: DAffine3::from_translation(DVec3::X * 1000.0) })
        .unwrap()
        .created[0];
    let part = occ(h.document(), &EntityPath::new(vec![cab], shelf)).component;
    let cabinet = occ(h.document(), &EntityPath::root(cab)).component;
    assert_eq!(h.document().placed_parts().iter().filter(|p| p.part == part).count(), 3);

    // A hole in the shelf of the second cabinet only.
    let drill = add(&mut h, Primitive::Cylinder { origin: DVec3::new(1250.0, 150.0, 10.0), radius: 4.0, height: 20.0 });
    let target = EntityPath::new(vec![cab2], shelf);
    h.apply(Operation::boolean(target.clone(), EntityPath::root(drill), Boolean::Difference, Scope::This)).unwrap();
    let doc = h.document();
    // The path still names it; its cabinet and its shelf are their own now.
    let (own_part, p, _) = doc.resolve_part(&target).unwrap();
    assert_ne!(own_part, part);
    assert_eq!(p.machinings().len(), 1);
    let own_cabinet = occ(doc, &EntityPath::root(cab2)).component;
    assert_ne!(own_cabinet, cabinet);
    assert_eq!(doc.component(own_cabinet).unwrap().name, "Caisson#2");
    // The others are untouched: the first cabinet's shelf and the loose one share the old part.
    assert_eq!(doc.resolve_part(&EntityPath::new(vec![cab], shelf)).unwrap().0, part);
    assert_eq!(doc.resolve_part(&EntityPath::root(loose)).unwrap().0, part);
    assert!(doc.part(part).unwrap().machinings().is_empty());
    // Occurrence ids are unique within a module only: the file says so, and opens.
    let back = Document::from_json(&doc.to_json().unwrap()).unwrap();
    assert_eq!(back, *doc);

    // Nothing shared on the way: nothing copied.
    let n = doc.components().count();
    let drill = add(&mut h, Primitive::Cylinder { origin: DVec3::new(1300.0, 150.0, 10.0), radius: 4.0, height: 20.0 });
    h.apply(Operation::boolean(target.clone(), EntityPath::root(drill), Boolean::Difference, Scope::This)).unwrap();
    assert_eq!(h.document().components().count(), n + 1, "the drill's part unused, nothing else copied");
    assert_eq!(h.document().resolve_part(&target).unwrap().1.machinings().len(), 2);

    // All occurrences: the first cabinet's shelf and the loose one both get the hole.
    let drill = add(&mut h, Primitive::Cylinder { origin: DVec3::new(250.0, 150.0, 10.0), radius: 4.0, height: 20.0 });
    h.apply(Operation::boolean(EntityPath::new(vec![cab], shelf), EntityPath::root(drill), Boolean::Difference, Scope::All)).unwrap();
    assert_eq!(h.document().part(part).unwrap().machinings().len(), 1);
    assert_eq!(h.document().resolve_part(&EntityPath::root(loose)).unwrap().0, part);
}

#[test]
fn occurrences_hide_and_show() {
    let mut h = History::new(Document::new());
    let root = h.document().root();
    let a = add(&mut h, cube(DVec3::ZERO, 10.0));
    let b = add(&mut h, cube(DVec3::new(20.0, 0.0, 0.0), 10.0));
    let c = add(&mut h, cube(DVec3::new(40.0, 0.0, 0.0), 10.0));
    let asm = h.apply(Operation::Group { context: root, entities: vec![a, b], name: None }).unwrap().created[0];
    let hidden_at = |h: &History, o: Id| h.document().placed_parts().into_iter().find(|p| p.path.entity == o).unwrap().hidden_at;
    assert_eq!(hidden_at(&h, a), None);

    // A part hidden: its own level; a module hidden: its level, for every part under it.
    h.apply(Operation::SetHidden { context: asm_def(&h, asm), entities: vec![b], hidden: true }).unwrap();
    assert_eq!(h.undo_op().map(|o| o.label()), Some("Masquer".to_owned()));
    assert_eq!((hidden_at(&h, a), hidden_at(&h, b), hidden_at(&h, c)), (None, Some(1), None));
    h.apply(Operation::SetHidden { context: root, entities: vec![asm], hidden: true }).unwrap();
    assert_eq!((hidden_at(&h, a), hidden_at(&h, b)), (Some(0), Some(1)), "the deepest one");

    // Saved with the file; a file without the flag shows everything.
    let json = h.document().to_json().unwrap();
    assert_eq!(&Document::from_json(&json).unwrap(), h.document());
    assert_eq!(json.matches("\"hidden\":true").count(), 2);

    // Ungrouped, a hidden module leaves its content hidden.
    let mut x = h.clone();
    let out = x.apply(Operation::Ungroup { context: root, occurrence: asm }).unwrap();
    assert!(out.created.iter().all(|id| x.document().root_module().occurrence(*id).unwrap().hidden));

    // Shown again one by one, or all at once; undone in one step.
    h.apply(Operation::SetHidden { context: root, entities: vec![asm], hidden: false }).unwrap();
    assert_eq!(h.undo_op().map(|o| o.label()), Some("Afficher".to_owned()));
    assert_eq!(hidden_at(&h, a), None);
    h.apply(Operation::SetHidden { context: root, entities: vec![asm, c], hidden: true }).unwrap();
    h.apply(Operation::ShowAll).unwrap();
    assert!(h.document().placed_parts().iter().all(|p| p.hidden_at.is_none()));
    assert!(h.undo());
    assert_eq!((hidden_at(&h, b), hidden_at(&h, c)), (Some(1), Some(0)));

    // An occurrence of another module is refused.
    assert!(h.apply(Operation::SetHidden { context: root, entities: vec![a], hidden: true }).is_err());
}

/// The module the occurrence `o` of the root places.
pub(super) fn asm_def(h: &History, o: Id) -> Id {
    h.document().root_module().occurrence(o).unwrap().component
}

/// What `placed_changes` should find, the long way: every placement compared by path.
fn placed_changes_by_path(after: &Document, before: &Document, touched: &[Id]) -> Vec<(EntityPath, Id, Id)> {
    let was: std::collections::HashMap<EntityPath, PlacedPart> = before.placed_parts().into_iter().map(|p| (p.path.clone(), p)).collect();
    let mut out: Vec<(EntityPath, Id, Id)> = after
        .placed_parts()
        .into_iter()
        .filter_map(|p| {
            let b = was.get(&p.path)?;
            let changed = p.part != b.part
                || !Arc::ptr_eq(&p.shape, &b.shape)
                || !p.transform.abs_diff_eq(b.transform, 1e-9)
                || touched.contains(&p.part);
            changed.then_some((p.path, p.part, b.part))
        })
        .collect();
    out.sort_by_key(|(p, _, _)| format!("{p:?}"));
    out
}

fn placed_changes_found(after: &Document, before: &Document, touched: &[Id]) -> Vec<(EntityPath, Id, Id)> {
    let mut out: Vec<(EntityPath, Id, Id)> =
        after.placed_changes(before, touched).into_iter().map(|(p, was, _)| (p.path, p.part, was)).collect();
    out.sort_by_key(|(p, _, _)| format!("{p:?}"));
    out
}

#[test]
fn placed_changes_skip_only_what_is_shared() {
    let mut h = History::new(Document::new());
    let a = add(&mut h, cube(DVec3::ZERO, 100.0));
    let b = add(&mut h, cube(DVec3::X * 300.0, 100.0));
    let root = h.document().root();
    let asm = h.apply(Operation::Group { context: root, entities: vec![a], name: None }).unwrap().created[0];
    h.apply(Operation::Duplicate { context: root, entities: vec![asm], transform: DAffine3::from_translation(DVec3::Y * 300.0) }).unwrap();
    let before = h.document().clone();
    let component = before.resolve(&EntityPath::root(asm)).unwrap().component;
    let inner = before.module(component).unwrap().occurrences()[0].id;
    let part_b = before.resolve(&EntityPath::root(b)).unwrap().component;

    // Nothing changed: nothing found; a part named touched: each of its placements.
    assert!(before.placed_changes(&before, &[]).is_empty());
    assert_eq!(placed_changes_found(&before, &before, &[part_b]), placed_changes_by_path(&before, &before, &[part_b]));
    assert_eq!(placed_changes_found(&before, &before, &[part_b]).len(), 1);

    // The part inside the module stretched for all: both copies of the module — the
    // module itself the same, holding a changed part.
    let stretch = |scope| Operation::Stretch {
        context: vec![asm],
        occurrences: vec![inner],
        frame: DAffine3::IDENTITY,
        axis: DVec3::Z,
        cuts: vec![50.0],
        moves: vec![0.0, 40.0],
        scope,
        cutters: None,
    };
    for scope in [Scope::All, Scope::This] {
        h.apply(stretch(scope)).unwrap();
        let after = h.document();
        let found = placed_changes_found(after, &before, &[]);
        assert_eq!(found, placed_changes_by_path(after, &before, &[]), "{scope:?}");
        assert_eq!(found.len(), if scope == Scope::All { 2 } else { 1 }, "{scope:?}");
        h.undo();
    }

    // B moved: only it.
    h.apply(Operation::Transform { context: root, entities: vec![b], transform: DAffine3::from_translation(DVec3::Z) }).unwrap();
    let found = placed_changes_found(h.document(), &before, &[]);
    assert_eq!(found, placed_changes_by_path(h.document(), &before, &[]));
    assert_eq!(found.len(), 1);
}

/// An occurrence of `component`, for the module's own tests.
fn bare_occurrence(id: u64, component: Id) -> ComponentOccurrence {
    ComponentOccurrence::new(Id(id), component, DAffine3::IDENTITY)
}

#[test]
fn a_module_finds_its_occurrences_as_a_scan_does() {
    let scan = |a: &Module, id: Id| a.occurrences().iter().position(|o| o.id == id);
    let check = |a: &Module, what: &str| {
        // Every id there, some that are not; each asked often enough to build the index.
        for _ in 0..2 {
            for id in (0..400).map(Id) {
                assert_eq!(a.position(id), scan(a, id), "{what}: {id:?}");
                assert_eq!(a.occurrence(id).map(|o| o.id), scan(a, id).map(|_| id), "{what}");
            }
        }
    };
    let part = Id(10_000);
    let mut a = Module::new((0..200).map(|i| bare_occurrence(i * 2, part)).collect());
    check(&a, "built");
    a.occurrences_mut().retain(|o| o.id.0 % 3 != 0);
    check(&a, "some removed");
    a.occurrences_mut().insert(5, bare_occurrence(301, part));
    a.occurrences_mut().push(bare_occurrence(303, part));
    a.occurrences_mut().reverse();
    check(&a, "added, reordered");
    // A clone keeps the index; changing it leaves the original as it was.
    let mut b = a.clone();
    check(&b, "clone");
    b.occurrences_mut().truncate(10);
    check(&b, "clone cut");
    check(&a, "original");
    // A few: scanned, never indexed.
    let small = Module::new((0..5).map(|i| bare_occurrence(i, part)).collect());
    check(&small, "small");
}

#[test]
fn placements_are_counted_over_the_distinct_modules() {
    // The counts every path gives, one by one.
    fn by_path(doc: &Document, component: Id, placed: &mut std::collections::HashMap<Id, usize>) {
        let Ok(a) = doc.module(component) else { return };
        for o in a.occurrences() {
            *placed.entry(o.component).or_default() += 1;
            by_path(doc, o.component, placed);
        }
    }
    // Parts in runs and apart, a module copied three times holding another twice.
    let mut h = History::new(Document::new());
    let root = h.document().root();
    let a = add(&mut h, cube(DVec3::ZERO, 10.0));
    let b = add(&mut h, cube(DVec3::X * 20.0, 10.0));
    let step = DAffine3::from_translation(DVec3::Y * 20.0);
    h.apply(Operation::Array { context: root, entities: vec![a], step, count: 4 }).unwrap();
    let c = add(&mut h, cube(DVec3::X * 40.0, 10.0));
    h.apply(Operation::Array { context: root, entities: vec![b], step, count: 2 }).unwrap();
    let inner = h.apply(Operation::Group { context: root, entities: vec![a, c], name: None }).unwrap().created[0];
    h.apply(Operation::Duplicate { context: root, entities: vec![inner], transform: step }).unwrap();
    let outer = h.apply(Operation::Group { context: root, entities: vec![inner, b], name: None }).unwrap().created[0];
    h.apply(Operation::Array { context: root, entities: vec![outer], step: DAffine3::from_translation(DVec3::Z * 50.0), count: 2 })
        .unwrap();
    let doc = h.document();
    let (mut fast, mut slow) = (crate::FastMap::default(), std::collections::HashMap::new());
    doc.count_placed(doc.root(), &mut fast);
    by_path(doc, doc.root(), &mut slow);
    assert_eq!(fast.into_iter().collect::<std::collections::HashMap<_, _>>(), slow);
    assert!(slow.values().any(|n| *n >= 6), "{slow:?}");
}

#[test]
fn operations_at_a_path_reach_one_copy_when_made_unique_and_batch_in_one_step() {
    let mut h = History::new(Document::new());
    let root = h.document().root();
    let a = add(&mut h, cube(DVec3::ZERO, 10.0));
    let b = add(&mut h, cube(DVec3::new(20.0, 0.0, 0.0), 10.0));
    let g = h.apply(Operation::Group { context: root, entities: vec![a, b], name: None }).unwrap().created[0];
    // A second copy of the module, 100 further.
    let t = DAffine3::from_translation(DVec3::new(100.0, 0.0, 0.0));
    let g2 = h.apply(Operation::Duplicate { context: root, entities: vec![g], transform: t }).unwrap().created[0];
    let x = |h: &History, path: EntityPath| world_bounds(h.document(), &path).0.x;
    let up = DAffine3::from_translation(DVec3::new(0.0, 0.0, 50.0));

    // At the path, without making unique: the module's definition changes, both copies.
    let moved = |entities| Box::new(Operation::Transform { context: Id(0), entities, transform: up });
    h.apply(Operation::At { parent: vec![g], unique: false, op: moved(vec![a]) }).unwrap();
    let z = |h: &History, path: EntityPath| world_bounds(h.document(), &path).0.z;
    assert!((z(&h, EntityPath::new(vec![g], a)) - 50.0).abs() < 1e-9);
    assert!((z(&h, EntityPath::new(vec![g2], a)) - 50.0).abs() < 1e-9);
    h.undo();

    // Made unique: only the copy reached moves; one undo step, the batch too.
    let steps = h.revision();
    let batch = Operation::Batch(vec![
        Operation::At { parent: vec![g2], unique: true, op: moved(vec![a]) },
        Operation::At { parent: vec![g2], unique: true, op: moved(vec![b]) },
    ]);
    h.apply(batch).unwrap();
    assert!(z(&h, EntityPath::new(vec![g], a)).abs() < 1e-9);
    assert!((z(&h, EntityPath::new(vec![g2], a)) - 50.0).abs() < 1e-9);
    assert!((z(&h, EntityPath::new(vec![g2], b)) - 50.0).abs() < 1e-9);
    assert!((x(&h, EntityPath::new(vec![g2], b)) - 120.0).abs() < 1e-9);
    assert_ne!(occ(h.document(), &EntityPath::root(g)).component, occ(h.document(), &EntityPath::root(g2)).component);
    h.undo();
    assert_eq!(h.revision(), steps);
    assert!(z(&h, EntityPath::new(vec![g2], a)).abs() < 1e-9);

    // Only operations on occurrences of a context go at a path.
    let renamed = Box::new(Operation::RenameComponent { component: root, name: "x".into() });
    assert!(h.apply(Operation::At { parent: vec![g], unique: false, op: renamed }).is_err());
}
