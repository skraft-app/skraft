---
status: built (« Trancher », « Panneauter »)
code: [crates/model/src/generators/, crates/kernel/src/slab.rs, crates/kernel/src/paneling/engine.rs, crates/model/src/ops/solver.rs, crates/tools/src/editor/node_menu.rs, crates/tools/src/tools/kit/generator.rs, crates/tools/src/scene.rs]
---

# Generators

A **generator** makes several parts from one shape, and keeps what it made them from and how:
its **source** and its **parameters**. Changing either remakes the parts, which keep what is
their own (machinings, rounds, names). « Trancher » is the first kind
([Slice](../tools/slice.md)), « Panneauter » the next ([Paneling](../tools/paneling.md)); the
frame is the generators', any kind of them, a kind bringing only its parameters, the keys of
the parts it makes, how it computes one, its tool and its texts. Why, and what it must carry
next (OpenCutList's SmartBuild, SmartJoin):
[0078](../decisions/0078-generators-parts-made-from-a-source.md).

## The model

```
Document  { components, …, generators: Vec<Generator> }
Generator { id, name, named, source: Arc<Part>, kind: GeneratorKind, outputs: Vec<GeneratorOutput>, in_place }
  kind = Slice    { frame, cuts: Vec<Bound>, dropped: Vec<u32>, reuse }
       | Paneling { faces: Vec<FaceTag>, thickness, outward, joint, joints, reuse, mirrored }
GeneratorOutput { key: OutputKey, part, body, frame }
  key = Rank(u32) | Face(FaceTag)
ComponentOccurrence { …, key: Option<OutputKey> }
```

- **The parts made carry it together**: no module holds a generator; it lies in the document,
  lives while one of the parts it made does, and goes with the last (`settle_generated`, an
  output chained to a generator gone going too). The module its gesture made is a plain one,
  ungrouped or made unique without touching it.
- **The source is the generator's own**: the content of the part it was made from — its body
  definitions and bodies, the whole tree with its machinings and nodes —, no part of the model.
  It is in no parts list, cutting diagram or export, has no occurrence to hide or purge: it lives
  and goes with its generator. `name` and `named` are the part's it consumed.
- **Each output is an ordinary part** whose root holds a positive **generated body**
  (`BodySource::Generated`, the output's `body`): its solid the cache of what the generator
  computes for its `key`. Above it, the part keeps a tree of its own; the generated body is its
  past, the generator that body's.
- **Keys are stable**: Slice's are the ranks of its slabs in its cuts, not their positions — a
  slab `dropped` has no output (« Rogner », one side kept); Paneling's the names of the source's
  faces it lines.
- **Each key keeps its frame**: where its generated body's own axes lie in the source's, those
  its generator built its solid in (a panel's; a slab's, the source's or those of the part whose
  place it took). **Where the part's axes lie** for it is read from the part
  (`Document::placement_of`): the frame, the part's placement of its generated body undone —
  through a composition holding it, and, chained, in the source of the generator its part is.
  What gives a part other axes (« Réorienter ») brings its generated body into them as any body,
  knowing nothing of generators; the part keeps that orientation relative to its key's frame
  ([0085](../decisions/0085-generators-keep-their-frames.md)).
- **Several keys may share a part** (equal panels, equal slabs): one part, one generated body
  definition, each key its frame. An occurrence of a part made for several keys says the one it
  places (`Occurrence::key`; none: the part's first).
- **Chained**: an output's `part` may be another generator's id — the part made was consumed by
  that generator and now lies in its source (a top sliced, a slat sliced again). The module that
  generator's gesture made stands where the part made was: for the first generator it stands
  for that key (`Document::standing_for`), so a module whose every part was consumed so still
  belongs to its generator (`Document::module_generator`) — opened on one of those modules, the
  source standing in the stead of all it holds (`Scene::replaced`, the others hidden with what
  they hold, `show_generator_source`); its source entered two sources deep
  (`Editor::source_entry_at`, [Reaching the source](#reaching-the-source)).

`GeneratorKind` (`keys`, `check`, `twin_key`, `module_name`) and its update
(`update_slice`, `update_paneling`) are all a kind adds; the rest is shared. Its update computes
each key's solid, the axes a part of its own gets for it and the earlier keys it may equal
(`KeyMade`); what becomes of the key's part — its own, shared with an earlier key's, split from
it, chained — is `Document::settle_key`'s, the same for every kind.

## Making and changing them

- **`Operation::Generate { targets: Vec<(EntityPath, GeneratorKind)>, scope }`** makes a
  generator on each part a path leads to — one for the occurrences of a part made alike, its
  twins ([Twins](twins.md)), the parts taken but not changed (`kept`) keeping their shape. The part is **consumed**: its content becomes the
  source, and a module **named after the kind**, automatic and numbered (« Tranchage#1 »), takes
  its place — that occurrence (`Scope::This`) or all of them (`Scope::All`) —, holding the parts
  made, numbered after the source (« Plateau#1 », « Plateau#2 », automatic when its name is).
  The part goes when no occurrence is left. The parts made take its material, finish and
  properties.
- **A generator making one part makes it in the part itself** (`generate_in_place`;
  « Rogner »): no module, nothing replaced; the part keeps its id, name, occurrences, material
  and finish, its content becoming the source, its root the generated body. With `Scope::This`
  a part placed elsewhere too is copied for that occurrence first (`separate`). It says so
  (`Generator::in_place`): no module stands for it — one holding its part alone may be the
  user's group —, which a part made consumed so moves by (below).
- **`Operation::SetGenerator { generator, kind }`** changes one, of its own kind: an
  output whose key stays keeps its part (its machinings, rounds, name) — and a generator
  making one part before and after keeps it whatever its key (« Rogner », the other side
  kept) —, a new key makes a part
  placed beside the first part made, at each of its occurrences (`placements_of`, OpenCutList
  laying its pieces beside the part), a key gone takes its part out of the modules placing it.
- **`Operation::Detach`** (« Détacher », the part made's right-click menu): the generated body
  becomes a plain body, its link gone — OpenCutList's one-shot result. Its key stays in the
  generator's kind, listed **detached** (`Generator::detached`): it still shapes the others (a
  panel's face their joints, a slab's planes theirs), but is made no more, even when the
  generator is changed and validated again; « Panneauter » open on it does not draw its panel.
  A key taken out of the kind leaves the list, and is made again when put back. A slicing's
  key is a slab's rank, which planes added or taken shift: when its planes change, the slabs
  detached are those of the new slicing lying wholly within the old detached ones, resolved on
  the source as it is (`detached_slabs`; a slicing turned, another frame, keeps none) — a
  plane added before one or within it never makes a slab over its part. « Panneauter » open
  draws a detached face's dot hollow and crossed, a tip over it (`tool.paneling.say.detached`);
  « Trancher » open, a hollow dot, crossed, before a detached slab's length, which stays where it is as
  the cursor comes (`PreviewLabel::stays`) and says its tip hovered
  (`Document::slabs_detached`, `tool.slice.say.detached`). *Why*: a key
  merely dropped from the outputs was made again over the part detached at the next
  validation, and taken out of the kind it would change the others' joints.
- **A part made flattened with what it holds is detached** (`settle_generated`, `let_go`, which
  « Détacher » uses): its generated body is gone in the result, and a generator naming a body no
  longer there would leave a file refused. So is a source flattened whose generated body another
  generator made. Taken away or out of the part under a node over it (a round on a panel), the
  generated body is refused as it is alone (`Refusal::GeneratedBody`): detach first.
- **A part made made unique** (« Rendre unique ») is separated, not detached, when it is shared
  by several keys and no other occurrence stands for the key its occurrence does: the copy takes
  that key, still made (`made_unique`), as a panel no longer equal gets a part of its own. Else
  — a key is one part — the copy is detached. So does every gesture under « Celui-ci » that
  copies a part made (`separate`: painting, adding a body, a round…).
- **A module made unique** places the same parts made: they share their generator. Parts made
  pasted keep their shape, not their generator. A file read checks the generators (an output
  at least, each made or chained, the source sound, keys within the kind, ids apart from the
  components': `FileError::BadGenerator`).

## Taking one away

**`Operation::RemoveGenerator { generator, at }`** (« Retirer le panneautage », its kind's words)
undoes a generator long after it was made: its source is a part again, where its pieces were.

- **All that comes from it goes**: the parts it made, the generators chained on them, at every
  depth, and what was added to those parts (`Document::made_on`). A generator before it stays:
  a panel sliced, its slicing taken away, is the paneling's panel again.
- **A part detached stays**, no longer the generator's; a warning counts them
  (`Warning::DetachedLeft`).
- **The source comes back as it is now**, edited since or not, under the name it had, with its
  own material and finish.
- **As many sources as were laid**: the most occurrences of one same piece, whether their module
  was copied, ungrouped or grouped again, each [where it lies](#where-the-source-lies).
- **The module its gesture made gives its place to the part**, its occurrence kept — unless the
  user named it, or it holds something else, guides or links: then the source lies in it.
- **« Rogner »** (`Generator::in_place`): the part keeps its id, name, occurrences, material and
  finish, its content the source's again, in the axes it has now (`Document::made_itself`).
- **A piece given back shares its equals' part again** (`Document::given_back`): two sides, one
  part, one of them sliced: that slicing gone, one part again, under its name — « Réutiliser
  les pièces » on, both as made. Changed meanwhile, it keeps its own: sharing would lose the
  change.

*Why* named after the tool: « Rétablir la pièce source » did not say what goes. *Why* no
question asked: the entry's tip counts the parts that go, and one undo brings them back.

## Where the source lies

Each piece of a source says where that source lies, its own placement undone
(`Document::source_for`); moved aside, it says wrong. The source lies **where the most pieces
agree** (`generators/places.rs`), that of the piece asked from only among equals (two slabs, one
of them moved: nothing says which). Three features read it:

- taking a generator away (`Document::source_places`), over the whole model;
- opening it (`Document::source_seat`), among the pieces of the same module: opened from a panel
  moved aside, it opens on the first of those that were not. A whole copy of the pieces keeps its
  own place; one piece copied alone does not;
- opening its source, by any way in (`Editor::seated`: the menus, a double-click, a row of the
  navigator): through a piece that was not moved, at every depth for generators chained. Closing
  the source leaves that piece open, not the one clicked.

*Why*: opened from a panel moved by 30, « Panneauter », or the source, showed the whole carcass
30 off.

## Recomputing

`Document::update_generators`, in the operation's job (one step of undo): the generators whose
source changed, in dependency order (an output that is another generator's source before it),
each output's solid computed (`GeneratorKind::solid`) and given to its generated body
(`renew`), which recomputes the compositions and nodes holding it, innermost first.

- **Paneling's panels are made together** (`Document::update_paneling`): they depend on one
  another (their order, their joints). Each key is a kernel task (`Task::Panel`,
  `crates/kernel/src/paneling/`) building its key's panel of the whole paneling — computed once
  for all the keys of a job (`PanelSource`) — in its own axes, telling where they lie in the source (`PanelMade::frame`) and which of its
  candidates it is equal to. A key new (not in the generator before) and asked to share
  (`reuse`) has the earlier keys as candidates and, equal to one, shares its part — its own,
  plain and new, gone; a key sharing a part has its first as its candidate and, no longer
  equal, gets a part of its own (`split_part`): the part it would get is computed in both passes
  of the operation (`member_part`), so they record the same tasks — the first pass not knowing
  whether it is still equal, the second computes it when it is too —, and kept in the second
  only when it is not. A face gone gives an empty panel, its frame kept (the kernel's are the
  source's axes then). A source remade in the same operation (a taper or a round in it changed
  through a part made) names its faces from that task's map, under its body's id as the source
  named them when the keys were taken (`slab_names`): otherwise no key would match, and every
  panel would come out empty.
- **Each key's placement changed moves the occurrences standing for it** (`move_made`): by the
  placement read before undone (in the part it was made in) and the one read after (in the part
  it is made in now) — for a key chained (its part consumed by another
  generator), the occurrences of the modules placing that generator's parts
  (`modules_of_generator`): a panel panelled again moves its panels with it; that generator
  made in place, its parts themselves, the change brought into their axes, their placement
  undone then done again (`move_in_place`, through the generators chained in place in turn): its
  source stays where it is, as the source opened through them. A key chained and
  shared with an earlier one (equal panels, one part, panelled again) gets a copy of the
  generator chained to it (`split_chained`: its parts and the modules standing for that key
  copied), its source this key's panel: tried in both passes of the operation, which record the
  same tasks, and undone once all is made when the second pass finds it equal after all
  (`TriedSplit`, `undo_split`) — the copy's parts computed for nothing then; a stretch
  reaching a part made reaches its source in the
  source's axes (its own undone by its placement).
- **A part made whose axes turn in its panel's plane keeps its bodies turned alike**: its key's
  frame turned about its blue axis (a panel's face's longest edge another, after a thickness or
  a stretch), what the part holds besides its generated body is brought into the new axes by
  that turn alone, about the part's origin (`Document::turn_content`, what « Réorienter » does
  to a component's content), its generated body held where it was: once its occurrences are
  moved by its key, it keeps its orientation on the panel and follows the panel's origin as
  before. Only that turn (`turn_about`): the face tilting (a taper's slope changed) carries the
  part's bodies with it, a hole square to the panel stays so. The turn is known only once the
  kernel gave the panel's frame: the operation turns nothing, and leaves the turns found
  (`made_turn`, `MadeTurn`) to the operation following it, in its undo step
  (`Operation::FollowMade`, `Document::turn_made`, the parts computed again;
  [0092](../decisions/0092-an-operation-s-second-pass-checks-its-calls.md)). For a part of its
  own, its key first, its generated body not in a composition, still there once all is made;
  not for a split part, nor for a chained one.
- **The machinings linked to a part made again are built by the operation following too**
  (`Operation::FollowMade`, `MadeImprint`), the part made being their source or their receiver:
  whether equal panels still share one part, and where each lies, are known only once the kernel
  answered, so the first pass would ask for other machinings than the second. The operation finds
  them (`Document::update_imprints`, given the parts `update_generators` made again), seats their
  links and leaves them; the one following turns the contents first, then builds them
  (`Document::build_imprints`).
- **Slice's slab** is a kernel task (`Task::Slab`, `crates/kernel/src/slab.rs`): what of the
  source lies between two bounds along its frame's Z, each `Bound::Open`, `At(z)` or
  `Extent { fraction, offset }` — a share of the source's extent the kernel reads itself, so a
  spreading over one part follows it when stretched. The slabs are made in order
  (`Document::update_slice`); with `reuse`, as Paneling's: when the slicing is made or changed, a
  slab whose part is untouched and its own alone shares the part of an earlier one equal to it
  (`Task::Congruent`, `Solid::congruent_to`, `crates/kernel/src/congruent.rs`: a proper motion
  only), untouched and alike (`untouched`, `alike`), its part gone — a part shared by several
  slabs goes so with all of them; a slab sharing a part, no longer equal to its first, gets one
  of its own (`split_part`), or, equal to an earlier slab of another part, goes into that one:
  the slabs leaving a part together share one again.
- **A panel shares an earlier one's part only when new**: its generated body still empty, its key
  not there before, and never with a key consumed by another generator, which has no part to
  share (`update_paneling`). *Why*: the panels of a generator just copied hold their bodies and
  what was added to them; taken for new, a plain side would get the hole drilled in its equal.
- **Equal parts** (« Réutiliser les pièces », `crates/kernel/src/congruent.rs`): a part laid on
  another, its points one to one (`superposes`), the motion kept OpenCutList's (`Best`: a kind's
  own preference, then the nearest a translation). What is compared is each kind's: a slab, an
  exact solid, by its vertices, edges (circles by centre and radius), faces' kinds and volume, to
  1e-5 mm, never mirrored (OCL's slice); a panel before it is built, by its polyhedron and points
  of its arcs, to the paneling's 0.01 mm, mirrored when « Pose en miroir » asks, its front face
  kept outside first. *Why*: a panel's exact solid costs up to hundreds of milliseconds along an
  arc, its polyhedron a millisecond, and only the key's panel is built.
- **A key given a copy of the part it shared** (« Celle-ci » on one of equal slabs, « Rendre
  unique »: `made_unique`) keeps its shape, equal: nothing is made again. The faces of its
  generated body take the names its own key gives them, matched by where they lie
  (`take_own_names`, `Solid::faces_on`), and with them what is over it: the edges a round took,
  a taper's faces. *Why*: made again, a round just put on it would be asked twice, the second
  time without its edges, which the first pass does not know; left with the names of the first
  slab, whose end is the source's where its own is a cut, it would lose them at the next change
  of the source.
- **The parts made are numbered again** (`renumber_made`, OpenCutList's `_name_pieces`) in the
  order of their keys, from the first number free for all — the part consumed no longer holding
  one —, a part renamed keeping its name: when the generator is made or changed, or a key split
  from a shared part, whatever its kind. A generator making one part (« Rogner ») leaves its name.
- **The faces are named**: the slab is a named recipe, the source's faces keeping their names
  under `SLAB_SOURCE`, its two cuts the caps of a box under `SLAB_CUT`. Laid in its
  part's axes (`Task::Transform`), it keeps them, its faces in the same order. The generated body keeps
  that face map (`kept_faces`), so a round, a chamfer or a taper over it finds its edges again
  when the source changes. The source's faces are always named as a part of several bodies
  names them, under each body's id (`SlabNames`): `Leaf` for one leaf, named by the kernel on
  the solid itself — never a generated body, whose names are its generator's (a panel panelled
  again, a slab sliced again); `EarlierBody` for such a body remade in the same job, named by
  the map its task gives under its id; `Earlier` for a source computed in the same job, named
  by the map its recipe gives; else `Given`. Whether a slab is named never hangs on a solid's content, which
  differs between an operation's two passes ([The kernel](kernel.md)).
- **What was previewed is taken as it is**: a slab the tool previewed is remembered
  (`remember_slab`, keyed by the source, the frame, the bounds and the names) and reused by the
  operation, whose second pass takes what its first did (`FirstPass`, handed from
  `Document::prepare` to `Document::commit`): what is remembered or forgotten between them —
  another document's preview — changes nothing. So is a panel the preview asked of the kernel
  (`remember_panel`, keyed by the source, the names and its task but its candidates): which
  candidate it equals depends on the operation, so a panel with candidates still asks that of
  the kernel (`Task::PanelMade`, the paneling computed, the panel not built). The key's
  fingerprint reads the source's counts and vertices only: an entry keeps its source, and is
  taken only for an equal record (`same_source`) — a source of the same vertices but other
  curves (a bulge turned over keeps its ends) is another.

## The parts made

- **Their generated body follows**: drawn with its edges dashed, as a linked body; never moved,
  stretched, its sign changed, deleted (`Refusal::GeneratedBody`) nor taken out of its part.
  The modifiers — rounds, chamfers, tapers — take it as any body (`editable_by_nodes`), on the
  names its generator gives its faces.
- **Its name**: what its generator makes there (`GeneratorKind::body_name`) — « Tranche »,
  « Fragment » for a slicing with a side dropped (« Rogner »), « Panneau » —, automatic and not
  numbered, one to a part; the user may give it another. Settled by the document, which knows
  the generators (`Document::settle_generated_names`), not by its part
  ([Automatic names](bodies.md#automatic-names)): a slicing that drops a side or no longer
  does renames it. *Why*: the body is not the source, which lies under it in the navigator,
  named as the part consumed was; it is the share of it that part got.
- **Stretched, they stretch their source, image by image**: the parts of one generator a
  stretch reaches side by side — at most one occurrence of each of its keys among the
  occurrences of one module — are an **image** of it (`made_images`, `MadeImage`): a module of
  slabs is one, a trimmed leg placed four times four. An image a cutter crosses is left where
  it is (its members' fate: following, [the plan](../tools/stretch.md#the-plan)) and its source is
  stretched, by the stretch the first of its members crossed sees (`stretch_made`); its parts
  follow, as the generator's planes decide — a slab no cutter crosses beside one crossed too.
  An image no cutter crosses keeps its source, its members moved as any occurrence. That
  stretch is the one the plan hands down: none within a module moved
  whole — it carries its parts, their source unchanged —, relative to its origin's move
  within one stretched. A module standing for a part made consumed by another generator
  (generators chained) counts as that part: passed by when crossed, only the outermost source
  stretched — its generator makes the generated body of the next source again, which carries
  that module where it goes. *Why*: stretching the inner source, a generated body, or moving
  the module would move its panels twice; and a part placed away from its source (copies of a
  trimmed leg) passed by would stay behind its section.
- **One source per change, as a component's**: the images taking the same change of the
  source (what the stretch does to its pieces, up to a move: [Twins](twins.md#what-makes-two-changes-the-same))
  share one, stretched relative to its anchor as a component is, each image's parts moved by
  its anchor's move and by how far its first piece moves past the first image's (two sets of
  slabs side by side, each widened by a cutter of its own: one source; a source moved within
  its axes would leave its planes behind); where
  each change goes is the rule of [Twins](twins.md), at the generator: under « all
  occurrences » the change most images take is made in place, the others on copies of the
  generator — every change on a copy when an image is only moved, which keeps the source as
  it was; the parts of a source changed in place the stretch does not reach move as far as its
  anchor, in their own axes, as a component's occurrences the walk does not reach
  (`shift_unreached`, [Anchors](../tools/stretch.md#anchors)); under « Celle-ci » (`Scope::This`) in place only when it is the generator's one
  change and its parts are placed nowhere else (a module copied, made its own by the
  stretch). A copy (`copy_generator`) has the images taking it place its parts (a module on
  the way still shared copied onto them, `copy_module_onto`), its source stretched. *Why*:
  a table's legs crossed by a cutter on one side only must not lengthen those on the other;
  a module made its own would else still share its panels' source.
- **Stretched alone, a part of an image is detached**: an image is partial when another
  occurrence of the module holding it stands for a key of its generator it lacks — one panel
  of a carcass picked alone, one slab of four (`ImageAt::partial`, only among the occurrences
  picked: below, a module reached holds all its parts). So is an image whose member picked
  itself a cutter crosses along an axis its generator fixes (`ImageAt::fixed`,
  `GeneratorKind::fixes`): a panel's thickness, along its face's normal; a slab's length, along
  its planes' normal, unless an end of it is the source's and the other a fixed plane — the
  source stretched there would change it otherwise than pulled, or only move it (a panelling of
  one face, the part its panel, pulled across its thickness). Their members a cutter crosses
  are detached as « Détacher » does (the plan's `detaching`; in place: `detach`, its generator no
  longer making it; a copy: its generated body made its own, standing for no key) and stretched
  as any part, along every axis; the source, its other parts and the generator stay as they
  were. Its members no cutter crosses are moved. The tool says so at the grip hovered
  (`Document::stretch_warnings`, `tool.stretch.say.detached`), and, a source stretched, how many
  parts detached from its generator before stay as they are (`StretchWarnings::left_behind`,
  `tool.stretch.say.left_behind`: a part detached keeps no link to its generator, so it is
  counted, not shown). A module standing for a part made
  (generators chained) is never detached: its image follows its source. A part made that
  follows its source in one image and is detached in another (placed twice, the second picked
  partly) is detached on a copy: where it follows, the stretch reaches it unchanged, so its
  change is never made in place. *Why*: the source
  makes every part of the image, so stretching it for one changes the others (the top widens
  as a side is stretched) and does what the generator fixes, not what is shown (a panel pulled
  across its thickness only moves); a generator copied for some of its parts leaves the
  others made by it placed nowhere.
- **Its preview shows the source stretched**: in dashed wireframe (its shape only, not the
  parts it makes; the box where they were dotted) where each image a cutter crosses
  lies (`Document::sources_stretched`, the editor's `stretched_sources`), its members and the
  parts its generator made beside them the stretch does not reach hidden
  (`Preview::hides_deep`), since they all follow: neither drawn nor marked (the selection's
  mark would draw them as they were); the images only moved drawn moved. They come back once
  the kernel has made them again, the preview held until then: never their old size in
  between.

## Reaching the source

An operation on bodies reaches the source through a part made: the path enters the part made,
then its generated body, as it enters a composition (`EntityPath::composition`).
`Document::source_through` walks that chain — under nodes too — to the generated body, and
`apply_in_source` applies the operation to the source standing as a part of its own, then gives
it back and remakes the parts; `resolve_container` gives the source at the part made's place,
`holder_of` the whole source and the rest of the path in it: what an operation reads that works
on the tree, not on one composition — a node undone in all its copies
(`Operation::DissolveNode`), a body moved from a level to another
([Moving bodies](bodies.md#moving-bodies)).
Under « Celle-ci » (`Scope::This`), the source is first made that of the parts standing there
alone (`separate_source`): the modules on the way made their own and, another copy placing the
same keys, the generator copied for the occurrences of that image, as a stretch copies it, a
piece moved aside with them (`image_at`, `images_of`, one piece per key); then the source is changed whole. *Why*: separating the
part alone would leave the source's content in the place of one slab.
« Éditer la pièce source » opens it so: every tool of bodies works there (a machining, a stretch, its
profile, rounds), the selection kept on the source's bodies. Open so, the parts made in that
module are hidden — the one it was opened through (its shape), the others too (the editor's
`source_siblings`, in the preview's `hides`): neither drawn, picked nor inferred on, whatever
« Masquer le reste du modèle » says. *Why*: together they fill the source's volume, faded over
the bodies being edited, and tell nothing the source does not; as the generator open and a
stretch reaching them hide them. The grey box goes around the source in its own axes, where it
lies (the deepest source's, `context_bounds`), as with its generator open, not in the part
made's: a panel's axes turn with its face, a sloped one's would lean the box.

**Sources within sources** (generators chained: a panel panelled again): the path goes on, a
generated body in a source entering that one's generator's source, and so on
(`Document::sources_through`, the outermost first). Each level's generator is the one whose
output's part is what holds the body — the part, or the generator whose source it is — and its
source lies where the part made stands for its key: the generated body placed as its holder
places it, then the frame of its key undone — at the first level the key its occurrence stands
for, then the key the occurrence on the way standing for it stands for (the module where its
part made was, `key_on_path`); the frame, not the part's placement, which holds the generated
body's placement already ([0085](../decisions/0085-generators-keep-their-frames.md)). `resolve_container` gives the deepest source;
`apply_in_source` goes one level at a time, the source standing in the part's stead noted
(`Document::standing`, while the operation runs) so the next level finds its generator. Open so,
the parts hidden are those of the deepest generator and of the generators chained to it, in the
module holding the occurrence that stands for it.

## In the editor

- **Its tools take whole parts** (« Trancher », « Rogner », « Panneauter »): not offered in a
  part open, where tools take bodies ([Tools taking whole parts](opening-a-part.md#tools-taking-whole-parts)).
  *Why*: a generator consumes a part whole, never some of its bodies.
- **The menu**: a double-click on a part made opens it as any part; in it, a double-click on
  its generated body opens a menu as a body node's (`NodeMenu::generated`): « Modifier le
  tranchage » (its kind's words) and « Éditer la pièce source <its name> » — the name said only
  when the user gave it.
- **The object's menu** (a right click, on a navigator row or in the view,
  [Object menu](../tools/interaction.md#object-menu)) has the same two entries on a part made, and
  « Retirer le tranchage » between them ([Taking one away](#taking-one-away)), wherever
  it lies (`Editor::edit_generator_at`, `Editor::edit_node_at`): its context edited, any part,
  node or generator open left. On a module whose parts one generator made all (the module
  « Trancher » made, `Editor::generator_at`), the same, open on its first
  part; on a generated body too, its own generator opened even deep in another's source
  (`Editor::edit_generator_for`): on the deepest occurrence on the way standing for one of its
  keys, else, the generators chained in place (a panel panelled again on one face, one part
  standing for both), on the one standing for it through them, its source placed by their
  placements undone in turn (`Editor::standing_on`, `Document::source_for`); a node's two ways
  in likewise (« Modifier l'arrondi », « Éditer le corps »). *Why*: the double-click needs the part made drawn — one whose key the
  source can no longer make (a panel whose face is gone) is empty in the view, its row the only
  way to its generator. « Détacher » is on a part made and on its own generated body, not on one
  deeper, in a source: the part it made was consumed. Never « Rompre le lien », which would leave
  the generator making a body no longer its own (`Operation::Unlink` leaves a generated body).
- **The generator open** (`GeneratorEdit`, `Editor::edit_generator`): a state of the editor,
  not of a tool, as a node open. Only its kind's tool works in it, at its last step (Slice: its
  planes); its source shown, the parts it made hidden, the rest of the model faded, the grey box
  around the source. Changes are **pending**: a click off the grey box or Enter applies them in
  one step (`SetGenerator`) and leaves it; Esc, at the tool's first step, or another tool gives
  them up. So does an undo, and only that, while changes are pending (`generator_pending`, the
  history untouched, its tool started again on it): a second undo undoes the last step. An undo
  or a redo of a step (`Editor::settle_generator_edit`) gives up changes pending too, the
  generator staying open while the part made it was opened on still stands for it, its source
  where that part is now; else it is left.
- **The source stands in the stead of the part made** it was opened on — the one clicked, or,
  that one moved aside, one that was not ([Where the source lies](#where-the-source-lies)) —, at the same path
  (`Scene::stand_in_at`, its solid under `SOURCE_KEY`): drawn, picked and inferred on; that part
  is left out wherever it is looked up by path (`Scene::replaced`: shown, inferred on, its mesh,
  its bounds), and the tools' shared box measures the stand-in (`Cx::placed_shape`), whatever
  the tool.
- **Left validated**, what its tool shows it will make (`Preview::outcome`: the shapes it
  previews, what it shows and hides, not its gestures) and the stand-in are held until the
  kernel has made the parts (`held_generator`): the old parts are never shown meanwhile.

## In the navigator

- **The generator is the past of the parts it made**: the row of a part's generated body is
  its generator — its kind's tool's icon, one piece filled, its name —, unfolded to the source's tree (its bodies,
  machinings, nodes). A click on one of the source's bodies opens the source with it selected.
  The generator has no row of its own: deeper in the tree is earlier in the history.
- **Its icon is its tool's, one piece filled** (`piece_icon`: a panel, a slab, the side kept), on
  the body, on the part made and on its tag in the view: the drawing says the tool, the piece
  filled « this one ». *Why*: as « Empreindre »'s, whose filled part says which end of the link.
- **Violet says generated** (`source_ink`): the body's icon; unfolded, the source's rows on a band of a violet tint, a dashed rail
  down its left (`Band::Source`, `source_rail`; one rail for each source within another): what
  is changed there is shared. Its sign is disabled, a padlock on its corner. *Why*: the body
  looked like any other, and its source's bodies like the part's own.
- **The body's tip** (`source_tip`) says one idea a paragraph: what it is generated from; how many
  parts the source makes, all remade with it; that machining the part leaves the source as it
  is, and detaching makes it independent. *Why* the count is there and not on the row: it is the
  source's, and read on the body's row as what the body holds.
- **A part made** has its generator's mark (the same icon) left of its eye, in the same violet
  ([The navigator](../ui/interface.md#navigator)); its tip says what it is, its generated body's
  name, and names the source when the user named it (« Pièce générée (Panneau) à partir de la
  pièce source <Caisson> »), else not.

Not yet: new keys told rather than made when a source changes; what
becomes of the links imprinting the part consumed or imprinted in it; whether the parts made
keep following the source's material.
