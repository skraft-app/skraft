<!-- src: 6ad1f7a6b137 -->
# Verteilen

<!-- src: 71e97e2d4176 -->
“Verteilen” ordnet Kopien gleichmäßig zwischen zwei Punkten an, zum Beispiel Stäbe zwischen zwei
Pfosten oder Regalböden zwischen Unterboden und Oberboden. Das Teil selbst rückt an die erste
Stelle, seine Kopien folgen an den weiteren Stellen.

<!-- src: f97580651b9e -->
Der Befehl befindet sich auf der Registerkarte “Bauen” in der Gruppe “Handhaben”. Ein Tastenkürzel
ist standardmäßig nicht belegt.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: 915024cd30e8 -->
1. “Verteilen” wählen.

<!-- src: 6c208cf27932 -->
   ![“Verteilen” in der Gruppe “Handhaben” des Menübands](../images/de/distribute-01-tool.png)

<!-- src: 09e5157f912e -->
2. Das Teil anklicken, das verteilt werden soll. Sind bereits Teile ausgewählt, verwendet das
   Werkzeug diese.
3. Den ersten Messpunkt anklicken, hier auf der Innenfläche eines Pfostens.
4. Die Anzahl der Teile eingeben, hier `5x`.
5. Die Maus auf die Innenfläche des anderen Pfostens bewegen. Die fünf Stäbe erscheinen zwischen den
   beiden Punkten, und der gemessene Abstand wird angezeigt. Klicken, um die Stäbe zu setzen.

<!-- src: e8af598238f5 -->
   ![Vorschau der fünf Stäbe, mit 920 mm zwischen den Pfosten](../images/de/distribute-02-preview.png)

<!-- src: 33403824684d -->
   ![Fünf Stäbe, gleichmäßig zwischen zwei Pfosten verteilt](../images/de/distribute-03-slats.png)

<!-- src: 40b6d36ad4e0 -->
Direkt danach lässt sich die Verteilung noch anpassen: Werden eine andere Anzahl, andere
Zwischenräume oder ein anderer Abstand eingegeben, werden die Teile entsprechend neu verteilt.

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: 8c88326791f5 -->
Die Werte lassen sich direkt eintippen, ohne vorher in ein Feld zu klicken. Sie erscheinen im Feld
“Maße” und werden mit der Eingabetaste bestätigt (siehe [Werte eingeben](values.md)).

<!-- src: 588be3597459 -->
- **Anzahl der Teile**: `5x` ergibt insgesamt fünf Teile, `/5` ergibt fünf Zwischenräume, also vier
  Teile.
- **Abstand** (“Abstand”): Zum Beispiel `920`. Der zweite Punkt wird in diesem Abstand auf der
  Messlinie gesetzt.
- **Zwischenräume**: `30;50` legt die ersten beiden Zwischenräume fest, der restliche Platz wird
  gleichmäßig aufgeteilt. `;;30` legt den letzten Zwischenraum fest.
- **Direkt nach dem Verteilen**: Wird ein anderer Wert eingegeben, werden die Teile zwischen
  denselben Punkten neu verteilt. So ergibt `7x` nach `5x` sieben Stäbe statt fünf. Rückgängig zu
  machen ist dabei nur ein einziger Schritt. Das ist möglich, solange Sie nichts anderes tun oder
  auswählen, nicht Esc drücken und nichts rückgängig machen. Beim nächsten Verteilen ist die
  eingegebene Anzahl voreingestellt.

<!-- src: a6b0c2d92780 -->
## Optionen

<!-- src: 7ccc7169c6ff -->
Die Optionen befinden sich in den Karten des Werkzeugs unter dem Menüband. Die Einstellungen bleiben
für die nächste Verwendung gespeichert.

<!-- src: ac201e3b0ab8 -->
![Die Optionen von “Verteilen”, nummeriert wie unten](../images/de/distribute-04-options.png)

<!-- src: 7e660de3e99a -->
1. **“Auswahl”: “Kontext”**: Ein Klick wählt das Teil oder das Modul unter dem Mauszeiger aus, und
   zwar auf der Ebene des geöffneten Kontexts.
2. **“Auswahl”: “Teile”**: Ein Klick wählt das Teil unter dem Mauszeiger aus, egal wie tief es
   verschachtelt ist.
3. **“Messung”: “Zwischen den Teilen”**: Alle Zwischenräume sind gleich groß, sowohl zwischen den
   Teilen als auch zu den beiden Punkten. Das ist die Standardeinstellung.
4. **“Messung”: “Mitte zu Mitte”**: Die Messpunkte sind die Mitten des ersten und des letzten Teils.
5. **“Achsen”: “Modell”**: Verteilt wird entlang der Achsen des Modells.
6. **“Achsen”: “Kontext”**: Verteilt wird entlang der Achsen des Moduls, in dem das Teil liegt.
7. **“Achsen”: “Instanz”**: Verteilt wird entlang der Achsen des Teils selbst, auch wenn es gedreht
   ist.

<!-- src: 033ee144f2c9 -->
## Tasten

<!-- src: a48435575e3a -->
Die Kopiertaste ist auf dem Mac Option, sonst Strg.

<!-- src: 8da8335f3bcd -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Teil auswählen | Umschalt + Klick | Teil zur Auswahl hinzufügen oder daraus entfernen; zum Fortfahren Umschalt loslassen |
| Teil auswählen | Ziehen | Auswahlrechteck: nach rechts alles, was es enthält; nach links alles, was es berührt |
| Erster Punkt | Doppelklick | Letzte Verteilung mit diesem Teil wiederholen |
| Erster und zweiter Punkt | → ← ↑ | Messlinie auf die rote, grüne oder blaue Achse fixieren |
| Zweiter Punkt | Option gedrückt halten | Bis zum nächsten Hindernis messen, ohne darauf zu zeigen |
| Zweiter Punkt | Umschalt + `+`, Umschalt + `−` | Ein Teil mehr oder weniger |
| Alle | Tab | Zur anderen “Messung” wechseln |
| Zweiter Punkt | Esc | Zurück zum ersten Punkt |
| Alle | Eingabe | Eingegebenen Wert übernehmen |

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: 378798613849 -->
- Während des Verteilens erscheint das Teil durchscheinend an der ersten Stelle, seine Kopien an den
  weiteren Stellen.
- “/1: Mindestens 2 Zwischenräume sind nötig”: Bei `/1` bleibt keine Stelle, an der ein Teil sitzen
  könnte.
- “Keine Verteilung zum Wiederholen”: Beim ersten Punkt wurde doppelt geklickt, es gibt aber noch
  keine frühere Verteilung.
- Nach dem Verteilen wird die Auswahl aufgehoben.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: 4fb49a477871 -->
- [Entlang Linie kopieren](copy-line.md): Kopien ab dem Teil in festem Abstand aufreihen.
- [Im Raster kopieren](copy-grid.md): Kopien in Zeilen und Spalten anordnen.
