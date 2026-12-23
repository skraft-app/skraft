<!-- src: 7c579ecb3833 -->
# Round

<!-- src: b59e4695122a -->
“Round” breaks a part's edges into a quarter circle, as a round-over bit does: a tabletop with
softened edges, a leg with rounded corners.

<!-- src: d79a81e510f3 -->
Where: the “Build” tab, “Reshape” group. No shortcut by default.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: 2f6d39be720c -->
1. Choose “Round”.

<!-- src: 67afbde02475 -->
   ![“Round” in the ribbon's “Reshape” group](../images/en/round-01-tool.png)

<!-- src: 1d7a0aea0520 -->
2. Click the edges to round, here the two long top edges of a tabletop. A double click takes a
   whole run of edges going on from one another.
3. Type the radius: `6`, then Enter. The result shows before it is applied.

<!-- src: f8cbd581bac9 -->
   ![The two edges chosen, the round previewed](../images/en/round-02-edges.png)

<!-- src: 35b1baf2a5af -->
4. Enter applies the round.

<!-- src: 011a85f97a85 -->
   ![The tabletop with rounded edges](../images/en/round-03-rounded.png)

<!-- src: a4d9354c79d5 -->
All the edges chosen must be of one part, or of one body in an open part. The round stays
editable: you find it again by opening the part, where its radius can be changed in the entity
info, and “Edit” takes the choice of the edges up again. A double click on it also offers “Edit
the Round”, or “Edit the Body” to reach what it rounds.

<!-- src: e3dc5f58c997 -->
To go back to the sharp edges: with the part open, right-click the round and choose “Remove the
Round”. The body gets its former shape back, in all its instances in the part.

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: fceb4338e8f4 -->
- **The radius** (“Radius”): `6`, at any time while choosing the edges
  ([Typing values](values.md)).

<!-- src: a6b0c2d92780 -->
## The options

<!-- src: 60948aeedbe1 -->
They show in the tool's card, under the ribbon, and are kept from one time to the next.

<!-- src: fc0e9fc9e96f -->
![“Round”'s options, numbered as below](../images/en/round-04-options.png)

<!-- src: ff12fe79811c -->
1. **“Radius”**: the rounds' radius, an arc of a circle tangent to both faces, as a round-over
   bit's. Its `×` puts back 2 mm.

<!-- src: 033ee144f2c9 -->
## The keys

<!-- src: cb3f7eaea4a0 -->
| Step | Key | Effect |
|---|---|---|
| Choosing the edges | click | Add an edge, or remove an edge already chosen |
| Choosing the edges | double click | Take the whole run of edges going on without a break |
| Choosing the edges | Enter | Apply the round |
| Choosing the edges | Escape | Remove all the edges chosen |

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: 8b39f249127a -->
- Edges of another body or another part are not added to the choice under way.
- “Machining linked to Shelf: its edges follow Shelf, break the link to change them”: the edges
  of a linked machining, made by “Imprint”, follow their original part.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: 4ee69028d6dc -->
- [Chamfer](chamfer.md): cut the edge on a slant rather than round it.
- [Dimensioning and annotating a sheet](annotate.md): dimension a round's radius.
- [How Skraft models](modelling.md): a part's solids.
