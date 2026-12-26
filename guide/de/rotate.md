<!-- src: c3e047dc1c8f -->
# Drehen

<!-- src: ee9d9060b4d9 -->
“Drehen” dreht ein Teil oder ein Modul um eine Achse oder setzt eine gedrehte Kopie davon ab. Der
Winkel wird angeklickt oder eingegeben. Beim Kopieren lassen sich auch mehrere Kopien im Kreis
anordnen.

<!-- src: 2acfee25de5f -->
Der Befehl befindet sich auf der Registerkarte “Bauen” in der Gruppe “Handhaben”. Tastenkürzel: Q.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: 3e6dabbe4541 -->
1. “Drehen” wählen.

<!-- src: cdbc8e655280 -->
   ![“Drehen” in der Gruppe “Handhaben” des Menübands](../images/de/rotate-01-tool.png)

<!-- src: 2d752e22a5ce -->
2. Das Teil anklicken, das gedreht werden soll. Sind bereits Teile ausgewählt, verwendet das
   Werkzeug diese.
3. Das Drehzentrum anklicken. Der Winkelmesser legt sich auf die Fläche unter dem Mauszeiger. Mit
   den Pfeiltasten lässt sich seine Achse wählen: → ← ↑ für die rote, grüne und blaue Achse. Hier ↑
   drücken, damit das Brett beim Drehen flach liegen bleibt.

<!-- src: 8aa66b374548 -->
   ![Der Winkelmesser an der Ecke des Bretts, das sich mit der Maus dreht](../images/de/rotate-02-protractor.png)

<!-- src: 074bc56369cb -->
4. Den Ausgangspunkt des Winkels anklicken, also einen Punkt in der Richtung, ab der gemessen wird.
5. Den Winkel anklicken oder in Grad eingeben, hier `90`, und mit der Eingabetaste bestätigen. Das
   Teil dreht sich in die Richtung, in die Sie die Maus bewegt haben. Innerhalb des Winkelmessers
   rastet der Winkel alle 15° ein. Außerhalb richtet er sich nach den Punkten und Kanten, auf die
   Sie zeigen.

<!-- src: c04383e8beca -->
   ![Das Brett nach einer Vierteldrehung](../images/de/rotate-03-turned.png)

<!-- src: 441ac6dc094f -->
Sobald das Teil ausgewählt ist, erscheint der Quader, der es umschließt, gestrichelt. Seine Ecken
lassen sich als Drehzentrum anklicken. Auf der Quaderfläche unter dem Mauszeiger stehen außerdem der
Mittelpunkt, mit der Achse senkrecht zur Fläche, und vier Griffe in Form gebogener Pfeile zur
Verfügung. Ein Klick auf einen Griff führt direkt zur Eingabe des Winkels: Das Drehzentrum liegt
dann in der Mitte der Fläche und der Ausgangspunkt am Griff. Wird die Achse mit einer Pfeiltaste
fixiert, verschwinden die Griffe.

<!-- src: a2b1b43681aa -->
Das Teil bleibt ausgewählt. Um es noch einmal zu drehen, ein neues Drehzentrum anklicken. Um ein
anderes Teil zu drehen, die Auswahl mit Esc aufheben und das nächste Teil anklicken.

<!-- src: 7ef6a2c29ae3 -->
Direkt nach dem Drehen lässt sich der Winkel noch ändern; die Drehrichtung bleibt dabei gleich. Wenn
Sie nach einer Vierteldrehung zum Beispiel `45` eingeben, wird daraus eine Achteldrehung. Rückgängig
zu machen ist dabei nur ein einziger Schritt. Das ist möglich, solange Sie kein anderes Teil
auswählen und kein neues Drehzentrum anklicken.

<!-- src: ff5bcb9417dc -->
Um eine Kopie zu drehen und das Original an seinem Platz zu lassen, vor dem Festlegen des Winkels
die Kopiertaste drücken (Option auf dem Mac, sonst Strg). Wird direkt danach `5x` eingegeben,
entstehen fünf Kopien, jeweils um denselben Winkel weitergedreht. Mit `/6` werden sechs Kopien auf
den angegebenen Winkel verteilt, wobei die letzte beim vollen Winkel liegt. Um zum Beispiel sechs
Stühle um einen runden Tisch zu stellen, eine Kopie bei `60` anlegen und danach `5x` eingeben.

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: 8c88326791f5 -->
Die Werte lassen sich direkt eintippen, ohne vorher in ein Feld zu klicken. Sie erscheinen im Feld
“Maße” und werden mit der Eingabetaste bestätigt (siehe [Werte eingeben](values.md)).

<!-- src: ce8730450daf -->
- **Winkel** (“Winkel”): Zum Beispiel `90`, in Grad. Gedreht wird in die Richtung, in die Sie die
  Maus vom Ausgangspunkt aus bewegt haben, mit `-90` in die Gegenrichtung. Auch über eine halbe
  Drehung hinaus folgt der angezeigte Winkel der Maus: `200°`, nicht `-160°`. Solange die Maus noch
  nicht bewegt wurde, wird gegen den Uhrzeigersinn um die Achse gedreht.
- **Nach dem Drehen** (“Winkel”): Ein neuer Winkel ersetzt den vorherigen, in derselben
  Drehrichtung.
- **Nach dem Kopieren**: Ein neuer Winkel ersetzt den vorherigen. `5x` ergibt fünf Kopien im
  gleichen Winkelabstand, `/6` verteilt sechs Kopien auf den Winkel.

<!-- src: a6b0c2d92780 -->
## Optionen

<!-- src: 69e0e9e952d1 -->
Die Optionen befinden sich in den Karten des Werkzeugs unter dem Menüband.

<!-- src: 574ece9be905 -->
![Die Optionen von “Drehen”, nummeriert wie unten](../images/de/rotate-04-options.png)

<!-- src: d3d6672b3fef -->
1. **“Auswahl”: “Kontext”**: Ein Klick wählt das Teil oder das Modul unter dem Mauszeiger aus, und
   zwar auf der Ebene des geöffneten Kontexts.
2. **“Auswahl”: “Teile”**: Ein Klick wählt das Teil unter dem Mauszeiger aus, egal wie tief es
   verschachtelt ist. Die Module, in denen es liegt, werden dabei nicht geöffnet.
3. **“Kopieren”**: Statt des Teils selbst wird eine Kopie gedreht. Die Kopiertaste schaltet die
   Option ein und aus.

<!-- src: 033ee144f2c9 -->
## Tasten

<!-- src: a48435575e3a -->
Die Kopiertaste ist auf dem Mac Option, sonst Strg.

<!-- src: 83810180d4aa -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Teil auswählen | Umschalt + Klick | Teil zur Auswahl hinzufügen oder daraus entfernen; zum Fortfahren Umschalt loslassen |
| Teil auswählen | Ziehen | Auswahlrechteck: nach rechts alles, was es enthält; nach links alles, was es berührt |
| Alle | Tab | Zwischen “Kontext” und “Teile” wechseln |
| Drehzentrum | → ← ↑ | Um die rote, grüne oder blaue Achse drehen |
| Drehzentrum, Winkel | Option | “Kopieren” ein- oder ausschalten |
| Alle | Esc | Zurück zum Drehzentrum; beim Drehzentrum die Auswahl aufheben |
| Alle | Eingabe | Eingegebenen Wert übernehmen |

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: 373f64f9331b -->
- Wird keine Pfeiltaste gedrückt, steht die Drehachse senkrecht auf der Fläche, auf der das
  Drehzentrum gewählt wird.
- “Für den Ausgangspunkt des Winkels weiter von der Mitte entfernt klicken”: Der angeklickte
  Ausgangspunkt liegt genau auf dem Drehzentrum. Die Ausgangsrichtung lässt sich nur mit einem Punkt
  festlegen, der daneben liegt.
- Nach dem Drehen bleibt das Teil ausgewählt, sodass Sie direkt weiterarbeiten können. Nach dem
  Kopieren wird die Auswahl aufgehoben.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: fb10ec3bdd8a -->
- [Verschieben](move.md): Teile verschieben statt drehen.
- [Spiegeln](flip.md): Teile spiegeln statt drehen.
- [Neu ausrichten](reorient.md): die Achsen eines Teils ändern, ohne es zu bewegen.
- [Werte eingeben](values.md): Einheiten, Berechnungen, Listen.
