<!-- src: 5833048d4c9c -->
# Paint

<!-- src: 0d62eb56bdc1 -->
“Paint” puts the material chosen in the “Materials” panel on the parts: the material a part is
made of, the covering glued on a face, or a finish.

<!-- src: 7403aedc26bc -->
Where: the “Build” tab, “Appearance” group. Shortcut: B.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: d77182913c85 -->
1. In the “Materials” panel, choose the material: a click on its tile
   ([Materials](materials.md)).

<!-- src: 978e0a60eaf9 -->
   ![The material chosen in the “Materials” panel](../images/en/paint-02-material.png)

<!-- src: ca4985ceaf82 -->
2. Choose “Paint”.

<!-- src: dbd7d775c452 -->
   ![“Paint” in the ribbon's “Appearance” group](../images/en/paint-03-tool.png)

<!-- src: 0307a2260ade -->
3. Click the parts to paint.

<!-- src: 7d9670cbe278 -->
   ![The tabletop painted](../images/en/paint-04-painted.png)

<!-- src: 03d19533b520 -->
What a click paints depends on the material's tab:

<!-- src: 6e8f5b7de7f0 -->
- a “Materials” one goes on the whole part: the part clicked, all the parts of an assembly
  clicked, or the whole selection when the part clicked belongs to it;
- a “Coverings” one goes on the face clicked, on every instance of its part;
- a “Finishes” one goes on either: the “Paint” option chooses “The Part” or “The Face”.

<!-- src: a63c99168263 -->
Choosing “None” in the panel, then clicking a part, takes its material away.

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: 10fa14a771b2 -->
“Paint” takes no typed value: everything is done with clicks.

<!-- src: a6b0c2d92780 -->
## The options

<!-- src: 7ccc7169c6ff -->
They show in the tool's cards, under the ribbon, and are kept from one time to the next.

<!-- src: 28a7099b3aa4 -->
![The options of “Paint”, numbered as below](../images/en/paint-05-options.png)

<!-- src: f7ac2ff4147f -->
1. **“Selection”: “Context”**: a click paints the part or the assembly under the pointer, at the
   level of the context open.
2. **“Selection”: “Parts”**: a click paints the part under the pointer, at any depth.
3. **“Scope”: “All Instances”**: the part itself takes the material, and all its instances with
   it; hovered, a copied part shows their number.
4. **“Scope”: “This One”**: only the instances painted change; they become a part of their own.

<!-- src: 54916a7de2e7 -->
With a finish, one more option shows, “Paint”: “The Part” or “The Face”. The “Scope” goes away
when painting faces: a face is painted on every instance of its part.

<!-- src: 033ee144f2c9 -->
## The keys

<!-- src: f727f17f62bf -->
On Mac, the other key is Cmd; elsewhere, Alt.

<!-- src: e64f9f2bcfa2 -->
| Step | Key | Effect |
|---|---|---|
| Painting | Cmd held | Sample: a click takes the material under the pointer; releasing goes back to “Paint” |
| Painting | drag | Rectangle: to the right, the parts it holds; to the left, those it touches |
| Painting | Tab | Switch to the other choice of “Paint”, or else of the “Scope” |

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: 1a8e97a7cd89 -->
- A part's material is the one the “Parts list” reads; a material painted on a face does not
  change it.
- Outside the item open, a click paints nothing: “Outside the item being edited”.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: 85c3c4954b4e -->
- [Materials](materials.md): create and set the materials.
- [Sample Paint](sample.md): paint with a part's material.
