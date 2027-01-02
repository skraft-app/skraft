<!-- src: 59900ae172c3 -->
# Den Schnittplan als DXF oder SVG exportieren

<!-- src: a5e9dcc7cdb2 -->
Für eine CNC-Maschine, ein CAM-Programm oder einen Laserschneider lässt sich der Schnittplan von
Platten als Datei speichern. Sie enthält die Teile an ihrem Platz, mit ihren Konturen und
Bearbeitungen.

<!-- src: b2153b4bd032 -->
1. In der Titelleiste des Schnittplans auf das Exportsymbol (“Schnittplan exportieren”) klicken und
   “DXF” oder “SVG” wählen.

<!-- src: 57dd50cba16f -->
   ![Das Menü des Exportsymbols: “PDF”, “DXF” und “SVG”](../images/de/parts-16-export-menu.png)

<!-- src: 47b592d5cc84 -->
2. Festlegen, was die Dateien enthalten sollen und auf welchen Layern und in welchen Farben. Der
   Dialog ist derselbe wie beim [Export eines Teils](export-flat.md#alle-optionen), mit den
   Einstellungen und Voreinstellungen des gewählten Formats.

<!-- src: 9163fb448b4f -->
   ![Der Dialog für den Export des Schnittplans, mit einer Zeile pro Linienart](../images/de/parts-17-export-layers.png)

<!-- src: a65cfc39c683 -->
3. Auf “Exportieren” klicken.

<!-- src: 3015b0a00f5b -->
Für jede Platte entsteht eine Datei. Gleiche Platten ergeben nur eine einzige, mit ihrer Anzahl im
Namen: "Platte 01 (x2).svg". Bei einer einzelnen Datei können Sie den Speicherort frei wählen.
Mehrere Dateien kommen in einen neuen Ordner am gewählten Ort. Im Browser werden sie in einer
ZIP-Datei zusammengefasst.

<!-- src: de9f2141b0e3 -->
Gegenüber dem Export eines Teils hat die Tabelle drei zusätzliche Zeilen:

<!-- src: 71e7170205ec -->
| Linienart | Was sie ist | Voreingestellter Layer |
|---|---|---|
| “Platte” | Der Rand der Platte | `PLATTE` |
| “Reste” | Die behaltenen Reste | `REST` |
| “Schnitte” | Die Sägeschnitte, jeweils als Mittellinie | `SCHNITT` |

<!-- src: 7723b3fc7712 -->
“Reste”, “Schnitte” und “Text” sind standardmäßig ausgeschaltet. Als Text eines Teils dient hier
seine Nummer im Schnittplan.

<!-- src: 03b220902666 -->
- **Die exportierte Seite** ist die unter [Formen der Teile](diagram-shapes.md) gewählte. Mit
  “Rechteck” werden die Teile ohne ihre Form und ohne ihre Bearbeitungen exportiert.
- **“Berechnete Zugabe”**: legt fest, wie weit eine Nut, eine Tasche oder ein Ausschnitt, die nur
  bis zum Rand gezeichnet sind, über den Rand hinaus verlängert werden. Mehr als der Abstand
  zwischen den Teilen ist nicht möglich, damit das Nachbarteil nicht angeschnitten wird.
- **Eine Bearbeitung, die weiter als der Abstand hinausgezeichnet ist**, endet aus demselben Grund
  dort. Nur eine Bohrung bleibt ganz.
- **Der Nullpunkt der Datei** liegt an der linken unteren Ecke der Platte.
- **Was im Schnittplan schraffiert ist**, liegt auf dem Layer “Relief”, getrennt von dem, was flach
  geschnitten wird.
- “Zu prüfende Dateien” erscheint, wenn Teile auf der anderen Seite bearbeitet sind, wenn eine
  Bearbeitung am Abstand endet, wenn eine Bohrung darüber hinausragt oder wenn eine Form ganz oder
  teilweise nicht gelesen werden konnte.
- Schnittpläne von Stangen lassen sich nur als PDF exportieren.
