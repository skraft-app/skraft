//! The cut list (docs/decisions/0064-material-standards-and-parts-list-groups.md,
//! docs/decisions/0066-cutting-plans-in-the-parts-list.md): the parts made and the components
//! bought placed in the model, one row per component and hand (its mirrored occurrences apart,
//! unless it is symmetric: OpenCutList's flipped parts), grouped by material and standard
//! dimension, each group its stock's measure at the cutting dimensions, its mass and its cost.
//! The parts list shows it, the cutting diagrams are built from it.

use std::cmp::Ordering;
use std::sync::Arc;

use glam::{DMat3, DVec3};
use skraft_i18n::NameKey;
use skraft_kernel::{Bent, Flat, Solid, orient};

use serde::{Deserialize, Serialize};

use crate::document::{Allowance3, ComponentKind, Document, EntityPath, Fit, Id, Listed, MaterialSpec, Spec, Std, StdDim};
use crate::{FastMap, GroupPick, PartsGroup, Source, Subject, Units};

/// The parts list's options, the document's (docs/ui/parts-list.md#sorting): how it sorts its
/// groups and their rows — each an ordered list of keys, the first deciding, the next ones
/// between equals; equal on all, the model's order — and how it numbers its rows in that order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PartsOptions {
    pub groups: Vec<SortKey<GroupKey>>,
    pub parts: Vec<SortKey<PartKey>>,
    pub numbering: Numbering,
}

/// How the rows are numbered, OpenCutList's: letters starting again at each group, unless told
/// otherwise (docs/ui/parts-list.md#numbering).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Numbering {
    pub style: NumberStyle,
    /// One sequence through every group, no two rows alike; else each group starts again.
    pub continuous: bool,
}

/// What a row's number is written with.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NumberStyle {
    /// A, B… Z, AA…
    #[default]
    Letters,
    /// 1, 2, 3…
    Digits,
}

impl NumberStyle {
    /// The `n`-th number (0 the first).
    pub fn text(self, n: usize) -> String {
        match self {
            NumberStyle::Letters => letter(n),
            NumberStyle::Digits => (n + 1).to_string(),
        }
    }
}

impl Default for PartsOptions {
    /// OpenCutList's: the groups by type and name, the widest and thickest first; the parts the
    /// thickest, longest, widest and most numerous first, then by name.
    fn default() -> Self {
        let (up, down) = (true, false);
        PartsOptions {
            groups: vec![
                SortKey::new(GroupKey::Type, up),
                SortKey::new(GroupKey::Name, up),
                SortKey::new(GroupKey::Width, down),
                SortKey::new(GroupKey::Thickness, down),
            ],
            parts: vec![
                SortKey::new(PartKey::Thickness, down),
                SortKey::new(PartKey::Length, down),
                SortKey::new(PartKey::Width, down),
                SortKey::new(PartKey::Quantity, down),
                SortKey::new(PartKey::Name, up),
            ],
            numbering: Numbering::default(),
        }
    }
}

impl PartsOptions {
    /// Each list with every key once, in its order: a key it lacks (an older file's, or one a
    /// later version adds) appended ascending, a key repeated dropped.
    pub fn complete(mut self) -> Self {
        fn fill<K: Copy + PartialEq>(keys: &mut Vec<SortKey<K>>, all: &[K]) {
            let mut seen: Vec<K> = Vec::new();
            keys.retain(|k| {
                let new = !seen.contains(&k.key);
                seen.push(k.key);
                new
            });
            for k in all {
                if !seen.contains(k) {
                    keys.push(SortKey::new(*k, true));
                }
            }
        }
        fill(&mut self.groups, &GroupKey::ALL);
        fill(&mut self.parts, &PartKey::ALL);
        self
    }
}

/// A key of a sort and its direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SortKey<K> {
    pub key: K,
    pub ascending: bool,
}

impl<K> SortKey<K> {
    pub fn new(key: K, ascending: bool) -> Self {
        SortKey { key, ascending }
    }
}

/// What the groups are sorted by.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GroupKey {
    /// The material's type (solid wood, sheet, profile, generic).
    Type,
    /// The material's name.
    Name,
    /// The standard width: a profile's section's.
    Width,
    /// The standard thickness: a sheet's, solid wood's, a profile's section's.
    Thickness,
}

impl GroupKey {
    pub const ALL: [GroupKey; 4] = [GroupKey::Type, GroupKey::Name, GroupKey::Width, GroupKey::Thickness];
}

/// What a group's rows are sorted by.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PartKey {
    Thickness,
    Length,
    Width,
    Quantity,
    Name,
}

impl PartKey {
    pub const ALL: [PartKey; 5] = [PartKey::Thickness, PartKey::Length, PartKey::Width, PartKey::Quantity, PartKey::Name];
}

/// A row: a part made, or a component bought, and where it is placed.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub component: Id,
    /// Its occurrences placed mirrored (OpenCutList's flipped part): a row of its own, its
    /// component's other hand.
    pub mirrored: bool,
    pub material: Option<Id>,
    pub name: String,
    /// The material's name; none: no material.
    pub material_name: Option<String>,
    /// A part or a module bought: no material of its own (« — »), in the bought items' group.
    pub article: bool,
    /// Length, width, thickness (along its axes), a bent sheet's laid flat ([`Row::bent`]), one
    /// layer's of a part in several ([`Row::layers`]); none while its shape is not known yet.
    pub dims: Option<[f64; 3]>,
    /// How many layers it is glued up from, each a piece to cut (docs/ui/parts-list.md#layers).
    pub layers: u32,
    /// How many pieces to cut are counted when not all its own are: those on one sheet of a
    /// diagram.
    pub counted: Option<usize>,
    /// What is added to its length, width and thickness to cut it (mm), its material's
    /// allowances and its own, and its own among them: zero where its material takes none.
    pub cut: Allowance3,
    pub own_cut: Allowance3,
    /// Its occurrences, from the root, in the model's order.
    pub paths: Vec<EntityPath>,
    /// Those counted without being there: a part seen by itself is one of several ([`shown`]).
    pub elsewhere: usize,
    /// Its thickness larger than its width, and neither its material nor the user says it is
    /// right: its axes to check (docs/ui/parts-list.md#orientation).
    pub suspect: bool,
    /// Its length, along its material's grain, is its short side.
    pub cross_grain: bool,
    /// Other axes it could have, the likeliest first; none when its own are to be left as they are
    /// ([`Part::axes_kept`](crate::Part)).
    pub turns: Vec<Turn>,
    /// It is bent from a sheet.
    pub bent: Option<BentRow>,
    /// In a sheet, and not known yet to be bent or not: its shape's display has not come.
    pub pending: bool,
    /// Its place (0 first) in its group, or in the whole list when its numbering is continuous:
    /// its number wherever it is told apart, and its colour on the diagrams ([`arrange`]).
    pub number: usize,
    /// What [`Row::number`] is written with.
    pub numbered: NumberStyle,
}

/// Other axes proposed for a part (docs/ui/parts-list.md#orientation).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Turn {
    pub kind: TurnKind,
    /// From them to the current ones, for [`Operation::ChangeAxes`](crate::Operation::ChangeAxes).
    pub axes: DMat3,
    /// The length, width and thickness its row then has.
    pub dims: [f64; 3],
}

/// What a [`Turn`] goes by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TurnKind {
    /// Its sizes: its length along its longest side.
    BySize,
    /// Its length left as it is, its width and its thickness swapped.
    LengthKept,
    /// Its length and its width swapped: for a part well read, the other way for its grain.
    Swapped,
}

/// What a row says of a bent sheet (docs/ui/parts-list.md#bent-parts).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BentRow {
    /// The part's own box, as it stands.
    pub stands: [f64; 3],
    /// Are the row's dimensions the sheet's, laid flat? Else it could not be: they are the box's.
    pub flat: bool,
}

impl Row {
    /// What tells it from the other rows: its component and its hand.
    pub fn key(&self) -> RowKey {
        RowKey { component: self.component, mirrored: self.mirrored }
    }

    /// How many the model places.
    pub fn placed(&self) -> usize {
        self.paths.len() + self.elsewhere
    }

    /// How many pieces are cut for it, one for each layer: what the list and the diagrams count.
    pub fn quantity(&self) -> usize {
        self.counted.unwrap_or(self.placed() * self.layers as usize)
    }

    /// The occurrence its `k`-th piece cut is for.
    pub fn occurrence_of(&self, k: usize) -> Option<&EntityPath> {
        self.paths.get(k / self.layers.max(1) as usize)
    }

    /// Its length and width as cut, its allowances added; none while its size is not known yet.
    pub fn cut_size(&self) -> Option<[f64; 2]> {
        self.dims.map(|[l, w, _]| [l + self.cut.length, w + self.cut.width])
    }

    /// Is it cut larger than it is, along its length and along its width?
    pub fn cut_larger(&self) -> [bool; 2] {
        [self.cut.length != 0.0, self.cut.width != 0.0]
    }

    /// Its number as written: on the list, its print and the diagrams.
    pub fn number_text(&self) -> String {
        self.numbered.text(self.number)
    }
}

/// A row's identity: a component, and which hand of it (docs/ui/parts-list.md#rows).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RowKey {
    pub component: Id,
    pub mirrored: bool,
}

/// The `n`-th letter (0: A): A… Z, AA… AZ, BA…
fn letter(mut n: usize) -> String {
    let mut out = Vec::new();
    loop {
        out.push(b'A' + (n % 26) as u8);
        if n < 26 {
            break;
        }
        n = n / 26 - 1;
    }
    out.reverse();
    String::from_utf8(out).unwrap_or_default()
}

/// The rows of `doc`: one per part made and component bought it counts
/// ([`Document::listed`]), and per hand — its occurrences placed mirrored apart, unless it is
/// symmetric —, in the order they are first placed; hidden occurrences left out.
/// `bounds`: a shape's box in its part's axes.
pub fn rows(doc: &Document, bounds: impl Fn(&Arc<Solid>) -> Option<(DVec3, DVec3)>) -> Vec<Row> {
    rows_of(doc, doc.listed(), bounds)
}

/// The rows of the occurrences `listed`, as [`rows`].
fn rows_of(doc: &Document, listed: Vec<Listed>, bounds: impl Fn(&Arc<Solid>) -> Option<(DVec3, DVec3)>) -> Vec<Row> {
    let mut out: Vec<Row> = Vec::new();
    let mut index: FastMap<RowKey, usize> = FastMap::default();
    for listed in listed {
        let Ok(c) = doc.component(listed.component) else { continue };
        let mirrored = listed.mirrored && !c.symmetric;
        let i = *index.entry(RowKey { component: c.id, mirrored }).or_insert_with(|| {
            // Bought, a part as a module: an article, counted apart from the materials.
            let (material, article, dims) = match &c.kind {
                ComponentKind::Part(p) if c.source == Source::Bought => (None, true, bounds(p.shape())),
                ComponentKind::Part(p) => (p.material, false, bounds(p.shape())),
                ComponentKind::Module(_) => (None, true, module_bounds(doc, c.id, &bounds)),
            };
            let material_name = material.and_then(|m| doc.material(m).ok()).map(|m| m.name.clone());
            let boxed = dims;
            let stands = boxed.map(|(lo, hi)| (hi - lo).to_array());
            let shape = match &c.kind {
                ComponentKind::Part(p) if in_sheet(doc, material) => Some(p.shape()),
                _ => None,
            };
            let bent = shape.and_then(|s| s.known_bent()).zip(stands);
            let (cut, own_cut, layers) = match &c.kind {
                ComponentKind::Part(p) => cut_of(doc, material, p),
                ComponentKind::Module(_) => (Allowance3::default(), Allowance3::default(), 1),
            };
            let laid = bent.and_then(|(b, _)| b.layer_size(layers));
            let dims = laid.or(stands.map(|[l, w, t]| [l, w, t / f64::from(layers)]));
            let pending = shape.is_some_and(|s| !s.bent_read());
            let told = match (&c.kind, dims.zip(boxed)) {
                (ComponentKind::Part(p), Some((dims, boxed))) if !article && !pending => {
                    let flat = bent.and_then(|(b, _)| b.flat).filter(|_| laid.is_some());
                    orientation(doc, p, dims, own_cut, layers, boxed, flat)
                }
                _ => Orientation::default(),
            };
            out.push(Row {
                component: c.id,
                mirrored,
                material,
                name: c.name.clone(),
                material_name,
                article,
                dims,
                layers,
                counted: None,
                cut,
                own_cut,
                paths: Vec::new(),
                elsewhere: 0,
                suspect: told.suspect,
                cross_grain: told.cross_grain,
                turns: told.turns,
                bent: bent.map(|(_, stands)| BentRow { stands, flat: laid.is_some() }),
                pending,
                number: 0,
                numbered: NumberStyle::default(),
            });
            out.len() - 1
        });
        out[i].paths.push(listed.path);
    }
    out
}

/// What a part's axes say of it, and the others it could have ([`Row`]).
#[derive(Default)]
struct Orientation {
    suspect: bool,
    cross_grain: bool,
    turns: Vec<Turn>,
}

/// How the axes of `part` read it (docs/ui/parts-list.md#orientation): `dims` its row's, in
/// `layers`, `own_cut` its allowances, `boxed` its box in its axes, `flat` the sheet it is bent
/// from.
fn orientation(
    doc: &Document,
    part: &crate::Part,
    dims: [f64; 3],
    own_cut: Allowance3,
    layers: u32,
    (lo, hi): (DVec3, DVec3),
    flat: Option<Flat>,
) -> Orientation {
    let spec = part.material.and_then(|m| doc.material(m).ok()).map(|m| &m.spec);
    let kind = match spec {
        Some(Spec::Material { kind, .. }) => Some(kind),
        _ => None,
    };
    let tolerance = tolerance(&doc.settings().units);
    let [l, w, t] = dims;
    // A sheet's own thickness: a strip narrower than it is thick is right.
    let sheet =
        |d: f64| matches!(kind, Some(k @ MaterialSpec::Sheet { .. }) if k.standard([l, w, d], own_cut, tolerance).1 == Fit::Standard);
    let known = match kind {
        Some(MaterialSpec::Sheet { .. }) => sheet(t) && !sheet(w),
        // Its section, either way round.
        Some(k @ MaterialSpec::Profile { .. }) => k.standard(dims, own_cut, tolerance).1 == Fit::Standard,
        _ => false,
    };
    let thick = t > w + PRECISION && !known;
    let suspect = thick && !part.axes_kept;
    let cross_grain = !suspect && l < w - tolerance && kind.is_some_and(MaterialSpec::is_directed);
    let mut turns: Vec<Turn> = Vec::new();
    if thick && part.axes_kept {
        return Orientation { suspect, cross_grain, turns };
    }
    match flat {
        // Its thickness is its sheet's: only its length and its width can be told otherwise.
        Some(f) => {
            let kind = if l < w { TurnKind::BySize } else { TurnKind::Swapped };
            turns.push(Turn { kind, axes: f.lie().swapped(false), dims: [w, l, t] });
        }
        None => {
            let size = hi - lo;
            let layer = |k: usize| size[k] / f64::from(layers);
            let mut by_size = orient::order_by_size(size);
            // The one side as thick as the sheets sold is the thickness, the smallest or not.
            let mut sold = (0..3).filter(|&k| sheet(layer(k)));
            if let (Some(k), None) = (sold.next(), sold.next()) {
                let at = by_size.iter().position(|&x| x == k).unwrap_or(2);
                by_size[at..].rotate_left(1);
            }
            let mut add = |kind, order: [usize; 3]| {
                let dims = [size[order[0]], size[order[1]], layer(order[2])];
                let told = turns.iter().any(|t| t.dims.iter().zip(dims).all(|(a, b)| (a - b).abs() <= tolerance));
                if let (false, Some(axes)) = (told, orient::axes_in_order(lo, hi, order)) {
                    turns.push(Turn { kind, axes, dims });
                }
            };
            if thick || l < w - tolerance {
                add(TurnKind::BySize, by_size);
                // The length may be as wanted, the two others alone wrong.
                if thick && by_size[2] != 0 {
                    add(TurnKind::LengthKept, [0, 3 - by_size[2], by_size[2]]);
                }
            } else if l > w + tolerance && !matches!(kind, Some(MaterialSpec::Profile { .. })) {
                // A profile's length is its bar's.
                add(TurnKind::Swapped, [1, 0, 2]);
            }
        }
    }
    Orientation { suspect, cross_grain, turns }
}

/// How `part`, in `material`, is cut: what is added to it, the material's allowances and the
/// part's own where the material takes one, and the part's among them
/// (docs/ui/parts-list.md#allowances); its layers.
fn cut_of(doc: &Document, material: Option<Id>, part: &crate::Part) -> (Allowance3, Allowance3, u32) {
    let spec = material.and_then(|m| doc.material(m).ok()).map(|m| &m.spec);
    let Some(Spec::Material { kind, .. }) = spec else { return (Allowance3::default(), Allowance3::default(), 1) };
    let (its, own, takes) = (kind.allowances().to_array(), part.allowances.to_array(), kind.takes_allowance());
    let own = [0, 1, 2].map(|k| if takes[k] { own[k] } else { 0.0 });
    let layers = if kind.takes_layers() { part.layers } else { 1 };
    ([0, 1, 2].map(|k| its[k] + own[k]).into(), own.into(), layers)
}

/// Is `material` a sheet's? What is bent in it is one sheet; solid wood is cut out of its box.
fn in_sheet(doc: &Document, material: Option<Id>) -> bool {
    let spec = material.and_then(|m| doc.material(m).ok()).map(|m| &m.spec);
    matches!(spec, Some(Spec::Material { kind: MaterialSpec::Sheet { .. }, .. }))
}

/// The sheet `part` is cut from, then bent: what tells of it reads it laid flat.
pub fn cut_flat(doc: &Document, part: &crate::Part) -> Option<Bent> {
    part.shape().known_bent().filter(|b| b.flat.is_some() && in_sheet(doc, part.material))
}

/// Below it, two sizes of a part are equal (mm): its thickness larger than its width only past it.
const PRECISION: f64 = 1e-6;

/// What a group gathers (docs/decisions/0064-material-standards-and-parts-list-groups.md).
#[derive(Clone, Debug, PartialEq)]
pub enum GroupKind {
    /// Parts of one material at one standard dimension (none for a generic one), and how they
    /// fit it.
    Material { material: Id, name: String, dim: StdDim, fit: Fit },
    /// The components bought.
    Bought,
    /// The parts without material.
    None,
}

impl GroupKind {
    /// The group itself, whatever its parts are now.
    pub fn group(&self) -> PartsGroup {
        match *self {
            GroupKind::Material { material, dim, .. } => PartsGroup::Material { material, dim },
            GroupKind::Bought => PartsGroup::Bought,
            GroupKind::None => PartsGroup::Bare,
        }
    }
}

/// What a group's parts are cut from, as its columns and its band tell
/// (docs/decisions/0064-material-standards-and-parts-list-groups.md).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    Solid,
    Sheet,
    Profile,
    /// A generic material, or none: every dimension.
    Generic,
    Bought,
}

/// A group of rows, in the order shown.
#[derive(Clone, Debug, PartialEq)]
pub struct Group {
    pub kind: GroupKind,
    pub category: Category,
    pub rows: Vec<Row>,
    /// What it takes, its stock's measure, at the cutting dimensions (the parts and their
    /// allowances, as OpenCutList's cutting totals): a sheet's area, solid wood's volume (at its
    /// rough thickness), a profile's length (mm², mm³, mm); none for what is counted by the piece.
    pub total: Option<Total>,
    /// Its mass (kg) and cost (the document's currency), from its material's densities and
    /// prices at its standard: none without them.
    pub mass: Option<f64>,
    pub cost: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Total {
    Area(f64),
    Volume(f64),
    Length(f64),
}

impl Group {
    pub fn quantity(&self) -> usize {
        self.rows.iter().map(Row::quantity).sum()
    }

    /// Is one of its parts cut larger than it is, along its length or its width?
    pub fn cut_larger(&self) -> bool {
        self.rows.iter().any(|r| r.cut_larger().contains(&true))
    }
}

/// `rows` grouped by material and standard dimension, in the order their first rows come (the
/// parts list sorts them by name for its display, see [`dim_key`]). A dimension is
/// matched `tolerance` near (mm: the document's precision); a row whose size is not known yet
/// goes by its material alone.
pub fn groups(doc: &Document, rows: Vec<Row>, tolerance: f64) -> Vec<Group> {
    let mut out: Vec<Group> = Vec::new();
    for row in rows {
        let spec = row.material.and_then(|m| doc.material(m).ok()).map(|m| (m, &m.spec));
        let kind = match (row.article, spec) {
            (true, _) => GroupKind::Bought,
            (false, Some((m, Spec::Material { kind, .. }))) => {
                let (dim, fit) = row.dims.map_or((StdDim::None, Fit::Standard), |d| kind.standard(d, row.own_cut, tolerance));
                GroupKind::Material { material: row.material.unwrap_or(Id(0)), name: m.name.clone(), dim, fit }
            }
            _ => GroupKind::None,
        };
        // An off-standard dimension at the precision shown: 17.02 and 16.98 one group.
        let same = |a: &GroupKind| match (a, &kind) {
            (GroupKind::Material { material: m, dim: d, fit: f, .. }, GroupKind::Material { material: n, dim: e, fit: g, .. }) => {
                m == n && f == g && d.close(e, tolerance)
            }
            (a, b) => a == b,
        };
        let category = category_of(spec.map(|(_, s)| s), row.article);
        let share = share_of(spec.map(|(_, s)| s), &kind, &row, tolerance);
        match out.iter_mut().find(|g| same(&g.kind)) {
            Some(g) => {
                g.total = add(g.total, share.total);
                g.mass = sum(g.mass, share.mass);
                g.cost = sum(g.cost, share.cost);
                g.rows.push(row);
            }
            None => out.push(Group { kind, category, rows: vec![row], total: share.total, mass: share.mass, cost: share.cost }),
        }
    }
    for g in &mut out {
        for (k, r) in g.rows.iter_mut().enumerate() {
            r.number = k;
        }
    }
    out
}

/// Sorts the groups and their rows by the strategy `s`, then numbers the rows in that order
/// as `s.numbering` says (docs/decisions/0081-parts-list-sort-strategy.md): the materials' groups by its keys, then
/// the parts without material, then the components bought, last; equal on every key, as they
/// came.
/// Lengths compared as shown, rounded to `step` (mm, the document's last decimal): 18 and
/// 18.0004 are one thickness.
pub fn arrange(groups: &mut [Group], s: &PartsOptions, step: f64) {
    let shown = |x: f64| if step > 0.0 && x.is_finite() { (x / step).round() } else { x };
    let text = NameKey::new;
    let rank = |g: &Group| match &g.kind {
        GroupKind::Material { .. } => 0,
        GroupKind::None => 1,
        GroupKind::Bought => 2,
    };
    // A material's type in OpenCutList's order; a standard's width and thickness (a profile's
    // section both, a sheet's or solid wood's a thickness only).
    let kind = |g: &Group| match g.category {
        Category::Solid => 0,
        Category::Sheet => 1,
        Category::Profile => 2,
        Category::Generic => 3,
        Category::Bought => 4,
    };
    let std = |g: &Group| match &g.kind {
        GroupKind::Material { dim: StdDim::Section([w, t]), .. } => (*w, *t),
        GroupKind::Material { dim, .. } => (0.0, dim_key(*dim)[0]),
        _ => (0.0, 0.0),
    };
    let by_group = |a: &Group, b: &Group, k: GroupKey| match k {
        GroupKey::Type => kind(a).cmp(&kind(b)),
        GroupKey::Name => match (&a.kind, &b.kind) {
            (GroupKind::Material { name: x, .. }, GroupKind::Material { name: y, .. }) => text(x).cmp(&text(y)),
            _ => Ordering::Equal,
        },
        GroupKey::Width => shown(std(a).0).total_cmp(&shown(std(b).0)),
        GroupKey::Thickness => shown(std(a).1).total_cmp(&shown(std(b).1)),
    };
    groups.sort_by(|a, b| {
        s.groups.iter().fold(rank(a).cmp(&rank(b)), |o, k| {
            o.then_with(|| {
                let o = by_group(a, b, k.key);
                if k.ascending { o } else { o.reverse() }
            })
        })
    });
    let dim = |r: &Row, i: usize| r.dims.map_or(f64::NEG_INFINITY, |d| shown(d[i]));
    let by_part = |a: &Row, b: &Row, k: PartKey| match k {
        PartKey::Thickness => dim(a, 2).total_cmp(&dim(b, 2)),
        PartKey::Length => dim(a, 0).total_cmp(&dim(b, 0)),
        PartKey::Width => dim(a, 1).total_cmp(&dim(b, 1)),
        PartKey::Quantity => a.quantity().cmp(&b.quantity()),
        PartKey::Name => text(&a.name).cmp(&text(&b.name)),
    };
    let mut next = 0;
    for g in groups {
        g.rows.sort_by(|a, b| {
            s.parts.iter().fold(Ordering::Equal, |o, k| {
                o.then_with(|| {
                    let o = by_part(a, b, k.key);
                    if k.ascending { o } else { o.reverse() }
                })
            })
        });
        if !s.numbering.continuous {
            next = 0;
        }
        for r in &mut g.rows {
            (r.number, r.numbered) = (next, s.numbering.style);
            next += 1;
        }
    }
}

/// `rows`, the whole model's, grouped, sorted and numbered as the options `s` say: what every
/// number of the model's parts comes from (decision 0082).
pub fn whole(doc: &Document, rows: Vec<Row>, s: &PartsOptions) -> Vec<Group> {
    let tolerance = tolerance(&doc.settings().units);
    let mut out = groups(doc, rows, tolerance);
    arrange(&mut out, s, 2.0 * tolerance);
    out
}

/// `rows`, some of the model's, grouped and sorted likewise, each with its number in `all`
/// ([`whole`]).
pub fn part_of(doc: &Document, rows: Vec<Row>, s: &PartsOptions, all: &[Group]) -> Vec<Group> {
    let mut out = whole(doc, rows, s);
    keep_numbers(&mut out, all);
    out
}

/// The parts a view of `subject` shows, as the parts list groups them, their quantities those
/// shown, their numbers those in `all` ([`whole`]) (docs/ui/drawing.md#parts-lists). A part seen
/// by itself, in its own axes, has the quantity the model places, a row a hand.
pub fn shown(
    doc: &Document,
    subject: &Subject,
    s: &PartsOptions,
    all: &[Group],
    bounds: impl Fn(&Arc<Solid>) -> Option<(DVec3, DVec3)>,
) -> Vec<Group> {
    let mut rows = rows_of(doc, doc.listed_in(subject), bounds);
    if let (Subject::Component(c), [alone]) = (subject, &mut rows[..])
        && alone.component == *c
    {
        let paths = std::mem::take(&mut alone.paths);
        let mut placed: Vec<Row> = all.iter().flat_map(|g| &g.rows).filter(|r| r.component == *c).cloned().collect();
        for r in &mut placed {
            (r.elsewhere, r.paths) = (r.placed(), Vec::new());
        }
        match placed.first_mut() {
            Some(first) => (first.elsewhere, first.paths) = (first.elsewhere - paths.len(), paths),
            // Placed nowhere: itself.
            None => alone.paths = paths,
        }
        if !placed.is_empty() {
            rows = placed;
        }
    }
    part_of(doc, rows, s, all)
}

/// The groups of `groups` that are among `kept`: all of them when it is empty
/// (docs/ui/drawing.md#parts-lists).
pub fn kept<'a>(doc: &Document, groups: &'a [Group], kept: &[PartsGroup]) -> Vec<&'a Group> {
    let tolerance = tolerance(&doc.settings().units);
    let among = |g: &Group| kept.iter().any(|k| k.is(&g.kind.group(), tolerance));
    groups.iter().filter(|g| kept.is_empty() || among(g)).collect()
}

/// The occurrences any of `picks` gathers, as the model is now.
pub fn paths_in_groups(doc: &Document, picks: &[GroupPick]) -> Vec<EntityPath> {
    let tolerance = tolerance(&doc.settings().units);
    let mut rows = rows(doc, |s| s.known_bounds());
    rows.retain(|r| {
        picks.iter().any(|p| match p.group {
            PartsGroup::Material { material, .. } => r.material == Some(material),
            _ => true,
        })
    });
    let mut out = Vec::new();
    for g in groups(doc, rows, tolerance) {
        let group = g.kind.group();
        let of: Vec<&GroupPick> = picks.iter().filter(|p| p.group.is(&group, tolerance)).collect();
        let picked = |r: &Row| of.iter().any(|p| p.component.is_none_or(|c| c == r.component));
        out.extend(g.rows.into_iter().filter(picked).flat_map(|r| r.paths));
    }
    out
}

/// Gives the rows of `groups` (what a selection or a search leaves) their numbers in `whole`
/// (the whole model's groups): a part keeps its number whatever is left (decision 0082).
pub fn keep_numbers(groups: &mut [Group], whole: &[Group]) {
    let numbers: FastMap<RowKey, usize> = whole.iter().flat_map(|g| &g.rows).map(|r| (r.key(), r.number)).collect();
    for r in groups.iter_mut().flat_map(|g| &mut g.rows) {
        // A component seen by itself has no hand: the one the model places.
        let other = RowKey { mirrored: !r.mirrored, ..r.key() };
        r.number = numbers.get(&r.key()).or_else(|| numbers.get(&other)).copied().unwrap_or(r.number);
    }
}

/// A group's category, from its material's type.
fn category_of(spec: Option<&Spec>, article: bool) -> Category {
    match spec {
        _ if article => Category::Bought,
        Some(Spec::Material { kind: MaterialSpec::Solid { .. }, .. }) => Category::Solid,
        Some(Spec::Material { kind: MaterialSpec::Sheet { .. }, .. }) => Category::Sheet,
        Some(Spec::Material { kind: MaterialSpec::Profile { .. }, .. }) => Category::Profile,
        _ => Category::Generic,
    }
}

pub fn dim_key(d: StdDim) -> [f64; 2] {
    match d {
        StdDim::None => [0.0, 0.0],
        StdDim::Thickness(t) => [t, 0.0],
        StdDim::Section(s) => s,
    }
}

/// What a row adds to its group: its stock measure, mass and cost.
struct Share {
    total: Option<Total>,
    mass: Option<f64>,
    cost: Option<f64>,
}

/// The stock a part of `dims` (length, width, thickness) at the standard `std` is cut from: the
/// key its rates are given at, its dimensions (thickness, width, length; those known). A generic
/// material's: the part itself, at its default rates alone.
fn stock_of(material: &MaterialSpec, std: StdDim, [l, w, t]: [f64; 3]) -> (Std, [Option<f64>; 3]) {
    match (material, std) {
        (MaterialSpec::Sheet { formats, .. }, StdDim::Thickness(th)) => {
            let format = formats.first().copied();
            (Std::Thickness(th), [Some(th), format.map(|f| f[1]), format.map(|f| f[0])])
        }
        (MaterialSpec::Solid { .. }, StdDim::Thickness(rough)) => (Std::Thickness(rough), [Some(rough), None, None]),
        (MaterialSpec::Profile { lengths, .. }, StdDim::Section([sw, st])) => {
            (Std::Section([sw, st]), [Some(st), Some(sw), lengths.first().copied()])
        }
        _ => (Std::Thickness(t), [Some(t), Some(w), Some(l)]),
    }
}

/// What `part`, `volume` mm³ of its material, weighs (kg): as it is made, machined, where a
/// group's mass is its stock's ([`Group::mass`]); its coverings left out. `dims`: its length,
/// width, thickness. None without a material giving its density there.
pub fn mass_of(doc: &Document, part: &crate::Part, dims: [f64; 3], volume: f64) -> Option<f64> {
    let Spec::Material { kind, rates, .. } = &doc.material(part.material?).ok()?.spec else { return None };
    let tolerance = tolerance(&doc.settings().units);
    let (_, own_cut, layers) = cut_of(doc, part.material, part);
    let dims = [dims[0], dims[1], dims[2] / f64::from(layers)];
    let (std, _) = kind.standard(dims, own_cut, tolerance);
    let (key, stock) = stock_of(kind, std, dims);
    Some(rates.kg_per_mm3(key, None, tolerance, stock)? * volume)
}

/// A row's share of its group's totals, all its pieces' (docs/decisions/0064-material-standards-and-parts-list-groups.md):
/// the stock they take at their cutting dimensions ([`Row::cut_size`]) — a sheet's area at its thickness, solid wood's volume at its rough thickness, a
/// profile's length at its section, a generic part's own volume —, its mass and cost from the
/// material's densities and prices at the group's standard, the stock's dimensions bringing
/// each to a value per mm³ (a sheet's first format, a profile's first length, a generic part
/// its own box: a price per piece is a price per part).
fn share_of(spec: Option<&Spec>, kind: &GroupKind, row: &Row, tolerance: f64) -> Share {
    let none = Share { total: None, mass: None, cost: None };
    let (Some([l, w, t]), Some([cl, cw]), Some(Spec::Material { kind: material, rates, .. })) = (row.dims, row.cut_size(), spec) else {
        return none;
    };
    let n = row.quantity() as f64;
    let std = match kind {
        GroupKind::Material { dim, .. } => *dim,
        _ => StdDim::None,
    };
    // The stock's measure and the volume taken.
    let (total, volume) = match (material, std) {
        (MaterialSpec::Sheet { .. }, StdDim::Thickness(th)) => (Some(Total::Area(n * cl * cw)), n * cl * cw * th),
        (MaterialSpec::Solid { .. }, StdDim::Thickness(rough)) => (Some(Total::Volume(n * cl * cw * rough)), n * cl * cw * rough),
        (MaterialSpec::Profile { .. }, StdDim::Section([sw, st])) => (Some(Total::Length(n * cl)), n * cl * sw * st),
        // A generic material: the part itself.
        _ => (None, n * l * w * t),
    };
    let (key, stock) = stock_of(material, std, [l, w, t]);
    Share {
        total,
        mass: rates.kg_per_mm3(key, None, tolerance, stock).map(|k| k * volume),
        cost: rates.price_per_mm3(key, None, tolerance, stock).map(|p| p * volume),
    }
}

fn sum(a: Option<f64>, b: Option<f64>) -> Option<f64> {
    match (a, b) {
        (Some(x), Some(y)) => Some(x + y),
        (x, None) => x,
        (None, y) => y,
    }
}

fn add(a: Option<Total>, b: Option<Total>) -> Option<Total> {
    match (a, b) {
        (Some(Total::Area(x)), Some(Total::Area(y))) => Some(Total::Area(x + y)),
        (Some(Total::Volume(x)), Some(Total::Volume(y))) => Some(Total::Volume(x + y)),
        (Some(Total::Length(x)), Some(Total::Length(y))) => Some(Total::Length(x + y)),
        (a, None) => a,
        (None, b) => b,
        (a, _) => a,
    }
}

/// The document's precision, as a tolerance (mm): half its last decimal shown.
pub fn tolerance(units: &Units) -> f64 {
    0.5 * units.length.mm() / 10f64.powi(units.decimals.min(9) as i32)
}

/// The box of `module`'s parts in its axes, each part's box placed (its corners); none while
/// one's shape is not known yet. Empty: a point.
fn module_bounds(doc: &Document, module: Id, bounds: impl Fn(&Arc<Solid>) -> Option<(DVec3, DVec3)>) -> Option<(DVec3, DVec3)> {
    let (mut lo, mut hi) = (DVec3::INFINITY, DVec3::NEG_INFINITY);
    for pp in doc.parts_below(module) {
        let (a, b) = bounds(&pp.shape)?;
        let (a, b) = skraft_kernel::placed_bounds(&pp.transform, a, b);
        (lo, hi) = (lo.min(a), hi.max(b));
    }
    Some(if lo.x.is_finite() { (lo, hi) } else { (DVec3::ZERO, DVec3::ZERO) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sort_strategy_holds_each_key_once() {
        let s = PartsOptions {
            groups: vec![SortKey::new(GroupKey::Width, false), SortKey::new(GroupKey::Width, true)],
            parts: vec![SortKey::new(PartKey::Name, false)],
            numbering: Numbering::default(),
        }
        .complete();
        // The first of a key repeated kept, the keys lacking added ascending after the others.
        assert_eq!(s.groups[0], SortKey::new(GroupKey::Width, false));
        assert_eq!(
            s.groups.iter().map(|k| k.key).collect::<Vec<_>>(),
            [GroupKey::Width, GroupKey::Type, GroupKey::Name, GroupKey::Thickness]
        );
        assert_eq!(s.parts.len(), PartKey::ALL.len());
        assert!(s.parts[1..].iter().all(|k| k.ascending));
        assert_eq!(PartsOptions::default().complete(), PartsOptions::default());
    }
    use crate::{Allowance2, History, MaterialKind, Operation, Primitive, Scope, TypeSpec};

    fn part_row<'a>(rows: &'a [Row], name: &str) -> &'a Row {
        rows.iter().find(|r| r.name == name).unwrap_or_else(|| panic!("no row {name}: {rows:?}"))
    }

    #[test]
    fn one_row_per_part_and_material_its_occurrences_counted() {
        let mut h = History::new(Document::new());
        let root = h.document().root();
        let add = |h: &mut History, p: Primitive| {
            let applied = h
                .apply(Operation::AddPrimitive { context: root, primitive: p, placement: glam::DAffine3::IDENTITY, material: None })
                .unwrap();
            applied.created[0]
        };
        let a = add(&mut h, Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(18.0, 600.0, 400.0) });
        let _b = add(&mut h, Primitive::Box { origin: DVec3::new(0.0, 0.0, 500.0), size: DVec3::new(50.0, 50.0, 700.0) });
        h.apply(Operation::Duplicate { context: root, entities: vec![a], transform: glam::DAffine3::from_translation(DVec3::X * 100.0) })
            .unwrap();
        let doc = h.document();
        let rows = rows(doc, |s| s.vertex_bounds());
        assert_eq!(rows.len(), 2, "{rows:?}");
        let shelf = &rows[0];
        assert_eq!(shelf.quantity(), 2, "the copy shares its part");
        assert_eq!(shelf.dims, Some([18.0, 600.0, 400.0]), "along its axes");
        assert_eq!(rows[1].quantity(), 1);
        assert_eq!(rows[1].dims, Some([50.0, 50.0, 700.0]));
        let _ = part_row(&rows, &shelf.name);
    }

    #[test]
    fn a_part_weighs_its_own_volume_at_its_material_s_density() {
        use crate::document::{Density, MassUnit, Per, Rated, Rates};
        let mut h = History::new(Document::new());
        let root = h.document().root();
        let material = h
            .apply(Operation::AddMaterial { name: "Chêne".into(), color: [200, 170, 120], kind: Some(MaterialKind::Solid), spec: None })
            .unwrap()
            .material
            .unwrap();
        let primitive = Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(600.0, 400.0, 18.0) };
        h.apply(Operation::AddPrimitive { context: root, primitive, placement: glam::DAffine3::IDENTITY, material: Some(material) })
            .unwrap();
        let weigh = |h: &History| {
            let doc = h.document();
            let id = doc.parts_below(root)[0].part;
            mass_of(doc, doc.part(id).unwrap(), [600.0, 400.0, 18.0], 2_000_000.0)
        };
        assert_eq!(weigh(&h), None, "no density");
        let densities = Rated { default: Some(Density { value: 700.0, mass: MassUnit::Kg, per: Per::M3 }), by_std: Vec::new() };
        h.apply(Operation::SetMaterialRates { material, rates: Rates { densities, ..Default::default() } }).unwrap();
        // The volume given, machined: not its stock's.
        assert!(weigh(&h).is_some_and(|m| (m - 1.4).abs() < 1e-9), "{:?}", weigh(&h));
    }

    #[test]
    fn mirrored_occurrences_are_a_row_of_their_own_unless_symmetric() {
        let mut h = History::new(Document::new());
        let root = h.document().root();
        let primitive = Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(18.0, 600.0, 400.0) };
        let op = Operation::AddPrimitive { context: root, primitive, placement: glam::DAffine3::IDENTITY, material: None };
        let a = h.apply(op).unwrap().created[0];
        let side = h.document().module(root).unwrap().child(a).unwrap().component;
        let mirror = glam::DAffine3::from_translation(DVec3::X * 500.0) * glam::DAffine3::from_scale(DVec3::new(-1.0, 1.0, 1.0));
        let copies = |placements: Vec<glam::DAffine3>| Operation::Copies {
            context: root,
            entities: vec![a],
            moved: glam::DAffine3::IDENTITY,
            placements,
        };
        h.apply(copies(vec![mirror, glam::DAffine3::from_translation(DVec3::Y * 1000.0)])).unwrap();
        let hands = |h: &History| {
            rows(h.document(), |s| s.vertex_bounds()).iter().map(|r| (r.component, r.mirrored, r.quantity())).collect::<Vec<_>>()
        };
        assert_eq!(hands(&h), [(side, false, 2), (side, true, 1)], "the mirrored copy apart");
        // A module mirrored mirrors its parts; mirrored twice, they are not.
        let module = h.apply(Operation::Group { context: root, entities: vec![a], name: None }).unwrap().created[0];
        let flip = |h: &mut History| {
            let op = Operation::Transform { context: root, entities: vec![module], transform: mirror };
            h.apply(op).unwrap();
        };
        flip(&mut h);
        assert_eq!(hands(&h), [(side, true, 2), (side, false, 1)]);
        flip(&mut h);
        assert_eq!(hands(&h), [(side, false, 2), (side, true, 1)]);
        // Symmetric: one row.
        h.apply(Operation::SetSymmetric { component: side, symmetric: true }).unwrap();
        assert_eq!(hands(&h), [(side, false, 3)]);
    }

    /// A part of `size` along its axes in a sheet sold 18 thick, with a grain.
    fn board(size: [f64; 3]) -> (History, Id) {
        let mut h = History::new(Document::new());
        let sheet = MaterialSpec::Sheet { thicknesses: vec![18.0], formats: vec![], allowances: Allowance2::default(), directed: true };
        let spec = Some(TypeSpec::Material(sheet));
        let made = h.apply(Operation::AddMaterial { name: "CP".into(), color: [1, 2, 3], kind: None, spec });
        let material = made.unwrap().material;
        let root = h.document().root();
        let primitive = Primitive::Box { origin: DVec3::ZERO, size: size.into() };
        let op = Operation::AddPrimitive { context: root, primitive, placement: glam::DAffine3::IDENTITY, material };
        let o = h.apply(op).unwrap().created[0];
        let part = h.document().module(root).unwrap().child(o).unwrap().component;
        h.document().part(part).unwrap().shape().keep_bent(None);
        (h, part)
    }

    fn only_row(h: &History) -> Row {
        let rows = rows(h.document(), |s| s.vertex_bounds());
        h.document().components().filter_map(|c| c.as_part()).for_each(|p| p.shape().keep_bent(None));
        assert_eq!(rows.len(), 1);
        rows.into_iter().next().unwrap()
    }

    #[test]
    fn a_part_thicker_than_wide_is_offered_axes_by_its_sizes_then_its_length_kept() {
        let (mut h, part) = board([300.0, 18.0, 600.0]);
        let r = only_row(&h);
        assert!(r.suspect && !r.cross_grain);
        assert_eq!(r.turns.iter().map(|t| t.dims).collect::<Vec<_>>(), [[600.0, 300.0, 18.0], [300.0, 600.0, 18.0]]);
        // Each gives what it says.
        for t in &r.turns {
            h.apply(Operation::ChangeAxes { component: part, axes: glam::DAffine3::from_mat3(t.axes) }).unwrap();
            only_row(&h);
            let now = only_row(&h).dims.unwrap();
            assert!(now.iter().zip(t.dims).all(|(a, b)| (a - b).abs() < 1e-6), "{now:?}, said {:?}", t.dims);
            h.undo();
        }
        // Kept as it is, it is asked no more; turned, it is judged again.
        h.apply(Operation::SetAxesKept { part, kept: true }).unwrap();
        let r = only_row(&h);
        assert!(!r.suspect && r.turns.is_empty());
        h.apply(Operation::ChangeAxes { component: part, axes: glam::DAffine3::from_translation(DVec3::X) }).unwrap();
        assert!(h.document().part(part).unwrap().axes_kept, "its origin moved turns nothing");
        h.apply(Operation::ChangeAxes { component: part, axes: glam::DAffine3::from_rotation_x(std::f64::consts::PI) }).unwrap();
        only_row(&h);
        assert!(only_row(&h).suspect);
    }

    #[test]
    fn a_strip_narrower_than_its_sheet_is_thick_is_right() {
        assert!(!only_row(&board([600.0, 10.0, 18.0]).0).suspect);
        // Lying otherwise, its thickness is still its sheet's.
        let r = only_row(&board([10.0, 18.0, 600.0]).0);
        assert!(r.suspect);
        assert_eq!(r.turns[0].dims, [600.0, 10.0, 18.0]);
    }

    #[test]
    fn a_length_on_the_short_side_is_told_when_the_material_has_a_grain() {
        let (h, _) = board([300.0, 600.0, 18.0]);
        let r = only_row(&h);
        assert!(r.cross_grain && !r.suspect);
        assert_eq!(r.turns.iter().map(|t| t.dims).collect::<Vec<_>>(), [[600.0, 300.0, 18.0]]);
        // Well read, it can be put across its grain again.
        let r = only_row(&board([600.0, 300.0, 18.0]).0);
        assert!(!r.cross_grain && !r.suspect);
        assert_eq!(r.turns.iter().map(|t| (t.kind, t.dims)).collect::<Vec<_>>(), [(TurnKind::Swapped, [300.0, 600.0, 18.0])]);
        assert!(!only_row(&board([600.0, 600.0, 18.0]).0).cross_grain);
    }

    #[test]
    fn hidden_occurrences_are_left_out_with_what_they_hold() {
        let mut h = History::new(Document::new());
        let root = h.document().root();
        let add = |h: &mut History, at: DVec3| {
            let primitive = Primitive::Box { origin: at, size: DVec3::new(18.0, 600.0, 400.0) };
            let op = Operation::AddPrimitive { context: root, primitive, placement: glam::DAffine3::IDENTITY, material: None };
            h.apply(op).unwrap().created[0]
        };
        let a = add(&mut h, DVec3::ZERO);
        let b = add(&mut h, DVec3::X * 100.0);
        let shelf = h.document().module(root).unwrap().child(a).unwrap().component;
        let copy = h
            .apply(Operation::Duplicate {
                context: root,
                entities: vec![a],
                transform: glam::DAffine3::from_translation(DVec3::Y * 1000.0),
            })
            .unwrap()
            .created[0];
        let count = |h: &History| rows(h.document(), |s| s.vertex_bounds()).iter().map(|r| r.quantity()).sum::<usize>();
        assert_eq!(count(&h), 3);
        h.apply(Operation::SetHidden { context: root, entities: vec![copy], hidden: true }).unwrap();
        let rows_now = rows(h.document(), |s| s.vertex_bounds());
        assert_eq!(rows_now.iter().find(|r| r.component == shelf).unwrap().quantity(), 1, "the hidden copy left out");
        // A module hidden: its parts with it.
        let group = h.apply(Operation::Group { context: root, entities: vec![a, b], name: None }).unwrap().created[0];
        h.apply(Operation::SetHidden { context: root, entities: vec![group], hidden: true }).unwrap();
        assert_eq!(count(&h), 0, "{:?}", rows(h.document(), |s| s.vertex_bounds()));
        h.apply(Operation::ShowAll).unwrap();
        assert_eq!(count(&h), 3);
    }

    #[test]
    fn a_component_bought_is_one_row_an_existing_one_none() {
        let mut h = History::new(Document::new());
        let root = h.document().root();
        let add = |h: &mut History, at: DVec3, size: DVec3| {
            let primitive = Primitive::Box { origin: at, size };
            let op = Operation::AddPrimitive { context: root, primitive, placement: glam::DAffine3::IDENTITY, material: None };
            h.apply(op).unwrap().created[0]
        };
        let shelf = add(&mut h, DVec3::ZERO, DVec3::new(18.0, 600.0, 400.0));
        let rail = add(&mut h, DVec3::new(100.0, 0.0, 0.0), DVec3::new(10.0, 400.0, 40.0));
        let runner = add(&mut h, DVec3::new(110.0, 0.0, 0.0), DVec3::new(5.0, 350.0, 30.0));
        let wall = add(&mut h, DVec3::new(-100.0, 0.0, 0.0), DVec3::new(50.0, 2000.0, 2500.0));
        let slide = h.apply(Operation::Group { context: root, entities: vec![rail, runner], name: None }).unwrap().created[0];
        h.apply(Operation::Duplicate {
            context: root,
            entities: vec![slide],
            transform: glam::DAffine3::from_translation(DVec3::Z * 100.0),
        })
        .unwrap();
        let component = |h: &History, o: Id| h.document().module(root).unwrap().child(o).unwrap().component;
        let (slide_c, wall_c, shelf_c) = (component(&h, slide), component(&h, wall), component(&h, shelf));
        assert_eq!(rows(h.document(), |s| s.vertex_bounds()).len(), 4, "made: every part");
        h.apply(Operation::SetSource { component: slide_c, source: Source::Bought }).unwrap();
        h.apply(Operation::SetSource { component: wall_c, source: Source::Existing }).unwrap();
        let rows = rows(h.document(), |s| s.vertex_bounds());
        assert_eq!(rows.iter().map(|r| r.component).collect::<Vec<_>>(), [shelf_c, slide_c], "{rows:?}");
        let slide_row = &rows[1];
        assert!(slide_row.article && slide_row.material.is_none());
        assert_eq!(slide_row.quantity(), 2);
        assert_eq!(slide_row.dims, Some([15.0, 400.0, 40.0]), "its parts' box");
        // A part bought too: an article, out of its material's group.
        h.apply(Operation::SetSource { component: shelf_c, source: Source::Bought }).unwrap();
        let rows = super::rows(h.document(), |s| s.vertex_bounds());
        assert!(rows[0].article && rows[0].material.is_none(), "{rows:?}");
        let groups = groups(h.document(), rows, 0.1);
        assert!(groups.iter().all(|g| g.kind == GroupKind::Bought), "{groups:?}");
        let refused = h.apply(Operation::SetSource { component: root, source: Source::Bought });
        assert!(matches!(refused, Err(crate::Error::Invalid(crate::Refusal::RootSource))));
    }

    #[test]
    fn rows_grouped_by_material_and_standard() {
        let mut h = History::new(Document::new());
        let root = h.document().root();
        let add = |h: &mut History, at: f64, size: DVec3| {
            let primitive = Primitive::Box { origin: DVec3::new(at, 0.0, 0.0), size };
            let op = Operation::AddPrimitive { context: root, primitive, placement: glam::DAffine3::IDENTITY, material: None };
            h.apply(op).unwrap().created[0]
        };
        let shelf = add(&mut h, 0.0, DVec3::new(800.0, 300.0, 18.0));
        let side = add(&mut h, 1000.0, DVec3::new(700.0, 300.0, 17.98));
        let back = add(&mut h, 2000.0, DVec3::new(800.0, 700.0, 10.0));
        let post = add(&mut h, 3000.0, DVec3::new(900.0, 40.0, 45.0));
        let _loose = add(&mut h, 4000.0, DVec3::new(10.0, 10.0, 10.0));
        let birch = h
            .apply(Operation::AddMaterial {
                name: "CP Bouleau".into(),
                color: [1, 2, 3],
                kind: None,
                spec: Some(TypeSpec::Material(MaterialSpec::Sheet {
                    thicknesses: vec![15.0, 18.0],
                    formats: vec![],
                    allowances: Allowance2::default(),
                    directed: false,
                })),
            })
            .unwrap()
            .material
            .unwrap();
        let pine = h
            .apply(Operation::AddMaterial { name: "Tasseau".into(), color: [1, 2, 3], kind: Some(MaterialKind::Profile), spec: None })
            .unwrap()
            .material
            .unwrap();
        let paint = |h: &mut History, o: Id, m: Id| {
            let targets = vec![EntityPath::new(Vec::new(), o)];
            h.apply(Operation::PaintParts { targets, layer: crate::Family::Material, material: Some(m), scope: Scope::All }).unwrap();
        };
        for o in [shelf, side, back] {
            paint(&mut h, o, birch);
        }
        paint(&mut h, post, pine);
        let doc = h.document();
        let groups = groups(doc, rows(doc, |s| s.vertex_bounds()), 0.5);
        let shown: Vec<(GroupKind, usize, Option<Total>)> = groups.iter().map(|g| (g.kind.clone(), g.quantity(), g.total)).collect();
        let birch_at = |dim, fit| GroupKind::Material { material: birch, name: "CP Bouleau".into(), dim, fit };
        assert_eq!(
            shown,
            [
                (birch_at(StdDim::Thickness(18.0), Fit::Standard), 2, Some(Total::Area(800.0 * 300.0 + 700.0 * 300.0))),
                (birch_at(StdDim::Thickness(10.0), Fit::Off), 1, Some(Total::Area(800.0 * 700.0))),
                (
                    GroupKind::Material {
                        material: pine,
                        name: "Tasseau".into(),
                        dim: StdDim::Section([40.0, 45.0]),
                        fit: Fit::Undeclared
                    },
                    1,
                    Some(Total::Length(900.0))
                ),
                (GroupKind::None, 1, None),
            ],
            "in the order of their first rows; 17.98 within the precision of 18; 10 off; a profile without standards by its section"
        );
        assert!(groups[2].rows[0].suspect, "its thickness, 45, past its width, 40");
    }

    /// A part's own allowance adds to its material's, where the material takes one, and counts
    /// in what is cut, its rough thickness and its group's total (docs/ui/parts-list.md#allowances).
    #[test]
    fn a_part_s_own_allowance_adds_to_its_material_s() {
        let mut h = History::new(Document::new());
        let root = h.document().root();
        let primitive = Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(800.0, 300.0, 22.0) };
        let op = Operation::AddPrimitive { context: root, primitive, placement: glam::DAffine3::IDENTITY, material: None };
        let o = h.apply(op).unwrap().created[0];
        let part = h.document().module(root).unwrap().child(o).unwrap().component;
        let paint = |h: &mut History, kind: MaterialSpec| {
            let spec = Some(TypeSpec::Material(kind));
            let material = h.apply(Operation::AddMaterial { name: "M".into(), color: [1, 2, 3], kind: None, spec }).unwrap().material;
            h.apply(Operation::PaintPart { part, layer: crate::Family::Material, material }).unwrap();
        };
        let group = |h: &History| groups(h.document(), rows(h.document(), |s| s.vertex_bounds()), 0.5).remove(0);
        let own = Allowance3 { length: 30.0, width: 10.0, thickness: 6.0 };

        // Without material nothing is cut; the allowance is kept for when one is given.
        h.apply(Operation::SetAllowances { part, allowances: own }).unwrap();
        assert_eq!((group(&h).rows[0].cut, group(&h).cut_larger()), (Allowance3::default(), false));

        let its = Allowance3 { length: 50.0, width: 5.0, thickness: 5.0 };
        paint(&mut h, MaterialSpec::Solid { thicknesses: vec![27.0, 35.0], allowances: its, directed: true });
        let g = group(&h);
        assert_eq!((g.rows[0].cut.to_array(), g.rows[0].own_cut), ([80.0, 15.0, 11.0], own));
        assert_eq!(g.rows[0].cut_size(), Some([880.0, 315.0]));
        assert!(matches!(g.kind, GroupKind::Material { dim: StdDim::Thickness(35.0), .. }), "22 + 5 + 6: past 27");
        assert_eq!(g.total, Some(Total::Volume(880.0 * 315.0 * 35.0)));

        // A sheet is bought at its thickness; a profile, at its section.
        let sheet = MaterialSpec::Sheet { thicknesses: vec![22.0], formats: vec![], allowances: Allowance2::default(), directed: false };
        paint(&mut h, sheet);
        let g = group(&h);
        assert_eq!((g.rows[0].cut.to_array(), g.cut_larger()), ([30.0, 10.0, 0.0], true));
        assert!(matches!(g.kind, GroupKind::Material { dim: StdDim::Thickness(22.0), .. }));
        paint(&mut h, MaterialSpec::Profile { sections: vec![], lengths: vec![], allowance: 50.0 });
        assert_eq!(group(&h).rows[0].cut.to_array(), [80.0, 0.0, 0.0]);

        // Never negative; not a module's.
        let bad = Operation::SetAllowances { part, allowances: Allowance3 { width: -1.0, ..own } };
        assert!(matches!(h.apply(bad), Err(crate::Error::Invalid(crate::Refusal::BadAllowance))));
        assert!(h.apply(Operation::SetAllowances { part: root, allowances: own }).is_err());
        // A copy of its own keeps it.
        let place =
            Operation::PlaceOccurrence { context: root, component: part, transform: glam::DAffine3::from_translation(DVec3::Y * 900.0) };
        let occurrence = h.apply(place).unwrap().created[0];
        h.apply(Operation::MakeUnique { context: root, occurrence }).unwrap();
        let copy = h.document().module(root).unwrap().child(occurrence).unwrap().component;
        assert_ne!(copy, part);
        assert_eq!(h.document().part(copy).unwrap().allowances, own);
    }

    /// Glued up in layers, a part counts as many pieces, each its thickness shared out and its
    /// thickness allowance added (docs/ui/parts-list.md#layers).
    #[test]
    fn a_part_in_layers_is_as_many_pieces() {
        let mut h = History::new(Document::new());
        let root = h.document().root();
        let primitive = Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(800.0, 300.0, 36.0) };
        let op = Operation::AddPrimitive { context: root, primitive, placement: glam::DAffine3::IDENTITY, material: None };
        let o = h.apply(op).unwrap().created[0];
        let part = h.document().module(root).unwrap().child(o).unwrap().component;
        let place =
            Operation::PlaceOccurrence { context: root, component: part, transform: glam::DAffine3::from_translation(DVec3::Y * 900.0) };
        h.apply(place).unwrap();
        h.apply(Operation::SetLayers { part, layers: 2 }).unwrap();
        let group = |h: &History| groups(h.document(), rows(h.document(), |s| s.vertex_bounds()), 0.5).remove(0);
        assert_eq!((group(&h).quantity(), group(&h).rows[0].dims), (2, Some([800.0, 300.0, 36.0])), "nothing cut without material");

        let paint = |h: &mut History, kind: MaterialSpec| {
            let spec = Some(TypeSpec::Material(kind));
            let material = h.apply(Operation::AddMaterial { name: "M".into(), color: [1, 2, 3], kind: None, spec }).unwrap().material;
            h.apply(Operation::PaintPart { part, layer: crate::Family::Material, material }).unwrap();
        };
        let sheet = MaterialSpec::Sheet { thicknesses: vec![18.0], formats: vec![], allowances: Allowance2::default(), directed: false };
        paint(&mut h, sheet);
        let g = group(&h);
        let r = &g.rows[0];
        assert_eq!((r.dims, r.placed(), g.quantity()), (Some([800.0, 300.0, 18.0]), 2, 4));
        assert!(matches!(g.kind, GroupKind::Material { dim: StdDim::Thickness(18.0), fit: Fit::Standard, .. }));
        assert_eq!(g.total, Some(Total::Area(4.0 * 800.0 * 300.0)));
        // Two pieces for each occurrence, one after the other.
        assert_eq!([0, 1, 2, 3].map(|k| r.occurrence_of(k) == Some(&r.paths[k / 2])), [true; 4]);
        assert_eq!(r.occurrence_of(4), None);

        // The allowance is each layer's.
        let its = Allowance3 { thickness: 5.0, ..Default::default() };
        paint(&mut h, MaterialSpec::Solid { thicknesses: vec![27.0, 45.0], allowances: its, directed: true });
        assert!(matches!(group(&h).kind, GroupKind::Material { dim: StdDim::Thickness(27.0), .. }), "18 + 5, not 36 + 5");
        paint(&mut h, MaterialSpec::Profile { sections: vec![], lengths: vec![], allowance: 0.0 });
        assert_eq!(group(&h).quantity(), 2, "a profile is bought at its section");

        for layers in [0, crate::MAX_LAYERS + 1] {
            assert!(matches!(h.apply(Operation::SetLayers { part, layers }), Err(crate::Error::Invalid(crate::Refusal::BadLayers))));
        }
    }

    /// Bent in a sheet, a part counts as the sheet laid flat; in solid wood, as its box
    /// (docs/ui/parts-list.md#bent-parts).
    #[test]
    fn a_bent_sheet_is_listed_laid_flat() {
        let mut h = History::new(Document::new());
        let root = h.document().root();
        let primitive = Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(435.0, 81.0, 500.0) };
        let op = Operation::AddPrimitive { context: root, primitive, placement: glam::DAffine3::IDENTITY, material: None };
        let part = h.apply(op).unwrap().created[0];
        let mut paint = |kind: MaterialKind| {
            let op = Operation::AddMaterial { name: "M".into(), color: [1, 2, 3], kind: Some(kind), spec: None };
            let material = h.apply(op).unwrap().material;
            let targets = vec![EntityPath::new(Vec::new(), part)];
            h.apply(Operation::PaintParts { targets, layer: crate::Family::Material, material, scope: Scope::All }).unwrap();
            h.document().clone()
        };
        let (sheet, solid) = (paint(MaterialKind::Sheet), paint(MaterialKind::Solid));
        let row = |doc: &Document| rows(doc, |s| s.vertex_bounds()).remove(0);
        let stands = [435.0, 81.0, 500.0];
        assert_eq!((row(&sheet).dims, row(&sheet).pending), (Some(stands), true), "its display not come");
        assert!(!row(&solid).pending);
        let shape = sheet.parts_below(root)[0].shape.clone();
        // Standing on its edge: what runs along red is the developed size, shorter or not.
        shape.keep_bent(Some(Bent {
            thickness: 19.0,
            flat: Some(skraft_kernel::Flat { axis: DVec3::NEG_Z, normal: DVec3::Y, developed: 450.0, along: 500.0, turn: 1.0 }),
        }));
        let r = row(&sheet);
        assert_eq!(r.dims, Some([450.0, 500.0, 19.0]));
        assert_eq!((r.bent, r.suspect, r.pending), (Some(BentRow { stands, flat: true }), false, false));
        let mut laminated = History::new(sheet.clone());
        laminated.apply(Operation::SetLayers { part: r.component, layers: 2 }).unwrap();
        assert_eq!(row(laminated.document()).dims, Some([454.75, 500.0, 9.5]), "each as long as the outermost");
        let r = row(&solid);
        assert_eq!((r.dims, r.bent), (Some(stands), None), "cut out of its box");

        let laid = |axis| {
            Bent { thickness: 19.0, flat: Some(skraft_kernel::Flat { axis, normal: DVec3::Y, developed: 450.0, along: 500.0, turn: 1.0 }) }
                .size()
        };
        assert_eq!(laid(DVec3::X), Some([500.0, 450.0, 19.0]), "bent across its length");
        assert_eq!(laid(DVec3::Y), Some([450.0, 500.0, 19.0]), "bent along it");
        assert_eq!(laid(DVec3::Z), Some([450.0, 500.0, 19.0]), "on its edge: red alone decides");
        assert_eq!(Bent { thickness: 19.0, flat: None }.size(), None);
    }
}
