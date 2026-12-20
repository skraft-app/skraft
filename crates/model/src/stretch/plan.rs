//! The plan of a stretch (docs/tools/stretch.md#the-plan): what it does to each occurrence it
//! reaches, decided once, on the document before it. The one walk of the stretched tree — the
//! stretch itself ([`Document::stretch_tree`]), the sources it stretches through parts made
//! ([`Document::stretch_made`]), its preview ([`Document::stretch_sketch`],
//! [`Document::sources_stretched`]) and its warnings ([`Document::stretch_warnings`]) read it;
//! none decides again whether an occurrence is moved or stretched.

use std::collections::BTreeSet;

use glam::DAffine3;
use skraft_kernel::Stretch;

use super::{Key, anchor_move, relative, within};
use crate::document::{ComponentOccurrence, Document, Id, MAX_DEPTH};
use crate::generators::{ImageAt, MadeImage};
use crate::{Error, Result};

/// What a stretch does to a component as a whole, in its axes ([`Document::reach`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Reach {
    /// It holds nothing along the axis.
    Empty,
    /// Moved whole along the axis: a block, or every section it reaches moving alike.
    Moved(f64),
    /// Stretched: a cutter crosses its extent `lo..=hi` along the axis.
    Crossed(f64, f64),
}

/// The plan of a stretch of occurrences of one module (module doc), for the document it was
/// made on.
#[derive(Clone, Debug)]
pub struct StretchPlan {
    /// The path to the module stretched in, and the axes the stretch is given in there.
    pub(crate) context: Vec<Id>,
    pub(crate) frame: DAffine3,
    /// The stretch in those axes.
    pub(crate) stretch: Stretch,
    /// What it does to each occurrence stretched.
    pub(crate) nodes: Vec<Node>,
    /// The parts made it reaches, sorted into images ([`MadeImage`]), but those it detaches.
    pub(crate) images: Vec<MadeImage>,
    /// The parts made detached before being stretched as any part
    /// (docs/model/generators.md#the-parts-made).
    pub(crate) detaching: BTreeSet<Id>,
}

/// An occurrence a stretch reaches.
#[derive(Clone, Debug)]
pub(crate) struct Node {
    pub occurrence: ComponentOccurrence,
    /// Its placement in the axes of the stretch reaching it.
    pub placed: DAffine3,
    pub fate: Fate,
}

/// What a stretch does to an occurrence.
#[derive(Clone, Debug)]
pub(crate) enum Fate {
    /// Nothing: it holds nothing along the axis.
    Empty,
    /// Moved whole along the axis.
    Moved(f64),
    /// A part made — or a module standing for one — whose image's source is stretched instead:
    /// neither moved nor stretched itself (docs/decisions/0078-generators-parts-made-from-a-source.md).
    Follows,
    /// Its component changed.
    Stretched(Box<Change>),
}

/// The change of an occurrence's component.
#[derive(Clone, Debug)]
pub(crate) struct Change {
    /// The stretch in the component's axes, relative to its anchor, which moves by `anchor`
    /// (docs/tools/stretch.md#anchors).
    pub stretch: Stretch,
    pub anchor: f64,
    /// Its twins' key, the axis it is signed by and the first piece's move along it
    /// ([`Document::signature`]).
    pub key: Key,
    pub axis: glam::DVec3,
    pub first: f64,
    /// A module's occurrences, as the stretch reaches them.
    pub inner: Vec<Node>,
}

impl StretchPlan {
    /// The stretch, in the axes it is given in.
    pub fn stretch(&self) -> &Stretch {
        &self.stretch
    }
}

/// The plan being made: what the walk gathers on its way down.
struct Planner<'a> {
    doc: &'a Document,
    images: Vec<MadeImage>,
    detaching: BTreeSet<Id>,
}

impl Document {
    /// What the stretch `s` (in the axes of `component`) does to it as a whole: the one place
    /// where an occurrence is found moved or stretched.
    pub(crate) fn reach(&self, component: Id, s: &Stretch, depth: usize) -> Reach {
        let Some((lo, hi)) = self.extent_along(component, s, depth) else { return Reach::Empty };
        match self.whole_move(component, s, lo, hi) {
            Some(m) => Reach::Moved(m),
            None => Reach::Crossed(lo, hi),
        }
    }

    /// The plan of the stretch by `axis`, `cuts` and `moves` of the occurrences `occurrences`
    /// of the module `context` leads into, given in the axes `frame` places there (module doc).
    /// Refused when there is none, one is not there, or `frame` is not rigid.
    pub fn stretch_plan(
        &self,
        context: &[Id],
        occurrences: &[Id],
        frame: &DAffine3,
        axis: glam::DVec3,
        cuts: &[f64],
        moves: &[f64],
    ) -> Result<StretchPlan> {
        let stretch = Stretch::new(axis, cuts.to_vec(), moves.to_vec()).map_err(skraft_kernel::Error::from)?;
        self.plan_stretch(context, occurrences, frame, &stretch)
    }

    /// [`Document::stretch_plan`] of `stretch`.
    pub(crate) fn plan_stretch(&self, context: &[Id], occurrences: &[Id], frame: &DAffine3, stretch: &Stretch) -> Result<StretchPlan> {
        let occs = self.stretched_occurrences(context, occurrences, frame)?;
        if !crate::ops::is_rigid(frame) {
            return Err(Error::Invalid(crate::Refusal::NotRigid));
        }
        let holder = self.module(self.context_of(context)?)?.occurrences();
        let mut planner = Planner { doc: self, images: Vec::new(), detaching: BTreeSet::new() };
        let nodes = planner.level(&occs, stretch, 0.0, 0, Some(holder), &mut Vec::new());
        Ok(StretchPlan {
            context: context.to_vec(),
            frame: *frame,
            stretch: stretch.clone(),
            nodes,
            images: planner.images,
            detaching: planner.detaching,
        })
    }
}

impl Planner<'_> {
    /// What the stretch `s` does to the occurrences `occs` of one module (each with its placement
    /// in `s`'s axes), `shift` how far along its axis the modules on the way moved their origins,
    /// `holder` at the top the module's occurrences, `path` the occurrences leading here from the
    /// top. Its parts made sorted into images there ([`Document::made_images`]): an image a
    /// cutter crosses follows its source, or is detached (at the top, picked partly or along an
    /// axis its generator fixes); a module standing for a part made counts as that part.
    fn level(
        &mut self,
        occs: &[(ComponentOccurrence, DAffine3)],
        s: &Stretch,
        shift: f64,
        depth: usize,
        holder: Option<&[ComponentOccurrence]>,
        path: &mut Vec<Id>,
    ) -> Vec<Node> {
        if depth > MAX_DEPTH {
            return Vec::new();
        }
        let d = self.doc;
        let reaches: Vec<Reach> = occs.iter().map(|(o, t)| d.reach(o.component, &s.in_frame(t), depth)).collect();
        let crossed: Vec<bool> = reaches.iter().map(|r| matches!(r, Reach::Crossed(..))).collect();
        let mut follows = vec![false; occs.len()];
        for image in d.made_images(occs, s, &crossed, holder) {
            if image.detached() {
                // Detached, then stretched as any part.
                let parts = image.crossed.iter().map(|&k| occs[k].0.component).filter(|&c| d.generator_of(c).is_some());
                self.detaching.extend(parts);
                continue;
            }
            if image.follows() {
                for &k in &image.members {
                    follows[k] = true;
                }
            }
            let ImageAt { generator, members, crossed, .. } = image;
            // In its source's axes: the part's own undone by its key's placement.
            let stretch = crossed.first().map(|&k| {
                let (o, t) = &occs[k];
                (members.iter().position(|m| *m == k).unwrap_or(0), s.in_frame(&(*t * d.source_in_part(o))))
            });
            let members = members.iter().map(|&k| path.iter().copied().chain([occs[k].0.id]).collect()).collect();
            self.images.push(MadeImage { generator, members, stretch, shift });
        }
        occs.iter()
            .zip(reaches)
            .zip(follows)
            .map(|(((o, t), reach), follows)| {
                let fate = match reach {
                    _ if follows => Fate::Follows,
                    Reach::Empty => Fate::Empty,
                    Reach::Moved(m) => Fate::Moved(m),
                    // The origin follows its anchor; the content moves relative to it.
                    Reach::Crossed(lo, hi) => {
                        let local = within(&s.in_frame(t), lo, hi);
                        let anchor = anchor_move(&local, lo, hi);
                        let stretch = relative(&local, anchor);
                        let (key, axis, first) = d.signature(o.component, &stretch, depth);
                        let inner = match d.module(o.component) {
                            Ok(m) => {
                                let occs: Vec<(ComponentOccurrence, DAffine3)> =
                                    m.occurrences().iter().map(|c| (c.clone(), c.transform)).collect();
                                path.push(o.id);
                                let inner = self.level(&occs, &stretch, shift + anchor, depth + 1, None, path);
                                path.pop();
                                inner
                            }
                            Err(_) => Vec::new(),
                        };
                        Fate::Stretched(Box::new(Change { stretch, anchor, key, axis, first, inner }))
                    }
                };
                Node { occurrence: o.clone(), placed: *t, fate }
            })
            .collect()
    }
}
