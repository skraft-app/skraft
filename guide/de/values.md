<!-- src: 19143f6555aa -->
# Werte eingeben

<!-- src: e8b474d30d9d -->
Während Sie mit einem Werkzeug arbeiten, können Sie eine Länge, einen Winkel oder eine Anzahl von
Kopien direkt eintippen, ohne vorher irgendwo zu klicken. Die Eingabe erscheint unten rechts im
Fenster im Feld “Maße” und in den Längen-Tooltips der Vorschau. Mit der Eingabetaste wird sie
bestätigt. Diese Seite gilt für alle Werkzeuge. Welche Werte ein Werkzeug bei welchem Schritt
erwartet, steht auf der Seite des Werkzeugs.

<!-- src: 4ea8a0351d7d -->
![Die Grundfläche eines Quaders: `600` für die erste Länge eingegeben, `@*2` für die zweite](../images/de/values-01-typing.png)

<!-- src: 4cb283c9fe92 -->
Vor der Eingabe zeigt der dickere Rahmen, welcher Tooltip zuerst ausgefüllt wird. Jeder Tooltip
zeigt den Wert, der für ihn eingegeben wurde, und bei einer Rechnung zusätzlich in Grau das
Ergebnis. Mit dem Semikolon wechseln Sie zum nächsten Tooltip. Bis Sie die Eingabetaste drücken,
folgt die Vorschau weiterhin der Maus.

<!-- src: 1be120ef5877 -->
## Zahlen und Einheiten

<!-- src: 2c01d418a1d8 -->
Eine Zahl ohne Einheit gilt in der Einheit des Dokuments: `18`. Sie können auch eine andere Einheit
angeben: `18mm`, `1.8cm`, `2m`, `3in` oder `3"`, `2ft` oder `2'`, `1'6"`, `1yd`. Winkel werden in
Grad angegeben: `45` oder `45°`.

<!-- src: 23b7947ecff3 -->
Das Dezimaltrennzeichen richtet sich nach dem System. Ist es wie im Deutschen das Komma, können Sie
für zehneinhalb sowohl `10,5` als auch `10.5` eingeben.

<!-- src: 6355fa63c77a -->
## Mehrere Werte

<!-- src: 44cb956eac87 -->
Manche Werkzeuge erwarten mehrere Werte, zum Beispiel die beiden Seiten einer Grundfläche oder eine
Grundfläche und ihre Höhe. Trennen Sie die Werte durch ein Semikolon. Auf einem System mit
Dezimalpunkt (`10.5`) können Sie sie auch durch ein Komma trennen. Das Maßfeld und die Hinweise in
der Statusleiste zeigen dann das Komma. Beispiele:

<!-- src: ddd84cd67e26 -->
- `600;400`: Zwei Werte werden eingegeben.
- `;400`: Der erste Wert bleibt leer und behält damit seinen aktuellen Wert.
- `600=`: Das Gleichheitszeichen wiederholt den Wert, wie bei `600;600`. Mit `50==` wird er dreimal
  eingegeben.
- Überzählige Werte werden ohne Fehlermeldung ignoriert.

<!-- src: d69a8f2a7370 -->
## Rechnungen

<!-- src: c82606d1e056 -->
Statt eines Werts können Sie auch eine Rechnung mit `+`, `-`, `*`, `/` und Klammern eingeben.

<!-- src: 1b70531b5ea5 -->
- `600-2*18`: die Länge eines Bodens zwischen zwei 18 mm dicken Seiten.
- `@`: der aktuelle Wert, den die Maus vorgibt. `@/2` ergibt die Hälfte davon, `@+19` addiert 19.
- `min(@; 300)` und `max(@; 300)`: der kleinere oder der größere Wert.
- `floor(@; 12; 15; 18; 22)`: der größte der Werte 12, 15, 18 und 22, der den aktuellen Wert nicht
  überschreitet. So erhalten Sie eine handelsübliche Dicke. `ceil` ergibt den kleinsten Wert, der
  mindestens so groß ist wie der aktuelle.

<!-- src: 65c4aa845cab -->
Die Einheiten werden geprüft: `2m*3` ist gültig, `2m*3m` wird abgelehnt.

<!-- src: 39b9d1e41b3a -->
## Weitere Eingaben bei manchen Werkzeugen

<!-- src: 0dd15992e28d -->
- Eine Zahl mit einem Buchstaben dahinter, je nach Werkzeug: Bei Formen steht `3x` für den “Versatz”
  und `5r` für die “Abrundung”, beim Kopieren `5x` für die Anzahl der Kopien.
- Einen Punkt: `[100;0;50]` gibt seine Koordinaten in den Achsen des geöffneten Kontexts an. Beim
  Verschieben gibt `<100;0;50>` den Versatz vom Startpunkt aus an.

<!-- src: a12910a843d4 -->
## Nachträglich korrigieren

<!-- src: 1927e229029b -->
Direkt nach einer Operation können Sie einen anderen Wert eingeben. Die Operation wird dann mit
diesem Wert neu ausgeführt und ersetzt die vorherige. Rückgängig zu machen ist weiterhin nur ein
einziger Schritt. Das funktioniert nach dem Verschieben, Drehen, Strecken, Trennen, Stutzen,
Kopieren und Verteilen, nach dem Zeichnen einer Form, nach einer Änderung an einem Profil und nach
dem Setzen einer Hilfslinie oder einer Schnittebene. Je nach Operation geben Sie einen anderen
Abstand, einen anderen Winkel oder nach dem Kopieren eine Anzahl von Kopien ein. Für einen Quader,
einen Zylinder oder ein Prisma sind es eine andere Höhe oder andere Maße, für eine Streckung ein
anderes Maß, für ein [Profil](profile.md) eine andere Stichhöhe, Abrundung oder Verschiebung, für
eine [Hilfslinie](measure.md) ein anderer Versatz und für eine [Schnittebene](section.md) eine
andere Tiefe. Bei [“Trennen”](slice.md) und [“Stutzen”](trim.md) geben Sie einen anderen Abstand
oder eine andere Aufteilung ein, bei [“Entlang Linie kopieren”](copy-line.md), [“Im Raster
kopieren”](copy-grid.md) und [“Verteilen”](distribute.md) einen anderen Abstand oder eine andere
Anzahl. Das ist so lange möglich, bis Sie mit dem Werkzeug neu beginnen, etwas anderes tun, ein
anderes Teil auswählen oder Esc drücken. Eingaben, mit denen sich die vorherige Operation nicht
ändern lässt, etwa der Versatz `3x` einer Form, gelten wie gewohnt für das Werkzeug.

<!-- src: 98b034c59ed7 -->
Anders ist es bei [“Abrunden”](round.md), [“Anfasen”](chamfer.md), [“Verjüngen”](taper.md) und
[“Beplanken”](paneling.md). Geben Sie dort einen Wert ein, ohne dass etwas ausgewählt ist, gilt er
für die nächste Operation (Radius, Abstand, Winkel oder Dicke), auch direkt nach dem Drücken der
Eingabetaste. Die vorherige Operation wird nicht neu ausgeführt.

<!-- src: d6f1f9d3e532 -->
## In den Feldern

<!-- src: 289f46721d33 -->
Die Felder in der Karte des Werkzeugs, in den “Elementinfos” und in den Dialogen nehmen dieselben
Eingaben an. In der Karte des Werkzeugs und in den “Elementinfos” wird der Wert mit der Eingabetaste
oder einem Klick an eine andere Stelle übernommen. Esc stellt den vorherigen Wert wieder her. Manche
Felder haben am Ende ein `×`. In einem Zahlenfeld setzt ein Klick darauf den Standardwert ein (2 mm
für den Radius von “Abrunden”, 0, wenn es keinen Standardwert gibt). In einem Namensfeld löscht er
den Namen, sodass Sie einen anderen eingeben können.

<!-- src: 4d8b6601bd03 -->
## Wenn die Eingabe abgelehnt wird

<!-- src: 4e7c62aa7dce -->
Es wird nichts übernommen, und eine Meldung gibt an, was nicht stimmt. Beispiele:

<!-- src: 5e770cff5a97 -->
- “Division durch null”
- “unverträgliche Einheiten”: `2m*3m`
- “schließende Klammer fehlt”
- “min: mindestens zwei Werte”: `min(8)`
- “floor: kein passender Wert”: Alle angegebenen Werte sind größer als der aktuelle Wert.
