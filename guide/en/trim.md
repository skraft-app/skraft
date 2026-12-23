<!-- src: c4a73ee021ee -->
# Trim

<!-- src: d1b4b2d18c5d -->
“Trim” cuts parts by a plane and keeps one side only: cut a board to length, take an end off,
trim what sticks out flush. The part stays the same, shortened: same name, same instances, no
module around it. Its cut stays tied to the original part, which becomes its source part: you
can still move the plane, or change the source, and the part follows.

<!-- src: 8a8b2ab63116 -->
Where: the “Build” tab, the ▾ menu of the “Reshape” group. No shortcut by default.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: e8c5fba2bdca -->
1. Click the name of the “Reshape” group to open its menu, then choose “Trim”. Its pin adds it
   to the group's buttons.

<!-- src: 7fc1a85d0b6e -->
   ![“Trim” in the menu of the ribbon's “Reshape” group](../images/en/trim-01-tool.png)

<!-- src: d8ce727fc941 -->
2. Click the part to trim. When parts are already selected, the tool takes them and goes on to
   the next step.
3. Click the reference face: the plane will be parallel to it. It can be anywhere in the model;
   here, the end of the board, outlined in magenta when hovered.
4. Move the pointer: the plane follows, parallel to the reference, with its distance. A click
   places it there, or type the distance: `250`, then Enter.

<!-- src: 88c4a9bfe279 -->
   ![A plane 250 from the end of the board](../images/en/trim-03-plane.png)

<!-- src: 959628b93dc8 -->
5. Move the pointer to the side to keep: the part shows as it will be, an arrow points to the
   side kept. A click trims.

<!-- src: 44af9ab66844 -->
   ![The right side kept, the arrow starting from the plane](../images/en/trim-04-side.png)

<!-- src: a997ca89454b -->
![The board trimmed to 750](../images/en/trim-05-trimmed.png)

<!-- src: adca25113fe6 -->
The board is still the same part, now 750 long, in the “Parts list”. It keeps a body
"Fragment", dashed when the part is open: it is the share of the source it keeps. A purple mark,
on the right of its row in the navigator, recalls it
([Recognising a body that follows](bodies.md#recognising-a-body-that-follows)).

<!-- src: 4fc91f1b4cca -->
The trimming can still be changed: the right click on the part, in the navigator or in the view,
offers “Edit the Trimming” or “Edit the Source Part”; likewise, once the part is open, a double
click on its body "Fragment". The first takes “Trim” up again on the whole source, its plane
shown with an arrow towards the side kept: type another distance, click the plane to move it, or
a face of the source for another reference; a click outside the dashed frame, or Enter, applies
the changes, Esc drops them, Undo too (a second Undo undoes what came before). The second opens
the source to change it as a part, with every tool; the trimmed part follows. “Detach”, in the
right-click menu of the part, makes it independent of its source.

<!-- src: fe459b272a75 -->
“Remove the Trimming”, in the same menu, gives the part its former shape back: it keeps its name and
its place, and loses what was added to it since.

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: de43e68064a3 -->
([Typing values](values.md))

<!-- src: 595a6a194372 -->
- **The distance** (“Distance”): `250`, the distance from the plane to the reference face.
- **Right after the cut**: another distance, `400`, makes it again in its place, on the same side,
  without asking for the side again, in a single step to undo. Shift then takes this distance
  again.

<!-- src: a6b0c2d92780 -->
## The options

<!-- src: 7ccc7169c6ff -->
They show in the tool's cards, under the ribbon, and are kept from one time to the next.

<!-- src: 6bf035f76567 -->
![The options of “Trim”, numbered as below](../images/en/trim-02-options.png)

<!-- src: 8aa4f87f8127 -->
1. **“Selection”: “Context”**: a click takes the part or the module under the pointer, at the
   level of the context open.
2. **“Selection”: “Parts”**: a click takes the part under the pointer, at any depth.
3. **“Reference”: “Face”**: the plane is parallel to a face clicked.
4. **“Reference”: “3 points”**: the plane is parallel to the plane through three points
   clicked. The trace shows from the first point, then the triangle; the third point validates
   the plane.
5. **“Axes”: “Model”**: the arrows take the model's axes.
6. **“Axes”: “Context”**: the axes of the module or of the part open.
7. **“Axes”: “Instance”**: the part's own axes.
8. **“Scope”: “This One”**: only the instance trimmed changes; the others keep the whole part.
9. **“Scope”: “All Instances”**: every instance of the part is trimmed.

<!-- src: 033ee144f2c9 -->
## The keys

<!-- src: f727f17f62bf -->
On Mac, the other key is Cmd; elsewhere, Alt.

<!-- src: 2f4a92335dcd -->
| Step | Key | Effect |
|---|---|---|
| Picking the parts | click | Take a part, or all those of a module |
| Picking the parts | Shift | Add or remove a part from the selection |
| Picking the parts | drag | Take the parts in a rectangle (→ inside, ← touched) |
| Reference | click | Take the face, or place a point (“3 points”) |
| Reference | → ← ↑ | Start from the selection's end, along the red, green or blue axis |
| Reference (“3 points”) | → ← ↑, ↓ | Lock the next point on an axis, unlock it |
| Reference (“3 points”) | Esc | Take back the last point |
| Plane | click | Place the plane, then choose the side |
| Plane | → ← ↑, ↓ | Change the axis, go back to the plane chosen |
| Plane | Shift | Take the last distance again |
| Plane | other key | Toggle the “Scope” |
| Side | click | Keep the pointer's side |
| All | Tab | Go to the other “Reference” |
| All | Esc | Go back to the previous step |
| Trimming edited | Enter, click outside the frame | Apply the changes |

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: be7aa8a11fe3 -->
- “Trim” takes a whole part: the tool is not available in an open part, of which only the
  bodies are taken.
- “The plane crosses no part”: the plane passes beside the selection.
- “This point makes no plane with the previous ones”: with “3 points”, the point is in line with
  the first two.
- “No face under the cursor”: the click hit no face to take as the reference.
- The parts taken wholly on the side taken off disappear, even in a module: they are erased with
  the trimming, and one Undo brings them back.
- The plane stays in place in the part, at the distance typed: it does not follow the part when
  it lengthens.
- A module is trimmed as its parts: each one is trimmed.
- Copies of one part trimmed at the same place stay so: they keep the same part. A copy taken
  that the plane does not cross keeps its shape.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: eae06037cab5 -->
- [Slice](slice.md): cut a part in pieces, all kept.
- [Stretch](stretch.md): lengthen a part, or the source of a trimming.
- [How Skraft models](modelling.md): parts and their bodies.
