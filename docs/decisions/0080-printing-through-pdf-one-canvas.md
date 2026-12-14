# Printing goes through a PDF, drawn on one canvas with the screen

- Status: accepted (2026-12-11; built for drawings, cutting diagrams and the parts list)
- Design: [Printing](../io/printing.md)
- Follows [0066](0066-cutting-plans-in-the-parts-list.md), which left a diagram's printing to
  a decision of its own

## Context

The app shows things meant for paper: a drawing's presentation, a group's cutting diagram,
later the parts list and labels. The drawing could already be written as a PDF (`krilla`);
nothing could be printed, and the cutting diagram was drawn on the screen only, straight on
egui's painter. The app runs on macOS, Windows, Linux and the web.

## Decision

- **Everything printed is a PDF first.** « Imprimer » makes the same PDF as « Exporter en PDF »
  and hands it to the system: PDFKit's print sheet on macOS, the browser's print dialog through
  a hidden frame on the web, the system's modern print dialog on Windows (its preview and job
  drawn by `Windows.Data.Pdf` with Direct2D; the classic dialog where it cannot open), the PDF
  viewer on Linux. The system's dialog gives the printer, the copies and the pages. (Windows first used the shell's « print » verb,
  which prints on the default printer without a dialog: issue #49.)
- **What is printed is drawn once, on a canvas** (`kit::paper::Canvas`: rectangles, lines,
  dashes, texts laid out by egui's fonts), which the screen implements with egui's painter and
  the PDF with a `krilla` page. A diagram's drawing (`diagram/draw.rs`, `Bins::paint`) knows
  neither; what only the screen does — hovering, lighting, tips — stays around it.
- **Texts are laid out by egui's fonts on both**, the PDF embedding the same faces (IBM Plex
  Sans at the weights egui uses, the key symbols for what Plex lacks): a dimension placed by
  its ink on the screen stands at the same spot on paper.
- **A box before printing** (an action box, decision 0067): the paper, its orientation, colours
  or black and white; the PDF is laid out for that page, the printer's dialog then choosing
  only where it goes.
- **Two ways to a page**, both kept: printing straight from where a thing is shown (a diagram's
  title bar), laid out automatically; and, later, the same drawings as elements of a drawing's
  sheet, laid out by hand.

## Alternatives considered

- **The system's print APIs, drawn into directly** (NSPrintOperation with a view of our own,
  GDI or XPS, GTK Print): three backends, none on the web, and the drawing written a third time.
- **HTML reports printed by a browser**, as OpenCutList's: natural on the web, but the desktop
  would need a web view (`wry`), a second layout engine, and page breaks HTML handles poorly.
- **Capturing egui's shapes** (the screen's painter recorded, its shapes turned into PDF
  paths): no change to the drawing code, but texts as egui's glyph layout of the screen's
  density, clipping and layers of the screen, and the interaction mixed in.
- **Measured text widths estimated by character count** (as the drawing's dimensions do): the
  diagram places its figures by their ink, which only real metrics give.
