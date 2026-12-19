<!-- src: 6ad1f7a6b137 -->
# Distribute

<!-- src: 71e97e2d4176 -->
“Distribute” spaces copies evenly between two points: slats between two posts, shelves between a
bottom and a top. The part itself takes the first place, its copies the next ones.

<!-- src: f97580651b9e -->
Where: the “Build” tab, “Manipulate” group. No shortcut by default.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: 915024cd30e8 -->
1. Choose “Distribute”.

<!-- src: 6c208cf27932 -->
   ![“Distribute” in the ribbon's “Manipulate” group](../images/en/distribute-01-tool.png)

<!-- src: 09e5157f912e -->
2. Click the part to distribute. When parts are already selected, the tool takes them.
3. Click the first measuring point: here the inner face of a post.
4. Type the number of parts: `5x`.
5. Bring the mouse onto the inner face of the other post: the five slats show between the two
   points, with the distance measured. Click to put them down.

<!-- src: e8af598238f5 -->
   ![The five slats previewed, 920 between the posts](../images/en/distribute-02-preview.png)

<!-- src: 33403824684d -->
   ![Five slats distributed between two posts](../images/en/distribute-03-slats.png)

<!-- src: 40b6d36ad4e0 -->
Right after, typing another number, other spacings or another distance makes the distribution
again in its place.

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: 8c88326791f5 -->
Values are written in the “Measurements”, without clicking anywhere, and Enter applies them
([Typing values](values.md)).

<!-- src: 588be3597459 -->
- **The number of parts**: `5x` for five parts in all; `/5` for five intervals, so four parts.
- **The distance** (“Distance”): `920`, the second point along the measuring line.
- **Spacings**: `30;50` sets the first two gaps, the rest is spread; `;;30` sets the last one.
- **Right after the distribution**: another value makes it again in its place, between the same
  points, in a single step to undo: `7x` after `5x` puts seven slats instead of five. This holds
  as long as nothing else has been done or selected; Esc or an undo ends it. The next
  distribution takes the number typed again.

<!-- src: a6b0c2d92780 -->
## The options

<!-- src: 7ccc7169c6ff -->
They show in the tool's cards, under the ribbon, and are kept from one time to the next.

<!-- src: ac201e3b0ab8 -->
![The options of “Distribute”, numbered as below](../images/en/distribute-04-options.png)

<!-- src: 7e660de3e99a -->
1. **“Selection”: “Context”**: a click takes the part or the module under the pointer, at the
   level of the context open.
2. **“Selection”: “Parts”**: a click takes the part under the pointer, at any depth.
3. **“Measure”: “Between Parts”**: the intervals are equal between the parts and the two points.
   It is the default.
4. **“Measure”: “Center to Center”**: the measuring points are the centres of the first and the
   last part.
5. **“Axes”: “Model”**: distribute along the model's axes.
6. **“Axes”: “Context”**: along the axes of the module holding the part.
7. **“Axes”: “Instance”**: along the part's own axes, even turned.

<!-- src: 033ee144f2c9 -->
## The keys

<!-- src: a48435575e3a -->
On Mac, the copy key is Option; elsewhere, Ctrl.

<!-- src: 8da8335f3bcd -->
| Step | Key | Effect |
|---|---|---|
| Picking the part | Shift + click | Add or remove a part; release Shift to go on |
| Picking the part | drag | Rectangle: to the right, what it holds; to the left, what it touches |
| First point | double click | Repeat the last distribution on this part |
| First and second point | → ← ↑ | Lock the measuring line on the red, green or blue axis |
| Second point | Option held | Go up to the next obstacle, without aiming at it |
| Second point | Shift + `+`, Shift + `−` | One part more, one fewer |
| Any | Tab | Switch to the other “Measure” |
| Second point | Escape | Take the first point again |
| Any | Enter | Apply the value typed |

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: 378798613849 -->
- While distributing, the part distributed shows as a ghost in its first place, its copies in
  the next ones.
- “/1: at least 2 intervals are needed”: `/1` leaves no room to distribute.
- “No distribution to repeat”: the double click at the first point finds no distribution made before.
- The distribution made, the selection is let go.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: 4fb49a477871 -->
- [Copy Along Line](copy-line.md): copies at a fixed step, from the part.
- [Copy on Grid](copy-grid.md): copies in rows and columns.
