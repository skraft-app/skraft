---
status: built
code: [crates/model/src/io/file.rs, crates/model/src/io/catch_up.rs, crates/model/src/settings.rs, apps/skraft/src/system/file.rs, apps/skraft/src/system/opened.rs, apps/skraft/src/docs.rs, packaging/]
---

# File format

What a `.skraft` file holds, how the operating systems hand one to the app, and the versioning
policy until version 0.1.0.

## Content

A **ZIP** (Deflate), whose entries are JSON — but the images:

```
model.skraft
├── manifest.json               {"format": "skraft", "version": 1, "revision": 0, "content": "model", "generator": "Skraft 0.0.1"}
├── document.json               the document: its structure, readable
├── view.json                   how it was last seen (workspace, cameras), when there is something to say
├── breps/<name>.json           the B-reps it is made of
├── cache/<name>.json           the B-reps computed from them
├── textures/<name>.<png|jpg>   the images of the materials' textures, as they came (stored)
└── thumbnail.png               a picture of the model, for the start page (stored)
```

- **`manifest.json`**, read first: the format, its version (a newer one is refused:
  `FileError::TooNew`), its [revision](#revisions) (a newer one refused:
  `FileError::TooNewRevision`; none: 0), what the file holds (`content`: `model`, or `materials` for a
  [`.skraftmat`](#materials-alone-skraftmat)) and the app that wrote it, for information.
- **`document.json`**: the serde serialisation of the `Document` — components, occurrences,
  the modules' [links](../model/bodies.md#links), the [generators](../model/generators.md) (each with its source),
  the parts' bodies with their profiles and `source` and their occurrences (`children`), the components' guides
  ([Tape measure and guides](../tools/tape-measure.md)), the drawing's presentations, sheets and compositions
  ([Drawing](../ui/drawing.md)), the catalog (`catalog`: its three tables, `materials`,
  `coverings`, `finishes`; an item's optional `description` and `url` written only when given), the settings
  (`settings`: display, units, `money`, its symbol and the costs' decimals; missing: default values), the cutting diagrams' settings per group (`cutting`: material, standard dimension, settings; [Parts list](../ui/parts-list.md)),
  the parts list's sort and numbering (`parts_options`, only once set; [Parts list](../ui/parts-list.md#sorting)). Its solids are the **names** of their entries. Indented,
  arrays of plain values on one line (`"transform": [1.0, 0.0, …]`): read with `unzip -p
  model.skraft document.json`.
- **`view.json`** (`FileView`): how the file was last seen, not part of the document — the
  workspace it was shown in ([Workspaces](../ui/workspaces.md#the-documents-workspace)), the 3D
  camera (its `roll` only when a free orbit left one, [Interaction](../tools/interaction.md#navigation);
  without it, none), the drawing's active sheet and board camera ([Drawing](../ui/drawing.md)). Written
  at each save, beside the document, never in its history: changing it neither modifies the
  document nor is undone, so a view changed and closed without saving is not kept. Absent when
  it holds nothing (`Document::to_file` writes none); missing or unreadable, it never fails an
  opening (`Document::file_view`: the defaults). A camera that cannot be one is ignored, the
  model or the board then framed whole; a sheet that is gone is left out; a sort strategy that
  does not read (a key of a later version) is left out alone, the user's defaults then followed.
- **The B-reps**: one entry each, SolidCore's record as JSON (its own `version`: the geometry
  schema). An entry's name is 128 bits of the BLAKE3 hash of that JSON: a solid used twice is
  stored once. `breps/` holds those the document is made of — the solids of the leaf bodies
  without a profile (imported, booleans' results, stretched askew); `cache/` those computed
  from them, kept to open without computing them again — the parts' shapes (present exactly when
  a part is not its single positive body), the profiled bodies' and the groups' solids. A
  cache equal to a source is that source. A file is refused when a solid it names is missing,
  caches included: they are not computed again on opening. A group's cache comes with its
  **face map** (`faces`, `faces_of`: its faces' names and the fingerprint of the solid they
  name, in the document's JSON, [Body nodes](../model/bodies.md#body-nodes)); a part's shape
  with its own when the kernel named it (`face_names`, `face_names_of`).
- **The images** ([Textures](../render/look.md#textures)): one entry each, its name its id
  (128 bits of the BLAKE3 hash of its bytes) and its kind's extension, not compressed again,
  the faces' and the [cores](../render/look.md#cores)' alike;
  `document.json`'s `assets` names them with their kind (`"<id>": "jpeg"`). A file naming an
  image it does not have is refused.
- **`thumbnail.png`**: what the model looks like, for the start page's recent files
  ([File tabs](../ui/file-tabs.md#start-page)) and the Finder's Quick Look on macOS
  ([below](#extension-and-file-associations)). Drawn at each save by the viewport's renderer
  (`Viewport::file_picture`): a parallel iso view framed on the whole model as the library's
  thumbnails, 480 × 270 pixels, in the light look whatever the theme, on a clear ground — drawn
  on black then on white, each pixel's coverage read from their difference —, so that the card
  shows it on the view's ground of any palette and mode. When the save cannot draw it (the
  document not shown, nothing drawn yet, the web, which cannot wait for the GPU), the one the
  file carried is written again. Read alone (`Document::file_thumbnail`), without the rest of
  the file; absent, or past 4 MB, the file has no picture. Optional: older files open as
  they are.
- **No dates** in the ZIP (1980-01-01) and entries in a fixed order: the same document gives
  the same bytes.

Opening reads every entry, then the document; then `Document::check` checks its invariants
(ids, the shapes in step with their bodies, known materials). In the browser: download and
file upload.

### Saving again

A save serialises, hashes and deflates only the solids it has not met. The document keeps
each solid's entry as a one-entry ZIP, its record's JSON deflated, by the solid's identity
(`Document::saved`, `io::file::SavedEntries`: the `Arc`'s address, checked by a `Weak`,
which keeps that address the solid's while the entry lives): made at a save, or taken as it is
from the file read. A save copies the entries it keeps into the file as they are
(`raw_copy_file_rename`), and makes the others; those of the solids gone are dropped at the
next save. A solid never changes behind its `Arc`, so an entry kept is the one a save would make:
the file is the same, byte for byte, as one written with none kept (tested). The history's
snapshots share the document's entries; a paste's fragment has its own.

Measured (`bench_save` in `io/file.rs`, dev profile): `ZeBigApparment.skraft` (778 B-reps, 62 MB
of JSON) saved in 870 ms with nothing kept, of which Deflate 70 %, and in 25 ms once opened;
`ZeRotor.skraft` 200 ms → 1 ms. The memory is the entries' compressed size (8.5 MB there).

**Why:** a save froze the web app — the whole interface, on its one thread — for a second
on a large model; an autosave saving every few seconds needs it to cost little. Keeping the
JSON rather than the deflated entry would have kept 7 times more memory and still deflated it.

### Untrusted files

A file may come from anyone. The size its ZIP declares for an entry only sizes a first
reservation, and reading stops with `FileError::TooLarge` past what the file may expand to: 256
times its size, at least 64 MiB, at most 4 GiB (1 GiB on the web). `view.json` stops at 1 MiB,
and is then ignored, as an unreadable view is.

Each B-rep entry passes SolidCore's validation of a record from outside (`Solid::check_read`,
`Brep::validate_file`): numbers finite and within 1e12, as many items as the entry's size pays
for, tolerances, ranges and references; one refused, the file is (`FileError::BadSolid`). A
record inline in a JSON (`Document::from_json`) passes the same validation within SolidCore's
floor of items, and one refused makes the JSON unreadable. The kernel validates a record only
once it converts it, and the mesher not at all.

**Why:** a forged size of a few bytes aborted the app, an allocation failure being impossible to
catch, and lost the other tabs; a few hundred kilobytes could fill the memory. Real files expand
less than 10 times, so the limit leaves them a wide margin.

`Document::to_json` / `from_json` keep the document as **one JSON, its B-reps and images
inline** (an image's bytes in base64): what a
recording of the journal starts from ([Control protocol](../control-protocol.md)) and what
`model.document` shows, and the tests'. It is not a file the app opens.

### Why

- **The B-reps are 95 % of a model** (`ZeTable.skraft`: 220 of 227 kB as one JSON, half of
  them caches); compressed, the file is 9 times smaller (25 kB), and reads as fast.
- **JSON for the B-reps too**: SolidCore's native binary body (`solidcore_record::native`,
  `SCBREP05`) measured 40 % larger than the JSON, and still 30 % larger compressed, slower to
  read; it versions the same geometry schema. The JSON stays readable.
- **A ZIP** rather than one compressed JSON: entries apart (the structure readable alone, B-reps
  shared by name, binary assets — textures, a thumbnail — beside them), a standard every tool
  opens. Deflate in Rust (`zip` + `miniz_oxide`) builds for the web as well.

Decision record: [The .skraft file is a ZIP of JSON entries](../decisions/0039-file-format-zip-of-json-entries.md).

## Materials alone (`.skraftmat`)

The materials of a model, exported to be imported into another: **the same container**,
`content: "materials"`, holding a document without geometry (`Document::materials_fragment`:
its root empty, the materials, their images, every definition of properties) — as the
clipboard's fragments are documents ([0017](../decisions/0017-copy-paste-fragments-and-app-clipboard.md)).
`Document::materials_file` writes one (the Matières panel's export button: a menu, all the
materials or one, the file named after it),
`Document::read_file` reads either kind with what it holds (`from_file` refuses a
`.skraftmat`: `FileError::MaterialsOnly`). Imported (`Operation::ImportMaterials`, a graft):
a material equal to one of the model's is that one, the others added with their images, the
definitions of their properties taken in (renamed where they contradict,
[Properties](../model/properties.md#pastes-and-imports)). A `.skraftmat` opened — the panel's import
button, a double click — is imported into the model shown (a new one from the start page).
A library of materials is a folder of them.

Decision record: [Textures by box projection, materials alone in a .skraftmat](../decisions/0041-textures-and-materials-files.md).

## Drawing templates (`.skrafttpl`)

A drawing's template ([Drawing](../ui/drawing.md#templates)): **the same container**,
`content: "template"`, holding a document whose only content is its drawing — one presentation,
its sheets and the compositions they place, without views, their images (`Document::template_of`,
`template_file`). `from_file` refuses it (`FileError::TemplateOnly`); opened, it goes into the
library and makes a sheet, or a presentation when it holds several sheets.

## Extension and file associations

**Extension `.skraft`**, MIME type `application/x-skraft` (a subclass of `application/zip`
on Linux); **`.skraftmat`**, `application/x-skraft-materials`, likewise. The installers
associate them with the app (`packaging/`): exported UTIs `app.skraft.document` and
`app.skraft.materials` and their document types on macOS, a ProgId each on Windows, a
shared-mime-info type each and the `.desktop` entry's `MimeType` on Linux. A file double-clicked
reaches the app as an argument (Windows, Linux: a new instance) or as an Apple Event « open
documents » (macOS, launched or running: winit does not handle it, the app installs its own
handler when it will finish launching); either way it waits in a queue
(`apps/skraft/src/system/opened.rs`) and opens in a tab of its own at the next frame — a
`.skraftmat` imported into the model shown.

**Quick Look on macOS**: Skraft.app carries two extensions (`packaging/macos/quicklook/`,
built by `scripts/build-quicklook.sh`), for `app.skraft.document`: the thumbnail the Finder
draws in place of the icon, and the preview on Space (macOS 12 and later). Both show
`thumbnail.png`, found through the ZIP's central directory and read alone, stored as it is; a
file without it, or not written as the app writes it, keeps the document icon. They run
sandboxed, signed ad hoc with their entitlements before the app (never `--deep`, which would
sign them again without). Without a picture, a file has the document icon macOS draws
(`CFBundleTypeIconSystemGenerated`): a page badged with the app's icon, its extension under
it. Windows and Linux show the app's icon only.

**In the browser, the file pickers do not filter** (« Ouvrir », « Importer », materials
imported; an image for a texture still does): any file can be picked, and it is taken by its
extension like a file dropped on the window — opened, imported, or refused with the formats
the app takes. **Why:** iOS turns an `accept` extension into a system file type and drops
those it does not know, filtering on the others alone: a `.skp` some app on the device
declares left the `.step` files greyed out, and `.skraft`, which none declares, was picked
only because nothing was left to filter on.

## ZIP archives

Skraft opens a `.zip` picked in « Ouvrir », dropped on the window or named on the command line
(`zipped_files`, called by `Inbox::put_opened`):

- It opens every `.skraft`, `.skraftmat` and `.skrafttpl` file in the archive, in any folder. It
  skips the `._` files that macOS adds when it compresses. STEP and SketchUp files in an archive
  are not imported.
- An archive without any of them, but with a `manifest.json` at its root, is a Skraft file that
  was renamed: it opens under its former name (`Buffet.skraft.zip` and `Buffet.zip` both give
  `Buffet.skraft`).
- Any other archive is refused (`FileError::EmptyArchive`).

A model opened this way has a name but no path (`docs::Source::Named`): saving it asks where to
write a `.skraft` file, the archive is never written to, and it does not join the recent files.
What the archive expands to has the same limit as [a file](#untrusted-files), and each file it
holds is then read within its own.

The installers do not associate `.zip` files with the app.

**Why:** GitHub only accepts a fixed list of extensions in an issue. `.zip` is one of them and
`.skraft` is not, so the models attached to bug reports arrive as archives, either compressed or
renamed.

## Version 1 until 0.1.0

The `0.0.x` versions are test builds, x going up by one at each build sent to testers. Between
them the format changes without a new version; a build that breaks older files says so in its
changelog entry. Version 0.1.0 locks the format: versioning and backward compatibility start
there.

### Revisions

Until 0.1.0, a change whose conversion is mechanical may come with a **step** that brings older
files through it, rather than breaking them. The manifest's `revision` (and a document's JSON's,
`Document::to_json`) counts those steps: `catch_up::STEPS[n]` (`crates/model/src/io/catch_up.rs`)
brings a `document.json` at revision `n` to `n + 1`, on its JSON, before it is read as a
`Document` — the model's types keep no trace of the older shape. `REVISION`, the number of
steps, is what a build writes; a file without `revision` is at 0, one newer than the build is
refused. A step is added, never changed nor removed, each with a file of its revision in the
tests; a change without a step breaks older files, as before. At 0.1.0 the module goes, steps and
counter.

The steps so far:

| Revision | Date | What it brings older files through |
|---|---|---|
| 1 | 2026-11-30 | The catalog's items typed by family then by type ([decision 0064](../decisions/0064-material-standards-and-parts-list-groups.md)): `kind` → `type`, what the type does not hold dropped |
| 2 | 2026-12-02 | A group's cutting settings name their common lengths alike for every type: `kerf` → `spacing`, `trim` → `margin` |
| 3 | 2026-12-04 | A part's groups of bodies are compositions ([decision 0073](../decisions/0073-group-and-compositions.md)): a body definition's `group` → `composition` |
| 4 | 2026-12-07 | Assemblies are modules ([decision 0074](../decisions/0074-modules.md)): every key `assembly` → `module` (a component's kind, a link's source), a property definition's `applies_to` value `assembly` → `module` |
| 5 | 2026-12-11 | Draft is Taper ([Tapers](../tools/taper.md)): a body node's operation `{"draft": …}` → `{"taper": …}` |
| 6 | 2026-12-11 | A generated body is named after what its generator makes ([Generators](../model/generators.md#the-parts-made)): a body definition whose `source` is `generated` loses its `named` |
| 7 | 2026-12-14 | A generator made in the part it consumed says so ([Generators](../model/generators.md#making-and-changing-them)): `in_place` set on a generator whose parts no module but the root holds alone, nor, chained, modules standing for them |
| 8 | 2026-12-14 | A generator keeps its frames, its parts' axes read from them ([decision 0085](../decisions/0085-generators-keep-their-frames.md)): an output's `placement` → `frame`, its value the same |
| 9 | 2026-12-20 | The code's names follow the control protocol's ([Bodies](../model/bodies.md#the-model)): a part's `defs` → `bodies` and its `bodies` → `children` (a component's part, a generator's `source`), an occurrence's and a generator's output's `def` → `body`, a property definition's `applies_to` values `body` → `body_occurrence` and `body_def` → `body` |
| 10 | 2026-12-20 | A module holds its `children`, as a part does ([Data model](../model/data-model.md)): a module's `occurrences` → `children`, a property definition's `applies_to` value `occurrence` → `component_occurrence` |
| 11 | 2026-12-29 | The parts list's sort is the document's ([decision 0097](../decisions/0097-parts-list-options-in-the-document.md)): `view.json`'s `parts_sort` → the document's `parts_options` (put in its JSON before the steps, `catch_up::with_view`), one that does not read dropped |
| 12 | 2026-12-30 | A view shows several groups of the parts list, within occurrences ([decision 0100](../decisions/0100-drawing-what-a-view-shows-two-filters.md)): a base view's subject `{"group": g}` → `{"groups": {"groups": [{"group": g}], "within": []}}` |
| 13 | 2026-12-30 | A sheet's parts list keeps groups of the parts list ([Drawing](../ui/drawing.md#parts-lists)): `by_material` → `by_group`, `material` → `groups` for a generic material, which is one group; a filter on another material is dropped, the table showing every group |
| 14 | 2027-01-01 | A document has its money's symbol, no longer a currency's code ([Properties](../model/properties.md#money)): the settings' `currency` → `money` (`EUR`, `USD`, `GBP` → `€`, `$`, `£`, another code as it is); a property's `{"money": {"amount": x, "currency": c}}` → `{"money": x}`, its own currency dropped |
| 15 | 2027-01-02 | Every element of a sheet can be anchored ([decision 0109](../decisions/0109-drawing-one-point-places-an-element.md)): an occurrence's `corner`, in its `place`, → its element's `anchor`, and its `at`, measured from that corner → from the paper's bottom left |
| 16 | 2027-01-02 | A text says which point of its box it is placed by ([Drawing](../ui/drawing.md#the-point-an-element-is-held-by)): `centred` → `by`, the middle of its bottom |
 **Why:** a counter tells apart what the content cannot (a field keeping its name and
changing its meaning); steps on the JSON keep the older shapes out of the model.

Decision records: [File format version 1 until the first release](../decisions/0010-file-format-v1-until-release.md),
[Format revisions during the test builds](../decisions/0065-format-revisions-during-test-builds.md).
