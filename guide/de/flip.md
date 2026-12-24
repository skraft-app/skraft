<!-- src: 42196b1b680c -->
# Spiegeln

<!-- src: 3bc58dca9e4d -->
“Spiegeln” spiegelt ein Teil oder ein Modul an Ort und Stelle: an einer Ebene, die durch seine
Mitte geht. Eine Auswahl aus mehreren Teilen wird als Ganzes gespiegelt oder jedes Teil für sich.

<!-- src: b3cc43ebd44c -->
Wo: Registerkarte “Bauen”, Gruppe “Handhaben”.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: ae5eacc2de5b -->
1. “Spiegeln” wählen.

<!-- src: 05f29cf04810 -->
   ![“Spiegeln” in der Gruppe “Handhaben” des Menübands](../images/de/flip-01-tool.png)

<!-- src: 7ca5b6a726b5 -->
2. Die “Richtung” wählen: die Achse senkrecht zur Spiegelebene. Auch die Pfeiltasten wählen sie:
   → rot, ← grün, ↑ blau.
3. Auf das zu spiegelnde Teil zeigen: Die Spiegelebene erscheint in der Farbe der Achse. Sind
   schon Teile ausgewählt, übernimmt das Werkzeug sie: Die Ebene geht durch die Mitte des
   Quaders, der sie gemeinsam umschließt.

<!-- src: 5bb72cf0076a -->
   ![Ein Brett und ein Klotz ausgewählt: Die rote Ebene geht durch die Mitte des Bretts](../images/de/flip-03-plane.png)

<!-- src: 4af66330781c -->
4. Klicken: Das Teil oder die Auswahl wird gespiegelt. Der Klotz wechselt an das andere Ende des
   Bretts.

<!-- src: 59d9b3217eda -->
   ![Das Brett und sein Klotz gespiegelt: der Klotz am anderen Ende](../images/de/flip-04-flipped.png)

<!-- src: 38463996f0ab -->
Ohne Auswahl spiegelt ein Klick das Teil unter dem Mauszeiger, ohne es auszuwählen: Ein weiterer
Klick darauf stellt den vorherigen Zustand wieder her. Mit einer Auswahl spiegelt ein Klick an
beliebiger Stelle die Auswahl und hebt sie dann auf: Das Werkzeug wartet auf das nächste Teil. Esc
hebt die Auswahl auf, ohne sie zu spiegeln.

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: e7b717b7e985 -->
“Spiegeln” nimmt keinen eingegebenen Wert an: Ein Klick spiegelt.

<!-- src: a6b0c2d92780 -->
## Die Optionen

<!-- src: 7ccc7169c6ff -->
Sie stehen in den Karten des Werkzeugs, unter dem Menüband, und bleiben von einem Mal zum
nächsten erhalten.

<!-- src: 05c0979e80bb -->
![Die Optionen von “Spiegeln”, nummeriert wie unten](../images/de/flip-02-options.png)

<!-- src: edc5c954e0f7 -->
1. **“Auswahl”: “Kontext”**: Ein Klick nimmt das Teil oder das Modul unter dem Mauszeiger, auf der
   Ebene des geöffneten Kontexts.
2. **“Auswahl”: “Teile”**: Ein Klick nimmt das Teil unter dem Mauszeiger, in beliebiger Tiefe,
   ohne seine Module zu öffnen.
3. **“Richtung”: “Rot”**: entlang der roten Achse spiegeln.
4. **“Richtung”: “Grün”**: entlang der grünen Achse spiegeln.
5. **“Richtung”: “Blau”**: entlang der blauen Achse spiegeln.
6. **“Achsen”: “Modell”**: die Achsen des Modells.
7. **“Achsen”: “Kontext”**: die Achsen des geöffneten Moduls oder, für Körper, des geöffneten
   Teils.
8. **“Achsen”: “Instanz”**: die Achsen jedes einzelnen Teils oder Moduls. Jedes wird dann für sich
   gespiegelt, durch seine eigene Mitte, und die “Richtung” bezieht sich auf seine Abmessungen:
   “L” entlang der Länge, “B” entlang der Breite, “D” entlang der Dicke.

<!-- src: 033ee144f2c9 -->
## Die Tasten

<!-- src: 31b4704baa92 -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Wahl des Teils | Umschalt + Klick | Ein Teil hinzufügen oder entfernen; zum Fortfahren Umschalt loslassen |
| Wahl des Teils | Ziehen | Rechteck: nach rechts, was es enthält; nach links, was es berührt |
| Alle | → ← ↑ | “Richtung”: rot, grün, blau |
| Alle | Tab | Nächste “Richtung” |
| Alle | Esc | Die Auswahl aufheben |

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: f3f503684abd -->
- Das Spiegeln ändert nur die Lage des Teils, nie seine Definition: Seine anderen Instanzen
  bleiben, wie sie sind.
- Ein gespiegeltes Teil ist seitenverkehrt: Die [Stückliste](parts.md) führt es in einer eigenen
  Zeile, außer wenn es als “Symmetrisch” markiert ist.
- Für eine gespiegelte Kopie, bei der das Original an seinem Platz bleibt, dient die Option
  “Symmetrie” von [Entlang Linie kopieren](copy-line.md).
- Mit “Instanz” und mehreren Teilen bleiben die ausgewählten Hilfslinien, wo sie sind.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: 430c1fddf27b -->
- [Entlang Linie kopieren](copy-line.md): eine symmetrische Kopie neben dem Original.
- [Drehen](rotate.md): drehen statt spiegeln.
- [Neu ausrichten](reorient.md): die Achsen eines Teils ändern, ohne es zu bewegen.
