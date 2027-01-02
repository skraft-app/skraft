<!-- src: a9cdfb704032 -->
# Winkel messen

<!-- src: c55d9cc0a237 -->
“Winkel messen” gibt den Winkel zwischen zwei Kanten, zwischen zwei Flächen, zwischen einer Kante und
einer Fläche oder zwischen drei Punkten an. Das Werkzeug zeichnet auch eine Hilfslinie in einem
bestimmten Winkel zu einer Kante. Alle Werkzeuge rasten danach an dieser gestrichelten Linie ein.

<!-- src: da8ad8d3d479 -->
Der Befehl befindet sich auf der Registerkarte “Prüfen” in der Gruppe “Messen”.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: f7b9438af776 -->
1. “Winkel messen” wählen.

<!-- src: ff20ac890927 -->
   ![“Winkel messen” in der Gruppe “Messen” des Menübands](../images/de/measure-angle-01-tool.png)

<!-- src: f2b135a69303 -->
2. Eine erste gerade Kante anklicken. Sie wird magenta.
3. Die Maus auf eine zweite Kante bewegen. Der Winkel wird bereits angezeigt. Klicken, um ihn auf dem
   Bildschirm zu behalten. Daneben steht blasser der Ergänzungswinkel: hier 45° für den Schnitt und
   135° für die andere Seite.

<!-- src: d08a13649770 -->
   ![Der Winkel zwischen zwei Kanten eines auf Gehrung geschnittenen Bretts](../images/de/measure-angle-02-edges.png)

<!-- src: b6e512851d90 -->
Die Messung bleibt sichtbar, bis Sie mit dem nächsten Klick eine neue beginnen oder Esc drücken. Dem
Modell wird nichts hinzugefügt.

<!-- src: 662fb6a8ed78 -->
Statt einer Kante lässt sich auch eine Hilfslinie oder eine Achse des Modells anklicken.

<!-- src: 0f099027a0a2 -->
### Zwischen zwei Flächen

<!-- src: 3d401f3dfabb -->
Zwei ebene Flächen anklicken. Treffen sie sich an einer geraden Kante desselben Teils, wird der Winkel
des Materials angegeben: 45° bei der Spitze im Bild, mehr als 180° in einer Innenecke.

<!-- src: 905c3307298e -->
Gehören die Flächen zu zwei Teilen, die sich berühren, erscheint der Winkel auf der sichtbaren Seite an
der Stelle, an der die Flächen zusammentreffen. Zwischen einer Tischplatte und einem darauf stehenden
Block beträgt er zum Beispiel 90°.

<!-- src: 25d479763ded -->
Der Winkel ist entlang der ganzen Linie, an der die Flächen zusammentreffen, gleich groß. Er folgt
deshalb der Maus auf der zweiten Fläche, und der Klick legt seine Stelle fest.

<!-- src: 0c68168e223b -->
![Der Winkel zwischen der Vorderseite und der Schnittfläche](../images/de/measure-angle-03-faces.png)

<!-- src: 8097db8545b7 -->
Um den Winkel zwischen einer Kante und einer Fläche zu messen, beide in beliebiger Reihenfolge anklicken.

<!-- src: f7bdf32e66d2 -->
### Zwischen drei Punkten

<!-- src: 40222f96e306 -->
Einen Eckpunkt anklicken, der zum Scheitelpunkt des Winkels wird, und danach auf jeder Seite einen Punkt.

<!-- src: 17d2c8415969 -->
### Den Winkel an einem genauen Punkt platzieren

<!-- src: 81fcdc55e554 -->
Der Winkel erscheint dort, wo sich die beiden Kanten kreuzen. Um ihn an eine andere Stelle zu setzen, die
Kante mit der Umschalttaste festhalten:

<!-- src: e62146af3049 -->
1. Die Maus auf die Kante bewegen und die Umschalttaste gedrückt halten. Die Kante bleibt ausgewählt,
   auch wenn die Maus sie verlässt.
2. Auf einen Eckpunkt, eine Mitte oder einen Kreuzungspunkt zeigen und klicken. Die Umschalttaste
   loslassen.

<!-- src: b2622b40e747 -->
   ![Die mit der Umschalttaste festgehaltene Vorderkante, die Maus auf der hinteren Ecke](../images/de/measure-angle-04-kept.png)

<!-- src: c8aee11aa83d -->
Das funktioniert beim ersten wie beim zweiten Element und mit einer Fläche ebenso wie mit einer Kante.
Der Winkel selbst ändert sich nicht, nur seine Position. Wenn Sie danach einen Winkel für eine
Hilfslinie eingeben, verläuft sie durch diesen Punkt.

<!-- src: 2cb8fa0914fe -->
### Eine Hilfslinie in einem bestimmten Winkel zeichnen

<!-- src: e5e9c5607cfe -->
1. Die Kante anklicken, von der aus der Winkel gemessen wird. Soll die Hilfslinie durch einen genauen
   Punkt verlaufen, die Kante mit der Umschalttaste festhalten und diesen Punkt anklicken.
2. Die Maus auf die Seite bewegen, auf der die Hilfslinie liegen soll.
3. Den Winkel eingeben, hier `30`, und mit der Eingabetaste bestätigen.

<!-- src: 75e151f00981 -->
   ![Eine Hilfslinie im Winkel von 30° zur Vorderkante, durch die hintere Ecke](../images/de/measure-angle-05-guide.png)

<!-- src: 79fdba748bec -->
Auch nachdem Sie zwei Kanten angeklickt haben, können Sie einen Winkel eingeben. Die Hilfslinie wird dann
in der Ebene der beiden Kanten durch ihren Kreuzungspunkt gezeichnet. Der Winkel wird von der ersten Kante
aus gemessen.

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: 8c88326791f5 -->
Die Werte lassen sich direkt eintippen, ohne vorher in ein Feld zu klicken. Sie erscheinen im Feld
“Maße” und werden mit der Eingabetaste bestätigt (siehe [Werte eingeben](values.md)).

<!-- src: fc64dd48eb37 -->
- **Hilfslinie** (“Winkel”): Zum Beispiel `30`, in Grad, von der ersten Seite aus in Richtung des
  angezeigten Winkels. Mit `-30` wird in die andere Richtung gedreht.
- **Direkt nach dem Setzen der Hilfslinie**: Wird ein anderer Winkel eingegeben, ändert sich die
  Hilfslinie entsprechend. Rückgängig zu machen ist dabei nur ein einziger Schritt.

<!-- src: a6b0c2d92780 -->
## Optionen

<!-- src: d26045e95558 -->
“Winkel messen” hat keine Optionen.

<!-- src: 033ee144f2c9 -->
## Tasten

<!-- src: 08437cda5b46 -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Kante oder Fläche auswählen | Umschalt gedrückt halten | Das Element unter der Maus festhalten und auf einen genauen Punkt zeigen |
| Punkt einer Seite | Umschalt gedrückt halten | Vorgeschlagene Richtung beibehalten |
| Punkt einer Seite | → ← ↑ | Auf der roten, grünen oder blauen Achse bleiben |
| Alle | Esc | Zurück zum Anfang |
| Zweiter Klick, Winkel angezeigt | Eingabe | Hilfslinie im eingegebenen Winkel zeichnen |

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: 479d5a07fe2c -->
- Auch zwei Kanten, die sich nicht kreuzen, bilden einen Winkel. Er erscheint auf der ersten Kante, und
  zwar dort, wo sie der zweiten am nächsten kommt. Eine dünne gepunktete Linie verbindet die beiden.
- Liegt der Scheitelpunkt außerhalb des Bildschirms oder unter einem Bedienfeld, erscheint der Winkel
  dort, wo Sie die erste Kante angeklickt haben. Eine dünne gepunktete Linie führt zum tatsächlichen
  Scheitelpunkt. Durch ihn verläuft auch die Hilfslinie, wenn Sie einen Winkel eingeben.
- “Eine gerade Kante, eine ebene Fläche oder einen Eckpunkt anklicken”: Unter der Maus gibt es nichts zu
  messen.
- “Kein Winkel auf einer gekrümmten Fläche: Auf eine ebene Fläche, eine gerade Kante oder einen Eckpunkt
  zeigen”: Die Meldung erscheint, sobald sich die Maus auf einer gekrümmten Fläche befindet. Der
  Mauszeiger wird dabei zu einem Verbotszeichen.
- “Das ist dasselbe Element: Ein anderes anklicken”: Der zweite Klick trifft die Kante oder Fläche, die
  bereits angeklickt ist.
- “Dieser Punkt ist der Scheitelpunkt des Winkels: Weiter entfernt klicken”: Eine Seite wird durch einen
  anderen Punkt als den Scheitelpunkt festgelegt.
- “Eine Fläche gibt der Hilfslinie keine Richtung: Von einer Kante oder einem Eckpunkt ausgehen”: Nach
  dem Anklicken einer Fläche wurde ein Winkel eingegeben.
- Eine Hilfslinie lässt sich wie ein Teil auswählen, verschieben und löschen. “Hilfslinien löschen”
  entfernt alle auf einmal.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: 0d86efd32f55 -->
- [Abstand messen](measure.md): Längen messen und parallele oder kreisförmige Hilfslinien zeichnen.
- [Drehen](rotate.md): ein Teil um einen bestimmten Winkel drehen.
- [Werte eingeben](values.md): Einheiten, Berechnungen, Listen.
