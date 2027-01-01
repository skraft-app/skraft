---
status: built
code: [crates/model/src/document/body.rs, crates/model/src/document/part.rs, crates/model/src/ops/bodies.rs, crates/model/src/weld.rs, crates/model/src/stretch.rs, crates/model/src/clipboard.rs, crates/kernel/src/engine.rs, crates/tools/src/editor/mod.rs, crates/tools/src/editor/selection.rs, crates/tools/src/editor/view.rs, crates/tools/src/editor/navigation.rs, crates/tools/src/tools/shapes.rs, crates/tools/src/scene.rs, crates/tools/src/tools/kit/body_ghost.rs, apps/skraft/src/workspaces/common/cards.rs, apps/skraft/src/workspaces/common/cards/]
---

# Bodies: a part as positive and negative solids

A part is made of **bodies**: placed solids with a sign, the positive ones (blanks) adding
material, the negative ones (machinings) taking it away, by a fixed formula with no history.
A body is a shape its occurrences place, as a component is, and a body may be a composition of
occurrences of other bodies — a CSG tree. This page is the reference for the part's content: the
model, how the part is computed, how bodies are shown, edited, named, and how booleans between
parts and Stretch go through them. Opening a part to edit its bodies: [Opening a part](opening-a-part.md).

## The model

```
Part = (∪ positive occurrences) − (∪ negative occurrences)

Part           { bodies: Vec<Body>, children: Vec<BodyOccurrence>, shape, failed, faces }
Body           { id, name, named, solid, profile, source, composition }   — a shape, in its own axes
                 profile     : Option<BodyProfile>                         — a profile (Prism tool), solid its cache
                 composition : Option<BodyComposition { children, failed }> — « Compositions » below
BodyOccurrence { id, name, body, sign: Positive | Negative | Intersect, placement: T }
                                                             — an occurrence of a body, placed in the part's axes
```

The names are the control protocol's (`model.components.bodies`,
`model.components.bodies.occurrences`, [Control protocol](../control-protocol.md)): a body is the
shape, shared by its copies; an occurrence places it, signed. What a container holds — a part, a
composition — is its `children`; `occurrences` only ever names the copies of something, so that
a part's `occurrences` could not be read as its own copies in the model. The prose's « body »
is the user's: a placed solid of the part, an occurrence when the difference matters.

**Why**: a profiled blank ([Prism tool and profiled blanks](../tools/prism.md)) bound to the
part's axes — its outline in their XY plane, extruded along their Z — would make changing a
part's axes transform the profile, and drop it whenever Z ends up in the plane or oblique.
Giving the blank its own placement in the part frees the profile from the part's axes; one
step further, the blank and the machinings become one notion: a placed solid with a sign.

Decision record: [A part is positive and negative bodies](../decisions/0018-part-bodies.md).

- `shape` is the part as last computed (absent when the part is its single positive body,
  unplaced: `Part::is_plain`, no kernel), `failed` the bodies whose boolean failed, `faces`
  the materials of single faces of the shape ([Look](../render/look.md)). The shape and
  `failed` are a cache saved with the file: the bodies are the source.
- `Solid::pieces` counts the record's bounded regions that are not voids (« One piece »
  below).
- The operations on bodies: `AddBody { sign }`, `DeleteBodies`, `TransformBodies`,
  `DuplicateBodies`, `ArrayBodies`, `CopyBodies`, `PasteBodies`, `SetProfile { occurrence }`,
  `SetSign`, `StretchBodies`, `MakeBodiesUnique`, `GroupBodies`, `UngroupBodies`,
  `RenameBody`, `RenameBodyOccurrence`; each takes the part's `target` path and a scope
  ([Copies and propagation](data-model.md#copies-and-propagation)).

## Bodies placed in the part's axes

- **Every body is placed in the part's axes**, positive or negative. A profile lives in its
  body's own axes (its XY plane, its Z), never in the part's. A part drawn is one positive body
  at the identity; machinings are the negative bodies; a free part (import, boolean result) is
  one positive body of a free shape.
- **The part's axes are independent of its bodies.** Changing them would be correcting every
  body's placement and compensating the T of each occurrence: exact, for any rotation, no
  boolean, the profiles never touched (`Operation::ChangeAxes`,
  [decision 0054](../decisions/0054-changing-a-components-axes.md)). The part's shape is
  transformed, its faces in the same order: a single positive body keeps its face names once
  placed (`Part::is_one_body`), and stays one body when pasted or used as a tool.

## A fixed formula, no history

- The union of the positives minus the union of the negatives, intersected with each
  intersection (`(∪P − ∪N) ∩ I1 ∩ I2 …`, [A third sign](#a-third-sign-the-intersection)). **Every negative
  cuts every positive of its composition** — the part's, at the top level ([Compositions](#compositions))
  —, those added later included; the order bodies were made in does not matter. A hole is
  filled by deleting its negative, not by adding a positive into it.
- **Incremental computation** (`Document::recompute`): adding negatives = subtractions on the
  cached final, adding intersections intersects it with them; adding positives `P` =
  `final ∪ ((P − ∪N) ∩ ∩I)` (since `(A ∪ B) − N = (A − N) ∪ (B − N)`, the recipe's `base`);
  a part with a single positive, the common case, makes no union at all. Removing or moving a
  body computes the part again from its bodies.
- **Failures**: a body whose boolean fails is skipped and reported by its id, the others still
  computed (`Part::failed`; a composition's children in `BodyComposition::failed`).

## A third sign: the intersection

A body adds (positive), takes away (negative), or **intersects (∩, « Intersection »)**: its
level — the part's root, a composition — keeps only what lies inside it
([0045](../decisions/0045-intersection-a-third-sign.md)). `Sign::Intersect`, written
`"intersect"`.

- **Each intersection limits**: `(∪P − ∪N) ∩ I1 ∩ I2 …`, the order of none mattering
  (`(X − N) ∩ I = (X ∩ I) − N`). Their union limits by grouping them first in an intersection
  composition, whose children are positive (the shape it limits by, as a negative composition's the shape
  it takes away).
- **The kernel's recipe** takes them after the positives and the negatives (`Task::Recipe`'s
  `intersects`, `RecipeNames::intersects`; the node task's tree, `TreeBody::intersect`);
  failures are reported by index, positives, negatives then intersections. A level limited to
  nothing is empty.
- **Grouping several intersections alone, or ungrouping an intersection composition of several
  bodies, is refused** (`Refusal::IntersectsRegrouped`): the union of the shapes is not their
  intersection. An intersection alone groups (an intersection composition of one positive child) and
  ungroups freely; intersections beside positives group as negatives do (they then limit that
  composition only).
- **Drawn**: the drawing tools' « Solide » in an open part has a third choice, « Intersecter »
  (the option `body_sign`'s `intersect`, [The interface of bodies](#the-interface-of-bodies)).
- **Shown** in an open part as a ghost of its own hue (`theme.intersect`, a blue-green; the
  machinings' red; `Look::Intersect`), the ∩ icon on its navigator row; the navigator's sign
  button cycles `− → + → ∩ → −`, the order of the drawing tools' choices (« Intersection : la
  pièce ne garde que ce qui est dedans »).
- **Moved in the tree**, an intersection stays one ([Moving bodies](#moving-bodies)). A node
  over intersections alone is an intersection rounded (`composition_sign`).

## Links

A part can **imprint** its final solid in the parts it enters: each receives a **linked body**
that follows it ([0055](../decisions/0055-linked-bodies-through-imprints.md)). The source carries
nothing for it.

```
Module { children, links: Vec<Link> }
Link     { id, source: path, receiver: path, body, seat: T }
```

- **The tool is the source's whole final solid**, however it was built (`Task::Imprint`,
  `crates/kernel/src/imprint.rs`), in the source's axes: a part may be its own tenon. Only its
  faces standing as **walls** inside the receiver are moved: the one facing the way in is the
  **bottom** (`deep`), the others are **cheeks** (`around`). A box stays
  a box; a right prism whose sides are all cheeks (a dowel, a filleted tenon) is its end's
  outline offset by the profile and extruded again, the bottom end deeper; anything else has
  those faces offset by SolidCore (`offset_faces`, seconds on round faces where the profile takes
  milliseconds). A clearance that cannot be built is refused, never reduced. Without clearance
  the tool is the source's solid.
- **One way in** for each separate piece of the contact (`bottoms`), among the openings with a
  wall across from them: the one the source goes on through, as a tenon from its rail; of
  several or none, the largest; all equal, one that depends on the source's axes only, so that it
  stays the same when computed again. Walls that face one opening or are turned one way go
  together: a pointed or stepped end is deeper on all its faces. *Why:* a tongue flush with the
  receiver's edge opens it on two sides, and only its depth wants the clearance. *Limit:* a hinge
  leaf let in flush, its knuckle standing out of the edge, has the geometry of a thin tenon: the
  edge is taken as its way in, not its face.
- **The linked body** (`BodySource::Linked`, sign `−`) holds that tool as a cache, with its
  `ImprintRecipe { clearance }` (`Body::imprint`). One place in the copies of a receiver is one
  body, of one source part.
- **Both sides are read without their linked bodies** (`Document::own_solid`): a mortise is never
  part of what makes a tool, so two parts may imprint each other with no cycle.
- **It follows, it is not edited.** Moving, stretching, copying, grouping, rounding it, changing
  its sign or taking it out of its part is refused (`Refusal::LinkedBody`), and among other bodies
  it is left where it is. What stays open: its clearance, its own name, deleting it, and
  « Rompre le lien », which makes it a plain body.
- **A machining, always** (`−`): `+` and `∩` had no case; a file with another sign on it is
  refused.
- **Told in the open part**: drawn as a machining with its edges dashed, a tag pointing at what
  it takes from the part ([Tags](opening-a-part.md#tags)); Select takes it (its
  clearance, its name, deleting it), and a double-click on it selects its source
  (`Document::link_source_path`), where it is changed. The tools that pick what they move or copy
  (`Picker`: Move, Rotate, the copy tools) do not take it, nor Round and Chamfer its edges:
  over it, the cursor `select-refused` and a tip naming its source.
- **Named after its source**, the first of several (`Document::settle_link_names`, after each
  operation and on reading a file): renaming the part renames it; a body that lost its source keeps the last name.
- **Told in the navigator** (`Document::link_map`): the icon of « Empreindre » in the links' green
  (`link_ink`), and a padlock on the corner of its sign, which is disabled; the row's tip names
  the source and says how to change it. Left of the eye of each occurrence imprinting, past a
  short line, the same icon with what enters filled (`icons::IMPRINT_SOURCE`), in the same
  green, whose tip names the parts it shapes — per occurrence, not per part: of two copies of a
  source, the one whose link was broken or removed shows none — and, from two, how many
  occurrences of them take its shape: all those of the parts it enters in the module holding the
  link, one body serving them all. *Why* a colour of the links' own: the info marks' blue read
  as information or as a selection, and the generators' violet says another thing
  ([Generators](generators.md#in-the-navigator)): there the source lies under the row, here it
  is another part of the model. The entity info gives « Lié à » in place of its
  name.
- **Held by the module** `context`, by occurrence paths relative to it: placing that module
  again keeps its links, and a copy into another document follows the ids drawn afresh.
- **`seat`** is the source's axes in the receiver's, per link: several links share a body
  through mirrored or turned receivers, and each knows its own pose.
- **State** (`Document::link_state`): seated, off (everything there, but the source elsewhere
  or the body no longer showing it in that place), or broken (a path or the body gone). A file
  may hold a broken link; a malformed one is refused.
- **Two parts seated in one part that overlap are told** (`Document::overlap_probe`): ⚠ on both
  rows, whose tip names the other and the part they enter, and a toast when an operation makes it.
  Their final solids are compared, so a joint each has cut in the other is no overlap. The kernel
  answers in the background, only for pairs whose boxes meet and that changed; nothing is moved.
- A linked body **copied into another part** is a shape of its own, without a link. Welding
  never moves a linked body.
- **Following** (`Document::follow_links`, after welding, in the operation's job: one step of
  undo; what it did in `Outcome::links`). A seated source that moves carries the linked body in
  every copy of the receiver, and the seats of all the links of that body. **Pushed further, it
  bites further**: the tool is its whole shape, so its shoulder cuts too, with no alert. Nothing else moves: the other sources are off. **Only a source drives**: a receiver
  moved keeps its body, its sources off. A source off drives nothing, and is seated again when it
  lands on its seat. Different moves asked of one body (a rail slid between two mirrored legs)
  leave it where it is, and a source no longer reaching into the receiver's box leaves it too.
  Decided on transforms and on the solids before the operation, so the job records and replays
  alike; an occurrence moved needs the kernel only when it carries a linked body.
- **Changes of structure** keep the links: gathering occurrences in a module, ungrouping one,
  moving them between modules rewrite the paths, each link going to the lowest module
  holding both its ends. Changing a source's or a receiver's axes brings the seats along.
- **What is told** (`Document::link_status`, kept by the editor for the current document): the
  sources off, and the linked bodies with a link broken and none left alive. In the navigator, ⚠
  on the source's row, the frozen body's, and the parts and modules above them.
- **After an operation** a toast says how many other sources it left off, with « Replacer » and,
  when a linked body moved or could not, « Séparer »; its buttons hold while nothing has changed
  since. Bodies losing their last source are told by a toast that stays, with **« Retirer »**
  (`Operation::RemoveLinked`: taken away with their links, one step of undo) and **« Garder »**
  (plain bodies, as « Rompre le lien »); nothing is removed before a click, and closed without an
  answer the body stays frozen, ⚠.
- **`Operation::ReseatSources`** (« Replacer »): each source goes where its seats say, computed in
  its receivers' axes. When they disagree it is not moved, and the warning gives the gap. A
  source that is also a receiver moves the seats of what enters it, so they are placed **in a
  chain**, each once the parts it enters are where they stay: a frame of copies with one rail
  moved in its plane closes again round it. When no chain seats them all (a closed cycle asked an
  offset that adds up, such as one rail of the frame raised), each still off once all have moved
  goes back where it was and is told.
- **`Operation::SeparateReceivers`** (« Séparer »): the parts these sources enter become parts of
  their own; in them and in the copies left, a linked body in which no source is seated goes back
  under its sources, when they agree.
- **`Operation::BringLinkedBody`** (« Amener l'usinage ici »): the body comes under this source,
  in every copy; the other sources are then off. **`Operation::Unlink`** (« Rompre le lien »): a
  plain body, its shape and place kept, its links gone. **`Operation::UnlinkSources`** (« Rompre
  les liens », on a source's row): its links alone go; a linked body another source still holds
  stays linked, the others become plain bodies. All from the row's menu.
- A link whose receiver or body is gone is dropped after the operation; one whose source is gone
  stays, its body frozen in place and told.
- **Its shape follows** (`Document::update_imprints`): when the own bodies of a source or a
  receiver change, in place or in the part it was just made unique into (a stretch « Seulement
  celle-ci »), the tools of its seated links are built again from the source as it now is,
  where it now is, in every copy, their seats with them, even past the receiver's former box (a
  shelf raised by legs stretched taller). A move alone keeps the tool rigid: what newly enters
  the receiver has no clearance until the next change of shape; a source moved out of its
  receiver leaves the tool as it was, where it was. When a generator made the source or the
  receiver again, they are built by the operation following, in the same undo step
  ([Generators](generators.md#recomputing)).
- **Stretch never touches a linked body**: neither moved nor stretched, nor counted in what it
  measures. It is built again from its source, so a stretch carrying a receiver and lengthening
  its source leaves the mortise around the tenon. Each link takes its own pose as its seat:
  through a mirrored receiver, one stretch of the source is another change in that receiver's
  axes; one whose source is not where the body lies reads off. Decided without the solids the
  operation makes, stand-ins while its job is recorded.
- **« Empreindre »** (`edit.imprint`, Composer › Assembler; `ToolKind::Imprint`,
  `crates/tools/src/tools/imprint.rs`): a tool picking, as « Soustraire » does, **A the parts
  gone through, then B the sources** that go into them: a click takes one part and goes on,
  Shift gathers several, Enter goes on. The selection is ignored: the tool always starts at A;
  not offered in a part open ([Tools taking whole parts](opening-a-part.md#tools-taking-whole-parts)). A
  source is taken only when a part A lies within its box (`Document::may_imprint`). Each source is tried against each
  destination, and **every pair of copies placed as a pair pointed is** comes along (the rails of
  a table in their legs, every copy of a shelf with its dowels); the kernel says which share
  material (`Document::imprint_probe`, `Task::Contact`, then `imprint_plan`), before anything
  changes. A part may go into its own copies, the way pointed (a frame of one rail turned by
  quarters: one rail then the next, four links, one linked body); two copies are paired one way
  only. One place in the copies of a receiver is one linked body. The marks are the solid
  tools' ([Solid tools](../tools/solid-tools.md#interaction)): the parts gone through as a
  selection, the sources as machinings' red ghosts, each with the badge of its step (A, B) at
  the point clicked, kept while the confirmation is open (`Editor::end_imprint`). A
  confirmation says how many
  links come by the copies, what it
  cuts and where, asks the clearance on the cheeks and the bottom (none by default), and warns when copies of a
  receiver would show a machining with no part facing them; `Operation::Imprint` takes the pairs
  found. `Operation::SetClearance` changes it afterwards, from the linked body's entity info, for
  that machining.
- Not yet: a preview of the body while dragging, a clearance on the cheeks of a fully rounded end
  (refused by `offset_faces`).

## Generated bodies

A part a generator made holds a **generated body** (`BodySource::Generated`): what its
generator computes from its source for that part, a slab of a top sliced. It follows, drawn
dashed as a linked body and tagged as one ([Tags](opening-a-part.md#tags)), never moved,
stretched, deleted nor its sign changed; rounds,
chamfers and tapers take it, on the faces its generator names; « Détacher » makes it a plain
body. Its row in the navigator is its generator, unfolded to the source's tree
([Generators](generators.md)).

## Plane welding

`crates/model/src/weld.rs`. After every operation, a planar face of a body it changed that
lies within `WELD` (1e-4 mm) of a parallel planar face of a body of the same part it left
alone is put on that face exactly, its body stretched by the difference (its profile kept, a
body it shares copied first); the part is then computed again, in the same job.

**Why:** faces a few 1e-5 mm apart come from values read on the `f32` display mesh or from
sums of rounded moves; the booleans keep what lies between them (a negative a hair short left
a 14 nm skin).

- **No drift**, by four rules: a face goes onto a face that is there (its exact value, never a
  mean); the bodies the operation left alone are the references and never move; a face goes
  onto the nearest reference, once (a face welded is no reference: no chains); never onto a
  face of its own body. Only extruded bodies move (caps along their axis, straight sides across
  it); any body with planar faces is a reference.
- **Through groups**: welding works on the part's leaves (no composition), each reached through its
  compositions and placed in the part's axes (`Leaf`); a leaf the operation changed is welded onto
  the faces of the leaves it left alone, anywhere in the part — in its composition or out of it —,
  then the compositions on its way are computed again, the deepest first, and the part. A leaf in a
  composition shown by copies is never moved (a face lies elsewhere in each copy), a reference still.
- Each weld is in the operation's `Outcome::welds` and the journal (`welded`: part, body,
  reference, distance). Opening a file welds nothing.

## The cut list reads the final

The part's dimensions are the exact box of the **final** B-rep in the **part's** axes, the
length along their red axis ([A part's axes](data-model.md#a-parts-axes)); the entity info shows
them. A machining that shortens or narrows the part changes its dimensions. The exact outline
for the DXF / SVG exports and nesting is to be read from the final B-rep too (its faces across
the part's Z, as OpenCutList does), not from the profiles: **a profile is an editing parameter
of its body**, it carries nothing for the cut list.

## One piece

The final must be a single lump. It is not when a positive touches no other, or when negatives
split the part (a groove right through). The part is then **in error**:
- marked in the navigator: ⚠ and its name in the error colour (« Pièce en N morceaux : à
  corriger »), and shown whole so the problem can be seen;
- **no cut-list dimensions** while it is in error: the entity info says « en N morceaux, à
  corriger » instead;
- checked **at the root only**: a sub-composition in several lumps can be meant (a jig of three
  holes).

Not yet: the positives apart — those outside the lump holding the first positive — drawn and
listed in the error colour, as failed machinings (which lump a body lies in is not known
cheaply); a split made by negatives would blame no body, only the part.

## Empty parts

A part may be left without material — its last blank made a machining or deleted (every body,
even), or a machining swallowing it. Nothing is refused: the part is **empty**, its shape
`Solid::empty()` (`Solid::is_empty`, no face), **0 pieces**, the same error as « in N
pieces »: ⚠ and its name in the error colour in the navigator (« Pièce vide : à corriger »),
« vide, à corriger » instead of its dimensions and in the open part's info. Closed, nothing of
it is drawn (the navigator reaches it); open, its bodies are, so a blank can be given back.

Decision record: [A part may be empty](../decisions/0025-empty-parts.md).

- The **kernel** says so, never the model (an operation is recorded with stand-ins, empty too):
  `Task::Recipe` leaves out its empty inputs, reported as failed, and without a positive
  holding material gives its base, or nothing; a negative swallowing the shape gives the base,
  or nothing — not a failed machining; `Task::Boolean`'s difference gives nothing rather than
  failing (nothing cut from nothing, nothing cut by nothing, a tool swallowing the target); an
  empty solid is moved as it is and displayed as nothing. An intersection with nothing in
  common still fails.
- A **composition** without a positive child is accepted: its result is empty, so it fails in its
  parent (skipped, marked) as a composition whose boolean fails — its navigator row, as any failed
  composition's, with ⚠ before its name in the error colour (« Composition vide : à corriger », « Groupe
  en échec : à corriger »). A **node** whose only child is deleted is such a composition: it stays,
  empty and in error, and so do the nodes above it. Deleting a node deletes its solid;
  « Dégrouper » is what gives its children back.
- The ⚠ goes up to the compositions and the part holding a failed body, at any depth, their names as
  they are (« Un corps de cette composition / pièce est en échec : à corriger »), and to the
  modules holding a part in error or holding one (« Une pièce de ce module est en
  erreur : à corriger »; each component looked at once per frame), so a folded tree still
  shows it.
- The file accepts a part or a composition without a positive body.

## The interface of bodies

- **Drawing in an open part** ([Opening a part](opening-a-part.md)): the drawing tools' first
  option, « Solide » (`tools::BODY_SIGN`, `shapes::sign_option`), « Enlever » (a machining, the
  subtraction's icon) / « Ajouter » (a positive body, the union's icon) / « Intersecter » (the
  names in the tips); shown in an open part only, a shape drawn elsewhere making a new part. A
  setting of theirs, as their others: shared by the five ([Shared settings](../tools/draw-options.md#shared-settings)),
  kept from one opening to the next, « Enlever » until changed. **Why** the tools' and not the
  open part's: it says what the tool makes, and a client sets it as any option (`tool.input`'s
  `option`); held by the part opened, it needed a drawing and a method of its own.
- **The body drawn shows as it will** (Cuboid, Cylinder, Prism, Turn): from its base on, the
  shape made (offset and fillets applied) fills as the ghost of its sign — a machining's red,
  a blank's grey, an intersection's hue —, flat while the base is drawn, the
  volume once pulled; Turn's profile stays flat. The gauge at the cursor before the first click
  too, flat (`shapes::gauge`, the one every drawing tool's goes through): the sign reads before
  the shape is begun. Its faces only: its edges would be confused
  with the lines the tool draws over them. A new part (no part open) keeps the tool's lines
  alone. The tool gives the outline made (`Preview::body`, `Cx::body_ghost`, a
  `BodyGhost`); the editor meshes it at each change, with no kernel (the outline triangulated,
  `profile::triangulate`, extruded), under a key of its own (`BODY_GHOST_KEY`), and the view
  draws it in the `Look` of the bar's sign, its batch faces only (`Batch::faces_only`).
  **Why:** whether the shape takes material away or adds it reads at once, before the click
  that makes it.
- **Shown and picked**: the open part shows positive bodies as ghosts, negative ones as ghosts
  too, red, a little more opaque than the blanks (`Theme::machining_opacity`, the placement's
  tint weight added to the ghosts' opacity); one that failed stays opaque, in its own colour.
  All are picked (a negative one first, whatever the depth — it lies inside —, else the nearest
  positive one), selected, moved, copied and erased alike (`Piece::Blank(id)`,
  `Piece::Tool(id)`). A body hovered or selected stays see-through: its highlight washes its
  faces with the mark's tint over the ghost's own (`Highlight::ghost`, `fs_face_ghost_mark`),
  its edges as any highlight's.
- **The sign**: a toggle on the body's navigator row ([The interface](#the-interface)) flips
  it — the selected bodies' too when it is one of them —, and the entity info's « Rôle » sets it
  (`Operation::SetSign { target, occurrences, sign, scope }`, the last positive too, leaving the part
  empty), the part computed again.
- **Words**: the interface says « corps » for any body, « brut » (a blank) for a positive one,
  « usinage » (a machining) for a negative one. Positives and negatives are not two lists:
  the rows keep their order of creation.
- **Profiles**: a body with a profile opens to edit it ([Edit levels](#edit-levels)). The
  Profile tool edits the outline; the thickness is stretched with the Stretch tool along the
  body's Z (snaps, centred, offset or overall, cutters).

## Stretching bodies

[Stretch](../tools/stretch.md) goes through the bodies as it goes through a module's
components.

- In an open part, the Stretch tool takes the bodies selected, or picks them
  (`Operation::StretchBodies { target, occurrences, frame, … }`, the stretch's axes placed in the
  part's): along the body's own axes (one, « entity »), the part's (several, or « context »),
  or the model's. Each body in one section is moved; one across a cutter is stretched in its
  own axes, keeping its profile under [Prism tool and profiled blanks](../tools/prism.md)'
  rules when it stays one, else becoming a free shape; the guides selected follow their
  section. Their cutters are kept for the session only (nothing on the body in the file). The
  preview draws each body stretched from its recipe mesh (`Editor::body_swaps`).
- Shared bodies: « Bodies shared by their occurrences » below; groups: « Compositions » below.

## Booleans between parts

The tool is brought into the target's axes by the relative transformation, the tool
occurrence leaves the model unless kept, under the scope ([Booleans across contexts](kernel.md#booleans-across-contexts));
several targets and tools in one operation, each target with the tools reaching it
([Solid tools](../tools/solid-tools.md)).
A tool that is its single positive body, unplaced (a shape drawn), comes as a copy of that
body, its profile with it — still editable; any other comes as a composition of copies of its bodies
(`tool_as_body`, its shape the composition's: no more kernel work). **Occurrences of one tool part**
reaching a target come as occurrences of **one body** there, each placed as its occurrence
(`tools_as_bodies`): a part less four copies of a drill holds four machinings of one shape,
changed together until made unique ([Bodies shared by their occurrences](#bodies-shared-by-their-occurrences)).
Tools of different parts keep bodies of their own, even of one shape: they are components of their own.

- **Union**: the tool part's root comes **as a positive sub-composition** of the target, its
  structure kept, its negatives reaching that sub-composition only; a through-hole meant to drill
  the target too is had by ungrouping the composition (« Dégrouper »). A target with machinings at
  its top level first has its bodies put in **a positive composition of their own**, at the
  identity (its result the part as it was: no kernel; named after the part when the user
  named it, else « Composition#n »), so they keep off the tools: `A ∪ B`, not `(A ∪ B) − N_A`. A
  target without one is left flat, so unions in a row stay at one level.
  **Why** not always, nor for a difference: grouping changes nothing of a difference's result
  (`(∪P − ∪N) − B` is `Composition(P, N) − B`), and would nest one level deeper at each operation.
- **Difference**: the tool part's root comes **as a negative sub-composition** (its bodies kept,
  still editable); each tool reaching the target is one more negative body, all cut at once
  (`recompute` with the bodies added: one recipe, a failing tool marked as any machining).
- **Intersection**: the target limited by the union of the tools reaching it, the tools kept
  ([A third sign](#a-third-sign-the-intersection)): one tool comes as an intersection body (as
  a difference's tool as a negative one, its profile kept when it is a shape drawn), several as
  the positive children of one intersection composition — their union limits, not each. The target
  keeps its bodies.
  **No ∩ node**, nor any ordered operation. **Why:** that would turn the tree into a feature
  history (persistent naming); the intersection needs no order, a sign does it.

## Bodies shared by their occurrences

A part's solids are moved, copied and arrayed with the tools that do so to occurrences, so they
share their body as occurrences share their component: copies made by Move or Rotate with a copy,
an array, or a paste into the part copied from share it, and a change to the shape (its
profile, a stretch) shows in every one.

- **The sign is the occurrence's**, not the body's: one shape can be a pin (positive) here
  and its hole (negative) there; the sign toggle flips the occurrence clicked.
- **Bodies belong to their part** (not to the document): copies, an array, a paste into
  the part copied from share a body (`copies_of_bodies` gives another part copies of the
  bodies, still shared between its occurrences — a union, a paste elsewhere, a difference's
  plain tool; the occurrences of one tool part share them too); a body no occurrence places any more is dropped (`drop_unused_bodies`).
- **A change to a shape changes the body**: `SetProfile` edits the body, every
  copy shows it; the command `edit.make_unique` (« Faire une pièce à part ») in an open part
  (`Operation::MakeBodiesUnique`) gives each occurrence selected a body of its own.
- **Stretch** follows the components' rules ([Stretch](../tools/stretch.md), `Part::body_stretch`): occurrences of one
  body stretched alike (what the stretch does to their pieces, up to a move along it:
  [Twins](twins.md#what-makes-two-changes-the-same)) share the new shape, made by the stretch
  of the first of them, the others moved by how far their first piece moves past its; the change
  most of them take is made in place (the copies not reached show it), the others go to new
  bodies — all of them do when an occurrence reached keeps the shape (only moved). The preview
  shows the same split. Unlike components, a body changed in place is not moved back
  by its anchor: the copies not reached show the change in their axes as computed.
- **Display and file**: one mesh per body (the recipe's key), the copies of a selected
  occurrence marked « related »; the entity info's head says how many
  the part has (« 2 exemplaires dans la pièce »); the file writes each
  body once ([File format](../io/file-format.md)).

## Compositions

A body may itself be a composition of occurrences of other bodies, so a part is a tree of CSG
without history — the same fixed formula at every level.

```
Body           = Leaf  { id, solid, profile, source }               — a shape, in its own axes
               | Composition { id, children: Vec<BodyOccurrence> }  — (∪ positive children) − (∪ negative children)
BodyOccurrence = { id, body, sign, placement }                      — a placed, signed occurrence
Part           = the root composition (+ its axes, cut-list dimensions)
```

In the code: `Body { composition: Option<BodyComposition> }`, `BodyComposition { children, failed }`
(`Body::composition`, `children`, `is_composition`), the composition's `solid` its cached result.

Decision record: [Body definitions may be groups: a CSG tree without history](../decisions/0024-body-groups.md).

- **Where the B-rep lives**: a leaf has a **source** B-rep (or profile); a composition has **only a
  cached** B-rep, computed from its children — never one of its own. A composition holding a single
  positive child at the identity *is* that child (no boolean, as `Part::is_plain`).
- **A negative's reach is its composition**: it cuts the positives of its own composition only.
  Ungrouping a composition (its children brought up one level, their placements composed) widens
  the reach of its negatives to the parent's. A negative composition is a compound tool (a
  counterbore = two cylinders, a hinge drilling = cup ∪ screws); a negative inside a negative
  composition spares material (`parent − (A − B)`): such a composition is not ungrouped, no flat
  list of bodies giving that shape (`Document::check_ungroup_bodies`, « Dégrouper » greyed with
  why).
- **No order between siblings**: only nesting carries meaning; adding a body to a composition, in
  any order, gives the same result.
- **Bodies stay local to their part** (compositions included): a composition's copies in the part
  share it, a change shows in every one, `edit.make_unique` as for leaves; cycles are
  forbidden (a composition cannot contain an occurrence of itself or of an ancestor); a union, a
  difference, a paste elsewhere give the target copies of the bodies, the whole tree
  (`copies_of_bodies`, `renamed_children`: every copy of a composition holds occurrences of its own ids).
  Parts pasted into a part come as compositions too.
- **The model**: `Part::{descendants, descendant, children_of}`, `copies_of` and `is_failed` go
  through compositions, `drop_unused_bodies` through them (`used_bodies`); the file refuses failures outside a
  composition's children, or a composition holding itself at any depth.
- **Computing**: a composition is computed by one `Task::Recipe` (`Document::composition_result`; a single
  positive child, unplaced, is the result: no kernel), its children's shapes cached in their
  bodies. A shared composition is thus computed once for all its copies. An operation reaching
  inside a composition computes it, then the compositions above it, innermost first, then the part, in one
  job (the recorder's stand-ins chain them): O(depth) booleans, the siblings' results reused.
- **Failures** are reported by the body's path (composition / … / body): a failed child is skipped
  (`BodyComposition::failed`), the others computed; a composition whose result is empty or broken fails as
  a whole for its parent.
- **Grouping**: `Operation::GroupBodies` (the composition's axes the part's, the body where the first
  one stood; negatives alone make a negative composition of positive children — a compound
  machining; the part computed again only when the composition mixes signs, or is now the part
  alone) and `Operation::UngroupBodies` (`Refusal::UngroupNegative` for a negative composition
  holding a negative: it would add material; fresh ids for the children when the composition is
  shared).
- **Stretch**: a composition across a cutter has its children stretched in its axes
  (`stretched_def`, recursively), each one across a cutter given a body of its own —
  inside a composition, changes never go in place. **Why:** a body shared with occurrences outside
  it is not changed under them.
- Not yet: extracting a sub-composition into a part of its own (« Extraire en pièce », the
  converse of the union).

### The interface

- **« Grouper » (`edit.group`, G) and « Dégrouper » (`edit.ungroup`), in Composer ›
  Composants, are one action each whatever is selected**: « Grouper » makes a module of
  the parts selected and, in an open part, a composition of its bodies selected;
  « Dégrouper » puts a module's content in its context and, in an open part, brings up
  the children of a composition or a node. « Sortir de la composition » is the body's, in
  the navigator's menu and the command palette (`edit.move_out`), not in the ribbon
  ([Moving bodies](#moving-bodies)). **Why** one verb for both: the gesture is the same,
  what it makes is named by what it holds (decision
  [0073](../decisions/0073-group-and-compositions.md)).
- **The navigator shows the bodies of every part under it**, a single one too (folded, open
  while the part is), drawn by their nature — an extrusion (`PRISM`), a revolution (`TURN`), a
  free B-rep (`SOLID`), a composition (`BODY_COMPOSITION`) — and named by their body (« Body names »
  below), in their order of creation, a composition's children under it. Their sign is a toggle at
  the right end, where a part's row has its eye (`UNION` / `SUBTRACT`): a click flips it
  (`Operation::SetSign`, the part open or not; the selected siblings too when the body is one
  of them; the open part's scope, else every occurrence), the last positive one too, leaving
  the part (or composition) empty (« Empty parts » above); the rows stay in place (no blanks first).
- A click on a row opens the part and selects the part's own body the row lies in
  (`Editor::toggle_body`); on a body in a composition, it opens that composition and selects the body
  itself, the compositions along the open one unfolded.

### Editing inside a composition

- A composition opens as a part does, nested in it — `EntityPath::composition` (the bodies leading to it,
  the part's own first; `in_composition`, `part_path`), the editor's `open_composition`
  (`Editor::open_composition`), `open_part_path` carrying it. A double-click on a composition body opens it
  (`Cx::composition_body_at`) — on a node, its menu instead: its tool, or the node opened
  ([Editing a node](../tools/rounds.md#editing-a-node)); Échap (nothing selected), or a click off its box, goes back to its parent,
  nothing selected; a composition no longer there (undone, ungrouped) closes. The entity info shows the body
  selected in the composition, as in the part.
- **Every operation on bodies takes it**: `Document::apply_in_group` puts the composition's
  body in the part's place as a part of its own (`Part::composition_as_part`: its children
  the part's, its result the shape, every body of the part), applies the operation to
  it unchanged — in the composition's axes —, gives the body the result (every copy of the
  composition shows it), computes the compositions above it, innermost first, then the part, all in the
  operation's job; a composition made to hold itself (pasted into itself) is refused
  (`Error::Cycle`); « Celui-ci » makes the part its own first, as for its bodies.
- `Document::resolve_container` gives what a path leads into — the part, or the composition as a
  part, and its axes to world (`Part::composition_chain`) —: the editor, the tools, the scene's
  recipe (`RecipeMeshes::within`, the composition in the part's axes) and the entity info read it,
  so the tools draw, infer, move, stretch, erase, copy and edit profiles in the composition's axes
  as in a part's.
- **Guides**: the part's guides stay the part's, in its axes (`Cx::part_in_context`, where new
  ones are drawn): while an operation runs in a composition they are brought into its axes, then
  back, those it left alone put back exactly as they were (no drift); a copy made in a composition
  takes its guides in the composition's axes, as its bodies.

### Machinings inside compositions

In an open part (or group), a composition is drawn as its result alone, a ghost of its sign as any
body of the level: nothing of what it holds over it, the machinings inside it shown by opening it.
A [body node](#body-nodes) the same: its children are its past, their faces no longer those of the
result (a rounded rim). **Why** (decided 2026-12-14): the machinings inside, once drawn over their
composition as faint red ghosts, at any depth, blurred where each one lies in the tree; a machining
shows at its own level only.

## Body nodes

A **body node** is a composition with an operation ([0042](../decisions/0042-body-nodes-operators.md)):
its children's result, `(∪ positives) − (∪ negatives)`, then rounded or chamfered
([Rounds and chamfers](../tools/rounds.md)). It is a body as any composition is — a sign (a
machining rounded: a negative node of positive children), a body its copies share, its
solid a cache, opened and edited as a composition, named « Arrondi#n » / « Chanfrein#n » /
« Effilement#n » —; the tree is its history: what is under it, its past; what is above, its
future. A taper is one too ([Tapers](../tools/taper.md)).

```
BodyComposition { children, failed, op: Option<NodeOp>, refused: Option<NodeRefusal> }
NodeOp    = Blend(BlendOp) | Taper(TaperOp)         (a shell to come)
BlendOp   { kind: Round | Chamfer, size, edges: Vec<NodeEdges { name, near }> }
TaperOp   { angle (degrees), inset: Option<f64> (mm, kept: the angle follows), fixed: Option<FaceTag>, pull: [f64; 3], faces: Vec<FaceTag> }
```

`NodeOp` is an enum of the kinds of node (written `"op": {"blend": {"kind": "round", …}}`),
what is blend-specific asks `NodeOp::blend()`, a taper's `NodeOp::taper()`, what is not (the
names it holds, rewritten when bodies move under it: `tags_mut` — a blend's edges' faces, a
taper's fixed face and faces) takes any; `emptied` is the same op taking nothing, what its
children's result is computed with. The intersection is no node but a
sign of bodies, the mirror no node but a placement (decided 2026-11-20).

**A modifier** is a node as the interface names it. What tells one kind from another there — its
tool, « Modifier l'arrondi », « Retirer l'arrondi » — is written once, `Modifier::of`
(`tools/kit/node_tool.rs`), an exhaustive match on `NodeOp`: a new kind gives its words there, or
does not compile, and has the rest by it — the double-click's menu, the object's menu, the undo
label.

- **Taking one away** (`Editor::modifier_removal`, under « Modifier … » in the object's menu):
  `Operation::DissolveNode`, every copy of it in the part, at any level, giving way to what it
  held; with others selected beside it, those too, in one step (a `Batch`, copies of one
  modifier once). Refused as « Dégrouper » is (`check_dissolve_node`): greyed, with why. The undo
  label names the kind (`Editor::undo_label`, read in the document before the step).
  *Why not « Dégrouper » there*: it says how the body is stored, not what is wanted, and beside
  « Effacer », which takes the solid too, the doubt was costly. The command (ribbon, palette)
  still works on a node, on the one copy selected.
- **« Effacer la branche »**: « Effacer » in the navigator's menu of a body holding others (a
  modifier, a composition), erased with them. The view, where the tree is not seen, says
  « Effacer ».

- **Edges by name, in its children only.** A leaf's faces are named by its recipe — a
  profile's caps `Bottom` / `Top`, the face of a side by the side's id (`Corner::id`, stable
  while the profile is edited: [Prism tool and profiled blanks](../tools/prism.md)), a
  fillet's by its corner's: each face the side holding all its vertices and fitting its surface,
  a plane on a straight side, `names::leaf_faces` —, a side no face holds alone giving its name
  to the faces lying on it too (a disc's two half circles both a cylinder's side,
  `names::leaf_names`) —, a free shape's by their record index; each name tagged with the
  path of bodies from the node down. The node's children are computed **from their leaves in
  one kernel session** (`Task::Node`, `crates/kernel/src/node.rs`): the tags go through the
  booleans as an application attribute of SolidCore's (a face cut keeps its tag, faces merged
  carry both). An edge is named by its two faces' tags and **matches by inclusion** (a merged
  face carries several; the edge is named by the tag of each face nearest the other's in the
  tree, of one body first: an edge of a board along a top merged with another's keeps its
  name when the other moves away). A name of several edges takes them all, unless only some were picked
  (`near`: the edges nearest those points). The faces a node makes are named by the two faces
  they lie between (`FaceName::Made`: of the edges taken, the one whose two faces run longest
  along it — its rails, not the faces its ends meet), a corner's patch where rounds meet by the
  faces around it, its rounds among them (`FaceName::Corner`, named after them): a node above
  names them as any other. A copy's children renamed rename these too.
- **Computed again** wherever a composition is (`Document::computed_group`): an edit inside it, the
  compositions above, welding, a stretch.
- **From its children's result, while it holds.** A node keeps, in memory only (not in the
  file, nor in its equality), its children's result before its operation and that result's
  face map, with the children it was computed for (`BodyComposition::raw`, `RawCache`: their tree and
  their leaves' solids, the same `Arc`s). Its children the same (its size or edges changed,
  the tool's preview of them), its task starts from that result (`TreeNode::Base`) and only
  the round is done again; cutters added since (a drill drawn in it), from that result cut by
  them alone; else (a body moved, removed, a positive added: a hole cannot be filled back)
  from its children. While an operation runs in a node or a composition under one, the part standing
  for that composition is not computed (`Document::deferred`): the node computes it afterwards.
  Measured (`bench_a_node_from_its_childrens_result_or_its_leaves`, debug, a board 600 × 300
  drilled 30 times, its front edge rounded): its size changed 100 ms against 210 ms (the node's
  task 41 ms against 150, the result's display mesh 60 ms either way); a drill added inside
  117 ms against 221 ms (194 against 300 while the part standing for the node was computed).
- **Names beside the caches.** A composition's recipe names its inputs (`Task::Recipe`'s `names`: a
  leaf by its recipe, a composition by its face map) and gives its result's **face map** — each
  record face's tags, relative to the composition (`BodyComposition::faces`) —; a node gives its own. The
  map holds for the solid it was made for only (`faces_of`, a fingerprint of the record:
  `Body::face_map`). A node's task takes a child composition that has one **as it is**, its
  cache named by its map (`TreeNode::Mapped`), not computed again from its leaves; one without
  (a composition whose solid came from elsewhere: a part pasted as a composition, a composition edited while no
  node is above it) from its leaves, as before. A composition edited under a node is computed with
  its map. **A node computed in the same operation** as a node above it (one edited from inside
  the other: its size, its edges picked again) has no map yet when the operation is recorded:
  the one above takes it as the earlier task's result (`TreeNode::Earlier`, `Solver::named_later`),
  named by the map that task gives when the job runs (`names::resolve_earlier`; none, a node
  emptied, its faces by record index). **Why:** computed again from its leaves, the edges a node
  finds by picks have no name yet — the node above lost them (its result without the node
  below's operation, 2026-12-08). Measured (`bench_a_node_over_a_group_from_its_leaves_or_its_cache`, debug): a node
  over a board drilled 30 times, 99 ms from the cache against 202 ms from its leaves; naming the
  composition's recipe costs nothing measurable (166 ms against 164 ms).
- **A part's shape named the same way** (`Part::face_names`, for the shape of fingerprint
  `face_names_of`), when it is computed from several bodies: its recipe names its bodies as a
  composition's does; added positives joining the part as it is name it, the recipe's **base**, by its
  map (`RecipeNames::base`), and added negatives or intersections cutting it name it as their
  first positive, its tags kept (`InputNames::Own`). A body without names (a composition whose solid
  came from elsewhere) leaves the shape without them. A change of axes keeps them (the faces in
  the same order); a part's bodies put in a composition give it the part's map (a union's machined
  target, a tool part brought as a composition, its children's ids following their copies'). Read by
  the drawing's dimensions ([Dimensions](../ui/drawing.md#dimensions)), so that one follows its
  corner on a part of several bodies as on one. Measured (`bench_a_parts_recipe_named_or_not`,
  debug): a board drilled 30 times, 81 ms plain against 82 to 83 ms named; a tenon joined to it
  as it is, 12 ms either way.
- **Copies**: a body copied with its children renamed (`renamed_children`: made
  unique, pasted, split by a stretch) renames the first occurrence of its names' and its map's paths
  with them.
- **Bodies moved in the tree under a node** follow its names: an operation in an opened composition
  says which bodies it moved, by their paths from there (`Outcome::relocated`: grouped,
  ungrouped, wrapped by a node, a composition made unique and its children renamed), and the nodes on
  the way — the composition and those above it — rewrite the paths of their names and maps from
  them down (`ops::relocate`; the tags a face made by a node on the way is named by, from that
  node down). Grouping the bodies of a node leaves its edges as they were.
- **In error** when a name no longer matches an edge, or the kernel refuses its size after an
  edit below it (`refused`; a node computed from its leaves with its parent, having no face
  map of its own, has its refusal noted all the same: `Output::Node`'s `inner`,
  `ops::note_refused`): its children's result shown as it is, ⚠ in the navigator, the
  entity info saying why (`Part::refusal_of`). Applying or changing a node refused fails
  instead.
- **The root is never a node**: new bodies go to the part's root and cut (or join) the node's
  result.

## Flattening

« Aplatir », in a navigator row's menu, keeps the final solid as a plain B-rep and drops the
tree under it; « Dégrouper » does the converse, keeping the children and dropping the level.

- **`Operation::FlattenBodies { target, occurrences, scope }`**, on a composition or a node: it becomes a
  free shape of its result, with its name, sign and placement. Only the copies given: the
  others of a shared composition keep their tree (a body of their own for those flattened).
- **`Operation::FlattenPart { target, scope }`**, on a part with a tree: one positive free body,
  unplaced, its shape as it is. The materials of single faces, by their index, still hold.
- **Nothing computed**: the result is already there, the part's shape the same.
- **Faces' names kept** (`Body::kept_faces`, for the solid of fingerprint `kept_faces_of`):
  a node above named its edges by the flattened composition's children; the free shape answers with
  the same names through `face_map`, so the round stays on its edges. Once its solid changes
  (a stretch), the names no longer hold, as for any free shape.
- **Refused when failed or empty** (`Refusal::FlattenFailed`), at any depth: the result would
  freeze an error. **Not offered** on a plain body (a profile would only be lost) nor a
  module (it would merge separate parts).

## Moving bodies

A body (a leaf, a composition, a node) goes from a level of its part to another — the order of the
history changed: a drill taken out of a round drills after it —, or out of the part
([0044](../decisions/0044-moving-bodies-in-the-tree.md)). `Operation::MoveBodies { from,
bodies, to, copy, scope }` (`crates/model/src/moves.rs`), `to` a level of the part
(`BodiesTo::Level`: the bodies leading to a composition from the root, empty for the root),
`BodiesTo::NewPart(occurrences)` (a new part in that module) or `BodiesTo::Part(path)` (another
part, at its level `path.composition`).

- **Its world place kept**: its placement computed again in the axes of where it goes.
- **Its id and body kept** inside the part; the names of the nodes above both levels
  follow it (`[g1, b]` becomes `[g2, b]`). **A node it leaves loses the edges it took on it**:
  in error (⚠), said by a toast (`Warning::Moved`'s `in_error`); Undo takes it back.
- **A composition shared by several copies in the part, left or entered, is made unique first**
  (its own body, its children new ids, the names above following them;
  `Warning::Moved`'s `made_unique`); the other copies keep what they hold. The option bar's
  scope is the part's occurrences', as for any edit.
- **It keeps what it does**: its sign turned when the signs on its way differ — a positive
  child of a machining composition (taking away) out at the root becomes negative; a drill dropped
  into a machining composition (a composition of drills) becomes one of its positive children, still
  drilling.
- **Into another part** (`BodiesTo::Part`): bodies pasted into it at that level
  (`PasteBodies`, new ids there), each keeping what it does, then taken away. Another
  occurrence of the same part: its level, as `Level`.
- **In a generator's source** ([Generators](generators.md#reaching-the-source)): a tree of its
  own (`Document::holder_of`). Between two of its levels, the move is made in it; out of it — a
  new part, another part, the part made it was opened through (« Sortir de la composition » at
  its root) — as out of a part: pasted there, then taken away from the source.
- **Parts into a part** (`Operation::MoveParts { from, occurrences, to, copy }`): as parts
  pasted into a part (`PasteParts`: one positive body each, a composition of its bodies unless it is
  one; negative where the level takes away), the occurrences then taken away; a part into
  itself, or into a part a module moved holds, refused (`Error::Cycle`).
- **Out of the part** (`BodiesTo::NewPart`): a new part in the module given (its own context
  for « Sortir de la pièce », the model or a module dropped on), as bodies pasted out of a
  part ([Copy, cut and paste](../tools/copy-paste.md#across-the-parts-boundary):
  signs kept, all positive with no positive among them — a drill becomes a pin), then the
  bodies taken from the part.
- `copy`: a new occurrence of the same body, the first one left where it was.
- **« Sortir de la composition »** (`edit.move_out`, Composer › Composants, after « Grouper »): the
  bodies selected one level up — out of the composition or node open into its parent; at the part's
  root, out of the part —; that level then open, what moved selected (`Editor::move_out`).
- **The navigator's drag and drop** (`cards::BodiesDrag`, its part open or not): a body's
  row dragged — the selected siblings with it when it is selected —, dropped on a composition's or
  node's row (its middle half) goes into it; on its edges, or on a leaf's row, beside it, in
  its level (a line above or under the row); on its part's row, to its root (the row framed).
  Dropped on another part's row (its body's or composition's), into that part at that level; on a
  module's row or the model's, a new part there. A part's or module's row dragged (its
  selected siblings with it) and dropped on a part's row (or one of its bodies' or compositions'),
  into that part as bodies. Where it may not go (where it lies, into itself, its own part),
  the cursor says so. Option
  (Ctrl elsewhere) held at the drop copies. The part's scope when it is open, else every
  occurrence. A body row's menu (right click): « Sortir de la composition » (« Sortir de la pièce » at
  its root), the row's body with its selected siblings.
- **Occurrences between modules** (`Operation::MoveOccurrences { from, occurrences, to,
  copy }`): a part's or module's row dropped on a module's row, or the model's, goes into
  it, its world place kept, its id too; that module's definition changes, every copy of it.
  Into itself, or into a module it holds, refused (`Error::Cycle`).

## Body names

A body takes a name given by the user, as a part's.

- **On the body** (`Body::name` + `named`, as `Component`'s), not its occurrence: every
  copy shows it, as every occurrence of a part shows the part's name. Not given: automatic
  (« Automatic names » below), the icon its nature's either way.
- **An occurrence's own name**: `BodyOccurrence::name`, empty for none, « Haut <Trou
  charnière#1> » in the navigator (`Operation::RenameBodyOccurrence { part, occurrence, name }`, a composition's
  child too; trimmed, empty to clear). Kept by its copies (as an occurrence's), a body made
  unique, a composition dissolved (its children's). Across a part's boundary it is the
  occurrence's: a part pasted into a part or a boolean's tool gives its occurrence's name to
  the body it becomes (a plain part with none, its body's); a single body pasted out as a part
  gives its own to the new occurrence. Edited as an occurrence's: a double-click on it in the
  row (F2: where it has one), the entity info's « Nom d'exemplaire ».
- **Not unique** when given: unlike parts' names, they never reach the cut list; only for
  finding one's way. No scope either: the name is shared by every occurrence of the part, the
  shape left alone (no kernel).
- **`Operation::RenameBody { part, body, name }`**, trimmed, empty to clear (« Renommer » in
  the history).
- **Kept** wherever the body goes: its shape changed (stretch, profile, a boolean's
  result, welding), its copies (copied, arrayed, made unique, pasted), a composition ungrouped (the
  children's bodies are the same).
- **Across a part's boundary**: a part the user named (`Component::named`) becoming a body —
  pasted into a part (`Document::parts_as_bodies`), the tool of a union or a difference
  (`tool_as_body`) — names that body, unless it has a name; the other way, occurrences
  pasted out as a new part (`PasteAsPart`) name it after their single body, if
  named (made unique as any part's name).
- **Interface**: the navigator shows the name; a double-click on a body row, or F2 while it is
  the one body selected, edits it in place (Enter or a click away names it, emptied it clears,
  Esc keeps it). The entity info's « Nom » of a body or composition is a field (emptied: cleared).
  A part's or a module's row the same: its component's name edited in place
  (`RenameComponent`; emptied, it is kept; one taken, refused and told) — or, where the
  occurrence has a name of its own (« Occurrence <Composant> », the entity info's
  « Nom d'exemplaire »), that name when the double-click is on it, or on F2 (`RenameComponentOccurrence`;
  emptied, cleared), alone in the field, the row's whole width.
- **No naming at creation**: « Nommage des pièces » ([Quick tools after a creation, naming what was just made](../tools/quick-tools.md)) stays for parts; a body
  added to an open part is not asked its name. A composition made, or a body made unique, is offered
  its name by a toast ([Naming what was just made](../tools/quick-tools.md#naming-what-was-just-made)).

## Automatic names

One rule for components and bodies.

Decision record: [Automatic names are stored, numbered from #1](../decisions/0030-stored-automatic-names.md).

- **Stored, numbered from #1** (SketchUp's format): a component or a body not named by the user is
  named by its base and a number, stable, shared by its copies — a part « Pièce#2 », a body
  « Extrusion#2 ». Components unique in the document
  ([Components](data-model.md#components-parts-and-modules)), bodies in their part.
- **Per nature** (`Body::nature`, `Nature::base`: `default_name.extrusion`, `revolution`,
  `solid`, `composition`, the nodes'): « Extrusion#1 », « Révolution#1 », « Solide#1 »,
  « Composition#1 » in one part. A generated body is named by its generator instead, after
  what it makes, not numbered (« Tranche », « Panneau »:
  [Generators](generators.md#the-parts-made)).
- **Settled after each operation** (`Document::settle_names`, the parts it changed and the
  generators' sources, edited as parts; every one of a file read or imported): `Part::settle_names` names anew, from the first number free,
  a body with no name yet, one whose nature changed (an extrusion stretched askew is a
  free solid now: « Solide#1 »), one whose name an earlier body holds (a copy made
  unique, bodies pasted from another part). A name given is never touched.
- **Names given**: the rename operations hold the rules, whoever calls them (the navigator,
  the entity info, the library, the naming dialog, the control protocol): trimmed; a
  component's never empty (`Refusal::NameEmpty`) and unique (`Refusal::NameTaken`):
  `Document::component_name_refusal`, which the naming dialog also checks as it is typed; a body's
  emptied is automatic again; an occurrence's own emptied (a component's or a body's) is cleared.
- **Shown apart**: in the navigator an automatic name is in italics, attenuated — as far
  towards the background as the weak text, from the row's colour (a hidden row's paler still,
  the italics telling it there too); a name given as any text. Parts and modules the same
  (their component's name only: « Gauche <Pièce#1> »).

## Edit levels

There is no « show the bodies » switch: a double-click goes one level down, as it enters a
module, Esc (or a click off the level's grey box) one up:
- **the part open shows its bodies**, always: blanks as grey ghosts, machinings as red ones, all
  picked and selected ([The interface of bodies](#the-interface-of-bodies)) — or, with « Voir le
  résultat combiné », what they make in their stead, still picked
  ([The combined result](opening-a-part.md#the-combined-result)). The shape alone is seen once
  the part is closed;
- **a composition of bodies opens** inside it ([Editing inside a composition](#editing-inside-a-composition));
- **a body with a profile opens**: its profile edited (`Command::EditProfile`, the Profile
  tool on it). It is a level: the grey box is the body's (`Editor::context_bounds` →
  `body_bounds`), Esc at the tool's first step, `Editor::exit` or a click off the box leave it
  for its part (or composition), nothing selected (`Editor::leave_body`); another tool chosen
  leaves it too. The part's other bodies are faded, as what lies outside any context
  (`ViewPlacement::faded`), their profiles' outlines not drawn. A body without a profile does not
  open. No shortcut for a part of one body: two double-clicks reach its profile, as for any
  part;
- **the navigator stays as it is**: a double-click on a row renames it, its « Profil » row
  opens the body.

**The rest of the part** — what lies in the open part outside the level open under it — is
faded, as the rest of the model is outside the part; the document setting
`display.hide_rest_of_part` (command `view.hide_rest_of_part`, « Masquer le reste de la
pièce », ⇧W, off by default) hides it instead: neither drawn nor inferred on.
- **A composition open**: around it, the bodies of each level above but those on the way to
  it, faded ghosts in their sign's hue — the same paleness at every level —, each where it is;
  the part's shape is not drawn (it holds the composition's result, which would show over its
  bodies). They are inferred on, as the rest of the model faded is (`Piece::Around`), never
  picked nor moved; hidden, neither drawn nor inferred on. With « Voir le résultat combiné »,
  the level open alone shows its result: around it, the bodies as ever (the result above
  holds the composition too). Not through a generator's source (its levels are not the part's).
  **Why** (decided 2026-12-15): the part's shape, opaque and faded, matched nothing seen at the
  level above, and was not inferred on.
- **A body open** (its profile edited): no body is drawn nor inferred on, the open one
  neither — its outline and grips alone, the profile seen as a drawing in 2D.
- **The part open alone**: nothing to hide, every body being its level.
- `display.hide_rest_of_model` stays the part's surroundings', the part's shape around a
  composition no longer included. Both together, zoom extents and the standard views frame
  what is left: the composition's bodies, the open body's box (`Editor::framed_bounds`,
  `DisplayScene::framed_bounds`); `DisplayScene::bounds` stays the whole part's, its
  bodies past its shape included (the tool of an imprint, whole), which the projection's depth
  needs: a parallel view would cut them off
  ([Depth of lines](../render/display.md#depth-of-lines)).
- **How**: the scene meshes every body of the part with the recipe of a composition
  open, and places the bodies around it with its own (`RecipeMeshes::around`, in the part's
  axes); it knows the level whose surroundings are hidden (`scene::Level`,
  `DisplayScene::set_rest_of_part_hidden`), the recipe's pieces inferred on following it;
  it follows the active tool, a body being open while the Profile tool edits it
  (`Editor::sync_rest_of_part`, at each scene sync and each change of tool). The plain
  pick (`DisplayScene::pick`: navigation, paint) still sees the part's shape.
- **Why**: two settings, not one hiding everything outside the level open: editing a profile
  often wants the part's other bodies (a machining to snap to) without the rest of the model,
  or the reverse.

**The standard views face the profile open**: with a body open, they are taken in the frame
its profile is edited in (`Tool::profile_frame`: the body's, a turned body's XZ plane made its
XY), « Dessus » looking straight at the outline, whatever the body's placement in the part.
