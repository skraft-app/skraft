<!-- src: 859c77ddd1df -->
# Copy on Grid

<!-- src: ae0a3f9a3190 -->
“Copy on Grid” puts copies in rows and columns, in a plane: tiles, boxes, legs. The copies of a
part are instances of the same part: they change together.

<!-- src: f97580651b9e -->
Where: the “Build” tab, “Manipulate” group. No shortcut by default.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: 884fd0d95795 -->
1. Choose “Copy on Grid”.

<!-- src: 1983bbc86740 -->
   ![“Copy on Grid” in the ribbon's “Manipulate” group](../images/en/copy-grid-01-tool.png)

<!-- src: a3e8ad3ee7bf -->
2. In the options, choose the “Measure”: what the steps typed measure. Here “Center to
   Center”, the step between two copies.
3. Click the part to copy. When parts are already selected, the tool takes them.
4. Bring the mouse along the diagonal the grid will take: the diagonal copy follows, and the
   arrows show both directions.

<!-- src: f87523c8002e -->
   ![The diagonal copy follows the mouse](../images/en/copy-grid-02-preview.png)

<!-- src: 6237c737ee38 -->
   Type the two steps, separated by a semicolon: `120;120`, then Enter.
5. Type the number of copies per side: `3x;2x`, then Enter. Three more along the first side, two
   along the second.

<!-- src: e18e6620165c -->
   ![Twelve tiles: four by three, 120 apart](../images/en/copy-grid-03-tiles.png)

<!-- src: 79f0f0d21a07 -->
Right after, typing other steps or other numbers makes the copies again in their place.

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: 8c88326791f5 -->
Values are written in the “Measurements”, without clicking anywhere, and Enter applies them
([Typing values](values.md)).

<!-- src: 367123cb7c03 -->
- **The two distances** (“Dimensions”): `120;120`, measured as the “Measure” says.
- **The number of copies per side**: `3x;2x` at the steps given, `/3;/2` over the distances
  given, or a mix, `3x;/4`. An empty place is one copy; `3x=` puts three on each side.
- **Right after the copies**: other steps or other numbers make them again in their place, from
  the same part, in a single step to undo: `2x=` after `3x;2x` puts two on each side. This holds
  as long as nothing else has been done or selected; Esc or an undo ends it. The next copies take
  the number typed again.

<!-- src: a6b0c2d92780 -->
## The options

<!-- src: 7ccc7169c6ff -->
They show in the tool's cards, under the ribbon, and are kept from one time to the next.

<!-- src: ffa14ad4915b -->
![The options of “Copy on Grid”, numbered as below](../images/en/copy-grid-04-options.png)

<!-- src: e4287a9d473a -->
1. **“Selection”: “Context”**: a click takes the part or the module under the pointer, at the
   level of the context open.
2. **“Selection”: “Parts”**: a click takes the part under the pointer, at any depth.
3. **“Measure”: “Edge to Edge”**: each distance runs from the back of the original to the front
   of the last copy.
4. **“Measure”: “Center to Center”**: from the original's centre to the last copy's centre;
   with one copy per side, it is the step.
5. **“Measure”: “Between Parts”**: the gap between the original and the first copy, up to the
   last.
6. **“Axes”: “Model”**: copy along the model's axes.
7. **“Axes”: “Context”**: along the axes of the module holding the part.
8. **“Axes”: “Instance”**: along the part's own axes, even turned.
9. **“Mirror”**: one copy per side, mirroring the original.

<!-- src: 033ee144f2c9 -->
## The keys

<!-- src: a48435575e3a -->
On Mac, the copy key is Option; elsewhere, Ctrl.

<!-- src: e156494c74bb -->
| Step | Key | Effect |
|---|---|---|
| Picking the part | Shift + click | Add or remove a part; release Shift to go on |
| Picking the part | drag | Rectangle: to the right, what it holds; to the left, what it touches |
| Placing | → ← ↑ | The grid in the plane square to the red, green or blue axis |
| Placing | Shift + `+`, Shift + `−` | One copy more, one fewer, on each side |
| Placing | Option, short press | Toggle “Mirror” |
| Any | Tab | Go to the next “Measure” |
| Any | Escape | Go back one step; at the start, let the selection go |
| Any | Enter | Apply the value typed |

<!-- src: 47339a81fbb9 -->
With no arrow, the grid lies flat, in the plane square to the blue axis.

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: 9bcf2c00ab3c -->
- The copies start from the centre of the part's box; the boxes at the grid's four corners show
  dotted while placing.
- The mouse stops at the minimum distance, where the copies touch.
- “50 is less than the minimum distance of 120”: the distance typed would make the copies
  overlap.
- “A mirrored copy works for a single copy only”: the “Mirror” only applies with one copy per
  side.
- The copies made, the selection is let go.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: dc05976e4396 -->
- [Copy Along Line](copy-line.md): copies in a single direction.
- [Distribute](distribute.md): copies spaced between two points.
