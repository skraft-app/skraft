<!-- src: 8b945b4a6cf7 -->
# Verschieben

<!-- src: e42ef708eebc -->
“Verschieben” bewegt ein Teil oder ein Modul von einem Punkt zu einem anderen oder setzt dort eine
Kopie ab. Beim Kopieren lässt sich auch gleich eine ganze Reihe von Kopien anlegen.

<!-- src: 030a5f312335 -->
Der Befehl befindet sich auf der Registerkarte “Bauen” in der Gruppe “Handhaben”. Tastenkürzel: M.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: 772eccdc2eba -->
1. “Verschieben” wählen.

<!-- src: b3a524bc0ea5 -->
   ![“Verschieben” in der Gruppe “Handhaben” des Menübands](../images/de/move-01-tool.png)

<!-- src: 487440c6fe85 -->
2. Das Teil anklicken, das verschoben werden soll. Sind bereits Teile ausgewählt, verwendet das
   Werkzeug diese, und der Schritt entfällt.
3. Den Startpunkt anklicken, zum Beispiel eine Ecke, die Mitte einer Kante oder einen Punkt auf
   einer Fläche.
4. Das Ziel anklicken oder den Abstand eingeben, hier `200`, und mit der Eingabetaste bestätigen.
   Beim Bewegen der Maus folgt das Teil, und der Abstand wird angezeigt.

<!-- src: 4f6bb28f0780 -->
   ![Das Brett folgt der Maus entlang der grünen Achse](../images/de/move-03-moving.png)

<!-- src: 249715ec703c -->
Das Teil bleibt ausgewählt. Um es noch einmal zu verschieben, einen neuen Startpunkt anklicken. Um
ein anderes Teil zu verschieben, die Auswahl mit Esc aufheben und das nächste Teil anklicken.

<!-- src: 10ab5e0b3448 -->
Direkt nach dem Verschieben lässt sich der Abstand noch ändern. Wenn Sie nach `200` zum Beispiel
`300` eingeben, liegt das Teil in derselben Richtung 300 mm von seinem Ausgangspunkt entfernt.
Rückgängig zu machen ist dabei nur ein einziger Schritt. Das ist möglich, solange Sie kein anderes
Teil auswählen und keinen neuen Startpunkt anklicken.

<!-- src: 8e7ded8f1698 -->
Um das Teil zu kopieren statt zu verschieben, vor dem Anklicken des Ziels die Kopiertaste drücken
(Option auf dem Mac, sonst Strg). Wird direkt danach `4x` eingegeben, entstehen vier Kopien im
gleichen Abstand. Mit `/4` werden vier Kopien auf den angegebenen Abstand verteilt. Die Kopien eines
Teils sind Instanzen desselben Teils und ändern sich daher gemeinsam ([Das
Modellierprinzip](modelling.md)).

<!-- src: 2b8d1e203343 -->
![Ein Brett, im Abstand von 150 mm kopiert, danach `4x`: insgesamt fünf Bretter](../images/de/move-04-row.png)

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: 8c88326791f5 -->
Die Werte lassen sich direkt eintippen, ohne vorher in ein Feld zu klicken. Sie erscheinen im Feld
“Maße” und werden mit der Eingabetaste bestätigt (siehe [Werte eingeben](values.md)).

<!-- src: 8ffebfd1578f -->
- **Abstand** (“Abstand”): Zum Beispiel `200`, in Richtung der Maus.
- **Punkt**: `[0;200;0]` bezieht sich auf die Achsen des Kontexts, `<0;200;0>` auf den Startpunkt.
- **Nach dem Verschieben** (“Abstand”): Ein neuer Abstand ersetzt den vorherigen.
- **Nach dem Kopieren**: Ein neuer Abstand ersetzt den vorherigen. `4x` ergibt vier Kopien im
  gleichen Abstand, `/4` verteilt vier Kopien auf den Abstand.

<!-- src: a6b0c2d92780 -->
## Optionen

<!-- src: 69e0e9e952d1 -->
Die Optionen befinden sich in den Karten des Werkzeugs unter dem Menüband.

<!-- src: 3d34d75ab8f6 -->
![Die Optionen von “Verschieben”, nummeriert wie unten](../images/de/move-02-options.png)

<!-- src: c887fc9dbf6c -->
1. **“Auswahl”: “Kontext”**: Ein Klick wählt das Teil oder das Modul unter dem Mauszeiger aus, und
   zwar auf der Ebene des geöffneten Kontexts.
2. **“Auswahl”: “Teile”**: Ein Klick wählt das Teil unter dem Mauszeiger aus, egal wie tief es
   verschachtelt ist. Die Module, in denen es liegt, werden dabei nicht geöffnet.
3. **“Kopieren”**: Das Teil wird kopiert statt verschoben. Die Kopiertaste schaltet die Option ein
   und aus.

<!-- src: 033ee144f2c9 -->
## Tasten

<!-- src: a48435575e3a -->
Die Kopiertaste ist auf dem Mac Option, sonst Strg.

<!-- src: 5b057d9c025c -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Teil auswählen | Umschalt + Klick | Teil zur Auswahl hinzufügen oder daraus entfernen; zum Fortfahren Umschalt loslassen |
| Teil auswählen | Ziehen | Auswahlrechteck: nach rechts alles, was es enthält; nach links alles, was es berührt |
| Alle | Tab | Zwischen “Kontext” und “Teile” wechseln |
| Startpunkt | → ← ↑ | Verschiebung auf die rote, grüne oder blaue Achse fixieren |
| Startpunkt, Ziel | Option | “Kopieren” ein- oder ausschalten |
| Ziel | Umschalt gedrückt halten | Vorgeschlagene Richtung beibehalten |
| Alle | Esc | Einen Schritt zurückgehen; am Anfang die Auswahl aufheben |
| Alle | Eingabe | Eingegebenen Wert übernehmen |

<!-- src: 564426654270 -->
Das Verschieben geht auch in einem Zug: am Startpunkt die Maustaste drücken, ziehen und am Ziel
loslassen.

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: 73e18610b405 -->
- Nach dem Verschieben bleibt das Teil ausgewählt, sodass Sie direkt weiterarbeiten können. Nach dem
  Kopieren wird die Auswahl aufgehoben.
- Hat ein Teil mehrere Instanzen, wirkt sich eine Änderung auf alle aus. Mit “Eindeutig machen” wird
  aus einer Instanz ein eigenständiges Teil.
- In einem geöffneten Teil verschiebt “Verschieben” dessen Volumenkörper.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: e9f27448a95a -->
- [Drehen](rotate.md): Teile drehen statt verschieben.
- [Entlang Linie kopieren](copy-line.md), [Im Raster kopieren](copy-grid.md),
  [Verteilen](distribute.md): mehrere Kopien auf einmal anlegen.
- [Bearbeiten](editing.md): ausschneiden, kopieren, einfügen.
