//! The components library: counted, purged, deleted, replaced (docs/ui/components-library.md#managing).

use glam::{DAffine3, DVec3};

use crate::*;

use super::support::*;

/// A document with two parts A and B, an assembly holding A twice and B once, placed twice at
/// the root, and A once more at the root: (root occurrence of A, the assembly's two
/// occurrences, the assembly, part A, part B).
fn library() -> (History, Id, Vec<Id>, Id, Id, Id) {
    let mut h = History::new(Document::new());
    let root = h.document().root();
    let a = add(&mut h, cube(DVec3::ZERO, 10.0));
    let a2 = h
        .apply(Operation::Duplicate { context: root, entities: vec![a], transform: DAffine3::from_translation(DVec3::X * 20.0) })
        .unwrap()
        .created[0];
    let b = add(&mut h, cube(DVec3::new(0.0, 40.0, 0.0), 5.0));
    let g = h.apply(Operation::MakeAssembly { context: root, entities: vec![a, a2, b], name: None }).unwrap().created[0];
    let g2 = h
        .apply(Operation::Duplicate { context: root, entities: vec![g], transform: DAffine3::from_translation(DVec3::Y * 100.0) })
        .unwrap()
        .created[0];
    let doc = h.document();
    let asm = occ(doc, &EntityPath::root(g)).component;
    let (pa, pb) = (occ(doc, &EntityPath::new(vec![g], a)).component, occ(doc, &EntityPath::new(vec![g], b)).component);
    let a3 = h.apply(Operation::PlaceOccurrence { context: root, component: pa, transform: DAffine3::IDENTITY }).unwrap().created[0];
    (h, a3, vec![g, g2], asm, pa, pb)
}

#[test]
fn counts_in_the_model_multiply_down_the_assemblies() {
    let (mut h, _, _, asm, pa, pb) = library();
    let counts = h.document().counts_in_model();
    assert_eq!((counts[&asm], counts[&pa], counts[&pb]), (2, 5, 2), "A: 2 × 2 in the assemblies + 1 at the root");
    assert_eq!(counts[&h.document().root()], 1);

    // A part placed nowhere is not in the model, nor what an unused assembly holds.
    let root = h.document().root();
    h.apply(Operation::RenameComponent { component: asm, name: "Caisson".into() }).unwrap();
    let placed: Vec<Id> = h.document().root_assembly().occurrences().iter().filter(|o| o.component == asm).map(|o| o.id).collect();
    h.apply(Operation::Delete { context: root, entities: placed }).unwrap();
    let counts = h.document().counts_in_model();
    assert!(h.document().component(asm).is_ok(), "kept while unused");
    assert!(!counts.contains_key(&asm) && !counts.contains_key(&pb));
    assert_eq!(counts[&pa], 1, "the root's occurrence of A");
}

#[test]
fn purging_drops_what_the_model_does_not_place_the_named_too() {
    let (mut h, a3, _, asm, pa, pb) = library();
    let root = h.document().root();
    h.apply(Operation::RenameComponent { component: asm, name: "Caisson".into() }).unwrap();
    h.apply(Operation::RenameComponent { component: pb, name: "Fond".into() }).unwrap();
    let placed: Vec<Id> = h.document().root_assembly().occurrences().iter().filter(|o| o.component == asm).map(|o| o.id).collect();
    h.apply(Operation::Delete { context: root, entities: placed }).unwrap();
    assert!(h.document().component(asm).is_ok() && h.document().component(pb).is_ok());

    h.apply(Operation::PurgeUnused).unwrap();
    let doc = h.document();
    assert!(doc.component(asm).is_err() && doc.component(pb).is_err(), "the named assembly and the named part in it");
    assert!(doc.component(pa).is_ok(), "A is still placed at the root");
    assert_eq!(occ(doc, &EntityPath::root(a3)).component, pa);
    assert!(h.undo());
    assert!(h.document().component(asm).is_ok() && h.document().component(pb).is_ok());
}

#[test]
fn deleting_a_component_takes_all_its_occurrences() {
    let (mut h, a3, groups, asm, pa, pb) = library();
    let root = h.document().root();
    assert!(matches!(h.apply(Operation::DeleteComponent { component: root }), Err(Error::Invalid(Refusal::RootDeleted))));

    h.apply(Operation::DeleteComponent { component: pa }).unwrap();
    let doc = h.document();
    assert!(doc.component(pa).is_err());
    assert!(doc.resolve(&EntityPath::root(a3)).is_err(), "the root's occurrence too");
    assert_eq!(doc.assembly(asm).unwrap().occurrences().len(), 1, "B left in the assembly");
    assert_eq!(doc.counts_in_model()[&pb], 2);
    assert!(h.undo());
    assert_eq!(h.document().counts_in_model()[&pa], 5);

    // An assembly: its occurrences go, its parts stay (B unused now).
    h.apply(Operation::DeleteComponent { component: asm }).unwrap();
    let doc = h.document();
    assert!(groups.iter().all(|g| doc.resolve(&EntityPath::root(*g)).is_err()));
    assert!(doc.component(asm).is_err() && doc.component(pb).is_ok());
    assert!(!doc.counts_in_model().contains_key(&pb));
    assert_eq!(doc.counts_in_model()[&pa], 1);
}

#[test]
fn replacing_occurrences_keeps_their_placement_name_and_visibility() {
    let (mut h, a3, groups, asm, pa, pb) = library();
    let root = h.document().root();
    h.apply(Operation::RenameOccurrence { context: root, occurrence: a3, name: "Gauche".into() }).unwrap();
    h.apply(Operation::SetHidden { context: root, entities: vec![a3], hidden: true }).unwrap();
    let before = occ(h.document(), &EntityPath::root(a3));

    h.apply(Operation::ReplaceOccurrences { context: root, entities: vec![a3], component: pb }).unwrap();
    let after = occ(h.document(), &EntityPath::root(a3));
    assert_eq!(after.component, pb);
    assert_eq!(Occurrence { component: before.component, ..after }, before, "all but its component kept");
    assert!(h.document().component(pa).is_ok(), "A still in the assemblies");

    // No assembly into itself; the model is not placed.
    let b_in_g = h.document().assembly(asm).unwrap().occurrences().iter().find(|o| o.component == pb).unwrap().id;
    assert!(matches!(h.apply(Operation::ReplaceOccurrences { context: asm, entities: vec![b_in_g], component: asm }), Err(Error::Cycle)));
    assert!(h.apply(Operation::ReplaceOccurrences { context: root, entities: vec![a3], component: root }).is_err());

    // At depth, through the assembly placed twice: both copies change (`unique` off), and the
    // part A left unused stays.
    let in_g: Vec<Id> = h.document().assembly(asm).unwrap().occurrences().iter().filter(|o| o.component == pa).map(|o| o.id).collect();
    let op = Operation::ReplaceOccurrences { context: root, entities: in_g, component: pb };
    h.apply(Operation::At { parent: vec![groups[0]], unique: false, op: Box::new(op) }).unwrap();
    let doc = h.document();
    assert!(doc.component(pa).is_ok() && !doc.counts_in_model().contains_key(&pa), "A unused, kept");
    assert_eq!(doc.counts_in_model()[&pb], 7, "3 in each assembly + the root's");
}
