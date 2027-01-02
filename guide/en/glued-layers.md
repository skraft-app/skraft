<!-- src: 170377ebf98e -->
# Gluing up a part in layers

<!-- src: 2c82026916db -->
To make a 36 mm top from two 18 mm sheets, draw the top 36 mm thick and type `2` in “Number of
layers”. The list then shows what you need to cut:

<!-- src: 0f8554175797 -->
- **The thickness is that of one layer**: the part joins the group of the 18 mm sheets.
- **“Qty” counts the pieces**: 2 for one top, 4 for two. A blue asterisk reminds you that this
  number is calculated. Hover over it to see the details.
- **The allowances are added to each piece.**

<!-- src: d1bd86777ec8 -->
“Number of layers” is in [the part's properties](edit-part.md), on the “Cutting options” page.

<!-- src: 0daa2c978eae -->
![In the list, the top gives two pieces of 18 mm, in the same group as the sides](../images/en/parts-22-cutting-list.png)

<!-- src: 78c9e8c93523 -->
The icon used in the dialog also marks the part, after its name and in the cutting diagram.

<!-- src: 87c49a0ebc15 -->
**A bent part** can be made this way, from several thin layers glued over a form. The layer on the
outside of the bend is the longest. All the layers are cut to that length, and you trim them flush
after gluing.

<!-- src: d2835944be16 -->
**In the cutting diagram and its files**, a piece only has the cutouts that go all the way through
the part. A groove or hole that stops inside the thickness is made once the layers are glued up, and
a red triangle reminds you of it. The layers of a bent part are plain rectangles.
