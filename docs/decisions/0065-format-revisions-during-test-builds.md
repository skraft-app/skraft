# Format revisions during the test builds, their steps dropped at 0.1.0

- Status: accepted (2026-11-30; the counter and its empty list of steps built)
- Design: [File format](../io/file-format.md#revisions)
- Amends [0010](0010-file-format-v1-until-release.md): older files may be converted until 0.1.0

## Context

[0010](0010-file-format-v1-until-release.md) keeps the format at version 1 until 0.1.0, older
files not read: no converter. With testers, a change of the format breaks the files they made
with the previous build. The typed materials of 0064 (on its branch) would break every file
with materials, where the conversion is mechanical. Decided on 2026-11-30 (questions /
answers).

## Decision

- **A revision counter within version 1**: `revision` in the manifest (and in a document's
  JSON, [`Document::to_json`]), written by every build, none read as 0. The version stays 1.
- **Steps, one per revision**: `catch_up::STEPS[n]` brings a `document.json` at revision `n` to
  `n + 1`, on its JSON (`serde_json::Value`), before it is read as a `Document`: the model keeps
  no trace of the older shape (no alias, no former field). A step is added, never changed nor
  removed, each with a file of its revision in the tests. `REVISION` is the number of steps.
- **A newer revision is refused**, as a newer version (`FileError::TooNewRevision`).
- **Allowed, not required**: a step is written when a change would break testers' files and
  its conversion is mechanical; otherwise, as before, the changelog says that older files break.
- **At 0.1.0 the module goes**, steps and counter: version 1 is locked as it is then, and
  0010's versioning starts.

## Alternatives considered

- **No converter** (0010 as it was): every change of the format costs the testers their files.
- **Recognising the older shape by its content**, without a counter: a field keeping its name
  while changing its meaning (a scale, a unit) cannot be told apart.
- **A new version per change**: 0010's versioning, with its compatibility to keep past 0.1.0.
- **Serde aliases and defaults in the model**: the older shapes spread in the model's types,
  to clean out at 0.1.0 one by one.

## Consequences

- A file is read twice when behind (its JSON, then the document): only files of an older
  revision pay it.
- The tests keep one small file per revision until 0.1.0.
