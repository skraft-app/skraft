<!-- src: 114dcdfde2a3 -->
# Entlang Linie kopieren

<!-- src: 9ab14e1fc7f6 -->
“Entlang Linie kopieren” reiht Kopien in gleichmäßigen Abständen in einer Richtung auf, zum Beispiel
Stäbe, Latten oder Regalböden. Die Kopien eines Teils sind Instanzen desselben Teils und ändern sich
daher gemeinsam.

<!-- src: f97580651b9e -->
Der Befehl befindet sich auf der Registerkarte “Bauen” in der Gruppe “Handhaben”. Ein Tastenkürzel
ist standardmäßig nicht belegt.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: 32a73da698a7 -->
1. “Entlang Linie kopieren” wählen.

<!-- src: 407aebaadf8f -->
   ![“Entlang Linie kopieren” in der Gruppe “Handhaben” des Menübands](../images/de/copy-line-01-tool.png)

<!-- src: 6c259330c838 -->
2. In den Optionen die “Messung” wählen. Sie legt fest, worauf sich der eingegebene Abstand bezieht.
   Hier ist es “Mitte zu Mitte”, also der Abstand von einer Kopie zur nächsten.
3. Das Teil anklicken, das kopiert werden soll. Sind bereits Teile ausgewählt, verwendet das
   Werkzeug diese.
4. Die Maus in die gewünschte Richtung bewegen (→ fixiert die rote Achse). Die Kopie folgt der Maus,
   und ihr Abstand wird angezeigt.

<!-- src: a295e8f324a3 -->
   ![Der Ablauf: Teil anklicken, → drücken, die Kopie folgt der Maus, 100 eingeben, danach 4x](../images/de/copy-line-05-gesture.png)

<!-- src: f3ad6b975b10 -->
   Den Abstand eingeben, hier `100`, und mit der Eingabetaste bestätigen. Eine Kopie wird gesetzt.
5. Die gewünschte Anzahl der Kopien eingeben, hier `4x`, und mit der Eingabetaste bestätigen. Jetzt
   sind es vier Kopien im gleichen Abstand. Mit `/4` würden stattdessen vier Kopien auf den
   eingegebenen Abstand verteilt.

<!-- src: d6df3adebeee -->
   ![Fünf Stäbe im Abstand von 100 mm](../images/de/copy-line-04-slats.png)

<!-- src: 60239103be04 -->
Direkt danach lassen sich die Kopien noch anpassen: Wird ein anderer Abstand oder eine andere Anzahl
eingegeben, werden sie entsprechend neu gesetzt.

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: 8c88326791f5 -->
Die Werte lassen sich direkt eintippen, ohne vorher in ein Feld zu klicken. Sie erscheinen im Feld
“Maße” und werden mit der Eingabetaste bestätigt (siehe [Werte eingeben](values.md)).

<!-- src: 1ca334c990fa -->
- **Abstand** (“Abstand”): Zum Beispiel `100`, gemessen gemäß der Option “Messung”.
- **Anzahl der Kopien**: `4x` ergibt vier Kopien im angegebenen Abstand, `/4` verteilt vier Kopien
  auf den angegebenen Abstand.
- **Direkt nach dem Kopieren**: Wird ein anderer Wert eingegeben, werden die Kopien neu gesetzt,
  ausgehend vom selben Teil und in derselben Richtung. So verteilt `/4` nach `4x` die vier Kopien
  auf den Abstand. Rückgängig zu machen ist dabei nur ein einziger Schritt. Das ist möglich, solange
  Sie nichts anderes tun oder auswählen, nicht Esc drücken und nichts rückgängig machen. Beim
  nächsten Kopieren ist die eingegebene Anzahl voreingestellt.

<!-- src: a6b0c2d92780 -->
## Optionen

<!-- src: 7ccc7169c6ff -->
Die Optionen befinden sich in den Karten des Werkzeugs unter dem Menüband. Die Einstellungen bleiben
für die nächste Verwendung gespeichert.

<!-- src: 4e4adf09d426 -->
![Die Optionen von “Entlang Linie kopieren”, nummeriert wie unten](../images/de/copy-line-02-options.png)

<!-- src: 7bfd49203434 -->
1. **“Auswahl”: “Kontext”**: Ein Klick wählt das Teil oder das Modul unter dem Mauszeiger aus, und
   zwar auf der Ebene des geöffneten Kontexts.
2. **“Auswahl”: “Teile”**: Ein Klick wählt das Teil unter dem Mauszeiger aus, egal wie tief es
   verschachtelt ist.
3. **“Messung”: “Rand zu Rand”**: Der Abstand reicht von der Rückseite des Originals bis zur
   Vorderseite der letzten Kopie.
4. **“Messung”: “Mitte zu Mitte”**: Der Abstand reicht von der Mitte des Originals bis zur Mitte der
   letzten Kopie. Bei einer einzigen Kopie ist das der Abstand von Kopie zu Kopie.
5. **“Messung”: “Zwischen den Teilen”**: Gemessen wird der Zwischenraum zwischen dem Original und
   der ersten Kopie, bei mehreren Kopien der Raum bis zur letzten.
6. **“Achsen”: “Modell”**: Kopiert wird entlang der Achsen des Modells.
7. **“Achsen”: “Kontext”**: Kopiert wird entlang der Achsen des Moduls, in dem das Teil liegt.
8. **“Achsen”: “Instanz”**: Kopiert wird entlang der Achsen des Teils selbst, auch wenn es gedreht
   ist.
9. **“Symmetrie”**: Es entsteht eine einzige Kopie, spiegelbildlich zum Original.

<!-- src: 033ee144f2c9 -->
## Tasten

<!-- src: a48435575e3a -->
Die Kopiertaste ist auf dem Mac Option, sonst Strg.

<!-- src: 132789407a87 -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Teil auswählen | Umschalt + Klick | Teil zur Auswahl hinzufügen oder daraus entfernen; zum Fortfahren Umschalt loslassen |
| Teil auswählen | Ziehen | Auswahlrechteck: nach rechts alles, was es enthält; nach links alles, was es berührt |
| Kopien platzieren | → ← ↑ | Richtung auf die rote, grüne oder blaue Achse fixieren |
| Kopien platzieren | Umschalt + `+`, Umschalt + `−` | Eine Kopie mehr oder weniger |
| Kopien platzieren | Option kurz drücken | “Symmetrie” ein- oder ausschalten |
| Alle | Tab | Zur nächsten “Messung” wechseln |
| Alle | Esc | Einen Schritt zurückgehen; am Anfang die Auswahl aufheben |
| Alle | Eingabe | Eingegebenen Wert übernehmen |

<!-- src: 35f24959c721 -->
Wird keine Pfeiltaste gedrückt, folgt die Richtung der Achse, die dem Mauszeiger auf dem Bildschirm
am nächsten liegt. Bewegt sich die Maus durch eine Fläche des Quaders, der das Teil umschließt, gilt
die Achse dieser Fläche.

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: db24bde60743 -->
- Die Abstände gehen von der Mitte des Quaders aus, der das Teil umschließt. Beim Platzieren werden
  die Quader der Kopien gestrichelt angezeigt.
- Mit der Maus lassen sich die Kopien nur bis zum Mindestabstand heranschieben, bei dem sie sich
  berühren.
- “50 liegt unter dem Mindestabstand von 120”: Beim eingegebenen Abstand würden sich die Kopien
  überschneiden.
- “Symmetrisches Kopieren gilt nur für eine einzige Kopie”: Die “Symmetrie” lässt sich nicht auf
  mehrere Kopien anwenden.
- Nach dem Kopieren wird die Auswahl aufgehoben.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: b61d5bb36351 -->
- [Spiegeln](flip.md): ein Teil an Ort und Stelle spiegeln.
- [Im Raster kopieren](copy-grid.md): Kopien in Zeilen und Spalten anordnen.
- [Verteilen](distribute.md): Kopien gleichmäßig zwischen zwei Punkten anordnen.
- [Verschieben](move.md): eine Kopie oder eine Reihe von Kopien ab einem gewählten Punkt anlegen.
