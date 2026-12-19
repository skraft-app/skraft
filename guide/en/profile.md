<!-- src: 19f034c3adf9 -->
# Editing a profile

<!-- src: 7b6f733f587b -->
A part made with the [Prism](prism.md), the [Cuboid](cuboid.md), the [Cylinder](cylinder.md)
or the [Lathe](turn.md) keeps its outline: its profile. It is edited afterwards with the
“Profile” tool: move a corner or a side, offset the whole outline, round a corner, bend a
side. The part follows.

<!-- src: abdf7012e590 -->
Where: open the part with a double-click, then its solid with another double-click. Or click
“Profile” on the solid's row, in the “Navigator”.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: 2b64e3fe76e8 -->
Here, a shelf 400 by 150, 18 thick, seen from above.

<!-- src: 4f12aecd4fd0 -->
1. Double-click the shelf to open it, then double-click again to open its profile. The outline
   shows with its grips: a square at each corner; under the pointer, a diamond in the middle of
   the side hovered.

<!-- src: c0e63147c690 -->
   ![The shelf's profile, the top side under the pointer](../images/en/profile-01-grips.png)

<!-- src: c7c8109af343 -->
2. Click the top side's diamond, then type the height of its bulge: `30`, then Enter. The side
   bends outwards.
3. Bring the pointer near the top right corner: a small round grip shows just inside it. Click
   it: the fillet follows the pointer. Type the radius: `40`, then Enter. The fillet stays
   tangent to the right side as to the bent side.

<!-- src: 07be359d70b6 -->
   ![The gesture: the corner's grip clicked, the fillet following the pointer, then 40 typed](../images/en/profile-06-fillet.png)

<!-- src: b3740c6f5274 -->
   ![The bent side and the rounded corner](../images/en/profile-02-edited.png)

<!-- src: 8e9d6b281d9a -->
4. Escape, or a click off the part, closes the profile.

<!-- src: 4503c1e68ad2 -->
Each grip has a single gesture. It is taken by a click and dropped by another, or dragged;
Escape cancels the gesture under way. Each gesture is then undone in one go.

<!-- src: ebfed2db98e1 -->
- **A corner** (square) moves alone: its two sides pivot to follow it. With Shift held, its two
  sides keep their direction and move with it: a rectangle stays a rectangle. From the hover on,
  these two sides light up and the pointer says so: “Sides kept”.
  It snaps to the profile's other corners, to the middle and thirds of its straight or bent
  sides, to the centre of its arcs, even with “Hide Rest of Part”; a corner hovered a moment is
  tracked, to line up with it afterwards.
  Dropped on a neighbouring corner, it merges with it: the pointer shows “Merge the
  corners”. On the click, the corner moved goes away with the side that joined them;
  the neighbour stays in its place and keeps its fillet.
  It also snaps to the guides: where a guide (line, circle or point) crosses a side, or one of
  the corner's sides run on, a cross says so with “Guide × edge”. A guide drawn seen from above,
  on the part's top, counts too, even with “Hide Rest of Part”.

<!-- src: bc67e09b0c23 -->
  ![The corner slid along the bottom side, snapped to the guide point](../images/en/profile-05-corner-guide.png)

<!-- src: 31d1cacf7fe5 -->
- **A side**, taken anywhere along it, moves parallel to itself; its neighbours get longer or
  shorter. A bent side keeps its bulge.
- **A side with Shift held** offsets the whole outline: every side moves away or closer by the
  same distance, like a parallel line drawn around the part. From the hover on, the whole
  outline lights up and the pointer shows “Offset the outline”. The fillets follow: a corner
  rounded outwards grows, a corner rounded inwards shrinks, until it becomes sharp. Sharp
  corners stay sharp. Shift can be released or pressed during the gesture: it goes from the side
  alone to the whole outline.

<!-- src: ff39f925a89e -->
  ![The bottom side pulled with Shift: the whole outline follows, its fillet grows](../images/en/profile-07-offset.png)

<!-- src: db196ed07d89 -->
- **The diamond** in the middle of a side sets its bulge: the side goes through the pointer.
  Brought back onto the side, it straightens it; it also snaps to the half circle. Its measure
  shows dashed: the chord and the bulge, or the radius from the arc's centre. The copy key,
  short press, goes from one to the other. A double click on the diamond takes the last bulge
  given again, in the measure shown (the bulge, or the radius) and on the same side.
- **The round** inside a corner sets its fillet. Brought back onto the corner, it makes it
  sharp. Pulled, it snaps to three kinds of radii:
  - towards a neighbouring fillet, where the two meet, tangent: a green dot marks where they
    touch, and “Tangent to the next fillet” shows;
  - where the fillet takes a whole side up to the next sharp corner: a green dot on that
    corner, and “Up to the corner”;
  - where the fillet ends on a guide (line, circle or point) crossing one of its two sides: a red
    cross there, and “On the guide”. A guide drawn on the part's top counts too: seen from
    above, it crosses the side.

<!-- src: 473fdd20857f -->
  ![A corner's fillet snapped to the guide point on the bottom side](../images/en/profile-04-guide-snap.png)

<!-- src: 79410f8b21a3 -->
- **A double-click on a straight side** adds a corner there.
- **Delete** on a corner removes it; on a round, makes the corner sharp; on a diamond,
  straightens the side.

<!-- src: 3de366bf9818 -->
The roundings stay tangent whatever is pulled: a fillet is a radius carried by its corner, not
an arc laid once and for all. An S curve, an ogee, is a zigzag of rounded corners: pulling one
of its corners keeps it smooth.

<!-- src: 5754bea605cc -->
## Seeing the profile alone

<!-- src: 9fa6ff96190e -->
The profile shows where it was drawn, the part's other solids faded around it: on the underside
of a part pulled upwards, on the top of a part pulled downwards, in the middle with “Centered
Height”, on a wall's face when it was drawn there. To see it alone, flat:

<!-- src: 0860f8908b5b -->
- “Hide Rest of Part” (Shift+W), at the foot of the view bar, leaves only the outline and its grips:
  neither the solid nor the part's other solids;
- “Top”, in the “Standard Views”, faces the profile, however the part lies; with “Parallel
  Projection”, you see it as a drawing.

<!-- src: 08be6b87de22 -->
![The profile alone, seen from the top](../images/en/profile-03-alone.png)

<!-- src: 1b0aa42037b3 -->
With “Hide Rest of Model” too, “Zoom Extents” frames the solid alone. The setting stays on for
the next profiles; Shift+W again gives the rest back. See [The view](view.md#hiding-the-rest).

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: dedc06b25497 -->
Values are written in the “Measurements” while a grip is held, and Enter applies them ([Typing
values](values.md)).

<!-- src: dd19c1d15a6a -->
- **A corner or a side** (“Distance”): the distance moved, in the mouse's direction; for a
  corner, also a point, `[300;0;0]` or `<0;20;0>`.
- **The outline offset** (“Offset”): the distance between the old outline and the new one, `10`,
  on the side the mouse goes.
- **A bent side** (“Bulge”): the height of its bulge, `30`, outwards for a straight side
  (negative: the other way); or its radius followed by `r`, `250r`. Measured by its radius
  (“Radius”, after a short press on the copy key): the radius alone, `250`. This choice stays
  for the next diamonds.
- **A fillet** (“Fillet”): its radius, `40`.
- **A disc** (“Radius”): a cylinder's profile has a single grip, its radius.
- **Right after a gesture**: another value makes it again from the profile before, in a single
  step to undo. For example, after the bulge of `30`, type `50`: the side bends by 50 instead of
  30. This holds for all the values above, and also after a double click that took the last
  bulge or the last fillet again. The starting value, a distance of `0` for example, puts the
  profile back as it was. A corner added by a double click or removed with Delete is not made
  again: nothing is typed there.

<!-- src: 033ee144f2c9 -->
## The keys

<!-- src: a48435575e3a -->
On Mac, the copy key is Option; elsewhere, Ctrl.

<!-- src: 94c0ed45ee2d -->
| Grip | Key | Effect |
|---|---|---|
| Corner | Shift held | Keep its sides' direction |
| Side | Shift held | Offset the whole outline |
| Corner | → ← ↑ | Lock the move on the red, green or blue axis |
| Corner | Delete | Remove the corner |
| Corner | dropped on a neighbour | Merge the two corners |
| Straight side | double click | Add a corner |
| Diamond | Option, short press | Measure and type the bulge or the radius |
| Diamond | double click | Take the last bulge again |
| Diamond | Delete | Straighten the side |
| Round | Shift held, double click | Take the last fillet radius again |
| Round | Delete | Make the corner sharp |
| All | Escape | Cancel the gesture under way; with none, close the profile |

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: 0f09c50d283d -->
- A grip dropped where it was taken makes no step to undo.
- A fillet too large for its sides is reduced, and its round becomes a half moon. On hover, its
  dimension gives both radii, “300 · asked 400”, and the arc asked shows dashed. The radius asked
  is kept and comes back when there is room again.
- Two fillets sharing a side too short are reduced together, until they meet without a break. For
  one to touch the other without reducing it, pull its round until it snaps.
- A turned part's profile is edited the same way. A corner or a side stops on the axis without
  crossing it, and a corner lying on the axis slides along it. Its outline is not offset: its
  side lying on the axis would leave it.
- The [Prism](prism.md)'s “Offset” is different: it offsets the outline being drawn, then lays
  the fillets on it at the radius asked. Here, it is the part made that is offset: its fillets
  grow or shrink with it.
- The thickness is not set here: it is stretched with [Stretch](stretch.md). Stretched on the
  side where the profile was drawn, the face carries it along; on the other side, it stays where
  it is.
- “The outline would cross itself, or have no area: not applied”. So does a corner dropped on
  another corner that is not its neighbour.
- “At least three corners are needed, or a bent side: not applied”: when removing or merging a
  corner of a triangle, for example.
- “A corner would have no angle, its arc tangent to the side next to it: not applied”: the bulge
  reaches its limit, that of a half circle on the side (half the side) when its neighbours are
  square to it. Just below, it goes through.
- “This corner cannot be rounded: its sides already run on there without an angle”.
- “Radius too small for this side: at least 200”: a radius typed with `r` must be at least half
  the side.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: 4a548cd7926f -->
- [Prism](prism.md): draw an outline, round and bend it while drawing.
- [Lathe](turn.md): a half profile turned about an axis.
- [Stretch](stretch.md): change the thickness.
