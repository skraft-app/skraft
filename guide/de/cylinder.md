<!-- src: 9ab296020664 -->
# Zylinder

<!-- src: a5cea01493af -->
Das Werkzeug “Zylinder” zeichnet ein rundes Teil: ein Bein, einen Dübel, einen Zapfen. Zuerst wird
die Mitte der Grundfläche gesetzt, dann werden Radius und Höhe angegeben.

<!-- src: 9eca026cba53 -->
Wo: Registerkarte “Bauen”, Gruppe “Zeichnen”. Tastenkürzel: C.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: e4f3e5480378 -->
1. “Zylinder” wählen.

<!-- src: 1d8cee028a46 -->
   ![“Zylinder” in der Gruppe “Zeichnen” des Menübands](../images/de/cylinder-01-tool.png)

<!-- src: ed4b7264e874 -->
2. Die Mitte der Grundfläche anklicken, auf dem Boden oder auf einer Fläche.
3. Für den Radius den Rand anklicken oder den Wert eingeben. Radius und Höhe lassen sich zusammen
   eingeben, durch ein Semikolon getrennt: `20;700`, dann die Eingabetaste, für ein Bein mit
   Durchmesser 40 und Höhe 700.
4. Andernfalls die Maus für die Höhe nach oben bewegen und klicken oder die Höhe eingeben.

<!-- src: 8b1ac534ad9f -->
   ![Der Ablauf: die Mitte angeklickt, die Grundfläche folgt der Maus, dann 20;700 eingegeben](../images/de/cylinder-04-gesture.png)

<!-- src: c5cdf1444020 -->
   ![Ein Bein mit Durchmesser 40 und Höhe 700](../images/de/cylinder-02-leg.png)

<!-- src: caa4162333bb -->
Wie der “Quader” ist der Zylinder ein Teil, dessen Länge das größte Maß ist: Bei einem Bein ist die
Höhe die Länge, der Durchmesser Breite und Dicke; bei einer Scheibe, die breiter als hoch ist, wie
einer Sitzfläche, ist der Durchmesser Länge und Breite, die Höhe die Dicke. In einem geöffneten
Teil gezeichnet, wird der Zylinder zu einem Körper dieses Teils, der Material hinzufügt oder
entfernt ([Das Modellierprinzip](modelling.md)).

<!-- src: 02f9dffc9918 -->
Statt zu klicken, lässt sich auch ziehen: in der Mitte drücken, ziehen, am Rand loslassen.

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: 8c88326791f5 -->
Die Werte werden in die “Maße” geschrieben, ohne irgendwo zu klicken, und die
Eingabetaste übernimmt sie ([Werte eingeben](values.md)).

<!-- src: eafc303eba64 -->
- **Die Grundfläche** (“Radius” oder “Durchmesser”, je nach “Messung”): `20`.
- **Grundfläche und Höhe zusammen**: `20;700`. Der Zylinder ist sofort fertig.
- **Die Höhe** (“Höhe”): `700`.
- **Der Versatz**, jederzeit: `3x`.
- **Von einer Ecke aus**: die Abstände der Mitte zur Ecke, `20` entlang einer Kante, `20;30` auf
  einer Fläche.
- **Direkt nach dem Zylinder**: Eine andere Höhe, `500`, erstellt ihn an derselben Stelle neu;
  `25;500` ändert Radius (oder Durchmesser) und Höhe. Der gerade vergebene Name bleibt erhalten,
  und nur ein einziger Schritt ist rückgängig zu machen.

<!-- src: a6b0c2d92780 -->
## Die Optionen

<!-- src: 7c07cccaa7d3 -->
Sie stehen in der Karte des Werkzeugs, unter dem Menüband. Alle außer “Von einer Ecke aus”
bleiben von einem Mal zum nächsten erhalten.

<!-- src: 34a27bc6f1c0 -->
![Die Optionen von “Zylinder”, nummeriert wie unten](../images/de/cylinder-03-options.png)

<!-- src: be38116f0317 -->
1. **“Versatz”**: vergrößert den Radius um diese Länge oder verkleinert ihn, wenn sie negativ ist.
   Der gezeichnete Kreis bleibt gestrichelt, der erstellte Zylinder erscheint durchgezogen.
2. **“Messung”: “Radius”**: Die Länge der Grundfläche wird von der Mitte zum Rand gemessen.
3. **“Messung”: “Durchmesser”**: Angeklickt werden weiterhin die Mitte und dann der Rand, aber die
   angezeigte Länge reicht durch die Mitte von Rand zu Rand, und der eingegebene Wert ist der
   Durchmesser.
4. **“Zentrierte Höhe”**: Der Zylinder erstreckt sich gleich weit zu beiden Seiten der
   Grundfläche; die eingegebene Höhe ist die gesamte Höhe.
5. **“Von einer Ecke aus”**: Die Mitte wird von der Ecke aus gemessen, die dem Mauszeiger am
   nächsten liegt: Eingegeben werden die Abstände zu dieser Ecke.
6. **“Zeichnen in”**: Der Zylinder kommt in das Modul des Teils, auf das der erste Klick zielt.
7. **“Pipette”**: Der Zylinder übernimmt das Material des Teils, auf das der erste Klick zielt.
8. **“Teile benennen”**: fragt nach dem Namen des Zylinders, sobald er fertig ist.

<!-- src: 062f80e1f1eb -->
“Versatz”, “Zentrierte Höhe”, “Zeichnen in”, “Pipette” und “Teile benennen” gelten gemeinsam für
alle Formen, die diese Optionen haben ([Quader](cuboid.md)). In einem geöffneten Teil entfallen
die letzten drei.

<!-- src: 033ee144f2c9 -->
## Die Tasten

<!-- src: ee1f0a7847f6 -->
Auf dem Mac ist die Kopiertaste Option und die andere Taste Cmd, sonst Strg und Alt.

<!-- src: 29a4f46cbef5 -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Mitte | → ← ↑ | Senkrecht zur roten, grünen oder blauen Achse zeichnen (↑: flach liegend) |
| Mitte | ↓ | In der Ebene der anvisierten Fläche zeichnen |
| Mitte | Option gedrückt halten | Die Mitte in die Mitte der anvisierten Fläche setzen |
| Mitte | Option gedrückt halten, dann Umschalt | Die Kreisscheibe der anvisierten Fläche wird zur Grundfläche |
| Mitte | Cmd | “Von einer Ecke aus” umschalten |
| Rand | Doppelklick | Die letzte Höhe übernehmen: Der Zylinder ist fertig |
| Höhe | Umschalt gedrückt halten | Die letzte Höhe übernehmen |
| Höhe | Option gedrückt halten | Bis zur ersten Fläche hochziehen, auf die der Zylinder trifft |
| Höhe | Option kurz drücken | “Zentrierte Höhe” umschalten |
| Alle | Tab | Zwischen “Radius” und “Durchmesser” wechseln |
| Alle | Esc | Einen Schritt zurück |
| Alle | Eingabe | Den eingegebenen Wert übernehmen |

<!-- src: 5a5cd5888777 -->
Der Radius rastet an der roten, grünen und blauen Achse durch die Mitte ein: Er erscheint dann
gestrichelt in der Farbe der Achse. Die Höhe rastet auf der Höhe eines anvisierten Punkts oder
einer anvisierten parallelen Fläche ein.

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: 721a00a31e24 -->
- Die Grundfläche liegt auf der Fläche, auf die die Mitte gesetzt wird, oder auf dem Boden; sie
  behält diese Ebene, während der Radius angegeben wird.
- “Leerer Zylinder: Ein Maß ist null”: Der Radius oder die Höhe ist null; es wird nichts erstellt.
- “Radius ist null”: Der angegebene Radius ist null.
- “Der Versatz lässt nichts von der Form übrig”: ein negativer “Versatz”, der größer als der
  Radius ist.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: a8cde40097f8 -->
- [Quader](cuboid.md), [Prisma](prism.md): die anderen Formen, mit denselben gemeinsamen
  Optionen.
- [Regelmäßiges Prisma](regular-prism.md): der gleiche Ablauf, für ein sechseckiges oder
  achteckiges Teil oder eines mit beliebig vielen Seiten.
- [Drehkörper](turn.md): für ein verjüngtes oder profiliertes statt eines geraden Beins.
- [Werte eingeben](values.md): Einheiten, Berechnungen, Listen.
