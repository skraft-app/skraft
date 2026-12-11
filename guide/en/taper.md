<!-- src: 0d1cfee95d21 -->
# Taper

<!-- src: 45d67801a9c2 -->
“Taper” leans faces of a part by a small angle, keeping the outline of a fixed face: the sides
of a mould, of a part to take out of a mould, of a tabletop that gets thinner towards the bottom.

<!-- src: 8a8b2ab63116 -->
Where: the “Build” tab, the ▾ menu of the “Reshape” group. No shortcut by default.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: 2083205897d8 -->
1. Click the name of the “Reshape” group to open its menu, then choose “Taper”. Its pin adds it
   to the group's buttons.

<!-- src: 03eeba340074 -->
   ![“Taper” in the menu of the ribbon's “Reshape” group](../images/en/taper-01-tool.png)

<!-- src: ba8660e47d11 -->
2. Click the fixed face: a flat face, which keeps its outline. The slope starts from it, and an
   arrow shows which way. A double click on it takes it with all the faces bordering it: there
   is nothing left but to confirm.
3. Click the faces to lean, square to the fixed face. A double click on one of them takes all
   the faces bordering the fixed face.

<!-- src: 66f0dc435ef9 -->
   ![The block's top, the fixed face, and its four sides to lean](../images/en/taper-02-faces.png)

<!-- src: 4ee1d70b1410 -->
4. Type the angle: `3`, then Enter. The result shows before it is applied.
5. Enter applies the taper.

<!-- src: 60c1b027d7ef -->
   ![The block with its sides tapered by 3°](../images/en/taper-03-tapered.png)

<!-- src: f9385c965c60 -->
All the faces chosen must be of one body. While choosing, the fixed face is magenta, outlined
with a thick line, as is the arrow starting from it; the faces to lean are blue, outlined with a
thin line. A click on the fixed face lets it go, with its faces: you then choose another.

<!-- src: 3fa6398d8b6d -->
The taper stays editable: you find it again by opening the part, where its angle can be changed
in the entity info, and “Edit” takes the choice of the faces up again. A double click on it also
offers “Edit the taper”, or “Edit the body” to reach what it leans. While editing, a click in
the empty space outside the dotted frame confirms and closes the taper.

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: a322a6a1264c -->
- **The angle** (“Angle”): `3`, at any time while choosing the faces
  ([Typing values](values.md)). Positive, the faces draw closer as they go away from the fixed
  face; negative, they spread out.

<!-- src: a6b0c2d92780 -->
## The options

<!-- src: 60948aeedbe1 -->
They show in the tool's card, under the ribbon, and are kept from one time to the next.

<!-- src: a8284a1d8bd2 -->
![“Taper”'s options, numbered as below](../images/en/taper-04-options.png)

<!-- src: b49691e41669 -->
1. **“Angle”**: the taper's angle, in degrees. Its `×` puts back 3°.

<!-- src: 033ee144f2c9 -->
## The keys

<!-- src: 39994411ed97 -->
| Step | Key | Effect |
|---|---|---|
| Choosing the fixed face | click | Take the fixed face |
| Choosing the fixed face | double click | Take the fixed face and all the faces bordering it |
| Choosing the faces | click | Add a face, or remove a face already chosen |
| Choosing the faces | double click | Take all the faces bordering the fixed face |
| Choosing the faces | click on the fixed face | Let it go, with its faces, to choose another |
| Choosing the faces | Enter | Apply the taper |
| Choosing the faces | Escape | Remove the faces chosen, then the fixed face |

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: 623527edf5d7 -->
- “The fixed face must be flat”: a curved face cannot serve as the fixed face.
- “This face is not square to the fixed face”: only the faces square to it lean. A face already
  leaning, as the side of a cone, is refused: the angles do not add up.
- “angle too steep: 36.8° at most”: an angle that would make the faces meet is refused, with
  the largest one that goes.
- “Machining linked to Shelf: its faces follow Shelf, break the link to change them”: the faces
  of a linked machining, made by “Imprint”, follow their original part.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: b0716677d792 -->
- [Chamfer](chamfer.md): cut an edge on a slant rather than lean a face.
- [Round](round.md): round an edge.
- [How Skraft models](modelling.md): a part's solids.
