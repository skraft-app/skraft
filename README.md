# Skraft

**A simple, intuitive 3D modeller built on real solids.**

Skraft draws like the push-and-pull modellers you already know, but everything you make is an
exact solid: a boundary representation (B-rep) computed by the
[SolidCore](https://github.com/tangency-labs/solidcore) kernel, not a mesh of triangles. Holes
stay round, booleans stay exact, every part always knows its volume and its true dimensions.
It is written entirely in Rust and runs natively on macOS, Windows and Linux.

> [!NOTE]
> Skraft is at an early stage. Expect rough edges, and files saved now may not open in later
> versions.

![The Modeling workspace: a fitted bookcase and desk in the 3D view, between the outliner and the materials and components panels](docs/images/skraft-modeling.png)

## Features

- **Parts and assemblies.** Everything you draw is a part with its own material. Parts gather
  into assemblies, and all copies of a part change together until you make one unique.
- **Parts built from solids.** A part is made of solids it adds and solids it removes, which
  you can still edit after the fact. X-ray shows what is hidden inside.
- **Drawing tools.** Boxes (with offset and fillets), cylinders, prisms from a drawn profile and
  turned shapes around an axis.
- **Editing tools.** Move, rotate, stretch, union, subtract and intersect, copy along a line or
  a grid, distribute, copy and paste.
- **Precision.** Inferences on points, edges and axes, typed lengths and angles while you draw,
  a tape measure and guides, section views with hatched caps.
- **Your way of working.** Several documents in tabs, a navigator of the model, navigation
  presets matching other CAD programs (SketchUp, Fusion, SolidWorks, Onshape, Rhino, Blender).
- **Parts list.** A workspace that lists the model's parts with their material, length, width,
  thickness and quantity, and selects them in the 3D view and back.
- **Drawing.** A workspace for sheets of paper: views of the model, dimensions, title blocks and
  free elements, exported to PDF.
- **Import** of STEP files (AP203, AP214, AP242), with their assembly structure, and of SketchUp
  files (`.skp`).

## Download

Installers for each release are on the
[Releases page](https://github.com/skraft-app/skraft/releases):

| System | File |
|---|---|
| macOS, Apple silicon | `Skraft-<version>-macos-arm64.dmg` |
| macOS, Intel | `Skraft-<version>-macos-x86_64.dmg` |
| Windows | `Skraft-<version>-windows-x86_64.msi` (or `.zip`, without installing) |
| Linux | `Skraft-<version>-linux-x86_64.AppImage` |

It needs macOS 11 (Big Sur), Windows 10 or a Linux distribution from 2022 or later.

The installers are not signed by a known publisher yet, so your system will warn you the first
time:

- **macOS**: if Skraft will not open, go to *System Settings › Privacy & Security* and click
  *Open Anyway*.
- **Windows**: in the SmartScreen dialog, click *More info*, then *Run anyway*.
- **Linux**: make the AppImage executable (`chmod +x Skraft-*.AppImage`), then run it.

To check that a file is the one this repository's release workflow built, compare it with the
release's `SHA256SUMS` (`shasum -a 256 -c SHA256SUMS --ignore-missing`), or verify its
attestation with the [GitHub CLI](https://cli.github.com):

```sh
gh attestation verify Skraft-<version>-macos-arm64.dmg -R skraft-app/skraft
```

## Driving Skraft from an agent

Skraft exposes a control protocol: an AI agent or a script can read the model, drive the tools
at exact points, move the camera and follow the journal of what happened, through the same
calls as the user's actions (all undoable).

The app serves this protocol as an [MCP](https://modelcontextprotocol.io) server over stdio
when started with `--mcp`: it talks to the running app, or, if none is running, to an editor of
its own without a window. The installers carry it, in the app's executable:

| System | Command |
|---|---|
| macOS | `/Applications/Skraft.app/Contents/MacOS/skraft --mcp` |
| Windows | `"C:\Program Files\Skraft\skraft.exe" --mcp` |
| Linux | `/path/to/Skraft-<version>-linux-x86_64.AppImage --mcp` |

```sh
claude mcp add skraft -- /Applications/Skraft.app/Contents/MacOS/skraft --mcp
```

The app's side is off by default: turn it on from its mark in the title bar (“Turn On Remote
Control”) or in the Preferences' General tab, or launch the app with `SKRAFT_CONTROL=1`.
Options after `--mcp`: `--remote` (the running app), `--connect PORT`, `--headless`,
`--in FILE.skraft`. From a checkout, `target/debug/skraft-mcp` is the same server; for a quick
call from the shell, `scripts/control.sh <method> [json]`. The protocol is described in
[docs/control-protocol.md](docs/control-protocol.md).

## Building from source

What you need:

- **Rust**, through [rustup](https://rustup.rs): the toolchain is pinned by
  `rust-toolchain.toml`, and rustup installs it on the first build. The dependencies (the
  SolidCore kernel, the cutting solvers) are fetched by cargo from their public
  repositories.
- **macOS**: the Xcode command line tools (`xcode-select --install`).
- **Windows**: the Visual Studio Build Tools, with the "Desktop development with C++" workload
  (the MSVC linker).
- **Linux**: a C compiler and the Wayland and xkbcommon headers (Debian, Ubuntu:
  `sudo apt install build-essential libwayland-dev libxkbcommon-dev`).
- **The browser version** also needs [wasm-pack](https://rustwasm.github.io/wasm-pack/)
  (`cargo install wasm-pack`).

```sh
git clone https://github.com/skraft-app/skraft.git
cd skraft
cargo run --bin skraft                 # the desktop app, debug build (target/debug/skraft)
cargo build --release --bin skraft     # an optimised build, target/release/skraft
scripts/build-web.sh                   # the browser version, into dist/web
scripts/serve-web.sh                   # serves it on http://localhost:8080
```

The first build compiles the kernel and takes a while; the next ones are incremental. The
debug build is already optimised where it matters (the kernel), and is what development uses;
the release build is the one the installers ship. The installers themselves are made by
`scripts/package-macos.sh`, `package-windows.sh` and `package-linux.sh`, run by the release
workflow (`.github/workflows/build-and-publish-releases.yml`).

How Skraft is designed (data model, tools, rendering, kernel) is in [docs/](docs/README.md),
one page per topic, with the decision records behind it; what changes from one release to the next is in
[CHANGELOG.md](CHANGELOG.md).

## Credits

- [SolidCore](https://github.com/tangency-labs/solidcore) by Tangency Labs, the B-rep kernel
  that computes every solid (Apache-2.0).
- [SolidCraft](https://github.com/tangency-labs/solidcraft), an independent open-source CAD
  application on the same kernel. Parts of Skraft's rendering, control protocol and Prism tool
  (its line-to-arc gesture and outline offset) are adapted from its code, under the MIT license
  (see `THIRD-PARTY-LICENSES.txt`).
- [OpenCutList](https://github.com/lairdubois/lairdubois-opencutlist-sketchup-extension), the
  model for parts, materials and many of the tools' interactions.
- [skpwright](https://github.com/hew3d/skpwright) by Kurt Granroth, the reader of SketchUp files
  (GPL-3.0-only).
- [egui](https://github.com/emilk/egui) and [wgpu](https://github.com/gfx-rs/wgpu) for the
  interface and the display.
- The fonts IBM Plex Sans, IBM Plex Mono and DejaVu Sans.

The full list of the crates and fonts Skraft ships with, and their licenses, comes with each
installer (`THIRD-PARTY-LICENSES.txt`).

## License

Skraft is free software, under the [GNU General Public License v3.0 or later](LICENSE). The
application, which links skpwright (GPL-3.0-only), is distributed under the GPL v3.
