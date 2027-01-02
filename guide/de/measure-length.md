<!-- src: 1f26a3716096 -->
# Länge messen

<!-- src: e56bafa4a21f -->
“Länge messen” gibt die Länge einer geraden oder gekrümmten Kante, die Gesamtlänge mehrerer Kanten oder
den Umfang einer Fläche an. Für den Abstand zwischen zwei Punkten [Abstand messen](measure.md) verwenden.

<!-- src: da8ad8d3d479 -->
Der Befehl befindet sich auf der Registerkarte “Prüfen” in der Gruppe “Messen”.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: 9b8bafe4d397 -->
1. “Länge messen” wählen.

<!-- src: dbdc2a6ac31f -->
   ![“Länge messen” in der Gruppe “Messen” des Menübands](../images/de/measure-length-01-tool.png)

<!-- src: 60d883fbe3f8 -->
2. Eine Kante anklicken. Sie wird magenta, und ihre Länge wird angezeigt. Kanten, die sie ohne Knick
   fortsetzen, werden mitgemessen: hier die Vorderkante der Tischplatte, ihre beiden Abrundungen und ihre
   Seiten.

<!-- src: c52c39cde116 -->
   ![Die Länge der abgerundeten Kante einer Tischplatte](../images/de/measure-length-02-edge.png)

<!-- src: 6424bdd43961 -->
3. Für einen Umfang die Fläche anklicken, und zwar nicht zu nah an ihren Kanten. Gemessen wird die ganze
   Kontur, auch die der Löcher.

<!-- src: d10c01cc20a2 -->
   ![Der Umfang der Oberseite der Tischplatte](../images/de/measure-length-03-perimeter.png)

<!-- src: b6e512851d90 -->
Die Messung bleibt sichtbar, bis Sie mit dem nächsten Klick eine neue beginnen oder Esc drücken. Dem
Modell wird nichts hinzugefügt.

<!-- src: 8e7c3725b98b -->
### Mehrere Kanten addieren

<!-- src: 22e276b845a3 -->
Ein Klick bei gedrückter Umschalttaste fügt eine Kante oder die Kontur einer Fläche hinzu, ein zweiter
entfernt sie wieder. Angezeigt wird nur die Summe mit der Anzahl der Kanten.

<!-- src: 3d1d7cfab909 -->
Sie können auch mit gedrückter Maustaste ziehen. Gemessen werden alle Kanten, die die Maus überquert.

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: 5f677fe9e009 -->
Bei “Länge messen” lassen sich keine Werte eingeben.

<!-- src: a6b0c2d92780 -->
## Optionen

<!-- src: 2c78ed6c7092 -->
“Länge messen” hat keine Optionen.

<!-- src: 033ee144f2c9 -->
## Tasten

<!-- src: 1a9d0ac04bd0 -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Kante oder Fläche auswählen | Umschalt + Klick | Zur Messung hinzufügen oder daraus entfernen |
| Kante oder Fläche auswählen | Ziehen | Die überquerten Kanten messen |
| Ziehen | Umschalt zu Beginn | Die überquerten Kanten hinzufügen oder, wenn die erste schon gemessen war, entfernen |
| Ziehen | Esc | Abbrechen und zur vorherigen Messung zurückkehren |
| Messung angezeigt | Esc | Messung ausblenden |

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: 7c911b793a5a -->
- Die Länge wird in der Einheit des Modells angegeben, ab 1 m zusätzlich in Metern.
- Eine Kante zählt nur einmal, auch wenn sie zwischen zwei gemeinsam gemessenen Flächen liegt. Die Summe ist
  die Länge von allem, was magenta dargestellt ist.
- Eine Kante, die in eine Abrundung übergeht, wird immer zusammen mit ihr gemessen.
- “Messung läuft”: Bei einer komplexen Form dauert die Berechnung etwas. Das Ergebnis erscheint, sobald es
  vorliegt.
- “Die Messung ist fehlgeschlagen”: Skraft konnte eine der Kanten nicht messen.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: b3c59620b4ab -->
- [Abstand messen](measure.md): von einem Punkt zum anderen, dazu Hilfslinien.
- [Flächeninhalt messen](measure-area.md): der Flächeninhalt einer Fläche oder eines Teils.
