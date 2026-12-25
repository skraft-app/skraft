<!-- src: 95d07e3da74f -->
# Regular prism

<!-- src: d109666f1a0b -->
“Regular Prism” draws a part whose base is a regular polygon, such as a hexagonal leg, an octagonal
post or a triangular wedge. Place the center of its base, click a corner or the middle of a side,
then set its height. The number of sides is an option, and is 6 to start with.

<!-- src: a8d0fdb6deea -->
Where: “Build” tab, “Draw” group, between “Cylinder” and “Prism”. No shortcut.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: f5ed5af227e1 -->
1. Choose “Regular Prism”.

<!-- src: 9be2a47afce0 -->
   ![“Regular Prism” in the “Draw” group of the ribbon](../images/en/regular-prism-01-tool.png)

<!-- src: 80992f55102b -->
2. Click the center of the base, on the ground or on a face.
3. Click to place a corner: the polygon turns with the pointer. You can also type the radius, from
   the center to a corner, or the radius and the height at once, separated by a semicolon. For a
   hexagonal coffee table leg, 60 mm from corner to corner and 450 mm high, type `30;450`, then
   Enter.
4. If you have not typed the height yet, move the pointer up to set it and click, or type it.

<!-- src: ca9d4c8a53d8 -->
   ![Drawing a regular prism: click the center, the hexagon follows the pointer, then type 30;450](../images/en/regular-prism-03-gesture.png)

<!-- src: d55a456910a7 -->
   ![A hexagonal leg, 450 mm high](../images/en/regular-prism-04-leg.png)

<!-- src: f80d5e36c818 -->
A regular prism is a part like any other. Its length is its height, and its width and thickness are
those of its base. You can still edit its outline later by opening the part (see
[Editing a profile](profile.md)), but moving a corner makes the polygon irregular. If you draw the
prism inside a part you have opened, it becomes a solid of that part, and adds or removes material
(see [How Skraft models](modelling.md)).

<!-- src: c6a60ed109f8 -->
### Measuring across flats

<!-- src: 9fca3f9c7292 -->
A hexagonal leg or nut is often measured from one side to the opposite side, or "across flats". Set
“Point” to “Middle” so that the point you click is the middle of a side, and set “Measure” to
“Diameter” so that the length you type goes from one side to the opposite side. For example, to draw
an octagonal post that is 80 mm across flats, with its edges rounded by a 4 mm “Fillet”, type `8s`
and `4r`, click the center, then type `80;300`.

<!-- src: 60496cbdbc20 -->
![The hexagonal leg and, next to it, an octagonal post, 80 mm across flats, with rounded edges](../images/en/regular-prism-05-flats.png)

<!-- src: 1fffb07d8e1e -->
### Measuring a side

<!-- src: 671d55f98910 -->
With “Measure” set to “Side”, the length you type is the length of one side, and the polygon is
sized to match. While you draw, the measured side is shown in bold with its length. “Point” then
only affects how the polygon turns: either a corner or the middle of a side follows the pointer. For
example, to draw a seven-sided top with 200 mm sides and a thickness of 18 mm, type `7s`, click the
center, then type `200;18`.

<!-- src: f6ff6dcd04ec -->
![Drawing the seven-sided top: the measured side is in bold, with its length](../images/en/regular-prism-06-side.png)

<!-- src: 5ce2b29b3604 -->
### Drawing from a side

<!-- src: 3dd603cf209d -->
With “Base” set to “Side”, the first two clicks are the ends of a side. A third click sets which
side of that segment the polygon is built on. To place a polygon against the edge of a part, for
example, click the two ends of that edge. After the first click, the pointer follows the red, green
and blue axes from that point, as it does for the first side of a “Prism”, and the arrow keys lock
the direction. You can also type the length of the side, `200`, or the length and the height at
once, `200;18`. The polygon is then placed on the side where it covers the face or, failing that, to
the left of the segment. “Measure” and “Point” do not apply here, so they are grayed out. The image
below shows a seven-sided top drawn on the front edge of a board.

<!-- src: 3058f349e481 -->
![Drawing from a side: click both ends of the side on the edge of the board, the polygon follows the pointer, then set the height](../images/en/regular-prism-07-from-side.png)

<!-- src: ef38fe442538 -->
In a drawing, you can dimension from the center of a regular prism as you would from a vertex. Use
“Dimension” from the center to a corner to show the radius (see
[Dimensioning and annotating a sheet](annotate.md#dimensions)).

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: 8c88326791f5 -->
Just start typing: there is no field to click first. The values appear in the “Measurements”, and
Enter applies them (see [Typing values](values.md)).

<!-- src: 284ae0dbc0e8 -->
- **The base**: `30`. What this value measures depends on “Measure” and “Point”. The “Measurements”
  field shows which one it is: “Radius”, “Diameter”, “Center to flat”, “Across flats” or “Side”.
- **The base and the height at once**: `30;450`. The prism is made immediately.
- **The height** (“Height”): `450`.
- **The number of sides**, at any time: `8s`, from 3 to 999.
- **The fillet**, at any time: `4r`.
- **The offset**, at any time: `3x`.
- **From a corner**: the distances of the center from the corner, `20` along an edge or `20;30` on a
  face.
- **Right after drawing the prism**: type new values to remake it in the same place. `400` changes
  the height, and `35;400` changes the base and the height. The prism keeps the name you just gave
  it, and there is still only one step to undo.

<!-- src: a6b0c2d92780 -->
## Options

<!-- src: 7c07cccaa7d3 -->
The options are in the tool's card, below the ribbon. Skraft remembers them all for the next time you
use the tool, except “From a Corner”.

<!-- src: 4dbcdcb706a9 -->
![The options of “Regular Prism”, numbered as in the list below](../images/en/regular-prism-02-options.png)

<!-- src: bcbadac8a1e0 -->
1. **“Sides”**: the number of sides of the polygon, from 3 to 999.
2. **“Offset”**: moves the sides outward by the given length, or inward if the value is negative.
   The polygon you draw is dashed, and the actual one is drawn with solid lines.
3. **“Fillet”**: rounds all the corners with the given radius.
4. **“Measure”: “Radius”**: the base is measured from the center to the point you click.
5. **“Measure”: “Diameter”**: the base is measured over twice that distance, through the center:
   from corner to corner, or from side to side.
6. **“Measure”: “Side”**: the base is measured by the length of one side.
7. **“Point”: “Corner”**: the point you click is a corner.
8. **“Point”: “Middle”**: the point you click is the middle of a side.
9. **“Base”: “Center”**: the first click is the center of the base.
10. **“Base”: “Side”**: the first two clicks are the ends of a side, then you choose which side of
    it to build on. “Measure” and “Point” are then grayed out.
11. **“Centered Height”**: the prism extends equally on both sides of the base. The height you type
    is the total height.
12. **“From a Corner”**: the center (or the first end of the side) is measured from the corner
    nearest the pointer. Type its distances from that corner.
13. **“Draw In”**: the prism goes into the module of the part under the pointer at the first click.
14. **“Eyedropper”**: the prism takes the material of the part under the pointer at the first click.
15. **“Name Parts”**: asks you to name the prism as soon as it is made.

<!-- src: 6a1dc053a67f -->
“Offset”, “Centered Height”, “Draw In”, “Eyedropper” and “Name Parts” are shared with the other
shape tools that have them (see [Cylinder](cylinder.md)). The last three disappear inside a part you
have opened.

<!-- src: 033ee144f2c9 -->
## Keys

<!-- src: ee1f0a7847f6 -->
On a Mac, the copy key is Option and the alternate key is Cmd. On other systems, they are Ctrl and
Alt.

<!-- src: 0e5e73a952f2 -->
| Step | Key | Effect |
|---|---|---|
| Center | → ← ↑ | Draw perpendicular to the red, green or blue axis (↑: flat) |
| Center | ↓ | Draw in the plane of the face under the pointer |
| Center | Hold Option | Place the center at the center of the face under the pointer |
| Center | Hold Option, then Shift | Size the base from the disk of the face under the pointer: its edge passes through the corners, or through the middle of the sides |
| Center | Cmd | Toggle “From a Corner” |
| Second end of the side | → ← ↑ | Lock the direction of the side to the red, green or blue axis (↓: unlock it) |
| Corner or middle of a side | Double-click | Reuse the last height and make the prism |
| Height | Hold Shift | Reuse the last height |
| Height | Hold Option | Extend to the first face in the way |
| Height | Tap Option | Toggle “Centered Height” |
| Any | Tab | Switch to the next “Measure”: “Radius”, “Diameter”, “Side”. If “Base” is set to “Side”, switch it back to “Center” |
| Any | Esc | Go back one step |
| Any | Enter | Apply the typed value |

<!-- src: 24a2182ef465 -->
The corner or middle of a side that you place snaps to the red, green and blue axes that pass
through the center, so that it lies on that axis. The line from the center is then dashed, in the
color of the axis. The height snaps to the level of the point or parallel face under the pointer.

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: 22d1547292e1 -->
- The axes of the part follow the axes you drew it along. For example, if you draw a hexagon with a
  corner on the red axis, its width is measured from corner to corner, along that axis.
- “Empty prism: one dimension is zero”: the base or the height is zero, so nothing is made.
- “The radius is zero”: the length you typed for the base is zero.
- “The offset is too large: nothing is left of the shape”: the “Offset” is negative and moves the
  sides all the way to the center.
- “Fillet too large: it must be less than the distance from the center to a flat”: a fillet this
  large would leave nothing of the sides. The tool stays at the same step so that you can reduce it.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: 91ee917b6e68 -->
- [Cylinder](cylinder.md): drawn the same way, for a round part.
- [Prism](prism.md): draw any outline, point by point.
- [Editing a profile](profile.md): move the corners and sides, or round the corners, later.
- [Typing values](values.md): units, calculations and lists.
