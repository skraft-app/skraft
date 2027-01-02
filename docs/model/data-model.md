---
status: partly built
code: [crates/model/src/document/, crates/model/src/ops/, crates/kernel/src/engine.rs, crates/tools/src/scene.rs]
---

# Data model: parts, modules, machinings

The document Skraft edits: components (parts and modules) placed by occurrences, a part
being solids — its bodies — combined by a fixed formula. For anyone reading or changing
`crates/model`: what the document holds, how a change to a part reaches its copies, how its
shape is computed, how things are identified. A part's bodies are detailed in
[Bodies](bodies.md); opening a part to edit them, in [Opening a part](opening-a-part.md).

Decision record: [Every object is an occurrence of a part or a module](../decisions/0005-parts-modules-occurrences.md).

```
Document
├─ components : Id → Arc<Component>
├─ root       : Id of the root module (the model, never counted itself)
├─ next_id
├─ settings   : display style and units, saved with the model
├─ materials  : Catalog — materials, coverings, finishes: Id → Material { name, color, props, spec } (spec: by family then type)
├─ prop_defs  : key → PropDef — the properties' definitions (Properties)
└─ generators : Vec<Generator> — parts made from a source, carried by them (Generators)

Component { id, name, named, kind, guides, behavior, props, source, description, url }
  guides   : construction lines and circles in the component's axes (Tape measure and guides)
  behavior : how it is stretched — its cutters and locked axes (Stretch)
  source   = Made | Bought | Existing — what the parts list counts of it (Parts list)
  description, url : what it is and where it comes from, optional (A part's box)
  kind     = Part     { bodies, children, shape, failed, material, finish, coverings, faces }
                                                                    — a part (Bodies)
           | Module   { children: Vec<ComponentOccurrence>, links: Vec<Link> }
                                                                    — a module (Links)
ComponentOccurrence { id, name, component: Id, transform: T, hidden, props }  — an occurrence
```

A module holds its `children`, as a part does ([Bodies](bodies.md#the-model)): `occurrences`
only ever names the copies of something — a component's in the model, a body's in its part —,
so that a component's `occurrences` are never read as what it holds. The occurrences of a
component and of a body are `ComponentOccurrence` and `BodyOccurrence`, as the control
protocol's `model.components.occurrences` and `model.components.bodies.occurrences`.

Guides, bodies and their occurrences have `props` too: typed values by key
([Properties](properties.md)).

Guides: [Tape measure and guides](../tools/tape-measure.md); `behavior`: [Stretch](../tools/stretch.md);
a part's content: [Bodies](bodies.md).

Not yet: the cut list itself; the cut-list dimensions show in the entity info.

## Components: parts and modules

- **A single sharing mechanism**: a component is a shared, named definition, placed by
  occurrences. A **part** holds solids (its bodies, positive and negative); a **module**
  holds occurrences of other components. "Component" is the common term, which the interface
  seldom uses: it speaks of parts and modules.
- **No groups**, no loose geometry: everything in the model is an occurrence.
  Drawing a box creates a part and its first occurrence; gathering occurrences creates a
  module (named « Module#1 », « Module#2 »… until the user renames it).
- A part is edited **directly** (no "entering" it); a module is opened like a SketchUp
  component (active context, [Ids, paths, context](#ids-paths-context)). A part can also be
  opened, to edit its bodies ([Opening a part](opening-a-part.md)).
- **Name**: the component's name is the part's name; the **occurrence name** names one
  occurrence of that part ("Left", "Right"), as in OpenCutList. Unique in the document
  (`Document::unique_name`): an automatic one (not `named`) numbered from #1 as SketchUp's
  (« Pièce#1 », « Pièce#2 »); one given, taken as it is, a copy of it « Caisson#2 », a copy of
  « Caisson#2 » the first number free ([Automatic names](bodies.md#automatic-names)).
- **Unused definitions stay**: a part or a module left without occurrence (erased,
  ungrouped, replaced, a boolean's tool) stays in the document, named or not, shown in the
  library's « Inutilisés » components ([Components library](../ui/components-library.md)) and
  placed again from there, until « Purger les inutilisés » (`Operation::PurgeUnused`) drops
  every component not in the model (the solid tools' broom deletes a consumed tool part at
  once, [Solid tools](../tools/solid-tools.md)). But an empty module placed nowhere, which holds
  nothing, goes after every operation (`Document::drop_unused_empty_modules`). An import
  purges what it brought and does not place (`Document::purge`).
- **Count in the model**: `Document::counts_in_model`, how many times each component is placed
  under the root at any depth (a module's count multiplying those below it); a component
  placed nowhere under the root is absent from it.
- **Empty modules**: a module with neither occurrences nor guides — or holding only
  empty ones — is taken away, its occurrences deleted wherever it is placed, as SketchUp
  deletes an empty group (`Document::dropping_empty_modules`, a batch of `Delete`;
  `Editor::drop_empty_modules`). After every operation, within its step (its parts erased
  under « Pièces », cut…), the active context excepted: emptied from inside, it stays while
  edited and goes once left (exit, the navigator, the model's row), within the step that
  emptied it when that is the last one (one undo brings it back full), else as a step of its
  own. A parent left holding only it goes too, once left in turn. Unlike empty parts, kept and
  flagged ([Empty parts](bodies.md#empty-parts)): an empty part still holds bodies (its
  machinings) to fix, an empty module holds nothing.
- A part's **material** — what it is made of — and its **finish** are on its definition,
  its faces' **coverings** (veneers, edges) and finishes too: every occurrence of it shows them; a module has none
  ([Palette and materials](../render/look.md#palette-and-materials),
  [decision 0057](../decisions/0057-materials-on-the-definition-typed-sources.md)).
- A component's **source** — « Fabriqué » (`Made`, the default), « Acheté » (`Bought`),
  « Existant » (`Existing`) — is a field of the model, as its name, not a property: it cannot be
  removed or renamed. It decides what the parts list counts of it
  ([Parts list](../ui/parts-list.md#rows)): a hardware slide, a module of parts in several
  materials, is one article; the room's walls, drawn to work around them, nothing. Chosen in
  the entity info (`Operation::SetSource`; never the model's), kept by the copies of the
  component. The paint tool and the materials are not concerned: what is inside an article or
  an existing component is painted and seen as anywhere else.
- Its **description and URL**, OpenCutList's — what it is in the user's words, where it comes
  from — are optional (empty: none, nothing in the file), set together
  (`Operation::SetComponentNotes`, trimmed; changes in a row to one component one step), kept by
  its copies (made unique, stretched). Edited in its box ([A part's
  box](../ui/parts-list.md#a-parts-box)).

## Occurrences and transformation

- An occurrence carries **T = translation + rotation + optional mirror** (determinant ±1), its
  occurrence name and whether it is **hidden** ([Interaction](../tools/interaction.md)). Moving or rotating only changes T: instant, no kernel,
  no remeshing, no drift of the geometry.
- **T is never baked into the B-rep.** Booleans and stretches work in the part's frame,
  the other operand brought in by the relative transformation; export applies T on the fly.
- **No scale in T.** Scaling (uniformly) changes the dimensions, hence the part: it is a
  geometry change. **Non-uniform scaling is forbidden** everywhere: it breaks circles,
  inferences and dimensions.
- The **mirror stays in T**: a part and its mirror image remain the same part (the cut list
  tells them apart, a row per hand, unless the part is declared symmetric:
  [Parts list](../ui/parts-list.md#rows)). **Why:** SolidCore applies a
  mirror, alone or with a rotation, to every geometry (planes, cylinders, spheres, cones, tori,
  intersection curves), flips the faces correctly, and the mirrored solid then serves as
  target and as tool alike; cutting then mirroring = mirroring then cutting
  (`crates/kernel/tests/kernel/part_model.rs`).

## A part's axes

- The part's frame is the one its bodies are placed in: the length — **the part's main direction**
  (the grain, for wood; no separate property) — runs along the red axis. The cut-list dimensions are
  read on the bounding box of the part's **final** B-rep in this frame ([The cut list reads the
  final](bodies.md#the-cut-list-reads-the-final)) — its **exact** box, which only the kernel
  computes (`Solid::bounds`): the record's vertices miss curved faces (a cylinder has one vertex per
  circle, a torus none). The worker gives it with each display (`Display::bounds`), the scene keeps
  it per solid (`DisplayScene::bounds_of`), for the shapes and the open part's bodies. It is
  SolidCore's tight box (its loose one should the tight one fail).
- Tools working on a part use its axes; elsewhere, the context's.
- The part's axes are independent of its bodies
  ([Bodies placed in the part's axes](bodies.md#bodies-placed-in-the-parts-axes)).
- **`Operation::ChangeAxes { component, axes }`** gives a part or a module new axes, nothing
  moving in the world: its occurrences, bodies or children, guides, stretch settings, the views
  of it and the dimensions on it are brought into them; `axes` is a direct rigid transform, the
  model's root refused ([decision 0054](../decisions/0054-changing-a-components-axes.md)). A
  module's parts keep their axes. The tool: [Reorient](../tools/reorient.md); the parts list changes
  them too, and says when they look wrong ([Orientation](../ui/parts-list.md#orientation)).
- **Parts a tool draws are born oriented** (`Operation::DrawPrimitive`), by OpenCutList's rule: blue
  across their largest faces, red along their longest edges, oblique on a slanted prism (decision
  0054); the profile stays the outline drawn, a tall shape's body placed. Imports, copies, pastes,
  booleans and stretches keep the axes they have.

## Machinings and the recipe

A machining is a negative body of its part ([Bodies](bodies.md)):
`Part = (∪ positives) − (∪ negatives)`.

- A part is **a recipe**: its bodies. The **final B-rep** is computed by the kernel
  (asynchronous, [The kernel](kernel.md)) and cached (`Part::shape`, saved with the file;
  absent when the part is its single positive body, unplaced: no kernel); it is never the
  source.
- **The order of bodies does not matter** (a set, for the user), the computation can be
  incremental, and a failing machining is isolated and reported without blocking the others.
- **Computation: successive, incremental subtractions.** **Why:** measured (board − n holes,
  dev build), joining the tools first then cutting once is not faster (50 holes: ~0.4–0.8 s
  either way). Adding machinings = subtractions on the cached final; removing or moving one =
  computing the part again from its bodies (`Document::recompute`).
- **Measured failures**: a tool outside the blank, flush with a face, touching an edge or
  tangent does nothing abnormal; a tool that swallows the whole shape leaves the part empty
  ([Empty parts](bodies.md#empty-parts)).
- **The recipe task** (`Task::Recipe { base, positives, negatives }`): the union of the
  positives minus each negative, every input placed by its transform, then joined to `base`
  when given (positives added to a part as it is); a boolean that fails is skipped and
  reported by its index (positives then negatives, one list), the others still done — the task
  never fails on a tool. Removing or moving bodies computes the part again from its bodies;
  copying them adds only the copies to the shape as it is. The failed bodies are kept with the
  shape (`Part::failed`, the same cache, saved with the file) for the interface to show. In
  the web worker a kernel panic still aborts the whole job ([The kernel](kernel.md)): only
  failures SolidCore reports are isolated there.
- **One kernel session**: the recipe's steps run in one SolidCore session, the shape read back
  to a record only at the end. **Why:** a shape between two steps may be one SolidCore writes
  to a record but refuses to read back — two blanks touching along an edge only until a third
  fills the corner (« a sheet touching itself along an edge »): step by step, the third blank
  would fail for nothing. A boolean consumes the shape, so a failing step is marked and the
  session starts again without it (one more session per failure); should the final shape not
  go back to a record, the recipe runs step by step (`recipe_stepwise`). Fewer conversions,
  too: one per input and one at the end, instead of two per step.
- Low level: the tool is **any B-rep**, placed in the part's frame. Not yet: machining types
  (hole, groove, mortise…) generating that tool from their parameters (a proposal:
  [Procedural parts](../decisions/0007-procedural-parts.md)).
- **Links**: each body has a `source` (`BodySource`): `Local`, or `Linked` to the
  final solid of another part, by a link its module holds ([Links](bodies.md#links)).

## Copies and propagation

- **Copying an occurrence creates an occurrence of the same part**: "Leg ×4" (the count is in
  the entity info, not in the navigator), counted without guessing anything, without thinking of "making a component" before copying.
- A **change to the part** (geometry, bodies, properties) affects **all its occurrences**
  or **only this one**: the **scope** (`Scope::All` / `Scope::This`), an option of the tool
  (option bar, [Application interface](../ui/interface.md)), "all occurrences" by default,
  remembered per tool. It follows the solid operations of Smart Reshape (OpenCutList,
  `common_solid_boolean_apply_worker.rb`):
  - **all occurrences** (OCL's `make_unique: false`): the part is changed in place, and all its
    occurrences — including those seen through copies of a module — show the result. The
    operation is computed in the frame of the clicked occurrence;
  - **only this one** (`make_unique`): only the clicked object changes. Along its path, top
    down, each module shown elsewhere becomes a separate module, then the part becomes a
    separate part (`Document::separate`); the other occurrences are never touched;
  - when an operation has **several targets** (Stretch, [Stretch](../tools/stretch.md)):
    occurrences of one part that the operation leaves identical in their own frame keep a
    single part; if they diverge, they become separate parts even under "all occurrences",
    since the part cannot hold two results (OCL's rule).
- **Propagation is visible**: the number of occurrences affected in the option bar (« Tous les
  exemplaires ×4 »), the other occurrences of an open part marked `Related`
  ([Opening a part](opening-a-part.md)). "Make unique" is **« Faire une pièce à part »**
  (`Operation::MakeUnique`); on a module it copies its first level only (its
  sub-modules stay shared).
- **No scope for a part placed once**: the choice is left out of the bar when
  the part aimed at (the open part, the boolean's target or the part hovered, Stretch's single
  target) has one occurrence — both choices are the same, `Document::separate` copying nothing
  —; nothing aimed at yet, it shows, to be set beforehand. Its hidden value stays as saved
  (harmless), and Tab finds no choice to switch.

## Ids, paths, context

- **Stable `u64` ids**, drawn from one counter (`next_id`). Those of components are unique in
  the document; those of **occurrences** are unique **within their module**, those of
  **bodies within their part** (groups included): a copy of a component ("make a separate
  part", scope "only this one") keeps the ids of its occurrences and of its bodies, so that
  paths, the context and the selection stay valid. A body is named by `(part, body id)`. A
  path is always resolved from the root. An operation designates a face by
  `(part id, face index in the final B-rep)` — enough in direct modelling, since the operation
  applies at once.
- **Occurrence path** (`EntityPath`): an entity of the scene is designated by the path of
  occurrences from the root; its world transformation is the product of the T along the path.
  In a part, `EntityPath::composition` names the composition of bodies open, if any
  ([Compositions](bodies.md#compositions)).
- **Active context**: the module being edited, and the path leading to it.
