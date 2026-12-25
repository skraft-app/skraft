<!-- src: 7c579ecb3833 -->
# Round

<!-- src: b59e4695122a -->
“Round” rounds the edges of a part to a quarter circle, like a round-over bit. Use it to soften the
edges of a tabletop or round the corners of a leg, for example.

<!-- src: d79a81e510f3 -->
Where: “Build” tab, “Reshape” group. No default shortcut.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: 2f6d39be720c -->
1. Choose “Round”.

<!-- src: 67afbde02475 -->
   ![“Round” in the ribbon's “Reshape” group](../images/en/round-01-tool.png)

<!-- src: 1d7a0aea0520 -->
2. Click the edges to round, here the two long edges on top of a tabletop. Double-click an edge to
   select the whole chain of edges that continue smoothly from it.
3. Type the radius, `6`, then press Enter. A preview of the result appears before you apply it.

<!-- src: f8cbd581bac9 -->
   ![The two selected edges, with a preview of the round](../images/en/round-02-edges.png)

<!-- src: 35b1baf2a5af -->
4. Press Enter to apply the round.

<!-- src: 011a85f97a85 -->
   ![The tabletop with rounded edges](../images/en/round-03-rounded.png)

<!-- src: a4d9354c79d5 -->
All the edges you select must belong to the same part, or to the same body inside the part you have
opened. You can edit the round later. Open the part to find it, then change its radius in the entity
info, or click “Edit” there to change the selected edges. You can also double-click the round and
choose “Edit the Round”, or “Edit the Body” to get to the body it rounds.

<!-- src: e3dc5f58c997 -->
To restore the sharp edges, open the part, right-click the round and choose “Remove the Round”. The
body returns to its previous shape, in all its instances within the part.

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: fceb4338e8f4 -->
- **The radius** (“Radius”): for example `6`. You can type it at any time while selecting edges (see
  [Typing values](values.md)).

<!-- src: a6b0c2d92780 -->
## Options

<!-- src: 60948aeedbe1 -->
The options are in the tool's card, below the ribbon. Skraft remembers them for the next time you use
the tool.

<!-- src: fc0e9fc9e96f -->
![The options of “Round”, numbered as in the list below](../images/en/round-04-options.png)

<!-- src: 8f614a3f7515 -->
1. **“Radius”**: the radius of the rounds. Each round is a circular arc tangent to both faces, like
   the shape left by a round-over bit. Click `×` to reset the radius to 2 mm.
2. **“Scope”: “All Instances”**: the tool rounds the part itself, so all its instances change. The
   other instances are highlighted while you select edges.
3. **“Scope”: “This One”**: only the instance you click changes. It becomes a separate part.

<!-- src: cd8a6e484f82 -->
“Scope” does not appear if the part has only one instance. When a part is open, the tool uses the
scope of that part, which is in the card on the left.

<!-- src: 033ee144f2c9 -->
## Keys

<!-- src: f727f17f62bf -->
The alternate key is Cmd on a Mac and Alt on other systems.

<!-- src: 230f15bd925e -->
| Step | Key | Effect |
|---|---|---|
| Selecting edges | Click | Add an edge, or remove an edge that is already selected |
| Selecting edges | Double-click | Select the whole chain of edges that continue smoothly from this one |
| Selecting edges | Tap Cmd | Switch the “Scope” to or from “This One” |
| Selecting edges | Enter | Apply the round |
| Selecting edges | Esc | Deselect all the edges |

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: 8b39f249127a -->
- You cannot add edges of another body or another part to the current selection.
- “Machining linked to Shelf. Its edges follow Shelf. Break the link to change them”: this is a
  linked machining made with “Imprint”, so its edges follow the part it comes from.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: 4ee69028d6dc -->
- [Chamfer](chamfer.md): cut an edge at an angle instead of rounding it.
- [Dimensioning and annotating a sheet](annotate.md): add a dimension for the radius of a round.
- [How Skraft models](modelling.md): the solids that make up a part.
