<!-- src: dfad24a474c8 -->
# Sorting and numbering

<!-- src: 1abdbc9323f3 -->
## Sorting

<!-- src: 186dfe4d8c73 -->
Click the gear icon at the end of the list's title bar to open the “Options”. As in OpenCutList, the
“Sort” tab sets the order of the groups and of the parts within each group:

<!-- src: 1b97266455f8 -->
- “Group order”: “Material category”, “Material name”, “Standard width”, “Standard thickness”.
- “Part order”: “Thickness”, “Length”, “Width”, “Quantity”, “Name”.

<!-- src: 1ad2d10b341a -->
The list is sorted by the first property, and the next ones are used to break ties. Drag a property to
change its position. Click the button at the end of its box to switch between ascending and
descending order. By default, groups are sorted by type, then by name, with the thickest first. Parts
are sorted by thickness, length and width, with the largest first. Dimensions are compared as they
are displayed: if the document shows whole millimeters, a thickness of 18.0004 counts as 18. Parts
without a material always come at the end, followed by the items to buy.

<!-- src: 128576ce596c -->
Clicking a column header does not sort the list.

<!-- src: 977212211d19 -->
Click “Apply” to apply the options to the document. They are saved with it, and you can undo the
change. Use the “Presets” to save options and reuse them. A document whose options were never set
uses “My defaults”.

<!-- src: 241da4898a11 -->
![The options of the list, with the sort order of the groups and of the parts](../images/en/parts-03-sort.png)

<!-- src: 82e9df471657 -->
## Numbering the parts

<!-- src: 3d41ef5174ea -->
The “No.” column gives each part a mark, which is the same in the list, in print and in the cutting
diagrams. The marks follow the sort order. To change how they work, open the “Numbering” tab of the
“Options”:

<!-- src: 5f69533cb203 -->
- “Marks”: “Letters” (A, B, C… then AA, AB) or “Numbers” (1, 2, 3…).
- “Sequence”: with “By group”, each group starts again from the beginning. With “Continuous”, a
  single sequence runs through the whole list.

<!-- src: 623881eb16cd -->
![The “Numbering” tab, with numbers in a single sequence](../images/en/parts-18-numbering.png)

<!-- src: 2b18e830a850 -->
By group, two parts made of different materials can have the same mark, such as A. With a continuous
sequence, each row has its own mark, and its own color in the cutting diagrams.

<!-- src: 8b87aee98d1d -->
If you add a part or change its dimensions, the marks of the parts after it may shift.
