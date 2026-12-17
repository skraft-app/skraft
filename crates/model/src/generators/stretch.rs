//! A stretch reaching parts made stretches their sources (docs/model/generators.md#the-parts-made).

use super::*;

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

/// The same change of a source: two stretches deforming it alike, the axis taken the canonical
/// way (its first component not negative), as a component's change is signed.
fn same_change(a: &Stretch, b: &Stretch) -> bool {
    fn canonical(s: &Stretch) -> (DVec3, Vec<f64>, Vec<f64>) {
        let a = s.axis();
        let flip = [a.x, a.y, a.z].into_iter().find(|x| x.abs() > 1e-6).is_some_and(|x| x < 0.0);
        if flip {
            (-a, s.cuts().iter().rev().map(|c| -c).collect(), s.moves().iter().rev().map(|m| -m).collect())
        } else {
            (a, s.cuts().to_vec(), s.moves().to_vec())
        }
    }
    let (a, b) = (canonical(a), canonical(b));
    let close = |x: &[f64], y: &[f64]| x.len() == y.len() && x.iter().zip(y).all(|(x, y)| (x - y).abs() < 1e-6);
    a.0.abs_diff_eq(b.0, 1e-9) && close(&a.1, &b.1) && close(&a.2, &b.2)
}

impl Document {
    /// The parts made among the occurrences `occs` of one module (each placed in the axes of `s`)
    /// sorted into images ([`MadeImage`]): each its generator, its members (indices into
    /// `occs`, in order), those a cutter crosses (`crossed`), as
    /// [`Document::make_occurrences`] would stretch them, and whether it is partial — another
    /// occurrence of the module, `holder` (all of them when `occs` are not), stands for a key of
    /// its generator it lacks. A module standing for a part made consumed by another generator
    /// (generators chained) counts as that part.
    pub(crate) fn made_images(
        &self,
        occs: &[(Occurrence, DAffine3)],
        s: &Stretch,
        depth: usize,
        holder: Option<&[Occurrence]>,
    ) -> Vec<ImageAt> {
        let mut images: Vec<ImageAt> = Vec::new();
        for (k, (o, t)) in occs.iter().enumerate() {
            let Some((g, first)) = self.standing_for(o.component) else { continue };
            let key = o.key.clone().unwrap_or(first.key);
            let local = s.in_frame(t);
            let crossed = self
                .extent_along(o.component, &local, depth)
                .is_some_and(|(lo, hi)| self.whole_move(o.component, &local, lo, hi).is_none());
            let at = match images.iter().position(|x| x.generator == g.id && !x.keys.contains(&key)) {
                Some(at) => at,
                None => {
                    images.push(ImageAt {
                        generator: g.id,
                        keys: Vec::new(),
                        members: Vec::new(),
                        crossed: Vec::new(),
                        partial: false,
                        fixed: false,
                    });
                    images.len() - 1
                }
            };
            // Picked itself (`holder`: the occurrences picked), a part crossed along an axis its
            // generator fixes.
            let fixed = crossed
                && holder.is_some()
                && self.part(o.component).is_ok()
                && g.outputs.iter().find(|x| x.key == key).is_some_and(|out| {
                    let axis = s.in_frame(&(*t * self.source_in_part(o))).axis();
                    g.kind.fixes(&key, &out.frame, axis)
                });
            let image = &mut images[at];
            image.keys.push(key);
            image.members.push(k);
            if crossed {
                image.crossed.push(k);
            }
            image.fixed |= fixed;
        }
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

    /// The images of parts generators made under the occurrences `occs` (each placed in a
    /// stretch's frame), by their paths of occurrences from there ([`MadeImage`]): an image a
    /// cutter crosses stretches its source ([`Document::stretch_made`]), its members neither
    /// moved nor stretched; one it does not cross is moved, member by member, as any occurrence
    /// ([`Document::make_occurrences`]). Only the outermost source is stretched: a module
    /// standing for a part made consumed by another generator (generators chained) counts as
    /// that part — never a generated body, which its generator would make again as it was. The
    /// stretch each sees is the one [`Document::stretch_tree`] hands down: none within a module
    /// only moved, relative to its origin's move within one stretched — how far, along the
    /// stretch's axis, the modules on the way moved their origins given with it.
    pub(crate) fn parts_made_reached(&self, occs: &[(Occurrence, DAffine3)], s: &Stretch, holder: &[Occurrence]) -> Vec<MadeImage> {
        #[allow(clippy::too_many_arguments)]
        fn walk(
            d: &Document,
            occs: &[(Occurrence, DAffine3)],
            s: &Stretch,
            shift: f64,
            depth: usize,
            holder: Option<&[Occurrence]>,
            at: &mut Vec<Id>,
            out: &mut Vec<MadeImage>,
        ) {
            if depth > crate::MAX_DEPTH {
                return;
            }
            let path = |at: &Vec<Id>, k: usize| at.iter().copied().chain([occs[k].0.id]).collect::<Vec<Id>>();
            for image in d.made_images(occs, s, depth, holder) {
                // A partial image crossed is detached: its parts no longer made
                // ([`Document::detached_by_stretch`]).
                if image.detached() {
                    continue;
                }
                let ImageAt { generator, members, crossed, .. } = image;
                // In its source's axes: the part's own undone by its key's placement.
                let stretch = crossed.first().map(|&k| {
                    let (o, t) = &occs[k];
                    (members.iter().position(|m| *m == k).unwrap_or(0), s.in_frame(&(*t * d.source_in_part(o))))
                });
                out.push(MadeImage { generator, members: members.iter().map(|k| path(at, *k)).collect(), stretch, shift });
            }
            for (o, t) in occs {
                if d.standing_for(o.component).is_some() {
                    continue;
                }
                let Ok(m) = d.module(o.component) else { continue };
                // As `make_occurrences` does: a module moved whole carries its parts made, their
                // sources unchanged; one stretched moves its origin with its anchor, what it
                // holds stretched relative to it.
                let local = s.in_frame(t);
                if let Some((lo, hi)) = d.extent_along(o.component, &local, depth)
                    && d.whole_move(o.component, &local, lo, hi).is_none()
                {
                    let local = crate::stretch::within(&local, lo, hi);
                    let anchor = crate::stretch::anchor_move(&local, lo, hi);
                    let inner = crate::stretch::relative(&local, anchor);
                    let occs: Vec<(Occurrence, DAffine3)> = m.occurrences().iter().map(|c| (c.clone(), c.transform)).collect();
                    at.push(o.id);
                    walk(d, &occs, &inner, shift + anchor, depth + 1, None, at, out);
                    at.pop();
                }
            }
        }
        let mut out = Vec::new();
        walk(self, occs, s, 0.0, 0, Some(holder), &mut Vec::new(), &mut out);
        out
    }

    /// The parts made a stretch of the occurrences `occs` of a module (its occurrences
    /// `holder`) detaches before stretching them as any part: those a cutter crosses in a
    /// partial image ([`ImageAt::partial`]) — one panel of a carcass, its source not stretched
    /// for it (docs/model/generators.md#the-parts-made). Only among `occs`: below, a module
    /// reached holds every part it places.
    pub(crate) fn detached_by_stretch(&self, occs: &[(Occurrence, DAffine3)], s: &Stretch, holder: &[Occurrence]) -> BTreeSet<Id> {
        self.made_images(occs, s, 0, Some(holder))
            .into_iter()
            .filter(|i| i.partial || i.fixed)
            .flat_map(|i| i.crossed)
            .filter(|&k| self.generator_of(occs[k].0.component).is_some())
            .map(|k| occs[k].0.component)
            .collect()
    }

    /// The sources a stretch of the occurrences `occurrences` of the module `context` leads to
    /// (`frame` its axes there) reaches through parts made, one per image a cutter crosses, as
    /// [`Document::stretch_made`] stretches them: what its preview draws.
    pub fn sources_stretched(
        &self,
        context: &[Id],
        occurrences: &[Id],
        frame: &DAffine3,
        axis: DVec3,
        cuts: &[f64],
        moves: &[f64],
    ) -> Result<Vec<SourceStretched>> {
        let stretch = Stretch::new(axis, cuts.to_vec(), moves.to_vec()).map_err(skraft_kernel::Error::from)?;
        let occs = self.stretched_occurrences(context, occurrences, frame)?;
        // The stretch's axis in the world: the modules on the way move their origins along it.
        let along = (self.transform_of(context)? * *frame).transform_vector3(axis.normalize());
        let holder = self.module(self.context_of(context)?)?.occurrences().to_vec();
        let images = self.parts_made_reached(&occs, &stretch, &holder);
        let path_of = |path: &[Id]| {
            let (&entity, inner) = path.split_last()?;
            Some(EntityPath::new(context.iter().chain(inner).copied().collect(), entity))
        };
        let reached: Vec<EntityPath> = images.iter().flat_map(|i| i.members.iter().filter_map(|m| path_of(m))).collect();
        let mut out: Vec<SourceStretched> = Vec::new();
        for image in &images {
            let Some((first, local)) = &image.stretch else { continue };
            let Some(p) = path_of(&image.members[*first]) else { continue };
            let Ok(o) = self.resolve(&p) else { continue };
            let to_world =
                DAffine3::from_translation(along * image.shift) * self.transform_of(&p.occurrences)? * o.transform * self.source_in_part(o);
            let mut made: Vec<EntityPath> = image.members.iter().filter_map(|m| path_of(m)).collect();
            // Its generator's parts beside them the stretch does not reach follow too.
            if let Ok(m) = self.context_of(&p.occurrences).and_then(|c| self.module(c)) {
                let beside: Vec<EntityPath> = m
                    .occurrences()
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

    /// The sources of the images `images` (paths from the module `context` leads into, after
    /// [`Document::stretch_tree`]: its modules maybe made unique) a cutter crosses stretched,
    /// the images taking one change of a generator sharing one source, chosen as a component's
    /// change is (docs/model/twins.md): under « all occurrences » the change most of
    /// its images take made in place, the others on copies of the generator — every change on a
    /// copy when an image is only moved, keeping its source; under « Celle-ci » in place only
    /// when it is the generator's one change and its parts are placed nowhere else. A copy
    /// (`copy_generator`) has the images taking it place its parts — a module on the way still
    /// shared copied onto them (`copy_module_onto`) (docs/model/generators.md#the-parts-made).
    pub(crate) fn stretch_made(&mut self, context: &[Id], images: &[MadeImage], scope: Scope, solver: &mut dyn Solver) -> Result<()> {
        let counts = self.counts_in_model();
        let generators: BTreeSet<Id> = images.iter().map(|i| i.generator).collect();
        for generator in generators {
            let mine: Vec<&MadeImage> = images.iter().filter(|i| i.generator == generator).collect();
            // Its changes, each with the images taking it.
            let mut changes: Vec<(&Stretch, Vec<&MadeImage>)> = Vec::new();
            for image in &mine {
                let Some((_, s)) = &image.stretch else { continue };
                match changes.iter_mut().find(|(x, _)| same_change(x, s)) {
                    Some((_, with)) => with.push(image),
                    None => changes.push((s, vec![image])),
                }
            }
            if changes.is_empty() {
                continue;
            }
            let moved = mine.iter().any(|i| i.stretch.is_none());
            let size = |with: &[&MadeImage]| with.iter().map(|i| i.members.len()).sum::<usize>();
            let in_place = match scope {
                Scope::All if !moved => changes.iter().enumerate().max_by_key(|(_, (_, with))| size(with)).map(|(k, _)| k),
                Scope::All => None,
                Scope::This => {
                    let g = self.generator(generator).ok_or(Error::NotFound(generator))?;
                    let parts: BTreeSet<Id> = g.outputs.iter().map(|o| o.part).filter(|p| self.part(*p).is_ok()).collect();
                    let placed: u64 = parts.iter().map(|p| counts.get(p).copied().unwrap_or(0)).sum();
                    let here = changes[0]
                        .1
                        .iter()
                        .flat_map(|i| &i.members)
                        .filter(|path| {
                            let (&entity, inner) = path.split_last().expect("a path is not empty");
                            let at: Vec<Id> = context.iter().chain(inner).copied().collect();
                            self.resolve(&EntityPath::new(at, entity)).is_ok_and(|o| parts.contains(&o.component))
                        })
                        .count() as u64;
                    (!moved && changes.len() == 1 && placed <= here).then_some(0)
                }
            };
            // The copies first, from the source as it was.
            for (k, (s, with)) in changes.iter().enumerate() {
                if Some(k) == in_place {
                    continue;
                }
                let (copy, parts) = self.copy_generator(generator)?;
                for path in with.iter().flat_map(|i| &i.members) {
                    self.place_copies(context, path, &parts)?;
                }
                self.on_source(copy, |d, id| d.stretch_part(id, s, solver))?;
            }
            if let Some(k) = in_place {
                self.on_source(generator, |d, id| d.stretch_part(id, changes[k].0, solver))?;
            }
        }
        Ok(())
    }

    /// The occurrence `path` leads to from the module `context` leads into placing the copy
    /// of its part (`copies`), or the first module on the way still placed elsewhere too
    /// copied onto them.
    fn place_copies(&mut self, context: &[Id], path: &[Id], copies: &BTreeMap<Id, Id>) -> Result<()> {
        let mut at = self.context_of(context)?;
        for (k, &occurrence) in path.iter().enumerate() {
            let component = self.module(at)?.occurrence(occurrence).ok_or(Error::NotFound(occurrence))?.component;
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
                if let Some(o) = self.module_mut(at)?.occurrence_mut(occurrence) {
                    o.component = to;
                }
                return Ok(());
            }
            at = component;
        }
        Ok(())
    }
}
