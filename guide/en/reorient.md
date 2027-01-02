<!-- src: 2a9124b5f3d7 -->
# Reorient

<!-- src: d2636bacc3d0 -->
Each part has its own axes: its length runs along its red axis, its width along its green axis and
its thickness along its blue axis. The “Parts list” takes its dimensions from these axes. For solid
wood, they also set the direction of the grain, which follows the length. “Reorient” changes the
axes without moving the part.

<!-- src: 7953570847c7 -->
Where: “Build” tab, the ▾ menu of the “Reshape” group; in the “Parts list”, the “List” tab,
the “Reshape” group. No default shortcut.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: 62e79cd4c48c -->
1. Click the name of the “Reshape” group to open its menu, then choose “Reorient”. To add the tool
   to the buttons of the group, click its pin.

<!-- src: 7bd058dd5fad -->
   ![“Reorient” in the menu of the ribbon's “Reshape” group](../images/en/reorient-01-tool.png)

<!-- src: 9ba07c43b295 -->
2. Choose the “Mode” in the options (see below), here “Length ↔ Width”.
3. Hover over the part. The tool shows its axes, with an arrow along its length. What a click will
   change is in magenta.

<!-- src: 42b32bcc10df -->
   ![A 600 × 300 mm panel. The arrow shows that its length is the 600 mm side](../images/en/reorient-03-panel.png)

<!-- src: 5c6df6a68eaf -->
4. Click the part.

<!-- src: e67350de12c8 -->
The panel has not moved, but its length is now 300 mm and its width 600 mm. The grain and the “Parts
list” now follow its short side.

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: 63b8525afd12 -->
You cannot type a value with “Reorient”: every mode works with clicks.

<!-- src: a6b0c2d92780 -->
## Options

<!-- src: 7ccc7169c6ff -->
The options are in the tool's cards, below the ribbon. Skraft remembers them for the next time you use
the tool.

<!-- src: bb4ec4fe53a2 -->
![The options of “Reorient”, numbered as below](../images/en/reorient-02-options.png)

<!-- src: 86134bb607eb -->
1. **“Selection”: “Context”**: click to select the part or module under the pointer, at the level
   you have opened.
2. **“Selection”: “Parts”**: click to select the part under the pointer, no matter how deeply it is
   nested.
3. **“Mode”: “Length ↔ Width”**: swap the length and the width.
4. **“Mode”: “Front ↔ Back”**: turn the part over within its axes, so that its front becomes its
   back.
5. **“Mode”: “Align”**: point at a face, then click an edge. The blue axis becomes perpendicular to
   the face, and the red axis runs along the edge.
6. **“Mode”: “Origin”**: click a point to move the origin of the part's axes there.

<!-- src: 033ee144f2c9 -->
## Keys

<!-- src: f727f17f62bf -->
The alternate key is Cmd on a Mac and Alt on other systems.

<!-- src: 10bebeb12c1e -->
| Mode | Key | Effect |
|---|---|---|
| Any | Tab | Go to the next “Mode” |
| “Length ↔ Width”, “Align” | Hold Cmd | Reverse the direction of the axis |
| “Align” | Hold Shift | Keep the face you are pointing at, and choose an edge anywhere |
| “Origin” | Hold Shift | Keep the part you are pointing at, and place the origin anywhere |

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: 65182c9af3ab -->
- You can reorient a module in the same way as a part.
- A [bent panel](bent-part.md) is treated as if it were flat, as in the parts list: its face
  is that of the panel, even when it stands on its edge.
- “The part already has these axes”: the click would not change anything.
- “Point to a flat face”: in “Align” mode, you are pointing at a curved face.
- “3 instances sharing the same definition will be modified”: the part has other instances, which
  change with it.
- “Oblique axes: the cutting planes and locked axes used for stretching are reset”: the new axes are
  not aligned with the previous axes, so the “Stretch” settings of the part are reset.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: c79291b0e272 -->
- [Stretch](stretch.md): make a part longer along its axes.
- [The parts list](parts.md): the dimensions taken from the axes.
