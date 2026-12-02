//! Materials, paint and textures (docs/decisions/0057-materials-on-the-definition-typed-sources.md,
//! docs/render/look.md#textures, docs/io/file-format.md).

use std::sync::Arc;

use glam::{DAffine3, DVec3};

use crate::*;

use super::file::{rezip, unzip};
use super::paste::paste;
use super::props::set_props;
use super::support::*;

#[test]
fn materials_paint_parts_assemblies_and_faces() {
    let mut h = History::new(Document::new());
    let root = h.document().root();
    let a = add(&mut h, cube(DVec3::ZERO, 10.0));
    let b = add(&mut h, cube(DVec3::new(20.0, 0.0, 0.0), 10.0));
    let oak = h
        .apply(Operation::AddMaterial { name: "Chêne".into(), color: [180, 140, 90], kind: Default::default(), spec: None })
        .unwrap()
        .material
        .unwrap();
    let walnut = h
        .apply(Operation::AddMaterial { name: "Noyer".into(), color: [90, 60, 40], kind: Default::default(), spec: None })
        .unwrap()
        .material
        .unwrap();
    assert_eq!(h.document().materials().count(), 2);
    let paint = |targets: Vec<EntityPath>, material, scope| Operation::PaintParts { targets, layer: Family::Finish, material, scope };

    // A part painted: on its definition, the other part not.
    h.apply(paint(vec![EntityPath::root(a)], Some(oak), Scope::All)).unwrap();
    let placed = |h: &History, o: Id| h.document().placed_parts().into_iter().find(|p| p.path.entity == o).unwrap().shown().top();
    assert_eq!(placed(&h, a), Some(oak));
    assert_eq!(placed(&h, b), None);
    let part_a = h.document().root_assembly().occurrence(a).unwrap().component;
    assert_eq!(h.document().part(part_a).unwrap().finish, Some(oak));

    // An assembly painted paints every part below it, one painted too; it has none itself.
    let asm = h.apply(Operation::MakeAssembly { context: root, entities: vec![a, b], name: None }).unwrap().created[0];
    h.apply(paint(vec![EntityPath::root(asm)], Some(walnut), Scope::All)).unwrap();
    assert_eq!((placed(&h, a), placed(&h, b)), (Some(walnut), Some(walnut)));

    // A face of a part: kept by the part (every occurrence), refused past the last face.
    let part = h.document().placed_parts().into_iter().find(|p| p.path.entity == b).unwrap().part;
    h.apply(Operation::PaintFaces { part, faces: vec![0, 2], layer: Family::Finish, material: Some(oak) }).unwrap();
    assert_eq!(h.document().part(part).unwrap().faces.len(), 2);
    assert!(h.apply(Operation::PaintFaces { part, faces: vec![6], layer: Family::Finish, material: Some(oak) }).is_err());
    h.apply(Operation::PaintFaces { part, faces: vec![2], layer: Family::Finish, material: None }).unwrap();
    assert_eq!(h.document().part(part).unwrap().faces.keys().copied().collect::<Vec<_>>(), [0]);

    // Recolouring in a row is one step; the file keeps it all.
    let before = h.document().clone();
    h.apply(Operation::EditMaterial { material: oak, name: "Chêne".into(), color: [190, 150, 100] }).unwrap();
    h.apply(Operation::EditMaterial { material: oak, name: "Chêne".into(), color: [200, 160, 110] }).unwrap();
    assert_eq!(h.document().material(oak).unwrap().color, [200, 160, 110]);
    let back = Document::from_json(&h.document().to_json().unwrap()).unwrap();
    assert_eq!(&back, h.document());
    assert!(h.undo());
    assert_eq!(h.document(), &before, "both recolourings undo together");

    // Deleting a material unpaints what used it, parts and faces.
    h.apply(paint(vec![EntityPath::new(vec![asm], a)], Some(oak), Scope::All)).unwrap();
    h.apply(Operation::DeleteMaterial { material: oak }).unwrap();
    assert_eq!((placed(&h, a), placed(&h, b)), (None, Some(walnut)));
    assert!(h.document().part(part).unwrap().faces.is_empty());
    assert!(h.apply(paint(vec![EntityPath::root(asm)], Some(oak), Scope::All)).is_err());
}

#[test]
fn a_part_is_painted_on_its_definition_placed_or_not() {
    let mut h = History::new(Document::new());
    let root = h.document().root();
    let a = add(&mut h, cube(DVec3::ZERO, 10.0));
    let b = add(&mut h, cube(DVec3::splat(20.0), 5.0));
    let (pa, pb) = (occ(h.document(), &EntityPath::root(a)).component, occ(h.document(), &EntityPath::root(b)).component);
    let item = |h: &mut History, name: &str, kind| {
        h.apply(Operation::AddMaterial { name: name.into(), color: [1, 2, 3], kind, spec: None }).unwrap().material.unwrap()
    };
    let oak = item(&mut h, "Chêne massif", Some(MaterialKind::Solid));
    let paint = item(&mut h, "Peinture", None);
    // B placed nowhere: still painted, as the library's entity info does.
    h.apply(Operation::Delete { context: root, entities: vec![b] }).unwrap();
    let part = |h: &History, id| h.document().part(id).unwrap().clone();
    let count = h.document().components().count();
    h.apply(Operation::PaintPart { part: pb, layer: Family::Material, material: Some(oak) }).unwrap();
    assert_eq!(part(&h, pb).material, Some(oak));
    // Placed: every occurrence shows it, no copy made.
    h.apply(Operation::PlaceOccurrence { context: root, component: pa, transform: DAffine3::from_translation(DVec3::X * 50.0) }).unwrap();
    h.apply(Operation::PaintPart { part: pa, layer: Family::Material, material: Some(oak) }).unwrap();
    assert_eq!((part(&h, pa).material, h.document().components().count()), (Some(oak), count));
    h.apply(Operation::PaintPart { part: pa, layer: Family::Material, material: None }).unwrap();
    assert_eq!(part(&h, pa).material, None);
    // Each family to its layer; only a part.
    let refused = |r: Result<Outcome>| matches!(r, Err(Error::Invalid(Refusal::MaterialLayer)));
    assert!(refused(h.apply(Operation::PaintPart { part: pa, layer: Family::Material, material: Some(paint) })));
    assert!(refused(h.apply(Operation::PaintPart { part: pa, layer: Family::Covering, material: None })));
    assert!(h.apply(Operation::PaintPart { part: root, layer: Family::Material, material: None }).is_err());
}

#[test]
fn each_family_goes_to_its_layer_finishes_over_the_others() {
    let mut h = History::new(Document::new());
    let a = add(&mut h, cube(DVec3::ZERO, 10.0));
    let item = |h: &mut History, name: &str, kind| {
        h.apply(Operation::AddMaterial { name: name.into(), color: [1, 2, 3], kind, spec: None }).unwrap().material.unwrap()
    };
    let oak = item(&mut h, "Chêne massif", Some(MaterialKind::Solid));
    let veneer = item(&mut h, "Placage chêne", Some(MaterialKind::Veneer));
    let paint = item(&mut h, "Peinture", None);
    let families = |h: &History| [oak, veneer, paint].map(|m| h.document().material(m).unwrap().family());
    assert_eq!(families(&h), [Family::Material, Family::Covering, Family::Finish]);
    let part = h.document().root_assembly().occurrence(a).unwrap().component;
    let on_part = |layer, material| Operation::PaintParts { targets: vec![EntityPath::root(a)], layer, material, scope: Scope::All };
    let on_face = |layer, material| Operation::PaintFaces { part, faces: vec![0], layer, material };
    let refused = |r: Result<Outcome>| matches!(r, Err(Error::Invalid(Refusal::MaterialLayer)));

    // Each family to its layer; anywhere else, refused.
    h.apply(on_part(Family::Material, Some(oak))).unwrap();
    h.apply(on_face(Family::Covering, Some(veneer))).unwrap();
    assert!(refused(h.apply(on_part(Family::Finish, Some(oak)))));
    assert!(refused(h.apply(on_part(Family::Material, Some(veneer)))));
    assert!(refused(h.apply(on_face(Family::Covering, Some(oak)))));
    assert!(refused(h.apply(on_face(Family::Finish, Some(veneer)))));
    assert!(refused(h.apply(on_part(Family::Covering, None))), "no covering on a part");
    assert!(refused(h.apply(on_face(Family::Material, None))), "no material on a face");

    // Seen: the finish over the material, a face's finish over its covering.
    let p = |h: &History| h.document().part(part).unwrap().clone();
    assert_eq!((p(&h).shown().top(), p(&h).faces_shown().get(&0).and_then(|s| s.top())), (Some(oak), Some(veneer)));
    h.apply(on_part(Family::Finish, Some(paint))).unwrap();
    h.apply(on_face(Family::Finish, Some(paint))).unwrap();
    assert_eq!(
        (p(&h).material, p(&h).shown().top(), p(&h).faces_shown().get(&0).and_then(|s| s.top())),
        (Some(oak), Some(paint), Some(paint))
    );
    h.apply(on_part(Family::Finish, None)).unwrap();
    assert_eq!(p(&h).shown().top(), Some(oak), "the finish taken off: the material again");

    // A type changes within its family only.
    h.apply(Operation::SetMaterialKind { material: oak, kind: MaterialKind::Sheet, defaults: None }).unwrap();
    assert_eq!(h.document().material(oak).unwrap().kind(), MaterialKind::Sheet);
    assert!(refused(h.apply(Operation::SetMaterialKind { material: oak, kind: MaterialKind::Edge, defaults: None })));
    assert!(refused(h.apply(Operation::SetMaterialKind { material: paint, kind: MaterialKind::Solid, defaults: None })));

    // A table per family in the file, each item with a type of its family's; one without is
    // not read.
    let json = h.document().to_json().unwrap();
    for key in ["\"materials\":", "\"coverings\":", "\"finishes\":"] {
        assert!(json.contains(key), "{key}");
    }
    assert_eq!(&Document::from_json(&json).unwrap(), h.document());
    assert!(Document::from_json(&json.replace("\"type\":\"sheet\"", "\"type\":\"coat\"")).is_err());
}

#[test]
fn a_source_is_kept_by_the_file_and_the_copies() {
    let mut h = History::new(Document::new());
    let root = h.document().root();
    let a = h
        .apply(Operation::AddPrimitive { context: root, primitive: cube(DVec3::ZERO, 10.0), placement: DAffine3::IDENTITY, material: None })
        .unwrap()
        .created[0];
    h.apply(Operation::Duplicate { context: root, entities: vec![a], transform: DAffine3::from_translation(DVec3::X * 20.0) }).unwrap();
    let occurrences = h.document().assembly(root).unwrap().occurrences().iter().map(|o| (o.id, o.component)).collect::<Vec<_>>();
    let part = occurrences[0].1;
    h.apply(Operation::SetSource { component: part, source: Source::Bought }).unwrap();
    let doc = Document::from_file(&h.document().to_file().unwrap()).unwrap();
    assert_eq!(doc.component(part).unwrap().source, Source::Bought, "saved");
    h.apply(Operation::MakeUnique { context: root, occurrence: occurrences[1].0 }).unwrap();
    let copy = h.document().assembly(root).unwrap().occurrence(occurrences[1].0).unwrap().component;
    assert_ne!(copy, part);
    assert_eq!(h.document().component(copy).unwrap().source, Source::Bought, "a copy comes from where its part does");
}

#[test]
fn sequences_lay_coats_of_the_catalog_which_leave_them_when_deleted() {
    let mut h = History::new(Document::new());
    let a = add(&mut h, cube(DVec3::ZERO, 10.0));
    let item = |h: &mut History, name: &str, kind| {
        h.apply(Operation::AddMaterial { name: name.into(), color: [9, 9, 9], kind, spec: None }).unwrap().material.unwrap()
    };
    let stain = item(&mut h, "Teinte noyer", None);
    let varnish = item(&mut h, "Vernis ambré", Some(MaterialKind::Coat));
    let sequence = item(&mut h, "Noyer verni", Some(MaterialKind::Sequence));
    let oak = item(&mut h, "Chêne", Some(MaterialKind::Solid));
    let refused = |r: Result<Outcome>| matches!(r, Err(Error::Invalid(Refusal::MaterialLayer)));
    assert_eq!(h.document().material(stain).unwrap().kind(), MaterialKind::Coat, "a coat by default");

    // A coat's blend and intensity; dragging it merges into one step.
    h.apply(Operation::SetCoat { material: stain, blend: BlendMode::Tint, intensity: 0.4 }).unwrap();
    h.apply(Operation::SetCoat { material: stain, blend: BlendMode::Tint, intensity: 0.6 }).unwrap();
    assert_eq!(h.document().material(stain).unwrap().coat(), Some((BlendMode::Tint, 0.6)));
    assert!(refused(h.apply(Operation::SetCoat { material: stain, blend: BlendMode::Cover, intensity: 1.5 })));
    assert!(refused(h.apply(Operation::SetCoat { material: sequence, blend: BlendMode::Cover, intensity: 1.0 })));

    // A sequence lays coats, twice the same if need be; never a sequence nor a material.
    h.apply(Operation::SetCoats { material: sequence, coats: vec![stain, varnish, varnish] }).unwrap();
    assert!(refused(h.apply(Operation::SetCoats { material: sequence, coats: vec![sequence] })));
    assert!(refused(h.apply(Operation::SetCoats { material: sequence, coats: vec![oak] })));
    assert!(refused(h.apply(Operation::SetCoats { material: stain, coats: vec![varnish] })), "a coat lays none");
    let ids = |h: &History| h.document().coats_of(sequence).into_iter().map(|(id, _)| id).collect::<Vec<_>>();
    assert_eq!(ids(&h), [stain, varnish, varnish]);
    assert_eq!(h.document().sequences_with(varnish), [sequence]);

    // Laid on a part: the sequence and its coats count as used, kept by the purge.
    let paint =
        Operation::PaintParts { targets: vec![EntityPath::root(a)], layer: Family::Finish, material: Some(sequence), scope: Scope::All };
    h.apply(paint).unwrap();
    h.apply(Operation::PurgeMaterials).unwrap();
    for m in [stain, varnish, sequence] {
        assert!(h.document().material(m).is_ok());
    }
    assert!(h.document().material(oak).is_err(), "unused: purged");

    // A file keeps it all; a material file brings a sequence's coats along.
    assert_eq!(&Document::from_json(&h.document().to_json().unwrap()).unwrap(), h.document());
    let alone = h.document().materials_fragment(&[sequence]).unwrap();
    assert_eq!(alone.materials().count(), 3);
    let (_, s) = alone.materials().find(|(_, m)| m.is_sequence()).unwrap();
    assert_eq!(s.coats().len(), 3);
    assert!(s.coats().iter().all(|c| alone.material(*c).is_ok()));

    // Deleted, a coat leaves the sequences laying it.
    h.apply(Operation::DeleteMaterial { material: varnish }).unwrap();
    assert_eq!(ids(&h), [stain]);
}

#[test]
fn painting_only_these_copies_makes_their_parts_unique() {
    let mut h = History::new(Document::new());
    let root = h.document().root();
    let a = add(&mut h, cube(DVec3::ZERO, 10.0));
    let b = add(&mut h, cube(DVec3::new(20.0, 0.0, 0.0), 10.0));
    let asm = h.apply(Operation::MakeAssembly { context: root, entities: vec![a, b], name: None }).unwrap().created[0];
    let t = DAffine3::from_translation(DVec3::Y * 50.0);
    let copy = h.apply(Operation::Duplicate { context: root, entities: vec![asm], transform: t }).unwrap().created[0];
    let oak = h
        .apply(Operation::AddMaterial { name: "Chêne".into(), color: [180, 140, 90], kind: Default::default(), spec: None })
        .unwrap()
        .material
        .unwrap();
    let parts = |h: &History| h.document().components().filter(|c| c.is_part()).count();
    let material = |h: &History, p: EntityPath| h.document().resolve_part(&p).unwrap().1.finish;
    assert_eq!(parts(&h), 2);

    // « Only this one » on one copy of the assembly: it and its parts made its own.
    let paint = |targets, scope| Operation::PaintParts { targets, layer: Family::Finish, material: Some(oak), scope };
    h.apply(paint(vec![EntityPath::root(copy)], Scope::This)).unwrap();
    assert_eq!(parts(&h), 4);
    assert_eq!((material(&h, EntityPath::new(vec![copy], a)), material(&h, EntityPath::new(vec![copy], b))), (Some(oak), Some(oak)));
    assert_eq!(material(&h, EntityPath::new(vec![asm], a)), None, "the other copy left as it was");
    assert!(h.undo());

    // Every placement of a part painted: the part itself, no copy.
    h.apply(paint(vec![EntityPath::new(vec![asm], a), EntityPath::new(vec![copy], a)], Scope::This)).unwrap();
    assert_eq!(parts(&h), 2);
    assert_eq!(material(&h, EntityPath::new(vec![asm], a)), Some(oak));
    assert!(h.undo());

    // One part of one copy: that copy of the assembly made its own, a copy of the part alone.
    h.apply(paint(vec![EntityPath::new(vec![copy], a)], Scope::This)).unwrap();
    assert_eq!(parts(&h), 3);
    assert_eq!(material(&h, EntityPath::new(vec![copy], b)), None);
    let doc = h.document();
    let shared = |o: Id| {
        (doc.resolve(&EntityPath::new(vec![asm], o)).unwrap().component, doc.resolve(&EntityPath::new(vec![copy], o)).unwrap().component)
    };
    assert_eq!(shared(b).0, shared(b).1, "b still one part");
}

/// Bytes a PNG starts with, then `seed`: an image as far as the model goes (it does not decode).
fn png(seed: u8) -> Asset {
    Asset::new([&b"\x89PNG\r\n\x1a\n"[..], &[seed; 64]].concat()).unwrap()
}

fn texture(image: &Asset) -> Texture {
    Texture { image: image.id(), size: [600.0, 300.0], rotation: 0.0 }
}

#[test]
fn a_textured_material_takes_its_image_mean_colour_and_keeps_it() {
    let mut h = History::new(Document::new());
    let oak = h
        .apply(Operation::AddMaterial { name: "Chêne".into(), color: [180, 140, 90], kind: Some(MaterialKind::Solid), spec: None })
        .unwrap()
        .material
        .unwrap();
    let image = png(1);
    let set =
        Operation::SetTexture { material: oak, texture: Some(texture(&image)), image: Some(image.clone()), color: Some([10, 20, 30]) };
    h.apply(set).unwrap();
    assert_eq!(h.document().material(oak).unwrap().color, [10, 20, 30], "the image's mean");
    // Renamed: its colour not edited while it has a texture.
    h.apply(Operation::EditMaterial { material: oak, name: "Chêne clair".into(), color: [255, 0, 0] }).unwrap();
    let m = h.document().material(oak).unwrap();
    assert_eq!((m.name.as_str(), m.color), ("Chêne clair", [10, 20, 30]));
    // Its texture taken off: the mean stays, edited again.
    h.apply(Operation::SetTexture { material: oak, texture: None, image: None, color: Some([1, 1, 1]) }).unwrap();
    assert_eq!(h.document().material(oak).unwrap().color, [10, 20, 30]);
    h.apply(Operation::EditMaterial { material: oak, name: "Chêne clair".into(), color: [255, 0, 0] }).unwrap();
    assert_eq!(h.document().material(oak).unwrap().color, [255, 0, 0]);
}

#[test]
fn textures_are_stored_once_and_saved() {
    let mut h = History::new(Document::new());
    let oak = h
        .apply(Operation::AddMaterial { name: "Chêne".into(), color: [180, 140, 90], kind: Some(MaterialKind::Solid), spec: None })
        .unwrap()
        .material
        .unwrap();
    let walnut = h
        .apply(Operation::AddMaterial { name: "Noyer".into(), color: [90, 60, 40], kind: Some(MaterialKind::Solid), spec: None })
        .unwrap()
        .material
        .unwrap();
    let image = png(1);
    h.apply(Operation::SetTexture { material: oak, texture: Some(texture(&image)), image: Some(image.clone()), color: None }).unwrap();
    // The same image for another: no bytes again.
    h.apply(Operation::SetTexture { material: walnut, texture: Some(texture(&image)), image: None, color: None }).unwrap();
    assert_eq!(h.document().asset(&image.id()), Some(&image));

    let doc = h.document();
    let file = doc.to_file().unwrap();
    assert_eq!(Document::from_file(&file).unwrap(), *doc);
    let entries = unzip(&file);
    let images: Vec<_> = entries.keys().filter(|k| k.starts_with("textures/")).collect();
    assert_eq!(images, [&format!("textures/{}.png", image.id())]);
    assert_eq!(&entries[images[0]][..], &image.bytes[..]);
    let document = String::from_utf8(entries["document.json"].clone()).unwrap();
    assert!(document.contains(&format!(r#""{}": "png""#, image.id())), "{document}");
    // Inline in the one JSON.
    assert_eq!(Document::from_json(&doc.to_json().unwrap()).unwrap(), *doc);
    // Its image missing, refused.
    let mut without = entries.clone();
    without.remove(images[0]);
    assert!(Document::from_file(&rezip(&without)).is_err());

    // Refused: an image the document does not have, a size not positive.
    let other = png(2);
    let refused = |op| matches!(h.document().prepare(&op), Err(Error::Invalid(Refusal::BadTexture)));
    assert!(refused(Operation::SetTexture { material: oak, texture: Some(texture(&other)), image: None, color: None }));
    let flat = Texture { size: [0.0, 300.0], ..texture(&image) };
    assert!(refused(Operation::SetTexture { material: oak, texture: Some(flat), image: None, color: None }));
    assert!(Asset::new(b"GIF89a....".to_vec()).is_none());
    assert_eq!(Asset::new(b"\xFF\xD8\xFF\xE0rest".to_vec()).unwrap().kind, ImageKind::Jpeg);

    // Used by none, the image goes.
    h.apply(Operation::SetTexture { material: oak, texture: None, image: None, color: None }).unwrap();
    assert!(h.document().asset(&image.id()).is_some());
    h.apply(Operation::DeleteMaterial { material: walnut }).unwrap();
    assert!(h.document().asset(&image.id()).is_none());
    assert!(!unzip(&h.document().to_file().unwrap()).keys().any(|k| k.starts_with("textures/")));
}

#[test]
fn a_finish_has_no_texture() {
    let mut h = History::new(Document::new());
    let add = |h: &mut History, kind| {
        h.apply(Operation::AddMaterial { name: "Teinte".into(), color: [120, 80, 40], kind, spec: None }).unwrap().material.unwrap()
    };
    let coat = add(&mut h, Some(MaterialKind::Coat));
    let image = png(1);
    let set = |material| Operation::SetTexture { material, texture: Some(texture(&image)), image: Some(image.clone()), color: None };
    assert!(matches!(h.document().prepare(&set(coat)), Err(Error::Invalid(Refusal::FinishTexture))));
    // Taking none off is no change, and allowed.
    h.apply(Operation::SetTexture { material: coat, texture: None, image: None, color: None }).unwrap();

    // A file's finish with a texture is read without it, its image dropped.
    let mut h = History::new(Document::new());
    let oak = add(&mut h, Some(MaterialKind::Solid));
    h.apply(set(oak)).unwrap();
    let json = h.document().to_json().unwrap();
    let key = r#""materials":{"#;
    assert_eq!(json.matches(key).count(), 1, "{json}");
    let read = Document::from_json(&json.replace(key, r#""finishes":{"#).replace(r#""type":"solid""#, r#""type":"coat""#)).unwrap();
    let m = read.material(oak).unwrap();
    assert_eq!((m.family(), m.texture(), m.color), (Family::Finish, None, [120, 80, 40]));
    assert!(read.asset(&image.id()).is_none());
}

#[test]
fn materials_files_export_and_import() {
    let mut src = History::new(Document::new());
    let oak = src
        .apply(Operation::AddMaterial { name: "Chêne".into(), color: [180, 140, 90], kind: Some(MaterialKind::Solid), spec: None })
        .unwrap()
        .material
        .unwrap();
    src.apply(Operation::AddMaterial { name: "Noyer".into(), color: [90, 60, 40], kind: Some(MaterialKind::Solid), spec: None }).unwrap();
    let image = png(7);
    src.apply(Operation::SetTexture { material: oak, texture: Some(texture(&image)), image: Some(image.clone()), color: None }).unwrap();
    src.apply(Operation::SetPropDef { key: "user.densite".into(), def: Some(PropDef::new(ValueKind::Real)) }).unwrap();
    src.apply(set_props(PropTarget::Material(oak), &[("user.densite", Some(Value::Real(0.7)))])).unwrap();
    let a = add(&mut src, cube(DVec3::ZERO, 10.0));
    src.apply(Operation::PaintParts {
        targets: vec![EntityPath::root(a)],
        layer: Family::Material,
        material: Some(oak),
        scope: Scope::All,
    })
    .unwrap();

    // Oak alone: a document without geometry, its image and the definitions with it.
    let file = src.document().materials_file(&[oak]).unwrap();
    let (mats, content) = Document::read_file(&file).unwrap();
    assert_eq!(content, Content::Materials);
    assert_eq!(mats.materials().map(|(_, m)| m.name.as_str()).collect::<Vec<_>>(), ["Chêne"]);
    assert_eq!(mats.asset(&image.id()), Some(&image));
    assert!(mats.prop_defs().contains_key("user.densite"));
    assert_eq!(mats.components().count(), 0, "no component but its root");
    assert!(matches!(Document::from_file(&file), Err(Error::File(FileError::MaterialsOnly))));
    assert!(src.document().materials_file(&[Id(999)]).is_err());

    // Imported elsewhere: the material, its texture, its image, its properties; once.
    let mut dst = History::new(Document::new());
    let fragment = Arc::new(mats);
    dst.apply(Operation::ImportMaterials { fragment: fragment.clone() }).unwrap();
    dst.apply(Operation::ImportMaterials { fragment: fragment.clone() }).unwrap();
    let imported: Vec<_> = dst.document().materials().map(|(_, m)| m.clone()).collect();
    assert_eq!(imported.len(), 1);
    assert_eq!(imported[0].texture(), Some(&texture(&image)));
    assert_eq!(imported[0].props.get("user.densite"), Some(&Value::Real(0.7)));
    assert_eq!(dst.document().asset(&image.id()), Some(&image));
    let doc = dst.document();
    assert_eq!(Document::from_file(&doc.to_file().unwrap()).unwrap(), *doc);
    assert!(dst.document().prepare(&Operation::ImportMaterials { fragment: Arc::new(Document::new()) }).is_err());

    // A part painted with it, pasted into another document: the image goes along.
    let copied = Arc::new(src.document().entities_fragment(&[], &[a]).unwrap());
    assert!(copied.asset(&image.id()).is_some());
    let mut other = History::new(Document::new());
    let root = other.document().root();
    paste(&mut other, root, &copied, DAffine3::IDENTITY, false);
    assert_eq!(other.document().asset(&image.id()), Some(&image));
    let doc = other.document();
    assert_eq!(Document::from_file(&doc.to_file().unwrap()).unwrap(), *doc);
}

#[test]
fn materials_are_counted_per_placed_part_and_purged_when_nothing_refers_to_them() {
    let mut h = History::new(Document::new());
    let root = h.document().root();
    let add = |h: &mut History, name: &str| {
        h.apply(Operation::AddMaterial { name: name.into(), color: [1, 2, 3], kind: Default::default(), spec: None }).unwrap();
        h.document().materials().find(|(_, m)| m.name == name).unwrap().0
    };
    let (oak, ash, free) = (add(&mut h, "oak"), add(&mut h, "ash"), add(&mut h, "free"));
    let primitive = Primitive::Box { origin: DVec3::ZERO, size: DVec3::splat(10.0) };
    let part =
        h.apply(Operation::AddPrimitive { context: root, primitive, placement: DAffine3::IDENTITY, material: Some(oak) }).unwrap().created
            [0];
    let assembly = h.apply(Operation::MakeAssembly { context: root, entities: vec![part], name: Some("A".into()) }).unwrap().created[0];
    let definition = h.document().root_assembly().occurrence(assembly).unwrap().component;
    h.apply(Operation::PlaceOccurrence { context: root, component: definition, transform: DAffine3::IDENTITY }).unwrap();
    let counts = h.document().material_counts();
    assert_eq!(counts.get(&oak), Some(&2), "one part, through two assemblies");
    assert!(!counts.contains_key(&ash) && !counts.contains_key(&free));
    h.apply(Operation::PurgeMaterials).unwrap();
    assert!(h.document().material(oak).is_ok(), "referred to: kept");
    assert!(h.document().material(ash).is_err() && h.document().material(free).is_err());
}

#[test]
fn a_types_values_are_its_own_checked_and_carried_over() {
    let mut h = History::new(Document::new());
    let add = |h: &mut History, name: &str, kind| {
        h.apply(Operation::AddMaterial { name: name.into(), color: [1, 2, 3], kind: Some(kind), spec: None }).unwrap().material.unwrap()
    };
    let birch = add(&mut h, "CP Bouleau", MaterialKind::Sheet);
    let spec = |h: &History, id| h.document().material(id).unwrap().spec.type_spec();
    let sheet = |thicknesses: Vec<f64>, formats: Vec<[f64; 2]>| {
        TypeSpec::Material(MaterialSpec::Sheet {
            thicknesses,
            formats,
            allowances: Allowance2 { length: 10.0, width: 5.0 },
            directed: true,
        })
    };

    // Set, sorted, each once; typing in a row is one step.
    h.apply(Operation::SetMaterialSpec { material: birch, spec: sheet(vec![18.0], vec![]) }).unwrap();
    h.apply(Operation::SetMaterialSpec { material: birch, spec: sheet(vec![18.0, 9.0, 18.0], vec![[2500.0, 1250.0], [2440.0, 1220.0]]) })
        .unwrap();
    assert_eq!(spec(&h, birch), sheet(vec![9.0, 18.0], vec![[2440.0, 1220.0], [2500.0, 1250.0]]));
    assert!(h.undo());
    assert_eq!(spec(&h, birch), TypeSpec::of_kind(MaterialKind::Sheet), "one step");
    assert!(h.redo());

    // Refused: a length not positive, an allowance negative, another family's type.
    let bad = |r: Result<Outcome>| matches!(r, Err(Error::Invalid(Refusal::BadMaterialSpec)));
    assert!(bad(h.apply(Operation::SetMaterialSpec { material: birch, spec: sheet(vec![0.0], vec![]) })));
    assert!(bad(h.apply(Operation::SetMaterialSpec { material: birch, spec: sheet(vec![], vec![[f64::NAN, 1.0]]) })));
    let negative = TypeSpec::Material(MaterialSpec::Profile { sections: vec![], lengths: vec![], allowance: -1.0 });
    assert!(bad(h.apply(Operation::SetMaterialSpec { material: birch, spec: negative })));
    let veneer = TypeSpec::of_kind(MaterialKind::Veneer);
    assert!(matches!(h.apply(Operation::SetMaterialSpec { material: birch, spec: veneer }), Err(Error::Invalid(Refusal::MaterialLayer))));

    // A new item from given values: its type theirs.
    let oak = h
        .apply(Operation::AddMaterial { name: "Chêne".into(), color: [1, 2, 3], kind: None, spec: Some(sheet(vec![22.0, 19.0], vec![])) })
        .unwrap()
        .material
        .unwrap();
    assert_eq!(spec(&h, oak), sheet(vec![19.0, 22.0], vec![]));

    // A type change keeps what means the same: thicknesses, the direction, the length and
    // width allowances into solid wood; only the length allowance into a profile.
    h.apply(Operation::SetMaterialKind { material: birch, kind: MaterialKind::Solid, defaults: None }).unwrap();
    let solid = TypeSpec::Material(MaterialSpec::Solid {
        thicknesses: vec![9.0, 18.0],
        allowances: Allowance3 { length: 10.0, width: 5.0, thickness: 0.0 },
        directed: true,
    });
    assert_eq!(spec(&h, birch), solid);
    h.apply(Operation::SetMaterialKind { material: birch, kind: MaterialKind::Profile, defaults: None }).unwrap();
    assert_eq!(spec(&h, birch), TypeSpec::Material(MaterialSpec::Profile { sections: vec![], lengths: vec![], allowance: 10.0 }));
    assert!(h.undo());
    assert_eq!(spec(&h, birch), solid, "the undo brings back what was dropped");

    // A covering keeps its thickness and allowances from a veneer to an edge.
    let band = add(&mut h, "Chant chêne", MaterialKind::Veneer);
    let veneer = TypeSpec::Covering(CoveringSpec::Veneer {
        thickness: 0.6,
        formats: vec![[2500.0, 200.0]],
        allowances: Allowance2 { length: 20.0, width: 2.0 },
        directed: true,
    });
    h.apply(Operation::SetMaterialSpec { material: band, spec: veneer }).unwrap();
    h.apply(Operation::SetMaterialKind { material: band, kind: MaterialKind::Edge, defaults: None }).unwrap();
    assert_eq!(
        spec(&h, band),
        TypeSpec::Covering(CoveringSpec::Edge {
            thickness: 0.6,
            widths: vec![],
            lengths: vec![],
            allowances: Allowance2 { length: 20.0, width: 2.0 }
        })
    );

    // Kept by the file.
    let json = h.document().to_json().unwrap();
    assert!(json.contains(r#""type":"solid","thicknesses":[9.0,18.0]"#), "{json}");
    assert_eq!(&Document::from_json(&json).unwrap(), h.document());
}

/// A document of revision 0 (the catalog untyped: `kind`, a coat's blend beside any item's)
/// read through the step that types it (docs/io/file-format.md#revisions): an empty model, its
/// catalog as revision 0 wrote it.
#[test]
fn a_revision_0_catalog_is_typed_when_read() {
    let catalog: serde_json::Value = serde_json::from_str(
        r#"{
            "materials": {"2": {"name": "CP Bouleau", "kind": "sheet", "color": [222, 196, 150]},
                          "3": {"name": "Verre", "color": [200, 220, 230]}},
            "coverings": {"4": {"name": "Stratifié", "kind": "generic_covering", "color": [240, 240, 240]}},
            "finishes": {"5": {"name": "Teinte noyer", "kind": "coat", "color": [90, 60, 40], "blend": "tint", "intensity": 0.5},
                         "6": {"name": "Vernis", "kind": "coat", "color": [230, 200, 150]},
                         "7": {"name": "Noyer verni", "kind": "sequence", "color": [90, 60, 40], "coats": [5, 6]}}
        }"#,
    )
    .unwrap();
    let mut file: serde_json::Value = serde_json::from_str(&Document::new().to_json().unwrap()).unwrap();
    file["revision"] = 0.into();
    file["document"]["catalog"] = catalog;
    file["document"]["next_id"] = 8.into();
    let doc = Document::from_json(&file.to_string()).unwrap();
    let kind = |id: u64| doc.material(Id(id)).unwrap().kind();
    assert_eq!(
        [kind(2), kind(3), kind(4), kind(5), kind(7)],
        [MaterialKind::Sheet, MaterialKind::Generic, MaterialKind::GenericCovering, MaterialKind::Coat, MaterialKind::Sequence]
    );
    assert_eq!(doc.material(Id(5)).unwrap().coat(), Some((BlendMode::Tint, 0.5)));
    assert_eq!(doc.material(Id(7)).unwrap().coats(), &[Id(5), Id(6)]);
    // Written again at the build's revision, it reads as it is.
    assert_eq!(Document::from_json(&doc.to_json().unwrap()).unwrap(), doc);
}

#[test]
fn a_type_change_starts_from_the_defaults_given() {
    // OpenCutList's workshop values are valid, sorted, in both systems.
    for kind in Family::ALL.iter().flat_map(|f| f.kinds()) {
        for imperial in [false, true] {
            let w = TypeSpec::workshop(*kind, imperial);
            assert_eq!(w.kind(), *kind);
            assert_eq!(w.clone().normalized(), Some(w), "{kind:?}, imperial {imperial}");
        }
    }
    let mut h = History::new(Document::new());
    let item = h
        .apply(Operation::AddMaterial { name: "Matériau".into(), color: [1, 2, 3], kind: Some(MaterialKind::Generic), spec: None })
        .unwrap()
        .material
        .unwrap();
    let set_kind = |kind| Operation::SetMaterialKind { material: item, kind, defaults: Some(TypeSpec::workshop(kind, false)) };
    let spec = |h: &History| h.document().material(item).unwrap().spec.type_spec();
    // From « Générique »: the defaults as they are.
    h.apply(set_kind(MaterialKind::Sheet)).unwrap();
    assert_eq!(spec(&h), TypeSpec::workshop(MaterialKind::Sheet, false));
    // Thicknesses typed are kept over solid wood's defaults; its allowances, not given here, its own.
    let typed = TypeSpec::Material(MaterialSpec::Sheet {
        thicknesses: vec![19.0],
        formats: vec![],
        allowances: Allowance2::default(),
        directed: false,
    });
    h.apply(Operation::SetMaterialSpec { material: item, spec: typed }).unwrap();
    h.apply(set_kind(MaterialKind::Solid)).unwrap();
    let TypeSpec::Material(MaterialSpec::Solid { thicknesses, allowances, directed }) = spec(&h) else { panic!("solid") };
    assert_eq!((thicknesses, allowances.length, directed), (vec![19.0], 50.0, false));
    // Defaults of another type are refused.
    let wrong = Operation::SetMaterialKind {
        material: item,
        kind: MaterialKind::Profile,
        defaults: Some(TypeSpec::workshop(MaterialKind::Sheet, false)),
    };
    assert!(matches!(h.apply(wrong), Err(Error::Invalid(Refusal::MaterialLayer))));
}

#[test]
fn a_part_fits_its_materials_standards() {
    let sheet = MaterialSpec::Sheet { thicknesses: vec![15.0, 18.0], formats: vec![], allowances: Allowance2::default(), directed: false };
    // Within the precision: 17.98 is 18.
    assert_eq!(sheet.standard([600.0, 400.0, 17.98], 0.5), (StdDim::Thickness(18.0), Fit::Standard));
    assert_eq!(sheet.standard([600.0, 400.0, 17.0], 0.5), (StdDim::Thickness(17.0), Fit::Off));
    let bare = MaterialSpec::Sheet { thicknesses: vec![], formats: vec![], allowances: Allowance2::default(), directed: false };
    assert_eq!(bare.standard([600.0, 400.0, 17.0], 0.5), (StdDim::Thickness(17.0), Fit::Undeclared));

    // Solid wood: the smallest rough thickness above the part's plus its allowance.
    let oak = MaterialSpec::Solid {
        thicknesses: vec![27.0, 35.0, 45.0],
        allowances: Allowance3 { thickness: 5.0, ..Default::default() },
        directed: true,
    };
    assert_eq!(oak.standard([800.0, 60.0, 22.0], 0.5), (StdDim::Thickness(27.0), Fit::Standard));
    assert_eq!(oak.standard([800.0, 60.0, 23.0], 0.5), (StdDim::Thickness(35.0), Fit::Standard));
    assert_eq!(oak.standard([800.0, 60.0, 41.0], 0.5), (StdDim::Thickness(46.0), Fit::Off), "past the largest");

    // A profile's section either way round, as declared.
    let batten = MaterialSpec::Profile { sections: vec![[45.0, 70.0]], lengths: vec![], allowance: 0.0 };
    assert_eq!(batten.standard([2000.0, 70.0, 45.0], 0.5), (StdDim::Section([45.0, 70.0]), Fit::Standard));
    assert_eq!(batten.standard([2000.0, 45.0, 70.0], 0.5), (StdDim::Section([45.0, 70.0]), Fit::Standard));
    assert_eq!(batten.standard([2000.0, 40.0, 40.0], 0.5), (StdDim::Section([40.0, 40.0]), Fit::Off));
    assert_eq!(MaterialSpec::Generic.standard([1.0, 2.0, 3.0], 0.5), (StdDim::None, Fit::Standard));

    // Added: then standard.
    let added = sheet.with_standard(StdDim::Thickness(17.0));
    let added = TypeSpec::Material(added).normalized().unwrap();
    let TypeSpec::Material(added) = added else { unreachable!() };
    assert_eq!(added.standard([600.0, 400.0, 17.0], 0.5).1, Fit::Standard);
}

#[test]
fn a_materials_description_and_url_are_optional_and_kept_in_the_file() {
    let mut h = History::new(Document::new());
    let oak = h
        .apply(Operation::AddMaterial { name: "Chêne".into(), color: [180, 140, 90], kind: Some(MaterialKind::Solid), spec: None })
        .unwrap()
        .material
        .unwrap();
    // None given: nothing in the file.
    assert!(!h.document().to_json().unwrap().contains("\"description\""));
    let notes =
        |description: &str, url: &str| Operation::SetMaterialNotes { material: oak, description: description.into(), url: url.into() };
    h.apply(notes("  Chêne blanc, quartier\nséché à 12 %  ", " https://example.com/chene ")).unwrap();
    let m = h.document().material(oak).unwrap();
    assert_eq!((m.description.as_str(), m.url.as_str()), ("Chêne blanc, quartier\nséché à 12 %", "https://example.com/chene"));
    assert_eq!(&Document::from_json(&h.document().to_json().unwrap()).unwrap(), h.document());
    // Typed in a row: one step.
    h.apply(notes("Chêne blanc", "")).unwrap();
    h.undo();
    assert_eq!(h.document().material(oak).unwrap().description, "");
}

#[test]
fn a_components_description_and_url_are_optional_kept_in_the_file_and_by_its_copies() {
    let mut h = History::new(Document::new());
    let root = h.document().root();
    let a = h
        .apply(Operation::AddPrimitive { context: root, primitive: cube(DVec3::ZERO, 10.0), placement: DAffine3::IDENTITY, material: None })
        .unwrap()
        .created[0];
    h.apply(Operation::Duplicate { context: root, entities: vec![a], transform: DAffine3::from_translation(DVec3::X * 20.0) }).unwrap();
    let occurrences = h.document().assembly(root).unwrap().occurrences().iter().map(|o| (o.id, o.component)).collect::<Vec<_>>();
    let part = occurrences[0].1;
    assert!(!h.document().to_json().unwrap().contains("\"description\""), "none given: nothing in the file");
    let notes =
        |description: &str, url: &str| Operation::SetComponentNotes { component: part, description: description.into(), url: url.into() };
    h.apply(notes(" Tablette du haut ", " https://example.com/plans ")).unwrap();
    let c = h.document().component(part).unwrap();
    assert_eq!((c.description.as_str(), c.url.as_str()), ("Tablette du haut", "https://example.com/plans"));
    let doc = Document::from_file(&h.document().to_file().unwrap()).unwrap();
    assert_eq!(doc.component(part).unwrap().description, "Tablette du haut", "saved");
    h.apply(Operation::MakeUnique { context: root, occurrence: occurrences[1].0 }).unwrap();
    let copy = h.document().assembly(root).unwrap().occurrence(occurrences[1].0).unwrap().component;
    assert_eq!(h.document().component(copy).unwrap().url, "https://example.com/plans", "copied");
    // Typed in a row: one step.
    h.apply(notes("Tablette", "")).unwrap();
    h.undo();
    assert_eq!(h.document().component(part).unwrap().description, "Tablette du haut");
}
