<!-- src: bee3f794a78b -->
# Abstand messen

<!-- src: bb22ca64d3c9 -->
“Abstand messen” gibt den Abstand zwischen zwei Punkten an und zeichnet Hilfslinien. Das sind
gestrichelte Konstruktionslinien oder -kreise sowie Hilfspunkte in Form kleiner Kreuze. Alle Werkzeuge
rasten danach an ihnen ein. Mit einer Hilfslinie lässt sich ein Teil oder eine Bohrung in einem genauen
Abstand zu einer Kante platzieren.

<!-- src: a8c76229be0b -->
Der Befehl befindet sich auf der Registerkarte “Prüfen” in der Gruppe “Messen”. Tastenkürzel: T.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: a759ee2b8b09 -->
1. “Abstand messen” wählen.

<!-- src: 6cfd1aeb691e -->
   ![“Abstand messen” in der Gruppe “Messen” des Menübands](../images/de/measure-01-tool.png)

<!-- src: 1a62727dea7b -->
2. Für eine parallele Hilfslinie eine Kante anklicken, aber nicht an den Enden, in der Mitte oder an
   den Drittelpunkten. Die Kante wird magenta.
3. Die Maus auf die Seite bewegen, auf der die Hilfslinie liegen soll. Die Hilfslinie folgt der
   Maus, und ihr Abstand zur Kante wird angezeigt.

<!-- src: db7b5584a738 -->
   ![Die Hilfslinie folgt der Maus, parallel zur Kante](../images/de/measure-02-guide.png)

<!-- src: 8fb0108969f9 -->
4. Klicken, um die Hilfslinie zu setzen, oder den Abstand eingeben, hier `100`, und mit der
   Eingabetaste bestätigen.

<!-- src: c166b95f4c62 -->
Um einen Abstand zu messen, nicht auf eine Kante klicken, sondern zum Beispiel auf eine Ecke. Die
Maus auf den zweiten Punkt bewegen. Der Abstand erscheint in der Ansicht und im Feld “Maße”. Ein
Klick beendet die Messung und setzt einen Hilfspunkt auf den zweiten Punkt. Soll der Hilfspunkt in
einem bestimmten Abstand vom ersten Punkt liegen, stattdessen diesen Abstand eingeben, zum Beispiel
`250`, und mit der Eingabetaste bestätigen. Der Hilfspunkt wird dann in Richtung der Maus gesetzt.
Esc beendet die Messung, ohne etwas zu setzen.

<!-- src: 3ebbf96b5385 -->
![Messung von einer Ecke der Tischplatte zur anderen](../images/de/measure-03-length.png)

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: 8c88326791f5 -->
Die Werte lassen sich direkt eintippen, ohne vorher in ein Feld zu klicken. Sie erscheinen im Feld
“Maße” und werden mit der Eingabetaste bestätigt (siehe [Werte eingeben](values.md)).

<!-- src: 378db6368115 -->
- **Versatz einer Hilfslinie** (“Versatz”): Zum Beispiel `100`, auf der Seite, auf der sich die Maus
  befindet.
- **Radius eines Kreises um einen Mittelpunkt** (“Radius”): Zum Beispiel `40`.
- **Hilfspunkt** (“Länge”): Zum Beispiel `250`, vom ersten Punkt aus in Richtung der Maus. Das gilt
  für “Auto” ebenso wie für “Linie”.
- **Direkt nach dem Setzen der Hilfslinie**: Wird ein anderer Wert eingegeben, ändert sich die
  Hilfslinie entsprechend. Rückgängig zu machen ist dabei nur ein einziger Schritt. Wenn Sie zum
  Beispiel nach einem Versatz von `100` den Wert `150` eingeben, liegt die Hilfslinie auf derselben
  Seite 150 mm von der Kante entfernt. Ein negativer Wert setzt sie auf die andere Seite. Ein
  Hilfspunkt rückt in derselben Richtung auf den neuen Abstand. Eine Linie durch zwei angeklickte
  Punkte lässt sich so nicht ändern, da für sie kein Wert eingegeben wird.

<!-- src: a6b0c2d92780 -->
## Optionen

<!-- src: 98301f2155f4 -->
Die Option befindet sich in der Karte des Werkzeugs unter dem Menüband. Die Einstellung bleibt für
die nächste Verwendung gespeichert.

<!-- src: be4cd74fe379 -->
![Die Option “Hilfslinie” von “Abstand messen”, nummeriert wie unten](../images/de/measure-04-options.png)

<!-- src: b7689f68e17f -->
1. **“Hilfslinie”: “Auto”**: Die Hilfslinie richtet sich danach, was Sie anklicken. Bei einer Kante
   verläuft sie parallel, bei einem Bogen konzentrisch. An allen anderen Stellen entstehen eine
   Messung und ein Hilfspunkt. Das ist die Standardeinstellung.
2. **“Hilfslinie”: “Linie”**: Die Hilfslinie verläuft parallel zu einer Kante, tangential zu einem
   Bogen oder, wenn Sie an andere Stellen klicken, durch zwei Punkte. Wird für den zweiten Punkt ein
   Abstand eingegeben, entsteht dort nur ein Hilfspunkt. Von einem Eckpunkt aus folgt die Linie frei
   der Maus. Cmd wechselt zu den Parallelen der Kanten, die dort zusammentreffen.
3. **“Hilfslinie”: “Kreis”**: Der Kreis verläuft konzentrisch zu einem Bogen oder, wenn Sie an eine
   andere Stelle klicken, um den angeklickten Punkt. Die Maus bestimmt den Radius.

<!-- src: 033ee144f2c9 -->
## Tasten

<!-- src: 2fc9bd6626ae -->
Die andere Taste ist auf dem Mac Cmd, sonst Alt.

<!-- src: 2ec2abc9b371 -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Alle | Tab | Zur nächsten Einstellung von “Hilfslinie” wechseln, auch zwischen den beiden Klicks |
| Zweiter Klick | Cmd kurz drücken | Zur nächsten möglichen Hilfslinie wechseln, an einem Eckpunkt oder wo sich mehrere Kanten oder Hilfslinien kreuzen |
| Zweiter Klick | Esc | Zurück zum ersten Klick |
| Zweiter Klick | Eingabe | Eingegebenen Wert übernehmen |

<!-- src: df9dd4bff770 -->
Wo sich Kanten oder Hilfslinien kreuzen, sind mehrere neue Hilfslinien möglich, eine zu jeder von
ihnen. Die Statusleiste zeigt, welche beim Klicken entsteht (tangentiale Hilfslinie, parallele
Hilfslinie…). Cmd wechselt zur nächsten.

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: 390624833827 -->
- Eine Hilfslinie gehört zu dem Element, das beim Zeichnen geöffnet ist: zum Modell, zu einem Modul
  oder zu einem Teil. Wird das Teil verschoben, wandert sie mit. Die Hilfslinien des geöffneten
  Elements und seines gesamten Inhalts werden kräftig dargestellt, alle anderen, darüber oder
  daneben, blass.
- Eine Hilfslinie lässt sich wie ein Teil auswählen, verschieben und löschen. “Hilfslinien löschen”
  (Gruppe “Messen”) löscht alle Hilfslinien des geöffneten Elements und seines gesamten Inhalts auf
  einmal. “Hilfslinien” in der Ansichtsleiste oder in der [“Befehlspalette”](palette.md) blendet sie
  aus, ohne sie zu löschen.
- Der Abstand einer Hilfslinie wird im rechten Winkel zu ihrer Kante gemessen. Zeigt die Maus ins
  Leere, gilt ihre Position auf der waagerechten Ebene durch den ersten Punkt.
- “Auf die Seite zeigen, zu der die Hilfslinie versetzt werden soll”: Aus dem eingegebenen Wert geht
  nicht hervor, welche Seite gemeint ist. Die Maus auf die gewünschte Seite bewegen.
- “Die Punkte fallen zusammen: keine Hilfslinie”: Bei einer Hilfslinie durch zwei Punkte oder bei
  einem Hilfspunkt liegt der zweite Punkt genau auf dem ersten.
- “In die Richtung zeigen, in der der Hilfspunkt gesetzt werden soll”: Die Maus steht auf dem ersten
  Punkt. Die Maus in die gewünschte Richtung bewegen.
- “Der Kreis hätte keinen Radius mehr: keine Hilfslinie”: Durch den Versatz würde der Kreis auf
  seinen Mittelpunkt schrumpfen.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: 974b230fb5f5 -->
- [Winkel messen](measure-angle.md): der Winkel zwischen zwei Kanten oder zwei Flächen und eine
  Hilfslinie in einem bestimmten Winkel.
- [Länge messen](measure-length.md): die Länge einer Kante und der Umfang einer Fläche.
- [Schnittebene](section.md): das Innere der Teile sichtbar machen.
- [Werte eingeben](values.md): Einheiten, Berechnungen, Listen.
