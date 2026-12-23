<!-- src: 20bc0e738cf4 -->
# Installing Skraft

<!-- src: 95f0dd89e3fd -->
Skraft can be used in two ways: in a browser, with nothing to install, or as an app installed
on the computer (macOS, Windows, Linux). Both do the same; the installed app is faster on large
models and works offline.

<!-- src: 7b5c674c737f -->
## In the browser

<!-- src: 1dce3051b411 -->
Open [try.skraft.app](https://try.skraft.app): Skraft loads in the page. It needs a browser
that knows WebGPU, the web pages' access to the graphics card: a recent Chrome, Edge or Safari.
If the browser does not know it, the loading page says so.

<!-- src: 4a94bd25a95c -->
Files are opened from the computer; saving a document downloads it.

<!-- src: ba4994b84886 -->
On a modest graphics card, often built into the processor, Skraft may run out of graphics
memory, or the card may stop responding: it says so and offers “Reload in Light Mode”. This mode
takes far less memory, at the cost of unsmoothed edges and coarser textures; it is also set in the
“Preferences”, “Rendering” tab, “Quality”: “Smooth” or “Light”, applied at once.

<!-- src: 42e9108be016 -->
## On the computer

<!-- src: 2cbacfda9d9b -->
Each version of Skraft is published on the
[releases page](https://github.com/skraft-app/skraft/releases): under the latest one, in
"Assets", download the file for your system.

<!-- src: cb48cca8852d -->
| System | File |
|---|---|
| macOS, Apple chip (M1 and later) | `Skraft-<version>-macos-arm64.dmg` |
| macOS, Intel processor | `Skraft-<version>-macos-x86_64.dmg` |
| Windows | `Skraft-<version>-windows-x86_64.msi` |
| Linux | `Skraft-<version>-linux-x86_64.AppImage` |

<!-- src: e6b42aeb57b5 -->
The installers are not signed by a recognised publisher yet: on the first launch, the system
warns that it does not know Skraft. This is expected; here is how to get past it.

<!-- src: b86893514bc4 -->
### macOS

<!-- src: 22bd50cce0b6 -->
1. Open the `.dmg` file and drag Skraft into the "Applications" folder.
2. Launch Skraft from "Applications". If macOS refuses to open it, go to "System Settings",
   then "Privacy & Security": at the bottom, click "Open Anyway".

<!-- src: 2055ca56e3f2 -->
It needs macOS 11 (Big Sur) or later.

<!-- src: b5b581d11d14 -->
### Windows

<!-- src: 83c9bee92fc6 -->
1. Run the `.msi` file and follow the installer.
2. If Windows shows "Windows protected your PC", click "More info", then "Run anyway".

<!-- src: 0196f81c8829 -->
To try Skraft without installing it, take the `.zip` file instead: unzip it and run
`Skraft.exe`.

<!-- src: 44816f39072f -->
It needs Windows 10 or later. On Windows 7 or 8, the installer refuses to install and
`Skraft.exe` does not start; Skraft can still be used in the browser.

<!-- src: b787aa17e00b -->
It also needs a graphics card that supports Direct3D 12, as most have since about 2012, and its
driver up to date. Without one, Windows has the processor draw: Skraft works, but the display is
slower, and a message says so at launch, with a “Switch to Light Quality” button.

<!-- src: 0b6ef14ce4b9 -->
### Linux

<!-- src: 2e35ed884ed7 -->
The AppImage is the whole app, in a single file, with no installation. Make it executable, then
run it:

<!-- src: 6ab283f1714e -->
```sh
chmod +x Skraft-*.AppImage
./Skraft-*.AppImage
```

<!-- src: 9736dbbda712 -->
It runs on distributions from 2022 and later (Ubuntu 22.04, Debian 12, Fedora…).

<!-- src: cac21b9e33d8 -->
It needs the graphics card's Vulkan driver, or else OpenGL 4.3 at least. If the 3D view shows a
message about the graphics card instead, install that driver (on Ubuntu, Debian or Linux Mint,
with an Intel or AMD card: `sudo apt install mesa-vulkan-drivers`), then start Skraft again.

<!-- src: 6e32f4512faa -->
## Updating

<!-- src: 1d01c061c4e6 -->
Download the new version the same way and install it over the old one (on Linux, replace the
AppImage). The `.skraft` files do not move. The installed version's number is in “About
Skraft”, in the “File” menu.

<!-- src: edd805179bfa -->
## Checking a downloaded file

<!-- src: d2175051e68c -->
Each version also publishes a `SHA256SUMS` file, the fingerprint of each of its files. To make
sure a file is the one Skraft published, download it alongside and, in a terminal:

<!-- src: 2cc730d94640 -->
```sh
shasum -a 256 -c SHA256SUMS --ignore-missing
```

<!-- src: 2effc325d829 -->
## Building Skraft yourself

<!-- src: 1483a0dfb089 -->
Skraft is free software: its code is on [GitHub](https://github.com/skraft-app/skraft). To
build it, follow the
[Building from source](https://github.com/skraft-app/skraft#building-from-source) section of
its presentation: the tools to install, then one command for the app and one for the browser
version.
