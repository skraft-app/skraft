<!-- src: 114dcdfde2a3 -->
# Copy Along Line

<!-- src: 9ab14e1fc7f6 -->
“Copy Along Line” lines up copies along one direction, at regular steps: slats, laths, shelves.
The copies of a part are instances of the same part: they change together.

<!-- src: f97580651b9e -->
Where: the “Build” tab, “Manipulate” group. No shortcut by default.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: 32a73da698a7 -->
1. Choose “Copy Along Line”.

<!-- src: 407aebaadf8f -->
   ![“Copy Along Line” in the ribbon's “Manipulate” group](../images/en/copy-line-01-tool.png)

<!-- src: 6c259330c838 -->
2. In the options, choose the “Measure”: what the distance typed measures. Here “Center to
   Center”, the step between two copies.
3. Click the part to copy. When parts are already selected, the tool takes them.
4. Bring the mouse in the direction wanted (→ locks the red axis): the copy follows, its
   distance written.

<!-- src: a295e8f324a3 -->
   ![The gesture: the part clicked, →, the copy following the mouse, 100 typed, then 4x](../images/en/copy-line-05-gesture.png)

<!-- src: f3ad6b975b10 -->
   Type the distance: `100`, then Enter. One copy is put down.
5. Type the number of copies wanted: `4x`, then Enter. There are now four, at the same step.
   `/4` would put four over the distance typed.

<!-- src: d6df3adebeee -->
   ![Five slats, 100 apart](../images/en/copy-line-04-slats.png)

<!-- src: 60239103be04 -->
Right after, typing another distance or another number makes the copies again in their place.

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: 8c88326791f5 -->
Values are written in the “Measurements”, without clicking anywhere, and Enter applies them
([Typing values](values.md)).

<!-- src: 1ca334c990fa -->
- **The distance** (“Distance”): `100`, measured as the “Measure” says.
- **The number of copies**: `4x` for four copies at the step given, `/4` for four copies over
  the distance given.
- **Right after the copies**: another value makes them again in their place, from the same part,
  in the same direction, in a single step to undo: `/4` after `4x` puts the four copies over the
  distance. This holds as long as nothing else has been done or selected; Esc or an undo ends it.
  The next copies take the number typed again.

<!-- src: a6b0c2d92780 -->
## The options

<!-- src: 7ccc7169c6ff -->
They show in the tool's cards, under the ribbon, and are kept from one time to the next.

<!-- src: 4e4adf09d426 -->
![The options of “Copy Along Line”, numbered as below](../images/en/copy-line-02-options.png)

<!-- src: 7bfd49203434 -->
1. **“Selection”: “Context”**: a click takes the part or the module under the pointer, at the
   level of the context open.
2. **“Selection”: “Parts”**: a click takes the part under the pointer, at any depth.
3. **“Measure”: “Edge to Edge”**: the distance runs from the back of the original to the front
   of the last copy.
4. **“Measure”: “Center to Center”**: it runs from the original's centre to the last copy's
   centre; with one copy, it is the step.
5. **“Measure”: “Between Parts”**: it measures the gap between the original and the first copy,
   up to the last.
6. **“Axes”: “Model”**: copy along the model's axes.
7. **“Axes”: “Context”**: along the axes of the module holding the part.
8. **“Axes”: “Instance”**: along the part's own axes, even turned.
9. **“Mirror”**: a single copy, mirroring the original.

<!-- src: 033ee144f2c9 -->
## The keys

<!-- src: a48435575e3a -->
On Mac, the copy key is Option; elsewhere, Ctrl.

<!-- src: 132789407a87 -->
| Step | Key | Effect |
|---|---|---|
| Picking the part | Shift + click | Add or remove a part; release Shift to go on |
| Picking the part | drag | Rectangle: to the right, what it holds; to the left, what it touches |
| Placing | → ← ↑ | Lock the direction on the red, green or blue axis |
| Placing | Shift + `+`, Shift + `−` | One copy more, one fewer |
| Placing | Option, short press | Toggle “Mirror” |
| Any | Tab | Go to the next “Measure” |
| Any | Escape | Go back one step; at the start, let the selection go |
| Any | Enter | Apply the value typed |

<!-- src: 35f24959c721 -->
With no arrow, the direction follows the axis nearest the mouse on screen, or that of the face
of the part's box the mouse crosses.

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: db24bde60743 -->
- The copies start from the centre of the part's box; their boxes show dotted while placing.
- The mouse stops at the minimum distance, where the copies touch.
- “50 is less than the minimum distance of 120”: the distance typed would make the copies
  overlap.
- “A mirrored copy works for a single copy only”: the “Mirror” does not apply to several copies.
- The copies made, the selection is let go.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: b61d5bb36351 -->
- [Flip](flip.md): flip a part as in a mirror, in place.
- [Copy on Grid](copy-grid.md): copies in rows and columns.
- [Distribute](distribute.md): copies spaced between two points.
- [Move](move.md): one copy, or a row, from a point chosen.
