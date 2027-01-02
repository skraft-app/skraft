<!-- src: c2a450b9860b -->
# Ein Blatt bemaßen und beschriften

<!-- src: 92b21d6e4d14 -->
Auf einem Blatt geben Maße die Größen des Modells an, wie es in den Ansichten erscheint. Formen und
Texte kommen auf dem Papier hinzu. Alle diese Elemente lassen sich wie Ansichten auswählen,
verschieben und löschen.

<!-- src: e27a0ba4e310 -->
## Maße

<!-- src: a9cbc0a75ca7 -->
Die Gruppe “Bemaßen” auf der Registerkarte “Beschriften” enthält acht Werkzeuge. Bei allen beendet
die Leertaste das Werkzeug, und mit Esc lässt sich ein Schritt zurückgehen.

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

<!-- src: 16b39c3580b3 -->
  ![Ein Stab von der Seite mit seinem Durchmesser und seinem Abstand zum Block](../images/de/annotate-12-outline.png)

<!-- src: 1356f76b0f63 -->
- “Stichhöhe”: Einen Bogen anklicken, dann die Stelle für das Maß. Es gibt die Stichhöhe des Bogens
  an, also den Abstand zwischen der Mitte seiner Sehne und der Mitte des Bogens. Damit lässt sich zum
  Beispiel ein gebogenes Querstück anreißen, dessen Radius von mehreren Metern in der Werkstatt
  nicht weiterhilft. Die Sehne darf in jede Richtung verlaufen und die Ansicht schräg sein. Ein
  ganzer Kreis hat keine Stichhöhe, und ein Bogen, der nur von der Kante zu sehen ist, lässt sich
  nicht anklicken.

<!-- src: e0d17e7ccf4d -->
  ![Die Stichhöhe der gebogenen Kante eines Querstücks](../images/de/annotate-14-rise.png)
- “Winkel”: Zwei gerade Kanten anklicken, dann die Stelle für den Bogen.
- “Fase”: In einer beliebigen Ansicht eine Kante der Fase anklicken, dann die Stelle für das Maß am
  Ende einer Hinweislinie. Das Maß gibt Abstand und Winkel der Fase an, zum Beispiel “10 × 45°”. Hat
  die Fase zwei Abstände, die keinen glatten Winkel ergeben, werden beide Abstände angegeben, zum
  Beispiel “7 × 4”.

<!-- src: 9873cdb44fa9 -->
  ![Die Maße einer Abrundung und einer Fase in der Vorderansicht und der Draufsicht](../images/de/annotate-08-blends.png)
- “Steigende Bemaßung” und “Hinweistext”: siehe [unten](#steigende-bemaßung).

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

<!-- src: c04b49d64eea -->
In den Elementinfos eines linearen Maßes oder einer Stichhöhe legt “Text” fest, wo der Text in
Leserichtung steht: “Davor”, “In der Mitte” oder “Danach”, also links oder rechts, unten oder oben an
der Maßlinie. “Pfeile” legt fest, ob die Pfeile “Innen” oder “Außen” stehen. Bei “Automatisch”
entscheidet wieder Skraft.

<!-- src: 8b8f472721c9 -->
![Dasselbe Maß, jetzt mit dem Text vor der Maßlinie](../images/de/annotate-11-place.png)

<!-- src: 82402c284335 -->
Ein ausgewähltes Maß hat einen Griff. Bei einem linearen Maß liegt er in der Mitte der Maßlinie.
Durch Ziehen rückt die Linie näher an das gemessene Element heran oder weiter davon weg. Bei einem
Radius- oder Durchmessermaß liegt der Griff auf dem Text, bei einem Winkelmaß in der Mitte des
Bogens. Durch Ziehen lässt sich der Text oder der Bogen verschieben. Beim Platzieren und beim Ziehen
rastet die Maßlinie an der Linie eines benachbarten parallelen Maßes ein, sodass beide in einer
Flucht liegen. Andernfalls rastet sie am Raster des Blatts ein.

<!-- src: 3b236635ecb5 -->
### Steigende Bemaßung

<!-- src: 17230a11dcdb -->
“Steigende Bemaßung” bemaßt mehrere Punkte von einem gemeinsamen Ursprung aus auf einer einzigen
Linie. Das ist praktisch zum Anreißen und Bohren, weil sich Fehler nicht summieren.

<!-- src: 87b0302c6701 -->
1. Den Ursprung anklicken, also einen Eckpunkt oder Mittelpunkt einer Ansicht. Ein kleiner Kreis
   markiert ihn.
2. Die Punkte anklicken, die bemaßt werden sollen. Ein Klick auf einen bereits bemaßten Punkt
   entfernt ihn wieder.
3. Daneben klicken, um die Linie zu setzen. Je nach Position des Mauszeigers verläuft sie waagerecht
   oder senkrecht. Sie rastet an der Linie eines benachbarten Maßes ein.

<!-- src: 45cbffb7ba67 -->
Um eine vorhandene steigende Bemaßung zu ändern, das Werkzeug wählen und ihre Linie anklicken. Dann
lassen sich Punkte hinzufügen oder entfernen, und die Linie lässt sich neu setzen. Mit Esc bleibt
alles, wie es war.

<!-- src: 113129a17fc0 -->
![Eine steigende Bemaßung, der die rechte Kante der Platte bei 720 hinzugefügt wird](../images/de/machinings-03-run.png)

<!-- src: 41f7103855b9 -->
Liegt ein Punkt innerhalb des Teils, verbindet ihn eine dünne Linie mit seinem Wert. Zu einem
Mittelpunkt führt eine Mittellinie, zu einem Eckpunkt eine durchgezogene Linie.

<!-- src: 2718f5e351c2 -->
Die Werte haben kein Vorzeichen, außer wenn Punkte auf beiden Seiten des Ursprungs liegen. Dann sind
die Werte links oder unterhalb des Ursprungs negativ. In einer isometrischen oder perspektivischen
Ansicht lässt sich mit diesem Werkzeug nichts anklicken.

<!-- src: a7a4c22f8239 -->
### Hinweistexte

<!-- src: ef3382659361 -->
“Hinweistext” schreibt einen Text an das Ende eines Pfeils. Zuerst anklicken, worauf der Pfeil
zeigen soll (ein Eckpunkt, ein Mittelpunkt, eine Kante oder eine Kontur), dann die Stelle für den
Text.

<!-- src: f939462005ae -->
- Bei einer Bohrung, einer Nut, einem Falz oder einer Tasche gibt der Text von selbst an, worum es
  sich handelt und wie oft es im Teil vorkommt, zum Beispiel "8 × Ø5, 12 tief". Er wird
  aktualisiert, wenn sich das Modell ändert.
- In allen anderen Fällen den “Text” in den Elementinfos eingeben. Die Eingabetaste beginnt eine
  neue Zeile, ein Klick daneben bestätigt die Eingabe.

<!-- src: b6e344dac4fe -->
![Der Text eines Hinweistextes in zwei Zeilen](../images/de/machinings-04-note-text.png)

<!-- src: 80df83d0dccc -->
![Der Hinweistext auf dem Blatt](../images/de/machinings-05-note.png)

<!-- src: b74780a7eb90 -->
Wenn Sie den Text einer Bearbeitung durch einen eigenen ersetzen, wird er nicht mehr an das Modell
angepasst. Wird das Feld geleert, erscheint wieder der Text der Bearbeitung.

<!-- src: 0f785763846c -->
## Formen und Texte

<!-- src: 26b1efecf0d7 -->
Mit der Gruppe “Zeichnen” lässt sich auf dem Papier zeichnen: “Rechteck” (zwei Ecken), “Kreis”
(Mittelpunkt, dann ein Punkt auf dem Kreis) und “Linie” (zwei Endpunkte). Die Punkte nacheinander
anklicken oder die Form in einem Zug ziehen. Die Abmessungen lassen sich auch in das Feld “Maße”
eingeben. “Text” platziert mit einem Klick einen Text, dessen Inhalt und Größe in den Elementinfos
eingegeben werden.

<!-- src: e17b4450b77c -->
Der Mauszeiger rastet an den Ecken, Mittelpunkten, Endpunkten und Mitten der Elemente und an den
Eckpunkten der Ansichten ein, ebenso am Blatt selbst: an seinen Ecken, den Mitten seiner Seiten,
seinem Mittelpunkt und an denselben Punkten seiner Umrandung. Ist keiner dieser Punkte nah genug,
richtet sich der Mauszeiger an ihnen aus, und eine rot oder grün gestrichelte Linie erscheint. So
lässt sich zum Beispiel ein Titel auf dem Blatt zentrieren. Andernfalls folgt der Mauszeiger dem
Raster des Blatts.

<!-- src: 0717442bdb03 -->
Ist nur ein Element ausgewählt, hat es Griffe in Form kleiner weißer Quadrate. Ein Rechteck hat sie
an den Ecken und den Seitenmitten; beim Ziehen an einer Ecke bleiben die Proportionen bei gedrückter
Umschalttaste erhalten. Eine Linie hat einen Griff an jedem Ende. Ein Kreis hat vier Griffe, die
seinen Radius ändern, ein Text einen Griff an einer Ecke, der seine Höhe ändert. Mit der kleinen
Scheibe darüber lässt sich das Element [drehen](#ein-element-drehen).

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

<!-- src: 602e7346cb8d -->
## Ein Element positionieren

<!-- src: 5c2724e6ec99 -->
“Position” unten in den Elementinfos gibt an, wo sich das ausgewählte Element befindet. Das kann ein
Text, eine Form, eine Ansicht, eine Stückliste oder eine Komposition sein.

<!-- src: ad30d50617f5 -->
![Position und Drehung einer Komposition](../images/de/annotate-15-position.png)

<!-- src: ff4f4fe64b3b -->
Der kleine Rahmen zeigt neun Punkte des Elements: die Ecken, die Seitenmitten und den Mittelpunkt.
Einer davon bestimmt die Position. “X” und “Y” geben den Abstand zwischen diesem Punkt und demselben
Punkt des Blatts an. Bei der Ecke unten rechts zum Beispiel liegt das Element mit den Werten 10 und 10
jeweils 10 mm vom rechten und vom unteren Rand entfernt. Auf dem Blatt verbindet eine gepunktete Linie
die beiden Punkte. Beim Verschieben des Elements rastet ebenfalls dieser Punkt am Raster ein.

<!-- src: 3b34453e20a7 -->
Solange “Automatische Verankerung” aktiviert ist, wählt Skraft diesen Punkt selbst. Ändert sich das
Format des Blatts, behält das Element seinen Platz im freien Raum. Was zentriert war, bleibt also
zentriert.

<!-- src: c1bed5c82297 -->
Ein Klick auf einen der neun Punkte verankert das Element dort. Dabei verschiebt sich nichts, aber von
da an gilt:

<!-- src: 7b4b8a822b2b -->
- Ändert sich das Format des Blatts, bleibt das Element im gleichen Abstand zu diesem Punkt des Blatts.
  Ein unten rechts verankertes Schriftfeld eignet sich so für A3 und A4.
- Ändert sich die Größe des Elements, bleibt dieser Punkt an seinem Platz. Das ist nützlich für einen
  Titel, der aus einem Feld besteht und zentriert bleiben soll.

<!-- src: c36cee23df9b -->
Wenn Sie “Automatische Verankerung” wieder aktivieren, wird die Verankerung gelöst. Maßstäbe und Größen
ändern sich in keinem Fall mit dem Format.

<!-- src: e4e0b73b5952 -->
### Ein Element drehen

<!-- src: 1e3fd513c679 -->
Nur ein Element auswählen und die kleine Scheibe darüber ziehen. Das Element dreht sich um seine Mitte.
Der Winkel rastet alle 15° ein; bei gedrückter Umschalttaste sind nur diese Werte möglich. Einen genauen
Winkel im Feld “Maße” oder unter der Position bei “Drehung” eingeben.

<!-- src: 226cb28335f8 -->
Eine Ansicht dreht sich zusammen mit ihren projizierten Ansichten, ihren Maßen und ihren
Positionsnummern, die sich nicht einzeln drehen lassen. Auch Linien und Kreise lassen sich nicht drehen.
Um mehrere Elemente gemeinsam zu drehen, fassen Sie sie zu einer [Komposition](#kompositionen) zusammen.

<!-- src: 745676725349 -->
![Eine um 30° gedrehte Ansicht mit ihren Maßen und der Scheibe darüber](../images/de/annotate-16-turn.png)

<!-- src: 680f5828dd1d -->
## Kompositionen

<!-- src: 880ac4bdeab4 -->
Eine Komposition fasst Elemente zusammen, damit sie sich an anderer Stelle wiederverwenden lassen,
zum Beispiel ein Schriftfeld auf jedem Blatt. Die Elemente auswählen, etwa mit einem von links nach
rechts gezogenen Rechteck, und “Gruppieren” wählen (Registerkarte “Zusammenstellen”, Gruppe
“Anordnen”, Tastenkürzel G). Die Komposition erscheint in der “Bibliothek” und lässt sich von dort
auf ein anderes Blatt ziehen. “Auf dem Blatt platzieren” im Menü der Komposition setzt sie an
dieselbe Stelle wie ihre erste Instanz, ein Schriftfeld also in seine Ecke. Im “Navigator” setzt
“Eine Kopie platzieren” im Menü einer Instanz eine weitere Instanz daneben.

<!-- src: e633b85e2e9c -->
Eine Instanz lässt sich wie jedes andere Element [positionieren und drehen](#ein-element-positionieren).
Damit ein Schriftfeld bei einem Formatwechsel in seiner Ecke bleibt, verankern Sie es an dieser Ecke.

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

<!-- src: 12713b34c3f3 -->
“Eindeutig machen” erstellt für eine Instanz eine eigene Kopie der Komposition, die sich unabhängig
von den anderen bearbeiten lässt. “Gruppierung aufheben” löst die Instanz wieder in einzelne
Elemente auf dem Blatt auf. Sie bleiben so gedreht, wie es die Instanz war.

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
