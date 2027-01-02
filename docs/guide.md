---
status: under way
code: [apps/guide/src/lib.rs, apps/guide/src/scenario.rs, apps/guide/src/app.rs, apps/guide/src/frame.rs, apps/guide/src/clip.rs, apps/guide/src/pages.rs, apps/guide/tests/guide/pages.rs, apps/skraft/src/guide_coverage.rs, guide/undocumented.txt, apps/guide/src/segments.rs, apps/guide/tests/guide/translations.rs, .claude/skills/sk-translate-guide/SKILL.md, apps/guide-site/src/main.rs, crates/i18n/src/keys.rs, scripts/build-web.sh, apps/skraft/src/app/command_run.rs, crates/i18n/src/lib.rs, apps/guide/src/main.rs, apps/guide/tests/guide/scenarios.rs, scripts/guide-shots.sh, apps/skraft/src/prefs.rs, crates/guide-files/src/lib.rs]
---

# The user guide

`guide/` is Skraft's documentation for its users: Markdown pages, French the reference
(as `locales/fr.yml`), other languages translated from it. What a page tells the user to do
is a **scenario**, played over the [control protocol](control-protocol.md): headless by the
tests, so that a page whose steps no longer work fails like any test; against the app for
the page's images ([Images](#images)). How to write a page or a scenario: [guide/README.md](../guide/README.md).

**Why** scenarios and not pages checked by hand: the app changes faster than anyone rereads a
guide; a page held by a test and images made again by a script stay true.

## Scenarios

A JSON file of `guide/scenarios/` (`Scenario::read`), from an empty document: steps, each a
**call** (a method and its parameters, maybe an `expect`: JSON pointers into the answer and
their values, numbers to 1e-6 near, objects by the keys given) or a **shot** (an image of the
view, named, unique across the guide). Read strictly: an unknown field, a step both or
neither, a shot's name not lowercase, digits and `-` are refused.

`play` gives the steps to a `Target` in order, the first failing stopping it, named by its
scenario and number:

- **`Headless`**: an editor of its own, the kernel inline, a viewport of 1280 × 800 — as the
  MCP server's headless session. It answers the editor's methods
  (`skraft_control::editor::call`), `app.wait` and the editor's part of `app.state`; the window's are refused. It takes no
  image.
- **`App`**: the app listening on a port, called as any client of the channel. Each scenario
  starts on a new document, the only one open, in the modelling workspace
  (`App::fresh_document`); a shot waits for the kernel, lets the view be drawn again, then
  writes `app.screenshot` at `SHOT_SIZE` (1600 × 1000) to `guide/images/fr/<shot>.png`: the
  3D view rendered again off screen as « Capturer » renders it ([Capture](ui/capture.md)),
  without the cards, framed by the largest frame of its ratio centred in the view's free
  part, with no margin — where `view.camera` `fit` puts the model; the pointer moved off the
  model first, so that nothing shows hovered, unless the shot says `pointer` (what follows the
  pointer is the image: a line being drawn, a protractor, a tool's hover).

A call marked **`window`** is played against the app only, left out headless: what only the
window answers (`app.run`, `ui.click` — a command, a dialog's button, a panel's tile) and the
checks of what such a call did. The tests cover the rest of the scenario; `guide-shots.sh`
plays it all, and fails when a window step no longer works. A call marked **`language`**
(`"fr"`, `"en"`, `"de"`) is played only for that language's images, the French ones headless: words
typed into the interface (`ui.text` in the command palette), which differ from one language to
another — one step per language. The same goes for a text a step expects (`expect`), such as a
total with its unit's name: one step per language, or the scenario fails before its images in the
others.

After an `app.run` that starts a placing tool, `app.wait` before the first click: sent too early,
the click is lost and the next one places the element, with no test failing. Look at each new
image.

**Why** JSON calls of the protocol and not Rust tests: readable beside the page, played alike
by the tests and against the running app, and independent of the editor's API.

## Images

`scripts/guide-shots.sh [scenario…]` builds, launches the app with its control channel on a
port of its own (`SKRAFT_GUIDE_PORT`, 7871) and a token of its own, plays the scenarios
against it (`skraft-guide shots`), then quits it by its pid. The app runs on **preferences of
its own** (`SKRAFT_PREFERENCES`, [Application interface](ui/interface.md)): French, the light
theme, nothing reopened, no update check, the window at its first size — the same images
whatever the user's preferences, which stay untouched. The community's news and tiers are
fixed data of the guide's (`apps/guide/community/`, read as `file://` through
`SKRAFT_COMMUNITY_URL`, [Community](ui/community.md)), never the day's.

The app's window must stay visible during the run: once another window covers it, a shot fails
with "the window is hidden (minimized or covered)". Run that scenario again.

On a Mac, the script puts the window on the main screen before the shots, since a second screen
of density 1 blurs them. The terminal must be allowed to do it (System Settings, Privacy &
Security, Accessibility and Automation); otherwise a warning says that the window stays where
it opened. A locked screen gives the app no window, so the script stops and says so.

The images are committed with the pages: whoever reads `guide/` on GitHub sees them. A change
makes again, in French, the images of the scenarios it touches or whose look it changes
(`scripts/guide-shots.sh <scenario>…`), never all of them; the other languages' at the
version's tag ([Translations](#translations)).

A run changes more images than the change does: a row hovered, a few pixels of an edge.
`scripts/guide-shots-diff.py` lists the images changed since the last commit, the most changed
first, and puts the former and the new one side by side in `target/guide-shots-diff/`. Keep the
images the change touches, and restore the others with `git restore`. It needs Python with
Pillow.

The app runs as a user sees it (`SKRAFT_GUIDE_SHOTS=1`, `system::control::guide_shots`): no
dev build's badge, the control channel's mark off, no toasts, the option cards opaque as under the
pointer. Its window opens at its first size, 1280 × 800 points: eframe's storage is beside the
launch's preferences, never the user's.

**Why** a size of the guide's own, rendered again, and not the view's picture: the same image
whatever the screen's density and the panels shown, twice what a page shows it at, light in
the repository.

## Clips

A gesture a still image cannot show — a grip pulled, a preview following the pointer — is a
**clip**: a step `clip` holding calls, a frame of the window's region `around` (`view` mostly)
taken after each, played headless as calls only. A `glide` in it (`from`, `to`, `frames`) is
that many hovers along the segment, a frame at each. The pointer, which the window's capture
leaves out, is drawn where the clip's last pointer input put it (`view.project` from a world
point, moved by its `offset_px`), the system's white arrow edged in black
(`frame::draw_cursor`). The hand is shown as a screen recording shows it, a frame per mark
(`scenario::Mark`) drawn over one capture of the window:

- **a click**: before the call, the button going down — a dark see-through halo grows under the
  pointer, which sinks a little —; after it, the button up — the halo widens and fades. A
  drag keeps the halo while the button is held. A click then a move and a drag look alike
  otherwise, and a tool tells them apart;
- **values typed** (a call of `vcb` inputs only): before the call, a dark key cap under the
  pointer, growing a character at a time as a hand types — the characters of a number 0.18 s
  apart, 0.45 s around a `;`, the last held 0.6 s (Plex Mono, `ab_glyph`); Enter, the call,
  takes it away, as in the project's videos. The measurements' field is out of the region
  filmed;
- **named keys** (a call of `key` inputs only): their cap, 0.5 s, before the call — `→`, `esc`;
  Enter is not shown.

`fit` (world points) cuts the region down to their box as the camera shows it, with a margin,
the same for all the frames: the part filmed, not the empty view around it; a box out of the
view is refused, named. `camera`
(`view.camera`'s params) is the clip's own, closer to the gesture: the camera before it is read
and set again after (its eye, target and projection), so that the scenario's next images stay
as they were.

The frames make one **animated PNG** (APNG) at `guide/images/<language>/<clip>.png`
(`clip::encode`), shown by a page as any image, checked as a shot ([Checks](#checks)):

- at 1 pixel per point, half the images' density: the site shows it at its own size, an image
  at half its own (`apps/guide-site`, an `acTL` chunk telling an animated PNG);
- one palette of 256 colours for all its frames (`imagequant`, pngquant's quantizer), each
  frame mapped on it by the nearest colour, no dithering: a frame then differs from the one
  before only where the view changed;
- each frame only the rectangle that changed, a frame equal to the one before merged into it,
  held longer; a frame held 1/12 s unless its step says `hold`, the last 1.5 s, then it loops;
- 60 frames at most (the scenario is refused past it), 400 KB at most (`clip::BUDGET`:
  `guide-shots.sh` writes it, then fails).

Its first frame is what a reader that does not animate shows (an old viewer, a print): the
gesture's start.

**Why** APNG and not GIF nor video: every current browser and GitHub's Markdown show it as an
image, with no player; a viewer that does not animate shows its first frame; its colours stay
those of the view where GIF's would be dithered; a video is not an image of a page. **Why**
one palette and the changed rectangles: a gesture changes a small part of the view, and the
clips stay light in the repository.

## Interface images

A page shows **where to click**, not only what it gives: a shot with `around` is a part of the
window (`ui.screenshot`), not the 3D view. `around` names the handles of the app it is framed
on — their union, with 10 points of margin; `window`: the whole window —; `mark` the handles
ringed in the accent's colour, what to click; `number` the handles numbered 1, 2… on their
top left corner, the regions a page names, a small one's disc above it (below at the window's
top) (`frame::framed`). The image is made at 2 pixels per
point whatever the screen's density (resampled otherwise).

```json
{ "shot": "shelf-01-cuboid-tool",
  "around": ["ribbon_label:modelling/build/draw", "ribbon:tool.cuboid"], "mark": ["ribbon:tool.cuboid"] }
```

A ribbon group is framed by its label, as wide as the group, and one of its buttons. An image of the interface is taken again, 2 s at most, while a handle it names is not
drawn yet: a region laid out again (the ribbon after a change of tool) may lack it for a
frame or two. `view` is
the 3D view's free part, as on screen (`view.camera`'s `free_area` from the `viewport`
handle), with no margin: what is drawn over the scene — grips, markers, labels, a part moved
being previewed — is there, which the image of the view, rendered again off screen, leaves
out. The
screen's regions have handles of their own: `ribbon`, `card:<its command>`, `context_card`,
`tool_card`, `status_bar` ([Control protocol](control-protocol.md)).

A handle not drawn — a button moved to another group, renamed, gone — fails the shot, named:
`scripts/guide-shots.sh` catches what the headless tests cannot, having no window. These
images carry the interface's texts: they are made in each language.

**Why** framed regions and not the whole window annotated: a button stays legible at a page's
width; the whole window is shown once, numbered, on the page of the screen.

## Checks

The pages hold to the app and to their scenarios (`apps/guide/tests/guide/pages.rs`, read by
`pages::labels` and `pages::images`, fenced code left out):

- **The interface's words**: what a page quotes between « » is a text of `locales/fr.yml`
  exactly, its `$t(…)` references resolved (`skraft_i18n::texts`), a `%{…}` standing for the
  words the app puts there (« À propos de Skraft » is `À propos de %{app}`), or for none at the
  text's end (« Éditer le corps »). A text of placeholders only fits no label, it would fit
  any; a label without a word to translate (« 16:9 », « + », « PNG ») is not checked. « » are kept for the
  interface's words; other quotes (what one types, a file's name) are "…". A label renamed in the catalog fails the page that
  quotes it, named with its line.
- **The images**: every image a page shows (`![…](../images/<language>/<shot>.png)`) is a
  scenario's shot and is made; every shot is shown by a page; every file of
  `guide/images/<language>/` is a shot (a stale one: delete it). In French; in every language
  before a version's tag ([Translations](#translations)).
- **An image after the steps**: right after a numbered list, it belongs to the last step,
  indented as the steps' other images (three spaces); at the line's start it would stand out to
  the left of the list.

A quote wrapped over two lines is read as one; a « never closed in its paragraph matches no
label, and fails.

**Why** the words checked against the catalog and not written as keys in the pages: a page
stays plain Markdown, readable on GitHub as it is, and the check still holds it to the app.

## Coverage

**A feature brings its page, as it brings its tests.** Every command of the registry
([Commands](ui/commands.md)) but the debug menu's and the recent files' slots is quoted by its
label between « » in a page of `guide/fr/`, or its id is in `guide/undocumented.txt`, the
commands still waiting for theirs (`apps/skraft/src/guide_coverage.rs`, beside the registry:
the guide's crate cannot read it). The list only goes down: a command quoted leaves it, the
test says so; a new command fails the test until a page quotes it — or it is added to the
list, visibly, in its diff.

**Why** the commands and not the code: they are what the user sees and does, each with its
label; a tool, an action, a panel, a view are all one.

## Tool pages

**Every tool is presented whole, each on the same template**: what it does, where it is in the
ribbon and its shortcut, then these sections, in order — « Pas à pas » (the basic gesture, with
its images), « Taper les cotes » (what the measurements take at each step), « Les options »
(every option of its card), « Les touches » (a table: step, key, effect), « Bon à savoir » (its
messages, its limits), « Voir aussi ». `guide/tools.txt` names each tool's page;
`every_tool_page_follows_the_template` (`apps/skraft/src/guide_coverage.rs`) checks that every
tool of the registry is listed and that a page on the template has its sections, quotes every
option its tool's card shows (the tool started in a new document: names and choices) and every
message of its catalog (`tool.<name>.say`, plus the groups it shares, `say: tool.shape`). A
tool whose page is not on the template yet is marked `waiting`, a mark that only goes away.

**Why** the options read from the tool and the messages from the catalog: a new option or
message fails the test until its page says it. The keys are not checked: the hints say them
in sentences, a review reads them against the table.

**The sheet's tools** (« Annoter » and « Feuille », in « Mise en plan ») follow the same template, without « Taper les
cotes » or « Les options » when the tool has none; their « options » are what the entity info sets. What all
dimensions share is on a page of its own (`dimensions.md`), as is what places any element
(`place-element.md`). Commands that act at once, without a gesture, share a page
(`compositions.md`, `view-style.md`), as in Modelling (`bodies.md`); what only the entity info sets has one by
subject (`view-settings.md`, `explode-view.md`).

**The parts list** has no tools of its own, only a table and dialog boxes: its pages are by subject, what one
comes to do (`sort-parts.md`, `allowance.md`, `cutting-diagram.md`), off the template, grouped in the
menu under headings of their own (`guide_site.part`) or the buttons' words.

**Why** a page per tool or subject and not a section of a longer one: a page's address is the same in every language
and survives a heading reworded, so it can be sent to someone.

## Translations

A translation lives in `guide/<language>/`, one page per French page, the same file name,
and quotes the interface's words between “ ” (« » are French only), checked against
`locales/<language>.yml` as the French are against `fr.yml`; its images are made by the same
scenarios in `guide/images/<language>/`, the app launched in that language
(`scripts/guide-shots.sh --language <language>`).

A page is cut into **segments** (`segments::segments`): the blocks between blank lines — a
heading, a paragraph, a list, an image —, a fenced block whole. Each translated segment follows
the mark of the French one it comes from, its **fingerprint**: 12 hex digits of the BLAKE3 of
its words, spaces and line breaks collapsed, so that a paragraph wrapped again keeps it.

```markdown
<!-- src: 3f9a1c0b2d4e -->
A part is made of solids that add and take away.
```

`apps/guide/tests/guide/translations.rs` holds every language whole and up to date: each French
page translated, each French segment's mark there, in the French order, no mark of a French
segment changed or gone, no segment without a mark. `/sk-translate-guide <language>` (the
project's skill) translates only the segments `skraft-guide status <language>` lists, the
interface's words given by `skraft-guide labels <language>` (each French label's key and its
text there), then makes that language's images again. The English follows
[Writing English](english.md); a page that reads badly is rewritten under the same marks, which
follow the French only.

**The translations catch up at a version's tag**, not at each change of the French. Between two
tags they may lag: the tests hold them, and the other languages' pages to their catalog and
images ([Checks](#checks)), only under `SKRAFT_GUIDE_STRICT` (`pages::checked_languages`), set
by `scripts/check.sh --release`, which the `/sk-changelog` skill runs before a version's entry;
`scripts/check.sh` says by how much they lag. The checks of a page's structure (an image after
the steps) hold in every language always.

**A passage moved to another page** takes its translation and its mark along. When its French now
links to a page not translated yet, the translated segment keeps its old mark and links to a page
that exists: the tests follow every link, and the old mark has it translated again at the tag.

**Why** at the tag: the guide in other languages is read on try.skraft.app, published at the
tag only ([On the web](#on-the-web)); translating and making the images again at each merge
took longer than the change itself, for pages nobody reads before the tag.

**Why** segments and not whole pages: a translation read once stays as it is; a change to the
French asks again for the paragraphs it touched only. **Why** fingerprints in the page and not
a file beside it: the translated page says itself what it comes from, and stays readable.

## On the web

The guide is read on GitHub as it is (`guide/README.md`, the pages' Markdown and images), and
on **try.skraft.app/guide/**, published with the web app at each version's tag: the guide of
the version the web runs. `apps/guide-site` (`skraft-guide-site <out>`, run by
`scripts/build-web.sh` into `dist/web/guide/`) writes:

- each page of each language as HTML, `guide/<language>/<page>.html`: the Markdown as it is
  (`pulldown-cmark`), a link to another page or its section (`screen.md`,
  `view.md#le-menu-dune-pièce`) to its HTML, the images beside them
  (`guide/images/<language>/`), a translation's marks left as HTML comments;
- around each page, a bar, the top row of its sheet, kept at the top of the window while the
  page scrolls: the logo and the guide's name leading to its
  contents, as wide as the menu below, the [search](#search) field, the page's language,
  which opens the list of them all (the same page in each), the way to the
  app (`../../`); the site's few words from the catalogs (`guide_site.*`);
- under each page, a footer, the sheet's bottom row: the way out of the guide, to skraft.app
  (which sends the reader to their language), the source code and its licence on GitHub, on the
  right;
- one style sheet, `guide.css`, linked with its contents' version (`guide.css?v=…`): a browser
  keeping it in its cache takes the new one as soon as it changes, never an old sheet under
  new pages;
- the look of skraft.app, the home page: its paper, ink and accent (dark mode too), its fonts
  (IBM Plex Sans and Mono, OFL, kept in `web/fonts/` and served beside the pages), the page as
  a sheet in its double frame while the window has room for its margins, edge to edge in a
  narrower one, a section's number in a box, the images framed by a rule;
- each table in a box of its own, which scrolls sideways when the table is too wide: the page
  itself never does, whatever the window's width;
- an id on every heading, from its words as GitHub makes it (`#3-placer-les-tablettes`), so
  that a link to a section works in both; a test follows every link of every page;
- the contents, by part: `guide/README.md`'s « Pages » in parts, the ribbon's (a workspace,
  then a tab and its group), each heading's words from the catalog keys it names, so in each
  language (`ribbon.workspace.modelling`, `ribbon.tab.build` › `ribbon.group.draw`;
  `guide_site.part.*` for the parts that are no workspace); the site fails when a heading's
  French is not its keys', and a test when a page is in no part;
- a home page per language, `guide/<language>/home.md` (a page as the others, translated
  alike, in no part) as its `index.html`, with the menu beside it, its first entry the home
  (`guide_site.home`); a language without one gets the contents instead;
- a contents page per language when it has no home page, the parts and their pages numbered
  in that order, and a menu beside each page — the same parts, the page shown lit, kept in
  sight while the page scrolls ([over it on a phone](#on-a-phone)) —; `guide/index.html`
  sending the reader to their browser's language if the guide has it, else English.

### On a phone

Up to 700 px wide, the window itself scrolls and the bar keeps to one row: a button for the menu,
the logo, the search. The button opens the menu over the page, at the page shown; the
languages and the way to the app, which the bar has no room for, are its first row, above the
pages, which scroll alone. The button again, Esc or the search closes it. Without scripts, the
menu stays under the page.

**Why** the languages in a list and not side by side: each new one would take its width from the
search.

### Search

The bar's field searches the language's pages, by section: a heading starts one, up to the next.

- **The index**: `guide/<language>/search.json`, written with the pages — each page's title, each
  section's heading, its id and its words as plain text (the images', the comments' left out),
  the home page as `index`; and the names of the keys ([below](#keys)). About 220 KB for the
  French, fetched at the field's first focus only: a page read without searching never loads it.
- **Matching**: each word typed matches the start of a word, folded as the app's searches fold
  ([Components library](ui/components-library.md#search), `skraft_i18n::fold`): case
  and accents aside, the ligatures spelt out (`conge` finds « congé », `oeil` « œil »), written
  again in the page's script, which cannot call it; a section is found when it has them all, in its heading, its page's title
  or its text. Ranked by where they are (the heading first, then the page's title for its first
  section, then the text), how often (up to five times) and how close together (all within 60
  characters, then 200); the twelve first shown, the page and the heading over an excerpt
  around the first word found, the words lit.
- **The keys**: a key's name finds the key by any of its names, whole — `shift`, `maj` and `⇧`
  find « Maj », `esc` finds « Échap », `⌘` finds « Ctrl » —, in every language of the guide,
  from `skraft_i18n::Key::names` (its fixed names, its symbol, the catalog's `key.*`), the
  list the command palette reads a shortcut by too ([Commands](ui/commands.md)). A symbol is
  a word of its own, even against a letter (`⇧⌘Z`).
- **The page found**: a result's link carries the words, `profile.html?q=conge%20rayon#pas-à-pas`;
  the page opened lights them in its text, alike, scrolls to the first in the section the link
  leads to, and keeps them in the field; Esc (or the field's cross) puts it back and drops `q`
  from the address, so that the page read again is not lit.
- **The keyboard**: `/` brings the field, ↑ ↓ choose a result, Enter opens it, Esc closes the list, then
  empties the field.

The field fills its cell of the bar, a magnifier at its start and a cross emptying it at its end
(drawn as the magnifier, the browser's own hidden).

**Why** the start of a word, where the app's searches take any part of a name: a name is a few
words, a section a hundred; a part of a word would find `tab` in « portable », `rond` in
« arrondir ».

**Why** an index of its own and not a search engine (Pagefind, lunr): 320 sections are searched
in a few milliseconds by a page's script, with nothing more to build, install or keep up to
date; the matching is the guide's own — its keys, its French — and tested with it.

« Guide d'utilisation » (`app.guide`, the File menu, the command palette) opens
`try.skraft.app/guide/<language>/` in the browser, in the interface's language if the guide has
it, else English.

**Why** with the web app and not on skraft.app: the same repository and the same tag publish
it, with nothing to copy nor any token between two repositories; the home page only links to
it. **Why** not inside the app: the pages and their images would weigh on the web's wasm, and a
browser reads long text better.

## Running them

- `cargo nextest run --workspace -E 'package(skraft-guide)'`:
  `apps/guide/tests/guide/scenarios.rs` plays every scenario headless and checks the images'
  names are unique; `apps/guide/tests/guide/pages.rs` makes the [checks](#checks).
- `cargo run --bin skraft-guide -- check [scenario…]`: the same, saying which step fails.
- `cargo run --bin skraft-guide -- show <scenario>`: headless, each call's answer printed — to
  write a scenario (where a click lands, what a step made).
- `cargo run --bin skraft-guide -- save <folder> [scenario…]`: headless, each scenario's model
  written to `<folder>/<scenario>.skraft` — real files, the fuzzing's seeds
  ([Tests](tests.md#fuzzing)).
- `cargo run --bin skraft-guide -- status <language>`, `labels <language>`: what a translation
  lacks, the interface's words in that language ([Translations](#translations)).
- `scripts/guide-shots.sh [--language <language>] [scenario…]`: the images, again.
- `scripts/guide-shots-diff.py [--base <rev>] [--min <percent>] [name…]`: the images changed,
  measured and side by side ([Images](#images)).
- `cargo run --bin skraft-guide-site -- <folder>`: the site; `scripts/build-web.sh` then
  `scripts/serve-web.sh` to read it at `http://localhost:8080/guide/`.
