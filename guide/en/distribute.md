<!-- src: 6ad1f7a6b137 -->
# Distribute

<!-- src: 71e97e2d4176 -->
“Distribute” spaces copies evenly between two points, such as slats between two posts or shelves
between a bottom and a top. The part itself moves to the first position, and its copies take the
others.

<!-- src: f97580651b9e -->
Where: “Build” tab, “Manipulate” group. No default shortcut.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: 915024cd30e8 -->
1. Choose “Distribute”.

<!-- src: 6c208cf27932 -->
   ![“Distribute” in the ribbon's “Manipulate” group](../images/en/distribute-01-tool.png)

<!-- src: 09e5157f912e -->
2. Click the part to distribute. If parts are already selected, the tool uses them.
3. Click the first measuring point, here the inner face of a post.
4. Type the number of parts: `5x`.
5. Move the pointer to the inner face of the other post. The five slats appear between the two
   points, with the distance between them. Click to place the slats.

<!-- src: e8af598238f5 -->
   ![Preview of the five slats, with 920 mm between the posts](../images/en/distribute-02-preview.png)

<!-- src: 33403824684d -->
   ![Five slats evenly spaced between two posts](../images/en/distribute-03-slats.png)

<!-- src: 40b6d36ad4e0 -->
Right after, you can type another number, other gaps or another distance to redo the distribution.

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: 8c88326791f5 -->
Just start typing: there is no field to click first. The values appear in the “Measurements”, and
Enter applies them (see [Typing values](values.md)).

<!-- src: 588be3597459 -->
- **The number of parts**: `5x` for five parts in all, or `/5` for five intervals, which makes four
  parts.
- **The distance** (“Distance”): `920` places the second point at that distance along the measuring
  line.
- **Gaps**: `30;50` sets the first two gaps, and the remaining space is divided evenly. `;;30` sets
  the last gap.
- **Right after distributing**: type another value to redo the distribution between the same points.
  For example, `7x` after `5x` places seven slats instead of five. A single undo reverts the
  distribution. This works until you do or select something else, press Esc or undo. The next time
  you distribute parts, the tool starts with the number you typed.

<!-- src: a6b0c2d92780 -->
## Options

<!-- src: 7ccc7169c6ff -->
The options are in the tool's cards, below the ribbon. Skraft remembers them for the next time you use
the tool.

<!-- src: ac201e3b0ab8 -->
![The options of “Distribute”, numbered as below](../images/en/distribute-04-options.png)

<!-- src: 7e660de3e99a -->
1. **“Selection”: “Context”**: click to select the part or module under the pointer, at the level
   you have opened.
2. **“Selection”: “Parts”**: click to select the part under the pointer, no matter how deeply it is
   nested.
3. **“Measure”: “Between Parts”**: the gaps between the parts, and between the parts and the two
   points, are all equal. This is the default.
4. **“Measure”: “Center to Center”**: the measuring points are the centers of the first and last
   parts.
5. **“Axes”: “Model”**: distribute along the axes of the model.
6. **“Axes”: “Context”**: distribute along the axes of the module that contains the part.
7. **“Axes”: “Instance”**: distribute along the axes of the part itself, even if it is rotated.

<!-- src: 033ee144f2c9 -->
## Keys

<!-- src: a48435575e3a -->
The copy key is Option on a Mac and Ctrl on other systems.

<!-- src: 8da8335f3bcd -->
| Step | Key | Effect |
|---|---|---|
| Selecting the part | Shift + click | Add a part to the selection, or remove it. Release Shift to continue |
| Selecting the part | Drag | Draw a selection rectangle: to the right, it selects what is entirely inside; to the left, everything it touches |
| First point | Double-click | Repeat the last distribution with this part |
| First and second points | → ← ↑ | Lock the measuring line to the red, green or blue axis |
| Second point | Hold Option | Go up to the next obstacle without having to point at it |
| Second point | Shift + `+`, Shift + `−` | Add or remove a part |
| Any | Tab | Switch to the other “Measure” |
| Second point | Esc | Go back to the first point |
| Any | Enter | Apply the value you typed |

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: 378798613849 -->
- While you distribute a part, it appears as a ghost in the first position, and its copies appear in
  the others.
- “/1: at least 2 intervals are needed”: `/1` leaves no position for a part.
- “There is no distribution to repeat”: you double-clicked the first point, but there is no earlier
  distribution to repeat.
- Once the parts are distributed, the selection is cleared.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: 4fb49a477871 -->
- [Copy Along Line](copy-line.md): make copies with a fixed spacing, starting from the part.
- [Copy on Grid](copy-grid.md): make copies in rows and columns.
