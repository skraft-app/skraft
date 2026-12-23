<!-- src: a19613cd38ae -->
# Panel

<!-- src: 7b39ccb8bedf -->
“Panel” lines the faces of a part with panels of a thickness: a carcass drawn as a mere volume
becomes its sides, its top, its bottom and its back. The panels stay tied to the original volume,
which becomes their source part: you can still change the faces taken, the thickness or the
joints, or change the source, and the panels follow.

<!-- src: 2e0e79c754b9 -->
Where: the “Build” tab, the ▾ menu of the “Reshape” group. No shortcut by default. It is also
among the quick tools, offered after each creation.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: 0116a187de21 -->
1. Click the name of the “Reshape” group to open its menu, then choose “Panel”. Its pin adds it
   to the group's buttons.

<!-- src: e2c95b594677 -->
   ![“Panel” in the menu of the ribbon's “Reshape” group](../images/en/paneling-01-tool.png)

<!-- src: c61792d49cad -->
2. Click the part to panel, at any depth: the tool takes a part, never a module. When a part is
   already selected, the tool takes it and goes on to the next step. Its edges show as
   wireframe, and a grey dot marks each flat face; the face under the pointer is tinted magenta.

<!-- src: a8c1130245ec -->
   ![The carcass's volume, a dot on each of its faces](../images/en/paneling-03-dots.png)

<!-- src: 0da5d364c794 -->
3. Click the dots of the faces to line, or drag from one dot to the next: they turn magenta, and
   the panels show as they will be. **The order matters**: with a flat joint, the first panel
   runs through, the next one butts against it. Here the top, the bottom, the two sides, then the
   back; the front face stays open. A dot clicked again lets its face go.

<!-- src: 8ebf692e4ed8 -->
   ![The top and the bottom run through, the sides between them, the back between the sides](../images/en/paneling-04-panels.png)

<!-- src: c90c5631f81b -->
4. Type the thickness if needed: `19`, then Enter.
5. Enter, or the steps bar's ✓, makes the panels.

<!-- src: 641fddc4f45d -->
   ![The carcass: five panels](../images/en/paneling-05-made.png)

<!-- src: 607f6a1e5661 -->
The volume has become a module "Paneling#1" holding its panels, each a part of the “Parts
list”: here the top and the bottom, of the same shape, are two instances of one part, and so are
the sides. Each panel keeps a body "Panel", dashed when the part is open, and a purple mark, on
the right of its row in the navigator, recalls that it follows its source
([Recognising a body that follows](bodies.md#recognising-a-body-that-follows)).

<!-- src: ee54acee7177 -->
The paneling can still be changed: the right click on a panel, in the navigator or in the view,
offers “Edit the Paneling” or “Edit the Source Part”, on the module too; likewise, once the panel is
open, a double click on its body "Panel". It is also the way to a panel its source can no longer
make (its face gone): empty in the view, it keeps its row in the navigator. The first takes “Panel”
up again on the source, its dots and its panels shown: you take or let go of faces, change the
thickness, the direction or the joints; a click outside the dashed frame, or Enter, applies the
changes, Esc drops them, Undo too (a second Undo undoes what came before). The second opens the
source to change it as a part, with every tool; the panels, hidden while it is open, follow, with
their joints. Stretching the module stretches the source alike: during the gesture, the stretched
source shows dashed. Stretching a panel alone detaches it first, then stretches it as a part, in
every direction, thickness included; the tool says so on the grip. “Detach”, in the right-click menu
of a panel, makes it independent of its source.

<!-- src: 1840f2a82f27 -->
To go back to the volume you started from, even long after: “Remove the Paneling”, in the same
menu, on a panel or on the module.

<!-- src: 1c3917848bfb -->
![The right-click menu of a panel, “Remove the Paneling” under “Edit the Paneling”](../images/en/paneling-09-remove.png)

<!-- src: 52d8973fb3b5 -->
The volume takes its place again, as its source is now. The panels go, with the machinings added to
them, and with them whatever was made from them afterwards, a sliced side for example. A detached
panel stays; a message recalls it. Undo brings everything back.

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: de43e68064a3 -->
([Typing values](values.md))

<!-- src: e14b05a95fe7 -->
- **The thickness** (“Thickness”): `19`, the panels' thickness; `19x` too. It can be typed at
  any time: before taking the part, it sets the thickness of the next panels; once the part is
  taken, before or after the faces. It stays for the next panelings.

<!-- src: a6b0c2d92780 -->
## The options

<!-- src: 7ccc7169c6ff -->
They show in the tool's cards, under the ribbon, and are kept from one time to the next.

<!-- src: ac2544d35317 -->
![The options of “Panel”, numbered as below](../images/en/paneling-02-options.png)

<!-- src: 7647d9ed1348 -->
1. **“Thickness”**: the panels' thickness, 18 to begin with.
2. **“Direction”: “Inward”**: the panels inside the volume, its outside kept.
3. **“Direction”: “Outward”**: the panels outside the volume, its inside kept.
4. **“Joint”: “Flat Joint”**: at each edge, the first panel taken runs through, the next one
   butts against it.
5. **“Joint”: “Miter Joint”**: at each edge, the two panels are cut on the bisector. Changing
   the joint puts back the edges toggled with a click.
6. **“Scope”: “This One”**: only the instance panelled changes; the others keep the volume.
7. **“Scope”: “All Instances”**: every instance of the part is panelled.
8. **“Reuse Parts”**: the panels of identical shape are instances of one part.
9. **“Mirror Layout”**: with the previous one, the panels that mirror each other, the facing
   sides of a carcass, are one part too, laid mirrored.

<!-- src: 033ee144f2c9 -->
## The keys

<!-- src: ee1f0a7847f6 -->
On Mac, the copy key is Option and the other key Cmd; elsewhere, Ctrl and Alt.

<!-- src: 161668d73759 -->
| Step | Key | Effect |
|---|---|---|
| Picking the part | click | Take the part |
| Picking the part | Shift | Add or remove a part from the selection |
| Faces | click on a dot | Take the face, or let it go if it is taken |
| Faces | drag over the dots | Take the faces in order, or let them go if the first one is taken |
| Faces | copy key | Take all the faces of identical shape, lit when hovered |
| Faces | click on an edge | Toggle its joint: flat joint or miter joint |
| Faces | Shift on a dot | All the edges between this face and the faces taken, toggled with one click |
| Faces | other key | Toggle the “Scope” |
| Faces | Tab | Go to the other “Direction” |
| Faces | Enter | Make the panels |
| Faces | Esc | Let the faces go, back to picking the part |
| Paneling edited | Enter, click outside the frame | Apply the changes |
| Paneling edited | Esc | Drop the changes |

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: 72e0159528fe -->
- “Panel” takes a whole part: the tool is not available in an open part, of which only the
  bodies are taken.
- “This part has no planar face to panel”: only the flat faces carry a dot; a curved face, a
  cylinder or a round, has none, but borders its neighbours.
- “No face to panel”: Enter with no face taken.
- “The thickness must be positive”: a zero or negative thickness typed.
- A panel the computation cannot make is missing from the preview and its dot turns red; hovered,
  it says “This panel cannot be computed with these settings”. As long as a dot is red, the
  validation is refused: “A panel cannot be computed: change the thickness, the order of the
  faces or the joints”.
- A panel does not go outside the part: where a chamfer smaller than the thickness would let it
  stick out, it is cut flush with the next face (“Inward” direction). Outward, it does not go into
  the part: facing a wall that is too close, it is notched.
- Two panels with no edge in common do not overlap, behind a round tighter than the thickness for
  example. With “Flat Joint”, the first one taken runs through and the next one butts against it;
  with “Miter Joint”, both are cut halfway and may stay one same part.
- “This panel would be thinner than asked: the part or another panel leaves it no room”: on a red
  dot, two panels of 18 in a part 30 wide, or a panel of 40 in a groove of 30, for example. Reduce
  the thickness or leave one of the faces.
- A red dot as soon as the pointer reaches the part, before any computation: hovered, it says
  “This face cannot be lined: the part does not tell it apart from another face”. It happens to
  a face cut in two, by a groove for example: its two pieces stay the same face for the part.
  Clicking the dot does not take the face.
- A detached panel (“Detach”, or a panel stretched alone) keeps its face taken when the paneling
  is opened again, but its dot is hollow, crossed out, and its panel is not drawn; hovered, it
  says “Panel detached: this face still sets the others' joints, but its panel is no longer
  made. Leave it, then take it again, to make a panel again”. Validating does not make it again.
- A moved panel keeps its offset: the paneling or the source part opened from this panel show where
  the others are, and the volume comes back there if the paneling is removed.
- The holes of a face are ignored: its panel is solid.
- A curved face that carries on its neighbour smoothly, a round, borders it square, where it
  starts: a side stops at the start of the round.
- A bent face that meets its neighbour at an angle, the bowed front of a carcass or the flank of
  a slice of cylinder, borders it exactly: the panel's edge follows the curve, whether it bulges
  or hollows.

<!-- src: c70b72b65b13 -->
  ![A carcass with a bowed front: the top and the bottom follow the front, the sides' front edge its curve](../images/en/paneling-06-bow.png)

<!-- src: 1130534165d3 -->
- Along a round or a circle, the panel's edge is exactly curved. It follows its neighbours: if
  the panel runs under the sides' edges, its round widens by the thickness, if it butts against
  them, it tightens, with no step at the joint. An arc that meets a side at an angle keeps the
  part's outline: the top of a bowed carcass, made after its sides, follows the front without
  stepping back. The lid of a cylinder is a flush disc.
- The parts are numbered in the order of the faces taken ("Part#1", "Part#2"…), and numbered
  again when you edit the paneling or a panel takes its own part; a part you renamed keeps its
  name.
- Panels of the same shape stay so as long as the source does not make them different; if it
  changes, they split into separate parts.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: abcace32e8cc -->
- [Slice](slice.md): cut a part in pieces, all tied to their source.
- [Trim](trim.md): cut a part and keep one side only.
- [Stretch](stretch.md): lengthen the module and its whole source, or a panel alone, detached.
- [How Skraft models](modelling.md): the parts and their bodies.
