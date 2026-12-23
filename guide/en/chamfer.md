<!-- src: c91f2aa41cbd -->
# Chamfer

<!-- src: 367359a753f4 -->
“Chamfer” cuts a part's edges on a slant, the same distance on each face, as a chamfer bit does:
the ends of a tabletop, the edge of a shelf. It works as “Round” does.

<!-- src: d79a81e510f3 -->
Where: the “Build” tab, “Reshape” group. No shortcut by default.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: 30f707f8e2ff -->
1. Choose “Chamfer”.

<!-- src: e01b6cb062a1 -->
   ![“Chamfer” in the ribbon's “Reshape” group](../images/en/chamfer-01-tool.png)

<!-- src: b1864628e8a3 -->
2. Click the edges to chamfer. A double click takes a whole run of edges going on from one
   another.
3. Type the distance: `10`, then Enter. The result shows before it is applied.
4. Enter applies the chamfer.

<!-- src: 51c195b40641 -->
   ![The tabletop with chamfered ends](../images/en/chamfer-02-chamfered.png)

<!-- src: 336891a4c843 -->
All the edges chosen must be of one part, or of one body in an open part. The chamfer stays
editable: you find it again by opening the part, where its distance can be changed in the entity
info, and “Edit” takes the choice of the edges up again. A double click on it also offers “Edit
the Chamfer”, or “Edit the Body” to reach what it chamfers.

<!-- src: 6ee82696f5f4 -->
To go back to the sharp edges: with the part open, right-click the chamfer and choose “Remove the
Chamfer”. The body gets its former shape back, in all its instances in the part.

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: 443329f92fc5 -->
- **The distance** (“Distance”): `10`, what the chamfer takes off each face of the edge, at any
  time while choosing the edges ([Typing values](values.md)).

<!-- src: a6b0c2d92780 -->
## The options

<!-- src: 60948aeedbe1 -->
They show in the tool's card, under the ribbon, and are kept from one time to the next.

<!-- src: a676ea3ad6be -->
![“Chamfer”'s options, numbered as below](../images/en/chamfer-03-options.png)

<!-- src: 0abf90bd5330 -->
1. **“Distance”**: the chamfers' distance, the same on both faces: a chamfer at 45° between two
   square faces. Its `×` puts back 2 mm.

<!-- src: 033ee144f2c9 -->
## The keys

<!-- src: b8665ad7fb0c -->
| Step | Key | Effect |
|---|---|---|
| Choosing the edges | click | Add an edge, or remove an edge already chosen |
| Choosing the edges | double click | Take the whole run of edges going on without a break |
| Choosing the edges | Enter | Apply the chamfer |
| Choosing the edges | Escape | Remove all the edges chosen |

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: 8b39f249127a -->
- Edges of another body or another part are not added to the choice under way.
- “Machining linked to Shelf: its edges follow Shelf, break the link to change them”: the edges
  of a linked machining, made by “Imprint”, follow their original part.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: 3d9c802ae14c -->
- [Round](round.md): round the edge rather than cut it.
- [Dimensioning and annotating a sheet](annotate.md): dimension a chamfer.
- [How Skraft models](modelling.md): a part's solids.
