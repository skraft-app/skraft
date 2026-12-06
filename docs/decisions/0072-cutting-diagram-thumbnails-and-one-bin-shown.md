# A cutting diagram shows its bins as thumbnails beside the one chosen

- Status: accepted (2026-12-03; built; amended 2026-12-03: the parts not placed shown, the
  solvers giving a partial solution)
- Design: [Parts list](../ui/parts-list.md#a-groups-cutting-diagram), [Interface](../ui/interface.md#widgets)

## Context

A group's cutting diagram ([0066](0066-cutting-plans-in-the-parts-list.md)) stacked, as
OpenCutList's, its summary and then every sheet or bar, one under the other, in one scroll. With a
few sheets, no overview: the sheets compare only by scrolling back and forth, the summary scrolls
away, and a sheet's parts are read off its drawing only. OpenCutList's summary also tells the
stock used and left, which a line of figures over the sheets could not hold.

## Decision

- **Master and detail**: a column of thumbnails on the left — the summary's tile first, then one
  per layout, identical sheets or bars once with their « ×n » on the tile's corner, their number
  and efficiency under it —, and what is chosen, large, on the right. The arrows go from one to
  the next while the pointer is over the diagram. Under a width (480 pt) the thumbnails go to a
  strip on top. Sheets and bars alike.
- **The summary is a tile, then a page**: its tile, opened first, says the efficiency and how many
  sheets or bars; chosen, the large column holds the stock (each format and offcut: available,
  used, left), the figures, and the parts not placed when there are some. No band over the
  diagram: it drew the eye away from the sheets.
- **One scale for every bin**, the thumbnails' and the large one's: the longest stock across the
  room, the widest (a sheet higher than long too) at most as high as the room; a narrower bin
  centred. Their sizes compare at a glance, as before in the stack.
- **A bin shown large** has its size outside it on the origin's sides (OpenCutList's), its name
  and efficiency under it (one under the other when both do not fit), then its parts: the parts
  list's table, its quantities on one bin, a row hovered lighting its pieces on the drawing and
  in the 3D view.
- **Tables as the parts list's**: the stock, the figures, the parts not placed and a bin's parts
  are all drawn as the list's blocks (borders, headers), without the category's band.

## Alternatives

- **The stack kept, with a fixed summary on top or at the bottom**: the overview still a scroll;
  tried, the summary's dark band drew the eye.
- **A scale per bin, each fitting the room**: a larger drawing of a small offcut, but the sizes no
  longer compare from one bin to the next.
- **A line of key figures always shown, the full summary behind a « Détails »**: two places for
  the same figures.

## Consequences

- The tile's outline and its « ×n » moved from the catalog cards to the kit (`tile_outline`,
  `count_badge`), the catalog's and the diagram's tiles alike.
- The parts list's block table serves a bin's parts too (`pieces_block`), with handles of its own
  (`parts_list_diagram_row:<component>`…); `text_table` draws a table of texts the same way.
- Parts not placed are the solvers' (`skraft_packing::unplaced`: the copies asked less those
  laid, with why), since they place what a stock too small holds rather than fail
  (`NotEnoughStock` gone, amended 2026-12-03).
