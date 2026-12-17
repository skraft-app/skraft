//! What the resource boxes share (docs/decisions/0069-resource-editors-in-modal-boxes.md): the
//! draft of the document they edit, its operations applied in one step by « Valider », and
//! their answer.

use skraft_model::{Document, Operation, Prepared};

use crate::kit::widgets::{Confirm, ModalShown};

/// The document as a box has changed it, and the operations that did.
pub struct DraftOps {
    document: Document,
    ops: Vec<Operation>,
}

impl DraftOps {
    /// A draft of `document` changed by `ops` already (a new item added).
    pub fn new(document: Document, ops: Vec<Operation>) -> DraftOps {
        DraftOps { document, ops }
    }

    /// The document as the box has changed it.
    pub fn document(&self) -> &Document {
        &self.document
    }

    /// Applies `op` to the draft and keeps it, unless refused: whether it was. Changes in a row
    /// to the same values are one: when `same(last, op)`, `op` replaces the last.
    pub fn apply(&mut self, op: Operation, same: impl Fn(&Operation, &Operation) -> bool) -> bool {
        // The boxes' operations need no kernel.
        let Ok(Prepared::Done(applied)) = self.document.prepare(&op) else { return false };
        self.document = applied.document;
        if self.ops.last().is_some_and(|last| same(last, &op)) {
            self.ops.pop();
        }
        self.ops.push(op);
        true
    }

    /// What validating applies to the document, in one step: none when nothing was done.
    pub fn operation(&mut self) -> Option<Operation> {
        match self.ops.len() {
            0 => None,
            1 => self.ops.pop(),
            _ => Some(Operation::Batch(std::mem::take(&mut self.ops))),
        }
    }
}

/// What the user did in a box this frame.
pub enum Answer {
    Open,
    Cancel,
    /// Apply what was done.
    Validate,
}

impl Answer {
    /// The box's answer: its buttons' (`clicked`), else Enter validating it unless its values
    /// are `bad`, Esc cancelling it.
    pub fn of(clicked: Option<Confirm>, modal: &ModalShown, bad: bool) -> Answer {
        match clicked {
            Some(Confirm::Ok) => Answer::Validate,
            Some(Confirm::Cancel) => Answer::Cancel,
            None if !bad && modal.entered() => Answer::Validate,
            None if modal.cancelled() => Answer::Cancel,
            None => Answer::Open,
        }
    }
}

#[cfg(test)]
mod tests {
    use skraft_model::{Document, Material, Operation};

    use super::DraftOps;

    /// Changes in a row of one kind are one; none is nothing, several a batch.
    #[test]
    fn the_draft_merges_a_change_with_the_one_before() {
        let add = |name: &str| Operation::AddMaterial { name: name.into(), color: Material::NEW_COLOR, kind: None, spec: None };
        let mut d = DraftOps::new(Document::new(), Vec::new());
        assert!(d.operation().is_none(), "nothing done");
        let same = |a: &Operation, b: &Operation| std::mem::discriminant(a) == std::mem::discriminant(b);
        assert!(d.apply(add("A"), same));
        assert!(d.apply(add("B"), same));
        assert!(matches!(d.operation(), Some(Operation::AddMaterial { .. })), "one addition");
        assert!(d.apply(add("C"), |_, _| false));
        assert!(d.apply(add("D"), |_, _| false));
        assert!(matches!(d.operation(), Some(Operation::Batch(ops)) if ops.len() == 2));
    }
}
