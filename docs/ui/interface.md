---
status: built
code: [apps/skraft/src/dialogs/about.rs, apps/skraft/src/app.rs, apps/skraft/src/app/, apps/skraft/src/window/dock.rs, apps/skraft/src/workspaces/common/cards.rs, apps/skraft/src/workspaces/common/cards/, apps/skraft/src/kit/widgets.rs, apps/skraft/src/kit/widgets/, apps/skraft/src/kit/style.rs, apps/skraft/src/window/toasts.rs, apps/skraft/src/prefs.rs, apps/skraft/src/kit/icons.rs, crates/tools/src/tools/mod.rs, crates/tools/src/editor/selection.rs]
---

# Application interface

The application window around the 3D view: the floating cards (navigator, entity info,
materials, tool option bar), the toasts, the shortcuts, the two levels of settings and the
tool option bar's contract with the tools. The title bar, the ribbon, the view bar and the file
tabs have pages of their own.

## Layout

On a phone's screen the window takes the compact arrangement instead: [Touch screens](touch.md#the-compact-arrangement).

- Title bar at the top ([Title bar and native menus](title-bar.md)), status bar at the bottom
  with the measurements box (VCB) on the right; in between, the **3D view takes the whole
  width** and the panels **float over it** (anchored cards): **the ribbon at the top**, the
  workspace switcher at its left end, between the docked columns or above them when it does not
  fit there ([Workspaces and ribbon](ribbon.md#layout)), the context card and the tool option bar
  under the ribbon ([Context card](#context-card)), the view bar along the left or right edge,
  centered on the view's height ([View bar](view-bar.md));
  **Entity info**, **Materials**, **Navigator** and **Library**
  ([Components library](components-library.md), closed at first) are four cards docked in two columns, one
  per edge of the view (`dock.rs`), over the view's whole height — under the ribbon when it is
  above them. A card's header (a title bar in the
  headers' fill, a line under it, its title semibold, its chevron at the right end) folds it
  (click) or moves it (drag: it follows the pointer and drops into the column of the nearer
  edge, where a bar shows the insertion point); the commands `view.entity_info`,
  `view.materials`, `view.navigator` (on a sheet, the drawing's tree:
  docs/ui/drawing.md#navigator), `view.library` (on a sheet, the compositions:
  docs/ui/drawing.md#the-compositions-card) (command palette, shortcuts) close or show each one
  (`PanelId::command`). A card keeps the height given by dragging its bottom edge, except the
  last unfolded list of its column (Materials, Navigator or Library; never Entity info, which would only
  grow empty: `PanelId::fills`), which fills the height left. Without a height
  given, a list has its default one and Entity info follows its content (`Card::own_height`): it
  grows to the tallest one shown since the app started, past 280 points only where the filling
  card keeps some rows (`FILLER_ROOM`), and never shrinks by itself. **Why:** following each
  selection both ways, the cards under it would jump at each click; growing whatever the room, in
  a window 800 points high, it left the navigator a single row. A double click on the bottom edge
  gives a card its own height again, Entity info's fitted to what it shows then, over the
  filling card's rows if need be (`Card::fit`): from there it still grows; only a drag fixes its
  height. A card keeps a least height, more
  for one opening on tabs and a search (Materials, Library: room for them and some of the list,
  `TABBED_MIN`); its body is cut at its bottom, never growing over what is under it (the status
  bar), and no line separates its title from its tabs, whose band goes on from the title's; the inner edge sets the column's
  width (`dock::COLUMN_WIDTH` 270 pt by default, `COLUMN_MIN_WIDTH` 200 at least; double click:
  default). Order, columns, sizes, folded and closed cards are kept in the preferences
  (`panels`, per workspace: [Workspaces](workspaces.md#panels)), written once the pointer is
  released. Opening or resizing a panel therefore
  never resizes the view; zoom extents frames the area left free.
- The viewport is the image of `render`'s off-screen target, registered as an egui texture;
  rendering is submitted during `update`, before egui paints.
- Wheel ("line" units) = zoom; trackpad scroll ("point" units) = orbit, Shift = pan (the
  navigation style's trackpad gestures, [Navigation styles](navigation-styles.md)); pinch =
  zoom; fingers on a touch screen: [Touch screens](touch.md). Browsers report wheel and trackpad both in pixels: `web/wheel.js` tells them apart, by
  `wheelDeltaY` in Chrome, by how a gesture starts in Safari (a wheel's first event is exactly
  4 px), and hands a wheel on in lines. Copy modifier: Option on macOS, Ctrl elsewhere (short
  tap = toggle, [Interaction](../tools/interaction.md)).

## Navigator

- **A search field** at its top, over the whole width, shared with the library: the
  tree filtered to the rows matching a name, and the rows above them
  ([Components library: search](components-library.md#search)).
- **A row dragged** carries a translucent copy of itself under the pointer, in the model's tree as
  in the drawing's (`widgets::paint_drag_ghost`): its icon, its name, « +n » for what goes with it.
  Brought within a row's height of the list's top or bottom, or past them over the card's width,
  it scrolls the list, the faster the deeper, up to 20 rows a second (`widgets::drag_scroll`);
  held 0.7 s over a folded row, it unfolds it, whether that row takes it or only what it holds
  may (`widgets::tree_line`, never the row dragged). *Why*: a target out of view or folded away
  is reached without letting go — on a trackpad, scrolling during a drag took a three-finger
  gesture the system kept for itself.
  A finger picks it up by a long press, then a move, its drag scrolling the list
  (`kit::touch::drag_source`, [Touch screens](touch.md#lists)).
- **A right-click on a navigator row opens its menu**, the object's menu of the view
  ([Interaction](../tools/interaction.md#object-menu)) with two entries of its own: « Zoom
  sélection » first ([Navigation styles](navigation-styles.md#zoom-selection)), then, after
  « Masquer » / « Afficher », « Renommer » (the field a double-click opens; on a row with an
  occurrence name, « Renommer l'exemplaire » and « Renommer la définition »); then on a body
  « Sortir de la composition » (« Sortir de la pièce » at the part's root), « Rompre le lien »
  on a linked one, « Détacher » on a generated one; on a part off its linked machining, « Replacer », « Amener l'usinage ici »,
  « Séparer » ([Links](../model/bodies.md#links)); then « Grouper » from two things, « Aplatir »
  on a composition or a part with a tree, « Dégrouper » on a module or a composition,
  « Effacer » (« Effacer la branche » on a body holding others). Separators set these groups apart. Opening it changes nothing; its row stays
  highlighted while it is open. Its commands act on the whole selection when the row is in it,
  else on the row alone, chosen as a click would.
- **A body row hovered while its part is closed** (a body, a composition, a node, its
  « Profil ») draws what it computes in the view, through its part
  ([A body hovered in the navigator](../render/look.md#a-body-hovered-in-the-navigator)); its
  part open, it marks its body as the view's hover does.
- **The navigator** (« Navigateur », `PanelId::Navigator`; `outliner` read in layouts saved
  before) shows the workspace's tree: the model's here, the drawing's on a sheet. Its rows span the whole list
  (`tree_row`): the hover and the selection fill the line edge to edge, indent and buttons
  included, a click anywhere on it but on its buttons (fold, eye, sign) choosing it; a part's
  bodies lie on a band of their own (`Band::Bodies`: the card's colour a shade towards the text;
  white in the light theme), a generator's source on a violet one (`Band::Source`), the tree of modules and parts on the card's, the band and the
  hover reaching the card's border across its margin (`style::CARD_MARGIN`). Before a
  part's name, its material then its finish, a swatch each (`materials::paint_material`,
  as the « Matières » card and the material fields draw it), then, when faces carry a covering
  or a finish of their own, a swatch cut across (the most used of them in its lower half,
  all named in its tooltip). Left of an occurrence's eye, a short line, then its marks: « Empreindre »'s
  on a part shaping others, in the links' green, how many from two
  ([Links](../model/bodies.md#links)); its generator's tool's, one piece filled, on a part one made, in violet (its tip
  naming the source, [Generators](../model/generators.md#in-the-navigator)); then, in the info ink
  (`info_mark`, the parts list's blue: what is told apart from what is clicked), a component's source when not « Fabriqué » (`icons::BOUGHT`, a tag; `icons::EXISTING`, a
  wall; its tooltip naming it, [Parts list](parts-list.md#rows)). The tree follows
  the path being edited down to its end: a part's bodies under it (a single one too), a composition's
  under it, and under a body with a profile (an extrusion, a revolution) its « Profil »
  (`icons::PROFILE`, a square with a handle at each corner), a click editing it (`Action::EditProfile`, `Editor::edit_body_profile`:
  its part and composition opened, the tool « Profil » on it). Only the deepest step of the path is
  marked selected: a body selected, not its part; its profile edited (`Editor::profile_body`,
  from `Tool::profile_body`), its « Profil » row, not the body nor the part — its body
  unfolded; the entity info then shows the profile (its body, its corners). A body row shows
  its nature's icon, not its tool's: an extrusion `icons::EXTRUSION` (an ISO square, a vertical
  arrow from its centre), a revolution `icons::REVOLUTION` (a profile standing on its dashed
  axis, an ISO circular arrow around it) — the tools « Prisme » and « Tournage » keep theirs; a
  free solid `icons::SOLID` (an ISO cube in wireframe, as the tool « Cuboïde »'s), a composition
  `icons::BODY_COMPOSITION` (three of these cubes in an L, two down and one up on the left). A part shows `icons::PART` (the ISO cube, its three faces shaded), a module
  `icons::COMPONENT` (the composition's L of the part's cubes): what
  is cut is shaded, the geometry in wireframe (see [Icons](#icons)).

### Sorting

The rows of a level are listed by kind (`navigator.rs`, `ordered`): the modules before the
parts, the groups (and the nodes) before the bodies; each kind in its order of creation. The
button right of the search field (`icons::SORT_NAME`, handle `navigator:sort`, lit while on)
lists each kind by name instead: by the definition's name (a component's, a body's), then by
the occurrence's own, the occurrences without one last (`row_key`); case and accents ignored,
numbers as numbers (« Pièce#2 » before « Pièce#10 »: `skraft_i18n::NameKey`), equal names in
their order of creation. The search's rows follow the same order, and so do Shift ranges and
the arrows. By name is an app preference (`Prefs::navigator_by_name`,
`Action::NavigatorByName`), off by default; the model is left as it is.
**Why:** the kinds apart, a module is found without reading every part. By name is a choice,
not the default: a rename or a paint then moves the row away from under the pointer. The
definition's name goes first so that the copies of a part stay together, and a copy that was
given a name matters more than those that were not. The order
of a level means nothing in the model (a part's bodies are a set,
[Data model](../model/data-model.md)), so a sort only changes what is shown.

### Selecting in a list

The navigators (the model's, the drawing's) select as the system's lists and trees do
(`kit::list_select`), unlike the 3D view where Shift adds or takes off (SketchUp):

- **A click** selects its row alone, selected already or not (`Action::SelectPath`,
  `SelectBody`); the row becomes the anchor.
- **Cmd-click** (Ctrl elsewhere: egui's `command`) adds the row or takes it off; it becomes the
  anchor.
- **Shift-click** selects the rows from the anchor to it in place of the selection
  (`SelectPathRange`, `SelectBodyRange`), the anchor staying; **Cmd+Shift-click** adds them.
  A range keeps only the rows of the anchor's level: the occurrences of one module, the
  bodies of one part or group, the elements of one container on one sheet — the selection
  lives in one context. The anchor no longer selected (the selection made in the view), the
  range starts at the first row selected; none, the click is a plain one.
- **↑ ↓** select the row above or below the last one clicked or reached (the first selected,
  else the list's first or last row), **Shift+↑ ↓** extend the range from the anchor over its
  level, the list scrolled to the row (`list_select::reveal`); **← →** fold and unfold that row.
  The arrows go to the list last clicked in until a press elsewhere (the view, another card),
  then to the tool again (`list_select::give_key` in `keys.rs`, before the tool's keys).
  Cmd+A stays « Tout sélectionner », the active context's.
- **Shift, or Cmd on macOS, held: a row is not dragged** (`list_select::picking`); a press let
  go on it after moving a little, which egui takes for a drag, is a click (`list_select::clicked`).
  Ctrl elsewhere drags still: it is the copy modifier of a row dragged.
- The anchor and that row are kept with the list (`NavigatorState`, `SheetState::tree_marks`), by
  what the rows stand for, not their place: a fold or an edit moves them, a row gone drops them.
  **Why:** the system's gestures are what a list's users know (Finder, Explorer, SketchUp's own
  Outliner); a range across levels would mix what cannot be selected together, so it is filtered
  rather than refused.

### The model row

The model is on the navigator's first row: named as its file (« Sans titre »), `icons::MODEL`
(a page holding a cube), semibold, at the list's left edge (no indent, no fold nor eye),
scrolling with the tree (row 0 of `show_rows`); alone in an empty model (no hint there). A click
(`Action::SelectModel`, `Editor::select_model`) leaves every module and part edited, the
profile's editing with it, and chooses the model: highlighted, the entity info showing it — its
name, its parts and modules as placed (one per occurrence at any depth, each definition
walked once), its materials. It is chosen only so (`Editor::model_chosen`), until anything else
is: a click or Esc in the view, a selection, an entry (`model_selected` dropped then, checked
again in `poll`); nothing selected otherwise, « Aucune sélection ». The tree's scroll area keeps
half the rows' spacing above and below (`content_margin`): a row's background spills that much
beyond it, so the first row's is not clipped.

### Following the active path

The navigator follows the active path (`ActivePath`: the modules edited, the part open, its
compositions open, the body whose profile is edited). Above the path's end each level lists only the
path's step — the open part's siblings too, a composition's, the profiled body's —, the end's level
all of its items. The path gone up (or elsewhere), what was unfolded along it beyond what both
share is folded (`ActivePath::fold_left`, the last path kept per document). The fold arrows
stay, to look into a module or a part without entering it.

The path's steps are marked (`ActivePath::holds`), from the model's row — its start always, its
end too while nothing is entered — to its end: the kit's `path_rail` at the card's left edge,
the rails of the steps, one row under the other, joined into one bar; their names keep their
ink, the accent left to the selection. A step is never shown as selected: entering a module or
opening a part leaves nothing selected, its row on the path only. Under a search the steps that show keep their
marks, the rail broken between them.
**Why:** a module entered had no mark, a part open only the selection's background, which said
it was picked when nothing was.

### Folds

- **A new row opens folded**: an undo gives the document's next id back, so the next copy takes
  the id of the one undone, and would inherit its fold (kept by id). The ids given back
  (`Document::next_id` going down) are reborn (`Births`): a row's fold is kept under its ids
  salted with their births, nothing salted while no undo gave an id back. A step redone opens
  folded as well.
- **The folds are the document's**: the rows unfolded, the births and the active path last seen
  are kept in the document (`cards::NavigatorState`, in `docs::Doc`), dropped with it, never on
  disk. A row's fold is written only when it changes (its chevron clicked, the active path
  reaching or leaving it); a frame reads one hash set per row.
  **Why:** every document numbers its things from 1, so fold states keyed by ids alone and
  persisted (egui's `CollapsingState`s, in `app.ron`) open a new part unfolded because a part of
  the same id was unfolded in another tab or an earlier session, and pile up in egui's memory.
- Likewise, at launch (`prune_egui_memory`), the app prunes what egui keeps on disk and never
  drops: its text fields' states (keyed by model ids for the renames and positions), the places
  of every area ever shown (each tooltip's, each menu's: 750 in a month, each window's); the
  app's areas are placed every frame, its windows each time they open.

## Entity info

The entity info shows the selection, whatever it is: a module or a part, a guide, and a part
open, the body or group selected in it; the model when its navigator row is clicked; nothing
selected, « Aucune sélection ». No bodies count nor topology row: the navigator lists the
bodies, `model.geometry` gives the topology.

**Its head** says what is selected: its icon, its kind, its size (or what is wrong with it),
the button opening its box or its tool at the right; under the kind, how many times it is used
when that is more than once (« 2 exemplaires dans le modèle », a body's « dans la pièce »).

**A component and a body are in two parts**, a line between them:

- over it, **the definition's**, what every copy shares: a component's name, material, source
  (« Provenance »: « Fabriqué », « Acheté », « Existant », [Parts list](parts-list.md#rows)) and
  finish, « Modifier… » opening its box ([A part's box](parts-list.md#a-parts-box)); a body's
  name as the navigator gives it (« Extrusion#1 »), or what it is linked to, a node's size, a
  linked body's clearances; the definition's properties; last, for a part or a module, its volume
  and its mass ([Measures](../model/kernel.md#measures)), the mass only when every part has a
  density;
- under it, titled « Exemplaire », **the occurrence's own**: its name (« Nom d'exemplaire »), a
  component's position, a body's role (« Usinage », « Brut », « Intersection »), the
  occurrence's properties. The role is a list, greyed when the body follows its source, its
  tooltip saying why.

**Why** the title has no icon (decided 2027-01-01): the navigator's rows are occurrences and have
their component's icon; another icon here would give one thing two.

**The form** (`kit/widgets/card_form.rs`): one column, each label small over its field, so that
the fields take the card's width; short fields side by side where they fit; a check box alone
on its row. **Why** over the fields and not inside their frames (decided 2027-01-01): the label
inside was tried, more compact, and dropped: the app's other forms have theirs outside.

### Properties

At the end of each part, the entity's **properties** ([Properties](../model/properties.md),
`cards/props.rs`): « Propriétés » for a part or a module, a body's definition, a guide, the
model; under « Exemplaire », those of the occurrence, or the body, selected. A row per
definition applying to the entity, in its keys' order — its value, else its default greyed —,
then the values without a definition, their key greyed (the tooltip says so); a value set has a
button to remove it. The editor follows the kind: a check box, a choice (framed as the
material's), a colour button, else a framed field typed as the measurements box reads (`@`,
expressions, the document's units; a money's symbol or not, `12 €`, `@*2`).
Nothing shown when the entity has no value and no definition applies to it.

**The definitions** are the model's: its entity info (its navigator row clicked) lists them
under « Définitions des propriétés », one fold each — name, kind (text, integer, number,
yes / no, length, area, volume, angle, mass, price, colour, choice, multiple choice, list of
lengths), choices (`;`-separated, for a choice), default, the entities it applies to (all
checked: all), its key (read only) — and a delete button (the values stay). « Nouvelle
propriété » adds `user.property_<n>`, a text. Rows are laid at widths fixed from the card's
room (`Rows`), not in a `Grid`: a label wider than planned would widen the card at every
relayout.

## The app's code

`apps/skraft/src` holds two layers.

- **The app's**, which knows no workspace: `kit/` (the parts every screen builds with, knowing
  nothing of the document: [Widgets](#widgets)), `window/` (the window's frame: title bar, file
  tabs, ribbon, toasts, the docked columns), `dialogs/` (the app's own boxes: About, updates,
  the journal, the navigation preferences), `system/` (files, the platform, the process), and
  at the root the app itself (`app/`), its commands and actions (`commands.rs`), the documents
  open (`docs.rs`), the preferences.
- **The workspaces'**: `workspaces.rs` (their definitions) and `workspaces/`, holding `common/`,
  what every workspace may show, and one folder per workspace (`modelling/`, `parts/`,
  `drawing/`). Every one of these folders, `common/` included, has the same shape: `cards/`,
  `dialogs/`, then its stage's own files (`common/viewport`, the 3D view and what floats over
  it; `drawing/sheet`).

An element goes to the most specific folder covering all its users, and moves down to
`common/` when a second workspace needs it. What belongs to the document (the materials, the
components, the model's tree, a part's properties) is in `common/`, whatever workspace shows it
today. A workspace depends on `common/` and on the app's layer, never on another workspace; a
workspace's folder is born when it has code of its own.

*Why:* workspaces will come that share cards (the parts list may need the materials); one shape
at every level tells where a card or a box lives.

## Widgets

An element of the interface is built once, where every screen finds it: a screen takes its
buttons, fields, rows, cards and boxes from the modules below, and what two screens draw alike
moves there rather than being copied. Before drawing something new, look here first.
A test keeps it (`kit/guard.rs`): outside `kit/`, no button, drop-down list nor number's field is built from
egui's own (`egui::Button`, `ui.button`, `selectable_label`, `egui::ComboBox`…); a variant the
kit lacks (a size, a lit state, a look) is added to its widget.

In `apps/skraft/src/kit/widgets.rs`:

- **`IconButton`**, the one icon button: a size, an icon and a `Look`. `Plain` has no frame at
  rest (a navigator row's): a veil of its ink when hovered or pressed, disabled its icon dimmed
  but its tip still shown (a linked body's sign, which says why), `Framed` egui's frame (the entity info's; lit, a segment chosen's frame and its icon in the accent: the navigator's by name), `Veil` a veil of its ink when
  hovered or pressed (the title bar, the tabs; `show_at` for a strip laid out by hand), `Bar` the
  floating bars' (the view bar, the quick tools): it senses drags even when it cannot run, so it
  is dimmed rather than disabled; `size` makes it other than square (their ▾, the small
  chevron, `icons::SMALL_CHEVRON`); its frame (`bar_frame`) is also the ribbon's buttons'. `untabbed`: Tab passes it by (a list's « − » and « + », a
  picture's badges). `natural` keeps an icon's own colours (the app's mark in the
  compact title bar); `inert`, a `Plain` one only tells, neither clicked, veiled nor dimmed (a
  size list's « ? »). `Mini { hot }`, a table row's mini-tool, OpenCutList's: no frame, its icon
  fainter than the faint text, the strong text's when hovered or while its row is (`hot`: the
  tool a click on the row runs; the parts list's); with an `ink` of its own (a warning), in it,
  darker when hovered. `title_button`, one of a
  panel's title bar, with its tip and handle (the parts list's, its diagram's).
- **`TextButton`**, the one text button: egui's framed button, an icon before its label when it
  has one (« + Nouvelle propriété »), a chevron after it when it opens a menu (`menu`:
  « Préréglages »), enabled or not, lit (a toggle on: a gesture's modifier
  key, the keypad open), at least or exactly a size (its label cut with « … »: a view's subject
  in its row of fields). **`.small()`**, the mini button beside a title or under a list
  (« Purger », « Préréglages », « Aide », « + Ajouter une chute »): a smaller text (11 pt) and icon, its
  height and side margins its own, the same in a card and in a modal box; `bare`, its icon alone
  where the label has no room (a parts list group's). Its label painted by
  the kit, 0.5 pt above egui's place (`TEXT_RISE`, a field's text's too: egui's sets the letters low, under the
  button's middle and its icon's), in its state's ink (on a band, the band's buttons').
  **`TintedButton`**, the same in colours of its own, of a stable size, laid out by hand (a
  toast's actions): the window's plain fill framed by a border, its label in an ink, the fill
  tinted towards the border when hovered (egui's button swells when hovered: what holds it
  would move).
- **`notice`**: a box's body saying its action is limited to some of what it could act on
  (OpenCutList's info alert: « Ce calepinage se limite aux 2 pièces cochées. »), across the
  body, its text centred and wrapped, on the selection's ground in its colour as the rows checked,
  a part in semibold (`notice_parts` cuts a catalog's text at a mark for it).
- **`slider`**: a value slid between two bounds by tenths, its figures beside it, as wide in
  all as a field. **`axes_slider`**, one for X, Y and Z linked, or one each: the link at its
  end parts them (a view's « Éclaté »).
- **`warning_flag`**: a warning and the action that clears it, one rounded zone
  (OpenCutList's « Épaisseur non standard | + »): the warning's icon and text in the warning's
  colour on a faint ground of it, a mini button high, then, after a thin line, the action's
  icon, a veil of that colour when hovered; without an action, the warning alone.
- **`veiled_area`**, a frameless area of a bar laid out by hand (the title bar's mark and
  name, its search): a veil when hovered or pressed, under what is drawn in it.
- **`bar_menu`**, a bar's menu button (the title bar's « Fichier », its remote control mark, the
  option bar's « » »): frameless, lit while its menu is open (`menu_open`), its menu in the app's
  style, closed by a click in it or out of it; **`bar_menu_kept_open`** closed only by a click out
  of it, Esc or its rows (`ui.close()`), a field of it typed in (the option bar's « » »). An icon's
  face (`MenuFace::Icon`) is an `IconButton` (`Look::Veil`), lit while its menu is open: egui's
  image button kept margins changing with its state, 2 pt narrower hovered, and the menu hung
  from it moved. A table row's (`MenuFace::Mini`) is a `Look::Mini`: the parts list's orientation warning.
- **`pin_menu`**, the menus choosing what a bar shows (the ribbon's groups, the ▾ of the view
  bar and of the quick tools; `pin_list` in a submenu): each command's row and its pin, all
  rows one width so the pins line up (the widest row's as drawn the frame before, at least
  240 points: a menu's first frame is a sizing pass), a line above a row starting a section (`separated`); a row run closes the menu, a pin clicked leaves it open;
  a checked row is lit, or a check box column shows the toggles' states (the view bar's); no
  tip on a row (it would say its label again); the note under them wraps within the rows'
  width, never widening the menu, and says **what the row hovered does** in its stead
  (`PinItem::about`, `commands::about`: every command of the ribbon's groups and of the view
  bar has its sentence, catalog `command_about`, a test says so), a row disabled adding where
  it acts (`PinItem::off_tip`); its height the tallest of these, so that a menu opened upwards,
  hanging from its foot, does not jump as the rows are hovered. **Why:** a tip over the next
  rows hid them. Handles: `pin_menu:<command>` a row's, `pin_menu` the open
  menu's whole list.
- **`MenuEntry`**, an entry of a menu that is not a command's (a row's right click, a card's
  item, the view bar's views): drawn as `command_item` draws a command's (`style::menu_item`),
  enabled or not, its icon, shortcut, handle (`navigator:menu:rename`) and tip when it has
  them; `about(text)` a second line under its label, smaller and weak, its icon as high as both,
  the row 40 points high at least (the workspaces' menu), `selected` lit as the one shown; `refused(why)` disables it, why in a tip beside it (`Tip::tip_off`). A menu never adds egui's
  `ui.button`.
- **`CommandRow`**, a row of a list of commands as wide as the list (the command palette, the
  Raccourcis tab), under its section's **`command_header`** (a menu's name in small bold capitals,
  a line after it to the list's end); **`CommandHeaders`** draws those of a scrolled list and keeps
  the current section's at the top (`stick`, called once the list is drawn), the next one pushing
  it out; `clear_of` is what to scroll to for a row to show below it. A row:
  an icon's column when the list has icons, kept when a command has none; the label, truncated;
  at the right the shortcut dimmed, or what the screen draws there (`show_with`: the tab's key
  caps, ⚠ and ↺). Filled when hovered; **chosen**, the row Enter runs (the palette's, moved by
  the arrows), in the selection's colour, its texts in its ink; **waiting**, the row a key is
  typed for (the tab's), half that fill, its texts their own so that its lit key caps, in the
  selection's ink, still read; **inert**, a key that cannot be changed, never filled nor
  clicked; **off**, a command that cannot run now, inert and as faint as a menu's disabled row,
  the reason under its label. `code`, shown before the shortcut while the row is hovered, in fixed
  width, a line between them. Handle: its `handle` (`prefs.shortcut:<command>`,
  `palette:<command>`).
- **`drop_up`**, a menu opened at a point of the view rather than under a button (OCL's tree
  drop-up, a body node's menu, an object's right-click menu): a corner on the cursor, kept
  inside the view, above its floating cards (the quick tools'), in the menus' frame and style,
  a title over its rows if it has one (a `style::caption`, « Choix possibles »), its rows `MenuEntry`s (`MenuEntry::job` for a label laid out already, the
  tree's names in two inks); it tells a press off it, which closes it.
- **`unpin_menu`**, the right click on a button these menus pinned: « Retirer de… » (the pin's
  tip), then the bar's own items if it has some (the ribbon's), after a separator.
- **The one text field**, drawn in one frame (`input.rs`, `TextInput`, OpenCutList's
  `abstract-textinput`): its outline telling its state, tools on its left (an axis' letter
  or an icon, `Addon`; a list row's grip; a unit's pill) and on its right (the « × », if it has one always
  shown, faint at rest, OpenCutList's reset button; a menu's chevron; a link's « ↗ »; a badge's « + »), what is
  typed between them; a square tool the same room above, under and beside it, the text's side
  included. Every field of the
  kit is drawn in it, typed two ways: **`framed_field`** applies a value once typed (Enter or a
  click away; Esc puts it back: the entity info, the tool options; `Field::number` and
  `Field::text` its two usual settings, the rest changed by struct update), **`live_field`** keeps each
  keystroke for a modal box that checks what is typed as it comes (« Empreindre »'s lengths, a
  name). **Its « × »**: a number's (`Reset::To`, `Field::reset`, `FieldLook::reset`) puts back its default,
  at once — a tool option's `Tool::option_default` (a round's size), else 0; a text's (`Reset::Empty`) empties it
  and types in it, nothing applied until a value is; none (`Reset::None`) where there is nothing
  to go back to: a count (the regular prism's sides), a colour's hex code. **Why** a default (decided 2026-12-07): an
  empty number means nothing, and a field's way back to where it started is what the « × » is
  for. **`framed_area`** is
  `framed_field` on several lines: it grows with its text, Enter starts a new line, and pressing the button elsewhere
  applies it. **`live_area`**, a
  text of several lines (a material's description: Enter a new line, not the box's), and
  **`live_link`**, a web address (its « ↗ » opening it). **`badge_field`** (`badges.rs`), a text holding
  variables (a layer's name): each `Badge`'s key (`{depth}`, the same in every language) shows as one
  badge in the fixed-width font, its label in the app's language, moved over, selected and erased as
  a single letter; laid at the caret by the « + »'s menu (`<handle>:insert`) or its key typed; in the
  error's colour when the text may not have it (`Badge::offered`). Apart, `rename_field` and
  `start_rename` (a name edited in its row, as the row draws it), `cut_label`. A field whose text
  cannot be used is outlined in the error colour (`FieldLook::bad`; `Field::bad`, a tool
option whose value the kernel refuses: a taper too steep, a round too large, why in its tip). Its frame and its tools are
  no Tab stops, only what is typed ([Forms](#forms)); **`focus_ring`** outlines as a focused
  field what takes Tab without being typed in (a colour box, a texture's).
- **A modal box's form** (`form.rs`): **`form`** and **`form_columns`**, its rows, sections and
  notes ([Forms](#forms)), a number's unit in its field's frame (`FieldLook::unit`). Its lists of
  rows share one mould (`size.rs`, `list_frame`): **`size_list`**, sizes and their quantities
  (or none: a material's standards), and **`size_input`**, a size alone; **`std_attributes`**
  (`attributes.rs`), values at standards, OpenCutList's editor; **`sort_list`** (`sort.rs`), a
  sort's keys in their order, OpenCutList's sort strategy: each key one box across the list, its
  grip, its name, its direction's button at its right end (`icons::SORT_ASCENDING`,
  `SORT_DESCENDING`), the box dragged anywhere but on its button, none added nor taken out (no
  « − » nor « + »: the rows the list's whole width); `move_row`, a row dragged applied to the
  values behind the rows. **`choice_bar`**, the choice
  that commands a whole box, in its band: blocks of one width (the widest value's, at least
  132 pt), each its icon and its label, the
  chosen one on the theme's dark (its text's ink in the dark theme), the others on the ground of
  a band's buttons (`style::on_band`), the blocks centred across the box, its label before them;
  their labels raised as a `TextButton`'s.
- **A card's form** (`card_form.rs`, [Entity info](#entity-info)): **`card_form`** lays the card
  out; **`CardHead`**, what it shows: icon, kind, `detail`, a line `under` it, its `edit`
  button; **`card_label`**, a label over the field drawn next; **`card_abreast`**, rows side by
  side where each has its least width, else one under the other; **`card_check`**, a check box's
  row; **`card_divider`** and **`card_subhead`**, the line and the title of a second part;
  **`card_group`**, a smaller title of some rows within a part (« Propriétés »).
  **`joined_fields`**, several values of one thing in one frame (a position's X, Y and Z), a thin
  line between them, each a `Field::joined`: after its letter, to the left, its « × » under the
  pointer only, where it hides nothing of the value; one under the other when they do not fit
  (`joined_least`). Its tip shows beside it (`Tip::tip_by`), not over the value below.
  **`point_grid`**, the nine points of a box to pick one from, the one in use full when it was chosen and hollow
  when it is the default (`PointUse`), each with its name in a tip.
- **A card's title bar** (`card.rs`): **`card_title`**, the band of a side panel's or the parts
  list's header, the title semibold at its left, cut with « … » before the tools laid from its
  right end (framed buttons on a band's ground, as a block's title's); **`card_chevron`**, the
  chevron at its right end (a side card's fold, a risen card's height). **`card_slides`**, a
  card's content as a stack of faces, each sliding in from the right over the one under it, its
  title bar included (decision 0068); it gives the deepest level still drawn, its caller keeping
  what a level shows until it has slid out. **`card_slide`**, one face over the card's own
  (`Face::Under`, `Face::Over`): the parts list's diagram. **`style::card_scroll_bar`**, a card's body scrolled: the floating
  scroll bar out in the card's right margin, a pixel short of its border, never over the rows'
  right end (the side cards, the parts list and its diagram); the scroll style it replaces is given
  back for the areas within the body (a block scrolled sideways keeps its bar in it).
- **A tile of pictures** (`tile.rs`): **`tile_outline`**, a tile's outline (the selection's
  colour, 2 pt, when chosen; egui's hovered stroke), **`count_badge`**, « ×n » on its corner: the
  catalog cards' tiles and the cutting diagram's thumbnails (not the start page's recent files:
  cards that open a file rather than tiles chosen, ringed in the accent outside when hovered,
  [Start page](file-tabs.md#start-page)). **`pill`**, a small text on a
  rounded fill of its own, in a row, another fill when hovered if it is clicked: the title
  bar's badges (a newer version, a dev build's worktree). **`pill_at`**, a pill painted at a
  point rather than laid out, fully round, filled or only ringed in its ink: the support box's
  « Suggéré » on a tile's edge, « Mécène » after a name. **`icon_pill`**, a pill as a bar's
  button, an icon before its text, semibold, the bar's height: the title bar's « ♥ Soutenir ».
  The support's pink is the kit's (`style::SUPPORT_PINK`).
- **`style::caps_title`**, a small title in capitals: a list's section
  (`command_header`, in the strong ink), in the weak ink the start page's « FICHIERS RÉCENTS » and
  « ACTUALITÉS », the support box's parts.
- **`link`**, a link opening a page in the browser, ` ↗` after it: the links' colour, or the
  weak text's for an action offered beside the main ones; the pointing hand and an underline
  (`underline`) when hovered: the start page's « Toutes les actualités », the support box's
  links ([Community](community.md)).
- **`warning_box`**, a warning in a box tinted with the error colour (« Empreindre »'s
  confirmation).
- **`overlay::leader`**, a figure's leader to its text — a dot, a slant, a short shelf —, in
  the dim ink, in the accent's when what it points at is picked or typed: the mouse of the
  Preferences to its gestures, « Empreindre »'s tenon to its clearances; **`overlay::arrow`**,
  an arrow, its open head drawn with its line's stroke: a texture's grain in the material box.
- **`option_button`** and **`segmented`**, the option bar's toggles and choices; a few values
  side by side elsewhere too (the theme in the preferences, the directions of a view being
  adjusted). A segment can be disabled (`Segment::enabled`): dimmed, its tip saying why.
- **A block of a list of groups** (`block.rs`): **`band_block`**, square cornered, framed on the cards' ground, a
  band of a colour, if any, down its left edge (a group's category), its title row on a fainter ground
  closed by a line in the outline's colour, then its body, as wide as the frame (a table in it keeps its cell margin on its edges, `edge_margin`, so that its rows' hover and selection fills reach the frame: `egui_extras` paints none outside the table); its `BlockLook`: `Plain`, `Dimmed` (a group hidden: half opaque, its title
  alone), `Strong` (its title row on the theme's dark, the title bar's ground and text, `style::title_bar_colors`: the block heading the others), `StrongDimmed` (a `Strong` block hidden: half opaque, its title alone); the band against the title and the body, no gap; its title's right margin its top's and bottom's (a button at its right end as far from all three edges); a button in a title on the outlines' colour, a tone deeper than the band in the theme's hue, a little deeper hovered, the band's being a button's at rest (`style::buttons_on_band` and `style::on_band`, a modal box's band and a card's title too); the parts
  list's groups and summary ([Parts list](parts-list.md)). **`row_band`**, the band down a row
  of its own in a block without one (the summary's rows, each its group's).
- **The choices among values listed** (`choice.rs`): **`ChoiceList`**, the one drop-down list,
  framed as the fields (their ground, their outline telling hovered and open, their height),
  the value shown in it (« — » for none), the kit's chevron at its right end; its values in a
  menu of the app's style, at least as wide (`keep_open` for a list of check boxes, the
  journal's « Quoi »; `lead`, a mark before the value, a material's swatch; `icon`, an icon
  before that mark, a material's type's; `enabled`, greyed and not opened, the caller's tooltip
  saying why; `rich`, the value
  laid out in parts of their own weights and inks, a standard « **18 mm** | 2500 mm x 1250 mm »),
  added by `item`,
  `item_lead`, `item_marks` (an icon, its room kept when none, then a mark: a part's materials,
  their types' icons and swatches), `value`, `option` (greyed or not, its label laid out or not; what it does in a note under the values, the value pointed at's, else the chosen one's, wrapped within the list's width as the ribbon's menus' note: no tip over the next values), `option_icon` (an `option` with an icon where the check boxes go: a material's types), `check` and `separator`; `handle`, the list published as a named handle, its values as `<handle>:<k>` in their order (checks and separators not counted); `choice_field`, a
  `ChoiceList` among texts. **`choice_item`**, a value's row, lit when chosen, in those lists
  and in a menu (the tabs' ⋯).
  **Why:** in a card or a box a list is read as a value, like the fields beside it; egui's
  combo box drew a button, a second look for the same thing.
- **`listed_field`** (`field.rs`), a `framed_field` whose chevron lists its usual values, any
  other typed (a view's scale); published `<handle>:list`, its values `<handle>:<k>`.
- **`LabelButton`**, a large button, an icon before its label (the start page's): the main one
  filled and outlined with the selection's colours, the others framed as a field; measured,
  then drawn where its caller lays it out.
- **An action's box and its presets** (`preset.rs`, [Presets and action boxes](presets.md)):
  **`ActionBox`**, the box asking an action's settings before it runs — title and subject, the
  « Préréglages » menu and « Aide » at the title's right end, tabs, its `scope` (a `notice` atop
  every tab), a side button, « Annuler » and the action's —; **`PresetMenu`**, that menu (restore, save into, new, rename, delete), the
  name or confirmation it needs asked in a box over the action's.
- **`ModalBox`** (`modal.rs`), the frame of every modal box ([Modal boxes](#modal-boxes)):
  shown at once, its backdrop alone fading in (0.15 s; a form fading in showed its fields'
  frames late).
- **`modal_list`** (`modal.rs`), a list to pick from on the modal boxes' backdrop, without band
  nor foot: the command palette.
- **`confirm_buttons`**, the buttons closing a modal box: its main one, filled, then the one
  cancelling, on its left; Tab reaches them left to right, the cancelling one first. Enter and
  Esc stay the box's.
- **`tree_row`** and the drag ghost, the rows of the navigators and the lists; **`tree_line`**,
  a tree's line in its row (indents, fold, icon, what its right end holds, its name), the
  navigator's and the sheets' alike; **`fold_chevron`**, a row's fold (the
  panels' chevron, turning as it opens, one indent wide; `fold_room` the same room without it)
  for a tree keeping its folds itself, the view picker's; **`path_rail`**, the accent bar at the
  card's edge beside the rows of a tree's path (the navigator's active path); **`drop_mark`**, where what is
  dragged over a row would go (the row framed, or a line above or under it), the navigator's and
  the sheets' alike; **`drag_scroll`**, a list scrolled while something carried nears its edge,
  called in its scroll area (`tree_line` unfolding a folded row held under a drag).
- **`tick`**, the check box: egui's, the Preferences' look, with two more states (`Covered`,
  through a row above it: ticked, fainter; `Partly`, some of what it stands for: egui's indeterminate mark).
- **`warning`**, the ⚠ before an error to correct.
- **`color::color_box`**, the one colour box ([Colours](#colours)), and **`optional_color_box`**, that
  may have none; `paint_swatch`, the one
  colour swatch (a favourite colour, the box itself).
- **`materials::paint_material`** and **`paint_none`**, a material as the « Matières » card
  shows it (its colour and texture, a sequence's coats in bands; none: a faint square, a stroke
  short of its edges), at any size: the card's tiles and rows, the swatches of the menus that
  pick a material and of their fields, a sequence's coat rows, the navigator's part rows.
- **`keycaps`**, a shortcut drawn as the keys to press, each a key cap, lit while one is being
  typed (the Preferences' *Shortcuts* tab).
- **`key_toggle`**, a modifier key as a toggle: one key cap, lit while on (a gesture's
  modifiers, in the Preferences' *Navigation* tab).
- **`keypad`**, the numeric keypad the measurements box opens under a finger
  ([Touch screens](touch.md#the-keypad)).
- **`source_mark`**, **`link_mark`**, a row's mark in the ink of where it comes from
  (`source_ink`, a generator's violet; `link_ink`, a link's green:
  [Rendering and look](../render/look.md#view-background)); **`mark_count`**, how many it stands
  for, small, beside it; **`source_rail`**, the dashed rail down a source's rows;
  **`locked_badge`**, a padlock small on the corner of the sign of a body that follows another.
- **`tag`**, **`tag_line`**, over the view, what a body follows, and the line to it
  ([Tags](../model/opening-a-part.md#tags)): white on the light mode's ink in both modes, edged in
  white, a little larger and lighter under the pointer.
- **`info_mark`**, a mark that only tells what a row is, in the info ink (`info_ink`,
  OpenCutList's blue info icons), its tip under the pointer: a mirrored row of the parts list,
  a navigator row's bought or existing source; **`warning_mark`**, the same
  mark as a ⚠ in the warning's colour (a part's axes to check, a block off standard);
  **`info_separator`**, the short
  line between a row's marks and its buttons, only when it has some.
- **`badge`**, an icon on a disc cutting what is under it, the one badge: `locked_badge`; over a
  picture (`picture_badge`, `badge_button`: a disc of the panel's colour in a corner), a locked
  colour's padlock, a texture's ✕ and ↻.

Elsewhere:

- **`style.rs`**: the cards' frames and margins (`card_frame`, `option_card`, `hover_card`,
  `CARD_MARGIN`), the gap around the floating cards (`FLOAT_GAP`), the bars' sizes
  (`BAR_BUTTON`, `BAR_ICON`), the menus' style and rows (`menu`, `menu_item`,
  `menu_item_lead`: a mark before the label, a check box or a material's swatch (`menu_mark`),
  the same size on every row so the labels line up; the colour panel takes their style too), a
  `caption` (small, dim: a box's name under it, a menu's note), `bold` (a text in the titles'
  semibold at the body's size: the parts list's titles, a sheet's name), the settings'
  sections and grids, the hover texts (`Tip`); the app's windows (`app_window`: their frame, their
  width, where they open — each time centred across the screen as it is then (`WindowPlace`:
  the title bar at 15 % of its height, or the middle at its middle), never where they were
  left, the app's window may have shrunk since; movable while open —, held under the title bar
  on a phone; closed by their ✕ or by Esc, one at a time, the one in front first
  (`app_window_escape`: the top of the furniture's layer, else the last opened; called before
  the tool gets the key, which a list open, a field typed in, a shortcut being set or a modal
  box keep); `shown_again`, what was not shown at the pass before (a window opening, a drawing
  shown again that starts over: the Navigation tab's mouse test); `window_body`, their content
  as high as its content up to 80 % of the screen, then scrolled — egui's window keeps its
  last size, 420 pt at first, and a body scrolling within it would never make it grow), a modal box's place (`modal_place`), the width of what
  floats over a narrow screen (`window_width`, `fit_width`: the toasts, the modal boxes), a
  phone's side (`PHONE_SIDE`).
- **`kit::touch::TwoFingers`**: two fingers panning and pinching a stage, hidden from its tools
  (the 3D view's, the sheet's; [Touch screens](touch.md)).
- **`kit::scroll`**: the wheel and a trackpad's two fingers told apart (`scrolls`, the frame's
  events; `stage_scroll`, a flat stage's: fingers pan, the smoothed wheel zooms; `zoom`, a
  pinch's and the scrolls' with Ctrl or ⌘, each in its direction), for the 3D
  view, the small views and the drawing's board. Never
  `smooth_scroll_delta` nor `zoom_delta` for a stage: they mix them.
- **`kit::navigate`**: a small view (a component's preview, a view being framed) moved by the
  navigation preferences ([Navigation styles](navigation-styles.md#small-views)).
- **`kit::list_select`**: a list's or a tree's selection by the system's gestures, its anchor
  and its arrow keys ([Selecting in a list](#selecting-in-a-list)).
- **The shared slots**: the « Navigateur » and « Infos sur l'entité » cards take their content
  from the workspace shown (`workspaces::common::cards`, `workspaces::drawing::cards`).
- **`TabStrip`** (`kit/widgets/tabs.rs`): a row of tabs, the ribbon's, the Preferences', the
  journal's, the cards' (the library's components, the materials' families), the modal boxes'.
  Built then shown: its tabs centred (on what is seen of it: `seen`, the ribbon's under short
  columns) or from its left (`TabsAlign`), its band faint (`TabsGround::Band`) or none — what is
  under it shows, the line under the tabs and the shown one's outline drawing it alone; fading
  in, it leaves no trace (`TabsGround::Clear`) —, its height (`TAB_ROW_HEIGHT` by default),
  `tools` at its right end (a box's presets over what its tabs hold, laid over the band: they
  take no room), its tabs `marked` with the warning sign, or `lit` as a command chosen (the
  selection's fill and ink: the ribbon's tabs holding the running tool). The open tab's shape (`open_tab`) is
  the file tabs' too.
- **`search::field`** (`field_hinted` with another hint than « Rechercher », the palette's) and
  **`search::listed`**: a search line, the magnifier then a `live_field`, and what it lets through as
  last listed; **`workspaces::common::cards::catalog`**: the cards listing definitions as
  tiles or rows ([Catalog cards](catalog.md)).
- **`overlay.rs`**: what is drawn over the 3D view and the sheet, dashes, the selection
  rectangle, the capture frame, grips, the markers of the points inferred ([Screen
  overlays](../render/drawer.md#screen-overlays)).
- **`paper.rs`**: what is drawn for the screen and for paper alike — the `Canvas` egui's painter
  and a PDF page implement, the papers ([Printing](../io/printing.md#the-canvas)) —, and the printed
  page the parts list and the cutting diagrams share: its margins, heading and foot, its framed
  tables, its row of figures, its pages ([Printing](../io/printing.md#the-page)).

*Why:* each screen had grown its own copy, and the copies drifted apart (the code cleanliness
review of 2026-11-23 found five icon buttons, three menu rows, two selection rectangles).

## Depths

`kit/depth.rs` names the layer each kind of element is drawn on, by its role; no screen names an
egui layer itself (`kit/guard.rs` checks it):

| Role | egui layer | What |
|---|---|---|
| `MARKS` | `Background` | where a dragged card or pin would land |
| `FURNITURE` | `Middle` | the cards, docked or floating, the windows (the Preferences, the journal…), the steps bar and the validation, the bar of a view selected on a sheet |
| `TRANSIENT` | `Foreground` | the modal boxes, the command palette, the menus and popups, the keypad, the loupe, the toasts |
| `TIPS` | `Tooltip` | the tips, a dragged row's ghost, the zoom label, a dropped file's mark |

Within a layer egui stacks by recency: an area that shows again or is clicked goes to the top.
`depth::keep_on_top`, called at each pass an area is shown, keeps it over those of its layer
that are not kept so: a floating card, the bottom sheet and the windows over the docked cards
and the steps bar; the toasts over a modal box (its validation's message is read with it).

**Why:** the steps bar, the validation and the floating cards were on the modal boxes' layer;
one showing again after a box opened (the tool changing state) came over it and its backdrop.
On their own layer, under it, the furniture stays under any box, whatever shows last; the menus
a box opens are still over it, egui stacking them by recency.

## Modal boxes

Every modal box is a `kit::widgets::ModalBox`, drawn in parts, from its top (`ModalParts`):

- **`head`**: its band, on the ground of the windows' title bars, holding what commands the
  rest: the title, tools at its right end (« Préréglages », « Aide »). Drawn with the title alone
  when a box does not ask for it.
- **`command`**: still on the band, the setting the whole body depends on (a cutting diagram's
  type, a `choice_bar`), as much room above it as under it.
- **`tabs`**: the ribbon's tabs, ending the band, the one shown open onto the body; one holding
  what cannot be read has the warning sign after its label, its room kept so that the tabs do
  not move (`TabStrip::marked`, an action box's `ActionBox::wrong`).
- **`intro`**: what tabs under it depend on, on the body's ground, not scrolled (a material's
  name and category); **`tabs_with`**: then a row of tabs from the left on no ground, between two
  white zones, taller, with tools at its end (the presets over what the tabs hold: OpenCutList's
  boxes).
- **`body`**: as high as its content. When the screen lacks room it alone scrolls: the band and
  the foot stay in sight.
- **`message`**: when what is typed may be wrong, a small line above the foot saying what is,
  out of the body's scroll, its place kept so that the box does not jump (an action box's:
  `ActionBox::message`).
- **`foot`**: under a line, the buttons, those closing the box against its right edge.

One margin on every side of the band and of the foot, a wider one around the body. The boxes of
settings (an action's, « Empreindre »'s) have one width, `FORM_WIDTH`. No ✕ (« Annuler » does
it), not movable. Two kinds:

| | A form (`form`) | A question (`question`) |
|---|---|---|
| For | What is filled in or picked: an action's settings, a name, what a view shows | A confirmation, a progress, the update box |
| Stands | Its top at 15 % of the screen, higher on a low one (`style::modal_place`): its content changing moves only its bottom edge | Centred |
| A click beside it | Does nothing | Cancels |

On a phone both stand just under the title bar. Esc cancels both (`ModalShown::cancelled`).
Enter runs a form, typed in a field too (`ModalShown::entered`), unless a button or a list holds
the focus; only the box above the others answers, and not while a menu is open. The question
boxes of the app (saving, deleting a coat, updating) read Enter themselves.

The command palette is modal without being a box: `modal_list`, a list on the same backdrop, in a
window's frame, with no band nor foot, its top where the caller puts it (under the ribbon). A
click beside it cancels, as a question's. *Why:* it takes every key; without a backdrop, a click
beside it left it open and went to the view, its tool acting unseen.

**Why:** a centred box jumps at each change of height, under the pointer of who fills it in;
centring it as it opens then holding it would place it by the tab it opens on. A click beside a
form lost what was typed.

## Forms

A modal box's form is drawn by `kit::widgets::form`, which keeps every room between its parts:
the caller adds none (`add_space`).

- **Two columns** on a grid of 12 (`Form::row`): the labels, four columns, **against the
  fields**, which all start at the same place, from a tab to another too, and take the next
  seven; the last holds a list's « − » and « + » and a « ? », what a row is for under the
  pointer (`FormField::help`, a list's help). Every field fills the fields' column, a number's
  unit within it. Values at standards take six columns of labels (`form_columns`): their
  standards are chosen across them.
- **Sections** (`section`, a title over a line) when there are two groups or more; none in a
  short form. A line alone (`divider`) sets rows apart that no title would name better than
  their own labels.
- **What depends on a value** (`under`) comes right under it, shown for that value only, its
  label faint.
- **A choice among values** is a list (`list`, their help in its note; `list_icons`, each value its icon, the chosen one's in the field: a material's types; `list_mixed`, several things whose values differ: « Plusieurs valeurs » in the field, none marked). A check box goes in the
  fields' column (`row`). A list's menu is as wide as its field, its frame included
  (`style::menu_under`).
- **A number with a value to go back to** (`count`): its « × » puts that value back.
- **A sum** (`sum`, under `sum_titles`, a title and its icon over each half): a value set elsewhere, greyed
  (`fixed_field`), its pencil opening where it is set, then « + » and the field of what is added here.
- **A row whose value has a mark elsewhere**, in a table or on a drawing, has the mark's icon before its label.
- **What the values make** (`note`): a small faint line in the fields' column.
- **A list of rows** has one mould (`list_frame`): each row exactly as wide, then the same room
  and its « − » (none on a default row: its « ? » there); « + » under the rows' right end, the
  list's « ? » after it, scrolled back into sight once it has added a row, greyed while nothing
  can be added for now, absent when nothing ever can; two rows or more that can move each have
  a grip (`⇕`, OpenCutList's `sortable`), dragged: a line shows where the row goes, put there on
  release.
- **Sizes** are a `size_list` under one label (`rows`), OpenCutList's editor: one field a row,
  its grip inside it on the left when the rows may be ordered, its length, its width if any and
  its quantity if any (« 2440 mm x 1220 mm Qté ∞ »), each value a zone of its own (room around
  the « x » and before « Qté »), its « × » or its chevron at the right; « Aucune », clicked,
  adds the first. **Typed** (offcuts), `x` or `;` goes to the next cell, `+` adds a row, which
  takes the focus, `-` removes this one; a row left empty is left out. A whole size, pasted or
  sent at once (« 2440 x 1220 », `×` too), fills the cells from the focused one; of more parts
  than there are cells, it stays whole in its cell, in red. **Picked** (the material's
  formats), a click lists those no row has yet, then goes to where they are set; only the
  quantity is typed. A size alone is a `size_input` (`x` the same, `+` and `-` typed:
  `500+20`).
- **Values at standards** are a `std_attributes` across the form (`wide`), OpenCutList's
  editor of standard attributes: the default's field against the attribute's name, then a row
  per value at a standard, its grip and its standard chosen across the labels' column — each
  once, the others' greyed; in two parts, the first in bold, a line between the groups of one
  first part (`StdKey`) —, its value under the default's: its unit a pill on its left listing
  the others, its amount on its right, its « × ».
- **What is taller than a row** (a colour, a texture, a sequence's coats) is a `block`, level
  with its label's top.
- **Tab** goes from field to field, Shift+Tab back, in the order they are drawn, then to the
  box's buttons: a text, a size's cell, a list (outlined as a field typed in, Space opening
  it), a check box, a colour or a texture box (`focus_ring`). Never on what is a field's tool
  or a list's — a frame, its « × », a grip, a unit's pill, « − », « + » — nor on a box's tabs;
  in a text of several lines too, never a tab character. While a modal box is shown, no key
  goes to the tool nor to the shortcuts (`keys_to_tools`).
- **A wrong value** is outlined in its field (`bad`); the box's `message` says why, and its
  tab, if it has some, is marked. Only what is shown is read: a value that cannot be seen never
  stops the box.

The entity info's cards, narrower, have their labels over their fields (`card_form`,
[Entity info](#entity-info)).

**Why** the labels against the fields: a short label on the left was far from its field. An
indent would not read there, hence the faint labels of what depends on a value.

**Why** Tab passes a field's tools by: egui gives Tab to whatever senses a click
(`Sense::click()`; `Sense::CLICK` does not), so it stopped, unseen, on frames, « × » and grips
between two fields. A modal box keeps the keys: else Tab, once on a list, went to the tool.

**Why** `+` and `-` add and remove rows in a list of sizes, where the other fields compute with
them: OpenCutList's keys, sizes typed in a row without the mouse.

## The kit's gallery

« Galerie du kit » (`dialogs/kit_gallery.rs`, in the Débogage menu: a dev build, or
`SKRAFT_DEBUG` on the desktop, `?debug` on the web; through the palette) shows every widget of the list above, drawn by the kit itself,
in its states — at rest, lit, disabled, wrong… —, each under the call that draws it
(`Look::Framed`, `.lit(true)`: code, not translated). A tab a family: buttons, choices, fields,
menus, rows, marks, colours, frames, overlays. Its specimens work: a list opens, a field
applies, a row folds and is renamed; the menus' rows are the commands' as they show now, the
materials the shown document's. Its tabs are handles (`gallery:tab:<family>`), so that
`ui.screenshot` takes each one.

A test keeps it whole (`kit/guard.rs`): every name `kit/widgets.rs` gives is used in the
gallery, but those it lists as no widget of their own (a widget's settings, what it answers,
its constants, the helpers painting for it).

*Why:* the list above says what exists, not what it looks like; before drawing a widget, one
looks there for the variant already made, and sees a change to the kit everywhere at once.

## Colours

A colour is shown and edited in **one colour box** (`kit::widgets::color`), wherever it is: a
material's, a property's, a flat file's line's.

- **A click opens its panel**: a saturation (across) and value (up) square at the hue picked,
  a hue bar, red at the top; the colour, its hex field (the entity info's `framed_field`:
  `#C49862`, and `196 152 98` or `rgb(196, 152, 98)` too, applied by Enter or a click away); then
  the **favourites**,
  the user's colours kept in the preferences (`favorite_colors`): a click picks one, its right
  click removes it, « + » adds the colour shown, « − » in its place takes it out when it is one
  already. A grey keeps the hue picked, so that moving
  out of it does not jump to red.
- **Copy and paste**: its right click (« Copier la couleur », « Coller la couleur ») and ⌘C / ⌘V
  while the pointer is over the box or its panel — then the model's own copy and paste are
  left alone. A colour is copied as `#RRGGBB` text, which other apps take; egui reads the
  system clipboard only on ⌘V, so the menu pastes the colour last copied in the app, ⌘V any
  colour the system clipboard holds as text (or pasted in the hex field).
- **A colour that may be none** (a flat file's stroke, its fill: `optional_color_box`) shows a box
  crossed without one; « Aucune » atop its panel, or the « × » on the box's right, takes it off.
- **A colour that follows something else** (a texture's mean) is shown and copied, not edited:
  no panel, no paste.

*Why:* egui's colour button could neither copy nor paste nor keep colours to use again.
Favourites only, no recent colours nor the model's (the user's choice, 2026-11-26).

## Too small

A window under 320 pt either way (`window::too_small::MIN_SIDE`, an iPhone SE's width) shows
only the app's mark over the start page's grid and one line: « Tournez l'appareil » on a touch
screen on its side, « Pas assez de place pour Skraft » otherwise. The documents stay open
behind it, the kernel and the control channel run on; the app comes back as soon as the room
does. On a phone on its side in Safari, the page's body takes the height that shows (`100dvh`,
`web/index.html`): Safari's window runs on under its bottom toolbar, and the app would measure
more room than it has.

*Why*: the compact arrangement's bars leave nothing of the view below that; a phone on its side
in Safari, the address bar showing, is there.

## Toasts

`toasts.rs`, after OpenCutList's notifications (`SmartTool#notify`, `#notify_errors`): the
app's messages — a file not opened or not saved, the preferences or the control channel
failing, a command that cannot run, too many documents open, « modele.skraft enregistré » — and
the editor's notices (`Editor::take_notices`: an operation failed, with the kernel's or the
model's words; a display failed; a STEP file imported, empty, failed, cancelled; an operation
abandoned; and the tools' own: `Command::Notify`, `tools::refuse` / `warn` / `inform` — a
gesture or a value refused (an error, as OCL's `notify_errors`), a warning (the mirror's one
copy), what to do next (« Entrée pour valider »); the editor's refusals, a value typed or a
command with nothing to act on; the drawing sheet's values refused, `Editor::refuse`) stack at
the bottom center, above the status bar — and above the [steps bar](#steps-bar) when it shows
—, over a modal box too ([Depths](#depths)), the status bar keeping the tools' hints. **Why:** a refusal said in the status bar went
unseen, the eye on the cursor.

- Four levels: info (neutral), success (green), warning (amber, an operation's
  `Outcome::warning`, the warning sign at its left), error (red), each a border of its colour on
  a pale wash of it (a dark one in a dark theme), the title in the colour and what went wrong
  under it, smaller.
- A click on a toast closes it. An info or a success goes after 5 s (OCL's), a warning or an
  error after 10 s (its words take longer to read), a bar along its bottom emptying towards the
  left; the pointer over it stops the countdown, full again. One whose button waits for a choice
  (« Replacer », « Séparer ») stays. The same toast again counts on the one shown, its countdown
  started again; too many, the shortest-lived goes first.
- A toast may carry a button at its right end (as OpenCutList's « Ouvrir » after an export),
  whose click runs it and closes the toast: « Renommer » on « Nouvelle pièce créée », « Nouvel
  module créé », « Nouvelle composition créée », « … rendu unique »
  ([Naming what was just made](../tools/quick-tools.md#naming-what-was-just-made)), the toast
  dropped once what it names is gone. `Act::Reveal`
  (show a file in the Finder or the Explorer) exists but no toast offers it. It may carry a
  second one: « Replacer » and « Séparer » after a linked body moved, « Retirer » and « Garder »
  after a machining lost its last source ([Links](../model/bodies.md#links)), dropped once the
  document has changed.
- The same message again counts (×2); six at most, the oldest timed one dropped first.
  `app.state` lists them (`toasts`); handles `toast.<i>`, `toast.<i>.action` and `toast.<i>.also`. An editor
  nobody takes notices from (headless) keeps its last 32.

## Interface zoom

egui zooms the whole interface on ⌘+, ⌘− and ⌘0 (Ctrl elsewhere; on the web the browser
keeps these keys, its own zoom adding to this one). The *Interface* tab of the Preferences sets
it too, among 75 to 200 %; it shows a zoom the keys reached outside that list as it is. The zoom
is a preference (`Preferences::zoom`), applied at launch, and `App::apply_zoom` keeps egui's and
it together each frame. `window/zoom_label.rs` shows its new value (« 125 % ») at the center of
the window, in a popup's frame, for 0.8 s, then fades it in 0.3 s; it takes no click. The zoom
restored at launch is not shown.

*Why:* the zoom changes every size at once, with nothing to tell how far it is from 100 %.

## Steps bar

`steps.rs`, after OpenCutList's `SmartTool#set_steps_bar` and `#show_validation`: what the
active tool tells — any tool, through two methods of `Tool` (none by default) —, the steps at
the bottom centre of the view, under the toasts, the validation at the top centre, under the
tool's options:

- **`Tool::steps`** (`Steps { count, index, text, names }`): the steps' numbers — or their names,
  when the tool's texts call them so (the solid tools' A and B) —, linked, the current one
  filled, those passed in the text's colour, the next ones dimmed; below, the step's main
  sentence framed (the status bar keeps the hint with its keys). `count` 0: the sentence alone.
  The block stays at the view's centre, whatever the side panels' widths; the sentence keeps to
  its own lines (`\n`), measured, unless wider than the room about the centre that neither panel
  covers (twice the distance to the nearer one): then wrapped to it.
- **`Tool::awaits_validation`**: two buttons, ✗ red and ✓ green (OCL's motifs; the colours of
  the error and success toasts, swapped under the pointer), which give the tool **Esc** and
  **Enter** (`Action::ToolKey`, through `Editor::input`: the journal and the recordings see the
  key). Hidden while the kernel computes (`Editor::tool_awaits_validation`).
- **The badges** (`Preview::badges`, `steps::badge`): a step's number or name, drawn as a step passed
  (the text's colour on the window's), at a world point of the view, over everything — the
  part a step took, at the point clicked. One drawing for both: the badge on a part reads as
  the step in the bar.
- Shown by the solid tools ([Solid tools](../tools/solid-tools.md)): A then B; the validation
  while a set gathers, and all along while something made before is edited
  ([Editing what was made](../tools/interaction.md#editing-what-was-made)).
  `tool.state` gives both (`steps`, `awaits_validation`); handles
  `validation:cancel`, `validation:ok`.

## Icons

Original SVG icons (drawn for the project), white and tinted by the theme, loaded by
`egui_extras` (`svg`): no build step, no binary asset.

The model's entities form one family of ISO cubes, told apart by their fill: a part and a
module, what is cut, have their faces shaded (top 60 %, left 35 %, right 15 % white); a body
and a composition of bodies, the geometry, are in wireframe. One cube is one entity, an L of three
cubes a gathering of them; only the faces seen are drawn, so the translucent fills never
overlap. The other body natures (extrusion, revolution, round, chamfer) draw their operation,
not a cube.

*Why:* at 14 px in the navigator, a part and a free solid drawn both as wireframe polyhedra
could not be told apart; a fill reads where a shape does not. Three shaded faces, not one,
because the extrusion and round icons already fill a face.

The dimension tools (`dim_*`) share one arrow head: filled without an outline, 5 long and 4.8 wide
in the 24 box, its tip against the line it points at, not on it. Radius and diameter have the same
circle, one head or two. *Why:* at 18 px, an outlined head merges with the line it touches.

The material types (`icons::KIND_*`: generic, solid wood, sheet, profile) form a family of their
own: one cube in cavalier projection — its front face square, its depth at 45° up to the right —,
each type a variation of it: the cube dotted as concrete (generic), its front face's end grain
(solid wood), two boards (sheet), an L (profile). A part bought (`icons::BOUGHT`) is a shopping
basket, drawn flat: not a material. *Why:* the front face drawn square shows what tells the
types apart, their section, still legible at 14 px; one projection and one angle make them read
as a set (they mixed an isometric cube, layers, a bar and a tag).

The actions « Grouper » and « Dégrouper » (`icons::MAKE_GROUP`, `icons::UNGROUP`), the model's
and the drawing's alike, are flat: three squares in an L, touching, then the same squares
apart. *Why:* the pair reads as one the converse of the other; drawn with the cubes, the
cubes apart were too small to read at the ribbon's size.

## Tips

A widget's tip (tooltip) shows centred under it, above it when there is no room below — egui
puts it under its left edge: `.tip(text)` / `.tip_ui(add)` (`style::Tip`) in place of egui's
`on_hover_text` / `on_hover_ui`, the text also the widget's accessible description as egui's.
A tip of a name and what it does (`.tip_more(text, more)`) puts the second smaller, on a line of
its own, no separator: an option drawn as an icon (its name, then its tip). The ribbon's tips
are a command's name and shortcut alone: its options and steps are the option bar's. Its text wraps at 220 pt (egui's
500), a description on a few short lines, with little room around it (`TIP_MARGIN`). It comes at
once, the pointer still moving over the widget, as OpenCutList's. The tips egui shows by itself (a label cut short, whole
in its tip) keep egui's place; the view's tip by the pointer keeps off the cursor
([Cursors](cursors.md)). egui shows none on a disabled widget: `.tip_off(text)` does, saying why
it is, beside it (a menu's row, not over the next ones) — a command the model refuses
([Command registry](commands.md#registry)). An empty text shows no tip (an empty frame else: a
choice without a tip in the option bar's « » » menu). The tip shown is the handle `tip`.

## Shortcuts

SketchUp's: Space = Select, E = Eraser, M = Move, Q = Rotate, G = Group, T = Tape
measure, Cmd/Ctrl+Z / Shift+Cmd+Z = Undo / Redo, Shift+Z = Zoom extents; ours: R = Cuboid,
C = Cylinder, P = Prism, L = Turn, B = Paint, S = Stretch, W = Hide the rest of the model,
Cmd/Ctrl+K = command palette, Cmd/Ctrl+1…6 = standard views, Cmd/Ctrl+, = Preferences. They all
come from the command registry ([Command registry and external driving](commands.md)) and can
be changed in the preferences. Delete (or Backspace) is not a command: the editor erases the
selection, unless the tool takes the key (`Tool::takes_delete`: the profile's corner under the
cursor). Once a digit is typed (or `@ ( [ < + - * / ;`), keystrokes go to the VCB, confirmed by
Enter. Menus and tooltips write shortcuts as the platform does ([Texts and languages](texts.md)).

The Preferences' *Shortcuts* tab lists them: a search line (`search::field`), then every
command under its menu's name (the command palette's headers), one row each across the window —
its ribbon icon, its label, its shortcut drawn as keys (`widgets::keycaps`), a dash for none.
A click on a row waits for the next key, its keys lit (Esc cancels, Backspace removes the
shortcut, a click on the row again lets go); a shortcut typed equal to the default is no change.
A changed one has ↺ before its keys, putting the default back; one that another command of a
same workspace has, ⚠, naming it in its tip. « Effacer » shows Delete hollow and dimmed, its row
not clickable: the key is not a shortcut (above) and cannot be changed (`commands::fixed_key`).
The search finds a command by its label or by its shortcut, typed as keys: those it is the
shortcut of first ([Search by key](commands.md#shortcuts-and-command-palette)). The list keeps
one height whatever the search lets through, and a new search shows it from the top.

## About

« À propos de Skraft » (`app.about`: the File menu, the palette, the app menu on macOS, in place of
AppKit's panel) shows the version, under it a button to look for a newer one (desktop,
[Updates](updates.md)), the copyright, that it is free software without warranty, and
the main projects it is built with (each a link, what it does here, its license), and links to
the license, all the third-party licenses and the source of this version (its `v*` tag).
**Why:** the GPL v3 (section 5d) asks an interactive program to show these notices. Links open in
a new tab: on the web the page holds the unsaved work. The third-party notices are a file beside
the app, not in its binary: `THIRD-PARTY-LICENSES.txt`, from the installer or served next to the
web build (`scripts/third-party-licenses.sh`). A desktop build without it reads the copy among
its GitHub release's files.

## Settings

Two levels, after SketchUp's styles.

- **Document settings** (`model::Settings`): display (grid — hidden by default —, axes…) and
  units (length unit, decimals). Saved in the file; changing them is an operation
  (`Operation::SetSettings`), hence undoable, and successive changes merge into a single step.
  Not the view's background: a token of the palette ([Rendering and look](../render/look.md)) —
  a file never sets how the app looks. Lengths stay stored in mm: the unit only serves for input
  (a bare number is in the document's unit) and display.
- **User preferences** (`apps/skraft/src/prefs.rs`): language ([Texts and languages](texts.md)),
  navigation (orbit speed and direction, mouse and trackpad separately; the trackpad's zoom direction; zoom speed and target;
  the navigation style, [Navigation styles](navigation-styles.md)), the interface (theme,
  palette, zoom, panels, ribbon labels), the tools' settings and the settings of new models. A
  versioned JSON file of our own, `preferences.json` in the OS's configuration folder
  (`~/Library/Application Support/Skraft/` on macOS), `localStorage` in the browser; rewritten as
  soon as a preference changes. `SKRAFT_PREFERENCES=<file>` (desktop) gives a launch a file of
  its own instead, the window then opening at its first size: the user's preferences and window
  untouched ([User guide](../guide.md#images)).
- `#[serde(default)]` everywhere: an older or partial file loads, a new setting needs no
  migration.
- **Preferences** window (Cmd/Ctrl+,): *General* tab (language, reopen documents at launch,
  memory of the history), *Model* tab (document settings, with "Use for new models" / "Restore
  the default settings"), *Navigation*, *Interface* (theme, palette, [zoom](#interface-zoom), ribbon labels, panels), *Shortcuts*; on the desktop, *General* ends
  with the control channel's rows ([Command registry and external driving](commands.md)).
  It opens on the tab shown last in the session (`App::prefs_last_tab`), at first on *Model*
  with a document open, else *General*.
  The window is as wide as its tabs and the widest tab's content shown yet: its body scrolls
  rather than widen it, so what the body overflowed by (`window_body_overflow`) widens it at the
  next pass. Its tabs are the
  ribbon's (`TabStrip`, the kit's, as the journal window's), the window at least as wide as they
  are. The commands `view.grid` and `view.axes` change the document too.

Decision record: [Document settings and user preferences](../decisions/0003-document-settings-and-user-preferences.md)

## Tool option bar

A small card of its own under the ribbon, with the tool's options — exclusive choices, toggles
and lengths; no tool name, and no card at all for a tool without options. Its buttons and
fields are 26 pt high (`style::BAR_BUTTON`), as the view bar's and the quick tools' card's
buttons: the floating bars over the view all as thick. Every widget hovered or pressed
— buttons first — is outlined in the colour of a text field's focus (the theme's hovered and
active strokes, `style.rs`); a focused field's thicker outline takes over. The choices that are
not the tool's but the context's go to the context card beside it (below). Every choice is
visible and clickable there; a shortcut is only a complement (Tab cycles the first choice,
`Editor::next_choice`). A choice that does not apply in the tool's mode now
(`ToolOption::enabled`: the regular prism's « Mesure » and « Point » drawn from a side, « Portée »
over a part placed once) stays
in its place greyed, its value kept (`Segment::enabled`), so that the bar keeps its size; Tab
and its hint pass it over (`Editor::first_choice`, the one both read). The status bar keeps the guidance for the current step; what Tab does is not written in the tools' hints but added by the editor
(`Editor::tab_hint`): « · Tab : <choice> → <the value it gives> », only while the tool shows a
choice that applies — « Portée » does not for a part placed once ([Data model](../model/data-model.md)). A tool without a choice may
give Tab one of its toggles instead (`Tool::tab_toggle`): « · Tab : <toggle> ». Tab and Shift+Tab
never reach egui's keyboard navigation while no text field has the focus (`App::raw_input_hook`
takes them out for the tool): egui would focus the first widget, then keep every key from the
tool. In a text field they move between fields; a shortcut being captured or a modal dialog gets
them as they are.

### Window focus

egui draws a text field's caret, and says a widget has the focus (`Response::has_focus`), only
while it takes the window for the active one, which winit tells it by an event. On Windows that
event may be missing after the launch: each frame's input takes the answer from the system
instead (`system/focus.rs`, called by `App::raw_input_hook`).

### Context card

The choices common to every tool that shows them, not the tool's own, are in a **card of their
own, left of the tool's**: **« Sélection »**, what a pick takes ([Selection
scope](../tools/selection.md#selection-scope), the tools that pick parts, no part open), then
**« Portée »**, which copies a change reaches (the open part's scope, [Opening a
part](../model/opening-a-part.md), or the parts selected at any depth through a shared
module). The two cards are centered together under the ribbon, between the dock's columns
(`App` lays them out, `viewport::options::context_options` and `tool_options` fill them, in `style::option_card`: 3 pt
above and below the buttons, as the view bar, 6 on the sides), each translucent at rest and
nearly opaque under the pointer or while a field of it is typed in, as the view bar
(`style::hover_card`). The
drawing tools' « Solide » is theirs, first in the tool's card ([Bodies](../model/bodies.md#the-interface-of-bodies)). **Why:** these choices
are not the tool's — switching from Select to Move to Rotate keeps them —, a card apart says so,
always first; mixed in the tool's options, they sat among them at a place of each tool's. The
row centered as a whole, not split at the view's center (the context card ending there, the
tool's starting there): that kept the context card still from one tool to the next but left
nothing centered. Tab still cycles the first choice of all (`Editor::next_choice`): the selection's scope
for a tool without a choice of its own.

### Tools describe their options

**Tools describe their options, the app draws them**: `Tool::options` returns a list of
`ToolOption` (key, label — which may depend on what is hovered, "×4" —, tooltip, value,
choices), `Tool::set_option` receives a change. **Why:** `tools` stays without an interface: a
test changes an option like a click does.

- **A choice is a segmented control**, its name before it; **a drop-down list** (`ChoiceList`)
  for a tool that lists its choices (`Tool::lists_choices`). **Why:** « Capturer »'s ratios
  and sizes side by side would take the bar's width.
- **Over « Capturer »'s dimmed view the cards stay opaque** (`style::hover_card_over`): a
  translucent card turns muddy there.
- **A tool with a box of all its options** (the flat exports', `ToolKind::flat_format`) shows its
  toggles in a group named « Options », as OpenCutList's bar, ending with « Plus… » (`option:all`),
  which opens the box. The bar and the box set the same values.
- **Two kinds of options**: **settings** (the scope…), remembered per tool in the user
  preferences (`tool_options`), read by the tool from its `Cx`; and the **gesture's state**
  (copy, for Move and Rotate), which the tool holds itself and which is not remembered.
- **A value's limit**: after a length or angle field, the largest value that builds once
  the kernel has found it (`Editor::tool_option_limit`: a taper's, [Tapers](../tools/taper.md#the-steepest)),
  a small button « 36,8° max » taking it.
- The options are each tool's (its page lists them): the booleans' scope (all occurrences /
  this one) and what they keep ([Solid tools](../tools/solid-tools.md)), copy (Move, Rotate), the axes (Stretch, the copy tools), the shapes' offset and
  fillet, among others.

### Option icons

A choice's value or a toggle may name an icon (`icon`, a name the app maps to
`apps/skraft/assets/icons/options/<name>.svg`, `icons::option`; `union` and `subtract` are the
booleans' icons, shared with the drawing tools' « Solide »); the bar then draws the icon, its label
going into the tip. Drawn after OCL's motifs (`get_action_option_btn_child` of Smart Reshape and
Smart Draw): Stretch, Cuboid, Cylinder; the radius, "from a corner" and the regular prism's « Point » have none in OCL, drawn in the same style. Taper's « Mesure » (no OCL tool): an angle's two sides and its arc, a distance between two ticks — the measure alone, no part: drawn with one, the part and the measure did not read apart at 18 px (2026-12-20). The option's name stays as text before a choice. The card's items are centered
in it.

### Look

The bar's buttons are drawn like the ribbon's (no frame until hovered, the selection's fill and
outline when on), an icon's button square. A choice is a **segmented control**: its values side
by side, drawn like the ribbon's buttons (no track, no outline around the group), the chosen
one's mark — a selected ribbon button's fill and outline — sliding to the value chosen, easing
out in 0.18 s (`widgets::segmented`). Each choice and each field comes after its name (no colon,
grey like a caption), the groups apart by separators but for two fields side by side, their
names enough to part them; the lone toggles come last, together, after a separator and with no
name (an "Options" before icons said nothing: dropped 2026-12-21). The fills and outlines — the marks, a
button hovered, a text button's ground, the length fields' ground and outline — fade with their card while it is
translucent (`style::fill_alpha`), their ink not; a toggle's swatch (« Pipette »'s material)
keeps its colour. A rail around each choice and each toggle (the values of a choice in one
hollow track, a toggle a rail of one cell) was tried (2026-11-18) and dropped for the ribbon's
look.

### Overflow

The tool's card never runs past the room the view leaves it (between the dock's columns, beside
the context card): its **groups** — a field, a choice, the toggles together — are laid out in
the tool's order, and those past the room go, from the last on, into a **« » » menu** at the
card's end (`viewport::options::tool_options`, the room given by `App::option_cards`). Each
group's width is the one drawn at the frame before (kept under the tool's options' keys), and
so is the « » »'s with its separator; the
row's widths changing, the pass is discarded, so the card never shows between two layouts. At
least one group stays in the row; a phone's row too narrow even for it scrolls sideways
([Touch](touch.md)).

The menu is a small upright bar: a field on a row after its name, a choice's name as a caption
then a row for each value (its icon and label, the one chosen lit), a toggle a row lit while on
(`MenuEntry`), separators as in the row; a click in it leaves it open, so that a field is typed
in (`bar_menu_kept_open`), a choice's or a toggle's row closing it; the handles are the row's
(`option:<key>`, `option:<key>:<value>`), the button's `option:more`. Its « » » is grey as the groups' names
(what holds options, not one of them), 16 pt as the ribbon's « » », in a `bar_menu` square.

**Why** « » »: the ribbon's groups and the tab strip's tabs left out already go to one, opening
downwards, as a macOS toolbar's overflow; « ▾ » chooses what a bar shows (`pin_menu`), « ⋯ »
reads as more actions. **Why** the tail first: the toggles come last, the least used while
drawing. **Why** not narrower labels (icons in the fields, names only in tips): the names read
at once, the fields' « × » kept as OpenCutList's; the bar was made shorter by fields as wide as
their values (a count 38 pt, a length or an angle 64 pt, its « × » in it), no separator between
two fields and no "Options" name — the regular prism's card from 1033 to 888 pt (2026-12-21).

### Length options

For the shapes' offset: `OptionValue::Length` (mm), a group of the bar (its name as the
caption), before the choices, its value in the document's units in a text field always framed,
its text right-aligned (the field's ground and an outline): the outline alone tells the state —
the border's colour at rest, the hovered ink's, the selection's when not zero, twice as thick
when focused. Focused, all of it selected; Enter or a click away applies it, Esc puts the value
back (as the entity info's: decided 2026-12-07, a value typed was lost by a click in the view). Read like the measurements box (`measure::coordinate`, `@` the current value). No modal
dialog, unlike OCL. The measurements box sets it too, at any step: a text ending in `x` (`3x`,
`-2mmx`) goes to the active tool's first length option (OCL's `_read_offset`). A count of
copies has its sign first (`x5`, `*5`, `/5`), as in OCL: the two never clash, even right after a
quick copy, when both are taken; `5x` typed where only a count is taken is refused, saying to
type `x5` (`vcb::read`).

### Count options

A whole number (the regular prism's « Côtés », [Regular prism](../tools/regular-prism.md)):
`OptionValue::Count`, drawn as a length option, its field holding the number, without « × »:
a count is typed over, going back to the tool's default (`Tool::option_default`, lit off it) is
not worth one. Typed in its field, or in the measurements box
with the suffix the tool gives it (`Tool::length_suffix`, `6s`, OCL's segments); the tool keeps
it within its bounds.
