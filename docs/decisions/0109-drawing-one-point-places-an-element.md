# Drawing: one point of an element places it

- Status: accepted (2027-01-02; built)
- Design: [Drawing](../ui/drawing.md#the-point-an-element-is-held-by)
- Extends [0049](0049-drawing-a-tree-of-presentations-and-definitions.md)

## Context

A view centered on an A0 sheet was no longer centered once the sheet became an A4: elements are placed
in millimeters from the bottom left corner. Only an occurrence could follow another corner of the paper. An element
also changes size without being touched: the model grows, a field takes a longer value, a parts list gains a row. Each
kind then grew its own way, whatever the user had aligned.

## Decision

- **One point of an element's box**, out of nine, gives its position, goes on the grid, and stays in place when its
  size changes.
- **Any element with a place of its own can be anchored** by it to the same point of the paper.
- **Automatic is the default**: the element keeps its share of the sheet's free space, and its usual point is the one
  held.
- **X and Y are measured from that point of the paper, going into it**, in automatic as well, and in a composition too.
- **Scales never change** with the paper.
- **The grid does not depend on the point**: it starts at the bottom left corner for every element.
- **The moves that follow from a change are not steps**: undoing the change undoes them.

## Alternatives considered

- **Coordinates as ratios of the sheet**: sizes are in millimeters and would not follow, so gaps would change, and
  an exact distance could no longer be typed.
- **X and Y always from the bottom left corner** (built first): placing something 10 mm from another corner took a
  calculation, and contradicted the line drawn to that corner.
- **X and Y in a composition's own axes** (built first): nothing shows their origin.
- **« Centré » on a text**, beside the anchor: it said one case of the same thing.
- **An occurrence always held by its point**, its content edited included (built first): on leaving the composition, what
  the user had just placed moved.

## Consequences

- The same composition placed twice shows different X and Y for the same element, depending on the occurrence entered.
- An element's place in the file may be behind the model until the document is opened again: it is worked out from the
  size kept with it.
