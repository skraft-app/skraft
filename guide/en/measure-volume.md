<!-- src: dd7f4030d5ea -->
# Measure Volume

<!-- src: 07df35ca91c0 -->
“Measure volume” gives you the volume of a part, a module or several parts. It also gives their mass if
their materials have a density.

<!-- src: da8ad8d3d479 -->
Where: “Inspect” tab, “Measure” group.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: e34e0b9681fa -->
1. Choose “Measure volume”.

<!-- src: 5722e0dd2e92 -->
   ![“Measure volume” in the ribbon's “Measure” group](../images/en/measure-volume-01-tool.png)

<!-- src: 670519d69248 -->
2. Click a part or a module. It turns blue and its volume appears.

<!-- src: da7829c2d71c -->
   ![The volume of a tabletop](../images/en/measure-volume-02-part.png)

<!-- src: 6f02cca124e9 -->
3. Hold Shift and click another part to add it. Only the total appears, with the number of parts.

<!-- src: b66abc0a8138 -->
   ![The total volume of two parts](../images/en/measure-volume-03-total.png)

<!-- src: 36c7528a5a3d -->
Drag a rectangle to measure several parts at once. Parts that are already selected when you choose the
tool are measured right away.

<!-- src: b6e512851d90 -->
The measurement stays on the screen until your next click, which starts another one, or until you press
Esc. Nothing is added to the model.

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: 1d3bcbd30d90 -->
You cannot type values with “Measure volume”.

<!-- src: a6b0c2d92780 -->
## Options

<!-- src: 1cee09e91a88 -->
The option is below the ribbon. Skraft remembers it for the next time, and it is shared by all the tools
that select.

<!-- src: 01ce291607ae -->
![The “Selection” option of “Measure volume”, numbered as below](../images/en/measure-volume-04-options.png)

<!-- src: 1261f270508f -->
1. **“Selection”: “Context”**: click to measure the part or module under the pointer, at the level you
   are working in.
2. **“Selection”: “Parts”**: click to measure the part under the pointer, however deeply it is nested.

<!-- src: 1b991a2bc94c -->
Inside an open part, the option disappears: click to measure one of its bodies.

<!-- src: 033ee144f2c9 -->
## Keys

<!-- src: e68e707f2c14 -->
| Step | Key | Effect |
|---|---|---|
| Any | Tab | Switch between “Context” and “Parts” |
| Choosing | Shift + click | Add to the measurement, or remove from it |
| Choosing | Drag | Draw a rectangle: to the right, it takes the parts entirely inside it; to the left, every part it touches |
| Measurement shown | Esc | Clear the measurement |

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: 1aa8db912446 -->
- The mass appears when every part you measure has a material with a [density](materials.md).
- The “Entity Info” also gives the volume and mass of the selected part or module.
- Hidden parts are not counted.
- When you leave the tool, the parts you chose with it do not stay selected.
- “Measuring”: on a large model, the calculation takes a moment. The result appears as soon as it is
  ready.
- “The measurement failed”: Skraft could not measure one of the parts. It does not give a partial total.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: adc3eda0bc9f -->
- [Measure Area](measure-area.md): the area of a face or a part.
- [Materials](materials.md): set the density of a material.
