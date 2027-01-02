<!-- src: 1f26a3716096 -->
# Measure Length

<!-- src: e56bafa4a21f -->
“Measure length” gives you the length of a straight or curved edge, the total length of several edges, or
the perimeter of a face. For the distance between two points, use [Measure Distance](measure.md).

<!-- src: da8ad8d3d479 -->
Where: “Inspect” tab, “Measure” group.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: 9b8bafe4d397 -->
1. Choose “Measure length”.

<!-- src: dbdc2a6ac31f -->
   ![“Measure length” in the ribbon's “Measure” group](../images/en/measure-length-01-tool.png)

<!-- src: 60d883fbe3f8 -->
2. Click an edge. It turns magenta and its length appears. Edges that continue it smoothly, without a
   corner, are measured with it: here, the front of the tabletop, its two rounds and its sides.

<!-- src: c52c39cde116 -->
   ![The length of the rounded edge of a tabletop](../images/en/measure-length-02-edge.png)

<!-- src: 6424bdd43961 -->
3. To get a perimeter, click the face, away from its edges. Its whole contour is measured, including the
   contours of its holes.

<!-- src: d10c01cc20a2 -->
   ![The perimeter of the top of the tabletop](../images/en/measure-length-03-perimeter.png)

<!-- src: b6e512851d90 -->
The measurement stays on the screen until your next click, which starts another one, or until you press
Esc. Nothing is added to the model.

<!-- src: 8e7c3725b98b -->
### Adding up several edges

<!-- src: 22e276b845a3 -->
Hold Shift and click to add an edge or the contour of a face. Do it again to remove it. Only the total
appears, with the number of edges.

<!-- src: 3d1d7cfab909 -->
You can also hold down the mouse button and drag. Every edge the pointer crosses is measured.

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: 5f677fe9e009 -->
You cannot type values with “Measure length”.

<!-- src: a6b0c2d92780 -->
## Options

<!-- src: 2c78ed6c7092 -->
“Measure length” has no options.

<!-- src: 033ee144f2c9 -->
## Keys

<!-- src: 1a9d0ac04bd0 -->
| Step | Key | Effect |
|---|---|---|
| Choosing an edge or a face | Shift + click | Add to the measurement, or remove from it |
| Choosing an edge or a face | Drag | Measure the edges you cross |
| Dragging | Shift at the start | Add the edges you cross, or remove them if the first one was already measured |
| Dragging | Esc | Cancel and go back to the previous measurement |
| Measurement shown | Esc | Clear the measurement |

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: 7c911b793a5a -->
- The length is given in the unit of the model, and also in meters from 1 m upward.
- An edge counts only once, even between two faces you measure together. The total is the length of
  everything shown in magenta.
- An edge that continues into a round is always measured with it.
- “Measuring”: on a complex shape, the calculation takes a moment. The result appears as soon as it is
  ready.
- “The measurement failed”: Skraft could not measure one of the edges.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: b3c59620b4ab -->
- [Measure Distance](measure.md): from one point to another, and guides.
- [Measure Area](measure-area.md): the area of a face or a part.
