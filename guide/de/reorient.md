<!-- src: 2a9124b5f3d7 -->
# Neu ausrichten

<!-- src: d2636bacc3d0 -->
Jedes Teil hat seine eigenen Achsen: Die Länge verläuft entlang der roten, die Breite entlang der
grünen und die Dicke entlang der blauen Achse. Aus diesen Achsen ergeben sich die Maße in der
“Stückliste” und bei Massivholz auch der Faserverlauf, der immer der Länge folgt. “Neu ausrichten”
ändert die Achsen, ohne das Teil zu bewegen.

<!-- src: 7953570847c7 -->
Der Befehl befindet sich auf der Registerkarte “Bauen” im Menü ▾ der Gruppe “Umgestalten”. In der
“Stückliste” befindet er sich auf der Registerkarte “Liste” in der Gruppe “Umgestalten”. Ein
Tastenkürzel ist standardmäßig nicht belegt.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: 62e79cd4c48c -->
1. Auf den Namen der Gruppe “Umgestalten” klicken, um ihr Menü zu öffnen, und “Neu ausrichten”
   wählen. Mit der Pinnnadel daneben lässt sich das Werkzeug zu den Schaltflächen der Gruppe
   hinzufügen.

<!-- src: 7bd058dd5fad -->
   ![“Neu ausrichten” im Menü der Gruppe “Umgestalten” des Menübands](../images/de/reorient-01-tool.png)

<!-- src: 9ba07c43b295 -->
2. In den Optionen den “Modus” wählen (siehe unten), hier “Länge ↔ Breite”.
3. Den Mauszeiger auf das Teil bewegen. Das Werkzeug zeigt die Achsen des Teils und einen Pfeil
   entlang der Länge. Magentafarben ist hervorgehoben, was ein Klick ändern würde.

<!-- src: 42b32bcc10df -->
   ![Eine 600 × 300 mm große Platte: Der Pfeil zeigt, dass ihre Länge entlang der 600 mm langen Seite verläuft](../images/de/reorient-03-panel.png)

<!-- src: 5c6df6a68eaf -->
4. Das Teil anklicken.

<!-- src: e67350de12c8 -->
Die Platte hat sich nicht bewegt, aber ihre Länge beträgt jetzt 300 mm und ihre Breite 600 mm. Der
Faserverlauf und die “Stückliste” richten sich nun nach der kurzen Seite.

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: 63b8525afd12 -->
Bei “Neu ausrichten” werden keine Werte eingegeben. In jedem Modus genügt ein Klick.

<!-- src: a6b0c2d92780 -->
## Optionen

<!-- src: 7ccc7169c6ff -->
Die Optionen befinden sich in den Karten des Werkzeugs unter dem Menüband. Die Einstellungen bleiben
für die nächste Verwendung gespeichert.

<!-- src: bb4ec4fe53a2 -->
![Die Optionen von “Neu ausrichten”, nummeriert wie in der folgenden Liste](../images/de/reorient-02-options.png)

<!-- src: 86134bb607eb -->
1. **“Auswahl”: “Kontext”**: Ein Klick wählt das Teil oder das Modul unter dem Mauszeiger aus, auf
   der Ebene des geöffneten Kontexts.
2. **“Auswahl”: “Teile”**: Ein Klick wählt das Teil unter dem Mauszeiger aus, egal wie tief es
   verschachtelt ist.
3. **“Modus”: “Länge ↔ Breite”**: Länge und Breite werden vertauscht.
4. **“Modus”: “Vorderseite ↔ Rückseite”**: Das Teil wird innerhalb seiner Achsen gewendet, sodass
   seine Vorderseite zur Rückseite wird.
5. **“Modus”: “Anpassen”**: Auf eine Fläche zeigen und eine Kante anklicken. Die blaue Achse steht
   dann senkrecht auf der Fläche, die rote verläuft entlang der Kante.
6. **“Modus”: “Ursprung”**: Einen Punkt anklicken. Der Ursprung der Achsen des Teils wird dorthin
   verschoben.

<!-- src: 033ee144f2c9 -->
## Tasten

<!-- src: f727f17f62bf -->
Die andere Taste ist auf dem Mac Cmd, sonst Alt.

<!-- src: 10bebeb12c1e -->
| Modus | Taste | Wirkung |
|---|---|---|
| Alle | Tab | Zum nächsten “Modus” wechseln |
| “Länge ↔ Breite”, “Anpassen” | Cmd gehalten | Die Richtung der Achse umkehren |
| “Anpassen” | Umschalt gehalten | Die Fläche unter dem Mauszeiger festhalten, um eine beliebige Kante zu wählen |
| “Ursprung” | Umschalt gehalten | Das Teil unter dem Mauszeiger festhalten, um den Ursprung an beliebiger Stelle zu setzen |

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: 65182c9af3ab -->
- Ein Modul lässt sich genauso neu ausrichten wie ein Teil.
- Eine [gebogene Platte](bent-part.md) wird wie in der Liste flach betrachtet: Ihre
  Fläche ist die der Platte, auch wenn sie auf ihrer Schmalfläche steht.
- “Das Teil hat bereits diese Achsen”: Der Klick würde nichts ändern.
- “Auf eine ebene Fläche zeigen”: Im Modus “Anpassen” ist die Fläche unter dem Mauszeiger gekrümmt.
- “3 Instanzen mit derselben Definition werden geändert”: Das Teil hat weitere Instanzen, die sich
  mit ihm ändern.
- “Schräge Achsen: Trennebenen und Sperren des Streckens werden zurückgesetzt”: Die neuen Achsen
  verlaufen nicht entlang der alten. Deshalb werden die Einstellungen, die für dieses Teil bei
  “Strecken” gelten, zurückgesetzt.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: c79291b0e272 -->
- [Strecken](stretch.md): ein Teil entlang seiner Achsen verlängern.
- [Die Stückliste](parts.md): die Maße, die sich aus den Achsen ergeben.
