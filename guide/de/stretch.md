<!-- src: 3e87a150e6ab -->
# Strecken

<!-- src: 972994c9bf51 -->
“Strecken” verlängert oder verkürzt ein Teil entlang einer seiner Achsen, ohne zu verformen, was
seine Größe behalten muss: Löcher nahe den Enden bleiben im gleichen Abstand zu den Enden, ein
Zapfen behält seine Länge.

<!-- src: e21b61bc588c -->
Wo: Registerkarte “Bauen”, Gruppe “Umgestalten”. Tastenkürzel: S.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: 26ba708ea9fe -->
Hier eine Traverse von 600 Länge mit einem Loch nahe jedem Ende.

<!-- src: 0f12d989fbb4 -->
![Die Traverse und ihre zwei Löcher](../images/de/stretch-01-rail.png)

<!-- src: e215bcaddced -->
1. “Strecken” wählen.

<!-- src: 6ad85ca62eee -->
   ![“Strecken” in der Gruppe “Umgestalten” des Menübands](../images/de/stretch-02-tool.png)

<!-- src: 1b180e96cf40 -->
2. Das Teil anklicken. Sind bereits Teile ausgewählt, übernimmt das Werkzeug sie. Auf jeder Seite
   seines Rahmens erscheint ein Griff in der Farbe der Achse, und eine Trennebene durchquert das
   Teil in seiner Mitte: Dort wird das Material länger.

<!-- src: 9a363465e470 -->
   ![Der rote Griff am rechten Ende, unter dem Mauszeiger, und die Trennebene](../images/de/stretch-03-grips.png)

<!-- src: 1edc441d7c29 -->
3. Den roten Griff am Ende anklicken, das gezogen werden soll, hier das rechte, dann den
   Mauszeiger bewegen: Die Länge folgt der roten Achse, das andere Ende bleibt an seinem Platz,
   und das gestreckte Teil wird in Linien mit seiner Länge angezeigt.

<!-- src: a58c68daade9 -->
   ![Der Ablauf: der angeklickte Griff, das Ende, das dem Mauszeiger folgt, dann die Eingabe 800](../images/de/stretch-09-drag.png)
4. Die neue Länge eingeben: `800`, dann die Eingabetaste. Mit der “Messung” “Gesamt” ist das die
   Gesamtlänge; mit “Versatz” das Maß, um das das Teil länger wird.

<!-- src: 3d0b8301ca28 -->
   ![Die auf 800 gestreckte Traverse: Jedes Loch ist 50 von seinem Ende entfernt geblieben](../images/de/stretch-04-stretched.png)

<!-- src: 66ca43a3641c -->
Die Trennebenen teilen das Teil in Abschnitte. Je weiter ein Abschnitt vom festen Ende entfernt
ist, desto weiter verschiebt er sich; länger wird nur das Material, durch das eine Ebene verläuft.
Eine Ebene lässt sich durch Ziehen verschieben. Bei gehaltener Kopiertaste kommt eine Ebene hinzu,
bei gehaltener anderer Taste wird eine entfernt. Ein Griff zwischen zwei Ebenen verschiebt das
Material zwischen ihnen, die Gesamtlänge bleibt gleich.

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: 8c88326791f5 -->
Die Werte werden in die “Maße” geschrieben, ohne irgendwo zu klicken, und die
Eingabetaste übernimmt sie ([Werte eingeben](values.md)).

<!-- src: a4b9c64f9039 -->
- **Die Länge**: `800`, das “Gesamtmaß” mit der “Messung” “Gesamt”, oder das Maß, um das das Teil
  länger wird (“Versatz”), mit “Versatz”.
- **Ein Griff zwischen zwei Ebenen**: der Abstand, um den sich das Material verschiebt.
- **Direkt nach dem Strecken**: Ein anderes Maß, `700`, führt es vom vorherigen Teil aus neu aus,
  in einem einzigen Schritt zum Rückgängigmachen. Die Ausgangslänge stellt das Teil wieder her,
  wie es war. Während der Berechnung bleibt das Teil unverändert angezeigt, mit einem drehenden
  Bogen auf seinem Griff.

<!-- src: a6b0c2d92780 -->
## Die Optionen

<!-- src: 7ccc7169c6ff -->
Sie stehen in den Karten des Werkzeugs, unter dem Menüband, und bleiben von einem Mal zum
nächsten erhalten.

<!-- src: 8b1c8542a878 -->
![Die Optionen von “Strecken”, nummeriert wie unten](../images/de/stretch-05-options.png)

<!-- src: aeed4c295567 -->
1. **“Auswahl”: “Kontext”**: Ein Klick nimmt das Teil oder das Modul unter dem Mauszeiger, auf der
   Ebene des geöffneten Kontexts.
2. **“Auswahl”: “Teile”**: Ein Klick nimmt das Teil unter dem Mauszeiger, in beliebiger Tiefe;
   mehrere Teile müssen im selben Modul liegen.
3. **“Messung”: “Gesamt”**: Der Wert ist die Gesamtlänge des Teils entlang der Achse.
4. **“Messung”: “Versatz”**: Der Wert ist das Maß, um das sich die gezogene Fläche verschiebt.
5. **“Achsen”: “Modell”**: entlang der Achsen des Modells strecken.
6. **“Achsen”: “Kontext”**: entlang der Achsen des Moduls, das das Teil enthält.
7. **“Achsen”: “Instanz”**: entlang der Achsen des Teils selbst, auch wenn es gedreht ist; das ist
   die Standardeinstellung.
8. **“Zentriert”**: Beide Enden rücken um das gleiche Maß auseinander.

<!-- src: da5c542216c3 -->
Hat das Teil mehrere Instanzen, erscheint eine weitere Option, der “Umfang”: “Alle Instanzen”
streckt das Teil selbst, und alle seine Instanzen ändern sich; “Nur diese” streckt nur die
gewählten Instanzen, die zu einem eigenen Teil werden.

<!-- src: 033ee144f2c9 -->
## Die Tasten

<!-- src: ee1f0a7847f6 -->
Auf dem Mac ist die Kopiertaste Option und die andere Taste Cmd, sonst Strg und Alt.

<!-- src: 7f812786cf6c -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Wahl des Teils | Umschalt + Klick | Ein Teil hinzufügen oder entfernen; Umschalt loslassen, um fortzufahren |
| Wahl des Teils | ziehen | Rechteck: nach rechts, was es enthält; nach links, was es berührt |
| Griffe | → ← ↑ | Die rote, grüne oder blaue Achse fixieren |
| Griffe | Option gehalten | Klicken, um eine Trennebene hinzuzufügen |
| Griffe | Cmd gehalten | Eine Trennebene anklicken, um sie zu löschen |
| Griffe | eine Trennebene ziehen | Sie verschieben; bis zum Rand des Teils: sie löschen |
| Griffe, Strecken | Cmd, kurz drücken | Den “Umfang” umschalten: “Nur diese” |
| Strecken | Option | “Zentriert” umschalten |
| Strecken | Umschalt, Doppelklick | Das letzte Maß wieder übernehmen |
| Innerer Griff | Umschalt gehalten | Den Startpunkt an anderer Stelle wählen |
| Alle | Tab | Zur anderen “Messung” wechseln |
| Alle | Esc | Einen Schritt zurückgehen; am Anfang die Auswahl aufheben |
| Alle | Eingabe | Den eingegebenen Wert anwenden |

<!-- src: 70ba92152688 -->
Wird die letzte Trennebene einer Achse gelöscht, ist das Strecken entlang dieser Achse gesperrt:
Am Ende der Achse erscheint ein Vorhängeschloss; ein Klick darauf hebt die Sperre auf.

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: ffb5fe617eae -->
- In einem geöffneten Teil streckt “Strecken” Körper: die bereits ausgewählten, sonst die
  angeklickten. Esc lässt den Körper los, um einen anderen zu wählen. Um das ganze Teil mit seinen
  Trennebenen zu strecken, zuerst das Teil verlassen.
- Die Trennebenen werden mit dem Teil gespeichert: Beim nächsten Mal sind sie an derselben Stelle.
- Ein Abschnitt lässt sich nur stauchen, bis er 1 mm vor dem nächsten steht.
- “120 liegt unter der Mindestlänge von 200”: Die eingegebene Länge würde Abschnitte
  zusammendrücken.
- “120 überschreitet die maximale Stauchung von 80”: Der eingegebene “Versatz” verkürzt das Teil
  stärker, als es möglich ist.
- “Ungültige Länge: -100”: Mit der “Messung” “Gesamt” ist die eingegebene Länge negativ.
- “Gesperrt: Ein Drehkörper lässt sich nur entlang seiner Achse strecken”.
- “Kein Material liegt vollständig zwischen diesen beiden Trennebenen: Der Griff hat nichts zu verschieben”.
- Während des Streckens wird alles, was das Werkzeug betrifft, in Linien angezeigt, so wie es
  danach aussehen wird.
- Ein in Skraft gezeichneter Körper (“Quader”, “Zylinder”, “Prisma”) behält beim Strecken sein
  Profil: Mit “Profil” lässt er sich danach weiter ändern. Eine gewölbte Seite, die eine
  Trennebene durchquert, bleibt ein Kreisbogen: Entlang ihrer Sehne gestreckt, behält sie ihre
  Stichhöhe; entlang ihrer Stichhöhe wölbt sie sich entsprechend stärker. Eine Abrundung behält
  ihren Radius.

<!-- src: 95a38a117f67 -->
  ![Ein Boden mit gewölbter Seite, auf 520 gestreckt, in Linien: Der Bogen wird länger und behält seine Stichhöhe](../images/de/stretch-06-arc.png)

<!-- src: c6ba86373bc0 -->
- Das Stauchen einer gewölbten Seite hat eine Grenze: Ihre Sehne kann nicht kürzer werden als das
  Doppelte ihrer Stichhöhe, und ihre Stichhöhe kann nicht flach werden. Der Griff hält dort an,
  und ein oranger Tooltip nennt den Grund: “Über 60 hinaus würde 1 Körper sein Profil verlieren”
  (“Über 60 hinaus würden 2 Körper ihr Profil verlieren”). Eine darüber hinausgehende Länge wird
  bei der Eingabe abgelehnt.

<!-- src: 0796ec5962b4 -->
  ![Der angehaltene Griff: Darüber hinaus wäre die gewölbte Seite kein Bogen mehr](../images/de/stretch-07-limit.png)

<!-- src: 5c46c1797dd8 -->
- Durchquert eine Trennebene einen Halbkreis (das runde Ende einer Nut, einen quer liegenden
  Zylinder) oder wird schräg gestreckt, verliert der Körper sein Profil, unabhängig von der Länge.
  Der orange Tooltip sagt es schon beim Zeigen auf den Griff, vor dem Strecken: “1 Körper verliert
  sein Profil: Er lässt sich nicht mehr mit dem Werkzeug „Profil“ bearbeiten” (“2 Körper verlieren
  ihr Profil: Sie lassen sich nicht mehr mit dem Werkzeug „Profil“ bearbeiten”). Der Körper wird
  dann wie eine freie Form gestreckt: Seine Bögen werden zu Ellipsen.

<!-- src: c92a1c3ffcc8 -->
  ![Der Mauszeiger auf dem roten Griff eines Zylinders: Der Tooltip warnt](../images/de/stretch-08-warning.png)

<!-- src: 433ffd2ab6ae -->
- Die von einem Generator erzeugten Teile ([Trennen](slice.md), [Stutzen](trim.md),
  [Beplanken](paneling.md)) folgen ihrer Quelle: Wird das Modul der Platten oder ein gestutztes
  Teil gestreckt, wird die Quelle gestreckt, und die Teile werden neu erzeugt. Eine Trennebene,
  die sie nicht durchquert, verschiebt sie nur. Wird dagegen eine einzelne Platte oder ein
  einzelnes Stück ohne die anderen Teile derselben Quelle gestreckt, wird es zuerst von seinem
  Generator abgetrennt und dann wie ein Teil gestreckt; ebenso eine Platte, die in ihrer Dicke
  gezogen wird, die die Beplankung vorgibt, oder ein Stück zwischen zwei Ebenen, das entlang der
  Ebenen gezogen wird. Der orange Tooltip sagt es schon beim Zeigen auf den Griff: “1 Teil wird
  von seinem Generator abgetrennt: Es folgt seiner Quelle nicht mehr” (“2 Teile werden von ihrem
  Generator abgetrennt: Sie folgen ihrer Quelle nicht mehr”). Bereits abgetrennte Teile folgen
  ebenfalls nicht, wenn ihre Quelle gestreckt wird: Der Tooltip erinnert daran, “1 von diesem
  Generator abgetrenntes Teil folgt nicht: Es bleibt unverändert” (“2 von diesem Generator
  abgetrennte Teile folgen nicht: Sie bleiben unverändert”).

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: 9790f224ac45 -->
- [Neu ausrichten](reorient.md): die Achsen eines Teils ändern, also das, was “Strecken” verlängert.
- [Das Modellierprinzip](modelling.md): Teile, Instanzen, “Eindeutig machen”.
