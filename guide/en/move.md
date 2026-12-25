<!-- src: 8b945b4a6cf7 -->
# Move

<!-- src: e42ef708eebc -->
“Move” moves a part or module from one point to another, or places a copy of it there. When you
copy, you can also create a whole row of copies at once.

<!-- src: 030a5f312335 -->
Where: “Build” tab, “Manipulate” group. Shortcut: M.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: 772eccdc2eba -->
1. Choose “Move”.

<!-- src: b3a524bc0ea5 -->
   ![“Move” in the ribbon's “Manipulate” group](../images/en/move-01-tool.png)

<!-- src: 487440c6fe85 -->
2. Click the part to move. If parts are already selected, the tool uses them and skips this step.
3. Click the start point: a corner, the middle of an edge or a point on a face.
4. Click the destination, or type the distance: `200`, then Enter. As you move the pointer, the part
   follows it and the distance appears.

<!-- src: 4f6bb28f0780 -->
   ![The board follows the pointer along the green axis](../images/en/move-03-moving.png)

<!-- src: 249715ec703c -->
The part stays selected. To move it again, click a new start point. To move another part, press Esc
to clear the selection, then click that part.

<!-- src: 10ab5e0b3448 -->
Right after a move, you can type another distance to redo it in the same direction. If you type
`300` after `200`, the part ends up 300 mm from where it started, and a single undo reverts the
move. This works until you select another part or click a new start point.

<!-- src: 8e7ded8f1698 -->
To copy instead of moving, tap the copy key (Option on a Mac, Ctrl on other systems) before you
click the destination. Right after, type `4x` to make four copies with the same spacing, or `/4` to
spread four copies over the distance. Copies of a part are instances of the same part, so they
change together ([How Skraft models](modelling.md)).

<!-- src: 2b8d1e203343 -->
![A board copied 150 mm away, then `4x`: five boards in all](../images/en/move-04-row.png)

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: 8c88326791f5 -->
Just start typing: there is no field to click first. The values appear in the “Measurements”, and
Enter applies them (see [Typing values](values.md)).

<!-- src: 8ffebfd1578f -->
- **The distance** (“Distance”): `200`, in the direction of the pointer.
- **A point**: `[0;200;0]` along the axes of the context, or `<0;200;0>` from the start point.
- **After a move** (“Distance”): type another distance to redo the move.
- **After a copy**: type another distance to redo the copy, `4x` to make four copies with the same
  spacing, or `/4` to spread four copies over the distance.

<!-- src: a6b0c2d92780 -->
## Options

<!-- src: 69e0e9e952d1 -->
The options are in the tool's cards, below the ribbon.

<!-- src: 3d34d75ab8f6 -->
![The options of “Move”, numbered as below](../images/en/move-02-options.png)

<!-- src: c887fc9dbf6c -->
1. **“Selection”: “Context”**: click to select the part or module under the pointer, at the level
   you have opened.
2. **“Selection”: “Parts”**: click to select the part under the pointer, no matter how deeply it is
   nested, without opening the modules that contain it.
3. **“Copy”**: copy instead of moving. Tap the copy key to turn this option on or off.

<!-- src: 033ee144f2c9 -->
## Keys

<!-- src: a48435575e3a -->
The copy key is Option on a Mac and Ctrl on other systems.

<!-- src: 5b057d9c025c -->
| Step | Key | Effect |
|---|---|---|
| Selecting the part | Shift + click | Add a part to the selection, or remove it. Release Shift to continue |
| Selecting the part | Drag | Draw a selection rectangle: to the right, it selects what is entirely inside; to the left, everything it touches |
| Any | Tab | Switch between “Context” and “Parts” |
| Start point | → ← ↑ | Lock the move to the red, green or blue axis |
| Start point, destination | Option | Turn “Copy” on or off |
| Destination | Hold Shift | Keep the suggested direction |
| Any | Esc | Go back one step. At the first step, clear the selection |
| Any | Enter | Apply the value you typed |

<!-- src: 564426654270 -->
You can also do it in one drag: press the button at the start point, drag, and release it at the
destination.

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: 73e18610b405 -->
- After a move, the part stays selected so that you can continue. After a copy, the selection is
  cleared.
- If a part has several instances, a change to one of them applies to all. To turn an instance into
  a separate part, use “Make Unique”.
- Inside the part you have opened, “Move” moves its solids.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: e9f27448a95a -->
- [Rotate](rotate.md): rotate instead of moving.
- [Copy Along Line](copy-line.md), [Copy on Grid](copy-grid.md), [Distribute](distribute.md): make
  several copies at once.
- [Editing](editing.md): cut, copy and paste.
