<!-- src: 8874b508f69a -->
# Vereinigen

<!-- src: b689366e0cbf -->
“Vereinigen” macht aus mehreren Teilen ein einziges: zwei zu einem L verbundene Bretter, ein Bein
und seine Fußplatte. Teil **A** ist das Teil, das erhalten bleibt, Teil **B** das Teil, das
hinzukommt. Das Ergebnis löscht nichts: B wird zu einem Rohling von A, der beim Öffnen des Teils
wiederzufinden ist und sich weiterhin verschieben oder löschen lässt.

<!-- src: d79a81e510f3 -->
Wo: Registerkarte “Bauen”, Gruppe “Umgestalten”. Standardmäßig kein Tastenkürzel.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: 9fb1452f9dfa -->
Hier zwei Bretter, die sich in L-Form kreuzen.

<!-- src: ba8f3d48d4c5 -->
![Zwei Bretter, die sich kreuzen](../images/de/union-01-boards.png)

<!-- src: b98d1c214a80 -->
1. “Vereinigen” wählen.

<!-- src: 3643a00a6c47 -->
   ![“Vereinigen” in der Gruppe “Umgestalten” des Menübands](../images/de/union-02-tool.png)

<!-- src: 0be40f37433b -->
2. Teil A anklicken, dann Teil B: Aus den beiden ist eines geworden.

<!-- src: 3d15bf3184d6 -->
   ![Ein einziges Teil in L-Form](../images/de/union-03-joined.png)

<!-- src: dfc9f65f0be3 -->
Das entstandene Teil besteht aus zwei Rohlingen: Wird es geöffnet, lassen sie sich weiterhin
einzeln verschieben.

<!-- src: 169df4855f1a -->
Eine Vereinigung geht von einem einzigen Teil A aus; mehrere Teile B mit gedrückter
Umschalttaste anklicken, dann die Eingabetaste drücken. Die Schrittleiste unten in der Ansicht
zeigt den aktuellen Stand: “Das zu ändernde Teil A wählen”, dann “Die Werkzeugteile B wählen”.

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: 9cf81b81429f -->
“Vereinigen” nimmt keinen eingegebenen Wert an: Alles geschieht per Klick.

<!-- src: a6b0c2d92780 -->
## Die Optionen

<!-- src: 60948aeedbe1 -->
Sie stehen in der Karte des Werkzeugs, unter dem Menüband, und bleiben von einem Mal zum
nächsten erhalten.

<!-- src: a2f757acd918 -->
![Die Optionen von “Vereinigen”, nummeriert wie unten](../images/de/union-04-options.png)

<!-- src: 147662d4ccc3 -->
1. **“Umfang”: “Alle Instanzen”**: Teil A selbst ändert sich und mit ihm alle seine Instanzen.
2. **“Umfang”: “Nur diese”**: Nur die angeklickte Instanz ändert sich; sie wird zu einem eigenen
   Teil.
3. **“A behalten”**: lässt Teil A unverändert und legt das Ergebnis in einem neuen Teil ab.
4. **“B behalten”**: behält die Teile B nach der Operation.
5. **“Unbenutzte löschen”**: löscht die Teile B, die nach der Operation keine Instanz mehr haben,
   auch benannte.

<!-- src: 033ee144f2c9 -->
## Die Tasten

<!-- src: 5e4c2161a10e -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Teile B | Umschalt + Klick | Ein Teil hinzufügen oder entfernen |
| Teile B | Eingabe | Die mit Umschalt gewählten Teile bestätigen |
| Alle | Tab | Zum anderen “Umfang” wechseln |
| Alle | Esc | Einen Schritt zurück |

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: d6ef5b849e26 -->
- “Bestätigen (Eingabe), um die Operation anzuwenden”: Mehrere Teile B sind gewählt; die
  Eingabetaste führt die Vereinigung aus.
- Die aktuelle Auswahl zählt nicht: Das Werkzeug lässt immer erst A, dann B wählen.
- Das Werkzeug nimmt ganze Teile: In einem geöffneten Teil, in dem nur Körper gewählt werden,
  ist es nicht verfügbar.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: a6fbe4460e28 -->
- [Abziehen](difference.md), [Verschneiden](intersection.md): die anderen Operationen zwischen
  Teilen.
- [Das Modellierprinzip](modelling.md): Rohlinge, Bearbeitungen, Verschneidungen.
