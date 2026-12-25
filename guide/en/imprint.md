<!-- src: 95a41a83f33a -->
# Imprint

<!-- src: 7b7c0c116ee9 -->
When one part goes into another, “Imprint” hollows out the shape of the first in the second and
keeps the two linked. If the part that makes the imprint moves or changes, the imprint follows. Use
it for a housing, a groove or a mortise that always fits. Part **A** is the part that is hollowed
out, and part **B** is the part whose shape is imprinted.

<!-- src: aab31af6e6e6 -->
In this example, a shelf goes 10 mm into an upright.

<!-- src: f426e863e1d6 -->
1. In the “Compose” tab, “Components” group, choose “Imprint”.

<!-- src: 15ce62d9399e -->
   ![“Imprint” in the ribbon's “Components” group](../images/en/imprint-01-tool.png)

<!-- src: 1a2887450a1d -->
2. Click part A, which the other part goes into: the upright.
3. Click part B, whose shape is imprinted: the shelf.
4. A dialog tells you what will be done. You can leave some clearance around the part (“Opening
   clearance”) and at the bottom (“Depth clearance”). Click “Imprint”.

<!-- src: 5e85d062e395 -->
   ![The “Imprint” dialog](../images/en/imprint-02-dialog.png)

<!-- src: ab0b7ad573fc -->
The upright now has a housing, which you can see here with the shelf hidden:

<!-- src: 8af81cd44d59 -->
![The housing for the shelf in the upright](../images/en/imprint-03-housing.png)

<!-- src: 76149fcfa004 -->
If you move the shelf up by 100 mm, its housing moves with it:

<!-- src: 0bacb719838c -->
![The housing has followed the shelf](../images/en/imprint-04-moved.png)

<!-- src: 8b2920548cc3 -->
The housing is a linked machining: you cannot edit it directly, because it follows the shelf. In the
“Navigator”, the tool's icon appears in green at both ends of the link. In the row of the housing,
it is on the left of the name, and there is a padlock on the symbol at the end of the row. In the
row of the shelf, it is on the right. If the shelf hollows out two or more instances, their number
appears next to that icon.

<!-- src: e648e89de338 -->
![The housing and the shelf in the “Navigator”](../images/en/imprint-05-navigator.png)

<!-- src: 2827da40a26e -->
When you open the upright, the edges of the housing are dashed, and a green tag points to it
([Recognizing a body that follows](bodies.md#recognizing-a-body-that-follows)).

<!-- src: 32a43f441c4a -->
![The upright is open, with the tag of the imprint](../images/en/imprint-06-tag.png)

<!-- src: 6ab0bd57c284 -->
To make the housing independent, right-click one of these:

<!-- src: 513bbf96977f -->
- The row or the tag of the housing, then choose “Break the Link”. The housing becomes an ordinary
  machining.
- The row of the shelf, then choose “Break the Links”. All the machinings it hollowed out become
  ordinary machinings, except those that another part hollows out too.

<!-- src: f8878edc8ad9 -->
The shapes do not change.

<!-- src: 3a66363b15b9 -->
To hollow out a shape once and for all, without a link, use [Subtract](difference.md) with “Keep B”
instead.

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: e5b575163152 -->
- “Imprint” works on whole parts. The tool is not available while a part is open, because you can
  only select its bodies.
