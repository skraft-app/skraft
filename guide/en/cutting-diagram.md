<!-- src: 2a8fda18cff3 -->
# Making a cutting diagram

<!-- src: 41c3fb92b009 -->
Tables of sheets and profiles have a “Cutting diagram” button, with an icon, on the right of their
title. Clicking it first opens the settings of the cutting diagram for that group:

<!-- src: f03874784f9f -->
- The type of cutting diagram. “Guillotine” cuts the parts out of a sheet with cuts that run all the
  way across. “Rectangle” places the parts freely on the sheet, for a machine that can cut around
  them, such as a CNC router or a laser cutter. “Bar” cuts lengths from bars, either profiles or
  sheets cut into strips.
- The “Material” tab. Under “Standard sheets” or “Standard bars”, each row is a size you can use,
  with the number available. Leave the number empty to use as many as needed. Click a row to change
  its size, and use “+” and “−” to add and remove rows. Under “Sheet offcuts” or “Bar offcuts”,
  enter the offcuts you have. They cost nothing and are used first. Type the length, width and
  quantity in one go, as in `1850x900x2`. Press `+` to start a new row and `-` to remove the current
  one.
- The “Settings” tab. “Spacing” is the distance between parts (the saw kerf), and “Margin” is the
  width trimmed off the edges. For the guillotine type, you can also set the number of cutting
  “Stages”, the direction of the “First cuts” and the “Stage order”. For the guillotine and bar
  types, “Offcuts kept” sets which offcuts are worth keeping: “All”, “At least” a given size (a
  “Minimum length” for bars), or “None”. Under “Display”, “Origin” sets the corner of the sheet, or
  the end of the bar, from which the diagram is measured and drawn. “Part shapes”, described
  [Part shapes](diagram-shapes.md), is available for every type except bars. For the guillotine type,
  “Highlight” keeps the “First cuts” highlighted.

<!-- src: 30d18a140565 -->
“Stage order” sets the order of adjacent strips and parts at each cutting stage. “By decreasing
size” puts the largest first, and “By decreasing density” puts the fullest first. The size of a
strip is that of its parts, without any offcut it contains. Offcuts go last. The exception is a
strip whose offcut runs along the edge of the sheet: it stays there, so that the offcut remains in
one piece. Sorting only changes the order, not the cuts or the offcuts themselves.

<!-- src: 7ba12f73cf41 -->
Each group remembers its settings. Use the “Presets” menu to save them as “My defaults”, which
apply to any group without settings of its own, or as a named preset such as "Table saw" or "CNC"
that you can apply in one click. Presets do not include formats and offcuts, which stay with the
group.

<!-- src: 03caeb6abca2 -->
![The cutting diagram settings for the 18 mm parts](../images/en/parts-06-settings.png)
