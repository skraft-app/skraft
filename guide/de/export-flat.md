<!-- src: 067df6495b4a -->
# Als DXF oder SVG exportieren

<!-- src: 6cdaa7c6647c -->
“Als DXF exportieren” und “Als SVG exportieren” speichern ein Teil flach, von einer Seite gesehen:
seine Kontur und seine Bearbeitungen, nach Tiefe geordnet. Beide Werkzeuge werden gleich bedient;
nur die Datei ist eine andere:

<!-- src: 6b00ce83e316 -->
- **DXF**: für eine CNC-Maschine, ein CAM- oder ein CAD-Programm;
- **SVG**: für einen Laserschneider, eine handgeführte CNC-Fräse oder ein Zeichenprogramm.

<!-- src: 76c2ace89dc3 -->
Wo: Registerkarte “Prüfen”, Gruppe “Exportieren”. Standardmäßig kein Tastenkürzel.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: cc1f669e8c3f -->
1. “Als DXF exportieren” oder “Als SVG exportieren” wählen.

<!-- src: 41c0b14c1e69 -->
   ![“Als DXF exportieren” und “Als SVG exportieren” in der Gruppe “Exportieren” des Menübands](../images/de/export-flat-01-tool.png)

<!-- src: 131910640f48 -->
2. Auf eine ebene Fläche eines Teils zeigen: Das Teil wird von dieser Seite gesehen. Die Kontur und
   die Bearbeitungen werden darauf gezeichnet, jede in ihrer Tiefe, so wie sie in der Datei stehen.

<!-- src: d9800831c7b3 -->
   ![Eine Platte von oben: ihre Kontur in Blau, ihre Bearbeitungen in ihrer Tiefe, deren Zugaben gestrichelt](../images/de/export-flat-02-preview.png)

<!-- src: e70a07528de3 -->
3. Klicken: Das System fragt, wo die Datei gespeichert werden soll. Sie trägt den Namen des Teils
   und den der Seite, "Teil#1 - OBEN.dxf".

<!-- src: 7b221d5a405a -->
Das Werkzeug bleibt aktiv, für eine andere Seite oder ein anderes Teil.

<!-- src: feed16473a84 -->
Der Tooltip nennt die Maße des Teils von dieser Seite und zählt seine Bohrungen, Taschen und
Ausschnitte. Die beiden Pfeile zeigen den Nullpunkt der Datei: der rote ihre X-Achse, der grüne ihre
Y-Achse. X folgt der Länge des Teils, in der Nähe einer Kante der Kante.

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: d550f80cbb33 -->
Ein eingegebener Wert bestimmt die “Berechnete Zugabe”.

<!-- src: a6b0c2d92780 -->
## Die Optionen

<!-- src: 60948aeedbe1 -->
Sie stehen in der Karte des Werkzeugs, unter dem Menüband, und bleiben von einem Mal zum
nächsten erhalten.

<!-- src: 30c3de009c76 -->
![Die Optionen beider Werkzeuge, nummeriert wie unten](../images/de/export-flat-03-options.png)

<!-- src: a9a5f281366b -->
1. **“Ursprung”: “Ecke”**: Der Nullpunkt der Datei liegt an der linken unteren Ecke der Kontur.
2. **“Ursprung”: “Teil”**: Der Nullpunkt der Datei liegt am Ursprung des Teils. Eine SVG-Datei
   trägt dort zusätzlich ein kleines rotes Dreieck, das auch am Teil zu sehen ist: Die Shaper Origin
   setzt ihren Ursprung dorthin.
3. **“Berechnete Zugabe”**: wie weit eine Nut oder eine Tasche, die nur bis zum Rand gezeichnet ist,
   über diesen hinaus verlängert wird. Bei 0 endet sie am Rand.
4. **“Layers…”**: wählen, was die Datei enthält, auf welchen Layern und in welchen Farben.

<!-- src: 1cd98145fd2d -->
### Die Layer

<!-- src: 1044ecbf5b39 -->
Jede Maschine und jedes Programm erwartet eigene Layernamen, manchmal auch eigene Farben. “Layers…”
öffnet ein Dialogfeld, in dem sie eingestellt werden, mit einer Zeile je Linienart. DXF und SVG haben
jeweils ihre eigenen Einstellungen und Voreinstellungen.

<!-- src: 52b72297b2d7 -->
![Das Dialogfeld “Layers” eines SVG: die Einheit, dann eine Zeile je Linienart](../images/de/export-flat-04-layers.png)

<!-- src: 7f4b147e35d2 -->
| Linienart | Was sie ist | Layer zu Beginn |
|---|---|---|
| “Kontur” | Der Rand des Teils ringsum | `KONTUR` |
| “Ausschnitt” | Was durch das Teil geht und keine Bohrung ist | `AUSSCHNITT` |
| “Durchgangsloch” | Eine Bohrung von einer Seite zur anderen | `BOHRUNG_15.0_DURCH` |
| “Sackloch” | Eine Bohrung, die im Teil endet | `BOHRUNG_15.0_11.0` |
| “Tasche” | Eine Nut oder eine andere Vertiefung mit ebenem Grund | `TASCHE_11.0` |
| “Relief” | Schrägen, Senkungen und Abrundungen, die keine einheitliche Tiefe haben | `RELIEF` |
| “Text” | Der Name des Teils, in seiner Mitte | `TEXT` |

<!-- src: 3083e4b86a3b -->
- **Das Kontrollkästchen**: Ist es ausgeschaltet, steht die Linienart nicht in der Datei und wird
  auch nicht mehr auf das Teil gezeichnet. “Text” ist zu Beginn ausgeschaltet.
- **“Name des Layers”**: Die Platzhalter “Durchmesser” und “Tiefe” werden darin durch die Werte der
  Bearbeitung ersetzt, ein Layer je Wert. Das “+” des Felds setzt einen an der Einfügemarke ein; er
  lässt sich wie ein Buchstabe löschen. Ohne Platzhalter kommen alle auf denselben Layer:
  `DUEBEL`.
- **“Linie”**: das Farbfeld anklicken, um die Farbe zu wählen, sein Kreuz, um sie zu entfernen.
- **“Füllung”**, für SVG: die Farbe der Innenfläche. Manche Maschinen, etwa die Shaper Origin, lesen
  daraus die Art des Schnitts.
- **“Einheit”**: die der Zahlen in der Datei.
- **“Tiefen”**, für DXF: “Flach”, alles auf derselben Höhe, oder “In Z”, jede Kontur in ihrer Tiefe
  unter der Oberseite des Teils.

<!-- src: d87624937133 -->
“Anwenden” behält diese Einstellungen für alle Dokumente. Um zwischen Maschinen zu wechseln, die
Einstellungen im Menü “Voreinstellungen” oben im Dialogfeld speichern.

<!-- src: 033ee144f2c9 -->
## Die Tasten

<!-- src: f727f17f62bf -->
Auf dem Mac ist die andere Taste Cmd, sonst Alt.

<!-- src: 87d1eddef59f -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Zeigen | Tab | Zum nächsten “Ursprung” wechseln |
| Zeigen | Cmd gehalten | Die Richtung von X umkehren |
| Zeigen | Umschalt gehalten | Die Fläche unter dem Mauszeiger behalten und eine beliebige Kante oder Linie für X nehmen |

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: 24d4520812c0 -->
- Im Namen eines Layers werden Akzente entfernt und Leerzeichen zu `_`: Manche Maschinen lehnen sie
  ab.
- DXF kennt nur 255 Farben: Jede Linie erhält die nächstliegende.
- **Eine gezeichnete Bearbeitung ergibt eine Kontur.** Drei Bohrungen, die sich überschneiden, sind
  drei Kreise. Um daraus eine einzige Form zu machen, das Teil öffnen, die drei auswählen und
  [gruppieren](bodies.md).
- **Eine Bearbeitung, die größer als das Teil gezeichnet ist, behält ihre Zugabe**, magenta
  gestrichelt: Das Fräswerkzeug läuft über den Rand hinaus, so wie es gezeichnet wurde. Eine Bohrung,
  die übersteht, bleibt ein ganzer Kreis. Die berechnete Zugabe ist orange gestrichelt.
- “Auf eine ebene Fläche zeigen”: Die Fläche unter dem Mauszeiger ist gekrümmt.
- “Dieses Teil kann von dieser Seite nicht projiziert werden”: auf eine andere seiner Flächen zeigen.
- “Die roten Flächen werden nicht gelesen: Die Kontur kann um sie herum falsch sein”: die Datei an
  diesen Stellen prüfen, bevor sie bearbeitet wird.
- “Ein von unten ausgehöhlter Bereich ist von dieser Seite verdeckt”: Diese Bearbeitung erfolgt nicht
  von oben, sie steht nicht in der Datei.
- “Die Bohrungen in den Schmalflächen sind von dieser Seite nicht zu sehen”: Sie stehen nicht in der
  Datei.
- “Eine Zugabe würde das Teil anschneiden: Sie wird weggelassen”: Die Tasche endet am Rand.
- “Die Zugabe darf nicht negativ sein”: 0 eingeben, um keine zu haben.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: 6dd52b589aae -->
- [Gruppieren und Gruppierung auflösen](bodies.md): Bearbeitungen zu einer einzigen Kontur vereinen.
- [Die Stückliste](parts.md#den-schnittplan-als-dxf-oder-svg-exportieren): einen ganzen Schnittplan
  exportieren, mit den Teilen an ihrem Platz auf den Platten.
- [Dateien und Dokumente](files.md): das Modell in 3D exportieren.
