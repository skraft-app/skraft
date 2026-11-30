<!-- src: 7c579ecb3833 -->
# Round

<!-- src: 1e038fd5519b -->
“Round” breaks a part's edges into a quarter circle: a tabletop with softened edges, a leg with
rounded corners.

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

<!-- src: 465922bb0a9a -->
All the edges chosen must be of one part, or of one body in an open part. The round stays
editable: you find it again by opening the part, where its radius can be changed, and “Pick the
edges” takes their choice up again.

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: fceb4338e8f4 -->
- **The radius** (“Radius”): `6`, at any time while choosing the edges
  ([Typing values](values.md)).

<!-- src: a6b0c2d92780 -->
## The options

<!-- src: 54c3161bc5f2 -->
![The option of “Round”](../images/en/round-04-options.png)

<!-- src: 222d53660fba -->
1. **“Radius”**: the rounds' radius, kept for the next ones.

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

<!-- src: 1cad28a899db -->
- [Chamfer](chamfer.md): cut the edge on a slant rather than round it.
- [How Skraft models](modelling.md): a part's solids.
