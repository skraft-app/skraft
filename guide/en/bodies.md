<!-- src: bc46ffc68199 -->
# Grouping and ungrouping

<!-- src: ea387e500d39 -->
An open part shows its bodies: its blanks and its machinings. The “Navigator” lists them under
the part. Here, a rail drilled with two holes: a blank and two machinings.

<!-- src: a9c88d263b9d -->
![The rail's bodies in the “Navigator”](../images/en/bodies-01-navigator.png)

<!-- src: beeee0a5dc6c -->
Bodies can be gathered into a **composition**: they move together, copy together, and a
machining in a composition takes material away only from the blanks of its composition.

<!-- src: 50c92dc781cd -->
1. In the open part, select the bodies to group: here the two holes, with a rectangle dragged to
   the right around them. It takes only what it holds whole: the holes, not the blank
   ([Selecting](select.md)).

<!-- src: a465d0ce02e6 -->
   ![The two holes taken by a rectangle, the blank left out](../images/en/bodies-07-window.png)

<!-- src: fa29bb0e01b0 -->
2. In the “Compose” tab, “Components” group, choose “Group” (shortcut G).

<!-- src: 82523e7b378d -->
   ![“Group” in the ribbon's “Components” group](../images/en/bodies-02-tool.png)

<!-- src: 1b449ab036b0 -->
The two holes now make a composition.

<!-- src: 533fb05c8be1 -->
![The composition in the “Navigator”](../images/en/bodies-03-grouped.png)

<!-- src: 977ec691447d -->
“Group” is the same command everywhere: outside a part, it gathers the selected parts into a
[module](modelling.md#grouping-the-parts-into-modules); on a sheet, the elements into a
[composition](annotate.md#compositions). “Ungroup”, next to it, undoes what “Group” did: a
selected composition gives its bodies back to the part, a module its parts. Both are also on
the right click, in the view, on what is selected ([A part's menu](view.md#a-parts-menu)).

<!-- src: 9a6bd73f3c01 -->
To take a single body out of a composition, open it with a double-click, then right-click the
body in the “Navigator” and choose “Move Out of Composition”. The body comes back to the part's
level.

<!-- src: 29b98740359c -->
![A hole taken out of the composition](../images/en/bodies-04-moved-out.png)

<!-- src: 5773854c29a6 -->
A composed machining that holds a machining of its own cannot be ungrouped: a pocket dug around
an island, for example. The inner machining spares material for the part; ungrouped, it would
remove some as the pocket does, and the shape would change. “Ungroup” is then greyed, and its
tooltip says why.

<!-- src: ba0c47ee2863 -->
![“Ungroup” greyed on a pocket that spares an island](../images/en/bodies-06-ungroup-refused.png)

<!-- src: cb68888b1235 -->
A round, a chamfer or a taper holds bodies too: those it changes. On a right click, “Remove the
Round” (“Remove the Chamfer”, “Remove the Taper”) takes it away and keeps them. “Erase the Branch”,
in the “Navigator”, erases instead the body with everything it holds; a composition offers it too.

<!-- src: 67afc8caedac -->
## Seeing a body from the “Navigator”

<!-- src: f7514eef818e -->
With the part closed, unfolding its row in the “Navigator” lists its bodies. Hovering one of them
draws it in the view, through the part: filled with the colour of what it is, red for a
machining, the part's material for a blank; its edges plain where they are seen, dashed where the
material hides them. A composition shows what it gives, a “Profile” only its outline.

<!-- src: 8043c51757fb -->
![A hole hovered in the “Navigator”, drawn through the rail](../images/en/bodies-05-hover.png)

<!-- src: 4e642cca463c -->
With the part open, its bodies are already drawn: hovering a row marks the body in the view.

<!-- src: ecb470ebcee0 -->
## Recognising a body that follows

<!-- src: 898ed18ade6f -->
Some bodies are not changed where they are: they follow something else. With the part open, their
edges are dashed; in the “Navigator”, their sign carries a padlock. The colour and the icon say what
they follow:

<!-- src: 5adb5acb4b9b -->
- **purple, a generated body**: [Panel](paneling.md), [Slice](slice.md) or [Trim](trim.md) made it
  from a source part. Unfolding its row shows that source, on a purple background: changing it makes
  every part that comes from it again. Its icon is the tool's, with a single piece filled; hovering
  the row says how many parts come from the source;
- **green, an imprint**: [Imprint](imprint.md) hollowed it to the shape of another part of the
  model. That part is the one to change.

<!-- src: ce7b4652cbe9 -->
![A panel in the “Navigator”, its source unfolded](../images/en/paneling-07-navigator.png)

<!-- src: 007f1f4708b0 -->
In the view, a tag of the same colour, tied to it by a line, points out each of these bodies:

<!-- src: 5e35979e1a6d -->
![An open panel, its purple tag](../images/en/paneling-08-tag.png)

<!-- src: abbdc0c2e75a -->
- hovering it lights up the body and says what it follows;
- clicking it selects the body, Shift adds it to the selection or takes it out;
- a right click opens its menu, with “Break the Link” for an imprint, “Detach” for a generated body.

<!-- src: e7109f4f832d -->
The tags go away as soon as another tool than “Select” is taken.
