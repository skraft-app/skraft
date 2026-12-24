<!-- src: 05259b8253ff -->
# Messen

<!-- src: 9a54e952f974 -->
“Messen” gibt den Abstand zwischen zwei Punkten an und zeichnet Hilfslinien: gestrichelte
Konstruktionslinien oder -kreise sowie Hilfspunkte, kleine Kreuze, an denen danach alle Werkzeuge
einrasten. Eine Hilfslinie hilft, ein Teil oder eine Bohrung in einem genauen Abstand zu einer Kante
zu platzieren.

<!-- src: a8c76229be0b -->
Wo: Registerkarte “Prüfen”, Gruppe “Messen”. Tastenkürzel: T.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: 6e422232caf0 -->
1. “Messen” wählen.

<!-- src: 3ce081a29961 -->
   ![“Messen” in der Gruppe “Messen” des Menübands](../images/de/measure-01-tool.png)

<!-- src: 1a62727dea7b -->
2. Für eine parallele Hilfslinie eine Kante anklicken, aber nicht an ihren Enden, ihrer Mitte oder
   ihren Dritteln: Die Kante wird magenta.
3. Die Maus auf die Seite bewegen, auf der die Hilfslinie liegen soll: Sie folgt, mit ihrem Abstand
   zur Kante beschriftet.

<!-- src: db7b5584a738 -->
   ![Die Hilfslinie folgt der Maus, parallel zur Kante](../images/de/measure-02-guide.png)

<!-- src: 8fb0108969f9 -->
4. Klicken, um sie abzusetzen, oder den Abstand eingeben: `100`, dann die Eingabetaste.

<!-- src: c166b95f4c62 -->
Zum Messen einen Punkt anklicken, der nicht auf einer Kante liegt: zum Beispiel eine Ecke. Die Maus
auf den zweiten Punkt bewegen: Der Abstand erscheint, auch in den “Maße”. Ein Klick beendet die
Messung und setzt einen Hilfspunkt auf den zweiten Punkt; ein eingegebener Abstand, `250` und dann
die Eingabetaste, setzt ihn in diesem Abstand vom ersten, in Richtung der Maus. Esc beendet die
Messung, ohne etwas zu setzen.

<!-- src: 3ebbf96b5385 -->
![Die Messung von einer Ecke der Tischplatte zur anderen](../images/de/measure-03-length.png)

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: 8c88326791f5 -->
Die Werte werden in die “Maße” geschrieben, ohne irgendwo zu klicken, und die
Eingabetaste übernimmt sie ([Werte eingeben](values.md)).

<!-- src: 378db6368115 -->
- **Der Versatz einer Hilfslinie** (“Versatz”): `100`, auf der Seite, auf der die Maus steht.
- **Der Radius eines zentrierten Kreises** (“Radius”): `40`.
- **Ein Hilfspunkt** (“Länge”): `250`, vom ersten Punkt zur Maus hin, in “Auto” wie in “Linie”.
- **Direkt nach der Hilfslinie**: Ein anderer Wert erzeugt sie an ihrer Stelle neu, in einem
  einzigen Schritt zum Rückgängigmachen. Zum Beispiel nach einem Versatz von `100` den Wert `150`
  eingeben: Die Hilfslinie rückt auf 150 von der Kante, auf derselben Seite; ein negativer Wert legt
  sie auf die andere Seite. Ein Hilfspunkt wird im neuen Abstand in derselben Richtung neu gesetzt.
  Eine Linie durch zwei angeklickte Punkte wird nicht neu erzeugt: Für sie wird nichts eingegeben.

<!-- src: a6b0c2d92780 -->
## Die Optionen

<!-- src: 98301f2155f4 -->
Die Option steht in der Karte des Werkzeugs, unter dem Menüband, und bleibt von einem Mal zum
nächsten erhalten.

<!-- src: d6d3e5fa6096 -->
![Die Option “Hilfslinie” von “Messen”, nummeriert wie unten](../images/de/measure-04-options.png)

<!-- src: b7689f68e17f -->
1. **“Hilfslinie”: “Auto”**: je nachdem, was angeklickt wird: parallel zu einer Kante, konzentrisch
   zu einem Bogen; an anderen Stellen eine Messung und ein Hilfspunkt. Das ist die
   Standardeinstellung.
2. **“Hilfslinie”: “Linie”**: parallel zu einer Kante, tangential zu einem Bogen oder durch zwei an
   anderer Stelle angeklickte Punkte; ein eingegebener Abstand setzt darauf nur einen Hilfspunkt.
   Von einem Eckpunkt aus geht die Linie frei zur Maus hin; Cmd wechselt zu den Parallelen seiner
   Kanten.
3. **“Hilfslinie”: “Kreis”**: konzentrisch zu einem Bogen oder um den an anderer Stelle angeklickten
   Punkt, wobei die Maus den Radius bestimmt.

<!-- src: 033ee144f2c9 -->
## Die Tasten

<!-- src: 2fc9bd6626ae -->
Auf dem Mac Cmd, sonst Alt.

<!-- src: 2ec2abc9b371 -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Alle | Tab | Zur nächsten “Hilfslinie” wechseln, auch zwischen den beiden Klicks |
| Zweiter Klick | Cmd, kurz gedrückt | Wo sich mehrere Kanten oder Hilfslinien kreuzen oder an einem Eckpunkt: zur nächsten Hilfslinie wechseln |
| Zweiter Klick | Esc | Zurück zum ersten Klick |
| Zweiter Klick | Eingabe | Den eingegebenen Wert übernehmen |

<!-- src: df9dd4bff770 -->
Wo sich Kanten oder Hilfslinien kreuzen, bietet jede ihre eigene Hilfslinie an: Die Statusleiste
nennt die, die der Klick nimmt (tangentiale Hilfslinie, parallele Hilfslinie…), und Cmd wechselt zur
nächsten.

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: 390624833827 -->
- Eine Hilfslinie gehört zu dem, was beim Zeichnen geöffnet ist: dem Modell, einem Modul oder einem
  geöffneten Teil, dessen Verschiebungen sie folgt. Die Hilfslinien des Geöffneten und seines
  gesamten Inhalts erscheinen kräftig; die anderen, darüber oder daneben, verblassen.
- Eine Hilfslinie lässt sich wie ein Teil auswählen, verschieben und löschen. “Hilfslinien löschen”
  (Gruppe “Messen”) löscht auf einmal die des Geöffneten und seines gesamten Inhalts, und
  “Hilfslinien”, in der Ansichtsleiste oder der [“Befehlspalette”](palette.md), blendet sie aus,
  ohne sie zu löschen.
- Die Hilfslinie wird im rechten Winkel zu ihrer Kante gemessen; im Leeren gilt die Position der
  Maus in der waagerechten Ebene des ersten Punkts.
- “Auf die Seite zeigen, zu der die Hilfslinie versetzt werden soll”: Der eingegebene Wert sagt
  nicht, auf welcher Seite; die Maus auf diese Seite bewegen.
- “Die Punkte fallen zusammen: keine Hilfslinie”: Der zweite Punkt einer Hilfslinie durch zwei
  Punkte oder eines Hilfspunkts ist der erste.
- “In die Richtung zeigen, in der der Hilfspunkt gesetzt werden soll”: Die Maus steht auf dem ersten
  Punkt; sie in die gewünschte Richtung bewegen.
- “Der Kreis hätte keinen Radius mehr: keine Hilfslinie”: Der Versatz lässt den Kreis auf seinen
  Mittelpunkt schrumpfen.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: e24f025b0379 -->
- [Schnittebene](section.md): das Innere der Teile sehen.
- [Werte eingeben](values.md): Einheiten, Berechnungen, Listen.
