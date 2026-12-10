# Generators: parts made from a source, kept with their parameters

- Status: accepted (2026-12-09; built: the frame and « Trancher », steps 1 and 2 of point 25;
  discussed on 2026-12-08 and 2026-12-09, questions / answers)
- Design: [Generators](../model/generators.md), [Slice](../tools/slice.md), [Trim](../tools/trim.md), [Data model](../model/data-model.md), [Bodies](../model/bodies.md), [Links](../model/bodies.md#links)
- Builds on [0055](0055-linked-bodies-through-imprints.md) (a part's body following another
  part), [0045](0045-intersection-a-third-sign.md) (the intersection sign) and
  [0042](0042-body-nodes-operators.md) (the tree as history)
- Revised on 2026-12-10: OCL's « cut » mode is a tool of its own, « Rogner », beside
  « Trancher », over a cut plane they share ([Trim](../tools/trim.md)); the model is unchanged
  (point 23 holds: a trim is a slice with a slab dropped).
- Revised on 2026-12-09, after « Trancher » was tried: the source is no longer a hidden part
  but the generator's own bodies (the hidden part had to be kept out of the parts list, from
  being shown again, purged, copied with its module); a generator is edited open, as a node,
  its changes applied when it is left; the module is named after the generator's kind. The
  earlier choices are under « Alternatives ».
- Revised on 2026-12-10: a generator lies in the document, carried by the parts it made
  together, no longer in the module its gesture made — ungrouping that module lost it, and a
  module made unique copied it with its parts.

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

Everything below is the generators' — any kind of them —, not one tool's: a kind brings only
its parameters, the keys of the parts it makes, how it computes one, its tool, its texts.

### The model

1. **A generator owns its source**: the content of a part — its body definitions and its
   bodies, the whole tree with its machinings and nodes —, not a part of the model. It lies in
   the document, **carried by the parts it made together**: no module holds it, it lives while
   one of them does, and goes with the last:

   ```
   Document  { components, …, generators: Vec<Generator> }
   Generator { id, kind, source: the content of a part, outputs: Vec<Output> }
     kind = Slice    { frame, cuts, dropped }
          | Paneling { faces (by name, in order), thickness, direction, joints by edge }
          | …        (later kinds)
   Output    { key, part, def }
   ```

2. **Each output is an ordinary part**, whose root holds a positive **generated body**
   (`BodySource::Generated`), its solid the cache of what the generator computes for its key.
   Above it, the part keeps a tree of its own (machinings, rounds, imprints): the generated body
   is its past, the generator that body's.
3. **Outputs are keyed stably**: Paneling by the **name of the source's face** (a profile's side
   by its corner's id, a box's caps and sides; a free B-rep's faces by record index, fragile),
   Slice by the **rank of its slab** in its cuts, not by position.
4. **The generator names the faces it makes**: those it keeps of the source by their names
   there, those it makes by what they are (Slice's lower and upper cuts; Paneling's inner,
   outer, joint with face X), so a round, a chamfer, a draft or an imprint placed above
   survives a recomputation, as nodes name theirs.
5. **A part dependency graph**: the generated body is material, so `own_solid` reads it, and a
   generator changed, or its source, recomputes its outputs, in dependency order, in the
   operation's job (one step of undo, as `follow_links`). **Generators chain**: an output may be
   the source of another (a panel sliced into slats); a cycle is refused.
6. **Two operations for every kind**: `Generate { targets: (path, kind), scope }` makes a
   generator on each part a path leads to; `SetGenerator { generator, kind }` changes one, of
   its own kind: an output whose key stays keeps its part (its machinings, its rounds, its
   name), a new key makes a part placed beside the first part made, wherever it is placed
   (OpenCutList lays its pieces beside the part), a key gone takes its part out.

### The source

7. **A generator is made from a real part, which it consumes**: any part drawn or imported, its
   tree as it is. Its content becomes the generator's source; the part leaves the model, its
   occurrence replaced (below). Its material, finish and properties go to the parts made. Being
   no part, the source is in no parts list, cutting diagram or export, has no occurrence to
   hide, show, erase or purge: it lives and goes with its generator.
8. **The source is edited open**, as a composition is: « Éditer la source », every tool of bodies
   working there (drawing a machining, stretching, its profile, rounds); the parts made follow.

### Where outputs go

9. **A module named after the generator's kind**, automatic and numbered (« Tranchage#1 »,
   « Panneautage#1 »), takes the place of the part consumed — that occurrence ([`Scope::This`])
   or all of them ([`Scope::All`]) —, holding the parts made. It is a plain module: moved as a
   whole, entered by a double-click, ungrouped or made unique without touching the generator,
   which its parts carry.
10. **The parts made are numbered after the source**, its name's base then `#n` with no space
    (« Plateau#1 », « Plateau#2 »), automatic when the source's name is. Their generated body
    takes the source's name when the user gave it (« Plateau »: its tip, « Tranche de
    « Plateau » », and its menu, « Éditer la source Plateau », say it), else « Source#1 »,
    automatically (its nature's): an automatic name (« Pièce#3 ») tells nothing, and would read
    as one more of the numbered parts made. Renamed as any body. Nor do the tip and the menu say
    an automatic name — the part consumed's, gone from the model —: « Tranche : elle suit sa
    source… », « Éditer la source ».

### In the navigator

11. **The generator is the past of the parts it made**, so it stands at the bottom of each one's
    tree: the row of a part's generated body is its generator — its kind's tool's icon, the
    source's name —, unfolded to the source's tree (its bodies, machinings, nodes), as a linked
    body leads to its source part and a shared composition shows its children in each copy. A
    double-click on it opens the generator's menu; a click on one of the source's bodies opens
    the source with it selected. No row of its own beside the parts it made: deeper in the tree
    is earlier in the history.

### Editing

12. **What a generator made is the generated body, not the part**: a double-click on a part made
    opens it as any part (its module entered as any module); in it, its generated body —
    drawn with its edges dashed, not edited itself — opens on a double-click a menu, as a body
    node's: « Modifier le tranchage » (its kind's words: the generator opened, the part left) and
    « Éditer la source <its name> » (the source opened, as a composition is).
13. **The generator is edited open, as a node is**: a state of the editor, not of a tool. Only
    its kind's tool works in it (another tool leaves it); its source shown, the parts it made
    hidden, the rest of the model faded, the grey box around the source; picked and inferred on
    as drawn. The tool reads it at each input: an option changed keeps it open.
14. **It opens at the tool's last step**, what it makes shown (« Trancher »: its planes): the
    steps bar without the pick step; Esc steps back (the plane, then the reference), then leaves.
15. **Changes are pending until it is left**: a click off the grey box, or Enter, applies them
    in one step and leaves it; Esc leaving it, or another tool, gives them up. What the tool
    previews is what is pending (the part kept by a cut computed by the kernel, then taken by
    the operation as it is).

### The parts made

16. **Their generated body follows**: drawn as a linked body is, its edges dashed; never moved,
    stretched, its sign changed, deleted, taken out of its part. The modifiers — rounds,
    chamfers, drafts — take it as any body, on the names its generator gives its faces.
    **« Détacher »** makes it a plain body, its link gone (OCL's one-shot result).
17. **Stretched, they stretch their source**: a stretch reaching parts made reaches the source's
    bodies instead, the parts following, never stretched themselves.

### Changes of the source

18. **An output gone** (a face no longer there, a slab with no material) is an empty part,
    flagged as today ([Empty parts](../model/bodies.md#empty-parts)).
19. **A new key** (a face split in two, a new slab) is **told, not created**: « 2 nouveaux
    panneaux possibles » with a button creating them; nothing appears without a click.
20. **Twins** (congruent outputs, mirrored included, as OCL's « réutiliser la définition »)
    share a part; when a change of the source makes them differ, they **split** into parts of
    their own, as Stretch splits definitions, and are **never merged back** automatically.

### What « Trancher » stores

21. **Planes, not references**: each plane is a distance along the normal of a frame in the
    source's axes. The face or the three points it was placed from only help to place it, as in
    OCL, and are not kept: a change of that face never moves the cut silently.
22. **A spreading is kept as its rule**, not as the planes it made, over one part: each cut a
    share of the source's extent plus an offset (« /n » divided again over the extent, the
    spacings typed pinned at an end), so a top stretched keeps equal slats; over several parts
    at once, the planes where they are. A slab's key is its rank, stable while their number is.
23. **The « cut » mode is the slices mode with slabs dropped**: the generator keeps a list of
    dropped keys, which have no output. OCL keeps one side; this also drops any slabs, with no
    second mode in the model.

### Tools and order

24. Tools named as OCL's: **« Trancher »** and **« Panneauter »**, their interaction ported
    from OCL (states, picking, previews, keys); OCL's « cut » mode of « Trancher » made
    **« Rogner »** (revised 2026-12-10: two results of different kinds, two tools).
25. Order: (1) the generator record and « Trancher »; (2) the source owned by the generator,
    the navigator, the names of the faces made, the modifiers on parts made, the stretch reaching
    the source; (3) « Panneauter » with flat joints (a panel as a profiled body: a prism, its
    faces named); (4) mitres and twins; (5) « Extraire en pièce » (a generator of one output),
    then other kinds.

### What the frame must carry next

Not built, nor shaped in the model before it is (the format may change before 0.1.0): what the
frame above has to take without being undone, so later tools are kinds of generators, not
another system.

26. **Two sorts of source.** *Owned*, the content of the part consumed (« Trancher »,
    « Panneauter »). *Parts kept*: live parts the generator rests on, by their occurrence
    paths, held by the lowest module holding them as links are (0055) — OpenCutList's
    SmartBuild « Séparateur », « Façade », « Fond », which work in a **cavity** computed from a
    group of parts (their envelope less them, a kernel task, picked among those found, its
    opening told), and SmartJoin's joints, which rest on **two parts in contact** and their
    contact. In the navigator, a generator resting on parts leads to them, as a linked body
    does, rather than unfolding a tree of its own. Its parts made are placed in the module and
    follow the parts they rest on, never counted in what they rest on (a divider is not of its
    own cavity; a second divider may rest on the first: generators chained).
27. **Two sorts of output.** *A part made*, with its generated body (above). *An occurrence
    placed* of an existing component — a connector, a hinge, a bought part of the library —,
    the generator deciding only where its copies go (spread along a joint: one at the cursor,
    or every one between offsets and spacings), keyed by rank (a joint grown longer asking one
    more: a new key, told).
28. **Machinings in the parts it rests on go through imprints** (0055): a joint places its
    hardware, then links it into the two parts, whose linked bodies follow it, with their
    clearance and « Rompre le lien »; the generator digs nothing itself.
29. Hard points for then: naming a cavity stably (by the faces of the parts around it, as a
    round's edges are named by their faces), and a contact between two parts.

## Alternatives

- **A multi-output node in a part's tree** (Onshape's Part Studio): one history giving several
  parts. Rejected: a part is one root, one lump, its definitions local; a node has one result.
- **The OCL port as is, one-shot**: quickest for Slice, but the history would have to be
  added afterwards to every part already made. The record is cheap from the first tool;
  « Détacher » gives the one-shot result.
- **A linked body per output, with no shared generator** (the imprint's mechanism made
  positive): fits Slice (source ∩ slab), not Paneling, whose panels depend on one another
  (order, joints, thickness).
- **The source as a hidden part** in the module (built first): a part that had to be kept out
  of the parts list and the cutting diagrams, from being shown again, erased or purged under its
  generator, its generator copied with each module made unique, its occurrence unhidden while
  edited. Owned by the generator, none of it arises.
- **The generator stored on its source part**: one generator whatever copies of its module,
  but still a part to keep out of everything; owning the source does it better.
- **The generator in the module its gesture made** (built first): the module, a plain one,
  could be ungrouped — the generator then hung on a module placed nowhere, lost at the first
  purge, its parts frozen without a word — and made unique, its generator and parts copied.
  The parts are what the user keeps; the generator goes with them.
- **The generator as a row of its own**, first in its module, beside the parts it made: easy to
  find, but the ancestor of those parts shown as their sibling, against the tree's rule that
  deeper is earlier.
- **The source drawn inside the generator** (Paneling's volume never a part, as OCL's
  construction lines): would need the drawing tools to draw elsewhere than in a part; a part
  consumed does it.
- **Each change applied at once in the generator open** (built first): a kernel job at each
  value typed, the manipulation held up; pending until left instead.
- **The menu on the part made** (« Modifier », « Éditer <the part> », « Éditer la source »): the
  part may hold what is its own (machinings, rounds); what the generator made is its body.
- **The menu on the module too**, **the module named after the part**, **the source renamed
  « X (source) »**: dropped for the plain module, named after its kind.
- **Another system for the cavities and the joints**: their sources are parts kept, their
  outputs placed or dug, but keys, the dependency graph, the generator open, pending changes,
  the menu, « Détacher » and the names of faces are the same; one frame with two sorts of
  source and of output.
- **A dedicated « volume » component kind** as Paneling's source: a third kind everywhere; the
  source owned by its generator is no component at all.
- **New outputs created at once**, **twins merged back**: rejected for doing things away from
  what the user acts on.

## Consequences

- File format: the document's `generators` and `BodySource::Generated` are additions (v1, [0010](0010-file-format-v1-until-release.md)).
- `own_solid` and the links' cycle rule change: a generated body is material.
- Each change of a source recomputes all its outputs (N intersections for Slice; Paneling's
  geometry, then each output's own tree from its base): to measure with a bench.
- An operation on bodies reaches the source through the path of a generator, as it reaches a
  composition today (the composition put in the part's place, the operation applied, its result
  given back).
- Open: what becomes of the links imprinting the part consumed, or imprinted in it (broken, or
  carried to its parts made); whether the parts made keep following the source's material once
  made.
- Decided at their step, with what the previous one teaches:
  - **Paneling's mitred panel**: a prism cut by half-spaces, which keeps named faces, is
    favoured, not yet measured against a free shape named by the generator.
  - **A free B-rep source for Paneling**: accepted by default, with a warning in its entity info
    that its panels are keyed by face index, fragile when the source changes. « Trancher » does
    not depend on it: its keys come from its cuts.
