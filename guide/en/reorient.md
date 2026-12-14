<!-- src: 2a9124b5f3d7 -->
# Reorient

<!-- src: d2636bacc3d0 -->
Each part has its own axes: its length follows its red axis, its width its green axis, its
thickness its blue axis. That is what the “Parts list” reads, and for solid wood, it is the
grain: it follows the length. “Reorient” changes these axes without moving the part.

<!-- src: 7953570847c7 -->
Where: the “Build” tab, the ▾ menu of the “Reshape” group; in the “Parts list”, the “List” tab,
the “Reshape” group. No shortcut by default.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: 62e79cd4c48c -->
1. Click the name of the “Reshape” group to open its menu, then choose “Reorient”. Its pin adds it
   to the group's buttons.

<!-- src: 7bd058dd5fad -->
   ![“Reorient” in the menu of the ribbon's “Reshape” group](../images/en/reorient-01-tool.png)

<!-- src: 9ba07c43b295 -->
2. Choose the “Mode”, in the options (see below): here “Length ↔ Width”.
3. Hover the part: the tool shows its axes, an arrow along its length, and in magenta what a
   click will change.

<!-- src: 42b32bcc10df -->
   ![A 600 × 300 panel: its length, along the arrow, runs over 600](../images/en/reorient-03-panel.png)

<!-- src: 5c6df6a68eaf -->
4. Click the part.

<!-- src: e67350de12c8 -->
The panel did not move, but its length is now 300 and its width 600: the grain, and the “Parts
list”, follow its short side.

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: 63b8525afd12 -->
“Reorient” takes no typed value: each mode works with a click.

<!-- src: a6b0c2d92780 -->
## The options

<!-- src: 7ccc7169c6ff -->
They show in the tool's cards, under the ribbon, and are kept from one time to the next.

<!-- src: bb4ec4fe53a2 -->
![The options of “Reorient”, numbered as below](../images/en/reorient-02-options.png)

<!-- src: 86134bb607eb -->
1. **“Selection”: “Context”**: a click takes the part or the module under the pointer, at the
   level of the context open.
2. **“Selection”: “Parts”**: a click takes the part under the pointer, at any depth.
3. **“Mode”: “Length ↔ Width”**: swaps the length and the width.
4. **“Mode”: “Front ↔ Back”**: turns the part over in its axes: its front becomes its back.
5. **“Mode”: “Adapt”**: aim at a face, then click an edge: the blue axis goes on the face's
   normal, the red axis along the edge.
6. **“Mode”: “Origin”**: click a point: the origin of the part's axes goes there.

<!-- src: 033ee144f2c9 -->
## The keys

<!-- src: f727f17f62bf -->
On Mac, the other key is Cmd; elsewhere, Alt.

<!-- src: 10bebeb12c1e -->
| Mode | Key | Effect |
|---|---|---|
| All | Tab | Go to the next “Mode” |
| “Length ↔ Width”, “Adapt” | Cmd held | Reverse the axis's direction |
| “Adapt” | Shift held | Keep the face aimed at, and take an edge anywhere |
| “Origin” | Shift held | Keep the part aimed at, and put the origin anywhere |

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: 3cef0498e32e -->
- A module is reoriented as a part is.
- “The part already has these axes”: the click would change nothing.
- “Aim at a flat face”: in “Adapt” mode, the face aimed at is curved.
- “3 instances sharing the same definition will be modified”: the part has other instances,
  which change with it.
- “Oblique axes: stretch cutters and locks are reset”: the new axes do not fall on the old ones;
  the part's “Stretch” settings start again from scratch.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: c79291b0e272 -->
- [Stretch](stretch.md): lengthen a part along its axes.
- [The parts list](parts.md): the dimensions the axes give.
