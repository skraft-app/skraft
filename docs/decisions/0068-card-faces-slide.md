# A card's face slides over another, its title bar included

- Status: accepted (2026-12-02; built for the parts list's plan)
- Design: [Interface](../ui/interface.md#widgets), [Parts list](../ui/parts-list.md#a-groups-cutting-plan)

## Context

A group's cutting plan slid over the parts list ([0066](0066-cutting-plans-in-the-parts-list.md))
under the card's title bar, « Liste des pièces », its own way back, title and « Relancer » on a
row at the top of the plan: two title rows, the card's saying what was no longer shown. The plan
is to read as a page of its own, as OpenCutList's slides, with its box again and a way back in
its title bar; the list and the plan always the same size.

## Decision

- **One card, two faces**: what slides is a whole face of the card, title bar included; the
  card's frame, its size and place stay. The face over the list has its title bar (« Calepinage ·
  CP Bouleau / 18 »), its tools at the right end (« Calepinage… », its box again, then
  « Fermer »), then the plan.
- **In the kit**: `kit::widgets::card_slide` draws a card's two faces (`Face::Under`,
  `Face::Over`), the one over sliding in from the right in 0.2 s and out, both drawn meanwhile,
  the card's corners kept; `card_title` (moved from the app's layout) draws a card's title bar
  within what is shown, tools laid from its right end, the title cut with « … » before them.
- **The card's header stays the card's**: risen from the bottom on a phone, it is dragged and
  tapped whatever the face, its chevron drawn over both; the face's tools keep its room.

## Alternatives

- **A second card over the first**, in an area of its own at the same place: the same look, but
  the two sizes kept equal frame after frame, the phone's risen card's header repeated, two
  frames and shadows over each other while sliding. Worth it only for a plan living apart
  (detached, another column), which is not asked.
- **The slide kept in the parts list**, the card's title bar drawn by the face: the same
  result, but for this card alone; the kit's widget serves the next one (a material's detail
  over the materials, as OpenCutList's).

## Consequences

- `title_bar` of the app's layout became the kit's `card_title`; the side panels draw theirs
  with it, without tools.
- « ‹ Liste » became « Fermer », at the bar's right end (`parts_list_plan:close`, was
  `:back`); « Relancer » became « Calepinage… » (`parts_list_plan:again`), the text of the
  block's button and of the box's, which ends without « … » (« Calculer » before).
- One face over another only: a stack deeper than two is not needed yet.
