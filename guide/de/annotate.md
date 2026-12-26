<!-- src: c2a450b9860b -->
# Ein Blatt bemaßen und beschriften

<!-- src: 92b21d6e4d14 -->
Auf einem Blatt geben Maße die Größen des Modells an, wie es in den Ansichten erscheint. Formen und
Texte kommen auf dem Papier hinzu. Alle diese Elemente lassen sich wie Ansichten auswählen,
verschieben und löschen.

<!-- src: e27a0ba4e310 -->
## Maße

<!-- src: 158d99149f77 -->
Die Gruppe “Bemaßen” enthält fünf Werkzeuge. Bei allen beendet die Leertaste das Werkzeug, und mit
Esc lässt sich ein Schritt zurückgehen.

<!-- src: 104d58ca9ed5 -->
- “Maß”: Zwei Eckpunkte einer Ansicht anklicken, dann die Stelle, an der das Maß stehen soll. Eine
  gestrichelte Linie verbindet dabei den ersten Eckpunkt mit dem Mauszeiger. Je nach Position des
  Mauszeigers wird das Maß waagerecht, senkrecht oder ausgerichtet. Ist kein Eckpunkt in der Nähe,
  erfasst das Werkzeug eine gerade Kante. Zwischen einem Eckpunkt und einer Kante oder zwischen zwei
  parallelen Kanten misst es den senkrechten Abstand. Falls nötig, wird die Kante durch eine Linie
  verlängert. Die Kontur eines von der Seite gesehenen Zylinders oder Kegels lässt sich wie eine
  gerade Kante anklicken.

<!-- src: 4e2894af2ee0 -->
  ![Ein Maß zwischen zwei Ecken der Vorderansicht](../images/de/annotate-01-linear.png)

<!-- src: 0222415ecc9f -->
  Das Werkzeug erfasst auch Mittelpunkte und markiert sie mit einer rosa Scheibe. Möglich sind der
  Mittelpunkt eines Kreises oder Bogens und der eines regelmäßigen Vielecks (Dreieck, Fünfeck,
  Sechseck…, aber nicht Quadrat). Zwischen zwei Mittelpunkten gibt das Maß den Achsabstand an,
  zwischen dem Mittelpunkt eines regelmäßigen Prismas und einer seiner Ecken den Radius des Prismas.

<!-- src: fa4ec6e6d0fa -->
  ![Der Achsabstand zwischen Loch und Pfosten und der Radius des Pfostens](../images/de/annotate-13-centres.png)

<!-- src: e4f34fa1d625 -->
- “Radius” und “Durchmesser”: Eine kreisförmige Kante anklicken, dann die Stelle für das Maß. Ist
  der Kreis von vorn zu sehen, beginnt das Maß in seinem Mittelpunkt. Ist er schräg zu sehen, also
  als Ellipse, steht das Maß am Ende einer Hinweislinie, die zum Kreis führt. Beide Werkzeuge
  bemaßen in jeder Ansicht auch eine Abrundung, die von der Seite zu sehen ist. Dazu eine ihrer
  geraden Kanten anklicken, dann die Stelle für das Maß am Ende einer Hinweislinie.

<!-- src: 6dd18492630d -->
  “Durchmesser” bemaßt auch einen von der Seite gesehenen Zylinder, zum Beispiel einen Stab oder
  einen Stiel. Eine Ansicht der Stirnseite ist dafür nicht nötig. Eine der beiden Konturlinien
  anklicken, dann die Stelle für das Maß. Das Maß reicht von einer Konturlinie zur anderen und
  lautet zum Beispiel “Ø 24”.

<!-- src: 3c23651c8914 -->
  ![Ein Stab von der Seite mit seinem Durchmesser und seinem Abstand zum Block](../images/de/annotate-12-outline.png)
- “Winkel”: Zwei gerade Kanten anklicken, dann die Stelle für den Bogen.
- “Fase”: In einer beliebigen Ansicht eine Kante der Fase anklicken, dann die Stelle für das Maß am
  Ende einer Hinweislinie. Das Maß gibt Abstand und Winkel der Fase an, zum Beispiel “10 × 45°”. Hat
  die Fase zwei Abstände, die keinen glatten Winkel ergeben, werden beide Abstände angegeben, zum
  Beispiel “7 × 4”.

<!-- src: 2cdff3c2f2a3 -->
  ![Die Maße einer Abrundung und einer Fase in der Vorderansicht und der Draufsicht](../images/de/annotate-08-blends.png)

<!-- src: fab771f5b66a -->
Bemaßen lässt sich nur, was in der Ansicht zu sehen ist. Im Stil “Sichtbare und verdeckte Kanten”
gehören dazu auch die verdeckten Kanten, die gestrichelt gezeichnet sind. In den Stilen “Sichtbare
Kanten”, “Gerendert” und “Hybrid” sind es nur die sichtbaren Eckpunkte, Kanten und Konturen sowie
der Mittelpunkt eines Kreises oder Vielecks, von dem mindestens eine Kante zu sehen ist. Eine
teilweise verdeckte Kante an ihrem sichtbaren Abschnitt anklicken.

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

<!-- src: 51911dd58e27 -->
Die Höhe des Maßtextes gilt für die ganze Zeichnung. Um sie zu ändern, im Navigator den Namen des
Dokuments anklicken und in den Elementinfos “Maßtext” einstellen. Für ein einzelnes Maß lässt sich
in dessen Elementinfos unter “Größe” eine andere Höhe festlegen. Die Größe der Pfeile passt sich an.

<!-- src: 185d61e40e20 -->
Ist ein Maß zu kurz für seine Pfeile, stehen die Pfeile außen und zeigen nach innen. Passt der Text
nicht zwischen die Pfeile, steht er dahinter auf der verlängerten Maßlinie.

<!-- src: 5534d778dd8b -->
![Ein 10-mm-Maß an der Fase, mit den Pfeilen außen und dem Text dahinter](../images/de/annotate-10-short.png)

<!-- src: afa89af742f5 -->
In den Elementinfos eines linearen Maßes legt “Text” fest, wo der Text in Leserichtung steht:
“Davor”, “In der Mitte” oder “Danach”, also links oder rechts, unten oder oben an der Maßlinie.
“Pfeile” legt fest, ob die Pfeile “Innen” oder “Außen” stehen. Bei “Automatisch” entscheidet wieder
Skraft.

<!-- src: 8b8f472721c9 -->
![Dasselbe Maß, jetzt mit dem Text vor der Maßlinie](../images/de/annotate-11-place.png)

<!-- src: 82402c284335 -->
Ein ausgewähltes Maß hat einen Griff. Bei einem linearen Maß liegt er in der Mitte der Maßlinie.
Durch Ziehen rückt die Linie näher an das gemessene Element heran oder weiter davon weg. Bei einem
Radius- oder Durchmessermaß liegt der Griff auf dem Text, bei einem Winkelmaß in der Mitte des
Bogens. Durch Ziehen lässt sich der Text oder der Bogen verschieben. Beim Platzieren und beim Ziehen
rastet die Maßlinie an der Linie eines benachbarten parallelen Maßes ein, sodass beide in einer
Flucht liegen. Andernfalls rastet sie am Raster des Blatts ein.

<!-- src: 0f785763846c -->
## Formen und Texte

<!-- src: 26b1efecf0d7 -->
Mit der Gruppe “Zeichnen” lässt sich auf dem Papier zeichnen: “Rechteck” (zwei Ecken), “Kreis”
(Mittelpunkt, dann ein Punkt auf dem Kreis) und “Linie” (zwei Endpunkte). Die Punkte nacheinander
anklicken oder die Form in einem Zug ziehen. Die Abmessungen lassen sich auch in das Feld “Maße”
eingeben. “Text” platziert mit einem Klick einen Text, dessen Inhalt und Größe in den Elementinfos
eingegeben werden.

<!-- src: ad0e7679b0b5 -->
Der Mauszeiger rastet an den Ecken, Mittelpunkten, Endpunkten und Mitten der Elemente und an den
Eckpunkten der Ansichten ein, ebenso am Blatt selbst: an seinen Ecken, den Mitten seiner Seiten,
seinem Mittelpunkt und an denselben Punkten seines Rahmens. Ist keiner dieser Punkte nah genug,
richtet sich der Mauszeiger an ihnen aus, und eine rot oder grün gestrichelte Linie erscheint. So
lässt sich zum Beispiel ein Titel auf dem Blatt zentrieren. Andernfalls folgt der Mauszeiger dem
Raster des Blatts.

<!-- src: 8bb384068e78 -->
Ist nur ein Element ausgewählt, hat es Griffe in Form kleiner weißer Quadrate. Ein Rechteck hat sie
an den Ecken und den Seitenmitten; beim Ziehen an einer Ecke bleiben die Proportionen bei gedrückter
Umschalttaste erhalten. Eine Linie hat einen Griff an jedem Ende. Ein Kreis hat vier Griffe, die
seinen Radius ändern, ein Text einen Griff am oberen Rand, der seine Höhe ändert.

<!-- src: cb0217d037cc -->
Ein Text kann Felder enthalten, die beim Zeichnen des Blatts ausgefüllt werden. In den Elementinfos
des Textes fügt “Feld einfügen” den Namen des Dokuments, das Datum, den Namen oder die Nummer des
Blatts, die Anzahl der Blätter oder den Maßstab ein. Mit “Neues Feld” lässt sich auch ein eigenes
Feld anlegen, zum Beispiel für den Kunden. Sein Wert wird unter “Werte” eingegeben, und zwar in den
Elementinfos des Dokuments, einer Präsentation, eines Blatts oder einer Instanz einer Komposition.
Gibt es mehrere Werte, gilt der Wert der Ebene, die dem Text am nächsten ist.

<!-- src: 59dfeeaf8672 -->
![Ein Text und seine Einstellungen in den Elementinfos](../images/de/annotate-02-text.png)

<!-- src: f61273868292 -->
![Das bemaßte Blatt mit dem Entwurf eines Schriftfelds](../images/de/annotate-03-sheet.png)

<!-- src: 680f5828dd1d -->
## Kompositionen

<!-- src: 973af71759c5 -->
Eine Komposition fasst Elemente zusammen, damit sie sich an anderer Stelle wiederverwenden lassen,
zum Beispiel ein Schriftfeld auf jedem Blatt. Die Elemente auswählen, etwa mit einem von links nach
rechts gezogenen Rechteck, und “Gruppieren” wählen (Gruppe “Anordnen”, Tastenkürzel G). Die
Komposition erscheint in der “Bibliothek” und lässt sich von dort auf ein anderes Blatt ziehen. “Auf
dem Blatt platzieren” im Menü der Komposition setzt sie an dieselbe Stelle wie ihre erste Instanz,
ein Schriftfeld also in seine Ecke. Im “Navigator” setzt “Eine Kopie platzieren” im Menü einer
Instanz eine weitere Instanz daneben.

<!-- src: bbaa860ad6d6 -->
In den Elementinfos einer Instanz bindet “Verankerung” die Instanz an eine Ecke des Papiers (“Unten
rechts”…). Sie folgt dieser Ecke, wenn sich das Format ändert, sodass sich dasselbe Schriftfeld für
A3 und A4 eignet. “Frei” löst die Bindung. “X” und “Y” legen die Position der entsprechenden Ecke
des Begrenzungsrahmens fest, gemessen von dieser Ecke des Papiers. Bei einem Schriftfeld, das unten
rechts verankert ist und 10 mm Abstand zum Rand hat, ist X also -10 und Y 10. Bei einer freien
Instanz gelten die Werte für ihre linke untere Ecke, gemessen von der linken unteren Ecke des
Blatts. “Drehung” dreht die Instanz um die Mitte ihres Begrenzungsrahmens.

<!-- src: fb61ea5e7608 -->
![Die Komposition in der Bibliothek](../images/de/annotate-04-composition.png)

<!-- src: bed259d59ee2 -->
Ein Doppelklick auf eine Komposition öffnet sie, ebenso “Komposition bearbeiten” in der
[“Befehlspalette”](palette.md) oder im Menü der Instanz im “Navigator”. Der Rest des Blatts wird
blass dargestellt. Jede Änderung an der Komposition wirkt sich überall aus, wo sie platziert ist.
Ein Klick daneben oder Esc schließt die Komposition wieder. Ist noch etwas ausgewählt, hebt das
erste Esc nur die Auswahl auf.

<!-- src: be6794467943 -->
![Eine geöffnete Komposition](../images/de/annotate-05-edit.png)

<!-- src: 96df055ef974 -->
“Eindeutig machen” erstellt für eine Instanz eine eigene Kopie der Komposition, die sich unabhängig
von den anderen bearbeiten lässt. “Gruppierung aufheben” löst die Instanz wieder in einzelne
Elemente auf dem Blatt auf.

<!-- src: 440111251a7e -->
## Blattvorlagen

<!-- src: 8ba75b97134f -->
“Als Vorlage speichern” speichert die angezeigte Präsentation als Ausgangspunkt für weitere
Präsentationen, mit ihren Blättern und deren Kompositionen, aber ohne die Ansichten. Der Befehl
befindet sich im Menü “Datei” und im “Navigator” im Menü der Präsentation. Das “+” einer
Präsentation im Navigator bietet “Leeres Blatt” oder ein Blatt aus einer Vorlage an. Hat eine
Vorlage mehrere Blätter, werden sie einzeln angeboten. Skraft enthält bereits eine Vorlage, “A4 mit
Schriftfeld”. Um mit einer kompletten Vorlage zu beginnen, das “+” in der Dokumentzeile ganz oben im
“Navigator” anklicken.

<!-- src: 41a5214d9bc2 -->
![Auswahl zwischen einem leeren Blatt und einem Blatt aus einer Vorlage](../images/de/annotate-06-templates.png)
