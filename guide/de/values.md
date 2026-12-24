<!-- src: 19143f6555aa -->
# Werte eingeben

<!-- src: e8b474d30d9d -->
Während ein Werkzeug arbeitet, werden eine Länge, ein Winkel oder eine Anzahl von Kopien einfach
über die Tastatur eingegeben, ohne irgendwo zu klicken. Die Eingabe erscheint in den “Maße”
unten rechts im Fenster und in den Längen-Tooltips der Vorschau; die Eingabetaste übernimmt sie.
Das Folgende gilt für alle Werkzeuge; die Seite jedes Werkzeugs sagt, was es bei jedem Schritt
erwartet.

<!-- src: 4ea8a0351d7d -->
![Die Grundfläche eines Quaders: `600` für die erste Länge eingegeben, `@*2` für die zweite](../images/de/values-01-typing.png)

<!-- src: 4cb283c9fe92 -->
Vor jeder Eingabe ist der Tooltip mit dem dickeren Rahmen derjenige, den die Eingabe zuerst
füllt. Jeder Tooltip zeigt den für ihn eingegebenen Wert; bei einer Rechnung steht dort das
Ergebnis in Grau. Das Semikolon wechselt zum nächsten Tooltip. Solange die Eingabetaste nicht
gedrückt ist, folgt die Vorschau weiter der Maus.

<!-- src: 1be120ef5877 -->
## Zahlen und Einheiten

<!-- src: 2c01d418a1d8 -->
Eine Zahl allein gilt in der Einheit des Dokuments: `18`. Eine andere Einheit lässt sich
angeben: `18mm`, `1.8cm`, `2m`, `3in` oder `3"`, `2ft` oder `2'`, `1'6"`, `1yd`. Winkel werden in
Grad angegeben: `45` oder `45°`.

<!-- src: 23b7947ecff3 -->
Das Dezimaltrennzeichen richtet sich nach dem System: Im Deutschen werden `10,5` und `10.5` beide
als zehneinhalb gelesen.

<!-- src: 6355fa63c77a -->
## Mehrere Werte

<!-- src: 44cb956eac87 -->
Wenn das Werkzeug mehrere Werte erwartet (die beiden Seiten einer Grundfläche, eine Grundfläche
und ihre Höhe), werden sie durch ein Semikolon getrennt (auf einem System, das `10.5` schreibt,
trennt auch das Komma, und dieses zeigen dann das Maßfeld und die Hinweise der Statusleiste):

<!-- src: ddd84cd67e26 -->
- `600;400`: zwei Werte;
- `;400`: Eine leere Stelle behält den aktuellen Wert, hier den ersten;
- `600=`: Das Gleichheitszeichen wiederholt den Wert, `600;600`; `50==` macht drei daraus;
- überzählige Werte werden ohne Fehlermeldung weggelassen.

<!-- src: d69a8f2a7370 -->
## Rechnungen

<!-- src: c82606d1e056 -->
Ein Wert kann eine Rechnung sein: `+`, `-`, `*`, `/` und Klammern.

<!-- src: 1b70531b5ea5 -->
- `600-2*18`: ein Boden zwischen zwei Seiten von 18;
- `@` ist der aktuelle Wert, den die Maus vorgibt: `@/2` für seine Hälfte, `@+19`;
- `min(@; 300)` und `max(@; 300)`: der kleinere oder der größere der Werte;
- `floor(@; 12; 15; 18; 22)`: der größte der Werte 12, 15, 18 und 22, der den aktuellen Wert
  nicht überschreitet, um auf eine handelsübliche Dicke zu kommen; `ceil` nimmt den kleinsten,
  der ihn erreicht.

<!-- src: 65c4aa845cab -->
Die Einheiten werden geprüft: `2m*3` wird gelesen, `2m*3m` wird abgelehnt.

<!-- src: 39b9d1e41b3a -->
## Was manche Werkzeuge zusätzlich annehmen

<!-- src: 0dd15992e28d -->
- Einen Buchstaben nach der Zahl, je nach Werkzeug: “Versatz” `3x` und “Abrundung” `5r` bei den
  Formen, eine Anzahl von Kopien `5x` beim Kopieren.
- Einen Punkt: `[100;0;50]` gibt seine Koordinaten in den Achsen des geöffneten Kontexts an,
  `<100;0;50>` beim Verschieben den Versatz vom Startpunkt aus.

<!-- src: a12910a843d4 -->
## Nachträglich korrigieren

<!-- src: 1927e229029b -->
Direkt nach einer Verschiebung, einer Drehung, einer gezeichneten Form, einer Streckung, einer
Änderung an einem Profil, einer Hilfslinie, einer Schnittebene, dem Trennen, dem Stutzen, dem
Kopieren oder dem Verteilen führt ein eingegebener Wert die Operation mit diesem Wert neu aus und
ersetzt die vorherige: ein anderer Abstand, ein anderer Winkel, eine Anzahl von Kopien nach einer
Kopie, eine andere Höhe oder andere Maße für einen Quader, einen Zylinder oder ein Prisma, ein
anderes Maß für eine Streckung, eine andere Stichhöhe, Abrundung oder Verschiebung für ein
[Profil](profile.md), ein anderer Versatz für eine [Hilfslinie](measure.md), eine andere Tiefe für
eine [Schnittebene](section.md), ein anderer Abstand oder eine andere Aufteilung für
[“Trennen”](slice.md) und [“Stutzen”](trim.md), ein anderer Abstand oder eine andere Anzahl für
[“Entlang Linie kopieren”](copy-line.md), [“Im Raster kopieren”](copy-grid.md) und
[“Verteilen”](distribute.md). Rückgängig zu machen ist nur ein einziger Schritt. Das gilt, solange
das Werkzeug nichts Neues begonnen hat, nichts anderes getan wurde und kein anderes Teil
ausgewählt ist; Esc beendet es. Was das Werkzeug nachträglich nicht annimmt, etwa den Versatz `3x`
einer Form, geht wie gewohnt an das Werkzeug.

<!-- src: 98b034c59ed7 -->
Ausgenommen sind [“Abrunden”](round.md), [“Anfasen”](chamfer.md), [“Verjüngen”](taper.md) und
[“Beplanken”](paneling.md): Ein Wert, der eingegeben wird, ohne dass etwas gewählt ist, stellt auch
direkt nach der Eingabetaste die nächste Operation ein (Radius, Abstand, Winkel, Dicke); die
vorherige wird nicht neu ausgeführt.

<!-- src: d6f1f9d3e532 -->
## In den Feldern

<!-- src: 3e7a18f1cb81 -->
Die Felder in der Karte des Werkzeugs, in den “Elementinfos” und in den Fenstern nehmen dieselben
Eingaben an. In der Karte des Werkzeugs und in den “Elementinfos” übernimmt die Eingabetaste oder
ein Klick an eine andere Stelle den Wert; Esc stellt den vorherigen wieder her. Das `×` am Ende
eines Feldes, sofern vorhanden, setzt es mit einem Klick zurück: Eine Zahl erhält wieder ihren
Ausgangswert (2 mm für den Radius von “Abrunden”, 0, wenn es keinen gibt), ein Name wird geleert,
um einen anderen einzugeben.

<!-- src: 4d8b6601bd03 -->
## Wenn die Eingabe abgelehnt wird

<!-- src: 4e7c62aa7dce -->
Es wird nichts übernommen, und eine Meldung sagt, was nicht stimmt, zum Beispiel:

<!-- src: 5e770cff5a97 -->
- “Division durch null”;
- “unverträgliche Einheiten”: `2m*3m`;
- “schließende Klammer fehlt”;
- “min: mindestens zwei Werte”: `min(8)`;
- “floor: kein passender Wert”: Keiner der angebotenen Werte liegt unter dem aktuellen Wert.
