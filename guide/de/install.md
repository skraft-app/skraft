<!-- src: 20bc0e738cf4 -->
# Skraft installieren

<!-- src: 95f0dd89e3fd -->
Skraft lässt sich auf zwei Arten verwenden: in einem Browser, ohne etwas zu installieren, oder als
Anwendung, die auf dem Computer installiert ist (macOS, Windows, Linux). Beide können dasselbe;
die installierte Anwendung ist bei großen Modellen schneller und arbeitet ohne
Internetverbindung.

<!-- src: 7b5c674c737f -->
## Im Browser

<!-- src: 1dce3051b411 -->
Öffnen Sie [try.skraft.app](https://try.skraft.app): Skraft wird in der Seite geladen. Nötig ist
ein Browser, der WebGPU kennt, den Zugriff von Webseiten auf die Grafikkarte: ein aktueller
Chrome, Edge oder Safari. Kennt der Browser es nicht, sagt es die Ladeseite.

<!-- src: 4a94bd25a95c -->
Die Dateien werden vom Computer geöffnet; beim Speichern wird das Dokument heruntergeladen.

<!-- src: ba4994b84886 -->
Auf einer schwächeren Grafikkarte, oft im Prozessor integriert, kann Skraft der Grafikspeicher
ausgehen, oder die Karte antwortet nicht mehr: Skraft meldet es und schlägt
“Im einfachen Modus neu laden” vor. Dieser Modus braucht deutlich weniger Speicher, dafür sind die
Kanten nicht geglättet und die Texturen weniger fein; er lässt sich auch in den “Einstellungen”
wählen, Registerkarte “Rendern”, “Qualität”: “Geglättet” oder “Einfach”, sofort wirksam.

<!-- src: 42e9108be016 -->
## Auf dem Computer

<!-- src: 2cbacfda9d9b -->
Jede Version von Skraft wird auf der
[Seite der Versionen](https://github.com/skraft-app/skraft/releases) veröffentlicht: Laden Sie
unter der neuesten, bei "Assets", die Datei für Ihr System herunter.

<!-- src: cb48cca8852d -->
| System | Datei |
|---|---|
| macOS, Apple-Chip (M1 und neuer) | `Skraft-<version>-macos-arm64.dmg` |
| macOS, Intel-Prozessor | `Skraft-<version>-macos-x86_64.dmg` |
| Windows | `Skraft-<version>-windows-x86_64.msi` |
| Linux | `Skraft-<version>-linux-x86_64.AppImage` |

<!-- src: e6b42aeb57b5 -->
Die Installationsdateien sind noch nicht von einem anerkannten Herausgeber signiert: Beim ersten
Start warnt das System, dass es Skraft nicht kennt. Das ist zu erwarten; so geht es trotzdem
weiter.

<!-- src: b86893514bc4 -->
### macOS

<!-- src: 22bd50cce0b6 -->
1. Öffnen Sie die `.dmg`-Datei und ziehen Sie Skraft in den Ordner "Programme".
2. Starten Sie Skraft aus "Programme". Wenn macOS das Öffnen verweigert, gehen Sie in die
   "Systemeinstellungen", dann zu "Datenschutz & Sicherheit": Klicken Sie unten auf
   "Dennoch öffnen".

<!-- src: 2055ca56e3f2 -->
Erforderlich ist macOS 11 (Big Sur) oder neuer.

<!-- src: b5b581d11d14 -->
### Windows

<!-- src: 83c9bee92fc6 -->
1. Starten Sie die `.msi`-Datei und folgen Sie dem Installationsprogramm.
2. Wenn Windows "Der Computer wurde durch Windows geschützt" anzeigt, klicken Sie auf
   "Weitere Informationen", dann auf "Trotzdem ausführen".

<!-- src: 0196f81c8829 -->
Um Skraft ohne Installation auszuprobieren, nehmen Sie stattdessen die `.zip`-Datei: Entpacken Sie
sie und starten Sie `Skraft.exe`.

<!-- src: 44816f39072f -->
Erforderlich ist Windows 10 oder neuer. Unter Windows 7 oder 8 verweigert das
Installationsprogramm die Installation, und `Skraft.exe` startet nicht; im Browser bleibt Skraft
nutzbar.

<!-- src: b787aa17e00b -->
Erforderlich ist außerdem eine mit Direct3D 12 kompatible Grafikkarte, was auf die meisten seit
etwa 2012 zutrifft, mit aktuellem Treiber. Ohne sie lässt Windows den Prozessor zeichnen: Skraft
funktioniert, aber die Anzeige ist langsamer, und eine Meldung weist beim Start darauf hin, mit
einer Schaltfläche “Zur Qualität „Einfach“ wechseln”.

<!-- src: 0b6ef14ce4b9 -->
### Linux

<!-- src: 2e35ed884ed7 -->
Das AppImage ist die ganze Anwendung in einer einzigen Datei, ohne Installation. Machen Sie es
ausführbar und starten Sie es dann:

<!-- src: 6ab283f1714e -->
```sh
chmod +x Skraft-*.AppImage
./Skraft-*.AppImage
```

<!-- src: 9736dbbda712 -->
Es läuft auf Distributionen ab 2022 (Ubuntu 22.04, Debian 12, Fedora…).

<!-- src: cac21b9e33d8 -->
Nötig ist der Vulkan-Treiber der Grafikkarte oder ersatzweise mindestens OpenGL 4.3. Zeigt die
3D-Ansicht stattdessen eine Meldung zur Grafikkarte, installieren Sie diesen Treiber (unter
Ubuntu, Debian oder Linux Mint, mit einer Intel- oder AMD-Karte:
`sudo apt install mesa-vulkan-drivers`) und starten Sie Skraft neu.

<!-- src: 6e32f4512faa -->
## Aktualisieren

<!-- src: 1d01c061c4e6 -->
Laden Sie die neue Version auf dieselbe Weise herunter und installieren Sie sie über die alte
(unter Linux ersetzen Sie das AppImage). Die `.skraft`-Dateien bleiben unberührt. Die Nummer der
installierten Version steht in “Über Skraft”, im Menü “Datei”.

<!-- src: edd805179bfa -->
## Eine heruntergeladene Datei prüfen

<!-- src: d2175051e68c -->
Zu jeder Version gehört auch eine Datei `SHA256SUMS` mit der Prüfsumme jeder ihrer Dateien. Um
sicherzugehen, dass eine Datei wirklich die von Skraft veröffentlichte ist, laden Sie sie in
denselben Ordner herunter und geben Sie in einem Terminal ein:

<!-- src: 2cc730d94640 -->
```sh
shasum -a 256 -c SHA256SUMS --ignore-missing
```

<!-- src: 2effc325d829 -->
## Skraft selbst kompilieren

<!-- src: 1483a0dfb089 -->
Skraft ist freie Software: Der Code liegt auf [GitHub](https://github.com/skraft-app/skraft). Um
ihn zu kompilieren, folgen Sie dem Abschnitt
[Building from source](https://github.com/skraft-app/skraft#building-from-source) der
Projektbeschreibung (auf Englisch): die zu installierenden Werkzeuge, dann ein Befehl für die
Anwendung und einer für die Browserversion.
