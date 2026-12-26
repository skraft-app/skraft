<!-- src: c4a73ee021ee -->
# Stutzen

<!-- src: d1b4b2d18c5d -->
“Stutzen” schneidet Teile entlang einer Ebene und behält nur eine Seite. So lässt sich ein Brett auf
Länge bringen, ein Ende entfernen oder etwas Überstehendes bündig abschneiden. Das Teil bleibt
dasselbe und wird nur kürzer: Name und Instanzen bleiben gleich, und es entsteht kein Modul darum
herum. Das gestutzte Teil bleibt mit dem ursprünglichen Teil verknüpft, das zu seinem Quellteil
wird. Sie können die Ebene weiterhin verschieben oder die Quelle ändern, und das Teil passt sich an.

<!-- src: 8a8b2ab63116 -->
Der Befehl befindet sich auf der Registerkarte “Bauen” im Menü ▾ der Gruppe “Umgestalten”. Ein
Tastenkürzel ist standardmäßig nicht belegt.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: e8c5fba2bdca -->
1. Auf den Namen der Gruppe “Umgestalten” klicken, um ihr Menü zu öffnen, und “Stutzen” wählen. Ein
   Klick auf die Pinnnadel daneben fügt das Werkzeug den Schaltflächen der Gruppe hinzu.

<!-- src: 7fc1a85d0b6e -->
   ![“Stutzen” im Menü der Gruppe “Umgestalten” des Menübands](../images/de/trim-01-tool.png)

<!-- src: d8ce727fc941 -->
2. Das Teil anklicken, das gestutzt werden soll. Sind bereits Teile ausgewählt, übernimmt das
   Werkzeug diese Auswahl und geht direkt zum nächsten Schritt über.
3. Die Bezugsfläche anklicken. Die Ebene verläuft parallel zu ihr. Die Fläche kann an beliebiger
   Stelle im Modell liegen. Hier ist es das Ende des Bretts, das magenta umrandet wird, sobald der
   Mauszeiger darauf steht.
4. Den Mauszeiger bewegen. Die Ebene folgt ihm parallel zur Bezugsfläche und zeigt ihren Abstand an.
   An der gewünschten Stelle klicken, um die Ebene dort zu setzen, oder den Abstand eingeben, hier
   `250`, und mit der Eingabetaste bestätigen.

<!-- src: 88c4a9bfe279 -->
   ![Eine Ebene, 250 mm vom Ende des Bretts entfernt](../images/de/trim-03-plane.png)

<!-- src: 959628b93dc8 -->
5. Den Mauszeiger auf die Seite bewegen, die erhalten bleiben soll. Das Teil wird so angezeigt, wie
   es nach dem Stutzen aussieht, und ein Pfeil weist auf die verbleibende Seite. Klicken, um das
   Teil zu stutzen.

<!-- src: 44af9ab66844 -->
   ![Die rechte Seite bleibt erhalten, wie der von der Ebene ausgehende Pfeil zeigt](../images/de/trim-04-side.png)

<!-- src: a997ca89454b -->
![Das auf 750 mm gestutzte Brett](../images/de/trim-05-trimmed.png)

<!-- src: adca25113fe6 -->
In der “Stückliste” ist das Brett immer noch dasselbe Teil, jetzt aber 750 mm lang. Es enthält einen
Körper namens "Fragment", den verbliebenen Anteil an der Quelle. Bei geöffnetem Teil sind die Kanten
dieses Körpers gestrichelt. Im Navigator erinnert eine violette Markierung rechts in seiner Zeile
daran, dass er einer Quelle folgt (siehe [Einen Körper erkennen, der
folgt](bodies.md#verknüpfte-körper-erkennen)).

<!-- src: 4fc91f1b4cca -->
Eine Stutzung lässt sich auch nachträglich ändern. Dazu im Navigator oder in der Ansicht mit der
rechten Maustaste auf das Teil klicken und “Stutzung bearbeiten” oder “Quellteil bearbeiten” wählen.
Ist das Teil geöffnet, genügt auch ein Doppelklick auf seinen Körper "Fragment". “Stutzung
bearbeiten” startet “Stutzen” erneut für die ganze Quelle und blendet die Ebene ein, dazu einen
Pfeil zur verbleibenden Seite. Sie können einen anderen Abstand eingeben, die Ebene anklicken, um
sie zu verschieben, oder eine Fläche der Quelle als neuen Bezug anklicken. Ein Klick außerhalb des
gestrichelten Rahmens oder die Eingabetaste übernimmt die Änderungen. Mit Esc oder Rückgängig werden
sie verworfen (ein zweites Rückgängig nimmt den Schritt davor zurück). “Quellteil bearbeiten” öffnet
die Quelle, die sich dann wie jedes Teil mit allen Werkzeugen ändern lässt. Die Änderungen wirken
sich auf das gestutzte Teil aus. Um das Teil von seiner Quelle unabhängig zu machen, mit der rechten
Maustaste darauf klicken und “Abtrennen” wählen.

<!-- src: fe459b272a75 -->
“Stutzung entfernen” im selben Menü stellt die frühere Form des Teils wieder her. Das Teil behält
seinen Namen und seinen Platz, verliert aber alles, was ihm seither hinzugefügt wurde.

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: de43e68064a3 -->
Siehe [Werte eingeben](values.md).

<!-- src: 595a6a194372 -->
- **Abstand** (“Abstand”): Der Abstand der Ebene von der Bezugsfläche, zum Beispiel `250`.
- **Direkt nach dem Stutzen**: Wird ein anderer Abstand eingegeben, zum Beispiel `400`, wird der
  Schnitt entsprechend neu ausgeführt. Es bleibt dieselbe Seite erhalten, ohne dass Sie sie erneut
  wählen müssen. Ein einziges Rückgängig genügt, um alles zurückzunehmen. Die Umschalttaste
  übernimmt danach diesen neuen Abstand.

<!-- src: a6b0c2d92780 -->
## Optionen

<!-- src: 7ccc7169c6ff -->
Die Optionen befinden sich in den Karten des Werkzeugs unter dem Menüband. Die Einstellungen bleiben
für die nächste Verwendung gespeichert.

<!-- src: 6bf035f76567 -->
![Die Optionen von “Stutzen”, nummeriert wie unten](../images/de/trim-02-options.png)

<!-- src: 91fc5906242b -->
1. **“Auswahl”: “Kontext”**: Ein Klick wählt das Teil oder Modul unter dem Mauszeiger aus, das
   direkt zum geöffneten Kontext gehört.
2. **“Auswahl”: “Teile”**: Ein Klick wählt das Teil unter dem Mauszeiger aus, egal wie tief es
   verschachtelt ist.
3. **“Bezug”: “Fläche”**: Die Ebene verläuft parallel zu einer angeklickten Fläche.
4. **“Bezug”: “3 Punkte”**: Die Ebene verläuft parallel zu einer Ebene, die durch drei angeklickte
   Punkte festgelegt wird. Nach dem ersten Punkt erscheint eine Linie, danach ein Dreieck. Der
   dritte Punkt bestätigt die Ebene.
5. **“Achsen”: “Modell”**: Die Pfeiltasten richten sich nach den Achsen des Modells.
6. **“Achsen”: “Kontext”**: Die Pfeiltasten richten sich nach den Achsen des geöffneten Moduls.
7. **“Achsen”: “Instanz”**: Die Pfeiltasten richten sich nach den Achsen des Teils selbst.
8. **“Umfang”: “Nur diese”**: Nur die gestutzte Instanz ändert sich. Die anderen bleiben ganz.
9. **“Umfang”: “Alle Instanzen”**: Alle Instanzen des Teils werden gestutzt.

<!-- src: 033ee144f2c9 -->
## Tasten

<!-- src: f727f17f62bf -->
Die andere Taste ist auf dem Mac Cmd, sonst Alt.

<!-- src: 2f4a92335dcd -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Auswahl der Teile | Klick | Ein Teil oder alle Teile eines Moduls auswählen |
| Auswahl der Teile | Umschalt | Ein Teil zur Auswahl hinzufügen oder daraus entfernen |
| Auswahl der Teile | Ziehen | Teile mit einem Rechteck auswählen (→ vollständig enthaltene, ← auch berührte) |
| Bezug | Klick | Die Fläche auswählen oder einen Punkt setzen (“3 Punkte”) |
| Bezug | → ← ↑ | Vom Ende der Auswahl ausgehen, entlang der roten, grünen oder blauen Achse |
| Bezug (“3 Punkte”) | → ← ↑, ↓ | Den nächsten Punkt auf eine Achse festlegen oder wieder freigeben |
| Bezug (“3 Punkte”) | Esc | Den letzten Punkt entfernen |
| Ebene | Klick | Die Ebene setzen, danach die Seite wählen |
| Ebene | → ← ↑, ↓ | Die Achse wechseln oder zur gewählten Ebene zurückkehren |
| Ebene | Umschalt | Den letzten Abstand übernehmen |
| Ebene | Andere Taste | Den “Umfang” umschalten |
| Seite | Klick | Die Seite behalten, auf der der Mauszeiger steht |
| Alle | Tab | Zum anderen “Bezug” wechseln |
| Alle | Esc | Einen Schritt zurückgehen |
| Bearbeiten der Stutzung | Eingabe, Klick außerhalb des Rahmens | Die Änderungen übernehmen |

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: be7aa8a11fe3 -->
- “Stutzen” funktioniert nur mit ganzen Teilen. Ist ein Teil geöffnet, ist das Werkzeug nicht
  verfügbar, denn dort lassen sich nur Körper auswählen.
- “Die Ebene schneidet kein Teil”: Die Ebene geht an der Auswahl vorbei.
- “Dieser Punkt bildet mit den vorherigen keine Ebene”: Bei “3 Punkte” liegt der dritte Punkt auf
  einer Linie mit den ersten beiden.
- “Keine Fläche unter dem Mauszeiger”: An der angeklickten Stelle gibt es keine Fläche, die als
  Bezug dienen kann.
- Ausgewählte Teile, die vollständig auf der entfernten Seite liegen, verschwinden, auch innerhalb
  eines Moduls. Sie werden beim Stutzen gelöscht, und ein einziges Rückgängig stellt sie wieder her.
- Die Ebene bleibt im eingegebenen Abstand an ihrem Platz im Teil. Sie passt sich nicht an, wenn das
  Teil länger wird.
- Wird ein Modul gestutzt, wird jedes Teil darin gestutzt.
- Werden mehrere Kopien eines Teils an derselben Stelle gestutzt, bleiben sie gleich: Sie sind
  weiterhin dasselbe Teil. Eine ausgewählte Kopie, die von der Ebene nicht geschnitten wird, behält
  ihre Form.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: eae06037cab5 -->
- [Trennen](slice.md): ein Teil in Stücke schneiden und alle behalten.
- [Strecken](stretch.md): ein Teil oder die Quelle einer Stutzung verlängern.
- [Das Modellierprinzip](modelling.md): Teile und ihre Körper.
