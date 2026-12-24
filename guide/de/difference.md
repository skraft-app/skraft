<!-- src: fe67db41c992 -->
# Abziehen

<!-- src: 4ae3beed2950 -->
“Abziehen” entfernt ein Teil aus einem anderen: ein Loch, eine Aussparung, ein Zapfenloch. Das
Teil **A** ist das, das geändert wird, das Teil **B** das, das es ändert. Dabei geht nichts
verloren: B wird zu einer “Bearbeitung” von A, die beim Öffnen des Teils wiederzufinden ist und
sich weiterhin verschieben oder löschen lässt.

<!-- src: d79a81e510f3 -->
Wo: Registerkarte “Bauen”, Gruppe “Umgestalten”. Standardmäßig kein Tastenkürzel.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: 049af9d302ce -->
Hier ein Zylinder, der durch ein Brett geht.

<!-- src: 8ece03fbf279 -->
![Ein Brett und ein Zylinder, der hindurchgeht](../images/de/difference-01-parts.png)

<!-- src: 94a761d7d2c2 -->
1. “Abziehen” wählen.

<!-- src: b494ece7419d -->
   ![“Abziehen” in der Gruppe “Umgestalten” des Menübands](../images/de/difference-02-tool.png)

<!-- src: 93e73469bfde -->
2. Das zu ändernde Teil A anklicken: das Brett.
3. Auf das Teil B zeigen: Es erscheint als die Bearbeitung, die es werden wird.

<!-- src: 6bf9bbcfeb8a -->
   ![Der Zylinder als B, dargestellt als die Bearbeitung, die er werden wird](../images/de/difference-03-picking.png)

<!-- src: a6ec5008cb61 -->
4. Es anklicken: Das Brett ist durchbohrt.

<!-- src: 555300d77634 -->
   ![Das durchbohrte Brett](../images/de/difference-04-drilled.png)

<!-- src: 692f40cfc27b -->
Der Zylinder ist kein Teil des Modells mehr: Er ist zu einer “Bearbeitung” des Bretts geworden.

<!-- src: e52e50ba9eb2 -->
Mehrere Teile A oder mehrere Teile B mit gehaltener Umschalttaste anklicken, dann die Eingabetaste
drücken. Die Schrittleiste unten in der Ansicht zeigt den aktuellen Stand: “Die zu ändernden Teile
A wählen”, dann “Die Werkzeugteile B wählen”.

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: 2fcff6f3c4d5 -->
“Abziehen” nimmt keinen eingegebenen Wert an: Alles geschieht per Klick.

<!-- src: a6b0c2d92780 -->
## Die Optionen

<!-- src: 60948aeedbe1 -->
Sie stehen in der Karte des Werkzeugs, unter dem Menüband, und bleiben von einem Mal zum
nächsten erhalten.

<!-- src: 84dc011ea872 -->
![Die Optionen von “Abziehen”, nummeriert wie unten](../images/de/difference-05-options.png)

<!-- src: 386a0aada3c5 -->
1. **“Umfang”: “Alle Instanzen”**: Das Teil A selbst ändert sich: Alle seine Instanzen werden
   durchbohrt.
2. **“Umfang”: “Nur diese”**: Nur die angeklickte Instanz ändert sich; sie wird zu einem
   eigenen Teil.
3. **“A behalten”**: lässt das Teil A unverändert und legt das Ergebnis in einem neuen Teil ab.
4. **“B behalten”**: behält die Teile B nach der Operation im Modell; A wird genauso ausgehöhlt.
5. **“Unbenutzte löschen”**: löscht die Teile B, die nach der Operation keine Instanz mehr haben,
   auch benannte.

<!-- src: 033ee144f2c9 -->
## Die Tasten

<!-- src: 66b82b7eee6d -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Teil A, Teile B | Umschalt + Klick | Ein Teil hinzufügen oder entfernen |
| Teil A, Teile B | Eingabe | Die mit Umschalt gewählten Teile bestätigen |
| Alle | Tab | Zum anderen “Umfang” wechseln |
| Alle | Esc | Einen Schritt zurückgehen |

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: e099111f7e49 -->
- “Bestätigen (Eingabe), um zur Auswahl von B überzugehen”: Mehrere Teile A sind gewählt; die
  Eingabetaste geht zu den Teilen B über.
- “Bestätigen (Eingabe), um die Operation anzuwenden”: Mehrere Teile B sind gewählt; die
  Eingabetaste führt das Abziehen aus.
- Die aktuelle Auswahl zählt nicht: Das Werkzeug lässt immer erst A, dann B wählen.
- Das Werkzeug nimmt ganze Teile: In einem geöffneten Teil, in dem sich nur Körper nehmen lassen,
  ist es nicht verfügbar.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: 7d9953a01f41 -->
- [Vereinigen](union.md), [Verschneiden](intersection.md): die anderen Operationen zwischen
  Teilen.
- [Einprägen](imprint.md): eine Form aushöhlen, die dem Teil folgt, das sie erzeugt hat.
- [Das Modellierprinzip](modelling.md): Rohlinge, Bearbeitungen, Schnittmengen.
