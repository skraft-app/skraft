//! The document: components — parts and modules — placed by occurrences
//! (docs/model/data-model.md).
//!
//! The document is immutable piece by piece: components and solids sit behind `Arc`, so a
//! clone shares everything and an operation copies only what it changes (`Arc::make_mut`).

use std::collections::BTreeMap;
use std::sync::Arc;

use glam::DAffine3;
use serde::{Deserialize, Serialize};

use crate::props::{PropDef, Props};
use skraft_i18n::t;

use crate::settings::Settings;
use skraft_kernel::Solid;

use crate::{Error, Refusal, Result};

mod body;
mod component;
mod material;
mod module;
mod part;
mod path;
mod placed;
mod price;
mod spec;

pub use body::*;
pub use component::*;
pub use material::*;
pub use module::*;
pub use part::*;
pub use path::*;
pub use placed::*;
pub use price::*;
pub use spec::*;

/// A stable identifier, from one counter: unique across a document for components, within
/// their module for occurrences and within their part for bodies (a copy of a component
/// keeps them, docs/model/data-model.md).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Id(pub u64);

impl std::fmt::Display for Id {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "#{}", self.0)
    }
}

pub(crate) use skraft_kernel::is_identity;

/// The identity: a transform's default when read ([`is_identity`] when written).
pub(crate) fn identity() -> DAffine3 {
    DAffine3::IDENTITY
}

/// The whole model.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Document {
    pub(crate) components: BTreeMap<Id, Arc<Component>>,
    /// The root module: the model itself, never placed nor counted.
    pub(crate) root: Id,
    pub(crate) next_id: u64,
    /// Display style and units, saved with the model.
    #[serde(default)]
    pub(crate) settings: Settings,
    /// The materials, coverings and finishes parts are painted with, a table each
    /// (docs/decisions/0057-materials-on-the-definition-typed-sources.md).
    #[serde(default, rename = "catalog", skip_serializing_if = "Catalog::is_empty")]
    pub(crate) materials: Catalog,
    /// The cutting diagrams' settings, per group of the cut list: its material and standard
    /// dimension (docs/decisions/0066-cutting-plans-in-the-parts-list.md).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) cutting: Vec<crate::cutting::GroupCutting>,
    /// The definitions of the properties (docs/model/properties.md), by key: optional, a key
    /// without one keeps its values as they are.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) prop_defs: BTreeMap<String, PropDef>,
    /// The images of the materials' textures, by id ([`crate::Asset::id`]): only those a
    /// material uses ([`Document::prune_assets`]).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty", with = "crate::io::file::solids::images")]
    pub(crate) assets: BTreeMap<String, crate::Asset>,
    /// The sheets of its drawing (docs/ui/drawing.md): shared by the history's snapshots.
    #[serde(default, skip_serializing_if = "crate::drawing::Drawing::is_empty")]
    pub(crate) drawing: Arc<crate::drawing::Drawing>,
    /// The generators (docs/model/generators.md): the parts they made carry them together, no
    /// module holds them — one lives while one of its parts does.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) generators: Vec<crate::Generator>,
    /// While an operation runs in a composition a node computes (the composition itself or one
    /// under it), the part standing for that composition: its shape is not computed, the node computes
    /// the composition from its children afterwards (docs/model/bodies.md#body-nodes).
    #[serde(skip)]
    pub(crate) deferred: Option<Id>,
    /// While an operation runs in a generator's source standing in the stead of a part
    /// ([`Document::apply_in_source`]), that part and that generator, the innermost last: a
    /// generated body in that source is the output of a generator whose part is that generator
    /// (generators chained, docs/model/generators.md#reaching-the-source).
    #[serde(skip)]
    pub(crate) standing: Vec<(Id, Id)>,
    /// Its solids' entries in a file, made at a save or kept from the file read: a save makes
    /// only those of the solids it has not met (docs/io/file-format.md#saving-again).
    #[serde(skip)]
    pub(crate) saved: crate::io::file::SavedEntries,
}

impl Default for Document {
    fn default() -> Self {
        Self::new()
    }
}

impl Document {
    /// An empty model.
    pub fn new() -> Self {
        Self::with_settings(Settings::default())
    }

    /// An empty model with these settings (the app's defaults for new models).
    pub fn with_settings(settings: Settings) -> Self {
        let root = Id(1);
        let kind = ComponentKind::Module(Module::default());
        let c = Component {
            id: root,
            name: t!("default_name.model"),
            named: true,
            kind,
            guides: Vec::new(),
            behavior: Behavior::default(),
            props: Props::default(),
            source: Source::Made,
            description: String::new(),
            url: String::new(),
            symmetric: false,
        };
        Document {
            components: BTreeMap::from([(root, Arc::new(c))]),
            root,
            next_id: 2,
            settings,
            materials: Catalog::default(),
            cutting: Vec::new(),
            prop_defs: BTreeMap::new(),
            assets: BTreeMap::new(),
            drawing: Arc::default(),
            generators: Vec::new(),
            deferred: None,
            standing: Vec::new(),
            saved: Default::default(),
        }
    }

    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    pub fn root(&self) -> Id {
        self.root
    }

    /// The id the next thing made will take. It goes back with an undo: the ids of the steps
    /// undone are handed out again.
    pub fn next_id(&self) -> u64 {
        self.next_id
    }

    pub fn root_module(&self) -> &Module {
        // The root is always a module: `new` makes it, files are checked, no operation
        // changes it.
        self.module(self.root).expect("the root is a module")
    }

    pub fn component(&self, id: Id) -> Result<&Component> {
        self.components.get(&id).map(|c| &**c).ok_or(Error::NotFound(id))
    }

    pub fn module(&self, id: Id) -> Result<&Module> {
        self.component(id)?.as_module().ok_or(Error::NotAModule(id))
    }

    pub fn part(&self, id: Id) -> Result<&Part> {
        self.component(id)?.as_part().ok_or(Error::NotAPart(id))
    }

    /// Every component but the root, in id order.
    pub fn components(&self) -> impl Iterator<Item = &Component> {
        self.components.values().map(|c| &**c).filter(|c| c.id != self.root)
    }

    /// Why `name` cannot name the component `id`: empty once trimmed, or another component's
    /// (docs/model/bodies.md#automatic-names). `None` when it can, its own name too: the rule
    /// `Operation::RenameComponent` applies, and the naming dialog checks as it is typed.
    pub fn component_name_refusal(&self, id: Id, name: &str) -> Option<Refusal> {
        let name = name.trim();
        if name.is_empty() {
            return Some(Refusal::NameEmpty);
        }
        self.components().any(|c| c.id != id && c.name == name).then_some(Refusal::NameTaken)
    }

    pub(crate) fn fresh_id(&mut self) -> Id {
        let id = Id(self.next_id);
        self.next_id += 1;
        id
    }

    /// A part of the single positive body `solid`, unplaced, its body and occurrence named
    /// with fresh ids.
    pub(crate) fn plain_part(&mut self, solid: Arc<Solid>) -> Part {
        let def = self.fresh_id();
        Part::new(def, self.fresh_id(), solid)
    }

    pub(crate) fn component_mut(&mut self, id: Id) -> Result<&mut Component> {
        self.components.get_mut(&id).map(Arc::make_mut).ok_or(Error::NotFound(id))
    }

    pub(crate) fn module_mut(&mut self, id: Id) -> Result<&mut Module> {
        match &mut self.component_mut(id)?.kind {
            ComponentKind::Module(a) => Ok(a),
            ComponentKind::Part(_) => Err(Error::NotAModule(id)),
        }
    }

    pub(crate) fn part_mut(&mut self, id: Id) -> Result<&mut Part> {
        match &mut self.component_mut(id)?.kind {
            ComponentKind::Part(p) => Ok(p),
            ComponentKind::Module(_) => Err(Error::NotAPart(id)),
        }
    }
}

/// The deepest nesting walked; deeper is treated as a cycle.
pub const MAX_DEPTH: usize = 64;
