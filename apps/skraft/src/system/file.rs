//! Opening and saving `.skraft` files (docs/io/file-format.md), importing STEP and SketchUp
//! files: file dialogs on the desktop, a file picker and a download in the browser.

use std::path::Path;
#[cfg(not(target_arch = "wasm32"))]
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

#[cfg(not(target_arch = "wasm32"))]
use skraft_i18n::t;
use skraft_model::Document;

use skraft_tools::texture::LookSlot;

use crate::docs::DocId;

pub use skraft_model::EXTENSION;
/// Materials alone (docs/io/file-format.md): exported, imported into a model.
pub const MATERIALS_EXTENSION: &str = "skraftmat";
/// An archive holding Skraft files, or one of them renamed (docs/io/file-format.md#zip-archives).
const ARCHIVE_EXTENSION: &str = "zip";
/// The extensions of the files the app opens as they are.
const SKRAFT_EXTENSIONS: &[&str] = &[EXTENSION, MATERIALS_EXTENSION, crate::workspaces::drawing::templates::EXTENSION];
/// The images a texture takes (docs/render/look.md#textures).
pub const IMAGE_EXTENSIONS: &[&str] = &["png", "jpg", "jpeg", "PNG", "JPG", "JPEG"];

/// The extensions of the files the app imports (docs/io/step-import.md,
/// docs/io/skp-import.md).
pub const IMPORT_EXTENSIONS: &[&str] = &["step", "stp", "skp", "STEP", "STP", "SKP"];

/// What a file dialog ended with. Dialogs never block: a modal one (rfd's `FileDialog`) runs a
/// nested event loop inside winit's event handler, which panics on macOS ("tried to handle event
/// while another event is currently being handled") as soon as another event is queued — the
/// kernel's thread waking the UI, say. So they run asynchronously (a sheet on macOS) and their
/// outcome lands here, collected by the app on its next frame.
pub enum Outcome {
    /// A file read: its name and bytes.
    Opened { name: String, bytes: Vec<u8> },
    /// A file read from a ZIP archive: its name and bytes.
    Unzipped { name: String, bytes: Vec<u8> },
    /// A file to import read: its name (without folders) and bytes.
    Imported { name: String, bytes: Vec<u8> },
    /// A file dropped on the window could not be read: its name, why.
    ReadFailed { name: String, error: String },
    /// A file picked that the app neither opens nor imports (web: the pickers do not filter):
    /// its name.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    Unsupported { name: String },
    /// An image picked for the texture of `material`, in document `doc`.
    TextureImage { doc: DocId, material: skraft_model::Id, slot: LookSlot, bytes: Vec<u8> },
    /// A file written that is not a document's (materials exported): where.
    Written { path: String },
    /// A file exported (a drawing's PDF) written: where — to be opened from its toast.
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    Exported { path: String },
    /// Writing it failed (the message is ready to show).
    WriteFailed { error: String },
    /// A print job failed once its dialog was closed (Windows, docs/io/printing.md).
    #[cfg_attr(not(windows), allow(dead_code))]
    PrintFailed { error: String },
    /// Document `doc` written to `path`, as it was at history `revision`.
    Saved { doc: DocId, path: String, revision: u64 },
    /// Writing document `doc` failed (the message is ready to show).
    SaveFailed { doc: DocId, error: String },
    /// The save dialog for document `doc` was dismissed (desktop: the browser downloads).
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    SaveCancelled { doc: DocId },
}

/// The outcomes of the file dialogs, collected by the app.
#[derive(Clone, Default)]
pub struct Inbox(Arc<Mutex<Vec<Outcome>>>);

impl Inbox {
    /// The outcomes since the last call.
    pub fn take(&self) -> Vec<Outcome> {
        self.0.lock().map(|mut v| std::mem::take(&mut *v)).unwrap_or_default()
    }

    /// The file `name` read, to open: itself, or what it holds when it is a ZIP archive.
    fn put_opened(&self, name: String, bytes: Vec<u8>) {
        if !has_extension(Path::new(&name), &[ARCHIVE_EXTENSION]) {
            return self.put(Outcome::Opened { name, bytes });
        }
        let short = crate::docs::file_name(&name);
        match skraft_model::zipped_files(bytes, SKRAFT_EXTENSIONS) {
            Ok(files) => {
                for (own, bytes) in files {
                    self.put(Outcome::Unzipped { name: own.unwrap_or_else(|| renamed_back(short)), bytes });
                }
            }
            Err(e) => self.put(Outcome::ReadFailed { name: short.to_owned(), error: e.to_string() }),
        }
    }

    pub(crate) fn put(&self, outcome: Outcome) {
        if let Ok(mut v) = self.0.lock() {
            v.push(outcome);
        }
    }
}

/// Runs `fut` (a dialog) off the UI thread on the desktop…
#[cfg(not(target_arch = "wasm32"))]
fn spawn(fut: impl std::future::Future<Output = ()> + Send + 'static) {
    std::thread::spawn(move || pollster::block_on(fut));
}

/// …in the page's executor on the web.
#[cfg(target_arch = "wasm32")]
fn spawn(fut: impl std::future::Future<Output = ()> + 'static) {
    wasm_bindgen_futures::spawn_local(fut);
}

/// Asks for a file to open; its bytes arrive in `inbox`.
pub fn open(inbox: &Inbox, ctx: &egui::Context) {
    pick("Skraft", &[EXTENSION, ARCHIVE_EXTENSION], Dropped::Open, inbox, ctx);
}

/// Asks for a file — `extensions`, under the filter `kind` — and reads it: it arrives in `inbox`
/// as `as_kind` says (desktop). The browser's picker does not filter: iOS turns each extension
/// into a system file type and drops those it cannot, keeping only the others — a `.skp` known
/// to an app on the device greys the `.step` files out, and with none known nothing is
/// filtered. So on the web any file is picked and taken by its extension, as a file dropped
/// on the window (docs/io/file-format.md#extension-and-file-associations).
fn pick(kind: &'static str, extensions: &'static [&'static str], as_kind: Dropped, inbox: &Inbox, ctx: &egui::Context) {
    let inbox = inbox.clone();
    let ctx = ctx.clone();
    spawn(async move {
        #[cfg(not(target_arch = "wasm32"))]
        let picked = rfd::AsyncFileDialog::new().add_filter(kind, extensions).pick_file().await;
        #[cfg(target_arch = "wasm32")]
        let picked = {
            let _ = (kind, extensions);
            rfd::AsyncFileDialog::new().pick_file().await
        };
        let Some(f) = picked else { return };
        let short = f.file_name();
        #[cfg(not(target_arch = "wasm32"))]
        let (name, as_kind) = (f.path().display().to_string(), Some(as_kind));
        #[cfg(target_arch = "wasm32")]
        let (name, as_kind) = {
            let _ = as_kind;
            (short.clone(), dropped_kind(std::path::Path::new(&short)))
        };
        let Some(as_kind) = as_kind else {
            inbox.put(Outcome::Unsupported { name: short });
            ctx.request_repaint();
            return;
        };
        let bytes = f.read().await;
        match as_kind {
            Dropped::Open => inbox.put_opened(name, bytes),
            Dropped::Import => inbox.put(Outcome::Imported { name: short, bytes }),
        }
        ctx.request_repaint();
    });
}

/// Reads the file at `path` (a recent file, desktop); its bytes arrive in `inbox`.
#[cfg(not(target_arch = "wasm32"))]
pub fn open_path(path: &str, inbox: &Inbox) -> std::io::Result<()> {
    let bytes = std::fs::read(path)?;
    inbox.put_opened(path.to_owned(), bytes);
    Ok(())
}

/// Asks for a file to import (STEP, SketchUp); its name and bytes arrive in `inbox`.
pub fn import(inbox: &Inbox, ctx: &egui::Context) {
    pick("STEP, SKP", IMPORT_EXTENSIONS, Dropped::Import, inbox, ctx);
}

/// What a file dropped on the window is for, by its extension.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Dropped {
    Open,
    Import,
}

/// Is the extension of `path` one of `extensions`, whatever its case?
fn has_extension(path: &Path, extensions: &[&str]) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|ext| extensions.iter().any(|e| e.eq_ignore_ascii_case(ext)))
}

/// Is `name` a model file's?
pub fn is_skraft(name: &str) -> bool {
    has_extension(Path::new(name), &[EXTENSION])
}

/// The name of a Skraft file renamed to `archive`: « a.skraft.zip » and « a.zip », « a.skraft ».
fn renamed_back(archive: &str) -> String {
    let stem = archive.rsplit_once('.').map_or(archive, |(stem, _)| stem);
    if has_extension(Path::new(stem), SKRAFT_EXTENSIONS) { stem.to_owned() } else { format!("{stem}.{EXTENSION}") }
}

fn dropped_kind(path: &std::path::Path) -> Option<Dropped> {
    if has_extension(path, SKRAFT_EXTENSIONS) || has_extension(path, &[ARCHIVE_EXTENSION]) {
        Some(Dropped::Open)
    } else if has_extension(path, IMPORT_EXTENSIONS) {
        Some(Dropped::Import)
    } else {
        None
    }
}

/// Reads a file dropped on the window: it arrives in `inbox` as one opened or imported from a
/// dialog. `Err`: its name, not a file the app takes.
pub fn drop_file(file: egui::DroppedFileHandle, inbox: &Inbox, ctx: &egui::Context) -> Result<(), String> {
    let short = |p: &std::path::Path| p.file_name().map_or_else(|| p.display().to_string(), |n| n.to_string_lossy().into_owned());
    let Some(kind) = dropped_kind(file.path()) else { return Err(short(file.path())) };
    let inbox = inbox.clone();
    let ctx = ctx.clone();
    spawn(async move {
        #[cfg(not(target_arch = "wasm32"))]
        let bytes = file.bytes();
        #[cfg(target_arch = "wasm32")]
        let bytes = file.bytes_async().await;
        let path = file.path();
        match (bytes, kind) {
            (Ok(bytes), Dropped::Open) => inbox.put_opened(path.display().to_string(), bytes),
            (Ok(bytes), Dropped::Import) => inbox.put(Outcome::Imported { name: short(path), bytes }),
            (Err(error), _) => inbox.put(Outcome::ReadFailed { name: short(path), error }),
        }
        ctx.request_repaint();
    });
    Ok(())
}

/// Is the file at `path` an image a texture takes (PNG, JPEG), by its extension?
pub fn is_image(path: &std::path::Path) -> bool {
    has_extension(path, IMAGE_EXTENSIONS)
}

/// Are files carried over the window, all of them images a texture takes (by their path on the
/// desktop, their type on the web)?
pub fn hovered_images(ctx: &egui::Context) -> bool {
    ctx.input(|i| {
        let image = |f: &egui::HoveredFile| match &f.path {
            Some(path) => is_image(path),
            None => matches!(f.mime.as_str(), "image/png" | "image/jpeg"),
        };
        !i.raw.hovered_files.is_empty() && i.raw.hovered_files.iter().all(image)
    })
}

/// Where the entity info's texture box records the material it showed, for an image dropped
/// at the next frame.
const INFO_DROP: &str = "file::info_texture_drop";
/// Set while the material box is open: images dropped are its, not the entity info's.
const BOX_DROP: &str = "file::box_texture_drop";

/// The frame's start: whether the material box takes images dropped (it is open on an item
/// with a texture), and the material the entity info showed a texture box for last frame, taken.
pub fn drop_targets(ctx: &egui::Context, to_box: bool) -> Option<skraft_model::Id> {
    ctx.data_mut(|d| {
        d.insert_temp(egui::Id::unique(BOX_DROP), to_box);
        d.remove_temp::<Option<skraft_model::Id>>(egui::Id::unique(INFO_DROP)).flatten()
    })
}

/// The entity info shows `material`'s texture box: an image dropped goes to it, unless the
/// material box is open. Whether images are carried over the window for it now.
pub fn info_drop_target(ctx: &egui::Context, material: skraft_model::Id) -> bool {
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique(INFO_DROP), Some(material)));
    !ctx.data(|d| d.get_temp::<bool>(egui::Id::unique(BOX_DROP)).unwrap_or(false)) && hovered_images(ctx)
}

/// Does a texture box say this frame where an image dropped goes (the material box's, the
/// entity info's)?
pub fn texture_drop_shown(ctx: &egui::Context) -> bool {
    ctx.data(|d| {
        d.get_temp::<bool>(egui::Id::unique(BOX_DROP)).unwrap_or(false)
            || d.get_temp::<Option<skraft_model::Id>>(egui::Id::unique(INFO_DROP)).flatten().is_some()
    })
}

/// Reads an image dropped on the window for the texture of `material` (document `doc`) — the
/// material box's, else the entity info's: its bytes arrive in `inbox` as an image picked in
/// the dialog.
pub fn drop_texture(file: egui::DroppedFileHandle, doc: DocId, material: skraft_model::Id, inbox: &Inbox, ctx: &egui::Context) {
    let inbox = inbox.clone();
    let ctx = ctx.clone();
    spawn(async move {
        #[cfg(not(target_arch = "wasm32"))]
        let bytes = file.bytes();
        #[cfg(target_arch = "wasm32")]
        let bytes = file.bytes_async().await;
        inbox.put(match bytes {
            Ok(bytes) => Outcome::TextureImage { doc, material, slot: LookSlot::Faces, bytes },
            Err(error) => {
                Outcome::ReadFailed { name: file.path().file_name().map_or_else(String::new, |n| n.to_string_lossy().into_owned()), error }
            }
        });
        ctx.request_repaint();
    });
}

/// Asks for an image for the texture of `material` (document `doc`) in `slot`; its bytes arrive in `inbox`.
pub fn pick_texture(doc: DocId, material: skraft_model::Id, slot: LookSlot, inbox: &Inbox, ctx: &egui::Context) {
    let inbox = inbox.clone();
    let ctx = ctx.clone();
    spawn(async move {
        let picked = rfd::AsyncFileDialog::new().add_filter("Image", IMAGE_EXTENSIONS).pick_file().await;
        if let Some(f) = picked {
            let bytes = f.read().await;
            inbox.put(Outcome::TextureImage { doc, material, slot, bytes });
            ctx.request_repaint();
        }
    });
}

/// Asks for a `.skraftmat` to import into the shown document: it arrives as a file opened.
pub fn import_materials(inbox: &Inbox, ctx: &egui::Context) {
    pick("Skraft", &[MATERIALS_EXTENSION], Dropped::Open, inbox, ctx);
}

/// Writes `bytes` — materials exported (`.skraftmat`) — where the user says, `name` offered;
/// in the browser, a download.
pub fn export_materials(bytes: Vec<u8>, name: &str, inbox: &Inbox, ctx: &egui::Context) {
    let name = format!("{name}.{MATERIALS_EXTENSION}");
    #[cfg(not(target_arch = "wasm32"))]
    {
        let inbox = inbox.clone();
        let ctx = ctx.clone();
        spawn(async move {
            let picked = rfd::AsyncFileDialog::new().add_filter("Skraft", &[MATERIALS_EXTENSION]).set_file_name(name).save_file().await;
            if let Some(f) = picked {
                let path = f.path().to_path_buf();
                inbox.put(match std::fs::write(&path, &bytes) {
                    Ok(()) => Outcome::Written { path: path.display().to_string() },
                    Err(e) => Outcome::WriteFailed { error: t!("error.io", path = path.display(), error = e) },
                });
                ctx.request_repaint();
            }
        });
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = ctx;
        inbox.put(match download(&name, &bytes) {
            Ok(()) => Outcome::Written { path: name },
            Err(e) => Outcome::WriteFailed { error: format!("{e:?}") },
        });
    }
}

/// Writes `bytes` to a file the user picks (`name` offered, `ext` its extension, `kind` the
/// filter's name); a download on the web. The outcome arrives in `inbox`.
pub fn export_file(bytes: Vec<u8>, name: &str, kind: &str, ext: &str, inbox: &Inbox, ctx: &egui::Context) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let (inbox, ctx, name, kind, ext) = (inbox.clone(), ctx.clone(), name.to_owned(), kind.to_owned(), ext.to_owned());
        spawn(async move {
            let picked = rfd::AsyncFileDialog::new().add_filter(kind, &[ext.as_str()]).set_file_name(name).save_file().await;
            if let Some(f) = picked {
                let path = f.path().to_path_buf();
                inbox.put(match std::fs::write(&path, &bytes) {
                    Ok(()) => Outcome::Exported { path: path.display().to_string() },
                    Err(e) => Outcome::WriteFailed { error: t!("error.io", path = path.display(), error = e) },
                });
                ctx.request_repaint();
            }
        });
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = (ctx, kind, ext);
        inbox.put(match download(name, &bytes) {
            Ok(()) => Outcome::Written { path: name.to_owned() },
            Err(e) => Outcome::WriteFailed { error: format!("{e:?}") },
        });
    }
}

/// Writes `files`, each its name and bytes: one alone as [`export_file`] does; several in a new
/// folder, `folder` or a name after it that is free, where the user picks; one archive on the web.
pub fn export_files(mut files: Vec<(String, Vec<u8>)>, folder: &str, inbox: &Inbox, ctx: &egui::Context) {
    if files.len() == 1 {
        let (name, bytes) = files.remove(0);
        let ext = Path::new(&name).extension().map(|e| e.to_string_lossy().into_owned()).unwrap_or_default();
        return export_file(bytes, &format!("{folder}.{ext}"), &ext.to_uppercase(), &ext, inbox, ctx);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let (inbox, ctx, folder) = (inbox.clone(), ctx.clone(), folder.to_owned());
        spawn(async move {
            if let Some(within) = rfd::AsyncFileDialog::new().pick_folder().await {
                inbox.put(match write_folder(within.path(), &folder, &files) {
                    Ok(path) => Outcome::Exported { path: path.display().to_string() },
                    Err((path, e)) => Outcome::WriteFailed { error: t!("error.io", path = path.display(), error = e) },
                });
                ctx.request_repaint();
            }
        });
    }
    #[cfg(target_arch = "wasm32")]
    match archive(&files) {
        Ok(bytes) => export_file(bytes, &format!("{folder}.zip"), "ZIP", "zip", inbox, ctx),
        Err(e) => inbox.put(Outcome::WriteFailed { error: e.to_string() }),
    }
}

/// `files` in a folder made for them: nothing there is written over.
#[cfg(not(target_arch = "wasm32"))]
fn write_folder(within: &Path, name: &str, files: &[(String, Vec<u8>)]) -> Result<PathBuf, (PathBuf, std::io::Error)> {
    let mut path = within.join(name);
    let mut n = 2;
    while let Err(e) = std::fs::create_dir(&path) {
        if e.kind() != std::io::ErrorKind::AlreadyExists {
            return Err((path, e));
        }
        path = within.join(format!("{name} ({n})"));
        n += 1;
    }
    for (name, bytes) in files {
        let file = path.join(name);
        std::fs::write(&file, bytes).map_err(|e| (file, e))?;
    }
    Ok(path)
}

/// A ZIP archive of `files`, by their names.
#[cfg(any(target_arch = "wasm32", test))]
fn archive(files: &[(String, Vec<u8>)]) -> zip::result::ZipResult<Vec<u8>> {
    use std::io::Write;
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (name, bytes) in files {
        zip.start_file(name.as_str(), zip::write::SimpleFileOptions::default())?;
        zip.write_all(bytes)?;
    }
    Ok(zip.finish()?.into_inner())
}

/// Writes what `encode` makes — an image (« Capturer », docs/ui/capture.md) — as
/// [`export_file`] does; desktop: encoded off the interface's thread first.
pub fn export_encoded(
    encode: impl FnOnce() -> Result<Vec<u8>, String> + Send + 'static,
    name: &str,
    kind: &'static str,
    ext: &'static str,
    inbox: &Inbox,
    ctx: &egui::Context,
) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let (inbox, ctx, name) = (inbox.clone(), ctx.clone(), name.to_owned());
        std::thread::spawn(move || match encode() {
            Ok(bytes) => export_file(bytes, &name, kind, ext, &inbox, &ctx),
            Err(error) => {
                inbox.put(Outcome::WriteFailed { error });
                ctx.request_repaint();
            }
        });
    }
    #[cfg(target_arch = "wasm32")]
    match encode() {
        Ok(bytes) => export_file(bytes, name, kind, ext, inbox, ctx),
        Err(error) => inbox.put(Outcome::WriteFailed { error }),
    }
}

/// What a save writes: the document, how it was seen, the picture of its model.
pub struct Saved<'a> {
    pub document: &'a Document,
    pub view: &'a skraft_model::FileView,
    pub thumbnail: Option<&'a [u8]>,
}

/// Saves `saved` (document `doc`, at history `revision`): to `path` if given (desktop), else
/// asking where (`name`: the name offered). The outcome arrives in `inbox`, with `doc`:
/// another tab may be shown by then.
pub fn save(doc: DocId, saved: Saved<'_>, revision: u64, path: Option<&str>, name: &str, inbox: &Inbox, ctx: &egui::Context) {
    let bytes = match saved.document.to_file_pictured(saved.view, saved.thumbnail) {
        Ok(t) => t,
        Err(e) => return inbox.put(Outcome::SaveFailed { doc, error: e.to_string() }),
    };
    #[cfg(not(target_arch = "wasm32"))]
    {
        let write = move |path: std::path::PathBuf| match std::fs::write(&path, &bytes) {
            Ok(()) => Outcome::Saved { doc, path: path.display().to_string(), revision },
            Err(e) => Outcome::SaveFailed { doc, error: t!("error.io", path = path.display(), error = e) },
        };
        match path {
            Some(p) => inbox.put(write(p.into())),
            None => {
                let inbox = inbox.clone();
                let ctx = ctx.clone();
                let name = format!("{name}.{EXTENSION}");
                spawn(async move {
                    let picked = rfd::AsyncFileDialog::new().add_filter("Skraft", &[EXTENSION]).set_file_name(name).save_file().await;
                    inbox.put(match picked {
                        Some(f) => write(f.path().to_path_buf()),
                        None => Outcome::SaveCancelled { doc },
                    });
                    ctx.request_repaint();
                });
            }
        }
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = ctx;
        let fallback = format!("{name}.{EXTENSION}");
        let name = path.and_then(|p| p.rsplit('/').next()).unwrap_or(&fallback).to_owned();
        inbox.put(match download(&name, &bytes) {
            Ok(()) => Outcome::Saved { doc, path: name, revision },
            Err(e) => Outcome::SaveFailed { doc, error: format!("{e:?}") },
        });
    }
}

/// Offers `bytes` as a file download.
#[cfg(target_arch = "wasm32")]
fn download(name: &str, bytes: &[u8]) -> Result<(), wasm_bindgen::JsValue> {
    use wasm_bindgen::JsCast;
    let parts = js_sys::Array::of1(&js_sys::Uint8Array::from(bytes));
    let props = web_sys::BlobPropertyBag::new();
    props.set_type("application/x-skraft");
    let blob = web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &props)?;
    let url = web_sys::Url::create_object_url_with_blob(&blob)?;
    let doc = web_sys::window().and_then(|w| w.document()).ok_or("no document")?;
    let a: web_sys::HtmlAnchorElement = doc.create_element("a")?.dyn_into()?;
    a.set_href(&url);
    a.set_download(name);
    a.click();
    web_sys::Url::revoke_object_url(&url)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn a_folder_already_there_is_left_alone() {
        let within = std::env::temp_dir().join(format!("skraft-write-folder-{}", std::process::id()));
        std::fs::create_dir_all(&within).unwrap();
        let files = |b: &[u8]| vec![("a.dxf".to_owned(), b.to_vec())];
        let first = super::write_folder(&within, "x", &files(b"1")).unwrap();
        let second = super::write_folder(&within, "x", &files(b"2")).unwrap();
        assert_eq!((first.file_name().unwrap(), second.file_name().unwrap()), ("x".as_ref(), "x (2)".as_ref()));
        assert_eq!(std::fs::read(first.join("a.dxf")).unwrap(), b"1");
        std::fs::remove_dir_all(&within).unwrap();
    }

    use super::{Dropped, dropped_kind};
    use std::path::Path;

    #[test]
    fn a_dropped_file_is_opened_or_imported_by_its_extension() {
        for name in ["a.skraft", "/b/c.SKRAFT", "m.skraftmat", "t.skrafttpl", "c.skraft.zip", "d.ZIP"] {
            assert_eq!(dropped_kind(Path::new(name)), Some(Dropped::Open), "{name}");
        }
        for name in ["a.step", "b.STP", "/c/d.Step", "e.skp", "f.SKP"] {
            assert_eq!(dropped_kind(Path::new(name)), Some(Dropped::Import), "{name}");
        }
        for name in ["a.png", "b", ".skraft", ".zip"] {
            assert_eq!(dropped_kind(Path::new(name)), None, "{name}");
        }
    }

    /// An archive gives the files it holds, or itself under its name before it was renamed; any
    /// other one is refused.
    #[test]
    fn a_zip_archive_opens_what_it_holds() {
        let model = skraft_model::Document::new().to_file().unwrap();
        let archive = |files: &[(&str, &[u8])]| {
            super::archive(&files.iter().map(|(name, bytes)| ((*name).to_owned(), bytes.to_vec())).collect::<Vec<_>>()).unwrap()
        };
        let opened = |name: &str, bytes: Vec<u8>| {
            let inbox = super::Inbox::default();
            inbox.put_opened(name.to_owned(), bytes);
            let said = inbox.take().into_iter().map(|o| match o {
                super::Outcome::Opened { name, .. } => format!("file {name}"),
                super::Outcome::Unzipped { name, bytes } => {
                    assert_eq!(bytes, model);
                    format!("unzipped {name}")
                }
                super::Outcome::ReadFailed { name, .. } => format!("failed {name}"),
                _ => unreachable!(),
            });
            said.collect::<Vec<_>>()
        };
        assert_eq!(opened("/a/b.skraft", model.clone()), ["file /a/b.skraft"]);
        for name in ["/a/b.skraft.zip", "/a/b.zip", "b.ZIP"] {
            assert_eq!(opened(name, model.clone()), ["unzipped b.skraft"], "{name}");
        }
        let two = archive(&[("x/c.skraft", &model[..]), ("__MACOSX/x/._c.skraft", b"?"), ("photo.png", b"?"), ("d.SKRAFT", &model)]);
        assert_eq!(opened("/a/b.zip", two), ["unzipped c.skraft", "unzipped d.SKRAFT"]);
        assert_eq!(opened("/a/b.zip", archive(&[("photo.png", b"?")])), ["failed b.zip"]);
        assert_eq!(opened("/a/b.zip", b"not a zip".to_vec()), ["failed b.zip"]);
    }
}
