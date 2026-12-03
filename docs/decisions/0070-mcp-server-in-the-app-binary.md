# The MCP server ships in the app's binary, as `skraft --mcp`

- Status: accepted (2026-12-03)
- Design: [Control protocol](../control-protocol.md#mcp-skraft---mcp)

## Context

The MCP server ([0020](0020-control-protocol-one-method-set.md)) was a binary of its own,
`skraft-mcp`, built from a checkout only: none of the installers carried it, so a user could
not connect an AI agent to Skraft without the Rust toolchain. The installers are a DMG holding
`Skraft.app`, an MSI and a zip with `skraft.exe` (a GUI-subsystem executable in release), and
an AppImage, which exposes one executable only.

## Decision

- **The server is a mode of the app's binary**: `skraft --mcp [options]` serves MCP on stdio,
  with the same options as before (`--remote`, `--connect PORT`, `--headless`, `--in FILE`).
  `main` takes it first, before anything of the app's (its crash box, the files it was asked to
  open, the window).
- **`apps/skraft-mcp` becomes a library** (`run(program, args)`), which the app depends on; its
  binary `skraft-mcp` stays, for a checkout (`claude mcp add` on `target/debug`).
- **Nothing changes in the packaging**: the server is in the executable every installer already
  carries — `Skraft.app/Contents/MacOS/skraft`, `skraft.exe` in `Program Files\Skraft` (and the
  zip), the AppImage itself.

## Alternatives considered

- **A second executable, `skraft-mcp`, beside the app's**: in the bundle's `Contents/MacOS`
  (signed before the app, which is not signed `--deep`), a WiX component beside `skraft.exe`.
  Not taken: an AppImage cannot expose it without an `AppRun` of our own dispatching on an
  argument, which is the chosen mode again; and it would carry a second copy of the kernel,
  tens of megabytes in every package.

## Consequences

- One path per system for the user guide's page, the one of the app.
- The app's binary links the MCP layer (small: `serde_json` only, the backends already in the
  app).
- On Windows the release executable has no console: a client that starts it with pipes still
  gets its stdin and stdout, which is how MCP clients start a server. To be confirmed on a real
  install.
- On macOS the app is signed ad hoc, not notarized: whether Gatekeeper lets a client start
  `Contents/MacOS/skraft --mcp` from a downloaded (quarantined) bundle is to be confirmed.
