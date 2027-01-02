<!-- src: 61fa83a09d7b -->
# Dimension

<!-- src: 27bd3f6170a9 -->
“Dimension” gives a length in a view: between two points, from a point to an edge, or between two
parallel edges.

<!-- src: e494b7e039ae -->
Where: “Annotate” tab, “Dimension” group, in the “Drawing” workspace. No default shortcut.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: 52b8846da686 -->
1. Choose “Dimension”.

<!-- src: ee78c57031b4 -->
   ![“Dimension” in the ribbon's “Dimension” group](../images/en/annotate-tools-01-dim-linear.png)

<!-- src: e2d1058823a1 -->
2. Click a first vertex in the view. A dotted line connects it to the pointer.
3. Click the second vertex.
4. Move the pointer to where you want the dimension. Above or below the points, it is horizontal. To
   their left or right, it is vertical. In between, it is aligned with the points. Click to place it.

<!-- src: 4e2894af2ee0 -->
   ![A dimension between two corners of the front view](../images/en/annotate-01-linear.png)

<!-- src: a1f52913755e -->
The tool stays active, so that you can place the next dimension.

<!-- src: 29901efddc94 -->
**From an edge.** Away from any vertex, your click picks a straight edge instead. From a vertex to an
edge, or between two parallel edges, the dimension gives the perpendicular distance. The edge is
extended with a line if necessary. You can pick the outline of a cylinder or cone seen from the side
like a straight edge.

<!-- src: bc7ba57338f6 -->
**From a center.** A pink disk marks the center of a circle, an arc or a regular polygon (a triangle, a
pentagon, a hexagon… but not a square). Between two centers, you get the center-to-center distance. From
the center of a regular prism to one of its corners, you get its radius.

<!-- src: fa4ec6e6d0fa -->
![The center-to-center distance from the hole to the post, and the radius of the post](../images/en/annotate-13-centres.png)

<!-- src: a6b0c2d92780 -->
## Options

<!-- src: c7c193ab5163 -->
The options are in the entity info when the dimension is selected.

<!-- src: 92a4d1842e1c -->
- **“Text”**: “Before” its line, in the “Middle” or “After” it. Choose “Automatic” to let Skraft decide.
- **“Arrows”**: “Inside” or “Outside”. Choose “Automatic” to let Skraft decide.
- **“Size”**: the height of its text. “Drawing” goes back to the height set for all dimensions.

<!-- src: 033ee144f2c9 -->
## Keys

<!-- src: c5039bfbc418 -->
| Step | Key | Effect |
|---|---|---|
| Second click, placing | Esc | Cancel the current dimension and go back to the first click |
| Any | Space | Finish and go back to “Select” |

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: 8bb9e9df6037 -->
- Both points must be in the same view.
- In an oblique or perspective view, the dimension runs along an axis of the model and gives [the true
  length](dimensions.md#in-an-oblique-or-perspective-view).
- “The exploded view moves these two parts apart. Measure them in a view that is not exploded”: in an
  [exploded view](explode-view.md), the distance between two parts that have moved apart would be wrong.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: f6b03644a434 -->
- [Dimensions](dimensions.md): their size, their grip, and oblique and perspective views.
- [Running Dimensions](dim-run.md): several points from the same origin.
- [Diameter](dim-diameter.md): the diameter of a rod seen from the side.
