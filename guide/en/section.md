<!-- src: 2b6179b7abd7 -->
# Section Plane

<!-- src: ff7906e3d1d4 -->
The “Section Plane” cuts the view with a plane, to see inside the parts: a hole, a module, the
thickness of a panel. The parts do not change: only the view is cut, and the faces cut are
hatched.

<!-- src: 3a0ea3bc80cc -->
Where: the “Inspect” tab, “Section” group. No shortcut by default.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: 33999f7b3df5 -->
1. Choose “Section Plane”.

<!-- src: f17ebef6da56 -->
   ![“Section Plane” in the ribbon's “Section” group](../images/en/section-01-tool.png)

<!-- src: ff2dcf1aac3b -->
2. Click a face: the plane lies on it, parallel to it.
3. Push the plane in with the mouse and click, or type the depth: `100`, then Enter. Here, the
   plane goes through the block's hole.

<!-- src: c2544db5df6f -->
   ![The block cut through its hole, its cut faces hatched](../images/en/section-02-cut.png)

<!-- src: 38ab8ab52194 -->
“Show Section Cut” hides or brings back the cut without losing the plane. “Remove Section Cut”
takes the plane away: the view is whole again. Both are in the [“Command
Palette”](palette.md).

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: 278596eb13d7 -->
- **The depth** (“Depth”): `100`, how far the plane goes in from the face clicked ([Typing
  values](values.md)).
- **Right after placing the plane**: another depth, `60`, moves it from the same face, in a single
  step to undo.

<!-- src: a6b0c2d92780 -->
## The options

<!-- src: 09e4b121a7ba -->
The “Section Plane” has no option.

<!-- src: 033ee144f2c9 -->
## The keys

<!-- src: 238ac417d3d4 -->
| Step | Key | Effect |
|---|---|---|
| Depth | Enter | Apply the depth typed |
| Depth | Escape | Back to choosing the face |

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: 79c63821e2c4 -->
- A single plane cuts the view at a time: putting a new one replaces the old one.
- The cut is a setting of the view, not a change: it changes neither the parts nor the “Parts
  list”.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: 431443aa7695 -->
- [Measure](measure.md): measure and draw guides.
- [The view](view.md): the view's other settings.
