---
status: built
code: [apps/skraft/src/system/autosave.rs, apps/skraft/src/app/autosave.rs, web/store.js, web/index.html, apps/skraft/src/system/crash.rs, apps/skraft/src/docs.rs]
---

# Autosave and recovery

The modified documents are saved automatically, apart from their files; an app gone without
closing them — a crash, a process killed, a page left — has them offered back at the next
launch, with the report of the crash that ended it. This page covers what is saved and when,
where, the question at launch and the crash's report.

Decision record: [Modified documents are saved automatically, and offered back at launch](../decisions/0087-autosave-and-recovery.md).

## What is saved, and when

A **modified** document ([File tabs](../ui/file-tabs.md): its history's revision not the one
last saved) is written **3 s after its last change**, nothing computing in it (`busy`, an
import): a burst of changes writes it once (`app/autosave.rs`, `autosave_documents`, each
frame, a frame asked when the next one is due). It is written as a **whole `.skraft` file**,
the one a save would write — its view and its picture too —, which the file's reader reads back
([File format](file-format.md)); a save making only the entries of the solids it has not met
([Saving again](file-format.md#saving-again)), it costs some 60 ms on a large model in the
browser. The user's file is never written. The GPU lost, the documents are written at once,
without the 3 s ([GPU lost](../render/display.md#gpu-lost)).

A document saved, unmodified again (undone to its saved state) or closed — whatever the answer to
« Enregistrer les modifications ? » — has its autosave deleted. A document recovered is
modified from the start (`Doc::saved_at` a revision its history never reaches), and is never
`blank`: a file opened does not take its place.

## Where: one session per app

Each running app has a **session**: a folder of its own, held by a lock while the app lives
(`system/autosave.rs`, `Store`). A document is `doc-<id>.skraft` and what it was,
`doc-<id>.json` (its path, its tab's name, when it was written); `crash.txt` the report of the
crash that ended the app, when one did. A folder whose lock nobody holds is an app gone: its
files are the ones to offer back.

- **Desktop**: `autosave/<millis>-<pid>/` in the local data folder (`%LOCALAPPDATA%\Skraft`,
  `~/Library/Application Support/Skraft`, `~/.local/share/Skraft`), or beside preferences of
  its own (`SKRAFT_PREFERENCES`: `<file>.autosave/`, a launch apart — a developer's, a test's —
  never mixing with the user's). The lock is `lock`, a file lock (`File::try_lock`) the system
  releases when the process dies, as the control channel's registry does. Writes go to a
  thread of their own, in the order asked, each file written beside and renamed.
- **Web**: the page's private file system (OPFS), `autosave/<session>/`, held by a **Web Lock**
  (`skraft.autosave.<session>`) for as long as the page lives (`web/store.js`, the page's
  `skraftStore`; its tasks queued in order, a failure logged, never thrown). The browser is
  asked once to keep the files (`navigator.storage.persist`). Two tabs have two sessions; a tab
  open never sees its documents offered in another. Without OPFS, `createWritable` or Web Locks,
  no autosave: a warning in the console.

The app's **quitting** (`on_exit`, its documents answered for) deletes its session. Nothing
else does: a panic unwinding drops the app, whose documents are then the ones to keep.

## The question at launch

At launch the sessions nobody holds are read (the desktop at once, the web once its promise
answers); those left empty are deleted. If they hold documents, the start page shows
**« Récupérer le travail non enregistré »** (`recovery_prompt`):

- after a crash, its cause first — « Skraft s'est arrêté sur une erreur : » and the message, in
  grey —, then « Ces documents n'étaient pas enregistrés : »; else « Skraft s'est fermé avant que
  ces documents soient enregistrés : »;
- the documents, their names in semibold (one never saved « Sans titre.skraft »), each with
  when it was last written (« à l'instant », « il y a 5 min »);
- « Les récupérer ? »; the foot: **Signaler l'erreur** after a crash (the report copied, a
  GitHub issue prefilled with it opened: the user completes and sends it), **Ignorer**,
  **Récupérer**.

**Récupérer** opens them, modified, each with its file's path — in place of that file's tab if
it is open unmodified (the desktop's reopening of the last documents) — and writes them at once
in this app's session; then the sessions they came from are deleted. **Ignorer** deletes them.
A click beside the box leaves them for the next launch.

## The crash's report

The crash writes its report into its session: on the desktop the panic hook (`system/crash.rs`,
beside `crash.log`), on the web the page's overlay (`skraftStore.crashed`). Only a session that
died on an error has one: a page left with documents modified is asked about without. Both say
what the session holds: the desktop's crash box adds « Vos documents modifiés ont été sauvegardés
automatiquement… » when it holds documents; the web's overlay says to reload to recover them,
or only to reload, or — without autosave in that browser — that what was not saved is lost
([When the app dies](../ui/loading.md#when-the-app-dies)).

### Sent as a public issue

« Signaler » posts the report on GitHub, where anyone reads it, so it leaves nothing of the user
nor of the machine that built the app (`system/report.rs`):

- **Cleaned where it is made** — the desktop's panic hook before `crash.log` and the session, the
  web's before the page gets the message and the stack — and again when a session's report is
  read (one kept by an older version, or by the page alone: a trap, the GPU lost): the user's
  folder as `~`, their account's name as `<user>`, the names of documents, models and exports
  (`.skraft`, `.skp`, `.step`, `.stl`, `.3mf`, `.pdf`, images) as `<file>.skraft` — folder and
  extension kept; web addresses as their file's name; the build's paths cut to their crate
  (`egui-0.33.0/src/ui.rs`, `library/core/…`).
- **The build's paths left out at compile time** for what is shipped: the CI's release builds,
  desktop and web, remap the cargo, rustup and workspace folders (`scripts/remap-paths.sh`,
  `--remap-path-prefix`); a developer's builds do not (flags of their own rebuild everything),
  their reports cut at runtime.
- **The issue** (`issue_url`): titled by the error; above the report, a note — an HTML comment,
  gone once sent — that it will be public and what was removed, then « Ce que je faisais quand
  c'est arrivé : ». The report keeps only the backtrace's frames of the app's code, each run of
  others as `…`, and is cut to keep the address under 2.5 KB: GitHub errs (500, 414) from some
  7 KB, and signed out, its sign-in page carries the address again encoded (`return_to`), about
  twice as long. A cut report ends by saying the whole one is in the clipboard, where the button
  copied it.

### The frames' names

The executables shipped carry no symbols (some 30 MB on macOS), so their backtraces have no
function names. A frame of the app's executable then says where it is, `skraft+0x1a2b3c`
(`system/frames.rs`): the call's offset from the address the executable was loaded at, the same on
every computer. The issue keeps those frames. The ones of the system's libraries stay as they are,
and a build with its symbols (a developer's) keeps its names.

The release workflow saves each platform's symbols and publishes them with its installers, as they
must outlive the run's artifacts: `Skraft-<version>-<platform>.symbols.gz`, a sorted list of
offsets and names, on macOS and Linux (`scripts/save-symbols.sh`); the linker's `.pdb`, zipped, on
Windows. To read a report:

```sh
scripts/symbolicate.sh report.txt                       # the symbols of the version it names, downloaded
scripts/symbolicate.sh report.txt Skraft-….symbols.gz   # or a file at hand
```

It reads macOS and Linux reports. A Windows one needs LLVM's `llvm-symbolizer`, with the `.pdb`
beside the `Skraft.exe` of the same version renamed `skraft.exe`:
`llvm-symbolizer --relative-address --obj=skraft.exe 0x1a2b3c`.

What no rule finds — a part's or a material's name in a message — stays: the user reads the
issue before sending it.

## Limits

- A hidden browser tab gets no frames: its last changes are written when it is shown again.
- The last 3 s of changes before a crash may be missing; the overlay says so.
- The sessions of the apps gone are found once, at launch.

**Why:** a web user lost all their work at each freeze of an old machine, and a crash on the desktop
lost a document never saved. A whole file rather than entries apart keeps one reader, tested
everywhere; a question rather than a silent restore lets the user drop what they no
longer want, and says what happened.
