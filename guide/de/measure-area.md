<!-- src: dca1e316f595 -->
# Flächeninhalt messen

<!-- src: dbc36f23192d -->
“Flächeninhalt messen” gibt den Flächeninhalt einer Fläche, mehrerer Flächen oder ganzer Teile an. So
lässt sich zum Beispiel ermitteln, wie viel Fläche zu lackieren ist.

<!-- src: da8ad8d3d479 -->
Der Befehl befindet sich auf der Registerkarte “Prüfen” in der Gruppe “Messen”.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: 7f0523c4e9c3 -->
1. “Flächeninhalt messen” wählen.

<!-- src: 8978dbdf1753 -->
   ![“Flächeninhalt messen” in der Gruppe “Messen” des Menübands](../images/de/measure-area-01-tool.png)

<!-- src: ac3fc00bcc4a -->
2. Eine Fläche anklicken. Sie wird magenta, und ihr Flächeninhalt wird angezeigt.

<!-- src: f4e177887541 -->
   ![Der Flächeninhalt der Oberseite einer Tischplatte](../images/de/measure-area-02-face.png)

<!-- src: 70749e40244f -->
3. Bei gedrückter Umschalttaste eine weitere Fläche anklicken, um sie hinzuzufügen. Angezeigt wird dann nur
   die Summe mit der Anzahl der Flächen.

<!-- src: a224c26f6d05 -->
   ![Der gesamte Flächeninhalt von zwei Flächen](../images/de/measure-area-03-total.png)

<!-- src: 2cd05030bb64 -->
Sie können auch mit gedrückter Maustaste über die Flächen ziehen. Gemessen werden alle Flächen, über die
sich die Maus bewegt.

<!-- src: b6e512851d90 -->
Die Messung bleibt sichtbar, bis Sie mit dem nächsten Klick eine neue beginnen oder Esc drücken. Dem
Modell wird nichts hinzugefügt.

<!-- src: 109b22f7869a -->
### Flächeninhalt ganzer Teile

<!-- src: 33e843cdb13e -->
Bei der Option “Auswahl” die Einstellung “Teile” oder “Kontext” wählen. Ein Klick misst dann alle Flächen
des Teils oder des Moduls. Mit einem Rechteck lassen sich mehrere Teile erfassen. Bereits ausgewählte
Teile werden sofort gemessen.

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: 6f73ae45913f -->
Bei “Flächeninhalt messen” lassen sich keine Werte eingeben.

<!-- src: a6b0c2d92780 -->
## Optionen

<!-- src: 7a3932947a80 -->
Die Option befindet sich unter dem Menüband.

<!-- src: ca0f28016a78 -->
![Die Option “Auswahl” von “Flächeninhalt messen”, nummeriert wie in der Liste unten](../images/de/measure-area-04-options.png)

<!-- src: a02512f9bbee -->
1. **“Auswahl”: “Kontext”**: Ein Klick misst das Teil oder Modul unter dem Mauszeiger, auf der Ebene des
   geöffneten Kontexts. In einem geöffneten Teil misst er einen seiner Körper.
2. **“Auswahl”: “Teile”**: Ein Klick misst das Teil unter dem Mauszeiger, egal wie tief es verschachtelt
   ist.
3. **“Auswahl”: “Flächen”**: Ein Klick misst die Fläche unter dem Mauszeiger. Das ist die
   Standardeinstellung. Sie ändert nichts an der “Auswahl” der anderen Werkzeuge.

<!-- src: 033ee144f2c9 -->
## Tasten

<!-- src: f0ee323e0086 -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Alle | Tab | Von “Kontext” zu “Teile” und dann zu “Flächen” wechseln |
| Auswählen | Umschalt + Klick | Zur Messung hinzufügen oder daraus entfernen |
| Flächen auswählen | Ziehen | Die überquerten Flächen messen, mit Umschalt hinzufügen oder entfernen |
| Teile auswählen | Ziehen | Rechteck aufziehen: Nach rechts werden alle Teile erfasst, die vollständig darin liegen, nach links alle, die es berührt |
| Ziehen | Esc | Abbrechen und zur vorherigen Messung zurückkehren |
| Messung angezeigt | Esc | Messung ausblenden |

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: 19141657dc33 -->
- Der Flächeninhalt eines Teils umfasst alle seine Flächen, auch die, die ein anderes Teil berühren.
- Ausgeblendete Teile werden nicht mitgezählt.
- Beim Verlassen des Werkzeugs wird die Auswahl der damit gewählten Teile aufgehoben.
- “Messung läuft”: Bei einem großen Modell dauert die Berechnung etwas. Das Ergebnis erscheint, sobald es
  vorliegt.
- “Die Messung ist fehlgeschlagen”: Skraft konnte eines der Elemente nicht messen. Eine Teilsumme wird
  nicht angegeben.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: fac301156988 -->
- [Länge messen](measure-length.md): eine Kante oder der Umfang einer Fläche.
- [Volumen messen](measure-volume.md): Volumen und Masse eines Teils.
- [Die Stückliste](parts.md): die Plattenflächen, die zu kaufen sind.
