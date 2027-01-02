<!-- src: c91f2aa41cbd -->
# Chamfer

<!-- src: 367359a753f4 -->
“Chamfer” cuts the edges of a part at an angle, by the same distance on each face, like a chamfer
bit. Use it for the ends of a tabletop or the edge of a shelf, for example. It works the same way as
“Round”.

<!-- src: d79a81e510f3 -->
Where: “Build” tab, “Reshape” group. No default shortcut.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: 30f707f8e2ff -->
1. Choose “Chamfer”.

<!-- src: e01b6cb062a1 -->
   ![“Chamfer” in the ribbon's “Reshape” group](../images/en/chamfer-01-tool.png)

<!-- src: 80184cadaefb -->
2. Click the edges to chamfer. A click also selects the edges that continue smoothly from the one
   you click.
3. Type the distance, `10`, then press Enter. A preview of the result appears before you apply it.
4. Press Enter to apply the chamfer.

<!-- src: 51c195b40641 -->
   ![The tabletop with chamfered ends](../images/en/chamfer-02-chamfered.png)

<!-- src: 7448a814a18c -->
When you hover over an edge, all the edges that a click would select are highlighted. To select or
deselect only one edge, hold Shift while you click.

<!-- src: d047d7620dc6 -->
All the edges you select must belong to the same part, or to the same body inside the part you have
opened. You can edit the chamfer later. Open the part to find it, then change its distance in the
entity info, or click “Edit” there to change the selected edges. You can also double-click the
chamfer and choose “Edit the Chamfer”, or “Edit the Body” to get to the body it chamfers. While you
edit the chamfer, click outside the dashed frame or press Enter to apply the changes and close it.
Press Esc to discard them.

<!-- src: 6ee82696f5f4 -->
To restore the sharp edges, open the part, right-click the chamfer and choose “Remove the Chamfer”.
The body returns to its previous shape, in all its instances within the part.

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: 443329f92fc5 -->
- **The distance** (“Distance”): for example `10`. This is how much the chamfer removes from each
  face along the edge. You can type it at any time while selecting edges (see [Typing
  values](values.md)).

<!-- src: a6b0c2d92780 -->
## Options

<!-- src: 60948aeedbe1 -->
The options are in the tool's card, below the ribbon. Skraft remembers them for the next time you use
the tool.

<!-- src: a676ea3ad6be -->
![The options of “Chamfer”, numbered as in the list below](../images/en/chamfer-03-options.png)

<!-- src: 2cf09a78eaef -->
1. **“Distance”**: the distance of the chamfers, which is the same on both faces. Between two faces
   at right angles, this gives a 45° chamfer. Click `×` to reset the distance to 2 mm.
2. **“Scope”: “All Instances”**: the tool chamfers the part itself, so all its instances change. The
   other instances are highlighted while you select edges.
3. **“Scope”: “This One”**: only the instance you click changes. It becomes a separate part.

<!-- src: 57504a587714 -->
“Scope” is grayed out if the part has only one instance. When a part is open, the tool uses the
scope of that part, which is in the card on the left.

<!-- src: 033ee144f2c9 -->
## Keys

<!-- src: f727f17f62bf -->
The alternate key is Cmd on a Mac and Alt on other systems.

<!-- src: a6b6a98809dd -->
| Step | Key | Effect |
|---|---|---|
| Selecting edges | Click | Add an edge and those that continue smoothly from it, or remove them if they are already selected |
| Selecting edges | Shift + click | Add or remove a single edge |
| Selecting edges | Tap Cmd | Switch the “Scope” to or from “This One” |
| Selecting edges | Enter | Apply the chamfer |
| Selecting edges | Esc | Deselect all the edges |
| Editing the chamfer | Enter, click outside the frame | Apply the changes |
| Editing the chamfer | Esc | Discard the changes |

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: 8b39f249127a -->
- You cannot add edges of another body or another part to the current selection.
- “Machining linked to Shelf. Its edges follow Shelf. Break the link to change them”: this is a
  linked machining made with “Imprint”, so its edges follow the part it comes from.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: 3d9c802ae14c -->
- [Round](round.md): round an edge instead of cutting it.
- [Dimensioning and annotating a sheet](dimensions.md): add a dimension for a chamfer.
- [How Skraft models](modelling.md): the solids that make up a part.
