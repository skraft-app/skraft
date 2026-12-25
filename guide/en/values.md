<!-- src: 19143f6555aa -->
# Typing values

<!-- src: e8b474d30d9d -->
While you are using a tool, you can type a length, an angle or a number of copies without clicking
anywhere first. What you type appears in the “Measurements”, at the bottom right of the window, and
in the length bubbles of the preview. Press Enter to apply it. This page applies to every tool. The
page of each tool tells you which values it expects at each step.

<!-- src: 4ea8a0351d7d -->
![The base of a cuboid, with `600` typed for the first length and `@*2` for the second](../images/en/values-01-typing.png)

<!-- src: 4cb283c9fe92 -->
Before you start typing, the bubble with the thicker frame is the one that will be filled first.
Each bubble shows the value you type for it. If you type a calculation, its result appears there in
gray. Type a semicolon to move to the next bubble. Until you press Enter, the preview keeps
following the pointer.

<!-- src: 1be120ef5877 -->
## Numbers and units

<!-- src: 2c01d418a1d8 -->
A number on its own uses the unit of the document: `18`. You can also specify a unit: `18mm`,
`1.8cm`, `2m`, `3in` or `3"`, `2ft` or `2'`, `1'6"`, `1yd`. Angles are in degrees: `45` or `45°`.

<!-- src: 23b7947ecff3 -->
The decimal separator depends on your system. If it is a comma, you can type either `10,5` or `10.5`
for ten and a half.

<!-- src: 6355fa63c77a -->
## Several values

<!-- src: 44cb956eac87 -->
Some tools expect several values, such as the two sides of a base, or a base and its height.
Separate them with a semicolon. If your system uses a decimal point, as in `10.5`, you can also
separate them with a comma. The “Measurements” and the hints in the status bar then show commas.

<!-- src: ddd84cd67e26 -->
- `600;400` enters two values.
- `;400` leaves the first value empty, so it keeps its current value.
- `600=` repeats the value, like `600;600`. `50==` enters it three times.
- Extra values are ignored, without an error.

<!-- src: d69a8f2a7370 -->
## Calculations

<!-- src: c82606d1e056 -->
You can type a calculation instead of a value, with `+`, `-`, `*`, `/` and parentheses.

<!-- src: 1b70531b5ea5 -->
- `600-2*18` gives the length of a shelf between two uprights that are 18 mm thick.
- `@` is the current value, set by the pointer. For example, `@/2` is half of it, and `@+19` adds 19
  to it.
- `min(@; 300)` and `max(@; 300)` give the smaller or the larger of the values.
- `floor(@; 12; 15; 18; 22)` gives the largest of the values 12, 15, 18 and 22 that does not exceed
  the current value. Use it to get a thickness that is sold in stores. `ceil` gives the smallest
  value that is at least as large as the current value.

<!-- src: 65c4aa845cab -->
Units are checked: `2m*3` is accepted, but `2m*3m` is rejected.

<!-- src: 39b9d1e41b3a -->
## What some tools also accept

<!-- src: 0dd15992e28d -->
- A number followed by a letter, depending on the tool. For shapes, `3x` sets the “Offset” and `5r`
  sets the “Fillet”. For copies, `5x` sets the number of copies.
- A point. `[100;0;50]` gives its coordinates along the axes of whatever you have opened. For a
  move, `<100;0;50>` gives the offset from the starting point.

<!-- src: a12910a843d4 -->
## Changing a value afterward

<!-- src: 1927e229029b -->
Right after an operation, you can type another value to redo it with that value. The new result
replaces the previous one, and there is only one step to undo. This works after you move, rotate,
stretch, slice, trim, copy or distribute something, draw a shape, or edit a profile, and after you
place a guide or a section plane. Depending on the operation, you can type another distance, another
angle, or a number of copies after a copy. For a cuboid, a cylinder or a prism, type another height
or other dimensions. For a stretch, type another measurement. For a [profile](profile.md), type
another bulge, fillet or offset. For a [guide](measure.md), type another offset, and for a [section
plane](section.md), another depth. For [“Slice”](slice.md) and [“Trim”](trim.md), type another
distance or distribution. For [“Copy Along Line”](copy-line.md), [“Copy on Grid”](copy-grid.md) and
[“Distribute”](distribute.md), type another distance or number. You can keep doing this until you
start the tool again, do something else, select another part or press Esc. Any input that cannot
change the previous operation, such as the `3x` offset of a shape, goes to the tool as usual.

<!-- src: 98b034c59ed7 -->
[“Round”](round.md), [“Chamfer”](chamfer.md), [“Taper”](taper.md) and [“Panel”](paneling.md) work
differently. If you type a value when nothing is chosen, even right after pressing Enter, it sets
the radius, distance, angle or thickness of the next operation. It does not redo the previous one.

<!-- src: d6f1f9d3e532 -->
## Typing in fields

<!-- src: 289f46721d33 -->
You can type the same things in the fields of the tool's card, the “Entity Info” and the dialogs. In
the tool's card and the “Entity Info”, press Enter or click elsewhere to apply the value, or press
Esc to restore the previous one. Some fields have a `×` at the end. In a number field, click it to
restore the default value (2 mm for the radius of “Round”, or 0 if there is no default). In a name
field, click it to clear the name and type another.

<!-- src: 4d8b6601bd03 -->
## When your input is rejected

<!-- src: 4e7c62aa7dce -->
Nothing is applied, and a message tells you what is wrong. For example:

<!-- src: 5e770cff5a97 -->
- “division by zero”
- “incompatible units”: `2m*3m`
- “missing closing parenthesis”
- “min: at least two values are needed”: `min(8)`
- “floor: no value matches”: all the values you listed are larger than the current value.
