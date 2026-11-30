<!-- src: c3e047dc1c8f -->
# Rotate

<!-- src: cc6d5dc0982c -->
“Rotate” turns a part or an assembly about an axis, by an angle clicked or typed, or puts down a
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

<!-- src: c8257c24f99b -->
4. Click the origin of the angle: a point in the direction you start from.
5. Click the angle (the protractor snaps every 15°), or type it in degrees: `90`, then Enter.

<!-- src: c04383e8beca -->
   ![The board turned a quarter turn](../images/en/rotate-03-turned.png)

<!-- src: a2b1b43681aa -->
The part stays selected: a new click is a new centre, to turn it again. Escape lets it go, and
the tool waits for another part.

<!-- src: d5097544da5d -->
To turn a copy, the original staying in place, tap the copy key (Option on Mac, Ctrl elsewhere)
before the angle. Right after, `5x` puts five more at the same angle, and `/6` spreads six
copies over the angle given: six chairs around a round table.

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: 8c88326791f5 -->
Values are written in the “Measurements”, without clicking anywhere, and Enter applies them
([Typing values](values.md)).

<!-- src: 170ccef5e515 -->
- **The angle** (“Angle”): `90`, in degrees, the way the mouse goes.
- **After a copy** (“Copies”): `5x` for five copies at the same angle, `/6` for six copies over
  the angle.

<!-- src: a6b0c2d92780 -->
## The options

<!-- src: 69e0e9e952d1 -->
They show in the tool's cards, under the ribbon.

<!-- src: 574ece9be905 -->
![The options of “Rotate”, numbered as below](../images/en/rotate-04-options.png)

<!-- src: c3ce0a6c8352 -->
1. **“Selection”: “Context”**: a click takes the part or the assembly under the pointer, at the
   level of the context open.
2. **“Selection”: “Parts”**: a click takes the part under the pointer, at any depth, without
   going into its assemblies.
3. **“Copy”**: turn a copy instead of the part. The copy key toggles it.

<!-- src: 033ee144f2c9 -->
## The keys

<!-- src: a48435575e3a -->
On Mac, the copy key is Option; elsewhere, Ctrl.

<!-- src: c9fff743e45a -->
| Step | Key | Effect |
|---|---|---|
| Picking the part | Shift + click | Add or remove a part; release Shift to go on |
| Picking the part | drag | Rectangle: to the right, what it holds; to the left, what it touches |
| Any | Tab | Switch from “Context” to “Parts”, and back |
| Centre | → ← ↑ | Turn about the red, green or blue axis |
| Centre, angle | Option | Toggle “Copy” |
| Any | Escape | Go back one step; at the centre, let the selection go |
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

<!-- src: bc803946e780 -->
- [Move](move.md): move instead of turning.
- [Reorienting](reorient.md): change a part's axes without moving it.
- [Typing values](values.md): units, calculations, lists.
