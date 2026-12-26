<!-- src: 9ab296020664 -->
# Zylinder

<!-- src: a5cea01493af -->
Mit “Zylinder” zeichnen Sie ein rundes Teil, zum Beispiel ein Bein, einen Holznagel oder einen
Dübel. Zuerst wird die Mitte der Grundfläche gesetzt, danach werden Radius und Höhe angegeben.

<!-- src: 9eca026cba53 -->
Der Befehl befindet sich auf der Registerkarte “Bauen” in der Gruppe “Zeichnen”. Tastenkürzel: C.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: e4f3e5480378 -->
1. “Zylinder” wählen.

<!-- src: 1d8cee028a46 -->
   ![“Zylinder” in der Gruppe “Zeichnen” des Menübands](../images/de/cylinder-01-tool.png)

<!-- src: ed4b7264e874 -->
2. Die Mitte der Grundfläche auf dem Boden oder auf einer Fläche anklicken.
3. Für den Radius auf den Rand klicken oder den Wert eingeben. Radius und Höhe lassen sich auch
   zusammen eingeben, durch ein Semikolon getrennt. Für ein Bein mit 40 mm Durchmesser und 700 mm
   Höhe `20;700` eingeben und mit der Eingabetaste bestätigen.
4. Wurde die Höhe noch nicht eingegeben, die Maus nach oben bewegen und klicken oder den Wert
   eingeben.

<!-- src: 8b1ac534ad9f -->
   ![Einen Zylinder zeichnen: Die Mitte anklicken, die Grundfläche folgt der Maus, dann 20;700 eingeben](../images/de/cylinder-04-gesture.png)

<!-- src: c5cdf1444020 -->
   ![Ein Bein mit 40 mm Durchmesser und 700 mm Höhe](../images/de/cylinder-02-leg.png)

<!-- src: caa4162333bb -->
Wie der “Quader” ist auch der Zylinder ein Teil, und sein größtes Maß ist die Länge. Bei einem Bein
ist die Höhe also die Länge, und der Durchmesser ergibt Breite und Dicke. Bei einer Scheibe, die
breiter als hoch ist, etwa einer Sitzfläche, ergibt der Durchmesser Länge und Breite, und die Höhe
ist die Dicke. Wird der Zylinder in einem geöffneten Teil gezeichnet, entsteht ein Volumenkörper
dieses Teils, der Material hinzufügt oder entfernt (siehe [Das Modellierprinzip](modelling.md)).

<!-- src: 02f9dffc9918 -->
Statt zweimal zu klicken, können Sie die Grundfläche auch aufziehen: In der Mitte die Maustaste
drücken, ziehen und am Rand loslassen.

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: 8c88326791f5 -->
Die Werte lassen sich direkt eintippen, ohne vorher in ein Feld zu klicken. Sie erscheinen im Feld
“Maße” und werden mit der Eingabetaste bestätigt (siehe [Werte eingeben](values.md)).

<!-- src: eafc303eba64 -->
- **Die Grundfläche** (“Radius” oder “Durchmesser”, je nach “Messung”): `20`.
- **Grundfläche und Höhe zusammen**: `20;700`. Der Zylinder ist sofort fertig.
- **Die Höhe** (“Höhe”): `700`.
- **Der Versatz**, jederzeit: `3x`.
- **Von einer Ecke aus**: die Abstände der Mitte zur Ecke, `20` entlang einer Kante oder `20;30` auf
  einer Fläche.
- **Direkt nach dem Zeichnen**: Wenn Sie neue Werte eingeben, wird der Zylinder an derselben Stelle
  neu erstellt. `500` ändert die Höhe, `25;500` den Radius (oder den Durchmesser) und die Höhe. Der
  Zylinder behält den gerade vergebenen Namen. Rückgängig zu machen ist weiterhin nur ein einziger
  Schritt.

<!-- src: a6b0c2d92780 -->
## Optionen

<!-- src: 7c07cccaa7d3 -->
Die Optionen befinden sich in der Karte des Werkzeugs unter dem Menüband. Außer “Von einer Ecke aus”
bleiben alle Einstellungen für die nächste Verwendung gespeichert.

<!-- src: 34a27bc6f1c0 -->
![Die Optionen von “Zylinder”, nummeriert wie in der folgenden Liste](../images/de/cylinder-03-options.png)

<!-- src: be38116f0317 -->
1. **“Versatz”**: Vergrößert den Radius um diese Länge oder verkleinert ihn bei einem negativen
   Wert. Der gezeichnete Kreis erscheint gestrichelt, der tatsächliche Zylinder mit durchgezogenen
   Linien.
2. **“Messung”: “Radius”**: Die Grundfläche wird von der Mitte zum Rand gemessen.
3. **“Messung”: “Durchmesser”**: Angeklickt werden weiterhin zuerst die Mitte und dann der Rand. Die
   angezeigte Länge reicht aber durch die Mitte von Rand zu Rand, und eingegeben wird der
   Durchmesser.
4. **“Zentrierte Höhe”**: Der Zylinder erstreckt sich gleich weit nach beiden Seiten der
   Grundfläche. Eingegeben wird die gesamte Höhe.
5. **“Von einer Ecke aus”**: Die Mitte wird von der Ecke aus gemessen, die dem Mauszeiger am
   nächsten liegt. Eingegeben werden ihre Abstände zu dieser Ecke.
6. **“Zeichnen in”**: Der Zylinder wird im Modul des Teils erstellt, das beim ersten Klick unter dem
   Mauszeiger liegt.
7. **“Pipette”**: Der Zylinder übernimmt das Material des Teils, das beim ersten Klick unter dem
   Mauszeiger liegt.
8. **“Teile benennen”**: Fragt nach dem Namen des Zylinders, sobald er fertig ist.

<!-- src: 062f80e1f1eb -->
“Versatz”, “Zentrierte Höhe”, “Zeichnen in”, “Pipette” und “Teile benennen” gelten gemeinsam für
alle Formen, die diese Optionen haben (siehe [Quader](cuboid.md)). In einem geöffneten Teil
entfallen die letzten drei.

<!-- src: 033ee144f2c9 -->
## Tasten

<!-- src: ee1f0a7847f6 -->
Die Kopiertaste ist auf dem Mac Option, sonst Strg. Die andere Taste ist auf dem Mac Cmd, sonst Alt.

<!-- src: 29a4f46cbef5 -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Mitte | → ← ↑ | Senkrecht zur roten, grünen oder blauen Achse zeichnen (↑: flach liegend) |
| Mitte | ↓ | In der Ebene der Fläche unter dem Mauszeiger zeichnen |
| Mitte | Option gedrückt halten | Die Mitte der Grundfläche in die Mitte der Fläche unter dem Mauszeiger setzen |
| Mitte | Option gedrückt halten, dann Umschalt | Die Kreisscheibe der Fläche unter dem Mauszeiger als Grundfläche verwenden |
| Mitte | Cmd | “Von einer Ecke aus” umschalten |
| Rand | Doppelklick | Die letzte Höhe übernehmen: Der Zylinder ist fertig |
| Höhe | Umschalt gedrückt halten | Die letzte Höhe übernehmen |
| Höhe | Option gedrückt halten | Bis zur ersten Fläche ziehen, auf die der Zylinder trifft |
| Höhe | Option kurz drücken | “Zentrierte Höhe” umschalten |
| Alle | Tab | Zwischen “Radius” und “Durchmesser” wechseln |
| Alle | Esc | Einen Schritt zurückgehen |
| Alle | Eingabe | Eingegebenen Wert übernehmen |

<!-- src: 5a5cd5888777 -->
Der Radius rastet an der roten, grünen und blauen Achse durch die Mitte ein. Er erscheint dann
gestrichelt in der Farbe der Achse. Die Höhe rastet auf der Höhe des Punkts oder der parallelen
Fläche unter dem Mauszeiger ein.

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: 721a00a31e24 -->
- Die Grundfläche liegt auf der Fläche, auf die Sie die Mitte setzen, oder auf dem Boden. Sie bleibt
  in dieser Ebene, während Sie den Radius angeben.
- “Leerer Zylinder: Ein Maß ist null”: Der Radius oder die Höhe ist null. Es wird nichts erstellt.
- “Radius ist null”: Der angegebene Radius ist null.
- “Der Versatz lässt nichts von der Form übrig”: Der “Versatz” ist negativ und größer als der
  Radius.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: a8cde40097f8 -->
- [Quader](cuboid.md) und [Prisma](prism.md): andere Formen mit denselben gemeinsamen Optionen.
- [Regelmäßiges Prisma](regular-prism.md): wird genauso gezeichnet, für ein Teil mit sechs, acht
  oder beliebig vielen Seiten.
- [Drehkörper](turn.md): für ein konisches oder profiliertes statt eines geraden Beins.
- [Werte eingeben](values.md): Einheiten, Rechnungen und mehrere Werte auf einmal.
