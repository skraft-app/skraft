//! The face names of a part made given a part of its own (« Celle-ci », « Rendre unique »):
//! equal, its shape stays, its faces take the names its own key gives them
//! (docs/model/generators.md#recomputing).

use std::collections::HashMap;

use skraft_kernel::names::{FaceName, NodeOp};

use super::*;

/// How near a panel's points must lie to those of the one it shared the part of: the
/// paneling's tolerance, and the kernel's on either.
const NEAR: f64 = 0.02;

impl Document {
    /// The outputs of `g` given the copy of the part they shared since `was`
    /// ([`Document::made_unique`]), all the rest of them as it was: their generated body is that
    /// one's still. None when another change was made.
    pub(super) fn copied_outputs(&self, g: &Generator, was: &Generator, before: &Document) -> Option<Vec<usize>> {
        let solid = |d: &Document, o: &GeneratorOutput| d.part(o.part).ok().and_then(|p| p.body(o.body)).map(|b| b.solid.clone());
        let copied = |o: &GeneratorOutput, w: &GeneratorOutput| {
            (&o.key, o.body, o.frame) == (&w.key, w.body, w.frame)
                && solid(self, o).zip(solid(before, w)).is_some_and(|(a, b)| Arc::ptr_eq(&a, &b))
        };
        if g.kind != was.kind || g.outputs.len() != was.outputs.len() {
            return None;
        }
        let mut out = Vec::new();
        for (k, (o, w)) in g.outputs.iter().zip(&was.outputs).enumerate() {
            match o == w {
                true => {}
                false if copied(o, w) => out.push(k),
                false => return None,
            }
        }
        Some(out)
    }

    /// The part of the key `k` of `g`, a copy of the one it shared: the faces of its generated
    /// body, named as those of the first key sharing it, take the names its own key gives them,
    /// and with them what is over it — the edges a round took, a taper's faces. Nothing is
    /// computed again: what the operation did over it holds, its names not yet known to the
    /// operation's first pass. *Why* its own: the next change of the source makes it by its key,
    /// and an end cut by a slab is not named as the source's end the first slab has.
    pub(super) fn take_own_names(&mut self, g: &Generator, k: usize, solver: &mut dyn Solver) -> Result<()> {
        let o = &g.outputs[k];
        let names = slab_names(&g.source, solver.named_later(g.source.shape()));
        let (solid, faces, frame) = match (&g.kind, &o.key) {
            (GeneratorKind::Slice(s), OutputKey::Rank(rank)) => {
                let (lower, upper) = s.bounds(*rank);
                let (solid, faces) = solver.slab(g.source.shape(), &s.frame, lower, upper, Some(&names))?;
                (solid, faces, DAffine3::IDENTITY)
            }
            (GeneratorKind::Paneling(p), OutputKey::Face(face)) => {
                let (solid, faces, made) = solver.panel(g.source.shape(), &names, &p.task(face.clone(), Vec::new()))?;
                (solid, faces, made.frame)
            }
            _ => return Ok(()),
        };
        // Known once the kernel answered only.
        let Some(faces) = faces else { return Ok(()) };
        let p = self.part_mut(o.part)?;
        let Some(d) = p.body(o.body) else { return Ok(()) };
        let Some(was) = d.face_map().cloned() else { return Ok(()) };
        let Some(on) = d.solid.faces_on(&solid, &(frame.inverse() * o.frame), NEAR) else { return Ok(()) };
        let own: FaceMap = on.iter().map(|&f| faces.get(f).cloned().unwrap_or_default()).collect();
        let mut renamed: HashMap<FaceTag, FaceTag> = HashMap::new();
        for (from, to) in was.iter().zip(&own) {
            let Some(to) = to.first() else { continue };
            for t in from {
                renamed.entry(t.clone()).or_insert_with(|| to.clone());
            }
        }
        rename_body(p, o.body, own, &renamed);
        Ok(())
    }
}

/// The ways from `children` down to the occurrences of the body `def`, by their ids.
fn ways(defs: &[Body], children: &[BodyOccurrence], def: Id) -> Vec<Vec<u64>> {
    let mut out = Vec::new();
    for b in children {
        if b.body == def {
            out.push(vec![b.id.0]);
        } else if let Some(d) = defs.iter().find(|d| d.id == b.body) {
            out.extend(ways(defs, d.children(), def).into_iter().map(|w| [vec![b.id.0], w].concat()));
        }
    }
    out
}

/// The body `def` of `p`, its faces named `own`, and every name over it following (`renamed`,
/// its former names to its own).
fn rename_body(p: &mut Part, def: Id, own: FaceMap, renamed: &HashMap<FaceTag, FaceTag>) {
    let over: Vec<(usize, Vec<Vec<u64>>)> =
        (0..p.bodies.len()).map(|i| (i, ways(&p.bodies, p.bodies[i].children(), def))).filter(|(_, w)| !w.is_empty()).collect();
    for (i, ways) in over {
        let Some(c) = &mut p.bodies[i].composition else { continue };
        for way in &ways {
            c.faces.iter_mut().flatten().for_each(|t| rename(t, way, renamed));
            if let Some(op) = &mut c.op {
                op.tags_mut().into_iter().for_each(|t| rename(t, way, renamed));
            }
        }
        if let Some(NodeOp::Blend(b)) = &mut c.op {
            b.edges.iter_mut().for_each(|e| e.name.faces.sort());
        }
        // What it starts from next time is named as before.
        c.raw = Default::default();
    }
    for way in ways(&p.bodies, &p.children, def) {
        p.face_names.iter_mut().flatten().for_each(|t| rename(t, &way, renamed));
    }
    if let Some(d) = p.bodies.iter_mut().find(|d| d.id == def) {
        d.kept_faces = own;
    }
}

/// `t`, a name relative to what `way` leads down from to the body renamed: the body's own, or a
/// face a node on the way made, by the names it is made between.
fn rename(t: &mut FaceTag, way: &[u64], renamed: &HashMap<FaceTag, FaceTag>) {
    if let Some(own) = t.path.strip_prefix(way) {
        if let Some(to) = renamed.get(&FaceTag { path: own.to_vec(), face: t.face.clone() }) {
            *t = skraft_kernel::names::under(way, to);
        }
    } else if let Some(below) = way.strip_prefix(t.path.as_slice()) {
        match &mut t.face {
            FaceName::Made(between) => {
                between.iter_mut().for_each(|b| rename(b, below, renamed));
                between.sort();
            }
            FaceName::Corner(around) => {
                around.iter_mut().for_each(|b| rename(b, below, renamed));
                around.sort();
            }
            _ => {}
        }
    }
}
