<!-- src: 859c77ddd1df -->
# Copy on Grid

<!-- src: ae0a3f9a3190 -->
“Copy on Grid” places copies in rows and columns on a plane, for tiles, compartments or legs. Copies
of a part are instances of the same part, so they change together.

<!-- src: f97580651b9e -->
Where: “Build” tab, “Manipulate” group. No default shortcut.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: 884fd0d95795 -->
1. Choose “Copy on Grid”.

<!-- src: 1983bbc86740 -->
   ![“Copy on Grid” in the ribbon's “Manipulate” group](../images/en/copy-grid-01-tool.png)

<!-- src: a3e8ad3ee7bf -->
2. In the options, choose the “Measure”, which sets what the distances you type refer to. Here,
   choose “Center to Center”, the spacing from one copy to the next.
3. Click the part to copy. If parts are already selected, the tool uses them.
4. Move the pointer diagonally toward the opposite corner of the grid. The copy at that corner
   follows, and arrows show the two directions of the grid.

<!-- src: f87523c8002e -->
   ![The copy at the opposite corner follows the pointer](../images/en/copy-grid-02-preview.png)

<!-- src: 6237c737ee38 -->
   Type the two spacings, separated by a semicolon: `120;120`, then Enter.
5. Type the number of copies along each side: `3x;2x`, then Enter. This adds three copies along the
   first side and two along the second.

<!-- src: e18e6620165c -->
   ![Twelve tiles, four by three, 120 mm apart](../images/en/copy-grid-03-tiles.png)

<!-- src: 79f0f0d21a07 -->
Right after, you can type other spacings or other numbers to redo the copies.

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: 8c88326791f5 -->
Just start typing: there is no field to click first. The values appear in the “Measurements”, and
Enter applies them (see [Typing values](values.md)).

<!-- src: 367123cb7c03 -->
- **The two distances** (“Dimensions”): `120;120`, measured according to the “Measure” option.
- **The number of copies along each side**: `3x;2x` with the spacings you gave, `/3;/2` spread over
  the distances you gave, or a mix of both, `3x;/4`. If you leave one side empty, it gets one copy.
  `3x=` makes three copies along each side.
- **Right after copying**: type other spacings or other numbers to redo the copies from the same
  part. For example, `2x=` after `3x;2x` makes two copies along each side. A single undo reverts the
  copies. This works until you do or select something else, press Esc or undo. The next time you
  copy, the tool starts with the numbers you typed.

<!-- src: a6b0c2d92780 -->
## Options

<!-- src: 7ccc7169c6ff -->
The options are in the tool's cards, below the ribbon. Skraft remembers them for the next time you use
the tool.

<!-- src: ffa14ad4915b -->
![The options of “Copy on Grid”, numbered as below](../images/en/copy-grid-04-options.png)

<!-- src: e4287a9d473a -->
1. **“Selection”: “Context”**: click to select the part or module under the pointer, at the level
   you have opened.
2. **“Selection”: “Parts”**: click to select the part under the pointer, no matter how deeply it is
   nested.
3. **“Measure”: “Edge to Edge”**: each distance goes from the back of the original to the front of
   the last copy.
4. **“Measure”: “Center to Center”**: each distance goes from the center of the original to the
   center of the last copy. With a single copy per side, this is the spacing.
5. **“Measure”: “Between Parts”**: each distance is the gap between the original and the first copy,
   or the space up to the last copy if there are several.
6. **“Axes”: “Model”**: copy along the axes of the model.
7. **“Axes”: “Context”**: copy along the axes of the module that contains the part.
8. **“Axes”: “Instance”**: copy along the axes of the part itself, even if it is rotated.
9. **“Mirror”**: make one copy per side, each a mirror image of the original.

<!-- src: 033ee144f2c9 -->
## Keys

<!-- src: a48435575e3a -->
The copy key is Option on a Mac and Ctrl on other systems.

<!-- src: e156494c74bb -->
| Step | Key | Effect |
|---|---|---|
| Selecting the part | Shift + click | Add a part to the selection, or remove it. Release Shift to continue |
| Selecting the part | Drag | Draw a selection rectangle: to the right, it selects what is entirely inside; to the left, everything it touches |
| Placing the copies | → ← ↑ | Put the grid on the plane perpendicular to the red, green or blue axis |
| Placing the copies | Shift + `+`, Shift + `−` | Add or remove a copy on each side |
| Placing the copies | Tap Option | Turn “Mirror” on or off |
| Any | Tab | Go to the next “Measure” |
| Any | Esc | Go back one step. At the first step, clear the selection |
| Any | Enter | Apply the value you typed |

<!-- src: 47339a81fbb9 -->
If you do not press an arrow key, the grid lies flat, on the plane perpendicular to the blue axis.

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: 9bcf2c00ab3c -->
- Distances start from the center of the part's bounding box. The bounding boxes at the four corners
  of the grid appear as dotted outlines while you place the copies.
- The copies stop following the pointer at the minimum distance, where they touch each other.
- “50 is less than the minimum distance of 120”: the copies would overlap at the distance you typed.
- “A mirrored copy works for a single copy only”: you can only use “Mirror” with one copy per side.
- Once the copies are made, the selection is cleared.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: dc05976e4396 -->
- [Copy Along Line](copy-line.md): make copies in a single direction.
- [Distribute](distribute.md): space copies evenly between two points.
