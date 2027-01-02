<!-- src: dc05e7c48b7e -->
# Preferences

<!-- src: fe359c4d1528 -->
Use the “Preferences” to set up Skraft the way you like it: language, units, mouse, colors and
shortcuts. To open them, click their button on the right of the title bar, or press ⌘, (Ctrl+, if
you are not on a Mac).

<!-- src: 2ad4585efdcd -->
Changes take effect right away and are saved automatically. Closing the window, with its cross or
with Esc, does not undo anything. The preferences are your own and apply to all documents, except
for those in the “Model” tab, which are saved in the document.

<!-- src: 6876bd7ab2c1 -->
## General

<!-- src: ed22937ccb47 -->
- “Language”: the language of the interface. “System (English)” follows the language of your
  computer.
- “Reopen documents at launch”: when Skraft starts, it reopens the saved documents that were open
  when you quit.
- “Check for updates”: at launch, at most once a day, Skraft asks for the number of the latest
  version. No personal data and no documents are sent.
- “Show news”: the [news about Skraft](support.md#news), on the home page.
- “History memory”: how much memory the undo and redo steps of all the open documents can use
  together. Beyond that, the oldest steps are forgotten. Increase it to go further back in large
  models, or decrease it if your computer does not have much memory.
- “Remote control” and “Remote control port”: let a script or an AI assistant [control
  Skraft](advanced.md#remote-control).

<!-- src: da90bcea2640 -->
The web version does not have document reopening, updates or remote control.

<!-- src: 0f400b2ba168 -->
## Model

<!-- src: 254dc97c2ba4 -->
These settings belong to the current document. They are saved with it, and you can undo a change to
them like any other. When no document is open, the tab is empty.

<!-- src: 330ec8a1546e -->
![The “Model” tab of the preferences](../images/en/preferences-01-model.png)

<!-- src: 47782a82ac82 -->
**“Display”** sets what the view shows:

<!-- src: 0b606847d387 -->
- “Grid”, “Axes”, “Guides”, “Silhouettes” and “Tangent edges”: see [The view](view.md).
- “Hide Rest of Model”: while you edit a part or a module, everything around it disappears instead
  of being faded.
- “Hide Rest of Part”: does the same for the rest of the part while you edit a profile or a
  composition.
- “Show Combined Result”: while you edit the bodies of a part, the finished part is drawn in their
  place.

<!-- src: 539d48b754d2 -->
**“Units”** sets how dimensions are written:

<!-- src: 4a8ef6991f0c -->
- “Lengths”: the unit of the document. It also applies to a [value you type](values.md) without a
  unit.
- “Decimals”: the number of digits after the decimal point, from 0 to 6. Only the display is
  rounded: the model keeps its exact dimensions.
- “Show the unit”: "12.5 mm" rather than "12.5".
- “Example”: a length written with the settings you chose. A ~ sign in front of it means that it is
  rounded.
- “Currency symbol”: the symbol used for the prices of [materials](materials.md) and for costs. Type
  any symbol you like: €, CHF, zł. Skraft does not convert amounts, so changing the symbol only changes
  what is displayed.
- “Costs”: with or without cents. A price you typed always keeps its cents.

<!-- src: 90343dfcdced -->
The position of the symbol and the thousands separator follow your system settings.

<!-- src: abf6a582400f -->
To use these settings in your future documents, click “Use for new models”. Existing documents do
not change. Conversely, “Restore default settings” gives the current document the settings used for
new models.

<!-- src: 052b164fe146 -->
## Navigation

<!-- src: 0962ff104ce9 -->
This tab sets up the mouse and the trackpad in the 3D view: first the navigation style, borrowed
from another program, then each gesture.

<!-- src: 77723a7713c3 -->
![The “Navigation” tab of the preferences](../images/en/preferences-02-navigation.png)

<!-- src: 40ca5422241e -->
- **“Navigation style”**: “Based on” sets which program's gestures to use, and “Orbit pivot” sets
  the point that the view orbits around.
- **“Mouse”** and **“Trackpad”**: each gesture and its direction. See [Setting up the
  mouse](view.md#setting-up-the-mouse) for details.
- **“Speeds”**: the speed of “Orbit” and “Zoom”. With “Zoom target” set to “toward the cursor”, the
  view zooms in on what is under the pointer. If you clear this option, it zooms in on the center of
  the view.

<!-- src: 65c60dc08e83 -->
“Defaults”, at the bottom of the tab, resets all the navigation settings to what they were at the
first launch.

<!-- src: 1ee1ffab6329 -->
## Interface

<!-- src: 2189ee435450 -->
![The “Interface” tab of the preferences](../images/en/preferences-03-interface.png)

<!-- src: 84874bffe2a2 -->
- “Theme”: “Light”, “Dark”, or “System” to follow your computer.
- “Palette”: the colors of the interface. Choose “Navy”, “Warm” or “Graphite”.
- “Interface zoom”: the size of texts and buttons, from 75 to 200%. On the keyboard, use ⌘+ and ⌘−
  (Ctrl if you are not on a Mac), and ⌘0 to return to 100%. In the web version, these keys belong to
  the browser.
- “Ribbon labels”: the names of the tools under their icons.
- “Panels”: which panels the current workspace shows. Each workspace has its own.

<!-- src: 8b223fa0a369 -->
## Rendering

<!-- src: dc6e8effc482 -->
![The “Rendering” tab of the preferences](../images/en/preferences-04-render.png)

<!-- src: c91101807b93 -->
- “Quality”: “Smooth” gives the best images. “Light” is much easier on the graphics card, but edges
  are less smooth and textures less detailed. Choose it if the view is slow or if Skraft runs out of
  graphics memory.
- “Render Statistics”: what it costs to draw the view, shown in one of its corners (see [Going
  further](advanced.md)).

<!-- src: aab770369221 -->
## Shortcuts

<!-- src: 7d3f28552402 -->
This tab lists all the commands by menu, each with its shortcut. Use the search field to find a
command by its name or by its shortcut.

<!-- src: ab061450c529 -->
1. Click a command. “Type the shortcut” appears in place of its keys.
2. Type the new shortcut. Press Esc to keep the old one, or ⌫ to remove it and leave the command
   without a shortcut.

<!-- src: 9d5b3b718321 -->
   ![A command waiting for its shortcut](../images/en/preferences-05-shortcuts.png)

<!-- src: 95cc652f502a -->
When you have changed a shortcut, an arrow appears on its row. Click it to restore the original
shortcut. A warning sign means that two commands share the same shortcut: hover over it to see the
other command. The key for “Erase” is fixed, so you cannot change it.
