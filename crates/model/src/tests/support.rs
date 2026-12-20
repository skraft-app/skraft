//! Helpers the document's tests share.

use std::sync::Arc;

use glam::{DAffine3, DVec3};

use crate::*;

pub(super) fn cube(at: DVec3, size: f64) -> Primitive {
    Primitive::Box { origin: at, size: DVec3::splat(size) }
}

/// Adds a primitive at the root, returns its occurrence.
pub(super) fn add(h: &mut History, p: Primitive) -> Id {
    let root = h.document().root();
    h.apply(Operation::AddPrimitive { context: root, primitive: p, placement: DAffine3::IDENTITY, material: None }).unwrap().created[0]
}

pub(super) fn occ(doc: &Document, path: &EntityPath) -> ComponentOccurrence {
    doc.resolve(path).unwrap().clone()
}

/// The part's world bounds (its occurrence's transform applied to its shape's corners).
pub(super) fn world_bounds(doc: &Document, path: &EntityPath) -> (DVec3, DVec3) {
    let (_, part, t) = doc.resolve_part(path).unwrap();
    let (lo, hi) = part.shape().vertex_bounds().unwrap();
    let mut out = (DVec3::INFINITY, DVec3::NEG_INFINITY);
    for i in 0..8 {
        let c =
            DVec3::new(if i & 1 == 0 { lo.x } else { hi.x }, if i & 2 == 0 { lo.y } else { hi.y }, if i & 4 == 0 { lo.z } else { hi.z });
        let p = t.transform_point3(c);
        out = (out.0.min(p), out.1.max(p));
    }
    out
}

pub(super) fn close(a: DVec3, b: DVec3) -> bool {
    (a - b).length() < 1e-9
}

impl Part {
    /// The first positive body's solid: a part's blank before docs/model/bodies.md.
    pub(super) fn blank(&self) -> Arc<kernel::Solid> {
        self.solid_of(self.positives().next().unwrap()).clone()
    }

    /// The negative bodies: the machinings.
    pub(super) fn machinings(&self) -> Vec<&BodyOccurrence> {
        self.negatives().collect()
    }

    pub(super) fn machining(&self, id: Id) -> Option<&BodyOccurrence> {
        self.child(id).filter(|b| b.sign == Sign::Negative)
    }
}

impl Outcome {
    pub(super) fn machinings(&self) -> Vec<Id> {
        self.body_occurrences.clone()
    }
}

/// A file's JSON (`Document::to_json`) written with the names of revision 8, where a part's
/// bodies were its `defs`, its occurrences its `bodies` and an occurrence's body its `def`, a
/// module's children its `occurrences` (docs/io/file-format.md#revisions): what an older file
/// holds.
pub(super) fn as_revision_8(file: &mut serde_json::Value) {
    use serde_json::Value;
    fn to_def(occurrences: Option<&mut Value>) {
        for o in occurrences.and_then(Value::as_array_mut).into_iter().flatten().filter_map(Value::as_object_mut) {
            if let Some(body) = o.remove("body") {
                o.insert("def".to_owned(), body);
            }
        }
    }
    fn part(part: &mut Value) {
        let part = part.as_object_mut().unwrap();
        let (mut bodies, mut children) = (part.remove("bodies").unwrap(), part.remove("children").unwrap());
        for b in bodies.as_array_mut().unwrap() {
            to_def(b.get_mut("composition").and_then(|g| g.get_mut("children")));
        }
        to_def(Some(&mut children));
        part.insert("defs".to_owned(), bodies);
        part.insert("bodies".to_owned(), children);
    }
    let document = &mut file["document"];
    for c in document["components"].as_object_mut().unwrap().values_mut() {
        if let Some(p) = c.get_mut("kind").and_then(|k| k.get_mut("part")) {
            part(p);
        }
        if let Some(m) = c.get_mut("kind").and_then(|k| k.get_mut("module")).and_then(Value::as_object_mut) {
            let children = m.remove("children").unwrap();
            m.insert("occurrences".to_owned(), children);
        }
    }
    for g in document.get_mut("generators").and_then(Value::as_array_mut).into_iter().flatten() {
        part(&mut g["source"]);
        to_def(g.get_mut("outputs"));
    }
}
