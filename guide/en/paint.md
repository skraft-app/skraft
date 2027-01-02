<!-- src: 5833048d4c9c -->
# Paint

<!-- src: 0d62eb56bdc1 -->
“Paint” applies the material selected in the “Materials” panel to your parts. It can be the material
a part is made of, a covering glued to a face, or a finish.

<!-- src: 7403aedc26bc -->
Where: “Build” tab, “Appearance” group. Shortcut: B.

<!-- src: c1c2736dcbb4 -->
## Step by step

<!-- src: d77182913c85 -->
1. In the “Materials” panel, click the tile of a material to select it (see
   [Materials](materials.md)).

<!-- src: 978e0a60eaf9 -->
   ![The material selected in the “Materials” panel](../images/en/paint-02-material.png)

<!-- src: ca4985ceaf82 -->
2. Choose “Paint”.

<!-- src: dbd7d775c452 -->
   ![“Paint” in the “Appearance” group of the ribbon](../images/en/paint-03-tool.png)

<!-- src: 0307a2260ade -->
3. Click the parts you want to paint.

<!-- src: 7d9670cbe278 -->
   ![The painted tabletop](../images/en/paint-04-painted.png)

<!-- src: 03d19533b520 -->
What you paint with a click depends on the tab the material is in:

<!-- src: 318e1e7a08bb -->
- A “Material” applies to whole parts. Click a part to paint it, or a module to paint all its parts.
  If the part you click is in the selection, the whole selection is painted.
- A “Covering” applies to the face you click, on every instance of the part.
- A “Finish” can apply to either. The “Selection” option then offers “Faces” in addition to “Context” and
  “Parts”.

<!-- src: a63c99168263 -->
To remove the material from a part, select “None” in the panel, then click the part.

<!-- src: 8638e33fd08a -->
## Typing dimensions

<!-- src: 10fa14a771b2 -->
You cannot type values with “Paint”. You do everything by clicking.

<!-- src: a6b0c2d92780 -->
## Options

<!-- src: 7ccc7169c6ff -->
The options are in the tool's cards, below the ribbon. Skraft remembers them for the next time you
use the tool.

<!-- src: 28a7099b3aa4 -->
![The options of “Paint”, numbered as in the list below](../images/en/paint-05-options.png)

<!-- src: 204ce59a363f -->
1. **“Selection”: “Context”**: click to paint the part or module under the pointer, at the level you
   are working in.
2. **“Selection”: “Parts”**: click to paint the part under the pointer, however deeply it is nested.
3. **“Scope”: “All Instances”**: the material is applied to the part itself, and therefore to all
   its instances. Hover over a part that has copies to see how many instances there are.
4. **“Scope”: “This One”**: only the instances you paint change. They become a separate part.

<!-- src: 21593713cfeb -->
With a “Finish”, “Selection” has a third choice, “Faces”: click to paint the face under the pointer.
“Scope” is grayed out if the part has only one instance. It is also grayed out when you paint faces,
because a face is always painted on every instance of its part.

<!-- src: 033ee144f2c9 -->
## Keys

<!-- src: f727f17f62bf -->
The alternate key is Cmd on a Mac and Alt on other systems.

<!-- src: 2a7b5b8adb40 -->
| Step | Key | Effect |
|---|---|---|
| Painting | Hold Cmd | Sample: click to pick up the material under the pointer. Release the key to return to “Paint” |
| Painting | Drag | Draw a rectangle: to the right, it paints the parts entirely inside it; to the left, every part it touches |
| Painting with a “Finish” | Tab | Switch from “Context” to “Parts”, then to “Faces” |
| Painting with any other material | Tab | Switch to the other “Scope” or, if “Scope” is grayed out, to the other “Selection” |

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: 1a8e97a7cd89 -->
- The “Parts list” uses the material of the part. Painting a face does not change it.
- You cannot paint anything outside the item you have opened. If you try, Skraft tells you: “Outside
  the item you are editing”.

<!-- src: 77c43a270dc4 -->
## See also

<!-- src: 85c3c4954b4e -->
- [Materials](materials.md): create and edit materials.
- [Sample Paint](sample.md): paint with the material of an existing part.
