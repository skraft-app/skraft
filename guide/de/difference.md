<!-- src: fe67db41c992 -->
# Abziehen

<!-- src: 4ae3beed2950 -->
“Abziehen” entfernt ein Teil aus einem anderen. So entsteht zum Beispiel ein Loch, eine Aussparung
oder ein Zapfenloch. Das Teil **A** wird geändert, das Teil **B** gibt die Form dafür vor. Dabei
geht nichts verloren: B wird zu einer “Bearbeitung” von A. Wenn Sie das Teil öffnen, finden Sie sie
dort wieder und können sie weiterhin verschieben oder löschen.

<!-- src: d79a81e510f3 -->
Der Befehl befindet sich auf der Registerkarte “Bauen” in der Gruppe “Umgestalten”. Ein Tastenkürzel
ist standardmäßig nicht belegt.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: 049af9d302ce -->
In diesem Beispiel geht ein Zylinder durch ein Brett.

<!-- src: 8ece03fbf279 -->
![Ein Brett und ein Zylinder, der hindurchgeht](../images/de/difference-01-parts.png)

<!-- src: 94a761d7d2c2 -->
1. “Abziehen” wählen.

<!-- src: b494ece7419d -->
   ![“Abziehen” in der Gruppe “Umgestalten” des Menübands](../images/de/difference-02-tool.png)

<!-- src: 93e73469bfde -->
2. Das Teil A anklicken, das geändert werden soll. Hier ist es das Brett.
3. Den Mauszeiger auf das Teil B bewegen. Es wird bereits als die Bearbeitung angezeigt, zu der es
   wird.

<!-- src: 6bf9bbcfeb8a -->
   ![Der Zylinder als Teil B, bereits als Bearbeitung dargestellt](../images/de/difference-03-picking.png)

<!-- src: a6ec5008cb61 -->
4. Das Teil B anklicken. Das Brett ist jetzt durchbohrt.

<!-- src: 555300d77634 -->
   ![Das durchbohrte Brett](../images/de/difference-04-drilled.png)

<!-- src: 692f40cfc27b -->
Der Zylinder ist kein eigenes Teil des Modells mehr, sondern eine “Bearbeitung” des Bretts.

<!-- src: e52e50ba9eb2 -->
Um mehrere Teile A oder mehrere Teile B zu wählen, die Teile bei gedrückter Umschalttaste anklicken
und die Auswahl mit der Eingabetaste bestätigen. Die Schrittleiste unten in der Ansicht zeigt den
aktuellen Schritt: “Die zu ändernden Teile A wählen”, danach “Die Werkzeugteile B wählen”.

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: 2fcff6f3c4d5 -->
Bei “Abziehen” lassen sich keine Werte eingeben. Alles geschieht per Klick.

<!-- src: a6b0c2d92780 -->
## Optionen

<!-- src: 60948aeedbe1 -->
Die Optionen befinden sich in der Karte des Werkzeugs unter dem Menüband. Die Einstellungen bleiben
für die nächste Verwendung gespeichert.

<!-- src: 84dc011ea872 -->
![Die Optionen von “Abziehen”, nummeriert wie unten](../images/de/difference-05-options.png)

<!-- src: 386a0aada3c5 -->
1. **“Umfang”: “Alle Instanzen”**: Das Teil A selbst wird geändert. Damit werden alle seine
   Instanzen durchbohrt.
2. **“Umfang”: “Nur diese”**: Nur die angeklickte Instanz wird geändert. Sie wird zu einem eigenen
   Teil.
3. **“A behalten”**: Das Teil A bleibt unverändert, das Ergebnis wird als neues Teil angelegt.
4. **“B behalten”**: Die Teile B bleiben nach der Operation im Modell erhalten. A wird trotzdem
   genauso ausgeschnitten.
5. **“Unbenutzte löschen”**: Teile B, die nach der Operation keine Instanz mehr haben, werden
   gelöscht, auch wenn sie einen Namen haben.

<!-- src: 033ee144f2c9 -->
## Tasten

<!-- src: 66b82b7eee6d -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Teil A, Teile B | Umschalt + Klick | Ein Teil hinzufügen oder entfernen |
| Teil A, Teile B | Eingabe | Die mit der Umschalttaste gewählten Teile bestätigen |
| Alle | Tab | Zum anderen “Umfang” wechseln |
| Alle | Esc | Einen Schritt zurückgehen |

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: e099111f7e49 -->
- “Bestätigen (Eingabe), um zur Auswahl von B überzugehen”: Es sind mehrere Teile A gewählt. Mit der
  Eingabetaste geht es weiter zu den Teilen B.
- “Bestätigen (Eingabe), um die Operation anzuwenden”: Es sind mehrere Teile B gewählt. Die
  Eingabetaste zieht sie von A ab.
- Eine bereits vorhandene Auswahl wird nicht berücksichtigt. Sie wählen immer zuerst A und dann B.
- Das Werkzeug funktioniert nur mit ganzen Teilen. Ist ein Teil geöffnet, ist es nicht verfügbar,
  denn dort lassen sich nur Körper auswählen.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: 7d9953a01f41 -->
- [Vereinigen](union.md), [Verschneiden](intersection.md): die anderen Operationen zwischen Teilen.
- [Einprägen](imprint.md): eine Form ausschneiden, die dem Teil folgt, von dem sie stammt.
- [Das Modellierprinzip](modelling.md): Rohlinge, Bearbeitungen und Verschneidungen.
