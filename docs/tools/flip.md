# Flip

« Retourner » turns occurrences over in place, after OpenCutList's SmartAxes « Retourner »
(`SmartAxesFlipActionHandler`): each placement multiplied by the reflection across a plane
through the centre of the box, normal to one axis. Only placements change
([Data model](../model/data-model.md#occurrences-and-transformation): the mirror stays in T);
no definition, no kernel job. In the « Manipuler » group, after Rotate
(`crates/tools/src/tools/flip.rs`).

## What it acts on

- **The selection** when there is one (picked as the copy tools pick, [Selection](selection.md)):
  occurrences of the active context, parts at any depth (« Pièces »), or the open part's bodies,
  with the guides selected. A click anywhere flips it, then lets it go (OCL's `_restart`, as
  the copy tools): the tool goes on as with nothing selected. Esc lets it go unflipped.
- **Else what is under the cursor**, which a click flips without selecting it (OCL's: the
  hovered part, the tool restarting at once). Shift clicks and rectangles gather a selection.

## Options

- **Direction** (saved): red, green, blue — the axis normal to the plane. The arrow keys choose
  it (→ red, ← green, ↑ blue: `Tool::takes_arrows`, they lock no axis here), Tab the next one.
  In « Exemplaire » axes they read as the part's dimensions, OCL's « Lo », « La », « Ép » (a
  part's length, width and thickness lie along its red, green, blue axes).
- **Axes** (saved, the handle's key, [Copy arrays](copy-array.md)): « Modèle », « Contexte »
  (the default), « Exemplaire ». In the model's or the context's axes, one plane through the
  box of the whole selection: it flips as a block. In « Exemplaire », each occurrence (or body,
  or part at any depth) flips about its own centre in its own axes; the guides selected stay.

One click is one undo step (a `Batch` of `Transform`s for several planes), labelled
« Retourner » (`operation.flip`: a `Transform` whose matrix mirrors).

## What it shows

The plane (OCL's): the box's section through its centre normal to the direction, 50 pixels past
the box on every side, filled in the axis colour at 30 % and outlined in it; the box dotted
when the target does not fill it. No axes arrows: the copy tools draw them for the way the
copies go, the plane already says the direction here. The icon and the cursor's badge are the
copy tools' mirror option's (`options/mirror.svg`).

## Why

- **A tool of its own, not a mode of Reorient** as in OCL: Reorient changes a definition's axes
  and nothing moves in the world; Flip moves one occurrence and never touches its definition.
  Its direction option would also be a choice inside a mode.
- **No copy**: Copy along a line's mirror option makes the mirrored copy, the original staying
  ([Copy arrays](copy-array.md)); a second way to do it would only differ by its key.
- **The arrows choose the option** rather than lock an axis: the direction is the tool's only
  gesture, and a lock left on would hide the option's value.
