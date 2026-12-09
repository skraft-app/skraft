# Generators: parts made from a source part, kept with their parameters

- Status: proposed (discussed on 2026-12-08 and 2026-12-09, questions / answers; nothing built)
- Design: [Data model](../model/data-model.md), [Bodies](../model/bodies.md), [Links](../model/bodies.md#links)
- Builds on [0055](0055-linked-bodies-through-imprints.md) (a part's body following another
  part), [0045](0045-intersection-a-third-sign.md) (the intersection sign) and
  [0042](0042-body-nodes-operators.md) (the tree as history)

## Context

Two tools of OpenCutList's « Remodeler des pièces » make **several parts from one shape**:

- **« Panneauter »** (paneling, `SmartReshapePanelingActionHandler`,
  `CommonPanelingComputeWorker`): a closed volume, its faces picked in an order (with a flat
  joint, the first of two neighbours runs to the other's plane), a thickness inward or outward,
  a joint per edge (flat or mitred), gives one part per face; panels that turn out congruent,
  mirrored too, share a definition; the volume is erased.
- **« Trancher »** (slice, `SmartReshapeSliceActionHandler`): parts cut by planes (from a
  reference face or three points, spread by ×n or /n), every slab kept as a part (« slice »)
  or one side only (« cut »); twins share their definitions.

Both are destructive in OCL: once done, the volume or the uncut part is gone. In Skraft they
should keep what they were made from and how, so that stretching a carcass's volume rebuilds
its panels with their joints, and moving a cutting plane rebuilds the slats. The architecture
should also hold other tools of the kind (extracting a body into a part, laminating, frames,
drawers) and the « portion of a body as a part » asked on 2026-12-08.

What the model has: a part's tree is single-output, its body definitions local to it
([Bodies](../model/bodies.md)); a linked body (0055) follows another part's solid, but is always
a machining and is read out of what makes a part (`Document::own_solid`), which spares cycles;
faces are named stably on profiled leaves (a side by its corner's id) and through booleans
(face maps).

## Decision

### The model

1. **A generator is an object of the module**, beside its links:

   ```
   Module    { occurrences, links, generators: Vec<Generator> }
   Generator { id, kind, source: occurrence path, outputs: Vec<Output> }
     kind = Slice    { planes (with ids), mode: slices | cut }
          | Paneling { faces (by name, in order), thickness, direction, joints by edge }
          | …        (later kinds)
   Output    { key, component, transform }
   ```

2. **Each output is an ordinary part**, whose root holds a positive **generated body**
   (`BodySource::Generated { generator, key }`), its solid the cache of what the generator
   computes for that key. Above it, the part keeps a tree of its own (machinings, rounds,
   imprints): the generated body is its past, the generator that body's.
3. **Outputs are keyed stably**: Paneling by the **name of the source's face** (a profile's side
   by its corner's id, a box's caps and sides; a free B-rep's faces by record index, fragile),
   Slice by the **slab between two planes' ids**, not by position.
4. **The generator names the faces it makes** (inner, outer, joint with face X), so a round or
   an imprint placed above survives a recomputation, as nodes name theirs.
5. **A part dependency graph**: the generated body is material, so `own_solid` reads it, and a
   source changed recomputes its generators' outputs, in dependency order, in the operation's
   job (one step of undo, as `follow_links`). **Generators chain**: an output may be the source
   of another (a panel sliced into slats); a cycle is refused.

### The source

6. **Any part may be a source**; once a generator consumes it, it leaves the parts list and
   the cutting diagrams. It stays a part, edited with every tool (Stretch, its profile, its
   bodies), its outputs following.
7. **Hidden** outside its module, as a hidden occurrence: a row in the navigator, nothing in
   the view; shown as a ghost when its module is open.

### Where outputs go

8. **One generator, one module**: Paneling makes a module (« Caisson »-like) holding the panels
   and the hidden volume; Slice replaces the part cut by a module of its name holding the slabs
   and the hidden source. The generator lives in that module; the module is moved as a whole,
   opened to edit the source.

### Changes of the source

9. **An output gone** (a face no longer there, a slab with no material) is an empty part,
   flagged as today ([Empty parts](../model/bodies.md#empty-parts)).
10. **A new key** (a face split in two, a new slab) is **told, not created**: « 2 nouveaux
    panneaux possibles » with a button creating them; nothing appears without a click.
11. **Twins** (congruent outputs, mirrored included, as OCL's « réutiliser la définition »)
    share a part; when a change of the source makes them differ, they **split** into parts of
    their own, as Stretch splits definitions, and are **never merged back** automatically.

### Editing

12. **Parameters are edited by reopening the tool**: a double-click on an output, or the
    module row's menu (« Modifier le panneautage »), opens the tool with its state (faces,
    joints, thickness, planes) and its preview, as a node's menu reopens Round; validating
    changes the generator.
13. **An output is not stretched**: Stretch is refused on it, its message pointing at the
    source or at **« Détacher »**, which makes its generated body a plain body, its link gone
    (OCL's one-shot result, for who wants it). Machinings and rounds on an output are allowed.

### What « Trancher » stores

14. **Planes, not references**: each plane is an id, a point and a normal in the source's
    axes. The face or the three points it was placed from only help to place it, as in OCL,
    and are not kept: a change of that face never moves the cut silently.
15. **A spreading is kept as its rule**, not as the planes it made: « ×n » (n planes a
    spacing d apart) keeps its spacing when the source grows longer; « /n » (n equal parts)
    is divided again over the source's extent, so a top stretched keeps equal slats. A slab's
    key is its rank in the rule, stable while n is.
16. **The « cut » mode is the slices mode with slabs dropped**: the generator keeps a list of
    dropped keys, which have no output. OCL keeps one side; this also drops any slabs, with no
    second mode in the model.

### Tools and order

17. Tools named as OCL's: **« Trancher »** and **« Panneauter »**, their interaction ported
    from OCL (states, picking, previews, keys).
18. Order: (1) the generator record and « Trancher » in slabs (each slab the source ∩ a
    slab: one intersection per output); (2) « Panneauter » with flat joints (a panel as a
    profiled body: a prism, its faces named); (3) mitres and twins; (4) « Extraire en pièce »
    (a generator of one output, the identity, or the source ∩ a region), then other kinds.

## Alternatives

- **A multi-output node in a part's tree** (Onshape's Part Studio): one history giving several
  parts. Rejected: a part is one root, one lump, its definitions local; a node has one result.
- **The OCL port as is, one-shot**: quickest for Slice, but the history would have to be
  added afterwards to every part already made. The record is cheap from the first tool;
  « Détacher » gives the one-shot result.
- **A linked body per output, with no shared generator** (the imprint's mechanism made
  positive): fits Slice (source ∩ slab), not Paneling, whose panels depend on one another
  (order, joints, thickness).
- **A body inside a part as the source**: would need body definitions at the document's
  level; a body is extracted into a part first.
- **A dedicated « volume » component kind** as Paneling's source: cleaner in the model, but a
  third kind everywhere (navigator, tools, file); any part does, leaving the parts list.
- **New outputs created at once**, **twins merged back**, **stretching an output reaching its
  source**: rejected for doing things away from what the user acts on.

## Consequences

- File format: `generators` in modules and `BodySource::Generated` are additions (v1, [0010](0010-file-format-v1-until-release.md)).
- `own_solid` and the links' cycle rule change: a generated body is material.
- Each change of a source recomputes all its outputs (N intersections for Slice; Paneling's
  geometry, then each output's own tree from its base): to measure with a bench.
- Decided at their step, with what the previous one teaches:
  - **Paneling's mitred panel** (step 3): a prism cut by half-spaces, which keeps named faces,
    is favoured, not yet measured against a free shape named by the generator; it depends on
    what SolidCore builds cleanly and how the names go through (step 2 tells).
  - **A free B-rep source for Paneling** (step 2): accepted by default, with a warning in its
    entity info that its panels are keyed by face index, fragile when the source changes.
    « Trancher » does not depend on it: its keys come from its planes.
