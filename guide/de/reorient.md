<!-- src: 2a9124b5f3d7 -->
# Neu ausrichten

<!-- src: d2636bacc3d0 -->
Jedes Teil hat seine eigenen Achsen: Seine Länge folgt seiner roten Achse, seine Breite der grünen,
seine Dicke der blauen. Daraus liest die “Stückliste” die Maße, und bei Massivholz ergibt sich
daraus der Faserverlauf: Er folgt der Länge. “Neu ausrichten” ändert diese Achsen, ohne das Teil zu
bewegen.

<!-- src: 7953570847c7 -->
Wo: Registerkarte “Bauen”, Menü ▾ der Gruppe “Umgestalten”; in der “Stückliste”, Registerkarte
“Liste”, Gruppe “Umgestalten”. Standardmäßig kein Tastenkürzel.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: 62e79cd4c48c -->
1. Den Namen der Gruppe “Umgestalten” anklicken, um ihr Menü zu öffnen, dann “Neu ausrichten”
   wählen. Die Pinnnadel daneben fügt es den Schaltflächen der Gruppe hinzu.

<!-- src: 7bd058dd5fad -->
   ![“Neu ausrichten” im Menü der Gruppe “Umgestalten” des Menübands](../images/de/reorient-01-tool.png)

<!-- src: 9ba07c43b295 -->
2. In den Optionen den “Modus” wählen (siehe unten): hier “Länge ↔ Breite”.
3. Über das Teil fahren: Das Werkzeug zeigt seine Achsen, einen Pfeil entlang seiner Länge und in
   Magenta, was ein Klick ändern wird.

<!-- src: 42b32bcc10df -->
   ![Eine Platte von 600 × 300: Ihre Länge, entlang des Pfeils, verläuft über 600](../images/de/reorient-03-panel.png)

<!-- src: 5c6df6a68eaf -->
4. Das Teil anklicken.

<!-- src: e67350de12c8 -->
Die Platte hat sich nicht bewegt, aber ihre Länge beträgt jetzt 300 und ihre Breite 600: Der
Faserverlauf und die “Stückliste” folgen ihrer kurzen Seite.

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: 63b8525afd12 -->
“Neu ausrichten” nimmt keinen eingegebenen Wert an: Jeder Modus wird mit einem Klick ausgeführt.

<!-- src: a6b0c2d92780 -->
## Die Optionen

<!-- src: 7ccc7169c6ff -->
Sie stehen in den Karten des Werkzeugs, unter dem Menüband, und bleiben von einem Mal zum
nächsten erhalten.

<!-- src: bb4ec4fe53a2 -->
![Die Optionen von “Neu ausrichten”, nummeriert wie unten](../images/de/reorient-02-options.png)

<!-- src: 86134bb607eb -->
1. **“Auswahl”: “Kontext”**: Ein Klick nimmt das Teil oder das Modul unter dem Mauszeiger, auf der
   Ebene des geöffneten Kontexts.
2. **“Auswahl”: “Teile”**: Ein Klick nimmt das Teil unter dem Mauszeiger, in beliebiger Tiefe.
3. **“Modus”: “Länge ↔ Breite”**: vertauscht die Länge und die Breite.
4. **“Modus”: “Vorderseite ↔ Rückseite”**: wendet das Teil in seinen Achsen: Seine Vorderseite wird
   zur Rückseite.
5. **“Modus”: “Anpassen”**: auf eine Fläche zeigen, dann eine Kante anklicken: Die blaue Achse legt
   sich auf die Normale der Fläche, die rote Achse entlang der Kante.
6. **“Modus”: “Ursprung”**: einen Punkt anklicken: Der Ursprung der Achsen des Teils wird dorthin
   gesetzt.

<!-- src: 033ee144f2c9 -->
## Die Tasten

<!-- src: f727f17f62bf -->
Auf dem Mac ist die andere Taste Cmd, sonst Alt.

<!-- src: 10bebeb12c1e -->
| Modus | Taste | Wirkung |
|---|---|---|
| Alle | Tab | Zum nächsten “Modus” wechseln |
| “Länge ↔ Breite”, “Anpassen” | Cmd gehalten | Die Richtung der Achse umkehren |
| “Anpassen” | Umschalt gehalten | Die Fläche unter dem Mauszeiger behalten und eine beliebige Kante nehmen |
| “Ursprung” | Umschalt gehalten | Das Teil unter dem Mauszeiger behalten und den Ursprung an beliebiger Stelle setzen |

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: 3cef0498e32e -->
- Ein Modul wird wie ein Teil neu ausgerichtet.
- “Das Teil hat bereits diese Achsen”: Der Klick würde nichts ändern.
- “Auf eine ebene Fläche zeigen”: Im Modus “Anpassen” ist die Fläche unter dem Mauszeiger gekrümmt.
- “3 Instanzen mit derselben Definition werden geändert”: Das Teil hat weitere Instanzen, die sich
  mit ihm ändern.
- “Schräge Achsen: Trennebenen und Sperren des Streckens werden zurückgesetzt”: Die neuen Achsen
  fallen nicht mit den alten zusammen; die Einstellungen des Teils für “Strecken” beginnen wieder
  bei null.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: c79291b0e272 -->
- [Strecken](stretch.md): ein Teil entlang seiner Achsen verlängern.
- [Die Stückliste](parts.md): die Maße, die sich aus den Achsen ergeben.
