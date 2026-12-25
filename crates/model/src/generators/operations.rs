//! Making, changing and detaching generators (docs/model/generators.md#making-and-changing-them),
//! and what an operation leaves of them.

use super::*;

/// Occurrences of one part changed alike by [`Document::generate`] (docs/model/twins.md): the
/// part and the change's key, each occurrence by the module holding it, and the first target
/// taking it.
struct TwinGroup {
    key: (Id, Vec<i64>),
    occurrences: Vec<(Id, Id)>,
    first: usize,
}

/// An occurrence [`Document::generate`] reaches: the module holding it, its id, the part it
/// places, the change's twin key there, and the rank of the target reaching it.
struct Reached {
    holder: Id,
    occurrence: Id,
    part: Id,
    key: Vec<i64>,
    target: usize,
}

impl Document {
    /// « Rendre unique » on the occurrence `occurrence` of `context`, which placed the part made
    /// `part` and places its copy `copy` now: the copy takes the key that occurrence stands for,
    /// still made by the generator, when the part is shared by several keys and no other
    /// occurrence stands for it — the part made separated, as a panel no longer equal is; else
    /// (a key is one part) the copy is detached (docs/model/generators.md#the-parts-made).
    pub(crate) fn made_unique(&mut self, context: Id, occurrence: Id, part: Id, copy: Id) -> Result<()> {
        let Some((g, first)) = self.generator_of(part).map(|(g, f)| (g.clone(), f)) else { return Ok(()) };
        let Some(key) = self.module(context)?.child(occurrence).map(|o| o.key.clone().unwrap_or(first.key.clone())) else {
            return Ok(());
        };
        let stands = |o: &ComponentOccurrence| o.component == part && o.key.as_ref().unwrap_or(&first.key) == &key;
        let others = self.components.values().filter_map(|c| c.as_module()).flat_map(|m| m.children()).any(stands);
        let shared = g.outputs.iter().filter(|o| o.part == part).count() > 1;
        if shared && !others {
            if let Some(o) = self.generator_mut(g.id)?.outputs.iter_mut().find(|o| o.part == part && o.key == key) {
                o.part = copy;
            }
        } else {
            for d in self.part_mut(copy)?.bodies.iter_mut().filter(|d| d.is_generated()) {
                d.source = BodySource::Local;
            }
        }
        if let Some(o) = self.module_mut(context)?.child_mut(occurrence) {
            o.key = None;
        }
        Ok(())
    }

    /// A generator made on each part `targets` leads to, of its kind (its parameters in that
    /// part's axes, docs/model/generators.md). Its occurrences made alike are twins
    /// (docs/model/twins.md): one generator for them all, the change most of them take made to
    /// the part itself — under [`Scope::All`], or when nothing else places it —, each other one
    /// to a copy. The parts `kept`, taken but not changed, keep their shape; those `removed`
    /// (wholly on the side a cut leaves) are erased from the modules holding them, before the
    /// twins are counted. Several parts made:
    /// the part is consumed — its content the generator's source —, a module of what it is
    /// (« Tranchage#1 ») holding them taking its place where it changes, the part gone once
    /// nothing places it; one part made: the part makes it itself (« Couper »). Under
    /// [`Scope::This`], the modules on each path are made their own first (OpenCutList's make
    /// unique).
    pub(crate) fn generate(
        &mut self,
        targets: &[(EntityPath, GeneratorKind)],
        kept: &[EntityPath],
        removed: &[EntityPath],
        scope: Scope,
    ) -> Result<Outcome> {
        if targets.is_empty() {
            return Err(Error::Invalid(Refusal::BadGenerator));
        }
        for (path, kind) in targets {
            kind.check()?;
            let (_, part, _) = self.resolve_part(path)?;
            if let GeneratorKind::Paneling(p) = kind {
                p.check_faces(part)?;
            }
        }
        let ancestors = |path: &EntityPath| path.occurrences.split_last().map(|(last, rest)| EntityPath::new(rest.to_vec(), *last));
        if scope == Scope::This {
            for path in targets.iter().map(|(p, _)| p).chain(kept).chain(removed) {
                if let Some(up) = ancestors(path) {
                    self.separate(&up)?;
                }
            }
        }
        // The parts the cut leaves wholly: out of the modules holding them (OpenCutList erases
        // their instance), every occurrence of those modules under « all occurrences ».
        let mut erased: Vec<(Id, Id)> = Vec::new();
        for path in removed {
            self.resolve_part(path)?;
            erased.push((self.context_of(&path.occurrences)?, path.entity));
        }
        for (holder, occurrence) in erased {
            self.module_mut(holder)?.children_mut().retain(|o| o.id != occurrence);
        }
        // Each occurrence reached, by the module holding it, its part and its change; one reached
        // through a module placed elsewhere changed otherwise gets that module of its own
        // (OpenCutList's parting ancestors).
        let mut reached: Vec<Reached> = Vec::new();
        for (target, (path, kind)) in targets.iter().enumerate() {
            let key = kind.twin_key();
            let mut holder = self.context_of(&path.occurrences)?;
            if reached.iter().any(|r| (r.holder, r.occurrence) == (holder, path.entity) && r.key != key)
                && let Some(up) = ancestors(path)
            {
                self.separate(&up)?;
                holder = self.context_of(&path.occurrences)?;
            }
            let (part, _, _) = self.resolve_part(path)?;
            reached.push(Reached { holder, occurrence: path.entity, part, key, target });
        }
        let mut placed = FastMap::default();
        self.count_placed(self.root, &mut placed);
        let mut twins: Twins<(Id, Vec<i64>), ()> = Twins::new(scope, placed);
        for r in &reached {
            twins.count(r.part, (r.part, r.key.clone()));
        }
        for path in kept {
            if let Ok((part, _, _)) = self.resolve_part(path) {
                twins.keep(part);
            }
        }
        // The twin groups, in the order met: those to copies first, the part itself changed last.
        let mut groups: Vec<TwinGroup> = Vec::new();
        for Reached { holder, occurrence, part, key, target } in reached {
            let key = (part, key);
            match groups.iter_mut().find(|g| g.key == key) {
                Some(g) if !g.occurrences.contains(&(holder, occurrence)) => g.occurrences.push((holder, occurrence)),
                Some(_) => {}
                None => groups.push(TwinGroup { key, occurrences: vec![(holder, occurrence)], first: target }),
            }
        }
        groups.sort_by_key(|g| twins.in_place(g.key.0, &g.key));
        for TwinGroup { key, occurrences, first } in &groups {
            let (part, kind) = (key.0, &targets[*first].1);
            let in_place = twins.in_place(part, key);
            // A part made whose keys these twins alone stand for: they take them along.
            let taken = if in_place { Vec::new() } else { self.keys_of_twins(part, occurrences) };
            let point = |d: &mut Document, to: Id| -> Result<()> {
                for (holder, occurrence) in occurrences {
                    if let Some(o) = d.module_mut(*holder)?.child_mut(*occurrence) {
                        o.component = to;
                    }
                }
                Ok(())
            };
            // One part made: the part makes it itself, or its copy for these twins.
            if let [k] = &kind.keys()[..] {
                let made = if in_place { part } else { self.copy_component(part)? };
                self.take_keys(part, &taken, made);
                point(self, made)?;
                self.generate_in_place(made, kind, k.clone())?;
                continue;
            }
            let module = self.generated_module(part, kind, in_place, &taken)?;
            if in_place {
                // Every occurrence of the part left: they follow the change most take.
                self.change_occurrences(|o| o.component == part, |o| o.component = module);
                self.components.remove(&part);
            } else {
                point(self, module)?;
            }
        }
        Ok(Outcome { created: targets.iter().map(|(p, _)| p.entity).collect(), ..Outcome::default() })
    }

    /// A part made, consumed by the generator `generator`: its own generator makes it into that
    /// one's source now (generators chained). Taken away, the other way round: `part` that
    /// generator, `generator` the part its source is again.
    pub(super) fn consumed_by(&mut self, part: Id, generator: Id) {
        for g in &mut self.generators {
            for o in g.outputs.iter_mut().filter(|o| o.part == part) {
                o.part = generator;
            }
        }
    }

    /// The keys of the part made `part` that the occurrences `twins` (each by the module holding
    /// it) stand for, when no other occurrence stands for them and the part keeps one at least:
    /// a change of those twins alone takes them along, its copy still made by the generator —
    /// as « Rendre unique » separates a part made ([`Document::made_unique`]). None otherwise (a
    /// key is one part, or is placed elsewhere too): the copy's generated body is frozen
    /// (docs/model/twins.md#what-a-generators-change-is).
    fn keys_of_twins(&self, part: Id, twins: &[(Id, Id)]) -> Vec<OutputKey> {
        let Some((g, first)) = self.generator_of(part) else { return Vec::new() };
        let (mut keys, mut others) = (Vec::new(), Vec::new());
        for (holder, c) in &self.components {
            let ComponentKind::Module(m) = &c.kind else { continue };
            for o in m.children().iter().filter(|o| o.component == part) {
                let key = o.key.clone().unwrap_or_else(|| first.key.clone());
                let to = if twins.contains(&(*holder, o.id)) { &mut keys } else { &mut others };
                if !to.contains(&key) {
                    to.push(key);
                }
            }
        }
        let shared = g.outputs.iter().filter(|o| o.part == part).count();
        if keys.iter().any(|k| others.contains(k)) || keys.len() >= shared {
            return Vec::new();
        }
        keys
    }

    /// The keys `keys` of the part made `part` made into `to` now.
    fn take_keys(&mut self, part: Id, keys: &[OutputKey], to: Id) {
        for g in &mut self.generators {
            for o in g.outputs.iter_mut().filter(|o| o.part == part && keys.contains(&o.key)) {
                o.part = to;
            }
        }
    }

    /// The generator of kind `kind` making one part, its key `key`, from the part `part`, which
    /// it makes itself: its content the generator's source, its root a generated body — its id,
    /// name, occurrences, material and finish kept; the part count unchanged
    /// (docs/model/generators.md).
    fn generate_in_place(&mut self, part: Id, kind: &GeneratorKind, key: OutputKey) -> Result<()> {
        let consumed = self.component(part)?.clone();
        let ComponentKind::Part(content) = &consumed.kind else { return Err(Error::NotAPart(part)) };
        let id = self.fresh_id();
        self.consumed_by(part, id);
        let (def, piece) = self.generated_piece(kind);
        let piece = Part { material: content.material, finish: content.finish, ..piece };
        let source = Arc::new(self.own_source(content, id));
        *self.part_mut(part)? = piece;
        let outputs = vec![GeneratorOutput { key, part, body: def, frame: DAffine3::IDENTITY }];
        let (name, named) = (consumed.name.clone(), consumed.named);
        self.generators.push(Generator { id, name, named, source, kind: kind.clone(), outputs, in_place: true, detached: Vec::new() });
        Ok(())
    }

    /// The generator of kind `kind` made from the part `part` — `goes`: the part goes, a part
    /// made going into this one's source; else the keys `taken` of a part made go into it —,
    /// added to the document, and the module made to place
    /// what it makes: a part per key — its generated body still empty, made by
    /// [`Document::update_generators`] —, named after the part (« Plateau#1 », « Plateau#2 »,
    /// automatic for a part named so); the module a plain one, named after what it is
    /// (« Tranchage#1 »), which may be ungrouped without the generator.
    fn generated_module(&mut self, part: Id, kind: &GeneratorKind, goes: bool, taken: &[OutputKey]) -> Result<Id> {
        let consumed = self.component(part)?.clone();
        let ComponentKind::Part(content) = &consumed.kind else { return Err(Error::NotAPart(part)) };
        let base = crate::name_base(&consumed.name).to_owned();
        let mut occurrences = Vec::new();
        let mut outputs = Vec::new();
        for key in kind.keys() {
            let out = self.new_output(&consumed, kind, &base, key)?;
            occurrences.push(ComponentOccurrence::new(self.fresh_id(), out.part, DAffine3::IDENTITY));
            outputs.push(out);
        }
        let id = self.fresh_id();
        if goes {
            self.consumed_by(part, id);
        } else {
            self.take_keys(part, taken, id);
        }
        let source = Arc::new(self.own_source(content, id));
        let name = (consumed.name.clone(), consumed.named);
        self.generators.push(Generator {
            id,
            name: name.0,
            named: name.1,
            source,
            kind: kind.clone(),
            outputs,
            in_place: false,
            detached: Vec::new(),
        });
        Ok(self.insert_component(&kind.module_name(), false, ComponentKind::Module(Module::new(occurrences))))
    }

    /// `content`, a part's, as the source of the generator `generator`: a generated body no
    /// generator makes there any more (the part made copied, or left to the occurrences not
    /// changed) a body of its own, what it is, frozen.
    pub(super) fn own_source(&self, content: &Part, generator: Id) -> Part {
        let made = |def: Id| self.generators.iter().any(|g| g.outputs.iter().any(|o| o.part == generator && o.body == def));
        let mut p = content.clone();
        for d in p.bodies.iter_mut().filter(|d| d.source == BodySource::Generated && !made(d.id)) {
            d.source = BodySource::Local;
        }
        p
    }

    /// A part made for the key `key` of a generator of kind `kind` whose source was `from`, named
    /// `base#n` (the first free; automatic when `from`'s name is), its generated body still empty.
    fn new_output(&mut self, from: &Component, kind: &GeneratorKind, base: &str, key: OutputKey) -> Result<GeneratorOutput> {
        let (def, piece) = self.generated_piece(kind);
        let name = numbered_name(base, 1, |n| self.components.values().any(|c| c.name == n));
        let part = self.piece_of(from, &name, piece)?;
        Ok(GeneratorOutput { key, part, body: def, frame: DAffine3::IDENTITY })
    }

    /// The content of a part a generator of kind `kind` makes: its generated body alone, still
    /// empty, named after what the kind makes (« Tranche »), and that body's id.
    fn generated_piece(&mut self, kind: &GeneratorKind) -> (Id, Part) {
        let (def, body) = (self.fresh_id(), self.fresh_id());
        let generated =
            Body { source: BodySource::Generated, name: kind.body_name(), named: false, ..Body::new(def, Arc::new(Solid::empty())) };
        (def, Part::of_body(generated, BodyOccurrence::new(body, def, Sign::Positive, DAffine3::IDENTITY)))
    }

    /// A generator changed (« Modifier le tranchage »): the generator `generator` makes its parts
    /// by `kind` now, of its own kind (docs/decisions/0078-generators-parts-made-from-a-source.md).
    /// A part whose key is still there keeps its part — its machinings, its rounds, its name —;
    /// one new is a part placed beside each occurrence of the first part made placed, where it
    /// is (OpenCutList lays its pieces beside the part); one gone leaves the modules placing it.
    pub(crate) fn set_generator(&mut self, generator: Id, kind: &GeneratorKind) -> Result<Outcome> {
        kind.check()?;
        let g = self.generator(generator).ok_or(Error::NotFound(generator))?.clone();
        if let GeneratorKind::Paneling(p) = kind {
            p.check_faces(&g.source)?;
        }
        if std::mem::discriminant(&g.kind) != std::mem::discriminant(kind) {
            return Err(Error::Invalid(Refusal::BadGenerator));
        }
        // Beside the first part made placed somewhere; made of what it is.
        let made: Vec<Id> = g.outputs.iter().map(|o| o.part).collect();
        let first = made.iter().copied().find(|p| self.part(*p).is_ok() && self.occurrence_count(*p) > 0);
        // Where that part stands for its first key: a part shared by several keys once only.
        let beside: Vec<(Id, DAffine3)> = match first {
            Some(p) => {
                let key = g.outputs.iter().find(|o| o.part == p).map(|o| o.key.clone());
                self.placements_of(p).into_iter().filter(|(_, _, k)| k.is_none() || *k == key).map(|(m, t, _)| (m, t)).collect()
            }
            None => vec![(self.root, DAffine3::IDENTITY)],
        };
        let from = match first.or(made.iter().copied().find(|p| self.part(*p).is_ok())) {
            Some(p) => self.component(p)?.clone(),
            None => Component::standing(generator, g.name.clone(), ComponentKind::Part((*g.source).clone())),
        };
        let from = Component { name: g.name.clone(), named: g.named, ..from };
        let base = crate::name_base(&g.name).to_owned();
        // The keys detached still in the kind are made no more; one taken out leaves the list. A
        // slicing's slabs are keyed by rank, which planes added or taken shift: there, by where
        // they lie.
        let detached: Vec<OutputKey> = match (&g.kind, kind) {
            (GeneratorKind::Slice(old), GeneratorKind::Slice(new)) if old != new && !g.detached.is_empty() => {
                detached_slabs(&g.source, &g.detached, old, new)
            }
            _ => g.detached.iter().filter(|k| kind.keys().contains(k)).cloned().collect(),
        };
        let keys: Vec<OutputKey> = kind.keys().into_iter().filter(|k| !detached.contains(k)).collect();
        // One part made before and after (« Couper », the other side kept): still that part.
        let renamed: Vec<GeneratorOutput> = match (&g.outputs[..], &keys[..]) {
            ([o], [key]) => vec![GeneratorOutput { key: key.clone(), ..o.clone() }],
            _ => g.outputs.clone(),
        };
        let mut outputs: Vec<GeneratorOutput> = renamed.iter().filter(|o| keys.contains(&o.key)).cloned().collect();
        // The keys gone, each with its part and whether it was that part's first: a part no key
        // left makes leaves the modules, a part shared loses the occurrences standing for it.
        let gone: Vec<(Id, OutputKey, bool)> = renamed
            .iter()
            .enumerate()
            .filter(|(_, o)| !keys.contains(&o.key))
            .map(|(i, o)| (o.part, o.key.clone(), renamed[..i].iter().all(|x| x.part != o.part)))
            .collect();
        // A new part placed where the first is, from where that one's key places it: its frame
        // those axes, the part holding its generated body as it is made.
        let first_placement = g.outputs.iter().find(|o| Some(o.part) == first).map_or(DAffine3::IDENTITY, |o| self.placement_of(o));
        let mut created = Vec::new();
        for key in keys.iter().filter(|k| !renamed.iter().any(|o| o.key == **k)) {
            let mut out = self.new_output(&from, kind, &base, key.clone())?;
            out.frame = first_placement;
            for (module, at) in &beside {
                let o = ComponentOccurrence::new(self.fresh_id(), out.part, *at);
                created.push(o.id);
                self.module_mut(*module)?.children_mut().push(o);
            }
            outputs.push(out);
        }
        outputs.sort_by_key(|o| keys.iter().position(|k| *k == o.key));
        if !gone.is_empty() {
            let kept: BTreeSet<Id> = outputs.iter().map(|o| o.part).collect();
            let leaves = |o: &ComponentOccurrence| {
                gone.iter().any(|(part, key, first)| o.component == *part && (!kept.contains(part) || stands_for(o, key, *first)))
            };
            for m in self.modules_holding(leaves) {
                self.module_mut(m)?.children_mut().retain(|o| !leaves(o));
            }
        }
        let g = self.generator_mut(generator)?;
        g.kind = kind.clone();
        g.outputs = outputs;
        g.detached = detached;
        Ok(Outcome { created, ..Outcome::default() })
    }

    /// The slabs of the slicing `slice` (the generator `generator`'s, as it is being changed)
    /// whose parts are detached: its own detached ones, as they lie once its planes change
    /// ([`detached_slabs`]) — what « Trancher » open marks (docs/model/generators.md#the-parts-made).
    pub fn slabs_detached(&self, generator: Id, slice: &Slice) -> Vec<u32> {
        let Some(g) = self.generator(generator) else { return Vec::new() };
        let keys = match &g.kind {
            GeneratorKind::Slice(old) if old != slice => detached_slabs(&g.source, &g.detached, old, slice),
            _ => g.detached.clone(),
        };
        keys.iter().filter_map(|k| if let OutputKey::Rank(r) = k { Some(*r) } else { None }).collect()
    }

    /// Where `component` is placed: each module placing it, with each occurrence's placement and
    /// the key it stands for, when it says.
    fn placements_of(&self, component: Id) -> Vec<(Id, DAffine3, Option<OutputKey>)> {
        self.components
            .iter()
            .filter_map(|(id, c)| match &c.kind {
                ComponentKind::Module(m) => Some(
                    m.children().iter().filter(|o| o.component == component).map(|o| (*id, o.transform, o.key.clone())).collect::<Vec<_>>(),
                ),
                ComponentKind::Part(_) => None,
            })
            .flatten()
            .collect()
    }

    /// « Détacher »: the parts `parts`, made by generators, keep their shape as a body of their
    /// own; their generators no longer make them.
    pub(crate) fn detach(&mut self, parts: &[Id]) -> Result<Outcome> {
        if parts.is_empty() || parts.iter().any(|p| self.generator_of(*p).is_none()) {
            return Err(Error::Invalid(Refusal::NotGenerated));
        }
        self.let_go(parts)?;
        Ok(Outcome::default())
    }

    /// The generators of `holders` — parts made, or generators chained, whose source holds what
    /// was made — make them no more: their keys kept in the kind, detached, their generated bodies
    /// left bodies of their own.
    fn let_go(&mut self, holders: &[Id]) -> Result<()> {
        // What stands for a holder: itself, or, chained, the modules placing its parts.
        let mut standing: BTreeSet<Id> = holders.iter().copied().collect();
        for h in holders {
            if self.generator(*h).is_some_and(|g| !g.in_place) {
                standing.extend(self.modules_of_generator(*h));
            }
        }
        for g in &mut self.generators {
            // Their keys stay in its kind, made no more.
            for o in g.outputs.iter().filter(|o| holders.contains(&o.part)) {
                if !g.detached.contains(&o.key) {
                    g.detached.push(o.key.clone());
                }
            }
            g.outputs.retain(|o| !holders.contains(&o.part));
        }
        self.generators.retain(|g| !g.outputs.is_empty());
        let freeze = |p: &mut Part| {
            for d in p.bodies.iter_mut().filter(|d| d.source == BodySource::Generated) {
                d.source = BodySource::Local;
            }
        };
        for &holder in holders {
            if self.part(holder).is_ok() {
                freeze(self.part_mut(holder)?);
            } else if let Ok(g) = self.generator_mut(holder) {
                freeze(Arc::make_mut(&mut g.source));
            }
        }
        // No key left for their occurrences to stand for.
        self.change_occurrences(|o| standing.contains(&o.component) && o.key.is_some(), |o| o.key = None);
        Ok(())
    }

    /// The outputs whose part (or generator chained) is gone dropped, and the generators left
    /// with none: a generator lives while one of the parts it made does. Then the generated
    /// bodies no generator makes any more (an output part copied, pasted) become bodies of their
    /// own: what they are, frozen. A part (or a source) whose generated body is gone, flattened
    /// with the rest, is detached ([`Document::let_go`]). Only the parts the operation changed or added (`before` the
    /// document it was applied to), and those it took from their generator, are looked at.
    pub(crate) fn settle_generated(&mut self, before: &Document) -> Result<()> {
        let there = |id: Id| self.part(id).is_ok() || self.generator(id).is_some();
        let lost: Vec<Id> =
            self.generators.iter().flat_map(|g| &g.outputs).filter(|o| there(o.part) && !self.makes(o)).map(|o| o.part).collect();
        if !lost.is_empty() {
            self.let_go(&lost)?;
        }
        // Until nothing goes: a generator gone takes the outputs chained to it.
        loop {
            let ids: BTreeSet<Id> = self.generators.iter().map(|g| g.id).collect();
            let (components, mut changed) = (&self.components, false);
            for g in &mut self.generators {
                let n = g.outputs.len();
                g.outputs.retain(|o| components.contains_key(&o.part) || ids.contains(&o.part));
                changed |= g.outputs.len() != n;
            }
            let n = self.generators.len();
            self.generators.retain(|g| !g.outputs.is_empty());
            if !changed && self.generators.len() == n {
                break;
            }
        }
        let made: BTreeSet<(Id, Id)> = self.generators.iter().flat_map(|g| g.outputs.iter().map(|o| (o.part, o.body))).collect();
        let left: BTreeSet<Id> =
            before.generators.iter().flat_map(|g| g.outputs.iter()).filter(|o| !made.contains(&(o.part, o.body))).map(|o| o.part).collect();
        let orphans: Vec<Id> = self
            .components
            .iter()
            .filter(|(id, c)| left.contains(id) || before.components.get(*id).is_none_or(|b| !Arc::ptr_eq(b, c)))
            .filter(|(id, c)| matches!(&c.kind, ComponentKind::Part(p) if p.bodies.iter().any(|d| d.source == BodySource::Generated && !made.contains(&(**id, d.id)))))
            .map(|(id, _)| *id)
            .collect();
        for id in orphans {
            if let Ok(p) = self.part_mut(id) {
                for d in p.bodies.iter_mut() {
                    if d.source == BodySource::Generated && !made.contains(&(id, d.id)) {
                        d.source = BodySource::Local;
                    }
                }
            }
        }
        Ok(())
    }
}

/// The slabs of the slicing `new` lying wholly within the slabs `detached` of the slicing `old`
/// (both of the source `source`): detached still, their part detached covering them — the
/// others made, a slab once detached cut in two by a plane added, say, staying detached
/// (docs/model/generators.md#the-parts-made). Their planes compared on the source as it is; a
/// slicing turned (another frame) keeps none.
fn detached_slabs(source: &Part, detached: &[OutputKey], old: &Slice, new: &Slice) -> Vec<OutputKey> {
    if !old.frame.abs_diff_eq(new.frame, 1e-9) {
        return Vec::new();
    }
    // The source's extent along the slicing's normal, read from its record's vertices: exact for a
    // board's flat ends, and the same where the kernel is not at hand (the web's model).
    let to_frame = new.frame.inverse();
    let along = source.shape().record().vertices.iter().map(|v| to_frame.transform_point3(DVec3::from_array(v.point)).z);
    let (low, high) = along.fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), z| (lo.min(z), hi.max(z)));
    if low > high {
        return Vec::new();
    }
    let span = |s: &Slice, k: u32| {
        let (lower, upper) = s.bounds(k);
        (lower.resolve(low, high, f64::NEG_INFINITY), upper.resolve(low, high, f64::INFINITY))
    };
    let gone: Vec<(f64, f64)> =
        detached.iter().filter_map(|k| if let OutputKey::Rank(r) = k { Some(span(old, *r)) } else { None }).collect();
    new.kept()
        .filter(|&r| {
            let (lo, hi) = span(new, r);
            gone.iter().any(|(a, b)| lo >= a - 1e-6 && hi <= b + 1e-6)
        })
        .map(OutputKey::Rank)
        .collect()
}
