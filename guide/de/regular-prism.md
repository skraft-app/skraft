<!-- src: 95d07e3da74f -->
# Regelmäßiges Prisma

<!-- src: d109666f1a0b -->
Mit “Regelmäßiges Prisma” zeichnen Sie ein Teil, dessen Grundfläche ein regelmäßiges Vieleck ist,
zum Beispiel ein sechseckiges Bein, einen achteckigen Pfosten oder einen dreieckigen Klotz. Zuerst
wird die Mitte der Grundfläche gesetzt, dann eine Ecke oder die Mitte einer Seite angeklickt und
zuletzt die Höhe angegeben. Die Anzahl der Seiten ist eine Option und beträgt anfangs 6.

<!-- src: a8d0fdb6deea -->
Der Befehl befindet sich auf der Registerkarte “Bauen” in der Gruppe “Zeichnen”, zwischen “Zylinder”
und “Prisma”. Ein Tastenkürzel ist standardmäßig nicht belegt.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: f5ed5af227e1 -->
1. “Regelmäßiges Prisma” wählen.

<!-- src: 9be2a47afce0 -->
   ![“Regelmäßiges Prisma” in der Gruppe “Zeichnen” des Menübands](../images/de/regular-prism-01-tool.png)

<!-- src: 80992f55102b -->
2. Die Mitte der Grundfläche auf dem Boden oder auf einer Fläche anklicken.
3. Mit einem Klick eine Ecke setzen. Bis dahin dreht sich das Vieleck mit der Maus. Alternativ den
   Radius von der Mitte zur Ecke eingeben. Radius und Höhe lassen sich auch zusammen eingeben, durch
   ein Semikolon getrennt. Für ein sechseckiges Couchtischbein, das von Ecke zu Ecke 60 mm misst und
   450 mm hoch ist, `30;450` eingeben und mit der Eingabetaste bestätigen.
4. Wurde die Höhe noch nicht eingegeben, die Maus nach oben bewegen und klicken oder den Wert
   eingeben.

<!-- src: ca9d4c8a53d8 -->
   ![Ein regelmäßiges Prisma zeichnen: Die Mitte anklicken, das Sechseck folgt der Maus, dann 30;450 eingeben](../images/de/regular-prism-03-gesture.png)

<!-- src: d55a456910a7 -->
   ![Ein sechseckiges Bein, 450 mm hoch](../images/de/regular-prism-04-leg.png)

<!-- src: f80d5e36c818 -->
Das regelmäßige Prisma ist ein Teil wie jedes andere. Seine Höhe ist die Länge des Teils, seine
Grundfläche bestimmt Breite und Dicke. Die Kontur lässt sich auch später noch ändern, wenn Sie das
Teil öffnen (siehe [Ein Profil bearbeiten](profile.md)). Wird dabei eine Ecke verschoben, ist das
Vieleck nicht mehr regelmäßig. Wird das Prisma in einem geöffneten Teil gezeichnet, entsteht ein
Volumenkörper dieses Teils, der Material hinzufügt oder entfernt (siehe [Das
Modellierprinzip](modelling.md)).

<!-- src: c6a60ed109f8 -->
### Über die Schlüsselweite messen

<!-- src: 9fca3f9c7292 -->
Bei einem sechseckigen Bein oder einer Sechskantmutter wird oft die "Schlüsselweite" gemessen, also
der Abstand von einer Seite zur gegenüberliegenden. Steht “Punkt” auf “Seitenmitte”, ist der
angeklickte Punkt die Mitte einer Seite. Steht “Messung” auf “Durchmesser”, reicht die eingegebene
Länge von einer Seite zur gegenüberliegenden. Für einen achteckigen Pfosten mit 80 mm
Schlüsselweite, dessen Kanten mit einer “Abrundung” von 4 mm versehen sind, `8s` und `4r` eingeben,
die Mitte anklicken und `80;300` eingeben.

<!-- src: 60496cbdbc20 -->
![Das sechseckige Bein und daneben ein achteckiger Pfosten mit 80 mm Schlüsselweite und abgerundeten Kanten](../images/de/regular-prism-05-flats.png)

<!-- src: 1fffb07d8e1e -->
### Über die Seitenlänge messen

<!-- src: 671d55f98910 -->
Steht “Messung” auf “Seite”, gilt die eingegebene Länge für eine Seite, und das Vieleck wird passend
dazu aufgebaut. Beim Zeichnen erscheint die gemessene Seite fett und mit ihrer Länge. “Punkt”
beeinflusst dann nur noch die Drehung des Vielecks: Dem Mauszeiger folgt entweder eine Ecke oder die
Mitte einer Seite. Für eine siebenseitige Tischplatte mit 200 mm Seitenlänge und 18 mm Dicke `7s`
eingeben, die Mitte anklicken und `200;18` eingeben.

<!-- src: f6ff6dcd04ec -->
![Die siebenseitige Tischplatte beim Zeichnen: Die gemessene Seite erscheint fett und mit ihrer Länge](../images/de/regular-prism-06-side.png)

<!-- src: 5ce2b29b3604 -->
### Von einer Seite aus zeichnen

<!-- src: 3dd603cf209d -->
Steht “Grundfläche” auf “Seite”, legen die ersten beiden Klicks die Enden einer Seite fest. Ein
dritter Klick bestimmt, auf welcher Seite dieser Strecke das Vieleck entsteht. Um ein Vieleck an die
Kante eines Teils anzusetzen, klicken Sie die beiden Eckpunkte dieser Kante an. Nach dem ersten
Klick folgt der Mauszeiger der roten, grünen und blauen Achse durch diesen Punkt, wie bei der ersten
Seite von “Prisma”. Die Pfeiltasten fixieren die Richtung. Sie können auch die Länge der Seite
eingeben, `200`, oder Länge und Höhe zusammen, `200;18`. Das Vieleck entsteht dann auf der Seite,
auf der es die Fläche überdeckt, sonst links von der Strecke. “Messung” und “Punkt” haben hier keine
Wirkung und sind in der Leiste ausgegraut. Das folgende Bild zeigt eine siebenseitige Tischplatte an
der Vorderkante eines Bretts.

<!-- src: 3058f349e481 -->
![Von einer Seite aus zeichnen: Die beiden Enden der Seite auf der Brettkante anklicken, das Vieleck folgt der Maus, dann die Höhe angeben](../images/de/regular-prism-07-from-side.png)

<!-- src: ef38fe442538 -->
In der Zeichnung lässt sich die Mitte eines regelmäßigen Prismas wie ein Eckpunkt bemaßen. Setzen
Sie ein “Maß” von der Mitte zu einer Ecke, gibt es den Radius an (siehe [Ein Blatt bemaßen und
beschriften](annotate.md#maße)).

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: 8c88326791f5 -->
Die Werte lassen sich direkt eintippen, ohne vorher in ein Feld zu klicken. Sie erscheinen im Feld
“Maße” und werden mit der Eingabetaste bestätigt (siehe [Werte eingeben](values.md)).

<!-- src: 284ae0dbc0e8 -->
- **Die Grundfläche**: `30`. Was dieser Wert misst, hängt von “Messung” und “Punkt” ab. Das Feld
  “Maße” zeigt es an: “Radius”, “Durchmesser”, “Zur Seite”, “Schlüsselweite” oder “Seite”.
- **Grundfläche und Höhe zusammen**: `30;450`. Das Prisma ist sofort fertig.
- **Die Höhe** (“Höhe”): `450`.
- **Die Anzahl der Seiten**, jederzeit: `8s`, von 3 bis 999.
- **Die Abrundung**, jederzeit: `4r`.
- **Der Versatz**, jederzeit: `3x`.
- **Von einer Ecke aus**: die Abstände der Mitte zur Ecke, `20` entlang einer Kante oder `20;30` auf
  einer Fläche.
- **Direkt nach dem Zeichnen**: Wenn Sie neue Werte eingeben, wird das Prisma an derselben Stelle
  neu erstellt. `400` ändert die Höhe, `35;400` die Grundfläche und die Höhe. Das Prisma behält den
  gerade vergebenen Namen. Rückgängig zu machen ist weiterhin nur ein einziger Schritt.

<!-- src: a6b0c2d92780 -->
## Optionen

<!-- src: 7c07cccaa7d3 -->
Die Optionen befinden sich in der Karte des Werkzeugs unter dem Menüband. Außer “Von einer Ecke aus”
bleiben alle Einstellungen für die nächste Verwendung gespeichert.

<!-- src: 4dbcdcb706a9 -->
![Die Optionen von “Regelmäßiges Prisma”, nummeriert wie in der folgenden Liste](../images/de/regular-prism-02-options.png)

<!-- src: bcbadac8a1e0 -->
1. **“Seiten”**: Die Anzahl der Seiten des Vielecks, von 3 bis 999.
2. **“Versatz”**: Versetzt die Seiten um diese Länge nach außen oder bei einem negativen Wert nach
   innen. Das gezeichnete Vieleck erscheint gestrichelt, das tatsächliche mit durchgezogenen Linien.
3. **“Abrundung”**: Rundet alle Ecken mit dem angegebenen Radius ab.
4. **“Messung”: “Radius”**: Die Grundfläche wird von der Mitte zum angeklickten Punkt gemessen.
5. **“Messung”: “Durchmesser”**: Gemessen wird die doppelte Länge, durch die Mitte hindurch: von
   Ecke zu Ecke oder von Seite zu Seite.
6. **“Messung”: “Seite”**: Gemessen wird die Länge einer Seite.
7. **“Punkt”: “Ecke”**: Der angeklickte Punkt ist eine Ecke.
8. **“Punkt”: “Seitenmitte”**: Der angeklickte Punkt ist die Mitte einer Seite.
9. **“Grundfläche”: “Mitte”**: Der erste Klick setzt die Mitte der Grundfläche.
10. **“Grundfläche”: “Seite”**: Die ersten beiden Klicks setzen die Enden einer Seite. Danach wählen
    Sie, auf welcher Seite der Strecke das Vieleck entsteht. “Messung” und “Punkt” sind dann
    ausgegraut.
11. **“Zentrierte Höhe”**: Das Prisma erstreckt sich gleich weit nach beiden Seiten der Grundfläche.
    Eingegeben wird die gesamte Höhe.
12. **“Von einer Ecke aus”**: Die Mitte (oder das erste Ende der Seite) wird von der Ecke aus
    gemessen, die dem Mauszeiger am nächsten liegt. Eingegeben werden die Abstände zu dieser Ecke.
13. **“Zeichnen in”**: Das Prisma wird im Modul des Teils erstellt, das beim ersten Klick unter dem
    Mauszeiger liegt.
14. **“Pipette”**: Das Prisma übernimmt das Material des Teils, das beim ersten Klick unter dem
    Mauszeiger liegt.
15. **“Teile benennen”**: Fragt nach dem Namen des Prismas, sobald es fertig ist.

<!-- src: 6a1dc053a67f -->
“Versatz”, “Zentrierte Höhe”, “Zeichnen in”, “Pipette” und “Teile benennen” gelten gemeinsam für
alle Formen, die diese Optionen haben (siehe [Zylinder](cylinder.md)). In einem geöffneten Teil
entfallen die letzten drei.

<!-- src: 033ee144f2c9 -->
## Tasten

<!-- src: ee1f0a7847f6 -->
Die Kopiertaste ist auf dem Mac Option, sonst Strg. Die andere Taste ist auf dem Mac Cmd, sonst Alt.

<!-- src: 0e5e73a952f2 -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Mitte | → ← ↑ | Senkrecht zur roten, grünen oder blauen Achse zeichnen (↑: flach liegend) |
| Mitte | ↓ | In der Ebene der Fläche unter dem Mauszeiger zeichnen |
| Mitte | Option gedrückt halten | Die Mitte der Grundfläche in die Mitte der Fläche unter dem Mauszeiger setzen |
| Mitte | Option gedrückt halten, dann Umschalt | Die Grundfläche aus der Kreisscheibe der Fläche unter dem Mauszeiger ableiten: Deren Rand verläuft durch die Ecken oder durch die Seitenmitten |
| Mitte | Cmd | “Von einer Ecke aus” umschalten |
| Zweites Ende der Seite | → ← ↑ | Die Seite auf die rote, grüne oder blaue Achse fixieren (↓: wieder freigeben) |
| Ecke oder Seitenmitte | Doppelklick | Die letzte Höhe übernehmen: Das Prisma ist fertig |
| Höhe | Umschalt gedrückt halten | Die letzte Höhe übernehmen |
| Höhe | Option gedrückt halten | Bis zur ersten Fläche ziehen, auf die das Prisma trifft |
| Höhe | Option kurz drücken | “Zentrierte Höhe” umschalten |
| Alle | Tab | Zur nächsten “Messung” wechseln: “Radius”, “Durchmesser”, “Seite”. Steht “Grundfläche” auf “Seite”, zurück zu “Mitte” wechseln |
| Alle | Esc | Einen Schritt zurückgehen |
| Alle | Eingabe | Eingegebenen Wert übernehmen |

<!-- src: 24a2182ef465 -->
Die Ecke oder Seitenmitte, die Sie setzen, rastet an der roten, grünen und blauen Achse durch die
Mitte ein und liegt dann auf dieser Achse. Die Linie von der Mitte aus erscheint dabei gestrichelt
in der Farbe der Achse. Die Höhe rastet auf der Höhe des Punkts oder der parallelen Fläche unter dem
Mauszeiger ein.

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: 22d1547292e1 -->
- Die Achsen des Teils richten sich nach den Achsen, an denen es gezeichnet wurde. Liegt zum
  Beispiel eine Ecke eines Sechsecks auf der roten Achse, wird die Breite entlang dieser Achse von
  Ecke zu Ecke gemessen.
- “Leeres Prisma: Ein Maß ist null”: Die Grundfläche oder die Höhe ist null. Es wird nichts
  erstellt.
- “Radius ist null”: Die für die Grundfläche eingegebene Länge ist null.
- “Der Versatz lässt nichts von der Form übrig”: Der “Versatz” ist negativ und verschiebt die Seiten
  bis zur Mitte.
- “Abrundung zu groß: weniger als der Abstand von der Mitte zur Seite”: Bei einer so großen
  Abrundung bliebe von den Seiten nichts übrig. Das Werkzeug bleibt bei diesem Schritt, sodass Sie
  die Abrundung verkleinern können.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: 91ee917b6e68 -->
- [Zylinder](cylinder.md): wird genauso gezeichnet, für ein rundes Teil.
- [Prisma](prism.md): eine beliebige Kontur Punkt für Punkt zeichnen.
- [Ein Profil bearbeiten](profile.md): Ecken und Seiten nachträglich verschieben, Ecken abrunden.
- [Werte eingeben](values.md): Einheiten, Rechnungen und mehrere Werte auf einmal.
