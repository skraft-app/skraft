<!-- src: 847b1f0e0419 -->
# Slice

<!-- src: c52169ae72b4 -->
“Slice” cuts parts by parallel planes and keeps every piece: slats in a tabletop, a panel in
pieces. To keep one side only, see [Trim](trim.md). The pieces stay tied to the original part,
which becomes their source part: you can still move the planes, or change the source, and the
pieces follow.

<!-- src: 8a8b2ab63116 -->
Where: the “Build” tab, the ▾ menu of the “Reshape” group. No shortcut by default.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: 9cbf13184be1 -->
1. Click the name of the “Reshape” group to open its menu, then choose “Slice”. Its pin adds it
   to the group's buttons.

<!-- src: 3ed006a66c71 -->
   ![“Slice” in the menu of the ribbon's “Reshape” group](../images/en/slice-01-tool.png)

<!-- src: 9b30c9ebc47d -->
2. Click the part to slice. When parts are already selected, the tool takes them and goes on to
   the next step.
3. Click the reference face: the planes will be parallel to it. It can be anywhere in the model;
   here, the end of the board, outlined in magenta when hovered.

<!-- src: 0414a4554306 -->
   ![The end of the board, outlined in magenta: the reference face](../images/en/slice-03-reference.png)

<!-- src: 4d68e7259373 -->
4. Move the pointer: a plane follows, parallel to the reference, with its distance. A click
   slices there, or type the distance: `300`, then Enter.

<!-- src: 2a548ebcb330 -->
   ![A plane 300 from the end of the board](../images/en/slice-04-plane.png)

<!-- src: 9425cfd7f216 -->
5. For several equal pieces, type `/4`, then Enter: the board is cut in four.

<!-- src: 436277ac6b93 -->
   ![Three planes cut the board in four pieces of 250](../images/en/slice-05-four.png)

<!-- src: 49ffc61fc012 -->
![The four pieces, one part placed four times](../images/en/slice-06-sliced.png)

<!-- src: 37f8f3c0e8ad -->
The board has become a module "Slicing#1" holding its four pieces. Being equal, they are one
part, "Part#1", placed four times: it counts for four in the “Parts list” (the “Reuse Parts”
option, below). This module is an ordinary module: you can ungroup it, the pieces stay tied to
their source. Each piece keeps a body "Slice", dashed when the part is open: it is the share of
the source that comes to it. A purple mark, on the right of its row in the navigator, recalls it
([Recognising a body that follows](bodies.md#recognising-a-body-that-follows)).

<!-- src: b319dfade868 -->
The slicing can still be changed: the right click on a piece, in the navigator or in the view,
offers “Edit the slicing” or “Edit the source part”, on the module too; likewise, once the piece is
open, a double click on its body "Slice". The first takes “Slice” up again on the whole source, its
planes shown: you move them, change their number or the reference face; a click outside the dashed
frame, or Enter, applies the changes, Esc drops them, Undo too (a second Undo undoes what came
before). The second opens the source to change it as a part, with every tool: a machining, a
stretch, a round; the pieces, hidden while it is open so as not to cover it, follow. Stretching the
module stretches the source alike; stretching a piece alone detaches it first, and the tool says so
on the grip. A round or a chamfer laid on a piece holds when the source changes. “Detach”, in the
right-click menu of a piece, makes it independent of its source. The slicing opened again keeps its
planes, but does not make the detached piece again, even if a plane is added: its length carries a
hollow dot, crossed out, which says when hovered “Slab detached: its planes stay, but its part is no
longer made; it no longer follows the source. Take one of its planes away, then put it back, to make
a slab again”.

<!-- src: 565912f91b92 -->
“Remove the slicing”, in the same menu, on a piece or on the module, puts the whole board back in
its place, as its source is now. The pieces go, with what was added to them; a detached piece stays,
a message recalls it. A sliced panel becomes the panel of its [paneling](paneling.md) again.

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: de43e68064a3 -->
([Typing values](values.md))

<!-- src: 99ec82a0a9ed -->
- **The distance** (“Distance”): `300`, the distance from the plane to the reference face.
- **Several planes**: `5x` places five planes, `/5` cuts in five pieces; either way, the pieces
  are equal over the whole selection, from its end nearest the reference.
- **Spacings** (“Spacings”): `600;` gives the first piece 600, `;300` the last one 300,
  `600;;300` both; the others share what is left.
- **Right after the slice**: another value makes it again in its place, on the same parts and
  from the same reference, in a single step to undo. For example, after `/4`, type `/5`: the
  board is cut in five instead of four. A distance after a spread puts a single plane, and `5x`
  after a distance spreads. The next slice takes these values again.

<!-- src: a6b0c2d92780 -->
## The options

<!-- src: 7ccc7169c6ff -->
They show in the tool's cards, under the ribbon, and are kept from one time to the next.

<!-- src: ca91adf7135c -->
![The options of “Slice”, numbered as below](../images/en/slice-02-options.png)

<!-- src: b0d97476916f -->
1. **“Selection”: “Context”**: a click takes the part or the module under the pointer, at the
   level of the context open.
2. **“Selection”: “Parts”**: a click takes the part under the pointer, at any depth.
3. **“Reference”: “Face”**: the planes are parallel to a face clicked.
4. **“Reference”: “3 points”**: the planes are parallel to the plane through three points
   clicked. The trace shows from the first point, then the triangle; the third point validates
   the plane.
5. **“Axes”: “Model”**: the arrows take the model's axes.
6. **“Axes”: “Context”**: the axes of the module or of the part open.
7. **“Axes”: “Instance”**: the part's own axes.
8. **“Scope”: “This One”**: only the instance sliced changes; the others keep the whole part.
9. **“Scope”: “All Instances”**: every instance of the part is sliced.
10. **“Reuse Parts”**: the pieces of identical shape are instances of one part. On by default.

<!-- src: 033ee144f2c9 -->
## The keys

<!-- src: f727f17f62bf -->
On Mac, the other key is Cmd; elsewhere, Alt.

<!-- src: 84e2c5810784 -->
| Step | Key | Effect |
|---|---|---|
| Picking the parts | click | Take a part, or all those of a module |
| Picking the parts | Shift | Add or remove a part from the selection |
| Picking the parts | drag | Take the parts in a rectangle (→ inside, ← touched) |
| Reference | click | Take the face, or place a point (“3 points”) |
| Reference | → ← ↑ | Start from the selection's end, along the red, green or blue axis |
| Reference (“3 points”) | → ← ↑, ↓ | Lock the next point on an axis, unlock it |
| Reference (“3 points”) | Esc | Take back the last point |
| Plane | click | Slice |
| Plane | → ← ↑, ↓ | Change the axis, go back to the plane chosen |
| Plane | Shift + / − | One plane more or fewer |
| Plane | other key | Toggle the “Scope” |
| All | Tab | Go to the other “Reference” |
| All | Esc | Go back to the previous step |
| Slicing edited | Enter, click outside the frame | Apply the changes |

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: 2a21ad456610 -->
- “Slice” takes a whole part: the tool is not available in an open part, of which only the
  bodies are taken.
- “The plane crosses no part”: the plane passes beside the selection.
- “Cannot spread 12 pieces over the selection”: the spacings typed exceed the selection's
  length.
- “The divisor 1 is invalid”: `/` asks for two pieces at least.
- “This point makes no plane with the previous ones”: with “3 points”, the point is in line with
  the first two.
- “No face under the cursor”: the click hit no face to take as the reference.
- The planes stay in place in the part, at the distance typed, but for a split of one part in
  equal pieces (`/4`): it follows the part when it lengthens.
- A module is sliced as its parts: each one becomes a slicing.
- With “Reuse Parts”, two pieces are one part only if they overlap once moved or turned, never
  by symmetry: a piece and its reflection in a mirror are two parts to make.
- The pieces are grouped again when you slice and when you edit the slicing: going from one cut
  to `/4` gives a single part. A piece already touched up (a round, a body added, a covering,
  another material, a description) keeps its own part. If the source changes and a piece no
  longer looks like the others, it takes its own part, and keeps it.
- After the slicing, the parts are numbered again in order ("Part#1", "Part#2"…); a part you
  renamed keeps its name.
- Copies of one part sliced at the same place stay so: their pieces are the same parts. A copy
  taken that the plane does not cross keeps its shape.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: 143067c80dbc -->
- [Trim](trim.md): cut a part and keep one side only.
- [Stretch](stretch.md): lengthen a part, or the source of a slicing.
- [Round](round.md): round the edges of a piece.
- [How Skraft models](modelling.md): parts and their bodies.
