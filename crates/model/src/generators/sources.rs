//! Reaching a generator's source through the parts it made (docs/model/generators.md#reaching-the-source).

use super::*;

impl Document {
    /// The generator `path` leads into, by its id, with the rank in the path's compositions of
    /// the generated body it goes through (under the nodes over it), and where the source lies
    /// in the part's axes: that body's placement, then the frame of the key its occurrence stands
    /// for undone (the axes its generator built it in, docs/decisions/0085-generators-keep-their-frames.md)
    /// — the source holding still while the part made moves with it.
    pub fn source_through(&self, path: &EntityPath) -> Option<(Id, usize, DAffine3)> {
        self.sources_through(path).into_iter().next()
    }

    /// Every generator `path` leads into, the outermost first ([`Document::source_through`]):
    /// through a part made into its generator's source, then, a generated body there (generators
    /// chained: a panel panelled again), into that one's generator's source, and so on — each
    /// with the rank of the generated body it goes through and where its source lies in the
    /// part's axes (docs/model/generators.md#reaching-the-source).
    pub fn sources_through(&self, path: &EntityPath) -> Vec<(Id, usize, DAffine3)> {
        let mut levels = Vec::new();
        let Ok((part, p, _)) = self.resolve_part(path) else { return levels };
        // What holds the bodies walked: the part, or the generator whose source stands in it.
        let mut holder = self.standing.iter().rev().find(|(x, _)| *x == part).map_or(part, |(_, g)| *g);
        let (mut content, mut placed) = (p, DAffine3::IDENTITY);
        let mut bodies = &content.children[..];
        for (k, id) in path.composition.iter().enumerate() {
            let Some(b) = bodies.iter().find(|b| b.id == *id) else { break };
            placed *= b.placement;
            let d = content.body_of(b);
            if d.source != BodySource::Generated {
                bodies = d.children();
                continue;
            }
            let Some((g, out)) =
                self.generators.iter().find_map(|g| g.outputs.iter().find(|o| o.part == holder && o.body == d.id).map(|o| (g, o)))
            else {
                break;
            };
            // Its source where the part made stands for its key: the generated body placed (above),
            // then its frame undone — in a part, that of the key its occurrence stands for; in a
            // generator's source, that of the key the occurrence on the way standing for it does
            // (the module where its part made was).
            let own = match holder == part {
                true => self.resolve(&EntityPath::new(path.occurrences.clone(), path.entity)).ok().and_then(|o| {
                    let key = o.key.as_ref().unwrap_or(&out.key);
                    g.outputs.iter().find(|x| x.part == holder && x.key == *key).map(|x| x.frame)
                }),
                false => self.key_on_path(path, g, holder),
            };
            let own = own.unwrap_or(out.frame).inverse();
            placed *= own;
            levels.push((g.id, k, placed));
            content = &g.source;
            holder = g.id;
            bodies = &content.children[..];
        }
        levels
    }

    /// What holds the level `path` leads to, whole: the part it places or, through a part made,
    /// the deepest generator whose source it enters. Its id (the part's, the generator's), its
    /// content, and how many of the path's compositions lead into it — those after are its own.
    pub fn holder_of(&self, path: &EntityPath) -> Result<(Id, &Part, usize)> {
        match self.sources_through(path).last() {
            Some(&(generator, k, _)) => Ok((generator, self.content(generator)?, k + 1)),
            None => self.resolve_part(path).map(|(id, p, _)| (id, p, 0)),
        }
    }

    /// The content of `holder` ([`Document::holder_of`]): a generator's source, or a part.
    pub(crate) fn content(&self, holder: Id) -> Result<&Part> {
        self.source_of(holder).map_or_else(|| self.part(holder), Ok)
    }

    /// The frame of the output of `g` whose part is the generator `holder`, for the key the
    /// deepest occurrence on `path` standing for one of its keys stands for (the module standing
    /// where the part made it consumed was); none when no occurrence on the way does.
    fn key_on_path(&self, path: &EntityPath, g: &Generator, holder: Id) -> Option<DAffine3> {
        let chain: Vec<Id> = path.chain().collect();
        (1..=chain.len()).rev().find_map(|n| {
            let o = self.resolve(&EntityPath::new(chain[..n - 1].to_vec(), chain[n - 1])).ok()?;
            let (x, first) = self.standing_for(o.component).filter(|(x, first)| x.id == g.id && first.part == holder)?;
            let key = o.key.clone().unwrap_or(first.key.clone());
            x.outputs.iter().find(|out| out.part == holder && out.key == key).map(|out| out.frame)
        })
    }

    /// The deepest source `path` leads into made that of the parts standing there alone
    /// (« Celle-ci »): the modules on the way made their own, then, its parts placed elsewhere
    /// too, its generator copied for those there, as a stretch under « Celle-ci » copies it
    /// ([`Document::stretch_made`]). `path` stays valid.
    pub(crate) fn separate_source(&mut self, path: &EntityPath) -> Result<()> {
        let Some(&(generator, ..)) = self.sources_through(path).last() else { return Ok(()) };
        // The deepest occurrence on the way standing for one of its keys.
        let chain: Vec<Id> = path.chain().collect();
        let stands = |n: &usize| {
            let o = self.resolve(&EntityPath::new(chain[..n - 1].to_vec(), chain[n - 1]));
            o.is_ok_and(|o| self.source_for(o, generator).is_some())
        };
        let n = (1..=chain.len()).rev().find(stands).unwrap_or(chain.len());
        let (way, asked) = (&chain[..n - 1], chain[n - 1]);
        if let Some((last, first)) = way.split_last() {
            self.separate(&EntityPath::new(first.to_vec(), *last))?;
        }
        let (image, elsewhere) = self.image_at(self.context_of(way)?, asked, generator)?;
        if !elsewhere {
            return Ok(());
        }
        let (copy, parts) = self.copy_generator(generator)?;
        // Chained: the copy's source is no longer made by the generator before it.
        let source = self.own_source(&self.generator(copy).ok_or(Error::NotFound(copy))?.source, copy);
        self.generator_mut(copy)?.source = Arc::new(source);
        for occurrence in image {
            self.place_copies(way, &[occurrence], &parts)?;
        }
        Ok(())
    }

    /// `op`, an operation on bodies whose target `path` led through the part made it names into
    /// its generator's source (`path` without its generated body now, maybe into a composition of
    /// the source): applied to the source standing in the part's place, as a composition is
    /// (docs/model/bodies.md#compositions), then given back to the generator — the parts it makes
    /// computed again after the operation.
    pub(crate) fn apply_in_source(
        &mut self,
        path: &EntityPath,
        generator: Id,
        op: &crate::Operation,
        solver: &mut dyn Solver,
    ) -> Result<Outcome> {
        let (part, _, _) = self.resolve_part(path)?;
        let source = self.source_of(generator).ok_or(Error::NotFound(generator))?.clone();
        let original = std::mem::replace(self.part_mut(part)?, source);
        self.standing.push((part, generator));
        let done = self.apply_in_place(op, solver);
        self.standing.pop();
        let edited = std::mem::replace(self.part_mut(part)?, original);
        let outcome = done?;
        self.generator_mut(generator)?.source = Arc::new(edited);
        Ok(outcome)
    }
}
