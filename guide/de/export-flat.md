<!-- src: 067df6495b4a -->
# Als DXF oder SVG exportieren

<!-- src: 6cdaa7c6647c -->
“Als DXF exportieren” und “Als SVG exportieren” speichern ein Teil als flache Zeichnung, von einer
Seite gesehen. Sie enthält die Kontur und die Bearbeitungen des Teils, nach Tiefe geordnet. Beide
Werkzeuge werden gleich bedient, nur das Dateiformat ist ein anderes:

<!-- src: 6b00ce83e316 -->
- **DXF**: für eine CNC-Maschine, ein CAM- oder ein CAD-Programm;
- **SVG**: für einen Laserschneider, eine handgeführte CNC-Fräse oder ein Zeichenprogramm.

<!-- src: a0c23e6cc298 -->
Der Befehl befindet sich auf der Registerkarte “Exportieren” in der Gruppe “2D-Teil”. Ein
Tastenkürzel ist standardmäßig nicht belegt.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: cc1f669e8c3f -->
1. “Als DXF exportieren” oder “Als SVG exportieren” wählen.

<!-- src: 56c83c6ae7b9 -->
   ![“Als DXF exportieren” und “Als SVG exportieren” in der Gruppe “2D-Teil” des Menübands](../images/de/export-flat-01-tool.png)

<!-- src: 131910640f48 -->
2. Auf eine ebene Fläche eines Teils zeigen. Sie bestimmt, von welcher Seite das Teil gesehen wird.
   Die Kontur und die Bearbeitungen werden auf dem Teil eingezeichnet, jede in ihrer Tiefe, so wie
   sie später in der Datei stehen.

<!-- src: cf4f3a0f763f -->
   ![Eine Platte von oben: die Kontur in Blau, die Bearbeitungen in ihrer Tiefe, der Anfang ihrer Zugaben gestrichelt](../images/de/export-flat-02-preview.png)

<!-- src: e70a07528de3 -->
3. Klicken. Das System fragt, wo die Datei gespeichert werden soll. Der Dateiname besteht aus dem
   Namen des Teils und dem der Seite, zum Beispiel "Teil#1 - OBEN.dxf".

<!-- src: 7b221d5a405a -->
Das Werkzeug bleibt aktiv, sodass Sie gleich eine andere Seite oder ein anderes Teil exportieren
können.

<!-- src: feed16473a84 -->
Der Tooltip nennt die Maße des Teils von dieser Seite und die Anzahl seiner Bohrungen, Taschen und
Ausschnitte. Zwei Pfeile zeigen den Nullpunkt der Datei, der rote die X-Achse, der grüne die
Y-Achse. X verläuft in Längsrichtung des Teils oder, wenn sich der Mauszeiger in der Nähe einer
Kante befindet, entlang dieser Kante.

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: d550f80cbb33 -->
Ein eingegebener Wert legt die Option “Berechnete Zugabe” fest.

<!-- src: a6b0c2d92780 -->
## Optionen

<!-- src: 60948aeedbe1 -->
Die Optionen befinden sich in der Karte des Werkzeugs unter dem Menüband. Die Einstellungen bleiben
für die nächste Verwendung gespeichert.

<!-- src: 30c3de009c76 -->
![Die Optionen beider Werkzeuge, nummeriert wie in der Liste unten](../images/de/export-flat-03-options.png)

<!-- src: 50e41d5011ff -->
1. **“Berechnete Zugabe”**: Legt fest, wie weit eine Nut, eine Tasche oder ein Ausschnitt, die nur
   bis zum Rand gezeichnet sind, über den Rand hinaus verlängert werden. Bei 0 enden sie am Rand.
2. **“Ursprung des Teils”**: Der Nullpunkt der Datei liegt am Ursprung des Teils statt an der linken
   unteren Ecke der Kontur. In einer SVG-Datei ist er zusätzlich durch ein kleines rotes Dreieck
   markiert, das auch am Teil zu sehen ist. Die Shaper Origin setzt ihren eigenen Ursprung an diese
   Stelle.
3. **“Mehr…”**: Öffnet den Dialog “Exportoptionen” mit allen Optionen, auch diesen beiden.

<!-- src: 9ed5b22e9256 -->
### Alle Optionen

<!-- src: 53e542c5c82f -->
DXF und SVG haben getrennte Einstellungen und Voreinstellungen. Zusätzlich zu den Optionen der Karte
enthält der Dialog:

<!-- src: 19f1a6fb802d -->
- **“Einheit”**: die Einheit der Zahlen in der Datei.
- **“Tiefen”**, nur für DXF: Bei “Flach” liegt alles auf derselben Höhe, bei “In Z” liegt jede
  Kontur in ihrer Tiefe unter der Oberseite des Teils.
- **“Verlauf der Kontur”**: Bei “Vor der Bearbeitung” folgt die Kontur dem Teil, bevor es bearbeitet
  wird. Ein Einschnitt in seinen Rand hat dann eine eigene Linie mit seiner Zugabe. Bei “Fertiges
  Teil” folgt die Kontur dem fertigen Teil einschließlich der Einschnitte, wie beim Laserschneiden.
- **“Layers”**: was die Datei enthält, auf welchen Layern und in welchen Farben.

<!-- src: d87624937133 -->
“Anwenden” speichert diese Einstellungen für alle Dokumente. Wenn Sie mit mehreren Maschinen
arbeiten, die Einstellungen für jede Maschine im Menü “Voreinstellungen” oben im Dialog speichern.

<!-- src: 1cd98145fd2d -->
### Layer

<!-- src: b520ac6eff4f -->
Jede Maschine und jedes Programm erwartet eigene Layernamen, manchmal auch eigene Farben. Der Dialog
hat eine Zeile pro Linienart.

<!-- src: 3ac85c9472d4 -->
![Der Dialog “Exportoptionen” für eine SVG-Datei: oben die Einstellungen der Datei, darunter eine Zeile pro Linienart](../images/de/export-flat-04-layers.png)

<!-- src: 8256072f98ff -->
| Linienart | Was sie ist | Voreingestellter Layer |
|---|---|---|
| “Kontur” | Die Außenkontur des Teils | `KONTUR` |
| “Ausschnitt” | Alles, was durch das Teil hindurchgeht, außer Bohrungen | `AUSSCHNITT` |
| “Durchgangsloch” | Eine Bohrung, die ganz durch das Teil geht | `BOHRUNG_15.0_DURCH` |
| “Sackloch” | Eine Bohrung, die im Teil endet | `BOHRUNG_15.0_11.0` |
| “Tasche” | Eine Nut oder eine andere Vertiefung mit ebenem Grund | `TASCHE_11.0` |
| “Relief” | Was keine einheitliche Tiefe hat (Schrägen, Senkungen, Abrundungen) und was verdeckt oder in eine Schmalfläche gebohrt ist | `RELIEF` |
| “Text” | Der Name des Teils, in der Mitte des Teils | `TEXT` |

<!-- src: 74975ad03407 -->
- **Das Kontrollkästchen**: Ist es ausgeschaltet, fehlt die Linienart in der Datei und wird auch
  nicht mehr auf dem Teil eingezeichnet. “Text” ist standardmäßig ausgeschaltet.
- **“Name des Layers”**: Die Platzhalter “Durchmesser” und “Tiefe” werden durch die Werte der
  jeweiligen Bearbeitung ersetzt, sodass für jeden Wert ein eigener Layer entsteht. Das “+” im Feld
  fügt an der Einfügemarke einen Platzhalter ein. Er lässt sich wie ein Buchstabe löschen. Ohne
  Platzhalter kommen alle Bearbeitungen auf denselben Layer, zum Beispiel `DUEBEL`.
- **“Linie”**: Auf das Farbfeld klicken, um die Farbe zu wählen, oder auf sein Kreuz, um sie zu
  entfernen.
- **“Füllung”**, nur für SVG: die Farbe der Innenfläche. Manche Maschinen, etwa die Shaper Origin,
  erkennen daran die Art des Schnitts.

<!-- src: 033ee144f2c9 -->
## Tasten

<!-- src: f727f17f62bf -->
Die andere Taste ist auf dem Mac Cmd, sonst Alt.

<!-- src: 86230b97edfc -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Zeigen | Tab | “Ursprung des Teils” ein- oder ausschalten |
| Zeigen | Cmd gehalten | Die Richtung von X umkehren |
| Zeigen | Umschalt gehalten | Die aktuelle Fläche beibehalten und X an einer beliebigen Kante oder Linie ausrichten |

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: f2cf17f2d896 -->
- Im Namen eines Layers werden Akzente entfernt und Leerzeichen durch `_` ersetzt, weil manche
  Maschinen sie nicht annehmen.
- DXF kennt nur 255 Farben. Jede Linie erhält die ähnlichste davon.
- **Jede gezeichnete Bearbeitung ergibt eine Kontur.** Drei Bohrungen, die sich überschneiden,
  ergeben also drei Kreise. Um daraus eine einzige Form zu machen, das Teil öffnen, die drei
  Bohrungen auswählen und [gruppieren](bodies.md).
- **Ist eine Bearbeitung größer gezeichnet als das Teil, bleibt diese Zugabe erhalten.** Das
  Fräswerkzeug läuft über den Rand hinaus, so wie es gezeichnet wurde. Eine Bohrung, die über den
  Rand hinausragt, bleibt ein ganzer Kreis. Ein verknüpftes Teil, das sich in ein anderes einprägt,
  zum Beispiel ein Boden in seine Nut, endet am Rand und wird dann um die “Berechnete Zugabe”
  verlängert.
- **Weiß-schwarz gestrichelte Linien** zeigen auf dem Teil, wo eine Zugabe beginnt.
- **Damit ein Einschnitt in der Kontur bleibt**, das Teil öffnen, den Einschnitt und den Rohling
  auswählen, in den er schneidet, und beide [gruppieren](bodies.md). Die Gruppe zählt dann als ein
  Rohling.
- **Liegt eine Tasche über einer tieferen Vertiefung**, reicht sie nur um die “Berechnete Zugabe” in
  diese hinein. Bei 0 überdeckt sie sie ganz.
- “Auf eine ebene Fläche zeigen”: Die Fläche unter dem Mauszeiger ist gekrümmt.
- “Dieses Teil kann von dieser Seite nicht projiziert werden”: Auf eine andere Fläche des Teils
  zeigen.
- “Die roten Flächen werden nicht gelesen: Die Kontur kann um sie herum falsch sein”: Die Datei an
  diesen Stellen prüfen, bevor das Teil bearbeitet wird.
- “Die Kontur des Rohlings kann nicht gelesen werden: Die des fertigen Teils wird geschrieben”: Die
  Einschnitte am Rand sind Teil der Kontur.
- “Ein von unten ausgehöhlter Bereich ist von dieser Seite verdeckt”: Diese Bearbeitung ist von oben
  nicht möglich. Sie liegt auf dem Layer “Relief”.
- “Die Bohrungen in den Schmalflächen sind von dieser Seite nicht zu sehen”: Sie liegen auf dem
  Layer “Relief”.
- “Eine Zugabe würde das Teil anschneiden: Sie wird weggelassen”: Die Tasche endet am Rand.
- “Die Zugabe darf nicht negativ sein”: Für keine Zugabe 0 eingeben.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: 65af77b1365b -->
- [Gruppieren und Gruppierung aufheben](bodies.md): Bearbeitungen zu einer einzigen Kontur
  zusammenfassen.
- [Die Stückliste](export-diagram.md): einen ganzen Schnittplan
  exportieren, mit den Teilen an ihrem Platz auf den Platten.
- [Dateien und Dokumente](files.md): das Modell in 3D exportieren.
