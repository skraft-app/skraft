<!-- src: c5c9205c85a9 -->
# The view

<!-- src: ee229a7f241f -->
The view shows the model in 3D. You can orbit, zoom and pan with the mouse or the trackpad. The
gestures depend on the navigation style you choose in the “Preferences”.

<!-- src: 3100d593f6b8 -->
## Orbiting, zooming and panning

<!-- src: 494b3ba3e818 -->
With the default navigation style, which is SketchUp's, the gestures are:

<!-- src: 0b4703ce0a47 -->
| Gesture | Effect |
|---|---|
| Drag with the middle button | Rotate around the point under the pointer (orbit) |
| ⌥ + drag with the middle button (Ctrl on other systems) | Rotate freely (free orbit) |
| Shift + drag with the middle button | Move sideways, up or down (pan) |
| Wheel | Zoom toward the pointer |
| Double-click with the middle button | Center the view on the point under the pointer |
| Two fingers on the trackpad | Orbit. With Shift, pan. With ⌥ (Alt), free orbit |
| Pinch on the trackpad, or ⌃ or ⌘ + two fingers (Ctrl on other systems) | Zoom |

<!-- src: 4cfe947e5eb5 -->
Orbiting keeps the vertical direction of the model upright on the screen. There is no limit: if you
keep going past the top, you pass over the model and see it upside down.

<!-- src: 6146abc0f6b7 -->
Free orbit rotates the view around its own axes, so the view can tilt. This is useful for looking
straight at a part placed at an angle, for example. Press or release ⌥ during the gesture to switch
between orbit and free orbit. Afterward, a normal orbit gradually straightens the view as it
rotates. A standard view straightens it at once.

<!-- src: 6532194137fd -->
![The view tilted with free orbit](../images/en/view-08-free-orbit.png)

<!-- src: 1ba1cedc17e3 -->
## Setting up the mouse

<!-- src: d92e8a01e0c1 -->
In the “Preferences”, on the “Navigation” tab, use the “Based on” setting to get the same controls
as SketchUp, Fusion 360, SolidWorks, Onshape, Rhino or Blender. With the Onshape style, the right
button orbits freely, and holding Alt (⌥) keeps the vertical direction upright.

<!-- src: 1bc14f930b97 -->
You can then change each gesture. The drawing of the mouse links each button to its gestures: the
middle button, the right button and the two side buttons, “Button 4” and “Button 5”. The left button
is reserved for the tools. Click a button on the drawing, or its tab below the drawing, to see its
gestures, one per line. On each line, choose the keys to hold (⇧, ⌃, ⌥, ⌘ on a Mac; Shift, Ctrl, Alt
on other systems), the trigger (“Drag”, “Click” or “Double-click”) and the action (“Orbit”, “Pan”,
“Zoom Extents”, “Previous View”…). Click “Add a gesture” to add a line, or the cross to remove one.
As soon as you change a gesture, the style becomes “Custom (Onshape)”, for example. Click “Restore
Onshape” to go back to the original style.

<!-- src: 3ab9c321008e -->
You can reverse the zoom direction separately for the mouse and the trackpad. For the mouse, select
“reverse direction” next to “Wheel”. For the trackpad, select the same checkbox in the “Trackpad”
section, on the “⌃ / ⌘ + two fingers” line (“Ctrl + two fingers” on other systems). The direction of
the pinch gesture never changes.

<!-- src: 6d231e1e3fa5 -->
To test your mouse, place the pointer over the drawing and press one of the mouse buttons. The
button that Skraft receives is highlighted, and you can then change its settings. If nothing is
highlighted, Skraft is not receiving that button. If Skraft receives a keyboard shortcut instead,
the line below the drawing tells you so:

<!-- src: 84ddd0ebf92f -->
![A shortcut received instead of a button](../images/en/view-12-mouse-shortcut.png)

<!-- src: a905ce97a014 -->
In that case, the mouse driver is sending the shortcut instead of the button. This happens with some
CAD mice (3Dconnexion, Logitech…), whose software has separate button settings for each application.
In that software, set the buttons for Skraft: a middle button click for the middle button, and the
browser's "Back" and "Forward" buttons for the side buttons. Skraft does not recognize any buttons
other than these five.

<!-- src: 6ed5507bf8bd -->
## The view bar

<!-- src: 2000620efdea -->
The view bar, on the left edge of the view, contains the view settings. Drag it by its grip to move
it to the right edge. The first button opens the “Standard Views”: “Top”, “Front”, “Right”, “Back”,
“Left” and “Iso”. The next buttons are “Zoom Extents”, “Parallel Projection”, “X-Ray” and “Show
Section Cut”. The last button, ▾, lists more commands that you can pin to the bar. Hover over a
command in the list to read what it does at the bottom of the list.

<!-- src: dccd19126cce -->
Below a line at the bottom of the bar are settings that depend on what you have opened. Only the
settings that apply appear there: “Hide Rest of Model” inside a part or module, “Hide Rest of Part”
inside a composition or profile, and “Show Combined Result” inside a part or composition. When a
setting does not apply, it is grayed out in the ▾ list, which tells you where you can use it.

<!-- src: 87980cb97171 -->
![The bottom of the view bar inside an open part](../images/en/view-11-bar-level.png)

<!-- src: e91071f57e4d -->
The standard views and zoom commands are also in the ribbon, in the “View” group of the “Inspect”
tab. Their shortcuts are listed below (⌘ on a Mac, Ctrl on other systems):

<!-- src: b9003544df14 -->
| Command | Shortcut |
|---|---|
| “Top” | ⌘1 |
| “Front” | ⌘2 |
| “Right” | ⌘3 |
| “Back” | ⌘4 |
| “Left” | ⌘5 |
| “Iso” | ⌘6 |
| “Zoom Extents” | Shift+Z |
| “Hide Rest of Model” | W |
| “Hide Rest of Part” | Shift+W |

<!-- src: e83bad8aaa94 -->
![The view bar: “Standard Views” at the top](../images/en/view-01-bar.png)

<!-- src: 93b1eeede046 -->
Here are the top view and the front view:

<!-- src: c782160e37f2 -->
![Top view](../images/en/view-02-top.png)

<!-- src: 2461b97c736d -->
![Front view](../images/en/view-03-front.png)

<!-- src: 65d9a96cdd34 -->
## Framing

<!-- src: 387031aea8d6 -->
“Zoom Extents” (Shift+Z) fits the whole model in the view. “Zoom Selection” fits only the selection,
without changing the direction of the view. In a large model, this takes you straight to a small
part. You can find it in the “View” group of the ribbon, in the ▾ list of the view bar and in the
[“Command Palette”](palette.md). You can also right-click a row of the “Navigator”, which selects
that row if it is not already selected. “Zoom Selection” is grayed out when nothing is selected.

<!-- src: db0c39891d4c -->
![The cylinder after “Zoom Selection”](../images/en/view-05-zoom-selection.png)

<!-- src: 3e87ca769870 -->
## Hiding the rest

<!-- src: acf720c37a16 -->
When you edit a part or a module, the rest of the model is faded. Use “Hide Rest of Model” (W) to
hide it completely.

<!-- src: 67e30cec4392 -->
Inside a part you have opened, you can go one level deeper by opening a [composition](bodies.md) or
a [profile](profile.md). The rest of the part is then faded too. Around a composition, the other
bodies of the part remain visible. They are transparent and paler, and the tools still snap to their
points and edges. Use “Hide Rest of Part” (Shift+W), at the bottom of the view bar, to hide the rest
of the part completely. Around an open profile, only the outline of the profile then remains.

<!-- src: 18f2531bb9fd -->
Both settings are saved with the document. When both are on, “Zoom Extents” fits whatever is still
visible.

<!-- src: 2d44fa87c923 -->
## Show Combined Result

<!-- src: 132bacbc9e03 -->
When you open a part, its [bodies](bodies.md) are transparent: blanks are very light and machinings
are red. This makes them easy to select, but it is hard to see what the finished part looks like. In
this example, a board has a pocket and a groove.

<!-- src: 7dcb542ae75f -->
![The bodies of the open board](../images/en/view-09-bodies.png)

<!-- src: 58b0d5e192d5 -->
Click “Show Combined Result”, at the bottom of the view bar, to see the part that the bodies form
together. It replaces the bodies, and is drawn solid and in its material. You are still inside the
part, so you can keep drawing, selecting and moving bodies. A body appears on top, transparent and
with its hidden edges dashed, when it is selected or under the pointer. The body you are drawing is
also visible this way, through the material. If a machining fails, it stays visible in solid red.

<!-- src: 0556f1f87525 -->
![The combined result of the board, with the pocket under the pointer](../images/en/view-10-combined.png)

<!-- src: 832728d76bf6 -->
Inside a [composition](bodies.md) you have opened, only the result of that composition is shown. The
setting is saved with the document.

<!-- src: b099260c122a -->
## What the view shows

<!-- src: 2eed4ef13c92 -->
The following commands are in the ▾ list of the view bar and in the [“Command Palette”](palette.md):

<!-- src: 4b17a6cfed1b -->
- “Grid” shows a grid on the ground.
- “Axes” shows or hides the axes.
- “Guides” shows or hides the guides.
- “Silhouettes” draws the visible outline of curved faces, such as the side of a cylinder.

<!-- src: 5f4c60a784f6 -->
**Tangent edges** are edges between two faces that meet smoothly, without an angle, such as a round
and the faces it connects. They are drawn softened, in a shade slightly darker than the part, so
that you do not mistake them for sharp edges.

<!-- src: 02e95bf4288a -->
![A top with rounded edges, where the edges of the rounds are softened](../images/en/view-14-tangent-edges.png)

<!-- src: fd0f01392e4c -->
To change how they look, open the “Preferences” and set “Tangent edges”, on the “Model” tab, to
“Visible” (like the other edges), “Softened” (the default) or “Hidden”. Even with “Hidden”, they
stay softened on anything transparent, such as the bodies of an open part or the model in “X-Ray”.
Otherwise, you could no longer see the shape of a round. The setting is saved with the document.

<!-- src: 982d0184bf23 -->
**The grid** lies on the ground of whatever you are editing, around the area you are looking at, and
fades out toward its edges. Its divisions follow the units of the document. In metric units, each
division is ten times the previous one (1, 10, 100 mm…). In inches and feet, the divisions go up by
a factor of four to one inch (1/16", 1/4", 1"), then to one foot, and by a factor of ten after that
(1', 10'…). As you zoom in, a finer division fades in once its squares are large enough. As you zoom
out, the coarsest division becomes fainter.

<!-- src: 471d8c472dad -->
When a tool is waiting for a point and the pointer is not over anything, the point snaps to the
nearest intersection of the finest division displayed: “On grid”. To place a point freely on the
ground, hide the grid.

<!-- src: af5817cf5986 -->
**The grid spacing** is displayed at the bottom right of the view: “Grid: 10 mm”. It is the distance
between two intersections that the point could snap to under the pointer. In perspective, the ground
close to you has finer divisions than the ground far away, so the spacing changes as you move the
pointer. When the pointer is off the grid, the spacing is the one in the middle of the view.

<!-- src: 7f13e00b0dd3 -->
![The grid, with the pointer snapped to an intersection and the spacing at the bottom right](../images/en/view-13-grid.png)

<!-- src: e38fcab231c8 -->
## Hiding a part

<!-- src: 40439d6b89fe -->
With the “Erase” tool, hold Shift and click a part to hide it instead of erasing it. In the
“Navigator”, click the eye at the end of the part's row to hide it or show it again.

<!-- src: d4e34db57f0d -->
![The model with the cylinder hidden](../images/en/view-04-hidden.png)

<!-- src: b0de3ef7c2de -->
To find hidden parts again, use “Show Hidden Items”. They appear transparent, and you can click them
like any other part.

<!-- src: b2b3e521cfae -->
![The hidden cylinder, now transparent](../images/en/view-06-show-hidden.png)

<!-- src: a26aaaa9fa36 -->
To show a hidden part again, hold Shift and click it with “Erase”. While you hold Shift and hover
over the part, it already looks the way it will once it is back. “Show All” makes all the parts
visible again.

<!-- src: 1b6dbf5dae1a -->
## A part's menu

<!-- src: 6735b845eb8b -->
Right-click a part in the view to open its menu. This works with any tool, as long as you have not
started an operation with it. The menu contains:

<!-- src: 4f60e21b4454 -->
- “Hide”, or “Show” if the part is hidden
- “Group”, if several parts are selected
- “Flatten” and “Ungroup”, for a module
- “Erase”

<!-- src: 565f45f726a4 -->
If the part is in the selection, the menu applies to the whole selection. Otherwise, it only applies
to that part. Opening the menu does not change the selection. The part stays highlighted while the
menu is open.

<!-- src: 27abb9731b67 -->
![The menu of the hidden cylinder, opened with a right-click](../images/en/view-07-menu.png)

<!-- src: 78bfd64521a8 -->
Right-click a row of the “Navigator” to open the same menu, with two more commands: “Zoom Selection”
and “Rename”. On a touch screen, press and hold, then release without moving to open the menu. If
you drag after pressing and holding, you draw a selection rectangle instead.

<!-- src: 038fb68878f3 -->
## The panels

<!-- src: 37de62d6a87d -->
Use the “Command Palette” to show or hide the panels: “Entity Info Panel”, “Materials Panel”,
“Navigator Panel” and “Library Panel”. Click the title of a panel to collapse it, or drag the title
to move the panel.
