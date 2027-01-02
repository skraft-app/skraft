//! What a sheet says of the parts a view shows (docs/ui/drawing.md#parts-lists): the parts list
//! tied to a view.

use glam::DVec2;
use serde::{Deserialize, Serialize};

use crate::{Id, PaperAnchor, PartsGroup};

/// The default text height of a view's parts list (paper millimetres).
pub const TABLE_TEXT_MM: f64 = 3.0;

/// A parts list on a sheet: the parts `view` shows, numbered as the parts list numbers them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PartsTable {
    pub view: Id,
    /// Where the point [`by`](Self::by) of its box is: it stays there as the table grows.
    pub at: DVec2,
    #[serde(default = "top_left", skip_serializing_if = "is_top_left")]
    pub by: PaperAnchor,
    /// The columns left out.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub without: Vec<TableColumn>,
    /// A table per group of the parts list, titled with its material; else one table.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub by_group: bool,
    /// The groups it keeps of what its view shows ([`crate::cutlist::kept`]).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<PartsGroup>,
    /// Its text's height (paper millimetres); none: [`TABLE_TEXT_MM`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<f64>,
}

impl PartsTable {
    pub fn new(view: Id, at: DVec2) -> Self {
        PartsTable { view, at, by: PaperAnchor::TopLeft, without: Vec::new(), by_group: false, groups: Vec::new(), text: None }
    }

    /// It where it is, its box `lo`–`hi`, placed by the point `by` of it from now on.
    pub fn placed_by(&self, by: PaperAnchor, (lo, hi): (DVec2, DVec2)) -> Self {
        PartsTable { by, at: by.of_box(lo, hi), ..self.clone() }
    }

    /// The columns it shows, in their order: the material is its groups' titles' when it has
    /// some.
    pub fn columns(&self) -> impl Iterator<Item = TableColumn> + '_ {
        TableColumn::ALL.into_iter().filter(|c| !self.without.contains(c) && !(self.by_group && *c == TableColumn::Material))
    }

    pub fn text_mm(&self) -> f64 {
        self.text.unwrap_or(TABLE_TEXT_MM)
    }
}

fn top_left() -> PaperAnchor {
    PaperAnchor::TopLeft
}

fn is_top_left(by: &PaperAnchor) -> bool {
    *by == PaperAnchor::TopLeft
}

/// A column a view's parts list may show.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TableColumn {
    Number,
    Name,
    Quantity,
    Material,
    Length,
    Width,
    Thickness,
}

impl TableColumn {
    pub const ALL: [TableColumn; 7] = [
        TableColumn::Number,
        TableColumn::Name,
        TableColumn::Quantity,
        TableColumn::Material,
        TableColumn::Length,
        TableColumn::Width,
        TableColumn::Thickness,
    ];
}
