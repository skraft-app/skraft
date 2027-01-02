<!-- src: d0a9f12cf0ce -->
# The Skraft window

<!-- src: 2d07a4ceb28a -->
The other pages of this guide refer to the areas of the window shown here. In this example, the
“Cuboid” tool is active and a cuboid has been drawn.

<!-- src: 334881b2ac47 -->
![The Skraft window with its areas numbered](../images/en/screen-01-window.png)

<!-- src: 09c4a821e043 -->
1. **The ribbon.** The workspaces are on the left: “Modeling” to draw, “Parts list” to count the
   parts and “Drawing” to prepare sheets for printing. On the right are the “Build”, “Compose”,
   “Inspect” and “Export” tabs, where the tools are arranged in groups such as “Draw”, “Manipulate”
   and “Reshape”. The active tool is highlighted. If you cannot see it, the place where it is found
   is highlighted instead: the name of the group if the tool is only in the group's menu, or the
   name of the tab if another tab is open.
2. **The tool options.** These are the settings of the active tool, so they change when you change
   tools. For the “Cuboid”, they include the “Offset” and the “Fillet”. If the window is too narrow
   to show all the options, the remaining ones move to the "»" menu at the end of the bar.
3. **“Entity Info”.** View and edit the name, dimensions and material of whatever is selected.
4. **“Materials”.** The “Materials”, “Coverings” and “Finishes” you can apply to parts.
5. **“Navigator”.** The parts and modules in the model, arranged as a tree. Click a row to select
   the item in the view. A colored line down the left edge leads from the file name to the module or
   part you are working in. Drag a row to move it: for example, drag a part onto a module to put it
   inside. While you are dragging, move close to the top or bottom of the list to scroll it, or
   pause on a collapsed row to expand it.
6. **The view bar.** This has the standard views, “Zoom Extents” to show the whole model, “Parallel
   Projection”, “X-Ray” to see inside the parts, and “Show Section Cut”. When you open a part,
   settings for that level appear at the bottom, such as “Hide Rest of Model”.
7. **The status bar.** On the left, it tells you what the active tool is waiting for: what to click
   and which keys you can use. On the right are the “Measurements”. Any value you type appears
   there, without having to click the field first.
8. **The [“Command Palette”](palette.md).** Find any command by name.
9. **[“Support”](support.md).** Support the development of Skraft with a donation.
10. **The remote control icon.** It is pale when remote control is off. Click it to open a menu
    where you can turn remote control on for a script or an [AI assistant](ai-assistant.md) (see
    [Remote control](advanced.md#remote-control)).
11. **The [“Preferences”](preferences.md).** The settings of the app, in six tabs: “General”,
    “Model”, “Navigation”, “Interface”, “Rendering” and “Shortcuts”.

<!-- src: 9023fd36bcdc -->
The **view** in the middle shows the model in 3D with its three axes: red, green and blue (the
vertical one). Click the title of a panel (areas 3 to 5) to collapse it, or drag the title to move
the panel.

<!-- src: d170d35ed752 -->
**Messages** appear at the bottom center: a part was created, an operation was refused, a file was
saved. Most of them disappear on their own, and you can click a message to close it. When a dialog
is open, the rest of the window is dimmed, but messages stay readable on top.

<!-- src: f04b7286f58a -->
The title bar at the top also contains the “File” menu, the undo and redo buttons, and a tab for
each open document. To open this guide, choose “User Guide” in the “File” menu.

<!-- src: bc70b742a295 -->
## “Entity Info”

<!-- src: 517227226121 -->
This panel shows what is selected and lets you change it. Its title tells you what the item is and gives
its dimensions. If there are several instances, their number appears below.

<!-- src: f4da59aecc13 -->
![The “Entity Info” of a part placed twice](../images/en/screen-02-entity-info.png)

<!-- src: 16c2cac4c716 -->
For a part, a module or a body, a line separates two sections:

<!-- src: fd15022eadcc -->
- **Above the line is what all the instances share**: the name, the material, the source, the finish,
  the radius of a round… If you change something here, it changes on every instance.
- **Below it, under the “Instance” title, is what belongs only to the selected instance**: its
  “Instance name”, and its “Position” or, for a body, its “Role”.

<!-- src: ac66f2e772d3 -->
The “Role” of a body is “Machining” (it removes material), “Blank” (it adds material) or “Intersection”
(only the material it overlaps is kept). The setting is grayed out when the body follows another part, and
its tooltip tells you why.

<!-- src: a6af88a8112a -->
For a part or a module, the section above the line ends with its “Volume” and, if all its materials have
a density, its “Mass”. To measure several parts together, use [Measure Volume](measure-volume.md).

<!-- src: d39e3a12a56c -->
The panel grows by itself to show everything it contains, if the window is tall enough. To set its height
yourself, drag its bottom edge. Double-click that edge to fit the panel to its content and let it grow by
itself again.

<!-- src: 9d544e7282b3 -->
## The order of the “Navigator”

<!-- src: 768281855cf9 -->
At each level of the tree, modules come before parts. Inside a part, compositions come before the other
bodies. At first, the items of each kind are in the order you created them.

<!-- src: 98720709ec13 -->
Click “Sort by name”, the button to the right of the search field, to put the items of each kind in
alphabetical order:

<!-- src: dfcdf22d59bb -->
1. First by the name of the module, part or body, so the instances of the same part stay together.
2. Then by the name of the instance. Instances without a name come last.

<!-- src: 5255cdef92d8 -->
Numbers are sorted by value, so 2 comes before 10. Click the button again to go back to the order of
creation. Only the display changes, not the model.
