<!-- src: 690bef50dfbf -->
# Quader

<!-- src: 2e3930da69fc -->
Mit “Quader” zeichnen Sie ein rechteckiges Teil, zum Beispiel ein Brett, eine Platte oder ein Bein.
Zuerst wird die Grundfläche auf dem Boden oder auf einer Fläche gezeichnet, danach die Höhe
angegeben.

<!-- src: 18fdcd08ccac -->
Der Befehl befindet sich auf der Registerkarte “Bauen” in der Gruppe “Zeichnen”. Tastenkürzel: R.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: c9079ba0ed1d -->
1. “Quader” wählen.

<!-- src: 1f9cafa6187c -->
   ![“Quader” in der Gruppe “Zeichnen” des Menübands](../images/de/shelf-01-cuboid-tool.png)

<!-- src: 4f5189dc8502 -->
2. Die erste Ecke der Grundfläche anklicken. Die Grundfläche liegt auf der Fläche unter dem
   Mauszeiger oder, wenn dort keine Fläche ist, auf dem Boden.
3. Die gegenüberliegende Ecke anklicken. Alternativ die beiden Seitenlängen eingeben, hier
   `600;400`, und mit der Eingabetaste bestätigen.
4. Die Maus für die Höhe nach oben bewegen und klicken. Alternativ die Höhe eingeben, hier `18`, und
   mit der Eingabetaste bestätigen.

<!-- src: 5cdb3c22b300 -->
   ![Einen Quader zeichnen: Die erste Ecke anklicken, die Grundfläche folgt der Maus, 600;400 eingeben, dann die Höhe 18](../images/de/cuboid-03-gesture.png)

<!-- src: 9cb8a9bcff48 -->
   ![Ein Quader mit den Maßen 600 × 400 × 18 mm](../images/de/cuboid-01-made.png)

<!-- src: 50597fa354bc -->
Der Quader ist ein Teil und erscheint mit Länge, Breite und Dicke in der “Stückliste”. Wird er in
einem geöffneten Teil gezeichnet, entsteht kein neues Teil, sondern ein Volumenkörper des geöffneten
Teils, der Material hinzufügt oder entfernt (siehe [Das Modellierprinzip](modelling.md)).

<!-- src: 7a45aebd0066 -->
Statt zweimal zu klicken, können Sie die Grundfläche auch aufziehen: An der ersten Ecke die
Maustaste drücken, ziehen und an der gegenüberliegenden Ecke loslassen.

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: 6ea9c057d44c -->
Die Werte lassen sich direkt eintippen, ohne vorher in ein Feld zu klicken. Sie erscheinen unten
rechts im Feld “Maße” und werden mit der Eingabetaste bestätigt.

<!-- src: e05fe03008c6 -->
- **Die Grundfläche** (“Maße”): `600;400`. Mit `600=` entsteht ein Quadrat. Mit `;400` bleibt die
  aktuelle Länge erhalten, und nur die Breite ändert sich.
- **Grundfläche und Höhe zusammen**: `600;400;18` oder `50==` für einen Würfel. Der Quader ist
  sofort fertig.
- **Die Höhe** (“Höhe”): `18`.
- **Der Versatz**, jederzeit: `3x` (siehe “Versatz” weiter unten).
- **Die Abrundung**, jederzeit: `5r` (siehe “Abrundung” weiter unten).
- **Von einer Ecke aus**: die Abstände zur Ecke, `20` entlang einer Kante oder `20;30` auf einer
  Fläche.
- **Direkt nach dem Zeichnen**: Wenn Sie neue Werte eingeben, wird der Quader an derselben Stelle
  neu erstellt. `30` ändert die Höhe, `600;300` die Grundfläche bei gleicher Höhe und `600;300;30`
  beides. Der Quader erstreckt sich weiterhin in die Richtungen, in die er gezeichnet wurde, und
  behält den gerade vergebenen Namen. Rückgängig zu machen ist weiterhin nur ein einziger Schritt.

<!-- src: e8fc1e8af542 -->
Für eingegebene Werte gilt die Richtung der Maus: Die Grundfläche erstreckt sich zu der Seite, auf
der sich der Mauszeiger befindet. Sie können auch eine Rechnung eingeben, zum Beispiel `600-2*18`
oder `@/2` für die Hälfte des aktuellen Werts. Einheiten, Rechnungen und mehrere Werte auf einmal
beschreibt die Seite [Werte eingeben](values.md).

<!-- src: a6b0c2d92780 -->
## Optionen

<!-- src: 667d11ed9836 -->
Die Optionen befinden sich in der Karte des Werkzeugs unter dem Menüband. Die ersten beiden sind
Eingabefelder, die übrigen Schaltflächen mit Symbol, die bei aktiver Option hervorgehoben sind.
Außer “Von einer Ecke aus” bleiben alle Einstellungen für die nächste Verwendung gespeichert.

<!-- src: a554d4af46a3 -->
![Die Optionen von “Quader”, nummeriert wie in der folgenden Liste](../images/de/cuboid-02-options.png)

<!-- src: 714ad3c45f12 -->
1. **“Versatz”**: Versetzt die Kontur der Grundfläche, die Höhe bleibt unverändert. Bei einem
   positiven Wert wächst die Grundfläche auf jeder Seite um diese Länge, bei einem negativen
   schrumpft sie. Die angezeigten und eingegebenen Längen gelten weiterhin für die gezeichnete
   Kontur, die gestrichelt erscheint. Der tatsächliche Quader erscheint mit durchgezogenen Linien.
2. **“Abrundung”**: Rundet die vier Ecken der Grundfläche mit dem angegebenen Radius ab, und zwar
   nach dem Versatz.
3. **“Zentriert”**: Der erste Klick setzt die Mitte der Grundfläche statt einer Ecke. Eingegeben
   werden weiterhin die gesamten Längen.
4. **“Zentrierte Höhe”**: Der Quader erstreckt sich gleich weit nach beiden Seiten der Grundfläche.
   Eingegeben wird die gesamte Höhe.
5. **“Von einer Ecke aus”**: Der erste Punkt wird von der Ecke aus gemessen, die dem Mauszeiger am
   nächsten liegt. Eingegeben werden seine Abstände zu dieser Ecke.
6. **“Zeichnen in”**: Der Quader wird im Modul des Teils erstellt, das beim ersten Klick unter dem
   Mauszeiger liegt.
7. **“Pipette”**: Der Quader übernimmt das Material des Teils, das beim ersten Klick unter dem
   Mauszeiger liegt. Die Schaltfläche zeigt dann die Farbe dieses Materials.
8. **“Teile benennen”**: Fragt nach dem Namen des Quaders, sobald er fertig ist. Ist die Option
   ausgeschaltet, können Sie in der Meldung zum neuen Teil auf “Umbenennen” klicken.

<!-- src: a0bdb1ea661b -->
“Versatz”, “Zentrierte Höhe”, “Zeichnen in”, “Pipette” und “Teile benennen” gelten gemeinsam für
alle Formen, die diese Optionen haben: Eine Änderung bei einer Form wirkt sich auch auf die anderen
aus. In einem geöffneten Teil entfallen die letzten drei, denn dort entsteht kein neues Teil,
sondern ein Volumenkörper des geöffneten Teils.

<!-- src: 033ee144f2c9 -->
## Tasten

<!-- src: ee1f0a7847f6 -->
Die Kopiertaste ist auf dem Mac Option, sonst Strg. Die andere Taste ist auf dem Mac Cmd, sonst Alt.

<!-- src: aa28e2ce92f7 -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Erste Ecke | → ← ↑ | Senkrecht zur roten, grünen oder blauen Achse zeichnen (↑: flach liegend) |
| Erste Ecke | ↓ | In der Ebene der Fläche unter dem Mauszeiger zeichnen |
| Erste Ecke | Option gedrückt halten | Den ersten Punkt in die Mitte der Fläche unter dem Mauszeiger setzen |
| Erste Ecke | Option gedrückt halten, dann Umschalt | Die ganze Fläche unter dem Mauszeiger als Grundfläche verwenden |
| Erste Ecke | Cmd | “Von einer Ecke aus” umschalten |
| Gegenüberliegende Ecke | Pfeiltasten | Die Ebene der Grundfläche fixieren |
| Gegenüberliegende Ecke | Option | “Zentriert” umschalten |
| Gegenüberliegende Ecke | Doppelklick | Die letzte Höhe übernehmen: Der Quader ist fertig |
| Höhe | Umschalt gedrückt halten | Die letzte Höhe übernehmen |
| Höhe | Option gedrückt halten | Bis zur ersten Fläche ziehen, auf die der Quader trifft |
| Höhe | Option kurz drücken | “Zentrierte Höhe” umschalten |
| Alle | Esc | Einen Schritt zurückgehen |
| Alle | Eingabe | Eingegebenen Wert übernehmen |

<!-- src: e82c8419ba9a -->
Ist die Grundfläche fast quadratisch, rastet die gegenüberliegende Ecke am Quadrat ein. Die Höhe
rastet auf der Höhe des Punkts oder der parallelen Fläche unter dem Mauszeiger ein.

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: 0f1a6122e354 -->
- Die Lage der Grundfläche richtet sich danach, was unter dem Mauszeiger liegt. Klicken Sie zuerst
  auf eine Fläche, liegt die Grundfläche auf dieser Fläche. Klicken Sie zuerst auf eine schräge
  Kante, folgen ihre Seiten dieser Kante. Liegt die gegenüberliegende Ecke senkrecht über der
  ersten, steht die Grundfläche aufrecht.
- “Leerer Quader: Ein Maß ist null”: Eine der Längen oder die Höhe ist null. Es wird nichts
  erstellt.
- “Leere Grundfläche: eine gegenüberliegende Ecke wählen”: Die gegenüberliegende Ecke fällt mit der
  ersten zusammen.
- “Leere Grundfläche: Zwei Längen sind nötig”: Für die Grundfläche wurde nur eine Länge eingegeben.
- “Abrundung zu groß: höchstens die Hälfte der kurzen Seite der erstellten Grundfläche”: Die
  “Abrundung” verkleinern.
- “Der Versatz lässt nichts von der Form übrig”: Der “Versatz” ist negativ und größer als die halbe
  Breite der Grundfläche.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: cf933553faa5 -->
- [Zylinder](cylinder.md), [Regelmäßiges Prisma](regular-prism.md), [Prisma](prism.md) und
  [Drehkörper](turn.md): die anderen Formen mit denselben gemeinsamen Optionen.
- [Das Modellierprinzip](modelling.md): Teile, Volumenkörper und Kopien.
- [Strecken](stretch.md): die Länge eines Quaders nachträglich ändern.
