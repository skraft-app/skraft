---
status: built
code: [apps/skraft/src/system/print.rs, apps/skraft/src/system/print/windows.rs, apps/skraft/src/system/print/windows/preview.rs, apps/skraft/src/kit/paper.rs, apps/skraft/src/workspaces/parts/diagram/print.rs, apps/skraft/src/workspaces/parts/table/print.rs, apps/skraft/src/workspaces/parts/table.rs, apps/skraft/src/workspaces/parts/diagram/draw.rs, apps/skraft/src/workspaces/parts/diagram.rs, apps/skraft/src/workspaces/parts/dialogs/print.rs, apps/skraft/src/app/dialogs.rs, apps/skraft/src/app/documents.rs, apps/skraft/src/workspaces/drawing/pdf.rs]
---

# Printing

What the app shows for paper — a drawing's presentation, a group's cutting diagram, the parts
list — is
**printed through a PDF**: the same file « Exporter en PDF » writes, handed to the system's
printing, whose dialog chooses the printer, the copies and the pages. Decision record:
[Printing through a PDF, on one canvas](../decisions/0080-printing-through-pdf-one-canvas.md).

## Printing a PDF

`system::print::print_pdf` takes the PDF's bytes and its file name:

- **macOS**: PDFKit's print operation (`PDFDocument::printOperationForPrintInfo`, the shared
  print info), its dialog a sheet over the window — it does not block the event loop. A page
  larger than the printer's paper is shrunk to fit, the others printed at their size
  (`PageScaleDownToFit`): a drawing printed on its paper keeps its scale. The document and its
  operation are kept until the next print (`LAST`): the sheet runs after the call returns, and
  the operation does not keep its document — freed, it crashes the app.
- **Windows** (`print/windows.rs`): every page is drawn by `Windows.Data.Pdf`'s renderer
  (`IPdfRendererNative`) into a Direct2D command list, placed on the paper (`placement`, as on
  macOS: turned a quarter when the orientations differ, shrunk when larger, centred) — the
  `Painter`, for the preview and the job alike; the job sends the pages to a Direct2D print
  control, an XPS job of vectors and text. Two dialogs:
  - **the modern one, with its preview** (`print/windows/preview.rs`), on Windows 10 and 11:
    WinRT's `PrintManager` for the window (`IPrintManagerInterop`), its task set to the first
    page's orientation and, when it is one, its paper (A4, A3, Letter), the paper and a set of
    pages offered. Its document source, ours (`Source`, a COM object), is called by Windows from
    threads of its own, its state behind a lock: `Paginate` gives the page count for the paper
    shown, `MakePage` draws a preview page on a DXGI surface of the size asked, `MakeDocument`
    sends the pages chosen. Each call is logged (`RUST_LOG=skraft=info`).
  - **the classic one** (`PrintDlgEx`, modal over the window), where the modern one cannot open:
    the default printer set as above; the printer, the pages, the copies chosen there; the
    paper measured on the printer's context, the dialog's settings made a print ticket, the job
    run on a thread of its own.

  A failure after the dialog comes back through the inbox as a toast, its step named.
- **Linux**: no print dialog common to the desktops: the PDF, written the same way, opened in
  the system's viewer (`system::open::file`), which prints.
- **Web**: the PDF in a hidden frame of the page (`skraft-print`, out of sight but laid out),
  whose `print()` opens the browser's dialog once it has loaded; the previous print's frame
  and its blob URL given up.

`App::deliver_pdf` sends a PDF made by the app to the printer or, else, to a file (a download on
the web); a failure is a toast (« L'impression n'a pas pu être lancée »).

**Why** not the shell's « print » verb on Windows: it prints on the default printer without a
dialog (issue #49). **Why** not the PDF opened in the viewer, as on Linux: a step more, and the
viewer's own print path. **Why** the modern dialog first: the classic one has no preview, and
Windows 11 may show it in the modern dialog's frame with « no preview » — only an app's own
document source fills it.

**Why** no print dialog of our own: the system's knows the printers, their papers and margins,
and shows its own preview; Skraft lays out the pages, the system sends them.

## The canvas

What is printed is drawn once (`kit::paper`): a `Canvas` takes rectangles (a fill, an outline
centred on their edges), discs, areas with holes, polylines, dashed ones, and texts laid out in a
font, turned about their top left; in points, y down. Two implement it:

- **egui's `Painter`**, for the screen;
- **`PdfCanvas`**, a page of a `PdfDocument` (`krilla`): colours and their opacity as the PDF's,
  a disc as four cubic quarters, an area by its borders (the screen's by its triangles), each text row drawn as real text (selectable, searchable) at
  its glyphs' baseline, in runs of one font — IBM Plex Sans at the weight egui laid it in (400,
  or 600 for the kit's semibold), the key symbols' font for the characters Plex lacks (`↻`), as
  egui falls back. The fonts are embedded, subset.

**Texts are laid out by egui's fonts on both** (`Canvas::layout`, the context's fonts for the
PDF): what is placed by a text's ink (`paper::ink_of`, a diagram's dimensions) stands at the
same spot on paper as on the screen.

**Papers** (`Paper`): A4, A3, US Letter, landscape or portrait.

## The page

The parts list and the cutting diagrams share one page (`kit::paper`, both printed by
`paper::print`), made for the workshop: **black ink on white, nothing filled in grey**
(`Inks::PAPER`), the parts' colours and the materials' chips the only colours.

- **Margins of 5 mm** (`MARGIN`): about the least an office printer leaves unprinted (4 to
  5 mm); the PDF is made before a printer is chosen, and the system's dialog shrinks a page its
  printer cannot reach.
- **A heading on the first page only** (`heading`, its texts a `Heading`), one line: the title
  at the left (« Liste des pièces », « Calepinage · CP Bouleau / 18 »), the document in bold,
  the date and the document's unit (« Millimètres ») at the right; no rule under it, the first
  table's frame is one.
- **A foot on every page** (`footer`), small, in the bottom margin: the document, the title and
  the date at the left, the page's number at the right (« 2 / 3 »).
- **A thin vertical bar between a text's parts** (`runs`): the catalogs' « · » (`SEP`), drawn as
  a bar on paper only (« Calepinage | CP Bouleau / 18 », « 10 | 2,46 m² »).
- **Blocks laid from the top, page by page** (`Pages`): a block on a new page when it does not
  fit what is left; a table kept whole on a page when it fits one, else broken across pages,
  its first rows at least with its title.

**Why** no grey fills: they spend a printer's ink and say nothing a rule does not. **Why** the
heading on the first page only: the foot names every page.

## Tables

A **printed table** (`paper::Table`): a title row (18 pt) in its frame, its columns' headers, its
rows (14 pt); framed in the ink (1 pt), its grid lighter (0.6 pt), a rule in the ink under the
headers, and above a last row of totals. Its texts 8.5 pt, its headers 7.5 pt, each column
aligned (a letter centred in bold, a name at the left, a number at the right) and as wide as its
widest text but one, `fill`, which takes what is left (a name).

- **Its title** (`Title`): a material's chip (`circle`, its colour outlined in the ink), its text
  (bold from a byte on: a group's dimension), a note at its right end (« 38 pièces | 7,84 m² »),
  a count in its corner, white on black (« × 2 »), in the error's colour for the parts not
  placed.
- **A cell** (`TableCell`): its text, faint or bold or bold from a byte on, a chip before it,
  the screen's info marks at its right end (`Mark::Mirror`, the copy tools' mirror drawn in
  lines), not words.
- **Broken across pages**, each slice a whole table: its title followed by « (suite) » (its note
  left out), its headers again (`draw`'s `continued`).
- **Within a cell of another** (`Edges::Within`, a layout's parts): no outer lines but its last
  row's rule, its grid meeting its host's.

A **row of figures** (`figures`): framed cells, each its label small over its value, the first
large (a diagram's efficiency).

## Cutting diagrams

The diagram shown in the parts list ([Parts list](../ui/parts-list.md#a-groups-cutting-diagram))
has, in its title bar, the printer's icon (`parts_list_diagram:print`, « Imprimer le calepinage »)
and the export's (`parts_list_diagram:pdf`, « Exporter le calepinage en PDF »). Each opens **the
print box** (`parts/dialogs/print.rs`, an action box of
[Presets and action boxes](../ui/presets.md), its dictionary `print`): « Papier » (A4, A3,
Letter), « Orientation » (« Paysage », « Portrait »), « Couleurs » (« Couleurs », « Noir et
blanc »); A4 landscape in colours by default, Letter in inches; the last run's choice kept in the
preferences. Its button, « Imprimer » or « Exporter », makes the PDF at once from the solution
shown (`diagram::pdf`: it is cached, never computed again), then prints it or asks where to save
it (`Table - Calepinage · CP Bouleau - 18.pdf`).

The pages (`diagram/print.rs`), on [the page](#the-page):

- **The figures first**, in a row of cells: the efficiency large, each stock used (how many, of
  how many when counted: « 3 / 6 »), the offcuts kept, the cuts, the cost, the parts (« 38 | 1
  non placée »); then, when there are some, **« Pièces non placées »**, a table in the error's
  colour: each part's letter, name, count and why.
- **Then each layout in its frame**, identical sheets or bars once: its title row its numbers
  among all the bins (« 1 / 4 », « 1 … 3 / 6 » for three alike) and its name, its count in the
  corner from two on (« × 3 »); its drawing in a cell and its parts in the next, their grid
  against the frame — **beside the drawing on a landscape page, under it on a portrait one**;
  its efficiency at the frame's foot (« Rendement 78,4 % »).
- **A sheet on a page of its own**, the first under the figures when it fits there; **bars one
  after the other** while they fit. **All at one scale**, as large as a page's frame leaves
  room for (a portrait page keeping at most 40 % of its height for the parts): their sizes
  compare, as on the screen.
- **The drawing is the screen's** (`Bins::paint`: offcuts hatched, parts in their colours with
  their letter and dimensions, placed by the origin, the saw's cuts, the first cuts lit if the
  group's settings say so, the origin's cross, the stock's size outside it), finer on paper
  (`Look::paper`): lines 0.5 pt, a cut 0.6 pt whatever its kerf, the dimensions at 80 % of the
  screen's.
- **Black and white** (`Look::paper(false)`): the parts white, outlined in the ink; the
  dimensions changed by an allowance stay red, grey on a black printer.

The diagram's drawing (`diagram/draw.rs` and the bins' `paint`) is the screen's: `draw_bin`
gives a bin's pieces and cuts their hover first, then paints it on egui's painter with what is
lit; the print paints it with nothing lit.

Known limit: a layout's frame is not broken across pages: a sheet with more parts than a
landscape page's height holds runs past its foot.

## The parts list

The list's title bar has the same two icons (`parts_list:print`, « Imprimer la liste des
pièces »; `parts_list:pdf`, « Exporter la liste des pièces en PDF », `print::buttons` for both
bars). Its box is the diagram's, its choice apart (`ListChoice`, dictionary `print_list`): A4 —
Letter in inches — **portrait** by default, and « Un groupe par page » (`print:per_group`); no
« Couleurs »: the list's letters have none on the screen, nor on paper.

**What the screen shows** (`PartsListState::list_pdf`): the selection's parts when it holds some,
the groups not hidden by their eye, their rows sorted as shown (`table/print.rs`), on [the
page](#the-page):

- the **summary** first, unless hidden by its eye: « Récapitulatif » in its title row, a row per
  group (its material's chip, its title as the screen's, the dimension in bold), its count, its
  total, mass and cost in the screen's columns, a « Total » row in bold when there are masses or
  costs;
- then **each group**, its title row its material's chip and its title (« CP Bouleau / **18** »,
  the material and the slash regular, the dimension bold, as the screen's), its count and total
  at the right (« 38 pièces | 7,84 m² »); its table the screen's columns, the letters bare and
  bold, a mirrored part's mark at its name's end, as the screen's (`rows_table`, a cutting
  diagram's layout printing its parts with it).

**The groups follow one another**, a group kept whole on a page when it fits one, else broken
across pages, « (suite) » after its title and its columns' headers again on each; with « Un
groupe par page », the summary alone on the first page, each group starting a page of its own —
to hand out by material or machine.

## Drawings

« Imprimer » (`drawing.print`, Cmd+P, the ribbon's « Présentation » group and the File menu)
prints the presentation shown: the PDF of « Exporter en PDF », made at the same moment, once the
document's textures are ready ([Drawing](../ui/drawing.md#pdf)).
