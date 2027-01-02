//! An operation applied to the document, over a [`Solver`]: one arm per operation.

use glam::DAffine3;
use skraft_i18n::t;
use skraft_kernel::Stretch;

use crate::document::{
    Body, BodyOccurrence, ComponentKind, ComponentOccurrence, Document, EntityPath, Family, FinishSpec, Guide, Id, Material, MaterialKind,
    Part, Sign, TypeSpec, is_identity,
};
use crate::props::Props;
use crate::{Error, Refusal, Result};

use super::occurrences::{check_copies, id_set};
use super::{MAX_ARRAY, Operation, Outcome, Scope, Solver, Warning, is_rigid};

impl Document {
    /// `spec` with its standards sorted, each once; refused when a value is not one, or a
    /// sequence lays what is not a coat of the catalog.
    fn checked_spec(&self, spec: TypeSpec) -> Result<TypeSpec> {
        let spec = spec.normalized().ok_or(Error::Invalid(Refusal::BadMaterialSpec))?;
        if let TypeSpec::Finish(FinishSpec::Sequence { coats }) = &spec
            && !coats.iter().all(|c| self.materials.get(c).is_some_and(|m| m.kind() == MaterialKind::Coat))
        {
            return Err(Error::Invalid(Refusal::MaterialLayer));
        }
        Ok(spec)
    }

    pub(crate) fn apply_in_place(&mut self, op: &Operation, solver: &mut dyn Solver) -> Result<Outcome> {
        let mut inner = op.clone();
        // Through a part made, by its generated body: into its generator's source
        // (docs/decisions/0078-generators-parts-made-from-a-source.md).
        if let Some((target, scope)) = inner.source_target_mut()
            && self.source_through(target).is_some()
        {
            // « Celle-ci »: the source of the parts standing there alone, then changed whole.
            if *scope == Scope::This {
                let path = target.clone();
                *scope = Scope::All;
                self.separate_source(&path)?;
            }
            let Some((generator, k, _)) = self.source_through(target) else { return Err(Error::NotFound(target.entity)) };
            target.composition.drain(..=k);
            let path = target.clone();
            return self.apply_in_source(&path, generator, &inner, solver);
        }
        if let Some((target, scope)) = inner.body_target_mut()
            && !target.composition.is_empty()
        {
            let group = std::mem::take(&mut target.composition);
            let (path, scope) = (target.clone(), *scope);
            return self.apply_in_composition(&path, &group, scope, &inner, solver);
        }
        match op {
            Operation::SetSettings(settings) => {
                self.settings = settings.clone();
                Ok(Outcome::default())
            }
            Operation::AddPresentation { name, paper } => {
                let id = self.add_presentation(name.as_deref())?;
                let sheet = paper.map(|p| self.add_sheet(Some(id), None, p)).transpose()?;
                Ok(Outcome { presentation: Some(id), sheet, ..Outcome::default() })
            }
            Operation::AddPresentationFrom { template, name } => {
                let id = self.add_presentation_from(template, name.as_deref())?;
                Ok(Outcome { presentation: Some(id), ..Outcome::default() })
            }
            Operation::SetPresentation { presentation, name, projection } => {
                self.set_presentation(*presentation, name, *projection).map(|_| Outcome::default())
            }
            Operation::DeletePresentation { presentation } => self.delete_presentation(*presentation).map(|_| Outcome::default()),
            Operation::SetDimText { size } => self.set_dim_text(*size).map(|_| Outcome::default()),
            Operation::MovePresentation { presentation, index } => {
                self.move_presentation(*presentation, *index).map(|_| Outcome::default())
            }
            Operation::AddSheet { presentation, name, paper } => {
                let id = self.add_sheet(*presentation, name.as_deref(), *paper)?;
                Ok(Outcome { sheet: Some(id), ..Outcome::default() })
            }
            Operation::AddDrawnSheets { presentation, paper, sheets } => {
                let id = self.add_drawn_sheets(*presentation, *paper, sheets)?;
                Ok(Outcome { sheet: Some(id), ..Outcome::default() })
            }
            Operation::SetSheet { sheet, name, paper, grid, border } => {
                self.set_sheet(*sheet, name, *paper, *grid, *border).map(|_| Outcome::default())
            }
            Operation::DeleteSheet { sheet } => self.delete_sheet(*sheet).map(|_| Outcome::default()),
            Operation::MoveSheet { sheet, presentation, index } => {
                self.move_sheet(*sheet, *presentation, *index).map(|_| Outcome::default())
            }
            Operation::CopySheet { sheet, presentation, index } => {
                let id = self.copy_sheet(*sheet, *presentation, *index)?;
                Ok(Outcome { sheet: Some(id), ..Outcome::default() })
            }
            Operation::AddElement { to, element, anchor } => {
                let id = self.add_element(*to, element, *anchor)?;
                Ok(Outcome { element: Some(id), ..Outcome::default() })
            }
            Operation::SetElement { element, kind } => self.set_element(*element, kind).map(|_| Outcome::default()),
            Operation::DeleteElements { elements } => self.delete_elements(elements).map(|_| Outcome::default()),
            Operation::SetElementState { elements, hidden, locked } => {
                self.set_element_state(elements, *hidden, *locked).map(|_| Outcome::default())
            }
            Operation::TurnElement { element, rotation, kind } => self.turn_element(*element, *rotation, kind).map(|_| Outcome::default()),
            Operation::SetAnchor { element, anchor } => self.set_anchor(*element, *anchor).map(|_| Outcome::default()),
            Operation::MoveElement { element, index } => self.move_element(*element, *index).map(|_| Outcome::default()),
            Operation::AddSheetFrom { template, sheet, presentation, name } => {
                let id = self.add_sheet_from(template, *sheet, *presentation, name.as_deref())?;
                Ok(Outcome { sheet: Some(id), ..Outcome::default() })
            }
            Operation::GroupElements { elements, name } => {
                let id = self.group_elements(elements, name.as_deref())?;
                Ok(Outcome { element: Some(id), ..Outcome::default() })
            }
            Operation::PasteElements { fragment, to, offset, linked } => {
                let elements = self.paste_elements(fragment, *to, *offset, *linked)?;
                Ok(Outcome { elements, ..Outcome::default() })
            }
            Operation::MoveElements { elements, to, offset, copy } => {
                let elements = self.move_elements(elements, *to, *offset, *copy)?;
                Ok(Outcome { elements, ..Outcome::default() })
            }
            Operation::UngroupOccurrence { occurrence } => {
                let elements = self.ungroup_occurrence(*occurrence)?;
                Ok(Outcome { elements, ..Outcome::default() })
            }
            Operation::MakeOccurrenceUnique { occurrence } => {
                let composition = self.make_occurrence_unique(*occurrence)?;
                Ok(Outcome { composition: Some(composition), ..Outcome::default() })
            }
            Operation::RenameComposition { composition, name } => self.rename_composition(*composition, name).map(|_| Outcome::default()),
            Operation::DeleteComposition { composition } => self.delete_composition(*composition).map(|_| Outcome::default()),
            Operation::PurgeCompositions => {
                self.purge_compositions();
                Ok(Outcome::default())
            }
            Operation::SetField { on, key, value } => self.set_field(*on, key, value.as_ref()).map(|_| Outcome::default()),
            Operation::AddMaterial { name, color, kind, spec } => {
                let spec = match spec {
                    Some(s) => self.checked_spec(s.clone())?,
                    None => TypeSpec::of_kind(kind.unwrap_or(MaterialKind::Coat)),
                };
                let id = self.fresh_id();
                self.materials.insert(id, Material::with_spec(name.clone(), *color, spec));
                Ok(Outcome { material: Some(id), ..Outcome::default() })
            }
            Operation::SetMaterialKind { material, kind, defaults } => {
                let base = match defaults {
                    Some(d) if d.kind() == *kind => self.checked_spec(d.clone())?,
                    Some(_) => return Err(Error::Invalid(Refusal::MaterialLayer)),
                    None => TypeSpec::of_kind(*kind),
                };
                let m = self.materials.get_mut(material).ok_or(Error::NotFound(*material))?;
                // Within its family only: an item never changes family.
                let spec = m.spec.type_spec().converted_onto(base).ok_or(Error::Invalid(Refusal::MaterialLayer))?;
                m.spec.set_type(spec);
                self.prune_assets();
                Ok(Outcome::default())
            }
            Operation::SetCutting { material, dim, settings } => {
                self.material(*material)?;
                if settings.as_ref().is_some_and(|s| !s.is_valid()) {
                    return Err(Error::Invalid(Refusal::BadMaterialSpec));
                }
                self.set_cutting(*material, *dim, settings.clone());
                Ok(Outcome::default())
            }
            Operation::SetPartsOptions(options) => {
                self.parts_options = Some(options.clone().complete());
                Ok(Outcome::default())
            }
            Operation::SetMaterialRates { material, rates } => {
                if !rates.is_valid() {
                    return Err(Error::Invalid(Refusal::BadMaterialSpec));
                }
                let m = self.materials.get_mut(material).ok_or(Error::NotFound(*material))?;
                if !m.spec.set_rates(rates.clone()) {
                    return Err(Error::Invalid(Refusal::MaterialLayer));
                }
                Ok(Outcome::default())
            }
            Operation::SetMaterialSpec { material, spec } => {
                let spec = self.checked_spec(spec.clone())?;
                let m = self.materials.get_mut(material).ok_or(Error::NotFound(*material))?;
                if !m.spec.set_type(spec) {
                    return Err(Error::Invalid(Refusal::MaterialLayer));
                }
                self.prune_assets();
                Ok(Outcome::default())
            }
            Operation::EditMaterial { material, name, color } => {
                let m = self.materials.get_mut(material).ok_or(Error::NotFound(*material))?;
                m.name = name.clone();
                // A colour or a texture: a textured one's colour is its image's mean, not edited
                // (docs/render/look.md#textures).
                if m.texture().is_none() {
                    m.color = *color;
                }
                Ok(Outcome::default())
            }
            Operation::SetMaterialNotes { material, description, url } => {
                let m = self.materials.get_mut(material).ok_or(Error::NotFound(*material))?;
                m.description = description.trim().to_owned();
                m.url = url.trim().to_owned();
                Ok(Outcome::default())
            }
            Operation::SetProps { target, props } => {
                self.set_props(target, props)?;
                Ok(Outcome::default())
            }
            Operation::SetTexture { material, texture, image, color } => {
                if texture.is_some() && self.material(*material)?.family() == crate::Family::Finish {
                    return Err(Error::Invalid(Refusal::FinishTexture));
                }
                if let Some(a) = image {
                    self.assets.insert(a.id(), a.clone());
                }
                if let Some(t) = texture
                    && (!t.is_valid() || !self.assets.contains_key(&t.image))
                {
                    return Err(Error::Invalid(Refusal::BadTexture));
                }
                let m = self.materials.get_mut(material).ok_or(Error::NotFound(*material))?;
                if !m.spec.set_texture(texture.clone()) {
                    return Err(Error::Invalid(Refusal::FinishTexture));
                }
                if let (Some(_), Some(c)) = (texture, color) {
                    m.color = *c;
                }
                self.prune_assets();
                Ok(Outcome::default())
            }
            Operation::SetCore { material, core, image } => {
                if core.is_some() && !self.material(*material)?.kind().has_core() {
                    return Err(Error::Invalid(Refusal::NoCore));
                }
                if let Some(a) = image {
                    self.assets.insert(a.id(), a.clone());
                }
                if let Some(t) = core.as_ref().and_then(|c| c.texture.as_ref())
                    && (!t.is_valid() || !self.assets.contains_key(&t.image))
                {
                    return Err(Error::Invalid(Refusal::BadTexture));
                }
                let m = self.materials.get_mut(material).ok_or(Error::NotFound(*material))?;
                m.spec.set_core(core.clone());
                self.prune_assets();
                Ok(Outcome::default())
            }
            Operation::ImportMaterials { fragment } => {
                if fragment.materials.is_empty() {
                    return Err(Error::Invalid(Refusal::NothingPasted));
                }
                let (_, renamed) = self.graft(&fragment.materials_fragment(&[])?, false)?;
                Ok(Outcome { warning: Warning::renamed(renamed), ..Outcome::default() })
            }
            Operation::SetPropDef { key, def } => {
                self.set_prop_def(key, def.as_ref())?;
                Ok(Outcome::default())
            }
            Operation::PurgeMaterials => {
                let referenced = self.materials_referenced();
                self.materials.retain(|id, _| referenced.contains(id));
                self.prune_assets();
                Ok(Outcome::default())
            }
            Operation::SetCoat { material, blend, intensity } => {
                let m = self.materials.get_mut(material).ok_or(Error::NotFound(*material))?;
                if m.kind() != MaterialKind::Coat || !(0.0..=1.0).contains(intensity) {
                    return Err(Error::Invalid(Refusal::MaterialLayer));
                }
                m.spec.set_type(TypeSpec::Finish(FinishSpec::Coat { blend: *blend, intensity: *intensity }));
                Ok(Outcome::default())
            }
            Operation::SetCoats { material, coats } => {
                let is_coat = |id: &Id| self.materials.get(id).is_some_and(|m| m.kind() == MaterialKind::Coat);
                if !coats.iter().all(is_coat) {
                    return Err(Error::Invalid(Refusal::MaterialLayer));
                }
                let m = self.materials.get_mut(material).ok_or(Error::NotFound(*material))?;
                let Some(laid) = m.coats_mut() else {
                    return Err(Error::Invalid(Refusal::MaterialLayer));
                };
                *laid = coats.clone();
                Ok(Outcome::default())
            }
            Operation::DeleteMaterial { material } => {
                self.materials.remove(material).ok_or(Error::NotFound(*material))?;
                // Its groups' cutting settings go with it.
                self.cutting.retain(|c| c.material != *material);
                // A coat leaves the sequences laying it (the interface said how many first).
                for sequence in self.sequences_with(*material) {
                    if let Some(coats) = self.materials.get_mut(&sequence).and_then(|m| m.coats_mut()) {
                        coats.retain(|c| c != material);
                    }
                }
                // Unpaint what used it, copying only the parts that did.
                let users: Vec<Id> = self
                    .components
                    .values()
                    .filter(|c| c.as_part().is_some_and(|p| p.materials_held().any(|m| m == *material)))
                    .map(|c| c.id)
                    .collect();
                for id in users {
                    let p = self.part_mut(id)?;
                    p.faces.retain(|_, m| m != material);
                    p.coverings.retain(|_, m| m != material);
                    for slot in [&mut p.material, &mut p.finish] {
                        if *slot == Some(*material) {
                            *slot = None;
                        }
                    }
                }
                self.prune_assets();
                Ok(Outcome::default())
            }
            Operation::PaintParts { targets, layer, material, scope } => {
                self.check_layer(*material, *layer, Family::Covering)?;
                self.paint_parts(targets, *layer, *material, *scope)?;
                Ok(Outcome::default())
            }
            Operation::PaintPart { part, layer, material } => {
                self.check_layer(*material, *layer, Family::Covering)?;
                self.paint_part(*part, *layer, *material)?;
                Ok(Outcome::default())
            }
            Operation::SetHidden { context, entities, hidden } => {
                // Guides are not hidden one by one.
                let (_, entities) = &self.split_guides(*context, entities)?;
                self.occurrences_of(*context, entities)?;
                let entities = id_set(entities);
                // The module copied only when something changes.
                if self.module(*context)?.children().iter().any(|o| entities.contains(&o.id) && o.hidden != *hidden) {
                    for o in self.module_mut(*context)?.children_mut() {
                        if entities.contains(&o.id) {
                            o.hidden = *hidden;
                        }
                    }
                }
                Ok(Outcome::default())
            }
            Operation::ShowAll => {
                let holding: Vec<Id> = self
                    .components
                    .values()
                    .filter(|c| c.as_module().is_some_and(|a| a.children().iter().any(|o| o.hidden)))
                    .map(|c| c.id)
                    .collect();
                for id in holding {
                    for o in self.module_mut(id)?.children_mut() {
                        o.hidden = false;
                    }
                }
                Ok(Outcome::default())
            }
            Operation::PaintFaces { part, faces, layer, material } => {
                self.check_layer(*material, *layer, Family::Material)?;
                let count = self.part(*part)?.shape().record().faces.len() as u32;
                if faces.is_empty() || faces.iter().any(|f| *f >= count) {
                    return Err(Error::Invalid(Refusal::NoSuchFace));
                }
                let slots = self.part_mut(*part)?.faces_mut(*layer).ok_or(Error::Invalid(Refusal::MaterialLayer))?;
                for f in faces {
                    match material {
                        Some(m) => slots.insert(*f, *m),
                        None => slots.remove(f),
                    };
                }
                Ok(Outcome::default())
            }
            Operation::Insert { context, fragment, transform } => self.insert_fragment(*context, fragment, *transform),
            Operation::Paste { context, fragment, transform, reuse } => {
                self.module(*context)?;
                if !is_rigid(transform) {
                    return Err(Error::Invalid(Refusal::NotRigid));
                }
                let sources: Vec<Guide> = fragment.component(fragment.root)?.guides.clone();
                let (top, renamed) = self.graft(fragment, *reuse)?;
                if top.is_empty() && sources.is_empty() {
                    return Err(Error::Invalid(Refusal::NothingPasted));
                }
                // Reused, a module may be the context or hold it.
                if top.iter().any(|o| self.contains_component(o.component, *context)) {
                    return Err(Error::Cycle);
                }
                let mut created: Vec<Id> = top.iter().map(|o| o.id).collect();
                let placed = top.into_iter().map(|o| ComponentOccurrence { transform: *transform * o.transform, ..o });
                self.module_mut(*context)?.children_mut().extend(placed);
                let guides: Vec<Guide> = sources.iter().map(|g| g.moved(self.fresh_id(), transform)).collect();
                created.extend(guides.iter().map(|g| g.id));
                self.component_mut(*context)?.guides.extend(guides);
                Ok(Outcome { created, warning: Warning::renamed(renamed), ..Outcome::default() })
            }
            Operation::PasteBodies { target, fragment, transform, scope } => {
                let (fragment, renamed) = self.adopt_fragment_props(fragment);
                let outcome = self.paste_bodies(target, &fragment, transform, *scope, solver)?;
                Ok(Outcome { warning: Warning::renamed(renamed), ..outcome })
            }
            Operation::PasteParts { target, fragment, transform, scope } => {
                let parts = fragment.parts_as_bodies()?;
                let (parts, renamed) = self.adopt_fragment_props(&parts);
                let outcome = self.paste_bodies(target, &parts, transform, *scope, solver)?;
                Ok(Outcome { warning: Warning::renamed(renamed), ..outcome })
            }
            Operation::PasteAsPart { context, fragment, transform } => self.paste_as_part(*context, fragment, *transform, solver),
            Operation::AddGuide { component, shape } => {
                self.component(*component)?;
                if !shape.is_valid() {
                    return Err(Error::Invalid(Refusal::BadGuide));
                }
                let id = self.fresh_id();
                self.component_mut(*component)?.guides.push(Guide { id, shape: *shape, props: Props::default() });
                Ok(Outcome { guide: Some(id), ..Outcome::default() })
            }
            Operation::AddPrimitive { context, primitive, placement, material } => {
                self.module(*context)?;
                if !is_rigid(placement) {
                    return Err(Error::Invalid(Refusal::PlacementNotRigid));
                }
                // A material where its kind says, on the part (a face's, nowhere).
                let layer = match material {
                    Some(m) => Some(self.material(*m)?.family()),
                    None => None,
                };
                let (local, at) = primitive.at_origin();
                let solid = solver.primitive(&local)?;
                // The shapes drawn keep their profile, on the plane they were drawn on: the
                // primitive's own XY (docs/tools/prism.md, step 3).
                let def = Body { profile: crate::BodyProfile::drawn(primitive), ..Body::new(self.fresh_id(), solid) };
                let body = BodyOccurrence::new(self.fresh_id(), def.id, Sign::Positive, DAffine3::IDENTITY);
                let mut part = Part::of_body(def, body);
                if let Some(slot) = layer.and_then(|l| part.slot_mut(l)) {
                    *slot = *material;
                }
                let part = self.insert_component(&t!("default_name.part"), false, ComponentKind::Part(part));
                let id = self.fresh_id();
                let transform = *placement * DAffine3::from_translation(at);
                self.module_mut(*context)?.children_mut().push(ComponentOccurrence::new(id, part, transform));
                Ok(Outcome { created: vec![id], ..Outcome::default() })
            }
            Operation::DrawPrimitive { context, primitive, placement, material } => {
                let born = crate::axes::oriented(primitive);
                let add = Operation::AddPrimitive {
                    context: *context,
                    primitive: born.primitive,
                    placement: *placement * born.placed,
                    material: *material,
                };
                let outcome = self.apply_in_place(&add, solver)?;
                if let Some(axes) = born.axes {
                    let made = self.module(*context)?.child(outcome.created[0]).map(|o| o.component);
                    self.change_axes(made.ok_or(Error::NotFound(outcome.created[0]))?, &axes, solver)?;
                }
                Ok(outcome)
            }
            Operation::ChangeAxes { component, axes } => self.change_axes(*component, axes, solver).map(|_| Outcome::default()),
            Operation::Transform { context, entities, transform } => {
                if !is_rigid(transform) {
                    return Err(Error::Invalid(Refusal::NotRigid));
                }
                let (guides, entities) = &self.split_guides(*context, entities)?;
                // Changed in place, by position: the module's index stays.
                let at = self.positions_of(*context, entities)?;
                let a = self.module_mut(*context)?;
                for i in at {
                    let o = a.child_at_mut(i);
                    o.transform = *transform * o.transform;
                }
                self.move_guides(*context, guides, transform)?;
                Ok(Outcome::default())
            }
            Operation::Duplicate { context, entities, transform } => {
                if !is_rigid(transform) {
                    return Err(Error::Invalid(Refusal::NotRigid));
                }
                let (guides, entities) = &self.split_guides(*context, entities)?;
                let sources = self.occurrences_of(*context, entities)?;
                let mut created = self.add_copies(*context, &sources, transform)?;
                created.extend(self.copy_guides(*context, guides, &[*transform])?);
                Ok(Outcome { created, ..Outcome::default() })
            }
            Operation::Array { context, entities, step, count } => {
                if *count == 0 || *count > MAX_ARRAY {
                    return Err(Error::Invalid(Refusal::ArrayCount));
                }
                if !is_rigid(step) {
                    return Err(Error::Invalid(Refusal::NotRigid));
                }
                let (guides, entities) = &self.split_guides(*context, entities)?;
                let sources = self.occurrences_of(*context, entities)?;
                let mut at = DAffine3::IDENTITY;
                let mut created = Vec::new();
                let mut steps = Vec::new();
                for _ in 0..*count {
                    at = *step * at;
                    created.extend(self.add_copies(*context, &sources, &at)?);
                    steps.push(at);
                }
                created.extend(self.copy_guides(*context, guides, &steps)?);
                Ok(Outcome { created, ..Outcome::default() })
            }
            Operation::Copies { context, entities, moved, placements } => {
                check_copies(moved, placements)?;
                let (guides, entities) = &self.split_guides(*context, entities)?;
                let sources = self.occurrences_of(*context, entities)?;
                let mut created = Vec::new();
                for t in placements {
                    created.extend(self.add_copies(*context, &sources, t)?);
                }
                created.extend(self.copy_guides(*context, guides, placements)?);
                if !is_identity(moved) {
                    let at = self.positions_of(*context, entities)?;
                    let a = self.module_mut(*context)?;
                    for i in at {
                        let o = a.child_at_mut(i);
                        o.transform = *moved * o.transform;
                    }
                    self.move_guides(*context, guides, moved)?;
                }
                Ok(Outcome { created, ..Outcome::default() })
            }
            Operation::Delete { context, entities } => {
                let (guides, entities) = &self.split_guides(*context, entities)?;
                self.occurrences_of(*context, entities)?;
                let entities = id_set(entities);
                self.module_mut(*context)?.children_mut().retain(|o| !entities.contains(&o.id));
                self.component_mut(*context)?.guides.retain(|g| !guides.contains(&g.id));
                Ok(Outcome::default())
            }
            Operation::RenameComponentOccurrence { context, occurrence, name } => {
                self.occurrences_of(*context, &[*occurrence])?;
                if let Some(o) = self.module_mut(*context)?.child_mut(*occurrence) {
                    o.name = name.trim().to_owned();
                }
                Ok(Outcome::default())
            }
            Operation::RenameComponent { component, name } => {
                if *component == self.root {
                    return Err(Error::Invalid(Refusal::RootRenamed));
                }
                self.component(*component)?;
                if let Some(why) = self.component_name_refusal(*component, name) {
                    return Err(Error::Invalid(why));
                }
                let c = self.component_mut(*component)?;
                c.name = name.trim().to_owned();
                c.named = true;
                Ok(Outcome::default())
            }
            Operation::RenameBody { part, body: def, name } => {
                let p = self.part_mut(*part)?;
                let d = p.bodies.iter_mut().find(|d| d.id == *def).ok_or(Error::NotFound(*def))?;
                // Named after its source.
                if d.source == crate::BodySource::Linked {
                    return Err(Error::Invalid(Refusal::LinkedBody));
                }
                let name = name.trim();
                d.set_name((!name.is_empty()).then(|| name.to_owned()));
                Ok(Outcome::default())
            }
            Operation::RenameBodyOccurrence { part, occurrence, name } => {
                let b = self.part_mut(*part)?.descendant_mut(*occurrence).ok_or(Error::NotFound(*occurrence))?;
                b.name = name.trim().to_owned();
                Ok(Outcome::default())
            }
            Operation::Group { context, entities, name } => self.group(*context, entities, name),
            Operation::Ungroup { context, occurrence } => {
                let o = self.occurrences_of(*context, &[*occurrence])?.remove(0);
                let contents = self.module(o.component).map_err(|_| Error::Invalid(Refusal::NotUngrouped))?.children().to_vec();
                let mut copies = Vec::with_capacity(contents.len());
                let mut copied = Vec::with_capacity(contents.len());
                for c in contents {
                    let id = self.fresh_id();
                    copied.push((c.id, id));
                    // A module hidden leaves its content hidden.
                    copies.push(ComponentOccurrence { id, transform: o.transform * c.transform, hidden: c.hidden || o.hidden, ..c });
                }
                let created = copies.iter().map(|c| c.id).collect();
                // Its guides stay where they were, in the context.
                let guides = self.component(o.component)?.guides.clone();
                let guides: Vec<Guide> = guides.iter().map(|g| g.moved(self.fresh_id(), &o.transform)).collect();
                self.component_mut(*context)?.guides.extend(guides);
                let ctx = self.module_mut(*context)?;
                let at = ctx.position(*occurrence).ok_or(Error::NotFound(*occurrence))?;
                ctx.children_mut().splice(at..=at, copies);
                self.links_ungrouped(*context, *occurrence, o.component, &copied)?;
                Ok(Outcome { created, ..Outcome::default() })
            }
            Operation::At { parent, unique, op } => {
                if *unique {
                    for k in 0..parent.len() {
                        let context = self.context_of(&parent[..k])?;
                        self.apply_in_place(&Operation::MakeUnique { context, occurrence: parent[k] }, solver)?;
                    }
                }
                let mut op = (**op).clone();
                *op.context_mut().ok_or(Error::Invalid(Refusal::NotAtPath))? = self.context_of(parent)?;
                self.apply_in_place(&op, solver)
            }
            Operation::Batch(ops) => {
                let mut all = Outcome::default();
                for op in ops {
                    let o = self.apply_in_place(op, solver)?;
                    all.created.extend(o.created);
                    all.body_occurrences.extend(o.body_occurrences);
                    all.material = all.material.or(o.material);
                    all.guide = all.guide.or(o.guide);
                    all.stretched.extend(o.stretched);
                    all.warning = all.warning.or(o.warning);
                    all.welds.extend(o.welds);
                    all.relocated.extend(o.relocated);
                    all.sheet = all.sheet.or(o.sheet);
                    all.element = all.element.or(o.element);
                    all.presentation = all.presentation.or(o.presentation);
                    all.composition = all.composition.or(o.composition);
                    all.elements.extend(o.elements);
                }
                Ok(all)
            }
            Operation::MakeUnique { context, occurrence } => {
                let o = self.occurrences_of(*context, &[*occurrence])?.remove(0);
                if self.occurrence_count(o.component) < 2 {
                    return Ok(Outcome::default());
                }
                let copy = self.copy_component(o.component)?;
                if let Some(o) = self.module_mut(*context)?.child_mut(*occurrence) {
                    o.component = copy;
                }
                // A part made: separated, still made, or detached (docs/model/generators.md).
                self.made_unique(*context, *occurrence, o.component, copy)?;
                Ok(Outcome::default())
            }
            Operation::PlaceOccurrence { context, component, transform } => {
                if *component == self.root {
                    return Err(Error::Invalid(Refusal::RootPlaced));
                }
                if !is_rigid(transform) {
                    return Err(Error::Invalid(Refusal::NotRigid));
                }
                self.component(*component)?;
                self.module(*context)?;
                if self.contains_component(*component, *context) {
                    return Err(Error::Cycle);
                }
                let id = self.fresh_id();
                self.module_mut(*context)?.children_mut().push(ComponentOccurrence::new(id, *component, *transform));
                Ok(Outcome { created: vec![id], ..Outcome::default() })
            }
            Operation::ReplaceOccurrences { context, entities, component } => {
                if *component == self.root {
                    return Err(Error::Invalid(Refusal::RootPlaced));
                }
                self.component(*component)?;
                let (_, entities) = &self.split_guides(*context, entities)?;
                self.occurrences_of(*context, entities)?;
                if self.contains_component(*component, *context) {
                    return Err(Error::Cycle);
                }
                let entities = id_set(entities);
                // The module copied only when something changes.
                if self.module(*context)?.children().iter().any(|o| entities.contains(&o.id) && o.component != *component) {
                    for o in self.module_mut(*context)?.children_mut() {
                        if entities.contains(&o.id) {
                            o.component = *component;
                        }
                    }
                }
                Ok(Outcome::default())
            }
            Operation::DeleteComponent { component } => {
                if *component == self.root {
                    return Err(Error::Invalid(Refusal::RootDeleted));
                }
                self.component(*component)?;
                let holding: Vec<Id> = self
                    .components
                    .values()
                    .filter(|c| c.as_module().is_some_and(|a| a.children().iter().any(|o| o.component == *component)))
                    .map(|c| c.id)
                    .collect();
                for id in holding {
                    self.module_mut(id)?.children_mut().retain(|o| o.component != *component);
                }
                self.components.remove(component);
                Ok(Outcome::default())
            }
            Operation::PurgeUnused => {
                let counts = self.counts_in_model();
                self.components.retain(|id, _| counts.contains_key(id));
                Ok(Outcome::default())
            }
            Operation::Boolean { targets, tools, op, scope, keep_targets, keep_tools, drop_unused } => {
                let keep = crate::boolean::Keep { targets: *keep_targets, tools: *keep_tools, drop_unused: *drop_unused };
                self.booleans(targets, tools, *op, *scope, keep, solver)
            }
            Operation::AddBody { target, primitive, placement, sign, scope } => {
                if !is_rigid(placement) {
                    return Err(Error::Invalid(Refusal::PlacementNotRigid));
                }
                self.resolve_part(target)?;
                if *scope == Scope::This {
                    self.separate(target)?;
                }
                let (part, _, _) = self.resolve_part(target)?;
                let (local, at) = primitive.at_origin();
                let solid = solver.primitive(&local)?;
                let id = self.fresh_id();
                let placement = *placement * DAffine3::from_translation(at);
                // Drawn, it keeps its profile, on the plane it was drawn on (docs/tools/prism.md).
                let def = Body { profile: crate::BodyProfile::drawn(primitive), ..Body::new(self.fresh_id(), solid) };
                let p = self.part_mut(part)?;
                p.children.push(BodyOccurrence::new(id, def.id, *sign, placement));
                p.bodies.push(def);
                self.recompute(part, Some(&[id]), solver)?;
                Ok(Outcome { body_occurrences: vec![id], ..Outcome::default() })
            }
            Operation::Imprint { context, pairs, around, deep } => self.imprint(*context, pairs, *around, *deep, solver),
            Operation::SetClearance { part, occurrence: body, around, deep } => self.set_clearance(*part, *body, (*around, *deep), solver),
            Operation::ReseatSources { sources } => self.reseat_sources(sources),
            Operation::SeparateReceivers { sources } => self.separate_receivers(sources, solver),
            Operation::BringLinkedBody { source } => self.bring_linked_body(*source, solver),
            Operation::Generate { targets, kept, removed, scope } => self.generate(targets, kept, removed, *scope),
            Operation::Detach { parts } => self.detach(parts),
            Operation::RemoveGenerator { generator, at } => self.remove_generator(*generator, at.as_ref(), solver),
            Operation::FollowMade { turns, imprints } => {
                for t in turns {
                    self.turn_made(t, solver)?;
                }
                self.build_imprints(imprints, solver)?;
                Ok(Outcome::default())
            }
            Operation::SetGenerator { generator, kind } => self.set_generator(*generator, kind),
            Operation::Unlink { part, occurrences: bodies } => self.unlink_bodies(*part, bodies),
            Operation::UnlinkSources { sources } => self.unlink_sources(sources),
            Operation::RemoveLinked { occurrences: bodies } => self.remove_linked(bodies, solver),
            Operation::DeleteBodies { target, occurrences: bodies, scope } => {
                // The last positive ones too: the part is then empty, an error shown (docs/model/bodies.md
                // « Empty parts »).
                let (part, guides, bodies) = &self.bodies_of(target, bodies, *scope)?;
                // A generated body is its part's very matter: its generator makes it (« Détacher »
                // first, docs/decisions/0078-generators-parts-made-from-a-source.md).
                let p = self.part(*part)?;
                if bodies.iter().any(|id| p.descendant(*id).is_some_and(|b| p.holds_generated(b))) {
                    return Err(Error::Invalid(Refusal::GeneratedBody));
                }
                self.component_mut(*part)?.guides.retain(|g| !guides.contains(&g.id));
                if !bodies.is_empty() {
                    let p = self.part_mut(*part)?;
                    p.children.retain(|b| !bodies.contains(&b.id));
                    p.drop_unused_bodies();
                    self.recompute(*part, None, solver)?;
                }
                Ok(Outcome::default())
            }
            Operation::MoveBodies { from, occurrences: bodies, to, copy, scope } => {
                let bodies = if *copy { bodies.clone() } else { self.editable(self.holder_of(from)?.0, bodies, false)? };
                self.move_bodies(from, &bodies, to, *copy, *scope, solver)
            }
            Operation::MoveParts { from, occurrences, to, copy } => self.move_parts(from, occurrences, to, *copy, solver),
            Operation::MoveOccurrences { from, occurrences, to, copy } => self.move_occurrences(from, occurrences, to, *copy),
            Operation::GroupBodies { target, occurrences: bodies, scope } => {
                let (part, _, bodies) = self.bodies_of(target, bodies, *scope)?;
                let bodies = self.editable(part, &bodies, false)?;
                if bodies.is_empty() {
                    return Err(Error::Invalid(Refusal::NoBodies));
                }
                let id = self.group_bodies(part, &bodies, solver)?;
                let relocated = bodies.iter().map(|&b| (vec![b], vec![id, b])).collect();
                Ok(Outcome { body_occurrences: vec![id], relocated, ..Outcome::default() })
            }
            Operation::UngroupBodies { target, occurrences: bodies, scope } => {
                let (part, _, bodies) = self.bodies_of(target, bodies, *scope)?;
                let (created, relocated) = self.ungroup_bodies(part, &bodies, solver)?;
                Ok(Outcome { body_occurrences: created, relocated, ..Outcome::default() })
            }
            Operation::DissolveNode { target, occurrence: body, scope } => {
                self.check_dissolve_node(target, *body)?;
                let def = self.resolve_container(target)?.1.child(*body).ok_or(Error::NotFound(*body))?.body;
                let whole = EntityPath { composition: Vec::new(), ..target.clone() };
                if *scope == Scope::This {
                    self.separate(&whole)?;
                }
                let part = self.resolve_part(&whole)?.0;
                let level = target
                    .composition
                    .last()
                    .map(|_| self.resolve_part(&whole).and_then(|(_, p, _)| p.composition_at(&target.composition)));
                let level = level.transpose()?.map(|(g, _)| g);
                let moves = self.dissolve_node(part, def, solver)?;
                let created = moves.get(&level).into_iter().flatten().filter(|(old, _)| old[0] == *body).map(|(_, new)| new[0]).collect();
                Ok(Outcome { created, ..Outcome::default() })
            }
            Operation::FlattenBodies { target, occurrences: bodies, scope } => {
                let (part, _, bodies) = self.bodies_of(target, bodies, *scope)?;
                let flat = self.flatten_bodies(part, &bodies, solver)?;
                Ok(Outcome { body_occurrences: flat, ..Outcome::default() })
            }
            Operation::FlattenPart { target, scope } => {
                let ids: Vec<Id> = self.resolve_part(target)?.1.children.iter().map(|b| b.id).collect();
                let (part, _, _) = self.bodies_of(target, &ids, *scope)?;
                let p = self.part(part)?;
                if p.children.iter().any(|b| !p.is_sound(b)) || p.shape().is_empty() {
                    return Err(Error::Invalid(Refusal::FlattenFailed));
                }
                if !p.has_tree() {
                    return Ok(Outcome::default());
                }
                // The shape as it is: the materials of its faces, by their index, still hold.
                let shape = p.shape().clone();
                let (def, id) = (self.fresh_id(), self.fresh_id());
                let p = self.part_mut(part)?;
                p.bodies = vec![Body::new(def, shape)];
                p.children = vec![BodyOccurrence::new(id, def, Sign::Positive, DAffine3::IDENTITY)];
                p.shape = None;
                p.failed.clear();
                Ok(Outcome { body_occurrences: vec![id], ..Outcome::default() })
            }
            Operation::MakeBodiesUnique { target, occurrences: bodies, scope } => {
                let (part, _, bodies) = self.bodies_of(target, bodies, *scope)?;
                let mut relocated = Vec::new();
                for id in bodies {
                    let p = self.part(part)?;
                    let Some(b) = p.child(id) else { continue };
                    if p.copies_of(b.body) < 2 {
                        continue;
                    }
                    let def = p.body_of(b).clone();
                    let fresh = self.fresh_id();
                    let (copy, renamed) = self.renamed_children_map(Body { id: fresh, ..def });
                    relocated.extend(renamed.into_iter().map(|(old, new)| (vec![id, old], vec![id, new])));
                    let p = self.part_mut(part)?;
                    if let Some(b) = p.children.iter_mut().find(|b| b.id == id) {
                        b.body = copy.id;
                    }
                    p.bodies.push(copy);
                }
                Ok(Outcome { relocated, ..Outcome::default() })
            }
            Operation::SetSign { target, occurrences: bodies, sign, scope } => {
                let (part, _, bodies) = self.bodies_of(target, bodies, *scope)?;
                let bodies = self.editable(part, &bodies, false)?;
                let p = self.part(part)?;
                let flipped: Vec<Id> = p.children.iter().filter(|b| bodies.contains(&b.id) && b.sign != *sign).map(|b| b.id).collect();
                // The last positive ones too: the part is then empty (docs/model/bodies.md#empty-parts).
                if flipped.is_empty() {
                    return Ok(Outcome::default());
                }
                for b in &mut self.part_mut(part)?.children {
                    if flipped.contains(&b.id) {
                        b.sign = *sign;
                    }
                }
                self.recompute(part, None, solver)?;
                Ok(Outcome::default())
            }
            Operation::TransformBodies { target, occurrences: bodies, transform, scope } => {
                if !is_rigid(transform) {
                    return Err(Error::Invalid(Refusal::NotRigid));
                }
                let (part, guides, bodies) = self.bodies_of(target, bodies, *scope)?;
                let bodies = self.editable(part, &bodies, false)?;
                self.move_guides(part, &guides, transform)?;
                if !bodies.is_empty() {
                    for b in &mut self.part_mut(part)?.children {
                        if bodies.contains(&b.id) {
                            b.placement = *transform * b.placement;
                        }
                    }
                    self.recompute(part, None, solver)?;
                }
                Ok(Outcome::default())
            }
            Operation::DuplicateBodies { target, occurrences: bodies, transform, scope } => {
                if !is_rigid(transform) {
                    return Err(Error::Invalid(Refusal::NotRigid));
                }
                let (part, guides, bodies) = self.bodies_of(target, bodies, *scope)?;
                let bodies = self.editable(part, &bodies, false)?;
                let mut created = self.copy_bodies(part, &bodies, &[*transform])?;
                if !created.is_empty() {
                    self.recompute(part, Some(&created), solver)?;
                }
                created.extend(self.copy_guides(part, &guides, &[*transform])?);
                Ok(Outcome { body_occurrences: created, ..Outcome::default() })
            }
            Operation::ArrayBodies { target, occurrences: bodies, step, count, scope } => {
                if *count == 0 || *count > MAX_ARRAY {
                    return Err(Error::Invalid(Refusal::ArrayCount));
                }
                if !is_rigid(step) {
                    return Err(Error::Invalid(Refusal::NotRigid));
                }
                let (part, guides, bodies) = self.bodies_of(target, bodies, *scope)?;
                let bodies = self.editable(part, &bodies, false)?;
                let steps: Vec<DAffine3> = std::iter::successors(Some(*step), |at| Some(*step * *at)).take(*count as usize).collect();
                let mut created = self.copy_bodies(part, &bodies, &steps)?;
                if !created.is_empty() {
                    self.recompute(part, Some(&created), solver)?;
                }
                created.extend(self.copy_guides(part, &guides, &steps)?);
                Ok(Outcome { body_occurrences: created, ..Outcome::default() })
            }
            Operation::CopyBodies { target, occurrences: bodies, moved, placements, scope } => {
                check_copies(moved, placements)?;
                let (part, guides, bodies) = self.bodies_of(target, bodies, *scope)?;
                let bodies = self.editable(part, &bodies, false)?;
                let mut created = self.copy_bodies(part, &bodies, placements)?;
                let shifted = !is_identity(moved);
                if shifted {
                    for b in &mut self.part_mut(part)?.children {
                        if bodies.contains(&b.id) {
                            b.placement = *moved * b.placement;
                        }
                    }
                }
                if shifted && !bodies.is_empty() {
                    // A source moved: the part from its bodies again.
                    self.recompute(part, None, solver)?;
                } else if !created.is_empty() {
                    self.recompute(part, Some(&created), solver)?;
                }
                created.extend(self.copy_guides(part, &guides, placements)?);
                self.move_guides(part, &guides, moved)?;
                Ok(Outcome { body_occurrences: created, ..Outcome::default() })
            }
            Operation::Stretch { context, occurrences, frame, axis, cuts, moves, scope, cutters } => {
                // Planned once (docs/tools/stretch.md#the-plan); the parts generators made a cutter
                // crosses follow their sources, stretched instead, one per change
                // (docs/model/generators.md#the-parts-made).
                let plan = self.stretch_plan(context, occurrences, frame, *axis, cuts, moves)?;
                let stretched = self.stretch_tree(&plan, *scope, &mut |doc, part, s| doc.stretch_part(part, s, solver))?;
                self.stretch_made(&plan, *scope, solver)?;
                if let (Some(cutters), [o]) = (cutters, &occurrences[..]) {
                    let component = self.module(self.context_of(context)?)?.child(*o).ok_or(Error::NotFound(*o))?.component;
                    let mut behavior = self.component(component)?.behavior.clone();
                    behavior.cutters = Some((**cutters).clone());
                    let behavior = behavior.normalized();
                    if !behavior.is_valid() {
                        return Err(Error::Invalid(Refusal::BadBehavior));
                    }
                    self.component_mut(component)?.behavior = behavior;
                }
                Ok(Outcome { stretched, ..Outcome::default() })
            }
            Operation::StretchBodies { target, occurrences: bodies, frame, axis, cuts, moves, scope } => {
                if !is_rigid(frame) {
                    return Err(Error::Invalid(Refusal::NotRigid));
                }
                let stretch = Stretch::new(*axis, cuts.clone(), moves.clone()).map_err(skraft_kernel::Error::from)?;
                // In the part's axes.
                let stretch = stretch.in_frame(&frame.inverse());
                let (part, guides, ids) = self.bodies_of(target, bodies, *scope)?;
                let ids = self.editable(part, &ids, false)?;
                self.stretch_guides(part, &stretch, Some(&guides))?;
                if !ids.is_empty() {
                    self.stretch_bodies(part, Some(&ids), &stretch, solver)?;
                    self.recompute(part, None, solver)?;
                }
                Ok(Outcome::default())
            }
            Operation::SetProfile { target, occurrence: body, profile, scope } => {
                let (_, p, _) = self.resolve_part(target)?;
                let b = p.child(*body).ok_or(Error::NotFound(*body))?;
                if p.profile_of(b).is_none() || !profile.is_valid() {
                    return Err(Error::Invalid(Refusal::BadProfile));
                }
                let def = b.body;
                if *scope == Scope::This {
                    self.separate(target)?;
                }
                let (part, _, _) = self.resolve_part(target)?;
                let solid = solver.primitive(&profile.primitive())?;
                // Its body's: every occurrence of the body shows it.
                if let Some(d) = self.part_mut(part)?.bodies.iter_mut().find(|d| d.id == def) {
                    d.solid = solid;
                    // A corner the edit inserted gets its id: its side's name.
                    d.profile = Some(profile.clone().settled());
                }
                self.recompute(part, None, solver)?;
                Ok(Outcome::default())
            }
            Operation::Blend { target, occurrences: bodies, blend, size, picks, scope } => {
                self.blend(target, bodies, *blend, *size, picks, *scope, solver)
            }
            Operation::SetBlend { target, occurrence: body, blend, size, picks, scope } => {
                self.set_blend(target, *body, *blend, *size, picks, *scope, solver)
            }
            Operation::Taper { target, occurrences: bodies, angle, inset, pull, picks, scope } => {
                self.taper(target, bodies, (*angle, *inset), *pull, picks, *scope, solver)
            }
            Operation::SetTaper { target, occurrence: body, angle, inset, pull, picks, scope } => {
                self.set_taper(target, *body, (*angle, *inset), *pull, picks, *scope, solver)
            }
            Operation::SetSource { component, source } => {
                if *component == self.root {
                    return Err(Error::Invalid(Refusal::RootSource));
                }
                self.component(*component)?;
                self.component_mut(*component)?.source = *source;
                Ok(Outcome::default())
            }
            Operation::SetSymmetric { component, symmetric } => {
                if *component == self.root {
                    return Err(Error::Invalid(Refusal::RootSource));
                }
                self.component_mut(*component)?.symmetric = *symmetric;
                Ok(Outcome::default())
            }
            Operation::SetAllowances { part, allowances } => {
                if !allowances.is_valid() {
                    return Err(Error::Invalid(Refusal::BadAllowance));
                }
                self.part_mut(*part)?.allowances = *allowances;
                Ok(Outcome::default())
            }
            Operation::SetLayers { part, layers } => {
                if !(1..=crate::MAX_LAYERS).contains(layers) {
                    return Err(Error::Invalid(Refusal::BadLayers));
                }
                self.part_mut(*part)?.layers = *layers;
                Ok(Outcome::default())
            }
            Operation::SetAxesKept { part, kept } => {
                self.part_mut(*part)?.axes_kept = *kept;
                Ok(Outcome::default())
            }
            Operation::SetComponentNotes { component, description, url } => {
                let c = self.component_mut(*component)?;
                c.description = description.trim().to_owned();
                c.url = url.trim().to_owned();
                Ok(Outcome::default())
            }
            Operation::SetBehavior { component, behavior } => {
                let behavior = behavior.clone().normalized();
                if !behavior.is_valid() {
                    return Err(Error::Invalid(Refusal::BadBehavior));
                }
                self.component(*component)?;
                self.component_mut(*component)?.behavior = behavior;
                Ok(Outcome::default())
            }
        }
    }
}
