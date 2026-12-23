<!-- src: 95a41a83f33a -->
# Imprint

<!-- src: 7b7c0c116ee9 -->
“Imprint” hollows in a part the shape of another going through it, and keeps the link: when the
part imprinting moves or changes, the imprint follows. It is the way to make a housing, a groove
or a mortise that stays right. The part **A** is the one hollowed, the part **B** the one whose
shape is imprinted.

<!-- src: aab31af6e6e6 -->
Here, a shelf going 10 into an upright.

<!-- src: f426e863e1d6 -->
1. In the “Compose” tab, “Components” group, choose “Imprint”.

<!-- src: 15ce62d9399e -->
   ![“Imprint” in the ribbon's “Components” group](../images/en/imprint-01-tool.png)

<!-- src: 1a2887450a1d -->
2. Click the part A gone through: the upright.
3. Click the part B imprinting its shape: the shelf.
4. A window says what will be done, and lets you leave some play around (“Opening clearance”)
   and at the bottom (“Depth clearance”). Click “Imprint”.

<!-- src: 5e85d062e395 -->
   ![The “Imprint” window](../images/en/imprint-02-dialog.png)

<!-- src: ab0b7ad573fc -->
The upright now has a housing, seen here with the shelf hidden:

<!-- src: 8af81cd44d59 -->
![The shelf's housing in the upright](../images/en/imprint-03-housing.png)

<!-- src: 76149fcfa004 -->
If the shelf is moved up 100, its housing moves up with it:

<!-- src: 0bacb719838c -->
![The housing followed the shelf](../images/en/imprint-04-moved.png)

<!-- src: 8b2920548cc3 -->
The housing is a linked machining: it is not changed directly, it follows the shelf. In the
“Navigator”, both ends of the link carry the tool's icon, in green: on the left of the name in the
housing's row, whose sign is padlocked; on the right in the shelf's. A number beside the latter says
how many instances it hollows, from two up.

<!-- src: e648e89de338 -->
![The housing and the shelf in the “Navigator”](../images/en/imprint-05-navigator.png)

<!-- src: 2827da40a26e -->
When the upright is open, the housing is dashed, and a green tag points it out
([Recognising a body that follows](bodies.md#recognising-a-body-that-follows)).

<!-- src: 32a43f441c4a -->
![The upright open, the imprint's tag](../images/en/imprint-06-tag.png)

<!-- src: 6ab0bd57c284 -->
To make the housing independent, right-click:

<!-- src: 513bbf96977f -->
- its row or its tag, “Break the Link”: it becomes an ordinary machining;
- the shelf's row, “Break the Links”: all the machinings it hollowed become so, except those that
  another part hollows too.

<!-- src: f8878edc8ad9 -->
The shapes stay as they are.

<!-- src: 3a66363b15b9 -->
To hollow a shape once and for all, with no link, use [Subtract](difference.md) with “Keep B”
instead.

<!-- src: af1b7967e28a -->
## Good to know

<!-- src: e5b575163152 -->
- “Imprint” takes whole parts: the tool is not available in an open part, where only bodies
  are taken.
