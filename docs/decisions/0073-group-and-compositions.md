# One action « Grouper », what it makes named by what it holds

- Status: accepted (2026-12-04; built)
- Design: [Bodies](../model/bodies.md#compositions), [Drawing](../ui/drawing.md#compositions),
  [Interface](../ui/interface.md#icons), [File format](../io/file-format.md#revisions)

## Context

« Éclater » was one action whatever was selected (an assembly put in its context, a group of
bodies undone in an open part), but making them took two buttons: « Créer un assemblage », and
« Grouper les corps » in an open part — « Créer un assemblage » grouping the bodies too there,
under a label saying otherwise. The drawing had its own pair, « Créer une composition » and
« Éclater ».

The noun « groupe » was wrong besides: a SketchUp group is unique, with no definition shared,
while in Skraft everything is a component — a group of bodies has a definition its copies share
and is made unique as a part is ([0024](0024-body-groups.md)).

## Decision

- **One verb pair, everywhere**: « Grouper » (G) and « Dégrouper » (Group, Ungroup), one command
  each, in the model (`edit.group`, `edit.ungroup`) and the drawing (`drawing.group`,
  `drawing.ungroup`). The verb tells the gesture, not what comes of it.
- **What it makes is named by what it holds**: parts give an **assembly**, the bodies of an open
  part a **composition** (of bodies), elements on a sheet a **composition** (of elements). The
  toast and the naming dialog say which. No object is called « groupe ».
- **« Sortir de la composition »** leaves the ribbon: it applies to bodies only, which a button
  among the assemblies' did not tell; it stays in the navigator's menu on a body and the palette.
- **The icons are a pair**: three squares in an L touching, the same squares apart; the model's
  and the drawing's alike.
- **The code follows**: `Operation::{Group, Ungroup, GroupElements, UngroupOccurrence}`,
  `BodyComposition` (`BodyDef::composition`, `is_composition`, `Nature::Composition`,
  `EntityPath::composition`), the drawing's `ElementComposition`; the control protocol's
  `open_composition` and nature `composition`. A file's `group` becomes `composition` by the
  format's revision 3. The kernel keeps its CSG vocabulary (`TreeNode::Group`).

## Alternatives

- **« Composer » / « Décomposer »**: the converse pair is clear, but « Composer » making an
  assembly matched its result less than a neutral verb does.
- **« Combiner »**: right for bodies, a boolean; wrong for an assembly, which fuses nothing.
- **« Composé »** for the bodies' object: too close to « composant » spoken.
- **One label changing with the context** (« Créer un assemblage » / « Grouper les corps »): a
  button whose name changes misleads more than one verb does.
- **Isometric cubes for the icons**, joined then apart: the cubes apart were too small to read
  at the ribbon's size.

## Consequences

- The command ids changed: a shortcut a tester set on the old ones is lost (test builds).
- A control client reading `open_group` or the nature `group` reads `open_composition` and
  `composition`.
- Older files open through the revision step; older journals naming the old operations no
  longer replay.
