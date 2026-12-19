<!-- src: c3e047dc1c8f -->
# Rotate

<!-- src: ee9d9060b4d9 -->
“Rotate” turns a part or a module about an axis, by an angle clicked or typed, or puts down a
turned copy of it. Copied, it can also set several of them in a circle.

<!-- src: 2acfee25de5f -->
Where: the “Build” tab, “Manipulate” group. Shortcut: Q.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: 3e6dabbe4541 -->
1. Choose “Rotate”.

<!-- src: cdbc8e655280 -->
   ![“Rotate” in the ribbon's “Manipulate” group](../images/en/rotate-01-tool.png)

<!-- src: 2d752e22a5ce -->
2. Click the part to rotate. When parts are already selected, the tool takes them.
3. Click the centre of rotation. The protractor lies on the face aimed at; the arrows choose its
   axis: → ← ↑ for the red, green and blue axes. Here, ↑ to turn flat.

<!-- src: 8aa66b374548 -->
   ![The protractor at the board's corner: the board turns with the mouse](../images/en/rotate-02-protractor.png)

<!-- src: 074bc56369cb -->
4. Click the origin of the angle: a point in the direction you start from.
5. Click the angle, or type it in degrees: `90`, then Enter. The part turns the way the mouse
   turned. In the protractor, the angle snaps every 15°; beyond it, it follows the points and
   edges aimed at.

<!-- src: c04383e8beca -->
   ![The board turned a quarter turn](../images/en/rotate-03-turned.png)

<!-- src: 441ac6dc094f -->
Once the part is taken, its box shows dotted. Its corners can be taken as the centre. The face of
the box under the mouse offers its centre, the axis square to the face, and four grips, curved
arrows: a click on one goes straight to the angle, the centre in the middle of the face and the
origin at the grip. An arrow key locking the axis takes the grips away.

<!-- src: a2b1b43681aa -->
The part stays selected: a new click is a new centre, to turn it again. Escape lets it go, and
the tool waits for another part.

<!-- src: 7ef6a2c29ae3 -->
Right after, another angle typed makes the rotation again in its place, the same way: `45` after
a quarter turn gives an eighth of a turn, in a single step to undo. This holds as long as no other
part is selected and no new centre is clicked.

<!-- src: ff5bcb9417dc -->
To turn a copy, the original staying in place, tap the copy key (Option on Mac, Ctrl elsewhere)
before the angle. Right after, `5x` makes five copies at the same angle, and `/6` spreads six
copies over the angle given, the last one at the whole angle. Six chairs around a round table: a
copy at `60`, then `5x`.

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: 8c88326791f5 -->
Values are written in the “Measurements”, without clicking anywhere, and Enter applies them
([Typing values](values.md)).

<!-- src: ce8730450daf -->
- **The angle** (“Angle”): `90`, in degrees, the way the mouse turned from the origin; `-90`
  turns the other way. The angle shown follows the mouse past the half turn: `200°`, not
  `-160°`. Before the mouse has turned, the way is anticlockwise around the axis.
- **After a rotation** (“Angle”): another angle makes the rotation again, the same way.
- **After a copy**: another angle makes the copy again, `5x` makes five at the same angle, `/6`
  six copies over the angle.

<!-- src: a6b0c2d92780 -->
## The options

<!-- src: 69e0e9e952d1 -->
They show in the tool's cards, under the ribbon.

<!-- src: 574ece9be905 -->
![The options of “Rotate”, numbered as below](../images/en/rotate-04-options.png)

<!-- src: d3d6672b3fef -->
1. **“Selection”: “Context”**: a click takes the part or the module under the pointer, at the
   level of the context open.
2. **“Selection”: “Parts”**: a click takes the part under the pointer, at any depth, without
   going into its modules.
3. **“Copy”**: turn a copy instead of the part. The copy key toggles it.

<!-- src: 033ee144f2c9 -->
## The keys

<!-- src: a48435575e3a -->
On Mac, the copy key is Option; elsewhere, Ctrl.

<!-- src: 83810180d4aa -->
| Step | Key | Effect |
|---|---|---|
| Picking the part | Shift + click | Add or remove a part; release Shift to go on |
| Picking the part | drag | Rectangle: to the right, what it holds; to the left, what it touches |
| Any | Tab | Switch from “Context” to “Parts”, and back |
| Centre | → ← ↑ | Turn about the red, green or blue axis |
| Centre, angle | Option | Toggle “Copy” |
| Any | Escape | Back to the centre; at the centre, let the selection go |
| Any | Enter | Apply the value typed |

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: 373f64f9331b -->
- With no arrow, the axis of rotation is square to the face the centre aims at.
- “Click away from the center for the origin of the angle”: the origin clicked is on the centre;
  a point beside it is needed to give the starting direction.
- Turned, the part stays selected to go on; copied, the selection is let go.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: fb10ec3bdd8a -->
- [Move](move.md): move instead of turning.
- [Flip](flip.md): flip as in a mirror instead of turning.
- [Reorienting](reorient.md): change a part's axes without moving it.
- [Typing values](values.md): units, calculations, lists.
