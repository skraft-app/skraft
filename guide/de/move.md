<!-- src: 8b945b4a6cf7 -->
# Verschieben

<!-- src: e42ef708eebc -->
“Verschieben” bewegt ein Teil oder ein Modul von einem Punkt zu einem anderen oder setzt dort
eine Kopie ab. Beim Kopieren lässt sich auch gleich eine ganze Reihe davon anlegen.

<!-- src: 030a5f312335 -->
Wo: Registerkarte “Bauen”, Gruppe “Handhaben”. Tastenkürzel: M.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: 772eccdc2eba -->
1. “Verschieben” wählen.

<!-- src: b3a524bc0ea5 -->
   ![“Verschieben” in der Gruppe “Handhaben” des Menübands](../images/de/move-01-tool.png)

<!-- src: 487440c6fe85 -->
2. Das zu verschiebende Teil anklicken. Sind bereits Teile ausgewählt, nimmt das Werkzeug diese,
   und dieser Schritt entfällt.
3. Den Startpunkt anklicken: eine Ecke, die Mitte einer Kante, einen Punkt einer Fläche.
4. Das Ziel anklicken oder den Abstand eingeben: `200`, dann die Eingabetaste. Das Teil folgt der
   Maus, und der Abstand wird angezeigt.

<!-- src: 4f6bb28f0780 -->
   ![Das Brett folgt der Maus entlang der grünen Achse](../images/de/move-03-moving.png)

<!-- src: 249715ec703c -->
Das Teil bleibt ausgewählt: Ein weiterer Klick setzt einen neuen Startpunkt, um es erneut zu
verschieben. Esc lässt es los, und das Werkzeug wartet auf ein anderes Teil.

<!-- src: 10ab5e0b3448 -->
Direkt danach ersetzt ein anderer eingegebener Abstand die Verschiebung, in derselben Richtung:
`300` nach `200`, und das Teil liegt 300 von seinem Ausgangspunkt entfernt, mit nur einem Schritt,
der rückgängig zu machen ist. Das gilt, solange kein anderes Teil ausgewählt und kein neuer
Startpunkt angeklickt ist.

<!-- src: 8e7ded8f1698 -->
Um zu kopieren statt zu verschieben, vor dem Ziel die Kopiertaste drücken (Option auf dem Mac,
sonst Strg). Direkt danach reiht `4x` vier Kopien im gleichen Abstand auf, und `/4` verteilt vier
auf den angegebenen Abstand. Die Kopien eines Teils sind Instanzen desselben Teils: Sie ändern
sich gemeinsam ([Das Modellierprinzip](modelling.md)).

<!-- src: 2b8d1e203343 -->
![Ein Brett, im Abstand von 150 kopiert, dann `4x`: fünf Bretter](../images/de/move-04-row.png)

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: 8c88326791f5 -->
Die Werte werden in die “Maße” geschrieben, ohne irgendwo zu klicken, und die
Eingabetaste übernimmt sie ([Werte eingeben](values.md)).

<!-- src: 8ffebfd1578f -->
- **Der Abstand** (“Abstand”): `200`, in Richtung der Maus.
- **Ein Punkt**: `[0;200;0]` in den Achsen des Kontexts, `<0;200;0>` vom Startpunkt aus.
- **Nach einer Verschiebung** (“Abstand”): Ein anderer Abstand führt die Verschiebung neu aus.
- **Nach einer Kopie**: Ein anderer Abstand führt die Kopie neu aus, `4x` macht vier Kopien im
  gleichen Abstand, `/4` vier Kopien auf dem Abstand verteilt.

<!-- src: a6b0c2d92780 -->
## Die Optionen

<!-- src: 69e0e9e952d1 -->
Sie stehen in den Karten des Werkzeugs, unter dem Menüband.

<!-- src: 3d34d75ab8f6 -->
![Die Optionen von “Verschieben”, nummeriert wie unten](../images/de/move-02-options.png)

<!-- src: c887fc9dbf6c -->
1. **“Auswahl”: “Kontext”**: Ein Klick wählt das Teil oder das Modul unter dem Mauszeiger, auf der
   Ebene des geöffneten Kontexts.
2. **“Auswahl”: “Teile”**: Ein Klick wählt das Teil unter dem Mauszeiger in beliebiger Tiefe, ohne
   seine Module zu öffnen.
3. **“Kopieren”**: kopieren statt verschieben. Die Kopiertaste schaltet die Option um.

<!-- src: 033ee144f2c9 -->
## Die Tasten

<!-- src: a48435575e3a -->
Auf dem Mac ist die Kopiertaste Option, sonst Strg.

<!-- src: 5b057d9c025c -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Wahl des Teils | Umschalt + Klick | Ein Teil hinzufügen oder entfernen; Umschalt loslassen, um fortzufahren |
| Wahl des Teils | ziehen | Rechteck: nach rechts, was es enthält; nach links, was es berührt |
| Alle | Tab | Von “Kontext” zu “Teile” wechseln und zurück |
| Startpunkt | → ← ↑ | Die Verschiebung auf die rote, grüne oder blaue Achse fixieren |
| Startpunkt, Ziel | Option | “Kopieren” umschalten |
| Ziel | Umschalt gedrückt | Die vorgeschlagene Richtung beibehalten |
| Alle | Esc | Einen Schritt zurück; am Anfang die Auswahl loslassen |
| Alle | Eingabe | Den eingegebenen Wert übernehmen |

<!-- src: 564426654270 -->
Auch Ziehen ist möglich: am Startpunkt drücken, ziehen, am Ziel loslassen.

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: 73e18610b405 -->
- Nach dem Verschieben bleibt das Teil ausgewählt, um weiterzumachen; nach dem Kopieren wird die
  Auswahl losgelassen.
- Ein Teil mit mehreren Instanzen ändert sich überall: Um daraus ein eigenes Teil zu machen, gibt
  es “Eindeutig machen”.
- In einem geöffneten Teil bewegt “Verschieben” dessen Volumenkörper.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: e9f27448a95a -->
- [Drehen](rotate.md): drehen statt verschieben.
- [Entlang Linie kopieren](copy-line.md), [Im Raster kopieren](copy-grid.md),
  [Verteilen](distribute.md): mehrere Kopien auf einmal einstellen.
- [Bearbeiten](editing.md): ausschneiden, kopieren, einfügen.
