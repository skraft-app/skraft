<!-- src: dd7f4030d5ea -->
# Volumen messen

<!-- src: 07df35ca91c0 -->
“Volumen messen” gibt das Volumen eines Teils, eines Moduls oder mehrerer Teile an. Haben ihre Materialien
eine Dichte, wird auch die Masse angegeben.

<!-- src: da8ad8d3d479 -->
Der Befehl befindet sich auf der Registerkarte “Prüfen” in der Gruppe “Messen”.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: e34e0b9681fa -->
1. “Volumen messen” wählen.

<!-- src: 5722e0dd2e92 -->
   ![“Volumen messen” in der Gruppe “Messen” des Menübands](../images/de/measure-volume-01-tool.png)

<!-- src: 670519d69248 -->
2. Ein Teil oder ein Modul anklicken. Es wird blau, und sein Volumen wird angezeigt.

<!-- src: da7829c2d71c -->
   ![Das Volumen einer Tischplatte](../images/de/measure-volume-02-part.png)

<!-- src: 6f02cca124e9 -->
3. Bei gedrückter Umschalttaste ein weiteres Teil anklicken, um es hinzuzufügen. Angezeigt wird dann nur
   die Summe mit der Anzahl der Teile.

<!-- src: b66abc0a8138 -->
   ![Das Gesamtvolumen von zwei Teilen](../images/de/measure-volume-03-total.png)

<!-- src: 36c7528a5a3d -->
Mit einem Rechteck lassen sich mehrere Teile auf einmal erfassen. Teile, die beim Wählen des Werkzeugs
bereits ausgewählt sind, werden sofort gemessen.

<!-- src: b6e512851d90 -->
Die Messung bleibt sichtbar, bis Sie mit dem nächsten Klick eine neue beginnen oder Esc drücken. Dem
Modell wird nichts hinzugefügt.

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: 1d3bcbd30d90 -->
Bei “Volumen messen” lassen sich keine Werte eingeben.

<!-- src: a6b0c2d92780 -->
## Optionen

<!-- src: 1cee09e91a88 -->
Die Option befindet sich unter dem Menüband und bleibt für die nächste Verwendung gespeichert. Sie gilt
für alle Werkzeuge, mit denen sich etwas auswählen lässt.

<!-- src: 01ce291607ae -->
![Die Option “Auswahl” von “Volumen messen”, nummeriert wie in der Liste unten](../images/de/measure-volume-04-options.png)

<!-- src: 1261f270508f -->
1. **“Auswahl”: “Kontext”**: Ein Klick misst das Teil oder Modul unter dem Mauszeiger, auf der Ebene des
   geöffneten Kontexts.
2. **“Auswahl”: “Teile”**: Ein Klick misst das Teil unter dem Mauszeiger, egal wie tief es verschachtelt
   ist.

<!-- src: 1b991a2bc94c -->
In einem geöffneten Teil ist die Option nicht vorhanden. Ein Klick misst dort einen seiner Körper.

<!-- src: 033ee144f2c9 -->
## Tasten

<!-- src: e68e707f2c14 -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Alle | Tab | Zwischen “Kontext” und “Teile” wechseln |
| Auswählen | Umschalt + Klick | Zur Messung hinzufügen oder daraus entfernen |
| Auswählen | Ziehen | Rechteck aufziehen: Nach rechts werden alle Teile erfasst, die vollständig darin liegen, nach links alle, die es berührt |
| Messung angezeigt | Esc | Messung ausblenden |

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: 1aa8db912446 -->
- Die Masse wird angezeigt, wenn alle gemessenen Teile ein Material mit einer [Dichte](materials.md) haben.
- Auch die “Elementinfos” geben Volumen und Masse des ausgewählten Teils oder Moduls an.
- Ausgeblendete Teile werden nicht mitgezählt.
- Beim Verlassen des Werkzeugs wird die Auswahl der damit gewählten Teile aufgehoben.
- “Messung läuft”: Bei einem großen Modell dauert die Berechnung etwas. Das Ergebnis erscheint, sobald es
  vorliegt.
- “Die Messung ist fehlgeschlagen”: Skraft konnte eines der Teile nicht messen. Eine Teilsumme wird nicht
  angegeben.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: adc3eda0bc9f -->
- [Flächeninhalt messen](measure-area.md): der Flächeninhalt einer Fläche oder eines Teils.
- [Die Materialien](materials.md): die Dichte eines Materials festlegen.
