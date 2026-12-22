//! Taking a generator away (« Retirer le panneautage »): its source a part again, where its
//! parts were (docs/model/generators.md#taking-one-away).

use super::*;
use crate::Warning;

impl Document {
    /// The generators made on what the generator `generator` makes, itself first: what goes with
    /// it.
    fn made_on(&self, generator: Id) -> Vec<Id> {
        let mut all = vec![generator];
        let mut k = 0;
        while k < all.len() {
            let next: Vec<Id> = self.generator(all[k]).map(|g| g.outputs.iter().map(|o| o.part).collect()).unwrap_or_default();
            for id in next {
                if self.generator(id).is_some() && !all.contains(&id) {
                    all.push(id);
                }
            }
            k += 1;
        }
        all
    }

    /// How many parts go with the generator `generator`, each counted once for each piece of its
    /// source it is: those it makes, or, consumed since, those made of them.
    pub fn parts_with(&self, generator: Id) -> usize {
        let all = self.made_on(generator);
        let made = all.iter().filter_map(|g| self.generator(*g)).flat_map(|g| &g.outputs);
        made.filter(|o| self.generator(o.part).is_none()).count()
    }

    /// [`crate::Operation::RemoveGenerator`].
    pub(crate) fn remove_generator(&mut self, generator: Id, at: Option<&EntityPath>, solver: &mut dyn Solver) -> Result<Outcome> {
        let g = self.generator(generator).ok_or(Error::NotFound(generator))?.clone();
        let gone = self.made_on(generator);
        let left = gone.iter().filter_map(|g| self.generator(*g)).map(|g| g.detached.len()).sum::<usize>();
        let warning = (left > 0).then_some(Warning::DetachedLeft(left));
        // The part that trimmed itself has its content back: its occurrences, its name, stay.
        if let Some((part, axes)) = self.made_itself(&g) {
            self.generators.retain(|x| !gone.contains(&x.id));
            self.consumed_by(generator, part);
            let p = self.part_mut(part)?;
            *p = Part { material: p.material, finish: p.finish, ..(*g.source).clone() };
            if !crate::document::is_identity(&axes) {
                p.children.iter_mut().for_each(|b| b.placement = axes * b.placement);
                self.recompute(part, None, solver)?;
            }
            let created = at.filter(|p| self.resolve(p).is_ok_and(|o| o.component == part)).map(|p| p.entity).into_iter().collect();
            return Ok(Outcome { created, warning, ..Outcome::default() });
        }

        let (pieces, places) = self.source_places(generator, at);
        let made: BTreeSet<Id> = gone.iter().filter_map(|g| self.generator(*g)).flat_map(|g| g.outputs.iter().map(|o| o.part)).collect();
        let standing = pieces.standing;
        // The source a part again, with what its parts are besides their bodies.
        let from = made.iter().find_map(|p| self.part(*p).is_ok().then(|| self.component(*p).cloned())).transpose()?;
        self.generators.retain(|x| !gone.contains(&x.id));
        for (id, piece) in &standing {
            if *piece {
                self.components.remove(id);
            }
        }
        self.components.retain(|id, _| !made.contains(id));
        let from = Component { named: g.named, ..from.ok_or(Error::NotFound(generator))? };
        let content = (*g.source).clone();
        let (material, finish) = (content.material, content.finish);
        let part = self.piece_of(&from, &g.name, content)?;
        let p = self.part_mut(part)?;
        (p.material, p.finish) = (material, finish);
        self.consumed_by(generator, part);

        let mut created = Vec::new();
        let mut emptied: BTreeSet<Id> = BTreeSet::new();
        let holders: BTreeSet<Id> = pieces.pieces.iter().map(|p| p.holder).collect();
        for holder in holders {
            let Ok(m) = self.module(holder) else { continue };
            let is_piece = |o: &ComponentOccurrence| standing.get(&o.component).copied().unwrap_or(false);
            let here: Vec<DAffine3> = places.iter().filter(|(h, _)| *h == holder).map(|(_, t)| *t).collect();
            let c = self.component(holder)?;
            let own = holder == self.root || c.named || !c.guides.is_empty() || !m.links().is_empty();
            // The module the generator's gesture made, holding nothing else: the part in its stead.
            if let ([local], false) = (&here[..], own)
                && m.children().iter().all(is_piece)
            {
                let local = *local;
                self.change_occurrences(
                    |o| o.component == holder,
                    |o| {
                        (o.component, o.transform) = (part, o.transform * local);
                        created.push(o.id);
                    },
                );
                self.components.remove(&holder);
                continue;
            }
            // Standing, chained, for a part made of another generator: its key too.
            let key = self.components.values().filter_map(|c| c.as_module()).flat_map(|m| m.children());
            let key = key.filter(|o| o.component == holder).find_map(|o| o.key.clone());
            let first = m.children().iter().position(is_piece).unwrap_or(0);
            let mut new = Vec::new();
            for t in &here {
                new.push(ComponentOccurrence { key: key.clone(), ..ComponentOccurrence::new(self.fresh_id(), part, *t) });
            }
            created.extend(new.iter().map(|o| o.id));
            let children = self.module_mut(holder)?.children_mut();
            children.retain(|o| !is_piece(o));
            children.splice(first..first, new);
            if children.is_empty() && !own {
                emptied.insert(holder);
            }
        }
        // The modules left empty go, and so on up.
        while !emptied.is_empty() {
            let mut above = BTreeSet::new();
            for h in self.modules_holding(|o| emptied.contains(&o.component)) {
                let (own, m) = (h == self.root || self.component(h)?.named, self.module_mut(h)?);
                m.children_mut().retain(|o| !emptied.contains(&o.component));
                if m.children().is_empty() && !own {
                    above.insert(h);
                }
            }
            self.components.retain(|id, _| !emptied.contains(id));
            emptied = above;
        }
        Ok(Outcome { created, warning, ..Outcome::default() })
    }

    /// Taken away, does the generator `g` leave the part it was made in, its shape back
    /// (« Rogner »), rather than put its source in place of several?
    pub fn stays_when_removed(&self, g: &Generator) -> bool {
        self.made_itself(g).is_some()
    }

    /// The part the generator `g` was made in and still is ([`Generator::in_place`]), through
    /// those made in it since, and the axes of its source in that part's; none when it makes
    /// several parts, or parts of its own.
    fn made_itself(&self, g: &Generator) -> Option<(Id, DAffine3)> {
        let (mut g, mut at) = (g, DAffine3::IDENTITY);
        loop {
            let [out] = &g.outputs[..] else { return None };
            if !g.in_place {
                return None;
            }
            at = self.placement_of(out).inverse() * at;
            match self.generator(out.part) {
                Some(next) => g = next,
                None => return Some((out.part, at)),
            }
        }
    }
}
