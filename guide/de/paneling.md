<!-- src: a19613cd38ae -->
# Beplanken

<!-- src: 7b39ccb8bedf -->
“Beplanken” belegt die Flächen eines Teils mit Platten einer bestimmten Dicke. So wird zum Beispiel
aus einem Korpus, der als einfaches Volumen gezeichnet ist, ein Korpus mit Seiten, Deckel, Boden und
Rückwand. Die Platten bleiben mit dem ursprünglichen Volumen verknüpft, das zu ihrem Quellteil wird.
Sie können die gewählten Flächen, die Dicke und die Verbindungen weiterhin ändern oder die Quelle
bearbeiten, und die Platten passen sich an.

<!-- src: 2e0e79c754b9 -->
Der Befehl befindet sich auf der Registerkarte “Bauen” im Menü ▾ der Gruppe “Umgestalten”. Ein
Tastenkürzel ist standardmäßig nicht belegt. Das Werkzeug gehört außerdem zu den Schnellwerkzeugen,
die nach jedem Erstellen angeboten werden.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: 0116a187de21 -->
1. Auf den Namen der Gruppe “Umgestalten” klicken, um ihr Menü zu öffnen, und “Beplanken” wählen.
   Ein Klick auf die Pinnnadel daneben fügt das Werkzeug den Schaltflächen der Gruppe hinzu.

<!-- src: e2c95b594677 -->
   ![“Beplanken” im Menü der Gruppe “Umgestalten” des Menübands](../images/de/paneling-01-tool.png)

<!-- src: c61792d49cad -->
2. Das Teil anklicken, das beplankt werden soll, egal wie tief es verschachtelt ist. Das Werkzeug
   wählt immer ein Teil aus, nie ein Modul. Ist bereits ein Teil ausgewählt, übernimmt das Werkzeug
   diese Auswahl und geht direkt zum nächsten Schritt über. Die Kanten des Teils werden als
   Drahtmodell angezeigt, und auf jeder ebenen Fläche erscheint ein grauer Punkt. Die Fläche unter
   dem Mauszeiger wird magenta eingefärbt.

<!-- src: a8c1130245ec -->
   ![Das Volumen des Korpus mit einem Punkt auf jeder Fläche](../images/de/paneling-03-dots.png)

<!-- src: 0da5d364c794 -->
3. Die Punkte der Flächen anklicken, die beplankt werden sollen, oder mit gedrückter Maustaste von
   einem Punkt zum anderen ziehen. Die Punkte werden magenta, und die Platten werden so angezeigt,
   wie sie später aussehen. **Die Reihenfolge ist wichtig**: Beim stumpfen Stoß läuft die erste
   Platte durch, und die nächste stößt dagegen. Hier werden zuerst der Deckel, dann der Boden, die
   beiden Seiten und zuletzt die Rückwand gewählt. Die Vorderseite bleibt offen. Ein erneuter Klick
   auf einen Punkt hebt die Auswahl der Fläche auf.

<!-- src: 8ebf692e4ed8 -->
   ![Deckel und Boden laufen durch, die Seiten stehen dazwischen, und die Rückwand sitzt zwischen den Seiten](../images/de/paneling-04-panels.png)

<!-- src: c90c5631f81b -->
4. Bei Bedarf eine andere Dicke eingeben, zum Beispiel `19`, und mit der Eingabetaste bestätigen.
5. Die Eingabetaste drücken oder in der Schrittleiste auf ✓ klicken, um die Platten zu erzeugen.

<!-- src: 641fddc4f45d -->
   ![Der fertige Korpus aus fünf Platten](../images/de/paneling-05-made.png)

<!-- src: 607f6a1e5661 -->
Das Volumen ist jetzt ein Modul mit dem Namen "Beplankung#1", das die Platten enthält. Jede Platte
ist ein Teil der “Stückliste”. Deckel und Boden haben hier dieselbe Form und sind daher zwei
Instanzen eines einzigen Teils, ebenso die beiden Seiten. Jede Platte enthält einen Körper namens
"Platte". Bei geöffnetem Teil sind die Kanten dieses Körpers gestrichelt. Im Navigator erinnert eine
violette Markierung rechts in seiner Zeile daran, dass er einer Quelle folgt (siehe [Einen Körper
erkennen, der folgt](bodies.md#verknüpfte-körper-erkennen)).

<!-- src: ee54acee7177 -->
Eine Beplankung lässt sich auch nachträglich ändern. Dazu im Navigator oder in der Ansicht mit der
rechten Maustaste auf eine Platte oder auf das Modul klicken und “Beplankung bearbeiten” oder
“Quellteil bearbeiten” wählen. Ist die Platte geöffnet, genügt auch ein Doppelklick auf ihren Körper
"Platte". Auf diesem Weg erreichen Sie auch eine Platte, die von ihrer Quelle nicht mehr erzeugt
werden kann, weil die zugehörige Fläche verschwunden ist. In der Ansicht ist von ihr nichts zu
sehen, im Navigator hat sie aber weiterhin ihre Zeile. “Beplankung bearbeiten” startet “Beplanken”
erneut für die Quelle und blendet die Punkte und Platten ein. Sie können Flächen auswählen oder
abwählen sowie Dicke, Richtung und Verbindungen ändern. Ein Klick außerhalb des gestrichelten
Rahmens oder die Eingabetaste übernimmt die Änderungen. Mit Esc oder Rückgängig werden sie verworfen
(ein zweites Rückgängig nimmt den Schritt davor zurück). “Quellteil bearbeiten” öffnet die Quelle,
die sich dann wie jedes Teil mit allen Werkzeugen ändern lässt. Solange die Quelle geöffnet ist,
sind die Platten ausgeblendet. Die Änderungen wirken sich auf die Platten und ihre Verbindungen aus.
Wird das Modul gestreckt, streckt sich auch die Quelle. Sie wird währenddessen gestrichelt
angezeigt. Wird dagegen eine einzelne Platte gestreckt, wird sie zuerst abgetrennt und lässt sich
dann wie jedes andere Teil in alle Richtungen strecken, auch in der Dicke; das Werkzeug weist am
Griff darauf hin. Um eine Platte von ihrer Quelle unabhängig zu machen, mit der rechten Maustaste
darauf klicken und “Abtrennen” wählen.

<!-- src: 1840f2a82f27 -->
Auch viel später können Sie noch zum ursprünglichen Volumen zurückkehren. Dazu im selben Menü
“Beplankung entfernen” wählen, entweder auf einer Platte oder auf dem Modul.

<!-- src: 1c3917848bfb -->
![Das Kontextmenü einer Platte mit “Beplankung entfernen” unter “Beplankung bearbeiten”](../images/de/paneling-09-remove.png)

<!-- src: 52d8973fb3b5 -->
Das Volumen erscheint wieder an seinem Platz, und zwar im aktuellen Zustand der Quelle. Die Platten
verschwinden mit allen Bearbeitungen, die ihnen hinzugefügt wurden, und mit allem, was danach aus
ihnen entstanden ist, zum Beispiel einer getrennten Seite. Abgetrennte Platten bleiben erhalten, und
eine Meldung weist darauf hin. Rückgängig stellt alles wieder her.

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: de43e68064a3 -->
Siehe [Werte eingeben](values.md).

<!-- src: e14b05a95fe7 -->
- **Dicke** (“Dicke”): Die Dicke der Platten, zum Beispiel `19` oder auch `19x`. Sie lässt sich
  jederzeit eingeben. Ist noch kein Teil ausgewählt, gilt sie für die nächsten Platten. Danach
  können Sie sie vor oder nach den Flächen eingeben. Die Dicke bleibt für die folgenden Beplankungen
  gespeichert.

<!-- src: a6b0c2d92780 -->
## Optionen

<!-- src: 7ccc7169c6ff -->
Die Optionen befinden sich in den Karten des Werkzeugs unter dem Menüband. Die Einstellungen bleiben
für die nächste Verwendung gespeichert.

<!-- src: ac2544d35317 -->
![Die Optionen von “Beplanken”, nummeriert wie unten](../images/de/paneling-02-options.png)

<!-- src: 7647d9ed1348 -->
1. **“Dicke”**: Die Dicke der Platten, anfangs 18 mm.
2. **“Richtung”: “Innen”**: Die Platten liegen innerhalb des Volumens, sodass die Außenmaße erhalten
   bleiben.
3. **“Richtung”: “Außen”**: Die Platten liegen außerhalb des Volumens, sodass die Innenmaße erhalten
   bleiben.
4. **“Verbindung”: “Stumpfer Stoß”**: An jeder Kante läuft die zuerst gewählte Platte durch, und die
   nächste stößt dagegen.
5. **“Verbindung”: “Gehrung”**: An jeder Kante werden beide Platten auf der Winkelhalbierenden
   geschnitten. Ein Wechsel der Verbindung setzt die Kanten zurück, die einzeln per Klick
   umgeschaltet wurden.
6. **“Umfang”: “Nur diese”**: Nur die beplankte Instanz ändert sich. Die anderen bleiben Volumen.
7. **“Umfang”: “Alle Instanzen”**: Alle Instanzen des Teils werden beplankt.
8. **“Teile wiederverwenden”**: Platten gleicher Form sind Instanzen eines einzigen Teils.
9. **“Spiegelbildliche Anordnung”**: Ergänzt die vorige Option. Auch spiegelbildliche Platten, zum
   Beispiel die gegenüberliegenden Seiten eines Korpus, sind dann ein einziges Teil, das gespiegelt
   platziert wird.

<!-- src: 033ee144f2c9 -->
## Tasten

<!-- src: ee1f0a7847f6 -->
Die Kopiertaste ist auf dem Mac Option, sonst Strg. Die andere Taste ist auf dem Mac Cmd, sonst Alt.

<!-- src: 161668d73759 -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Auswahl des Teils | Klick | Das Teil auswählen |
| Auswahl des Teils | Umschalt | Ein Teil zur Auswahl hinzufügen oder daraus entfernen |
| Flächen | Klick auf einen Punkt | Die Fläche auswählen oder, falls sie schon ausgewählt ist, abwählen |
| Flächen | Über die Punkte ziehen | Die Flächen der Reihe nach auswählen oder, falls die erste schon ausgewählt ist, abwählen |
| Flächen | Kopiertaste | Alle Flächen gleicher Form auswählen; sie leuchten auf, wenn der Mauszeiger auf einer davon steht |
| Flächen | Klick auf eine Kante | Die Verbindung an der Kante zwischen stumpfem Stoß und Gehrung umschalten |
| Flächen | Umschalt auf einem Punkt | Alle Kanten zwischen dieser Fläche und den ausgewählten Flächen mit einem Klick umschalten |
| Flächen | Andere Taste | Den “Umfang” umschalten |
| Flächen | Tab | Zur anderen “Richtung” wechseln |
| Flächen | Eingabe | Die Platten erzeugen |
| Flächen | Esc | Die Flächen abwählen und zur Auswahl des Teils zurückkehren |
| Bearbeiten der Beplankung | Eingabe, Klick außerhalb des Rahmens | Die Änderungen übernehmen |
| Bearbeiten der Beplankung | Esc | Die Änderungen verwerfen |

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: 72e0159528fe -->
- “Beplanken” funktioniert nur mit ganzen Teilen. Ist ein Teil geöffnet, ist das Werkzeug nicht
  verfügbar, denn dort lassen sich nur Körper auswählen.
- “Dieses Teil hat keine ebene Fläche zum Beplanken”: Nur ebene Flächen haben einen Punkt. Gekrümmte
  Flächen, etwa an einem Zylinder oder einer Abrundung, haben keinen, begrenzen aber die Platten der
  Nachbarflächen.
- “Keine Fläche zum Beplanken”: Die Eingabetaste wurde gedrückt, ohne dass eine Fläche ausgewählt
  war.
- “Die Dicke muss positiv sein”: Als Dicke wurde null oder ein negativer Wert eingegeben.
- Lässt sich eine Platte nicht berechnen, fehlt sie in der Vorschau, und ihr Punkt wird rot. Steht
  der Mauszeiger auf dem Punkt, erscheint “Diese Platte lässt sich mit diesen Einstellungen nicht
  berechnen”. Solange ein Punkt rot ist, lässt sich die Beplankung nicht bestätigen: “Eine Platte
  lässt sich nicht berechnen: Dicke, Reihenfolge der Flächen oder Stöße ändern”.
- In der Richtung “Innen” ragt eine Platte nie aus dem Teil heraus. Würde sie an einer Fase
  überstehen, die kleiner als die Plattendicke ist, wird sie bündig mit der nächsten Fläche
  abgeschnitten. Nach außen gerichtete Platten dringen nie in das Teil ein. Liegt eine Wand zu nah
  gegenüber, wird die Platte dort ausgeklinkt.
- Zwei Platten ohne gemeinsame Kante überlappen sich nie, zum Beispiel hinter einer Abrundung, deren
  Radius kleiner als die Plattendicke ist. Bei “Stumpfer Stoß” läuft die zuerst gewählte Platte
  durch, und die nächste stößt dagegen. Bei “Gehrung” werden beide auf halbem Weg geschnitten und
  können weiterhin ein einziges Teil sein.
- “Diese Platte wäre dünner als die verlangte Dicke: Das Teil oder eine andere Platte lässt ihr
  keinen Platz”: Diese Meldung erscheint an einem roten Punkt, zum Beispiel bei zwei 18 mm dicken
  Platten in einem 30 mm breiten Teil oder bei einer 40 mm dicken Platte in einer 30 mm breiten Nut.
  Abhilfe schafft eine geringere Dicke, oder Sie wählen eine der Flächen ab.
- Ein Punkt kann schon rot sein, sobald der Mauszeiger auf das Teil kommt, noch bevor etwas
  berechnet wurde. Steht der Mauszeiger auf dem Punkt, erscheint “Diese Fläche kann nicht beplankt
  werden: Das Teil unterscheidet sie nicht von einer anderen Fläche”. Das kommt vor, wenn eine
  Fläche zum Beispiel durch eine Nut in zwei Stücke geteilt ist, denn für das Teil sind beide Stücke
  weiterhin dieselbe Fläche. Ein Klick auf den Punkt wählt die Fläche nicht aus.
- Wurde eine Platte abgetrennt (mit “Abtrennen” oder weil sie einzeln gestreckt wurde), bleibt ihre
  Fläche ausgewählt, wenn Sie die Beplankung wieder bearbeiten. Der Punkt ist dann aber hohl und
  durchgekreuzt, und die Platte wird nicht gezeichnet. Steht der Mauszeiger auf dem Punkt, erscheint
  “Platte abgetrennt: Diese Fläche bestimmt noch die Stöße der anderen, aber ihre Platte wird nicht
  mehr erzeugt. Sie abwählen und wieder wählen erzeugt erneut eine Platte”. Beim Bestätigen wird die
  Platte nicht neu erzeugt.
- Eine verschobene Platte behält ihren Versatz. Öffnen Sie von ihr aus die Beplankung oder das
  Quellteil, erscheinen diese dort, wo die anderen Platten liegen. Auch das Volumen kehrt an diese
  Stelle zurück, wenn die Beplankung entfernt wird.
- Löcher in einer Fläche werden ignoriert. Die Platte dieser Fläche hat keine Löcher.
- Geht eine Fläche glatt in eine gekrümmte Fläche über, zum Beispiel in eine Abrundung, endet die
  Platte rechtwinklig dort, wo die Krümmung beginnt. Eine Seite endet also am Anfang der Abrundung.
- Trifft eine gebogene Fläche in einem Winkel auf ihre Nachbarfläche, etwa bei der gewölbten Front
  eines Korpus oder der Mantelfläche eines Zylinderausschnitts, folgt die Schmalseite der Platte
  genau der Kurve, egal ob diese nach außen oder nach innen gewölbt ist.

<!-- src: c70b72b65b13 -->
  ![Ein Korpus mit gewölbter Front: Deckel und Boden folgen der Front, die Vorderkanten der Seiten folgen ihrer Kurve](../images/de/paneling-06-bow.png)

<!-- src: 1130534165d3 -->
- Entlang einer Abrundung oder eines Kreises ist die Schmalseite der Platte exakt gekrümmt und passt
  sich den Nachbarplatten an. Läuft die Platte unter den Schmalseiten der Seiten durch, wird der
  Radius ihrer Abrundung um die Dicke größer. Stößt sie dagegen, wird er kleiner. So entsteht am
  Übergang kein Absatz. Trifft ein Bogen in einem Winkel auf eine Seite, bleibt die Kontur des Teils
  erhalten: Der Deckel eines gewölbten Korpus, der nach den Seiten erzeugt wird, folgt der Front,
  ohne zurückzuspringen. Der Deckel eines Zylinders ist eine bündige Scheibe.
- Die Teile werden in der Reihenfolge nummeriert, in der die Flächen ausgewählt wurden ("Teil#1",
  "Teil#2"…). Sie werden neu nummeriert, wenn die Beplankung geändert wird oder eine Platte zu einem
  eigenen Teil wird. Umbenannte Teile behalten ihren Namen.
- Platten gleicher Form bleiben ein einziges Teil, bis eine Änderung der Quelle sie unterschiedlich
  macht. Dann werden sie zu eigenen Teilen.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: abcace32e8cc -->
- [Trennen](slice.md): ein Teil in Stücke schneiden, die alle mit ihrer Quelle verknüpft bleiben.
- [Stutzen](trim.md): ein Teil schneiden und nur eine Seite behalten.
- [Strecken](stretch.md): das Modul mit seiner ganzen Quelle verlängern oder nur eine einzelne
  Platte, die dabei abgetrennt wird.
- [Das Modellierprinzip](modelling.md): Teile und ihre Körper.
