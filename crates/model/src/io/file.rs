//! The file format (docs/io/file-format.md): a ZIP holding a manifest, the document's structure
//! as readable JSON, its B-reps and its images, one entry each, named by their content.
//!
//! Version 1: the app is not published yet, the format changes without a new version; its
//! revision counts the changes older files are brought through (`catch_up`).

use std::collections::{BTreeMap, HashSet};
use std::io::{Cursor, Read, Write};
use std::sync::Arc;

use glam::{DMat3, DVec2, DVec3};
use serde::{Deserialize, Serialize};
use skraft_kernel::Solid;
use zip::write::SimpleFileOptions;

use crate::document::{Component, ComponentKind, Document, Id, Module, Part};
use crate::io::catch_up::{self, REVISION};
use crate::{Error, FastMap, FastSet, FileError, Result};

/// The `format` field of every Skraft file.
pub const FORMAT: &str = "skraft";
/// A model file's extension.
pub const EXTENSION: &str = "skraft";
/// The version this build writes, and the newest it reads.
pub const VERSION: u32 = 1;

/// The manifest: what the file is, read first.
const MANIFEST: &str = "manifest.json";
/// The document, its solids by the names of their entries.
const DOCUMENT: &str = "document.json";
/// The B-reps the document is made of, `<name>.json`…
const BREPS: &str = "breps/";
/// …and those computed from them, kept to open without computing them again: the parts'
/// shapes, the profiled bodies' and the compositions' solids.
const CACHE: &str = "cache/";
/// The images of the materials' textures, `<name>.<png|jpg>` (docs/render/look.md#textures).
const TEXTURES: &str = "textures/";
/// How the file was last seen ([`FileView`]): absent when it holds nothing.
const VIEW: &str = "view.json";
/// The most [`VIEW`] may hold: past it, the view is ignored.
const MAX_VIEW: u64 = 1 << 20;
/// What the model looks like, a PNG for the start page's recent files (docs/ui/file-tabs.md):
/// absent when the app had none to give.
const THUMBNAIL: &str = "thumbnail.png";
/// The most [`THUMBNAIL`] may hold: past it, the file has no thumbnail.
const MAX_THUMBNAIL: u64 = 4 << 20;

/// What a file may expand to once decompressed (docs/io/file-format.md#untrusted-files): this many
/// times its size (real files stay under 10)…
const MAX_EXPANSION: u64 = 256;
/// …never less than this…
pub(crate) const MIN_EXPANDED: u64 = 64 << 20;
/// …nor more than this.
#[cfg(not(target_arch = "wasm32"))]
const MAX_EXPANDED: u64 = 4 << 30;
#[cfg(target_arch = "wasm32")]
const MAX_EXPANDED: u64 = 1 << 30;

/// An entry's bytes, taken from what the file may still expand to (`left`); `None` past it. Its
/// `declared` size is only a hint: a forged one neither reserves memory nor lets more through.
pub(crate) fn read_entry(entry: impl Read, declared: u64, left: &mut u64) -> std::io::Result<Option<Vec<u8>>> {
    if declared > *left {
        return Ok(None);
    }
    let mut out = Vec::with_capacity(declared.min(MIN_EXPANDED) as usize);
    entry.take(*left + 1).read_to_end(&mut out)?;
    let read = out.len() as u64;
    if read > *left {
        return Ok(None);
    }
    *left -= read;
    Ok(Some(out))
}

/// How a file was last seen, not part of the document: written beside it, never in its
/// history — changing it neither modifies the document nor is undone (docs/io/file-format.md).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FileView {
    /// The workspace shown (an id of the app's; none, or one the app does not list: its first,
    /// decision 0047).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workspace: Option<String>,
    /// The 3D view's camera; none: the whole model framed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub camera: Option<SeenCamera>,
    /// The drawing's board; none: every sheet framed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub board: Option<SeenBoard>,
}

/// [`VIEW`] read as a `T`: none when there is none, one too large or not a `T`.
fn view_entry<T: serde::de::DeserializeOwned>(zip: &mut zip::ZipArchive<Cursor<&[u8]>>) -> Option<T> {
    let mut out = Vec::new();
    let read = zip.by_name(VIEW).ok()?.take(MAX_VIEW + 1).read_to_end(&mut out).ok()?;
    (read as u64 <= MAX_VIEW).then(|| serde_json::from_slice(&out).ok()).flatten()
}

/// The 3D camera as a file keeps it. The file is untrusted: the editor checks it when it takes it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SeenCamera {
    pub eye: DVec3,
    pub yaw: f64,
    pub pitch: f64,
    /// Left by a free orbit; absent: none (a file of a version without it).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub roll: f64,
    pub projection: SeenProjection,
    pub focus: f64,
    pub frame: DMat3,
}

fn is_zero(v: &f64) -> bool {
    *v == 0.0
}

/// A [`SeenCamera`]'s projection.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SeenProjection {
    /// Vertical field of view, radians.
    Perspective { fov_y: f64 },
    /// Visible height of the view, mm.
    Parallel { height: f64 },
}

/// The drawing's board as a file keeps it: the sheet active and how the board is seen.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SeenBoard {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sheet: Option<Id>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub presentation: Option<Id>,
    /// The board point at the stage's centre, mm.
    pub pan: DVec2,
    /// Points per millimetre of paper.
    pub zoom: f64,
}

#[derive(Serialize, Deserialize)]
struct Manifest {
    format: String,
    version: u32,
    /// The format's revision within its version (docs/io/file-format.md#revisions); none: 0.
    #[serde(default)]
    revision: u32,
    content: Content,
    /// The app that wrote it (« Skraft 0.1.0 »), for information.
    #[serde(default)]
    generator: String,
}

/// What a file holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Content {
    /// A model, opened in a tab (`.skraft`).
    Model,
    /// Materials alone, imported into a model (`.skraftmat`): a document without geometry
    /// ([`Document::materials_fragment`]).
    Materials,
    /// A template (`.skrafttpl`, docs/ui/drawing.md#templates): a document holding only a
    /// drawing — a presentation, its sheets and compositions without views, their images
    /// ([`Document::template_of`]).
    Template,
}

/// The document as one JSON ([`Document::to_json`]).
#[derive(Serialize)]
struct JsonOut<'a> {
    format: &'a str,
    version: u32,
    revision: u32,
    document: &'a Document,
}

#[derive(Deserialize)]
struct Header {
    format: String,
    version: u32,
    #[serde(default)]
    revision: u32,
}

#[derive(Deserialize)]
struct JsonIn<D> {
    document: D,
}

/// What a file of `len` bytes may expand to (docs/io/file-format.md#untrusted-files).
fn expansion_limit(len: usize) -> u64 {
    (len as u64).saturating_mul(MAX_EXPANSION).clamp(MIN_EXPANDED, MAX_EXPANDED)
}

/// The Skraft files of the ZIP archive `bytes` (docs/io/file-format.md#zip-archives): those it
/// holds with one of `extensions`, by their names without folders, or itself, without a name,
/// when it is a Skraft file renamed.
pub fn zipped_files(bytes: Vec<u8>, extensions: &[&str]) -> Result<Vec<(Option<String>, Vec<u8>)>> {
    let mut zip = zip::ZipArchive::new(Cursor::new(&bytes[..])).map_err(|_| Error::File(FileError::BadArchive))?;
    let mut left = expansion_limit(bytes.len());
    let mut files = Vec::new();
    let mut renamed = false;
    for i in 0..zip.len() {
        // Its name alone first: an entry left out may be one this build cannot decompress.
        let path = zip.by_index_raw(i).map_err(file_err)?.name().map_err(file_err)?.into_owned();
        renamed |= path == MANIFEST;
        let name = path.rsplit(['/', '\\']).next().unwrap_or(&path);
        // « ._Name »: what macOS puts beside a file it compresses, not the file.
        let wanted = !name.starts_with("._")
            && name.rsplit_once('.').is_some_and(|(stem, ext)| !stem.is_empty() && extensions.iter().any(|e| e.eq_ignore_ascii_case(ext)));
        if !wanted {
            continue;
        }
        let entry = zip.by_index(i).map_err(|e| file_err(format!("{name}: {e}")))?;
        let declared = entry.size();
        let file = read_entry(entry, declared, &mut left).map_err(|e| file_err(format!("{name}: {e}")))?;
        files.push((Some(name.to_owned()), file.ok_or(Error::File(FileError::TooLarge))?));
    }
    match (files.is_empty(), renamed) {
        (false, _) => Ok(files),
        (true, true) => Ok(vec![(None, bytes)]),
        (true, false) => Err(Error::File(FileError::EmptyArchive)),
    }
}

fn file_err(e: impl std::fmt::Display) -> Error {
    Error::File(FileError::Unreadable(e.to_string()))
}

/// Pretty JSON with its arrays of plain values on one line (`"transform": [1.0, 0.0, …]`, not
/// a line per number): what the indentation leaves of them once their spaces are dropped,
/// strings left as they are.
fn readable(pretty: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(pretty.len());
    let (mut i, mut in_string) = (0, false);
    while i < pretty.len() {
        let b = pretty[i];
        if in_string {
            out.push(b);
            match b {
                b'\\' => {
                    out.extend(pretty.get(i + 1));
                    i += 1;
                }
                b'"' => in_string = false,
                _ => {}
            }
        } else if b == b'"' {
            in_string = true;
            out.push(b);
        } else if b == b'[' {
            // Its plain values: up to its end, before any string, array or object.
            let inner = pretty[i + 1..].iter().position(|c| matches!(c, b']' | b'[' | b'{' | b'"'));
            match inner {
                Some(n) if pretty[i + 1 + n] == b']' && pretty[i + 1..i + 1 + n].iter().any(|c| !c.is_ascii_whitespace()) => {
                    out.push(b'[');
                    let values = pretty[i + 1..i + 1 + n].split(|c| *c == b',').map(|v| v.trim_ascii());
                    for (k, v) in values.enumerate() {
                        if k > 0 {
                            out.extend_from_slice(b", ");
                        }
                        out.extend_from_slice(v);
                    }
                    out.push(b']');
                    i += n + 1;
                }
                _ => out.push(b),
            }
        } else {
            out.push(b);
        }
        i += 1;
    }
    out
}

/// Entry `path` of `zip`, as it is, in a one-entry ZIP: a solid's (solids::SavedEntries). Only a
/// deflated one, as a save makes them.
fn raw_entry(zip: &mut zip::ZipArchive<Cursor<&[u8]>>, path: &str) -> Option<Arc<[u8]>> {
    let entry = zip.by_name_raw(path.as_bytes()).ok()?;
    if entry.compression() != zip::CompressionMethod::Deflated {
        return None;
    }
    let mut one = zip::ZipWriter::new(Cursor::new(Vec::new()));
    one.raw_copy_file_rename(entry, "entry").ok()?;
    Some(one.finish().ok()?.into_inner().into())
}

fn check_header(format: &str, version: u32, revision: u32) -> Result<()> {
    if format != FORMAT {
        return Err(Error::File(FileError::NotSkraft(format.to_owned())));
    }
    if version > VERSION {
        return Err(Error::File(FileError::TooNew(version)));
    }
    if revision > REVISION {
        return Err(Error::File(FileError::TooNewRevision(revision)));
    }
    Ok(())
}

impl Document {
    /// The document as a `.skraft` file. The same document gives the same bytes (no dates).
    pub fn to_file(&self) -> Result<Vec<u8>> {
        self.to_file_seen(&FileView::default())
    }

    /// The same, with how it was last seen ([`FileView`]; its entry left out when it holds
    /// nothing).
    pub fn to_file_seen(&self, view: &FileView) -> Result<Vec<u8>> {
        self.to_file_pictured(view, None)
    }

    /// The same, with a picture of the model (a PNG) for the start page.
    pub fn to_file_pictured(&self, view: &FileView, thumbnail: Option<&[u8]>) -> Result<Vec<u8>> {
        let view = (*view != FileView::default()).then_some(view);
        self.write(Content::Model, view, thumbnail)
    }

    /// The materials `ids` (all when empty) as a `.skraftmat` file: their textures' images,
    /// the definitions of the properties with them.
    pub fn materials_file(&self, ids: &[Id]) -> Result<Vec<u8>> {
        self.materials_fragment(ids)?.write(Content::Materials, None, None)
    }

    /// The presentation `presentation` as a template file (`.skrafttpl`,
    /// [`Document::template_of`]).
    pub fn template_file(&self, presentation: Id) -> Result<Vec<u8>> {
        self.template_of(presentation)?.write(Content::Template, None, None)
    }

    fn write(&self, content: Content, view: Option<&FileView>, thumbnail: Option<&[u8]>) -> Result<Vec<u8>> {
        let scope = solids::writing(self.source_solids(), self.saved.clone());
        let document = readable(&serde_json::to_vec_pretty(self).map_err(file_err)?);
        let entries = scope.finish();
        let manifest =
            Manifest { format: FORMAT.to_owned(), version: VERSION, revision: REVISION, content, generator: super::PROGRAM.to_owned() };
        let manifest = serde_json::to_vec_pretty(&manifest).map_err(file_err)?;
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        let mut put = |name: &str, bytes: &[u8]| -> Result<()> {
            zip.start_file(name, options).map_err(file_err)?;
            zip.write_all(bytes).map_err(file_err)
        };
        put(MANIFEST, &manifest)?;
        put(DOCUMENT, &document)?;
        if let Some(view) = view {
            put(VIEW, &serde_json::to_vec_pretty(view).map_err(file_err)?)?;
        }
        // The solids' entries copied as they are, deflated once (solids::SavedEntries).
        for (dir, map) in [(BREPS, &entries.sources), (CACHE, &entries.caches)] {
            for (name, entry) in map {
                let mut one = zip::ZipArchive::new(Cursor::new(&entry[..])).map_err(file_err)?;
                zip.raw_copy_file_rename(one.by_index_raw(0).map_err(file_err)?, format!("{dir}{name}.json")).map_err(file_err)?;
            }
        }
        // Stored as they are: a PNG or a JPEG is compressed already.
        let stored = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
        for (name, bytes) in &entries.images {
            zip.start_file(format!("{TEXTURES}{name}"), stored).map_err(file_err)?;
            zip.write_all(bytes).map_err(file_err)?;
        }
        if let Some(png) = thumbnail {
            zip.start_file(THUMBNAIL, stored).map_err(file_err)?;
            zip.write_all(png).map_err(file_err)?;
        }
        Ok(zip.finish().map_err(file_err)?.into_inner())
    }

    /// The model of a `.skraft` file (a `.skraftmat` is refused: [`Document::read_file`]).
    pub fn from_file(bytes: &[u8]) -> Result<Document> {
        match Document::read_file(bytes)? {
            (doc, Content::Model) => Ok(doc),
            (_, Content::Materials) => Err(Error::File(FileError::MaterialsOnly)),
            (_, Content::Template) => Err(Error::File(FileError::TemplateOnly)),
        }
    }

    /// How a `.skraft` file was last seen: the default when it says nothing, or nothing
    /// readable (a view state never fails an opening).
    pub fn file_view(bytes: &[u8]) -> FileView {
        zip::ZipArchive::new(Cursor::new(bytes)).ok().and_then(|mut zip| view_entry(&mut zip)).unwrap_or_default()
    }

    /// The picture of the model a `.skraft` file carries (a PNG), read from it alone: the
    /// file's other entries are not read. None when it has none, or one too large.
    pub fn file_thumbnail(file: impl Read + std::io::Seek) -> Option<Vec<u8>> {
        let mut zip = zip::ZipArchive::new(file).ok()?;
        let entry = zip.by_name(THUMBNAIL).ok()?;
        let mut out = Vec::new();
        match entry.take(MAX_THUMBNAIL + 1).read_to_end(&mut out) {
            Ok(read) if read as u64 <= MAX_THUMBNAIL => Some(out),
            _ => None,
        }
    }

    /// The document of a `.skraft` or `.skraftmat` file, and what it holds.
    pub fn read_file(bytes: &[u8]) -> Result<(Document, Content)> {
        let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|_| Error::File(FileError::NotZip))?;
        let paths: Vec<String> =
            zip.file_names().map(|n| n.map(|n| n.into_owned())).collect::<std::result::Result<_, _>>().map_err(file_err)?;
        let mut left = expansion_limit(bytes.len());
        let mut read = |name: &str| -> Result<Vec<u8>> {
            let entry = zip.by_name(name).map_err(|_| Error::File(FileError::MissingEntry(name.to_owned())))?;
            let declared = entry.size();
            read_entry(entry, declared, &mut left).map_err(|e| file_err(format!("{name}: {e}")))?.ok_or(Error::File(FileError::TooLarge))
        };
        let manifest: Manifest = serde_json::from_slice(&read(MANIFEST)?).map_err(|e| file_err(format!("{MANIFEST}: {e}")))?;
        check_header(&manifest.format, manifest.version, manifest.revision)?;
        let document = read(DOCUMENT)?;
        let mut solids = FastMap::default();
        let mut images = FastMap::default();
        // The solids' entries, kept as they are for the next save (solids::SavedEntries).
        let mut raw = Vec::new();
        for path in paths {
            if let Some(name) = path.strip_prefix(TEXTURES).and_then(|n| n.rsplit_once('.')).map(|(id, _)| id.to_owned()) {
                images.insert(name, Arc::<[u8]>::from(read(&path)?));
                continue;
            }
            let name = [BREPS, CACHE].iter().find_map(|dir| path.strip_prefix(dir)).and_then(|n| n.strip_suffix(".json"));
            let Some(name) = name.map(str::to_owned) else { continue };
            let bytes = read(&path)?;
            let solid: Solid = serde_json::from_slice(&bytes).map_err(|e| file_err(format!("{path}: {e}")))?;
            solid
                .check_read(Some(bytes.len() as u64))
                .map_err(|reason| Error::File(FileError::BadSolid { entry: path.clone(), reason }))?;
            let solid = Arc::new(solid);
            raw.push((path, name.clone(), solid.clone()));
            solids.insert(name, solid);
        }
        let scope = solids::reading(solids, images);
        let doc = if catch_up::behind(manifest.revision) {
            serde_json::from_slice::<serde_json::Value>(&document).map_err(|e| file_err(format!("{DOCUMENT}: {e}"))).and_then(
                |mut value| {
                    if let Some(view) = view_entry(&mut zip) {
                        catch_up::with_view(manifest.revision, &mut value, view);
                    }
                    catch_up::catch_up(manifest.revision, &mut value);
                    serde_json::from_value::<Document>(value).map_err(|e| file_err(format!("{DOCUMENT}: {e}")))
                },
            )
        } else {
            serde_json::from_slice::<Document>(&document).map_err(|e| file_err(format!("{DOCUMENT}: {e}")))
        };
        drop(scope);
        let doc = doc?.settled()?;
        for (path, name, solid) in raw {
            if let Some(entry) = raw_entry(&mut zip, &path) {
                doc.saved.keep(&solid, name, entry);
            }
        }
        Ok((doc, manifest.content))
    }

    /// The document as one JSON, its B-reps inline: what a recording of the journal starts
    /// from (docs/control-protocol.md), and the tests'.
    pub fn to_json(&self) -> Result<String> {
        serde_json::to_string(&JsonOut { format: FORMAT, version: VERSION, revision: REVISION, document: self }).map_err(file_err)
    }

    /// The document of [`Document::to_json`]'s text.
    pub fn from_json(text: &str) -> Result<Document> {
        let h: Header = serde_json::from_str(text).map_err(file_err)?;
        check_header(&h.format, h.version, h.revision)?;
        if catch_up::behind(h.revision) {
            let mut value = serde_json::from_str::<JsonIn<serde_json::Value>>(text).map_err(file_err)?.document;
            catch_up::catch_up(h.revision, &mut value);
            return serde_json::from_value::<Document>(value).map_err(file_err)?.settled();
        }
        serde_json::from_str::<JsonIn<Document>>(text).map_err(file_err)?.document.settled()
    }

    /// A document just read: checked, its automatic names settled, the images no material uses
    /// dropped (a finish's texture is not read: [`crate::document::Catalog`]).
    fn settled(mut self) -> Result<Document> {
        self.prune_assets();
        self.check()?;
        self.check_props()?;
        self.settle_link_names();
        self.settle_names(None);
        self.parts_options = self.parts_options.map(crate::cutlist::PartsOptions::complete);
        Ok(self)
    }

    /// The solids the document is made of, by address: its leaf bodies' that no profile builds.
    /// The others are computed from them (parts' shapes, profiled bodies', compositions'): caches.
    fn source_solids(&self) -> FastSet<*const Solid> {
        let mut out = FastSet::default();
        for c in self.components.values() {
            if let ComponentKind::Part(p) = &c.kind {
                for d in p.bodies.iter().filter(|d| d.profile.is_none() && d.composition.is_none()) {
                    out.insert(Arc::as_ptr(&d.solid));
                }
            }
        }
        out
    }

    /// The structural invariants a file must keep: the root a module, known components, no
    /// cycle, ids below `next_id` — unique in the document for components, within their
    /// module for occurrences and within their part for bodies and their occurrences (docs/model/data-model.md),
    /// every occurrence's body there, guides within their
    /// component and apart from its occurrences or bodies —, a positive body in every part, its
    /// shape there exactly when it is not plain ([`Part::is_plain`]), and only its bodies
    /// marked failed.
    fn check(&self) -> Result<()> {
        self.module(self.root).map_err(|_| Error::File(FileError::RootNotModule))?;
        self.check_materials()?;
        // The drawing's ids and the components' are unique together.
        let mut seen = HashSet::new();
        self.check_drawing(&mut seen)?;
        for (key, c) in &self.components {
            self.check_component(*key, c, &mut seen)?;
        }
        self.check_generators()
    }

    /// Fails with `bad(id)` when `id` is not below `next_id` or is already in `seen`; else
    /// puts it there.
    fn check_fresh(&self, seen: &mut HashSet<Id>, id: Id, bad: fn(Id) -> FileError) -> Result<()> {
        if id.0 >= self.next_id || !seen.insert(id) {
            return Err(Error::File(bad(id)));
        }
        Ok(())
    }

    /// [`Self::check`]'s materials: ids below `next_id`, textures present, a sequence's coats,
    /// their type's values.
    fn check_materials(&self) -> Result<()> {
        for (id, m) in self.materials.iter() {
            if id.0 >= self.next_id {
                return Err(Error::File(FileError::BadMaterialId(*id)));
            }
            if m.textures().any(|t| !t.is_valid() || !self.assets.contains_key(&t.image)) || m.core().is_some() && !m.kind().has_core() {
                return Err(Error::File(FileError::BadTexture(*id)));
            }
            // A sequence lays coats of the catalog, never sequences (docs/decisions/0057).
            if m.coats().iter().any(|c| self.materials.get(c).is_none_or(|c| c.kind() != crate::MaterialKind::Coat)) {
                return Err(Error::File(FileError::UnknownMaterial(*id)));
            }
            // Its type's values (docs/decisions/0064-material-standards-and-parts-list-groups.md).
            if m.spec.type_spec().normalized().is_none() || m.spec.rates().is_some_and(|r| !r.is_valid()) {
                return Err(Error::File(FileError::BadMaterialId(*id)));
            }
        }
        Ok(())
    }

    /// [`Self::check`]'s drawing (docs/ui/drawing.md): ids fresh, images present, views
    /// resolved, what hangs on a view beside it, occurrences of known compositions, no
    /// composition holding itself, a paper's corner only on a sheet.
    fn check_drawing(&self, seen: &mut HashSet<Id>) -> Result<()> {
        let d = &self.drawing;
        for p in &d.presentations {
            self.check_fresh(seen, p.id, FileError::BadDrawing)?;
            for s in &p.sheets {
                self.check_fresh(seen, s.id, FileError::BadDrawing)?;
            }
        }
        for (key, b) in &d.compositions {
            if *key != b.id {
                return Err(Error::File(FileError::BadDrawing(b.id)));
            }
            self.check_fresh(seen, b.id, FileError::BadDrawing)?;
        }
        for (container, elements) in d.containers() {
            for e in elements {
                self.check_fresh(seen, e.id, FileError::BadDrawing)?;
                let beside = e.kind.hung_on().is_none_or(|v| elements.iter().any(|x| x.id == v));
                let fine = beside
                    && (e.anchor.is_none() || e.kind.takes_anchor())
                    && e.rotation.is_finite()
                    && (e.rotation == 0.0 || (e.kind.takes_turn() && e.kind.occurrence().is_none()))
                    && match &e.kind {
                        crate::ElementKind::Image { asset, .. } => self.assets.contains_key(asset),
                        crate::ElementKind::View(_) => d.resolve(e.id).is_some(),
                        crate::ElementKind::Occurrence(i) => {
                            d.composition(i.composition).is_some()
                                && match container {
                                    crate::Container::Sheet(_) => true,
                                    crate::Container::Composition(b) => !d.reaches(i.composition, b),
                                }
                        }
                        _ => true,
                    };
                if !fine {
                    return Err(Error::File(FileError::BadDrawing(e.id)));
                }
            }
        }
        Ok(())
    }

    /// [`Self::check`]'s component `c`, filed under `key`: its id fresh, its behaviour, its
    /// guides, then its part's or module's own.
    fn check_component(&self, key: Id, c: &Component, seen: &mut HashSet<Id>) -> Result<()> {
        if key != c.id {
            return Err(Error::File(FileError::Misfiled { id: c.id, key }));
        }
        self.check_fresh(seen, c.id, FileError::BadComponentId)?;
        if !c.behavior.is_valid() {
            return Err(Error::File(FileError::BadBehavior(c.id)));
        }
        // A component's guides, apart from its occurrences or bodies.
        let mut here = HashSet::new();
        for g in &c.guides {
            if g.id.0 >= self.next_id || !g.shape.is_valid() || !here.insert(g.id) {
                return Err(Error::File(FileError::BadGuide(g.id)));
            }
        }
        match &c.kind {
            ComponentKind::Part(p) => self.check_part(c.id, p, &mut here),
            ComponentKind::Module(a) => self.check_module(c.id, a, &mut here),
        }
    }

    /// [`Self::check`]'s part `p` of component `id`, its ids apart from those in `here`: its
    /// bodies and their occurrences, its compositions, its failures, its materials, its shape.
    fn check_part(&self, id: Id, p: &Part, here: &mut HashSet<Id>) -> Result<()> {
        for d in &p.bodies {
            if d.id.0 >= self.next_id || !here.insert(d.id) || d.imprint.as_ref().is_some_and(|r| !r.clearance.is_valid()) {
                return Err(Error::File(FileError::BadBodyId(d.id)));
            }
        }
        // A linked body is a machining (docs/model/bodies.md#links).
        for b in p.descendants() {
            let linked_off = |d: &crate::Body| d.source == crate::BodySource::Linked && b.sign != crate::Sign::Negative;
            if b.id.0 >= self.next_id || !here.insert(b.id) || p.body(b.body).is_none_or(linked_off) {
                return Err(Error::File(FileError::BadBodyId(b.id)));
            }
        }
        // A composition: its failures among its children, no composition holding itself, at any
        // depth. Without a positive child it is empty, as a part may be (docs/model/bodies.md
        // « Empty parts »).
        for d in &p.bodies {
            let Some(g) = &d.composition else { continue };
            if g.failed.iter().any(|id| !g.children.iter().any(|b| b.id == *id))
                || crate::document::used_bodies(&p.bodies, &g.children).contains(&d.id)
            {
                return Err(Error::File(FileError::BadBodyId(d.id)));
            }
        }
        if p.failed.iter().any(|id| p.child(*id).is_none()) {
            return Err(Error::File(FileError::ShapeOutOfStep(id)));
        }
        for m in p.materials_held() {
            if !self.materials.contains_key(&m) {
                return Err(Error::File(FileError::UnknownMaterial(m)));
            }
        }
        if p.is_plain() != p.shape.is_none() {
            return Err(Error::File(FileError::ShapeOutOfStep(id)));
        }
        Ok(())
    }

    /// [`Self::check`]'s module `a` of component `id`, its ids apart from those in `here`: its
    /// occurrences (of known components, no cycle) and its links.
    fn check_module(&self, id: Id, a: &Module, here: &mut HashSet<Id>) -> Result<()> {
        for o in a.children() {
            if o.id.0 >= self.next_id {
                return Err(Error::File(FileError::BadOccurrenceId(o.id)));
            }
            if !here.insert(o.id) {
                return Err(Error::File(FileError::DuplicateOccurrence { occurrence: o.id, module: id }));
            }
            self.component(o.component)?;
            if o.component == self.root || self.contains_component(o.component, id) {
                return Err(Error::Cycle);
            }
        }
        // A link whose path no longer leads anywhere is broken, not malformed
        // (docs/decisions/0055-linked-bodies-through-imprints.md).
        for l in a.links() {
            if l.id.0 >= self.next_id
                || !here.insert(l.id)
                || l.source.is_empty()
                || l.receiver.is_empty()
                || !crate::ops::is_rigid(&l.seat)
            {
                return Err(Error::File(FileError::BadLink(l.id)));
            }
        }
        Ok(())
    }

    /// [`Self::check`]'s generators: their parts made there (or, chained, in a source), one at
    /// least, their source a part's content (maybe emptied, as a part may be), their kind well formed (docs/model/generators.md).
    fn check_generators(&self) -> Result<()> {
        let mut here = HashSet::new();
        for g in &self.generators {
            let generated = |d: &crate::Body| d.source == crate::BodySource::Generated;
            let made = |o: &crate::GeneratorOutput| match self.part(o.part) {
                Ok(p) => p.body(o.body).is_some_and(generated),
                Err(_) => self.generator(o.part).is_some_and(|x| x.source.body(o.body).is_some_and(generated)),
            };
            let source = &g.source;
            let sound = source.descendants().all(|b| source.body(b.body).is_some());
            if g.id.0 >= self.next_id
                || self.components.contains_key(&g.id)
                || !here.insert(g.id)
                || !sound
                || g.outputs.is_empty()
                || !g.outputs.iter().all(|o| made(o) && g.kind.keys().contains(&o.key))
                || g.kind.check().is_err()
            {
                return Err(Error::File(FileError::BadGenerator(g.id)));
            }
        }
        Ok(())
    }
}

/// `#[serde(with)]` for a field of a solid: [`solids`].
pub(crate) mod solid {
    pub(crate) use super::solids::{de as deserialize, ser as serialize};
}

pub(crate) use solids::SavedEntries;

/// `#[serde(with)]` for a field of an optional solid: [`solids`].
pub(crate) mod solid_opt {
    use std::sync::Arc;

    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    use skraft_kernel::Solid;

    struct Out<'a>(&'a Arc<Solid>);

    impl Serialize for Out<'_> {
        fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
            super::solids::ser(self.0, s)
        }
    }

    struct In(Arc<Solid>);

    impl<'de> Deserialize<'de> for In {
        fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
            super::solids::de(d).map(In)
        }
    }

    pub(crate) fn serialize<S: Serializer>(solid: &Option<Arc<Solid>>, s: S) -> Result<S::Ok, S::Error> {
        solid.as_ref().map(Out).serialize(s)
    }

    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Arc<Solid>>, D::Error> {
        Ok(Option::<In>::deserialize(d)?.map(|i| i.0))
    }
}

/// How the document's solids serialise: inline, as their record — or, while a file is written
/// or read ([`writing`], [`reading`]), as the name of their entry, 128 bits of the BLAKE3 hash
/// of their record's JSON: the same solid twice, one entry. The state lives in a thread-local
/// for the time of one `serde_json` call, serde passing nothing down to a field's serialiser.
pub(crate) mod solids {
    use std::cell::RefCell;
    use std::fmt;

    use serde::de::{self, MapAccess, SeqAccess, Visitor};
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    use std::io::{Cursor, Write};
    use std::sync::{Mutex, Weak};

    use zip::write::SimpleFileOptions;

    use super::{Arc, BTreeMap, FastMap, FastSet, Solid};

    /// An entry's name: hexadecimal digits of the hash.
    const NAME_LEN: usize = 32;

    enum State {
        Writing(Entries),
        /// The solids and the images (their bytes) by their entries' names.
        Reading(FastMap<String, Arc<Solid>>, FastMap<String, Arc<[u8]>>),
    }

    thread_local! {
        static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
    }

    /// The entries of a file being written: by name, each a one-entry ZIP holding the record's
    /// JSON deflated ([`SavedEntries`]), copied as it is into the file.
    #[derive(Default)]
    pub(super) struct Entries {
        /// The solids the document is made of, by address; the others are caches.
        made_of: FastSet<*const Solid>,
        /// The document's entries already made.
        saved: SavedEntries,
        pub(super) sources: BTreeMap<String, Arc<[u8]>>,
        /// Only those not among the sources: a cache equal to a source is that source.
        pub(super) caches: BTreeMap<String, Arc<[u8]>>,
        /// The images, by their entries' names (`<id>.<ext>`).
        pub(super) images: BTreeMap<String, Arc<[u8]>>,
    }

    impl Entries {
        fn name(&mut self, solid: &Arc<Solid>) -> serde_json::Result<String> {
            let (name, entry) = self.saved.entry(solid)?;
            if self.made_of.contains(&Arc::as_ptr(solid)) {
                self.caches.remove(&name);
                self.sources.insert(name.clone(), entry);
            } else if !self.sources.contains_key(&name) {
                self.caches.insert(name.clone(), entry);
            }
            Ok(name)
        }
    }

    /// The entries of a document's solids, made when a file is written or kept when one is read
    /// ([`crate::Document`]'s `saved`): by the solid's address, the solid — weakly, which keeps
    /// its address its own while the entry lives — its entry's name and the entry, a one-entry
    /// ZIP whose entry is its record's JSON deflated. A solid never changes behind its `Arc`:
    /// a save serialises, hashes and deflates only the solids it has not met
    /// (docs/io/file-format.md#saving-again). Shared by the document's clones (the history's
    /// snapshots); never compared.
    #[derive(Clone, Default)]
    pub(crate) struct SavedEntries(Arc<Mutex<FastMap<usize, Saved>>>);

    struct Saved {
        solid: Weak<Solid>,
        name: String,
        entry: Arc<[u8]>,
    }

    impl PartialEq for SavedEntries {
        fn eq(&self, _: &Self) -> bool {
            true
        }
    }

    impl fmt::Debug for SavedEntries {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("SavedEntries")
        }
    }

    impl SavedEntries {
        fn map(&self) -> std::sync::MutexGuard<'_, FastMap<usize, Saved>> {
            self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
        }

        /// How many it keeps.
        #[cfg(test)]
        pub(crate) fn len(&self) -> usize {
            self.map().len()
        }

        /// Drops the entries of the solids gone.
        fn prune(&self) {
            self.map().retain(|_, s| s.solid.strong_count() > 0);
        }

        /// `solid`'s entry and its name: kept, else made.
        fn entry(&self, solid: &Arc<Solid>) -> serde_json::Result<(String, Arc<[u8]>)> {
            let at = Arc::as_ptr(solid) as usize;
            if let Some(s) = self.map().get(&at).filter(|s| std::ptr::eq(s.solid.as_ptr(), Arc::as_ptr(solid))) {
                return Ok((s.name.clone(), s.entry.clone()));
            }
            let json = serde_json::to_vec(&**solid)?;
            let name = blake3::hash(&json).to_hex()[..NAME_LEN].to_owned();
            let entry = deflated(&json).map_err(serde_json::Error::io)?;
            self.keep(solid, name.clone(), entry.clone());
            Ok((name, entry))
        }

        /// Keeps `entry`, named `name`, as `solid`'s.
        pub(super) fn keep(&self, solid: &Arc<Solid>, name: String, entry: Arc<[u8]>) {
            let saved = Saved { solid: Arc::downgrade(solid), name, entry };
            self.map().insert(Arc::as_ptr(solid) as usize, saved);
        }
    }

    /// A one-entry ZIP holding `json` deflated, as a file's entries are.
    fn deflated(json: &[u8]) -> std::io::Result<Arc<[u8]>> {
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        zip.start_file("entry", SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated))?;
        zip.write_all(json)?;
        Ok(zip.finish()?.into_inner().into())
    }

    /// The solids written as entries until [`Writing::finish`]; `made_of`: those the
    /// document is made of, by address; `saved`: its entries already made, those of the solids
    /// gone dropped.
    pub(super) fn writing(made_of: FastSet<*const Solid>, saved: SavedEntries) -> Writing {
        saved.prune();
        STATE.set(Some(State::Writing(Entries { made_of, saved, ..Entries::default() })));
        Writing
    }

    pub(super) struct Writing;

    impl Writing {
        /// The entries written since.
        pub(super) fn finish(self) -> Entries {
            match STATE.take() {
                Some(State::Writing(e)) => e,
                _ => Entries::default(),
            }
        }
    }

    impl Drop for Writing {
        fn drop(&mut self) {
            STATE.set(None);
        }
    }

    /// The solids and the images read by their entries' names, from `solids` and `images`,
    /// until dropped.
    pub(super) fn reading(solids: FastMap<String, Arc<Solid>>, images: FastMap<String, Arc<[u8]>>) -> Reading {
        STATE.set(Some(State::Reading(solids, images)));
        Reading
    }

    /// `#[serde(with)]` for the document's images ([`crate::Asset`]): inline, each its kind and
    /// its bytes in base64; while a file is written or read, its kind, its bytes an entry
    /// `textures/<id>.<ext>`.
    pub(crate) mod images {
        use super::*;
        use crate::io::assets::{Asset, ImageKind};

        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Stored {
            Entry(ImageKind),
            Inline(Asset),
        }

        pub(crate) fn serialize<S: Serializer>(assets: &BTreeMap<String, Asset>, s: S) -> Result<S::Ok, S::Error> {
            let writing = STATE.with_borrow_mut(|state| match state {
                Some(State::Writing(entries)) => {
                    for (id, a) in assets {
                        entries.images.insert(format!("{id}.{}", a.kind.extension()), a.bytes.clone());
                    }
                    true
                }
                _ => false,
            });
            match writing {
                true => s.collect_map(assets.iter().map(|(id, a)| (id, a.kind))),
                false => assets.serialize(s),
            }
        }

        pub(crate) fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<BTreeMap<String, Asset>, D::Error> {
            let stored = BTreeMap::<String, Stored>::deserialize(d)?;
            stored
                .into_iter()
                .map(|(id, s)| {
                    let asset = match s {
                        Stored::Inline(a) => a,
                        Stored::Entry(kind) => {
                            let bytes = STATE.with_borrow(|state| match state {
                                Some(State::Reading(_, images)) => images.get(&id).cloned(),
                                _ => None,
                            });
                            let bytes = bytes.ok_or_else(|| de::Error::custom(format!("image {id} missing")))?;
                            Asset::new(bytes)
                                .filter(|a| a.kind == kind)
                                .ok_or_else(|| de::Error::custom(format!("image {id} unreadable")))?
                        }
                    };
                    Ok((id, asset))
                })
                .collect()
        }
    }

    pub(super) struct Reading;

    impl Drop for Reading {
        fn drop(&mut self) {
            STATE.set(None);
        }
    }

    pub(crate) fn ser<S: Serializer>(solid: &Arc<Solid>, s: S) -> Result<S::Ok, S::Error> {
        let name = STATE.with_borrow_mut(|state| match state {
            Some(State::Writing(entries)) => Some(entries.name(solid)),
            _ => None,
        });
        match name {
            Some(name) => s.serialize_str(&name.map_err(serde::ser::Error::custom)?),
            None => solid.serialize(s),
        }
    }

    pub(crate) fn de<'de, D: Deserializer<'de>>(d: D) -> Result<Arc<Solid>, D::Error> {
        d.deserialize_any(SolidVisitor)
    }

    /// A record inline, or an entry's name while reading a file.
    struct SolidVisitor;

    impl<'de> Visitor<'de> for SolidVisitor {
        type Value = Arc<Solid>;

        fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
            f.write_str("a B-rep record or the name of its entry")
        }

        fn visit_str<E: de::Error>(self, name: &str) -> Result<Arc<Solid>, E> {
            STATE
                .with_borrow(|state| match state {
                    Some(State::Reading(solids, _)) => solids.get(name).cloned(),
                    _ => None,
                })
                .ok_or_else(|| E::custom(format!("B-rep {name} missing")))
        }

        fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Arc<Solid>, A::Error> {
            inline(Solid::deserialize(de::value::MapAccessDeserializer::new(map))?)
        }

        fn visit_seq<A: SeqAccess<'de>>(self, seq: A) -> Result<Arc<Solid>, A::Error> {
            inline(Solid::deserialize(de::value::SeqAccessDeserializer::new(seq))?)
        }
    }

    /// A record inline, checked as one from outside is (docs/io/file-format.md#untrusted-files):
    /// a file's entries are checked as they are read, a JSON's records here.
    fn inline<E: de::Error>(solid: Solid) -> Result<Arc<Solid>, E> {
        solid.check_read(None).map_err(E::custom)?;
        Ok(Arc::new(solid))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn readable_keeps_plain_arrays_on_one_line_and_strings_as_they_are() {
        let value = serde_json::json!({
            "t": [1.0, -2.5e-7, 3],
            "name": "a [1, 2] \"b\\\" [",
            "list": [[1, 2], {"p": [0, 0]}, "s"],
            "none": [],
            "flags": [true, null],
        });
        let pretty = serde_json::to_vec_pretty(&value).unwrap();
        let out = String::from_utf8(super::readable(&pretty)).unwrap();
        assert_eq!(serde_json::from_str::<serde_json::Value>(&out).unwrap(), value);
        assert!(out.contains(r#""t": [1.0, -2.5e-7, 3]"#), "{out}");
        assert!(out.contains(r#""p": [0, 0]"#), "{out}");
        assert!(out.contains(r#""flags": [true, null]"#), "{out}");
        assert!(out.contains(r#""name": "a [1, 2] \"b\\\" [""#), "{out}");
        assert!(out.contains("\"none\": []"), "{out}");
    }
}

/// What a save costs on real files (ignored; `BENCH_FILES`: their paths, `:` between them):
/// `BENCH_FILES=… cargo nextest run --workspace --run-ignored only -E 'test(bench_save)'
/// --no-capture`. Opened, then saved: with the entries the file gave, again, and with none
/// kept (every solid serialised and deflated).
#[cfg(test)]
mod bench {
    use std::time::Instant;

    use super::*;

    fn ms(t: Instant) -> f64 {
        t.elapsed().as_secs_f64() * 1e3
    }

    #[test]
    #[ignore]
    fn bench_save() {
        let Ok(files) = std::env::var("BENCH_FILES") else { return };
        for path in files.split(':') {
            let bytes = std::fs::read(path).unwrap();
            let t = Instant::now();
            let doc = Document::from_file(&bytes).unwrap();
            let open = ms(t);
            let t = Instant::now();
            let first = doc.to_file().unwrap();
            let first_ms = ms(t);
            let t = Instant::now();
            let again = doc.to_file().unwrap();
            let again_ms = ms(t);
            let mut cold = doc.clone();
            cold.saved = Default::default();
            let t = Instant::now();
            let fresh = cold.to_file().unwrap();
            let cold_ms = ms(t);
            assert_eq!(again, fresh, "{path}: the entries kept give the same file");
            let name = std::path::Path::new(path).file_name().unwrap().to_string_lossy();
            eprintln!(
                "{name}: {:.1} MB, open {open:.0} ms | save after opening {first_ms:.0} ms, again {again_ms:.0} ms, \
                 none kept {cold_ms:.0} ms | same bytes as the file read: {}",
                bytes.len() as f64 / 1e6,
                first == bytes,
            );
        }
    }
}
