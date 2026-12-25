<!-- src: 20bc0e738cf4 -->
# Installing Skraft

<!-- src: 95f0dd89e3fd -->
You can use Skraft in a browser, with nothing to install, or install it as an app on your computer
(macOS, Windows or Linux). Both versions do the same things, but the installed app is faster with
large models and works offline.

<!-- src: 7b5c674c737f -->
## In the browser

<!-- src: 1dce3051b411 -->
Open [try.skraft.app](https://try.skraft.app), and Skraft loads in the page. You need a recent
version of Chrome, Edge or Safari, because Skraft relies on WebGPU, which gives web pages access to
the graphics card. If your browser does not support it, the loading page tells you.

<!-- src: 4a94bd25a95c -->
You open files from your computer. When you save a document, the browser downloads it.

<!-- src: ba4994b84886 -->
Less powerful graphics cards, such as those built into the processor, may run out of memory or stop
responding. If this happens, Skraft tells you and offers to “Reload in Light Mode”. This mode uses
much less memory, but edges are not smoothed and textures are coarser. You can also change this
setting in the “Preferences”: in the “Rendering” tab, set “Quality” to “Smooth” or “Light”. The
change takes effect immediately.

<!-- src: 42e9108be016 -->
## On your computer

<!-- src: 2cbacfda9d9b -->
All versions of Skraft are published on the [releases
page](https://github.com/skraft-app/skraft/releases). Under the latest version, open "Assets" and
download the file for your system.

<!-- src: cb48cca8852d -->
| System | File |
|---|---|
| macOS, Apple chip (M1 and later) | `Skraft-<version>-macos-arm64.dmg` |
| macOS, Intel processor | `Skraft-<version>-macos-x86_64.dmg` |
| Windows | `Skraft-<version>-windows-x86_64.msi` |
| Linux | `Skraft-<version>-linux-x86_64.AppImage` |

<!-- src: e6b42aeb57b5 -->
The installers are not yet signed by a recognized publisher, so your system warns you the first time
you open Skraft. This is expected, and the steps below explain how to continue.

<!-- src: b86893514bc4 -->
### macOS

<!-- src: 22bd50cce0b6 -->
1. Open the `.dmg` file and drag Skraft into the "Applications" folder.
2. Open Skraft from "Applications". If macOS refuses to open it, go to "System Settings", then
   "Privacy & Security". Scroll to the bottom and click "Open Anyway".

<!-- src: 2055ca56e3f2 -->
You need macOS 11 (Big Sur) or later.

<!-- src: b5b581d11d14 -->
### Windows

<!-- src: 83c9bee92fc6 -->
1. Run the `.msi` file and follow the instructions.
2. If Windows displays "Windows protected your PC", click "More info", then "Run anyway".

<!-- src: 0196f81c8829 -->
To try Skraft without installing it, download the `.zip` file instead. Unzip it and run
`Skraft.exe`.

<!-- src: 44816f39072f -->
You need Windows 10 or later. On Windows 7 or 8, the installer stops and `Skraft.exe` does not
start, but you can still use Skraft in the browser.

<!-- src: b787aa17e00b -->
You also need a graphics card that supports Direct3D 12, as most have since about 2012, with an
up-to-date driver. Without one, the processor does the drawing instead. Skraft still works, but the
display is slower. A message tells you so when Skraft starts, with a “Switch to Light Quality”
button.

<!-- src: 0b6ef14ce4b9 -->
### Linux

<!-- src: 2e35ed884ed7 -->
The AppImage contains the whole app in a single file, so there is nothing to install. Make the file
executable, then run it:

<!-- src: 6ab283f1714e -->
```sh
chmod +x Skraft-*.AppImage
./Skraft-*.AppImage
```

<!-- src: 9736dbbda712 -->
It runs on distributions released in 2022 or later (Ubuntu 22.04, Debian 12, Fedora…).

<!-- src: cac21b9e33d8 -->
You need the Vulkan driver for your graphics card or, failing that, OpenGL 4.3 or later. If a
message about the graphics card appears instead of the 3D view, install the Vulkan driver, then
restart Skraft. On Ubuntu, Debian or Linux Mint with an Intel or AMD card, run `sudo apt install
mesa-vulkan-drivers`.

<!-- src: 6e32f4512faa -->
## Updating

<!-- src: 1d01c061c4e6 -->
Download the new version in the same way and install it over the old one. On Linux, replace the
AppImage. Your `.skraft` files are not affected. To see which version you have, open the “File” menu
and choose “About Skraft”.

<!-- src: edd805179bfa -->
## Verifying a download

<!-- src: d2175051e68c -->
Each version comes with a `SHA256SUMS` file, which contains a checksum for every file. To make sure
that the file you downloaded is the one Skraft published, download `SHA256SUMS` to the same folder
and run this command in a terminal:

<!-- src: 2cc730d94640 -->
```sh
shasum -a 256 -c SHA256SUMS --ignore-missing
```

<!-- src: 2effc325d829 -->
## Building Skraft yourself

<!-- src: 1483a0dfb089 -->
Skraft is free software, and its code is on [GitHub](https://github.com/skraft-app/skraft). To build
it, follow the [Building from source](https://github.com/skraft-app/skraft#building-from-source)
section of the project page. It lists the tools to install and gives one command for the app and
another for the browser version.
