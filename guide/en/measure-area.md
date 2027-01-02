<!-- src: dca1e316f595 -->
# Measure Area

<!-- src: dbc36f23192d -->
“Measure area” gives you the area of a face, of several faces, or of whole parts. Use it to find out how
much surface you have to varnish, for example.

<!-- src: da8ad8d3d479 -->
Where: “Inspect” tab, “Measure” group.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: 7f0523c4e9c3 -->
1. Choose “Measure area”.

<!-- src: 8978dbdf1753 -->
   ![“Measure area” in the ribbon's “Measure” group](../images/en/measure-area-01-tool.png)

<!-- src: ac3fc00bcc4a -->
2. Click a face. It turns magenta and its area appears.

<!-- src: f4e177887541 -->
   ![The area of the top of a tabletop](../images/en/measure-area-02-face.png)

<!-- src: 70749e40244f -->
3. Hold Shift and click another face to add it. Only the total appears, with the number of faces.

<!-- src: a224c26f6d05 -->
   ![The total area of two faces](../images/en/measure-area-03-total.png)

<!-- src: 2cd05030bb64 -->
You can also hold down the mouse button and drag over the faces. Every face the pointer passes over is
measured.

<!-- src: b6e512851d90 -->
The measurement stays on the screen until your next click, which starts another one, or until you press
Esc. Nothing is added to the model.

<!-- src: 109b22f7869a -->
### The area of whole parts

<!-- src: 33e843cdb13e -->
Set the “Selection” option to “Parts” or “Context”. A click then measures all the faces of the part or
module, and you can drag a rectangle to measure several parts. Parts that are already selected are
measured right away.

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: 6f73ae45913f -->
You cannot type values with “Measure area”.

<!-- src: a6b0c2d92780 -->
## Options

<!-- src: 7a3932947a80 -->
The option is below the ribbon.

<!-- src: ca0f28016a78 -->
![The “Selection” option of “Measure area”, numbered as below](../images/en/measure-area-04-options.png)

<!-- src: a02512f9bbee -->
1. **“Selection”: “Context”**: click to measure the part or module under the pointer, at the level you
   are working in. Inside an open part, click to measure one of its bodies.
2. **“Selection”: “Parts”**: click to measure the part under the pointer, however deeply it is nested.
3. **“Selection”: “Faces”**: click to measure the face under the pointer. This is the default, and it
   does not change the “Selection” option of the other tools.

<!-- src: 033ee144f2c9 -->
## Keys

<!-- src: f0ee323e0086 -->
| Step | Key | Effect |
|---|---|---|
| Any | Tab | Switch from “Context” to “Parts”, then to “Faces” |
| Choosing | Shift + click | Add to the measurement, or remove from it |
| Choosing faces | Drag | Measure the faces you pass over. With Shift, add or remove them |
| Choosing parts | Drag | Draw a rectangle: to the right, it takes the parts entirely inside it; to the left, every part it touches |
| Dragging | Esc | Cancel and go back to the previous measurement |
| Measurement shown | Esc | Clear the measurement |

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: 19141657dc33 -->
- The area of a part includes all its faces, even those that touch another part.
- Hidden parts are not counted.
- When you leave the tool, the parts you chose with it do not stay selected.
- “Measuring”: on a large model, the calculation takes a moment. The result appears as soon as it is
  ready.
- “The measurement failed”: Skraft could not measure one of the items. It does not give a partial total.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: fac301156988 -->
- [Measure Length](measure-length.md): an edge, or the perimeter of a face.
- [Measure Volume](measure-volume.md): the volume and mass of a part.
- [The parts list](parts.md): the area of sheet goods to buy.
