<!-- src: 2b6179b7abd7 -->
# Schnittebene

<!-- src: ff7906e3d1d4 -->
Die “Schnittebene” schneidet die Ansicht mit einer Ebene auf, sodass das Innere der Teile sichtbar
wird, zum Beispiel eine Bohrung, der Aufbau eines Moduls oder die Dicke einer Platte. Nur die
Ansicht wird aufgeschnitten, die Teile selbst bleiben unverändert. Die Schnittflächen sind
schraffiert.

<!-- src: 3a0ea3bc80cc -->
Der Befehl befindet sich auf der Registerkarte “Prüfen” in der Gruppe “Schnitt”. Ein Tastenkürzel
ist standardmäßig nicht belegt.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: 33999f7b3df5 -->
1. “Schnittebene” wählen.

<!-- src: f17ebef6da56 -->
   ![“Schnittebene” in der Gruppe “Schnitt” des Menübands](../images/de/section-01-tool.png)

<!-- src: ff2dcf1aac3b -->
2. Eine Fläche anklicken. Die Ebene wird auf diese Fläche gesetzt.
3. Die Ebene mit der Maus in das Teil hineinschieben und klicken. Alternativ die Tiefe eingeben,
   hier `100`, und mit der Eingabetaste bestätigen. In diesem Beispiel verläuft die Ebene durch die
   Bohrung des Blocks.

<!-- src: c2544db5df6f -->
   ![Der Block, durch die Bohrung geschnitten, mit schraffierten Schnittflächen](../images/de/section-02-cut.png)

<!-- src: 38ab8ab52194 -->
“Schnitt anzeigen” blendet den Schnitt aus und wieder ein; die Ebene bleibt dabei erhalten.
“Schnitt entfernen” löscht die Ebene, und die Ansicht ist wieder vollständig. Beide Befehle sind
über die [“Befehlspalette”](palette.md) erreichbar.

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: 278596eb13d7 -->
- **Tiefe** (“Tiefe”): Der Abstand der Ebene von der angeklickten Fläche, zum Beispiel `100` (siehe
  [Werte eingeben](values.md)).
- **Direkt nach dem Setzen der Ebene**: Wird eine andere Tiefe eingegeben, zum Beispiel `60`,
  verschiebt sich die Ebene entsprechend. Gemessen wird weiterhin von derselben Fläche aus, und ein
  einziges “Rückgängig” genügt, um beides zurückzunehmen.

<!-- src: a6b0c2d92780 -->
## Optionen

<!-- src: 09e4b121a7ba -->
Die “Schnittebene” hat keine Optionen.

<!-- src: 033ee144f2c9 -->
## Tasten

<!-- src: 238ac417d3d4 -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Tiefe | Eingabe | Eingegebene Tiefe übernehmen |
| Tiefe | Esc | Zurück zur Auswahl der Fläche |

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: 79c63821e2c4 -->
- Es kann immer nur eine Schnittebene geben. Eine neue Ebene ersetzt die vorherige.
- Der Schnitt betrifft nur die Darstellung. Die Teile und die “Stückliste” bleiben unverändert.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: f4af513b85a2 -->
- [Abstand messen](measure.md): Abstände messen und Hilfslinien zeichnen.
- [Die Ansicht](view.md): weitere Einstellungen der Ansicht.
