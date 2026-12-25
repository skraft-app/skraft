<!-- src: 68bd9a13669e -->
# Select

<!-- src: 80cf1845acb2 -->
Use “Select” to select parts and modules in the view before you work on them: move them, copy them,
erase them or set their material in the “Entity Info”. It is the tool you come back to after using
any other.

<!-- src: 8bac88fe64cc -->
Where: “Selection” group, on the left of the ribbon, in every tab. Shortcut: Space.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: f35fcf0104dd -->
1. Choose “Select”, or press Space.

<!-- src: 7522a8d86ec8 -->
   ![“Select” in the ribbon's “Selection” group](../images/en/select-01-tool.png)

<!-- src: ffbba751f34e -->
2. Click a part. It is now selected, and its edges are blue.

<!-- src: 7da63c31fd65 -->
   ![The middle board is selected](../images/en/select-03-picked.png)

<!-- src: f9bf61db2d89 -->
3. To select several parts, drag a rectangle. Drag to the right to select what is entirely inside
   the rectangle, or to the left to select everything it touches.

<!-- src: 54332b63ca9b -->
   ![Seen from above: a rectangle dragged to the right has selected the first two boards](../images/en/select-04-window.png)

<!-- src: da0f59da28f7 -->
Shift + click a part to add it to the selection, or to remove it. Click an empty area to clear the
selection.

<!-- src: 39866074da0e -->
Double-click a module to open it. You can then select its parts one by one. Double-click a part to
open it and work on its solids. To go back up one level, click outside the item you have opened, or
double-click an empty area ([How Skraft models](modelling.md)).

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: 16123778f40f -->
You cannot type a value with “Select”.

<!-- src: a6b0c2d92780 -->
## Options

<!-- src: 99d85e67f092 -->
The option is in the context card, below the ribbon. Skraft remembers it for the next time you use
the tool. It applies to every tool that selects parts.

<!-- src: 3c73c4e319a8 -->
![The “Selection” option, numbered as below](../images/en/select-02-options.png)

<!-- src: 2650b3a8dd88 -->
1. **“Selection”: “Context”**: click to select the part or module under the pointer, at the level
   you have opened. In the model, a module is selected as a whole.
2. **“Selection”: “Parts”**: click to select the part under the pointer, no matter how deeply it is
   nested, without opening the modules that contain it. To select one of those modules instead, use
   the list that appears under the pointer.

<!-- src: 033ee144f2c9 -->
## Keys

<!-- src: 56caf0124743 -->
| Step | Key | Effect |
|---|---|---|
| Any | Shift + click | Add a part to the selection, or remove it |
| Any | Drag to the right | Window: select what is entirely inside the rectangle |
| Any | Drag to the left | Crossing: select everything the rectangle touches |
| Any | Double-click | Open a module or a part, or leave it |
| Any | Tab | Switch between “Context” and “Parts” |

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: c7b8f0425508 -->
- If there is a guide near the pointer, a click selects the guide rather than the part under it.
- Inside the part you have opened, clicking and dragging a rectangle work the same way, but select
  its bodies, both blanks and machinings ([Grouping and ungrouping](bodies.md)).
- “Select All” (⌘A) selects everything at the level you have opened ([Editing](editing.md)).
- Changing the “Selection” option clears the selection.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: fdd6076072a8 -->
- [Erase](erase.md): erase with a click.
- [Editing](editing.md): cut, copy, paste or erase the selection.
- [How Skraft models](modelling.md): modules and opened parts.
