<!-- src: 898b42b5f341 -->
# Running Dimensions

<!-- src: 17230a11dcdb -->
“Running Dimensions” measures several points from the same origin, on a single line. This is handy
for marking out or drilling, because errors do not add up.

<!-- src: e494b7e039ae -->
Where: “Annotate” tab, “Dimension” group, in the “Drawing” workspace. No default shortcut.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: 74087eebe11e -->
1. Choose “Running Dimensions”.

<!-- src: 9172c542c30d -->
   ![“Running Dimensions” in the ribbon's “Dimension” group](../images/en/annotate-tools-02-dim-run.png)

<!-- src: 493889a31437 -->
2. Click the origin, which is a vertex or a center in a view. A small circle marks it.
3. Click the points to dimension. Click a point again to remove it.
4. Click away from the points to place the line. It is horizontal or vertical, depending on where the
   pointer is, and it snaps to the line of a nearby dimension.

<!-- src: 45cbffb7ba67 -->
To change running dimensions you have already placed, choose the tool and click their line. You can
then add or remove points, and place the line again. Press Esc to leave them as they were.

<!-- src: 113129a17fc0 -->
![Running dimensions being changed to add the right edge of the panel, at 720](../images/en/machinings-03-run.png)

<!-- src: a6b0c2d92780 -->
## Options

<!-- src: c7c193ab5163 -->
The options are in the entity info when the dimension is selected.

<!-- src: b2aa0952351b -->
- **“Size”**: the height of its text. “Drawing” goes back to the height set for all dimensions.

<!-- src: 033ee144f2c9 -->
## Keys

<!-- src: d8cfb516515d -->
| Step | Key | Effect |
|---|---|---|
| Points, placing | Click a dimensioned point | Remove that point |
| Points, placing | Esc | Cancel, or leave the dimensions you were changing as they were |
| Any | Space | Finish and go back to “Select” |

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: 605f57e1d2ff -->
- When a point is inside the part, a fine line connects it to its value. The line is a center line if it
  leads to a center, and a solid line if it leads to a vertex.
- The values have no sign, unless there are points on both sides of the origin. In that case, the values
  on the left or at the bottom are negative.
- This tool does not work in isometric or perspective views.
- “The exploded view moves these two parts apart. Measure them in a view that is not exploded”: the
  points must be on parts that the [exploded view](explode-view.md) does not move apart.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: fd4027e24111 -->
- [Dimensions](dimensions.md): their size, their grip, and oblique and perspective views.
- [Dimension](dim-linear.md): a single length.
- [Dimensioning the machinings](dimension-machinings.md): running dimensions that are placed for you.
