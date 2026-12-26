<!-- src: 93d4fb0b6b6a -->
# Verschneiden

<!-- src: e979bca8cc95 -->
“Verschneiden” behält vom Teil **A** nur das, was auch im Teil **B** liegt. So entsteht zum Beispiel
eine Viertelscheibe aus einem Brett und einer Scheibe oder ein Profil, das aus einem Block
geschnitten wird. B wird zu einer Verschneidung von A. Wenn Sie das Teil öffnen, finden Sie sie dort
wieder und können sie weiterhin verschieben oder löschen.

<!-- src: 8a8b2ab63116 -->
Der Befehl befindet sich auf der Registerkarte “Bauen” im Menü ▾ der Gruppe “Umgestalten”. Ein
Tastenkürzel ist standardmäßig nicht belegt.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: d3b84454952c -->
In diesem Beispiel liegt ein 300 × 300 mm großes Brett auf einem Viertel einer Scheibe mit 300 mm
Radius.

<!-- src: 2c85211d88b8 -->
![Ein Brett und eine Scheibe, die sich auf einem Viertel der Scheibe überlappen](../images/de/intersection-01-parts.png)

<!-- src: 353fc44a4bdc -->
1. Auf den Namen der Gruppe “Umgestalten” klicken, um ihr Menü zu öffnen, und “Verschneiden” wählen.
   Ein Klick auf die Pinnnadel daneben fügt das Werkzeug den Schaltflächen der Gruppe hinzu.

<!-- src: 16bc8efd349a -->
   ![“Verschneiden” im Menü der Gruppe “Umgestalten” des Menübands](../images/de/intersection-02-tool.png)

<!-- src: c799f4bd43b3 -->
2. Das Teil A, hier das Brett, und danach das Teil B, hier die Scheibe, anklicken. Es bleibt nur
   übrig, was in beiden Teilen liegt.

<!-- src: 468e252868f5 -->
   ![Die verbleibende Viertelscheibe](../images/de/intersection-03-quarter.png)

<!-- src: e52e50ba9eb2 -->
Um mehrere Teile A oder mehrere Teile B zu wählen, die Teile bei gedrückter Umschalttaste anklicken
und die Auswahl mit der Eingabetaste bestätigen. Die Schrittleiste unten in der Ansicht zeigt den
aktuellen Schritt: “Die zu ändernden Teile A wählen”, danach “Die Werkzeugteile B wählen”.

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: ada592f2b2f8 -->
Bei “Verschneiden” lassen sich keine Werte eingeben. Alles geschieht per Klick.

<!-- src: a6b0c2d92780 -->
## Optionen

<!-- src: 60948aeedbe1 -->
Die Optionen befinden sich in der Karte des Werkzeugs unter dem Menüband. Die Einstellungen bleiben
für die nächste Verwendung gespeichert.

<!-- src: 6b4ba923db44 -->
![Die Optionen von “Verschneiden”, nummeriert wie unten](../images/de/intersection-04-options.png)

<!-- src: 147662d4ccc3 -->
1. **“Umfang”: “Alle Instanzen”**: Das Teil A selbst wird geändert und damit alle seine Instanzen.
2. **“Umfang”: “Nur diese”**: Nur die angeklickte Instanz wird geändert. Sie wird zu einem eigenen
   Teil.
3. **“A behalten”**: Das Teil A bleibt unverändert, das Ergebnis wird als neues Teil angelegt.
4. **“B behalten”**: Die Teile B bleiben nach der Operation erhalten.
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

<!-- src: c5bb759794b5 -->
- “Bestätigen (Eingabe), um zur Auswahl von B überzugehen”: Es sind mehrere Teile A gewählt. Mit der
  Eingabetaste geht es weiter zu den Teilen B.
- “Bestätigen (Eingabe), um die Operation anzuwenden”: Es sind mehrere Teile B gewählt. Die
  Eingabetaste verschneidet sie mit A.
- Eine bereits vorhandene Auswahl wird nicht berücksichtigt. Sie wählen immer zuerst A und dann B.
- Das Werkzeug funktioniert nur mit ganzen Teilen. Ist ein Teil geöffnet, ist es nicht verfügbar,
  denn dort lassen sich nur Körper auswählen.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: 97190b24a0a8 -->
- [Vereinigen](union.md), [Abziehen](difference.md): die anderen Operationen zwischen Teilen.
- [Das Modellierprinzip](modelling.md): Rohlinge, Bearbeitungen und Verschneidungen.
