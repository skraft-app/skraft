<!-- src: 847b1f0e0419 -->
# Trennen

<!-- src: c52169ae72b4 -->
“Trennen” schneidet Teile entlang paralleler Ebenen und behält dabei alle Stücke. So entstehen zum
Beispiel Leisten aus einer Tischplatte oder mehrere Zuschnitte aus einer Platte. Soll nur eine Seite
erhalten bleiben, ist [Stutzen](trim.md) das richtige Werkzeug. Die Stücke bleiben mit dem
ursprünglichen Teil verknüpft, das zu ihrem Quellteil wird. Sie können die Ebenen weiterhin
verschieben oder die Quelle ändern, und die Stücke passen sich an.

<!-- src: 8a8b2ab63116 -->
Der Befehl befindet sich auf der Registerkarte “Bauen” im Menü ▾ der Gruppe “Umgestalten”. Ein
Tastenkürzel ist standardmäßig nicht belegt.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: 9cbf13184be1 -->
1. Auf den Namen der Gruppe “Umgestalten” klicken, um ihr Menü zu öffnen, und “Trennen” wählen. Ein
   Klick auf die Pinnnadel daneben fügt das Werkzeug den Schaltflächen der Gruppe hinzu.

<!-- src: 3ed006a66c71 -->
   ![“Trennen” im Menü der Gruppe “Umgestalten” des Menübands](../images/de/slice-01-tool.png)

<!-- src: 9b30c9ebc47d -->
2. Das Teil anklicken, das getrennt werden soll. Sind bereits Teile ausgewählt, übernimmt das
   Werkzeug diese Auswahl und geht direkt zum nächsten Schritt über.
3. Die Bezugsfläche anklicken. Die Ebenen verlaufen parallel zu ihr. Die Fläche kann an beliebiger
   Stelle im Modell liegen. Hier ist es das Ende des Bretts, das magenta umrandet wird, sobald der
   Mauszeiger darauf steht.

<!-- src: 0414a4554306 -->
   ![Die Bezugsfläche am Ende des Bretts, magenta umrandet](../images/de/slice-03-reference.png)

<!-- src: 4d68e7259373 -->
4. Den Mauszeiger bewegen. Eine Ebene parallel zur Bezugsfläche folgt ihm und zeigt ihren Abstand
   an. An der gewünschten Stelle klicken, um das Teil dort zu trennen, oder den Abstand eingeben,
   hier `300`, und mit der Eingabetaste bestätigen.

<!-- src: 2a548ebcb330 -->
   ![Eine Ebene, 300 mm vom Ende des Bretts entfernt](../images/de/slice-04-plane.png)

<!-- src: 9425cfd7f216 -->
5. Für mehrere gleich große Stücke `/4` eingeben und mit der Eingabetaste bestätigen. Das Brett wird
   in vier Stücke geschnitten.

<!-- src: 436277ac6b93 -->
   ![Drei Ebenen teilen das Brett in vier 250 mm lange Stücke](../images/de/slice-05-four.png)

<!-- src: 49ffc61fc012 -->
![Die vier Stücke sind ein und dasselbe Teil, viermal platziert](../images/de/slice-06-sliced.png)

<!-- src: 37f8f3c0e8ad -->
Das Brett ist jetzt ein Modul mit dem Namen "Trennung#1", das die vier Stücke enthält. Weil sie
gleich sind, bilden sie ein einziges Teil, "Teil#1", das viermal platziert ist. In der “Stückliste”
wird es mit der Menge 4 gezählt (siehe unten die Option “Teile wiederverwenden”). Das Modul verhält
sich wie jedes andere: Auch wenn Sie seine Gruppierung aufheben, bleiben die Stücke mit ihrer Quelle
verknüpft. Jedes Stück enthält einen Körper namens "Scheibe", seinen Anteil an der Quelle. Bei
geöffnetem Teil sind die Kanten dieses Körpers gestrichelt. Im Navigator erinnert eine violette
Markierung rechts in seiner Zeile daran, dass er einer Quelle folgt (siehe [Einen Körper erkennen,
der folgt](bodies.md#verknüpfte-körper-erkennen)).

<!-- src: b319dfade868 -->
Eine Trennung lässt sich auch nachträglich ändern. Dazu im Navigator oder in der Ansicht mit der
rechten Maustaste auf ein Stück oder auf das Modul klicken und “Trennung bearbeiten” oder “Quellteil
bearbeiten” wählen. Ist das Stück geöffnet, genügt auch ein Doppelklick auf seinen Körper "Scheibe".
“Trennung bearbeiten” startet “Trennen” erneut für die ganze Quelle und blendet die vorhandenen
Ebenen ein. Sie können die Ebenen verschieben, ihre Anzahl ändern oder eine andere Bezugsfläche
wählen. Ein Klick außerhalb des gestrichelten Rahmens oder die Eingabetaste übernimmt die
Änderungen. Mit Esc oder Rückgängig werden sie verworfen (ein zweites Rückgängig nimmt den Schritt
davor zurück). “Quellteil bearbeiten” öffnet die Quelle, die sich dann wie jedes Teil mit allen
Werkzeugen ändern lässt, zum Beispiel durch eine Bearbeitung, durch Strecken oder durch eine
Abrundung. Solange die Quelle geöffnet ist, sind die Stücke ausgeblendet, damit sie die Quelle nicht
verdecken. Die Änderungen wirken sich auf die Stücke aus. Wird das Modul gestreckt, streckt sich
auch die Quelle. Wird dagegen ein einzelnes Stück gestreckt, wird es zuerst abgetrennt; das Werkzeug
weist am Griff darauf hin. Eine Abrundung oder Fase an einem Stück bleibt erhalten, wenn sich die
Quelle ändert. Um ein Stück von seiner Quelle unabhängig zu machen, mit der rechten Maustaste darauf
klicken und “Abtrennen” wählen. Wird die Trennung danach wieder bearbeitet, sind ihre Ebenen noch
vorhanden, das abgetrennte Stück wird aber nicht neu erzeugt, auch nicht durch eine zusätzliche
Ebene. Seine Länge ist mit einem hohlen, durchgekreuzten Punkt gekennzeichnet. Steht der Mauszeiger
darauf, erscheint die Meldung “Scheibe abgetrennt: Ihre Ebenen bleiben, aber ihr Teil wird nicht
mehr erzeugt und folgt der Quelle nicht mehr. Eine ihrer Ebenen entfernen und wieder setzen erzeugt
erneut eine Scheibe”.

<!-- src: 565912f91b92 -->
“Trennung entfernen” im selben Menü stellt das ganze Brett an seinem Platz wieder her, und zwar im
aktuellen Zustand der Quelle. Der Befehl ist auf einem Stück ebenso verfügbar wie auf dem Modul. Die
Stücke verschwinden mit allem, was ihnen hinzugefügt wurde. Abgetrennte Stücke bleiben erhalten, und
eine Meldung weist darauf hin. Wurde eine Platte einer [Beplankung](paneling.md) getrennt, wird sie
wieder zu einer Platte dieser Beplankung.

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: de43e68064a3 -->
Siehe [Werte eingeben](values.md).

<!-- src: 99ec82a0a9ed -->
- **Abstand** (“Abstand”): Der Abstand der Ebene von der Bezugsfläche, zum Beispiel `300`.
- **Mehrere Ebenen**: `5x` setzt fünf Ebenen, `/5` schneidet in fünf Stücke. In beiden Fällen sind
  die Stücke über die ganze Auswahl hinweg gleich groß. Gemessen wird von dem Ende aus, das der
  Bezugsfläche am nächsten liegt.
- **Einzelne Abstände** (“Abstände”): Mit `600;` wird das erste Stück 600 mm lang, mit `;300` das
  letzte 300 mm, und `600;;300` legt beide fest. Die übrige Länge wird gleichmäßig auf die anderen
  Stücke verteilt.
- **Direkt nach dem Trennen**: Wird ein anderer Wert eingegeben, wird die Trennung an denselben
  Teilen und von derselben Bezugsfläche aus neu ausgeführt. Ein einziges Rückgängig genügt, um alles
  zurückzunehmen. Wenn Sie zum Beispiel nach `/4` den Wert `/5` eingeben, wird das Brett in fünf
  statt in vier Stücke geschnitten. Ein Abstand nach einer Aufteilung ergibt nur eine Ebene, `5x`
  nach einem Abstand dagegen eine Aufteilung. Beim nächsten Trennen gelten diese Werte weiter.

<!-- src: a6b0c2d92780 -->
## Optionen

<!-- src: 7ccc7169c6ff -->
Die Optionen befinden sich in den Karten des Werkzeugs unter dem Menüband. Die Einstellungen bleiben
für die nächste Verwendung gespeichert.

<!-- src: ca91adf7135c -->
![Die Optionen von “Trennen”, nummeriert wie unten](../images/de/slice-02-options.png)

<!-- src: f38c2756f911 -->
1. **“Auswahl”: “Kontext”**: Ein Klick wählt das Teil oder Modul unter dem Mauszeiger aus, das
   direkt zum geöffneten Kontext gehört.
2. **“Auswahl”: “Teile”**: Ein Klick wählt das Teil unter dem Mauszeiger aus, egal wie tief es
   verschachtelt ist.
3. **“Bezug”: “Fläche”**: Die Ebenen verlaufen parallel zu einer angeklickten Fläche.
4. **“Bezug”: “3 Punkte”**: Die Ebenen verlaufen parallel zu einer Ebene, die durch drei angeklickte
   Punkte festgelegt wird. Nach dem ersten Punkt erscheint eine Linie, danach ein Dreieck. Der
   dritte Punkt bestätigt die Ebene.
5. **“Achsen”: “Modell”**: Die Pfeiltasten richten sich nach den Achsen des Modells.
6. **“Achsen”: “Kontext”**: Die Pfeiltasten richten sich nach den Achsen des geöffneten Moduls.
7. **“Achsen”: “Instanz”**: Die Pfeiltasten richten sich nach den Achsen des Teils selbst.
8. **“Umfang”: “Nur diese”**: Nur die getrennte Instanz ändert sich. Die anderen bleiben ganz.
9. **“Umfang”: “Alle Instanzen”**: Alle Instanzen des Teils werden getrennt.
10. **“Teile wiederverwenden”**: Stücke gleicher Form sind Instanzen eines einzigen Teils. Diese
    Option ist standardmäßig eingeschaltet.

<!-- src: 033ee144f2c9 -->
## Tasten

<!-- src: f727f17f62bf -->
Die andere Taste ist auf dem Mac Cmd, sonst Alt.

<!-- src: 84e2c5810784 -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Auswahl der Teile | Klick | Ein Teil oder alle Teile eines Moduls auswählen |
| Auswahl der Teile | Umschalt | Ein Teil zur Auswahl hinzufügen oder daraus entfernen |
| Auswahl der Teile | Ziehen | Teile mit einem Rechteck auswählen (→ vollständig enthaltene, ← auch berührte) |
| Bezug | Klick | Die Fläche auswählen oder einen Punkt setzen (“3 Punkte”) |
| Bezug | → ← ↑ | Vom Ende der Auswahl ausgehen, entlang der roten, grünen oder blauen Achse |
| Bezug (“3 Punkte”) | → ← ↑, ↓ | Den nächsten Punkt auf eine Achse festlegen oder wieder freigeben |
| Bezug (“3 Punkte”) | Esc | Den letzten Punkt entfernen |
| Ebene | Klick | Trennen |
| Ebene | → ← ↑, ↓ | Die Achse wechseln oder zur gewählten Ebene zurückkehren |
| Ebene | Umschalt + / − | Eine Ebene hinzufügen oder entfernen |
| Ebene | Andere Taste | Den “Umfang” umschalten |
| Alle | Tab | Zum anderen “Bezug” wechseln |
| Alle | Esc | Einen Schritt zurückgehen |
| Bearbeiten der Trennung | Eingabe, Klick außerhalb des Rahmens | Die Änderungen übernehmen |

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: 2a21ad456610 -->
- “Trennen” funktioniert nur mit ganzen Teilen. Ist ein Teil geöffnet, ist das Werkzeug nicht
  verfügbar, denn dort lassen sich nur Körper auswählen.
- “Die Ebene schneidet kein Teil”: Die Ebene geht an der Auswahl vorbei.
- “12 Stücke lassen sich nicht auf die Auswahl verteilen”: Die eingegebenen Abstände sind zusammen
  länger als die Auswahl.
- “Der Teiler 1 ist ungültig”: Nach `/` muss eine Anzahl von mindestens zwei Stücken stehen.
- “Dieser Punkt bildet mit den vorherigen keine Ebene”: Bei “3 Punkte” liegt der dritte Punkt auf
  einer Linie mit den ersten beiden.
- “Keine Fläche unter dem Mauszeiger”: An der angeklickten Stelle gibt es keine Fläche, die als
  Bezug dienen kann.
- Die Ebenen bleiben im eingegebenen Abstand an ihrem Platz im Teil. Eine Ausnahme ist die
  Aufteilung eines einzelnen Teils in gleich große Stücke (`/4`): Sie passt sich an, wenn das Teil
  länger wird.
- Wird ein Modul getrennt, werden die Teile darin getrennt. Aus jedem Teil wird eine eigene
  Trennung.
- Mit “Teile wiederverwenden” gelten zwei Stücke nur dann als dasselbe Teil, wenn sie sich durch
  Verschieben oder Drehen zur Deckung bringen lassen. Spiegeln zählt nicht: Ein Stück und sein
  Spiegelbild sind bei der Fertigung zwei verschiedene Teile.
- Gleiche Stücke werden bei jedem Trennen und bei jeder Änderung der Trennung neu zusammengefasst.
  Wenn Sie zum Beispiel einen einzelnen Schnitt durch `/4` ersetzen, entsteht ein einziges Teil. Ein
  Stück, das bereits nachbearbeitet wurde (mit einer Abrundung, einem zusätzlichen Körper, einer
  Beschichtung, einem anderen Material oder einer Beschreibung), bleibt ein eigenes Teil.
  Unterscheidet sich ein Stück nach einer Änderung der Quelle von den anderen, wird es zu einem
  eigenen Teil und bleibt es auch.
- Nach dem Trennen werden die Teile der Reihe nach neu nummeriert ("Teil#1", "Teil#2"…). Umbenannte
  Teile behalten ihren Namen.
- Werden mehrere Kopien eines Teils an derselben Stelle getrennt, bleiben sie gleich: Ihre Stücke
  sind dieselben Teile. Eine ausgewählte Kopie, die von der Ebene nicht geschnitten wird, behält
  ihre Form.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: 143067c80dbc -->
- [Stutzen](trim.md): ein Teil schneiden und nur eine Seite behalten.
- [Strecken](stretch.md): ein Teil oder die Quelle einer Trennung verlängern.
- [Abrunden](round.md): die Kanten eines Stücks abrunden.
- [Das Modellierprinzip](modelling.md): Teile und ihre Körper.
