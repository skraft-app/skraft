//! The file (docs/io/file-format.md): a zip of the structure and its B-reps, read within limits,
//! refusing what is wrong.

use glam::{DAffine3, DVec3};

use crate::*;

use super::support::*;

#[test]
fn file_round_trip() {
    let mut h = History::new(Document::new());
    let root = h.document().root();
    let a = add(&mut h, Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(100.0, 50.0, 18.0) });
    let b = add(&mut h, Primitive::Cylinder { origin: DVec3::new(50.0, 25.0, 10.0), radius: 4.0, height: 20.0 });
    h.apply(Operation::boolean(EntityPath::root(a), EntityPath::root(b), Boolean::Difference, Scope::All)).unwrap();
    h.apply(Operation::Group { context: root, entities: vec![a], name: Some("Tiroir".into()) }).unwrap();
    let json = h.document().to_json().unwrap();
    assert!(json.contains("\"version\":1"));
    let back = Document::from_json(&json).unwrap();
    assert_eq!(back, *h.document());
    assert!(Document::from_json(r#"{"format":"other","version":1}"#).is_err());
    assert!(Document::from_json(&json.replacen("\"version\":1", "\"version\":99", 1)).is_err());
}

/// A file's entries, by path.
pub(super) fn unzip(file: &[u8]) -> std::collections::BTreeMap<String, Vec<u8>> {
    use std::io::Read;
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(file)).unwrap();
    (0..zip.len())
        .map(|i| {
            let mut e = zip.by_index(i).unwrap();
            let mut out = Vec::new();
            e.read_to_end(&mut out).unwrap();
            (e.name().unwrap().into_owned(), out)
        })
        .collect()
}

pub(super) fn rezip(entries: &std::collections::BTreeMap<String, Vec<u8>>) -> Vec<u8> {
    use std::io::Write;
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (name, bytes) in entries {
        zip.start_file(name.as_str(), zip::write::SimpleFileOptions::default()).unwrap();
        zip.write_all(bytes).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

#[test]
fn a_file_is_a_zip_of_the_structure_and_its_b_reps() {
    let mut h = History::new(Document::new());
    let root = h.document().root();
    let a = add(&mut h, Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(100.0, 50.0, 18.0) });
    let b = add(&mut h, Primitive::Cylinder { origin: DVec3::new(50.0, 25.0, 10.0), radius: 4.0, height: 20.0 });
    let c = add(&mut h, Primitive::Sphere { center: DVec3::new(300.0, 0.0, 0.0), radius: 10.0 });
    h.apply(Operation::boolean(EntityPath::root(a), EntityPath::root(b), Boolean::Difference, Scope::All)).unwrap();
    h.apply(Operation::Duplicate { context: root, entities: vec![a, c], transform: DAffine3::from_translation(DVec3::Y * 500.0) }).unwrap();
    let doc = h.document();
    let file = doc.to_file().unwrap();
    assert_eq!(Document::from_file(&file).unwrap(), *doc);
    // The same document, the same bytes.
    assert_eq!(doc.to_file().unwrap(), file);

    let entries = unzip(&file);
    let (manifest, document) = (&entries["manifest.json"], std::str::from_utf8(&entries["document.json"]).unwrap());
    let manifest: serde_json::Value = serde_json::from_slice(manifest).unwrap();
    assert_eq!(
        (manifest["format"].as_str(), manifest["version"].as_u64(), manifest["content"].as_str()),
        (Some("skraft"), Some(1), Some("model"))
    );
    // The structure only, readable: no record inline.
    assert!(!document.contains("\"faces\""), "{document}");
    let names: Vec<_> = entries.keys().collect();
    let in_dir = |dir: &str| entries.keys().filter(|k| k.starts_with(dir)).count();
    // Each solid once (the copies share theirs), named in the document: the board and the
    // cylinder (profiled), the drilled board's shape, the sphere.
    assert_eq!(in_dir("breps/") + in_dir("cache/"), 4, "{names:?}");
    assert!(in_dir("cache/") >= 3, "{names:?}");
    for name in entries.keys().filter_map(|k| k.strip_prefix("breps/").or(k.strip_prefix("cache/"))) {
        assert!(document.contains(&format!("\"{}\"", name.strip_suffix(".json").unwrap())), "{name}");
    }

    // Refused: not a ZIP (an older file, JSON), another format, a newer version, an entry missing.
    assert!(matches!(Document::from_file(doc.to_json().unwrap().as_bytes()), Err(Error::File(FileError::NotZip))));
    let with = |name: &str, bytes: Option<Vec<u8>>| {
        let mut e = entries.clone();
        match bytes {
            Some(b) => e.insert(name.to_owned(), b),
            None => e.remove(name),
        };
        Document::from_file(&rezip(&e))
    };
    let manifest_with = |field: &str, value: serde_json::Value| {
        let mut m = manifest.clone();
        m[field] = value;
        with("manifest.json", Some(serde_json::to_vec(&m).unwrap()))
    };
    assert!(matches!(manifest_with("format", "other".into()), Err(Error::File(FileError::NotSkraft(f))) if f == "other"));
    assert!(matches!(manifest_with("version", 99.into()), Err(Error::File(FileError::TooNew(99)))));
    // The revision: written, a newer one refused, none read as 0 (docs/io/file-format.md#revisions).
    assert_eq!(manifest["revision"], crate::io::catch_up::REVISION);
    let newer = crate::io::catch_up::REVISION + 1;
    assert!(matches!(manifest_with("revision", newer.into()), Err(Error::File(FileError::TooNewRevision(r))) if r == newer));
    let mut bare = manifest.clone();
    bare.as_object_mut().unwrap().remove("revision");
    if crate::io::catch_up::REVISION == 0 {
        assert_eq!(with("manifest.json", Some(serde_json::to_vec(&bare).unwrap())).unwrap(), *doc);
    }
    assert!(matches!(with("document.json", None), Err(Error::File(FileError::MissingEntry(e))) if e == "document.json"));
    let some_cache = entries.keys().find(|k| k.starts_with("cache/")).unwrap().clone();
    let missing = with(&some_cache, None);
    assert!(matches!(&missing, Err(Error::File(FileError::Unreadable(e))) if e.contains("missing")), "{missing:?}");
    // Zipped again as it was, it reads.
    assert_eq!(Document::from_file(&rezip(&entries)).unwrap(), *doc);
}

/// The Skraft files of an archive, within what it may expand to
/// (docs/io/file-format.md#zip-archives).
#[test]
fn an_archive_gives_its_skraft_files() {
    let file = Document::new().to_file().unwrap();
    assert_eq!(zipped_files(file.clone(), &["skraft"]).unwrap(), [(None, file.clone())], "one renamed");
    let archive = |entries: &[(&str, Vec<u8>)]| rezip(&entries.iter().map(|(n, b)| ((*n).to_owned(), b.clone())).collect());
    let held = archive(&[("a/b.skraft", file.clone()), ("a/._b.skraft", vec![0]), ("c.txt", vec![0])]);
    assert_eq!(zipped_files(held, &["skraft"]).unwrap(), [(Some("b.skraft".to_owned()), file)]);
    let refused = |bytes: Vec<u8>| match zipped_files(bytes, &["skraft"]) {
        Err(Error::File(e)) => e,
        other => panic!("{other:?}"),
    };
    assert_eq!(refused(archive(&[("c.txt", vec![0])])), FileError::EmptyArchive);
    assert_eq!(refused(b"not a zip".to_vec()), FileError::BadArchive);
    // A few hundred kilobytes of zeros deflated past the limit.
    assert_eq!(refused(archive(&[("b.skraft", vec![0; (crate::io::file::MIN_EXPANDED + 1) as usize])])), FileError::TooLarge);
}

/// A save makes the entries of the solids it has not met only, and the file is the one written
/// from none (docs/io/file-format.md#saving-again): after a change, read from a file, after the
/// solids that made them are gone.
#[test]
fn a_save_makes_only_the_entries_of_new_solids() {
    let fresh = |doc: &Document| {
        let mut cold = doc.clone();
        cold.saved = Default::default();
        cold.to_file().unwrap()
    };
    let mut h = History::new(Document::new());
    let a = add(&mut h, Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(100.0, 50.0, 18.0) });
    let b = add(&mut h, Primitive::Cylinder { origin: DVec3::new(50.0, 25.0, 10.0), radius: 4.0, height: 20.0 });
    h.apply(Operation::boolean(EntityPath::root(a), EntityPath::root(b), Boolean::Difference, Scope::All)).unwrap();
    let file = h.document().to_file().unwrap();
    let kept = h.document().saved.len();
    assert!(kept >= 2, "{kept}");
    assert_eq!(fresh(h.document()), file);

    // A solid more: one entry more, the others kept (the history's snapshots share them).
    add(&mut h, Primitive::Sphere { center: DVec3::new(300.0, 0.0, 0.0), radius: 10.0 });
    let changed = h.document().to_file().unwrap();
    assert_eq!(h.document().saved.len(), kept + 1);
    assert_eq!(fresh(h.document()), changed);

    // Read, its entries kept from the file: saved again, the same bytes.
    let read = Document::from_file(&changed).unwrap();
    assert_eq!(read.saved.len(), kept + 1);
    assert_eq!(read.to_file().unwrap(), changed);

    // The solids gone (the documents dropped), their entries go at the next save.
    let saved = read.saved.clone();
    drop((read, h));
    let empty = Document { saved: saved.clone(), ..Document::new() };
    empty.to_file().unwrap();
    assert_eq!(saved.len(), 0);
}

/// A ZIP of `entries`, deflated.
fn deflated(entries: &[(&str, &[u8])]) -> Vec<u8> {
    use std::io::Write as _;
    let options = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (name, bytes) in entries {
        zip.start_file(*name, options).unwrap();
        zip.write_all(bytes).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

const SMALL_MANIFEST: &[u8] = br#"{"format":"skraft","version":1,"content":"model"}"#;

#[test]
fn an_entry_is_read_within_what_the_file_may_expand_to() {
    let read = |bytes: &[u8], declared, left: &mut u64| crate::io::file::read_entry(bytes, declared, left).unwrap();
    let mut left = 10;
    assert_eq!(read(b"abcd", 4, &mut left).as_deref(), Some(&b"abcd"[..]));
    assert_eq!(left, 6);
    // Exactly what is left still reads; declaring less does not let more through.
    assert_eq!(read(b"abcdef", 1, &mut left).as_deref(), Some(&b"abcdef"[..]));
    assert_eq!(left, 0);
    let mut left = 3;
    assert_eq!(read(b"abcd", 1, &mut left), None);
    assert_eq!(read(b"a", 4, &mut left), None, "declared past it: not even read");
    assert_eq!(left, 3);
}

#[test]
fn a_file_lying_about_a_size_is_refused_without_reserving_it() {
    let mut file = deflated(&[("manifest.json", SMALL_MANIFEST)]);
    // Its central directory now claims 2^62 bytes, through a Zip64 field.
    let at = file.windows(4).position(|w| w == b"PK\x01\x02").unwrap();
    let u16_at = |f: &[u8], i: usize| u16::from_le_bytes([f[i], f[i + 1]]) as usize;
    let (name, extra) = (u16_at(&file, at + 28), u16_at(&file, at + 30));
    file[at + 24..at + 28].copy_from_slice(&u32::MAX.to_le_bytes());
    file[at + 30..at + 32].copy_from_slice(&((extra + 12) as u16).to_le_bytes());
    let mut zip64 = vec![1, 0, 8, 0];
    zip64.extend_from_slice(&(1u64 << 62).to_le_bytes());
    file.splice(at + 46 + name..at + 46 + name, zip64);
    let end = file.windows(4).rposition(|w| w == b"PK\x05\x06").unwrap();
    let size = u32::from_le_bytes(file[end + 12..end + 16].try_into().unwrap());
    file[end + 12..end + 16].copy_from_slice(&(size + 12).to_le_bytes());
    assert!(matches!(Document::from_file(&file), Err(Error::File(FileError::TooLarge))));
}

#[test]
fn a_file_expanding_past_its_limit_is_refused() {
    let blanks = vec![b' '; crate::io::file::MIN_EXPANDED as usize + 1];
    let file = deflated(&[("manifest.json", SMALL_MANIFEST), ("document.json", &blanks)]);
    assert!(file.len() < 1 << 20, "a small file: {}", file.len());
    assert!(matches!(Document::from_file(&file), Err(Error::File(FileError::TooLarge))));
}

/// From the fuzzing (docs/tests.md#fuzzing): a coordinate at 1e308, which the document's checks
/// let through and the mesher spends seconds on. SolidCore's validation refuses it, so the file.
#[test]
fn a_solid_past_the_kernel_s_bounds_is_refused() {
    let mut h = History::new(Document::new());
    add(&mut h, Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(100.0, 50.0, 18.0) });
    let mut entries = unzip(&h.document().to_file().unwrap());
    // A B-rep the document is made of, or a cache (a box drawn is a profiled body: a cache).
    let (path, brep) = entries.iter_mut().find(|(p, _)| p.starts_with("breps/") || p.starts_with("cache/")).unwrap();
    let path = path.clone();
    let mut record: serde_json::Value = serde_json::from_slice(brep).unwrap();
    record["vertices"][0]["point"][1] = serde_json::json!(1e308);
    *brep = serde_json::to_vec(&record).unwrap();
    let read = Document::from_file(&rezip(&entries));
    assert!(matches!(&read, Err(Error::File(FileError::BadSolid { entry, .. })) if *entry == path), "{read:?}");
}

/// The same record inline in a document's JSON: refused there too.
#[test]
fn an_inline_solid_past_the_kernel_s_bounds_is_refused() {
    let mut h = History::new(Document::new());
    add(&mut h, Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(100.0, 50.0, 18.0) });
    let json = h.document().to_json().unwrap();
    assert!(Document::from_json(&json).is_ok());
    let mut value: serde_json::Value = serde_json::from_str(&json).unwrap();
    let vertex = value
        .pointer_mut("/document/components")
        .unwrap()
        .as_object_mut()
        .unwrap()
        .values_mut()
        .find_map(|c| c.pointer_mut("/kind/part/bodies/0/solid/vertices/0/point/1"));
    *vertex.expect("a part's body inline") = serde_json::json!(1e308);
    let read = Document::from_json(&value.to_string());
    assert!(matches!(&read, Err(Error::File(FileError::Unreadable(e))) if e.contains("portable B-rep")), "{read:?}");
}

#[test]
fn an_oversized_view_is_ignored() {
    let doc = Document::new();
    let mut entries = unzip(&doc.to_file().unwrap());
    let mut view = br#"{"workspace":"cut_list"}"#.to_vec();
    view.resize((1 << 20) + 1, b' ');
    entries.insert("view.json".into(), view);
    assert_eq!(Document::file_view(&rezip(&entries)), FileView::default());
}

#[test]
fn a_file_keeps_how_it_was_seen_beside_the_document() {
    let doc = Document::new();
    // Nothing to say: no entry, the same bytes as without it.
    assert_eq!(doc.to_file_seen(&FileView::default()).unwrap(), doc.to_file().unwrap());
    assert!(!unzip(&doc.to_file().unwrap()).contains_key("view.json"));
    assert_eq!(Document::file_view(&doc.to_file().unwrap()), FileView::default());

    let camera = SeenCamera {
        eye: DVec3::new(1.5, -2.25, 3.0),
        yaw: 0.5,
        pitch: -0.25,
        roll: 0.125,
        projection: SeenProjection::Parallel { height: 420.0 },
        focus: 12.0,
        frame: glam::DMat3::IDENTITY,
    };
    let board = SeenBoard { sheet: Some(Id(7)), presentation: Some(Id(3)), pan: glam::DVec2::new(10.0, -20.0), zoom: 1.5 };
    let seen = FileView { workspace: Some("cut_list".into()), camera: Some(camera), board: Some(board) };
    let file = doc.to_file_seen(&seen).unwrap();
    assert_eq!(Document::file_view(&file), seen);
    // A camera of a version without a roll has none.
    let mut json: serde_json::Value = serde_json::from_slice(&unzip(&file)["view.json"]).unwrap();
    json["camera"].as_object_mut().unwrap().remove("roll");
    let read: FileView = serde_json::from_value(json).unwrap();
    assert_eq!(read.camera, Some(SeenCamera { roll: 0.0, ..camera }));
    // The document reads as without it.
    assert_eq!(Document::from_file(&file).unwrap(), doc);
    // Unreadable or not a ZIP: the default, never an error.
    let mut entries = unzip(&file);
    entries.insert("view.json".into(), b"{ nope".to_vec());
    assert_eq!(Document::file_view(&rezip(&entries)), FileView::default());
    assert_eq!(Document::file_view(b"not a zip"), FileView::default());
}

#[test]
fn a_file_carries_a_picture_of_its_model_read_alone() {
    let doc = Document::new();
    let plain = doc.to_file().unwrap();
    assert_eq!(Document::file_thumbnail(std::io::Cursor::new(&plain)), None);
    let png = b"\x89PNG not really".to_vec();
    let file = doc.to_file_pictured(&FileView::default(), Some(&png)).unwrap();
    assert_eq!(Document::file_thumbnail(std::io::Cursor::new(&file)), Some(png));
    // The document reads as without it.
    assert_eq!(Document::from_file(&file).unwrap(), doc);
    assert_eq!(Document::file_thumbnail(std::io::Cursor::new(b"not a zip")), None);
}

#[test]
fn a_file_with_a_bad_guide_is_refused() {
    let mut h = History::new(Document::new());
    let root = h.document().root();
    h.apply(Operation::AddGuide { component: root, shape: GuideShape::Line { origin: DVec3::ZERO, dir: DVec3::Y } }).unwrap();
    let json = h.document().to_json().unwrap();
    // A guide whose id is past the counter.
    let past = json.replace("\"guides\":[{\"id\":2", "\"guides\":[{\"id\":99");
    assert_ne!(past, json);
    assert!(matches!(Document::from_json(&past), Err(Error::File(FileError::BadGuide(Id(99))))));
}

/// Opens a file given by `SKRAFT_OPEN` (a check of a real file, by hand):
/// `SKRAFT_OPEN=path cargo test --workspace open_given_file -- --nocapture`.
#[test]
fn open_given_file() {
    let Some(path) = std::env::var_os("SKRAFT_OPEN") else { return };
    let doc = Document::from_file(&std::fs::read(path).unwrap()).unwrap();
    for c in doc.components() {
        println!("{} {:?} named={} occurrences={}", c.id, c.name, c.named, doc.occurrence_count(c.id));
    }
    println!("{} parts placed", doc.placed_parts().len());
    // And it saves again.
    assert_eq!(Document::from_file(&doc.to_file().unwrap()).unwrap(), doc);
}

#[test]
fn a_file_with_an_unknown_material_is_refused() {
    let mut h = History::new(Document::new());
    let a = add(&mut h, cube(DVec3::ZERO, 10.0));
    let m = h
        .apply(Operation::AddMaterial { name: "Chêne".into(), color: [180, 140, 90], kind: Default::default(), spec: None })
        .unwrap()
        .material
        .unwrap();
    h.apply(Operation::PaintParts { targets: vec![EntityPath::root(a)], layer: Family::Finish, material: Some(m), scope: Scope::All })
        .unwrap();
    let json = h.document().to_json().unwrap();
    let broken = json.replace(&format!("\"finish\":{}", m.0), "\"finish\":999");
    assert_ne!(broken, json);
    assert!(Document::from_json(&broken).is_err());
}

/// The parts list's options are the document's; a file of revision 10 kept its sort in
/// `view.json` (docs/io/file-format.md#revisions).
#[test]
fn the_parts_list_options_are_the_documents() {
    use crate::cutlist::{NumberStyle, Numbering, PartKey, PartsOptions, SortKey};
    let mut h = History::new(Document::new());
    assert_eq!(h.document().parts_options(), None);
    let options = PartsOptions {
        parts: vec![SortKey::new(PartKey::Name, false)],
        numbering: Numbering { style: NumberStyle::Digits, continuous: true },
        ..Default::default()
    };
    h.apply(Operation::SetPartsOptions(options.clone())).unwrap();
    let options = options.complete();
    let file = h.document().to_file().unwrap();
    assert_eq!(Document::from_file(&file).unwrap().parts_options(), Some(&options));
    h.undo();
    assert_eq!(h.document().parts_options(), None, "undone as any change");

    let older = |view: serde_json::Value| {
        let mut entries = unzip(&h.document().to_file().unwrap());
        let mut manifest: serde_json::Value = serde_json::from_slice(&entries["manifest.json"]).unwrap();
        manifest["revision"] = 10.into();
        entries.insert("manifest.json".into(), serde_json::to_vec(&manifest).unwrap());
        entries.insert("view.json".into(), serde_json::to_vec(&view).unwrap());
        Document::from_file(&rezip(&entries)).unwrap().parts_options().cloned()
    };
    let sort = |key: &str| serde_json::json!({ "parts_sort": { "groups": [], "parts": [{ "key": key, "ascending": false }] } });
    let read = older(sort("name")).unwrap();
    assert_eq!((read.parts[0], read.numbering), (SortKey::new(PartKey::Name, false), Numbering::default()));
    assert_eq!(older(sort("badges")), None, "one that does not read: the user's defaults");
    assert_eq!(older(serde_json::json!({})), None);
}
