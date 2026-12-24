<!-- src: c3e047dc1c8f -->
# Drehen

<!-- src: ee9d9060b4d9 -->
“Drehen” dreht ein Teil oder ein Modul um eine Achse, um einen angeklickten oder eingegebenen
Winkel, oder setzt eine gedrehte Kopie davon ab. Beim Kopieren lassen sich auch mehrere im Kreis
anordnen.

<!-- src: 2acfee25de5f -->
Wo: Registerkarte “Bauen”, Gruppe “Handhaben”. Tastenkürzel: Q.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: 3e6dabbe4541 -->
1. “Drehen” wählen.

<!-- src: cdbc8e655280 -->
   ![“Drehen” in der Gruppe “Handhaben” des Menübands](../images/de/rotate-01-tool.png)

<!-- src: 2d752e22a5ce -->
2. Das zu drehende Teil anklicken. Sind bereits Teile ausgewählt, nimmt das Werkzeug diese.
3. Das Drehzentrum anklicken. Der Winkelmesser legt sich auf die anvisierte Fläche; die Pfeiltasten
   wählen seine Achse: → ← ↑ für die rote, grüne und blaue Achse. Hier ↑, um flach zu drehen.

<!-- src: 8aa66b374548 -->
   ![Der Winkelmesser an der Ecke des Bretts: Das Brett dreht sich mit der Maus](../images/de/rotate-02-protractor.png)

<!-- src: 074bc56369cb -->
4. Den Ausgangspunkt des Winkels anklicken: einen Punkt in der Richtung, von der aus gedreht wird.
5. Den Winkel anklicken oder in Grad eingeben: `90`, dann die Eingabetaste. Das Teil dreht sich in
   die Richtung, in die sich die Maus gedreht hat. Im Winkelmesser rastet der Winkel alle 15° ein;
   außerhalb folgt er den anvisierten Punkten und Kanten.

<!-- src: c04383e8beca -->
   ![Das um eine Vierteldrehung gedrehte Brett](../images/de/rotate-03-turned.png)

<!-- src: 441ac6dc094f -->
Sobald das Teil gewählt ist, erscheint sein Quader gestrichelt. Dessen Ecken lassen sich als Zentrum
wählen. Die Quaderfläche unter der Maus bietet ihren Mittelpunkt an, mit der Achse senkrecht zur
Fläche, sowie vier Griffe in Form gebogener Pfeile: Ein Klick auf einen davon führt direkt zum
Winkel, mit dem Zentrum in der Flächenmitte und dem Ausgangspunkt am Griff. Eine Pfeiltaste, die die
Achse fixiert, blendet die Griffe aus.

<!-- src: a2b1b43681aa -->
Das Teil bleibt ausgewählt: Ein neuer Klick ist ein neues Zentrum, um es weiter zu drehen. Esc lässt
es los, und das Werkzeug wartet auf ein anderes Teil.

<!-- src: 7ef6a2c29ae3 -->
Direkt danach führt ein anderer eingegebener Winkel die Drehung an ihrer Stelle neu aus, in
derselben Richtung: `45` nach einer Vierteldrehung ergibt eine Achteldrehung, in einem einzigen
Schritt zum Rückgängigmachen. Das gilt, solange kein anderes Teil ausgewählt und kein neues Zentrum
angeklickt wird.

<!-- src: ff5bcb9417dc -->
Um eine Kopie zu drehen, während das Original an seinem Platz bleibt, vor dem Winkel die Kopiertaste
drücken (Option auf dem Mac, sonst Strg). Direkt danach erzeugt `5x` fünf Kopien im selben Winkel,
und `/6` verteilt sechs Kopien auf den angegebenen Winkel, die letzte beim vollen Winkel. Sechs
Stühle um einen runden Tisch: eine Kopie bei `60`, dann `5x`.

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: 8c88326791f5 -->
Die Werte werden in die “Maße” geschrieben, ohne irgendwo zu klicken, und die
Eingabetaste übernimmt sie ([Werte eingeben](values.md)).

<!-- src: ce8730450daf -->
- **Der Winkel** (“Winkel”): `90`, in Grad, in der Richtung, in die sich die Maus vom Ausgangspunkt
  aus gedreht hat; `-90` dreht in die andere Richtung. Der angezeigte Winkel folgt der Maus über die
  halbe Drehung hinaus: `200°`, nicht `-160°`. Bevor sich die Maus gedreht hat, gilt die Richtung
  gegen den Uhrzeigersinn um die Achse.
- **Nach einer Drehung** (“Winkel”): Ein anderer Winkel führt die Drehung neu aus, in derselben
  Richtung.
- **Nach einer Kopie**: Ein anderer Winkel erzeugt die Kopie neu, `5x` erzeugt fünf im selben
  Winkel, `/6` sechs Kopien auf den Winkel verteilt.

<!-- src: a6b0c2d92780 -->
## Die Optionen

<!-- src: 69e0e9e952d1 -->
Sie stehen in den Karten des Werkzeugs, unter dem Menüband.

<!-- src: 574ece9be905 -->
![Die Optionen von “Drehen”, nummeriert wie unten](../images/de/rotate-04-options.png)

<!-- src: d3d6672b3fef -->
1. **“Auswahl”: “Kontext”**: Ein Klick nimmt das Teil oder das Modul unter dem Mauszeiger, auf der
   Ebene des geöffneten Kontexts.
2. **“Auswahl”: “Teile”**: Ein Klick nimmt das Teil unter dem Mauszeiger, in beliebiger Tiefe, ohne
   seine Module zu öffnen.
3. **“Kopieren”**: eine Kopie statt des Teils drehen. Die Kopiertaste schaltet die Option um.

<!-- src: 033ee144f2c9 -->
## Die Tasten

<!-- src: a48435575e3a -->
Auf dem Mac ist die Kopiertaste Option, sonst Strg.

<!-- src: 83810180d4aa -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Wahl des Teils | Umschalt + Klick | Ein Teil hinzufügen oder entfernen; zum Fortfahren Umschalt loslassen |
| Wahl des Teils | Ziehen | Rechteck: nach rechts, was es enthält; nach links, was es berührt |
| Alle | Tab | Von “Kontext” zu “Teile” wechseln und zurück |
| Zentrum | → ← ↑ | Um die rote, grüne oder blaue Achse drehen |
| Zentrum, Winkel | Option | “Kopieren” umschalten |
| Alle | Esc | Zurück zum Zentrum; beim Zentrum die Auswahl loslassen |
| Alle | Eingabe | Den eingegebenen Wert übernehmen |

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: 373f64f9331b -->
- Ohne Pfeiltaste steht die Drehachse senkrecht auf der Fläche, die mit dem Zentrum anvisiert wird.
- “Für den Ausgangspunkt des Winkels weiter von der Mitte entfernt klicken”: Der angeklickte
  Ausgangspunkt liegt auf dem Zentrum; für die Ausgangsrichtung ist ein Punkt daneben nötig.
- Nach dem Drehen bleibt das Teil für weitere Drehungen ausgewählt; nach dem Kopieren wird die
  Auswahl losgelassen.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: fb10ec3bdd8a -->
- [Verschieben](move.md): verschieben statt drehen.
- [Spiegeln](flip.md): spiegeln statt drehen.
- [Neu ausrichten](reorient.md): die Achsen eines Teils ändern, ohne es zu bewegen.
- [Werte eingeben](values.md): Einheiten, Berechnungen, Listen.
