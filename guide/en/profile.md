<!-- src: 19f034c3adf9 -->
# Editing a profile

<!-- src: 7b6f733f587b -->
A part made with [Prism](prism.md), [Cuboid](cuboid.md), [Cylinder](cylinder.md) or
[Lathe](turn.md) keeps its outline, called its profile. You can edit it later with the “Profile”
tool: move a corner or a side, offset the whole outline, round a corner or bend a side. The part is
updated to match.

<!-- src: abdf7012e590 -->
Where: open the part with a double-click, then its solid with another double-click. Or click
“Profile” on the solid's row, in the “Navigator”.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: 2b64e3fe76e8 -->
This example uses a shelf that is 400 by 150 mm and 18 mm thick, seen from above.

<!-- src: 4f12aecd4fd0 -->
1. Double-click the shelf to open it, then double-click again to open its profile. The outline
   appears with its grips. There is a square at each corner, and a diamond in the middle of the side
   under the pointer.

<!-- src: c0e63147c690 -->
   ![The profile of the shelf, with the pointer over the top side](../images/en/profile-01-grips.png)

<!-- src: c7c8109af343 -->
2. Click the diamond of the top side, then type the height of its bulge: `30`, then Enter. The side
   bends outward.
3. Move the pointer close to the top right corner. A small round grip appears just inside it. Click
   the grip: the fillet follows the pointer. Type the radius: `40`, then Enter. The fillet stays
   tangent to both the right side and the bent side.

<!-- src: 07be359d70b6 -->
   ![Rounding a corner: click its grip, the fillet follows the pointer, then type 40](../images/en/profile-06-fillet.png)

<!-- src: b3740c6f5274 -->
   ![The bent side and the rounded corner](../images/en/profile-02-edited.png)

<!-- src: 8e9d6b281d9a -->
4. Press Esc, or click outside the part, to close the profile.

<!-- src: 4503c1e68ad2 -->
Each grip does one thing. Click a grip to pick it up and click again to drop it, or drag it. Press
Esc to cancel the change in progress. Once made, each change is a single step to undo.

<!-- src: ebfed2db98e1 -->
- **A corner** (square) moves on its own, and its two sides pivot to follow it. Hold Shift to keep
  the direction of the two sides: they move with the corner, so a rectangle stays a rectangle. As
  soon as you hover over the corner with Shift held, these two sides are highlighted and “Sides
  kept” appears next to the pointer. The corner snaps to the other corners of the profile, to the
  middle and thirds of its straight or bent sides, and to the centers of its arcs, even with “Hide
  Rest of Part” on. Hover over another corner for a moment, and you can then line up with it. If you
  drop the corner on a neighboring one, the two merge, and “Merge the corners” appears next to the
  pointer. When you click, the corner you moved disappears, along with the side between the two. The
  neighboring corner stays in place and keeps its fillet. The corner also snaps to guides. Where a
  guide (line, circle or point) crosses a side, or the extension of one of the corner's own sides, a
  cross appears with “Guide × edge”. A guide drawn from above, on the top of the part, works too,
  even with “Hide Rest of Part” on.

<!-- src: bc67e09b0c23 -->
  ![A corner moved along the bottom side, snapped to the guide point](../images/en/profile-05-corner-guide.png)

<!-- src: 8fa70cea111b -->
- **A side** can be picked up anywhere along its length. It moves parallel to itself, and the sides
  next to it get longer or shorter. A bent side keeps its bulge.
- **A side with Shift held** offsets the whole outline: all the sides move out or in by the same
  distance, like a parallel line drawn around the part. As soon as you hover over the side with
  Shift held, the whole outline is highlighted and “Offset the outline” appears next to the pointer.
  The fillets follow: when the outline moves out, a corner rounded outward gets a larger radius, and
  a corner rounded inward gets a smaller one, until it becomes sharp. Sharp corners stay sharp. You
  can press or release Shift during the move to switch between the whole outline and the side alone.

<!-- src: ff39f925a89e -->
  ![Pulling the bottom side with Shift held: the whole outline follows, and its fillet grows](../images/en/profile-07-offset.png)

<!-- src: db196ed07d89 -->
- **The diamond grip**, in the middle of a side, sets its bulge: the side passes through the
  pointer. Bring the diamond back to the side to straighten it. It also snaps to a half circle.
  Dashed lines show what is measured: either the chord and the bulge, or the radius from the center
  of the arc. Tap the copy key to switch between the two. Double-click the diamond to reuse the last
  bulge you set. It is applied with the current measure (the bulge or the radius) and on the same
  side.
- **The round grip**, inside a corner, sets its fillet. Bring it back to the corner to make it sharp
  again. As you pull, it snaps to three kinds of radius:
  - where the fillet meets a neighboring fillet and the two are tangent. A green dot marks the point
    where they touch, and “Tangent to the next fillet” appears.
  - where the fillet takes up a whole side, as far as the next sharp corner. A green dot appears on
    that corner, with “Up to the corner”.
  - where the fillet ends on a guide (line, circle or point) that crosses one of its two sides. A
    red cross appears there, with “On the guide”. A guide drawn on the top of the part works too, as
    long as it crosses the side when seen from above.

<!-- src: 473fdd20857f -->
  ![The fillet of a corner, snapped to the guide point on the bottom side](../images/en/profile-04-guide-snap.png)

<!-- src: 79410f8b21a3 -->
- **Double-click a straight side** to add a corner there.
- **Press Delete** on a corner to remove it, on a round grip to make the corner sharp, or on a
  diamond to straighten the side.

<!-- src: 3de366bf9818 -->
Fillets stay tangent whatever you move, because a fillet is a radius that belongs to its corner, not
an arc drawn once and for all. An S-shaped curve, or ogee, is a zigzag of rounded corners, so it
stays smooth when you move one of them.

<!-- src: 5754bea605cc -->
## Viewing the profile on its own

<!-- src: 9fa6ff96190e -->
The profile appears where you drew it, with the other solids of the part faded around it. It is on
the bottom of a part that you pulled up, on the top of a part that you pulled down, in the middle
with “Centered Height”, or on the face of a wall if you drew it there. To view it flat and on its
own:

<!-- src: 0860f8908b5b -->
- Click “Hide Rest of Part” (Shift+W), at the bottom of the view bar, to only see the outline and
  its grips. The solid itself and the other solids of the part are hidden.
- Choose “Top” in the “Standard Views” to look straight at the profile, whichever way the part is
  turned. With “Parallel Projection”, it looks like a drawing.

<!-- src: 08be6b87de22 -->
![The profile on its own, seen from above](../images/en/profile-03-alone.png)

<!-- src: 1b0aa42037b3 -->
If you also turn on “Hide Rest of Model”, “Zoom Extents” frames only the solid. “Hide Rest of Part”
stays on for the next profiles you open. Press Shift+W again to show the rest. See
[The view](view.md#hiding-the-rest).

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: dedc06b25497 -->
While you hold a grip, just start typing. The values appear in the “Measurements”, and Enter applies
them (see [Typing values](values.md)).

<!-- src: dd19c1d15a6a -->
- **A corner or a side** (“Distance”): how far to move it toward the pointer. For a corner, you can
  also type a point: `[300;0;0]` or `<0;20;0>`.
- **The whole outline** (“Offset”): the distance between the old outline and the new one, `10`, on
  the side the pointer is on.
- **A bent side** (“Bulge”): the height of the bulge, `30`. For a straight side, it goes outward (or
  the other way if negative). You can also type its radius followed by `r`: `250r`. If you have
  tapped the copy key to measure the radius instead (“Radius”), type the radius alone: `250`. The
  next diamonds use the same measure.
- **A fillet** (“Fillet”): its radius, `40`.
- **A disk** (“Radius”): the profile of a cylinder has only one grip, which sets its radius.
- **Right after a change**: type another value to redo the change from the previous profile. There
  is still only one step to undo. For example, after a bulge of `30`, type `50`: the side bends by
  50 mm instead of 30 mm. This works for all the values above, and also after a double-click that
  reused the last bulge or the last fillet. Type the starting value, such as a distance of `0`, to
  restore the profile as it was. It does not work after adding a corner with a double-click or
  removing one with Delete, because these changes have no value to type.

<!-- src: 033ee144f2c9 -->
## Keys

<!-- src: a48435575e3a -->
The copy key is Option on a Mac and Ctrl on other systems.

<!-- src: 94c0ed45ee2d -->
| Grip | Key | Effect |
|---|---|---|
| Corner | Hold Shift | Keep the direction of its sides |
| Side | Hold Shift | Offset the whole outline |
| Corner | → ← ↑ | Lock the move to the red, green or blue axis |
| Corner | Delete | Remove the corner |
| Corner | Drop on a neighboring corner | Merge the two corners |
| Straight side | Double-click | Add a corner |
| Diamond | Tap Option | Switch between measuring and typing the bulge or the radius |
| Diamond | Double-click | Reuse the last bulge |
| Diamond | Delete | Straighten the side |
| Round grip | Hold Shift, or double-click | Reuse the last fillet radius |
| Round grip | Delete | Make the corner sharp |
| Any | Esc | Cancel the change in progress or, if there is none, close the profile |

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: 0f09c50d283d -->
- If you drop a grip where you picked it up, nothing is added to the undo history.
- If a fillet is too large for its sides, it is reduced, and its round grip becomes a half-moon.
  Hover over the grip to see both radii, as in “300 · requested 400”, and a dashed arc for the
  radius you asked for. Skraft keeps that radius and applies it again when there is enough room.
- If two fillets share a side that is too short, both are reduced until they meet smoothly. To make
  one fillet touch the other without reducing it, pull its round grip until it snaps.
- You edit the profile of a turned part in the same way. A corner or a side stops at the axis and
  cannot cross it, and a corner on the axis slides along it. You cannot offset the whole outline,
  because the side on the axis would move away from it.
- The “Offset” option of [Prism](prism.md) works differently. It offsets the outline you are
  drawing, then adds the fillets with the radius you asked for. Here, you offset a finished part, so
  its fillets grow or shrink with it.
- You cannot change the thickness here. Use [Stretch](stretch.md) instead. If you stretch the face
  on the side where the profile was drawn, the profile moves with that face. If you stretch the
  opposite face, the profile stays where it is.
- “Not applied: the outline would cross itself or have no area”. This message also appears if you
  drop a corner on another corner that is not next to it.
- “Not applied: the outline needs at least three corners, or a bent side”: you tried to remove or
  merge a corner of a triangle, for example.
- “Not applied: the outline would fold back on itself at a corner, where an arc is tangent to the
  next side”: the bulge has reached its limit. When the neighboring sides are at right angles to the
  side, the limit is a half circle, so a bulge of half the length of the side. Any bulge just below
  the limit works.
- “This corner cannot be rounded, because its sides already meet smoothly”.
- “The radius is too small for this side. The minimum is 200”: when you type a radius with `r`, it
  must be at least half the length of the side.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: 4a548cd7926f -->
- [Prism](prism.md): draw an outline, and round its corners or bend its sides as you go.
- [Lathe](turn.md): turn a half profile around an axis.
- [Stretch](stretch.md): change the thickness.
