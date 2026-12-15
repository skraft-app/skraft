# Modified documents are saved automatically, and offered back at launch

- Status: accepted (2026-12-15; built)
- Design: [Autosave and recovery](../io/autosave.md), [When the app dies](../ui/loading.md#when-the-app-dies)

## Context

A user of the web app on an old machine saw it freeze again and again: a panic of the
interface's wasm, or the GPU taken away by the browser. Leaving the page lost all their work; on
the desktop, a crash lost any document never saved. Nothing was kept anywhere but in the app's
memory, and the crash's message was in the console only. Saving a large model took over a second
on the web, the whole interface frozen meanwhile.

## Decision

1. **The modified documents are saved automatically**, on the web and on the desktop alike: 3 s
   after their last change, nothing computing in them; their autosave goes when they are saved,
   unmodified again or closed. The user's file is never written.
2. **As a whole `.skraft` file**, read back by the file's reader. Made cheap first: a save
   keeps each solid's entry deflated and makes only those of the solids it has not met
   ([Saving again](../io/file-format.md#saving-again)).
3. **One session per running app**, held by a lock: a file lock in the local data folder on the
   desktop, a Web Lock over a folder of the page's private file system (OPFS) on the web. A
   session nobody holds is an app gone. Quitting deletes the app's session; a panic does not.
4. **A question at launch**: « Récupérer le travail non enregistré », the documents listed,
   Récupérer / Ignorer; a click beside it asks again at the next launch. The documents recovered
   open modified, with their files' paths.
5. **The crash's report travels with its session** (`crash.txt`): the question shows its cause
   and offers to report it; a session closed without a crash is asked about without. The crash's
   own message (the web's overlay, the desktop's box) says whether documents were saved.

## Alternatives considered

- **A silent restore of the session**, as a browser's tabs: no step, but a crash's documents
  come back unannounced, and dropping them takes closing each with « Ne pas enregistrer ».
  The user chose the question.
- **Entries apart, written incrementally** (the document's JSON, the B-reps once each): fewer
  bytes written, but a second reader of the format. Once the save keeps its deflated entries,
  the whole file costs about as little.
- **A journal of operations**, replayed at recovery: the lightest to write, but its replay
  hangs on the kernel's determinism across versions: fragile.
- **IndexedDB** rather than OPFS: everywhere, but a database for what are files; OPFS writes
  them as they are, and its folders map the desktop's.
- **The recovery on the start page only**, beside the recent files: discreet, easy to miss.

## Consequences

- A browser without OPFS (`createWritable`) or Web Locks has no autosave: the overlay then says
  that what was not saved is lost.
- A hidden tab gets no frames: its last changes wait for it to be shown again.
- The desktop's autosaves of a launch with preferences of its own go beside those preferences,
  never into the user's.
