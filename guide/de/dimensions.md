<!-- src: e191e74227e0 -->
# Maße

<!-- src: dba0c9646716 -->
Ein Maß gibt Größen des Modells an, wie es in einer Ansicht auf dem Blatt erscheint. Diese Seite
beschreibt, was für alle Maße gilt. Jedes Werkzeug der Gruppe “Bemaßen” hat außerdem eine eigene Seite:

<!-- src: 0db5da75c671 -->
- [Maß](dim-linear.md): eine Länge zwischen zwei Punkten oder zwei Kanten.
- [Steigende Bemaßung](dim-run.md): mehrere Punkte von einem gemeinsamen Ursprung aus.
- [Radius](dim-radius.md) und [Durchmesser](dim-diameter.md): ein Kreis, ein Bogen oder eine Abrundung.
- [Stichhöhe](dim-rise.md): die Tiefe einer gebogenen Kante.
- [Winkel](dim-angle.md): der Winkel zwischen zwei Kanten.
- [Fase](dim-chamfer.md): Abstand und Winkel einer Fase.
- [Hinweistext](dim-note.md): ein Text am Ende eines Pfeils.

<!-- src: 152d8b2fc37c -->
Die Werkzeuge befinden sich im Arbeitsbereich “Zeichnung” auf der Registerkarte “Beschriften” in der
Gruppe “Bemaßen”.

<!-- src: 35120914d1d3 -->
## Was sich bemaßen lässt

<!-- src: fab771f5b66a -->
Bemaßen lässt sich nur, was in der Ansicht zu sehen ist. Im Stil “Sichtbare und verdeckte Kanten”
gehören dazu auch die verdeckten Kanten, die gestrichelt gezeichnet sind. In den Stilen “Sichtbare
Kanten”, “Gerendert” und “Hybrid” sind es nur die sichtbaren Eckpunkte, Kanten und Konturen sowie
der Mittelpunkt eines Kreises oder Vielecks, von dem mindestens eine Kante zu sehen ist. Eine
teilweise verdeckte Kante an ihrem sichtbaren Abschnitt anklicken.

<!-- src: 3007b9a7954e -->
## In einer schrägen oder perspektivischen Ansicht

<!-- src: 6ded5f6ce88b -->
Ein Maß gibt immer die wahre Größe an, unabhängig vom Maßstab der Ansicht, und wird aktualisiert,
wenn sich das Modell ändert. In einer isometrischen oder anderen schrägen Ansicht erscheinen Längen
auf dem Papier verkürzt. Dort verläuft das Maß je nach Position des Mauszeigers entlang einer Achse
des Modells (“Maß entlang einer Achse”), mit Maßhilfslinien entlang einer anderen Achse, oder es ist
ausgerichtet. Auch hier gibt es die wahre Länge an und ein Winkelmaß den wahren Winkel, zum Beispiel
90° an der Ecke eines Würfels.

<!-- src: ba01812c5a47 -->
![Maße entlang der Achsen in einer isometrischen Ansicht](../images/de/annotate-07-iso.png)

<!-- src: 2ce0d9c0acad -->
Eine perspektivische Ansicht wird genauso bemaßt, also entlang der Achsen des Modells. Die Maße
folgen dabei der Perspektive: Ihre Linien laufen auf dieselben Fluchtpunkte zu wie die Kanten,
während Texte und Pfeile ihre Größe auf dem Papier beibehalten. Die Konturen von Zylindern und
Kegeln lassen sich in einer solchen Ansicht nicht anklicken. Beim Umschalten zwischen paralleler und
perspektivischer Darstellung bleiben die Maße erhalten. Liegt ein Punkt eines Maßes hinter dem
Augpunkt der Ansicht, wird das Maß nicht mehr gezeichnet, und in seinen Elementinfos steht “nicht
sichtbar”.

<!-- src: f33b6adf1a65 -->
![Dieselbe Ansicht in der Perspektive mit ihren Maßen und dem Durchmesser des Lochs](../images/de/annotate-09-perspective.png)

<!-- src: 8baa6518fa38 -->
## Größe und Position des Textes

<!-- src: 51911dd58e27 -->
Die Höhe des Maßtextes gilt für die ganze Zeichnung. Um sie zu ändern, im Navigator den Namen des
Dokuments anklicken und in den Elementinfos “Maßtext” einstellen. Für ein einzelnes Maß lässt sich
in dessen Elementinfos unter “Größe” eine andere Höhe festlegen. Die Größe der Pfeile passt sich an.

<!-- src: 185d61e40e20 -->
Ist ein Maß zu kurz für seine Pfeile, stehen die Pfeile außen und zeigen nach innen. Passt der Text
nicht zwischen die Pfeile, steht er dahinter auf der verlängerten Maßlinie.

<!-- src: 5534d778dd8b -->
![Ein 10-mm-Maß an der Fase, mit den Pfeilen außen und dem Text dahinter](../images/de/annotate-10-short.png)

<!-- src: c04b49d64eea -->
In den Elementinfos eines linearen Maßes oder einer Stichhöhe legt “Text” fest, wo der Text in
Leserichtung steht: “Davor”, “In der Mitte” oder “Danach”, also links oder rechts, unten oder oben an
der Maßlinie. “Pfeile” legt fest, ob die Pfeile “Innen” oder “Außen” stehen. Bei “Automatisch”
entscheidet wieder Skraft.

<!-- src: 8b8f472721c9 -->
![Dasselbe Maß, jetzt mit dem Text vor der Maßlinie](../images/de/annotate-11-place.png)

<!-- src: b0b285800955 -->
## Ein Maß verschieben

<!-- src: 3fa5a26790e2 -->
Ein Maß lässt sich wie eine Ansicht auswählen, verschieben und löschen.

<!-- src: 82402c284335 -->
Ein ausgewähltes Maß hat einen Griff. Bei einem linearen Maß liegt er in der Mitte der Maßlinie.
Durch Ziehen rückt die Linie näher an das gemessene Element heran oder weiter davon weg. Bei einem
Radius- oder Durchmessermaß liegt der Griff auf dem Text, bei einem Winkelmaß in der Mitte des
Bogens. Durch Ziehen lässt sich der Text oder der Bogen verschieben. Beim Platzieren und beim Ziehen
rastet die Maßlinie an der Linie eines benachbarten parallelen Maßes ein, sodass beide in einer
Flucht liegen. Andernfalls rastet sie am Raster des Blatts ein.

<!-- src: d4bb617952a0 -->
Während Sie am Griff ziehen oder direkt nachdem Sie ihn losgelassen haben, können Sie im Feld “Maße” einen
“Abstand” eingeben. Das Maß wird in diesem Abstand platziert, in Millimetern auf dem Papier (siehe
[Werte eingeben](values.md)).

<!-- src: d4eb9f73f0af -->
## Wenn sich das Modell ändert

<!-- src: 4c74520f7d6b -->
Ein Maß passt sich an das an, was es misst. Gibt es das gemessene Element nicht mehr, wird das Maß rot und
zeigt ein “?”. In seinen Elementinfos steht dann “Verwaist”. Das Maß löschen und neu setzen.

<!-- src: e3d85391e606 -->
Wird eine Ansicht gelöscht, werden auch ihre Maße gelöscht.
