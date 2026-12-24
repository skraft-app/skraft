<!-- src: a19613cd38ae -->
# Beplanken

<!-- src: 7b39ccb8bedf -->
“Beplanken” belegt die Flächen eines Teils mit Platten einer bestimmten Dicke: Aus einem Korpus,
der als einfaches Volumen gezeichnet ist, werden Seiten, Deckel, Boden und Rückwand. Die Platten
bleiben mit dem ursprünglichen Volumen verknüpft, das zu ihrem Quellteil wird: Die gewählten
Flächen, die Dicke, die Verbindungen und auch das Quellteil lassen sich weiter ändern, und die
Platten folgen.

<!-- src: 2e0e79c754b9 -->
Wo: Registerkarte “Bauen”, Menü ▾ der Gruppe “Umgestalten”. Standardmäßig kein Tastenkürzel. Das
Werkzeug gehört auch zu den Schnellwerkzeugen, die nach jedem Erstellen angeboten werden.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: 0116a187de21 -->
1. Den Namen der Gruppe “Umgestalten” anklicken, um ihr Menü zu öffnen, dann “Beplanken” wählen.
   Die Pinnnadel fügt das Werkzeug den Schaltflächen der Gruppe hinzu.

<!-- src: e2c95b594677 -->
   ![“Beplanken” im Menü der Gruppe “Umgestalten” des Menübands](../images/de/paneling-01-tool.png)

<!-- src: c61792d49cad -->
2. Das zu beplankende Teil anklicken, in beliebiger Tiefe: Das Werkzeug nimmt ein Teil, nie ein
   Modul. Ist bereits ein Teil ausgewählt, nimmt das Werkzeug dieses und geht zum nächsten Schritt
   über. Die Kanten des Teils erscheinen als Drahtmodell, und ein grauer Punkt markiert jede ebene
   Fläche; die Fläche unter dem Mauszeiger färbt sich magenta.

<!-- src: a8c1130245ec -->
   ![Das Volumen des Korpus mit einem Punkt auf jeder Fläche](../images/de/paneling-03-dots.png)

<!-- src: 0da5d364c794 -->
3. Die Punkte der zu beplankenden Flächen anklicken oder von einem Punkt zum anderen ziehen: Sie
   werden magenta, und die Platten erscheinen so, wie sie sein werden. **Die Reihenfolge zählt**:
   Beim stumpfen Stoß läuft die erste Platte durch, die nächste stößt dagegen. Hier sind es der
   Deckel, der Boden, die beiden Seiten und dann die Rückwand; die Vorderseite bleibt offen. Ein
   erneuter Klick auf einen Punkt wählt seine Fläche ab.

<!-- src: 8ebf692e4ed8 -->
   ![Deckel und Boden laufen durch, die Seiten stehen dazwischen, die Rückwand zwischen den Seiten](../images/de/paneling-04-panels.png)

<!-- src: c90c5631f81b -->
4. Bei Bedarf die Dicke eingeben: `19`, dann die Eingabetaste.
5. Die Eingabetaste oder das ✓ der Schrittleiste erzeugt die Platten.

<!-- src: 641fddc4f45d -->
   ![Der Korpus: fünf Platten](../images/de/paneling-05-made.png)

<!-- src: 607f6a1e5661 -->
Aus dem Volumen ist ein Modul "Beplankung#1" geworden, das die Platten enthält, jede ein Teil der
“Stückliste”: Deckel und Boden haben hier dieselbe Form und sind daher zwei Instanzen eines
einzigen Teils, ebenso die Seiten. Jede Platte behält einen Körper "Platte", der gestrichelt
erscheint, wenn das Teil geöffnet ist. Ein violettes Zeichen rechts in ihrer Zeile im Navigator
erinnert daran, dass sie ihrer Quelle folgt
([Einen Körper erkennen, der folgt](bodies.md#einen-körper-erkennen-der-folgt)).

<!-- src: ee54acee7177 -->
Die Beplankung bleibt änderbar: Der Rechtsklick auf eine Platte, im Navigator oder in der Ansicht,
bietet “Beplankung bearbeiten” oder “Quellteil bearbeiten” an, ebenso auf dem Modul; bei geöffneter
Platte genügt auch ein Doppelklick auf ihren Körper "Platte". So gelangen Sie auch zu einer Platte,
die ihre Quelle nicht mehr erzeugen kann (weil ihre Fläche verschwunden ist): In der Ansicht ist sie
leer, im Navigator behält sie ihre Zeile. Der erste Befehl nimmt “Beplanken” auf der Quelle wieder
auf, mit ihren Punkten und Platten: Flächen lassen sich wählen oder abwählen, Dicke, Richtung und
Verbindungen ändern. Ein Klick außerhalb des gestrichelten Rahmens oder die Eingabetaste übernimmt
die Änderungen, Esc verwirft sie, Rückgängig ebenso (ein zweites Rückgängig nimmt zurück, was davor
geschah). Der zweite Befehl öffnet die Quelle, um sie wie jedes Teil mit allen Werkzeugen zu ändern;
die Platten sind ausgeblendet, solange sie geöffnet ist, und folgen samt ihren Verbindungen. Wird
das Modul gestreckt, streckt sich die Quelle mit: Während der Geste erscheint die gestreckte Quelle
gestrichelt. Wird eine Platte allein gestreckt, wird sie zuerst abgetrennt und dann wie ein Teil
gestreckt, in alle Richtungen, auch in der Dicke; das Werkzeug weist am Griff darauf hin.
“Abtrennen”, im Rechtsklickmenü einer Platte, macht sie von ihrer Quelle unabhängig.

<!-- src: 1840f2a82f27 -->
Um zum ursprünglichen Volumen zurückzukehren, auch lange danach: “Beplankung entfernen”, im selben
Menü, auf einer Platte oder auf dem Modul.

<!-- src: 1c3917848bfb -->
![Das Rechtsklickmenü einer Platte, “Beplankung entfernen” unter “Beplankung bearbeiten”](../images/de/paneling-09-remove.png)

<!-- src: 52d8973fb3b5 -->
Das Volumen nimmt seinen Platz wieder ein, so wie seine Quelle jetzt ist. Die Platten verschwinden
mit den Bearbeitungen, die ihnen hinzugefügt wurden, und mit allem, was danach aus ihnen entstanden
ist, zum Beispiel einer getrennten Seite. Eine abgetrennte Platte bleibt; eine Meldung erinnert
daran. Rückgängig stellt alles wieder her.

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: de43e68064a3 -->
([Werte eingeben](values.md))

<!-- src: e14b05a95fe7 -->
- **Die Dicke** (“Dicke”): `19`, die Dicke der Platten; auch `19x`. Sie lässt sich jederzeit
  eingeben: bevor ein Teil gewählt ist, für die Dicke der nächsten Platten; danach vor oder nach der
  Wahl der Flächen. Sie bleibt für die folgenden Beplankungen erhalten.

<!-- src: a6b0c2d92780 -->
## Die Optionen

<!-- src: 7ccc7169c6ff -->
Sie stehen in den Karten des Werkzeugs, unter dem Menüband, und bleiben von einem Mal zum
nächsten erhalten.

<!-- src: ac2544d35317 -->
![Die Optionen von “Beplanken”, nummeriert wie unten](../images/de/paneling-02-options.png)

<!-- src: 7647d9ed1348 -->
1. **“Dicke”**: die Dicke der Platten, anfangs 18.
2. **“Richtung”: “Innen”**: die Platten im Volumen, dessen Außenmaße erhalten bleiben.
3. **“Richtung”: “Außen”**: die Platten außerhalb des Volumens, dessen Innenmaße erhalten bleiben.
4. **“Verbindung”: “Stumpfer Stoß”**: An jeder Kante läuft die zuerst gewählte Platte durch, die
   nächste stößt dagegen.
5. **“Verbindung”: “Gehrung”**: An jeder Kante werden beide Platten auf der Winkelhalbierenden
   geschnitten. Ein Wechsel der Verbindung setzt die per Klick umgeschalteten Kanten zurück.
6. **“Umfang”: “Nur diese”**: Nur die beplankte Instanz ändert sich; die anderen behalten das
   Volumen.
7. **“Umfang”: “Alle Instanzen”**: Alle Instanzen des Teils werden beplankt.
8. **“Teile wiederverwenden”**: Platten gleicher Form sind Instanzen eines einzigen Teils.
9. **“Spiegelbildliche Anordnung”**: Zusammen mit der vorigen Option sind auch zueinander
   symmetrische Platten, etwa die gegenüberliegenden Seiten eines Korpus, ein einziges Teil, das
   gespiegelt eingesetzt wird.

<!-- src: 033ee144f2c9 -->
## Die Tasten

<!-- src: ee1f0a7847f6 -->
Auf dem Mac ist die Kopiertaste Option und die andere Taste Cmd, sonst Strg und Alt.

<!-- src: 161668d73759 -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Wahl des Teils | Klick | Das Teil nehmen |
| Wahl des Teils | Umschalt | Ein Teil zur Auswahl hinzufügen oder daraus entfernen |
| Flächen | Klick auf einen Punkt | Die Fläche wählen oder, wenn sie gewählt ist, abwählen |
| Flächen | Über die Punkte ziehen | Die Flächen der Reihe nach wählen oder, wenn die erste gewählt ist, abwählen |
| Flächen | Kopiertaste | Alle Flächen gleicher Form wählen, beim Darüberfahren hervorgehoben |
| Flächen | Klick auf eine Kante | Ihre Verbindung umschalten: stumpfer Stoß oder Gehrung |
| Flächen | Umschalt auf einem Punkt | Alle Kanten zwischen dieser Fläche und den gewählten Flächen mit einem Klick umschalten |
| Flächen | Andere Taste | “Umfang” umschalten |
| Flächen | Tab | Zur anderen “Richtung” wechseln |
| Flächen | Eingabe | Die Platten erzeugen |
| Flächen | Esc | Die Flächen abwählen, zurück zur Wahl des Teils |
| Beplankung in Bearbeitung | Eingabe, Klick außerhalb des Rahmens | Die Änderungen übernehmen |
| Beplankung in Bearbeitung | Esc | Die Änderungen verwerfen |

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: 72e0159528fe -->
- “Beplanken” nimmt ein ganzes Teil: In einem geöffneten Teil, in dem sich nur die Körper wählen
  lassen, ist das Werkzeug nicht verfügbar.
- “Dieses Teil hat keine ebene Fläche zum Beplanken”: Nur ebene Flächen tragen einen Punkt; eine
  gekrümmte Fläche, ein Zylinder oder eine Abrundung, hat keinen, begrenzt aber ihre Nachbarn.
- “Keine Fläche zum Beplanken”: Eingabetaste ohne gewählte Fläche.
- “Die Dicke muss positiv sein”: Es wurde eine Dicke von null oder eine negative Dicke eingegeben.
- Eine Platte, die sich nicht berechnen lässt, fehlt in der Vorschau, und ihr Punkt wird rot; beim
  Darüberfahren meldet er “Diese Platte lässt sich mit diesen Einstellungen nicht berechnen”.
  Solange ein Punkt rot ist, wird das Bestätigen abgelehnt: “Eine Platte lässt sich nicht
  berechnen: Dicke, Reihenfolge der Flächen oder Stöße ändern”.
- Eine Platte ragt nicht aus dem Teil heraus: Würde eine Fase, die kleiner als die Dicke ist, sie
  überstehen lassen, wird sie bündig mit der nächsten Fläche geschnitten (Richtung “Innen”). Nach
  außen dringt sie nicht in das Teil ein: Gegenüber einer zu nahen Wand wird sie ausgeklinkt.
- Zwei Platten ohne gemeinsame Kante überlappen sich nicht, zum Beispiel hinter einer Abrundung,
  die enger als die Dicke ist. Bei “Stumpfer Stoß” läuft die zuerst gewählte durch, und die nächste
  stößt dagegen; bei “Gehrung” werden beide auf halbem Weg geschnitten und können ein einziges Teil
  bleiben.
- “Diese Platte wäre dünner als die verlangte Dicke: Das Teil oder eine andere Platte lässt ihr
  keinen Platz”: an einem roten Punkt, zum Beispiel bei zwei Platten von 18 in einem 30 breiten Teil
  oder einer Platte von 40 in einer Nut von 30. Die Dicke verringern oder eine der Flächen abwählen.
- Ein Punkt ist schon rot, sobald der Mauszeiger auf das Teil kommt, vor jeder Berechnung: Beim
  Darüberfahren meldet er “Diese Fläche kann nicht beplankt werden: Das Teil unterscheidet sie nicht
  von einer anderen Fläche”. Das kommt bei einer Fläche vor, die zum Beispiel durch eine Nut in zwei
  Stücke geteilt ist: Für das Teil bleiben beide Stücke dieselbe Fläche. Ein Klick auf den Punkt
  wählt die Fläche nicht.
- Eine abgetrennte Platte (“Abtrennen” oder eine allein gestreckte Platte) behält ihre gewählte
  Fläche, wenn die Beplankung wieder geöffnet wird, aber ihr Punkt ist hohl und durchkreuzt, und
  ihre Platte wird nicht gezeichnet; beim Darüberfahren meldet er “Platte abgetrennt: Diese Fläche
  bestimmt noch die Stöße der anderen, aber ihre Platte wird nicht mehr erzeugt. Sie abwählen und
  wieder wählen erzeugt erneut eine Platte”. Das Bestätigen erzeugt sie nicht neu.
- Eine verschobene Platte behält ihren Versatz: Werden die Beplankung oder das Quellteil von dieser
  Platte aus geöffnet, erscheinen sie an der Stelle der anderen Platten, und dorthin kehrt auch das
  Volumen zurück, wenn die Beplankung entfernt wird.
- Löcher in einer Fläche werden ignoriert: Ihre Platte ist voll.
- Eine gekrümmte Fläche, die ihre Nachbarfläche glatt fortsetzt, eine Abrundung, begrenzt sie
  rechtwinklig an der Stelle, an der sie beginnt: Eine Seite endet am Anfang der Abrundung.
- Eine gebogene Fläche, die in einem Winkel auf ihre Nachbarfläche trifft, etwa die gewölbte Front
  eines Korpus oder die Flanke eines Zylinderausschnitts, begrenzt sie genau: Die Schmalseite der
  Platte folgt der Kurve, ob nach außen oder nach innen gewölbt.

<!-- src: c70b72b65b13 -->
  ![Ein Korpus mit gewölbter Front: Deckel und Boden folgen der Front, die Vorderkante der Seiten ihrer Kurve](../images/de/paneling-06-bow.png)

<!-- src: 1130534165d3 -->
- Entlang einer Abrundung oder eines Kreises ist die Schmalseite der Platte exakt gekrümmt. Sie
  richtet sich nach ihren Nachbarn: Läuft die Platte unter den Schmalseiten der Seiten durch, wird
  ihre Abrundung um die Dicke größer; stößt sie dagegen, wird sie enger, ohne Absatz am Übergang.
  Ein Bogen, der in einem Winkel auf eine Seite trifft, behält die Kontur des Teils: Der Deckel
  eines gewölbten Korpus, der nach den Seiten erzeugt wird, folgt der Front, ohne zurückzuspringen.
  Der Deckel eines Zylinders ist eine bündige Scheibe.
- Die Teile werden in der Reihenfolge der gewählten Flächen nummeriert ("Teil#1", "Teil#2"…), und
  zwar erneut, wenn die Beplankung geändert wird oder eine Platte ein eigenes Teil bekommt; ein
  umbenanntes Teil behält seinen Namen.
- Platten gleicher Form bleiben gleich, solange die Quelle sie nicht verschieden macht; ändert sie
  sich, trennen sie sich in eigene Teile.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: abcace32e8cc -->
- [Trennen](slice.md): ein Teil in Stücke schneiden, die alle mit ihrer Quelle verknüpft sind.
- [Stutzen](trim.md): ein Teil schneiden und nur eine Seite behalten.
- [Strecken](stretch.md): das Modul samt seiner ganzen Quelle verlängern oder eine Platte allein,
  abgetrennt.
- [Das Modellierprinzip](modelling.md): die Teile und ihre Körper.
