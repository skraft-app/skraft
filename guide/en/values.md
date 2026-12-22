<!-- src: 19143f6555aa -->
# Typing values

<!-- src: e8b474d30d9d -->
While a tool is at work, a length, an angle or a number of copies is typed on the keyboard,
without clicking anywhere. What you type is written in the “Measurements”, at the bottom right
of the window, and in the preview's length bubbles; Enter applies it. What follows holds for
every tool; each one's page says what it expects at each step.

<!-- src: 4ea8a0351d7d -->
![A cuboid's base: `600` typed for the first length, `@*2` for the second](../images/en/values-01-typing.png)

<!-- src: 4cb283c9fe92 -->
Before you type anything, the bubble with the thicker frame is the one your typing fills first.
Each bubble shows the value typed for it, and a calculation shows its result there, in grey.
The semicolon moves on to the next bubble. Until you press Enter, the preview still follows the
mouse.

<!-- src: 1be120ef5877 -->
## Numbers and units

<!-- src: 2c01d418a1d8 -->
A bare number is in the document's unit: `18`. You can give another one: `18mm`, `1.8cm`,
`2m`, `3in` or `3"`, `2ft` or `2'`, `1'6"`, `1yd`. Angles are in degrees: `45` or `45°`.

<!-- src: 23b7947ecff3 -->
The decimal separator follows the system: where it is a comma, `10,5` and `10.5` both read ten
and a half.

<!-- src: 6355fa63c77a -->
## Several values

<!-- src: 44cb956eac87 -->
When the tool expects several values (the two sides of a base, a base and its height), you
separate them with a semicolon (on a system that writes `10.5`, the comma separates them too, and
it is the one the measurements box and the status bar's hints show):

<!-- src: ddd84cd67e26 -->
- `600;400`: two values;
- `;400`: an empty place keeps the current value, here the first one;
- `600=`: the equals sign repeats the value, `600;600`; `50==` makes three of it;
- values in excess are left out, with no error.

<!-- src: d69a8f2a7370 -->
## Calculations

<!-- src: c82606d1e056 -->
A value can be a calculation: `+`, `-`, `*`, `/` and parentheses.

<!-- src: 1b70531b5ea5 -->
- `600-2*18`: a shelf between two uprights 18 thick;
- `@` is the current value, the one the mouse gives: `@/2` for its half, `@+19`;
- `min(@; 300)` and `max(@; 300)`: the smaller or the larger of the values;
- `floor(@; 12; 15; 18; 22)`: the largest of the values 12, 15, 18 and 22 not over the current
  value, to land on a thickness sold in shops; `ceil` takes the smallest one that reaches it.

<!-- src: 65c4aa845cab -->
Units are checked: `2m*3` reads, `2m*3m` is refused.

<!-- src: 39b9d1e41b3a -->
## What some tools take besides

<!-- src: 0dd15992e28d -->
- A letter after the number, depending on the tool: the shapes' “Offset” `3x` and “Fillet”
  `5r`, a number of copies `5x` for the copies.
- A point: `[100;0;50]` gives its coordinates in the axes of the context open; `<100;0;50>` the
  offset from the starting point, for a move.

<!-- src: a12910a843d4 -->
## Correcting afterwards

<!-- src: 1927e229029b -->
Right after a move, a rotation, a shape drawn, a stretch, a gesture on a profile, a guide, a
section plane, a slice, a cut, copies or a distribution, a value typed makes the operation again
with it, in place of the one before: another distance, another angle, a number of copies after a
copy, another height or other dimensions for a cuboid, a cylinder or a prism, another measure for
a stretch, another bulge, fillet or offset for a [profile](profile.md), another offset for a
[guide](measure.md), another depth for a [section plane](section.md), another distance or
distribution for [“Slice”](slice.md) and [“Trim”](trim.md), another distance or another number
for [“Copy Along Line”](copy-line.md), [“Copy on Grid”](copy-grid.md) and
[“Distribute”](distribute.md). There is a single step to undo. This holds as long as the tool has
not started again, nothing else has been done and no other part is selected; Esc ends it. What
the tool does not take back, such as a shape's `3x` offset, goes to the tool as usual.

<!-- src: 98b034c59ed7 -->
Except in [“Round”](round.md), [“Chamfer”](chamfer.md), [“Taper”](taper.md) and
[“Panel”](paneling.md): a value typed with nothing chosen, even right after Enter, sets the next
operation (the radius, the distance, the angle, the thickness); it does not redo the one before.

<!-- src: d6f1f9d3e532 -->
## In the fields

<!-- src: 3e7a18f1cb81 -->
The fields of the tool's card, of the “Entity Info” and of the windows take the same entries. In
the tool's card and the “Entity Info”, Enter or a click elsewhere applies the value; Esc puts
back the one before. The `×` at a field's end, when it has one, goes back to it in one click: a
number takes its starting value again (2 mm for “Round”'s radius, 0 when it has none), a name is
emptied to type another.

<!-- src: 4d8b6601bd03 -->
## When what you type is refused

<!-- src: 4e7c62aa7dce -->
Nothing is applied, and a message says what is wrong, for instance:

<!-- src: 5e770cff5a97 -->
- “division by zero”;
- “incompatible units”: `2m*3m`;
- “missing closing parenthesis”;
- “min: at least two values”: `min(8)`;
- “floor: no value fits”: none of the values offered falls under the current value.
