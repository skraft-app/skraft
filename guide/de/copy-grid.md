<!-- src: 859c77ddd1df -->
# Im Raster kopieren

<!-- src: ae0a3f9a3190 -->
“Im Raster kopieren” setzt die Kopien in Zeilen und Spalten in eine Ebene: Fliesen, Fächer,
Füße. Die Kopien eines Teils sind Instanzen desselben Teils: Sie ändern sich gemeinsam.

<!-- src: f97580651b9e -->
Wo: Registerkarte “Bauen”, Gruppe “Handhaben”. Standardmäßig kein Tastenkürzel.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: 884fd0d95795 -->
1. “Im Raster kopieren” wählen.

<!-- src: 1983bbc86740 -->
   ![“Im Raster kopieren” in der Gruppe “Handhaben” des Menübands](../images/de/copy-grid-01-tool.png)

<!-- src: a3e8ad3ee7bf -->
2. In den Optionen die “Messung” wählen: was die eingegebenen Abstände messen. Hier
   “Mitte zu Mitte”, der Abstand von einer Kopie zur nächsten.
3. Das zu kopierende Teil anklicken. Sind bereits Teile ausgewählt, übernimmt das Werkzeug sie.
4. Die Maus in die Diagonale führen, in der das Raster liegen soll: Die diagonale Kopie folgt,
   und die Pfeile zeigen die beiden Richtungen.

<!-- src: f87523c8002e -->
   ![Die diagonale Kopie folgt der Maus](../images/de/copy-grid-02-preview.png)

<!-- src: 6237c737ee38 -->
   Die beiden Abstände eingeben, durch ein Semikolon getrennt: `120;120`, dann die Eingabetaste.
5. Die Anzahl der Kopien je Seite eingeben: `3x;2x`, dann die Eingabetaste. Drei weitere entlang
   der ersten Seite, zwei entlang der zweiten.

<!-- src: e18e6620165c -->
   ![Zwölf Fliesen: vier mal drei, im Abstand von 120](../images/de/copy-grid-03-tiles.png)

<!-- src: 79f0f0d21a07 -->
Werden direkt danach andere Abstände oder andere Anzahlen eingegeben, werden die Kopien an ihrem
Platz neu erstellt.

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: 8c88326791f5 -->
Die Werte werden in die “Maße” geschrieben, ohne irgendwo zu klicken, und die
Eingabetaste übernimmt sie ([Werte eingeben](values.md)).

<!-- src: 367123cb7c03 -->
- **Die beiden Abstände** (“Maße”): `120;120`, gemessen, wie es die “Messung” angibt.
- **Die Anzahl der Kopien je Seite**: `3x;2x` mit dem angegebenen Abstand, `/3;/2` über die
  angegebenen Abstände verteilt oder gemischt, `3x;/4`. Eine leere Stelle steht für eine Kopie;
  `3x=` setzt drei auf jede Seite.
- **Direkt nach dem Kopieren**: Andere Abstände oder andere Anzahlen erstellen die Kopien an
  ihrem Platz neu, vom selben Teil aus, in einem einzigen Schritt zum Rückgängigmachen: `2x=`
  nach `3x;2x` setzt zwei auf jede Seite. Das gilt, solange nichts anderes getan oder ausgewählt
  wurde; Esc oder ein Rückgängigmachen beendet es. Die nächsten Kopien übernehmen die
  eingegebene Anzahl.

<!-- src: a6b0c2d92780 -->
## Die Optionen

<!-- src: 7ccc7169c6ff -->
Sie stehen in den Karten des Werkzeugs, unter dem Menüband, und bleiben von einem Mal zum
nächsten erhalten.

<!-- src: ffa14ad4915b -->
![Die Optionen von “Im Raster kopieren”, nummeriert wie unten](../images/de/copy-grid-04-options.png)

<!-- src: e4287a9d473a -->
1. **“Auswahl”: “Kontext”**: Ein Klick wählt das Teil oder das Modul unter dem Mauszeiger, auf
   der Ebene des geöffneten Kontexts.
2. **“Auswahl”: “Teile”**: Ein Klick wählt das Teil unter dem Mauszeiger, in beliebiger Tiefe.
3. **“Messung”: “Rand zu Rand”**: Jeder Abstand reicht von der Rückseite des Originals bis zur
   Vorderseite der letzten Kopie.
4. **“Messung”: “Mitte zu Mitte”**: von der Mitte des Originals bis zur Mitte der letzten Kopie;
   bei einer Kopie je Seite ist das der Abstand von Kopie zu Kopie.
5. **“Messung”: “Zwischen den Teilen”**: der Zwischenraum zwischen dem Original und der ersten
   Kopie, bis zur letzten.
6. **“Achsen”: “Modell”**: entlang der Achsen des Modells kopieren.
7. **“Achsen”: “Kontext”**: entlang der Achsen des Moduls, das das Teil enthält.
8. **“Achsen”: “Instanz”**: entlang der Achsen des Teils selbst, auch wenn es gedreht ist.
9. **“Symmetrie”**: eine Kopie je Seite, symmetrisch zum Original.

<!-- src: 033ee144f2c9 -->
## Die Tasten

<!-- src: a48435575e3a -->
Auf dem Mac ist die Kopiertaste Option, sonst Strg.

<!-- src: e156494c74bb -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Auswahl des Teils | Umschalt + Klick | Ein Teil hinzufügen oder entfernen; Umschalt loslassen, um fortzufahren |
| Auswahl des Teils | ziehen | Rechteck: nach rechts, was es enthält; nach links, was es berührt |
| Platzierung | → ← ↑ | Das Raster in der Ebene senkrecht zur roten, grünen oder blauen Achse |
| Platzierung | Umschalt + `+`, Umschalt + `−` | Eine Kopie mehr, eine weniger, auf jeder Seite |
| Platzierung | Option, kurz gedrückt | “Symmetrie” umschalten |
| Alle | Tab | Zur nächsten “Messung” wechseln |
| Alle | Esc | Einen Schritt zurückgehen; am Anfang die Auswahl aufheben |
| Alle | Eingabe | Den eingegebenen Wert übernehmen |

<!-- src: 47339a81fbb9 -->
Ohne Pfeiltaste liegt das Raster flach, in der Ebene senkrecht zur blauen Achse.

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: 9bcf2c00ab3c -->
- Die Kopien gehen von der Mitte des Quaders aus, der das Teil umschließt; an den vier Ecken des
  Rasters erscheinen diese Quader während der Platzierung gestrichelt.
- Die Maus hält beim Mindestabstand an, bei dem sich die Kopien berühren.
- “50 liegt unter dem Mindestabstand von 120”: Beim eingegebenen Abstand würden sich die Kopien
  überschneiden.
- “Symmetrisches Kopieren gilt nur für eine einzige Kopie”: Die “Symmetrie” gilt nur bei einer
  Kopie je Seite.
- Nach dem Kopieren wird die Auswahl aufgehoben.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: dc05976e4396 -->
- [Entlang Linie kopieren](copy-line.md): Kopien in einer einzigen Richtung.
- [Verteilen](distribute.md): Kopien mit gleichmäßigem Abstand zwischen zwei Punkten.
