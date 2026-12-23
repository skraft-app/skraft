//! The components' thumbnails (docs/ui/components-library.md#thumbnails): one picture per part or
//! module, drawn off screen by the viewport's renderer ([`skraft_render::Renderer::render_picture`]),
//! kept per document under a key of what it shows. The library asks for the ones it
//! shows ([`Thumbnails::get`]); the viewport draws those asked for at its next frame, a few
//! within a time budget ([`crate::workspaces::common::viewport::Viewport`]), the nature's icon standing in meanwhile.

use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::rc::Rc;

use glam::DAffine3;
use skraft_model::{Document, FastMap, Id};
use skraft_tools::Editor;

/// A thumbnail's side in the grid, in points.
pub const TILE: f32 = 64.0;
/// The most thumbnails kept, all documents together: the least recently shown go first.
pub const CAP: usize = 300;
/// The most placements a module's thumbnail draws (a model of many copies: the first ones).
const MAX_PLACEMENTS: usize = 5000;

/// A part mesh and its placements, each with the material it shows.
pub type PartPlaces = (Id, Vec<(DAffine3, skraft_model::Seen)>);

/// What a component's thumbnail draws, in its own axes: each part mesh, at its placements
/// (with the material each one shows), and a hash of all of it.
pub struct Content {
    pub parts: Vec<PartPlaces>,
    hash: u64,
}

impl Content {
    /// The whole model: the root's content, as placed in the world.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn model(doc: &Document) -> Content {
        Content::of(doc, doc.root())
    }

    /// What `component` of `doc` draws, in its own axes.
    pub fn of(doc: &Document, component: Id) -> Content {
        // Each part in its own material, its placements in the walk's order.
        let placed: Vec<(Id, DAffine3, skraft_model::Seen)> = match doc.part(component) {
            Ok(p) => vec![(component, DAffine3::IDENTITY, p.shown())],
            Err(_) => doc.shown_parts_below(component, MAX_PLACEMENTS).into_iter().map(|pp| (pp.part, pp.transform, pp.shown())).collect(),
        };
        let mut parts: Vec<PartPlaces> = Vec::new();
        let mut index: FastMap<Id, usize> = FastMap::default();
        for (part, t, seen) in placed {
            let i = *index.entry(part).or_insert_with(|| {
                parts.push((part, Vec::new()));
                parts.len() - 1
            });
            parts[i].1.push((t, seen));
        }
        let mut h = std::hash::DefaultHasher::new();
        for (p, places) in &parts {
            p.0.hash(&mut h);
            for (t, m) in places {
                for v in t.to_cols_array() {
                    v.to_bits().hash(&mut h);
                }
                m.hash(&mut h);
                // A colour, a coat changed: drawn again.
                let coats = m.over.map(|o| doc.coats_of(o)).unwrap_or_default();
                let under = m.under.and_then(|u| doc.material(u).ok());
                for x in under.into_iter().chain(coats.into_iter().map(|(_, c)| c)) {
                    (x.color, x.coat().map(|(b, i)| (b, i.to_bits()))).hash(&mut h);
                }
            }
        }
        Content { parts, hash: h.finish() }
    }
}

/// A thumbnail drawn.
struct Thumb {
    picture: skraft_render::Picture,
    texture: egui::TextureId,
    key: u64,
    /// The last tick it was shown at.
    used: u64,
}

/// A thumbnail asked for, to draw.
pub struct Wanted {
    pub doc: u64,
    pub component: Id,
    pub key: u64,
    pub content: Rc<Content>,
}

#[derive(Default)]
pub struct Thumbnails {
    /// What each component's thumbnail draws, made again when its document changes (its
    /// history's revision).
    contents: HashMap<(u64, Id), (u64, Rc<Content>)>,
    shown: HashMap<(u64, Id), Thumb>,
    wanted: Vec<Wanted>,
    /// The documents closed: their thumbnails freed at the next draw.
    dropped: Vec<u64>,
    tick: u64,
    /// A hash of the theme's colours a thumbnail is drawn in ([`Thumbnails::set_theme`]).
    theme: u64,
    /// The view of a component's box ([`Thumbnails::preview`]).
    preview: Preview,
}

/// The view of a component's box (docs/decisions/0069-resource-editors-in-modal-boxes.md): one
/// picture, turned and zoomed, drawn again when what it shows or how changes.
#[derive(Default)]
struct Preview {
    want: Option<PreviewWant>,
    /// Its picture, its texture and the key it was drawn at.
    shown: Option<(skraft_render::Picture, egui::TextureId, u64)>,
    /// Asked for since the last frame: else the box closed, its texture freed.
    asked: bool,
}

/// The view asked for: its content, the direction it looks from and the one its scale frames it
/// from, its zoom (1: framed on its box), its size in pixels, its ground (linear RGB).
pub struct PreviewWant {
    pub content: Rc<Content>,
    pub eye: glam::DVec3,
    pub framed: glam::DVec3,
    pub zoom: f64,
    /// How far it is moved across the picture, in its widths and heights (down positive).
    pub pan: glam::DVec2,
    pub ground: [f32; 3],
    pub size: [u32; 2],
    key: u64,
}

impl Thumbnails {
    /// What its pictures take on the GPU (the render statistics).
    pub fn gpu_bytes(&self) -> u64 {
        let shown: u64 = self.shown.values().map(|t| t.picture.bytes()).sum();
        shown + self.preview.shown.as_ref().map_or(0, |(p, _, _)| p.bytes())
    }

    /// The theme the thumbnails are drawn in: any colour of it changed (a palette, not only
    /// light / dark), each is drawn again.
    pub fn set_theme(&mut self, theme: &skraft_theme::Theme) {
        let mut h = std::hash::DefaultHasher::new();
        for c in [theme.ui.view, theme.face_front, theme.face_back, theme.edge, theme.grid] {
            c.map(f32::to_bits).hash(&mut h);
        }
        self.theme = h.finish();
    }

    /// The thumbnail of `component` (document `doc`, shown by `editor`) at `px` pixels, if
    /// drawn: the one drawn before while a new one is due. Asks for it when it is missing or
    /// out of date and its meshes are all there (a component placed nowhere has none in the
    /// scene: its icon stays).
    pub fn get(&mut self, doc: u64, editor: &Editor, component: Id, px: u32) -> Option<egui::TextureId> {
        let revision = editor.history().revision();
        let content = match self.contents.get(&(doc, component)) {
            Some((r, c)) if *r == revision => c.clone(),
            _ => {
                let c = Rc::new(Content::of(editor.document(), component));
                self.contents.insert((doc, component), (revision, c.clone()));
                c
            }
        };
        let key = key(editor, &content, self.theme, px);
        let shown = self.shown.get_mut(&(doc, component));
        let current = shown.as_ref().is_some_and(|t| Some(t.key) == key);
        let texture = shown.map(|t| {
            t.used = self.tick;
            t.texture
        });
        if let Some(key) = key.filter(|_| !current)
            && !self.wanted.iter().any(|w| w.doc == doc && w.component == component)
        {
            self.wanted.push(Wanted { doc, component, key, content });
        }
        texture
    }

    /// Are thumbnails waiting to be drawn?
    pub fn pending(&self) -> bool {
        !self.wanted.is_empty() || self.preview.want.is_some()
    }

    /// The box's view of `content` (shown by `editor`), looked at from the direction `eye`,
    /// its scale framing it from `framed`, zoomed by `zoom` and moved by `pan`, `size` pixels, on `ground`: the one
    /// drawn before while a new one is due.
    pub fn preview(
        &mut self,
        editor: &Editor,
        content: Rc<Content>,
        (eye, framed): (glam::DVec3, glam::DVec3),
        (zoom, pan): (f64, glam::DVec2),
        size: [u32; 2],
        ground: [f32; 3],
    ) -> Option<egui::TextureId> {
        self.preview.asked = true;
        let key = key(editor, &content, self.theme, size[0]).map(|k| {
            let mut h = std::hash::DefaultHasher::new();
            (k, size[1], eye.to_array().map(f64::to_bits), framed.to_array().map(f64::to_bits), zoom.to_bits()).hash(&mut h);
            pan.to_array().map(f64::to_bits).hash(&mut h);
            ground.map(f32::to_bits).hash(&mut h);
            h.finish()
        });
        let current = self.preview.shown.as_ref().is_some_and(|(_, _, k)| Some(*k) == key);
        if let Some(key) = key.filter(|_| !current) {
            self.preview.want = Some(PreviewWant { content, eye, framed, zoom, pan, ground, size, key });
        }
        self.preview.shown.as_ref().map(|(_, t, _)| *t)
    }

    /// The box's view asked for, to draw now (taken out).
    pub fn take_preview(&mut self) -> Option<PreviewWant> {
        self.preview.want.take()
    }

    /// The picture to draw the box's view into: its own again when of `size`.
    pub fn preview_picture(&self, size: [u32; 2]) -> Option<&skraft_render::Picture> {
        self.preview.shown.as_ref().filter(|(p, _, _)| p.size() == size).map(|(p, _, _)| p)
    }

    /// The box's view drawn as `w` asked, into `picture` shown as `texture` (none: its own
    /// picture again). Returns the texture it replaces, to free.
    pub fn preview_drawn(&mut self, w: &PreviewWant, new: Option<(skraft_render::Picture, egui::TextureId)>) -> Option<egui::TextureId> {
        match new {
            None => {
                if let Some(s) = &mut self.preview.shown {
                    s.2 = w.key;
                }
                None
            }
            Some((picture, texture)) => self.preview.shown.replace((picture, texture, w.key)).map(|(_, t, _)| t).filter(|t| *t != texture),
        }
    }

    /// The thumbnails asked for, to draw now (taken out).
    pub fn take_wanted(&mut self) -> Vec<Wanted> {
        std::mem::take(&mut self.wanted)
    }

    /// Gives back those not drawn this frame (the time budget spent).
    pub fn defer(&mut self, rest: Vec<Wanted>) {
        self.wanted = rest;
    }

    /// The picture to draw `w` into: its own again when of `size`, else a new one.
    pub fn picture_for(&mut self, w: &Wanted, size: [u32; 2]) -> Option<&skraft_render::Picture> {
        self.shown.get(&(w.doc, w.component)).filter(|t| t.picture.size() == size).map(|t| &t.picture)
    }

    /// `w` drawn into `picture`, shown as `texture`. Returns the texture it replaces, to free.
    pub fn drawn(&mut self, w: &Wanted, picture: skraft_render::Picture, texture: egui::TextureId) -> Option<egui::TextureId> {
        let thumb = Thumb { picture, texture, key: w.key, used: self.tick };
        self.shown.insert((w.doc, w.component), thumb).map(|t| t.texture).filter(|t| *t != texture)
    }

    /// `w` drawn again into its own picture.
    pub fn redrawn(&mut self, w: &Wanted) {
        if let Some(t) = self.shown.get_mut(&(w.doc, w.component)) {
            t.key = w.key;
        }
    }

    /// The textures to free: the closed documents', and the least recently shown past
    /// [`CAP`]. Call once per frame, with the textures still registered.
    pub fn evict(&mut self) -> Vec<egui::TextureId> {
        self.tick += 1;
        let mut freed = Vec::new();
        // The box closed: its view goes.
        if !std::mem::take(&mut self.preview.asked) {
            self.preview.want = None;
            if let Some((_, t, _)) = self.preview.shown.take() {
                freed.push(t);
            }
        }
        if !self.dropped.is_empty() {
            let dropped = std::mem::take(&mut self.dropped);
            self.shown.retain(|(doc, _), t| {
                let keep = !dropped.contains(doc);
                if !keep {
                    freed.push(t.texture);
                }
                keep
            });
            self.contents.retain(|(doc, _), _| !dropped.contains(doc));
        }
        if self.shown.len() > CAP {
            let mut by_age: Vec<((u64, Id), u64)> = self.shown.iter().map(|(k, t)| (*k, t.used)).collect();
            by_age.sort_by_key(|(_, used)| *used);
            for (k, _) in by_age.into_iter().take(self.shown.len() - CAP) {
                if let Some(t) = self.shown.remove(&k) {
                    freed.push(t.texture);
                }
            }
        }
        freed
    }

    /// Every picture goes, drawn again when next shown: their textures, to free.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn free(&mut self) -> Vec<egui::TextureId> {
        let preview = self.preview.shown.take().map(|(_, t, _)| t);
        self.shown.drain().map(|(_, t)| t.texture).chain(preview).collect()
    }

    /// Document `doc` closed: its thumbnails go.
    pub fn drop_document(&mut self, doc: u64) {
        self.dropped.push(doc);
        self.wanted.retain(|w| w.doc != doc);
    }
}

/// The key of a thumbnail: what it draws, its meshes' revisions, the theme, its size; none
/// while a mesh it needs is missing.
fn key(editor: &Editor, content: &Content, theme: u64, px: u32) -> Option<u64> {
    if content.parts.is_empty() {
        return None;
    }
    let scene = editor.scene();
    let mut h = std::hash::DefaultHasher::new();
    content.hash.hash(&mut h);
    for (p, _) in &content.parts {
        scene.definition_mesh(*p)?.revision.hash(&mut h);
    }
    (theme, px).hash(&mut h);
    Some(h.finish())
}

#[cfg(test)]
mod tests {
    use glam::DVec3;
    use skraft_kernel::Inline;
    use skraft_model::{EntityPath, Operation, Primitive};

    use super::*;

    fn add(e: &mut Editor, origin: DVec3) -> Id {
        let root = e.document().root();
        let p = Primitive::Box { origin, size: DVec3::splat(10.0) };
        e.apply(Operation::AddPrimitive { context: root, primitive: p, placement: DAffine3::IDENTITY, material: None })
            .unwrap()
            .unwrap()
            .created[0]
    }

    #[test]
    fn a_thumbnail_draws_its_parts_where_its_module_places_them() {
        let mut e = Editor::new(Document::new(), Box::new(Inline::default()));
        let root = e.document().root();
        let a = add(&mut e, DVec3::ZERO);
        let b = add(&mut e, DVec3::new(100.0, 0.0, 0.0));
        let g = e.apply(Operation::Group { context: root, entities: vec![a, b], name: None }).unwrap().unwrap().created[0];
        let doc = e.document();
        let asm = doc.resolve(&EntityPath::root(g)).unwrap().component;
        let pa = doc.resolve(&EntityPath::new(vec![g], a)).unwrap().component;

        // A part: itself, once, in its own axes.
        let part = Content::of(doc, pa);
        assert_eq!(part.parts.len(), 1);
        assert_eq!(part.parts[0].1, vec![(DAffine3::IDENTITY, skraft_model::Seen::NONE)]);

        // A module: its parts as placed in it.
        let content = Content::of(doc, asm);
        assert_eq!(content.parts.len(), 2);
        let at = |c: &Content, k: usize| c.parts[k].1[0].0.translation;
        assert!((at(&content, 1) - at(&content, 0) - DVec3::new(100.0, 0.0, 0.0)).length() < 1e-9);
        assert_eq!(doc.shown_parts_below(asm, 1).len(), 1, "the first ones only, past the most drawn");

        // Its parts painted oak: drawn in oak; a hidden part left out.
        let oak = e
            .apply(Operation::AddMaterial { name: "Chêne".into(), color: [180, 140, 90], kind: Default::default(), spec: None })
            .unwrap()
            .unwrap()
            .material
            .unwrap();
        let targets = vec![skraft_model::EntityPath::root(g)];
        e.apply(Operation::PaintParts {
            targets,
            layer: skraft_model::Family::Finish,
            material: Some(oak),
            scope: skraft_model::Scope::All,
        })
        .unwrap();
        let paint = Operation::SetHidden { context: Id(0), entities: vec![b], hidden: true };
        e.apply(Operation::At { parent: vec![g], unique: false, op: Box::new(paint) }).unwrap();
        let painted = Content::of(e.document(), asm);
        assert_eq!(painted.parts.len(), 1, "the hidden part left out");
        assert_eq!(painted.parts[0].1[0].1.top(), Some(oak));
        assert_ne!(painted.hash, content.hash, "drawn again");
    }

    /// What the whole model's thumbnail draws, of 200 parts placed 25 times each, a few of
    /// them hidden: the walk of its document (ignored; run with
    /// `cargo nextest run --workspace --run-ignored only bench_thumbnail_content --no-capture`).
    #[test]
    #[ignore]
    fn bench_thumbnail_content() {
        let mut e = Editor::new(Document::new(), Box::new(Inline::default()));
        let root = e.document().root();
        let parts: Vec<Id> = (0..200).map(|i| add(&mut e, DVec3::new(20.0 * i as f64, 0.0, 0.0))).collect();
        for k in 1..25 {
            let transform = DAffine3::from_translation(DVec3::Y * 20.0 * k as f64);
            e.apply(Operation::Duplicate { context: root, entities: parts.clone(), transform }).unwrap();
        }
        e.apply(Operation::SetHidden { context: root, entities: parts[..10].to_vec(), hidden: true }).unwrap();
        let n = 200;
        let t = std::time::Instant::now();
        for _ in 0..n {
            let content = Content::model(e.document());
            assert_eq!(content.parts.iter().map(|(_, places)| places.len()).sum::<usize>(), 4990);
        }
        eprintln!("thumbnail content: {:>8.3} ms", t.elapsed().as_secs_f64() * 1e3 / n as f64);
    }
}
