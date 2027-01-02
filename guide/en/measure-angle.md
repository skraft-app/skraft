<!-- src: a9cdfb704032 -->
# Measure Angle

<!-- src: c55d9cc0a237 -->
“Measure angle” gives you the angle between two edges, between two faces, between an edge and a face, or
between three points. It also draws a guide at a given angle from an edge. A guide is a dashed line that
every tool can then snap to.

<!-- src: da8ad8d3d479 -->
Where: “Inspect” tab, “Measure” group.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: f7b9438af776 -->
1. Choose “Measure angle”.

<!-- src: ff20ac890927 -->
   ![“Measure angle” in the ribbon's “Measure” group](../images/en/measure-angle-01-tool.png)

<!-- src: f2b135a69303 -->
2. Click a first straight edge. It turns magenta.
3. Move the pointer over a second edge. The angle already appears. Click to keep it on the screen. The
   angle on the other side is shown next to it in a paler color: here, 45° for the cut and 135° for the
   other side.

<!-- src: d08a13649770 -->
   ![The angle between two edges of a mitered board](../images/en/measure-angle-02-edges.png)

<!-- src: b6e512851d90 -->
The measurement stays on the screen until your next click, which starts another one, or until you press
Esc. Nothing is added to the model.

<!-- src: 662fb6a8ed78 -->
You can also click a guide or an axis of the model instead of an edge.

<!-- src: 0f099027a0a2 -->
### Between two faces

<!-- src: 3d401f3dfabb -->
Click two flat faces. If they meet along a straight edge of the same part, you get the angle of the
material: 45° for the pointed end shown here, or more than 180° in an inside corner.

<!-- src: 905c3307298e -->
If the faces belong to two parts that touch, the angle appears where the faces meet, on the visible
side. Between a tabletop and a block standing on it, for example, it is 90°.

<!-- src: 25d479763ded -->
The angle is the same all along the line where the two faces meet. It therefore follows the pointer over
the second face, and your click fixes its position.

<!-- src: 0c68168e223b -->
![The angle between the front face and the cut face](../images/en/measure-angle-03-faces.png)

<!-- src: 8097db8545b7 -->
To get the angle between an edge and a face, click one and then the other, in either order.

<!-- src: f7bdf32e66d2 -->
### Between three points

<!-- src: 40222f96e306 -->
Click a vertex, which becomes the vertex of the angle, then click a point on each side.

<!-- src: 17d2c8415969 -->
### Placing the angle at an exact point

<!-- src: 81fcdc55e554 -->
The angle appears where the two edges cross. To place it somewhere else, hold the edge with Shift:

<!-- src: e62146af3049 -->
1. Move the pointer over the edge and hold down Shift. The edge stays selected when the pointer leaves
   it.
2. Point to a vertex, a midpoint or an intersection, and click. Release Shift.

<!-- src: b2622b40e747 -->
   ![The front edge held with Shift while the pointer is on the back corner](../images/en/measure-angle-04-kept.png)

<!-- src: c8aee11aa83d -->
This works for the first item as well as the second, and for a face as well as an edge. The angle itself
does not change, only its position. If you then type an angle for a guide, the guide goes through that
point.

<!-- src: 2cb8fa0914fe -->
### Drawing a guide at a given angle

<!-- src: e5e9c5607cfe -->
1. Click the edge the angle starts from. If the guide has to go through an exact point, hold the edge
   with Shift and click that point.
2. Move the pointer to the side where you want the guide.
3. Type the angle: `30`, then Enter.

<!-- src: 75e151f00981 -->
   ![A guide at 30° from the front edge, through the back corner](../images/en/measure-angle-05-guide.png)

<!-- src: 79fdba748bec -->
You can also type an angle after clicking two edges. The guide is then drawn in the plane of the two
edges, through the point where they cross, and the angle is measured from the first edge.

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: 8c88326791f5 -->
Just start typing: there is no field to click first. The values appear in the “Measurements”, and
Enter applies them (see [Typing values](values.md)).

<!-- src: fc64dd48eb37 -->
- **A guide** (“Angle”): type `30`, in degrees, measured from the first side in the direction of the
  angle shown. Type `-30` to turn the other way.
- **Right after drawing the guide**: type another angle to draw the guide again in its place. There is
  only one step to undo.

<!-- src: a6b0c2d92780 -->
## Options

<!-- src: d26045e95558 -->
“Measure angle” has no options.

<!-- src: 033ee144f2c9 -->
## Keys

<!-- src: 08437cda5b46 -->
| Step | Key | Effect |
|---|---|---|
| Choosing an edge or a face | Hold Shift | Keep what is under the pointer, and aim at an exact point |
| Point on a side | Hold Shift | Keep the suggested direction |
| Point on a side | → ← ↑ | Stay on the red, green or blue axis |
| All | Esc | Go back to the start |
| Second click, angle shown | Enter | Draw the guide at the angle you typed |

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: 479d5a07fe2c -->
- Two edges that do not cross still have an angle. It appears on the first edge, where that edge comes
  closest to the second one. A fine dotted line connects the two edges.
- If the vertex of the angle is off the screen or under a panel, the angle appears where you clicked the
  first edge. A fine dotted line leads to the actual vertex. If you type an angle for a guide, the guide
  goes through that vertex.
- “Click a straight edge, a flat face or a vertex”: there is nothing to measure under the pointer.
- “No angle on a curved face: point to a planar face, a straight edge, or a vertex”: this message appears
  as soon as the pointer is over a curved face, and the pointer turns into a no-entry sign.
- “This is the same element. Click another one”: your second click is on the edge or face you already
  clicked.
- “This point is the vertex of the angle. Click farther away”: to set a side, click a point other than
  the vertex.
- “A face gives the guide no direction. Start from an edge or a vertex”: you typed an angle after
  clicking a face.
- You can select, move and erase a guide like a part. “Delete Guides” erases all of them at once.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: 0d86efd32f55 -->
- [Measure Distance](measure.md): measure lengths, and draw parallel or circular guides.
- [Rotate](rotate.md): turn a part by a given angle.
- [Typing values](values.md): units, calculations and lists.
