<!-- src: 42196b1b680c -->
# Spiegeln

<!-- src: 3bc58dca9e4d -->
“Spiegeln” spiegelt ein Teil oder ein Modul an Ort und Stelle. Die Spiegelebene verläuft durch seine
Mitte. Sind mehrere Teile ausgewählt, werden sie als Ganzes gespiegelt oder jedes für sich.

<!-- src: b3cc43ebd44c -->
Der Befehl befindet sich auf der Registerkarte “Bauen” in der Gruppe “Handhaben”.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: ae5eacc2de5b -->
1. “Spiegeln” wählen.

<!-- src: 05f29cf04810 -->
   ![“Spiegeln” in der Gruppe “Handhaben” des Menübands](../images/de/flip-01-tool.png)

<!-- src: 7ca5b6a726b5 -->
2. Die “Richtung” wählen, also die Achse, die senkrecht zur Spiegelebene steht. Das geht auch mit
   den Pfeiltasten: → rot, ← grün, ↑ blau.
3. Den Mauszeiger auf das Teil bewegen, das gespiegelt werden soll. Die Spiegelebene erscheint in
   der Farbe der Achse. Sind bereits Teile ausgewählt, verwendet das Werkzeug diese. Die Ebene
   verläuft dann durch die Mitte des Quaders, der alle zusammen umschließt.

<!-- src: 5bb72cf0076a -->
   ![Ein Brett und ein Klotz sind ausgewählt, die rote Ebene verläuft durch die Mitte des Bretts](../images/de/flip-03-plane.png)

<!-- src: 4af66330781c -->
4. Klicken. Das Teil oder die Auswahl wird gespiegelt. Der Klotz sitzt jetzt am anderen Ende des
   Bretts.

<!-- src: 59d9b3217eda -->
   ![Das Brett und sein Klotz nach dem Spiegeln, mit dem Klotz am anderen Ende](../images/de/flip-04-flipped.png)

<!-- src: 38463996f0ab -->
Ist nichts ausgewählt, spiegelt ein Klick das Teil unter dem Mauszeiger, ohne es auszuwählen. Ein
weiterer Klick auf das Teil stellt den vorherigen Zustand wieder her. Gibt es eine Auswahl, genügt
ein Klick an beliebiger Stelle, um sie zu spiegeln. Danach wird die Auswahl aufgehoben, und das
Werkzeug ist für das nächste Teil bereit. Esc hebt die Auswahl auf, ohne sie zu spiegeln.

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: e7b717b7e985 -->
Bei “Spiegeln” gibt es keine Werte einzugeben. Ein Klick genügt.

<!-- src: a6b0c2d92780 -->
## Optionen

<!-- src: 7ccc7169c6ff -->
Die Optionen befinden sich in den Karten des Werkzeugs unter dem Menüband. Die Einstellungen bleiben
für die nächste Verwendung gespeichert.

<!-- src: 05c0979e80bb -->
![Die Optionen von “Spiegeln”, nummeriert wie unten](../images/de/flip-02-options.png)

<!-- src: edc5c954e0f7 -->
1. **“Auswahl”: “Kontext”**: Ein Klick wählt das Teil oder das Modul unter dem Mauszeiger aus, und
   zwar auf der Ebene des geöffneten Kontexts.
2. **“Auswahl”: “Teile”**: Ein Klick wählt das Teil unter dem Mauszeiger aus, egal wie tief es
   verschachtelt ist. Die Module, in denen es liegt, werden dabei nicht geöffnet.
3. **“Richtung”: “Rot”**: Gespiegelt wird entlang der roten Achse.
4. **“Richtung”: “Grün”**: Gespiegelt wird entlang der grünen Achse.
5. **“Richtung”: “Blau”**: Gespiegelt wird entlang der blauen Achse.
6. **“Achsen”: “Modell”**: Es gelten die Achsen des Modells.
7. **“Achsen”: “Kontext”**: Es gelten die Achsen des geöffneten Moduls oder, wenn Körper gespiegelt
   werden, die des geöffneten Teils.
8. **“Achsen”: “Instanz”**: Es gelten die Achsen jedes einzelnen Teils oder Moduls. Jedes wird dann
   für sich an seiner eigenen Mitte gespiegelt, und die “Richtung” wird nach seinen Abmessungen
   benannt: “L” für die Länge, “B” für die Breite, “D” für die Dicke.

<!-- src: 033ee144f2c9 -->
## Tasten

<!-- src: 31b4704baa92 -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Teil auswählen | Umschalt + Klick | Teil zur Auswahl hinzufügen oder daraus entfernen; zum Fortfahren Umschalt loslassen |
| Teil auswählen | Ziehen | Auswahlrechteck: nach rechts alles, was es enthält; nach links alles, was es berührt |
| Alle | → ← ↑ | “Richtung”: rot, grün, blau |
| Alle | Tab | Zur nächsten “Richtung” wechseln |
| Alle | Esc | Auswahl aufheben |

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: f3f503684abd -->
- Beim Spiegeln ändert sich nur die Lage des Teils, nie seine Definition. Die anderen Instanzen des
  Teils bleiben daher unverändert.
- Ein gespiegeltes Teil ist seitenverkehrt. Die [Stückliste](parts.md) führt es deshalb in einer
  eigenen Zeile auf, außer wenn es als “Symmetrisch” markiert ist.
- Für eine gespiegelte Kopie, bei der das Original an seinem Platz bleibt, gibt es die Option
  “Symmetrie” von [Entlang Linie kopieren](copy-line.md).
- Werden mit “Instanz” mehrere Teile gespiegelt, bleiben mit ausgewählte Hilfslinien an ihrem Platz.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: 430c1fddf27b -->
- [Entlang Linie kopieren](copy-line.md): eine spiegelbildliche Kopie neben dem Original anlegen.
- [Drehen](rotate.md): Teile drehen statt spiegeln.
- [Neu ausrichten](reorient.md): die Achsen eines Teils ändern, ohne es zu bewegen.
