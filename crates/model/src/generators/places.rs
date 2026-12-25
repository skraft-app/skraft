//! Where a generator's source lies: where the parts made of it say, the most of them agreeing
//! when some were moved aside (docs/model/generators.md#where-the-source-lies).

use super::stretch::images_of;
use super::*;

/// How close two places of a source are one (millimetres, and its axes' coordinates).
const SAME: f64 = 1e-6;

/// An occurrence standing for something of a generator: a piece of its source.
pub(super) struct Piece {
    /// The module holding it.
    pub(super) holder: Id,
    /// It, there.
    occurrence: Id,
    /// Where it says the source lies: in the model, in its module.
    world: DAffine3,
    local: DAffine3,
    /// What it is: the generator it was made by and its key there. A source has one of each.
    what: (Id, OutputKey),
    /// How deep in the model.
    depth: usize,
    /// The one asked from.
    asked: bool,
}

/// A place of the source several pieces agree on.
struct Place {
    world: DAffine3,
    pieces: Vec<usize>,
    done: bool,
}

/// What the walk of the model remembers.
pub(super) struct Walk<'a> {
    generator: Id,
    asked: &'a [Id],
    /// Is an occurrence of this component a piece; does this module hold one, at any depth?
    pub(super) standing: FastMap<Id, bool>,
    holding: FastMap<Id, bool>,
    pub(super) pieces: Vec<Piece>,
}

impl Document {
    /// Where the source of the generator `generator` goes, by module: where its pieces say it
    /// lies. As many as there are sources laid — the most of one same piece there is —, the places
    /// the most pieces agree on first, that of the piece asked from (`at`) among equals: a panel
    /// moved aside does not bring a source of its own, nor say where it goes. The places through a
    /// module laid several times come together.
    pub(super) fn source_places(&self, generator: Id, at: Option<&EntityPath>) -> (Walk<'static>, Vec<(Id, DAffine3)>) {
        let asked: Vec<Id> = at.map(|p| p.chain().collect()).unwrap_or_default();
        let mut walk = Walk { generator, asked: &asked, standing: FastMap::default(), holding: FastMap::default(), pieces: Vec::new() };
        let mut out: Vec<(Id, DAffine3)> = Vec::new();
        // The model, then each module laid nowhere (the library's), the outermost ones first.
        let used: BTreeSet<Id> =
            self.components.values().filter_map(|c| c.as_module()).flat_map(|m| m.children().iter().map(|o| o.component)).collect();
        let tops = self.components.keys().copied().filter(|c| *c != self.root && !used.contains(c) && self.module(*c).is_ok());
        for top in std::iter::once(self.root).chain(tops) {
            let first = walk.pieces.len();
            let mut chain = Vec::new();
            self.gather_pieces(top, DAffine3::IDENTITY, &mut chain, &mut walk);
            places_of(&walk.pieces, first, &mut out);
        }
        (Walk { asked: &[], ..walk }, out)
    }

    /// Is an occurrence of `component` a piece of the generator walked: a part made of its
    /// source, or a module standing for one consumed since?
    fn is_piece(&self, component: Id, walk: &mut Walk<'_>) -> bool {
        *walk.standing.entry(component).or_insert_with(|| {
            let o = ComponentOccurrence::new(component, component, DAffine3::IDENTITY);
            self.source_for(&o, walk.generator).is_some()
        })
    }

    fn holds_piece(&self, module: Id, walk: &mut Walk<'_>) -> bool {
        if let Some(holds) = walk.holding.get(&module) {
            return *holds;
        }
        let Ok(m) = self.module(module) else { return false };
        let holds = m.children().iter().any(|o| self.is_piece(o.component, walk) || self.holds_piece(o.component, walk));
        walk.holding.insert(module, holds);
        holds
    }

    fn gather_pieces(&self, module: Id, to_world: DAffine3, chain: &mut Vec<Id>, walk: &mut Walk<'_>) {
        let Ok(m) = self.module(module) else { return };
        for o in m.children() {
            chain.push(o.id);
            if self.is_piece(o.component, walk) {
                if let Some((local, what)) = self.piece(o, walk.generator) {
                    walk.pieces.push(Piece {
                        holder: module,
                        occurrence: o.id,
                        world: to_world * local,
                        local,
                        what,
                        depth: chain.len(),
                        asked: walk.asked.starts_with(chain),
                    });
                }
            } else if self.holds_piece(o.component, walk) {
                self.gather_pieces(o.component, to_world * o.transform, chain, walk);
            }
            chain.pop();
        }
    }

    /// The image of the source of the generator `generator` the occurrence `asked` of the module
    /// `module` is in ([`images_of`], as a stretch sorts them): its occurrences there. And whether
    /// others stand elsewhere for what these do: another copy of that source.
    pub(super) fn image_at(&self, module: Id, asked: Id, generator: Id) -> Result<(Vec<Id>, bool)> {
        let children = self.module(module)?.children();
        let images = images_of(children.iter().map(|o| self.piece(o, generator).map(|(_, what)| (generator, what))));
        let Some(image) = images.into_iter().find(|x| x.members.iter().any(|&k| children[k].id == asked)) else {
            return Ok((vec![asked], false));
        };
        let members: Vec<Id> = image.members.iter().map(|&k| children[k].id).collect();
        let others = self.components.iter().filter_map(|(id, c)| Some((*id, c.as_module()?))).any(|(id, m)| {
            m.children()
                .iter()
                .filter(|o| id != module || !members.contains(&o.id))
                .any(|o| self.piece(o, generator).is_some_and(|(_, what)| image.keys.contains(&what)))
        });
        Ok((members, others))
    }

    /// The piece of the source of the generator `generator` the occurrence `o` is, if it is one:
    /// where it says the source lies, in its module, and what it is there.
    fn piece(&self, o: &ComponentOccurrence, generator: Id) -> Option<(DAffine3, (Id, OutputKey))> {
        let source = self.source_for(o, generator)?;
        let (g, first) = self.standing_for(o.component)?;
        Some((o.transform * source, (g.id, o.key.clone().unwrap_or(first.key))))
    }

    /// The occurrence to open the generator `generator` on, from the one `path` leads to, a piece
    /// of its source: itself, unless it was moved aside — more of the pieces beside it, others of
    /// that source, agree on another place —; then the first of those, where the source lies.
    pub fn source_seat(&self, path: &EntityPath, generator: Id) -> Id {
        let Ok(module) = self.context_of(&path.occurrences) else { return path.entity };
        let asked = [path.entity];
        let mut walk = Walk { generator, asked: &asked, standing: FastMap::default(), holding: FastMap::default(), pieces: Vec::new() };
        self.gather_pieces(module, DAffine3::IDENTITY, &mut Vec::new(), &mut walk);
        walk.pieces.retain(|p| p.holder == module);
        let pieces = walk.pieces;
        let places = agreed(&pieces, 0);
        let Some(own) = places.iter().find(|x| x.pieces.iter().any(|k| pieces[*k].asked)) else { return path.entity };
        let same = |x: &Place| x.pieces.iter().any(|a| own.pieces.iter().any(|b| pieces[*a].what == pieces[*b].what));
        let larger = || places.iter().filter(|x| x.pieces.len() > own.pieces.len());
        // A place with the same pieces is another copy's: only one alone, copied aside, goes there.
        let seat = larger().find(|x| !same(x)).or_else(|| larger().next().filter(|_| own.pieces.len() == 1));
        seat.map_or(path.entity, |x| pieces[x.pieces[0]].occurrence)
    }
}

/// The places the pieces from `first` on say their source lies, those the most agree on first,
/// that of the piece asked from among equals.
fn agreed(pieces: &[Piece], first: usize) -> Vec<Place> {
    let mut places: Vec<Place> = Vec::new();
    for (k, p) in pieces.iter().enumerate().skip(first) {
        // The pieces of a source follow one another: from the last place met.
        match places.iter_mut().rev().find(|x| x.world.abs_diff_eq(p.world, SAME)) {
            Some(x) => x.pieces.push(k),
            None => places.push(Place { world: p.world, pieces: vec![k], done: false }),
        }
    }
    places.sort_by_key(|x| (std::cmp::Reverse(x.pieces.len()), !x.pieces.iter().any(|k| pieces[*k].asked)));
    places
}

/// The places of [`Document::source_places`] the pieces from `first` on ask for, added to `out`.
fn places_of(pieces: &[Piece], first: usize, out: &mut Vec<(Id, DAffine3)>) {
    let mut counts: BTreeMap<&(Id, OutputKey), usize> = BTreeMap::new();
    pieces.iter().skip(first).for_each(|p| *counts.entry(&p.what).or_default() += 1);
    let mut places = agreed(pieces, first);
    let mut left = counts.values().copied().max().unwrap_or(0);
    // Those a module laid here too brings.
    let settle = |places: &mut [Place], left: &mut usize, (holder, local): &(Id, DAffine3)| {
        for x in places.iter_mut().filter(|x| !x.done) {
            if x.pieces.iter().any(|k| pieces[*k].holder == *holder && pieces[*k].local.abs_diff_eq(*local, SAME)) {
                x.done = true;
                *left = left.saturating_sub(1);
            }
        }
    };
    for given in out.iter() {
        settle(&mut places, &mut left, given);
    }
    for k in 0..places.len() {
        if left == 0 {
            return;
        }
        if places[k].done {
            continue;
        }
        let Some(home) = places[k].pieces.iter().map(|k| &pieces[*k]).min_by_key(|p| p.depth) else { continue };
        let given = (home.holder, home.local);
        settle(&mut places, &mut left, &given);
        out.push(given);
    }
}
