<!-- src: c2a450b9860b -->
# Ein Blatt bemaßen und beschriften

<!-- src: 92b21d6e4d14 -->
Auf einem Blatt lesen die Maße das Modell durch die Ansichten hindurch ab; Formen und Texte
kommen auf dem Papier hinzu. Alle lassen sich wie die Ansichten auswählen, verschieben und
löschen.

<!-- src: e27a0ba4e310 -->
## Die Maße

<!-- src: 158d99149f77 -->
Die Gruppe “Bemaßen” hat fünf Werkzeuge. Jedes wird mit der Leertaste beendet, Esc geht einen
Schritt zurück.

<!-- src: 104d58ca9ed5 -->
- “Maß”: zwei Eckpunkte einer Ansicht anklicken — eine gestrichelte Linie verbindet den ersten
  mit dem Mauszeiger —, dann die Stelle für das Maß: waagerecht, senkrecht oder ausgerichtet, je
  nach Mauszeiger. Fern von jedem Eckpunkt erfasst das Werkzeug eine gerade Kante: Von einem
  Eckpunkt zu einer Kante oder zwischen zwei parallelen Kanten misst es den senkrechten Abstand;
  wenn nötig, wird die Kante durch eine Linie verlängert. Die Kontur eines von der Seite gesehenen
  Zylinders oder Kegels lässt sich wie eine gerade Kante anklicken.

<!-- src: 4e2894af2ee0 -->
  ![Ein Maß zwischen zwei Ecken der Vorderansicht](../images/de/annotate-01-linear.png)

<!-- src: 0222415ecc9f -->
  Das Werkzeug erfasst auch einen Mittelpunkt, markiert durch eine rosa Scheibe: den eines Kreises
  oder Bogens und den eines regelmäßigen Vielecks (Dreieck, Fünfeck, Sechseck… aber nicht
  Quadrat). Zwischen zwei Mittelpunkten gibt es einen Achsabstand an, vom Mittelpunkt eines
  regelmäßigen Prismas zu einer seiner Ecken dessen Radius.

<!-- src: fa4ec6e6d0fa -->
  ![Ein Achsabstand vom Loch zum Pfosten und der Radius des Pfostens](../images/de/annotate-13-centres.png)

<!-- src: e4f34fa1d625 -->
- “Radius” und “Durchmesser”: eine kreisförmige Kante anklicken, dann die Stelle für das Maß. Von
  vorn gesehen geht das Maß vom Mittelpunkt aus; schräg gesehen, als Ellipse, steht es am Ende
  einer Hinweislinie zum Kreis. Beide erfassen auch eine von der Seite gesehene Abrundung, in jeder
  Ansicht: eine ihrer geraden Kanten anklicken, dann die Stelle für das Maß, am Ende einer
  Hinweislinie.

<!-- src: 6dd18492630d -->
  “Durchmesser” bemaßt auch einen von der Seite gesehenen Zylinder, etwa einen Stab oder einen
  Stiel, ohne Ansicht auf sein Ende: eine seiner beiden Konturlinien anklicken, dann die Stelle für
  das Maß. Es reicht von einer Konturlinie zur anderen und lautet “Ø 24”.

<!-- src: 3c23651c8914 -->
  ![Ein Stab von der Seite: sein Durchmesser und sein Abstand zum Block](../images/de/annotate-12-outline.png)
- “Winkel”: zwei gerade Kanten anklicken, dann die Stelle für den Bogen.
- “Fase”: eine Kante einer Fase anklicken, in jeder beliebigen Ansicht, dann die Stelle für das
  Maß, am Ende einer Hinweislinie. Es gibt Abstand und Winkel an, “10 × 45°”; bei einer Fase mit
  zwei Abständen, die keinen glatten Winkel ergeben, nennt es beide, “7 × 4”.

<!-- src: 2cdff3c2f2a3 -->
  ![Eine Abrundung und eine Fase, bemaßt in der Vorderansicht und der Draufsicht](../images/de/annotate-08-blends.png)

<!-- src: fab771f5b66a -->
Die Werkzeuge erfassen nur, was die Ansicht zeigt: In einer Ansicht “Sichtbare und verdeckte
Kanten” lassen sich auch die gestrichelt gezeichneten verdeckten Kanten bemaßen; in einer Ansicht
“Sichtbare Kanten”, “Gerendert” oder “Hybrid” nur die sichtbaren Eckpunkte, Kanten und Konturen
sowie die Mittelpunkte eines Kreises oder Vielecks, von dem eine Kante zu sehen ist. Eine
teilweise verdeckte Kante wird an ihrem sichtbaren Teil angeklickt.

<!-- src: 6ded5f6ce88b -->
Ein Maß gibt die wahre Größe an, unabhängig vom Maßstab der Ansicht, und folgt dem Modell, wenn es
sich ändert. In einer isometrischen (oder anderen schrägen) Ansicht, in der das Papier die Längen
verkürzt, liegt das Maß entlang einer Achse des Modells (“Maß entlang einer Achse”), seine
Maßhilfslinien entlang einer anderen, je nach Mauszeiger, oder es ist ausgerichtet; es gibt die
wahre Länge an und ein Winkelmaß den wahren Winkel: 90° an der Ecke eines Würfels.

<!-- src: ba01812c5a47 -->
![Maße entlang der Achsen in einer isometrischen Ansicht](../images/de/annotate-07-iso.png)

<!-- src: 2ce0d9c0acad -->
Eine perspektivische Ansicht wird genauso bemaßt, entlang der Achsen des Modells: Ihre Maße
fluchten mit dem Modell, ihre Linien laufen auf dieselben Punkte zu wie die Kanten, Texte und
Pfeile behalten ihre Größe auf dem Papier. Die Konturen von Zylindern und Kegeln lassen sich dort
nicht anklicken. Wird eine Ansicht von parallel auf perspektivisch umgestellt, behält sie ihre
Maße, und umgekehrt. Ein Maß, von dem ein Punkt hinter das Auge der Ansicht gerät, wird nicht mehr
gezeichnet: In seinen Infos steht “nicht sichtbar”.

<!-- src: f33b6adf1a65 -->
![Dieselbe Ansicht in Perspektive, ihre Maße und der Durchmesser des Lochs](../images/de/annotate-09-perspective.png)

<!-- src: 51911dd58e27 -->
Die Höhe des Maßtextes wird für die ganze Zeichnung gewählt: “Maßtext”, in den Elementinfos des
Dokuments (den Namen des Dokuments im Navigator anklicken). Ein Maß kann eine eigene Höhe haben:
“Größe”, in seinen Infos; seine Pfeile folgen.

<!-- src: 185d61e40e20 -->
Ist ein Maß zu kurz für seine Pfeile, stehen sie außen und zeigen nach innen; ein Text, der nicht
zwischen die Pfeile passt, steht hinter ihnen, auf der verlängerten Linie.

<!-- src: 5534d778dd8b -->
![Ein Maß von 10 an der Fase, Pfeile außen und Text dahinter](../images/de/annotate-10-short.png)

<!-- src: afa89af742f5 -->
In den Infos eines linearen Maßes legt “Text” fest, wo der Text im Verhältnis zur Linie steht:
“Davor”, “In der Mitte” oder “Danach”, in Leserichtung (links oder rechts, unten oder oben), und
“Pfeile”, wo die Pfeile stehen: “Innen” oder “Außen”. “Automatisch” überlässt die Wahl wieder
Skraft.

<!-- src: 8b8f472721c9 -->
![Dasselbe Maß, der Text nun davor](../images/de/annotate-11-place.png)

<!-- src: 82402c284335 -->
Ein ausgewähltes Maß hat einen Griff: In der Mitte seiner Linie gezogen, rückt er die Linie von
dem, was sie misst, weg oder näher heran; auf dem Text eines Radius- oder Durchmessermaßes und in
der Mitte des Bogens eines Winkelmaßes verschiebt er diese. Beim Setzen wie beim Ziehen rastet die
Linie auf der eines benachbarten parallelen Maßes ein, um beide auszurichten, sonst am Raster des
Blatts.

<!-- src: 0f785763846c -->
## Formen und Texte

<!-- src: 26b1efecf0d7 -->
Die Gruppe “Zeichnen” zeichnet auf das Papier: “Rechteck” (zwei Ecken), “Kreis” (der Mittelpunkt,
dann ein Punkt des Kreises), “Linie” (zwei Enden), von Klick zu Klick oder in einem Zug; die
Abmessungen lassen sich auch in die “Maße” eingeben. “Text” setzt mit einem Klick einen Text; sein
Inhalt und seine Größe werden in den Elementinfos eingegeben.

<!-- src: ad0e7679b0b5 -->
Der Mauszeiger rastet an den Ecken, Mittelpunkten, Enden und Mitten der Elemente ein, an den
Eckpunkten der Ansichten und am Blatt selbst: an seinen Ecken, den Mitten seiner Seiten, seinem
Mittelpunkt, und ebenso an seinem Rahmen. Sonst richtet er sich an ihnen aus, was eine rote oder
grüne gestrichelte Linie anzeigt, zum Beispiel an der Mitte des Blatts, um dort einen Titel zu
zentrieren; sonst folgt er dem Raster des Blatts.

<!-- src: 8bb384068e78 -->
Ein einzeln ausgewähltes Element hat Griffe, kleine weiße Quadrate: die Ecken und Seitenmitten
eines Rechtecks (mit der Umschalttaste behält eine Ecke die Proportionen bei), die Enden einer
Linie, vier Punkte eines Kreises für seinen Radius, die Oberkante eines Textes für seine Höhe.

<!-- src: cb0217d037cc -->
Ein Text kann Felder enthalten, die beim Zeichnen ausgefüllt werden: “Feld einfügen”, in seinen
Infos, fügt den Namen des Dokuments, das Datum, den Namen oder die Nummer des Blatts, die Anzahl
der Blätter, den Maßstab oder ein eigenes “Neues Feld” ein, zum Beispiel für einen Kunden. Der Wert
wird unter “Werte” eingegeben, in den Infos des Dokuments, einer Präsentation, eines Blatts oder
einer Instanz einer Komposition: Es gilt der Wert, der dem Text am nächsten ist.

<!-- src: 59dfeeaf8672 -->
![Ein Text in den Elementinfos](../images/de/annotate-02-text.png)

<!-- src: f61273868292 -->
![Das bemaßte Blatt mit dem Entwurf eines Schriftfelds](../images/de/annotate-03-sheet.png)

<!-- src: 680f5828dd1d -->
## Die Kompositionen

<!-- src: 973af71759c5 -->
Eine Komposition fasst Elemente zusammen, um sie anderswo wieder zu verwenden, wie ein Schriftfeld
auf jedem Blatt. Die Elemente auswählen, zum Beispiel mit einem von links nach rechts gezogenen
Rechteck, dann “Gruppieren” (Gruppe “Anordnen”, Tastenkürzel G): Die Komposition erscheint in der
“Bibliothek” und lässt sich von dort auf ein anderes Blatt ziehen. “Auf dem Blatt platzieren”, in
ihrem Menü, setzt sie an die Stelle ihrer ersten Instanz: ein Schriftfeld in seine Ecke. Im
“Navigator” setzt “Eine Kopie platzieren”, im Menü einer Instanz, eine weitere daneben.

<!-- src: bbaa860ad6d6 -->
In den Infos einer Instanz bindet die “Verankerung” sie an eine Ecke des Papiers (“Unten
rechts”…): Sie folgt dieser Ecke, wenn sich das Format ändert, und dasselbe Schriftfeld passt für
A3 wie für A4. “Frei” löst sie wieder. “X” und “Y” setzen die entsprechende Ecke ihres Rahmens, von
dieser Ecke des Papiers aus gemessen: Ein unten rechts verankertes Schriftfeld, 10 mm vom Rand, hat
für X den Wert -10 und für Y den Wert 10. Ist die Instanz frei, zählt ihre linke untere Ecke, von
der linken unteren Ecke des Blatts aus. Die “Drehung” dreht sie um die Mitte ihres Rahmens.

<!-- src: fb61ea5e7608 -->
![Die Komposition in der Bibliothek](../images/de/annotate-04-composition.png)

<!-- src: bed259d59ee2 -->
“Komposition bearbeiten” (in der [“Befehlspalette”](palette.md) oder im Menü der Instanz, im
“Navigator”) oder ein Doppelklick darauf öffnet sie: Der Rest des Blatts verblasst, und was sich
in ihr ändert, ändert sich überall, wo sie platziert ist. Ein Klick daneben verlässt sie, oder Esc:
Ist etwas ausgewählt, hebt das erste Esc nur die Auswahl auf.

<!-- src: be6794467943 -->
![Eine geöffnete Komposition](../images/de/annotate-05-edit.png)

<!-- src: 96df055ef974 -->
“Eindeutig machen” gibt einer Instanz ihre eigene Kopie der Komposition, die sich für sich allein
bearbeiten lässt; “Gruppierung aufheben” legt ihre Elemente zurück auf das Blatt.

<!-- src: 440111251a7e -->
## Die Blattvorlagen

<!-- src: 8ba75b97134f -->
“Als Vorlage speichern” (Menü “Datei” oder Menü der Präsentation im “Navigator”) bewahrt die
angezeigte Präsentation, ihre Blätter und deren Kompositionen ohne die Ansichten auf, als
Ausgangspunkt für später. Das “+” einer Präsentation, im Navigator, bietet “Leeres Blatt” oder ein
Blatt aus einer Vorlage an; hat die Vorlage mehrere Blätter, werden sie einzeln angeboten. Skraft
liefert eine Vorlage mit, “A4 mit Schriftfeld”. Auch das “+” in der Zeile des Dokuments, ganz oben
im “Navigator”, kann von einer ganzen Vorlage ausgehen.

<!-- src: 41a5214d9bc2 -->
![Ein leeres Blatt oder eines aus einer Vorlage](../images/de/annotate-06-templates.png)
