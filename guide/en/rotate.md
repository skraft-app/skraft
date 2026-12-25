<!-- src: c3e047dc1c8f -->
# Rotate

<!-- src: ee9d9060b4d9 -->
“Rotate” turns a part or module around an axis, or places a rotated copy of it. You click the angle
or type it. When you copy, you can also arrange several copies in a circle.

<!-- src: 2acfee25de5f -->
Where: “Build” tab, “Manipulate” group. Shortcut: Q.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: 3e6dabbe4541 -->
1. Choose “Rotate”.

<!-- src: cdbc8e655280 -->
   ![“Rotate” in the ribbon's “Manipulate” group](../images/en/rotate-01-tool.png)

<!-- src: 2d752e22a5ce -->
2. Click the part to rotate. If parts are already selected, the tool uses them.
3. Click the center of rotation. The protractor lies flat on the face under the pointer. Use the
   arrow keys to choose another axis: → ← ↑ for the red, green and blue axes. Here, press ↑ to keep
   the board flat as it turns.

<!-- src: 8aa66b374548 -->
   ![The protractor is at the corner of the board, which turns with the pointer](../images/en/rotate-02-protractor.png)

<!-- src: 074bc56369cb -->
4. Click the origin of the angle: a point in the direction you want to measure from.
5. Click the angle, or type it in degrees: `90`, then Enter. The part turns in the direction you
   moved the pointer. While the pointer is inside the protractor, the angle snaps every 15°. Outside
   it, the angle follows the points and edges you point at.

<!-- src: c04383e8beca -->
   ![The board after a quarter turn](../images/en/rotate-03-turned.png)

<!-- src: 441ac6dc094f -->
Once you have selected the part, its bounding box appears as a dotted outline. You can click one of
its corners to use it as the center. On the face of the bounding box under the pointer, you can also
use the center of the face, with an axis perpendicular to it, and four grips shaped like curved
arrows. Click a grip to go straight to the angle: the center is then the middle of the face, and the
origin is the grip. If you lock the axis with an arrow key, the grips disappear.

<!-- src: a2b1b43681aa -->
The part stays selected. To rotate it again, click a new center. To rotate another part, press Esc
to clear the selection, then click that part.

<!-- src: 7ef6a2c29ae3 -->
Right after a rotation, you can type another angle to redo it in the same direction. If you type
`45` after a quarter turn, the part ends up an eighth of a turn from where it started, and a single
undo reverts the rotation. This works until you select another part or click a new center.

<!-- src: ff5bcb9417dc -->
To rotate a copy and leave the original in place, tap the copy key (Option on a Mac, Ctrl on other
systems) before you set the angle. Right after, type `5x` to make five copies, each at the same
angle from the previous one, or `/6` to spread six copies over the angle, with the last one at the
full angle. To place six chairs around a round table, for example, make a copy at `60`, then type
`5x`.

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: 8c88326791f5 -->
Just start typing: there is no field to click first. The values appear in the “Measurements”, and
Enter applies them (see [Typing values](values.md)).

<!-- src: ce8730450daf -->
- **The angle** (“Angle”): `90`, in degrees, in the direction you moved the pointer from the origin.
  `-90` turns the other way. The angle displayed keeps following the pointer past a half turn:
  `200°`, not `-160°`. If you have not moved the pointer yet, the part turns counterclockwise around
  the axis.
- **After a rotation** (“Angle”): type another angle to redo the rotation in the same direction.
- **After a copy**: type another angle to redo the copy, `5x` to make five copies at the same angle
  from one another, or `/6` to spread six copies over the angle.

<!-- src: a6b0c2d92780 -->
## Options

<!-- src: 69e0e9e952d1 -->
The options are in the tool's cards, below the ribbon.

<!-- src: 574ece9be905 -->
![The options of “Rotate”, numbered as below](../images/en/rotate-04-options.png)

<!-- src: d3d6672b3fef -->
1. **“Selection”: “Context”**: click to select the part or module under the pointer, at the level
   you have opened.
2. **“Selection”: “Parts”**: click to select the part under the pointer, no matter how deeply it is
   nested, without opening the modules that contain it.
3. **“Copy”**: rotate a copy instead of the part itself. Tap the copy key to turn this option on or
   off.

<!-- src: 033ee144f2c9 -->
## Keys

<!-- src: a48435575e3a -->
The copy key is Option on a Mac and Ctrl on other systems.

<!-- src: 83810180d4aa -->
| Step | Key | Effect |
|---|---|---|
| Selecting the part | Shift + click | Add a part to the selection, or remove it. Release Shift to continue |
| Selecting the part | Drag | Draw a selection rectangle: to the right, it selects what is entirely inside; to the left, everything it touches |
| Any | Tab | Switch between “Context” and “Parts” |
| Center | → ← ↑ | Rotate around the red, green or blue axis |
| Center, angle | Option | Turn “Copy” on or off |
| Any | Esc | Go back to the center. At the center, clear the selection |
| Any | Enter | Apply the value you typed |

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: 373f64f9331b -->
- If you do not press an arrow key, the axis of rotation is perpendicular to the face you point at
  when you choose the center.
- “Click farther from the center to set the zero of the angle”: you clicked the origin on the center
  itself. Click a point away from the center to set the starting direction.
- After a rotation, the part stays selected so that you can continue. After a copy, the selection is
  cleared.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: fb10ec3bdd8a -->
- [Move](move.md): move instead of rotating.
- [Flip](flip.md): mirror a part instead of rotating it.
- [Reorient](reorient.md): change the axes of a part without moving it.
- [Typing values](values.md): units, calculations and lists.
