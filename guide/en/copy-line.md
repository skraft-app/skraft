<!-- src: 114dcdfde2a3 -->
# Copy Along Line

<!-- src: 9ab14e1fc7f6 -->
“Copy Along Line” makes a row of evenly spaced copies in one direction, for slats, laths or shelves.
Copies of a part are instances of the same part, so they change together.

<!-- src: f97580651b9e -->
Where: “Build” tab, “Manipulate” group. No default shortcut.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: 32a73da698a7 -->
1. Choose “Copy Along Line”.

<!-- src: 407aebaadf8f -->
   ![“Copy Along Line” in the ribbon's “Manipulate” group](../images/en/copy-line-01-tool.png)

<!-- src: 6c259330c838 -->
2. In the options, choose the “Measure”, which sets what the distance you type refers to. Here,
   choose “Center to Center”, the spacing from one copy to the next.
3. Click the part to copy. If parts are already selected, the tool uses them.
4. Move the pointer in the direction you want (press → to lock the red axis). The copy follows, and
   its distance is displayed.

<!-- src: a295e8f324a3 -->
   ![Click the part, press →, move the pointer and the copy follows, type 100, then 4x](../images/en/copy-line-05-gesture.png)

<!-- src: f3ad6b975b10 -->
   Type the distance: `100`, then Enter. One copy is placed.
5. Type the number of copies you want: `4x`, then Enter. There are now four copies with the same
   spacing. `/4` would spread four copies over the distance you typed instead.

<!-- src: d6df3adebeee -->
   ![Five slats, 100 mm apart](../images/en/copy-line-04-slats.png)

<!-- src: 60239103be04 -->
Right after, you can type another distance or another number to redo the copies.

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: 8c88326791f5 -->
Just start typing: there is no field to click first. The values appear in the “Measurements”, and
Enter applies them (see [Typing values](values.md)).

<!-- src: 1ca334c990fa -->
- **The distance** (“Distance”): `100`, measured according to the “Measure” option.
- **The number of copies**: `4x` for four copies with the spacing you gave, or `/4` for four copies
  spread over the distance you gave.
- **Right after copying**: type another value to redo the copies from the same part, in the same
  direction. For example, `/4` after `4x` spreads the four copies over the distance. A single undo
  reverts the copies. This works until you do or select something else, press Esc or undo. The next
  time you copy, the tool starts with the number you typed.

<!-- src: a6b0c2d92780 -->
## Options

<!-- src: 7ccc7169c6ff -->
The options are in the tool's cards, below the ribbon. Skraft remembers them for the next time you use
the tool.

<!-- src: 4e4adf09d426 -->
![The options of “Copy Along Line”, numbered as below](../images/en/copy-line-02-options.png)

<!-- src: 7bfd49203434 -->
1. **“Selection”: “Context”**: click to select the part or module under the pointer, at the level
   you have opened.
2. **“Selection”: “Parts”**: click to select the part under the pointer, no matter how deeply it is
   nested.
3. **“Measure”: “Edge to Edge”**: the distance goes from the back of the original to the front of
   the last copy.
4. **“Measure”: “Center to Center”**: the distance goes from the center of the original to the
   center of the last copy. With a single copy, this is the spacing.
5. **“Measure”: “Between Parts”**: the distance is the gap between the original and the first copy,
   or the space up to the last copy if there are several.
6. **“Axes”: “Model”**: copy along the axes of the model.
7. **“Axes”: “Context”**: copy along the axes of the module that contains the part.
8. **“Axes”: “Instance”**: copy along the axes of the part itself, even if it is rotated.
9. **“Mirror”**: make a single copy that is a mirror image of the original.

<!-- src: 033ee144f2c9 -->
## Keys

<!-- src: a48435575e3a -->
The copy key is Option on a Mac and Ctrl on other systems.

<!-- src: 132789407a87 -->
| Step | Key | Effect |
|---|---|---|
| Selecting the part | Shift + click | Add a part to the selection, or remove it. Release Shift to continue |
| Selecting the part | Drag | Draw a selection rectangle: to the right, it selects what is entirely inside; to the left, everything it touches |
| Placing the copies | → ← ↑ | Lock the direction to the red, green or blue axis |
| Placing the copies | Shift + `+`, Shift + `−` | Add or remove a copy |
| Placing the copies | Tap Option | Turn “Mirror” on or off |
| Any | Tab | Go to the next “Measure” |
| Any | Esc | Go back one step. At the first step, clear the selection |
| Any | Enter | Apply the value you typed |

<!-- src: 35f24959c721 -->
If you do not press an arrow key, the direction follows the axis closest to the pointer on screen.
If the pointer is over geometry, it follows the axis of the bounding box face that the pointer
crosses.

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: db24bde60743 -->
- Distances start from the center of the part's bounding box. The bounding boxes of the copies
  appear as dotted outlines while you place them.
- The copies stop following the pointer at the minimum distance, where they touch each other.
- “50 is less than the minimum distance of 120”: the copies would overlap at the distance you typed.
- “A mirrored copy works for a single copy only”: you cannot use “Mirror” with several copies.
- Once the copies are made, the selection is cleared.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: b61d5bb36351 -->
- [Flip](flip.md): mirror a part in place.
- [Copy on Grid](copy-grid.md): make copies in rows and columns.
- [Distribute](distribute.md): space copies evenly between two points.
- [Move](move.md): make one copy, or a row of copies, from a point you choose.
