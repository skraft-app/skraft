<!-- src: 859c77ddd1df -->
# Im Raster kopieren

<!-- src: ae0a3f9a3190 -->
“Im Raster kopieren” ordnet Kopien in Zeilen und Spalten auf einer Ebene an, zum Beispiel Fliesen,
Fächer oder Füße. Die Kopien eines Teils sind Instanzen desselben Teils und ändern sich daher
gemeinsam.

<!-- src: f97580651b9e -->
Der Befehl befindet sich auf der Registerkarte “Bauen” in der Gruppe “Handhaben”. Ein Tastenkürzel
ist standardmäßig nicht belegt.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: 884fd0d95795 -->
1. “Im Raster kopieren” wählen.

<!-- src: 1983bbc86740 -->
   ![“Im Raster kopieren” in der Gruppe “Handhaben” des Menübands](../images/de/copy-grid-01-tool.png)

<!-- src: a3e8ad3ee7bf -->
2. In den Optionen die “Messung” wählen. Sie legt fest, worauf sich die eingegebenen Abstände
   beziehen. Hier ist es “Mitte zu Mitte”, also der Abstand von einer Kopie zur nächsten.
3. Das Teil anklicken, das kopiert werden soll. Sind bereits Teile ausgewählt, verwendet das
   Werkzeug diese.
4. Die Maus diagonal in die Richtung bewegen, in der das Raster entstehen soll. Die diagonal
   gegenüberliegende Kopie folgt der Maus, und Pfeile zeigen die beiden Richtungen des Rasters.

<!-- src: f87523c8002e -->
   ![Die diagonal gegenüberliegende Kopie folgt der Maus](../images/de/copy-grid-02-preview.png)

<!-- src: 6237c737ee38 -->
   Die beiden Abstände durch ein Semikolon getrennt eingeben, hier `120;120`, und mit der
   Eingabetaste bestätigen.
5. Die Anzahl der Kopien je Seite eingeben, hier `3x;2x`, und mit der Eingabetaste bestätigen. Damit
   kommen entlang der ersten Seite drei Kopien hinzu und entlang der zweiten Seite zwei.

<!-- src: e18e6620165c -->
   ![Zwölf Fliesen, vier mal drei, im Abstand von 120 mm](../images/de/copy-grid-03-tiles.png)

<!-- src: 79f0f0d21a07 -->
Direkt danach lassen sich die Kopien noch anpassen: Werden andere Abstände oder andere Anzahlen
eingegeben, werden sie entsprechend neu gesetzt.

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: 8c88326791f5 -->
Die Werte lassen sich direkt eintippen, ohne vorher in ein Feld zu klicken. Sie erscheinen im Feld
“Maße” und werden mit der Eingabetaste bestätigt (siehe [Werte eingeben](values.md)).

<!-- src: 367123cb7c03 -->
- **Die beiden Abstände** (“Maße”): Zum Beispiel `120;120`, gemessen gemäß der Option “Messung”.
- **Anzahl der Kopien je Seite**: `3x;2x` setzt die Kopien in den angegebenen Abständen, `/3;/2`
  verteilt sie auf die angegebenen Abstände. Beides lässt sich mischen, zum Beispiel `3x;/4`. Bleibt
  eine Stelle leer, entsteht auf dieser Seite eine Kopie. `3x=` ergibt drei Kopien auf jeder Seite.
- **Direkt nach dem Kopieren**: Werden andere Abstände oder andere Anzahlen eingegeben, werden die
  Kopien neu gesetzt, ausgehend vom selben Teil. So ergibt `2x=` nach `3x;2x` zwei Kopien auf jeder
  Seite. Rückgängig zu machen ist dabei nur ein einziger Schritt. Das ist möglich, solange Sie
  nichts anderes tun oder auswählen, nicht Esc drücken und nichts rückgängig machen. Beim nächsten
  Kopieren ist die eingegebene Anzahl voreingestellt.

<!-- src: a6b0c2d92780 -->
## Optionen

<!-- src: 7ccc7169c6ff -->
Die Optionen befinden sich in den Karten des Werkzeugs unter dem Menüband. Die Einstellungen bleiben
für die nächste Verwendung gespeichert.

<!-- src: ffa14ad4915b -->
![Die Optionen von “Im Raster kopieren”, nummeriert wie unten](../images/de/copy-grid-04-options.png)

<!-- src: e4287a9d473a -->
1. **“Auswahl”: “Kontext”**: Ein Klick wählt das Teil oder das Modul unter dem Mauszeiger aus, und
   zwar auf der Ebene des geöffneten Kontexts.
2. **“Auswahl”: “Teile”**: Ein Klick wählt das Teil unter dem Mauszeiger aus, egal wie tief es
   verschachtelt ist.
3. **“Messung”: “Rand zu Rand”**: Jeder Abstand reicht von der Rückseite des Originals bis zur
   Vorderseite der letzten Kopie.
4. **“Messung”: “Mitte zu Mitte”**: Jeder Abstand reicht von der Mitte des Originals bis zur Mitte
   der letzten Kopie. Bei einer Kopie je Seite ist das der Abstand von Kopie zu Kopie.
5. **“Messung”: “Zwischen den Teilen”**: Gemessen wird der Zwischenraum zwischen dem Original und
   der ersten Kopie, bei mehreren Kopien der Raum bis zur letzten.
6. **“Achsen”: “Modell”**: Kopiert wird entlang der Achsen des Modells.
7. **“Achsen”: “Kontext”**: Kopiert wird entlang der Achsen des Moduls, in dem das Teil liegt.
8. **“Achsen”: “Instanz”**: Kopiert wird entlang der Achsen des Teils selbst, auch wenn es gedreht
   ist.
9. **“Symmetrie”**: Es entsteht eine Kopie je Seite, spiegelbildlich zum Original.

<!-- src: 033ee144f2c9 -->
## Tasten

<!-- src: a48435575e3a -->
Die Kopiertaste ist auf dem Mac Option, sonst Strg.

<!-- src: e156494c74bb -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Teil auswählen | Umschalt + Klick | Teil zur Auswahl hinzufügen oder daraus entfernen; zum Fortfahren Umschalt loslassen |
| Teil auswählen | Ziehen | Auswahlrechteck: nach rechts alles, was es enthält; nach links alles, was es berührt |
| Kopien platzieren | → ← ↑ | Raster auf die Ebene senkrecht zur roten, grünen oder blauen Achse legen |
| Kopien platzieren | Umschalt + `+`, Umschalt + `−` | Eine Kopie mehr oder weniger auf jeder Seite |
| Kopien platzieren | Option kurz drücken | “Symmetrie” ein- oder ausschalten |
| Alle | Tab | Zur nächsten “Messung” wechseln |
| Alle | Esc | Einen Schritt zurückgehen; am Anfang die Auswahl aufheben |
| Alle | Eingabe | Eingegebenen Wert übernehmen |

<!-- src: 47339a81fbb9 -->
Wird keine Pfeiltaste gedrückt, liegt das Raster flach, also auf der Ebene senkrecht zur blauen
Achse.

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: 9bcf2c00ab3c -->
- Die Abstände gehen von der Mitte des Quaders aus, der das Teil umschließt. Beim Platzieren werden
  die Quader an den vier Ecken des Rasters gestrichelt angezeigt.
- Mit der Maus lassen sich die Kopien nur bis zum Mindestabstand heranschieben, bei dem sie sich
  berühren.
- “50 liegt unter dem Mindestabstand von 120”: Beim eingegebenen Abstand würden sich die Kopien
  überschneiden.
- “Symmetrisches Kopieren gilt nur für eine einzige Kopie”: Die “Symmetrie” lässt sich nur bei einer
  Kopie je Seite anwenden.
- Nach dem Kopieren wird die Auswahl aufgehoben.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: dc05976e4396 -->
- [Entlang Linie kopieren](copy-line.md): Kopien in einer einzigen Richtung aufreihen.
- [Verteilen](distribute.md): Kopien gleichmäßig zwischen zwei Punkten anordnen.
