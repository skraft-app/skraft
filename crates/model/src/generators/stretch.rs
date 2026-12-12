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

impl Document {
    /// The parts generators made under the occurrences `occs` (each placed in a stretch's frame),
    /// by their paths of occurrences from there, each with the stretch `s` in its source's axes
    /// (its own undone by its key's placement): a stretch reaching them stretches their sources
    /// ([`Document::stretch_sources`]).
    pub(crate) fn parts_made_reached(&self, occs: &[(Occurrence, DAffine3)], s: &Stretch) -> Vec<(Vec<Id>, Stretch)> {
        fn walk(d: &Document, occs: &[(Occurrence, DAffine3)], s: &Stretch, at: &mut Vec<Id>, out: &mut Vec<(Vec<Id>, Stretch)>) {
            if at.len() > crate::MAX_DEPTH {
                return;
            }
            for (o, t) in occs {
                at.push(o.id);
                if let Some((g, first)) = d.generator_of(o.component) {
                    // In its source's axes: the part's own undone by its key's placement.
                    let key = o.key.as_ref().unwrap_or(&first.key);
                    let placement =
                        g.outputs.iter().find(|x| x.part == o.component && x.key == *key).map_or(first.placement, |x| x.placement);
                    out.push((at.clone(), s.in_frame(&(*t * placement.inverse()))));
                } else if let Ok(m) = d.module(o.component) {
                    let inner: Vec<(Occurrence, DAffine3)> = m.occurrences().iter().map(|c| (c.clone(), *t * c.transform)).collect();
                    walk(d, &inner, s, at, out);
                }
                at.pop();
            }
        }
        let mut out = Vec::new();
        walk(self, occs, s, &mut Vec::new(), &mut out);
        out
    }

    /// The sources a stretch of the occurrences `occurrences` of the module `context` leads to
    /// (`frame` its axes there) reaches through parts made, each once, as
    /// [`Document::stretch_sources`] stretches them: what its preview draws.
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
        let mut out: Vec<SourceStretched> = Vec::new();
        for (path, local) in self.parts_made_reached(&occs, &stretch) {
            let Some((&entity, inner)) = path.split_last() else { continue };
            let p = EntityPath::new(context.iter().chain(inner).copied().collect(), entity);
            let Ok(o) = self.resolve(&p) else { continue };
            let Some(generator) = self.generator_of(o.component).map(|(g, _)| g.id) else { continue };
            match out.iter_mut().find(|s| s.generator == generator) {
                Some(s) if !s.made.contains(&p) => s.made.push(p),
                Some(_) => {}
                None => {
                    let to_world = self.transform_of(&p.occurrences)? * o.transform * self.source_in_part(o);
                    // All its parts follow, not only those reached: each beside it.
                    let parts: Vec<Id> = self.generator(generator).map(|g| g.outputs.iter().map(|o| o.part).collect()).unwrap_or_default();
                    let mut made: Vec<EntityPath> = self
                        .context_of(&p.occurrences)
                        .and_then(|c| self.module(c))
                        .map(|m| {
                            m.occurrences()
                                .iter()
                                .filter(|o| parts.contains(&o.component))
                                .map(|o| EntityPath::new(p.occurrences.clone(), o.id))
                                .collect()
                        })
                        .unwrap_or_default();
                    if !made.contains(&p) {
                        made.push(p);
                    }
                    out.push(SourceStretched { generator, to_world, stretch: local, made });
                }
            }
        }
        Ok(out)
    }

    /// The sources of the generators of the parts made `made` (paths from the module `context`
    /// leads into, as after the stretch: its modules maybe made unique) stretched, each once, by
    /// the stretch the first of its parts saw; its parts then follow it.
    pub(crate) fn stretch_sources(&mut self, context: &[Id], made: &[(Vec<Id>, Stretch)], solver: &mut dyn Solver) -> Result<()> {
        let mut done: BTreeSet<Id> = BTreeSet::new();
        for (path, local) in made {
            let Some((&entity, inner)) = path.split_last() else { continue };
            let at: Vec<Id> = context.iter().chain(inner).copied().collect();
            let Ok(o) = self.resolve(&EntityPath::new(at, entity)) else { continue };
            let Some(generator) = self.generator_of(o.component).map(|(g, _)| g.id) else { continue };
            if !done.insert(generator) {
                continue;
            }
            self.on_source(generator, |d, id| d.stretch_part(id, local, solver))?;
        }
        Ok(())
    }
}
