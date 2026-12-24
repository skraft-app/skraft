<!-- src: 93d4fb0b6b6a -->
# Verschneiden

<!-- src: e979bca8cc95 -->
“Verschneiden” behält vom Teil **A** nur, was auch im Teil **B** liegt: eine Viertelscheibe aus einem
Brett und einer Scheibe, ein Profil, das aus einem Block geschnitten wird. B wird zu einer
Verschneidung von A, die beim Öffnen des Teils wiederzufinden ist und sich weiterhin verschieben
oder löschen lässt.

<!-- src: 8a8b2ab63116 -->
Wo: Registerkarte “Bauen”, Menü ▾ der Gruppe “Umgestalten”. Standardmäßig kein Tastenkürzel.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: d3b84454952c -->
Hier liegt ein Brett von 300 × 300 auf dem Viertel einer Scheibe mit einem Radius von 300.

<!-- src: 2c85211d88b8 -->
![Ein Brett und eine Scheibe, die sich auf einem Viertel überlappen](../images/de/intersection-01-parts.png)

<!-- src: 353fc44a4bdc -->
1. Den Namen der Gruppe “Umgestalten” anklicken, um ihr Menü zu öffnen, dann “Verschneiden” wählen.
   Die Pinnnadel fügt das Werkzeug den Schaltflächen der Gruppe hinzu.

<!-- src: 16bc8efd349a -->
   ![“Verschneiden” im Menü der Gruppe “Umgestalten” des Menübands](../images/de/intersection-02-tool.png)

<!-- src: c799f4bd43b3 -->
2. Das Teil A, das Brett, anklicken, dann das Teil B, die Scheibe: Es bleibt nur, was in beiden
   liegt.

<!-- src: 468e252868f5 -->
   ![Die übrig gebliebene Viertelscheibe](../images/de/intersection-03-quarter.png)

<!-- src: e52e50ba9eb2 -->
Mehrere Teile A oder mehrere Teile B mit der Umschalttaste anklicken, dann die Eingabetaste drücken.
Die Schrittleiste, unten in der Ansicht, zeigt den aktuellen Schritt: “Die zu ändernden Teile A
wählen”, dann “Die Werkzeugteile B wählen”.

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: ada592f2b2f8 -->
“Verschneiden” nimmt keinen eingegebenen Wert an: Alles geschieht per Klick.

<!-- src: a6b0c2d92780 -->
## Die Optionen

<!-- src: 60948aeedbe1 -->
Sie stehen in der Karte des Werkzeugs, unter dem Menüband, und bleiben von einem Mal zum
nächsten erhalten.

<!-- src: 6b4ba923db44 -->
![Die Optionen von “Verschneiden”, nummeriert wie unten](../images/de/intersection-04-options.png)

<!-- src: 147662d4ccc3 -->
1. **“Umfang”: “Alle Instanzen”**: Das Teil A selbst ändert sich und mit ihm alle seine Instanzen.
2. **“Umfang”: “Nur diese”**: Nur die angeklickte Instanz ändert sich; sie wird zu einem eigenen
   Teil.
3. **“A behalten”**: behält das Teil A unverändert und legt das Ergebnis in einem neuen Teil ab.
4. **“B behalten”**: behält die Teile B nach der Operation.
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

<!-- src: c5bb759794b5 -->
- “Bestätigen (Eingabe), um zur Auswahl von B überzugehen”: Mehrere Teile A sind gewählt; die
  Eingabetaste geht zu den Teilen B über.
- “Bestätigen (Eingabe), um die Operation anzuwenden”: Mehrere Teile B sind gewählt; die
  Eingabetaste führt die Verschneidung aus.
- Die aktuelle Auswahl zählt nicht: Das Werkzeug lässt immer erst A, dann B wählen.
- Das Werkzeug nimmt ganze Teile: In einem geöffneten Teil, in dem sich nur die Körper wählen
  lassen, ist es nicht verfügbar.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: 97190b24a0a8 -->
- [Vereinigen](union.md), [Abziehen](difference.md): die anderen Operationen zwischen Teilen.
- [Das Modellierprinzip](modelling.md): Rohlinge, Bearbeitungen, Verschneidungen.
