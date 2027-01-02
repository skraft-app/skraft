<!-- src: 2b6179b7abd7 -->
# Section Plane

<!-- src: ff7906e3d1d4 -->
The “Section Plane” cuts through the view so that you can see inside the parts: a hole, a module or
the thickness of a panel. Only the view is cut, and the parts themselves do not change. The cut
faces are hatched.

<!-- src: 3a0ea3bc80cc -->
Where: “Inspect” tab, “Section” group. No default shortcut.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: 33999f7b3df5 -->
1. Choose “Section Plane”.

<!-- src: f17ebef6da56 -->
   ![“Section Plane” in the ribbon's “Section” group](../images/en/section-01-tool.png)

<!-- src: ff2dcf1aac3b -->
2. Click a face to place the plane on it, parallel to the face.
3. Move the pointer to push the plane in, then click. You can also type the depth: `100`, then
   Enter. Here, the plane goes through the hole in the block.

<!-- src: c2544db5df6f -->
   ![The block cut through its hole, with its cut faces hatched](../images/en/section-02-cut.png)

<!-- src: 38ab8ab52194 -->
“Show Section Cut” turns the cut off and on again without losing the plane. “Remove Section Cut”
removes the plane, so the view is no longer cut. Both commands are in the [“Command
Palette”](palette.md).

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: 278596eb13d7 -->
- **The depth** (“Depth”): type `100` to set how far the plane goes in from the face you clicked
  (see [Typing values](values.md)).
- **Right after placing the plane**: type another depth, such as `60`, to move the plane. The depth
  is still measured from the same face, and there is only one step to undo.

<!-- src: a6b0c2d92780 -->
## Options

<!-- src: 09e4b121a7ba -->
The “Section Plane” has no options.

<!-- src: 033ee144f2c9 -->
## Keys

<!-- src: 238ac417d3d4 -->
| Step | Key | Effect |
|---|---|---|
| Depth | Enter | Apply the depth you typed |
| Depth | Esc | Go back to choosing the face |

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: 79c63821e2c4 -->
- Only one plane can cut the view at a time. Placing a new plane replaces the previous one.
- The cut is a view setting. It does not change the parts or the “Parts list”.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: f4af513b85a2 -->
- [Measure Distance](measure.md): measure distances and draw guides.
- [The view](view.md): the other settings of the view.
