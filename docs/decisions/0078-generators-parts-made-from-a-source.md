# Generators: parts made from a source, kept with their parameters

- Status: accepted (2026-12-09; built: the frame, « Trancher » and « Panneauter », steps 1 to 3
  of point 25, equal slabs sharing a part (points 39, 40); discussed on 2026-12-08, 2026-12-09
  and 2026-12-10, questions / answers)
- Design: [Generators](../model/generators.md), [Slice](../tools/slice.md), [Trim](../tools/trim.md), [Paneling](../tools/paneling.md), [Data model](../model/data-model.md), [Bodies](../model/bodies.md), [Links](../model/bodies.md#links)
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
- Revised on 2026-12-10, before « Panneauter » (questions / answers): the panels computed by
  OpenCutList's algorithm ported, not by booleans nor as profiled prisms; planar faces only;
  equal panels sharing a part from the first step; holes left out as OCL's; the whole of OCL's
  tool at once (points 3, 20, 24, 25, 30–35).
- Amended on 2026-12-10 by [0079](0079-paneling-exact-curved-edges.md): a panel's edges along a
  circular arc are exact, offset as their neighbours (point 33 holds for other curves).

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
          | Paneling { faces (by name, in order), thickness, direction, joint, joints by edge }
          | …        (later kinds)
   Output    { key, part, def, frame }
   ```

2. **Each output is an ordinary part**, whose root holds a positive **generated body**
   (`BodySource::Generated`), its solid the cache of what the generator computes for its key.
   Above it, the part keeps a tree of its own (machinings, rounds, imprints): the generated body
   is its past, the generator that body's.
3. **Outputs are keyed stably**: Paneling by the **name of the source's face** — a face tag,
   the source's body and its face's name there (a profile's side by its corner's id, its caps;
   a free B-rep's faces by record index, fragile) —, Slice by the **rank of its slab** in its
   cuts, not by position. A key is the kind's own (`OutputKey::Rank | Face`), not a number.
   An output's `frame` is where the part's axes lie in the source's: Slice's the identity,
   Paneling's the panel's (point 31).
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
   working there (drawing a machining, stretching, its profile, rounds); the parts made follow,
   hidden in that module while it is open (they fill its volume).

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
    *Since 2026-12-11*: the generated body is named after what its generator makes
    (« Tranche », « Fragment », « Panneau »), whatever the source's name, and the menu says
    « Éditer la pièce source » ([Generators](../model/generators.md#the-parts-made)).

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
20. **Equal outputs** (congruent, mirrored included, as OCL's « Réutiliser les pièces » and
    « Pose en miroir ») **share a part**: several keys, one part and one generated body
    definition, each key its own `frame` (a mirrored one turning the hand of its occurrences);
    the first key in order computes the solid. When a change of the source makes them differ,
    they **split** into parts of their own, as Stretch splits definitions, and are **never
    merged back** automatically. Not to be mistaken for [twins](../model/twins.md), occurrences
    of one part changed alike, which share one generator.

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
    the source; (3) « Panneauter », the whole of OCL's tool at once: joints flat and mitred, by
    edge, inward and outward, equal panels sharing a part; (4) « Extraire en pièce » (a
    generator of one output), then other kinds.

### What « Panneauter » stores and computes

30. **OpenCutList's algorithm, ported** (`CommonPanelingComputeWorker`): each panel lies between
    its face's plane and that plane offset by the thickness, inward or outward, bounded by one
    plane per edge of its face — the bisector for a mitre; for a flat joint, the neighbour's
    plane offset by the thickness when the neighbour comes earlier in the order (this panel
    butts against it), else the neighbour's plane (it runs through); faces meeting at a vertex
    only bounding it too; reflex corners and joints that disagree settled as OCL's « corner
    yields ». Its sections give a **polyhedron**, made an exact B-rep by the kernel
    (`Solid::from_polyhedron`), as a kernel task. The same panels as OCL's, concave sources
    included.
31. **A panel's axes are OCL's**: blue on the face's outward normal, red along its longest outer
    edge, the origin at its face's centroid; the solid computed in them, the part placed by the
    output's `frame`. Its thickness reads on blue in the parts list.
32. **Its faces are named** by what they are: the face it lines (`Inner` or `Outer`, by the
    side of the source it lies on), the face across, and each edge face by the source's face
    across that edge (`Edge(tag)`), so a round or an imprint above holds while the source
    changes.
33. **Planar faces only**: a dot on each planar face of the source, a panel on those picked; a
    curved face takes no panel, cut in facets as OCL's mesh has them, each bounding its planar
    neighbour square through their edge (its own plane, nearly along the face a round leaves,
    would run the panel past the round): outlines along a curved face are its chords. Decided
    on 2026-12-10, its tangent plane first thought of: a curved edge has no one tangent plane,
    and a round's runs along the face it leaves.
34. **Holes left out**, as OCL's: a face's outer loop only, the panel whole; its openings
    machined afterwards. Keeping them (the hole's faces bounding an inner outline) is for later.
35. **Stored**: the faces picked by their names, in the order picked (the order of the panels:
    an earlier one runs through); the thickness; the direction; the default joint and the
    edges toggled from it by name (an edge by its two faces); whether equal panels share a
    part, and mirrored ones. A face the source no longer has gives no panel (an empty part,
    point 18); an edge no longer there drops its toggle.

36. **The kernel decides the panels' shapes and placements**, as the source is known only in
    the operation's job: one task per key (`Task::Panel`) computes the whole paneling — cheap,
    pure geometry — and builds its key's solid in its own axes, with its placement in the
    source and, a key sharing another's part, the placement laying that part on it (none: it
    diverged). Decided on 2026-12-10, against placements fixed when made: a carcass widened
    would keep its right side where it was.
37. **Each output keeps its placement**; the operation's second pass (the kernel's results
    replayed) moves the occurrences it stands for by the change of it — each occurrence of a
    part made for several keys saying which it stands for, one with none the part's first.
38. **Equal panels are grouped when made**, in the second pass (the parts made then plain, the
    grouping changes no task), and **split in the operation** that makes them differ (decided
    on 2026-12-10, against telling and splitting at a click: a shape shown wrong meanwhile): the
    part a member would get is computed in both passes — no task for a plain part —, kept in
    the second only when it diverged.

### Equal slabs (« Trancher »)

39. **Equal slabs share a part** with « Réutiliser les pièces » (OCL's « réutiliser la
    définition », on by default; « Trancher » only, « Rogner » making one part), as equal panels
    do (points 20, 37, 38): equal by a **proper motion only, no mirror** (decided on 2026-12-10:
    a slab that is its own mirror image is reached by a motion anyway; one that is not is
    another part to make; OCL's). The kernel compares them (`Task::Congruent`,
    `Solid::congruent_to`): their vertices and circles' centres, their edges, their faces'
    kinds, their volumes; what it cannot tell apart surely is not equal.
40. **Grouped when the slicing is made or changed, the slabs there already too**, never when
    only its source changes (point 20); between parts **untouched** (the generated body alone,
    no covering) and **alike** (material, finish, properties, notes), so that nothing the user
    added is lost. The parts left are then **numbered again** from the first number free for
    all, as OCL's `_name_pieces`. Decided on 2026-12-10, against new slabs only (Paneling's
    rule): a cut changed to four equal slabs would have kept two parts.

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
- **Paneling by booleans** (the source cut by a slab along each face, earlier panels taken
  away, mitres cut by their bisectors): less code, but wrong on a concave source (the slab
  takes other pieces of it), outward to do otherwise, panels unlike OCL's.
- **A panel as a profiled body**, a prism its sides named (the first plan of point 25): only
  square flat joints; mitres and slanted edges needed the polyhedron anyway.
- **Curved faces as panels' sources** (cut in facets, each a face to line, as OCL's mesh
  gives them): keys hanging on the chord tolerance. Faceted only to bound their neighbours.
- **Exact curved outlines** (a panel with cylindrical faces along a round): another algorithm
  than OCL's, for these cases only, its cost uncertain.
- **A curved source refused** in the first step: simple and exact, but a part with a rounded
  edge would be of no use.
- **A dedicated « volume » component kind** as Paneling's source: a third kind everywhere; the
  source owned by its generator is no component at all.
- **New outputs created at once**, **twins merged back**: rejected for doing things away from
  what the user acts on.

## Consequences

- File format: the document's `generators` and `BodySource::Generated` are additions (v1, [0010](0010-file-format-v1-until-release.md)).
- `own_solid` and the links' cycle rule change: a generated body is material.
- An output's key becomes the kind's (`OutputKey`), and an output carries its `frame`: no
  catch-up step, no build with generators having been sent to testers yet.
- `Slice.reuse` is an addition, off when absent (slicings made before it share no part): no
  catch-up step.
- A part made placed for several keys (equal panels, equal slabs): each of its occurrences in a module says
  the key it stands for, so that a frame recomputed moves it and a split takes it to its new
  part.
- Each change of a source recomputes all its outputs (N intersections for Slice; Paneling's
  geometry, then each output's own tree from its base): to measure with a bench.
- An operation on bodies reaches the source through the path of a generator, as it reaches a
  composition today (the composition put in the part's place, the operation applied, its result
  given back).
- Open: what becomes of the links imprinting the part consumed, or imprinted in it (broken, or
  carried to its parts made); whether the parts made keep following the source's material once
  made.
- Decided at their step, with what the previous one teaches:
  - **A free B-rep source for Paneling**: accepted by default, with a warning in its entity info
    that its panels are keyed by face index, fragile when the source changes. « Trancher » does
    not depend on it: its keys come from its cuts.
