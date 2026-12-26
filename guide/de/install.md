<!-- src: 20bc0e738cf4 -->
# Skraft installieren

<!-- src: 95f0dd89e3fd -->
Skraft lässt sich auf zwei Arten verwenden: ohne Installation im Browser oder als installierte
Anwendung auf dem Computer (macOS, Windows, Linux). Der Funktionsumfang ist derselbe. Die
installierte Anwendung ist bei großen Modellen jedoch schneller und funktioniert auch ohne
Internetverbindung.

<!-- src: 7b5c674c737f -->
## Im Browser

<!-- src: 1dce3051b411 -->
Öffnen Sie [try.skraft.app](https://try.skraft.app). Skraft wird direkt auf der Seite geladen. Sie
brauchen eine aktuelle Version von Chrome, Edge oder Safari, denn der Browser muss WebGPU
unterstützen, also Webseiten den Zugriff auf die Grafikkarte ermöglichen. Ist das nicht der Fall,
erscheint beim Laden ein Hinweis.

<!-- src: 4a94bd25a95c -->
Dateien werden vom Computer aus geöffnet. Beim Speichern lädt der Browser das Dokument herunter.

<!-- src: ba4994b84886 -->
Bei schwächeren Grafikkarten, die oft in den Prozessor integriert sind, kann der Grafikspeicher
ausgehen, oder die Karte reagiert nicht mehr. Skraft meldet das und bietet “Im einfachen Modus neu
laden” an. Dieser Modus braucht deutlich weniger Speicher, dafür werden Kanten nicht geglättet und
Texturen gröber dargestellt. Sie können ihn auch in den “Einstellungen” wählen: Auf der
Registerkarte “Rendern” stehen unter “Qualität” die Stufen “Geglättet” und “Einfach” zur Auswahl.
Die Änderung wirkt sofort.

<!-- src: 42e9108be016 -->
## Auf dem Computer

<!-- src: 2cbacfda9d9b -->
Alle Versionen von Skraft werden auf der [Seite mit den
Versionen](https://github.com/skraft-app/skraft/releases) veröffentlicht. Laden Sie dort bei der
neuesten Version unter "Assets" die Datei für Ihr System herunter.

<!-- src: cb48cca8852d -->
| System | Datei |
|---|---|
| macOS, Apple-Chip (M1 und neuer) | `Skraft-<version>-macos-arm64.dmg` |
| macOS, Intel-Prozessor | `Skraft-<version>-macos-x86_64.dmg` |
| Windows | `Skraft-<version>-windows-x86_64.msi` |
| Linux | `Skraft-<version>-linux-x86_64.AppImage` |

<!-- src: e6b42aeb57b5 -->
Die Installationsdateien sind noch nicht von einem anerkannten Herausgeber signiert. Beim ersten
Start warnt das System deshalb, dass es Skraft nicht kennt. Diese Warnung ist zu erwarten und lässt
sich wie folgt übergehen.

<!-- src: b86893514bc4 -->
### macOS

<!-- src: 22bd50cce0b6 -->
1. Die `.dmg`-Datei öffnen und Skraft in den Ordner "Programme" ziehen.
2. Skraft aus dem Ordner "Programme" starten. Wenn macOS das Öffnen verweigert, in den
   "Systemeinstellungen" den Bereich "Datenschutz & Sicherheit" öffnen und ganz unten auf "Dennoch
   öffnen" klicken.

<!-- src: 2055ca56e3f2 -->
Erforderlich ist macOS 11 (Big Sur) oder neuer.

<!-- src: b5b581d11d14 -->
### Windows

<!-- src: 83c9bee92fc6 -->
1. Die `.msi`-Datei starten und den Anweisungen des Installationsprogramms folgen.
2. Wenn Windows die Meldung "Der Computer wurde durch Windows geschützt" anzeigt, auf "Weitere
   Informationen" und danach auf "Trotzdem ausführen" klicken.

<!-- src: 0196f81c8829 -->
Wenn Sie Skraft ohne Installation ausprobieren möchten, laden Sie stattdessen die `.zip`-Datei
herunter, entpacken Sie sie und starten Sie `Skraft.exe`.

<!-- src: 44816f39072f -->
Erforderlich ist Windows 10 oder neuer. Unter Windows 7 und 8 bricht das Installationsprogramm ab,
und `Skraft.exe` startet nicht. Im Browser können Sie Skraft trotzdem verwenden.

<!-- src: b787aa17e00b -->
Außerdem brauchen Sie eine Grafikkarte, die Direct3D 12 unterstützt, und einen aktuellen Treiber.
Die meisten Grafikkarten seit etwa 2012 erfüllen diese Voraussetzung. Fehlt eine solche Karte,
überlässt Windows das Zeichnen dem Prozessor. Skraft funktioniert dann zwar, die Anzeige ist aber
langsamer. Beim Start weist eine Meldung mit der Schaltfläche “Zur Qualität „Einfach“ wechseln”
darauf hin.

<!-- src: 0b6ef14ce4b9 -->
### Linux

<!-- src: 2e35ed884ed7 -->
Das AppImage enthält die ganze Anwendung in einer einzigen Datei und muss nicht installiert werden.
Machen Sie die Datei ausführbar und starten Sie sie:

<!-- src: 6ab283f1714e -->
```sh
chmod +x Skraft-*.AppImage
./Skraft-*.AppImage
```

<!-- src: 9736dbbda712 -->
Das AppImage läuft auf Distributionen ab dem Jahr 2022 (Ubuntu 22.04, Debian 12, Fedora…).

<!-- src: cac21b9e33d8 -->
Voraussetzung ist der Vulkan-Treiber der Grafikkarte oder ersatzweise OpenGL ab Version 4.3.
Erscheint anstelle der 3D-Ansicht eine Meldung zur Grafikkarte, installieren Sie den Vulkan-Treiber
und starten Sie Skraft neu. Unter Ubuntu, Debian oder Linux Mint lautet der Befehl für Intel- und
AMD-Karten `sudo apt install mesa-vulkan-drivers`.

<!-- src: 6e32f4512faa -->
## Aktualisieren

<!-- src: 1d01c061c4e6 -->
Laden Sie die neue Version auf dieselbe Weise herunter und installieren Sie sie über die alte. Unter
Linux ersetzen Sie das AppImage. Ihre `.skraft`-Dateien bleiben unverändert. Welche Version
installiert ist, steht im Menü “Datei” unter “Über Skraft”.

<!-- src: edd805179bfa -->
## Eine heruntergeladene Datei prüfen

<!-- src: d2175051e68c -->
Zu jeder Version wird auch eine Datei `SHA256SUMS` mit den Prüfsummen aller Dateien veröffentlicht.
Damit können Sie sicherstellen, dass eine heruntergeladene Datei wirklich von Skraft stammt. Laden
Sie die Datei mit den Prüfsummen in denselben Ordner herunter und geben Sie dort in einem Terminal
ein:

<!-- src: 2cc730d94640 -->
```sh
shasum -a 256 -c SHA256SUMS --ignore-missing
```

<!-- src: 2effc325d829 -->
## Skraft selbst kompilieren

<!-- src: 1483a0dfb089 -->
Skraft ist freie Software, der Quellcode liegt auf [GitHub](https://github.com/skraft-app/skraft).
Wie Sie ihn kompilieren, steht in der Projektbeschreibung im Abschnitt [Building from
source](https://github.com/skraft-app/skraft#building-from-source) (auf Englisch). Dort finden Sie
die benötigten Werkzeuge sowie je einen Befehl für die Anwendung und für die Browserversion.
