<!-- src: c5c9205c85a9 -->
# The view

<!-- src: ee229a7f241f -->
The view shows the model in 3D. You orbit, zoom and pan in it with the mouse or the trackpad,
according to the navigation style chosen in the “Preferences”.

<!-- src: 3100d593f6b8 -->
## Orbit, zoom, pan

<!-- src: 494b3ba3e818 -->
With the default navigation style, SketchUp's:

<!-- src: 0b4703ce0a47 -->
| Gesture | Effect |
|---|---|
| Drag with the middle button | Turn around the point aimed at (orbit) |
| ⌥ + drag with the middle button (Ctrl off the Mac) | Turn freely (free orbit) |
| Shift + drag with the middle button | Move (pan) |
| Wheel | Zoom towards the cursor |
| Double-click with the middle button | Centre on the point aimed at |
| Two fingers on the trackpad | Orbit; with Shift, pan; with ⌥ (Alt), free orbit |
| Pinch on the trackpad, or ⌃ or ⌘ + two fingers (Ctrl off the Mac) | Zoom |

<!-- src: 4cfe947e5eb5 -->
The orbit keeps the model's vertical upright on the screen. It has no stop: going on past the
top, you pass over the model and the view ends up upside down.

<!-- src: 6146abc0f6b7 -->
The free orbit turns the view about its own axes: it tilts, for instance to look squarely at a
part set at a slant. You can press ⌥ or let it go during the gesture to switch from one to the
other. Afterwards, the ordinary orbit levels the view back little by little as it turns; a
standard view levels it at once.

<!-- src: 6532194137fd -->
![The view tilted by the free orbit](../images/en/view-08-free-orbit.png)

<!-- src: 1ba1cedc17e3 -->
## Setting up the mouse

<!-- src: d92e8a01e0c1 -->
In the “Preferences”, “Navigation” tab, the “Like” setting follows the habits of SketchUp,
Fusion 360, SolidWorks, Onshape, Rhino or Blender. Onshape's turns freely with the right button,
and keeps the vertical with Alt (⌥).

<!-- src: 1bc14f930b97 -->
Each gesture can then be changed. The drawing of the mouse links each button to its gestures:
the middle button, the right button, and the two side buttons, “Button 4” and “Button 5”. The
left button stays with the tools. Click a button on the drawing, or its tab under the drawing.
Each of the button's gestures takes one line there, where you choose the keys to hold (⇧, ⌃, ⌥,
⌘ on Mac; Shift, Ctrl, Alt elsewhere), the trigger (“Drag”, “Click” or “Double-click”) and what
it does (“Orbit”, “Pan”, “Zoom Extents”, “Previous View”…). “Add a gesture” adds a line, the
cross removes it. As soon as a gesture changes, the style becomes “Custom (Onshape)”, for
instance; “Restore Onshape” goes back to the original.

<!-- src: 3ab9c321008e -->
The zoom's direction is reversed separately for each: “Wheel”, “reverse direction” for the
mouse; in the “Trackpad” section, the same box on the “⌃ / ⌘ + two fingers” line (“Ctrl + two
fingers” off the Mac). Pinching always keeps its direction.

<!-- src: 6d231e1e3fa5 -->
To test your mouse, press one of its buttons with the pointer over the drawing: the button
received lights up and becomes the one being set. If nothing lights up, Skraft does not receive
that button. If a keyboard shortcut comes in its place, the line under the drawing says so:

<!-- src: 84ddd0ebf92f -->
![A shortcut received in place of a button](../images/en/view-12-mouse-shortcut.png)

<!-- src: a905ce97a014 -->
It is then the mouse's driver that sends it in place of the button: this is the case of some CAD
mice (3Dconnexion, Logitech…), whose software sets the buttons application by application. In
that software, have it send Skraft a middle button click, or the browser's "Back" and "Forward"
buttons for the side buttons. Skraft recognises no buttons other than these five.

<!-- src: 6ed5507bf8bd -->
## The view bar

<!-- src: 2000620efdea -->
The view bar, against the view's left edge, gathers its settings; it moves to the right edge
when dragged by its grip. The first button opens the “Standard Views”: “Top”, “Front”, “Right”,
“Back”, “Left” and “Iso”. The next ones: “Zoom Extents”, “Parallel Projection”, “X-Ray” and
“Show Section Cut”. The last button ▾ adds others, to pin in the bar; a row hovered says, at
the bottom of its list, what the command does.

<!-- src: dccd19126cce -->
At the foot of the bar, under a line, only the settings of the level open show: “Hide Rest of
Model” in an open part or a module, “Hide Rest of Part” in a composition or a profile, “Show
Combined Result” in a part or a composition. Elsewhere, they are greyed out in the ▾'s list,
which says where they act.

<!-- src: 87980cb97171 -->
![The foot of the bar in an open part](../images/en/view-11-bar-level.png)

<!-- src: e91071f57e4d -->
The standard views and the framings are also in the “Inspect” tab, “View” group, of the
ribbon, with their shortcuts (⌘ on Mac, Ctrl elsewhere):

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
The top view and the front view:

<!-- src: c782160e37f2 -->
![Top view](../images/en/view-02-top.png)

<!-- src: 2461b97c736d -->
![Front view](../images/en/view-03-front.png)

<!-- src: 65d9a96cdd34 -->
## Framing

<!-- src: 387031aea8d6 -->
“Zoom Extents” (Shift+Z) frames the whole model. “Zoom Selection” frames the selection only,
without changing the view's direction: in a large model, it takes you straight to a small
part. You find it in the ribbon's “View” group, the view bar's ▾, the
[“Command Palette”](palette.md), and by right-clicking a row of the “Navigator”, which picks
that row if it is not selected already. With nothing selected, it is greyed out.

<!-- src: db0c39891d4c -->
![The cylinder framed by “Zoom Selection”](../images/en/view-05-zoom-selection.png)

<!-- src: 3e87ca769870 -->
## Hiding the rest

<!-- src: acf720c37a16 -->
When you edit a part or a module, the rest of the model fades. “Hide Rest of Model” (W) makes it
disappear.

<!-- src: 67e30cec4392 -->
In an open part, you go down one level more by opening a [composition](bodies.md) or a
[profile](profile.md): the rest of the part fades in turn. Around a composition, the part's other
bodies stay visible, see-through and paler, and the tools still snap to their points and edges.
“Hide Rest of Part” (Shift+W), at the foot of the view bar, makes it disappear. Around an open
profile, only its outline is then left.

<!-- src: 18f2531bb9fd -->
Both settings are saved with the document. Together, “Zoom Extents” frames what is still shown.

<!-- src: 2d44fa87c923 -->
## Show Combined Result

<!-- src: 132bacbc9e03 -->
An open part shows its [bodies](bodies.md) see-through: the blanks very light, the machinings in
red. That is what choosing them needs, but the part they make is hard to see. Here, a board with
a pocket and a groove.

<!-- src: 7dcb542ae75f -->
![The bodies of the open board](../images/en/view-09-bodies.png)

<!-- src: 58b0d5e192d5 -->
“Show Combined Result”, at the foot of the view bar, shows in their place the part they make,
solid, in its material, without leaving the part: you go on drawing bodies in it, selecting
them, moving them. The body under the pointer, or selected, shows over it see-through, its hidden
edges dashed; so does the one being drawn, through the material. A machining that fails stays
drawn, in solid red.

<!-- src: 0556f1f87525 -->
![The board as its combined result, the pocket under the pointer](../images/en/view-10-combined.png)

<!-- src: 832728d76bf6 -->
In an open [composition](bodies.md), the composition's own result is shown. The setting is saved
with the document.

<!-- src: b099260c122a -->
## What the view shows

<!-- src: 2eed4ef13c92 -->
In the view bar's ▾ or the [“Command Palette”](palette.md):

<!-- src: 4b17a6cfed1b -->
- “Grid” shows a grid on the ground;
- “Axes” shows or hides the axes;
- “Guides” shows or hides the guides;
- “Silhouettes” draws the apparent outline of curved faces, as a cylinder's side.

<!-- src: 5f4c60a784f6 -->
**Tangent edges** separate two faces that carry on from each other with no angle: a round and the
faces it joins, for example. They are drawn softened, in a tone barely darker than the part, so
that they are not mistaken for sharp edges.

<!-- src: 02e95bf4288a -->
![A top with rounded edges, the edges of the rounds softened](../images/en/view-14-tangent-edges.png)

<!-- src: fd0f01392e4c -->
“Preferences”, “Model” tab, “Tangent edges”: “Visible” (as the other edges), “Softened” (the
default) or “Hidden”. When hidden, they stay softened on what is seen see-through (the bodies of
an open part, “X-Ray”), or a round would lose its shape. The setting is saved with the document.

<!-- src: 982d0184bf23 -->
**The grid** lies on the ground of what you are editing, around the place you are looking at, and
fades towards its edges. Its divisions follow the document's units: ten by ten in metric (1, 10,
100 mm…); in inches and feet, by quarters up to the inch (1/16", 1/4", 1"), then the foot, and ten
by ten beyond (1', 10'…). As you zoom in, a finer division fades in when its squares get large
enough, and the coarsest one dims as you zoom out.

<!-- src: 471d8c472dad -->
When a tool waits for a point and the pointer hovers nothing, the point snaps to the nearest
crossing of the finest division drawn: “On grid”. To put a point freely on the ground, hide the
grid.

<!-- src: af5817cf5986 -->
**The grid's step** shows at the bottom right of the view: “Grid: 10 mm”, the distance between two
crossings where the point would snap under the pointer. In perspective, the ground close by is
divided more finely than the ground far away: the step changes as you move the pointer around. Off
the grid, it is the step at the middle of the view.

<!-- src: 7f13e00b0dd3 -->
![The grid, the pointer snapped to one of its crossings, its step at the bottom right](../images/en/view-13-grid.png)

<!-- src: e38fcab231c8 -->
## Hiding a part

<!-- src: 40439d6b89fe -->
“Erase”, with Shift held, hides the part clicked instead of erasing it. In the “Navigator”,
the eye at the end of its row hides or shows it.

<!-- src: d4e34db57f0d -->
![The cylinder hidden](../images/en/view-04-hidden.png)

<!-- src: b0de3ef7c2de -->
“Show Hidden Items” shows them see-through, to find them again: they can then be clicked as the
others.

<!-- src: b2b3e521cfae -->
![The hidden cylinder, seen see-through](../images/en/view-06-show-hidden.png)

<!-- src: a26aaaa9fa36 -->
To bring one back, “Erase” with Shift held shows it again: under the pointer, while Shift is
down, it already looks as it will come back. “Show All” makes them all visible.

<!-- src: 1b6dbf5dae1a -->
## A part's menu

<!-- src: 6735b845eb8b -->
A right click on a part, in the view, opens its menu, whatever the tool as long as it has
started nothing:

<!-- src: 4f60e21b4454 -->
- “Hide”, or “Show” on a hidden part;
- “Group”, when several parts are selected;
- “Flatten” and “Ungroup”, on a module;
- “Erase”.

<!-- src: 565f45f726a4 -->
If the part is in the selection, the menu acts on the whole selection; otherwise, on it alone.
Opening it changes nothing: the part stays highlighted while it is open.

<!-- src: 27abb9731b67 -->
![The hidden cylinder's menu, opened by a right click](../images/en/view-07-menu.png)

<!-- src: 78bfd64521a8 -->
On a row of the “Navigator”, the right click opens the same menu, with “Zoom Selection” and
“Rename” as well. On a touch screen, a long press, released without moving, opens the menu; a
long press followed by a drag draws a selection rectangle.

<!-- src: 038fb68878f3 -->
## The panels

<!-- src: 37de62d6a87d -->
The panels show or hide through the “Command Palette”: “Entity Info Panel”, “Materials Panel”,
“Navigator Panel” and “Library Panel”. They fold with a click on their title and move by
dragging it.
