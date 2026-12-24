<!-- src: 847b1f0e0419 -->
# Trennen

<!-- src: c52169ae72b4 -->
“Trennen” schneidet Teile mit parallelen Ebenen und behält alle Stücke: Leisten aus einer
Tischplatte, eine Platte in Stücken. Soll nur eine Seite bleiben, ist [Stutzen](trim.md) das
richtige Werkzeug. Die Stücke bleiben mit dem ursprünglichen Teil verbunden, das zu ihrem Quellteil
wird: Die Ebenen lassen sich weiterhin verschieben und die Quelle ändern, und die Stücke folgen.

<!-- src: 8a8b2ab63116 -->
Wo: Registerkarte “Bauen”, Menü ▾ der Gruppe “Umgestalten”. Standardmäßig kein Tastenkürzel.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: 9cbf13184be1 -->
1. Den Namen der Gruppe “Umgestalten” anklicken, um ihr Menü zu öffnen, dann “Trennen” wählen. Die
   Pinnnadel daneben fügt es den Schaltflächen der Gruppe hinzu.

<!-- src: 3ed006a66c71 -->
   ![“Trennen” im Menü der Gruppe “Umgestalten” des Menübands](../images/de/slice-01-tool.png)

<!-- src: 9b30c9ebc47d -->
2. Das zu trennende Teil anklicken. Sind bereits Teile ausgewählt, übernimmt das Werkzeug sie und
   geht zum nächsten Schritt über.
3. Die Bezugsfläche anklicken: Die Ebenen verlaufen parallel zu ihr. Sie kann an beliebiger Stelle
   im Modell liegen; hier das Ende des Bretts, beim Darüberfahren magenta umrandet.

<!-- src: 0414a4554306 -->
   ![Das Ende des Bretts, magenta umrandet: die Bezugsfläche](../images/de/slice-03-reference.png)

<!-- src: 4d68e7259373 -->
4. Den Mauszeiger bewegen: Eine Ebene folgt ihm, parallel zum Bezug, mit ihrem Abstand. Ein Klick
   trennt an dieser Stelle; oder den Abstand eingeben: `300`, dann die Eingabetaste.

<!-- src: 2a548ebcb330 -->
   ![Eine Ebene im Abstand 300 vom Ende des Bretts](../images/de/slice-04-plane.png)

<!-- src: 9425cfd7f216 -->
5. Für mehrere gleiche Stücke `/4` eingeben, dann die Eingabetaste: Das Brett wird in vier Stücke
   geschnitten.

<!-- src: 436277ac6b93 -->
   ![Drei Ebenen schneiden das Brett in vier Stücke von 250](../images/de/slice-05-four.png)

<!-- src: 49ffc61fc012 -->
![Die vier Stücke, ein und dasselbe Teil viermal platziert](../images/de/slice-06-sliced.png)

<!-- src: 37f8f3c0e8ad -->
Aus dem Brett ist ein Modul "Trennung#1" geworden, das seine vier Stücke enthält. Da sie gleich
sind, bilden sie ein einziges Teil, "Teil#1", das viermal platziert ist: In der “Stückliste” zählt
es vierfach (die Option “Teile wiederverwenden”, weiter unten). Dieses Modul ist ein gewöhnliches
Modul: Seine Gruppierung lässt sich auflösen, die Stücke bleiben mit ihrer Quelle verbunden. Jedes
Stück behält einen Körper "Scheibe", der bei geöffnetem Teil gestrichelt erscheint: Das ist sein
Anteil an der Quelle. Eine violette Markierung rechts in seiner Zeile im Navigator erinnert daran
([Einen Körper erkennen, der folgt](bodies.md#einen-körper-erkennen-der-folgt)).

<!-- src: b319dfade868 -->
Die Trennung bleibt änderbar: Der Rechtsklick auf ein Stück, im Navigator oder in der Ansicht,
bietet “Trennung bearbeiten” oder “Quellteil bearbeiten” an, auf das Modul ebenso; bei geöffnetem
Stück genügt auch ein Doppelklick auf seinen Körper "Scheibe". Der erste Befehl nimmt “Trennen” an
der ganzen Quelle wieder auf und zeigt ihre Ebenen: Sie lassen sich verschieben, ihre Anzahl und
die Bezugsfläche ändern; ein Klick außerhalb des gestrichelten Rahmens oder die Eingabetaste
übernimmt die Änderungen, Esc verwirft sie, Rückgängig ebenfalls (ein zweites Rückgängig nimmt
zurück, was davor geschah). Der zweite Befehl öffnet die Quelle, um sie wie ein Teil mit allen
Werkzeugen zu ändern: eine Bearbeitung, ein Strecken, eine Abrundung; die Stücke folgen. Solange
die Quelle geöffnet ist, sind sie ausgeblendet, um sie nicht zu verdecken. Das Modul zu strecken
streckt ebenso die Quelle; ein einzelnes Stück zu strecken trennt es zuerst ab, und das Werkzeug
weist am Griff darauf hin. Eine Abrundung oder Fase an einem Stück bleibt bestehen, wenn sich die
Quelle ändert. “Abtrennen”, im Menü des Rechtsklicks auf ein Stück, macht es von seiner Quelle
unabhängig. Die wieder geöffnete Trennung behält ihre Ebenen, erzeugt das abgetrennte Stück aber
nicht neu, auch wenn eine Ebene hinzukommt: Seine Länge trägt einen hohlen, durchgekreuzten Punkt,
der beim Darüberfahren meldet:
“Scheibe abgetrennt: Ihre Ebenen bleiben, aber ihr Teil wird nicht mehr erzeugt und folgt der Quelle nicht mehr. Eine ihrer Ebenen entfernen und wieder setzen erzeugt erneut eine Scheibe”.

<!-- src: 565912f91b92 -->
“Trennung entfernen”, im selben Menü, auf einem Stück oder auf dem Modul, setzt das ganze Brett
wieder an seinen Platz, so wie seine Quelle jetzt ist. Die Stücke verschwinden, samt allem, was
ihnen hinzugefügt wurde; ein abgetrenntes Stück bleibt, eine Meldung erinnert daran. Eine getrennte
Platte wird wieder zur Platte ihrer [Beplankung](paneling.md).

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: de43e68064a3 -->
([Werte eingeben](values.md))

<!-- src: 99ec82a0a9ed -->
- **Der Abstand** (“Abstand”): `300`, der Abstand der Ebene zur Bezugsfläche.
- **Mehrere Ebenen**: `5x` setzt fünf Ebenen, `/5` schneidet in fünf Stücke; in beiden Fällen sind
  die Stücke über die ganze Auswahl gleich groß, ab dem Ende, das dem Bezug am nächsten liegt.
- **Einzelne Abstände** (“Abstände”): `600;` gibt dem ersten Stück 600, `;300` dem letzten 300,
  `600;;300` beides; die übrigen teilen sich den Rest.
- **Direkt nach dem Trennen**: Ein anderer Wert führt es an derselben Stelle neu aus, an denselben
  Teilen und vom selben Bezug aus, als ein einziger rückgängig zu machender Schritt. Ein Beispiel:
  nach `/4` nun `/5` eingeben, und das Brett wird in fünf statt in vier Stücke geschnitten. Ein
  Abstand nach einer Aufteilung setzt nur eine Ebene, und `5x` nach einem Abstand teilt auf. Das
  nächste Trennen übernimmt diese Werte.

<!-- src: a6b0c2d92780 -->
## Die Optionen

<!-- src: 7ccc7169c6ff -->
Sie stehen in den Karten des Werkzeugs, unter dem Menüband, und bleiben von einem Mal zum
nächsten erhalten.

<!-- src: ca91adf7135c -->
![Die Optionen von “Trennen”, nummeriert wie unten](../images/de/slice-02-options.png)

<!-- src: b0d97476916f -->
1. **“Auswahl”: “Kontext”**: Ein Klick nimmt das Teil oder das Modul unter dem Mauszeiger, auf der
   Ebene des geöffneten Kontexts.
2. **“Auswahl”: “Teile”**: Ein Klick nimmt das Teil unter dem Mauszeiger, in beliebiger Tiefe.
3. **“Bezug”: “Fläche”**: Die Ebenen verlaufen parallel zu einer angeklickten Fläche.
4. **“Bezug”: “3 Punkte”**: Die Ebenen verlaufen parallel zur Ebene durch drei angeklickte Punkte.
   Ab dem ersten Punkt erscheint die Linie, dann das Dreieck; der dritte Punkt bestätigt die Ebene.
5. **“Achsen”: “Modell”**: Die Pfeiltasten verwenden die Achsen des Modells.
6. **“Achsen”: “Kontext”**: die Achsen des geöffneten Moduls oder Teils.
7. **“Achsen”: “Instanz”**: die eigenen Achsen des Teils.
8. **“Umfang”: “Nur diese”**: Nur die getrennte Instanz ändert sich; die anderen behalten das ganze
   Teil.
9. **“Umfang”: “Alle Instanzen”**: Alle Instanzen des Teils werden getrennt.
10. **“Teile wiederverwenden”**: Stücke gleicher Form sind Instanzen ein und desselben Teils.
    Standardmäßig eingeschaltet.

<!-- src: 033ee144f2c9 -->
## Die Tasten

<!-- src: f727f17f62bf -->
Auf dem Mac ist die andere Taste Cmd, sonst Alt.

<!-- src: 84e2c5810784 -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Teile wählen | Klick | Ein Teil nehmen, oder alle Teile eines Moduls |
| Teile wählen | Umschalt | Ein Teil zur Auswahl hinzufügen oder daraus entfernen |
| Teile wählen | Ziehen | Die Teile in einem Rechteck nehmen (→ enthalten, ← berührt) |
| Bezug | Klick | Die Fläche nehmen, oder einen Punkt setzen (“3 Punkte”) |
| Bezug | → ← ↑ | Vom Ende der Auswahl ausgehen, entlang der roten, grünen oder blauen Achse |
| Bezug (“3 Punkte”) | → ← ↑, ↓ | Den nächsten Punkt auf eine Achse fixieren, ihn freigeben |
| Bezug (“3 Punkte”) | Esc | Den letzten Punkt entfernen |
| Ebene | Klick | Trennen |
| Ebene | → ← ↑, ↓ | Die Achse wechseln, zur gewählten Ebene zurückkehren |
| Ebene | Umschalt + / − | Eine Ebene mehr oder weniger |
| Ebene | andere Taste | Den “Umfang” umschalten |
| Alle | Tab | Zum anderen “Bezug” wechseln |
| Alle | Esc | Zum vorherigen Schritt zurückkehren |
| Trennung in Bearbeitung | Eingabe, Klick außerhalb des Rahmens | Die Änderungen übernehmen |

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: 2a21ad456610 -->
- “Trennen” nimmt ein ganzes Teil: In einem geöffneten Teil, in dem sich nur die Körper nehmen
  lassen, ist das Werkzeug nicht verfügbar.
- “Die Ebene schneidet kein Teil”: Die Ebene geht an der Auswahl vorbei.
- “12 Stücke lassen sich nicht auf die Auswahl verteilen”: Die eingegebenen Abstände überschreiten
  die Länge der Auswahl.
- “Der Teiler 1 ist ungültig”: `/` verlangt mindestens zwei Stücke.
- “Dieser Punkt bildet mit den vorherigen keine Ebene”: Bei “3 Punkte” liegt der Punkt auf einer
  Linie mit den ersten beiden.
- “Keine Fläche unter dem Mauszeiger”: Der Klick hat keine Fläche getroffen, die als Bezug dienen
  kann.
- Die Ebenen bleiben an ihrem Platz im Teil, im eingegebenen Abstand, außer bei einer Aufteilung
  eines einzelnen Teils in gleiche Stücke (`/4`): Sie folgt dem Teil, wenn es länger wird.
- Ein Modul wird wie seine Teile getrennt: Aus jedem wird eine Trennung.
- Mit “Teile wiederverwenden” sind zwei Stücke nur dann dasselbe Teil, wenn sie sich durch
  Verschieben oder Drehen zur Deckung bringen lassen, nie durch Spiegelung: Ein Stück und sein
  Spiegelbild sind zwei verschiedene Teile, die herzustellen sind.
- Die Stücke werden beim Trennen und beim Ändern der Trennung zusammengefasst: Von einem Schnitt zu
  `/4` überzugehen ergibt ein einziges Teil. Ein bereits nachbearbeitetes Stück (eine Abrundung, ein
  hinzugefügter Körper, eine Beschichtung, ein anderes Material, eine Beschreibung) behält sein
  eigenes Teil. Ändert sich die Quelle und gleicht ein Stück den anderen nicht mehr, erhält es sein
  eigenes Teil und behält es.
- Nach dem Trennen werden die Teile der Reihe nach neu nummeriert ("Teil#1", "Teil#2"…); ein
  umbenanntes Teil behält seinen Namen.
- Kopien desselben Teils, die an derselben Stelle getrennt werden, bleiben gleich: Ihre Stücke sind
  dieselben Teile. Eine ausgewählte Kopie, durch die die Ebene nicht verläuft, behält ihre Form.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: 143067c80dbc -->
- [Stutzen](trim.md): ein Teil schneiden und nur eine Seite behalten.
- [Strecken](stretch.md): ein Teil oder die Quelle einer Trennung verlängern.
- [Abrunden](round.md): die Kanten eines Stücks abrunden.
- [Das Modellierprinzip](modelling.md): die Teile und ihre Körper.
