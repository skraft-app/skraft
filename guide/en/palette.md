<!-- src: eb2c4ff88356 -->
# The command palette

<!-- src: 876052e3ca94 -->
The “Command Palette” finds any command of Skraft by its name: a tool, a view, a panel, or a
command that has no button in the ribbon. When you no longer know where a command is, type it.

<!-- src: 8a5a1fdf8932 -->
## Opening it

<!-- src: 4ab855152838 -->
- ⌘K on Mac, Ctrl+K elsewhere;
- or click the “Command” field of the title bar, at the top right.

<!-- src: fe172f613546 -->
![The palette open: the commands sorted by menu, their shortcuts on the right](../images/en/palette-01-open.png)

<!-- src: 095d02b3b5c8 -->
It lists the commands sorted by menu: “File”, “Edit”, “View”, “Tools”, “Solids”. On the right of
each, its keyboard shortcut when it has one. Only the commands possible at that moment are
there: those of the workspace shown, and those that have something to act on (“Cut” needs a
selection).

<!-- src: dec25e44625d -->
## Searching

<!-- src: 3cb43c3cdbd6 -->
Type a few letters of its name: the list keeps only the commands whose name holds every word
typed, in any order. Accents and capitals do not count: `panel` finds “Entity Info Panel”,
“Navigator Panel” and the other panels.

<!-- src: 332e7db503b9 -->
!["panel" typed: the commands that show or hide the panels](../images/en/palette-02-search.png)

<!-- src: 3eea49f3491d -->
You can also type a shortcut to find its command: `e`, `⇧⌘Z`, or `shift+cmd+z` (the keys in any
order, by their name or their symbol). The commands that have this shortcut come first, under
“Shortcut”, then those whose name contains what is typed.

<!-- src: 6ba32debb587 -->
The workspaces are there too, under “View”: “Modeling”, “Parts list” and “Drawing” take the
document shown there, as the menu on the left of the ribbon does.

<!-- src: fdde4d8b0cfb -->
## Running a command

<!-- src: 4efa4a6cf5b1 -->
- ↑ and ↓ pick a row, Enter runs the command picked; the first one is picked beforehand, so
  Enter alone runs the best match;
- or click the row;
- Escape, a click beside it or ⌘K (Ctrl+K) again closes the palette without running anything.

<!-- src: 99a6c2a8418f -->
## Shortcuts

<!-- src: 359f6828a8a8 -->
The shortcut shown on the right of a command is changed in the “Preferences”, “Shortcuts” tab:
click the command, then type the new shortcut. Its search finds, as the palette does, a command
by its name or by its shortcut; the workspaces have no shortcut to begin with, you can give them
one: it then shows on the right of the workspace in its menu, on the left of the ribbon.
