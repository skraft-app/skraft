<!-- src: 3e87a150e6ab -->
# Strecken

<!-- src: 972994c9bf51 -->
“Strecken” verlängert oder verkürzt ein Teil entlang einer seiner Achsen, ohne Details zu verformen,
deren Größe gleich bleiben muss. Löcher nahe den Enden behalten ihren Abstand zum Ende, und ein
Zapfen behält seine Länge.

<!-- src: e21b61bc588c -->
Der Befehl befindet sich auf der Registerkarte “Bauen” in der Gruppe “Umgestalten”. Tastenkürzel: S.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: 26ba708ea9fe -->
Als Beispiel dient eine 600 mm lange Traverse mit einem Loch nahe jedem Ende.

<!-- src: 0f12d989fbb4 -->
![Die Traverse mit ihren zwei Löchern](../images/de/stretch-01-rail.png)

<!-- src: e215bcaddced -->
1. “Strecken” wählen.

<!-- src: 6ad85ca62eee -->
   ![“Strecken” in der Gruppe “Umgestalten” des Menübands](../images/de/stretch-02-tool.png)

<!-- src: 1b180e96cf40 -->
2. Das Teil anklicken. Sind bereits Teile ausgewählt, übernimmt das Werkzeug diese Auswahl. Auf
   jeder Seite des Rahmens um das Teil erscheint ein Griff in der Farbe der Achse. Eine Trennebene
   verläuft mitten durch das Teil: An dieser Stelle wird das Material länger.

<!-- src: 9a363465e470 -->
   ![Der rote Griff am rechten Ende unter dem Mauszeiger und die Trennebene](../images/de/stretch-03-grips.png)

<!-- src: 1edc441d7c29 -->
3. Den roten Griff an dem Ende anklicken, das verschoben werden soll, hier am rechten, und den
   Mauszeiger bewegen. Die Länge ändert sich entlang der roten Achse, während das andere Ende an
   seinem Platz bleibt. Das gestreckte Teil wird als Linienzeichnung mit seiner Länge angezeigt.

<!-- src: a58c68daade9 -->
   ![Der Ablauf: den Griff anklicken, das Ende mit dem Mauszeiger verschieben, 800 eingeben](../images/de/stretch-09-drag.png)
4. Die neue Länge eingeben, hier `800`, und mit der Eingabetaste bestätigen. Steht die “Messung” auf
   “Gesamt”, ist das die Gesamtlänge. Steht sie auf “Versatz”, wird das Teil um diesen Wert länger.

<!-- src: 3d0b8301ca28 -->
   ![Die auf 800 mm gestreckte Traverse: Jedes Loch ist weiterhin 50 mm von seinem Ende entfernt](../images/de/stretch-04-stretched.png)

<!-- src: 66ca43a3641c -->
Die Trennebenen teilen das Teil in Abschnitte. Je weiter ein Abschnitt vom festen Ende entfernt ist,
desto weiter verschiebt er sich. Länger wird nur das Material, durch das eine Ebene verläuft. Eine
Ebene lässt sich durch Ziehen verschieben. Ein Klick bei gedrückter Kopiertaste fügt eine Ebene
hinzu, ein Klick bei gedrückter anderer Taste entfernt eine. Ein Griff zwischen zwei Ebenen
verschiebt das Material, das zwischen ihnen liegt, und die Gesamtlänge bleibt gleich.

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: 8c88326791f5 -->
Die Werte lassen sich direkt eintippen, ohne vorher in ein Feld zu klicken. Sie erscheinen im Feld
“Maße” und werden mit der Eingabetaste bestätigt (siehe [Werte eingeben](values.md)).

<!-- src: a4b9c64f9039 -->
- **Länge**: Zum Beispiel `800`. Steht die “Messung” auf “Gesamt”, ist das die Gesamtlänge
  (“Gesamtmaß”). Steht sie auf “Versatz”, ist es das Maß, um das das Teil länger wird (“Versatz”).
- **Griff zwischen zwei Ebenen**: Die Strecke, um die sich das Material verschiebt.
- **Direkt nach dem Strecken**: Wird ein anderes Maß eingegeben, zum Beispiel `700`, wird das
  ursprüngliche Teil neu gestreckt. Das Ganze lässt sich in einem einzigen Schritt rückgängig
  machen. Die Eingabe der Ausgangslänge stellt das ursprüngliche Teil wieder her. Während der
  Berechnung bleibt das Teil unverändert sichtbar, und an seinem Griff dreht sich ein Bogen.

<!-- src: a6b0c2d92780 -->
## Optionen

<!-- src: 7ccc7169c6ff -->
Die Optionen befinden sich in den Karten des Werkzeugs unter dem Menüband. Die Einstellungen bleiben
für die nächste Verwendung gespeichert.

<!-- src: 8b1c8542a878 -->
![Die Optionen von “Strecken”, nummeriert wie in der folgenden Liste](../images/de/stretch-05-options.png)

<!-- src: aeed4c295567 -->
1. **“Auswahl”: “Kontext”**: Ein Klick wählt das Teil oder das Modul unter dem Mauszeiger aus, auf
   der Ebene des geöffneten Kontexts.
2. **“Auswahl”: “Teile”**: Ein Klick wählt das Teil unter dem Mauszeiger aus, egal wie tief es
   verschachtelt ist. Mehrere Teile müssen im selben Modul liegen.
3. **“Messung”: “Gesamt”**: Der Wert ist die Gesamtlänge des Teils entlang der Achse.
4. **“Messung”: “Versatz”**: Der Wert ist die Strecke, um die sich die gezogene Fläche verschiebt.
5. **“Achsen”: “Modell”**: Gestreckt wird entlang der Achsen des Modells.
6. **“Achsen”: “Kontext”**: Gestreckt wird entlang der Achsen des Moduls, das das Teil enthält.
7. **“Achsen”: “Instanz”**: Gestreckt wird entlang der Achsen des Teils selbst, auch wenn es gedreht
   ist. Das ist die Standardeinstellung.
8. **“Zentriert”**: Beide Enden verschieben sich um das gleiche Maß, in entgegengesetzte Richtungen.

<!-- src: da5c542216c3 -->
Hat das Teil mehrere Instanzen, erscheint zusätzlich die Option “Umfang”. “Alle Instanzen” streckt
das Teil selbst, sodass sich alle seine Instanzen ändern. “Nur diese” streckt nur die ausgewählten
Instanzen, die dadurch zu einem eigenen Teil werden.

<!-- src: 033ee144f2c9 -->
## Tasten

<!-- src: ee1f0a7847f6 -->
Die Kopiertaste ist auf dem Mac Option, sonst Strg. Die andere Taste ist auf dem Mac Cmd, sonst Alt.

<!-- src: 7f812786cf6c -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Teil auswählen | Umschalt + Klick | Ein Teil hinzufügen oder entfernen; zum Fortfahren Umschalt loslassen |
| Teil auswählen | Ziehen | Auswahlrechteck: nach rechts alles, was es ganz enthält; nach links alles, was es berührt |
| Griffe | → ← ↑ | Die rote, grüne oder blaue Achse fixieren |
| Griffe | Option gehalten | Klicken, um eine Trennebene hinzuzufügen |
| Griffe | Cmd gehalten | Eine Trennebene anklicken, um sie zu löschen |
| Griffe | Eine Trennebene ziehen | Die Ebene verschieben oder, bis zum Rand des Teils gezogen, löschen |
| Griffe, Strecken | Cmd kurz drücken | Den “Umfang” auf “Nur diese” umschalten und zurück |
| Strecken | Option | “Zentriert” ein- oder ausschalten |
| Strecken | Umschalt, Doppelklick | Das letzte Maß erneut verwenden |
| Innerer Griff | Umschalt gehalten | Den Startpunkt an einer anderen Stelle wählen |
| Alle | Tab | Zur anderen “Messung” wechseln |
| Alle | Esc | Einen Schritt zurückgehen; im ersten Schritt die Auswahl aufheben |
| Alle | Eingabe | Eingegebenen Wert übernehmen |

<!-- src: 70ba92152688 -->
Wird die letzte Trennebene einer Achse gelöscht, lässt sich das Teil entlang dieser Achse nicht mehr
strecken. Am Ende der Achse erscheint dann ein Vorhängeschloss. Ein Klick darauf hebt die Sperre
auf.

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: ffb5fe617eae -->
- In einem geöffneten Teil streckt “Strecken” Körper: die bereits ausgewählten oder sonst die, die
  Sie anklicken. Mit Esc wird die Auswahl des Körpers aufgehoben, sodass Sie einen anderen wählen
  können. Um das ganze Teil mit seinen Trennebenen zu strecken, das Teil zuerst schließen.
- Die Trennebenen werden mit dem Teil gespeichert und sind beim nächsten Mal an derselben Stelle.
- Ein Abschnitt lässt sich höchstens so weit stauchen, dass 1 mm bis zum nächsten bleibt.
- “120 liegt unter der Mindestlänge von 200”: Bei der eingegebenen Länge würden Abschnitte
  zerdrückt.
- “120 überschreitet die maximale Stauchung von 80”: Der eingegebene “Versatz” würde das Teil
  stärker verkürzen, als es möglich ist.
- “Ungültige Länge: -100”: Die “Messung” steht auf “Gesamt”, und die eingegebene Länge ist negativ.
- “Gesperrt: Ein Drehkörper lässt sich nur entlang seiner Achse strecken”.
- “Kein Material liegt vollständig zwischen diesen beiden Trennebenen: Der Griff hat nichts zu
  verschieben”.
- Während des Streckens erscheint alles, was sich dabei ändert, als Linienzeichnung, genau so, wie
  es danach aussehen wird.
- Ein in Skraft gezeichneter Körper (“Quader”, “Zylinder”, “Prisma”) behält beim Strecken sein
  Profil und lässt sich danach weiter mit “Profil” bearbeiten. Verläuft eine Trennebene durch eine
  gewölbte Seite, bleibt diese ein Kreisbogen. Wird sie entlang ihrer Sehne gestreckt, behält sie
  ihre Stichhöhe. Wird sie entlang ihrer Stichhöhe gestreckt, nimmt die Wölbung um das gleiche Maß
  zu. Eine Abrundung behält ihren Radius.

<!-- src: 95a38a117f67 -->
  ![Ein Boden mit gewölbter Seite, auf 520 mm gestreckt, als Linienzeichnung: Der Bogen wird länger und behält seine Stichhöhe](../images/de/stretch-06-arc.png)

<!-- src: c6ba86373bc0 -->
- Eine gewölbte Seite lässt sich nicht beliebig stauchen: Ihre Sehne muss mindestens doppelt so lang
  bleiben wie ihre Stichhöhe, und die Stichhöhe darf nicht auf null sinken. An dieser Grenze hält
  der Griff an, und ein orangefarbener Tooltip nennt den Grund: “Über 60 hinaus würde 1 Körper sein
  Profil verlieren” (“Über 60 hinaus würden 2 Körper ihr Profil verlieren”). Wird eine Länge
  jenseits der Grenze eingegeben, wird sie abgelehnt.

<!-- src: 0796ec5962b4 -->
  ![Der Griff an der Grenze: Darüber hinaus wäre die gewölbte Seite kein Bogen mehr](../images/de/stretch-07-limit.png)

<!-- src: 5c46c1797dd8 -->
- In zwei Fällen verliert ein Körper sein Profil unabhängig von der Länge: wenn eine Trennebene
  durch einen Halbkreis verläuft (das runde Ende einer Nut oder ein quer liegender Zylinder) und
  wenn schräg gestreckt wird. Der orangefarbene Tooltip warnt schon vor dem Strecken, sobald der
  Mauszeiger auf dem Griff steht: “1 Körper verliert sein Profil: Er lässt sich nicht mehr mit dem
  Werkzeug „Profil“ bearbeiten” (“2 Körper verlieren ihr Profil: Sie lassen sich nicht mehr mit dem
  Werkzeug „Profil“ bearbeiten”). Der Körper wird dann wie eine freie Form gestreckt, und seine
  Bögen werden zu Ellipsen.

<!-- src: c92a1c3ffcc8 -->
  ![Der Mauszeiger auf dem roten Griff eines Zylinders: Der Tooltip zeigt eine Warnung](../images/de/stretch-08-warning.png)

<!-- src: 433ffd2ab6ae -->
- Teile, die ein Generator erzeugt hat ([Trennen](slice.md), [Stutzen](trim.md),
  [Beplanken](paneling.md)), folgen ihrer Quelle. Wenn Sie das Modul mit den Platten oder ein
  gestutztes Teil strecken, wird die Quelle gestreckt, und die Teile werden neu erzeugt. Eine
  Trennebene, die nicht durch diese Teile verläuft, verschiebt sie nur. Strecken Sie dagegen eine
  einzelne Platte oder ein einzelnes Stück ohne die anderen Teile derselben Quelle, wird dieses Teil
  zuerst von seinem Generator abgetrennt und dann wie jedes andere Teil gestreckt. Das Gleiche
  geschieht, wenn Sie eine Platte in Richtung ihrer Dicke ziehen, die ja von der Beplankung
  vorgegeben ist, oder ein Stück zwischen zwei Ebenen entlang dieser Ebenen. Der orangefarbene
  Tooltip warnt davor, sobald der Mauszeiger auf dem Griff steht: “1 Teil wird von seinem Generator
  abgetrennt: Es folgt seiner Quelle nicht mehr” (“2 Teile werden von ihrem Generator abgetrennt:
  Sie folgen ihrer Quelle nicht mehr”). Auch bereits abgetrennte Teile bleiben unverändert, wenn
  ihre Quelle gestreckt wird. Der Tooltip erinnert daran: “1 von diesem Generator abgetrenntes Teil
  folgt nicht: Es bleibt unverändert” (“2 von diesem Generator abgetrennte Teile folgen nicht: Sie
  bleiben unverändert”).

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: 9790f224ac45 -->
- [Neu ausrichten](reorient.md): die Achsen eines Teils ändern und damit die Richtung, in der
  “Strecken” es verlängert.
- [Das Modellierprinzip](modelling.md): Teile, Instanzen, “Eindeutig machen”.
