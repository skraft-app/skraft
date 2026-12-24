<!-- src: 95d07e3da74f -->
# Regelmäßiges Prisma

<!-- src: d109666f1a0b -->
Das Werkzeug “Regelmäßiges Prisma” zeichnet ein Teil, dessen Grundfläche ein regelmäßiges
Vieleck ist: ein sechseckiges Bein, einen achteckigen Pfosten, einen dreieckigen Klotz. Zuerst
wird die Mitte der Grundfläche gesetzt, dann eine Ecke oder die Mitte einer Seite angeklickt und
zuletzt die Höhe angegeben. Die Anzahl der Seiten ist eine Option: anfangs 6.

<!-- src: a8d0fdb6deea -->
Wo: Registerkarte “Bauen”, Gruppe “Zeichnen”, zwischen “Zylinder” und “Prisma”. Kein
Tastenkürzel.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: f5ed5af227e1 -->
1. “Regelmäßiges Prisma” wählen.

<!-- src: 9be2a47afce0 -->
   ![“Regelmäßiges Prisma” in der Gruppe “Zeichnen” des Menübands](../images/de/regular-prism-01-tool.png)

<!-- src: 80992f55102b -->
2. Die Mitte der Grundfläche anklicken, auf dem Boden oder auf einer Fläche.
3. Eine Ecke anklicken: Das Vieleck dreht sich mit der Maus. Oder den Radius eingeben, von der
   Mitte zur Ecke; zusammen mit der Höhe, durch ein Semikolon getrennt: `30;450`, dann die
   Eingabetaste, für ein sechseckiges Couchtischbein, 60 von Ecke zu Ecke und 450 hoch.
4. Andernfalls die Maus für die Höhe nach oben bewegen und klicken oder die Höhe eingeben.

<!-- src: ca9d4c8a53d8 -->
   ![Der Ablauf: die Mitte angeklickt, das Sechseck folgt der Maus, dann 30;450 eingegeben](../images/de/regular-prism-03-gesture.png)

<!-- src: d55a456910a7 -->
   ![Ein sechseckiges Bein, 450 hoch](../images/de/regular-prism-04-leg.png)

<!-- src: f80d5e36c818 -->
Das regelmäßige Prisma ist ein Teil wie jedes andere: Seine Länge ist seine Höhe, seine Breite
und seine Dicke sind die seiner Grundfläche. Seine Kontur lässt sich auch später noch ändern,
wenn das Teil geöffnet ist ([Ein Profil bearbeiten](profile.md)); wird eine Ecke verschoben, ist
es nicht mehr regelmäßig. In einem geöffneten Teil gezeichnet, wird es zu einem Körper dieses
Teils, der Material hinzufügt oder entfernt ([Das Modellierprinzip](modelling.md)).

<!-- src: c6a60ed109f8 -->
### Über die Schlüsselweite messen

<!-- src: 9fca3f9c7292 -->
Ein sechseckiges Bein oder eine Sechskantmutter wird oft von Seite zu Seite gemessen, also über
die "Schlüsselweite". Mit “Punkt” auf “Seitenmitte” ist der angeklickte Punkt die Mitte einer
Seite; mit “Messung” auf “Durchmesser” reicht die eingegebene Länge von einer Seite zur
gegenüberliegenden. Hier ein achteckiger Pfosten mit Schlüsselweite 80, dessen Kanten mit einer
“Abrundung” von 4 abgerundet sind: `8s`, `4r`, dann die Mitte und `80;300`.

<!-- src: 60496cbdbc20 -->
![Das sechseckige Bein und daneben ein achteckiger Pfosten mit Schlüsselweite 80 und abgerundeten Kanten](../images/de/regular-prism-05-flats.png)

<!-- src: 1fffb07d8e1e -->
### Über die Seite messen

<!-- src: 671d55f98910 -->
Mit “Messung” auf “Seite” ist die eingegebene Länge die einer Seite: Das Vieleck entsteht um sie
herum. Beim Zeichnen erscheint die gemessene Seite fett, mit ihrer Länge. “Punkt” dreht das
Vieleck dann nur noch: eine Ecke oder die Mitte einer Seite unter der Maus. Hier eine
siebenseitige Tischplatte mit Seitenlänge 200 und Dicke 18: `7s`, dann die Mitte und `200;18`.

<!-- src: f6ff6dcd04ec -->
![Die siebenseitige Tischplatte beim Zeichnen: die gemessene Seite fett, mit ihrer Länge](../images/de/regular-prism-06-side.png)

<!-- src: 5ce2b29b3604 -->
### Von einer Seite aus zeichnen

<!-- src: 3dd603cf209d -->
Mit “Grundfläche” auf “Seite” setzen die ersten beiden Klicks die Enden einer Seite, ein dritter
bestimmt, auf welcher Seite der Strecke das Vieleck entsteht: Werden die beiden Eckpunkte einer
Teilekante angeklickt, liegt das Vieleck an dieser Kante. Nach dem ersten Ende folgt der
Mauszeiger der roten, grünen und blauen Achse durch diesen Punkt, wie bei der ersten Seite eines
“Prisma”; die Pfeiltasten fixieren die Richtung. Auch die Länge der Seite lässt sich eingeben,
`200`, oder Länge und Höhe zusammen, `200;18`: Das Vieleck liegt dann auf der Seite, auf der es
die Fläche überdeckt, sonst links von der Strecke. “Messung” und “Punkt” werden hier nicht
gebraucht: Sie bleiben in der Leiste ausgegraut. Hier eine siebenseitige Tischplatte an der
Vorderkante eines Bretts.

<!-- src: 3058f349e481 -->
![Der Ablauf: die beiden Enden der Seite auf der Brettkante, das Vieleck folgt der Maus, dann die Höhe](../images/de/regular-prism-07-from-side.png)

<!-- src: ef38fe442538 -->
In der Zeichnung wird die Mitte eines regelmäßigen Prismas wie ein Eckpunkt bemaßt: Von der Mitte
zu einer Ecke gibt das Werkzeug “Maß” den Radius an
([Ein Blatt bemaßen und beschriften](annotate.md#die-maße)).

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: 8c88326791f5 -->
Die Werte werden in die “Maße” geschrieben, ohne irgendwo zu klicken, und die
Eingabetaste übernimmt sie ([Werte eingeben](values.md)).

<!-- src: 284ae0dbc0e8 -->
- **Die Grundfläche**: `30`. Was dieser Wert misst, hängt von “Messung” und “Punkt” ab; das Feld
  der “Maße” zeigt es an: “Radius”, “Durchmesser”, “Zur Seite”, “Schlüsselweite” oder “Seite”.
- **Grundfläche und Höhe zusammen**: `30;450`. Das Prisma ist sofort fertig.
- **Die Höhe** (“Höhe”): `450`.
- **Die Anzahl der Seiten**, jederzeit: `8s`, von 3 bis 999.
- **Die Abrundung**, jederzeit: `4r`.
- **Der Versatz**, jederzeit: `3x`.
- **Von einer Ecke aus**: die Abstände der Mitte zur Ecke, `20` entlang einer Kante, `20;30` auf
  einer Fläche.
- **Direkt nach dem Prisma**: Eine andere Höhe, `400`, erstellt es an derselben Stelle neu;
  `35;400` ändert Grundfläche und Höhe. Der gerade vergebene Name bleibt erhalten, und nur ein
  einziger Schritt ist rückgängig zu machen.

<!-- src: a6b0c2d92780 -->
## Die Optionen

<!-- src: 7c07cccaa7d3 -->
Sie stehen in der Karte des Werkzeugs, unter dem Menüband. Alle außer “Von einer Ecke aus”
bleiben von einem Mal zum nächsten erhalten.

<!-- src: 4dbcdcb706a9 -->
![Die Optionen von “Regelmäßiges Prisma”, nummeriert wie unten](../images/de/regular-prism-02-options.png)

<!-- src: bcbadac8a1e0 -->
1. **“Seiten”**: die Anzahl der Seiten des Vielecks, von 3 bis 999.
2. **“Versatz”**: rückt die Seiten um diese Länge nach außen, bei einem negativen Wert nach
   innen. Das gezeichnete Vieleck bleibt gestrichelt, das erstellte erscheint durchgezogen.
3. **“Abrundung”**: rundet alle Ecken mit diesem Radius ab.
4. **“Messung”: “Radius”**: Die Länge der Grundfläche wird von der Mitte zum angeklickten Punkt
   gemessen.
5. **“Messung”: “Durchmesser”**: das Doppelte, durch die Mitte: von Ecke zu Ecke oder von Seite
   zu Seite.
6. **“Messung”: “Seite”**: die Länge einer Seite.
7. **“Punkt”: “Ecke”**: Der angeklickte Punkt ist eine Ecke.
8. **“Punkt”: “Seitenmitte”**: Der angeklickte Punkt ist die Mitte einer Seite.
9. **“Grundfläche”: “Mitte”**: Der erste Klick setzt die Mitte der Grundfläche.
10. **“Grundfläche”: “Seite”**: Die ersten beiden Klicks setzen die Enden einer Seite, danach wird
    gewählt, auf welcher Seite das Vieleck entsteht; “Messung” und “Punkt” sind dann ausgegraut.
11. **“Zentrierte Höhe”**: Das Prisma erstreckt sich gleich weit zu beiden Seiten der
    Grundfläche; die eingegebene Höhe ist die gesamte Höhe.
12. **“Von einer Ecke aus”**: Die Mitte (oder das erste Ende der Seite) wird von der Ecke aus
    gemessen, die dem Mauszeiger am nächsten liegt: Eingegeben werden die Abstände zu dieser Ecke.
13. **“Zeichnen in”**: Das Prisma kommt in das Modul des Teils, auf das der erste Klick zielt.
14. **“Pipette”**: Das Prisma übernimmt das Material des Teils, auf das der erste Klick zielt.
15. **“Teile benennen”**: fragt nach dem Namen des Prismas, sobald es fertig ist.

<!-- src: 6a1dc053a67f -->
“Versatz”, “Zentrierte Höhe”, “Zeichnen in”, “Pipette” und “Teile benennen” gelten gemeinsam für
alle Formen, die diese Optionen haben ([Zylinder](cylinder.md)). In einem geöffneten Teil
entfallen die letzten drei.

<!-- src: 033ee144f2c9 -->
## Die Tasten

<!-- src: ee1f0a7847f6 -->
Auf dem Mac ist die Kopiertaste Option und die andere Taste Cmd, sonst Strg und Alt.

<!-- src: 0e5e73a952f2 -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Mitte | → ← ↑ | Senkrecht zur roten, grünen oder blauen Achse zeichnen (↑: flach liegend) |
| Mitte | ↓ | In der Ebene der anvisierten Fläche zeichnen |
| Mitte | Option gedrückt halten | Die Mitte in die Mitte der anvisierten Fläche setzen |
| Mitte | Option gedrückt halten, dann Umschalt | Die Kreisscheibe der anvisierten Fläche gibt die Grundfläche vor: Ihr Rand geht durch die Ecken oder durch die Seitenmitten |
| Mitte | Cmd | “Von einer Ecke aus” umschalten |
| Zweites Ende der Seite | → ← ↑ | Die Richtung der Seite auf der roten, grünen oder blauen Achse fixieren (↓: wieder freigeben) |
| Rand | Doppelklick | Die letzte Höhe übernehmen: Das Prisma ist fertig |
| Höhe | Umschalt gedrückt halten | Die letzte Höhe übernehmen |
| Höhe | Option gedrückt halten | Bis zur ersten Fläche hochziehen, auf die das Prisma trifft |
| Höhe | Option kurz drücken | “Zentrierte Höhe” umschalten |
| Alle | Tab | Zur nächsten “Messung” wechseln: “Radius”, “Durchmesser”, “Seite”; mit “Grundfläche” auf “Seite” zurück zu “Mitte” |
| Alle | Esc | Einen Schritt zurück |
| Alle | Eingabe | Den eingegebenen Wert übernehmen |

<!-- src: 24a2182ef465 -->
Der Randpunkt rastet an der roten, grünen und blauen Achse durch die Mitte ein: Er erscheint dann
gestrichelt in der Farbe der Achse, und das Vieleck hat eine Ecke oder die Mitte einer Seite auf
dieser Achse. Die Höhe rastet auf der Höhe eines anvisierten Punkts oder einer anvisierten
parallelen Fläche ein.

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: 22d1547292e1 -->
- Die Achsen des Teils folgen denen der Zeichnung: Bei einem Sechseck, das mit einer Ecke auf der
  roten Achse gezeichnet wurde, reicht die Breite von Ecke zu Ecke, entlang dieser Achse.
- “Leeres Prisma: Ein Maß ist null”: Die Grundfläche oder die Höhe ist null; es wird nichts
  erstellt.
- “Radius ist null”: Die für die Grundfläche eingegebene Länge ist null.
- “Der Versatz lässt nichts von der Form übrig”: ein negativer “Versatz”, der die Seiten bis zur
  Mitte zusammenrückt.
- “Abrundung zu groß: weniger als der Abstand von der Mitte zur Seite”: Bei einer so großen
  Abrundung bliebe keine Seite übrig; der Schritt bleibt offen, damit sie verkleinert werden kann.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: 91ee917b6e68 -->
- [Zylinder](cylinder.md): der gleiche Ablauf, für ein rundes Teil.
- [Prisma](prism.md): eine freie Kontur, Punkt für Punkt gezeichnet.
- [Ein Profil bearbeiten](profile.md): Ecken und Seiten verschieben, nachträglich abrunden.
- [Werte eingeben](values.md): Einheiten, Berechnungen, Listen.
