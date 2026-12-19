<!-- src: 8b945b4a6cf7 -->
# Move

<!-- src: e42ef708eebc -->
“Move” moves a part or a module from one point to another, or puts down a copy of it. Copied, it
can also line up a row of them at once.

<!-- src: 030a5f312335 -->
Where: the “Build” tab, “Manipulate” group. Shortcut: M.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: 772eccdc2eba -->
1. Choose “Move”.

<!-- src: b3a524bc0ea5 -->
   ![“Move” in the ribbon's “Manipulate” group](../images/en/move-01-tool.png)

<!-- src: 487440c6fe85 -->
2. Click the part to move. When parts are already selected, the tool takes them and this step
   is skipped.
3. Click the start point: a corner, the middle of an edge, a point of a face.
4. Click the destination, or type the distance: `200`, then Enter. The part follows the mouse,
   and the distance shows.

<!-- src: 4f6bb28f0780 -->
   ![The board follows the mouse along the green axis](../images/en/move-03-moving.png)

<!-- src: 249715ec703c -->
The part stays selected: a new click is a new start point, to move it again. Escape lets it go,
and the tool waits for another part.

<!-- src: 10ab5e0b3448 -->
Right after, another distance typed makes the move again in its place, in the same direction:
`300` after `200`, and the part is 300 from where it started, in a single step to undo. This
holds as long as no other part is selected and no new start point is clicked.

<!-- src: 8e7ded8f1698 -->
To copy instead of moving, tap the copy key (Option on Mac, Ctrl elsewhere) before the
destination. Right after, `4x` lines up four copies at the same step, and `/4` puts four over
the distance given. The copies of a part are instances of the same part: they change together
([How Skraft models](modelling.md)).

<!-- src: 2b8d1e203343 -->
![A board copied 150 further, then `4x`: five boards](../images/en/move-04-row.png)

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: 8c88326791f5 -->
Values are written in the “Measurements”, without clicking anywhere, and Enter applies them
([Typing values](values.md)).

<!-- src: 8ffebfd1578f -->
- **The distance** (“Distance”): `200`, in the mouse's direction.
- **A point**: `[0;200;0]` in the context's axes, `<0;200;0>` from the start point.
- **After a move** (“Distance”): another distance makes the move again.
- **After a copy**: another distance makes the copy again, `4x` makes four at the same step,
  `/4` four copies over the distance.

<!-- src: a6b0c2d92780 -->
## The options

<!-- src: 69e0e9e952d1 -->
They show in the tool's cards, under the ribbon.

<!-- src: 3d34d75ab8f6 -->
![The options of “Move”, numbered as below](../images/en/move-02-options.png)

<!-- src: c887fc9dbf6c -->
1. **“Selection”: “Context”**: a click takes the part or the module under the pointer, at the
   level of the context open.
2. **“Selection”: “Parts”**: a click takes the part under the pointer, at any depth, without
   going into its modules.
3. **“Copy”**: copy instead of moving. The copy key toggles it.

<!-- src: 033ee144f2c9 -->
## The keys

<!-- src: a48435575e3a -->
On Mac, the copy key is Option; elsewhere, Ctrl.

<!-- src: 5b057d9c025c -->
| Step | Key | Effect |
|---|---|---|
| Picking the part | Shift + click | Add or remove a part; release Shift to go on |
| Picking the part | drag | Rectangle: to the right, what it holds; to the left, what it touches |
| Any | Tab | Switch from “Context” to “Parts”, and back |
| Start point | → ← ↑ | Lock the move on the red, green or blue axis |
| Start point, destination | Option | Toggle “Copy” |
| Destination | Shift held | Keep the direction offered |
| Any | Escape | Go back one step; at the start, let the selection go |
| Any | Enter | Apply the value typed |

<!-- src: 564426654270 -->
You can also drag: press at the start point, drag, release at the destination.

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: 73e18610b405 -->
- Moved, the part stays selected to go on; copied, the selection is let go.
- A part copied in several instances changes everywhere: to make it a part of its own, “Make
  Unique”.
- In an open part, “Move” moves its solids.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: e9f27448a95a -->
- [Rotate](rotate.md): turn instead of moving.
- [Copy Along Line](copy-line.md), [Copy on Grid](copy-grid.md), [Distribute](distribute.md):
  several copies set at once.
- [Editing](editing.md): cut, copy, paste.
