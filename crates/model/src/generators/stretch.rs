//! A stretch reaching parts made stretches their sources (docs/model/generators.md#the-parts-made).

use super::*;
use crate::FastSet;
use crate::stretch::{StretchPlan, anchor_move, change_numbers, further, relative};

/// A generator's source a stretch reaches through the parts it made (docs/decisions/0078-generators-parts-made-from-a-source.md):
/// what a stretch's preview draws — the source stretched where it lies, the parts made hidden.
#[derive(Clone, Debug)]
pub struct SourceStretched {
    pub generator: Id,
    /// The source's axes to the world, at the first part made reached.
    pub to_world: DAffine3,
    /// The stretch in the source's axes, as the operation applies it.
    pub stretch: Stretch,
    /// The parts it made beside the parts the stretch reaches, those included, by their paths
    /// from the model: all follow their source.
    pub made: Vec<EntityPath>,
}

/// The parts one generator made a stretch reaches side by side — at most one occurrence of each
/// of its keys, among the occurrences of one module ([`Document::made_images`]): what one
/// stretch of its source changes together. A part made placed four times (a table's legs) is
/// four images; a module of slabs, one.
#[derive(Clone, Debug)]
pub(crate) struct MadeImage {
    pub generator: Id,
    /// Its occurrences' paths from the occurrences stretched.
    pub members: Vec<Vec<Id>>,
    /// The stretch its source takes, in the source's axes, as the first of its members a cutter
    /// crosses sees it (`members[first]`); `None` when the cutters cross none: each is moved as
    /// any occurrence, its source kept.
    pub stretch: Option<(usize, Stretch)>,
    /// How far, along the stretch's axis, the modules on the way moved their origins.
    pub shift: f64,
}

/// The parts made one image holds among the occurrences of one module
/// ([`Document::made_images`]): indices into them.
pub(crate) struct ImageAt {
    pub generator: Id,
    keys: Vec<OutputKey>,
    pub members: Vec<usize>,
    /// Those a cutter crosses, in order.
    pub crossed: Vec<usize>,
    /// Others of its generator's parts beside them, in the module, are not reached (one panel
    /// of a carcass picked alone): its members crossed are detached, then stretched as any part.
    pub partial: bool,
    /// A member picked itself is crossed along an axis its generator fixes (a panel across its
    /// thickness, [`GeneratorKind::fixes`]): the source stretched would only move it, so its
    /// members crossed are detached, then stretched as any part.
    pub fixed: bool,
}

impl ImageAt {
    /// Its source stretched: a cutter crosses it, it is whole, and its generator can make it so.
    pub fn follows(&self) -> bool {
        !self.crossed.is_empty() && !self.partial && !self.fixed
    }

    /// Its members crossed detached before the stretch, then stretched as any part.
    pub fn detached(&self) -> bool {
        !self.crossed.is_empty() && (self.partial || self.fixed)
    }
}

/// The pieces of one laying of a generator's source among occurrences ([`images_of`]).
pub(super) struct Image<K> {
    pub(super) generator: Id,
    /// What each member stands for, and its index.
    pub(super) keys: Vec<K>,
    pub(super) members: Vec<usize>,
}

/// The occurrences of one module, each by the generator and the key it stands for (none: no
/// piece), sorted into images: a source has one of each key, so a piece goes with the first
/// image of its generator lacking its own — wherever it lies, moved aside or not.
pub(super) fn images_of<K: PartialEq>(pieces: impl IntoIterator<Item = Option<(Id, K)>>) -> Vec<Image<K>> {
    let mut images: Vec<Image<K>> = Vec::new();
    for (k, piece) in pieces.into_iter().enumerate() {
        let Some((generator, key)) = piece else { continue };
        match images.iter_mut().find(|x| x.generator == generator && !x.keys.contains(&key)) {
            Some(x) => {
                x.keys.push(key);
                x.members.push(k);
            }
            None => images.push(Image { generator, keys: vec![key], members: vec![k] }),
        }
    }
    images
}

/// One change of a generator's source and the images taking it ([`Document::stretch_made`]).
struct SourceChange<'a> {
    /// What the stretch does to the source's pieces, up to a move ([`change_numbers`]).
    key: Vec<i64>,
    /// The source's stretch, relative to its anchor.
    stretch: Stretch,
    /// The canonical axis, and the first piece's move, relative to its anchor, of the image it
    /// was made for.
    axis: DVec3,
    first: f64,
    /// The images taking it, each with its first piece's move relative to its anchor, and how
    /// far its anchor moves.
    with: Vec<(&'a MadeImage, f64, DVec3)>,
}

impl SourceChange<'_> {
    /// How far, in the source's axes, the parts of an image whose first piece moves by `first`
    /// past its anchor, moving by `anchor`, move to show the change: its anchor's move, and the
    /// rest when it was made for another.
    fn moved(&self, first: f64, anchor: DVec3) -> DVec3 {
        anchor + further(self.axis, first, self.first)
    }

    /// How far the anchor of the image the change was made for moves.
    fn anchor(&self) -> DVec3 {
        self.with[0].2
    }

    fn size(&self) -> usize {
        self.with.iter().map(|(i, _, _)| i.members.len()).sum()
    }
}

/// The path from the model of the occurrence `path` (from the module `context` leads into)
/// leads to.
fn member_path(context: &[Id], path: &[Id]) -> Option<EntityPath> {
    let (&entity, inner) = path.split_last()?;
    Some(EntityPath::new(context.iter().chain(inner).copied().collect(), entity))
}

impl Document {
    /// The parts made among the occurrences `occs` of one module (each placed in the axes of `s`,
    /// `crossed[k]` when a cutter crosses `occs[k]`, as the stretch's plan finds it,
    /// [`Document::reach`]) sorted into images ([`MadeImage`]): each its generator, its members
    /// (indices into `occs`, in order), those a cutter crosses, and — `holder` given, the
    /// children of the module at the top of the stretch — whether it is partial (another of
    /// them stands for a key of its generator it lacks) or fixed (a member crossed along an axis
    /// its generator fixes). A module standing for a part made consumed by another generator
    /// (generators chained) counts as that part.
    pub(crate) fn made_images(
        &self,
        occs: &[(ComponentOccurrence, DAffine3)],
        s: &Stretch,
        crossed: &[bool],
        holder: Option<&[ComponentOccurrence]>,
    ) -> Vec<ImageAt> {
        let piece = |(o, _): &(ComponentOccurrence, DAffine3)| {
            let (g, first) = self.standing_for(o.component)?;
            Some((g.id, o.key.clone().unwrap_or(first.key)))
        };
        let image = |Image { generator, keys, members }: Image<OutputKey>| {
            let crossed: Vec<usize> = members.iter().copied().filter(|&k| crossed[k]).collect();
            // Picked itself (`holder`: the occurrences picked), a part crossed along an axis its
            // generator fixes.
            let fixed = holder.is_some()
                && keys.iter().zip(&members).filter(|(_, k)| crossed.contains(k)).any(|(key, &k)| {
                    let (o, t) = &occs[k];
                    self.part(o.component).is_ok()
                        && self.generator(generator).is_some_and(|g| {
                            g.outputs.iter().find(|x| x.key == *key).is_some_and(|out| {
                                let axis = s.in_frame(&(*t * self.source_in_part(o))).axis();
                                g.kind.fixes(key, &out.frame, axis)
                            })
                        })
                });
            ImageAt { generator, keys, members, crossed, partial: false, fixed }
        };
        let mut images: Vec<ImageAt> = images_of(occs.iter().map(piece)).into_iter().map(image).collect();
        if let Some(holder) = holder {
            let reached: BTreeSet<Id> = occs.iter().map(|(o, _)| o.id).collect();
            for o in holder.iter().filter(|o| !reached.contains(&o.id)) {
                let Some((g, first)) = self.standing_for(o.component) else { continue };
                let key = o.key.clone().unwrap_or(first.key);
                for image in images.iter_mut().filter(|x| x.generator == g.id && !x.keys.contains(&key)) {
                    image.partial = true;
                }
            }
            // A module standing for a part made (generators chained) is not detached: its image
            // follows its source still.
            for image in &mut images {
                image.partial &= image.crossed.iter().all(|&k| self.module(occs[k].0.component).is_err());
            }
        }
        images
    }

    /// The sources the stretch planned by `plan` reaches through parts made, one per image a
    /// cutter crosses, as [`Document::stretch_made`] stretches them: what its preview draws.
    pub fn sources_stretched(&self, plan: &StretchPlan) -> Result<Vec<SourceStretched>> {
        let context = &plan.context;
        // The stretch's axis in the world: the modules on the way move their origins along it.
        let along = (self.transform_of(context)? * plan.frame).transform_vector3(plan.stretch.axis());
        let images = &plan.images;
        let path_of = |path: &[Id]| member_path(context, path);
        let reached: Vec<EntityPath> = images.iter().flat_map(|i| i.members.iter().filter_map(|m| path_of(m))).collect();
        let mut out: Vec<SourceStretched> = Vec::new();
        for image in images {
            let Some((first, local)) = &image.stretch else { continue };
            let Some(p) = path_of(&image.members[*first]) else { continue };
            let Ok(o) = self.resolve(&p) else { continue };
            let to_world =
                DAffine3::from_translation(along * image.shift) * self.transform_of(&p.occurrences)? * o.transform * self.source_in_part(o);
            let mut made: Vec<EntityPath> = image.members.iter().filter_map(|m| path_of(m)).collect();
            // Its generator's parts beside them the stretch does not reach follow too.
            if let Ok(m) = self.context_of(&p.occurrences).and_then(|c| self.module(c)) {
                let beside: Vec<EntityPath> = m
                    .children()
                    .iter()
                    .filter(|x| self.standing_for(x.component).is_some_and(|(g, _)| g.id == image.generator))
                    .map(|x| EntityPath::new(p.occurrences.clone(), x.id))
                    .filter(|x| !reached.contains(x))
                    .collect();
                made.extend(beside);
            }
            out.push(SourceStretched { generator: image.generator, to_world, stretch: local.clone(), made });
        }
        Ok(out)
    }

    /// The sources of the images of the plan `plan` (paths from the module its context leads
    /// into, after [`Document::stretch_tree`]: its modules maybe made unique) a cutter crosses
    /// stretched,
    /// the images taking one change of a generator sharing one source, chosen as a component's
    /// change is (docs/model/twins.md): under « all occurrences » the change most of
    /// its images take made in place, the others on copies of the generator — every change on a
    /// copy when an image is only moved, keeping its source; under « Celle-ci » in place only
    /// when it is the generator's one change and its parts are placed nowhere else. A copy
    /// (`copy_generator`) has the images taking it place its parts — a module on the way still
    /// shared copied onto them (`copy_module_onto`) (docs/model/generators.md#the-parts-made).
    pub(crate) fn stretch_made(&mut self, plan: &StretchPlan, scope: Scope, solver: &mut dyn Solver) -> Result<()> {
        let (context, images) = (&plan.context[..], &plan.images[..]);
        let counts = self.counts_in_model();
        let generators: BTreeSet<Id> = images.iter().map(|i| i.generator).collect();
        for generator in generators {
            let mine: Vec<&MadeImage> = images.iter().filter(|i| i.generator == generator).collect();
            let reached: FastSet<(Id, Id)> = mine.iter().flat_map(|i| &i.members).filter_map(|path| self.held_at(context, path)).collect();
            let source = &self.generator(generator).ok_or(Error::NotFound(generator))?.source;
            // Its changes, each with the images taking it: keyed as a component's, by what the
            // stretch does to the source's pieces up to a move (docs/model/twins.md); the
            // source's origin following its anchor, as a component's (docs/tools/stretch.md#anchors).
            let mut changes: Vec<SourceChange> = Vec::new();
            for image in &mine {
                let Some((_, s)) = &image.stretch else { continue };
                let anchor = s.extent(source.shape()).map_or(0.0, |(lo, hi)| anchor_move(s, lo, hi));
                let stretch = relative(s, anchor);
                let (key, axis, first) = change_numbers(&stretch, |s, out| source.piece_moves(s, out));
                let anchor = s.axis() * anchor;
                match changes.iter_mut().find(|c| c.key == key) {
                    Some(c) => c.with.push((image, first, anchor)),
                    None => changes.push(SourceChange { key, stretch, axis, first, with: vec![(image, first, anchor)] }),
                }
            }
            if changes.is_empty() {
                continue;
            }
            let moved = mine.iter().any(|i| i.stretch.is_none());
            let in_place = match scope {
                Scope::All if !moved => changes.iter().enumerate().max_by_key(|(_, c)| c.size()).map(|(k, _)| k),
                Scope::All => None,
                Scope::This => {
                    let g = self.generator(generator).ok_or(Error::NotFound(generator))?;
                    let parts: BTreeSet<Id> = g.outputs.iter().map(|o| o.part).filter(|p| self.part(*p).is_ok()).collect();
                    let placed: u64 = parts.iter().map(|p| counts.get(p).copied().unwrap_or(0)).sum();
                    let here = changes[0]
                        .with
                        .iter()
                        .flat_map(|(i, _, _)| &i.members)
                        .filter(|path| {
                            member_path(context, path).is_some_and(|p| self.resolve(&p).is_ok_and(|o| parts.contains(&o.component)))
                        })
                        .count() as u64;
                    (!moved && changes.len() == 1 && placed <= here).then_some(0)
                }
            };
            // The copies first, from the source as it was.
            for (k, c) in changes.iter().enumerate() {
                if Some(k) == in_place {
                    continue;
                }
                let (copy, parts) = self.copy_generator(generator)?;
                for path in c.with.iter().flat_map(|(i, _, _)| &i.members) {
                    self.place_copies(context, path, &parts)?;
                }
                self.on_source(copy, |d, id| d.stretch_part(id, &c.stretch, solver))?;
            }
            if let Some(k) = in_place {
                self.on_source(generator, |d, id| d.stretch_part(id, &changes[k].stretch, solver))?;
                self.shift_unreached(generator, &reached, changes[k].anchor())?;
            }
            // Each image's parts moved as far as its source's anchor, and past it when it took
            // a change made for another.
            for c in &changes {
                for (image, first, anchor) in &c.with {
                    let by = c.moved(*first, *anchor);
                    if by.length() > 1e-12 {
                        for path in &image.members {
                            self.shift_made(context, path, by)?;
                        }
                    }
                }
            }
        }
        Ok(())
    }

    /// The module holding the occurrence `path` leads to from the module `context` leads into,
    /// and that occurrence.
    fn held_at(&self, context: &[Id], path: &[Id]) -> Option<(Id, Id)> {
        let p = member_path(context, path)?;
        Some((self.context_of(&p.occurrences).ok()?, p.entity))
    }

    /// Moves the parts `generator` made the stretch does not reach (not in `reached`, by their
    /// modules and occurrences) by its source's anchor move `by`, in their own axes: they show
    /// its source's change in place as the parts reached do, as a component's occurrences the
    /// walk does not reach (`move_unreached`, docs/tools/stretch.md#anchors).
    fn shift_unreached(&mut self, generator: Id, reached: &FastSet<(Id, Id)>, by: DVec3) -> Result<()> {
        if by.length() <= 1e-12 {
            return Ok(());
        }
        let moves: Vec<(Id, Id, DVec3)> = self
            .components
            .values()
            .filter_map(|c| Some((c.id, c.as_module()?)))
            .flat_map(|(module, a)| a.children().iter().map(move |o| (module, o)))
            .filter(|(module, o)| {
                !reached.contains(&(*module, o.id)) && self.standing_for(o.component).is_some_and(|(g, _)| g.id == generator)
            })
            .map(|(module, o)| (module, o.id, o.transform.transform_vector3(self.source_in_part(o).transform_vector3(by))))
            .collect();
        for (module, occurrence, v) in moves {
            if let Some(o) = self.module_mut(module)?.child_mut(occurrence) {
                o.transform = DAffine3::from_translation(v) * o.transform;
            }
        }
        Ok(())
    }

    /// Moves the occurrence `path` leads to from the module `context` leads into by `by`, in
    /// the axes of the source of the generator it stands for.
    fn shift_made(&mut self, context: &[Id], path: &[Id], by: DVec3) -> Result<()> {
        let Some(EntityPath { occurrences, entity: occurrence, .. }) = member_path(context, path) else { return Ok(()) };
        let module = self.context_of(&occurrences)?;
        let o = self.module(module)?.child(occurrence).ok_or(Error::NotFound(occurrence))?;
        let v = o.transform.transform_vector3(self.source_in_part(o).transform_vector3(by));
        if let Some(o) = self.module_mut(module)?.child_mut(occurrence) {
            o.transform = DAffine3::from_translation(v) * o.transform;
        }
        Ok(())
    }

    /// The occurrence `path` leads to from the module `context` leads into placing the copy
    /// of its part (`copies`), or the first module on the way still placed elsewhere too
    /// copied onto them.
    pub(super) fn place_copies(&mut self, context: &[Id], path: &[Id], copies: &BTreeMap<Id, Id>) -> Result<()> {
        let mut at = self.context_of(context)?;
        for (k, &occurrence) in path.iter().enumerate() {
            let component = self.module(at)?.child(occurrence).ok_or(Error::NotFound(occurrence))?.component;
            let last = k + 1 == path.len();
            let to = if let Some(to) = copies.get(&component) {
                Some(*to)
            } else if self.module(component).is_ok() && (last || self.occurrence_count(component) > 1) {
                // A module standing for a part made (chained), or one placed elsewhere too.
                self.holds_any(component, copies).then(|| self.copy_module_onto(component, copies)).transpose()?
            } else {
                None
            };
            if let Some(to) = to {
                if let Some(o) = self.module_mut(at)?.child_mut(occurrence) {
                    o.component = to;
                }
                return Ok(());
            }
            at = component;
        }
        Ok(())
    }
}
