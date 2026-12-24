<!-- src: 6ad1f7a6b137 -->
# Verteilen

<!-- src: 71e97e2d4176 -->
“Verteilen” ordnet Kopien gleichmäßig zwischen zwei Punkten an: Stäbe zwischen zwei Pfosten,
Regalböden zwischen einem Unterboden und einem Oberboden. Das Teil selbst nimmt den ersten Platz
ein, seine Kopien die folgenden.

<!-- src: f97580651b9e -->
Wo: Registerkarte “Bauen”, Gruppe “Handhaben”. Standardmäßig kein Tastenkürzel.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: 915024cd30e8 -->
1. “Verteilen” wählen.

<!-- src: 6c208cf27932 -->
   ![“Verteilen” in der Gruppe “Handhaben” des Menübands](../images/de/distribute-01-tool.png)

<!-- src: 09e5157f912e -->
2. Das zu verteilende Teil anklicken. Sind bereits Teile ausgewählt, übernimmt das Werkzeug sie.
3. Den ersten Messpunkt anklicken: hier die Innenfläche eines Pfostens.
4. Die Anzahl der Teile eingeben: `5x`.
5. Die Maus auf die Innenfläche des anderen Pfostens führen: Die fünf Stäbe erscheinen zwischen den
   beiden Punkten, mit dem gemessenen Abstand. Klicken, um sie zu platzieren.

<!-- src: e8af598238f5 -->
   ![Die fünf Stäbe in der Vorschau, 920 zwischen den Pfosten](../images/de/distribute-02-preview.png)

<!-- src: 33403824684d -->
   ![Fünf Stäbe, zwischen zwei Pfosten verteilt](../images/de/distribute-03-slats.png)

<!-- src: 40b6d36ad4e0 -->
Direkt danach eine andere Anzahl, andere Zwischenräume oder einen anderen Abstand einzugeben führt
die Verteilung an derselben Stelle neu aus.

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: 8c88326791f5 -->
Die Werte werden in die “Maße” geschrieben, ohne irgendwo zu klicken, und die
Eingabetaste übernimmt sie ([Werte eingeben](values.md)).

<!-- src: 588be3597459 -->
- **Die Anzahl der Teile**: `5x` für insgesamt fünf Teile; `/5` für fünf Zwischenräume, also vier
  Teile.
- **Der Abstand** (“Abstand”): `920`, der zweite Punkt entlang der Messlinie.
- **Einzelne Zwischenräume**: `30;50` legt die ersten beiden fest, der Rest wird verteilt; `;;30`
  legt den letzten fest.
- **Direkt nach dem Verteilen**: Ein anderer Wert führt es an derselben Stelle neu aus, zwischen
  denselben Punkten, als ein einziger rückgängig zu machender Schritt: `7x` nach `5x` setzt sieben
  Stäbe statt fünf. Das gilt, solange nichts anderes getan oder ausgewählt wurde; Esc oder ein
  Rückgängig beendet es. Das nächste Verteilen übernimmt die eingegebene Anzahl.

<!-- src: a6b0c2d92780 -->
## Die Optionen

<!-- src: 7ccc7169c6ff -->
Sie stehen in den Karten des Werkzeugs, unter dem Menüband, und bleiben von einem Mal zum
nächsten erhalten.

<!-- src: ac201e3b0ab8 -->
![Die Optionen von “Verteilen”, nummeriert wie unten](../images/de/distribute-04-options.png)

<!-- src: 7e660de3e99a -->
1. **“Auswahl”: “Kontext”**: Ein Klick nimmt das Teil oder das Modul unter dem Mauszeiger, auf der
   Ebene des geöffneten Kontexts.
2. **“Auswahl”: “Teile”**: Ein Klick nimmt das Teil unter dem Mauszeiger, in beliebiger Tiefe.
3. **“Messung”: “Zwischen den Teilen”**: Die Zwischenräume zwischen den Teilen und den beiden
   Punkten sind gleich groß. Das ist die Standardeinstellung.
4. **“Messung”: “Mitte zu Mitte”**: Die Messpunkte sind die Mitten des ersten und des letzten Teils.
5. **“Achsen”: “Modell”**: entlang der Achsen des Modells verteilen.
6. **“Achsen”: “Kontext”**: entlang der Achsen des Moduls, das das Teil enthält.
7. **“Achsen”: “Instanz”**: entlang der Achsen des Teils selbst, auch wenn es gedreht ist.

<!-- src: 033ee144f2c9 -->
## Die Tasten

<!-- src: a48435575e3a -->
Auf dem Mac ist die Kopiertaste Option, sonst Strg.

<!-- src: 8da8335f3bcd -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Teil wählen | Umschalt + Klick | Ein Teil hinzufügen oder entfernen; Umschalt loslassen, um fortzufahren |
| Teil wählen | Ziehen | Rechteck: nach rechts, was es enthält; nach links, was es berührt |
| Erster Punkt | Doppelklick | Die letzte Verteilung an diesem Teil wiederholen |
| Erster und zweiter Punkt | → ← ↑ | Die Messlinie auf die rote, grüne oder blaue Achse fixieren |
| Zweiter Punkt | Option gehalten | Bis zum nächsten Hindernis gehen, ohne darauf zu zeigen |
| Zweiter Punkt | Umschalt + `+`, Umschalt + `−` | Ein Teil mehr, eines weniger |
| Alle | Tab | Zur anderen “Messung” wechseln |
| Zweiter Punkt | Esc | Den ersten Punkt neu setzen |
| Alle | Eingabe | Den eingegebenen Wert übernehmen |

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: 378798613849 -->
- Während des Verteilens erscheint das Teil durchscheinend an seinem ersten Platz, seine Kopien an
  den folgenden.
- “/1: Mindestens 2 Zwischenräume sind nötig”: `/1` lässt keinen Platz zum Verteilen.
- “Keine Verteilung zum Wiederholen”: Der Doppelklick beim ersten Punkt findet keine frühere
  Verteilung.
- Nach dem Verteilen wird die Auswahl aufgehoben.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: 4fb49a477871 -->
- [Entlang Linie kopieren](copy-line.md): Kopien in festem Abstand, vom Teil aus.
- [Im Raster kopieren](copy-grid.md): Kopien in Zeilen und Spalten.
