<!-- src: 72a90f56e581 -->
# Verjüngen

<!-- src: 43e60001d485 -->
“Verjüngen” neigt Flächen eines Teils, während die Kontur einer festen Fläche unverändert bleibt. So
entstehen zum Beispiel die Seiten einer Gussform oder eines Teils, das sich aus der Form lösen muss,
oder eine Tischplatte, die nach unten schmaler wird.

<!-- src: 8a8b2ab63116 -->
Der Befehl befindet sich auf der Registerkarte “Bauen” im Menü ▾ der Gruppe “Umgestalten”. Ein
Tastenkürzel ist standardmäßig nicht belegt.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: 1c1eef380887 -->
1. Auf den Namen der Gruppe “Umgestalten” klicken, um ihr Menü zu öffnen, und “Verjüngen” wählen.
   Mit der Pinnnadel daneben lässt sich das Werkzeug zu den Schaltflächen der Gruppe hinzufügen.

<!-- src: 9d6eb9d3c766 -->
   ![“Verjüngen” im Menü der Gruppe “Umgestalten” des Menübands](../images/de/taper-01-tool.png)

<!-- src: 5b2a42a4c643 -->
2. Die feste Fläche anklicken. Sie muss eben sein und behält ihre Kontur. Die Neigung beginnt an
   dieser Fläche, und ein Pfeil zeigt, in welche Richtung. Ein Doppelklick wählt zugleich alle
   angrenzenden Flächen aus, sodass Sie nur noch bestätigen müssen.
3. Das Teil erscheint nun als Drahtmodell. Jede Fläche, die sich neigen lässt, hat einen Punkt, die
   feste Fläche einen magentafarbenen. Die Punkte der Flächen anklicken, die geneigt werden sollen,
   oder von einem Punkt zum anderen ziehen, um mehrere auszuwählen. Ein Doppelklick auf einen Punkt
   wählt alle Flächen aus, die an die feste Fläche grenzen.

<!-- src: b8df062caf76 -->
   ![Die Oberseite des Blocks als feste Fläche, die vier über ihre Punkte ausgewählten Seiten und die Vorschau](../images/de/taper-02-faces.png)

<!-- src: 42ca2c84d486 -->
4. Den Einzug eingeben, hier `3`, und mit der Eingabetaste bestätigen. Das Ergebnis ist als Vorschau
   zu sehen, bevor es angewendet wird. Alternativ den blauen Punkt am Fuß einer Fläche ziehen, also
   an dem Ende, das am weitesten von der festen Fläche entfernt ist. Die Neigung folgt der Maus.

<!-- src: 1bdfa16a11fb -->
   ![Der blaue Punkt am Fuß der vorderen Fläche bei einem Einzug von 3 mm](../images/de/taper-05-grip.png)

<!-- src: 0cf38309c2fc -->
5. Die Verjüngung mit der Eingabetaste anwenden.

<!-- src: 33df7ea30890 -->
   ![Der Block mit verjüngten Seiten, am Fuß um 3 mm eingezogen](../images/de/taper-03-tapered.png)

<!-- src: 8c95a4103301 -->
Alle ausgewählten Flächen müssen zum selben Körper gehören. Während der Auswahl sind der Umriss der
festen Fläche, ihr Punkt und der Pfeil, der von ihr ausgeht, magentafarben. Die Punkte der
ausgewählten Flächen sind blau, die übrigen grau. Ein Klick auf den magentafarbenen Punkt hebt die
Auswahl der festen Fläche und der zu neigenden Flächen auf, sodass Sie eine andere feste Fläche
wählen können.

<!-- src: fbd7b5b0b2a7 -->
### Winkel oder Einzug

<!-- src: a0e1e7f69036 -->
Die Neigung lässt sich auf zwei Arten angeben, die Sie mit der Option “Messung” wählen:

<!-- src: ae2164993943 -->
- **Der Einzug** (Standard) gibt an, wie weit die Flächen an dem Ende einrücken, das am weitesten
  von der festen Fläche entfernt ist. Dieser Wert bleibt erhalten: Wird das Teil in der Höhe
  gestreckt, wird der Winkel kleiner, und der Einzug am Fuß bleibt gleich.
- **Der Winkel** gibt an, wie stark die Flächen geneigt sind. Dieser Wert bleibt erhalten: Wird das
  Teil in der Höhe gestreckt, wird der Einzug größer, bis die Flächen aufeinandertreffen.

<!-- src: 45e2f61c764f -->
Beim Wechsel zwischen beiden ändert sich die Neigung nicht, denn der Wert wird anhand der Höhe der
Flächen umgerechnet.

<!-- src: 62e17d9669b1 -->
### Maximale Neigung

<!-- src: 260b0175bba2 -->
Sobald die Flächen ausgewählt sind, steht hinter dem Wert die stärkste mögliche Neigung, zum
Beispiel “max. 100”. Bei einer noch stärkeren Neigung würden die Flächen aufeinandertreffen. Ein
Klick auf die Angabe übernimmt sie. Beim Einzug entspricht sie oft der halben Breite: Die Flächen
treffen sich dann in einer Kante.

<!-- src: 31d6538eb079 -->
### Der blaue Punkt

<!-- src: 78d487597a2c -->
Der blaue Punkt am Fuß der Fläche unter dem Mauszeiger macht die Neigung sichtbar. Beim Winkel
erscheint ein Bogen zwischen der ursprünglichen und der geneigten Lage der Fläche. Beim Einzug steht
der Wert auf der Linie vom Fuß der Fläche zum Punkt oder, wenn die Linie zu kurz ist, direkt hinter
dem Punkt. Um die Neigung zu ändern, ziehen Sie den Punkt:

<!-- src: 304f1bc283d6 -->
- Er bewegt sich in Schritten von 0,5° oder 1 mm. Wie die Griffe von “Strecken” rastet er auch an
  einem Eckpunkt, einem Punkt, einem Schnittpunkt, einer Kante oder einer Fläche eines anderen Teils
  ein.
- Bei der stärksten möglichen Neigung hält er an und wird zum Halbkreis.
- Wird beim Ziehen ein Wert eingegeben, gilt dieser Wert, und das Ziehen ist beendet. Esc stellt die
  vorherige Neigung wieder her.

<!-- src: c833ff3420b2 -->
### Verjüngung nachträglich ändern

<!-- src: 02dbb361897a -->
Die Verjüngung lässt sich später ändern. Öffnen Sie dazu das Teil: In den Elementinfos der
Verjüngung können Sie den Winkel oder den Einzug ändern oder über “Bearbeiten” andere Flächen
auswählen. Ein Doppelklick auf die Verjüngung bietet außerdem “Verjüngung bearbeiten” an sowie
“Körper … bearbeiten”, um an den geneigten Körper selbst zu gelangen. Während der Bearbeitung genügt
ein Klick ins Leere außerhalb des gestrichelten Rahmens, um die Verjüngung zu bestätigen und zu
schließen.

<!-- src: af389ccb4df8 -->
Sollen die Flächen wieder gerade werden, das Teil öffnen, mit der rechten Maustaste auf die
Verjüngung klicken und “Verjüngung entfernen” wählen. Der Körper erhält in allen seinen Instanzen im
Teil seine vorherige Form zurück.

<!-- src: 3b946ccce566 -->
Ist eine Verjüngung über ihren Winkel festgelegt, kann sie beim Strecken des Teils zu steil werden.
Sie wird dann als fehlerhaft angezeigt, und ihre Elementinfos schlagen die stärkste mögliche Neigung
vor: “20,5° übernehmen”.

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: 4bff4a3a9118 -->
- **Einzug** (“Einzug”), zum Beispiel `3`, oder **Winkel** (“Winkel”), zum Beispiel `3` für 3 Grad,
  je nach gewählter Messung. Der Wert lässt sich jederzeit eingeben, während Sie die Flächen
  auswählen (siehe [Werte eingeben](values.md)). Bei einem positiven Wert laufen die Flächen mit
  zunehmender Entfernung von der festen Fläche zusammen, bei einem negativen laufen sie auseinander.
  Der Wert wird mit seinem Vorzeichen angezeigt (`-40` bei auseinanderlaufenden Flächen). Geben Sie
  ihn genau so wieder ein, ergibt sich dieselbe Neigung.

<!-- src: a6b0c2d92780 -->
## Optionen

<!-- src: 60948aeedbe1 -->
Die Optionen befinden sich in der Karte des Werkzeugs unter dem Menüband. Die Einstellungen bleiben
für die nächste Verwendung gespeichert.

<!-- src: 6323ebca45d4 -->
![Die Optionen von “Verjüngen”, nummeriert wie in der folgenden Liste](../images/de/taper-04-options.png)

<!-- src: a831e1f6eca4 -->
1. **“Messung”: Winkel**: Die Neigung wird über den Winkel angegeben, und dieser bleibt erhalten.
2. **“Messung”: Einzug**: Die Neigung wird über den Einzug am Fuß der Flächen angegeben, und dieser
   bleibt erhalten.
3. **“Einzug”** (oder **“Winkel”**): Der Wert der Neigung. `×` setzt ihn auf 2 mm (oder 3°) zurück.
4. **“max. 35°”**, zum Beispiel: Die stärkste mögliche Neigung. Ein Klick übernimmt sie.

<!-- src: 9c814576de4b -->
Hat das Teil mehrere Instanzen, legt der **“Umfang”** fest, welche sich ändern. “Alle Instanzen”
(Standard) verjüngt das Teil selbst. “Nur diese” ändert nur die angeklickte Instanz, die dadurch zu
einem eigenen Teil wird. In einem geöffneten Teil gilt der “Umfang”, der in der linken Karte für
dieses Teil eingestellt ist.

<!-- src: 033ee144f2c9 -->
## Tasten

<!-- src: f727f17f62bf -->
Die andere Taste ist auf dem Mac Cmd, sonst Alt.

<!-- src: 9aebdc1281cd -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Feste Fläche auswählen | Klick | Die feste Fläche auswählen |
| Feste Fläche auswählen | Doppelklick | Die feste Fläche und alle angrenzenden Flächen auswählen |
| Flächen auswählen | Klick auf einen Punkt | Die Fläche auswählen oder, wenn sie bereits ausgewählt ist, entfernen |
| Flächen auswählen | Über die Punkte ziehen | Die Flächen auswählen oder, wenn die erste bereits ausgewählt ist, entfernen |
| Flächen auswählen | Doppelklick auf einen Punkt | Alle Flächen auswählen, die an die feste Fläche grenzen |
| Flächen auswählen | Klick auf den magentafarbenen Punkt | Die Auswahl der festen Fläche und der zu neigenden Flächen aufheben, um eine andere feste Fläche zu wählen |
| Flächen auswählen | Den blauen Punkt ziehen oder anklicken und bewegen | Die Neigung mit der Maus ändern |
| Blauen Punkt ziehen | Esc | Die vorherige Neigung wiederherstellen |
| Flächen auswählen | Tab | Zwischen Winkel und Einzug wechseln |
| Flächen auswählen | Cmd kurz drücken | Den “Umfang” auf “Nur diese” umschalten und zurück |
| Flächen auswählen | Eingabe | Die Verjüngung anwenden |
| Flächen auswählen | Esc | Die Auswahl der zu neigenden Flächen aufheben, danach die der festen Fläche |

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: b8ca20d5c030 -->
- “Die feste Fläche muss eben sein”: Eine gekrümmte Fläche kann nicht als feste Fläche dienen.
- Nur Flächen, die rechtwinklig zur festen Fläche stehen, haben einen Punkt. Bei einer bereits
  geneigten Fläche, etwa dem Mantel eines Kegels, fehlt er, weil sich Winkel nicht addieren lassen.
- “zu steil: höchstens 36,8°, das sind 29,9 mm Einzug”: Eine Neigung, bei der die Flächen
  aufeinandertreffen würden, wird abgelehnt. Die Meldung nennt die stärkste mögliche Neigung.
- “Mit Boden verknüpfte Bearbeitung: Ihre Flächen folgen Boden; lösen Sie die Verknüpfung, um sie zu
  ändern”: Diese Meldung erscheint bei einer verknüpften Bearbeitung, die mit “Einprägen” erstellt
  wurde. Ihre Flächen richten sich nach dem Teil, von dem sie stammt.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: 0e5e6fc30eb3 -->
- [Anfasen](chamfer.md): eine Kante schräg abschneiden, statt eine Fläche zu neigen.
- [Abrunden](round.md): eine Kante abrunden.
- [Strecken](stretch.md): ein Teil verlängern. Eine über den Einzug festgelegte Verjüngung passt
  sich dabei an.
- [Das Modellierprinzip](modelling.md): die Volumenkörper, aus denen ein Teil besteht.
